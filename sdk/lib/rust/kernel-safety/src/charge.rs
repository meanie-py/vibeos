//! Reserve bytes before allocating, even when many CPUs share a quota.
use crate::atomic::{AtomicI32, Ordering};
use core::marker::PhantomData;

/// Use one stable counter per account. Only outstanding charges contribute
/// to that counter. The counter tracks quantity, never publishes other data.
pub trait Account {
    const LIMIT: i32;
    fn total() -> &'static AtomicI32;
}

/// An entry's 16-bit length also owns its charge. Moving the entry into
/// a queue moves the charge. Failed allocations roll back on drop.
#[repr(transparent)]
#[must_use]
pub struct Charge<A: Account> {
    bytes: u16,
    account: PhantomData<A>,
}

impl<A: Account> Charge<A> {
    pub fn reserve(bytes: usize) -> Option<Self> {
        let bytes = u16::try_from(bytes).ok()?;
        if bytes == 0 {
            return None;
        }
        let total = A::total();
        let mut old = total.load(Ordering::Relaxed);
        loop {
            let new = old.checked_add(i32::from(bytes))?;
            if old < 0 || new > A::LIMIT {
                return None;
            }
            // Only this update decides admission. No lock or memory
            // publication piggybacks on the reservation.
            match total.compare_exchange(old, new, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => {
                    return Some(Self {
                        bytes,
                        account: PhantomData,
                    })
                }
                Err(actual) => old = actual,
            }
        }
    }

    pub fn bytes(&self) -> u16 {
        self.bytes
    }
}

impl<A: Account> Drop for Charge<A> {
    fn drop(&mut self) {
        let bytes = i32::from(self.bytes);
        let prior = A::total().fetch_sub(bytes, Ordering::Relaxed);
        assert!(prior >= bytes);
    }
}
