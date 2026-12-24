//! Which entries of critical.rs's static debug table are in use.
//!
//! The C reads an entry's flag and then sets it, without a lock, so two threads could get the
//! same entry. Freeing it through one critical section zeroes it, and deleting the other then
//! unlinks a zeroed list entry. Taking an entry is one atomic step here.

use core::sync::atomic::{AtomicU8, Ordering};

pub struct Slots<const N: usize>([AtomicU8; N]);

impl<const N: usize> Slots<N> {
    pub const fn new() -> Self {
        Self([const { AtomicU8::new(0) }; N])
    }

    /// A free entry, now the caller's; None if all are in use.
    pub fn take(&self) -> Option<usize> {
        self.0
            .iter()
            .position(|s| s.load(Ordering::Relaxed) == 0 && s.swap(1, Ordering::Acquire) == 0)
    }

    /// Gives entry `i` back. Whatever the caller wrote to it is visible to the next owner.
    pub fn give(&self, i: usize) {
        self.0[i].store(0, Ordering::Release);
    }
}
