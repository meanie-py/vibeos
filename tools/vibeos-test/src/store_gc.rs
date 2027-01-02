//! When a build may run the artifact store's daily collection (`store_sweep`).
//!
//! It reads the whole store, which takes minutes of disk, and `Store::gc` before it also held the
//! lock that every lane's build takes until it was done: 5 minutes in the middle of 516's gate
//! (2026-12-23). So it starts only with no gate or install running and memory to spare. A build
//! that puts it off leaves the stamp alone, and the next build tries again.
//!
//! It was put off for a gate only until it was twice overdue: 536's first gate then collected in
//! one of its own builds, and the other two stood still for 192 s (20261227-022402). Now the gate
//! or the landing starts it when it is done, as a process nobody waits for (`after_gate`).
//!
//! It was also put off for every install, and on 31 December one followed the other for hours
//! (20261231-230223, 234328). So an install that starts lets a collection that is due go first,
//! and when that is `TURN` late, new installs wait until the running ones are done (`make_way`).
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
use crate::store_sweep::Options;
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
/// Below this no lane may start a build, and a gate dies of a full disk: collect even while one
/// runs.
const GATE_DISK: u64 = 140 * GIB;
/// Holds the error of a collection that failed, until one succeeds. It would most likely fail
/// again, with every build waiting for the lock meanwhile, so it is tried every
/// `SHORT_INTERVAL` and not after every build.
const FAILED: &str = "gc-failed";
/// After this long without one, a build that puts it off says so as a warning.
const OVERDUE: f64 = 2.0 * 86400.0;

/// This long after it was due, new installs wait for the running ones to end, so that it gets
/// its turn.
const TURN: f64 = 3.0 * 3600.0;
/// And no install waits longer than one can run (`install_smoke`'s limit).
const LONGEST_INSTALL: f64 = 2.25 * 3600.0;

/// Turns the collection off for every lane, whatever is in it, unless it is exactly what `mark`
/// writes: then it stops only trees older than the `VERSION` it names. Every collector before 553
/// stops at the file in any case, and one of them ran on 1 January beside an install
/// (20261231-235455), since its tree was old.
const OFF: &str = "gc-disabled";
/// Raise it when an older collector must not run any more.
const VERSION: u32 = 2;

/// Keep these words: a collector that doesn't find them takes the file for an order to stop.
fn marked(version: u32) -> String {
    format!("only collectors from version {version} on\n")
}

/// The version that `mark` wrote, or `None` for an order to stop: other words, none, or a `touch`,
/// which shows since a mark's time is its version, in seconds from 1970.
fn needed_version(file: &Path) -> Option<u32> {
    let text = fs::read_to_string(file).ok()?;
    let version = text.split_whitespace().nth(4)?.parse().ok()?;
    let at = fs::metadata(file).and_then(|m| m.modified()).ok()?;
    (text == marked(version) && at == UNIX_EPOCH + std::time::Duration::from_secs(version.into())).then_some(version)
}

/// Why this tree may not collect, if it may not.
fn off(store: &Path) -> Option<String> {
    let file = store.join(OFF);
    if matches!(file.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound) {
        return None;
    }
    match needed_version(&file) {
        Some(v) if v <= VERSION => None,
        Some(v) => Some(format!("the store needs collector version {v} and this tree has {VERSION}: merge master")),
        None => Some(format!("switched off for every lane by {}", file.display())),
    }
}

/// Keeps older collectors away from now on. An order to stop stays as it is.
fn mark(store: &Path) -> Result<()> {
    use std::io::Write;
    let file = store.join(OFF);
    let there = file.symlink_metadata().is_ok();
    if there && needed_version(&file).is_none_or(|v| v >= VERSION) {
        return Ok(());
    }
    let new = store.join(format!(".{OFF}.{}", std::process::id()));
    let put = || -> std::io::Result<()> {
        let mut f = fs::File::create(&new)?;
        f.write_all(marked(VERSION).as_bytes())?;
        f.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(VERSION.into()))?;
        f.sync_all()?;
        if there {
            return fs::rename(&new, &file);
        }
        match fs::hard_link(&new, &file) {
            Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => Err(e),
            _ => Ok(()), // or somebody has just put an order to stop there
        }
    };
    let put = put();
    let _ = fs::remove_file(&new);
    Ok(put?)
}

