//! `vibeos-cli stress` in the native front door (`tests/qemu/cli/stress.py`): reproduce
//! "host load" as named mechanisms, outside the gate. The SAME media boots through a matrix
//! of one-knob-at-a-time profiles (the table is `stress.rs`), and the failure rate per
//! profile is the diagnosis. A profile that could not be applied is NOT APPLIED, never
//! green. Rows go to the run dir (`rows.jsonl`) and failures keep their artifacts the way
//! `farm` does, so `flake-report`'s ledger sees them too.
//!
//! Each boot is smoke's `smoke_one_boot` through the Router, in-process, with the profile's
//! knobs in the boot's request env (config.rs reads them from there).
//!
//! Divergence from the Python door, deliberate: there the VMs belonged to the native server
//! process, so the pinner -- matching QEMUs by Python's own pid, as parent and in the
//! Windows command line `vibeos-<pid>-` -- could never find them, and `starved-smp` came out
//! NOT APPLIED on every backend. Here the VMs are ours: QEMU is matched among our
//! descendants, and on the Windows host by our pid's uid prefix.
//!
//! And a second: a bad `--profile` or `--sample-pcs` raised `SystemExit("<reason>")`, which
//! the Python door's `_cli_exit_code` turned into exit 1 WITHOUT printing the reason. Here
//! the reason goes to stderr.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use vibeos_build::{build_policy::Environment, Result};

use crate::cli_controller::{request_options, routed, Bindings};
use crate::cli_run::Run;

/// The knob variables a profile owns: each boot sets exactly its own and none of the rest.
const KNOB_ENV: [&str; 5] = [
    "VIBEOS_QEMU_ICOUNT_SHIFT",
    "VIBEOS_TCG_THREAD",
    "VIBEOS_BOOT_TIMEOUT_SCALE",
    "VIBEOS_QEMU_SMP",
    "VIBEOS_QEMU_PC_SAMPLE",
];
const SAMPLES_FILE: &str = "pcsamples.jsonl";

struct Profile {
    name: String,
    mechanism: String,
    env: BTreeMap<String, String>,
    smp: u64,
    pin_cores: u64,
}

impl Profile {
    fn describe(&self) -> String {
        let mut bits: Vec<String> = self.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
        if self.smp != 0 {
            bits.push(format!("-smp {}", self.smp));
        }
        if self.pin_cores != 0 {
            bits.push(format!("pinned to {} host core(s)", self.pin_cores));
        }
        if bits.is_empty() {
            "control".into()
        } else {
            bits.join(", ")
        }
    }
}

/// The CPUs a pinned boot gets: the LAST `cores`, staying off CPU0.
fn affinity(cores: u64) -> (u64, BTreeSet<usize>) {
    let total = std::thread::available_parallelism().map_or(1, |n| n.get());
    let chosen: BTreeSet<usize> = (total.saturating_sub(cores as usize)..total).collect();
    (chosen.iter().map(|c| 1u64 << c).sum(), chosen)
}

/// `(pid, ppid, comm)` of every process.
fn processes() -> Vec<(u32, u32, String)> {
    let mut out = Vec::new();
    for e in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(stat) = fs::read_to_string(e.path().join("stat")) else {
            continue;
        };
        let (Some(open), Some(close)) = (stat.find('('), stat.rfind(')')) else {
            continue;
        };
        let comm = stat[open + 1..close].to_owned();
        let ppid = stat[close + 2..]
            .split_whitespace()
            .nth(1)
            .and_then(|p| p.parse().ok())
            .unwrap_or(0);
        out.push((pid, ppid, comm));
    }
    out
}

