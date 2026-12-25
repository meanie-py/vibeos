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
        let mut full = vec![runner.display().to_string()];
        if let Some(explain) = args["explain"].as_str() {
            cmd.extend(["--explain".into(), explain.into()]);
            full.extend(cmd);
            let full = cli_check::brokered_lint(repo, full)?;
            let s = Command::new(&full[0]).args(&full[1..]).current_dir(repo).status()?;
            return Ok(code(status(s)));
        }
        full.extend(cmd);
        let full = cli_check::brokered_lint(repo, full)?;
        let out = Command::new(&full[0])
            .args(&full[1..])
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

    /// A stand-in for the build: `make` is the shell that puts the image there.
    fn verify(make: &str) -> u8 {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let (repo, cli) = (dir.path(), dir.path().join("vibeos-cli"));
        std::fs::create_dir(repo.join("build-amd64")).unwrap();
        // The least that parses as an image: the headers, no sections.
        let mut image = [b"MZ".as_slice(), &[0; 0x3a], &0x40u32.to_le_bytes(), b"PE\0\0", &0x8664u16.to_le_bytes()].concat();
        image.resize(0x100, 0);
        std::fs::write(repo.join("build-amd64/a.dll"), image).unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::File::options().write(true).open(repo.join("build-amd64/a.dll")).unwrap().set_modified(old).unwrap();
        std::fs::copy(repo.join("build-amd64/a.dll"), repo.join("kept")).unwrap();
        std::fs::File::options().write(true).open(repo.join("kept")).unwrap().set_modified(old).unwrap();
        std::fs::write(&cli, format!("#!/bin/sh\n[ \"$*\" = 'build --arch amd64 --clean --no-cache' ] && [ $VIBEOS_CELL_CACHE = 0 ] || exit 9\necho x >> runs\nn=$(wc -l < runs)\no=build-amd64/a.dll\n{make}\n")).unwrap();
        std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).unwrap();
        repro_verify(repo, &json!({"arch": "amd64", "artifacts": ["a.dll"]}), false).unwrap()
    }

    #[test]
    fn repro_verify_judges_only_what_both_builds_made() {
        assert_eq!(verify("cat kept > $o"), 0);
        assert_eq!(verify("{ cat kept; echo $n; } > $o"), 1, "made different on purpose");
        assert_eq!(verify("[ -f $o ] || cp -p kept $o"), 2, "neither build made it");
        assert_eq!(verify("[ $n = 1 ] && cat kept > $o || cp -p kept $o"), 2, "the second put an old one back");
        assert_eq!(verify("exit 3"), 1);
    }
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

fn repro_call(repo: &Path, op: &str, kwargs: Value) -> Result<Value> {
    vibeos_build::ops::api(repo, &json!({"op": format!("repro_{op}"), "kwargs": kwargs}))
}

fn print_lines(rep: &Value) {
    for line in rep["lines"].as_array().into_iter().flatten() {
        println!("{}", line.as_str().unwrap_or(""));
    }
}

fn which(exe: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(exe)).find(|p| p.is_file())
}

/// The optional byte-level localizer; its absence degrades to one line.
fn diffoscope(a: &Path, b: &Path) {
    let Some(tool) = which("diffoscope") else {
        println!("  (diffoscope not installed — `pip install diffoscope` for byte-level localization)");
        return;
    };
    println!("\n  diffoscope {} {}:", a.display(), b.display());
    let cwd = std::env::current_dir().unwrap_or_default();
    let out = vibeos_build::cli_artifacts::command(&json!({"dir": null, "repo": cwd, "cwd": cwd,
        "argv": [tool, "--max-report-size", "40000", a, b], "env": null, "timeout": 300}));
    match out {
        Ok(r) if r["launch_error"].is_string() => {
            println!("    diffoscope failed: {}", r["launch_error"].as_str().unwrap_or(""));
        }
        Ok(r) if r["timed_out"] == true => {
            println!("    diffoscope failed: timed out after 300 seconds");
        }
        Ok(r) => {
            let lines: Vec<String> = r["stdout"].as_str().unwrap_or("").lines().take(200)
                .map(|l| format!("    {l}")).collect();
            println!("{}", lines.join("\n"));
        }
        Err(e) => println!("    diffoscope failed: {}", e.message),
    }
}

