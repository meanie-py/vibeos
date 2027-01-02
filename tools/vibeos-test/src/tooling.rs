//! Tooling check planning and parallel execution, with content receipts and full evidence.
use crate::{callback::Host, Error, Result};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    time::Instant,
};
use vibeos_build::{cli_artifacts as artifacts, tooling_receipts as receipts};
fn s<'a>(v: &'a Value, k: &str, d: &'a str) -> &'a str {
    v[k].as_str().unwrap_or(d)
}
fn policy() -> Value {
    serde_json::from_str(include_str!("tooling_checks.json")).unwrap()
}
pub fn plan(repo: &Path, a: &Value) -> Result<Value> {
    let p = policy();
    let python = s(a, "python", "python3");
    let bin = Path::new(python).parent().unwrap_or(Path::new("."));
    let ruff = bin.join("ruff").to_string_lossy().into_owned();
    let pyright = bin.join("pyright").to_string_lossy().into_owned();
    let mut checks = vec![];
    let tools = {
        let mut v = std::fs::read_dir(repo.join("tools"))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|s| s == "py"))
            .map(|p| p.strip_prefix(repo).unwrap().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        v.sort();
        v
    };
    for (prefix, flags) in [("ruff", vec!["check"]), ("fmt", vec!["format", "--check"])] {
        for root in p["_RUFF_ROOTS"].as_array().unwrap() {
            let root = root.as_str().unwrap();
            let mut cmd = vec![ruff.clone()];
            cmd.extend(flags.iter().map(|s| s.to_string()));
            cmd.push(root.into());
            checks.push(json!({"label":format!("{prefix}:{root}"),"receipt_scope":"tools-v1","cmd":cmd}));
        }
        let mut cmd = vec![ruff.clone()];
        cmd.extend(flags.iter().map(|s| s.to_string()));
        cmd.extend(tools.clone());
        checks.push(json!({"label":format!("{prefix}:tools/*.py"),"receipt_scope":"tools-v1","cmd":cmd}));
    }
    if a["no_types"] != true {
        // Its wrapper otherwise asks pypi.org for the newest version, on every run, to print
        // an upgrade notice; the version here is pinned.
        for root in p["_PYRIGHT_ROOTS"].as_array().unwrap() {
            checks.push(json!({"label":format!("pyright:{}",root.as_str().unwrap()),"cmd":["env","PYRIGHT_PYTHON_IGNORE_WARNINGS=1",pyright,"--pythonpath",python,root]}));
        }
    }
    checks.push(json!({"label":"generated:ddk_enum_constants","cmd":[python,"tools/rustconv/gen_enum_constants.py","--check"]}));
    // The width a parallel check asks the broker for: check-tooling's job count, capped
    // at 8 as the old fixed `-n` was. The broker clamps it to what a lane may hold.
    let wide = a["jobs"].as_u64().unwrap_or(1).clamp(1, 8);
    if a["no_tests"] != true {
        for name in ["bench", "test", "build", "codegen", "lint"] {
            let dir = format!("tools/vibeos-{name}/Cargo.toml");
            let target = match name {
                "test" | "build" => ".cache/vibeos-build/target".to_string(),
                "lint" => ".cache/vibeos-lint/test-target".to_string(),
                // NOT tools/codegen's target dir: pytest calls tools/codegen in parallel with
                // this, and a `cargo test` that re-uplifts target/debug/vibeos-codegen unlinks
                // it under a caller about to exec it (gate 280's ENOENT, 2026-12-06).
                "codegen" => ".cache/vibeos-codegen/test-target".to_string(),
                _ => format!(".cache/vibeos-{name}/target"),
            };
            let mut cmd = vec![
                "cargo".into(),
                "test".into(),
                "--offline".into(),
                "--locked".into(),
            ];
            // Every check holds as many broker slots as it runs workers (host-jobs
            // --cpus), and learns the width it was granted through @HOST_JOB_CPUS@.
            let cpus = if matches!(name, "bench" | "test" | "build") {
                cmd.extend(["--jobs".into(), "1".into()]);
                1
            } else {
                cmd.extend(["--jobs".into(), "@HOST_JOB_CPUS@".into()]);
                wide
            };
            cmd.extend(["--manifest-path".into(), dir, "--target-dir".into(), target]);
            if matches!(name, "bench" | "test" | "build") {
                cmd.extend(["--".into(), "--test-threads=1".into()]);
            }
            // cargo cannot take slots later, but one slot does for them too: 3 and 11 s
            // (2026-12-28). Asking for four had slots kept free for them.
            let least = cpus.min(2);
            checks.push(json!({"label":format!("rust:vibeos-{name}"),"cmd":cmd,"cpus":cpus,"least":least}));
        }
        // Shipped escape-hatch flavors no default build compiles. The gate's builds are
        // its only type checking, so a flavor behind an opt-in rots unseen: one carried 32
        // type errors until a by-hand cargo check found them (2026-12-13). One check runs every row
        // in sequence: the rows share a target dir (865M for all of them), so separate
        // checks would only queue on cargo's lock while each held a broker slot. ~100 s
        // cold, ~10 s unchanged; a failure names its row.
        let mut script = String::from("set -e\n");
        for (package, target, features) in ESCAPE_HATCH_FLAVORS {
            let feats = if features.is_empty() {
                String::new()
            } else {
                format!(" --features {features}")
            };
            script.push_str(&format!(
                "echo '== flavor {package} {target} [{features}]'\n\
                 cargo check --offline --release --manifest-path sdk/lib/rust/Cargo.toml \
                 -p {package} --target {target}{feats} \
                 --target-dir .cache/vibeos-lint/flavor-target\n"
            ));
        }
        checks.push(json!({"label":"rust:escape-hatch-flavors","cmd":["bash","-c",script]}));
        // Host-only. Name the compile-fail target explicitly so removing it
        // cannot leave a green run of just the descriptor unit tests.
        checks.push(json!({"label":"rust:kernel-safety","cmd":[
            "cargo","test","--offline","--locked","--jobs","1",
            "--manifest-path","sdk/lib/rust/Cargo.toml","-p","kernel-safety",
            "--target-dir",".cache/kernel-safety/test-target",
            "--lib","--test","misuse","--","--test-threads=1"]}));
        checks.push(json!({"label":"rust:kernel-safety-loom","cmd":[
            "cargo","test","--offline","--locked","--jobs","1","--lib",
            "--manifest-path","sdk/lib/rust/Cargo.toml","-p","kernel-safety-loom",
            "--target-dir",".cache/kernel-safety/loom-target","--","--test-threads=1"]}));
        // The panic texts panic-common matches, against the pinned toolchain's own.
        checks.push(json!({"label":"rust:panic-messages","cmd":[
            "cargo","test","--offline","--locked","--jobs","1",
            "--manifest-path","sdk/lib/rust/Cargo.toml","-p","panic-common","--features","raw",
            "--target-dir",".cache/panic-common/test-target",
            "--test","pointer_messages"]}));
        // Sense data comes from the device, and no virtual disk sends the descriptor format, so
        // no boot reaches most of this.
        checks.push(json!({"label":"rust:scsi-sense","cmd":[
            "cargo","test","--offline","--locked","--jobs","1","--lib",
            "--manifest-path","sdk/lib/rust/Cargo.toml","-p","scsi-sense",
            "--target-dir",".cache/scsi-sense/test-target"]}));
        // The kernel's run lists with a pool that runs dry: no boot gets there on purpose.
        checks.push(json!({"label":"rust:fsrtl-mcb","cmd":[
            "cargo","test","--offline","--locked","--jobs","1","--lib",
            "--manifest-path","sdk/lib/rust/Cargo.toml","-p","fsrtl-mcb-test",
            "--target-dir",".cache/fsrtl-mcb/test-target"]}));
        // GIF's fixed colours, temporary file names, text cut into blocks at every position: no boot looks at them.
        for name in ["gdiplus-halftone-test", "riched20-blocks-test", "safe-save"] {
            checks.push(json!({"label":format!("rust:{name}"),"cmd":[
                "cargo","test","--offline","--locked","--jobs","1","--lib",
                "--manifest-path","sdk/lib/rust/Cargo.toml","-p",name,
                "--target-dir",format!(".cache/{name}/test-target")]}));
        }
        // xHCI's commands to start a pipe's packet count again: QEMU does not check the count.
        checks.push(json!({"label":"rust:usbxhci-pipe","cmd":[
            "cargo","test","--offline","--locked","--jobs","1","--lib",
            "--manifest-path","sdk/lib/rust/Cargo.toml","-p","usbxhci-pipe-test",
            "--target-dir",".cache/usbxhci-pipe/test-target"]}));
        // Export tables that don't fit their file: a boot only loads good DLLs.
        checks.push(json!({"label":"rust:dbghelp-exports","cmd":[
            "cargo","test","--offline","--locked","--jobs","1","--lib",
            "--manifest-path","sdk/lib/rust/Cargo.toml","-p","dbghelp-exports-test",
            "--target-dir",".cache/dbghelp-exports/test-target"]}));
        // Damaged cabinets: every gate installs from a good CD.
        checks.push(json!({"label":"rust:setup-cab","cmd":[
            "cargo","test","--offline","--locked","--jobs","1","--test","unpack",
            "--manifest-path","sdk/lib/rust/Cargo.toml","-p","setup-cab",
            "--target-dir",".cache/setup-cab/test-target"]}));
        // The misuse test invokes rustc and stays on stable. Run the host
        // models twice, with independent reports and no inherited overrides.
        // The pinned Miri defaults to Stacked Borrows. Recheck on pin bumps.
        let pin = std::fs::read_to_string(repo.join(".rust-miri"))
            .map_err(|e| Error::new(format!("reading .rust-miri for check-tooling: {e}")))?;
        for (model, flags) in [("stacked", ""), ("tree", "-Zmiri-tree-borrows")] {
            checks.push(json!({
                "label":format!("rust:kernel-safety-miri-{model}"),
                "cmd":["env","-u","MIRI","-u","MIRI_SYSROOT","CARGO_NET_OFFLINE=true",
                    format!("MIRIFLAGS={flags}"),"rustup","run",pin.trim(),"cargo","miri",
                    "test","--offline","--locked","--jobs","1","--lib",
                    "--manifest-path","sdk/lib/rust/Cargo.toml","-p","kernel-safety",
                    "--target-dir",format!(".cache/kernel-safety/miri-{model}"),
                    "--","--test-threads=1"]
            }));
        }
        // The ordinary test above always exercises the concrete resource
        // models. Explicit opt-in adds symbolic verification with Kani's
        // separate toolchain. A missing verifier must fail the stage.
        // Let Kani discover the full library. A fixed --harness list silently
        // skipped newly added proofs, even with the stage enabled.
        if a["kani"] == true {
            checks.push(json!({"label":"rust:kernel-safety-kani","cmd":[
                "env","CARGO_NET_OFFLINE=true","cargo","kani","--lib",
                "--manifest-path","sdk/lib/rust/Cargo.toml","-p","kernel-safety",
                "--target-dir",repo.join(".cache/kernel-safety/kani-target"),
                "--output-format","terse"]}));
        }
        // The wall-clock budget helper every waiting test goes through
        // (`wall_clock_test_asserts`): its re-measure-once contract is tested here.
        checks.push(json!({"label":"rust:test-budget","cmd":[
            "cargo","test","--offline","--locked","--manifest-path","tools/test-budget/Cargo.toml",
            "--target-dir",".cache/test-budget/target"]}));
        for suite in p["_PYTEST_SUITES"].as_array().unwrap() {
            let pkg = suite[0].as_str().unwrap();
            let pp = suite[1].as_str().unwrap();
            let target = suite[2].as_str().unwrap();
            let label = if pkg == "." {
                target.to_owned()
            } else {
                format!("{pkg}/{target}")
            };
            let mut cmd: Vec<String> = vec![
                python.into(),
                "-m".into(),
                "pytest".into(),
                target.into(),
                "-q".into(),
                // pytest-timeout with a re-measure at expiry (tools/pytest_plugins/host_budget.py):
                // the flat 300s failed real-compile tests on load alone, three runs in a day.
                "-p".into(),
                "host_budget".into(),
            ];
            let mut cpus = 1;
            let mut least = None;
            let mut grow = false;
            // The xdist suites. tests/qemu/cli and test_scanner_controls were measured
            // 2026-12-06 at load 50-99, serial then -n 8 back to back: 860 s -> 103 s and
            // 301 s -> 65 s, with the same pass/fail set both ways (no parallel-unsafe test).
            if matches!(
                target,
                "tools/test_build_invalidation.py"
                    | "tests/qemu/cli"
                    | "tools/test_scanner_controls.py"
            ) || (pkg == "tools/rustconv" && target == "tests")
            {
                cmd.extend(["-n".into(), "@HOST_JOB_CPUS@".into()]);
                // One started narrow adds a worker per slot it gains (host_grow.py). The small
                // chunk leaves tests for them: xdist hands out a quarter of the suite at once.
                cmd.extend(["-p", "host_grow", "--maxschedchunk", "4"].map(String::from));
                // Two of them mostly wait for the programs they start: 25% and 27% of their
                // eight slots were busy (2026-12-28), the other two used 52% and 71%.
                let mostly_waits = target == "tests" || target == "tools/test_build_invalidation.py";
                cpus = if mostly_waits { wide.min(4) } else { wide };
                least = Some(cpus.min(2));
                grow = true;
            } else if target == "tools/test_lint_findings_cache.py" {
                // One pytest case drives four whole-tree binary passes. The
                // native Rayon worker pool follows the broker grant directly.
                cpus = wide.min(3);
            }
            if target == "tests/qemu/cli" {
                // Its tests wait for about half their time (timers, sockets, fake VMs).
                cmd.push("--workers-per-slot=2".into());
                cmd.push("--ignore=tests/qemu/cli/test_portlease.py".into());
            }
            checks.push(json!({"label":format!("pytest:{label}"),"receipt_scope":"tools-v1","cmd":cmd,"cwd":repo.join(pkg),"env_pp":pp,"cpus":cpus,"least":least,"grow":grow}));
        }
    }
    let mut skipped = vec![];
    if a["skip_generated"] == true {
        checks.retain(|c| {
            let skip = receipts::GENERATED_INPUT_CHECKS.contains(&s(c, "label", ""));
            if skip {
                skipped.push(c["label"].clone());
            }
            !skip
        });
    }
    // Through the broker, at each check's width: check-tooling's processes are real load
    // (two full vibeos-lint runs at 400% and 255%, pyright, cargo test builds, xdist
    // workers), and while they ran unbrokered the broker showed 3/18 slots busy at load
    // 86 and held 46 builds back (control-plane, 2026-12-06). host-status lists them.
    // Wrapped here, from the checkout doing the planning: `check` runs the argv it is
    // given, against whatever repo (a test's scratch tree has no broker source).
    let broker = vibeos_build::cargo_orchestrate::ensure_host_jobs(repo)?;
    // `M-N` where a check can start on fewer: one that asks for all of its eight or none has the
    // broker keep slots free for it. In 34 of 403 samples with a queue three or more stood
    // idle that way (2026-12-28).
    for c in &mut checks {
        let cpus = c["cpus"].as_u64().unwrap_or(1).max(1);
        let least = c["least"].as_u64().unwrap_or(cpus).clamp(1, cpus);
        let width = if least < cpus { format!("{least}-{cpus}") } else { cpus.to_string() };
        let mut wrapped = vec![
            json!(broker),
            json!("--kind"),
            json!("lint"),
            json!("--cpus"),
            json!(width),
        ];
        if c["grow"] == true {
            wrapped.push(json!("--grow"));
        }
        wrapped.push(json!("--"));
        wrapped.extend(c["cmd"].as_array().ok_or("invalid tooling argv")?.iter().cloned());
        c["cmd"] = json!(wrapped);
    }
    Ok(json!({"checks":checks,"skipped":skipped}))
}