/// What a gate or a landing says of the clean-up in its summary, and whether as a warning: there
/// it can't go quiet unnoticed. That gate itself is no reason to wait, as it ends now.
fn state(store: &Path, f: &Facts<'_>) -> (bool, String) {
    let last = age(store, (f.now)());
    let ago = last.map_or("it never ran".into(), |a| format!("last one {:.0} h ago", a / 3600.0));
    let late = last.is_none_or(|a| a > OVERDUE);
    if let Some(why) = off(store) {
        return (true, format!("NOT RUNNING, {why} ({ago})"));
    }
    if let Ok(why) = fs::read_to_string(store.join(FAILED)) {
        return (true, format!("the last one FAILED: {why} ({ago})"));
    }
    if claimed(store) {
        return (false, format!("running now ({ago})"));
    }
    if !due(store, f) {
        return (false, format!("not due: {ago}"));
    }
    match running(f.runs, &["install-smoke"]).filter(|_| f.free >= GATE_DISK) {
        Some(install) => (late, format!("put off: an install is running ({install}); a later build starts it ({ago})")),
        None => (late, format!("due, starts now that this run is over; how it went is at the end of this run's full.log ({ago})")),
    }
}

/// `state` of the host, as a stage for the summary of a gate or a landing.
pub fn stage(store: &Path) -> crate::cli_run::Stage {
    let runs = run_folders();
    let facts = Facts {
        runs: &runs,
        now: &|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64(),
        available: &|| 0, // not asked here
        free: vibeos_build::diskspace::free_bytes(store).unwrap_or(u64::MAX),
    };
    let (warn, text) = if !store.join("v1").is_dir() {
        (false, format!("no store at {}", store.display()))
    } else if std::env::var("VIBEOS_STORE_GC").as_deref() == Ok("0") {
        (true, "NOT RUNNING, this run has VIBEOS_STORE_GC=0".into())
    } else {
        state(store, &facts)
    };
    crate::cli_run::Stage::new("store-gc", if warn { "warn" } else { "ok" }, format!("the artifact store's clean-up: {text}"))
}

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
    running_in(runs, commands, None)
}
/// The same for one worktree's runs.
pub(crate) fn running_in(runs: &Path, commands: &[&str], tree: Option<&Path>) -> Option<String> {
    going_on(runs, commands).find(|(_, at)| tree.is_none_or(|t| at.as_deref() == Some(t))).map(|(run, _)| run)
}
/// The worktrees in which such a command runs.
pub(crate) fn trees_running(runs: &Path, commands: &[&str]) -> Vec<PathBuf> {
    going_on(runs, commands).filter_map(|(_, at)| at).collect()
}
/// The runs of `commands` that go on now, each with its worktree, newest first.
fn going_on<'a>(runs: &Path, commands: &'a [&'a str]) -> impl Iterator<Item = (String, Option<PathBuf>)> + 'a {
    let mut gates: Vec<PathBuf> = fs::read_dir(runs).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| commands.iter().any(|c| n.to_string_lossy().contains(&format!("-{c}-"))))).collect();
    gates.sort(); // by the time in the name
    gates.into_iter().rev().take(64).filter_map(move |p| {
        let j: Value = serde_json::from_slice(&fs::read(p.join("summary.json")).ok()?).ok()?;
        if !commands.iter().any(|c| j["command"] == *c) || j["verdict"] != "RUNNING" {
            return None;
        }
        let stat = fs::read_to_string(format!("/proc/{}/stat", j["pid"].as_u64()?)).ok()?;
        // Field 22, counted after the command name, which may hold spaces and brackets.
        let start: u64 = stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()?;
        let run = p.file_name().unwrap().to_string_lossy().into_owned();
        (j["pid_start_ticks"].as_u64() == Some(start)).then(|| (run, j["worktree"].as_str().map(PathBuf::from)))
    })
}

