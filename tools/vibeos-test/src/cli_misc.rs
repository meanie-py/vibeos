//! Small `vibeos-cli` commands in the native front door, each a port of a short Python
//! handler whose work was already native: `lint` (rustlints.standalone), `reap`
//! (`__main__._cmd_reap`), `windows-cleanup` (windows_cleanup.py) and `build-bench`
//! (buildbench.py).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{json, Value};
use vibeos_build::{build_policy::Environment, Error, Result};

use crate::cli_check::{self, Done};
use crate::cli_run::{Run, Stage};

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_owned))
        .collect()
}

fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args[key].as_str().filter(|s| !s.is_empty())
}

fn status(s: std::process::ExitStatus) -> i64 {
    use std::os::unix::process::ExitStatusExt;
    s.code().map_or_else(|| -(s.signal().unwrap_or(1) as i64), i64::from)
}

/// `vibeos-cli lint --rules R[,R] --arch A | --list-rules`: bootstrap the shared lint binary
/// and show native diagnostics, without duplicating check's logic.
pub fn lint(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let list = args["list_rules"] == true;
    if !list && (text(args, "rules").is_none() || text(args, "arch").is_none()) {
        eprintln!("lint requires --rules and --arch, or --list-rules");
        return Ok(2);
    }
    let attempt = || -> Result<u8> {
        let runner = cli_check::lint_binary(repo)?;
        let code = |rc: i64| rc.clamp(0, 255) as u8;
        if list {
            let s = Command::new(&runner).arg("--list-binary-rules").status()?;
            return Ok(code(status(s)));
        }
        let rules = text(args, "rules").unwrap_or("");
        let names: Vec<String> = rules.split(',').map(str::to_owned).collect();
        let arch = crate::smoke_run::base_arch(text(args, "arch").unwrap_or(""));
        let mut cmd: Vec<String> = vec![
            "--root".into(),
            repo.display().to_string(),
            "--binary-rules".into(),
            rules.into(),
            "--arch".into(),
            arch,
            "--python".into(),
            crate::cli_controller::python(repo, env),
        ];
        for p in strings(&args["path"]) {
            cmd.extend(["--path".into(), p]);
        }
        if let Some(b) = text(args, "build_dir") {
            let b = PathBuf::from(b);
            let abs = if b.is_absolute() { b } else { std::env::current_dir()?.join(b) };
            cmd.extend(["--build-dir".into(), abs.display().to_string()]);
        }
        if let Some(c) = text(args, "crates") {
            cmd.extend(["--crates".into(), c.into()]);
        }
        if let Some(t) = text(args, "target") {
            cmd.extend(["--target".into(), t.into()]);
        }
        for p in strings(&args["package"]) {
            cmd.extend(["--package".into(), p]);
        }
        if args["include_declarations"] == true {
            cmd.push("--include-declarations".into());
        }
        if args["update_baseline"] == true {
            cmd.push("--update-baseline".into());
        }
        if let Some(explain) = args["explain"].as_str() {
            cmd.extend(["--explain".into(), explain.into()]);
            let s = Command::new(&runner).args(&cmd).current_dir(repo).status()?;
            return Ok(code(status(s)));
        }
        let out = Command::new(&runner)
            .args(&cmd)
            .current_dir(repo)
            .stdin(Stdio::inherit())
            .output()?;
        let done = Done {
            returncode: status(out.status),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        };
        let results = cli_check::split_binary_output(&done, &names)?;
        let mut worst: Option<i64> = None;
        for name in &names {
            let r = &results[name];
            print!("{}", r.stdout);
            eprint!("{}", r.stderr);
            worst = Some(worst.map_or(r.returncode, |w| w.max(r.returncode)));
        }
        Ok(code(worst.unwrap_or(2)))
    };
    match attempt() {
        Ok(rc) => Ok(rc),
        Err(e) => {
            eprintln!("FATAL: native lint: {}", e.message);
            Ok(2)
        }
    }
}

/// `vibeos-cli reap` (and `qemu/reap.sh`, a wrapper around it): kill orphan QEMUs and any
/// past their lifetime cap. Action lines go to stderr as `[reap] ...`.
pub fn reap(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let mut bindings = crate::cli_controller::Bindings { repo, run: None };
    let actions = crate::cli_controller::routed(
        repo,
        &json!({"op": "vm_reap_orphan_qemus",
                "kwargs": {"env": env, "dry_run": args["dry_run"] == true}}),
        &mut bindings,
    )?;
    let actions = strings(&actions);
    for line in &actions {
        eprintln!("[reap] {line}");
    }
    let failed = actions.iter().filter(|a| a.starts_with("FAILED")).count();
    println!(
        "reap: {} action(s), {failed} failed",
        actions.len() - failed
    );
    Ok(u8::from(failed > 0))
}

/// `vibeos-cli windows-cleanup [--dry-run]`: the Windows QEMU staging cleanup that launches
/// run automatically, on demand, under the host-wide port handshake lock.
pub fn windows_cleanup(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let cli = vibeos_build::cli_artifacts::configuration(&json!({
        "action": "load", "repo": repo, "env": env,
        "defaults": vibeos_build::cli_artifacts::defaults(),
    }))?;
    let root = PathBuf::from(
        cli["qemu"]["windows"]["staging_dir"]
            .as_str()
            .unwrap_or("/mnt/c/temp/vibeos-qemu"),
    );
    let dry = args["dry_run"] == true;
    let mut run = Run::new("windows-cleanup", "all")?;
    run.extra["root"] = json!(root);
    run.extra["dry_run"] = json!(dry);
    let attempt = || -> Result<Value> {
        let _lock = crate::admission::port_handshake_owned(
            env,
            &std::env::current_dir()?,
            std::time::Duration::from_secs(120),
            std::process::id() as u64,
        )?;
        crate::backend::cleanup_staging(&root, dry, 3600.0)
    };
    match attempt() {
        Ok(result) => {
            for (k, v) in result.as_object().into_iter().flatten() {
                run.extra[k] = v.clone();
            }
            let action = if dry { "eligible" } else { "removed" };
            let n = |k: &str| result[k].as_array().map_or(0, Vec::len);
            run.add(Stage::new(
                "cleanup",
                "ok",
                format!("{} {action}, {} protected", n(action), n("protected")),
            ));
        }
        Err(e) => {
            run.classification = "CLEANUP_REFUSED".into();
            run.add(Stage::new("cleanup", "fail", e.message));
        }
    }
    run.finalize(repo)
}

