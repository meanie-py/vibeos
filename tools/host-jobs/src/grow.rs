//! A narrowed job takes free slots while it runs (`--grow`).
//!
//! A wide job that waited too long starts on whatever is free, down to one slot
//! (`granted_width`), and used to keep that width to its end: 17 of 78 whole-tree lints ran on
//! one CPU for a median of 25 minutes (2026-12-21/22), each holding its full memory reservation,
//! some of them beside a dozen idle slots.
//!
//! Its guardian asks once a second, after a full dispatch, for the slots that pass left over, so
//! every waiting ticket has had its turn and the lane cap holds as for a new job
//! (`Broker::dispatch_for`). The order is what makes a crash safe: lock the slots, record them in
//! the ticket, and only then can the command see them, because the ticket is what it reads
//! (`VIBEOS_HOST_JOB_TICKET`). The guardian holds every lock, so all of them go when it does.
use super::{number, numbers, with_number, Broker, Ticket};
use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    thread::JoinHandle,
    time::{Duration, Instant},
};

const EVERY: Duration = Duration::from_secs(1);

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
    while weight < wanted {
        let done = stop.0.lock().unwrap();
        if *stop
            .1
            .wait_timeout_while(done, EVERY, |done| !*done)
            .unwrap()
            .0
        {
            break;
        }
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
