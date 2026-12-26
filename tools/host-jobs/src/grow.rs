//! A narrowed job takes free slots while it runs (`--grow`).
//!
//! A wide job that waited too long starts on whatever is free, down to one slot
//! (`granted_width`), and used to keep that width to its end: 17 of 78 whole-tree lints ran on
//! one CPU for a median of 25 minutes (2026-12-21/22), each holding its full memory reservation,
//! some of them beside a dozen idle slots.
//!
//! Its guardian asks once a second, after a full dispatch, for the slots that pass left over, and
//! the lane cap holds as for a new job (`Broker::dispatch_for`). Leftovers alone starve it while
//! the queue is never empty: beside two 14-step builds a whole-tree check ran 485 s on one slot,
//! 620 s in all instead of 216 (2026-12-25). So it also has a turn (`Share`): for every slot a
//! waiting job gets, the next free one is kept for the oldest growing job. The order is what makes a crash safe: lock the slots, record them in
//! the ticket, and only then can the command see them, because the ticket is what it reads
//! (`VIBEOS_HOST_JOB_TICKET`). The guardian holds every lock, so all of them go when it does.
use super::{is_landing, number, numbers, weight, with_number, Broker, Ticket};
use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    thread::JoinHandle,
    time::{Duration, Instant},
};

const EVERY: Duration = Duration::from_secs(1);
/// How often it looks whether a slot is kept for it: one small file, no lock.
const LOOK: Duration = Duration::from_millis(50);
/// A slot kept this long was not fetched (the job's grow thread gave up): the turn lapses, so
/// a slot never idles for a job that will not take it.
const LAPSE_MS: u64 = 5_000;

/// The turns of the oldest growing job. It may take one slot for each a waiting job got since
/// it last took one, so at most every second slot that frees goes to it. Kept in
/// `<root>/grow-share` between passes, under the queue mutex.
#[derive(Default)]
pub struct Share {
    pid: usize,
    lane: String,
    landing: bool,
    /// Slots it still wants.
    want: usize,
    /// Slots waiting jobs got ahead of it and it has not had back.
    turns: usize,
    /// Since when slots have been kept for it without it taking any; 0 when none are.
    since: u64,
    now: u64,
}

impl Share {
    pub fn load(root: &Path, rows: &[super::Row], now: u64) -> Self {
        let Some((_, body)) = rows
            .iter()
            .filter(|r| r.4.contains("\"state\":\"active\""))
            .filter(|r| number(&r.4, "cpu_grows_to").is_some_and(|to| to > weight(&r.4)))
            .map(|r| (r.1, &r.4))
            .min_by_key(|(born, _)| *born)
        else {
            return Self::default();
        };
        let mut out = Self {
            pid: number(body, "pid").unwrap_or(0),
            lane: super::lanes::of(body).into(),
            landing: is_landing(body),
            want: number(body, "cpu_grows_to").unwrap_or(0) - weight(body),
            now,
            ..Self::default()
        };
        if let Some([pid, turns, _, since]) = read(root) {
            let lapsed = since > 0 && now.saturating_sub(since) > LAPSE_MS;
            if pid as usize == out.pid && !lapsed {
                (out.turns, out.since) = (turns as usize, since);
            }
        }
        out
    }
    /// Must a waiting ticket leave the kept slots alone? Not one that needs several slots at
    /// once (it gathers them as before), not a gate's while a lane's job grows, and not a nested
    /// one, whose parent holds slots until it is done.
    pub fn binds(&self, landing: bool, nested: bool, min_width: usize) -> bool {
        self.want > 0 && !nested && min_width <= 1 && (self.landing || !landing)
    }
    /// A waiting job got `slots`.
    pub fn passed_over(&mut self, slots: usize) {
        self.turns = (self.turns + slots).min(self.want);
    }
    /// How many of `free` slots are kept, given the room a job of its lane and class has.
    pub fn kept(&self, free: usize, room: impl Fn(&str, bool) -> usize) -> usize {
        self.turns.min(self.want).min(free).min(room(&self.lane, self.landing))
    }
    pub fn is_for(&self, body: &str) -> bool {
        self.want > 0 && number(body, "pid") == Some(self.pid)
    }
    /// `kept` slots stay free for it after this pass, which gave it `took`. A failed write
    /// costs a turn, never a dispatch.
    pub fn save(&self, root: &Path, kept: usize, took: usize) {
        let path = root.join("grow-share");
        if self.want == 0 {
            let _ = std::fs::remove_file(path);
            return;
        }
        let since = match (kept, took, self.since) {
            (0, ..) => 0,
            (_, 0, since) if since > 0 => since,
            _ => self.now,
        };
        let turns = self.turns.saturating_sub(took);
        let tmp = root.join(format!("grow-share.{}", std::process::id()));
        if std::fs::write(&tmp, format!("{} {turns} {kept} {since}\n", self.pid)).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }
}

