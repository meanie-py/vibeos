//! `vibeos-cli check-tooling` from the native front door: what `tests/qemu/cli/tooling.py`'s
//! `check_tooling` does, around the planner and runner `tooling.rs` already owns.
//!
//! Two callbacks stay in Python on purpose: they ARE facts about the interpreter under test
//! (its version, platform, the ruff and pyright beside it) and the vibeos-lint provisioner.
//! The host runs them in that same interpreter, through the transport's own `_json`, so
//! the receipt cache keys they feed are byte-identical to the Python door's.
use crate::{
    callback::Host,
    cli_run::{Run, Stage},
};
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use vibeos_build::{build_policy::Environment, Error, Result};

/// The interpreter the Python door would have run under: the wrapper's `pick_python`,
/// including its last-resort sibling venv, because check-tooling tests THAT interpreter.
pub fn wrapper_python(repo: &Path, env: &Environment) -> String {
    let chosen = crate::cli_controller::python(repo, env);
    if chosen != "python3" {
        return chosen;
    }
    let siblings = repo.parent().and_then(|p| std::fs::read_dir(p).ok());
    let mut found: Vec<_> = siblings
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join(".venv/bin/python"))
        .filter(|p| p.is_file())
        .collect();
    found.sort(); // the shell glob's order
    found.first().map_or(chosen, |p| p.display().to_string())
}

/// `lints.lint_jobs`: VIBEOS_LINT_JOBS, else the CPUs this process may run on.
fn lint_jobs(env: &Environment) -> Result<u64> {
    match env.get("VIBEOS_LINT_JOBS").filter(|v| !v.is_empty()) {
        Some(raw) => match raw.trim().parse::<i64>() {
            Ok(n) if n >= 1 => Ok(n as u64),
            Ok(_) => Err(Error::new("VIBEOS_LINT_JOBS must be positive")),
            Err(_) => Err(Error::new(format!(
                "invalid literal for int() with base 10: '{raw}'"
            ))),
        },
        None => Ok(std::thread::available_parallelism().map_or(1, |n| n.get() as u64)),
    }
}

const RUNTIME: &str = "import json, sys\n\
from pathlib import Path\n\
from tools.build_infra_compat import _json\n\
from tests.qemu.cli.tooling_receipts import runtime_identity\n\
print(json.dumps(_json(runtime_identity(Path(sys.argv[1])))))\n";

const PROVISION: &str = "import json, sys\n\
from pathlib import Path\n\
from tests.qemu.cli.rustlints import ensure\n\
print(json.dumps(str(ensure(Path(sys.argv[1])))))\n";

struct ToolingHost<'a> {
    repo: &'a Path,
    python: &'a str,
}

