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
    run.extra["startup_seconds"] = result["startup_seconds"].clone();
    print!("{}", result["output"].as_str().unwrap_or(""));
    Ok(result["code"].as_u64().unwrap_or(1) as u8)
}

/// A tree a binary lint can read: some arch's `built_image`, which `build --headers-only` never makes.
fn has_built_tree(repo: &Path) -> bool {
    ["i386", "amd64", "arm64"].iter().any(|a| {
        repo.join(format!(
            "build-{a}/{}",
            vibeos_build::provenance::built_image(a)
        ))
        .is_file()
    })
}

const SEED_FIX: &str = "git merge origin/master && ./vibeos-cli build --arch i386 --seed \
                        (or, with no usable seed, ./vibeos-cli build --arch i386)";

/// Seed i386 when no arch is built, or fail before any check runs, naming the command.
fn built_tree(repo: &Path, run: &mut Run) -> Result<()> {
    if has_built_tree(repo) {
        return Ok(());
    }
    let root = crate::cli_seed::root().map_err(Error::new)?;
    let commit = crate::cli_seed::usable(repo, "i386", &root).map_err(|why| {
        Error::new(format!(
            "no built tree here, and check-tooling cannot seed one: {why}. \
             tools/test_lint_findings_cache.py needs one. Run: {SEED_FIX}"
        ))
    })?;
    println!(
        "[check-tooling] no built tree: seeding i386 from {} (10-30 min) so lint-findings-cache can run",
        &commit[..commit.len().min(11)]
    );
    let cli = repo.join("vibeos-cli").display().to_string();
    let argv = [&cli, "build", "--arch", "i386", "--seed"];
    let cp = run.command(
        repo,
        &json!({"argv": argv, "cwd": repo, "stage": "seed:i386", "timeout": 4 * 3600}),
    )?;
    if cp["returncode"] != 0 || !has_built_tree(repo) {
        let text = format!(
            "{}{}",
            cp["stdout"].as_str().unwrap_or(""),
            cp["stderr"].as_str().unwrap_or("")
        );
        let lines: Vec<String> = text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(str::to_owned)
            .collect();
        run.add(
            Stage::new("seed:i386", "fail", "./vibeos-cli build --arch i386 --seed made no built tree")
                .salient(lines[lines.len().saturating_sub(6)..].to_vec()),
        );
        return Err(Error::new(format!(
            "seeding i386 made no built tree; see the seed:i386 stage. Run: {SEED_FIX}"
        )));
    }
    run.add(Stage::new("seed:i386", "ok", format!("seeded from {commit}")));
    Ok(())
}

/// Whether check-tooling and its tests get this variable. Of ours, only those that say where
/// things are and how much of the host to use: any other switch can change a test's answer.
/// VIBEOS_GATE_TREE made a test fail in batch 528's gate that had passed here, and a script's
/// VIBEOS_FEX=1 turned two red (2026-12-25). A test that means a switch sets it itself.
fn inherited(name: &str) -> bool {
    let Some(ours) = name.strip_prefix("VIBEOS_") else {
        return true;
    };
    const KEPT: &[&str] = &[
        // Entry points and this run's own switches.
        "ROOT", "PYTHON", "CLI_PYTHONPATH_ROOT", "CANON", "ARTIFACT_ROOT", "KANI", "TOOLING_CACHE", "C_ORACLE_ROOT",
        // Job limits and locks, with HOST* and JOB_*.
        "LINT_JOBS", "BUILD_POLICY_DIR", "BOOT_CPU_LEASES", "LAND_BOOT_RESERVE", "EDGE_TICKETS", "MAX_CONCURRENT_BUILDS",
        "QEMU_LOCK_DIR", "QEMU_MAX_CONCURRENT",
        // Folders of caches and of finished tools.
        "ARTIFACT_STORE_ROOT", "BINARY_FACTS_DIR", "LINT_FACTS_DIR", "LINT_BIN_STORE", "CODEGEN_BIN_STORE",
        "TEST_BIN_STORE", "BUILD_BIN_STORE", "FIRMWARE_DIR",
    ];
    KEPT.contains(&ours) || (!ours.ends_with("_DOOR") && (ours.starts_with("HOST") || ours.starts_with("JOB_")))
}

/// The marker of the lane whose slot a build hold is: only with it do the launchers compile.
const IN_HOLD: &str = "VIBEOS_IN_HOLD";

/// Compile the tools that the run and its tests start, while this process may. The tests don't
/// get the marker, so in a tree just moved to a new master every launcher refused them: eight
/// pytest failures and one Rust test, all of them only the hold (batch 540, 2026-12-27).
fn compile_tools(repo: &Path, env: &Environment) -> Result<()> {
    for (tool, arg) in [
        ("build-infra", "--help"),
        ("codegen", "--help"),
        ("bench-infra", "--help"),
        ("bench-infra", "--windows-path"),
    ] {
        let out = Command::new(repo.join("tools").join(tool))
            .arg(arg)
            .envs(env)
            .env(IN_HOLD, "1")
            .output()
            .map_err(|e| Error::new(format!("tools/{tool}: {e}")))?;
        if !out.status.success() {
            let why = String::from_utf8_lossy(&out.stderr);
            return Err(Error::new(format!("tools/{tool} {arg} did not compile, and the tests need it: {}", why.trim())));
        }
    }
    Ok(())
}

