//! The native host for native controllers: what `tools/qemu_infra_runner.py`'s
//! `run_controller` and `Bindings` do in Python, so a controller-backed command can run
//! from the native front door without a Python process.
//!
//! A callback that still needs Python (the gdb engine) is refused by name rather than approximated: route a command here
//! only once every callback its controller makes is listed in [`Bindings::call`].
use crate::{
    callback::Host,
    cli_run::{Run, Stage},
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use vibeos_build::{build_policy::Environment, cli_artifacts, Error, Result};

/// The architectures a controller request carries build configs for.
const ARCHES: [&str; 3] = ["i386", "amd64", "arm64"];

/// `archcfg.arch_build(arch)` as JSON, the `cfgs` every controller request carries.
pub(crate) fn arch_build(arch: &str) -> Result<Value> {
    let media = vibeos_build::arm64_media::dir().map_err(Error::new)?;
    Ok(match arch {
        "arm64" => json!({
            "arch": "arm64", "ninja_targets": ["livecd"], "ninja_targets_optional": [],
            "needs_mkramdisk": true,
            "boot_media_rel": vibeos_build::arm64_media::boot_rel(&media),
            "staged_bins_rel": [
                "ntoskrnl/ntoskrnl.exe", "hal/halarm64/hal.dll",
                "boot/freeldr/uefildr/uefildr.efi", "win32ss/win32k.sys",
                "dll/win32/kernel32/kernel32.dll", "win32ss/gdi/gdi32/gdi32.dll",
                "win32ss/user/user32/user32.dll", "dll/win32/advapi32/advapi32.dll",
                "dll/win32/shell32/shell32.dll", "drivers/filesystems/fastfat/fastfat.sys",
                "drivers/storage/class/ramdisk/ramdisk.sys", "drivers/serial/pl011/pl011.sys",
                "drivers/input/arm64input/arm64input.sys", "drivers/video/sysfb/sysfb.sys",
                "drivers/network/netstack/netstack.sys", "drivers/network/afd/afd.sys",
                "dll/win32/msafd/msafd.dll", "dll/win32/mswsock/mswsock.dll",
                "base/applications/network/nettest/nettest.exe", "boot/bootdata/system",
            ],
        }),
        // i386 has no kernel, so its `livecd` target is the user-mode files and no image.
        "i386" => json!({
            "arch": "i386", "ninja_targets": ["livecd"], "ninja_targets_optional": [],
            "needs_mkramdisk": false, "boot_media_rel": "", "staged_bins_rel": [],
        }),
        x86 => json!({
            "arch": x86, "ninja_targets": ["livecd"], "ninja_targets_optional": [],
            "needs_mkramdisk": false, "boot_media_rel": format!("build-{x86}/livecd.iso"),
            "staged_bins_rel": [],
        }),
    })
}

/// The Python the CLI itself would run under: VIBEOS_PYTHON, this checkout's venv, the
/// main checkout's venv, then python3 (the `vibeos-cli` wrapper's order, minus its
/// any-sibling fallback, which a controller must not resolve to).
pub(crate) fn python(repo: &Path, env: &Environment) -> String {
    if let Some(p) = env.get("VIBEOS_PYTHON").filter(|p| !p.is_empty()) {
        return p.clone();
    }
    let local = repo.join(".venv/bin/python");
    if local.is_file() {
        return local.display().to_string();
    }
    if let Ok(main) = vibeos_build::build_policy::main_worktree(repo) {
        let venv = main.join(".venv/bin/python");
        if venv.is_file() {
            return venv.display().to_string();
        }
    }
    "python3".into()
}

/// `request_options`: the parsed arguments, environment, layered CLI config, Python and
/// arch configs, plus the run dir when there is a run.
pub fn request_options(
    repo: &Path,
    args: &Value,
    env: &Environment,
    run: Option<&Run>,
) -> Result<Value> {
    let values: serde_json::Map<String, Value> = args
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, v)| v.get("callable").is_none())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let cli = cli_artifacts::configuration(&json!({
        "action": "load", "repo": repo, "env": env, "defaults": cli_artifacts::defaults(),
    }))?;
    let mut cfgs = serde_json::Map::new();
    for arch in ARCHES {
        cfgs.insert(arch.into(), arch_build(arch)?);
    }
    let mut options = json!({"args": values, "env": env, "cli": cli, "python": python(repo, env),
                             "cfgs": cfgs});
    if let Some(run) = run {
        options["run_dir"] = json!(run.dir);
    }
    Ok(options)
}

