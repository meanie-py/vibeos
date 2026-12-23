//! When a build may run the artifact store's daily collection (`Store::gc`).
//!
//! It parses every action's whole manifest and holds the store's lock, which every lane's
//! build takes, until it is done: 24.4 GiB and 5 minutes for 28,270 actions, in the middle of
//! 516's gate (2026-12-23). So it starts only with no gate running and memory to spare. A
//! build that puts it off leaves the stamp alone, and the next build tries again.
//!
//! Here and not in `artifact_runtime::scheduled_gc`, whose file is part of the artifact
//! identity: a change there rebuilds every cell in every lane.
use serde_json::Value;
use std::{
    fs,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use vibeos_build::{artifact_runtime as rt, artifact_store::Store, Error, Result};

const GIB: u64 = 1 << 30;
/// Memory that must be available to start: what the largest run took, and a third more.
const NEEDS: u64 = 32 * GIB;
/// Below this much free disk it is due every `SHORT_INTERVAL`, not once a day.
const SHORT_DISK: u64 = 200 * GIB;
const SHORT_INTERVAL: f64 = 6.0 * 3600.0;
/// After this long without one, a build that puts it off says so as a warning.
const OVERDUE: f64 = 2.0 * 86400.0;

/// What the decision reads from the host.
struct Facts<'a> {
    runs: &'a Path,
    now: &'a dyn Fn() -> f64,
    available: &'a dyn Fn() -> u64,
    free: u64,
}

/// Seconds since the last collection finished, or None if there never was one.
fn age(store: &Path, now: f64) -> Option<f64> {
    let at = fs::metadata(store.join("last-gc")).and_then(|m| m.modified()).ok()?;
    Some(now - at.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64())
}

fn due(store: &Path, f: &Facts<'_>) -> bool {
    let every = if f.free < SHORT_DISK { SHORT_INTERVAL } else { rt::GC_INTERVAL_SECONDS };
    age(store, (f.now)()).is_none_or(|a| a >= every)
}

/// A gate that is running now, by its run folder: the summary names its process and that
/// process's start, so a killed gate or a reused pid does not count.
fn running_gate(runs: &Path) -> Option<String> {
    let mut gates: Vec<PathBuf> = fs::read_dir(runs).ok()?.flatten().map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().contains("-gate-"))).collect();
    gates.sort(); // by the time in the name
    gates.iter().rev().take(64).find_map(|p| {
        let j: Value = serde_json::from_slice(&fs::read(p.join("summary.json")).ok()?).ok()?;
        if j["command"] != "gate" || j["verdict"] != "RUNNING" {
            return None;
        }
        let stat = fs::read_to_string(format!("/proc/{}/stat", j["pid"].as_u64()?)).ok()?;
        // Field 22, counted after the command name, which may hold spaces and brackets.
        let start: u64 = stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()?;
        (j["pid_start_ticks"].as_u64() == Some(start)).then(|| p.file_name().unwrap().to_string_lossy().into_owned())
    })
}

/// Why it must not start now.
fn blocked(f: &Facts<'_>) -> Option<String> {
    if let Some(gate) = running_gate(f.runs) {
        return Some(format!("a gate is running ({gate})"));
    }
    let have = (f.available)();
    (have < NEEDS).then(|| format!("{} GiB of memory available, it needs {}", have / GIB, NEEDS / GIB))
}

fn put_off(store: &Path, f: &Facts<'_>, why: &str, say: &mut dyn FnMut(String)) {
    let last = age(store, (f.now)());
    let late = last.is_some_and(|a| a > OVERDUE);
    let mut line = format!("[store-gc] {}put off: {why}; the next build tries again", if late || f.free < SHORT_DISK { "WARNING: " } else { "" });
    if let Some(a) = last {
        line += &format!(" (last one finished {:.0} h ago, {} GiB free on disk)", a / 3600.0, f.free / GIB);
    }
    say(line);
}

/// Whether another build is collecting: then this one has nothing to do, and must not queue
/// for the store's lock behind it.
fn claimed(store: &Path) -> bool {
    let Ok(f) = fs::OpenOptions::new().append(true).open(store.join("gc-claim.lock")) else { return false };
    // SAFETY: a lock call on a descriptor we own; closing it lets the lock go.
    unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) != 0 }
}

fn run(
    store: &Path,
    f: &Facts<'_>,
    collect: &mut dyn FnMut() -> Result<Option<Value>>,
    say: &mut dyn FnMut(String),
) -> Result<Option<Value>> {
    if !store.join("v1").is_dir() || store.join("gc-disabled").exists() || !due(store, f) || claimed(store) {
        return Ok(None);
    }
    if let Some(why) = blocked(f) {
        put_off(store, f, &why, say);
        return Ok(None);
    }
    // The wait for the store's lock can be long: look again once it is ours. The collection
    // takes the lock itself, so it is let go just before.
    let held = Store::new(store).and_then(|s| s.gc_lock()).map_err(|e| Error::new(e.to_string()))?;
    let why = blocked(f);
    let still = due(store, f);
    drop(held);
    if !still {
        return Ok(None);
    }
    if let Some(why) = why {
        put_off(store, f, &why, say);
        return Ok(None);
    }
    let clock = std::time::Instant::now();
    say("[store-gc] started: every build waits for the store until it ends".into());
    let got = collect();
    let peak = fs::read_to_string("/proc/self/status").ok()
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("VmHWM:")?.trim().strip_suffix(" kB")?.trim().parse::<u64>().ok()))
        .map_or("unknown".into(), |k| format!("{:.1} GiB", k as f64 / (1u64 << 20) as f64));
    say(format!("[store-gc] ended after {:.0} s, this build's peak memory {peak}", clock.elapsed().as_secs_f64()));
    got
}