#[test]
fn tooling_schedules_both_miri_models_by_default() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let pin = std::fs::read_to_string(repo.join(".rust-miri")).unwrap();
    let checks = plan(&repo, &json!({})).unwrap();
    assert!(checks["checks"].as_array().unwrap().iter().any(|c| {
        c["label"] == "rust:kernel-safety-loom"
            && c["cmd"].as_array().unwrap().iter().any(|arg| arg == "kernel-safety-loom")
    }));
    for (model, flags) in [
        ("stacked", "MIRIFLAGS="),
        ("tree", "MIRIFLAGS=-Zmiri-tree-borrows"),
    ] {
        let label = format!("rust:kernel-safety-miri-{model}");
        let check = checks["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["label"] == label)
            .expect("missing Miri stage");
        let cmd = check["cmd"].as_array().unwrap();
        for arg in [
            pin.trim(),
            "miri",
            flags,
            "kernel-safety",
            "--lib",
            "--offline",
        ] {
            assert!(cmd.iter().any(|v| v == arg), "{label} missing {arg}");
        }
        assert!(!cmd.iter().any(|v| v == "misuse"));
    }
    let skipped = plan(&repo, &json!({"no_tests":true})).unwrap();
    assert!(!skipped["checks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| s(c, "label", "").starts_with("rust:kernel-safety")));
}

#[test]
fn kani_discovers_all_kernel_safety_proofs_when_enabled() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let checks = plan(&repo, &json!({"kani":true})).unwrap();
    let cmd = checks["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["label"] == "rust:kernel-safety-kani")
        .expect("missing Kani stage")["cmd"]
        .as_array()
        .unwrap();
    for arg in ["kani", "--lib", "kernel-safety"] {
        assert!(cmd.iter().any(|v| v == arg), "missing {arg}");
    }
    assert!(!cmd.iter().any(|v| v == "--harness" || v == "--exact"));
}

/// (package, target, features): flavors that ship behind an escape hatch and that no
/// default build compiles, type-checked by check-tooling so they cannot rot unseen.
///
/// Audited 2026-12-13 against every `vibeos-cli build` flag and every `VIBEOS_*` env a
/// build script reads. Opt-ins that change no Rust compilation need no row: `--ata-stack`
/// and `--up-kernel` (registry/boot data; their drivers build either way),
/// `VIBEOS_ARM64_TRAP_DEBUG`, `VIBEOS_LAYOUT_CANARY` and cswitchdep's asm define (asm
/// defines and link order only).
pub const ESCAPE_HATCH_FLAVORS: &[(&str, &str, &str)] = &[
    // `--lockdep` / `--cswitchdep` (VIBEOS_LOCKDEP / VIBEOS_CSWITCHDEP -> the ntoskrnl /
    // ntkrnlmp cells' build.rs). cswitchdep implies lockdep; each arch gets UP lockdep
    // and MP cswitchdep. The lockdep feature had silently stopped reaching ex-rust's
    // pushlock (2026-07-09 to 2026-12-13): a check compiles what a feature reaches, so
    // these rows catch rot in the gated code, not a feature that reaches too little.
    ("kernel-rust", "x86_64-pc-windows-gnu", "lockdep"),
    ("kernel-rust", "x86_64-pc-windows-gnu", "smp,cswitchdep"),
    ("kernel-rust", "aarch64-pc-windows-gnullvm", "lockdep"),
    (
        "kernel-rust",
        "aarch64-pc-windows-gnullvm",
        "smp,cswitchdep",
    ),
];

/// The trial for one check, its command traced, and its environment as short hashes: enough to
/// see which variable made two runs differ.
type Started = (crate::tooling_trace::Trial, Vec<String>, BTreeMap<String, String>);
fn start_trial(root: &Path, repo: &Path, label: &str, a: &Value, args: &Value) -> Result<Started> {
    let argv: Vec<String> = serde_json::from_value(args["argv"].clone())?;
    let env: BTreeMap<String, String> = match [&args["env"], &a["environment"]].into_iter().find(|e| e.is_object()) {
        Some(e) => serde_json::from_value(e.clone())?,
        None => std::env::vars().collect(),
    };
    let (t, traced) = crate::tooling_trace::Trial::planned(root, repo, label, &argv, s(args, "cwd", ""), &env)?;
    let env = crate::tooling_trace::given(label, &env);
    Ok((t, traced, env.into_iter().map(|(k, v)| (k, crate::tooling_trace::short(&v))).collect()))
}

/// A check's own temp folder: its TMPDIR, and a pytest run's `--basetemp`. Removed when dropped.
/// Tests of ours that forget theirs left ~50,000 folders in /tmp by 2026-12-25. Some tests copy a source tree and make
/// the copy read-only, and a plain removal stops at the first such folder and says nothing: 1,668
/// folders of 18 GB were left in /tmp that way (2026-12-23).
///
/// `watcher` removes it when this process ends without doing so: a stopped or killed run left up
/// to 8 GB each time, 158 folders of 60 GB by 2026-12-25.
struct BaseTemp {
    dir: Option<tempfile::TempDir>,
    watcher: std::process::Child,
}
impl BaseTemp {
    fn new() -> Result<Self> {
        let dir = tempfile::Builder::new().prefix("pytest-tooling-").tempdir()?;
        let watcher = watch(dir.path())?;
        Ok(Self { dir: Some(dir), watcher })
    }
    fn run(&self) -> PathBuf {
        self.dir.as_ref().expect("closed only by value").path().join("run")
    }
    /// The check's TMPDIR. A short name: tests make sockets below it, whose paths end at 107 bytes.
    fn tmp(&self) -> Result<PathBuf> {
        let tmp = self.dir.as_ref().expect("closed only by value").path().join("t");
        std::fs::create_dir_all(&tmp)?;
        Ok(tmp)
    }
    /// Removes it, or says why that failed.
    fn close(mut self) -> std::io::Result<()> {
        self.dir.take().map_or(Ok(()), remove)
    }
}
impl Drop for BaseTemp {
    fn drop(&mut self) {
        if let Some(t) = self.dir.take() {
            let at = t.path().to_owned();
            if let Err(e) = remove(t) {
                eprintln!("WARNING: check-tooling left {} behind: {e}", at.display());
            }
        }
        // Stopped before its pipe closes, so it never acts on a folder this process still had.
        let _ = self.watcher.kill();
        let _ = self.watcher.wait();
    }
}
/// A process that removes `dir` once this one is gone, however it ended: its end closes the
/// pipe. In a session of its own, so what stops the run's process group leaves it. The tests
/// may outlive the run for a moment and write on, hence the repeats. Only folders are made
/// writable: a file in there can be a hard link to one outside, whose mode would change with it.
fn watch(dir: &Path) -> std::io::Result<std::process::Child> {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    const REMOVE: &str = r#"
        read -r _
        n=0
        while [ -e "$1" ] && [ $n -lt 60 ]; do
            find "$1" -type d -exec chmod u+rwx {} +; rm -rf -- "$1"
            sleep 1; n=$((n + 1))
        done"#;
    let mut c = Command::new("sh");
    c.args(["-c", REMOVE, "pytest-tooling-watcher"]).arg(dir).current_dir("/");
    c.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    // SAFETY: setsid is async-signal-safe and touches only the child.
    unsafe {
        c.pre_exec(|| if libc::setsid() < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) });
    }
    c.spawn()
}
fn remove(t: tempfile::TempDir) -> std::io::Result<()> {
    writable(t.path())?;
    t.close()
}
/// Gives the owner access to every folder under `dir`. Links are left alone, not followed: tests
/// make some that point outside.
pub(crate) fn writable(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::symlink_metadata(dir)?.permissions().mode();
    if mode & 0o700 != 0o700 {
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode | 0o700))?;
    }
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        if e.file_type()?.is_dir() {
            writable(&e.path())?;
        }
    }
    Ok(())
}

