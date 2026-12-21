//! `vibeos-cli artifact-store <status|gc|repair|build-body|inventory|plan|experiment|prepare|
//! economics>` in the native front door (`tests/qemu/cli/artifact_store.py`).
//!
//! The store, the supervisor, input discovery, history capture, economics and the measurement
//! worker were already native (vibeos-build's artifact_*.rs); the Python held only this glue
//! and the facades over those ops. What a report or an error prints is the Python door's.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use serde_json::{json, Value};
use vibeos_build::{artifact_runtime as rt, artifact_store as storage, build_policy::Environment, Error, Result};

use crate::cli_front::py_json_indent;
use crate::cli_inventory::{obj, Ordered};

fn err(m: impl Into<String>) -> Error {
    Error::new(m.into())
}

fn op(repo: &Path, name: &str, kwargs: Value) -> Result<Value> {
    vibeos_build::ops::api(repo, &json!({"op": name, "kwargs": kwargs}))
}

/// A Path argument, tagged `{"path": s}` by the parser or already decoded.
fn path(args: &Value, k: &str) -> Option<PathBuf> {
    let v = &args[k];
    v.as_str().or_else(|| v["path"].as_str()).map(PathBuf::from)
}

fn paths(args: &Value, k: &str) -> Vec<PathBuf> {
    args[k].as_array().into_iter().flatten()
        .filter_map(|v| v.as_str().or_else(|| v["path"].as_str()).map(PathBuf::from)).collect()
}

fn strings(args: &Value, k: &str) -> Vec<String> {
    args[k].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect()
}

/// `str(OSError)` about `path`.
fn py_oserror(e: &std::io::Error, path: &Path) -> String {
    match e.raw_os_error() {
        Some(code) => {
            // SAFETY: strerror returns a static NUL-terminated string.
            let msg = unsafe { std::ffi::CStr::from_ptr(libc::strerror(code)) }.to_string_lossy().into_owned();
            format!("[Errno {code}] {msg}: '{}'", path.display())
        }
        None => e.to_string(),
    }
}

/// Python's `repr()` of a JSON value as a Python object (lists of str, None, bools).
fn py_repr(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True".into() } else { "False".into() },
        Value::String(s) => {
            if s.contains('\'') && !s.contains('"') {
                format!("\"{s}\"")
            } else {
                format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
            }
        }
        Value::Array(a) => format!("[{}]", a.iter().map(py_repr).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{}: {}", py_repr(&json!(k)), py_repr(v))).collect::<Vec<_>>().join(", ")),
        Value::Number(n) => n.to_string(),
    }
}

/// `path.mkdir(parents=True, exist_ok=False)`.
fn mkdir_new(dir: &Path) -> Result<()> {
    if let Some(parent) = dir.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| err(py_oserror(&e, parent)))?;
    }
    std::fs::create_dir(dir).map_err(|e| err(py_oserror(&e, dir)))
}

/// `Path.absolute()`: no symlink resolution.
fn absolute(p: &Path) -> PathBuf {
    if p.is_absolute() { p.to_path_buf() } else { std::env::current_dir().unwrap_or_default().join(p) }
}

/// `_write`: reports are evidence, not store objects, so an existing one is refused.
fn write_report(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| err(py_oserror(&e, parent)))?;
    }
    let mut f = std::fs::File::options().write(true).create_new(true).open(path).map_err(|e| err(py_oserror(&e, path)))?;
    std::io::Write::write_all(&mut f, format!("{text}\n").as_bytes())?;
    Ok(())
}

fn toolchain(env: &Environment) -> PathBuf {
    PathBuf::from(env.get("HOME").cloned().unwrap_or_default()).join(".rustup/toolchains").join(vibeos_build::artifact_executor::pin())
}

