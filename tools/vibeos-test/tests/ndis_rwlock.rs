//! ndis.sys's NDIS_RW_LOCK on host threads, each standing in for a processor. Nothing in the tree
//! takes this lock, so no guest test reaches it.
#[path = "../../../sdk/lib/rust/ndis-rust/src/ndis/rwlock_core.rs"]
mod rwlock_core;

use rwlock_core::RwLock;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

const PROCESSORS: usize = 4;

/// All zeroes, as NdisInitializeReadWriteLock leaves it.
fn new_lock() -> RwLock {
    // SAFETY: the lock is atomics and integers only.
    unsafe { std::mem::zeroed() }
}

/// One processor's view of the lock, with a thread of the same number plus one.
struct Cpu<'a>(&'a RwLock, usize);

impl Cpu<'_> {
    fn thread(&self) -> *mut c_void {
        std::ptr::without_provenance_mut(self.1 + 1)
    }
    fn spin_lock(&self) {
        while self.0.spin.swap(1, SeqCst) != 0 {
            std::thread::yield_now();
        }
    }
    fn spin_unlock(&self) {
        self.0.spin.store(0, SeqCst);
    }
    fn shared(&self) {
        if !self.0.try_shared(self.1, self.thread()) {
            self.spin_lock();
            self.0.add_shared(self.1);
            self.spin_unlock();
        }
    }
    fn release_shared(&self) {
        self.0.release_shared(self.1);
    }
    fn exclusive(&self, body: impl FnOnce()) {
        self.spin_lock();
        self.0.wait_for_shared(self.1, PROCESSORS);
        self.0.owner.store(self.thread(), SeqCst);
        body();
        self.0.owner.store(std::ptr::null_mut(), SeqCst);
        self.spin_unlock();
    }
}

/// Shared holders never see an exclusive one at work, nested ones don't deadlock, and every count is
/// back at zero at the end.
#[test]
fn shared_and_exclusive_holders_exclude_each_other() {
    const ROUNDS: usize = 5_000;
    let lock = new_lock();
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
                        cpu.shared();
                        cpu.shared();
                        assert_eq!(pair[0].load(SeqCst), pair[1].load(SeqCst));
                        cpu.release_shared();
                        cpu.release_shared();
                    }
                }
            });
        }
    });
    assert_eq!(pair[0].load(SeqCst), PROCESSORS * ROUNDS / 4);
    // With a count left over, this would wait for ever.
    lock.wait_for_shared(PROCESSORS, PROCESSORS);
}

/// The owner may take the lock shared as well, without waiting for itself.
#[test]
fn the_exclusive_owner_can_nest_a_shared_hold() {
    let lock = new_lock();
    let cpu = Cpu(&lock, 1);
    cpu.exclusive(|| {
        cpu.shared();
        cpu.release_shared();
    });
    lock.wait_for_shared(PROCESSORS, PROCESSORS);
}