/// What a collection of this store needs to start, by the actions it holds now.
fn needs(store: &Path) -> u64 {
    fs::read_dir(store.join("v1/actions")).map_or(UNCOUNTED, |d| needed(d.count() as u64))
}

fn needed(actions: u64) -> u64 {
    (actions * PER_ACTION).max(LEAST)
}

/// Why it must not start now, whichever lane's build asks: a gate waits for the store's lock all
/// the same. The gate makes up for it (`after_gate`). Short memory puts it off for as long as it
/// lasts.
fn blocked(store: &Path, f: &Facts<'_>) -> Option<String> {
    if let Some(gate) = running_gate(f.runs).filter(|_| f.free >= GATE_DISK) {
        return Some(format!("a gate or a landing is running ({gate})"));
    }
    if let Some(install) = running(f.runs, &["install-smoke"]).filter(|_| f.free >= GATE_DISK) {
        return Some(format!("an install is running ({install})"));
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
    // SAFETY: lock calls on a descriptor we own. Let go by hand: a child another thread starts
    // right now has the descriptor too until its exec, and closing ours would leave it locked.
    unsafe {
        let busy = libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) != 0;
        if !busy {
            libc::flock(f.as_raw_fd(), libc::LOCK_UN);
        }
        busy
    }
}

