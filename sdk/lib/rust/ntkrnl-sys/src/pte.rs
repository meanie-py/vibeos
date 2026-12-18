//! Native-width PTE values. Reading a flag or comparing words never
//! creates a Rust reference to a live page table.
#![deny(unsafe_op_in_unsafe_fn)]
use core::sync::atomic::{AtomicUsize, Ordering::SeqCst};

/// Fields of the native hardware view (MMPTE.u.Hard). The MM caller
/// selects that view. Software entries have different interpretations.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct PteWord(pub usize);

impl PteWord {
    pub fn dirty(self) -> bool {
        // ARM64 Hard.NotDirty is inverted. x86 and amd64 use Hard.Dirty.
        if cfg!(target_arch = "aarch64") {
            self.0 & (1 << 7) == 0
        } else {
            self.0 & (1 << 6) != 0
        }
    }

    pub fn writable(self) -> bool {
        #[cfg(target_arch = "aarch64")]
        const WRITE: usize = 1 << 55; // Hard.Writable
        #[cfg(not(target_arch = "aarch64"))]
        const WRITE: usize = 1 << 1; // Hard.Write
        self.0 & WRITE != 0
    }

    /// Return the pre-operation value in both CAS outcomes, per the NT
    /// interlocked interface. Never retry against an unexpected entry.
    #[inline]
    pub(crate) fn replace(self, slot: &AtomicUsize, expected: Option<Self>) -> Self {
        Self(match expected {
            Some(old) => match slot.compare_exchange(old.0, self.0, SeqCst, SeqCst) {
                Ok(old) | Err(old) => old,
            },
            None => slot.swap(self.0, SeqCst),
        })
    }
}

/// # Safety
/// A resident, aligned, initialized native-width word. Exclude competing
/// non-atomic accesses. MM owns transition legality, locks, barriers and
/// TLB maintenance. The reference is confined to one operation.
#[inline]
pub(crate) unsafe fn publish(
    slot: *mut usize,
    next: PteWord,
    expected: Option<PteWord>,
) -> PteWord {
    // SAFETY: the caller supplies the atomic storage contract above.
    next.replace(unsafe { AtomicUsize::from_ptr(slot) }, expected)
}
