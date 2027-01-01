//! `prune --share --nightly`: a sharing round every night, 04:30 to 06:00, by a systemd user
//! timer. The user approved it on 2026-12-31; the hours and the rules are the integrator's.
//!
//! It makes way: while the integrator holds the builds, a gate or a landing runs or the
//! integrator's worktree is busy, it doesn't start, and it pauses where it is when that begins:
//! the first night it ended instead, for a lane's install, after a quarter of an hour of listing
//! files and before it had shared one (2027-01-01). Short memory ends it. What ends or keeps it
//! from starting, it tries again every 15 minutes until 06:00. Files of a worktree that builds or
//! installs stay as they are, and those of the integrator's while it isn't on master.
//!
//! It asks before every file and every MiB of one, and holds a lock on `SIGN` except while it waits.
//! So whoever needs the disk to themselves writes the BUILD-HOLD and then waits for that lock:
//! `flock -w 60 ~/.local/state/vibeos/share.working true`. That takes a few seconds, no longer than
//! the limit it names, and nothing if no round runs or one was killed.
//!
//! One line a night goes to `share-nightly.log`. If a shared file reads back other than before,
//! no round starts any more, by hand neither, and one that runs ends, until somebody has looked and
//! removed both notes: `share-nightly.stopped`, and SHARE-STOPPED in the handoff folder, which
//! anybody may write.
use crate::{Error, Result};
use chrono::{NaiveDateTime, NaiveTime};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};

pub const UNIT: &str = "vibeos-share-nightly";
const FROM: (u32, u32) = (4, 30);
const TO: (u32, u32) = (6, 0);
const AGAIN: Duration = Duration::from_secs(15 * 60);

/// Locked in the state folder by a round's threads while they work.
pub const SIGN: &str = "share.working";

/// What a round of `prune --share --apply` did.
#[derive(Debug, Default, Clone)]
pub struct Round {
    pub shared: u64,
    pub checked: u64,
    pub wrong: Vec<PathBuf>,
    /// Why it ended early.
    pub stopped: Option<String>,
    /// Worktrees left out, and files left alone because their worktree got busy.
    pub without: Vec<String>,
    pub left: u64,
}

pub struct Night<'a> {
    /// The folder of the log and the note.
    pub state: &'a Path,
    /// The note's copy where the lanes look.
    pub handoff: &'a Path,
    pub clock: &'a dyn Fn() -> NaiveDateTime,
    /// Why no round may run now.
    pub stop: &'a dyn Fn() -> Option<String>,
    pub round: &'a mut dyn FnMut() -> Result<Round>,
    pub sleep: &'a dyn Fn(Duration),
}

fn at((h, m): (u32, u32)) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).expect("a time of day")
}
/// Whether the night's hours are over, or not yet there.
pub fn outside(now: NaiveDateTime) -> bool {
    !(at(FROM)..at(TO)).contains(&now.time())
}
pub fn state_dir(home: &str) -> PathBuf {
    Path::new(home).join(".local/state/vibeos")
}
/// Why nothing may be shared any more: a round once found a wrong file, or somebody says so.
pub fn stopped_for_good(state: &Path, handoff: &Path) -> Option<String> {
    [state.join("share-nightly.stopped"), handoff.join("SHARE-STOPPED")].iter().find_map(|note| match fs::read_to_string(note) {
        Ok(text) => Some(format!("{} (remove {} once the cause is known)", text.lines().next().unwrap_or("stopped"), note.display())),
        Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => None,
        Err(e) => Some(format!("{} can't be read: {e}", note.display())),
    })
}
/// Any round that finds a wrong file ends the sharing, the nightly one and those by hand.
pub fn stop_for_good(state: &Path, handoff: &Path, wrong: &[PathBuf], when: NaiveDateTime) -> Result<()> {
    let mut text = format!("{}: {} shared files read back with other contents than before; nothing is shared any more\n", when.format("%Y-%m-%d %H:%M"), wrong.len());
    for p in wrong {
        text += &format!("{}\n", p.display());
    }
    fs::create_dir_all(state)?;
    fs::write(state.join("share-nightly.stopped"), &text)?;
    // Either note stops it. This one is where the integrator and the control plane look.
    if handoff.is_dir() {
        fs::write(handoff.join("SHARE-STOPPED"), &text)?;
    }
    Ok(())
}

fn log(n: &Night, began: NaiveDateTime, what: &str) -> Result<()> {
    let line = format!("{} to {}  {what}\n", began.format("%Y-%m-%d %H:%M"), (n.clock)().format("%H:%M"));
    print!("{line}");
    fs::create_dir_all(n.state)?;
    fs::OpenOptions::new().create(true).append(true).open(n.state.join("share-nightly.log"))?.write_all(line.as_bytes())?;
    Ok(())
}