/// `vibeos-cli build --arch A --clean` with every cache of compiled output off, streaming to
/// the terminal: when it started, or None if it failed.
fn build_clean(repo: &Path, arch: &str, label: &str) -> Option<std::time::SystemTime> {
    println!("\n[repro verify] {label}: build --arch {arch} --clean --no-cache, no cell cache ...");
    // From a file, as the images' own times are: the kernel stamps files with a clock that can
    // lag `SystemTime::now()` by a tick, and a quick build then looked older than its start.
    let since = match tempfile::tempfile().and_then(|f| f.metadata()?.modified()) {
        Ok(t) => t,
        Err(e) => {
            println!("[repro verify] {label}: no start time: {e}");
            return None;
        }
    };
    Command::new(repo.join("vibeos-cli"))
        .args(["build", "--arch", arch, "--clean", "--no-cache"])
        .env("VIBEOS_CELL_CACHE", "0")
        .current_dir(repo)
        .status()
        .is_ok_and(|s| s.success())
        .then_some(since)
}

/// Whether the build that started at `since` wrote `image`. A file it left alone, or put back
/// with its old date, says nothing about what a second build makes.
fn made_since(image: &Path, since: std::time::SystemTime) -> bool {
    std::fs::metadata(image).and_then(|m| m.modified()).is_ok_and(|t| t >= since)
}

/// `vibeos-cli repro compare|report|diff-dirs|verify` (repro.py): the determinism gauge.
/// The PE parser, comparison and report text are native (vibeos-build repro.rs).
pub fn repro(repo: &Path, args: &Value) -> Result<u8> {
    let diff = args["diffoscope"] == true;
    match args["repro_cmd"].as_str().unwrap_or("") {
        "compare" => {
            let (a, b) = (PathBuf::from(text(args, "file_a").unwrap_or("")), PathBuf::from(text(args, "file_b").unwrap_or("")));
            let name = a.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let rep = repro_call(repo, "compare", json!({"a": a, "b": b, "name": name}))?;
            print_lines(&rep);
            if rep["ok"] == true && rep["identical"] != true && diff {
                diffoscope(&a, &b);
            }
            Ok(u8::from(rep["identical"] != true))
        }
        "report" => {
            let rep = repro_call(repo, "report", json!({"files": args["files"]}))?;
            print_lines(&rep);
            Ok(rep["rc"].as_i64().unwrap_or(1).clamp(0, 255) as u8)
        }
        "diff-dirs" => {
            let rep = repro_call(repo, "diff_dirs", json!({"dir_a": args["dir_a"], "dir_b": args["dir_b"],
                                                           "artifacts": args["artifacts"]}))?;
            print_lines(&rep);
            if diff {
                for pair in rep["differing"].as_array().into_iter().flatten() {
                    diffoscope(Path::new(pair[0].as_str().unwrap_or("")), Path::new(pair[1].as_str().unwrap_or("")));
                }
            }
            Ok(rep["rc"].as_i64().unwrap_or(1).clamp(0, 255) as u8)
        }
        "verify" => repro_verify(repo, args, diff),
        _ => {
            println!("repro: specify a subcommand (compare | report | diff-dirs | verify)");
            Ok(2)
        }
    }
}