/// What `check` runs for the planned check `a`, and the temp folder made for it.
fn prepared(repo: &Path, a: &Value) -> Result<(Value, Option<BaseTemp>)> {
    let label = s(a, "label", "");
    let mut cmd = a["cmd"].clone();
    // A traced check keeps its environment: the receipt it may be skipped on holds its TMPDIR.
    let temp = if crate::tooling_trace::traced(label) { None } else { Some(BaseTemp::new()?) };
    if let Some(t) = temp.as_ref().filter(|_| label.starts_with("pytest:")) {
        cmd.as_array_mut()
            .ok_or("invalid tooling argv")?
            .extend([json!("--basetemp"), json!(t.run())]);
    }
    let mut args = a.clone();
    args["argv"] = cmd;
    args["repo"] = json!(repo);
    args["cwd"] = a.get("cwd").cloned().unwrap_or(json!(repo));
    args["stage"] = json!(label);
    let pp = a["env_pp"].as_str();
    if pp.is_some() || temp.is_some() {
        let mut env: BTreeMap<String, String> = serde_json::from_value(
            a.get("environment")
                .cloned()
                .unwrap_or_else(|| json!(std::env::vars().collect::<BTreeMap<_, _>>())),
        )?;
        if let Some(pp) = pp {
            env.insert(
                "PYTHONPATH".into(),
                format!(
                    "{}:{}",
                    repo.join(pp).display(),
                    repo.join("tools/pytest_plugins").display()
                ),
            );
        }
        if let Some(t) = &temp {
            env.insert("TMPDIR".into(), t.tmp()?.display().to_string());
        }
        args["env"] = json!(env);
    }
    Ok((args, temp))
}