pub(crate) struct Bindings<'a> {
    pub(crate) repo: &'a Path,
    pub(crate) run: Option<Run>,
}

const FINALIZED: &str = "native operation after its run was finalized";

impl Bindings<'_> {
    pub(crate) fn run(&mut self) -> Result<&mut Run> {
        self.run.as_mut().ok_or_else(|| Error::new(FINALIZED))
    }

    fn state(&mut self) -> Result<Value> {
        let run = self.run()?;
        let mut state = run.state();
        state["dir"] = json!(run.dir);
        Ok(state)
    }

    fn update(&mut self, a: &Value) -> Result<Value> {
        let run = self.run()?;
        if let Some(c) = a.get("classification") {
            run.classification = c.as_str().unwrap_or("").into();
        }
        if let Some(v) = a.get("verdict").and_then(Value::as_str) {
            run.set_verdict(v);
        }
        if let Some(extra) = a.get("extra").and_then(Value::as_object) {
            for (k, v) in extra {
                run.extra[k] = v.clone();
            }
        }
        self.state()
    }
}

impl Host for Bindings<'_> {
    /// A call that reaches a finalized run names itself: the bare message left a build that
    /// had passed exiting 1 with nothing to say which late call, or why it was made.
    fn call(&mut self, operation: &str, a: Value) -> Result<Value> {
        self.dispatch(operation, a).map_err(|e| {
            if e.message == FINALIZED {
                Error::new(format!(
                    "native operation `{operation}` after its run was finalized: a stage or \
                     verdict that late never reaches summary.json, so it must happen before \
                     `finalize`"
                ))
            } else {
                e
            }
        })
    }
}

