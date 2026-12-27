//! When a build may run the artifact store's daily collection (`Store::gc`).
//!
//! It holds the store's lock, which every lane's build takes, until it is done: 2 minutes for
//! 17,594 actions, and 5 minutes and 24.4 GiB in the middle of 516's gate (2026-12-23), when it
//! still kept every whole manifest in memory. So it starts only with no gate running and memory to spare. A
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
/// Memory per action that must be available to start: 0.46 GiB for 17,594 actions and their
/// refs, and a third more. (0.9 MiB each while the collection kept whole manifests.)
const PER_ACTION: u64 = 40 << 10;
/// And never less than this, however small the store.
const LEAST: u64 = 16 * GIB;
/// When the actions cannot be counted.
const UNCOUNTED: u64 = 32 * GIB;
/// Below this much free disk it is due every `SHORT_INTERVAL`, not once a day.
const SHORT_DISK: u64 = 200 * GIB;
const SHORT_INTERVAL: f64 = 6.0 * 3600.0;
/// Holds the error of a collection that failed, until one succeeds. It would most likely fail
/// again, with every build waiting for the lock meanwhile, so it is tried every
/// `SHORT_INTERVAL` and not after every build.
const FAILED: &str = "gc-failed";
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
    since(&store.join("last-gc"), now)
}

fn since(stamp: &Path, now: f64) -> Option<f64> {
    let at = fs::metadata(stamp).and_then(|m| m.modified()).ok()?;
    Some(now - at.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64())
}

fn every(f: &Facts<'_>) -> f64 {
    if f.free < SHORT_DISK { SHORT_INTERVAL } else { rt::GC_INTERVAL_SECONDS }
}

fn due(store: &Path, f: &Facts<'_>) -> bool {
    if since(&store.join(FAILED), (f.now)()).is_some_and(|a| a < SHORT_INTERVAL) {
        return false;
    }
    age(store, (f.now)()).is_none_or(|a| a >= every(f))
}

/// A gate or a landing that is running now, by its run folder. A landing publishes the seeds
/// right after its gate, when a collection the gate had put off would start: 518's i386 seed
/// waited 3 minutes for one (2026-12-23). The summary names its process and that process's
/// start, so a killed gate or a reused pid does not count.
pub(crate) fn running_gate(runs: &Path) -> Option<String> {
    running(runs, &["gate", "land"])
}

/// The newest run of one of these commands that is still going.
pub(crate) fn running(runs: &Path, commands: &[&str]) -> Option<String> {
    let mut gates: Vec<PathBuf> = fs::read_dir(runs).ok()?.flatten().map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| commands.iter().any(|c| n.to_string_lossy().contains(&format!("-{c}-"))))).collect();
    gates.sort(); // by the time in the name
    gates.iter().rev().take(64).find_map(|p| {
        let j: Value = serde_json::from_slice(&fs::read(p.join("summary.json")).ok()?).ok()?;
        if !commands.iter().any(|c| j["command"] == *c) || j["verdict"] != "RUNNING" {
            return None;
        }
        let stat = fs::read_to_string(format!("/proc/{}/stat", j["pid"].as_u64()?)).ok()?;
        // Field 22, counted after the command name, which may hold spaces and brackets.
        let start: u64 = stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()?;
        (j["pid_start_ticks"].as_u64() == Some(start)).then(|| p.file_name().unwrap().to_string_lossy().into_owned())
    })
}

/// What a collection of this store needs to start, by the actions it holds now.
fn needs(store: &Path) -> u64 {
    fs::read_dir(store.join("v1/actions")).map_or(UNCOUNTED, |d| needed(d.count() as u64))
}

fn needed(actions: u64) -> u64 {
    (actions * PER_ACTION).max(LEAST)
}