pub fn check(repo: &Path, a: &Value) -> Result<Value> {
    let label = s(a, "label", "");
    let (mut args, temp) = prepared(repo, a)?;
    // The check runs traced, unless this lane may skip it on a receipt (tooling_trace.rs).
    // A fault of the trial's own never fails the check: it is said in the output instead.
    let mut trial = None;
    let mut fault = None;
    if let Some(root) = a["trace_root"].as_str().filter(|_| crate::tooling_trace::traced(label)) {
        match start_trial(Path::new(root), repo, label, a, &args) {
            Ok((t, ..)) if t.skips().is_some() => {
                let said = t.skips().unwrap_or_default();
                t.skipped()?;
                return Ok(json!({"returncode":0,"result":[label, true, said],"skipped":said}));
            }
            Ok((t, argv, env)) => {
                args["argv"] = json!(argv);
                trial = Some((t, Instant::now(), env));
            }
            Err(e) => fault = Some(e.to_string()),
        }
    }
    let mut out = artifacts::command(&args)?;
    if let Some((t, at, env)) = trial {
        match t.end(out["returncode"] == 0, at.elapsed().as_secs_f64(), json!({"env":env})) {
            Ok(said) => fault = said,
            Err(e) => fault = Some(e.to_string()),
        }
    }
    if let Some(why) = fault {
        out["stderr"] = json!(format!("{}\ntraced receipt: {why}", s(&out, "stderr", "")));
    }
    let mut output = format!("{}{}", s(&out, "stdout", ""), s(&out, "stderr", ""))
        .trim()
        .to_owned();
    if label.starts_with("rust:kernel-safety-miri-") && out["returncode"] != 0 {
        output.push_str("\nFor a missing Miri toolchain or sysroot, see docs/engineering/kernel-safety-design.md#host-checks.");
    }
    out["result"] = json!([label, out["returncode"] == 0, output]);
    if let Some(t) = temp {
        let at = t.run();
        if let Err(e) = t.close() {
            out["left_behind"] = json!(format!("{} was not removed: {e}", at.display()));
        }
    }
    Ok(out)
}
fn log(dir: &Path, header: &str, text: &str) -> Result<()> {
    artifacts::dispatch(
        dir,
        &json!({"op":"cli_artifacts_log","kwargs":{"dir":dir,"header":header,"text":text}}),
    )?;
    Ok(())
}
fn snapshot(repo: &Path, host: &mut dyn Host) -> Result<Value> {
    let (source, tools_scope) = receipts::source_scopes(repo)?;
    snapshot_of(repo, host, source, tools_scope)
}
fn snapshot_of(repo: &Path, host: &mut dyn Host, source: String, tools_scope: String) -> Result<Value> {
    let runtime = host.call("tooling_runtime", json!({"repo":repo}))?;
    Ok(json!({"source":source,"tools_scope":tools_scope,"runtime":runtime}))
}