impl Bindings<'_> {
    fn dispatch(&mut self, operation: &str, a: Value) -> Result<Value> {
        match operation {
            "print" => {
                let text = a["text"].as_str().unwrap_or("");
                if a["stderr"] == true {
                    eprintln!("{text}");
                } else {
                    println!("{text}");
                }
                Ok(Value::Null)
            }
            "stage" => {
                self.run()?.add_value(a);
                Ok(Value::Null)
            }
            "log" => {
                self.run()?
                    .log(a["text"].as_str().unwrap_or(""), a["header"].as_str())?;
                Ok(Value::Null)
            }
            "get_run" => self.state(),
            "set_run" => self.update(&a),
            "finalize" => {
                self.update(&a)?;
                let run = self.run.take().ok_or("run finalized twice")?;
                Ok(json!(run.finalize(self.repo)?))
            }
            "command" => {
                let repo = self.repo;
                self.run()?.command(repo, &a)
            }
            "env" => {
                for (k, v) in a["overlay"].as_object().into_iter().flatten() {
                    // SAFETY: the front door is single-threaded while a controller runs.
                    unsafe { std::env::set_var(k, v.as_str().unwrap_or("")) };
                }
                Ok(Value::Null)
            }
            "create_run_dir" => {
                let created = cli_artifacts::create(&json!({
                    "artifact_root": std::env::var("VIBEOS_ARTIFACT_ROOT")
                        .unwrap_or_else(|_| "/tmp/vibeos-cli".into()),
                    "command": a["command"], "arch": a["arch"], "owner": std::process::id(),
                    "repo": self.repo,
                }))?;
                Ok(created["dir"].clone())
            }
            "host_quiet" => {
                // What a `farm --polite` worker checks before each boot (farm::quiet_reason).
                let env: Environment = std::env::vars().collect();
                crate::farm::host_quiet_facts(self.repo, &env)
            }
            "payload_stamp" => {
                // Which payloads this tree's build-<arch> media carries (Python's
                // `payload_compile.read_stamp`, already a native operation).
                let arch = a["arch"].as_str().ok_or("payload_stamp needs an arch")?;
                let media = a["media"].as_str().unwrap_or("");
                let dir = match Path::new(media).parent().filter(|_| !media.is_empty()) {
                    // VIBEOS_BOOT_MEDIA: the stamp its mastering wrote beside it, if any.
                    Some(d) => d.to_path_buf(),
                    None => self.repo.join(format!("build-{arch}")),
                };
                Ok(json!(vibeos_build::payload_build::read_stamp(&dir)?))
            }
            "conformance_signatures" => Ok(json!(crate::cli_report::conformance_signatures(
                &a["record"]
            ))),
            "ledger_append" => {
                let env: Environment = std::env::vars().collect();
                let mut row = a.clone();
                if let Some(m) = row.as_object_mut() {
                    m.remove("repo");
                }
                // Best effort, as in Python: telemetry may fail, the summary may not.
                let _ = cli_artifacts::ledger(Some(self.repo), &env, &row);
                Ok(Value::Null)
            }
            // `smoke --attach`: the session that should own a kept-alive failed boot, and the
            // kernel image its gdb loads (runner.Bindings.debug_owner).
            "debug_owner" => {
                let declared = std::env::var("VIBEOS_QEMU_OWNER_PID").unwrap_or_default();
                let owner = match declared.parse::<i64>() {
                    Ok(pid) if declared.bytes().all(|b| b.is_ascii_digit()) => pid,
                    // SAFETY: getppid cannot fail.
                    _ => crate::debugcmd::session_owner(Path::new("/proc"), unsafe {
                        libc::getppid()
                    } as i64),
                };
                Ok(json!({"owner_pid": owner, "kernel_image": kernel_image(self.repo, a["arch"].as_str().unwrap_or(""))}))
            }
            other => Err(Error::new(format!(
                "native controller callback `{other}` still needs the Python front door"
            ))),
        }
    }
}

/// The kernel a gdb session loads for `arch` (gdbengine._kernel_image): the MP image every
/// media boots by default, else the UP one.
fn kernel_image(repo: &Path, arch: &str) -> PathBuf {
    let dir = repo
        .join(format!("build-{}", crate::smoke_run::base_arch(arch)))
        .join("ntoskrnl");
    let mp = dir.join("ntkrnlmp").join("ntkrnlmp.exe");
    if mp.is_file() {
        mp
    } else {
        dir.join("ntoskrnl.exe")
    }
}

/// Why a controller's rounds failed: (classification, every reason line).
pub fn failure_reasons(rounds: &Value) -> (String, Vec<String>) {
    let (mut classification, mut reasons) = (String::new(), Vec::new());
    let mut classify = |c: &str| {
        if classification.is_empty() {
            classification = c.into();
        }
    };
    for r in rounds
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r.is_object())
    {
        let tag = match r["arch"].as_str().filter(|a| !a.is_empty()) {
            Some(a) => format!("{a}: "),
            None => String::new(),
        };
        let truthy = |v: &Value| {
            !matches!(v, Value::Null | Value::Bool(false))
                && v.as_f64() != Some(0.0)
                && v.as_str() != Some("")
        };
        if truthy(&r["bugcheck"]) {
            classify("BUGCHECK");
            reasons.push(format!(
                "{tag}bugcheck {}",
                crate::cli_front::py_str(&r["bugcheck"])
            ));
        }
        for line in r["system_process_faults"].as_array().into_iter().flatten() {
            classify("SYSTEM_PROCESS_CRASH");
            reasons.push(format!("{tag}system process crashed: {}", crate::cli_front::py_str(line)));
        }
        for probe in r["probes"].as_array().into_iter().flatten() {
            let verdict = probe["verdict"].as_str().unwrap_or("");
            if !verdict.starts_with("PASS") {
                classify(verdict.split([':', ' ']).next().unwrap_or("PROBE_RED"));
                reasons.push(format!("{tag}co-booted {}: {verdict}", crate::cli_front::py_str(&probe["name"])));
            }
        }
        if truthy(&r["rust_panics"]) {
            classify("RUST_PANIC");
            reasons.push(format!(
                "{tag}{} Rust panic(s)",
                crate::cli_front::py_str(&r["rust_panics"])
            ));
        }
        if truthy(&r["bad"]) {
            classify("CONFORMANCE_BAD");
            reasons.push(format!(
                "{tag}{} test(s) failed to run cleanly",
                crate::cli_front::py_str(&r["bad"])
            ));
        }
        for line in r["regressions"].as_array().into_iter().flatten() {
            classify("RATCHET_REGRESSION");
            reasons.push(format!(
                "{tag}ratchet regression: {}",
                crate::cli_front::py_str(line)
            ));
        }
    }
    (classification, reasons)
}