/// Why it must not start now. Gates and landings run one after another for hours, so they put it
/// off only until it is twice as old as when it was due (12 h on a short disk, else 2 days):
/// it holds one of them up for some minutes, but a store never collected fills the disk. Short
/// memory puts it off for as long as it lasts.
fn blocked(store: &Path, f: &Facts<'_>) -> Option<String> {
    let waited_enough = age(store, (f.now)()).is_some_and(|a| a >= 2.0 * every(f));
    if let Some(gate) = running_gate(f.runs).filter(|_| !waited_enough) {
        return Some(format!("a gate or a landing is running ({gate})"));
    }
    let (have, needs) = ((f.available)(), needs(store));
    let gib = |n: u64| n as f64 / GIB as f64;
    (have < needs).then(|| format!("{:.1} GiB of memory available, it needs {:.1} for the store's size", gib(have), gib(needs)))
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

fn ended(seconds: f64, peak: Option<u64>, estimate: u64) -> String {
    let gib = |n: u64| format!("{:.1} GiB", n as f64 / GIB as f64);
    let mut line = format!("[store-gc] ended after {seconds:.0} s, this build's peak memory {}", peak.map_or("unknown".into(), gib));
    if peak.is_some_and(|p| p > estimate) {
        line += &format!("; WARNING: more than the {} it was started for: raise PER_ACTION in store_gc.rs", gib(estimate));
    }
    line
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
    if let Some(why) = blocked(store, f) {
        put_off(store, f, &why, say);
        return Ok(None);
    }
    // The wait for the store's lock can be long: look again once it is ours. The collection
    // takes the lock itself, so it is let go just before.
    let held = Store::new(store).and_then(|s| s.gc_lock()).map_err(|e| Error::new(e.to_string()))?;
    let why = blocked(store, f);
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
    let estimate = needs(store);
    say("[store-gc] started: every build waits for the store until it ends".into());
    let got = collect();
    let peak = fs::read_to_string("/proc/self/status").ok()
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("VmHWM:")?.trim().strip_suffix(" kB")?.trim().parse::<u64>().ok()))
        .map(|kib| kib << 10);
    say(ended(clock.elapsed().as_secs_f64(), peak, estimate));
    let marker = store.join(FAILED);
    match &got {
        Err(e) => fs::write(marker, &e.message)?,
        Ok(Some(_)) if marker.exists() => fs::remove_file(marker)?,
        Ok(_) => {}
    }
    got
}

/// What every build's summary warns of while the last collection is one that failed: the
/// store then only grows, and a line in one build's log is easily missed.
pub fn failing(store: &Path) -> Option<String> {
    let why = fs::read_to_string(store.join(FAILED)).ok()?;
    let files = |dir: &str| walkdir(&store.join("v1").join(dir));
    let (actions, _) = files("actions");
    let (_, bytes) = files("blobs");
    Some(format!(
        "the artifact store's clean-up fails, so the store only grows: {actions} actions, {} GiB of blobs in {}: {why}",
        bytes / GIB,
        store.display()
    ))
}