pub fn night(n: &mut Night) -> Result<u8> {
    let began = (n.clock)();
    if let Some(why) = stopped_for_good(n.state, n.handoff) {
        log(n, began, &format!("nothing: stopped for good, {why}"))?;
        return Ok(0);
    }
    if outside(began) {
        println!("the nightly round runs from 04:30 to 06:00 only; by hand: prune --share --new --apply");
        return Ok(0);
    }
    let (mut all, mut whys) = (Round::default(), Vec::<String>::new());
    let whole = loop {
        let why = match (n.stop)() {
            Some(why) => why,
            None => {
                let r = match (n.round)() {
                    Ok(r) => r,
                    Err(e) => {
                        log(n, began, &format!("FAILED: {}", e.message))?;
                        return Err(e);
                    }
                };
                all.shared += r.shared;
                all.checked += r.checked;
                all.left = r.left;
                all.without = r.without;
                if !r.wrong.is_empty() {
                    stop_for_good(n.state, n.handoff, &r.wrong, (n.clock)())?;
                    log(n, began, &format!("STOPPED FOR GOOD: {} shared files read back wrong; {}", r.wrong.len(), summary(&all)))?;
                    return Ok(1);
                }
                match r.stopped {
                    Some(why) => why,
                    None => break true,
                }
            }
        };
        // Written while the round ran: no new try, not even after the note's removal this night.
        if let Some(why) = stopped_for_good(n.state, n.handoff) {
            log(n, began, &format!("STOPPED FOR GOOD: {why}; {}, not a whole round", summary(&all)))?;
            return Ok(0);
        }
        if !whys.contains(&why) {
            whys.push(why);
        }
        if outside((n.clock)() + AGAIN) {
            break false;
        }
        (n.sleep)(AGAIN);
    };
    let waited = if whys.is_empty() { String::new() } else { format!("; made way for: {}", whys.join(", ")) };
    log(n, began, &format!("{}{}{waited}", summary(&all), if whole { "" } else { ", not a whole round" }))?;
    Ok(0)
}

fn summary(r: &Round) -> String {
    let mut s = format!("shared {:.1} GiB, read {} files again, {} wrong", r.shared as f64 / (1u64 << 30) as f64, r.checked, r.wrong.len());
    if !r.without.is_empty() {
        s += &format!("; without {}", r.without.join(", "));
    }
    if r.left > 0 {
        s += &format!("; {} files left alone, their worktrees got busy", r.left);
    }
    s
}