/// The collection as a build's last step runs it: its report, or None when it did not run.
pub fn after_build(store: &Path) -> Result<Option<Value>> {
    let runs = std::env::var("VIBEOS_ARTIFACT_ROOT").unwrap_or_else(|_| "/tmp/vibeos-cli".into());
    let available = || {
        vibeos_build::build_bench::read_meminfo(Path::new("/proc/meminfo")).ok()
            .and_then(|m| m.get("MemAvailable").copied()).unwrap_or(0)
    };
    let facts = Facts {
        runs: Path::new(&runs),
        now: &|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64(),
        available: &available,
        free: vibeos_build::diskspace::free_bytes(store).unwrap_or(u64::MAX),
    };
    run(store, &facts, &mut || rt::scheduled_gc(store, None, true), &mut |line| println!("{line}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::{Cell, RefCell};

    const H: f64 = 3600.0;

    fn started(pid: u32) -> u64 {
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
        stat.rsplit_once(')').unwrap().1.split_whitespace().nth(19).unwrap().parse().unwrap()
    }
    fn gate(runs: &Path, name: &str, summary: Value) {
        fs::create_dir_all(runs.join(name)).unwrap();
        fs::write(runs.join(name).join("summary.json"), summary.to_string()).unwrap();
    }

    #[test]
    fn a_gate_counts_only_while_its_own_process_lives() {
        let t = tempfile::tempdir().unwrap();
        let me = std::process::id();
        let of = |verdict: &str, pid: u32, start: u64| json!({"command": "gate", "verdict": verdict, "pid": pid, "pid_start_ticks": start});
        assert_eq!(running_gate(&t.path().join("none")), None);
        gate(t.path(), "1-a-gate-i386", of("OK", me, started(me)));
        gate(t.path(), "2-a-gate-i386", of("RUNNING", me, started(me) + 1)); // another process's pid
        gate(t.path(), "3-a-gate-i386", of("RUNNING", u32::MAX, 1));
        gate(t.path(), "4-a-build-i386", of("RUNNING", me, started(me)));
        fs::create_dir_all(t.path().join("5-a-gate-i386")).unwrap(); // no summary yet
        assert_eq!(running_gate(t.path()), None);
        gate(t.path(), "0-a-gate-i386", of("RUNNING", me, started(me)));
        assert_eq!(running_gate(t.path()).as_deref(), Some("0-a-gate-i386"));
    }

    #[test]
    fn it_runs_when_due_with_no_gate_and_enough_memory_and_else_the_next_build_tries() {
        let t = tempfile::tempdir().unwrap();
        let (store, runs) = (t.path().join("store"), t.path().join("runs"));
        Store::new(&store).unwrap();
        fs::create_dir_all(&runs).unwrap();
        let (hours, memory, free, ran) = (Cell::new(0.0), Cell::new(NEEDS), Cell::new(SHORT_DISK), Cell::new(0));
        let said = RefCell::new(Vec::<String>::new());
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        let build = || {
            said.borrow_mut().clear();
            let before = ran.get();
            let facts = Facts { runs: &runs, now: &|| start + hours.get() * H + 60.0, available: &|| memory.get(), free: free.get() };
            let got = run(&store, &facts, &mut || {
                ran.set(ran.get() + 1);
                fs::write(store.join("last-gc"), "{}").unwrap();
                Ok(Some(json!({})))
            }, &mut |l| said.borrow_mut().push(l)).unwrap();
            assert_eq!(got.is_some(), ran.get() > before);
            ran.get() > before
        };
        let says = |what: &str| said.borrow().iter().any(|l| l.contains(what));

        assert!(build() && says("started") && says("ended after"), "never collected: due");
        hours.set(23.0);
        assert!(!build() && said.borrow().is_empty(), "not due: silent");
        free.set(SHORT_DISK - 1);
        assert!(build(), "a short disk makes it due after 6 h");
        free.set(SHORT_DISK);

        hours.set(25.0);
        memory.set(NEEDS - 1);
        assert!(!build() && says("put off: 31 GiB of memory") && !says("WARNING"));
        hours.set(49.0);
        assert!(!build() && says("WARNING: put off"), "over two days");
        memory.set(NEEDS);
        let me = std::process::id();
        gate(&runs, "1-a-gate-i386", json!({"command": "gate", "verdict": "RUNNING", "pid": me, "pid_start_ticks": started(me)}));
        assert!(!build() && says("a gate is running (1-a-gate-i386)"));
        fs::remove_dir_all(runs.join("1-a-gate-i386")).unwrap();

        // Another build is at it: nothing to do or say.
        let other = fs::File::create(store.join("gc-claim.lock")).unwrap();
        other.lock().unwrap();
        assert!(!build() && said.borrow().is_empty());
        drop(other);
        assert!(build(), "put off is not done: the next build runs it");
    }

    #[test]
    fn it_looks_again_once_the_stores_lock_is_its_own() {
        let t = tempfile::tempdir().unwrap();
        let store = t.path().join("store");
        Store::new(&store).unwrap();
        // Enough memory at the first look, too little at the second.
        let looks = Cell::new(0);
        let available = || {
            looks.set(looks.get() + 1);
            if looks.get() == 1 { NEEDS } else { 0 }
        };
        let facts = Facts { runs: t.path(), now: &|| 0.0, available: &available, free: u64::MAX };
        let mut said = vec![];
        let got = run(&store, &facts, &mut || panic!("must not start"), &mut |l| said.push(l)).unwrap();
        assert!(got.is_none() && looks.get() == 2 && said.len() == 1 && said[0].contains("put off"), "{said:?}");
    }
}