/// Two cold builds of this commit at the same path must be byte-identical. The artifacts are
/// deleted between them, and one that either build did not write itself is not judged: exit 2,
/// never "identical".
fn repro_verify(repo: &Path, args: &Value, diff: bool) -> Result<u8> {
    let base = crate::smoke_run::base_arch(args["arch"].as_str().unwrap_or(""));
    let build_dir = repo.join(format!("build-{base}"));
    let mut artifacts = strings(&args["artifacts"]);
    if artifacts.is_empty() {
        artifacts = strings(&repro_call(repo, "default_artifacts", json!({}))?);
    }
    let Some(first) = build_clean(repo, &base, "build #1 (cold)") else {
        println!("[repro verify] build #1 FAILED");
        return Ok(1);
    };
    let mut unmade = Vec::new();
    let snap = tempfile::Builder::new().prefix("repro-verify-").tempdir()?;
    let mut snapped = Vec::new();
    for rel in &artifacts {
        let src = build_dir.join(rel);
        if !src.is_file() {
            println!("  ! {rel}: missing after build #1");
            return Ok(1);
        }
        if !made_since(&src, first) {
            unmade.push(format!("{rel} (build #1)"));
        }
        let dst = snap.path().join(snapped.len().to_string());
        std::fs::copy(&src, &dst)?;
        if let Ok(m) = std::fs::metadata(&src).and_then(|m| m.modified()) {
            let _ = std::fs::File::options().write(true).open(&dst).and_then(|f| f.set_modified(m));
        }
        snapped.push((rel.clone(), dst));
    }
    if snapped.is_empty() {
        println!("[repro verify] no artifacts found under {} after build #1", build_dir.display());
        return Ok(1);
    }
    for (rel, _) in &snapped {
        std::fs::remove_file(build_dir.join(rel))
            .map_err(|e| Error::new(format!("repro verify: cannot force a relink of {rel}: {e}")))?;
    }
    let Some(second) = build_clean(repo, &base, "build #2 (cold, forced relink)") else {
        println!("[repro verify] build #2 FAILED");
        return Ok(1);
    };
    println!("\n[repro verify] byte-identity {base}: build #1 vs build #2");
    let mut any_diff = false;
    for (rel, snap_path) in &snapped {
        let b = build_dir.join(rel);
        if !b.is_file() {
            println!("  ! {rel}: missing after build #2");
            any_diff = true;
            continue;
        }
        if !made_since(&b, second) {
            unmade.push(format!("{rel} (build #2)"));
        }
        let rep = repro_call(repo, "compare", json!({"a": snap_path, "b": b, "name": rel}))?;
        print_lines(&rep);
        if rep["identical"] != true {
            any_diff = true;
            if diff {
                diffoscope(snap_path, &b);
            }
        }
    }
    println!();
    println!(
        "{}",
        if any_diff {
            "  → NOT reproducible (cold build-twice differs)"
        } else if !unmade.is_empty() {
            "  → NOT PROVEN: these files were not made by the build they are judged by:"
        } else {
            "  → cold build-twice BYTE-IDENTICAL ✓"
        }
    );
    for u in &unmade {
        println!("      {u}");
    }
    Ok(if any_diff { 1 } else if unmade.is_empty() { 0 } else { 2 })
}

const IMPLICIT: &str = "/sys/module/hv_utils/parameters/timesync_implicit";

/// `host_clock.command_output`: a 20-second-bounded command, trimmed.
fn command_output(argv: &[&str]) -> Result<Value> {
    let cwd = std::env::current_dir()?;
    let r = vibeos_build::cli_artifacts::command(&json!({"dir": null, "repo": cwd, "cwd": cwd,
        "argv": argv, "env": null, "timeout": 20}))?;
    if let Some(e) = r["launch_error"].as_str() {
        return Err(Error::new(e.to_owned()));
    }
    if r["timed_out"] == true {
        return Err(Error::new(format!("Command {argv:?} timed out after 20 seconds")));
    }
    Ok(json!({"argv": argv, "exit": r["returncode"],
              "stdout": r["stdout"].as_str().unwrap_or("").trim(),
              "stderr": r["stderr"].as_str().unwrap_or("").trim()}))
}

fn clock_environment() -> Result<Value> {
    let implicit = Path::new(IMPLICIT);
    Ok(json!({
        "release": std::fs::read_to_string("/proc/sys/kernel/osrelease")?.trim(),
        "hyperv_implicit": if implicit.exists() {
            json!(std::fs::read_to_string(implicit)?.trim())
        } else {
            Value::Null
        },
        "timesyncd": command_output(&["systemctl", "show", "systemd-timesyncd",
                                      "-p", "ActiveState", "-p", "UnitFileState"])?,
        "ntp": command_output(&["timedatectl", "timesync-status"])?,
    }))
}

/// Consecutive offset changes, dropping samples descheduled between the two clock reads
/// (kept in the raw evidence): a scheduling pause is not a clock step.
fn clock_steps(samples: &[Value]) -> Vec<Value> {
    let valid: Vec<&Value> = samples
        .iter()
        .filter(|s| s["read_latency_ns"].as_i64().unwrap_or(i64::MAX) <= 2_000_000)
        .collect();
    valid
        .windows(2)
        .map(|w| {
            let d = w[1]["offset_ns"].as_i64().unwrap_or(0) - w[0]["offset_ns"].as_i64().unwrap_or(0);
            json!({"at_seconds": w[1]["elapsed_seconds"], "step_ms": d as f64 / 1_000_000.0})
        })
        .collect()
}

fn monotonic_ns() -> i64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: clock_gettime writes the timespec we own.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec * 1_000_000_000 + ts.tv_nsec
}

fn wall_ns() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as i64)
}

