//! Atomic fields of EX_WORK_QUEUE. Its KQUEUE and manager-only fields
//! remain outside this view. No reference spans the entire foreign object.
use crate::atomic::{AtomicI32, AtomicU32, Ordering::SeqCst};

pub struct WorkerCounts<'a> {
    info: &'a AtomicU32,
    dynamic: &'a AtomicI32,
    processed: &'a AtomicU32,
}

// EX_QUEUE_WORKER_INFO on all three targets. Keep all flags on every CAS.
const DISABLED: u32 = 1;
const MAY_GROW: u32 = 2;
const USER_WAIT: u32 = 4;
const ONE_WORKER: u32 = 8;

impl<'a> WorkerCounts<'a> {
    pub fn new(info: &'a AtomicU32, dynamic: &'a AtomicI32, processed: &'a AtomicU32) -> Self {
        Self {
            info,
            dynamic,
            processed,
        }
    }

    pub fn user_wait(&self) -> bool {
        self.info.load(SeqCst) & USER_WAIT != 0
    }
    pub fn may_grow(&self) -> bool {
        self.info.load(SeqCst) & MAY_GROW != 0
    }
    pub fn room(&self) -> bool {
        self.dynamic.load(SeqCst) < 16
    }
    pub fn processed(&self) -> u32 {
        self.processed.load(SeqCst)
    }
    pub fn record_item(&self) {
        self.processed.fetch_add(1, SeqCst);
    }

    #[must_use]
    pub fn enter(&self) -> bool {
        self.change(true)
    }

    // Disable and worker count share a word. Retry both decisions on
    // contention, including when disable races a timed-out worker.
    fn change(&self, add: bool) -> bool {
        let mut old = self.info.load(SeqCst);
        loop {
            if old & DISABLED != 0 {
                return false;
            }
            let next = if add {
                old.checked_add(ONE_WORKER)
            } else {
                old.checked_sub(ONE_WORKER)
            };
            let Some(next) = next else { return false };
            match self.info.compare_exchange(old, next, SeqCst, SeqCst) {
                Ok(_) => return true,
                Err(actual) => old = actual,
            }
        }
    }

    /// Charge before publication. A newly created thread can already
    /// have retired when the creator gets its return status.
    pub fn start_dynamic(&self, start: impl FnOnce() -> bool) -> bool {
        let mut n = self.dynamic.load(SeqCst);
        loop {
            if !(0..16).contains(&n) {
                return false;
            }
            match self.dynamic.compare_exchange(n, n + 1, SeqCst, SeqCst) {
                Ok(_) => break,
                Err(actual) => n = actual,
            }
        }
        if start() {
            true
        } else {
            self.dynamic.fetch_sub(1, SeqCst);
            false
        }
    }

    /// Only a dynamic worker whose wait timed out may retire.
    #[must_use]
    pub fn retire_dynamic(&self) -> bool {
        if !self.change(false) {
            return false;
        }
        self.dynamic.fetch_sub(1, SeqCst);
        true
    }
}