/// `hostjobs.environment(repo, os.environ, canonical=False)`.
fn host_env(repo: &Path, env: &Environment) -> Result<Value> {
    let policy = op(repo, "build_policy_read", json!({"root": vibeos_build::build_policy::policy_dir(repo)?}))?;
    op(repo, "build_policy_host_env", json!({"repo": repo, "environment": env, "canonical": null, "run_dir": null,
        "owner": std::process::id(), "class": crate::hostlock::job_class(env.get("VIBEOS_JOB_CLASS").map(String::as_str)),
        "policy": policy}))
}

/// `supervise(...)` around `body`: closed with the body's failure as the outer failure, and a
/// different failure from the close itself wins, as the Python context manager raised it.
fn supervised(repo: &Path, store: &Path, env: &Environment, context: &Path, options: &rt::SupervisorOptions,
              body: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let ensure = op(repo, "build_policy_ensure_host_jobs", json!({"repo": repo}));
    ensure.map_err(|e| err(e.message))?;
    let _lease = crate::cli_front::disk_admission(repo, env, "check-tooling")?;
    let mut sup = rt::Supervisor::open(repo, store, &toolchain(env), context, options)?;
    let path = sup.path().to_owned();
    match body(&path) {
        Ok(()) => sup.close(None).map(|_| ()),
        Err(e) => {
            let failure = json!({"type": "RuntimeError", "message": e.message});
            match sup.close(Some(failure)) {
                Err(close) if close.message != e.message => Err(close),
                _ => Err(e),
            }
        }
    }
}

fn run_capture(repo: &Path, argv: &[String], env: &Value) -> Result<std::process::Output> {
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..]).current_dir(repo).env_clear();
    for (k, v) in env.as_object().into_iter().flatten() {
        if let Some(v) = v.as_str() {
            cmd.env(k, v);
        }
    }
    cmd.output().map_err(|e| err(py_oserror(&e, Path::new(&argv[0]))))
}

fn maintenance(args: &Value) -> Result<Value> {
    let store = path(args, "store").unwrap_or_default();
    if !store.join("v1").is_dir() {
        return Err(err(format!("no initialized artifact store at {}", store.display())));
    }
    let se = |e: storage::StoreError| err(e.message);
    let s = storage::Store::new(&store).map_err(se)?;
    if args["artifact_command"] == "status" {
        return s.status().map_err(se);
    }
    let grace = args["grace_seconds"].as_f64().unwrap_or(3600.0);
    if args["keep_dead_refs"] == true {
        s.gc(args["apply"] == true, grace, None).map_err(se)
    } else {
        let mut alive = |r: &Value| rt::lane_ref_alive(r, None).map_err(|e| storage::StoreError::new("StoreError", e.message));
        s.gc(args["apply"] == true, grace, Some(&mut alive)).map_err(se)
    }
}

fn build_body(repo: &Path, env: &Environment, args: &Value) -> Result<()> {
    let store = path(args, "store").unwrap_or_default();
    if !store.is_absolute() {
        return Err(err("--store must be absolute"));
    }
    let output = path(args, "output").unwrap_or_default();
    mkdir_new(&output)?;
    let body = args["body"].as_str().unwrap_or("");
    let features = strings(args, "features");
    let (no_default, kernel) = (args["no_default_features"] == true, args["kernel"] == true);
    let options = rt::SupervisorOptions { clean: args["clean"] == true, verify: args["verify"] == true, ..Default::default() };
    supervised(repo, &store, env, &output.join("supervisor"), &options, |sup| {
        let mut argv: Vec<String> = vec![
            repo.join("tools/build-infra").display().to_string(), "artifact-runtime".into(), "request".into(),
            "--supervisor".into(), sup.display().to_string(), "--body".into(), body.into(), "--consumer".into(),
            format!("standalone-body:{body}:{}{}{}", features.join(","),
                    if no_default { ":no-default" } else { ":default" }, if kernel { ":kernel" } else { ":user" }),
            "--features".into(), features.join(","),
            format!("--flags={}", if kernel { "-C force-frame-pointers=yes " } else { "" }),
        ];
        if no_default {
            argv.push("--no-default-features".into());
        }
        if kernel {
            argv.push("--kernel".into());
        }
        let r = run_capture(repo, &argv, &host_env(repo, env)?)?;
        let (stdout, stderr) = (String::from_utf8_lossy(&r.stdout).into_owned(), String::from_utf8_lossy(&r.stderr).into_owned());
        std::fs::write(output.join("request.stdout"), &stdout)?;
        std::fs::write(output.join("request.stderr"), &stderr)?;
        if !r.status.success() {
            return Err(err(format!("body request failed: {stderr}")));
        }
        let archives: Vec<&str> = stdout.lines().filter_map(|l| l.strip_prefix("archive\t")).collect();
        if archives.len() != 1 || !Path::new(archives[0]).is_file() {
            return Err(err("successful request did not produce exactly one existing archive"));
        }
        println!("immutable archive: {}", archives[0]);
        Ok(())
    })?;
    println!("artifact evidence: {}", output.display());
    Ok(())
}