impl ToolingHost<'_> {
    /// Run one snippet in the interpreter under test; its last stdout line is the JSON value.
    fn python_value(&self, what: &str, code: &str, repo: &Value) -> Result<Value> {
        let repo_arg = repo.as_str().unwrap_or_default();
        let out = Command::new(self.python)
            .arg("-c")
            .arg(code)
            .arg(repo_arg)
            .current_dir(self.repo)
            .env("PYTHONPATH", self.repo)
            .output()
            .map_err(|e| Error::new(format!("{what}: cannot run {}: {e}", self.python)))?;
        if !out.status.success() {
            return Err(Error::new(format!(
                "{what} failed in {}: {}",
                self.python,
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let line = text.lines().last().unwrap_or_default();
        serde_json::from_str(line)
            .map_err(|e| Error::new(format!("{what} printed no JSON value ({e}): {line}")))
    }
}

impl Host for ToolingHost<'_> {
    fn call(&mut self, operation: &str, a: Value) -> Result<Value> {
        match operation {
            "tooling_runtime" => self.python_value("tooling_runtime", RUNTIME, &a["repo"]),
            "tooling_provision_lint" => {
                self.python_value("vibeos-lint provisioning", PROVISION, &a["repo"])
            }
            other => Err(Error::new(format!(
                "check-tooling has no host callback `{other}`"
            ))),
        }
    }
}

fn tooling(repo: &Path, env: &Environment, run: &mut Run, options: &Value) -> Result<u8> {
    let python = wrapper_python(repo, env);
    let jobs = lint_jobs(env)?;
    let mut request = json!({"python": python, "jobs": jobs});
    for (k, v) in options.as_object().into_iter().flatten() {
        request[k] = v.clone();
    }
    request["kani"] = json!(env.get("VIBEOS_KANI").map(String::as_str) == Some("1"));
    let plan = crate::tooling::plan(repo, &request)?;
    request["dir"] = json!(run.dir);
    request["run_start"] = json!(run.run_start());
    request["environment"] = json!(env);
    request["cache"] = json!(env.get("VIBEOS_TOOLING_CACHE").map(String::as_str) != Some("0"));
    for (k, v) in plan.as_object().into_iter().flatten() {
        request[k] = v.clone();
    }
    let mut host = ToolingHost {
        repo,
        python: &python,
    };
    let result = crate::tooling::run(repo, &request, &mut host)?;
    run.add_timings(
        result["command_timings"]
            .as_array()
            .cloned()
            .unwrap_or_default(),
    );
    for stage in result["stages"].as_array().into_iter().flatten() {
        run.add_value(stage.clone());
    }
    run.extra["checks"] = result["checks"].clone();
    print!("{}", result["output"].as_str().unwrap_or(""));
    Ok(result["code"].as_u64().unwrap_or(1) as u8)
}

/// `vibeos-cli check-tooling`.
pub fn check_tooling(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    // Its marshal/codegen compile tests and the mingw-vtable scanner control use the real
    // toolchain, so a fresh worktree needs the link `build` and `check` make. Without it they
    // failed ENOENT (2026-12-06, a never-built worktree).
    vibeos_build::cli_canon::ensure_toolchain(repo, env)?;
    let mut run = Run::new("check-tooling", "all")?;
    let options: serde_json::Map<String, Value> = ["no_tests", "no_types", "skip_generated"]
        .iter()
        .map(|k| ((*k).to_owned(), json!(args[*k] == true)))
        .collect();
    let options = Value::Object(options);
    run.extra["options"] = options.clone();
    // Tests read every arch's generated headers; --no-tests leaves nothing that does.
    let ready = if args["no_tests"] == true {
        Ok(true)
    } else {
        // A seed being copied in first, so the two do not write the tree at once.
        crate::cli_seed::worktree_lock(repo, true)
            .map_err(Error::new)
            .and_then(|seed| {
                drop(seed);
                crate::headers::provision(&mut run, repo)
            })
    };
    let result = ready.and_then(|ready| {
        if !ready {
            return Err(crate::headers::refused());
        }
        // Held to the end: --seed redates every source file, and these checks refuse a tree
        // whose files change under them.
        let _seed = crate::cli_seed::worktree_lock(repo, true).map_err(Error::new)?;
        tooling(repo, env, &mut run, &options)
    });
    match result {
        Ok(code) => {
            if code != 0 {
                run.classification = "TOOLING_FAIL".into();
            }
            run.finalize(repo)
        }
        Err(error) => {
            run.classification = "TOOLING_ERROR".into();
            run.log(
                &format!("{}\n", error.message),
                Some("tooling runner failed"),
            )?;
            let mut stage = Stage::new("tooling-runner", "fail", error.message.clone());
            stage.exit = 1;
            run.add(stage);
            run.finalize(repo)?;
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lint_jobs_honours_the_override_and_refuses_nonsense() {
        let mut env = Environment::new();
        assert!(lint_jobs(&env).unwrap() >= 1);
        env.insert("VIBEOS_LINT_JOBS".into(), "3".into());
        assert_eq!(lint_jobs(&env).unwrap(), 3);
        env.insert("VIBEOS_LINT_JOBS".into(), "0".into());
        assert!(lint_jobs(&env)
            .unwrap_err()
            .message
            .contains("must be positive"));
        env.insert("VIBEOS_LINT_JOBS".into(), "x".into());
        assert!(lint_jobs(&env).is_err());
    }
}