/// A stale generated receipt can require a live rerun. Provision for those
/// consumers up front too, outside each pytest invocation's timeout.
fn helper_needs(checks: &[Value], lookups: &[Value]) -> (bool, bool) {
    let mut lint = false;
    let mut generator = false;
    for (check, hit) in checks.iter().zip(lookups) {
        let label = s(check, "label", "");
        if !label.starts_with("pytest:")
            || (hit["result"].is_array() && !receipts::GENERATED_INPUT_CHECKS.contains(&label))
        {
            continue;
        }
        generator = true;
        lint |= matches!(
            label,
            "pytest:tools/test_lint_facts.py"
                | "pytest:tools/test_gate_source_partitions.py"
                | "pytest:tools/test_scanner_controls.py"
                | "pytest:tools/test_lint_findings_cache.py"
                | "pytest:tools/test_vendored.py"
        );
    }
    (lint, generator)
}

/// One worker per Cargo target directory. Keep the individual broker calls,
/// results and output order, but never hold a slot waiting for our own Cargo.
fn check_batches(repo: &Path, checks: &[Value], times: &Times) -> Result<Vec<Vec<usize>>> {
    let mut by_target = BTreeMap::new();
    let mut batches: Vec<Vec<usize>> = vec![];
    for (i, check) in checks.iter().enumerate() {
        let target = check["cmd"].as_array().and_then(|args| {
            args.windows(2)
                .find(|pair| pair[0] == "--target-dir")
                .and_then(|pair| pair[1].as_str())
        });
        let index = if let Some(target) = target {
            let cwd = check["cwd"].as_str().map(Path::new).unwrap_or(repo);
            let path = vibeos_build::artifact_fs::resolve(&cwd.join(target))?;
            *by_target.entry(path).or_insert(batches.len())
        } else {
            batches.len()
        };
        if index == batches.len() {
            batches.push(vec![]);
        }
        batches[index].push(i);
    }
    // The long ones first, or the run ends on one that a worker only reached after the short
    // ones: two of the five longest stood at places 123 and 130 of 136 (2026-12-24). One that
    // nobody has timed goes ahead of them all, once. The result collector restores plan order
    // independently of the worker schedule.
    let seconds = |batch: &Vec<usize>| -> f64 {
        batch.iter().map(|&i| usual(times, s(&checks[i], "label", "")).unwrap_or(f64::INFINITY)).sum()
    };
    batches.sort_by(|a, b| seconds(b).total_cmp(&seconds(a)));
    Ok(batches)
}

/// The last seconds that each check took when it ran and passed, newest last, waiting for a
/// slot included. Only the order of the checks comes from it, never whether one runs.
type Times = BTreeMap<String, Vec<f64>>;
const TIMES_KEPT: usize = 9;

/// Beside the receipts, so all worktrees of the clone share it.
fn times_file(repo: &Path) -> Result<PathBuf> {
    Ok(receipts::root(repo)?.join("check-times"))
}

/// No file, or one that does not read, is no times: the checks then start in plan order.
fn read_times(repo: &Path) -> Times {
    let text = times_file(repo).ok().and_then(|p| std::fs::read(p).ok());
    text.and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
}

/// The median of what `label` took lately.
fn usual(times: &Times, label: &str) -> Option<f64> {
    let mut v = times.get(label)?.clone();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied()
}

/// Adds this run's checks. Two runs that end together can lose one's times, which costs
/// nothing but a sample; the file itself is always whole.
fn keep_times(repo: &Path, stages: &[Value]) -> Result<()> {
    let mut times = read_times(repo);
    for st in stages.iter().filter(|st| st["detail"] == "executed" && st["status"] == "ok") {
        let (Some(label), Some(seconds)) = (st["name"].as_str(), st["seconds"].as_f64()) else { continue };
        let kept = times.entry(label.into()).or_default();
        kept.push(seconds);
        let old = kept.len().saturating_sub(TIMES_KEPT);
        kept.drain(..old);
    }
    let path = times_file(repo)?;
    let dir = path.parent().unwrap();
    std::fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut tmp, &times).map_err(|e| Error::new(e.to_string()))?;
    tmp.persist(path).map_err(|e| Error::new(e.to_string()))?;
    Ok(())
}

#[test]
fn checks_start_longest_first_by_what_they_took_lately() {
    let t = tempfile::tempdir().unwrap();
    let repo = t.path();
    assert!(std::process::Command::new("git").args(["init", "-q"]).current_dir(repo).status().unwrap().success());
    let checks = [
        json!({"label":"short","cmd":["a"]}),
        json!({"label":"half","cmd":["cargo","--target-dir","t"]}),
        json!({"label":"long","cmd":["b"]}),
        json!({"label":"other half","cmd":["cargo","--target-dir","t"]}),
    ];
    let order = || check_batches(repo, &checks, &read_times(repo)).unwrap();
    assert_eq!(order(), [vec![0], vec![1, 3], vec![2]], "nothing timed: plan order");
    let run = |rows: &[(&str, f64, &str, &str)]| {
        let rows: Vec<Value> = rows.iter()
            .map(|(n, t, detail, status)| json!({"name":n,"seconds":t,"detail":detail,"status":status}))
            .collect();
        keep_times(repo, &rows).unwrap()
    };
    let ran = |n, t| (n, t, "executed", "ok");
    run(&[ran("short", 2.), ran("half", 60.), ran("other half", 60.)]);
    assert_eq!(order(), [vec![2], vec![1, 3], vec![0]], "one nobody timed comes first");
    // Neither a reused result nor a failed run says how long the check takes.
    run(&[ran("long", 100.), ("short", 900., "reused", "ok"), ("short", 900., "executed", "fail")]);
    assert_eq!(order(), [vec![1, 3], vec![2], vec![0]], "a batch counts as the sum of its checks");
    run(&[ran("half", 900.)]);
    run(&[ran("half", 60.)]);
    assert_eq!(usual(&read_times(repo), "half"), Some(60.), "one slow run does not move it");
    for _ in 0..TIMES_KEPT {
        run(&[ran("long", 300.)]);
    }
    assert_eq!(read_times(repo)["long"], [300.; TIMES_KEPT]);
    assert_eq!(order(), [vec![2], vec![1, 3], vec![0]], "the check got longer");
    std::fs::write(times_file(repo).unwrap(), "torn").unwrap();
    assert_eq!(order(), [vec![0], vec![1, 3], vec![2]]);
}