/// Pin every qemu-system descendant of `root` to `cpus`; the pids newly pinned.
fn pin_native(root: u32, cpus: &BTreeSet<usize>) -> Vec<u32> {
    let procs = processes();
    let mut ours = BTreeSet::from([root]);
    loop {
        let before = ours.len();
        for (pid, ppid, _) in &procs {
            if ours.contains(ppid) {
                ours.insert(*pid);
            }
        }
        if ours.len() == before {
            break;
        }
    }
    let mut pinned = Vec::new();
    for (pid, _, comm) in procs {
        if pid == root || !ours.contains(&pid) || !comm.starts_with("qemu-system") {
            continue;
        }
        // SAFETY: a zeroed cpu_set_t filled with CPU_SET, for a pid we just read.
        unsafe {
            let mut current: libc::cpu_set_t = std::mem::zeroed();
            if libc::sched_getaffinity(pid as i32, std::mem::size_of::<libc::cpu_set_t>(), &mut current) != 0 {
                continue;
            }
            let mut want: libc::cpu_set_t = std::mem::zeroed();
            for c in cpus {
                libc::CPU_SET(*c, &mut want);
            }
            let same = (0..libc::CPU_SETSIZE as usize).all(|c| libc::CPU_ISSET(c, &current) == libc::CPU_ISSET(c, &want));
            if !same
                && libc::sched_setaffinity(pid as i32, std::mem::size_of::<libc::cpu_set_t>(), &want) == 0
            {
                pinned.push(pid);
            }
        }
    }
    pinned
}

fn on_path(exe: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(exe).is_file()))
}

/// Pin the Windows-host QEMUs whose command line carries `uid_prefix`; the pids pinned.
fn pin_windows(uid_prefix: &str, mask: u64) -> Vec<u32> {
    let ps = format!(
        "Get-CimInstance Win32_Process -Filter \"Name like 'qemu-system-%'\" \
         | Where-Object {{ $_.CommandLine -like '*{uid_prefix}*' }} \
         | ForEach-Object {{ $p = Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue; \
         if ($p -and [int64]$p.ProcessorAffinity -ne {mask}) \
         {{ $p.ProcessorAffinity = [IntPtr]{mask}; Write-Output $_.ProcessId }} }}"
    );
    let run = || {
        std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", &ps])
            .stdin(std::process::Stdio::null())
            .output()
    };
    // WSL interop occasionally fails to LAUNCH the program; that attempt never started, so
    // trying again is safe (backend::retry_interop).
    let out = match crate::backend::retry_interop(run, |r| {
        r.as_ref().is_ok_and(|o| {
            !o.status.success()
                && crate::backend::interop_launch_failed(&String::from_utf8_lossy(&o.stderr))
        })
    }) {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.trim().parse().ok())
        .collect()
}