fn repair(repo: &Path, env: &Environment, args: &Value) -> Result<()> {
    let store = path(args, "store").unwrap_or_default();
    if !store.is_absolute() {
        return Err(err("--store must be absolute"));
    }
    if !store.join("v1").is_dir() {
        return Err(err(format!("no initialized artifact store at {}", store.display())));
    }
    let output = absolute(&path(args, "output").unwrap_or_default());
    mkdir_new(&output)?;
    let action = args["action"].as_str().unwrap_or("").to_owned();
    let options = rt::SupervisorOptions { repair_action: Some(action.clone()), ..Default::default() };
    supervised(repo, &store, env, &output.join("supervisor"), &options, |sup| {
        let argv: Vec<String> = vec![repo.join("tools/build-infra").display().to_string(), "artifact-runtime".into(),
            "repair".into(), "--supervisor".into(), sup.display().to_string(), "--action".into(), action.clone()];
        let r = run_capture(repo, &argv, &host_env(repo, env)?)?;
        let (stdout, stderr) = (String::from_utf8_lossy(&r.stdout).into_owned(), String::from_utf8_lossy(&r.stderr).into_owned());
        std::fs::write(output.join("repair.stdout"), &stdout)?;
        std::fs::write(output.join("repair.stderr"), &stderr)?;
        if !r.status.success() {
            return Err(err(format!("explicit repair failed: {stderr}")));
        }
        let receipt: Value = serde_json::from_str(&stdout).map_err(|e| err(e.to_string()))?;
        if receipt["action_key"] != json!(action) || receipt["repaired"] != true {
            return Err(err("repair did not return the requested reproduced action"));
        }
        Ok(())
    })?;
    println!("repaired immutable action: {action}");
    println!("artifact evidence: {}", output.display());
    Ok(())
}

fn economics(repo: &Path, args: &Value) -> Result<u8> {
    let inventory = path(args, "inventory").unwrap_or_default();
    let output = path(args, "output").unwrap_or_default();
    let report = (|| -> Result<Value> {
        let text = std::fs::read(&inventory).map_err(|e| err(py_oserror(&e, &inventory)))?;
        let inv: Value = serde_json::from_slice(&text).map_err(|e| err(e.to_string()))?;
        let report = op(repo, "artifact_economics_analyze", json!({"inventory": inv, "repo": repo,
            "eligibility_top": args["eligibility_top"].as_i64().unwrap_or(0), "cargo": "cargo",
            "scratch": path(args, "scratch")}))?;
        write_report(&output, &py_json_indent(&report))?;
        Ok(report)
    })();
    match report {
        Err(e) => {
            println!("artifact economics failed: {}", e.message);
            Ok(2)
        }
        Ok(report) => {
            println!("artifact economics: {}", output.display());
            Ok(if report["complete"].as_bool().unwrap_or(false) { 0 } else { 2 })
        }
    }
}