/// Sample wall vs monotonic for `seconds`, write every sample to `destination`, and return
/// the summary (samples included, as Python's).
fn clock_probe(seconds: f64, destination: &Path) -> Result<Value> {
    let start = std::time::Instant::now();
    let mut samples = Vec::new();
    loop {
        let before = monotonic_ns();
        let wall = wall_ns();
        let after = monotonic_ns();
        let elapsed = start.elapsed().as_secs_f64();
        let mid = (before + after).div_euclid(2);
        samples.push(json!({"elapsed_seconds": elapsed, "wall_ns": wall, "monotonic_ns": mid,
                            "offset_ns": wall - mid, "read_latency_ns": after - before}));
        if elapsed >= seconds {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs_f64(0.1f64.min(seconds - elapsed)));
    }
    let changes = clock_steps(&samples);
    let abs = |s: &Value| s["step_ms"].as_f64().unwrap_or(0.0).abs();
    let max = changes.iter().map(abs).fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v))));
    let result = json!({
        "duration_seconds": start.elapsed().as_secs_f64(),
        "max_step_ms": max.map_or(json!(0), |m| json!(m)),
        "steps_over_50ms": changes.iter().filter(|s| abs(s) > 50.0).cloned().collect::<Vec<_>>(),
        "valid_pairs": changes.len(),
        "samples": samples,
    });
    std::fs::write(destination, crate::cli_front::py_json_indent(&result) + "\n")?;
    Ok(result)
}

fn without_samples(v: &Value) -> Value {
    let mut v = v.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("samples");
    }
    v
}

/// `vibeos-cli host-clock [--seconds N] [--fix-wsl]`: measure wall-clock steps independently
/// of what the time services report about themselves (host_clock.py).
pub fn host_clock(repo: &Path, args: &Value) -> Result<u8> {
    let mut run = Run::new("host-clock", "host")?;
    let seconds = args["seconds"].as_i64().unwrap_or(65);
    let dir = run.dir.clone();
    let attempt = |run: &mut Run| -> Result<Stage> {
        if !(1..=3600).contains(&seconds) {
            return Err(Error::new("--seconds must be between 1 and 3600"));
        }
        let before = clock_environment()?;
        run.extra["before"] = before.clone();
        if args["fix_wsl"] == true {
            let release = before["release"].as_str().unwrap_or("").to_lowercase();
            if !release.contains("microsoft") || before["hyperv_implicit"] != "Y" {
                return Err(Error::new("Refusing NTP change: active Hyper-V implicit sync is required"));
            }
            // Scope the repair to the documented conflict: never disable time sync on a
            // native host, nor claim Windows NTP was fixed.
            let result = command_output(&["sudo", "-n", "systemctl", "disable", "--now",
                                          "systemd-timesyncd.service"])?;
            run.extra["repair"] = result.clone();
            if result["exit"] != 0 {
                return Err(Error::new(format!("Could not disable competing WSL NTP: {}",
                    result["stderr"].as_str().unwrap_or(""))));
            }
            println!("[host-clock] WSL NTP disabled; Hyper-V remains the time source. \
                      Recording 10s of settling, then the requested observation.");
            run.extra["settling"] = without_samples(&clock_probe(10.0, &dir.join("settling.json"))?);
        }
        println!("[host-clock] measuring wall vs monotonic for {seconds}s; evidence: {}", dir.display());
        let measured = clock_probe(seconds as f64, &dir.join("samples.json"))?;
        run.extra["measurement"] = without_samples(&measured);
        run.extra["after"] = clock_environment()?;
        let failed = measured["steps_over_50ms"].as_array().is_some_and(|a| !a.is_empty())
            || measured["valid_pairs"].as_u64().unwrap_or(0) < 2;
        Ok(Stage::new(
            "clock",
            if failed { "fail" } else { "ok" },
            format!("largest wall-clock step {:.3}ms over {:.1}s",
                    measured["max_step_ms"].as_f64().unwrap_or(0.0),
                    measured["duration_seconds"].as_f64().unwrap_or(0.0)),
        ))
    };
    let stage = attempt(&mut run).unwrap_or_else(|e| Stage::new("clock", "fail", e.message));
    run.add(stage);
    run.finalize(repo)
}

/// The two host callbacks the native RR coordinator makes (rrcmd.py's `_execute` and
/// `_display`).
struct RrHost;