/// Polls for this process's QEMUs while a boot runs and pins each one once.
struct Pinner {
    stop: Arc<AtomicBool>,
    pinned: Arc<Mutex<BTreeSet<u32>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Pinner {
    fn start(cores: u64) -> Self {
        let (mask, cpus) = affinity(cores);
        let stop = Arc::new(AtomicBool::new(false));
        let pinned = Arc::new(Mutex::new(BTreeSet::new()));
        let (s, p) = (stop.clone(), pinned.clone());
        let thread = std::thread::spawn(move || {
            let me = std::process::id();
            let prefix = format!("vibeos-{me}-");
            let windows = on_path("powershell.exe");
            while !s.load(Ordering::Relaxed) {
                let mut got = pin_native(me, &cpus);
                if windows {
                    got.extend(pin_windows(&prefix, mask));
                }
                if let Ok(mut set) = p.lock() {
                    set.extend(got);
                }
                for _ in 0..20 {
                    if s.load(Ordering::Relaxed) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        });
        Self { stop, pinned, thread: Some(thread) }
    }

    fn finish(mut self) -> BTreeSet<u32> {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        self.pinned.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

/// `time.strftime("%Y%m%d-%H%M%S")`, local time.
fn local_stamp() -> String {
    // SAFETY: localtime_r into a zeroed tm we own.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut tm);
        format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            tm.tm_year + 1900,
            tm.tm_mon + 1,
            tm.tm_mday,
            tm.tm_hour,
            tm.tm_min,
            tm.tm_sec
        )
    }
}

fn farm_dir(env: &Environment) -> PathBuf {
    PathBuf::from(env.get("HOME").cloned().unwrap_or_default()).join("vibeos-flake-farm")
}

/// One boot of `profile`, its own run; the row it contributes.
#[allow(clippy::too_many_arguments)]
fn boot(
    repo: &Path,
    env: &Environment,
    args: &Value,
    arch: &str,
    profile: &Profile,
    idx: u64,
    sha: &str,
    dirty: bool,
) -> Result<Value> {
    let mut run = Run::new("stress", arch)?;
    let media = crate::smoke_like::media_path(repo, arch, env);
    run.extra["media_source"] = vibeos_build::provenance::media_source(repo, arch, &media);
    let mut knobs = profile.env.clone();
    if profile.smp != 0 {
        knobs.insert("VIBEOS_QEMU_SMP".into(), profile.smp.to_string());
    }
    // Exactly these knobs: every other knob variable is removed for this boot.
    let mut boot_env = env.clone();
    for k in KNOB_ENV {
        boot_env.remove(k);
    }
    boot_env.extend(knobs.clone());
    let started = Instant::now();
    let mut options = request_options(repo, args, &boot_env, Some(&run))?;
    // `--until`: a payload's done line keeps the boot running through the payload's own
    // window; the default (the arch boot marker) ends it at the desktop.
    let until = args["until"].as_str().unwrap_or("");
    for (k, v) in [("arch", json!(arch)), ("until", json!(until)), ("fail_on", Value::Null),
                   ("idx", json!(0)), ("total", json!(1))] {
        options[k] = v;
    }
    let run_dir = run.dir.clone();
    let mut bindings = Bindings { repo, run: Some(run) };
    let pinner = (profile.pin_cores != 0).then(|| Pinner::start(profile.pin_cores));
    let result = routed(repo, &json!({"op": "smoke_one_boot", "kwargs": options}), &mut bindings);
    let pinned = pinner.map(Pinner::finish).unwrap_or_default();
    // A matrix cell must never take the matrix down.
    let r = result.unwrap_or_else(|e| {
        json!({"ok": false, "outcome": "stress_error", "classification": "STRESS_ERROR",
               "salient": [format!("{}('{}')", e.kind.as_deref().unwrap_or("Error"), e.message)
                   .chars().take(200).collect::<String>()]})
    });
    let duration = started.elapsed().as_secs_f64();
    if let Some(mut run) = bindings.run.take() {
        run.classification = r["classification"].as_str().unwrap_or("").to_owned();
        let _ = run.finalize(repo);
    }
    let applied = profile.pin_cores == 0 || !pinned.is_empty();
    let salient: Vec<Value> = r["salient"].as_array().into_iter().flatten().take(8).cloned().collect();
    let mut rec = json!({
        "ts": local_stamp(), "arch": arch, "sha": sha, "dirty": dirty,
        "profile": profile.name, "mechanism": profile.mechanism, "knobs": knobs,
        "pinned": pinned, "applied": applied, "boot": idx,
        "ok": r["ok"] == true && applied,
        "outcome": r["outcome"].as_str().unwrap_or(""),
        "classification": if applied { json!(r["classification"].as_str().unwrap_or("")) }
                          else { json!("NOT_APPLIED (no QEMU process was pinned)") },
        "hang_kind": r["hang_kind"], "salient": salient, "screenshot": r["screenshot"],
        "run_dir": run_dir, "duration_s": (duration * 10.0).round() / 10.0,
        "timings": r.get("timings").cloned().unwrap_or_else(|| json!({})),
    });
    let salient_text: Vec<String> = rec["salient"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    for (k, v) in crate::farm::extract_evidence(&run_dir, &salient_text).as_object().into_iter().flatten() {
        rec[k] = v.clone();
    }
    let samples = run_dir.join("boot0").join(SAMPLES_FILE);
    if samples.is_file() {
        let serial = fs::read(run_dir.join("boot0/serial.log"))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let mut none = Bindings { repo, run: None };
        let lines: Vec<String> = match routed(
            repo,
            &json!({"op": "pcsample_report", "kwargs": {"repo": repo, "arch": arch,
                     "samples": samples, "serial": serial, "top": 15}}),
            &mut none,
        ) {
            Ok(v) => v.as_array().into_iter().flatten().filter_map(|l| l.as_str().map(str::to_owned)).collect(),
            // No symbol index: say so, keep the raw samples.
            Err(e) if e.kind.as_deref() == Some("FileNotFoundError") => vec![format!("[pc-sample] {}", e.message)],
            Err(e) => return Err(e),
        };
        fs::write(run_dir.join("pcsample.txt"), lines.join("\n") + "\n")?;
        rec["pc_sample"] = json!(lines);
    }
    if rec["ok"] != true {
        rec["preserved"] = json!(crate::farm::preserve_failure(&farm_dir(env), &run_dir, &rec)
            .ok()
            .map(|p| p.display().to_string()));
    }
    Ok(rec)
}

/// `provenance.check_staleness(repo, arch)` with the facade's defaults. The record's
/// `stale` is a Python PROPERTY, `not fresh or media_missing`: read those two fields.
pub(crate) fn staleness(repo: &Path, env: &Environment, arch: &str) -> Result<Value> {
    let cfg = crate::cli_controller::arch_build(arch)?;
    let store = env
        .get("VIBEOS_ARTIFACT_STORE_ROOT")
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| farm_dir(env).with_file_name("vibeos-artifact-store").display().to_string());
    vibeos_build::ops::api(
        repo,
        &json!({"op": "provenance_check_staleness",
                "kwargs": {"repo": repo, "arch": arch, "cfg": cfg, "env": env, "store_root": store}}),
    )
}

/// `vibeos-cli stress --arch A [--profile P,..] [--repeat N] [--sample-pcs S] ...`.
pub fn stress(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let arch = crate::smoke_run::base_arch(args["arch"].as_str().unwrap_or(""));
    let repeat = args["repeat"].as_u64().filter(|n| *n != 0).unwrap_or(3);
    let stale = staleness(repo, env, &arch)?;
    // provenance.Staleness.stale is a property: not fresh, or the media is missing.
    if (stale["fresh"] != true || stale["media_missing"] == true) && args["allow_stale"] != true {
        println!("[stress] {arch}: STALE media — build first (or --allow-stale)");
        return Ok(1);
    }
    let num = |k: &str| args[k].as_f64().unwrap_or(0.0);
    let table = match crate::stress::profiles(
        args["profile"].as_str().unwrap_or(""),
        num("shift") as i64,
        num("timeout_scale"),
        num("smp") as i64,
        num("cores") as i64,
    ) {
        Ok(t) => t,
        Err(e) => {
            // SystemExit(str): the message on stderr, exit 1.
            eprintln!("{}", e.message);
            return Ok(1);
        }
    };
    let mut plan: Vec<Profile> = table
        .iter()
        .map(|p| Profile {
            name: p["name"].as_str().unwrap_or("").into(),
            mechanism: p["mechanism"].as_str().unwrap_or("").into(),
            env: serde_json::from_value(p["env"].clone()).unwrap_or_default(),
            smp: p["smp"].as_u64().unwrap_or(0),
            pin_cores: p["pin_cores"].as_u64().unwrap_or(0),
        })
        .collect();
    if let Some(period) = args.get("sample_pcs").filter(|v| !v.is_null() && v.as_f64() != Some(0.0)) {
        let raw = period.as_str().map(str::to_owned).unwrap_or_else(|| period.to_string());
        let p: f64 = raw.parse().unwrap_or(-1.0);
        if !(0.05..=60.0).contains(&p) {
            eprintln!("stress: --sample-pcs {raw}: want 0.05..60 seconds");
            return Ok(1);
        }
        for profile in &mut plan {
            profile.env.insert("VIBEOS_QEMU_PC_SAMPLE".into(), raw.clone());
        }
    }
    let (sha, dirty) = crate::farm::git_state(repo, env)?;
    // The matrix's own run holds rows.jsonl; each boot is its own finalized run.
    let root = Run::new("stress", &arch)?;
    let rows_path = root.dir.join("rows.jsonl");
    let names: Vec<&str> = plan.iter().map(|p| p.name.as_str()).collect();
    println!(
        "[stress] arch={arch} sha={sha}{} repeat={repeat} profiles={} -> {}",
        if dirty { " DIRTY" } else { "" },
        names.join(","),
        rows_path.display()
    );
    let mut rows = Vec::new();
    for profile in &plan {
        println!("[stress {}] {}: {}", profile.name, profile.mechanism, profile.describe());
        let _ = std::io::stdout().flush();
        for i in 1..=repeat {
            let rec = boot(repo, env, args, &arch, profile, i, &sha, dirty)?;
            for line in rec["pc_sample"].as_array().into_iter().flatten() {
                println!("{}", line.as_str().unwrap_or(""));
            }
            let mut f = fs::OpenOptions::new().create(true).append(true).open(&rows_path)?;
            writeln!(f, "{rec}")?;
            let state = if rec["ok"] == true {
                "ok".to_owned()
            } else {
                let c = rec["classification"].as_str().unwrap_or("");
                if c.is_empty() { rec["outcome"].as_str().unwrap_or("").to_owned() } else { c.to_owned() }
            };
            let mut line = format!(
                "[stress {}] boot {i}/{repeat}: {state} ({:.0}s)",
                profile.name,
                rec["duration_s"].as_f64().unwrap_or(0.0)
            );
            if let Some(stop) = rec["stop_code"].as_str().filter(|s| !s.is_empty()) {
                line += &format!(" stop={stop}");
            }
            if let Some(top) = rec["top_symbol"].as_str().filter(|s| !s.is_empty()) {
                line += &format!(" @ {top}");
            }
            if profile.pin_cores != 0 {
                line += &format!(" pinned={}", py_list(&rec["pinned"]));
            }
            println!("{line}");
            let _ = std::io::stdout().flush();
            rows.push(rec);
        }
    }
    println!();
    for line in crate::stress::summarize(&rows) {
        println!("{line}");
    }
    println!("\n[stress] reading: {}", crate::stress::diagnosis(&rows));
    println!("[stress] rows: {}", rows_path.display());
    Ok(if rows.iter().any(|r| r["ok"] != true) { 1 } else { 0 })
}

/// Python's `str()` of a list of ints: `[1, 2]`.
fn py_list(v: &Value) -> String {
    let items: Vec<String> = v.as_array().into_iter().flatten().map(|x| x.to_string()).collect();
    format!("[{}]", items.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_profile_describes_its_knobs_or_says_control() {
        let mut p = Profile { name: "x".into(), mechanism: "m".into(), env: BTreeMap::new(), smp: 0, pin_cores: 0 };
        assert_eq!(p.describe(), "control");
        p.env.insert("VIBEOS_TCG_THREAD".into(), "single".into());
        p.smp = 2;
        p.pin_cores = 1;
        assert_eq!(p.describe(), "VIBEOS_TCG_THREAD=single, -smp 2, pinned to 1 host core(s)");
        assert_eq!(py_list(&json!([3, 4])), "[3, 4]");
    }
    #[test]
    fn pinning_picks_the_last_cores() {
        let (mask, cpus) = affinity(1);
        assert_eq!(cpus.len(), 1);
        assert_eq!(mask, 1u64 << cpus.iter().next().unwrap());
    }
}