#[test]
fn wide_checks_start_on_fewer_slots_than_they_can_use() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let width = |jobs: u64, label: &str| {
        let plan = plan(&repo, &json!({"jobs":jobs})).unwrap();
        let check = plan["checks"].as_array().unwrap().iter().find(|c| c["label"] == label).unwrap().clone();
        let cmd: Vec<_> = check["cmd"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_owned()).collect();
        let at = cmd.iter().position(|a| a == "--cpus").unwrap();
        (cmd[at + 1].clone(), cmd[at + 2] == "--grow")
    };
    for (label, eight, one) in [
        ("rust:vibeos-lint", ("2-8", false), ("1", false)),
        ("rust:vibeos-test", ("1", false), ("1", false)),
        ("pytest:tests/qemu/cli", ("2-8", true), ("1", true)),
        ("pytest:tools/test_scanner_controls.py", ("2-8", true), ("1", true)),
        ("pytest:tools/test_build_invalidation.py", ("2-4", true), ("1", true)),
        ("pytest:tools/rustconv/tests", ("2-4", true), ("1", true)),
    ] {
        assert_eq!(width(8, label), (eight.0.to_owned(), eight.1), "{label}");
        assert_eq!(width(1, label), (one.0.to_owned(), one.1), "{label}");
    }
}

#[test]
fn binary_equivalence_uses_a_bounded_grant_without_xdist() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for jobs in [1, 8] {
        let plan = plan(&repo, &json!({"jobs":jobs})).unwrap();
        let checks = plan["checks"].as_array().unwrap();
        let check = checks.iter().find(|c| c["label"] == "pytest:tools/test_lint_findings_cache.py").unwrap();
        assert_eq!(check["cpus"], jobs.min(3));
        assert!(!check["cmd"].as_array().unwrap().iter().any(|arg| arg == "-n"));
    }
}

#[test]
fn cargo_batches_resolve_aliases_and_leave_other_jobs_independent() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    let checks = [
        json!({"cmd":["broker", "--", "cargo", "test", "--target-dir","target"]}),
        json!({"cmd":["cargo", "test", "--target-dir","elsewhere"]}),
        json!({"cmd":["cargo", "test", "--target-dir",repo.join("src/../target")]}),
        json!({"cmd":["ruff", "check"]}),
    ];
    assert_eq!(check_batches(repo, &checks, &Times::new()).unwrap(), vec![vec![0, 2], vec![1], vec![3]]);
}

#[test]
fn provision_helpers_only_for_real_or_revalidatable_consumers() {
    let checks = [
        json!({"label":"pytest:tools/test_lint_facts.py"}),
        json!({"label":"pytest:tools/test_case_patterns.py"}),
    ];
    let hit = json!({"result":["ok", true, ""]});
    let miss = Value::Null;
    assert_eq!(helper_needs(&checks, &[hit.clone(), hit.clone()]), (false, false));
    assert_eq!(helper_needs(&checks, &[hit.clone(), miss.clone()]), (false, true));
    assert_eq!(helper_needs(&checks, &[miss, hit.clone()]), (true, true));
    assert_eq!(
        helper_needs(&[json!({"label":"pytest:tools/rustconv/tests"})], &[hit]),
        (false, true)
    );
}