impl crate::callback::Host for RrHost {
    fn call(&mut self, operation: &str, a: Value) -> Result<Value> {
        match operation {
            "print" => {
                let text = a["text"].as_str().unwrap_or("");
                if a["stderr"] == true {
                    eprintln!("{text}");
                } else {
                    println!("{text}");
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                }
                Ok(Value::Null)
            }
            // A child under its own `rr-command` run, its output replayed afterwards.
            "rr_execute" => {
                let cwd = PathBuf::from(a["cwd"].as_str().unwrap_or("."));
                let mut run = Run::new("rr-command", "all")?;
                let cp = run.command(&cwd, &json!({"argv": a["argv"], "cwd": cwd, "env": a["env"],
                                                   "stage": "rr-child"}))?;
                let rc = cp["returncode"].as_i64().unwrap_or(1);
                print!("{}", cp["stdout"].as_str().unwrap_or(""));
                eprint!("{}", cp["stderr"].as_str().unwrap_or(""));
                let mut s = Stage::new("rr-child", if rc == 0 { "ok" } else { "fail" }, "");
                s.exit = rc;
                run.add(s);
                run.finalize(&cwd)?;
                Ok(json!(rc))
            }
            other => Err(Error::new(format!("rr: unexpected host callback {other}"))),
        }
    }
}

/// `vibeos-cli rr <verb> ...` (rrcmd.py): the coordinator is native (rr_commands.rs); this
/// passes it the verb's options, the trace root and the environment.
pub fn rr(repo: &Path, args: &Value) -> Result<u8> {
    const NAMES: [&str; 17] = ["trace", "arch", "payload", "name", "smp", "build", "timeout",
        "shift", "sample", "gdb", "break_at", "keep", "apply", "near", "count", "at", "icount"];
    let mut options = serde_json::Map::new();
    for name in NAMES {
        if let Some(v) = args.get(name) {
            options.insert(name.into(), v.clone());
        }
    }
    let root = match text(args, "root") {
        Some(r) => PathBuf::from(r),
        None => std::env::var_os("VIBEOS_RR_ROOT")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("vibeos-rr")),
    };
    let env: std::collections::BTreeMap<String, String> = std::env::vars().collect();
    let request = json!({"repo": repo, "trace_root": root, "args": options, "env": env,
                         "verb": args["rr_verb"]});
    match crate::rr_commands::dispatch(&request, &mut RrHost) {
        Ok(rc) => Ok(rc.as_i64().unwrap_or(0).clamp(0, 255) as u8),
        Err(e) => {
            eprintln!("[rr] {}", e.message);
            Ok(2)
        }
    }
}

/// `vibeos-cli debug diff A B`: the normalized serial diff between two runs, surfacing
/// arch-unique lines.
fn debug_diff(repo: &Path, args: &Value) -> u8 {
    let serial_of = |id: &str| {
        let p = repo.join("qemu/runs").join(id).join("serial.log");
        match std::fs::read(&p) {
            Ok(b) if p.is_file() => String::from_utf8_lossy(&b).into_owned(),
            _ => {
                println!("no serial.log for run {id} at {}", p.display());
                String::new()
            }
        }
    };
    let (a, b) = (args["run_a"].as_str().unwrap_or(""), args["run_b"].as_str().unwrap_or(""));
    let (only_a, only_b) = crate::debugcmd::diff(&serial_of(a), &serial_of(b));
    for (id, only) in [(a, &only_a), (b, &only_b)] {
        println!("=== only in {id} ({}) ===", only.len());
        for line in only.iter().take(60) {
            println!("  {}", line.chars().take(160).collect::<String>());
        }
    }
    0
}

/// `vibeos-cli debug <verb> ...` (debugcmd.py): run the qemu/ shell tool the native plan
/// names for the verb. `start` pins the VM's owner to the session that outlives the CLI.
pub fn debug(repo: &Path, args: &Value) -> Result<u8> {
    let verb = args["verb"].as_str().unwrap_or("");
    if verb == "diff" {
        return Ok(debug_diff(repo, args));
    }
    let Some(tool) = crate::debugcmd::verb_tool(verb) else {
        println!("unknown debug verb: {verb}");
        return Ok(2);
    };
    let script = repo.join("qemu").join(tool);
    if !script.is_file() {
        println!("shell tool not found: {}", script.display());
        return Ok(127);
    }
    let mut cmd = Command::new("bash");
    cmd.arg(&script).args(strings(&args["rest"])).current_dir(repo);
    if verb == "start" && std::env::var("VIBEOS_QEMU_OWNER_PID").map_or(true, |v| v.is_empty()) {
        // SAFETY: getppid has no preconditions.
        let parent = unsafe { libc::getppid() } as i64;
        let owner = crate::debugcmd::session_owner(Path::new("/proc"), parent);
        cmd.env("VIBEOS_QEMU_OWNER_PID", owner.to_string());
    }
    let s = cmd.status()?;
    Ok(status(s).clamp(0, 255) as u8)
}
