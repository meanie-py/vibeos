//! Whether Windows still has memory for one more VM.
//!
//! The Windows-side QEMUs take their memory from Windows, which had 2 of 63 GB available and
//! 10 of 128 left to commit with three of them running (2026-12-31), while WSL showed 35 GB
//! available. So a VM that has its place on the host also waits here until enough is left.
//!
//! One VM decides at a time (`winmem.lock`), and what it takes stands in a file it holds locked
//! for as long as its QEMU lives. Until that QEMU runs, Windows cannot know of it: the ones that
//! say so in their file count with all they need. A landing's VMs go first.
//!
//! When Windows is that short of memory, PowerShell may not answer or not even start. For a lane
//! that is a reason to wait, not to go ahead.
use crate::{
    admission::{lock_file, write_meta, HeldLock, Ticket},
    Error, Result,
};
use serde_json::{json, Value};
use vibeos_build::cli_artifacts::hold_stops_clock;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// What has to be left to commit once this VM runs.
pub const KEEP: u64 = 4 << 10;
/// What has to be left before a lane's VM starts, however small it is.
const LANE: u64 = 10 << 10;
/// What has to be left once a Windows reference VM runs: room for the lanes' own. One of 8 GiB
/// took all that was left, and every other VM waited for its end (2027-01-02).
const KEEP_WINREF: u64 = 10 << 10;
/// What a reference VM has to leave, in MiB, and a line for the log where somebody asked for less
/// (or more) with `VIBEOS_WINREF_LEAVE_GIB`.
pub fn keep_winref(env: &BTreeMap<String, String>) -> Result<(u64, Option<String>)> {
    const NAME: &str = "VIBEOS_WINREF_LEAVE_GIB";
    let Some(given) = env.get(NAME).filter(|v| !v.is_empty()) else { return Ok((KEEP_WINREF, None)) };
    let gib: u64 = given.parse().ok().filter(|g| *g <= 1024)
        .ok_or_else(|| Error::new(format!("{NAME} is a whole number of GiB, not {given:?}")))?;
    Ok((gib << 10, Some(format!("{NAME}={gib}: this VM starts when {gib} GiB stay free for the others, not {}", KEEP_WINREF >> 10))))
}
/// What QEMU commits besides the guest's memory, most of it for translated code: guests of 1 GiB
/// took 2,218 to 2,662 MB, and one of 8 GiB under WHPX, which translates nothing, 8,652
/// (2026-12-31).
const BESIDES: u64 = 1650;
const BESIDES_WHPX: u64 = 512;
/// How long Windows gets to answer.
const ANSWER: Duration = Duration::from_secs(10);
/// More than the VM places there are.
const VMS: usize = 32;
const AGAIN: Duration = Duration::from_millis(if cfg!(test) { 5 } else { 3000 });

/// Windows' figures, in MiB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Windows {
    pub limit: u64,
    pub left: u64,
    /// QEMUs that run a disk of ours, however they were started.
    pub qemus: usize,
}

/// The error's kind when Windows was asked and gave no figures. Any other one: it can't be asked.
const NO_ANSWER: &str = "NoAnswer";

/// Asked afresh every time: Windows moves its limit when it grows the page file. One second.
pub fn ask() -> Result<Windows> {
    let script = "$o=Get-CimInstance Win32_OperatingSystem -Property TotalVirtualMemorySize,FreeVirtualMemory; \
        $q=@(Get-CimInstance Win32_Process -Property ProcessId -Filter \"Name LIKE 'qemu-system-%' AND CommandLine LIKE '%vibeos-%'\"); \
        \"$($o.TotalVirtualMemorySize) $($o.FreeVirtualMemory) $($q.Count)\"";
    let args = ["-NoProfile".into(), "-Command".into(), script.into()];
    // Others wait for the answer too, so no retries here.
    match crate::backend::run_capture("powershell.exe", &args, ANSWER) {
        Ok((0, out, _)) => parse(&out),
        Ok((code, _, err)) => Err(Error::new(format!("PowerShell exited {code}: {}", err.trim()))),
        Err(e) if e.message.contains("timed out") => Err(e),
        Err(e) => return Err(e),
    }
    .map_err(|e| e.with_kind(NO_ANSWER))
}

fn parse(said: &str) -> Result<Windows> {
    let n: Vec<u64> = said.split_whitespace().map_while(|w| w.parse().ok()).collect();
    match n[..] {
        [limit, left, qemus] if limit > 0 => Ok(Windows { limit: limit >> 10, left: left >> 10, qemus: qemus as usize }),
        _ => Err(Error::new(format!("Windows' answer about its memory makes no sense: {:?}", said.trim()))),
    }
}

