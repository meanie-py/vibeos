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
            checks.push(json!({"label":format!("{prefix}:{root}"),"cmd":cmd}));
        }
        let mut cmd = vec![ruff.clone()];
        cmd.extend(flags.iter().map(|s| s.to_string()));
        cmd.extend(tools.clone());
        checks.push(json!({"label":format!("{prefix}:tools/*.py"),"cmd":cmd}));
    }
    if a["no_types"] != true {
        for root in p["_PYRIGHT_ROOTS"].as_array().unwrap() {
            checks.push(json!({"label":format!("pyright:{}",root.as_str().unwrap()),"cmd":[pyright,"--pythonpath",python,root]}));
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
            checks.push(json!({"label":format!("rust:vibeos-{name}"),"cmd":cmd,"cpus":cpus}));
        }
        // Shipped escape-hatch flavors no default build compiles. The gate's builds are
        // its only type checking, so a flavor behind an opt-out (`vibeos-cli build
        // --hal-pic` -> VIBEOS_PIC_HAL) rots unseen: hal-rust's i386 PIC flavor carried
        // 32 type errors (pic_pic.rs `extern "stdcall"` fns in `extern "system"` tables)
        // until a by-hand cargo check found them (2026-12-13). One check runs every row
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
        if a["kani"] == true {
            checks.push(json!({"label":"rust:kernel-safety-kani","cmd":[
                "env","CARGO_NET_OFFLINE=true","cargo","kani","--lib",
                "--manifest-path","sdk/lib/rust/Cargo.toml","-p","kernel-safety",
                "--target-dir",repo.join(".cache/kernel-safety/kani-target"),
                "--output-format","terse","--exact",
                "--harness","models::descriptor_shape",
                "--harness","models::reference_balance",
                "--harness","models::pool_box_ownership",
                "--harness","models::spin_scope",
                "--harness","models::native_lock_scopes",
                "--harness","models::protected_data",
                "--harness","models::callback_ownership",
                "--harness","models::dpc_accounting",
                "--harness","models::byte_admission",
                "--harness","models::local_sample",
                "--harness","models::pte_publication",
                "--harness","models::worker_accounting",
                "--harness","models::irp_frame_bounds",
                "--harness","models::intrusive_membership",
                "--harness","models::timer_membership",
                "--harness","models::terminated_name_layout",
                "--harness","models::terminated_name_capture",
                "--harness","models::capture_balance_and_contents"]}));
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
                cpus = wide;
            }
            if target == "tests/qemu/cli" {
                cmd.push("--ignore=tests/qemu/cli/test_portlease.py".into());
            }
            checks.push(json!({"label":format!("pytest:{label}"),"cmd":cmd,"cwd":repo.join(pkg),"env_pp":pp,"cpus":cpus}));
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
    for c in &mut checks {
        let cpus = c["cpus"].as_u64().unwrap_or(1).max(1);
        let mut wrapped = vec![
            json!(broker),
            json!("--kind"),
            json!("lint"),
            json!("--cpus"),
            json!(cpus.to_string()),
            json!("--"),
        ];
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

/// (package, target, features): flavors that ship behind an escape hatch and that no
/// default build compiles, type-checked by check-tooling so they cannot rot unseen.
///
/// Audited 2026-12-13 against every `vibeos-cli build` flag and every `VIBEOS_*` env a
/// build script reads. Opt-ins that change no Rust compilation need no row: `--ata-stack`
/// and `--up-kernel` (registry/boot data; their drivers build either way),
/// `VIBEOS_ARM64_TRAP_DEBUG`, `VIBEOS_LAYOUT_CANARY` and cswitchdep's asm define (asm
/// defines and link order only).
pub const ESCAPE_HATCH_FLAVORS: &[(&str, &str, &str)] = &[
    // i386's default HAL is the APIC flavor (`apic` feature); the legacy 8259 PIC
    // flavor is `vibeos-cli build --hal-pic` and compiles x86/pic_pic.rs. It composes
    // with `smp` (halmp.dll), so both twins.
    ("hal-rust", "i686-pc-windows-gnu", ""),
    ("hal-rust", "i686-pc-windows-gnu", "smp"),
    // `--lockdep` / `--cswitchdep` (VIBEOS_LOCKDEP / VIBEOS_CSWITCHDEP -> the ntoskrnl /
    // ntkrnlmp cells' build.rs). cswitchdep implies lockdep; each arch gets UP lockdep
    // and MP cswitchdep. The lockdep feature had silently stopped reaching ex-rust's
    // pushlock (2026-07-09 to 2026-12-13): a check compiles what a feature reaches, so
    // these rows catch rot in the gated code, not a feature that reaches too little.
    ("kernel-rust", "x86_64-pc-windows-gnu", "lockdep"),
    ("kernel-rust", "x86_64-pc-windows-gnu", "smp,cswitchdep"),
    ("kernel-rust", "aarch64-pc-windows-gnullvm", "lockdep"),
    ("kernel-rust", "aarch64-pc-windows-gnullvm", "smp,cswitchdep"),
    ("kernel-rust", "i686-pc-windows-gnu", "lockdep"),
    ("kernel-rust", "i686-pc-windows-gnu", "smp,cswitchdep"),
];

pub fn check(repo: &Path, a: &Value) -> Result<Value> {
    let label = s(a, "label", "");
    let mut cmd = a["cmd"].clone();
    let temp = if label.starts_with("pytest:") {
        let t = tempfile::Builder::new()
            .prefix("pytest-tooling-")
            .tempdir()?;
        cmd.as_array_mut()
            .ok_or("invalid tooling argv")?
            .extend([json!("--basetemp"), json!(t.path().join("run"))]);
        Some(t)
    } else {
        None
    };
    let mut args = a.clone();
    args["argv"] = cmd;
    args["repo"] = json!(repo);
    args["cwd"] = a.get("cwd").cloned().unwrap_or(json!(repo));
    args["stage"] = json!(label);
    if let Some(pp) = a["env_pp"].as_str() {
        let mut env: BTreeMap<String, String> = serde_json::from_value(
            a.get("environment")
                .cloned()
                .unwrap_or_else(|| json!(std::env::vars().collect::<BTreeMap<_, _>>())),
        )?;
        env.insert(
            "PYTHONPATH".into(),
            format!(
                "{}:{}",
                repo.join(pp).display(),
                repo.join("tools/pytest_plugins").display()
            ),
        );
        args["env"] = json!(env);
    }
    let mut out = artifacts::command(&args)?;
    let mut output = format!("{}{}", s(&out, "stdout", ""), s(&out, "stderr", ""))
        .trim()
        .to_owned();
    if label.starts_with("rust:kernel-safety-miri-") && out["returncode"] != 0 {
        output.push_str("\nFor a missing Miri toolchain or sysroot, see docs/engineering/kernel-safety-design.md#host-checks.");
    }
    out["result"] = json!([label, out["returncode"] == 0, output]);
    drop(temp);
    Ok(out)
}
fn log(dir: &Path, header: &str, text: &str) -> Result<()> {
    artifacts::dispatch(
        dir,
        &json!({"op":"cli_artifacts_log","kwargs":{"dir":dir,"header":header,"text":text}}),
    )?;
    Ok(())
}
pub fn run(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let dir = PathBuf::from(s(a, "dir", ""));
    let plan = if a["checks"].is_array() {
        json!({"checks":a["checks"],"skipped":a.get("skipped").cloned().unwrap_or(json!([]))})
    } else {
        plan(repo, a)?
    };
    let checks = plan["checks"].as_array().unwrap();
    // Provision once, before the parallel checks, outside individual test budgets.
    if checks
        .iter()
        .any(|c| c["label"] == "pytest:tools/test_lint_facts.py")
    {
        host.call("tooling_provision_lint", json!({"repo":repo}))?;
    }
    // Same for the native generator. A dozen pytest files shell out to tools/codegen under a
    // 120 s subprocess timeout, so the first run after a vibeos-codegen change paid its cold
    // compile inside some test's budget: three timeout reds on 2026-12-04, all 67 green warm.
    // A failed build fails here, loudly, instead of as a misleading test timeout.
    if checks
        .iter()
        .any(|c| c["label"].as_str().is_some_and(|l| l.starts_with("pytest:")))
    {
        let out = std::process::Command::new("bash")
            .arg(repo.join("tools/codegen"))
            .arg("--help")
            .current_dir(repo)
            .stdout(std::process::Stdio::null())
            .output()
            .map_err(|e| Error::new(format!("check-tooling: cannot run tools/codegen: {e}")))?;
        if !out.status.success() {
            return Err(Error::new(format!(
                "check-tooling: provisioning tools/codegen failed ({}):\n{}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            )));
        }
    }
    let cache = a["cache"] != false;
    let before = if cache {
        json!([
            receipts::source(repo)?,
            host.call("tooling_runtime", json!({"repo":repo}))?
        ])
    } else {
        Value::Null
    };
    let session = Mutex::new(if cache {
        Some(receipts::Session::new(repo, before)?)
    } else {
        None
    });
    let next = AtomicUsize::new(0);
    let outputs = Mutex::new(vec![]);
    std::thread::scope(|scope| {
        for _ in 0..a["jobs"]
            .as_u64()
            .unwrap_or(1)
            .max(1)
            .min(checks.len().max(1) as u64)
        {
            let outputs = &outputs;
            let next = &next;
            let session = &session;
            let dir = &dir;
            scope.spawn(move || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= checks.len() {
                    break;
                }
                let r = execute(repo, a, dir, &checks[i], session, false);
                outputs.lock().unwrap().push((i, r));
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
                rows[i] = execute(repo, a, &dir, &checks[i], &session, true)?;
                session
                    .lock()
                    .unwrap()
                    .as_mut()
                    .unwrap()
                    .mark_rerun(label.as_str().unwrap());
            }
        }
        let after = json!([
            receipts::source(repo)?,
            host.call("tooling_runtime", json!({"repo":repo}))?
        ]);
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
        let ok = st["status"] == "ok";
        lines.push_str(&format!(
            "  {} {label:width$}\n",
            if ok { "✓" } else { "✗" }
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
        json!({"code":if failed.is_empty(){0}else{1},"stages":stages,"command_timings":timings,"checks":{"total":rows.len(),"passed":rows.iter().filter(|r|r["stage"]["status"]=="ok").count(),"failed":rows.iter().filter(|r|r["stage"]["status"]!="ok").count(),"skipped":plan["skipped"],"reused":hits},"output":lines}),
    )
}
fn execute(
    repo: &Path,
    a: &Value,
    dir: &Path,
    c: &Value,
    session: &Mutex<Option<receipts::Session>>,
    revalidate: bool,
) -> Result<Value> {
    let started = Instant::now();
    let label = s(c, "label", "");
    let lookup = if !revalidate {
        let mut guard = session.lock().unwrap();
        guard
            .as_mut()
            .map(|s| s.lookup(c))
            .transpose()?
            .unwrap_or(json!({"eligible":false}))
    } else {
        json!({"eligible":false})
    };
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