/// One request through the Router the server answers Python with, over this process's own
/// VM manager, with `bindings` answering its callbacks (`native_run_call` when it has no run).
pub(crate) fn routed(repo: &Path, request: &Value, bindings: &mut Bindings<'_>) -> Result<Value> {
    let mut vms = crate::vm::VmManager::default();
    let mut router = crate::router::Router {
        root: repo,
        vms: &mut vms,
        owner: std::process::id(),
        callbacks: bindings,
    };
    let op = request["op"].as_str().ok_or("routed request requires op")?;
    crate::callback::Host::call(&mut router, op, request["kwargs"].clone())
}

/// `run_controller`: own a Run, hand the controller its request and these callbacks, and
/// finalize the run here when the controller did not, naming WHY a nonzero exit failed.
pub fn run_controller(
    repo: &Path,
    op: &str,
    args: &Value,
    env: &Environment,
    command: &str,
    arch: &str,
    extra: Value,
) -> Result<u8> {
    let mut run = Run::new(command, arch)?;
    if command == "farm" {
        // Per lane, what the media it soaks was built from (smoke records its own).
        let lanes = args["arches"].as_str().filter(|s| !s.trim().is_empty());
        let lanes = lanes.unwrap_or("amd64"); // farm's own default
        for lane in lanes.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let media = crate::smoke_like::media_path(repo, lane, env);
            run.extra["media_source"][lane] =
                vibeos_build::provenance::media_source(repo, lane, &media);
        }
    }
    let mut options = request_options(repo, args, env, Some(&run))?;
    for (k, v) in extra.as_object().into_iter().flatten() {
        options[k] = v.clone();
    }
    let mut bindings = Bindings {
        repo,
        run: Some(run),
    };
    let request = json!({"op": op, "kwargs": options});
    let result = match op.split('_').next().unwrap_or("") {
        "farm" => crate::farm::dispatch(repo, &request, &mut bindings)?,
        "conformance" => crate::conformance_run::dispatch(repo, &request, &mut bindings)?,
        // smoke and boot run VMs in-process: the same Router the server answers Python with,
        // over this command's own VM manager, with these Bindings answering its callbacks.
        "smoke" => {
            let mut vms = crate::vm::VmManager::default();
            let mut router = crate::router::Router {
                root: repo,
                vms: &mut vms,
                owner: std::process::id(),
                callbacks: &mut bindings,
            };
            crate::smoke_run::dispatch(repo, &request, &mut router)?
        }
        // The Pi benches' doctor and boot, through the Router as the server routes `bench_`.
        "bench" => routed(repo, &request, &mut bindings)?,
        other => return Err(Error::new(format!("no native controller family `{other}`"))),
    };
    let code = match &result {
        Value::Object(m) => m.get("code").and_then(Value::as_u64).unwrap_or(1) as u8,
        v => v.as_u64().unwrap_or(1) as u8,
    };
    let Some(mut run) = bindings.run.take() else {
        return Ok(code); // the controller finalized; Python returns ITS code too
    };
    if let Some(rounds) = result.get("rounds") {
        run.extra["rounds"] = rounds.clone();
    }
    let (classification, reasons) = failure_reasons(&run.extra["rounds"]);
    if code != 0 {
        let mut detail = format!("native controller exited {code}");
        if let Some(first) = reasons.first() {
            let more = if reasons.len() > 1 {
                format!(" (+{} more, see full.log)", reasons.len() - 1)
            } else {
                String::new()
            };
            detail += &format!(": {first}{more}");
            run.log(
                &format!("{}\n", reasons.join("\n")),
                Some(&format!("{command}: why it exited {code}")),
            )?;
            if run.classification.is_empty() {
                run.classification = classification;
            }
        }
        let mut stage =
            Stage::new(command, "fail", detail).salient(reasons.into_iter().take(10).collect());
        stage.exit = code as i64;
        run.add(stage);
    } else if let Some(first) = reasons.first() {
        // exit 0 with reasons is a report-only run: never let it read as a clean OK
        run.log(
            &format!("{}\n", reasons.join("\n")),
            Some(&format!("{command}: report-only, not clean")),
        )?;
        if run.classification.is_empty() {
            run.classification = classification;
        }
        let detail = format!("report-only: {first}");
        run.add(
            Stage::new(command, "warn", detail).salient(reasons.into_iter().take(10).collect()),
        );
    }
    run.finalize(repo)?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_stamp_reads_the_arch_build_dirs_selection() {
        let repo = tempfile::tempdir().unwrap();
        let mut b = Bindings {
            repo: repo.path(),
            run: None,
        };
        // No build dir yet: no payloads, as Python's read_stamp says.
        assert_eq!(
            b.call("payload_stamp", json!({"arch":"amd64"})).unwrap(),
            json!([])
        );
        std::fs::create_dir_all(repo.path().join("build-amd64")).unwrap();
        std::fs::write(
            repo.path().join("build-amd64/payload-selection.json"),
            r#"{"payloads":["chrome","kmtest"]}"#,
        )
        .unwrap();
        assert_eq!(
            b.call("payload_stamp", json!({"arch":"amd64"})).unwrap(),
            json!(["chrome", "kmtest"])
        );
        // Supplied media answers with the stamp beside it, not build-<arch>'s.
        let media = repo.path().join("build-amd64/media-appstorm32");
        std::fs::create_dir_all(&media).unwrap();
        std::fs::write(media.join("payload-selection.json"), r#"{"payloads":["appstorm32"]}"#)
            .unwrap();
        let iso = media.join("livecd.iso");
        assert_eq!(
            b.call("payload_stamp", json!({"arch":"amd64","media":iso})).unwrap(),
            json!(["appstorm32"])
        );
        assert_eq!(
            b.call("payload_stamp", json!({"arch":"amd64","media":""})).unwrap(),
            json!(["chrome", "kmtest"])
        );
        assert!(b.call("payload_stamp", json!({})).is_err());
    }
}

#[cfg(test)]
mod debug_owner_tests {
    use super::kernel_image;

    #[test]
    fn the_mp_kernel_is_preferred_and_the_variant_suffix_names_the_base_build() {
        let t = tempfile::tempdir().unwrap();
        let up = t.path().join("build-amd64/ntoskrnl/ntoskrnl.exe");
        assert_eq!(kernel_image(t.path(), "amd64-bios"), up, "no MP image: the UP path");
        let mp = t.path().join("build-amd64/ntoskrnl/ntkrnlmp/ntkrnlmp.exe");
        std::fs::create_dir_all(mp.parent().unwrap()).unwrap();
        std::fs::write(&mp, "").unwrap();
        assert_eq!(kernel_image(t.path(), "amd64-uefi-net"), mp);
    }
}