/// MiB that a VM started with `args` needs. The last `-m` counts, as in QEMU.
pub fn need(args: &[String], default: &str, accel: &str) -> u64 {
    let given = args.windows(2).rev().find(|w| w[0] == "-m").map_or(default, |w| &w[1]);
    let size = given.split(',').find_map(|p| p.strip_prefix("size=")).unwrap_or(given.split(',').next().unwrap());
    let digits = size.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let n: f64 = digits.parse().unwrap_or(1024.0);
    let mib = match size[digits.len()..].to_ascii_uppercase().as_str() {
        "K" => n / 1024.0,
        "G" => n * 1024.0,
        "T" => n * 1048576.0,
        _ => n,
    };
    mib as u64 + if accel.starts_with("whpx") { BESIDES_WHPX } else { BESIDES }
}

/// How long something may wait for a VM's places. A hold of the integrator's stops this clock.
pub struct Limit {
    hold: Option<PathBuf>,
    end: Instant,
    seen: Instant,
    counted: Duration,
}
impl Limit {
    pub fn new(hold: Option<PathBuf>, timeout: Duration) -> Self {
        let now = Instant::now();
        Self { hold, end: now + timeout, seen: now, counted: Duration::ZERO }
    }
    /// For a VM started with `env`.
    pub fn of(env: &BTreeMap<String, String>, timeout: Duration) -> Self {
        Self::new(may_hold(env), timeout)
    }
    /// Asked at least every few seconds: what passed since the last time counts or not as a whole.
    pub fn over(&mut self) -> bool {
        let now = Instant::now();
        let passed = now - self.seen;
        self.seen = now;
        if self.hold.as_deref().is_some_and(hold_stops_clock) {
            self.end += passed;
        } else {
            self.counted += passed;
        }
        now >= self.end
    }
    fn pause(&self, most: Duration) {
        std::thread::sleep(self.next(most));
    }
    /// Until when to sleep: no longer than is left, except under a hold, when nothing runs out.
    fn next(&self, most: Duration) -> Duration {
        if self.hold.as_deref().is_some_and(hold_stops_clock) {
            return most;
        }
        most.min(self.end.saturating_duration_since(self.seen))
    }
    /// What of the wait so far no hold was the reason for.
    pub fn counted(&self) -> Duration {
        self.counted
    }
}

pub struct Asked {
    pub need: u64,
    pub landing: bool,
    /// A Windows 11 of 6 GiB and more: one at a time on the host.
    pub winref: bool,
    /// MiB that have to be left once it runs: `KEEP`, or `keep_winref`.
    pub keep: u64,
    pub fair: bool,
    /// Who asks, for `host-status`.
    pub meta: Value,
    pub timeout: Duration,
    /// While this file is there only a landing's VMs start: `boot_hold`.
    pub hold: PathBuf,
}
/// Where the integrator says that no new VM may start, during a batch's boots and installs.
/// `VIBEOS_BOOT_HOLD` names another file, for tests.
pub fn boot_hold(env: &BTreeMap<String, String>) -> PathBuf {
    env.get("VIBEOS_BOOT_HOLD").map_or_else(
        || Path::new(env.get("HOME").map_or("", String::as_str)).join("vibeos-rust-staging/handoff/BOOT-HOLD"),
        PathBuf::from,
    )
}

/// The file that keeps this VM back while it is there: not a landing's own, and not one with a
/// lock folder of its own, which is a test with a stand-in for QEMU (check-tooling must run
/// through a hold), unless that test names its hold.
pub fn may_hold(env: &BTreeMap<String, String>) -> Option<PathBuf> {
    let set = |name| env.get(name).is_some_and(|v| !v.is_empty());
    if env.get("VIBEOS_JOB_CLASS").is_some_and(|c| c == "integration")
        || (set("VIBEOS_HOSTLOCK_DIR") && !set("VIBEOS_BOOT_HOLD"))
    {
        return None;
    }
    Some(boot_hold(env))
}

/// What the integrator's hold says, if it keeps this VM back.
pub fn held_back(env: &BTreeMap<String, String>) -> Option<String> {
    fs::read_to_string(may_hold(env)?).ok().map(|reason| reason.trim().to_owned())
}

