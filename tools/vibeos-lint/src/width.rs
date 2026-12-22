//! How many workers this run may use, which can rise while it runs.
//!
//! A whole-tree lint the broker started narrow is offered free slots later (tools/host-jobs
//! `--grow`). Its pools are built at the width it asked for, with the workers past the grant
//! parked before they look for work: a parked worker holds no job, so nothing waits on it. The
//! broker records a wider grant in the ticket first, and reading that is what releases them.
//!
//! Every pool must come from [`pool`], and every count of processes from [`now`].
//! `rayon::current_num_threads()` counts parked workers too.
use std::{
    path::PathBuf,
    sync::{Arc, Condvar, Mutex, OnceLock},
    time::Duration,
};

const LOOK_EVERY: Duration = Duration::from_millis(250);

pub struct Width {
    now: Mutex<usize>,
    grew: Condvar,
    most: usize,
}

static RUN: OnceLock<Arc<Width>> = OnceLock::new();

impl Width {
    /// `now` workers, and never more than `most`.
    pub fn new(now: usize, most: usize) -> Arc<Self> {
        let now = now.max(1);
        Arc::new(Self {
            now: Mutex::new(now),
            grew: Condvar::new(),
            most: most.max(now),
        })
    }

    pub fn now(&self) -> usize {
        *self.now.lock().unwrap()
    }

    /// Release the workers up to `to`. The width never falls: a released worker cannot be parked.
    pub fn grow(&self, to: usize) {
        let mut now = self.now.lock().unwrap();
        if to.min(self.most) > *now {
            *now = to.min(self.most);
            self.grew.notify_all();
        }
    }

    /// A pool of at most `cap` workers, of which only the granted ones run.
    pub fn pool(self: &Arc<Self>, cap: usize) -> rayon::ThreadPoolBuilder {
        let width = self.clone();
        rayon::ThreadPoolBuilder::new()
            .num_threads(self.most.min(cap.max(1)))
            .start_handler(move |index| {
                let now = width.now.lock().unwrap();
                drop(width.grew.wait_while(now, |now| index >= *now).unwrap());
            })
    }

    /// Follow the broker's ticket until it grants the most this run can use. A read can catch
    /// the ticket half written; the next one will not.
    fn follow(self: Arc<Self>, ticket: PathBuf) {
        let started = std::time::Instant::now();
        while self.now() < self.most {
            std::thread::sleep(LOOK_EVERY);
            let body = match std::fs::read(&ticket) {
                Ok(body) => body,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
                Err(_) => continue,
            };
            let Some(granted) = granted(&body) else {
                continue;
            };
            let before = self.now();
            self.grow(granted);
            if self.now() > before && std::env::var_os("VIBEOS_LINT_TIMINGS").is_some() {
                eprintln!(
                    "TIMING\twidth\t{:.3}\t{before} -> {} workers",
                    started.elapsed().as_secs_f64(),
                    self.now()
                );
            }
        }
    }
}

fn granted(ticket: &[u8]) -> Option<usize> {
    let ticket: serde_json::Value = serde_json::from_slice(ticket).ok()?;
    ticket["cpu_weight"].as_u64().map(|n| n as usize)
}

/// Set this run's width, once, before its first pool. With a `ticket`, widen as it is granted.
pub fn start(now: usize, most: usize, ticket: Option<PathBuf>) {
    let width = RUN.get_or_init(|| Width::new(now, most)).clone();
    if let Some(ticket) = ticket {
        std::thread::spawn(move || width.follow(ticket));
    }
}

/// The workers this run may use now: what to size child processes by.
pub fn now() -> usize {
    RUN.get()
        .map_or_else(rayon::current_num_threads, |width| width.now())
}