/// `vibeos-cli check-tooling`.
pub fn check_tooling(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let (env, dropped): (Environment, Environment) = env.clone().into_iter().partition(|(k, _)| inherited(k));
    for (name, _) in std::env::vars_os() {
        if name.to_str().is_some_and(|n| !inherited(n)) {
            std::env::remove_var(name);
        }
    }
    let in_hold = dropped.get(IN_HOLD).is_some_and(|v| v == "1");
    if !dropped.is_empty() {
        let names: Vec<_> = dropped.into_keys().collect();
        println!("[check-tooling] not passed on to the tests: {}", names.join(" "));
    }
    let env = &env;
    // Its marshal/codegen compile tests and the mingw-vtable scanner control use the real
    // toolchain, so a fresh worktree needs the link `build` and `check` make. Without it they
    // failed ENOENT (2026-12-06, a never-built worktree).
    vibeos_build::cli_canon::ensure_toolchain(repo, env)?;
    if in_hold {
        compile_tools(repo, env)?;
    }
    let mut run = Run::new("check-tooling", "all")?;
    let options: serde_json::Map<String, Value> = ["no_tests", "no_types", "skip_generated"]
        .iter()
        .map(|k| ((*k).to_owned(), json!(args[*k] == true)))
        .collect();
    let options = Value::Object(options);
    run.extra["options"] = options.clone();
    // tools/test_lint_findings_cache.py runs the binary lints over a built tree, which a fresh
    // worktree does not have; it then failed deep inside the test, so lanes learned to seed by
    // hand. The tool seeds instead, before the headers, which a seed would discard.
    if args["no_tests"] != true {
        if let Err(error) = built_tree(repo, &mut run) {
            run.classification = "TOOLING_ERROR".into();
            let mut stage = Stage::new("built-tree", "fail", error.message.clone());
            stage.exit = 1;
            run.add(stage);
            run.finalize(repo)?;
            return Err(error);
        }
    }
    // Tests read every arch's generated headers; --no-tests leaves nothing that does.
    let ready = if args["no_tests"] == true {
        crate::cli_seed::worktree_lock(repo, true).map(Some).map_err(Error::new)
    } else {
        crate::headers::ready(&mut run, repo)
    };
    // Held to the end: --seed redates every source file, and these checks refuse a tree whose
    // files change under them.
    let result = ready.and_then(|seed| {
        let _seed = seed.ok_or_else(crate::headers::refused)?;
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
    fn the_tests_inherit_where_things_are_and_no_switch() {
        for kept in ["PATH", "HOME", "VIBEOS_HOST_JOB_TICKET", "VIBEOS_HOSTLOCK_DIR", "VIBEOS_JOB_CLASS", "VIBEOS_ROOT", "VIBEOS_KANI"] {
            assert!(inherited(kept), "{kept}");
        }
        for dropped in [
            vibeos_build::warmth::GATE_TREE, "VIBEOS_FEX", "VIBEOS_SMALL_WORKSPACE", "VIBEOS_CELL_CACHE", "VIBEOS_REF_OWNERS",
            "VIBEOS_GATE_DOOR", "VIBEOS_HOST_CLOCK_DOOR", "VIBEOS_SKIP_GATE_CHECK", "VIBEOS_NEW_SWITCH",
        ] {
            assert!(!inherited(dropped), "{dropped}");
        }
    }

    #[test]
    fn in_a_hold_the_tools_are_compiled_with_the_marker_the_tests_do_not_get() {
        use std::os::unix::fs::PermissionsExt;
        assert!(!inherited(IN_HOLD));
        let t = tempfile::tempdir().unwrap();
        let tools = t.path().join("tools");
        std::fs::create_dir(&tools).unwrap();
        let script = |name: &str, body: &str| {
            let path = tools.join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        let log = "[ \"$VIBEOS_IN_HOLD\" = 1 ] || { echo refused >&2; exit 2; }; echo \"${0##*/} $1\" >> \"${0%/*}/log\"";
        for name in ["build-infra", "codegen", "bench-infra"] {
            script(name, log);
        }
        compile_tools(t.path(), &Environment::new()).unwrap();
        assert_eq!(
            std::fs::read_to_string(tools.join("log")).unwrap(),
            "build-infra --help\ncodegen --help\nbench-infra --help\nbench-infra --windows-path\n"
        );
        script("codegen", "echo no compiler >&2; exit 1");
        let error = compile_tools(t.path(), &Environment::new()).unwrap_err().message;
        assert!(error.contains("tools/codegen") && error.contains("no compiler"), "{error}");
    }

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