/// `vibeos-cli build-bench --arches A.. [--clean] [--repeat N] [--output F]`: the native
/// benchmark in tools/build-infra, with this process's inheritable permits passed on.
pub fn build_bench(repo: &Path, args: &Value) -> Result<u8> {
    let mut argv: Vec<String> = vec!["--root".into(), repo.display().to_string(), "build-bench".into(), "--arches".into()];
    argv.extend(strings(&args["arches"]));
    if args["clean"] == true {
        argv.push("--clean".into());
    }
    argv.extend(["--repeat".into(), args["repeat"].as_i64().unwrap_or(1).to_string()]);
    if let Some(out) = text(args, "output") {
        argv.extend(["--output".into(), out.into()]);
    }
    // Rust leaves descriptors without CLOEXEC open across exec, which is what Python's
    // pass_fds of the inheritable ones achieves.
    let tool = repo.join("tools/build-infra");
    let s = Command::new(tool)
        .args(&argv)
        .status()
        .map_err(|e| Error::new(format!("build-bench: {e}")))?;
    Ok(status(s).clamp(0, 255) as u8)
}

/// Python's `int(raw, 16)` for an address: surrounding whitespace, an optional 0x prefix,
/// and underscores between digits.
fn parse_hex(raw: &str) -> Option<u64> {
    let t = raw.trim();
    let digits = t
        .strip_prefix("0x")
        .or_else(|| t.strip_prefix("0X"))
        .unwrap_or(t);
    if digits.is_empty() || digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return None;
    }
    u64::from_str_radix(&digits.replace('_', ""), 16).ok()
}

/// `Path(p).resolve()`: absolute, with symlinks resolved where the path exists.
fn resolved(p: &str) -> String {
    let path = Path::new(p);
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| std::env::current_dir().map(|d| d.join(path)).unwrap_or_else(|_| path.to_path_buf()))
        .display()
        .to_string()
}

/// `vibeos-cli sym --arch A ADDR... [--module M] [--rebuild] [--serial F --kernel-base B
/// --image K]`: resolve addresses to module!symbol+off (symbolize.py).
pub fn sym(repo: &Path, args: &Value) -> Result<u8> {
    let arch = args["arch"].as_str().unwrap_or("");
    let mut bindings = crate::cli_controller::Bindings { repo, run: None };
    let mut call = |op: &str, kwargs: Value| {
        crate::cli_controller::routed(repo, &json!({"op": op, "kwargs": kwargs}), &mut bindings)
    };
    if call("verdict_symbol_index_stale", json!({"arch": arch}))? == true || args["rebuild"] == true {
        println!("[sym] building the {arch} user-mode index (media is newer)...");
        let out = Command::new("bash")
            .arg(repo.join("qemu/build-user-index.sh"))
            .arg(arch)
            .current_dir(repo)
            .stdin(Stdio::null())
            .output()?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            println!("{}", err.trim().chars().take(2000).collect::<String>());
            println!("[sym] index build FAILED for {arch}");
            return Ok(1);
        }
    }
    let mut rc = 0;
    for raw in strings(&args["addr"]) {
        let mut module = args["module"].clone();
        let offset = raw.contains('+');
        let mut raw = raw.clone();
        if offset {
            // `ndis.sys+0x12D10`, as a bugcheck prints a relocated module's PC.
            let (m, r) = raw.rsplit_once('+').unwrap();
            module = json!(m);
            raw = r.to_owned();
        }
        let Some(addr) = parse_hex(&raw) else {
            println!("{raw} -> (not a hex address)");
            rc = 1;
            continue;
        };
        let named = module.as_str().filter(|m| !m.is_empty());
        let kernel = match named {
            Some(m) => matches!(m.to_lowercase().as_str(), "ntoskrnl.exe" | "ntkrnlmp.exe"),
            None => call("verdict_symbol_is_kernel_va", json!({"arch": arch, "addr": addr}))? == true,
        };
        let line = if kernel {
            call(
                "verdict_symbol_kernel_resolve",
                json!({"arch": arch, "addr": addr, "module": module, "offset": offset,
                       "serial": text(args, "serial").map(resolved),
                       "kernel_base": args["kernel_base"],
                       "image": text(args, "image").map(resolved)}),
            )?
        } else {
            call(
                "verdict_symbol_resolve",
                json!({"arch": arch, "addr": addr, "want_module": module, "offset": offset}),
            )?
        };
        println!("{}", line.as_str().unwrap_or(""));
    }
    Ok(rc)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hex_addresses_parse_as_python_int_base_16_does() {
        assert_eq!(parse_hex("0x12D10"), Some(0x12d10));
        assert_eq!(parse_hex(" ffff_8000 "), Some(0xffff8000));
        assert_eq!(parse_hex("0X1"), Some(1));
        assert_eq!(parse_hex("zz"), None);
        assert_eq!(parse_hex("0x"), None);
        assert_eq!(parse_hex("1__0"), None);
    }
}