/// A pool of at most `cap` workers within this run's width, now and as it grows.
pub fn pool(cap: usize) -> rayon::ThreadPoolBuilder {
    match RUN.get() {
        Some(width) => width.pool(cap),
        None => rayon::ThreadPoolBuilder::new().num_threads(now().min(cap.max(1))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rayon::prelude::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    /// The most jobs of `pool` that ran at once, over enough of them to use every worker.
    fn busiest(pool: &rayon::ThreadPool) -> usize {
        let (running, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let doubled: Vec<usize> = pool.install(|| {
            (0..200usize)
                .into_par_iter()
                .with_max_len(1)
                .map(|i| {
                    most.fetch_max(running.fetch_add(1, SeqCst) + 1, SeqCst);
                    std::thread::sleep(Duration::from_millis(2));
                    running.fetch_sub(1, SeqCst);
                    i * 2
                })
                .collect()
        });
        assert_eq!(doubled, (0..200).map(|i| i * 2).collect::<Vec<_>>());
        most.into_inner()
    }

    #[test]
    fn a_pool_runs_at_the_grant_and_widens_with_it() {
        let width = Width::new(1, 6);
        let (outer, capped) = (
            width.pool(8).build().unwrap(),
            width.pool(3).build().unwrap(),
        );
        assert_eq!((busiest(&outer), busiest(&capped)), (1, 1));
        width.grow(2);
        assert_eq!((busiest(&outer), busiest(&capped)), (2, 2));
        width.grow(60);
        assert_eq!(width.now(), 6);
        let (outer, capped) = (busiest(&outer), busiest(&capped));
        assert!(outer > 2 && outer <= 6 && capped <= 3, "{outer} {capped}");
        width.grow(1);
        assert_eq!(width.now(), 6, "it never narrows");
    }

    #[test]
    fn growth_in_the_middle_of_a_job_changes_no_result() {
        let width = Width::new(1, 8);
        let (outer, inner) = (
            width.pool(8).build().unwrap(),
            width.pool(8).build().unwrap(),
        );
        let grower = {
            let width = width.clone();
            std::thread::spawn(move || {
                for to in 2..=8 {
                    std::thread::sleep(Duration::from_millis(15));
                    width.grow(to);
                }
            })
        };
        // A rule on a worker of the outer pool that fans out on a pool of its own.
        let got: Vec<Vec<usize>> = outer.install(|| {
            (0..40usize)
                .into_par_iter()
                .map(|i| {
                    inner.install(|| {
                        (0..20usize)
                            .into_par_iter()
                            .map(|j| {
                                std::thread::sleep(Duration::from_micros(300));
                                i * 100 + j
                            })
                            .collect()
                    })
                })
                .collect()
        });
        grower.join().unwrap();
        let want: Vec<Vec<usize>> = (0..40)
            .map(|i| (0..20).map(|j| i * 100 + j).collect())
            .collect();
        assert_eq!(got, want);
    }

    #[test]
    fn dropping_a_pool_with_parked_workers_does_not_hang() {
        let width = Width::new(1, 8);
        for _ in 0..20 {
            drop(width.pool(8).build().unwrap());
        }
        width.grow(8);
    }

    #[test]
    fn a_half_written_ticket_grants_nothing() {
        let whole = br#"{"kind":"lint","cpu_weight":4,"state":"active"}"#;
        assert_eq!(granted(whole), Some(4));
        for cut in 0..whole.len() {
            assert_eq!(granted(&whole[..cut]), None);
        }
    }

    /// Any other pool, or thread count, would quietly run past the grant.
    #[test]
    fn every_pool_and_thread_count_comes_from_here() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut dirs = vec![src.clone()];
        let mut found = Vec::new();
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs")
                    && path != src.join("width.rs")
                {
                    let text = std::fs::read_to_string(&path).unwrap();
                    for (n, line) in text.lines().enumerate() {
                        let code = line.split("//").next().unwrap();
                        if ["ThreadPoolBuilder", "current_num_threads"]
                            .iter()
                            .any(|w| code.contains(w))
                        {
                            found.push(format!("{}:{}", path.display(), n + 1));
                        }
                    }
                }
            }
        }
        assert_eq!(found, Vec::<String>::new(), "use crate::width");
    }
}