/// For a command that `vm::allow_slot_wait` gave time for its VM's places: the hold that keeps the
/// VM back and the note in which the VM says whether it has them. While the one is there and the
/// other doesn't say so, the command's own limit stands still too.
pub fn command_hold(env: &Value) -> Option<(PathBuf, Option<PathBuf>)> {
    env["VIBEOS_HOST_LOCK_TIMEOUT"].as_str()?;
    let hold = may_hold(&serde_json::from_value(env.clone()).ok()?)?;
    let note = env["VIBEOS_ARTIFACT_DIR"].as_str().map(|dir| Path::new(dir).join(crate::vm::SLOT_NOTE));
    Some((hold, note))
}

/// Waits until no hold keeps this VM back. `take` does that for one that also needs memory.
pub fn past_hold(env: &BTreeMap<String, String>, timeout: Duration, say: &mut dyn FnMut(String)) -> Result<()> {
    let mut limit = Limit::of(env, timeout);
    let mut said = String::new();
    while let Some(reason) = held_back(env) {
        let now = format!("the integrator holds new boots: {reason}");
        if limit.over() {
            return Err(Error::new(format!("this VM couldn't start within {:.0} s: {now}", timeout.as_secs_f64())).with_kind("AdmissionError"));
        }
        if said != now {
            say(format!("waiting: {now}"));
            said = now;
        }
        limit.pause(AGAIN);
    }
    Ok(())
}

fn waiting(host: &Path, pool: &str) -> bool {
    fs::read_dir(host.join(format!("queue-{pool}"))).into_iter().flatten().flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .any(|e| crate::hostlock::is_held(&e.path()))
}

/// Who holds memory: (MiB, whether its QEMU runs).
fn holders(host: &Path) -> Vec<(u64, bool)> {
    (0..VMS).map(|i| host.join(format!("winmem-{i:02}"))).filter(|p| crate::hostlock::is_held(p)).map(|p| {
        // Unreadable: its holder is writing it, so it has only just come.
        let v: Value = fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        (v["need"].as_u64().unwrap_or(BESIDES + 1024), v["running"] == true)
    }).collect()
}

/// The folder of the run whose Windows reference VM holds memory now.
fn other_winref(host: &Path) -> Option<String> {
    (0..VMS).map(|i| host.join(format!("winmem-{i:02}"))).filter(|p| crate::hostlock::is_held(p)).find_map(|p| {
        let v: Value = serde_json::from_slice(&fs::read(p).ok()?).ok()?;
        (v["kind"] == "boot:winref").then(|| v["work_dir"].as_str().unwrap_or("?").to_owned())
    })
}

/// Waits until Windows has memory for this VM and takes it. `say` gets a line when it has to
/// wait, and always one with the figures it starts on.
pub fn take(host: &Path, a: &Asked, ask: &dyn Fn() -> Result<Windows>, say: &mut dyn FnMut(String)) -> Result<HeldLock> {
    let mut limit = Limit::new((!a.landing).then(|| a.hold.clone()), a.timeout);
    take_within(host, a, ask, say, &mut limit)
}