/// The files under `dir`, and their bytes.
fn walkdir(dir: &Path) -> (u64, u64) {
    fs::read_dir(dir).into_iter().flatten().flatten().fold((0, 0), |(n, size), e| match e.metadata() {
        Ok(m) if m.is_dir() => {
            let (more, bytes) = walkdir(&e.path());
            (n + more, size + bytes)
        }
        Ok(m) => (n + 1, size + m.len()),
        Err(_) => (n, size),
    })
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
        let land = |verdict: &str| json!({"command": "land", "verdict": verdict, "pid": me, "pid_start_ticks": started(me)});
        gate(t.path(), "6-a-land-master", land("RUNNING"));
        assert_eq!(running_gate(t.path()).as_deref(), Some("6-a-land-master"));
        // One that was killed, or whose machine restarted, says RUNNING for ever.
        for (pid, start) in [(u32::MAX, 1), (me, started(me) + 1)] {
            let dead = json!({"command": "land", "verdict": "RUNNING", "pid": pid, "pid_start_ticks": start});
            gate(t.path(), "6-a-land-master", dead);
            assert_eq!(running_gate(t.path()).as_deref(), Some("0-a-gate-i386"), "only the live gate");
        }
        gate(t.path(), "6-a-land-master", land("OK"));
        assert_eq!(running_gate(t.path()).as_deref(), Some("0-a-gate-i386"));
    }

    #[test]
    fn it_runs_when_due_with_no_gate_and_enough_memory_and_else_the_next_build_tries() {
        let t = tempfile::tempdir().unwrap();
        let (store, runs) = (t.path().join("store"), t.path().join("runs"));
        Store::new(&store).unwrap();
        fs::create_dir_all(&runs).unwrap();
        let (hours, memory, free, ran) = (Cell::new(0.0), Cell::new(LEAST), Cell::new(SHORT_DISK), Cell::new(0));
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
        memory.set(LEAST - GIB / 2);
        assert!(!build() && says("put off: 15.5 GiB of memory available, it needs 16.0") && !says("WARNING"));
        hours.set(49.0);
        assert!(!build() && says("WARNING: put off"), "over two days");
        memory.set(LEAST);
        let me = std::process::id();
        for command in ["gate", "land"] {
            let name = format!("1-a-{command}-x");
            gate(&runs, &name, json!({"command": command, "verdict": "RUNNING", "pid": me, "pid_start_ticks": started(me)}));
            hours.set(47.0);
            assert!(!build() && says(&format!("a gate or a landing is running ({name})")));
            free.set(SHORT_DISK - 1);
            hours.set(11.0);
            assert!(!build() && says("is running"), "12 h on a short disk");
            free.set(SHORT_DISK);
            hours.set(49.0);
            let collected = fs::metadata(store.join("last-gc")).unwrap().modified().unwrap();
            memory.set(LEAST - 1);
            assert!(!build() && says("of memory available"), "short memory still puts it off");
            memory.set(LEAST);
            assert!(build(), "they put it off for two days at most");
            fs::File::options().write(true).open(store.join("last-gc")).unwrap().set_modified(collected).unwrap();
            fs::remove_dir_all(runs.join(&name)).unwrap();
        }

        // Another build is at it: nothing to do or say.
        let other = fs::File::create(store.join("gc-claim.lock")).unwrap();
        other.lock().unwrap();
        assert!(!build() && said.borrow().is_empty());
        drop(other);
        assert!(build(), "put off is not done: the next build runs it");
    }

    #[test]
    fn what_it_needs_grows_with_the_store() {
        let t = tempfile::tempdir().unwrap();
        assert_eq!(needs(t.path()), UNCOUNTED, "nothing to count");
        let actions = t.path().join("v1/actions");
        fs::create_dir_all(&actions).unwrap();
        assert_eq!(needs(t.path()), LEAST, "a small store");
        for n in 0..500 {
            fs::File::create(actions.join(format!("{n}.json"))).unwrap();
        }
        assert_eq!(needs(t.path()), LEAST);
        assert_eq!(needed(500_000), 500_000 * PER_ACTION);
        // The end line says when a run took more than it was started for.
        assert!(!ended(1.0, Some(LEAST), LEAST).contains("WARNING") && ended(1.0, None, LEAST).contains("unknown"));
        assert!(ended(1.0, Some(LEAST + GIB), LEAST).contains("17.0 GiB; WARNING: more than the 16.0 GiB"));
    }

    #[test]
    fn a_failure_is_warned_of_until_one_succeeds_and_not_retried_by_every_build() {
        let t = tempfile::tempdir().unwrap();
        let store = t.path().join("store");
        Store::new(&store).unwrap();
        fs::write(store.join("v1/actions/a.json"), "{}").unwrap();
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        let (hours, fails, tries) = (Cell::new(0.0), Cell::new(true), Cell::new(0));
        let build = || {
            let facts = Facts { runs: t.path(), now: &|| start + hours.get() * H + 60.0, available: &|| u64::MAX, free: u64::MAX };
            run(&store, &facts, &mut || {
                tries.set(tries.get() + 1);
                if fails.get() { Err(Error::new("over its limit")) } else { Ok(Some(json!({}))) }
            }, &mut |_| {})
        };
        assert!(failing(&store).is_none());
        assert!(build().is_err());
        assert!(build().unwrap().is_none() && tries.get() == 1, "not by the next build");
        let warned = failing(&store).unwrap();
        assert!(warned.contains("1 actions") && warned.ends_with(": over its limit"), "{warned}");
        hours.set(7.0);
        assert!(build().is_err() && tries.get() == 2 && failing(&store).is_some());
        // The marker's date is the real clock's, so 7 hours on it is due again.
        fails.set(false);
        assert!(build().unwrap().is_some() && failing(&store).is_none());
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
            if looks.get() == 1 { LEAST } else { 0 }
        };
        let facts = Facts { runs: t.path(), now: &|| 0.0, available: &available, free: u64::MAX };
        let mut said = vec![];
        let got = run(&store, &facts, &mut || panic!("must not start"), &mut |l| said.push(l)).unwrap();
        assert!(got.is_none() && looks.get() == 2 && said.len() == 1 && said[0].contains("put off"), "{said:?}");
    }
}
