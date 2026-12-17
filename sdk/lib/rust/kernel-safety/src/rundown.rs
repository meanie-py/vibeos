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