/// `take` on a clock of the caller's, who wants to know how much of the wait counted.
pub fn take_within(
    host: &Path,
    a: &Asked,
    ask: &dyn Fn() -> Result<Windows>,
    say: &mut dyn FnMut(String),
    limit: &mut Limit,
) -> Result<HeldLock> {
    let gib = |mib: u64| mib as f64 / 1024.0;
    let mut meta = a.meta.clone();
    meta["need"] = json!(a.need);
    meta["running"] = json!(false);
    let mut why = String::new();
    // Waited for before the place in the queue below, in which smaller VMs would stand behind.
    let turn = if a.winref { Some(Ticket::take(host, "winref", true, &meta)?) } else { None };
    while let Some(turn) = turn.as_ref() {
        let first = turn.as_ref().map(Ticket::first).transpose()?.unwrap_or(true);
        let other = other_winref(host);
        if first && other.is_none() {
            break;
        }
        let now = format!("one Windows reference VM runs at a time, {}", match other {
            Some(dir) => format!("now that of {dir}"),
            None => "and others came before".into(),
        });
        if limit.over() {
            return Err(Error::new(format!("this VM couldn't start within {:.0} s: {now}", a.timeout.as_secs_f64())).with_kind("AdmissionError"));
        }
        if why != now {
            say(format!("waiting: {now}"));
            why = now;
        }
        limit.pause(AGAIN);
    }
    // One that needs this much would keep the small ones behind it waiting, so it stands in no queue.
    let ticket = match a.winref {
        true => None,
        false => Ticket::take(host, if a.landing { "winmem-land" } else { "winmem" }, a.fair, &meta)?,
    };
    loop {
        let mut pause = Duration::from_millis(100);
        // Another one is just deciding, which takes it about a second. Its end is worth waiting for.
        let mut busy = false;
        let held = if a.landing { None } else { fs::read_to_string(&a.hold).ok() };
        if let Some(reason) = held {
            let now = format!("the integrator holds new boots: {}", reason.trim());
            if why != now {
                say(format!("waiting: {now}"));
            }
            why = now;
            pause = AGAIN;
        } else if ticket.as_ref().map(Ticket::first).transpose()?.unwrap_or(true) && (a.landing || !waiting(host, "winmem-land")) {
            let one = lock_file(&host.join("winmem.lock"), true, true)?;
            busy = one.is_none();
            // A landing may have come since.
            if one.is_some() && (a.landing || !waiting(host, "winmem-land")) {
                let others = holders(host);
                let coming: u64 = others.iter().filter(|(_, running)| !running).map(|(need, _)| need).sum();
                let go = match ask() {
                    Err(e) if e.kind.as_deref() == Some(NO_ANSWER) && !a.landing => {
                        let now = "Windows gives no figures about its memory, which it may be short of".to_owned();
                        if why != now {
                            say(format!("waiting for memory: {now}: {}", e.message));
                        }
                        why = now;
                        false
                    }
                    Err(e) => {
                        why = format!("Windows' memory can't be told, so this VM starts without the check: {}", e.message);
                        say(why.clone());
                        true
                    }
                    Ok(w) => {
                        let free = w.left.saturating_sub(coming);
                        let enough = free >= a.need + a.keep && (a.landing || free >= LANE);
                        let now = format!("Windows has {:.1} of {:.1} GiB left to commit{}; this VM needs {:.1} and {:.0} must stay free{} ({} QEMUs run)",
                            gib(w.left), gib(w.limit), if coming > 0 { format!(", {:.1} of it for VMs that are starting", gib(coming)) } else { String::new() },
                            gib(a.need), gib(a.keep), if a.landing { String::new() } else { format!(", {:.0} before it starts", gib(LANE)) }, w.qemus);
                        // There may be none to wait for now, but a reference VM runs on while lanes come.
                        let alone = others.is_empty() && w.qemus == 0 && !a.winref;
                        if enough {
                            say(format!("starts: {now}"));
                        } else if alone {
                            say(format!("WARNING: {now}; no other VM is there to wait for, so it starts"));
                        } else if !why.starts_with("Windows has") {
                            say(format!("waiting for memory: {now}"));
                        }
                        why = now;
                        enough || alone
                    }
                };
                if go {
                    meta["started_on"] = json!(why);
                    for i in 0..VMS {
                        let path = host.join(format!("winmem-{i:02}"));
                        if let Some(mut f) = lock_file(&path, true, true)? {
                            write_meta(&mut f, &meta)?;
                            return Ok(HeldLock::of(f, path));
                        }
                    }
                    return Err(Error::new(format!("{VMS} VMs hold memory already")).with_kind("AdmissionError"));
                }
                pause = AGAIN;
            }
        }
        if limit.over() && (!busy || Instant::now() >= limit.end + ANSWER * 2) {
            let what = if why.is_empty() { "others wait for it too, a landing first".into() } else { why };
            return Err(Error::new(format!("this VM couldn't start within {:.0} s: {what}", a.timeout.as_secs_f64())).with_kind("AdmissionError"));
        }
        if busy {
            std::thread::sleep(pause);
        } else {
            limit.pause(pause);
        }
    }
}