fn prepare(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let output = path(args, "output").unwrap_or_default();
    let result = op(repo, "artifact_executor_prepare", json!({
        "repo": repo, "body": args["body"], "toolchain": toolchain(env), "output": absolute(&output),
        "features": strings(args, "features"), "default_features": args["no_default_features"] != true,
        "kernel": args["user_body"] != true, "provisioned": null, "target": "x86_64-pc-windows-gnu", "flags": null,
    }));
    match result {
        Err(e) => {
            println!("artifact prepare failed: {}", e.message);
            Ok(2)
        }
        Ok(r) => {
            println!("prepared {} in {:.3}s: {}", r["body"].as_str().unwrap_or(""),
                     r["prepare_seconds"].as_f64().unwrap_or(0.0), output.display());
            Ok(0)
        }
    }
}

fn experiment(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let prepared = vibeos_build::prune::resolve(&path(args, "prepared").unwrap_or_default());
    if !prepared.join("worker.json").is_file() {
        println!("artifact experiment: missing prepared worker: {}", prepared.display());
        return Ok(2);
    }
    let broker = repo.join(".cache/host-jobs/host-jobs");
    if !broker.is_file() {
        println!("artifact experiment: missing compiler admission broker: {}", broker.display());
        return Ok(2);
    }
    // One isolated body, with no native link, media, or OS tree: the compiler-test budget.
    let _lease = crate::cli_front::disk_admission(repo, env, "check-tooling")?;
    // `python -m tools.artifact_executor run X` only ever exec'd this.
    let status = Command::new(&broker)
        .args(["--kind", "compile", "--"]).arg(repo.join("tools/build-infra"))
        .args(["artifact-executor", "run"]).arg(&prepared)
        .current_dir(repo).status()?;
    Ok(status.code().map_or(1, |c| c.clamp(0, 255) as u8))
}

