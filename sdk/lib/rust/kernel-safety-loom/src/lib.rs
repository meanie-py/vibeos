//! Compile the production state machine against Loom atomics. The native
//! queue makes one atomic choice between cancellation and delivery.
#![cfg(test)]
use loom::sync::{atomic, Arc};
use loom::thread;
#[path = "../../kernel-safety/src/rundown.rs"]
mod rundown;
use atomic::{AtomicBool, AtomicUsize, Ordering};
use rundown::DpcRundown;

#[test]
fn removal_or_delivery() {
    loom::model(|| {
        let state = Arc::new(DpcRundown::new());
        let queued = Arc::new(AtomicBool::new(false));
        let delivered = Arc::new(AtomicBool::new(false));
        let retired = Arc::new(AtomicBool::new(false));
        // SAFETY: successful dequeue transfers a single reservation.
        unsafe {
            assert!(state.queue(|| !queued.swap(true, Ordering::AcqRel)));
            assert!(!state.queue(|| !queued.swap(true, Ordering::AcqRel)));
            let worker = {
                let (state, queued, delivered, retired) = (
                    state.clone(),
                    queued.clone(),
                    delivered.clone(),
                    retired.clone(),
                );
                thread::spawn(move || {
                    if queued.swap(false, Ordering::AcqRel) {
                        state.run(|| {
                            assert!(!retired.load(Ordering::Acquire));
                            delivered.store(true, Ordering::Relaxed);
                        });
                    }
                })
            };
            let mut cancelled = false;
            DpcRundown::retire(
                Arc::as_ptr(&state),
                || {
                    cancelled = queued.swap(false, Ordering::AcqRel);
                    cancelled
                },
                thread::yield_now,
                || retired.store(true, Ordering::Release),
            );
            // Read before join so joining the thread cannot hide missing
            // release/acquire synchronization on the completion count.
            assert_ne!(cancelled, delivered.load(Ordering::Relaxed));
            assert!(!state.queue(|| panic!("published after close")));
            worker.join().unwrap();
        }
    });
}

#[test]
fn requeued_during_delivery() {
    loom::model(|| {
        let state = Arc::new(DpcRundown::new());
        let finished = Arc::new(AtomicUsize::new(0));
        // SAFETY: one queued operation is removed while a prior invocation
        // has already been dequeued. Only the first may run.
        unsafe {
            assert!(state.queue(|| true));
            let worker = {
                let (state, finished) = (state.clone(), finished.clone());
                thread::spawn(move || {
                    state.run(|| {
                        finished.fetch_add(1, Ordering::Relaxed);
                    });
                })
            };
            assert!(state.queue(|| true));
            DpcRundown::retire(
                Arc::as_ptr(&state),
                || true,
                thread::yield_now,
                || assert_eq!(finished.load(Ordering::Relaxed), 1),
            );
            worker.join().unwrap();
        }
    });
}