/// The figures it was let in on.
pub fn started_on(held: &HeldLock) -> Value {
    let meta: Value = fs::read(&held.path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    meta["started_on"].clone()
}

/// Its QEMU runs, so Windows' own figures have it now.
pub fn running(held: &mut HeldLock) -> Result<()> {
    let mut meta: Value = serde_json::from_slice(&fs::read(&held.path)?)?;
    meta["running"] = json!(true);
    held.write(&meta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    };

    const LONG: Duration = Duration::from_secs(3600);

    fn asked(need: u64, landing: bool, timeout: Duration) -> Asked {
        Asked { need, landing, winref: false, keep: KEEP, fair: true, meta: json!({"kind": "boot:test"}), timeout, hold: "/nonexistent".into() }
    }
    fn windows(left: u64, qemus: usize) -> Result<Windows> {
        Ok(Windows { limit: 128 << 10, left, qemus })
    }
    /// Asks once.
    fn once(host: &Path, need: u64, landing: bool, left: u64, qemus: usize) -> (Result<HeldLock>, String) {
        let mut said = String::new();
        let got = take(host, &asked(need, landing, Duration::ZERO), &|| windows(left, qemus), &mut |l| said += &l);
        (got, said)
    }
    /// Must start. A process that another test starts holds a lock dropped here for a moment more.
    fn starts(host: &Path, need: u64, left: u64, qemus: usize) -> (HeldLock, String) {
        let mut said = String::new();
        let got = take(host, &asked(need, false, LONG), &|| windows(left, qemus), &mut |l| said += &l);
        (got.unwrap(), said)
    }

    #[test]
    fn a_vm_needs_its_memory_and_what_qemu_takes_besides() {
        let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(need(&args(&["-M", "virt", "-m", "1G"]), "512M", "tcg"), 1024 + BESIDES);
        assert_eq!(need(&[], "512M", "tcg,thread=multi"), 512 + BESIDES);
        assert_eq!(need(&args(&["-m", "1G", "-smp", "2", "-m", "size=3G,slots=2"]), "", "tcg"), 3072 + BESIDES);
        assert_eq!(need(&args(&["-m", "1536"]), "", "tcg"), 1536 + BESIDES);
        assert_eq!(need(&[], "8G", "whpx,kernel-irqchip=on"), 8192 + BESIDES_WHPX);
    }

    #[test]
    fn windows_answer_is_read_and_nonsense_is_refused() {
        assert_eq!(parse("130395208 3449640 3\r\n").unwrap(), Windows { limit: 127339, left: 3368, qemus: 3 });
        for said in ["", "1 2", "a b c", "0 0 0"] {
            assert!(parse(said).is_err(), "{said}");
        }
    }

    #[test]
    fn one_that_only_starts_counts_until_its_qemu_runs() {
        let t = tempfile::tempdir().unwrap();
        // Windows shows the same all along: it doesn't know of the first one yet.
        let (mut first, _) = starts(t.path(), 2600, 12000, 0);
        let (second, said) = once(t.path(), 2600, false, 12000, 0);
        assert!(second.err().unwrap().message.contains("this VM couldn't start"));
        assert!(said.contains("2.5 of it for VMs that are starting"), "{said}");
        running(&mut first).unwrap();
        // Windows' figures have the first one now.
        drop(starts(t.path(), 2600, 12000, 1));
        drop(first);
        // An ended VM holds nothing.
        starts(t.path(), 2600, 12000, 0);
    }

    #[test]
    fn with_no_vm_there_one_starts_all_the_same_and_says_so() {
        let t = tempfile::tempdir().unwrap();
        let (none, said) = once(t.path(), 2600, false, 100, 1);
        assert!(none.is_err() && said.starts_with("waiting for memory"), "one of an older lane runs: {said}");
        let (_only, said) = starts(t.path(), 2600, 100, 0);
        assert!(said.contains("WARNING"), "{said}");
        assert!(once(t.path(), 2600, true, 100, 0).0.is_err(), "the next one waits for it, a landing too");
    }

    #[test]
    fn without_an_answer_from_windows_it_is_as_before() {
        let t = tempfile::tempdir().unwrap();
        let mut said = String::new();
        let held: Vec<_> = (0..5)
            .map(|_| take(t.path(), &asked(9000, false, Duration::ZERO), &|| Err(Error::new("no interop")), &mut |l| said = l).unwrap())
            .collect();
        assert_eq!(held.len(), 5);
        assert!(said.contains("without the check: no interop"), "{said}");
    }

    #[test]
    fn a_lane_waits_while_windows_is_too_busy_to_answer() {
        let t = tempfile::tempdir().unwrap();
        let silent = || Err(Error::new("powershell.exe timed out after 10s").with_kind(NO_ANSWER));
        let mut said = vec![];
        let lane = take(t.path(), &asked(2600, false, Duration::ZERO), &silent, &mut |l| said.push(l));
        assert!(lane.err().unwrap().message.contains("gives no figures"));
        assert!(said[0].starts_with("waiting for memory") && said[0].ends_with("after 10s"), "{said:?}");
        // It asks again, and starts on the first answer that shows enough.
        let asks = std::cell::Cell::new(0);
        let later = || { asks.set(asks.get() + 1); if asks.get() < 4 { silent() } else { windows(90000, 3) } };
        said.clear();
        take(t.path(), &asked(2600, false, LONG), &later, &mut |l| said.push(l)).unwrap();
        assert_eq!((asks.get(), said.len()), (4, 2), "{said:?}");
        // A landing isn't held up by it.
        take(t.path(), &asked(2600, true, LONG), &silent, &mut |_| ()).unwrap();
        // The real question tells the two apart.
        assert_eq!(parse("").map_err(|e| e.with_kind(NO_ANSWER)).unwrap_err().kind.as_deref(), Some(NO_ANSWER));
    }

    #[test]
    fn a_lane_needs_ten_gib_left_and_a_landing_only_what_must_stay() {
        let t = tempfile::tempdir().unwrap();
        let left = 9 << 10;
        let (lane, said) = once(t.path(), 2600, false, left, 1);
        assert!(lane.is_err() && said.contains("10 before it starts"), "{said}");
        let (landing, said) = once(t.path(), 2600, true, left, 1);
        landing.unwrap();
        assert!(said.starts_with("starts: Windows has 9.0 of 128.0 GiB left"), "{said}");
        let (mut lane, said) = starts(t.path(), 2600, 10 << 10, 1);
        running(&mut lane).unwrap();
        assert_eq!(format!("starts: {}", started_on(&lane).as_str().unwrap()), said);
        assert!(said.starts_with("starts: Windows has 10.0 of"), "{said}");
    }

    #[test]
    fn only_one_windows_reference_vm_runs_and_others_pass_the_one_that_waits() {
        let t = tempfile::tempdir().unwrap();
        let host = t.path();
        let winref = |dir: &str, timeout| Asked {
            winref: true, meta: json!({"kind": "boot:winref", "work_dir": dir}), ..asked(8704, false, timeout)
        };
        let plenty = || windows(90000, 1);
        let first = take(host, &winref("/runs/one", LONG), &plenty, &mut |_| ()).unwrap();
        let refused = take(host, &winref("/runs/two", Duration::ZERO), &plenty, &mut |_| ()).err().unwrap();
        assert!(refused.message.contains("now that of /runs/one"), "{}", refused.message);
        std::thread::scope(|s| {
            let (tell, told) = std::sync::mpsc::channel();
            let second = winref("/runs/two", LONG);
            let waits = s.spawn(move || take(host, &second, &|| windows(90000, 1), &mut |l| tell.send(l).unwrap()).map(drop));
            assert!(told.recv().unwrap().starts_with("waiting: one Windows reference VM runs at a time"));
            // A lane's own VM isn't behind it.
            drop(starts(host, 2600, 90000, 1));
            assert!(!waits.is_finished());
            drop(first);
            waits.join().unwrap().unwrap();
            assert!(told.recv().unwrap().starts_with("starts: "));
        });
    }

    #[test]
    fn a_windows_reference_vm_leaves_room_for_the_lanes_and_keeps_none_of_them_waiting() {
        let t = tempfile::tempdir().unwrap();
        let host = t.path();
        let winref = |timeout| Asked {
            winref: true, keep: KEEP_WINREF, meta: json!({"kind": "boot:winref", "work_dir": "/runs/one"}), ..asked(6656, false, timeout)
        };
        let short = || windows(6656 + KEEP_WINREF - 1, 1);
        let refused = take(host, &winref(Duration::ZERO), &short, &mut |_| ()).err().unwrap();
        assert!(refused.message.contains("this VM needs 6.5 and 10 must stay free"), "{}", refused.message);
        // Nor with no other VM there, unless somebody says so.
        let alone = |keep| take(host, &Asked { keep, ..winref(Duration::ZERO) }, &|| windows(6656 + KEEP_WINREF - 1, 0), &mut |_| ());
        assert!(alone(KEEP_WINREF).is_err());
        let env = |v: &str| BTreeMap::from([("VIBEOS_WINREF_LEAVE_GIB".to_owned(), v.to_owned())]);
        let (less, said) = keep_winref(&env("4")).unwrap();
        assert!(less == 4 << 10 && said.unwrap().contains("VIBEOS_WINREF_LEAVE_GIB=4"));
        drop(alone(less).unwrap());
        assert_eq!(keep_winref(&BTreeMap::new()).unwrap(), (KEEP_WINREF, None));
        assert!(keep_winref(&env("4G")).is_err());
        let enough = AtomicBool::new(false);
        std::thread::scope(|s| {
            let (tell, told) = std::sync::mpsc::channel();
            let (long, enough) = (winref(LONG), &enough);
            let left = move || windows(if enough.load(Ordering::SeqCst) { 6656 + KEEP_WINREF } else { 15000 }, 1);
            let waits = s.spawn(move || take(host, &long, &left, &mut |l| tell.send(l).unwrap()).map(drop));
            let said = told.recv().unwrap();
            let small = take(host, &asked(2600, false, Duration::ZERO), &|| windows(15000, 1), &mut |_| ()).map(drop);
            enough.store(true, Ordering::SeqCst);
            waits.join().unwrap().unwrap();
            small.unwrap();
            assert!(said.starts_with("waiting for memory: Windows has"), "{said}");
        });
    }

    #[test]
    fn while_a_landing_waits_no_lane_starts() {
        let t = tempfile::tempdir().unwrap();
        let host = t.path();
        let enough = AtomicBool::new(false);
        std::thread::scope(|s| {
            // Room for a small VM, not for the landing's.
            let ask = || windows(if enough.load(Ordering::SeqCst) { 90000 } else { 7000 }, 1);
            let landing = s.spawn(move || take(host, &asked(5000, true, LONG), &ask, &mut |_| ()));
            while !waiting(host, "winmem-land") {
                std::thread::yield_now();
            }
            let (lane, said) = once(host, 2000, false, 7000, 1);
            enough.store(true, Ordering::SeqCst);
            let landing = landing.join().unwrap().unwrap();
            let why = lane.err().expect("the landing was there first").message;
            assert!(why.contains("a landing first") && said.is_empty(), "{why} {said}");
            // Nothing waits any more.
            starts(host, 2000, 90000, 1);
            drop(landing);
        });
    }

    #[test]
    fn a_boot_hold_keeps_lanes_back_and_lets_the_landing_through() {
        let t = tempfile::tempdir().unwrap();
        let hold = t.path().join("BOOT-HOLD");
        fs::write(&hold, "batch 547\n").unwrap();
        let enough = || windows(90000, 0);
        let ask = |landing, timeout| Asked { hold: hold.clone(), ..asked(2600, landing, timeout) };
        let mut said = String::new();
        let lane = take(t.path(), &ask(false, Duration::ZERO), &enough, &mut |l| said += &l);
        assert!(lane.err().unwrap().message.contains("holds new boots: batch 547"));
        assert_eq!(said, "waiting: the integrator holds new boots: batch 547");
        take(t.path(), &ask(true, LONG), &enough, &mut |_| ()).unwrap();
        // It waits until the file goes.
        std::thread::scope(|s| {
            let (tell, told) = std::sync::mpsc::channel();
            let ask = ask(false, LONG);
            let host = t.path();
            let lane = s.spawn(move || take(host, &ask, &|| windows(90000, 0), &mut |l| tell.send(l).unwrap()).map(drop));
            assert!(told.recv().unwrap().contains("holds new boots"));
            assert!(!lane.is_finished());
            fs::remove_file(&hold).unwrap();
            lane.join().unwrap().unwrap();
        });
    }

    #[test]
    fn a_hold_stops_the_clock_and_a_forgotten_one_does_not() {
        let t = tempfile::tempdir().unwrap();
        let hold = t.path().join("BOOT-HOLD");
        let short = Duration::from_millis(20);
        let past = || std::thread::sleep(short * 3);
        fs::write(&hold, "batch 555").unwrap();
        let mut limit = Limit::new(Some(hold.clone()), short);
        past();
        assert!(!limit.over());
        assert_eq!(limit.counted(), Duration::ZERO);
        // Little is left, and it still doesn't ask in a tight loop.
        assert_eq!(limit.next(LONG), LONG);
        fs::remove_file(&hold).unwrap();
        assert!(limit.next(LONG) <= short);
        past();
        assert!(limit.over());
        assert!(limit.counted() >= short);

        fs::write(&hold, "batch 555").unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(5 * 3600);
        fs::File::options().write(true).open(&hold).unwrap().set_modified(old).unwrap();
        let mut limit = Limit::new(Some(hold), short);
        past();
        assert!(limit.over());
    }

    #[test]
    fn only_a_command_that_waits_for_a_vm_gets_the_hold() {
        let env = |more: Value| {
            let mut env = json!({"HOME": "/h"});
            env.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            command_hold(&env)
        };
        let hold = PathBuf::from("/h/vibeos-rust-staging/handoff/BOOT-HOLD");
        assert_eq!(env(json!({"VIBEOS_HOST_LOCK_TIMEOUT": "1800"})), Some((hold.clone(), None)));
        assert_eq!(
            env(json!({"VIBEOS_HOST_LOCK_TIMEOUT": "1800", "VIBEOS_ARTIFACT_DIR": "/r/net"})),
            Some((hold, Some("/r/net/vm-slot.json".into())))
        );
        assert_eq!(env(json!({})), None);
        assert_eq!(env(json!({"VIBEOS_HOST_LOCK_TIMEOUT": "1800", "VIBEOS_JOB_CLASS": "integration"})), None);
        assert_eq!(command_hold(&Value::Null), None);
    }

    #[test]
    fn a_hold_is_for_real_vms_of_lanes_on_either_side() {
        let t = tempfile::tempdir().unwrap();
        let hold = t.path().join("vibeos-rust-staging/handoff/BOOT-HOLD");
        fs::create_dir_all(hold.parent().unwrap()).unwrap();
        let home = t.path().to_str().unwrap();
        let env = |more: &[(&str, &str)]| -> BTreeMap<String, String> {
            [("HOME", home)].iter().chain(more).map(|(k, v)| (k.to_string(), v.to_string())).collect()
        };
        assert_eq!(held_back(&env(&[])), None);
        past_hold(&env(&[]), Duration::ZERO, &mut |l| panic!("{l}")).unwrap();
        fs::write(&hold, "batch 549\n").unwrap();
        for lane in [env(&[]), env(&[("VIBEOS_JOB_CLASS", "background")])] {
            assert_eq!(held_back(&lane).as_deref(), Some("batch 549"));
            let refused = past_hold(&lane, Duration::ZERO, &mut |_| ()).unwrap_err();
            assert!(refused.message.contains("holds new boots: batch 549"), "{}", refused.message);
        }
        assert_eq!(held_back(&env(&[("VIBEOS_JOB_CLASS", "integration")])), None);
        assert_eq!(held_back(&env(&[("VIBEOS_HOSTLOCK_DIR", "/x")])), None);
        let named = [("VIBEOS_HOSTLOCK_DIR", "/x"), ("VIBEOS_BOOT_HOLD", hold.to_str().unwrap())];
        assert_eq!(held_back(&env(&named)).as_deref(), Some("batch 549"));
        // It waits until the file goes, and says why once.
        std::thread::scope(|s| {
            let (tell, told) = std::sync::mpsc::channel();
            let lane = env(&[]);
            let waits = s.spawn(move || past_hold(&lane, LONG, &mut |l| tell.send(l).unwrap()));
            assert_eq!(told.recv().unwrap(), "waiting: the integrator holds new boots: batch 549");
            assert!(!waits.is_finished());
            fs::remove_file(&hold).unwrap();
            waits.join().unwrap().unwrap();
            assert!(told.recv().is_err());
        });
    }

    /// A Windows that shows a VM only once its QEMU runs, and twelve VMs that come at once.
    #[test]
    fn vms_that_come_together_never_take_the_same_memory() {
        const ROOM: u64 = 20000;
        const NEED: u64 = 2500;
        let t = tempfile::tempdir().unwrap();
        // What Windows shows as taken, and what the VMs really take.
        let (shown, real) = (Mutex::new((0, 0)), Mutex::new((0u64, 0u64)));
        std::thread::scope(|s| {
            for i in 0..12 {
                let (shown, real, host) = (&shown, &real, t.path());
                s.spawn(move || {
                    let ask = || {
                        let (taken, qemus) = *shown.lock().unwrap();
                        windows(ROOM - taken, qemus)
                    };
                    let mut held = take(host, &asked(NEED, i % 4 == 0, LONG), &ask, &mut |_| ()).unwrap();
                    {
                        let mut real = real.lock().unwrap();
                        real.0 += NEED;
                        real.1 = real.1.max(real.0);
                    }
                    std::thread::sleep(Duration::from_millis(3));
                    { let mut s = shown.lock().unwrap(); s.0 += NEED; s.1 += 1; }
                    running(&mut held).unwrap();
                    std::thread::sleep(Duration::from_millis(10));
                    real.lock().unwrap().0 -= NEED;
                    { let mut s = shown.lock().unwrap(); s.0 -= NEED; s.1 -= 1; }
                    drop(held);
                });
            }
        });
        let most = real.lock().unwrap().1;
        assert!(most + KEEP <= ROOM && most >= NEED, "{most}");
    }
}
