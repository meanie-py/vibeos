//! ndis.sys's NDIS_RW_LOCK on host threads, each standing in for a processor. Nothing in the tree
//! takes this lock, so no guest test reaches it.
#[path = "../../../sdk/lib/rust/ndis-rust/src/ndis/rwlock_core.rs"]
mod rwlock_core;

use rwlock_core::{acquire_shared, release_shared, wait_for_shared, Platform};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::SeqCst};

const PROCESSORS: usize = 4;
const NOBODY: usize = usize::MAX;

struct Lock {
    counts: [AtomicU32; PROCESSORS],
    spin: AtomicBool,
    owner: AtomicUsize,
}

impl Lock {
    fn new() -> Self {
        Lock { counts: Default::default(), spin: AtomicBool::new(false), owner: AtomicUsize::new(NOBODY) }
    }
}

/// One processor's view of the lock.
struct Cpu<'a>(&'a Lock, usize);

impl Platform for Cpu<'_> {
    fn processor(&self) -> usize {
        self.1
    }
    fn processors(&self) -> usize {
        PROCESSORS
    }
    fn shared(&self, processor: usize) -> &AtomicU32 {
        &self.0.counts[processor]
    }
    fn spin_lock(&self) {
        while self.0.spin.swap(true, SeqCst) {
            std::thread::yield_now();
        }
    }
    fn spin_unlock(&self) {
        self.0.spin.store(false, SeqCst);
    }
    fn spin_held(&self) -> bool {
        self.0.spin.load(SeqCst)
    }
    fn is_owner(&self) -> bool {
        self.0.owner.load(SeqCst) == self.1
    }
}

impl Cpu<'_> {
    fn exclusive(&self, body: impl FnOnce()) {
        self.spin_lock();
        wait_for_shared(self);
        self.0.owner.store(self.1, SeqCst);
        body();
        self.0.owner.store(NOBODY, SeqCst);
        self.spin_unlock();
    }
}

/// Shared holders never see an exclusive one at work, nested ones don't deadlock, and every count is
/// back at zero at the end.
#[test]
fn shared_and_exclusive_holders_exclude_each_other() {
    const ROUNDS: usize = 5_000;
    let lock = Lock::new();
    let pair = [AtomicUsize::new(0), AtomicUsize::new(0)];
    std::thread::scope(|scope| {
        for me in 0..PROCESSORS {
            let (lock, pair) = (&lock, &pair);
            scope.spawn(move || {
                let cpu = Cpu(lock, me);
                for round in 0..ROUNDS {
                    if round % 4 == me {
                        cpu.exclusive(|| {
                            let old = pair[0].load(SeqCst);
                            pair[0].store(old + 1, SeqCst);
                            std::thread::yield_now();
                            pair[1].store(old + 1, SeqCst);
                        });
                    } else {
                        acquire_shared(&cpu);
                        acquire_shared(&cpu);
                        assert_eq!(pair[0].load(SeqCst), pair[1].load(SeqCst));
                        release_shared(&cpu);
                        release_shared(&cpu);
                    }
                }
            });
        }
    });
    assert_eq!(pair[0].load(SeqCst), PROCESSORS * ROUNDS / 4);
    assert!(lock.counts.iter().all(|count| count.load(SeqCst) == 0));
}

/// The owner may take the lock shared as well, without waiting for itself.
#[test]
fn the_exclusive_owner_can_nest_a_shared_hold() {
    let lock = Lock::new();
    let cpu = Cpu(&lock, 1);
    cpu.exclusive(|| {
        acquire_shared(&cpu);
        release_shared(&cpu);
    });
    assert_eq!(lock.counts[1].load(SeqCst), 0);
}