/// The units. systemd expands percent signs even inside quotes.
pub fn units(program: &Path, repo: &Path) -> (String, String) {
    let quoted = |p: &Path| format!("\"{}\"", p.display().to_string().replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%").replace('$', "$$"));
    let service = format!(
        "[Unit]\nDescription=VibeOS: identical files share their disk blocks\n\
         [Service]\nType=oneshot\n\
         ExecStart={} --root {} cli prune --share --nightly run\n\
         Nice=19\nIOSchedulingClass=idle\nTimeoutStartSec=100min\n",
        quoted(program),
        quoted(repo)
    );
    // Not Persistent: a night the computer was off is not made up for in the daytime.
    let timer = format!(
        "[Unit]\nDescription=VibeOS: share identical files every night\n\
         [Timer]\nOnCalendar=*-*-* {:02}:{:02}:00\nPersistent=false\n\
         [Install]\nWantedBy=timers.target\n",
        FROM.0, FROM.1
    );
    (service, timer)
}

/// The program the timer runs is a copy, outside every worktree: a worktree's own is rebuilt
/// when its sources change, which must not happen at night while the builds are on hold.
fn program(home: &str) -> PathBuf {
    Path::new(home).join(".local/share/vibeos/share-nightly/vibeos-test")
}
fn unit_files(home: &str) -> [PathBuf; 2] {
    ["service", "timer"].map(|k| Path::new(home).join(format!(".config/systemd/user/{UNIT}.{k}")))
}

type Systemctl<'a> = &'a dyn Fn(&[&str]) -> Result<()>;

pub fn install(home: &str, handoff: &Path, from: &Path, repo: &Path, systemctl: Systemctl) -> Result<()> {
    if let Some(why) = stopped_for_good(&state_dir(home), handoff) {
        return Err(Error::new(format!("sharing is stopped: {why}")).with_kind("Refused"));
    }
    let program = program(home);
    fs::create_dir_all(program.parent().expect("has a folder"))?;
    // Not over the old one: it may be running.
    let new = program.with_extension("new");
    fs::copy(from, &new)?;
    fs::rename(&new, &program)?;
    let (service, timer) = units(&program, repo);
    let [s, t] = unit_files(home);
    fs::create_dir_all(s.parent().expect("has a folder"))?;
    fs::write(&s, service)?;
    fs::write(&t, timer)?;
    systemctl(&["--user", "daemon-reload"])?;
    systemctl(&["--user", "enable", "--now", &format!("{UNIT}.timer")])?;
    println!("installed: {} runs every night at {:02}:{:02}, from {}", UNIT, FROM.0, FROM.1, program.display());
    println!("  the log: {}", state_dir(home).join("share-nightly.log").display());
    println!("  install again after a change to prune --share; `--nightly remove` takes it away");
    Ok(())
}

pub fn remove(home: &str, systemctl: Systemctl) -> Result<()> {
    let files = unit_files(home);
    if files.iter().any(|f| f.exists()) {
        systemctl(&["--user", "disable", "--now", &format!("{UNIT}.timer")])?;
        // One that runs just now ends too; what it shared stays, and nothing is half done.
        systemctl(&["--user", "stop", &format!("{UNIT}.service")])?;
    }
    for f in files.iter().chain([&program(home)]) {
        match fs::remove_file(f) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    systemctl(&["--user", "daemon-reload"])?;
    println!("removed: {UNIT}; the log stays in {}", state_dir(home).display());
    Ok(())
}

pub fn status(home: &str, handoff: &Path) {
    println!("{UNIT}: {}", if unit_files(home).iter().all(|f| f.exists()) { "installed" } else { "not installed" });
    if let Some(why) = stopped_for_good(&state_dir(home), handoff) {
        println!("  STOPPED: {why}");
    }
    let log = fs::read_to_string(state_dir(home).join("share-nightly.log")).unwrap_or_default();
    let lines: Vec<&str> = log.lines().collect();
    for l in &lines[lines.len().saturating_sub(7)..] {
        println!("  {l}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn day(h: u32, m: u32) -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2027, 1, 2).unwrap().and_hms_opt(h, m, 0).unwrap()
    }
    /// A night from `start` with one answer per round, and what stands in the way by the time.
    fn run(state: &Path, start: NaiveDateTime, stop: impl Fn(NaiveDateTime) -> Option<String>, rounds: Vec<Round>) -> (u8, usize, NaiveDateTime, String) {
        let now = Cell::new(start);
        let left = RefCell::new(rounds.into_iter());
        let mut ran = 0;
        let rc = night(&mut Night {
            state,
            handoff: state,
            clock: &|| now.get(),
            stop: &|| stop(now.get()),
            round: &mut || {
                ran += 1;
                now.set(now.get() + Duration::from_secs(600));
                Ok(left.borrow_mut().next().expect("no more rounds than expected"))
            },
            sleep: &|d| now.set(now.get() + d),
        })
        .unwrap();
        (rc, ran, now.get(), fs::read_to_string(state.join("share-nightly.log")).unwrap_or_default())
    }
    fn round(gib: u64) -> Round {
        Round { shared: gib << 30, checked: 7, ..Round::default() }
    }

    #[test]
    fn a_quiet_night_is_one_round_and_one_line() {
        let t = tempfile::tempdir().unwrap();
        let (rc, ran, _, log) = run(t.path(), day(4, 30), |_| None, vec![Round { without: vec!["vibeos-fex (building)".into()], ..round(12) }]);
        assert_eq!((rc, ran), (0, 1));
        assert_eq!(log, "2027-01-02 04:30 to 04:40  shared 12.0 GiB, read 7 files again, 0 wrong; without vibeos-fex (building)\n");
    }
    #[test]
    fn it_waits_for_a_hold_goes_on_and_adds_up() {
        let t = tempfile::tempdir().unwrap();
        let until = day(5, 0);
        let (_, ran, _, log) = run(t.path(), day(4, 30), |now| (now < until).then(|| "BUILD-HOLD".into()), vec![
            Round { stopped: Some("a gate".into()), ..round(1) },
            round(2),
        ]);
        assert_eq!(ran, 2);
        assert_eq!(log, "2027-01-02 04:30 to 05:35  shared 3.0 GiB, read 14 files again, 0 wrong; made way for: BUILD-HOLD, a gate\n");
    }
    #[test]
    fn a_night_that_is_never_free_ends_by_six_with_its_reason() {
        let t = tempfile::tempdir().unwrap();
        let (rc, ran, end, log) = run(t.path(), day(4, 30), |_| Some("BUILD-HOLD".into()), vec![]);
        assert_eq!((rc, ran), (0, 0));
        assert!(end < day(6, 0), "{end}");
        assert!(log.contains("shared 0.0 GiB") && log.contains("not a whole round; made way for: BUILD-HOLD"), "{log}");
        assert_eq!(log.lines().count(), 1);
    }
    #[test]
    fn outside_its_hours_it_does_nothing() {
        let t = tempfile::tempdir().unwrap();
        for now in [day(4, 29), day(6, 0), day(14, 0)] {
            assert_eq!(run(t.path(), now, |_| None, vec![]).1, 0);
        }
    }
    #[test]
    fn a_wrong_file_ends_it_for_good_and_says_so_where_the_lanes_look() {
        let t = tempfile::tempdir().unwrap();
        let bad = Round { wrong: vec!["/w/build-amd64/x.dll".into()], ..round(1) };
        let (rc, ran, _, log) = run(t.path(), day(4, 30), |_| None, vec![bad]);
        assert_eq!((rc, ran), (1, 1));
        assert!(log.contains("STOPPED FOR GOOD"), "{log}");
        assert!(fs::read_to_string(t.path().join("SHARE-STOPPED")).unwrap().contains("/w/build-amd64/x.dll"));
        assert!(stopped_for_good(t.path(), t.path()).unwrap().contains("share-nightly.stopped"));
        // The next nights don't share, and an installation doesn't get round it.
        assert_eq!(run(t.path(), day(4, 30), |_| None, vec![]).1, 0);
        let home = t.path().join("home");
        stop_for_good(&state_dir(home.to_str().unwrap()), t.path(), &[], day(5, 0)).unwrap();
        assert!(install(home.to_str().unwrap(), &home, Path::new("/bin/true"), t.path(), &|_| panic!("no systemctl")).is_err());
    }
    #[test]
    fn a_stop_note_written_while_it_runs_or_waits_ends_the_night() {
        for waits in [false, true] {
            let t = tempfile::tempdir().unwrap();
            let note = t.path().join("SHARE-STOPPED");
            let stop = |now| {
                (waits && now >= day(4, 45)).then(|| fs::write(&note, "by hand\n").unwrap());
                waits.then(|| "BUILD-HOLD".into())
            };
            let now = Cell::new(day(4, 30));
            let mut ran = 0;
            night(&mut Night {
                state: &t.path().join("state"),
                handoff: t.path(),
                clock: &|| now.get(),
                stop: &|| stop(now.get()),
                round: &mut || {
                    ran += 1;
                    fs::write(&note, "by hand\n").unwrap();
                    Ok(Round { stopped: Some("sharing is stopped".into()), ..round(1) })
                },
                sleep: &|d| now.set(now.get() + d),
            })
            .unwrap();
            assert_eq!((ran, now.get()), if waits { (0, day(4, 45)) } else { (1, day(4, 30)) });
            let log = fs::read_to_string(t.path().join("state/share-nightly.log")).unwrap();
            assert!(log.contains("STOPPED FOR GOOD: by hand") && log.contains("SHARE-STOPPED") && log.lines().count() == 1, "{log}");
        }
    }
    #[test]
    fn it_installs_a_copy_of_the_program_and_takes_everything_away_again() {
        let t = tempfile::tempdir().unwrap();
        let home = t.path().to_str().unwrap();
        let from = t.path().join("built");
        fs::write(&from, "program").unwrap();
        let calls = RefCell::new(vec![]);
        let systemctl = |a: &[&str]| { calls.borrow_mut().push(a.join(" ")); Ok(()) };
        for _ in 0..2 {
            install(home, t.path(), &from, Path::new("/r/50% \"q\""), &systemctl).unwrap();
        }
        let service = fs::read_to_string(&unit_files(home)[0]).unwrap();
        assert!(service.contains("--root \"/r/50%% \\\"q\\\"\" cli prune --share --nightly run\n"), "{service}");
        assert!(fs::read_to_string(&unit_files(home)[1]).unwrap().contains("OnCalendar=*-*-* 04:30:00\n"));
        assert_eq!(fs::read_to_string(program(home)).unwrap(), "program");
        assert!(calls.borrow().contains(&"--user enable --now vibeos-share-nightly.timer".to_owned()));
        for _ in 0..2 {
            remove(home, &systemctl).unwrap();
        }
        assert!(!program(home).exists() && unit_files(home).iter().all(|f| !f.exists()));
        assert_eq!(calls.borrow().iter().filter(|c| c.contains("disable --now")).count(), 1);
    }
}