/// `grow-share`: pid, turns, slots kept, since.
fn read(root: &Path) -> Option<[u64; 4]> {
    let text = std::fs::read_to_string(root.join("grow-share")).ok()?;
    let fields: Vec<u64> = text.split_whitespace().map_while(|f| f.parse().ok()).collect();
    fields.try_into().ok()
}

/// What a job holds beyond the slots it started on.
#[derive(Default)]
pub struct Grown {
    /// The ticket's fields with every slot held now; empty if it never grew.
    pub meta: String,
    pub locks: Vec<File>,
}

pub struct Grower {
    stop: Arc<(Mutex<bool>, Condvar)>,
    thread: Option<JoinHandle<Grown>>,
}

impl Grower {
    /// Grow `ticket`, running at `weight`, to at most `wanted` slots until `finish`. The caller
    /// has written the ticket as active, and is this process: the locks are taken in it.
    pub fn start(ticket: &Ticket, weight: usize, wanted: usize) -> io::Result<Self> {
        let stop = Arc::new((Mutex::new(false), Condvar::new()));
        let (signal, path, meta) = (stop.clone(), ticket.path.clone(), ticket.meta.clone());
        let thread = std::thread::Builder::new()
            .name("grow".into())
            .spawn(move || {
                let mut grown = Grown::default();
                if let Err(e) = run(&signal, &path, meta, weight, wanted, &mut grown) {
                    // The job keeps what it has: growing is an extra, never a reason to fail.
                    eprintln!("host-jobs: this job stays at its width: {e}");
                }
                grown
            })?;
        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }

    /// Stop growing. The caller drops the locks once the command has ended.
    pub fn finish(mut self) -> io::Result<Grown> {
        self.end().unwrap_or_else(|| Ok(Grown::default()))
    }

    fn end(&mut self) -> Option<io::Result<Grown>> {
        *self.stop.0.lock().unwrap() = true;
        self.stop.1.notify_one();
        Some(
            self.thread
                .take()?
                .join()
                .map_err(|_| io::Error::other("grow thread panicked")),
        )
    }
}

/// An early return must not leave the thread writing to a ticket about to be removed.
impl Drop for Grower {
    fn drop(&mut self) {
        let _ = self.end();
    }
}

fn run(
    stop: &(Mutex<bool>, Condvar),
    path: &PathBuf,
    mut meta: String,
    mut weight: usize,
    wanted: usize,
    grown: &mut Grown,
) -> io::Result<()> {
    let broker = Broker::new()?;
    let started = Instant::now();
    let pid = number(&meta, "pid").unwrap_or(0) as u64;
    let mut asked = Instant::now();
    while weight < wanted {
        let done = stop.0.lock().unwrap();
        if *stop
            .1
            .wait_timeout_while(done, LOOK, |done| !*done)
            .unwrap()
            .0
        {
            break;
        }
        let kept = read(&broker.root).is_some_and(|[p, _, kept, _]| p == pid && kept > 0);
        if !kept && asked.elapsed() < EVERY {
            continue;
        }
        asked = Instant::now();
        let _guard = broker.mutex()?;
        let mut slots = super::held_slots(&meta);
        for index in broker.dispatch_for(Some(path))? {
            if let Some(lock) = broker.slot_at("cpu", index)? {
                grown.locks.push(lock);
                slots.push(index);
            }
        }
        if slots.len() > weight {
            weight = slots.len();
            meta = with_slots(&meta, &slots, started.elapsed());
            record(path, &meta)?;
            grown.meta.clone_from(&meta);
        }
    }
    Ok(())
}