#[test]
fn one_shot_timer_and_canceller_drop_once() {
    use kernel_safety::{Callback, TaggedPool};
    use loom::sync::{atomic::AtomicPtr, Mutex};
    use std::ffi::c_void;
    type Storage = std::mem::MaybeUninit<[u64; 16]>;
    extern "system" fn allocate(_: u32, bytes: usize, _: u32) -> *mut c_void {
        assert!(bytes <= std::mem::size_of::<Storage>());
        Box::into_raw(Box::new(Storage::uninit())).cast()
    }
    unsafe extern "system" fn free(p: *mut c_void, _: u32) {
        // SAFETY: the model only allocates Storage boxes.
        drop(unsafe { Box::from_raw(p.cast::<Storage>()) });
    }
    struct File(Arc<AtomicUsize>);
    impl Drop for File {
        fn drop(&mut self) {
            assert_eq!(self.0.fetch_add(1, Ordering::Relaxed), 0);
        }
    }
    type Timer = Callback<u64, File>;
    loom::model(|| {
        let drops = Arc::new(AtomicUsize::new(0));
        let armed = Arc::new(AtomicBool::new(true));
        let entry = Arc::new(AtomicPtr::new(std::ptr::null_mut()));
        let lock = Arc::new(Mutex::new(()));
        let pool = TaggedPool {
            kind: 0,
            tag: 1,
            allocate,
            free,
        };
        // SAFETY: the wait lock serializes removal from the list with
        // delivery. The timer can expire before the DPC takes the lock.
        unsafe {
            let owner = Timer::new(&pool, File(drops.clone())).unwrap();
            owner.publish(|p| {
                p.write(1); // attached IRP
                entry.store(p, Ordering::Release);
            });
            let worker = {
                let (lock, armed, entry) = (lock.clone(), armed.clone(), entry.clone());
                thread::spawn(move || {
                    if armed.swap(false, Ordering::AcqRel) {
                        let owner = {
                            let _guard = lock.lock().unwrap();
                            let p = entry.swap(std::ptr::null_mut(), Ordering::AcqRel);
                            assert!(!p.is_null());
                            Timer::reclaim(p)
                        };
                        drop(owner);
                    }
                })
            };
            let cancelled = {
                let _guard = lock.lock().unwrap();
                let p = entry.load(Ordering::Acquire);
                if p.is_null() {
                    None
                } else {
                    let winner = Timer::cancel(p, |_| armed.swap(false, Ordering::AcqRel));
                    if winner.is_some() {
                        entry.store(std::ptr::null_mut(), Ordering::Release);
                    } else {
                        p.write(0); // leave a detached entry for the pending DPC
                    }
                    winner
                }
            };
            drop(cancelled);
            worker.join().unwrap();
        }
        assert_eq!(drops.load(Ordering::Acquire), 1);
        assert!(entry.load(Ordering::Acquire).is_null());
    });
}

#[path = "../../kernel-safety/src/charge.rs"]
mod charge;
use charge::{Account, Charge};

struct Log;
impl Account for Log {
    const LIMIT: i32 = 100;
    fn total() -> &'static atomic::AtomicI32 {
        loom::lazy_static! {
            static ref TOTAL: atomic::AtomicI32 = atomic::AtomicI32::new(0);
        }
        &TOTAL
    }
}

#[test]
fn two_allocators_cannot_overbook() {
    loom::model(|| {
        let worker = thread::spawn(|| Charge::<Log>::reserve(60));
        let a = Charge::<Log>::reserve(60);
        let b = worker.join().unwrap();
        assert_ne!(a.is_some(), b.is_some());
        assert_eq!(Log::total().load(Ordering::Relaxed), 60);
        let remaining = Charge::<Log>::reserve(40).unwrap();
        assert!(Charge::<Log>::reserve(1).is_none());
        drop((a, b, remaining));
        assert_eq!(Log::total().load(Ordering::Relaxed), 0);
    });
}

#[path = "../../kernel-safety/src/workers.rs"]
mod workers;

#[test]
fn last_dynamic_worker_slot() {
    use atomic::{AtomicI32, AtomicU32};
    use workers::WorkerCounts;
    loom::model(|| {
        let fields = Arc::new((AtomicU32::new(6), AtomicI32::new(15), AtomicU32::new(0)));
        let other = fields.clone();
        let worker = thread::spawn(move || {
            WorkerCounts::new(&other.0, &other.1, &other.2).start_dynamic(|| true)
        });
        let queue = WorkerCounts::new(&fields.0, &fields.1, &fields.2);
        let accepted = queue.start_dynamic(|| true);
        assert_ne!(worker.join().unwrap(), accepted);
        assert!(!queue.room() && queue.user_wait() && queue.may_grow());
        assert!(queue.enter());
        queue.record_item();
        assert!(queue.retire_dynamic());
        assert_eq!(fields.0.load(Ordering::SeqCst), 6);
        assert_eq!(fields.1.load(Ordering::SeqCst), 15);
        assert_eq!(queue.processed(), 1);
    });
}

// Exercise the native queue with a modeled spin lock and cancel slot.
#[path = "../../kernel-safety/tests/native/driver.rs"]
mod fixture;
use fixture::constants;
#[path = "../../ntkrnl-sys/src/intrusive.rs"]
mod intrusive;
#[allow(dead_code, unused_imports)]
#[path = "../../ntkrnl-sys/src/irp.rs"]
mod irp;
mod irp_model;
use irp_model::{ddk, driver_ddk, inline, token};

mod window_model;
mod vad_model;
