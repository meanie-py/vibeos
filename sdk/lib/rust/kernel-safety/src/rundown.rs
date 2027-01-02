//! Each accepted insertion holds a count from before publication until
//! the last callback access or a successful dequeue. Multiple deliveries
//! of the same KDPC can overlap if another CPU requeues after dequeue.
use crate::atomic::{AtomicUsize, Ordering};

const CLOSED: usize = 1 << (usize::BITS - 1);

pub struct DpcRundown(AtomicUsize);

impl DpcRundown {
    pub fn new() -> Self {
        Self(AtomicUsize::new(0))
    }

    /// # Safety
    /// Keep storage alive throughout insertion. The native queue must
    /// either refuse without retaining the operation or deliver exactly
    /// one callback unless removal succeeds. No unwinding across NT calls.
    pub unsafe fn queue(&self, insert: impl FnOnce() -> bool) -> bool {
        let mut old = self.0.load(Ordering::Acquire);
        loop {
            if old & CLOSED != 0 {
                return false;
            }
            assert!(old < CLOSED - 1);
            match self
                .0
                .compare_exchange(old, old + 1, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => break,
                Err(actual) => old = actual,
            }
        }
        // A callback can already have run by the time insert returns.
        if insert() {
            true
        } else {
            self.release();
            false
        }
    }

    fn release(&self) {
        let previous = self.0.fetch_sub(1, Ordering::AcqRel);
        // No access to self past the decrement. A waiter may free it.
        assert!(previous & !CLOSED != 0);
    }

    /// # Safety
    /// Enter once per dequeued operation. The body must finish all uses
    /// of the context, including indirect calls, before returning.
    pub unsafe fn run(&self, body: impl FnOnce()) {
        struct Finish<'a>(&'a DpcRundown);
        impl Drop for Finish<'_> {
            fn drop(&mut self) {
                self.0.release();
            }
        }
        let _finish = Finish(self);
        body();
    }

    /// # Safety
    /// One teardown owner, at a level where yielding is legal. Stop and
    /// synchronize the producers first. The native remove must return true
    /// only if it prevents one accepted delivery. The DPC must be able to
    /// finish independently of this thread. Keep the state live until the
    /// last count retires. Only `reclaim` may release its backing allocation.
    pub unsafe fn retire(
        state: *const Self,
        remove: impl FnOnce() -> bool,
        mut yield_cpu: impl FnMut(),
        reclaim: impl FnOnce(),
    ) {
        {
            // SAFETY: the teardown owner retains this storage until reclaim.
            let state = unsafe { &*state };
            let old = state.0.fetch_or(CLOSED, Ordering::AcqRel);
            assert!(old & CLOSED == 0);
            if remove() {
                state.release();
            }
            // An empty native queue alone says nothing about a running DPC.
            while state.0.load(Ordering::Acquire) != CLOSED {
                yield_cpu();
            }
        }
        reclaim();
    }
}

/// For a rundown counted per processor: whether references are still out once the waiter has added the `held` ones it
/// collected to a count that stood at `before`. Each release since a processor's count was collected has taken one
/// off, so `before` is zero or less.
pub const fn references_out(before: isize, held: isize) -> bool {
    before.wrapping_add(held) != 0
}

#[cfg(test)]
mod references_out_tests {
    extern crate std;
    use super::references_out;

    /// One reference: taken on one processor, let go on another, at a step of the waiter's work.
    #[derive(Clone, Copy)]
    struct Reference { taken_on: usize, released_on: usize, step: usize }

    /// Plays the waiter on `cpus` processors. Step n < cpus collects processor n's count, step `cpus` adds up. A
    /// reference with step n is let go just before that step; with step cpus + 1, after the addition.
    fn play(cpus: usize, references: &[Reference]) {
        // As in the kernel: counts go up and down by 2, and one processor's may pass below zero.
        let mut counts = [0usize; 3];
        for r in references { counts[r.taken_on] = counts[r.taken_on].wrapping_add(2); }
        let (mut collected, mut total, mut block) = ([false; 3], 0usize, 0isize);
        let mut wakes = 0;
        let mut waits = false;
        for step in 0..=cpus + 1 {
            for r in references.iter().filter(|r| r.step == step) {
                if collected[r.released_on] {
                    block -= 1;
                    wakes += usize::from(block == 0);
                } else {
                    counts[r.released_on] = counts[r.released_on].wrapping_sub(2);
                }
            }
            if step < cpus {
                total = total.wrapping_add(counts[step]);
                collected[step] = true;
            } else if step == cpus && total != 0 {
                let held = (total >> 1) as isize;
                waits = references_out(block, held);
                block += held;
            }
        }
        let late = references.iter().any(|r| r.step == cpus + 1);
        assert_eq!(waits, late, "waits exactly if a release is still to come");
        assert_eq!(wakes, usize::from(late), "and then the last one wakes it, once");
    }

    /// Up to three references on two processors and two on three, with every way to take and release them. That
    /// includes all of them let go before the addition, and a processor whose count is below zero.
    #[test]
    fn waits_exactly_while_a_release_is_still_to_come() {
        for (cpus, most) in [(1, 3), (2, 3), (3, 2)] {
            let ways = cpus * cpus * (cpus + 2);
            let way = |n: usize| Reference { taken_on: n % cpus, released_on: n / cpus % cpus, step: n / cpus / cpus };
            for count in 0..=most {
                for mut n in 0..ways.pow(count) {
                    let mut references = [way(0); 3];
                    for r in &mut references[..count as usize] {
                        *r = way(n % ways);
                        n /= ways;
                    }
                    play(cpus, &references[..count as usize]);
                }
            }
        }
    }
}