/// `meta` holding `slots`, with the width it started at and when it last grew.
fn with_slots(meta: &str, slots: &[usize], at: Duration) -> String {
    let from = number(meta, "cpu_grown_from")
        .or(number(meta, "cpu_weight"))
        .unwrap_or(1);
    let mut out = with_number(meta, "cpu_weight", slots.len());
    if numbers(&out, "cpu_slots").is_some() {
        let (before, rest) = out.split_once(",\"cpu_slots\":[").unwrap();
        out = format!("{before}{}", rest.split_once(']').unwrap().1);
    }
    let at = at.as_millis() as usize;
    if number(&out, "cpu_grown_from").is_some() {
        out = with_number(&out, "cpu_grown_ms", at);
    } else {
        out.push_str(&format!(",\"cpu_grown_from\":{from},\"cpu_grown_ms\":{at}"));
    }
    let list: Vec<String> = slots.iter().map(usize::to_string).collect();
    out.push_str(&format!(",\"cpu_slots\":[{}]", list.join(",")));
    out
}

/// Rewrite the running ticket in place, never creating it: its file carries the lock that says
/// the job lives.
fn record(path: &Path, meta: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).truncate(true).open(path)?;
    let pid = std::process::id();
    file.write_all(format!("{{{meta},\"state\":\"active\",\"guardian_pid\":{pid}}}").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_slot_nobody_fetches_is_given_up_and_another_jobs_turns_do_not_count() {
        let dir = std::env::temp_dir().join(format!("grow-share-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let row = |pid: usize, born: u64, weight: usize| -> super::super::Row {
            let body = format!(
                "{{\"pid\":{pid},\"cpu_weight\":{weight},\"cpu_grows_to\":4,\"state\":\"active\"}}"
            );
            (PathBuf::new(), born, 0, "lint".into(), body)
        };
        let rows = [row(7, 20, 1), row(5, 10, 1)];
        let mut share = Share::load(&dir, &rows, 1_000);
        assert!(share.is_for(&rows[1].4), "the oldest first");
        assert_eq!(share.kept(8, |_, _| 8), 0, "no turn before anybody passed it");
        share.passed_over(9);
        assert_eq!(share.kept(8, |_, _| 8), 3, "never more than it still wants");
        assert_eq!(share.kept(8, |_, _| 1), 1, "nor than a job of its class may have");
        share.save(&dir, 3, 0);
        let at = |rows: &[super::super::Row], now| Share::load(&dir, rows, now).kept(8, |_, _| 8);
        assert_eq!(at(&rows, 1_000 + LAPSE_MS), 3);
        assert_eq!(at(&rows, 1_001 + LAPSE_MS), 0, "not fetched: the slot is anybody's again");
        assert_eq!(at(&rows[..1], 1_000), 0, "the next job starts without the first one's turns");
        assert_eq!(at(&[row(5, 10, 4)], 1_000), 0, "full width");
        Share::load(&dir, &[], 1_000).save(&dir, 0, 0);
        assert!(!dir.join("grow-share").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_grown_ticket_names_every_slot_once_and_keeps_its_first_width() {
        let meta = "\"kind\":\"lint\",\"cpu_weight\":1,\"cpu_weight_requested\":8,\"cpu_slot\":4";
        let once = with_slots(meta, &[4, 7], Duration::from_millis(1500));
        let twice = with_slots(&once, &[4, 7, 2], Duration::from_millis(2500));
        for (body, slots, at) in [(&once, vec![4, 7], 1500), (&twice, vec![4, 7, 2], 2500)] {
            assert_eq!(number(body, "cpu_weight"), Some(slots.len()), "{body}");
            assert_eq!(super::super::held_slots(body), slots, "{body}");
            assert_eq!(number(body, "cpu_grown_from"), Some(1), "{body}");
            assert_eq!(number(body, "cpu_grown_ms"), Some(at), "{body}");
            assert_eq!(number(body, "cpu_weight_requested"), Some(8), "{body}");
            assert_eq!(body.matches("cpu_slots").count(), 1, "{body}");
        }
    }
}