pub fn run(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let dir = PathBuf::from(s(a, "dir", ""));
    let plan = if a["checks"].is_array() {
        json!({"checks":a["checks"],"skipped":a.get("skipped").cloned().unwrap_or(json!([]))})
    } else {
        plan(repo, a)?
    };
    let checks = plan["checks"].as_array().unwrap();
    // An external C oracle is outside the source snapshot. Never reuse or
    // publish a receipt until its files are part of the input manifest.
    let cache = a["cache"] != false
        && a["environment"]["VIBEOS_C_ORACLE_ROOT"].is_null()
        && std::env::var_os("VIBEOS_C_ORACLE_ROOT").is_none();
    // What passes before the first check starts, by part. One run took 652 s to get there
    // and nothing said on what (20261222-004155).
    let mut startup = serde_json::Map::new();
    let mut since = std::time::Instant::now();
    let mut part = |name: &str| {
        startup.insert(name.into(), json!(since.elapsed().as_secs_f64()));
        since = std::time::Instant::now();
    };
    let mut session = if cache {
        let (source, tools_scope) = receipts::source_scopes(repo)?;
        part("hash_sources");
        let before = snapshot_of(repo, host, source, tools_scope)?;
        part("hash_toolchain");
        // Waits here for another check-tooling run with the same inputs.
        Some(receipts::Session::new(repo, before)?)
    } else {
        None
    };
    // Resolve each receipt once before starting expensive helper builds.
    let lookups = checks
        .iter()
        .map(|check| match &mut session {
            Some(session) => session.lookup(check),
            None => Ok(json!({"eligible":false})),
        })
        .collect::<Result<Vec<_>>>()?;
    part("receipts");
    let session = Mutex::new(session);
    let (lint, generator) = helper_needs(checks, &lookups);
    // Same for the native generator. A dozen pytest files shell out to tools/codegen under a
    // 120 s subprocess timeout, so the first run after a vibeos-codegen change paid its cold
    // compile inside some test's budget: three timeout reds on 2026-12-04, all 67 green warm.
    // A failed build fails here, loudly, instead of as a misleading test timeout.
    // It builds beside the linter: they share no target directory.
    let generator = generator
        .then(|| {
            std::process::Command::new("bash")
                .arg(repo.join("tools/codegen"))
                .arg("--help")
                .current_dir(repo)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .map_err(|e| Error::new(format!("check-tooling: cannot run tools/codegen: {e}")))
        })
        .transpose()?;
    // Provision once, before the parallel checks, outside individual test budgets.
    let linter = lint.then(|| host.call("tooling_provision_lint", json!({"repo":repo})));
    part("linter");
    if let Some(child) = generator {
        // Before the linter's own error: never leave a build running behind us.
        let out = child
            .wait_with_output()
            .map_err(|e| Error::new(format!("check-tooling: tools/codegen: {e}")))?;
        part("generator_after_linter");
        if !out.status.success() {
            return Err(Error::new(format!(
                "check-tooling: provisioning tools/codegen failed ({}):\n{}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            )));
        }
    }
    linter.transpose()?;
    let batches = check_batches(repo, checks, &read_times(repo))?;
    let next = AtomicUsize::new(0);
    let outputs = Mutex::new(vec![]);
    std::thread::scope(|scope| {
        for _ in 0..a["jobs"]
            .as_u64()
            .unwrap_or(1)
            .max(1)
            .min(batches.len().max(1) as u64)
        {
            let outputs = &outputs;
            let next = &next;
            let session = &session;
            let dir = &dir;
            let batches = &batches;
            let lookups = &lookups;
            scope.spawn(move || loop {
                let batch = next.fetch_add(1, Ordering::Relaxed);
                let Some(indices) = batches.get(batch) else { break };
                for &i in indices {
                    let r = execute(repo, a, dir, &checks[i], session, Some(&lookups[i]));
                    outputs.lock().unwrap().push((i, r));
                }
            });
        }
    });
    let mut outputs = outputs.into_inner().unwrap();
    outputs.sort_by_key(|(i, _)| *i);
    let mut rows = outputs
        .into_iter()
        .map(|(_, r)| r)
        .collect::<Result<Vec<_>>>()?;
    let mut receipt_error = None;
    if cache {
        let stale = session.lock().unwrap().as_mut().unwrap().stale()?;
        for label in stale.as_array().unwrap() {
            if let Some(i) = checks.iter().position(|c| c["label"] == *label) {
                rows[i] = execute(repo, a, &dir, &checks[i], &session, None)?;
                session
                    .lock()
                    .unwrap()
                    .as_mut()
                    .unwrap()
                    .mark_rerun(label.as_str().unwrap());
            }
        }
        let after = snapshot(repo, host)?;
        if let Err(e) = session.lock().unwrap().as_mut().unwrap().finish(&after) {
            receipt_error = Some(e.to_string())
        }
    }
    let hits = session
        .lock()
        .unwrap()
        .as_ref()
        .map(|s| s.hits().clone())
        .unwrap_or_default();
    let mut stages = vec![];
    let mut timings = vec![];
    let mut lines = String::new();
    let mut failed = vec![];
    let width = rows
        .iter()
        .map(|r| s(&r["stage"], "name", "").len())
        .max()
        .unwrap_or(1);
    for r in &rows {
        let st = &r["stage"];
        let label = s(st, "name", "");
        let warned = st["status"] == "warn";
        let ok = warned || st["status"] == "ok";
        lines.push_str(&format!(
            "  {} {label:width$}{}\n",
            if warned { "⚠" } else if ok { "✓" } else { "✗" },
            if warned || st["skipped"] == true { format!("  {}", s(st, "detail", "")) } else { String::new() }
        ));
        if !ok {
            failed.push((
                label.to_owned(),
                r["output"].as_str().unwrap_or("").to_owned(),
            ));
        }
        stages.push(st.clone());
        if let Some(t) = r.get("timing") {
            timings.push(t.clone())
        }
    }
    // An order that cannot be kept is no reason to fail a check.
    if let Err(e) = keep_times(repo, &stages) {
        lines.push_str(&format!("The checks' times were not kept, so their order is older: {e}\n"));
    }
    if let Some(error) = receipt_error {
        log(&dir, "receipt-validation", &error)?;
        failed.push(("receipt-validation".into(), error.clone()));
        stages.push(json!({"name":"receipt-validation","exit":1,"seconds":0.,"status":"fail","detail":error,"salient":[]}));
    }
    if !hits.is_empty() {
        lines.push_str(&format!(
            "Reused {}/{} tooling checks with matching inputs.\n",
            hits.len(),
            checks.len()
        ));
    }
    if failed.is_empty() {
        lines.push_str(&format!(
            "\nOK — all {} tooling checks passed.\n",
            checks.len()
        ));
    } else {
        lines.push_str(&format!(
            "\nFAIL — {}/{} checks failed:\n",
            failed.len(),
            checks.len()
        ));
        for (label, output) in &failed {
            lines.push_str(&format!(
                "\n=== {label} ===\n{}\n",
                output
                    .lines()
                    .rev()
                    .take(25)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }
    }
    Ok(
        json!({"code":if failed.is_empty(){0}else{1},"stages":stages,"command_timings":timings,"checks":{"total":rows.len(),"passed":rows.iter().filter(|r|r["stage"]["status"]!="fail").count(),"failed":rows.iter().filter(|r|r["stage"]["status"]=="fail").count(),"skipped":plan["skipped"],"reused":hits},"startup_seconds":startup,"output":lines}),
    )
}
fn execute(
    repo: &Path,
    a: &Value,
    dir: &Path,
    c: &Value,
    session: &Mutex<Option<receipts::Session>>,
    lookup: Option<&Value>,
) -> Result<Value> {
    let started = Instant::now();
    let label = s(c, "label", "");
    let revalidate = lookup.is_none();
    let lookup = lookup.unwrap_or(&Value::Null);
    let reused = lookup["result"].is_array();
    let out = if reused {
        log(
            dir,
            &format!("{label}: reused"),
            lookup["result"][2].as_str().unwrap_or(""),
        )?;
        json!({"result":lookup["result"]})
    } else {
        let mut args = c.clone();
        args["dir"] = json!(dir);
        args["run_start"] = a["run_start"].clone();
        args["environment"] = a["environment"].clone();
        if session.lock().unwrap().is_some() {
            args["trace_root"] = json!(receipts::root(repo)?);
        }
        let out = check(repo, &args)?;
        if lookup["eligible"] == true {
            session
                .lock()
                .unwrap()
                .as_mut()
                .unwrap()
                .put(&json!({"key":lookup["key"],"result":out["result"]}))?;
        }
        out
    };
    let ok = out["result"][1] == true;
    let output = out["result"][2].as_str().unwrap_or("");
    let salient = if ok {
        vec![]
    } else {
        output
            .lines()
            .rev()
            .take(25)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    };
    let mut value = json!({"stage":{"name":if revalidate{format!("{label}:revalidation")}else{label.into()},"exit":out["returncode"].as_i64().unwrap_or(if ok{0}else{1}),"seconds":started.elapsed().as_secs_f64(),"status":if ok{"ok"}else{"fail"},"detail":if revalidate{"revalidated"}else if reused{"reused"}else{"executed"},"salient":salient},"output":output});
    if out["skipped"].is_string() {
        value["stage"]["detail"] = out["skipped"].clone();
        value["stage"]["skipped"] = json!(true);
    }
    // A check that passed is not failed for it, but it must be seen: every run would leave more.
    if let Some(why) = out["left_behind"].as_str() {
        if ok {
            value["stage"]["status"] = json!("warn");
        }
        value["stage"]["detail"] = json!(why);
    }
    if !out["timing"].is_null() {
        value["timing"] = out["timing"].clone()
    }
    Ok(value)
}
pub fn dispatch(repo: &Path, r: &Value, host: &mut dyn Host) -> Result<Value> {
    match r["op"].as_str().unwrap_or("") {
        "tooling_policy" => Ok(policy()),
        "tooling_plan" => plan(repo, &r["kwargs"]),
        "tooling_check" => check(repo, &r["kwargs"]),
        "tooling_run" => run(repo, &r["kwargs"], host),
        op => Err(Error::new(format!("unknown tooling operation {op}"))),
    }
}

#[cfg(test)]
mod trial_tests {
    use super::*;

    /// A test that leaves a read-only copy of a tree, with links out of it.
    #[test]
    fn a_pytest_run_leaves_nothing_in_tmp_and_what_its_links_name_is_untouched() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let outside = t.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("kept"), "x").unwrap();
        let mode = |p: &Path, m: u32| std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
        mode(&outside, 0o555);
        let temp = BaseTemp::new().unwrap();
        let (run, inner) = (temp.run(), temp.run().join("a/b"));
        std::fs::create_dir_all(&inner).unwrap();
        std::fs::write(inner.join("f"), "x").unwrap();
        std::os::unix::fs::symlink(&outside, run.join("a/dir")).unwrap();
        std::os::unix::fs::symlink(outside.join("kept"), run.join("a/file")).unwrap();
        mode(&inner, 0o555);
        mode(&run.join("a"), 0o555);
        temp.close().unwrap();
        assert!(!run.parent().unwrap().exists(), "{run:?}");
        assert_eq!(std::fs::metadata(&outside).unwrap().permissions().mode() & 0o777, 0o555);
        assert!(outside.join("kept").exists());
        mode(&outside, 0o755);
        // One that cannot be removed is said, not swallowed.
        let gone = BaseTemp::new().unwrap();
        std::fs::remove_dir_all(gone.run().parent().unwrap()).unwrap();
        assert!(gone.close().is_err());
    }

    /// What a check leaves in its temp folder goes with it, whatever kind of check it is.
    #[test]
    fn a_check_has_a_temp_folder_of_its_own_that_goes_with_it() {
        let t = tempfile::tempdir().unwrap();
        let said = t.path().join("said");
        let script = "mkdir -p \"$TMPDIR/left\" && chmod 555 \"$TMPDIR/left\" && printf '%s %s' \"$TMPDIR\" \"$KEPT\" > \"$0\"";
        let run = |label: &str| {
            let a = json!({"label":label,"cmd":["sh","-c",script,said],
                "environment":{"PATH":std::env::var("PATH").unwrap(),"KEPT":"yes","TMPDIR":t.path()}});
            let (args, temp) = prepared(t.path(), &a).unwrap();
            let env = if args["env"].is_null() { &a["environment"] } else { &args["env"] };
            let argv: Vec<String> = serde_json::from_value(args["argv"].clone()).unwrap();
            let env: BTreeMap<String, String> = serde_json::from_value(env.clone()).unwrap();
            let ran = std::process::Command::new(&argv[0]).args(&argv[1..]).env_clear().envs(env).status();
            assert!(ran.unwrap().success());
            if let Some(temp) = temp {
                temp.close().unwrap();
            }
            let text = std::fs::read_to_string(&said).unwrap();
            let (tmp, kept) = text.split_once(' ').unwrap();
            assert_eq!(kept, "yes", "it keeps the rest of its environment");
            PathBuf::from(tmp)
        };
        let own = run("rust:some-tests");
        assert!(own != t.path() && !own.exists() && !own.parent().unwrap().exists(), "{own:?}");
        // The one check whose receipt holds its environment.
        assert_eq!(run("pyright:tools/rustconv/rustconv"), t.path());
    }

    /// This test's binary run again, with a folder like the one a test leaves, and then killed.
    #[test]
    fn a_killed_run_leaves_no_folder_behind() {
        const CHILD: &str = "BASETEMP_TEST_SAY";
        if let Some(say) = std::env::var_os(CHILD) {
            let temp = BaseTemp::new().unwrap();
            let inner = temp.run().join("a/b");
            std::fs::create_dir_all(&inner).unwrap();
            std::os::unix::fs::symlink(&say, inner.join("link")).unwrap();
            std::fs::hard_link(Path::new(&say).with_file_name("blob"), inner.join("hard")).unwrap();
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&inner, std::fs::Permissions::from_mode(0o555)).unwrap();
            std::fs::write(&say, temp.run().parent().unwrap().to_str().unwrap()).unwrap();
            // SAFETY: ends this process, a child made for it.
            unsafe { libc::kill(libc::getpid(), libc::SIGKILL) };
        }
        let t = tempfile::tempdir().unwrap();
        let (say, blob) = (t.path().join("say"), t.path().join("blob"));
        std::fs::write(&blob, "kept").unwrap();
        std::fs::set_permissions(&blob, std::os::unix::fs::PermissionsExt::from_mode(0o444)).unwrap();
        let name = std::thread::current().name().unwrap().to_owned();
        let end = std::process::Command::new(std::env::current_exe().unwrap())
            .args([name.as_str(), "--exact"]).env(CHILD, &say).env("TMPDIR", t.path()).output().unwrap();
        assert_eq!(std::os::unix::process::ExitStatusExt::signal(&end.status), Some(libc::SIGKILL), "{end:?}");
        let dir = PathBuf::from(std::fs::read_to_string(&say).unwrap());
        assert!(dir.starts_with(t.path()), "{dir:?}");
        let mut waited = test_budget::fixed(std::time::Duration::from_secs(30));
        while dir.exists() {
            waited.check(|| format!("{} is still there", dir.display()));
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(say.exists(), "a link is removed, not what it names");
        let mode = std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&blob).unwrap().permissions());
        assert_eq!((std::fs::read(&blob).unwrap().as_slice(), mode & 0o777), (&b"kept"[..], 0o444));
    }

    /// Through the real settings: a wrong policy name once failed every check-tooling run.
    #[test]
    fn a_planned_check_gets_a_trial_and_only_the_listed_one_does() {
        let t = tempfile::tempdir().unwrap();
        let repo = t.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        let args = json!({"argv":["true"],"cwd":repo});
        let a = json!({"environment":{"HOME":"/h","CLAUDE_CODE_MESSAGING_TOKEN":"x"}});
        let (_t, argv, env) = start_trial(t.path(), &repo, "pyright:tools/rustconv/rustconv", &a, &args).unwrap();
        assert!(argv.iter().any(|x| x == "read-trace") && env.keys().eq(["HOME"]) && env["HOME"].len() == 8, "{argv:?}");
        let roots = policy()["_PYRIGHT_ROOTS"].clone();
        let traced = |r: &&Value| crate::tooling_trace::traced(&format!("pyright:{}", r.as_str().unwrap()));
        assert_eq!(roots.as_array().unwrap().iter().filter(traced).count(), 1);
    }
}
