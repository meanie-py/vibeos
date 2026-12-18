//! The wrapper owns each send allocation until handoff, then again at
//! completion. It never owns the packet's MDL chain. A receive chain is
//! instead borrowed (RESOURCES) or returned intact to its miniport.
use core::{mem, ptr::NonNull};

#[must_use]
pub(crate) struct SendList<T> {
    head: NonNull<T>,
    release: unsafe fn(*mut T),
}

impl<T> SendList<T> {
    /// # Safety
    /// A non-null list is one live, exclusively owned wrapper allocation,
    /// either fresh or just returned by the miniport. The backend must
    /// release exactly this allocation at the current IRQL. The packet
    /// and backing MDLs stay live through retirement. No other party may
    /// release the list while this token exists.
    pub(super) unsafe fn adopt(head: *mut T, release: unsafe fn(*mut T)) -> Option<Self> {
        Some(Self {
            head: NonNull::new(head)?,
            release,
        })
    }

    /// Metadata edits still require the wrapper's native layout contract.
    pub(super) fn as_ptr(&self) -> *mut T {
        self.head.as_ptr()
    }

    /// Disarm before the driver can synchronously complete and free it.
    pub(crate) fn handoff(self) -> *mut T {
        let head = self.as_ptr();
        mem::forget(self);
        head
    }

    /// Snapshot successor and completion values while the list is live.
    /// Retire this allocation before re-entering the packet's owner.
    pub(super) fn finish<R>(self, snapshot: impl FnOnce(*mut T) -> R) -> R {
        let result = snapshot(self.as_ptr());
        drop(self);
        result
    }
}

impl<T> Drop for SendList<T> {
    fn drop(&mut self) {
        // SAFETY: adopt transferred one release and handoff consumes it.
        unsafe { (self.release)(self.as_ptr()) }
    }
}

/// A returning indication must finish all lookahead and completion calls
/// before the miniport can reuse the chain. A borrowed chain stays with it.
pub(super) fn indicate<T>(
    chain: *mut T,
    borrowed: bool,
    visit: impl FnOnce(*mut T),
    give_back: impl FnOnce(*mut T),
) {
    visit(chain);
    if !borrowed {
        give_back(chain);
    }
}

#[cfg(any(test, kani))]
fn exercise(sent: bool, borrowed: bool) {
    unsafe fn release(p: *mut u8) {
        // SAFETY: the token owns the live test cell until release.
        unsafe { *p += 1 };
    }
    let mut frees = 0;
    let chain = &raw mut frees;
    assert!(unsafe { SendList::adopt(core::ptr::null_mut(), release) }.is_none());
    // SAFETY: the simulated wrapper owns the cell throughout both calls.
    let Some(list) = (unsafe { SendList::adopt(chain, release) }) else {
        panic!()
    };
    if sent {
        let p = list.handoff();
        assert_eq!(frees, 0);
        // SAFETY: the driver has synchronously returned ownership.
        let Some(completion) = (unsafe { SendList::adopt(p, release) }) else {
            panic!()
        };
        let before = completion.finish(|p| unsafe { *p });
        assert_eq!(before, 0);
    } else {
        drop(list);
    }
    assert_eq!(frees, 1);
    let state = core::cell::Cell::new(0);
    indicate(
        chain,
        borrowed,
        |p| {
            assert_eq!(chain, p);
            state.set(1);
        },
        |p| {
            assert_eq!(chain, p);
            assert_eq!(state.replace(2), 1);
        },
    );
    assert_eq!(state.get(), if borrowed { 1 } else { 2 });
}

#[cfg(test)]
#[test]
fn inline_send_completion_and_receive_return() {
    for sent in [false, true] {
        for borrowed in [false, true] {
            exercise(sent, borrowed);
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn ndis_list_ownership() {
    exercise(kani::any(), kani::any());
}
