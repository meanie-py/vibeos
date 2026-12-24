//! Threads take and give back entries of the critical sections' debug table: no entry may have
//! two owners at once, and none may get lost.

use rtl_sync_difftest::cs_debug_slots::Slots;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

#[test]
fn an_entry_has_one_owner() {
    const N: usize = 4;
    let slots = Slots::<N>::new();
    let owners = [const { AtomicU32::new(0) }; N];
    let (shared, full) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..200_000 {
                    let Some(i) = slots.take() else {
                        full.fetch_add(1, Ordering::Relaxed);
                        continue;
                    };
                    if owners[i].fetch_add(1, Ordering::SeqCst) != 0 {
                        shared.fetch_add(1, Ordering::Relaxed);
                    }
                    owners[i].fetch_sub(1, Ordering::SeqCst);
                    slots.give(i);
                }
            });
        }
    });
    assert_eq!(shared.into_inner(), 0, "entries with two owners at once");
    // Every entry came back, and the table can run out.
    assert_eq!([(); N].map(|()| slots.take()), [Some(0), Some(1), Some(2), Some(3)]);
    assert_eq!(slots.take(), None);
}