/// Everything but the staging folders by number only: of those there are a few.
fn removed(report: &Value) -> String {
    let n = |what: &str| report[what].as_u64().unwrap_or(0);
    let mut line = format!("{} references, {} actions, {} blobs, {} leases, {} staging folders",
        n("dead_refs"), n("actions"), n("blobs"), n("stale_leases") + n("torn_leases"), n("staging") + n("torn_stages"));
    for (i, name) in report["staging_removed"].as_array().into_iter().flatten().enumerate() {
        line += &format!("{} {}", if i == 0 { ":" } else { "," }, name.as_str().unwrap_or("?"));
    }
    line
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
    if !store.join("v1").is_dir() {
        return Ok(None);
    }
    if let Some(why) = off(store) {
        say(format!("[store-gc] WARNING: not running: {why}"));
        return Ok(None);
    }
    if !due(store, f) || claimed(store) {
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
    let gate = running_gate(f.runs).map_or(String::new(), |g| {
        format!("WARNING: during a gate or a landing ({g}), with only {} GiB free on disk: ", f.free / GIB)
    });
    say(format!("[store-gc] {gate}started; other builds go on meanwhile"));
    let got = collect();
    let peak = fs::read_to_string("/proc/self/status").ok()
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("VmHWM:")?.trim().strip_suffix(" kB")?.trim().parse::<u64>().ok()))
        .map(|kib| kib << 10);
    say(ended(clock.elapsed().as_secs_f64(), peak, estimate));
    if let Ok(Some(r)) = &got {
        say(format!("[store-gc] removed: {}", removed(r)));
    }
    let marker = store.join(FAILED);
    match &got {
        Err(e) => fs::write(marker, &e.message)?,
        Ok(Some(_)) if marker.exists() => fs::remove_file(marker)?,
        Ok(_) => {}
    }
    if matches!(got, Ok(Some(_))) {
        if let Err(e) = mark(store) {
            say(format!("[store-gc] WARNING: older collectors can still run here: {}", e.message));
        }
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

fn run_folders() -> PathBuf {
    std::env::var("VIBEOS_ARTIFACT_ROOT").unwrap_or_else(|_| "/tmp/vibeos-cli".into()).into()
}

/// When a gate or a landing is over, with its verdict written: start a collection that is due as
/// a process of its own, which writes to `log`. Nobody waits for it, and its outcome is no part of
/// theirs. After a gate inside a landing that process finds the landing running and puts it off;
/// the landing starts one itself once its seeds are published.
/// A gate that starts within minutes of this one can still have to wait for it: once it runs, it
/// does not look again whether one has begun.
/// Never fails: says what kept it from starting.
pub fn after_gate(root: &Path, store: &Path, log: &Path) {
    if std::env::var("VIBEOS_STORE_GC").as_deref() == Ok("0") || !store.join("v1").is_dir() {
        return;
    }
    let started = std::env::current_exe().map_err(Error::from).and_then(|me| hand_over(&me, root, "store-gc", store, log));
    if let Err(e) = started {
        eprintln!("[store-gc] could not start after the gate, so a later build will: {}", e.message);
    }
}

/// Starts `<program> --root <root> <what> <at>` as a process of its own.
pub(crate) fn hand_over(program: &Path, root: &Path, what: &str, at: &Path, log: &Path) -> Result<std::process::Child> {
    use std::os::unix::process::CommandExt;
    let out = fs::OpenOptions::new().create(true).append(true).open(log)?;
    let mut command = std::process::Command::new(program);
    command.arg("--root").arg(root).arg(what).arg(at);
    command.stdin(std::process::Stdio::null()).stdout(out.try_clone()?).stderr(out);
    // Not in the gate's tree, where it would keep a mount busy.
    command.current_dir("/");
    // SAFETY: both are async-signal-safe. In a session of its own, neither a Ctrl-C nor the end of
    // the terminal that ran the gate reaches it. And it must not hold on to a lock or a lease of
    // the gate's: whatever file the gate or its caller left open closes when the program starts.
    unsafe {
        command.pre_exec(|| {
            let closed = libc::syscall(libc::SYS_close_range, 3, libc::c_uint::MAX, libc::CLOSE_RANGE_CLOEXEC);
            if libc::setsid() < 0 || closed < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
        });
    }
    Ok(command.spawn()?)
}

/// Whether the last collection ended after `since`, for the report of a gate it may have held up.
pub fn collected_since(store: &Path, since: SystemTime) -> bool {
    fs::metadata(store.join("last-gc")).and_then(|m| m.modified()).is_ok_and(|at| at >= since)
}

/// What an install does before it counts as running: lets a collection that is due go first.
/// `start` runs one to its end, or to where it is put off. A landing's installs run side by side, so
/// they never wait for another install.
fn make_way(store: &Path, f: &Facts<'_>, landing: bool, start: &mut dyn FnMut(), pause: &mut dyn FnMut(), say: &mut dyn FnMut(String)) {
    let (begun, mut tried, mut said) = ((f.now)(), false, String::new());
    // Not due is also how it looks once one has ended, and while one that failed is left alone.
    while store.join("v1").is_dir() && off(store).is_none() && due(store, f) {
        let why = if claimed(store) {
            "the artifact store's clean-up is running".to_owned()
        } else if running_gate(f.runs).is_some() {
            return; // that one starts it when it is done
        } else if let Some(install) = running(f.runs, &["install-smoke"]) {
            let late = age(store, (f.now)()).map_or(f64::INFINITY, |a| a - every(f));
            if landing || late < TURN {
                return;
            }
            format!("the artifact store's clean-up is overdue, so new installs start after it, and it after {install}")
        } else if tried {
            return; // put off for another reason, which `start` has logged
        } else {
            say("[store-gc] the artifact store's clean-up is due and goes first".into());
            tried = true;
            start();
            continue;
        };
        if (f.now)() - begun > LONGEST_INSTALL {
            say(format!("[store-gc] WARNING: this install waited long enough and starts, though {why}"));
            return;
        }
        if said != why {
            say(format!("[store-gc] waiting: {why}"));
            said = why;
        }
        pause();
    }
}

/// `make_way` for `vibeos-cli install-smoke`, called before its run folder exists: an install that
/// waits must not count as one that runs.
pub fn before_install(root: &Path, store: &Path) {
    if std::env::var("VIBEOS_STORE_GC").as_deref() == Ok("0") {
        return;
    }
    let runs = run_folders();
    let log = runs.join("store-gc.log");
    let mut start = || {
        let ran = std::env::current_exe().map_err(Error::from)
            .and_then(|me| hand_over(&me, root, "store-gc", store, &log))
            .and_then(|mut c| Ok(c.wait()?));
        match ran {
            Ok(_) => eprintln!("[store-gc] done, or put off: see {}", log.display()),
            Err(e) => eprintln!("[store-gc] could not start, so a later build will: {}", e.message),
        }
    };
    let facts = Facts {
        runs: &runs,
        now: &|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64(),
        available: &|| 0, // not asked here
        free: vibeos_build::diskspace::free_bytes(store).unwrap_or(u64::MAX),
    };
    let landing = std::env::var("VIBEOS_JOB_CLASS").as_deref() == Ok("integration");
    make_way(store, &facts, landing, &mut start, &mut || std::thread::sleep(std::time::Duration::from_secs(5)), &mut |l| eprintln!("{l}"));
}

/// The collection as a build's last step runs it, or the process `after_gate` started: its
/// report, or None when it did not run.
pub fn after_build(store: &Path) -> Result<Option<Value>> {
    let runs = run_folders();
    let available = || {
        vibeos_build::build_bench::read_meminfo(Path::new("/proc/meminfo")).ok()
            .and_then(|m| m.get("MemAvailable").copied()).unwrap_or(0)
    };
    let facts = Facts {
        runs: &runs,
        now: &|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64(),
        available: &available,
        free: vibeos_build::diskspace::free_bytes(store).unwrap_or(u64::MAX),
    };
    run(store, &facts, &mut || collect(store), &mut |line| println!("{line}"))
}

/// One collection under the claim that lanes with older tools honour too, and its stamp.
fn collect(root: &Path) -> Result<Option<Value>> {
    let fail = |e: vibeos_build::artifact_store::StoreError| Error::new(e.to_string());
    let claim = fs::OpenOptions::new().write(true).create(true).truncate(true).open(root.join("gc-claim.lock"))?;
    // SAFETY: a lock call on a descriptor we own; closing it lets the lock go.
    if unsafe { libc::flock(claim.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Ok(None);
    }
    let store = Store::new(root).map_err(fail)?;
    let mut report = crate::store_sweep::collect(&store, Options {
        grace: 3600.0,
        alive: &|reference| rt::lane_ref_alive(reference, None),
        hold: crate::store_sweep::HOLD,
        pause: crate::store_sweep::PAUSE,
        step: &mut |_| {},
    })?;
    report["at"] = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64().into();
    fs::write(root.join("last-gc"), serde_json::to_vec(&report)?)?;
    Ok(Some(report))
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
            hours.set(490.0);
            assert!(!build() && says("WARNING: put off") && says("is running"), "however long it is overdue");
            let collected = fs::metadata(store.join("last-gc")).unwrap().modified().unwrap();
            free.set(GATE_DISK);
            assert!(!build() && says("is running"));
            free.set(GATE_DISK - 1);
            memory.set(LEAST - 1);
            assert!(!build() && says("of memory available"), "short memory still puts it off");
            memory.set(LEAST);
            assert!(build() && says(&format!("WARNING: during a gate or a landing ({name}), with only 139 GiB")), "before builds stop");
            free.set(SHORT_DISK);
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

    /// It is started in a session of its own, with the store named and its words in the log, and
    /// is still going when the gate is gone.
    #[test]
    fn after_a_gate_it_runs_as_a_process_nobody_waits_for() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let (program, log) = (t.path().join("me"), t.path().join("full.log"));
        fs::write(&log, "the gate's last line\n").unwrap();
        // Waits for the test's word, as a collection takes minutes.
        let go = t.path().join("go");
        fs::write(&program, format!("#!/bin/sh\nread x < {}\necho \"$@\" session $(ps -o sid= -p $$) $$\n", go.display())).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let fifo = std::ffi::CString::new(go.to_str().unwrap()).unwrap();
        // SAFETY: a path of our own.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        // A lease of the gate's, in a file that a program it starts would inherit.
        use std::os::fd::AsRawFd;
        let lease = t.path().join("lease");
        let held = fs::File::create(&lease).unwrap();
        // SAFETY: our own open file.
        assert_eq!(unsafe { libc::fcntl(held.as_raw_fd(), libc::F_SETFD, 0) }, 0);
        let mut child = hand_over(&program, Path::new("/tree"), "store-gc", Path::new("/store"), &log).unwrap();
        assert!(child.try_wait().unwrap().is_none(), "it returned while that one still ran");
        assert_eq!(fs::read_link(format!("/proc/{}/cwd", child.id())).unwrap(), Path::new("/"));
        // Its own files, not a lock on the lease: what another test starts meanwhile inherits it too.
        let open: Vec<_> = fs::read_dir(format!("/proc/{}/fd", child.id())).unwrap()
            .filter_map(|e| fs::read_link(e.unwrap().path()).ok()).collect();
        assert!(open.contains(&log) && !open.contains(&lease), "it holds on to the gate's lease: {open:?}");
        drop(held);
        fs::write(&go, "go\n").unwrap();
        assert!(child.wait().unwrap().success());
        let text = fs::read_to_string(&log).unwrap();
        let line = text.strip_prefix("the gate's last line\n").expect("appended");
        let words: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(words[..5], ["--root", "/tree", "store-gc", "/store", "session"]);
        assert_eq!(words[5], words[6], "the leader of its own session");
    }

    #[test]
    fn an_install_lets_a_collection_that_is_due_go_first_and_new_ones_wait_when_it_is_late() {
        let t = tempfile::tempdir().unwrap();
        let (store, runs) = (t.path().join("store"), t.path().join("runs"));
        Store::new(&store).unwrap();
        fs::create_dir_all(&runs).unwrap();
        let stamp = || fs::write(store.join("last-gc"), "{}").unwrap();
        stamp();
        let begin = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64() + 60.0;
        let hours = Cell::new(0.0);
        let now = || begin + hours.get() * H;
        let facts = Facts { runs: &runs, now: &now, available: &|| 0, free: u64::MAX };
        let (me, other) = (std::process::id(), runs.join("1-a-install-smoke-amd64"));
        let install = || gate(&runs, "1-a-install-smoke-amd64", json!({"command": "install-smoke", "verdict": "RUNNING", "pid": me, "pid_start_ticks": started(me)}));
        // What it starts, pauses and says; `collects`: whether a started one gets to its end.
        let arrives_as = |landing: bool, collects: bool, pause: &mut dyn FnMut(u32)| {
            let (mut starts, mut pauses, mut said) = (0, 0, vec![]);
            make_way(&store, &facts, landing, &mut || {
                starts += 1;
                if collects { stamp() }
            }, &mut || { pauses += 1; pause(pauses) }, &mut |l| said.push(l));
            (starts, pauses, said.join("\n"))
        };
        let arrives = |collects: bool, pause: &mut dyn FnMut(u32)| arrives_as(false, collects, pause);
        let never = &mut |_: u32| panic!("nothing to wait for");

        hours.set(23.0);
        assert_eq!(arrives(true, never), (0, 0, String::new()), "not due");
        hours.set(25.0);
        assert_eq!(arrives(false, never).0, 1, "put off all the same: tried once, and the install goes on");
        install();
        assert_eq!(arrives(true, never), (0, 0, String::new()), "one hour late: nobody waits for another install");

        // Late, but a landing's installs run side by side.
        hours.set(28.0);
        assert_eq!(arrives_as(true, true, never), (0, 0, String::new()));
        // Late: it waits for the other install to end, then for the collection, which it starts.
        hours.set(28.0);
        let (starts, pauses, said) = arrives(true, &mut |n| if n == 3 { fs::remove_dir_all(&other).unwrap() });
        assert_eq!((starts, pauses), (1, 3), "{said}");
        assert!(said.contains("it after 1-a-install-smoke-amd64") && said.ends_with("goes first"), "{said}");
        assert_eq!(arrives_as(true, true, never).0, 1, "a landing's first one starts it too");
        // The stamp's date is the real clock's, so it is as late as before; another one is at it.
        let lock = RefCell::new(Some(fs::File::create(store.join("gc-claim.lock")).unwrap()));
        lock.borrow().as_ref().unwrap().lock().unwrap();
        let (starts, pauses, said) = arrives_as(true, true, &mut |n| if n == 2 { lock.take().unwrap().unlock().unwrap(); hours.set(0.0) });
        assert_eq!((starts, pauses), (0, 2), "{said}");
        assert!(said.ends_with("clean-up is running"), "{said}");

        // A gate starts the collection itself. And no install waits for ever.
        hours.set(28.0);
        install();
        let name = "2-a-gate-x";
        gate(&runs, name, json!({"command": "gate", "verdict": "RUNNING", "pid": me, "pid_start_ticks": started(me)}));
        assert_eq!(arrives(true, never), (0, 0, String::new()));
        fs::remove_dir_all(runs.join(name)).unwrap();
        let (starts, pauses, said) = arrives(true, &mut |_| hours.set(hours.get() + 1.0));
        assert_eq!((starts, pauses), (0, 3), "{said}");
        assert!(said.ends_with("it after 1-a-install-smoke-amd64") && said.contains("WARNING"), "{said}");
    }

    #[test]
    fn a_collection_keeps_older_collectors_away_and_an_order_to_stop_stands() {
        let t = tempfile::tempdir().unwrap();
        let store = t.path().join("store");
        Store::new(&store).unwrap();
        let file = store.join(OFF);
        let hours = Cell::new(0.0);
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64() + 60.0;
        let build = || {
            hours.set(hours.get() + 25.0);
            let facts = Facts { runs: t.path(), now: &|| start + hours.get() * H, available: &|| u64::MAX, free: u64::MAX };
            run(&store, &facts, &mut || Ok(Some(json!({}))), &mut |_| {}).unwrap().is_some()
        };
        assert!(off(&store).is_none() && build());
        // The ones before this look only for the file.
        assert!(rt::scheduled_gc(&store, None, true).unwrap().is_none(), "an older one");
        assert!(off(&store).is_none() && build(), "this one goes on");
        let version = |v: u32| {
            fs::write(&file, marked(v)).unwrap();
            let at = UNIX_EPOCH + std::time::Duration::from_secs(v.into());
            fs::File::options().write(true).open(&file).unwrap().set_modified(at).unwrap();
        };
        version(VERSION - 1);
        assert!(build());
        assert_eq!(needed_version(&file), Some(VERSION), "raised");
        version(VERSION + 1);
        assert!(off(&store).unwrap().contains("merge master") && !build(), "a newer tree has collected here");
        // An order to stop wins over a version that is there, also if it is only touched or added to.
        let now = || fs::File::options().write(true).open(&file).unwrap().set_modified(SystemTime::now()).unwrap();
        for order in ["".to_owned(), "off until the disk is replaced\n".into(), marked(VERSION), marked(VERSION) + "off\n"] {
            fs::write(&file, &order).unwrap();
            now();
            mark(&store).unwrap();
            assert!(off(&store).unwrap().starts_with("switched off") && !build(), "{order:?}");
            assert_eq!(fs::read_to_string(&file).unwrap(), order);
        }
        fs::write(&file, [0xff, 0xfe]).unwrap();
        assert!(off(&store).is_some(), "unreadable");
        fs::remove_file(&file).unwrap();
        fs::create_dir(&file).unwrap();
        mark(&store).unwrap();
        assert!(off(&store).is_some() && !build(), "no file at all");
        fs::remove_dir(&file).unwrap();
        // One that fails, or finds another at it, marks nothing.
        for got in [Ok(None), Err(Error::new("full"))] {
            let mut got = Some(got);
            let facts = Facts { runs: t.path(), now: &|| start + 9000.0 * H, available: &|| u64::MAX, free: u64::MAX };
            let _ = run(&store, &facts, &mut || got.take().unwrap(), &mut |_| {});
            assert!(!file.exists());
        }
        let left = fs::read_dir(&store).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with(".gc")).count();
        assert_eq!(left, 0);
    }

    #[test]
    fn a_gate_says_whether_it_ran_is_due_was_put_off_or_is_off() {
        let t = tempfile::tempdir().unwrap();
        let (store, runs) = (t.path().join("store"), t.path().join("runs"));
        Store::new(&store).unwrap();
        fs::create_dir_all(&runs).unwrap();
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        let after = |hours: f64| {
            let facts = Facts { runs: &runs, now: &|| start + hours * H, available: &|| 0, free: u64::MAX };
            state(&store, &facts)
        };
        let is = |got: (bool, String), warn: bool, what: &str| assert!(got.0 == warn && got.1.contains(what), "{got:?}");
        is(after(0.0), true, "due, starts now that this run is over");
        fs::write(store.join("last-gc"), "{}").unwrap();
        is(after(3.0), false, "not due: last one 3 h ago");
        is(after(25.0), false, "due, starts now");
        is(after(49.0), true, "due, starts now");
        let me = std::process::id();
        let of = |command: &str| json!({"command": command, "verdict": "RUNNING", "pid": me, "pid_start_ticks": started(me)});
        gate(&runs, "1-a-gate-x", of("gate"));
        is(after(25.0), false, "due, starts now");
        gate(&runs, "2-a-install-smoke-x", of("install-smoke"));
        is(after(25.0), false, "put off: an install is running (2-a-install-smoke-x)");
        is(after(49.0), true, "put off");
        let claim = fs::File::create(store.join("gc-claim.lock")).unwrap();
        claim.lock().unwrap();
        is(after(25.0), false, "running now");
        fs::write(store.join(FAILED), "over its limit").unwrap();
        is(after(3.0), true, "FAILED: over its limit");
        fs::write(store.join(OFF), "").unwrap();
        is(after(3.0), true, "NOT RUNNING, switched off for every lane");
    }

    #[test]
    fn it_names_the_staging_folders_it_removed() {
        let report = json!({"dead_refs": 5, "actions": 4, "blobs": 3, "stale_leases": 2, "torn_leases": 1, "staging": 1, "torn_stages": 1, "staging_removed": ["a-1", "b-2"]});
        assert_eq!(removed(&report), "5 references, 4 actions, 3 blobs, 3 leases, 2 staging folders: a-1, b-2");
        assert!(removed(&json!({})).ends_with("0 staging folders"));
    }

    #[test]
    fn a_collection_counts_for_the_gate_it_ended_in() {
        let t = tempfile::tempdir().unwrap();
        let now = SystemTime::now();
        assert!(!collected_since(t.path(), now), "there never was one");
        let stamp = fs::File::create(t.path().join("last-gc")).unwrap();
        stamp.set_modified(now).unwrap();
        assert!(collected_since(t.path(), now - std::time::Duration::from_secs(1)));
        assert!(!collected_since(t.path(), now + std::time::Duration::from_secs(1)));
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
