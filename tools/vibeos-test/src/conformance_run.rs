//! Native conformance sweep ownership and ratchet publication.
//! Parsing policy is shared with `conformance`; Host owns console/ledger adapters.
use crate::{callback::Host, Error, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    time::Instant,
};
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn flag(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}
fn n(v: &Value, k: &str, d: i64) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(d)
}
/// The vCPU count to boot. An unset `--smp` means the GATE's count: a by-hand run that
/// silently booted one CPU while the gate booted two once "reproduced" an SMP-only
/// bugcheck as 9/9 clean. `--smp 0` keeps the old meaning: no -smp passed (one vCPU)
/// and the `kmtest.txt` baseline.
fn smp_of(args: &Value) -> i64 {
    args.get("smp")
        .and_then(Value::as_i64)
        .unwrap_or_else(|| crate::gate_child::CONFORMANCE_SMP.parse().unwrap())
}
/// Processors the guest actually ran, from the IPI self-test every arch prints
/// (`worker ran on 0x3 == active set OK`): the active-set mask's popcount.
fn observed_cpus(serial: &str) -> Option<u32> {
    let re = regex::Regex::new(r"worker ran on 0x([0-9a-fA-F]+) == active set").unwrap();
    re.captures(serial)
        .and_then(|c| u64::from_str_radix(&c[1], 16).ok())
        .map(u64::count_ones)
}
fn txt(p: &Path) -> Result<String> {
    Ok(String::from_utf8_lossy(&fs::read(p)?).into_owned())
}
fn emit(h: &mut dyn Host, t: impl AsRef<str>, err: bool) -> Result<()> {
    h.call(
        "print",
        json!({"text":t.as_ref(),"stderr":err,"flush":true}),
    )?;
    Ok(())
}
fn parse(root: &Path, op: &str, a: Value) -> Result<Value> {
    crate::conformance::dispatch(
        root,
        &json!({"op":format!("conformance_parse_{op}"),"kwargs":a}),
    )
}
fn env(a: &Value) -> Result<BTreeMap<String, String>> {
    Ok(a.get("env")
        .cloned()
        .map(serde_json::from_value)
        .transpose()?
        .unwrap_or_else(|| std::env::vars().collect()))
}
fn farm(a: &Value, e: &BTreeMap<String, String>) -> PathBuf {
    a.get("farm_dir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(e.get("HOME").cloned().unwrap_or_default()).join("vibeos-flake-farm")
        })
}
fn ledger(a: &Value, e: &BTreeMap<String, String>) -> PathBuf {
    a.get("ledger")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| farm(a, e).join("conformance.jsonl"))
}
fn baseline(root: &Path, a: &Value, args: &Value) -> PathBuf {
    let base = s(args, "arch").split('-').next().unwrap_or("");
    let smp = smp_of(args);
    a.get("baseline_dir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("tools/conformance-baseline"))
        .join(base)
        .join(if smp > 1 {
            format!("kmtest-smp{smp}.txt")
        } else {
            "kmtest.txt".into()
        })
}
pub fn cache_bools(path: &Path) -> BTreeMap<String, bool> {
    txt(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            line.split_once(":BOOL=").map(|(k, v)| {
                (
                    k.trim().to_owned(),
                    matches!(
                        v.trim().to_uppercase().as_str(),
                        "ON" | "TRUE" | "1" | "YES"
                    ),
                )
            })
        })
        .collect()
}
/// Probes the conformance boot carries beside kmtest, per arch. They are independent
/// payloads graded from the same serial log, never parsed as kmtest rows, so no baseline
/// moves for them. tebswitch32 checks the amd64 WoW64 TEB32 descriptor end to end
/// (ke/amd64/thrdini.rs; the appstorm32 launcher hang, 7 of 24 boots at -smp 2). amd64
/// only: that descriptor is amd64's, and arm64 base media stages no syswow64, so there the
/// probe dies loading syswow64\ntdll.dll (conformance 20261219-125941-UF7YhS).
/// viewprot compares protection changes on page-file section views with Windows 11's answers. amd64
/// doesn't run it yet, see the roadmap entry about user pages on amd64.
pub fn cobooted(arch: &str) -> &'static [&'static str] {
    match arch {
        "amd64" => &["tebswitch32"],
        "arm64" => &["viewprot"],
        _ => &[],
    }
}
/// The VIBEOS_PAYLOAD value a conformance (or gate) build of `arch` uses.
pub fn conformance_payloads(arch: &str) -> String {
    std::iter::once("kmtest")
        .chain(cobooted(arch).iter().copied())
        .collect::<Vec<_>>()
        .join(",")
}
pub fn media_payload_gap(build: &Path, arch: &str, require_cobooted: bool) -> Option<String> {
    let stamp = build.join("payload-selection.json");
    let want = conformance_payloads(arch);
    let fix =
        format!("run `VIBEOS_PAYLOAD={want} ./vibeos-cli build --arch {arch} --kmtests`, or drop --no-build and conformance builds it");
    let raw = match fs::read(&stamp) {
        Ok(x) => x,
        Err(_) => {
            return Some(format!(
                "{} is missing, so nothing says what this media holds; {fix}",
                stamp.display()
            ))
        }
    };
    let value: Value = match serde_json::from_slice(&raw) {
        Ok(x) => x,
        Err(e) => return Some(format!("{} is unreadable ({e}); {fix}", stamp.display())),
    };
    let names = value.get("payloads").cloned().unwrap_or(json!([]));
    // Exactly {kmtest}, or {kmtest} plus this arch's co-booted probes: any other payload
    // would run beside the sweep ungraded and perturb it. Under --gate the probes are
    // required, so the guard cannot silently drop out of the media.
    let mut have: Vec<&str> = names
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    have.sort_unstable();
    let mut full: Vec<&str> = want.split(',').collect();
    full.sort_unstable();
    let ok = have == full || (!require_cobooted && have == ["kmtest"]);
    if !ok {
        let accepted = if require_cobooted || want == "kmtest" {
            format!("'{want}'")
        } else {
            format!("'kmtest' or '{want}'")
        };
        let missing: Vec<&str> = full.iter().copied().filter(|p| !have.contains(p)).collect();
        let missing = if require_cobooted && !missing.is_empty() {
            format!(" (missing: {})", missing.join(", "))
        } else {
            String::new()
        };
        return Some(format!(
            "this media was built with payloads {names}, not {accepted}{missing}; {fix}"
        ));
    }
    let c = cache_bools(&build.join("CMakeCache.txt"));
    if !c.is_empty()
        && !c.get("ENABLE_ROSTESTS_KMTESTS").copied().unwrap_or(false)
        && !c.get("ENABLE_ROSTESTS").copied().unwrap_or(false)
    {
        return Some(format!("{} was configured without the kmtest corpus (ENABLE_ROSTESTS_KMTESTS=OFF); drop --no-build (conformance passes --kmtests) or `vibeos-cli build --arch <arch> --kmtests` with VIBEOS_PAYLOAD=kmtest",build.file_name().unwrap_or_default().to_string_lossy()));
    }
    None
}
/// The payloads the sweep's pytest drains: kmtest plus each of this arch's co-booted probes
/// the media carries. A probe must be drained to its own done line: explorer runs Startup
/// items one at a time, so a probe starts only after kmtest's sweep ends, and draining
/// kmtest alone stopped reading 19.8 s into tebswitch32's 20 s run (PROBE_HUNG, conformance
/// 20261219-190644-PHoyt1).
pub fn drained_payloads(build: &Path, arch: &str) -> String {
    let media: Vec<String> = fs::read(build.join("payload-selection.json"))
        .ok()
        .and_then(|raw| serde_json::from_slice::<Value>(&raw).ok())
        .and_then(|v| v["payloads"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    std::iter::once("kmtest")
        .chain(
            cobooted(arch)
                .iter()
                .copied()
                .filter(|p| media.iter().any(|m| m == p)),
        )
        .collect::<Vec<_>>()
        .join(",")
}
/// Grade each co-booted probe the media carries from the conformance serial. The verdict
/// names its own reason: a hang is the WoW64 fs bug's symptom, so a missing `done` line
/// is red, and a probe that never started (the guest died first) is told apart from one
/// that wedged.
pub fn probe_verdicts(build: &Path, serial: &str) -> Vec<(String, String)> {
    let media: Vec<String> = fs::read(build.join("payload-selection.json"))
        .ok()
        .and_then(|raw| serde_json::from_slice::<Value>(&raw).ok())
        .and_then(|v| v["payloads"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    // `build` is <tree>/build-<arch>: the symbols are this tree's own.
    let repo = build.parent().unwrap_or(build);
    let arch = build.file_name().and_then(|n| n.to_str()?.strip_prefix("build-")).unwrap_or("");
    let mut out = Vec::new();
    for name in media {
        let tag = match name.as_str() {
            "tebswitch32" => "[TEBSWITCH] ",
            "viewprot" => "[VIEWPROT] ",
            _ => continue,
        };
        let line = |what: &str| {
            serial
                .find(&format!("{tag}{what}"))
                .map(|at| serial[at..].lines().next().unwrap_or("").trim().to_owned())
        };
        let why = if let Some(l) = line("done PASS") {
            format!("PASS ({l})")
        } else if let Some(l) = line("done FAIL") {
            format!("PROBE_FAIL ({l})")
        } else if line("start").is_some() {
            "PROBE_HUNG: started, never printed its done line".to_owned()
        } else if let Some(lost) = crate::payload::startup_programs_lost_why(repo, arch, serial) {
            format!("PROBE_NEVER_RAN: {lost}")
        } else {
            "PROBE_NEVER_RAN: no start line (the guest died or the payload never launched)"
                .to_owned()
        };
        out.push((name, why));
    }
    out
}
/// The system processes the kernel reported a fatal user exception in, one entry per line:
/// amd64 prints `[KI-EXC] services.exe teb=...`, i386 `[KI-EXC] services.exe second chance: ...`.
/// Programs a test may crash on purpose are not listed.
pub fn system_process_faults(serial: &str) -> Vec<String> {
    let fault = regex::Regex::new(
        r"(?i)\[KI-EXC\] ((?:smss|csrss|winlogon|services|lsass|svchost|setup|userinit|explorer)\.exe) (?:teb=|second chance)[^\r\n]*",
    )
    .unwrap();
    fault
        .captures_iter(serial)
        .map(|c| {
            let code = c[0].split_whitespace().find(|w| w.starts_with("code=")).unwrap_or("");
            format!("{} {code}", c[1].to_lowercase()).trim_end().to_owned()
        })
        .collect()
}
pub fn provisioning_gaps(root: &Path, arch: &str) -> Vec<String> {
    let mut gaps = Vec::new();
    let tc = root.join(".build-tools/llvm-mingw");
    let shared = root
        .parent()
        .and_then(|p| fs::read_dir(p).ok())
        .is_some_and(|mut r| {
            r.any(|e| {
                e.ok()
                    .is_some_and(|x| x.file_name().to_string_lossy().starts_with("llvm-mingw-"))
            })
        });
    if !tc.exists() && !shared {
        gaps.push(format!("missing {} (pinned clang) -> CMAKE_CONFIGURE_FAIL 'no llvm-mingw toolchain found'\n    fix: mkdir -p {} && ln -s <path-to>/llvm-mingw-*-ubuntu-*-x86_64 {}",tc.display(),tc.parent().unwrap().display(),tc.display()));
    }
    let p = root.join(format!("tools/payloads/kmtest/kmtest-sweep-{arch}.exe"));
    if !p.exists() {
        gaps.push(format!("missing {} -> mkramdisk fails with \"payload 'kmtest': src missing\"\n    fix: bash tools/payloads/kmtest/build.sh {arch}",p.display()));
    }
    // Firmware is provisioned from the pinned store (crate::firmware), not hand-copied.
    gaps.extend(crate::firmware::gaps_for(root, arch));
    gaps
}
/// Intentional tightening: even a payload-bearing image must prove current source.
fn freshness(root: &Path, a: &Value, arch: &str, e: &BTreeMap<String, String>) -> Result<Value> {
    let cfg = a
        .get("cfgs")
        .and_then(|v| v.get(arch))
        .ok_or_else(|| Error::new(format!("missing provenance config for {arch}")))?;
    vibeos_build::provenance::dispatch(
        root,
        &json!({"op":"provenance_check_staleness","kwargs":{"repo":root,"arch":arch,"cfg":cfg,"env":e,"store_root":a.get("store_root")}}),
    )
}
fn serials(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        if p.is_file() && name.contains("serial") && name.ends_with(".log") {
            out.push(p)
        }
    }
    out.sort();
    Ok(out)
}
fn preserve(
    root: &Path,
    farm: &Path,
    run: &Path,
    arch: &str,
    shape: &str,
    e: &BTreeMap<String, String>,
) -> Result<Option<PathBuf>> {
    let logs = serials(run)?;
    if logs.is_empty() {
        return Ok(None);
    }
    let mp = logs
        .iter()
        .any(|p| txt(p).is_ok_and(|t| t.contains("ntkrnlmp.exe")));
    let tag = regex::Regex::new(r"[^A-Za-z0-9_.-]+")
        .unwrap()
        .replace_all(shape, "_")
        .trim_matches('_')
        .to_owned();
    let dest = farm.join("fails/auto").join(format!(
        "{}-{tag}",
        run.file_name().unwrap_or_default().to_string_lossy()
    ));
    fs::create_dir_all(&dest)?;
    for entry in fs::read_dir(run)? {
        let p = entry?.path();
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        if p.is_file()
            && (logs.contains(&p)
                || matches!(
                    name.as_ref(),
                    "summary.json" | "full.log" | "hang-cpustate.txt"
                )
                || name.ends_with("-results.txt")
                || name.ends_with(".png"))
        {
            fs::copy(&p, dest.join(name.as_ref()))?;
        }
    }
    let (head, dirty) = crate::farm::git_state(root, e)?;
    let mut manifest = json!({"run_id":run.file_name().unwrap_or_default().to_string_lossy(),"arch":arch,"classification":shape,"mp_kernel":mp,"head":head,"dirty":dirty,"kernel_sha12":null,"kernels_dir":null});
    let base = root.join(format!("build-{arch}"));
    let kernel = base.join(if mp {
        "ntoskrnl/ntkrnlmp/ntkrnlmp.exe"
    } else {
        "ntoskrnl/ntoskrnl.exe"
    });
    if kernel.is_file() {
        let hash = format!("{:x}", Sha256::digest(fs::read(&kernel)?));
        let hash = &hash[..12];
        let dst = farm.join("kernels").join(hash);
        if !dst.is_dir() {
            fs::create_dir_all(dst.parent().unwrap())?;
            let temp = tempfile::Builder::new()
                .prefix(".kernel-")
                .tempdir_in(dst.parent().unwrap())?;
            fs::copy(&kernel, temp.path().join(kernel.file_name().unwrap()))?;
            for p in [
                root.join(format!(
                    "qemu/symbols-{arch}{}.tsv",
                    if mp { "-mp" } else { "" }
                )),
                base.join(if mp {
                    "hal/halmp/halmp.dll"
                } else {
                    "hal/hal/hal.dll"
                }),
            ] {
                if p.is_file() {
                    fs::copy(&p, temp.path().join(p.file_name().unwrap()))?;
                }
            }
            match fs::rename(temp.path(), &dst) {
                Ok(()) => {}
                Err(_) if dst.is_dir() => {}
                Err(e) => return Err(e.into()),
            }
        }
        manifest["kernel_sha12"] = json!(hash);
        manifest["kernels_dir"] = json!(dst);
    }
    fs::write(
        dest.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    Ok(Some(dest))
}
fn command(
    h: &mut dyn Host,
    root: &Path,
    argv: Vec<String>,
    e: &BTreeMap<String, String>,
    timeout: Option<i64>,
) -> Result<Value> {
    h.call(
        "command",
        json!({"argv":argv,"cwd":root,"env":e,"timeout":timeout,"capture":false}),
    )
}
fn once(
    root: &Path,
    a: &Value,
    args: &Value,
    h: &mut dyn Host,
    rounds: &mut Vec<Value>,
) -> Result<i64> {
    let raw = s(args, "arch");
    let arch = raw.split('-').next().unwrap_or("");
    // kmtest is kernel-mode: i386 has no kernel to run it (x64-primary-plan.md D1).
    if !matches!(arch, "amd64" | "arm64") {
        return Err(Error::new(format!("unsupported conformance arch {raw}")));
    }
    let pa = pytest_arch(raw);
    let smp = smp_of(args);
    if smp < 0 {
        return Err(Error::new("negative SMP count"));
    }
    let write = flag(args, "write_baseline");
    if smp == 1 && write {
        emit(h,"[conformance] --smp 1 --write-baseline refused: the UP baseline must be produced by the UP kernel.",true)?;
        return Ok(2);
    }
    let bp = baseline(root, a, args);
    let only = args
        .get("only")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if !only.is_empty() && (!write || !bp.is_file()) {
        emit(
            h,
            format!(
                "[conformance] --only needs --write-baseline and an existing baseline at {}",
                bp.display()
            ),
            true,
        )?;
        return Ok(2);
    }
    let mut e = env(a)?;
    if flag(args, "no_build") {
        if let Some(gap) = media_payload_gap(
            &root.join(format!("build-{arch}")),
            arch,
            flag(args, "gate"),
        ) {
            emit(h, format!("[conformance] --no-build refused: {gap}"), true)?;
            return Ok(2);
        }
    } else {
        let gaps = provisioning_gaps(root, arch);
        if !gaps.is_empty() {
            emit(h,format!("[conformance] this worktree is not provisioned to build a payload:\n  - {}\n  (all are gitignored, so `git worktree add` cannot bring them.)",gaps.join("\n  - ")),true)?;
            return Ok(2);
        }
        let mut be = e.clone();
        be.insert("VIBEOS_PAYLOAD".into(), conformance_payloads(arch));
        emit(
            h,
            format!(
                "[conformance] building {arch} with VIBEOS_PAYLOAD={} ...",
                conformance_payloads(arch)
            ),
            false,
        )?;
        let r = command(
            h,
            root,
            vec![
                root.join("vibeos-cli").to_string_lossy().into_owned(),
                "build".into(),
                "--arch".into(),
                arch.into(),
                "--kmtests".into(),
            ],
            &be,
            None,
        )?;
        let rc = n(&r, "returncode", 1);
        if rc != 0 {
            emit(h, "[conformance] BUILD FAILED — aborting.", true)?;
            return Ok(rc);
        }
    }
    let fresh = freshness(root, a, arch, &e)?;
    if !flag(&fresh, "fresh") || flag(&fresh, "media_missing") {
        emit(
            h,
            format!("[conformance] stale media refused: {fresh}"),
            true,
        )?;
        return Ok(2);
    }
    // The sweep's own run dir is made only once nothing can refuse: a refused round used to
    // leave an empty INCOMPLETE dir behind that read as a killed run.
    let run = PathBuf::from(
        h.call(
            "create_run_dir",
            json!({"command":"conformance","arch":arch}),
        )?
        .as_str()
        .ok_or("create_run_dir returned non-path")?,
    );
    if smp > 0 {
        e.insert("VIBEOS_QEMU_SMP".into(), smp.to_string());
    }
    e.insert(
        "VIBEOS_ARTIFACT_DIR".into(),
        run.to_string_lossy().into_owned(),
    );
    e.insert("VIBEOS_SERIAL_TIMESTAMPS".into(), "1".into());
    if arch == "amd64" {
        e.entry("VIBEOS_WRITABLE_ROOT".into()).or_insert("1".into());
    }
    let quiet = parse(
        root,
        "quiet_token",
        json!({"tripwire":e.get("VIBEOS_TRIPWIRE").cloned().unwrap_or_default()}),
    )?;
    e.insert(
        "VIBEOS_TRIPWIRE".into(),
        quiet.as_str().ok_or("invalid quiet token")?.into(),
    );
    let timeout = n(args, "timeout", 1800);
    if timeout <= 0 || timeout > i64::MAX - 300 {
        return Err(Error::new("invalid conformance timeout"));
    }
    let python = a.get("python").and_then(Value::as_str).unwrap_or("python3");
    let argv = vec![
        python.into(),
        "-m".into(),
        "pytest".into(),
        root.join("tests/qemu/test_payload.py")
            .to_string_lossy()
            .into_owned(),
        "--arch".into(),
        pa.into(),
        "--payload".into(),
        drained_payloads(&root.join(format!("build-{arch}")), arch),
        "--skip-clean-build".into(),
        "--timeout".into(),
        timeout.to_string(),
        "-q".into(),
        "-p".into(),
        "no:cacheprovider".into(),
        "-k".into(),
        "launched".into(),
    ];
    emit(
        h,
        format!("[conformance] kmtest sweep on {pa} — draining up to {timeout}s ..."),
        false,
    )?;
    let start = Instant::now();
    // The wait for the VM's places is not the sweep's time.
    let wait = crate::vm::allow_slot_wait(&mut e) as i64;
    let limit = timeout.checked_add(300 + wait).ok_or("conformance timeout overflow")?;
    let response = command(h, root, argv, &e, Some(limit))?;
    let elapsed = start.elapsed().as_secs_f64();
    let sweep_rc = if flag(&response, "timed_out") {
        emit(
            h,
            "[conformance] sweep subprocess exceeded timeout — parsing captured serial.",
            true,
        )?;
        Value::Null
    } else {
        response.get("returncode").cloned().unwrap_or(Value::Null)
    };
    let log = run.join(format!("{pa}_serial.log"));
    if !log.is_file() {
        emit(
            h,
            format!(
                "[conformance] no serial log at {} — {}",
                log.display(),
                crate::vm::no_slot(&run).unwrap_or_else(|| "did the guest boot?".into())
            ),
            true,
        )?;
        return Ok(2);
    }
    let serial = parse(root, "read_serial", json!({"path":log}))?
        .as_str()
        .ok_or("invalid serial response")?
        .to_owned();
    let parsed = parse(root, "kmtest", json!({"text":serial}))?;
    let results = parsed[0]
        .as_array()
        .ok_or("invalid parsed results")?
        .clone();
    let done = parsed[1].clone();
    let bug = parsed[2].clone();
    let badset = parse(root, "bad", json!({}))?;
    let bads = badset.as_array().ok_or("invalid BAD set")?;
    let ok = results.iter().filter(|r| r["status"] == "OK").count();
    let bad = results
        .iter()
        .filter(|r| bads.contains(&r["status"]))
        .count();
    let asserts = crate::verdict::kernel_asserts(&serial);
    let mut lines = Vec::new();
    for r in &results {
        lines.push(
            parse(root, "format", json!({"result":r}))?
                .as_str()
                .ok_or("invalid formatted row")?
                .to_owned(),
        )
    }
    let rp = run.join("kmtest-results.txt");
    fs::write(&rp, format!("{}\n", lines.join("\n")))?;
    let state = run.join("hang-cpustate.txt");
    let mut pcs = Vec::new();
    if state.is_file() {
        pcs = crate::verdict::symbolicate_cpu_state(
            root,
            arch,
            &txt(&state)?,
            serial.contains("ntkrnlmp.exe"),
            &serial,
        );
        if !pcs.is_empty() {
            writeln!(
                OpenOptions::new().append(true).open(&state)?,
                "\n=== symbolicated ===\n{}",
                pcs.join("\n")
            )?;
        }
        emit(
            h,
            format!(
                "[conformance] guest was WEDGED — vCPU state: {}",
                state.display()
            ),
            false,
        )?;
    }
    if smp > 0 {
        let k =
            regex::Regex::new(r"(?i)\[FLDR\] load \S*[\\/](ntkrnlmp\.exe|ntoskrnl\.exe)").unwrap();
        let hal = regex::Regex::new(r"(?i)\[FLDR\] load \S*[\\/](halmp\.dll|hal\.dll)").unwrap();
        let kernel = k.captures(&serial).map(|x| x[1].to_lowercase());
        let hal = hal.captures(&serial).map(|x| x[1].to_lowercase());
        if kernel.as_deref().is_some_and(|x| x != "ntkrnlmp.exe")
            || hal.as_deref().is_some_and(|x| x != "halmp.dll")
        {
            emit(h,format!("[conformance] --smp {smp} did NOT get the MP pair: {kernel:?} + {hal:?}. Serial: {}",log.display()),true)?;
            return Ok(2);
        }
        emit(
            h,
            format!("[conformance] MP pair confirmed on serial: {kernel:?} + {hal:?}"),
            false,
        )?;
    }
    let cpus = observed_cpus(&serial);
    if smp > 1 && cpus.is_some_and(|c| i64::from(c) != smp) {
        emit(h,format!("[conformance] --smp {smp} but the guest's active set has {} processor(s); this is not an SMP result. Serial: {}",cpus.unwrap_or(0),log.display()),true)?;
        return Ok(2);
    }
    let probes = probe_verdicts(&root.join(format!("build-{arch}")), &serial);
    for (name, why) in &probes {
        emit(h, format!("[conformance] co-booted {name}: {why}"), false)?;
    }
    let probe_red: Vec<String> = probes
        .iter()
        .filter(|(_, why)| !why.starts_with("PASS"))
        .map(|(n, why)| format!("{n}: {why}"))
        .collect();
    // What no baseline can excuse. A baseline says which failure COUNTS are already known, so
    // without one those stay report-only; a guest that died, wedged or lost a system process
    // is broken whatever the counts are. (Three of eight smp 4 boots hung and exited 0.)
    let faults = system_process_faults(&serial);
    let mut broken = Vec::new();
    if !bug.is_null() {
        broken.push(format!("BUGCHECK: {}", bug.as_str().map_or_else(|| bug.to_string(), str::to_owned)));
    } else if done.is_null() {
        broken.push("SWEEP DID NOT FINISH".to_owned());
    }
    let refused = crate::smoke_checks::tripwire_check(&serial, root);
    if let Some(why) = refused["detail"].as_str() {
        broken.push(why.to_owned());
    }
    if !faults.is_empty() {
        broken.push(format!("SYSTEM PROCESS CRASHED: {}", faults.join(", ")));
    }
    let have = bp.is_file();
    let base = if have {
        parse(root, "load_baseline", json!({"path":bp}))?
    } else {
        json!({})
    };
    let mut regress = if have {
        parse(root, "compare", json!({"results":results,"base":base}))?
    } else {
        json!([])
    };
    if write {
        // rows this run writes are accepted, not regressions: a reseed must not
        // fail on the very change it banks (an --only run still fails on the rest)
        if let Some(list) = regress.as_array_mut() {
            list.retain(|line| {
                let name = line.as_str().unwrap_or("").split(':').next().unwrap_or("");
                !only.is_empty() && !only.iter().any(|o| o.as_str() == Some(name))
            });
        }
    }
    let newly_ok: Vec<&Value> = results
        .iter()
        .filter(|r| {
            r["status"] == "OK"
                && (base.get(s(r, "name")).is_none()
                    || bads.contains(&base[s(r, "name")]["status"]))
        })
        .collect();
    let (newpasses, incomplete) = split_new_passes(&newly_ok);
    if write {
        let previous = if have { txt(&bp)? } else { String::new() };
        let selected: Vec<Value> = results
            .iter()
            .filter(|r| only.is_empty() || only.contains(&r["name"]))
            .cloned()
            .collect();
        let note = parse(
            root,
            "lowering_note",
            json!({"results":selected,"base":base}),
        )?;
        if let Some(note) = note.as_str() {
            emit(h, note, false)?;
        }
        let text = if !only.is_empty() {
            let m = parse(
                root,
                "merge_rows",
                json!({"text":previous,"results":results,"only":only}),
            )?;
            if let Some(r) = m["refusal"].as_str() {
                emit(h, r, true)?;
                return Ok(2);
            }
            s(&m, "text").to_owned()
        } else {
            if have {
                let refusal = parse(
                    root,
                    "coverage_refusal",
                    json!({"results":results,"base":base,"force":flag(args,"force_baseline")}),
                )?;
                if let Some(r) = refusal.as_str() {
                    emit(h, r, true)?;
                    return Ok(2);
                }
            }
            let mut blines = Vec::new();
            for r in &results {
                let flaky = parse(root, "flaky_of", json!({"text":previous,"name":r["name"]}))?;
                let varies = parse(
                    root,
                    "count_varies_of",
                    json!({"text":previous,"name":r["name"]}),
                )?;
                blines.push(
                    parse(
                        root,
                        "format",
                        json!({"result":r,"flaky":flaky,"count_varies":varies}),
                    )?
                    .as_str()
                    .ok_or("invalid baseline row")?
                    .to_owned(),
                )
            }
            format!("# kmtest conformance baseline — parse_kmtest_serial.py format\n# arch={arch}{}  generated by `vibeos-cli conformance --arch {arch}{} --write-baseline`\n{}\n",if smp>1{format!(" smp={smp}")}else{String::new()},if smp>1{format!(" --smp {smp}")}else{String::new()},blines.join("\n"))
        };
        fs::create_dir_all(bp.parent().unwrap())?;
        fs::write(&bp, text)?;
        emit(
            h,
            format!("[conformance] baseline written: {}", bp.display()),
            false,
        )?;
    }
    let mut summary = json!({"suite":"kmtest","arch":arch,"pytest_arch":pa,"smp":smp,"cpus":cpus,"mp_kernel":serial.contains("ntkrnlmp.exe"),"writable_root":serial.contains("ArcBootDeviceName=ramdisk(0)"),"launched":results.len(),"ok":ok,"bad":bad,"sweep_done":done,"bugcheck":bug,"kernel_asserts":asserts,"sweep_rc":sweep_rc,"elapsed_s":(elapsed*10.).round()/10.,"have_baseline":have,"regressions":regress,"new_passes":newpasses,"results_file":rp,"serial_log":log,"serial_log_live":log,"hang_cpustate":if state.is_file(){json!(state)}else{Value::Null},"hang_pcs":pcs});
    let media = crate::smoke_like::media_path(root, pa, &e);
    summary["media_source"] = vibeos_build::provenance::media_source(root, pa, &media);
    summary
        .as_object_mut()
        .unwrap()
        .extend(vibeos_build::cli_artifacts::tree_fields(&run, Some(root)));
    summary["probes"] = json!(probes
        .iter()
        .map(|(n, w)| json!({"name": n, "verdict": w}))
        .collect::<Vec<_>>());
    summary["system_process_faults"] = json!(faults);
    fs::write(
        run.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    let shape=parse(root,"round_shape",json!({"bugcheck":bug,"results":results,"done_line":done,"regressions":regress,"serial":serial}))?.as_str().ok_or("invalid round shape")?.to_owned();
    let (sha, dirty) = crate::farm::git_state(root, &e)?;
    let ev = crate::verdict::wedge_evidence(&serial);
    let mut rec = summary.clone();
    for (k,v) in json!({"ts":crate::farm::now_tag(),"shape":shape,"sha":sha,"tripwire":env(a)?.get("VIBEOS_TRIPWIRE").cloned().unwrap_or_default(),"run_dir":run,"census_stuck":ev["census_stuck"],"lockdep_hits":ev["lockdep"],"cswitch_hits":ev["cswitch"],"census_lines":ev["lines"],"wait_profile":serial.contains("[CENSUS] wait profile:"),"rust_panics":serial.matches("*** RUST PANIC").count()}).as_object().unwrap(){rec[k]=v.clone();}
    let fd = farm(a, &e);
    if shape != "clean" {
        if let Some(kept) = preserve(root, &fd, &run, arch, &shape, &e)? {
            rec["preserved"] = json!(kept);
        }
    }
    crate::farm::append_record(&ledger(a, &e), &rec)?;
    rounds.push(rec.clone());
    let sigs = h.call("conformance_signatures", json!({"record":rec}))?;
    // The gate's conformance lane reads these back for a retried lane's first attempt
    // (first_attempt.rs), so a summary names its own failure, not only the ledger row.
    let mut signed = summary.clone();
    signed["shape"] = json!(shape);
    signed["sigs"] = sigs.clone();
    fs::write(run.join("summary.json"), serde_json::to_vec_pretty(&signed)?)?;
    h.call("ledger_append",json!({"repo":root,"cmd":"conformance","arch":arch,"verdict":if shape=="clean"{"OK"}else{"FAIL"},"classification":shape,"duration_ms":(elapsed*1000.) as u64,"extra":{"suite":"kmtest","smp":smp,"cpus":summary["cpus"],"mp_kernel":summary["mp_kernel"],"launched":results.len(),"ok":ok,"bad":bad,"bugcheck":bug,"have_baseline":have,"regressions":regress,"new_passes":newpasses,"sigs":sigs,"dirty":dirty,"run_id":run.file_name().unwrap_or_default().to_string_lossy(),"preserved":rec["preserved"]}}))?;
    emit(h,format!("\nconformance kmtest {arch} — launched={} ok={ok} bad={bad} sweep={} ({elapsed:.0}s)\n  results: {}\n  summary: {}",results.len(),if done.is_null(){"DID NOT FINISH"}else{"done"},rp.display(),run.join("summary.json").display()),false)?;
    for why in &broken {
        emit(h, format!("  {why}"), false)?;
    }
    // A co-booted probe is red on its own terms, not as a kmtest regression.
    if !probe_red.is_empty() {
        emit(
            h,
            format!("  CO-BOOTED PROBE RED: {}", probe_red.join("; ")),
            false,
        )?;
    }
    let broken = !broken.is_empty() || !probe_red.is_empty();
    if !have {
        emit(
            h,
            format!(
                "  no baseline at {} — pass --write-baseline to seed it.",
                bp.display()
            ),
            false,
        )?;
        return Ok(i64::from(broken && !flag(args, "report_only")));
    }
    if !newpasses.is_empty() {
        emit(
            h,
            format!("  NEW PASSES: {}", serde_json::to_string(&newpasses)?),
            false,
        )?;
    }
    if !incomplete.is_empty() {
        emit(h, format!("  NEW, BUT NOT A CLEAN PASS: {}", incomplete.join(", ")), false)?;
    }
    // Fail loud by default: a red ratchet used to exit 0 unless --gate was passed,
    // and recorded verdict OK on a sweep with 105 of 105 tests bad. --report-only
    // keeps exit 0 for probes that read summary.json themselves; the runner still
    // writes a WARN verdict naming every reason.
    let fail = i64::from(!flag(args, "report_only"));
    let mut code = if broken { fail } else { 0 };
    if !asserts.is_empty() {
        emit(
            h,
            format!("  KERNEL ASSERTIONS FAILED: {}", asserts.join("\n    ")),
            false,
        )?;
        code = fail;
    }
    if bad > 0 {
        emit(
            h,
            format!("  BAD LAUNCHES: {bad} test(s) did not end cleanly"),
            false,
        )?;
        code = fail;
    }
    if !regress.as_array().is_none_or(Vec::is_empty) {
        emit(h, format!("  RATCHET REGRESSIONS: {regress}"), false)?;
        return Ok(fail);
    }
    if code == 0 {
        emit(h, "  ratchet holds: no regressions vs baseline.", false)?;
    }
    Ok(code)
}
fn seed(root: &Path, a: &Value, args: &Value, rounds: &[Value], h: &mut dyn Host) -> Result<i64> {
    let bp = baseline(root, a, args);
    if !bp.is_file() {
        emit(h,format!("[conformance] --seed-asserts needs an existing baseline at {}; seed the counts first with --write-baseline",bp.display()),true)?;
        return Ok(2);
    }
    let mut rows = Vec::new();
    for r in rounds {
        let run = Path::new(s(r, "run_dir"));
        if !run.is_dir() {
            continue;
        }
        let logs: Vec<_> = serials(run)?
            .into_iter()
            .filter(|p| {
                p.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .ends_with("_serial.log")
            })
            .collect();
        if let Some(log) = logs.first() {
            let serial = parse(root, "read_serial", json!({"path":log}))?;
            let p = parse(root, "kmtest", json!({"text":serial}))?;
            if p[0].as_array().is_some_and(|r| !r.is_empty()) {
                rows.push(p[0].clone());
            }
        }
    }
    if rows.len() < 3 {
        emit(h,format!("[conformance] --seed-asserts: only {} round(s) left an archived serial log with results; need 3. Nothing written.",rows.len()),true)?;
        return Ok(2);
    }
    let seeded = parse(
        root,
        "seed_asserts",
        json!({"text":txt(&bp)?,"rounds":rows}),
    )?;
    fs::write(&bp, seeded[0].as_str().ok_or("invalid seeded text")?)?;
    emit(h, seeded[1].as_str().unwrap_or(""), false)?;
    emit(
        h,
        format!("[conformance] identity floor written: {}", bp.display()),
        false,
    )?;
    Ok(0)
}
pub fn run(root: &Path, a: &Value, h: &mut dyn Host) -> Result<Value> {
    if a.get("suite")
        .and_then(Value::as_str)
        .is_some_and(|suite| suite != "kmtest")
    {
        return Err(Error::new("conformance only supports the kmtest suite"));
    }
    let mut args = a.get("args").cloned().unwrap_or_else(|| a.clone());
    let repeat = n(&args, "repeat", 0);
    let seed_asserts = flag(&args, "seed_asserts");
    let mut rounds: Vec<Value> = a
        .get("rounds")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if seed_asserts && repeat < 3 {
        emit(h,"[conformance] --seed-asserts needs --repeat 3 or more: fewer rounds cannot distinguish a bistable assertion from a stable one.",true)?;
        return Ok(json!({"code":2,"rounds":rounds}));
    }
    if repeat <= 1 {
        let code = once(root, a, &args, h, &mut rounds)?;
        return Ok(json!({"code":code,"rounds":rounds}));
    }
    let mut worst = 0;
    let mut no_launch = 0;
    for i in 0..repeat {
        if i > 0 {
            args["no_build"] = json!(true)
        }
        emit(
            h,
            format!(
                "\n=== conformance round {}/{} ({}) ===",
                i + 1,
                repeat,
                s(&args, "arch")
            ),
            false,
        )?;
        let built = !flag(&args, "no_build");
        let before = rounds.len();
        let rc = match once(root, a, &args, h, &mut rounds) {
            Ok(rc) => rc,
            Err(e) => {
                emit(
                    h,
                    format!("[conformance] round {} raised {e} — continuing", i + 1),
                    true,
                )?;
                worst = worst.max(1);
                if built && rounds.len() == before {
                    emit(h,"[conformance] ABORTING the soak: the build round failed; further rounds would boot stale media.",true)?;
                    break;
                }
                continue;
            }
        };
        worst = worst.max(rc);
        if built && rc != 0 && rounds.len() == before {
            emit(h,"[conformance] ABORTING the soak: the build round failed; further rounds would boot stale media.",true)?;
            break;
        }
        if rounds.last().is_some_and(|r| r["launched"] == 0) {
            no_launch += 1;
            if no_launch >= 3 {
                emit(h,"[conformance] ABORTING the soak: 3 consecutive rounds launched ZERO tests. Rebuild and provision this worktree before continuing.",true)?;
                worst = worst.max(1);
                break;
            }
        } else {
            no_launch = 0
        }
    }
    let mut counts = BTreeMap::new();
    for r in &rounds {
        *counts.entry(s(r, "shape").to_owned()).or_insert(0usize) += 1;
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    emit(
        h,
        format!(
            "\n=== soak roll-up: {} round(s) -> {} ===",
            rounds.len(),
            ledger(a, &env(a)?).display()
        ),
        false,
    )?;
    for (shape, count) in counts {
        emit(h, format!("  {count:>3}  {shape}"), false)?
    }
    if seed_asserts {
        worst = worst.max(seed(root, a, &args, &rounds, h)?)
    }
    Ok(json!({"code":worst,"rounds":rounds}))
}
pub fn dispatch(root: &Path, request: &Value, h: &mut dyn Host) -> Result<Value> {
    let a = request.get("kwargs").unwrap_or(request);
    match s(request, "op") {
        "conformance_run" => run(root, a, h),
        "conformance_seed_rounds" => Ok(json!(seed(
            root,
            a,
            a.get("args").unwrap_or(a),
            a.get("rounds")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]),
            h
        )?)),
        "conformance_append_round" => {
            crate::farm::append_record(
                &ledger(a, &env(a)?),
                a.get("record").ok_or("missing conformance record")?,
            )?;
            Ok(Value::Null)
        }
        "conformance_media_payload_gap" => Ok(json!(media_payload_gap(
            Path::new(s(a, "build_dir")),
            s(a, "arch"),
            a["require_cobooted"] == true,
        ))),
        "conformance_provisioning_gaps" => Ok(json!(provisioning_gaps(root, s(a, "arch")))),
        "conformance_cache_bools" => Ok(json!(cache_bools(Path::new(s(a, "path"))))),
        "conformance_check_freshness" => freshness(root, a, s(a, "arch"), &env(a)?),
        _ => Err(Error::new("unknown conformance orchestration operation")),
    }
}
/// `status` is OK for any test that ran to its end, failed checks included, so a new row with a
/// failed or skipped check is not a new pass: name it with its counts.
fn split_new_passes(rows: &[&Value]) -> (Vec<Value>, Vec<String>) {
    let (mut clean, mut rest) = (Vec::new(), Vec::new());
    for r in rows {
        let n = |k: &str| r[k].as_i64().unwrap_or(0);
        if n("fail") == 0 && n("skip") == 0 {
            clean.push(r["name"].clone());
        } else {
            let name = r["name"].as_str().unwrap_or("?");
            rest.push(format!("{name} (fail={} skip={})", n("fail"), n("skip")));
        }
    }
    (clean, rest)
}

#[cfg(test)]
mod new_pass_tests {
    use super::*;
    #[test]
    fn a_new_row_with_failed_or_skipped_checks_is_not_a_new_pass() {
        // 20261220-122929-1MIOjM listed both of these under NEW PASSES.
        let rows = [
            json!({"name":"MmUnmapFlush","status":"OK","pass":12,"fail":0,"skip":0}),
            json!({"name":"HalPciConfig","status":"OK","pass":6,"fail":4,"skip":0}),
            json!({"name":"MmFlushImage","status":"OK","pass":2,"fail":0,"skip":1}),
        ];
        let (clean, rest) = split_new_passes(&rows.iter().collect::<Vec<_>>());
        assert_eq!(clean, [json!("MmUnmapFlush")]);
        assert_eq!(rest, ["HalPciConfig (fail=4 skip=0)", "MmFlushImage (fail=0 skip=1)"]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_and_non_payload_media_refused() {
        let d = tempfile::tempdir().unwrap();
        assert!(media_payload_gap(d.path(), "arm64", false)
            .unwrap()
            .contains("missing"));
        fs::write(
            d.path().join("payload-selection.json"),
            r#"{"payloads":[]}"#,
        )
        .unwrap();
        assert!(media_payload_gap(d.path(), "arm64", false)
            .unwrap()
            .contains("not 'kmtest'"));
        fs::write(
            d.path().join("payload-selection.json"),
            r#"{"payloads":["kmtest"]}"#,
        )
        .unwrap();
        fs::write(
            d.path().join("CMakeCache.txt"),
            "ENABLE_ROSTESTS:BOOL=OFF\nENABLE_ROSTESTS_KMTESTS:BOOL=OFF\n",
        )
        .unwrap();
        assert!(media_payload_gap(d.path(), "arm64", false)
            .unwrap()
            .contains("without the kmtest corpus"));
    }
    #[test]
    fn conformance_media_holds_exactly_kmtest_and_the_arch_probes() {
        let d = tempfile::tempdir().unwrap();
        let with = |names: &str, arch: &str, gate: bool| {
            fs::write(
                d.path().join("payload-selection.json"),
                format!(r#"{{"payloads":{names}}}"#),
            )
            .unwrap();
            media_payload_gap(d.path(), arch, gate)
        };
        assert_eq!(conformance_payloads("amd64"), "kmtest,tebswitch32");
        assert_eq!(conformance_payloads("arm64"), "kmtest,viewprot");
        assert_eq!(conformance_payloads("i386"), "kmtest");
        assert!(with(r#"["kmtest","tebswitch32"]"#, "amd64", true).is_none());
        assert!(with(r#"["tebswitch32","kmtest"]"#, "amd64", true).is_none());
        assert!(with(r#"["kmtest","viewprot"]"#, "arm64", true).is_none());
        let gap = with(r#"["kmtest"]"#, "arm64", true).unwrap();
        assert!(gap.contains("(missing: viewprot)"), "{gap}");
        assert!(
            gap.contains(
                "VIBEOS_PAYLOAD=kmtest,viewprot ./vibeos-cli build --arch arm64 --kmtests"
            ),
            "{gap}"
        );
        assert!(with(r#"["kmtest"]"#, "i386", true).is_none());
        assert!(with(r#"["kmtest","tebswitch32","viewprot"]"#, "amd64", true).is_some());
        assert!(with(r#"["kmtest","tebswitch32"]"#, "arm64", false).is_some());
        // A bare kmtest image is fine by hand, but the gate must carry the guard.
        assert!(with(r#"["kmtest"]"#, "amd64", false).is_none());
        assert!(with(r#"["kmtest"]"#, "amd64", true).is_some());
        // Never a superset.
        assert!(with(
            r#"["kmtest","tebswitch32","viewprot","doom"]"#,
            "amd64",
            false
        )
        .is_some());
        assert!(with(r#"["kmtest","doom"]"#, "amd64", false).is_some());
    }
    #[test]
    fn the_sweep_drains_every_cobooted_probe_on_the_media() {
        let d = tempfile::tempdir().unwrap();
        let media = |names: &str| {
            fs::write(
                d.path().join("payload-selection.json"),
                format!(r#"{{"payloads":{names}}}"#),
            )
            .unwrap();
        };
        media(r#"["kmtest","tebswitch32"]"#);
        assert_eq!(drained_payloads(d.path(), "amd64"), "kmtest,tebswitch32");
        // A hand-built kmtest-only image drains kmtest alone.
        media(r#"["kmtest"]"#);
        assert_eq!(drained_payloads(d.path(), "amd64"), "kmtest");
        // Not this arch's probe: never drained (nor accepted by the media check).
        media(r#"["kmtest","tebswitch32"]"#);
        assert_eq!(drained_payloads(d.path(), "arm64"), "kmtest");
    }
    #[test]
    fn a_cobooted_probe_is_graded_on_its_own_and_a_missing_done_is_red() {
        let d = tempfile::tempdir().unwrap();
        let verdict = |serial: &str| probe_verdicts(d.path(), serial);
        fs::write(
            d.path().join("payload-selection.json"),
            r#"{"payloads":["kmtest"]}"#,
        )
        .unwrap();
        assert!(
            verdict("[TEBSWITCH] done FAIL x\n").is_empty(),
            "not on the media: not graded"
        );
        fs::write(
            d.path().join("payload-selection.json"),
            r#"{"payloads":["kmtest","tebswitch32"]}"#,
        )
        .unwrap();
        let one = |serial: &str| verdict(serial).remove(0).1;
        assert!(one("[TEBSWITCH] start\n[TEBSWITCH] done PASS checks=9\n").starts_with("PASS"));
        assert!(one("[TEBSWITCH] done FAIL checks=3 first=worker 1\n").starts_with("PROBE_FAIL"));
        assert!(one("[TEBSWITCH] start workers=8\n[KMTEST-SWEEP] done\n").starts_with("PROBE_HUNG"));
        assert!(one("*** BUGCHECK: 0x1E\n").starts_with("PROBE_NEVER_RAN"));
        let lost = one("[KI-EXC] explorer.exe teb=7f0 code=c0000006 rip=1\n[EXPLORER] startup: StartupHasBeenRun already set -- SKIP\n");
        assert!(
            lost.contains("explorer ended with 0xC0000006"),
            "{lost}"
        );
        fs::write(
            d.path().join("payload-selection.json"),
            r#"{"payloads":["kmtest","viewprot"]}"#,
        )
        .unwrap();
        assert!(verdict("[VIEWPROT] start\n[VIEWPROT] done PASS rows=342\n")
            .remove(0)
            .1
            .starts_with("PASS"));
        assert!(verdict("[VIEWPROT] start\n[VIEWPROT] done FAIL rows=342\n")
            .remove(0)
            .1
            .starts_with("PROBE_FAIL"));
    }
    #[test]
    fn missing_freshness_evidence_fails_loud() {
        let d = tempfile::tempdir().unwrap();
        let a = json!({"cfgs":{"arm64":{"boot_media_rel":"livecd.iso","staged_bins_rel":[],"needs_mkramdisk":false}}});
        let v = freshness(d.path(), &a, "arm64", &BTreeMap::new()).unwrap();
        assert!(!flag(&v, "fresh"));
    }
    #[test]
    fn old_stamp_without_scope_hashes_cannot_bank_freshness() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("livecd.iso"), b"old media").unwrap();
        let build = d.path().join("build-arm64");
        fs::create_dir(&build).unwrap();
        fs::write(
            build.join(".vibeos-build-stamp.json"),
            serde_json::to_vec(&json!({
                "arch":"arm64", "ts":1, "git_fingerprint":"old", "rust_src_hash":"old",
                "boot_media":"livecd.iso", "boot_media_sha":"old", "cold":true
            }))
            .unwrap(),
        )
        .unwrap();
        let a = json!({"cfgs":{"arm64":{"boot_media_rel":"livecd.iso","staged_bins_rel":[],"needs_mkramdisk":false}}});
        let v = freshness(d.path(), &a, "arm64", &BTreeMap::new()).unwrap();
        assert!(!flag(&v, "fresh"));
        assert!(!flag(&v, "media_missing"));
        assert!(!v["reasons"].as_array().unwrap().is_empty());
    }
    #[test]
    fn controller_refusal_returns_rounds_dto_without_booting() {
        struct Printing;
        impl Host for Printing {
            fn call(&mut self, op: &str, _args: Value) -> Result<Value> {
                assert_eq!(op, "print", "a preflight refusal must not launch commands");
                Ok(Value::Null)
            }
        }
        let old = json!({"shape":"clean","launched":1});
        let result = run(
            Path::new("/unused"),
            &json!({"args":{"seed_asserts":true,"repeat":2},"rounds":[old]}),
            &mut Printing,
        )
        .unwrap();
        assert_eq!(result["code"], 2);
        assert_eq!(result["rounds"], json!([old]));
    }
}

// Extract the existing pytest arch match in once() into this helper, then set
// `let pa = pytest_arch(raw);`. Replaces Python _PYTEST_ARCH implementation tests.
fn pytest_arch(raw: &str) -> &str {
    match raw {
        "amd64" => "amd64-uefi",
        _ => raw,
    }
}
#[cfg(test)]
mod arch_policy_controls {
    use super::*;
    #[test]
    fn pytest_arch_normalization_preserves_explicit_variants() {
        assert_eq!(pytest_arch("amd64"), "amd64-uefi");
        assert_eq!(pytest_arch("arm64"), "arm64");
        assert_eq!(pytest_arch("amd64-uefi"), "amd64-uefi");
    }
}

// Append to conformance_run.rs. Fixtures manufacture only external authority
// inputs (build rc / raw serial); source and media freshness are always native.
#[cfg(test)]
mod controller_fixture_tests {
    use super::*;
    use std::process::Command;
    struct Fixture {
        _tmp: tempfile::TempDir,
        repo: PathBuf,
        options: Value,
        baseline: PathBuf,
        host: Authority,
    }
    struct Authority {
        outputs: PathBuf,
        serials: Vec<String>,
        sweeps: usize,
        build_rc: i64,
        commands: Vec<Value>,
        ledgers: Vec<Value>,
        printed: Vec<String>,
    }
    impl Host for Authority {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            match op {
                "print" => {
                    self.printed.push(s(&a, "text").into());
                    Ok(Value::Null)
                }
                "create_run_dir" => {
                    let p = self.outputs.join(format!("round-{}", self.commands.len()));
                    fs::create_dir_all(&p)?;
                    Ok(json!(p))
                }
                "command" => {
                    self.commands.push(a.clone());
                    let argv = a["argv"].as_array().ok_or("missing argv")?;
                    if argv.iter().any(|x| x == "build") {
                        return Ok(json!({"returncode":self.build_rc,"timed_out":false}));
                    }
                    assert!(argv.iter().any(|x| x == "pytest"));
                    assert!(argv.iter().any(|x| x == "--skip-clean-build"));
                    let env = &a["env"];
                    let run = Path::new(s(env, "VIBEOS_ARTIFACT_DIR"));
                    assert!(!run.as_os_str().is_empty());
                    assert_eq!(env["VIBEOS_SERIAL_TIMESTAMPS"], "1");
                    assert!(s(env, "VIBEOS_TRIPWIRE").contains("QUIET"));
                    let index = self.sweeps.min(self.serials.len() - 1);
                    self.sweeps += 1;
                    // The actual pytest arch is authoritative for the log name.
                    let idx = argv.iter().position(|x| x == "--arch").unwrap();
                    let arch = argv[idx + 1].as_str().unwrap();
                    fs::write(run.join(format!("{arch}_serial.log")), &self.serials[index])?;
                    Ok(json!({"returncode":0,"timed_out":false}))
                }
                "conformance_signatures" => Ok(json!([])), // existing reporting parser boundary
                "ledger_append" => {
                    self.ledgers.push(a);
                    Ok(Value::Null)
                }
                _ => Err(Error::new(format!("unexpected fixture callback {op}"))),
            }
        }
    }
    fn git(root: &Path, args: &[&str]) {
        let r = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .unwrap();
        assert!(
            r.status.success(),
            "git {:?}: {}",
            args,
            String::from_utf8_lossy(&r.stderr)
        );
    }
    impl Fixture {
        fn new(baseline: Option<&str>, serials: Vec<String>) -> Self {
            Self::for_arch("arm64", baseline, serials)
        }
        fn for_arch(arch: &str, baseline: Option<&str>, serials: Vec<String>) -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let repo = tmp.path().join("repo");
            let build = repo.join(format!("build-{arch}"));
            fs::create_dir_all(&build).unwrap();
            fs::create_dir_all(repo.join(".build-tools/llvm-mingw")).unwrap();
            fs::create_dir_all(repo.join("tools/payloads/kmtest")).unwrap();
            fs::write(
                repo.join(format!("tools/payloads/kmtest/kmtest-sweep-{arch}.exe")),
                b"fixture",
            )
            .unwrap();
            fs::create_dir_all(repo.join("qemu")).unwrap();
            for file in ["QEMU_EFI.fd", "efivars.fd"] {
                fs::write(repo.join("qemu").join(file), b"opaque fixture").unwrap();
            }
            fs::write(repo.join("source.c"), "int fixture;\n").unwrap();
            fs::write(repo.join(".gitignore"), "build-*/\n.build-tools/\n").unwrap();
            fs::write(build.join("livecd.iso"), b"fixture media").unwrap();
            // What the gate builds for this arch: kmtest plus its co-booted probes.
            let wanted = conformance_payloads(arch);
            let media: Vec<&str> = wanted.split(',').collect();
            fs::write(
                build.join("payload-selection.json"),
                json!({ "payloads": media }).to_string(),
            )
            .unwrap();
            let bp = repo.join(format!("tools/conformance-baseline/{arch}/kmtest.txt"));
            if let Some(text) = baseline {
                fs::create_dir_all(bp.parent().unwrap()).unwrap();
                fs::write(&bp, text).unwrap();
            }
            git(&repo, &["init", "-q"]);
            git(&repo, &["config", "user.email", "test@example.invalid"]);
            git(&repo, &["config", "user.name", "native fixture"]);
            git(&repo, &["add", "-A"]);
            git(&repo, &["commit", "-qm", "fixture"]);
            let mut env: BTreeMap<String, String> = std::env::vars().collect();
            env.insert(
                "VIBEOS_ARTIFACT_STORE_ROOT".into(),
                tmp.path().join("store").to_string_lossy().into_owned(),
            );
            let cfg = json!({"boot_media_rel":format!("build-{arch}/livecd.iso"),"staged_bins_rel":[],"needs_mkramdisk":false});
            let stamp=vibeos_build::provenance::dispatch(&repo,&json!({"op":"provenance_make_stamp","kwargs":{"repo":repo,"arch":arch,"cfg":cfg,"cold":true,"ts":1,"env":env}})).unwrap();
            vibeos_build::provenance::dispatch(
                &repo,
                &json!({"op":"provenance_stamp_write","kwargs":{"build_dir":build,"stamp":stamp}}),
            )
            .unwrap();
            let options = json!({"args":{"arch":arch,"no_build":true,"repeat":1,"timeout":1,"write_baseline":false,"smp":0,"gate":true},"env":env,"cfgs":{arch:cfg},"farm_dir":tmp.path().join("farm")});
            let outputs = tmp.path().join("outputs");
            fs::create_dir(&outputs).unwrap();
            Self {
                _tmp: tmp,
                repo,
                options,
                baseline: bp,
                host: Authority {
                    outputs,
                    serials,
                    sweeps: 0,
                    build_rc: 0,
                    commands: Vec::new(),
                    ledgers: Vec::new(),
                    printed: Vec::new(),
                },
            }
        }
        fn run(&mut self) -> Value {
            run(&self.repo, &self.options, &mut self.host).unwrap()
        }
    }
    fn serial(name: &str, pass: u64, fail: u64) -> String {
        format!("[TEBSWITCH] start\n[KMTEST-SWEEP] launch {name}\n[KMTEST:END {name} pass={pass} fail={fail} skip=0]\n[TEBSWITCH] done PASS checks=1\n[VIEWPROT] start\n[VIEWPROT] done PASS rows=1\n[KMTEST-SWEEP] exit {name} code=0\n[KMTEST-SWEEP] done total=1\n")
    }
    #[test]
    fn build_asks_for_corpus_and_failed_first_build_never_sweeps() {
        let mut f = Fixture::new(None, vec![serial("A", 10, 0)]);
        f.options["args"]["no_build"] = json!(false);
        f.options["args"]["repeat"] = json!(3);
        f.host.build_rc = 1;
        let r = f.run();
        assert_eq!(r["code"], 1);
        assert_eq!(r["rounds"], json!([]));
        assert_eq!(f.host.sweeps, 0);
        assert_eq!(f.host.commands.len(), 1);
        let args = f.host.commands[0]["argv"].as_array().unwrap();
        assert!(args.contains(&json!("--kmtests")));
        assert!(!args.contains(&json!("--up-kernel")));
        assert_eq!(
            f.host.commands[0]["env"]["VIBEOS_PAYLOAD"],
            json!(conformance_payloads("arm64"))
        );
        assert!(f.host.ledgers.is_empty());
    }
    #[test]
    fn only_without_write_refuses_before_any_build_or_sweep() {
        let mut f = Fixture::new(None, vec![serial("A", 10, 0)]);
        f.options["args"]["only"] = json!(["A"]);
        f.options["args"]["no_build"] = json!(false);
        assert_eq!(f.run()["code"], 2);
        assert!(f.host.commands.is_empty());
        assert!(f.host.ledgers.is_empty());
    }
    #[test]
    fn three_consecutive_empty_rounds_abort_but_isolated_ones_do_not() {
        let mut empty = Fixture::new(None, vec!["guest progress\n".into()]);
        empty.options["args"]["repeat"] = json!(20);
        let r = empty.run();
        assert_eq!(r["code"], 1);
        assert_eq!(r["rounds"].as_array().unwrap().len(), 3);
        assert_eq!(empty.host.sweeps, 3);
        assert_eq!(empty.host.ledgers.len(), 3);
        let mut isolated = Fixture::new(
            None,
            vec![
                "guest progress\n".into(),
                serial("A", 10, 0),
                "guest progress\n".into(),
                serial("A", 10, 0),
            ],
        );
        isolated.options["args"]["repeat"] = json!(4);
        let r = isolated.run();
        assert_eq!(r["rounds"].as_array().unwrap().len(), 4);
        assert_eq!(isolated.host.sweeps, 4);
    }
    #[test]
    fn no_baseline_excuses_counts_but_never_a_broken_guest() {
        // Unknown failure counts stay report-only.
        assert_eq!(Fixture::new(None, vec![serial("A", 9, 1)]).run()["code"], 0);
        let good = serial("A", 10, 0);
        let hung = good.replace("[TEBSWITCH] done PASS checks=1\n", "");
        let amd64 = "[KI-EXC] services.exe teb=000007fffffac000 code=0xc0000005 addr=0 rip=0\n";
        let i386 = "[KI-EXC] lsass.exe second chance: code=0xc0000005 addr=0 eip=0\n";
        for (log, why) in [
            (hung, "PROBE_HUNG"),
            (format!("{amd64}{good}"), "SYSTEM PROCESS CRASHED: services.exe code=0xc0000005"),
            (format!("{i386}{good}"), "SYSTEM PROCESS CRASHED: lsass.exe code=0xc0000005"),
            (
                format!("[TRIPWIRE] ERROR: unknown tripwire token 'NETSTACK=NDIS' (ignored)\n{good}"),
                "refused the tripwire: unknown tripwire token 'NETSTACK=NDIS'",
            ),
            ("guest progress\n".to_owned(), "SWEEP DID NOT FINISH"),
        ] {
            for floor in [None, Some("A OK pass=10 fail=0 skip=0\n")] {
                let mut f = Fixture::for_arch("amd64", floor, vec![log.clone()]);
                assert_eq!(f.run()["code"], 1, "{why}, baseline: {}", floor.is_some());
                assert!(f.host.printed.join("\n").contains(why), "{why}");
                let mut quiet = Fixture::for_arch("amd64", floor, vec![log.clone()]);
                quiet.options["args"]["report_only"] = json!(true);
                assert_eq!(quiet.run()["code"], 0, "{why}, --report-only");
            }
        }
        // A test program's own crash, and the kernel's other [KI-EXC] lines, are not faults.
        let other = "[KI-EXC] kmtest_.exe teb=0 code=0xc0000005\n[KI-EXC] STACK_OVERFLOW dispatch: rsp=0\n";
        assert_eq!(Fixture::for_arch("amd64", None, vec![format!("{other}{good}")]).run()["code"], 0);
        let mut f = Fixture::new(None, vec!["*** BUGCHECK: 0x0000001E\n".into()]);
        let r = f.run();
        assert_eq!(r["code"], 1);
        assert_eq!(f.host.ledgers.len(), 1);
        assert_eq!(f.host.ledgers[0]["verdict"], "FAIL");
        assert_eq!(f.host.ledgers[0]["extra"]["have_baseline"], false);
        assert_eq!(r["rounds"].as_array().unwrap().len(), 1);
    }
    #[test]
    fn a_hung_cobooted_probe_fails_the_stage_without_touching_the_kmtest_ratchet() {
        let floor = "A OK pass=10 fail=0 skip=0\n";
        let green = Fixture::for_arch("amd64", Some(floor), vec![serial("A", 10, 0)]).run();
        assert_eq!(green["code"], 0);
        // The fs bug's shape: the probe starts and never finishes; kmtest is clean.
        let hung = serial("A", 10, 0).replace("[TEBSWITCH] done PASS checks=1\n", "");
        let mut f = Fixture::for_arch("amd64", Some(floor), vec![hung]);
        let r = f.run();
        assert_eq!(r["code"], 1);
        assert_eq!(r["rounds"][0]["regressions"], json!([]));
        assert!(r["rounds"][0]["probes"][0]["verdict"]
            .as_str()
            .unwrap()
            .starts_with("PROBE_HUNG"));
        assert_eq!(
            txt(&f.baseline).unwrap(),
            floor,
            "no baseline moves for a probe"
        );
    }
    #[test]
    fn wholesale_reseed_refuses_coverage_loss_unless_forced() {
        let floor = "A OK pass=10 fail=0 skip=0\nB OK pass=10 fail=0 skip=0\n";
        let mut f = Fixture::new(Some(floor), vec![serial("A", 10, 0)]);
        f.options["args"]["write_baseline"] = json!(true);
        assert_eq!(f.run()["code"], 2);
        assert_eq!(txt(&f.baseline).unwrap(), floor);
        let mut forced = Fixture::new(Some(floor), vec![serial("A", 10, 0)]);
        forced.options["args"]["write_baseline"] = json!(true);
        forced.options["args"]["force_baseline"] = json!(true);
        forced.run();
        let text = txt(&forced.baseline).unwrap();
        assert!(text.contains("A OK"));
        assert!(!text.contains("B OK"));
    }
    #[test]
    fn lowered_floor_is_loud_and_quarantined_identity_survives_reseed() {
        let floor = "A OK pass=10 fail=0 skip=0\n    assert? Example.c:12\n";
        let mut f = Fixture::new(Some(floor), vec![serial("A", 9, 1)]);
        f.options["args"]["write_baseline"] = json!(true);
        f.run();
        assert!(f.host.printed.join("\n").contains("pass 10 -> 9"));
        assert!(txt(&f.baseline).unwrap().contains("assert? Example.c:12"));
    }
    #[test]
    fn a_regression_fails_by_default_and_report_only_opts_out() {
        // 2026-11-21: a sweep with 105/105 bad recorded verdict OK and exit 0
        // because only --gate made a red ratchet exit nonzero.
        let floor = "A OK pass=10 fail=0 skip=0\n";
        let mut f = Fixture::new(Some(floor), vec![serial("A", 9, 1)]);
        f.options["args"]["gate"] = json!(false);
        let r = f.run();
        assert_eq!(r["code"], 1);
        assert!(!r["rounds"][0]["regressions"].as_array().unwrap().is_empty());
        let mut quiet = Fixture::new(Some(floor), vec![serial("A", 9, 1)]);
        quiet.options["args"]["gate"] = json!(false);
        quiet.options["args"]["report_only"] = json!(true);
        assert_eq!(quiet.run()["code"], 0);
        assert!(quiet
            .host
            .printed
            .join("\n")
            .contains("RATCHET REGRESSIONS"));
    }
    #[test]
    fn media_that_launched_nothing_fails_a_hand_run() {
        // roadmap 2026-09-19: zero launches scored every row OK and exited 0 by hand
        let mut f = Fixture::new(
            Some("A OK pass=10 fail=0 skip=0\n"),
            vec!["guest progress\n".into()],
        );
        f.options["args"]["gate"] = json!(false);
        let r = f.run();
        assert_eq!(r["code"], 1);
        assert_eq!(r["rounds"][0]["launched"], 0);
    }
    #[test]
    fn a_reseed_accepts_the_rows_it_writes_but_not_the_others() {
        let floor = "A OK pass=10 fail=0 skip=0\nB OK pass=10 fail=0 skip=0\n";
        let two = || {
            vec![format!(
                "{}{}",
                serial("A", 9, 1).replace("[KMTEST-SWEEP] done total=1\n", ""),
                serial("B", 9, 1)
            )]
        };
        let mut all = Fixture::new(Some(floor), two());
        all.options["args"]["gate"] = json!(false);
        all.options["args"]["write_baseline"] = json!(true);
        assert_eq!(all.run()["code"], 0);
        let mut only_a = Fixture::new(Some(floor), two());
        only_a.options["args"]["gate"] = json!(false);
        only_a.options["args"]["write_baseline"] = json!(true);
        only_a.options["args"]["only"] = json!(["A"]);
        let r = only_a.run();
        assert_eq!(
            r["code"], 1,
            "B's regression was not written, so it still fails"
        );
        let left = r["rounds"][0]["regressions"].to_string();
        assert!(left.contains("B") && !left.contains("\"A:"), "{left}");
    }
    #[test]
    fn stale_source_media_never_reaches_pytest_or_ledger() {
        let mut f = Fixture::new(None, vec![serial("A", 10, 0)]);
        fs::write(f.repo.join("source.c"), "int changed;\n").unwrap();
        assert_eq!(f.run()["code"], 2);
        assert_eq!(f.host.sweeps, 0);
        assert!(f.host.ledgers.is_empty());
    }
    // Insert inside conformance_run::controller_fixture_tests (uses its real Fixture).
    #[test]
    fn an_unset_smp_boots_the_gates_count_and_zero_keeps_one_vcpu() {
        assert_eq!(smp_of(&json!({})), 2);
        assert_eq!(smp_of(&json!({"smp": null})), 2);
        assert_eq!(smp_of(&json!({"smp": 0})), 0);
        assert_eq!(smp_of(&json!({"smp": 4})), 4);
        let root = Path::new("/r");
        assert!(baseline(root, &json!({}), &json!({"arch": "amd64"})).ends_with("amd64/kmtest-smp2.txt"));
        assert!(baseline(root, &json!({}), &json!({"arch": "amd64", "smp": 0})).ends_with("amd64/kmtest.txt"));
    }

    #[test]
    fn the_observed_cpu_count_is_the_ipi_self_tests_active_set() {
        let two = "[SMP] KeIpiGenericCall self-test: worker ran on 0x3 == active set OK";
        let one = "[SMP] KeIpiGenericCall self-test: worker ran on 0x1 == active set OK";
        assert_eq!(observed_cpus(two), Some(2));
        assert_eq!(observed_cpus(one), Some(1));
        assert_eq!(observed_cpus("no self-test line"), None);
    }

    #[test]
    fn ledger_records_the_kernel_observed_in_serial_instead_of_the_smp_flag() {
        // The shipped MP kernel is often booted with no explicit --smp at all.
        let mut mp = Fixture::new(
            None,
            vec![format!(
        "[FLDR] load /reactos/system32/ntkrnlmp.exe\n[FLDR] load /reactos/system32/halmp.dll\n{}",
        serial("A",10,0)
    )],
        );
        mp.options["args"]["smp"] = json!(0);
        let r = mp.run();
        assert_eq!(r["rounds"][0]["smp"], 0);
        assert_eq!(r["rounds"][0]["mp_kernel"], true);
        assert_eq!(mp.host.ledgers[0]["extra"]["mp_kernel"], true);

        // Preserve the existing missing-witness behavior: the loader check refuses
        // an OBSERVED wrong pair; an absent loader witness is not guessed from flags.
        let mut unwitnessed = Fixture::new(None, vec![serial("A", 10, 0)]);
        unwitnessed.options["args"]["smp"] = json!(1);
        let r = unwitnessed.run();
        assert_eq!(r["rounds"][0]["smp"], 1);
        assert_eq!(r["rounds"][0]["mp_kernel"], false);
        assert_eq!(unwitnessed.host.ledgers[0]["extra"]["mp_kernel"], false);
    }
}