fn revision(worktree: &Path) -> Result<String> {
    let out = Command::new("git").arg("-C").arg(worktree).args(["rev-parse", "HEAD"]).output()?;
    if !out.status.success() {
        return Err(err(format!("Command '['git', '-C', '{}', 'rev-parse', 'HEAD']' returned non-zero exit status {}.",
                               worktree.display(), out.status.code().unwrap_or(-1))));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn plan(repo: &Path, args: &Value) -> Result<()> {
    let start = Instant::now();
    let context = match path(args, "context") {
        None => json!({}),
        Some(p) => {
            let text = std::fs::read(&p).map_err(|e| err(py_oserror(&e, &p)))?;
            serde_json::from_slice(&text).map_err(|e| err(e.to_string()))?
        }
    };
    if !context.is_object() {
        return Err(err("execution context must be a JSON object"));
    }
    let bodies = strings(args, "body");
    let discover = |root: &Path, body: &str| op(repo, "artifact_inputs_discover", json!({
        "repo_root": root, "body": body, "context": context, "features": strings(args, "features"),
        "default_features": args["no_default_features"] != true, "profile": args["profile"].as_str().unwrap_or("release"),
        "force_staticlib": args["force_staticlib"] == true, "cargo": "cargo", "workspace": null,
    }));
    // (worktree, body, record): the printout reads the first two, the report all of it.
    let mut records: Vec<(String, String, Value, Ordered)> = Vec::new();
    let mut worktrees = paths(args, "worktree");
    if worktrees.is_empty() {
        worktrees.push(repo.to_path_buf());
    }
    for wt in &worktrees {
        for body in &bodies {
            let result = discover(wt, body)?;
            let shown = vibeos_build::prune::resolve(wt).display().to_string();
            let record = obj(vec![("worktree", Ordered::V(json!(shown))), ("head", Ordered::V(json!(revision(wt)?))),
                ("body", Ordered::V(json!(body))), ("result", Ordered::V(result.clone()))]);
            records.push((shown, body.clone(), result, record));
        }
    }
    for rev in strings(args, "revision") {
        for body in &bodies {
            let scratch = tempfile::Builder::new().prefix("vibeos-artifact-history-").tempdir()?;
            let snapshot = scratch.path().join("source");
            let commit = op(repo, "artifact_history_capture", json!({"repo": repo, "revision": rev, "body": body, "destination": snapshot}))?;
            let result = discover(&snapshot, body)?;
            let shown = "historical tracked snapshot".to_owned();
            let record = obj(vec![("worktree", Ordered::V(json!(shown))), ("head", Ordered::V(commit)),
                ("body", Ordered::V(json!(body))), ("result", Ordered::V(result.clone())),
                ("historical_limit", Ordered::V(json!("Proposed current execution context, not proof of historical toolchains/configuration or untracked generated inputs.")))]);
            records.push((shown, body.clone(), result, record));
        }
    }
    let seconds = start.elapsed().as_secs_f64();
    let printed: Vec<(String, String, Value)> = records.iter().map(|(w, b, r, _)| (w.clone(), b.clone(), r.clone())).collect();
    let report = obj(vec![
        ("schema_version", Ordered::V(json!(1))), ("kind", Ordered::V(json!("input-projection-only"))),
        ("note", Ordered::V(json!("Key matches are reuse candidates, not observed artifact hits or verified outputs. An explicit context is a proposed recipe, not proof of the worktree's prior build settings."))),
        ("seconds", Ordered::V(json!(seconds))), ("records", Ordered::A(records.into_iter().map(|(_, _, _, o)| o).collect())),
    ]);
    let output = path(args, "output").unwrap_or_default();
    write_report(&output, &report.text())?;
    for (worktree, body, result) in &printed {
        let key = result.get("action_key").filter(|v| !v.is_null()).or_else(|| result.get("source_projection_key")).cloned().unwrap_or(Value::Null);
        let shown = if result["eligible"].as_bool().unwrap_or(false) { key } else { result.get("reasons").cloned().unwrap_or(Value::Null) };
        let shown = match &shown { Value::String(s) => s.clone(), v => py_repr(v) };
        println!("{worktree} {body}: {shown}");
    }
    println!("report: {}", output.display());
    Ok(())
}

/// `vibeos-cli artifact-store <command> ...`.
pub fn artifact_store(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    match args["artifact_command"].as_str().unwrap_or("") {
        "status" | "gc" => match maintenance(args) {
            Ok(result) => {
                println!("{}", py_json_indent(&result));
                Ok(0)
            }
            Err(e) => {
                eprintln!("artifact maintenance failed: {}", e.message);
                Ok(2)
            }
        },
        "build-body" => build_body(repo, env, args).map(|()| 0).or_else(|e| {
            eprintln!("artifact body failed: {}", e.message);
            Ok(2)
        }),
        "repair" => repair(repo, env, args).map(|()| 0).or_else(|e| {
            eprintln!("artifact repair failed: {}", e.message);
            Ok(2)
        }),
        "economics" => economics(repo, args),
        "prepare" => prepare(repo, env, args),
        "experiment" => experiment(repo, env, args),
        "plan" => plan(repo, args).map(|()| 0).or_else(|e| {
            println!("artifact plan failed: {}", e.message);
            Ok(2)
        }),
        "inventory" => crate::cli_inventory::inventory(repo, args),
        other => Err(err(format!("unknown artifact-store command {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reprs_and_paths_read_as_python_did() {
        assert_eq!(py_repr(&json!(["a", "it's"])), "['a', \"it's\"]");
        assert_eq!(py_repr(&Value::Null), "None");
        let o = obj(vec![("b", Ordered::V(json!(1))), ("a", Ordered::A(vec![obj(vec![("z", Ordered::V(json!({"y": [1], "x": {}})))])])), ("e", Ordered::A(vec![]))]);
        assert_eq!(o.text(), "{\n  \"b\": 1,\n  \"a\": [\n    {\n      \"z\": {\n        \"x\": {},\n        \"y\": [\n          1\n        ]\n      }\n    }\n  ],\n  \"e\": []\n}");
        let args = json!({"store": {"path": "/s"}, "output": "/o", "worktree": [{"path": "/a"}, "/b"]});
        assert_eq!(path(&args, "store"), Some(PathBuf::from("/s")));
        assert_eq!(path(&args, "output"), Some(PathBuf::from("/o")));
        assert_eq!(paths(&args, "worktree"), [PathBuf::from("/a"), PathBuf::from("/b")]);
    }
}
