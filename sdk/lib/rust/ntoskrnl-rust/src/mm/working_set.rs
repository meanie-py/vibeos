//! Scope a single process working-set acquisition on the current thread.
//! No references to page tables or VADs cross the boundary.
#![deny(unsafe_op_in_unsafe_fn)]
use super::ws_backend::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum VadKind {
    Absent,
    Legacy,
    Arm3,
}

#[derive(Clone, Copy)]
enum Mode {
    Shared,
    Exclusive,
    AlreadyGuarded,
}

struct Hold {
    process: PEPROCESS,
    thread: PETHREAD,
    mode: Mode,
}

impl Hold {
    /// The process is live and current, the thread may acquire this mode
    /// and the acquisition order and guarded-region requirements hold.
    unsafe fn enter(process: PEPROCESS, mode: Mode) -> Self {
        // SAFETY: supplied by the native MM entry point. Capture both
        // identities once, before touching the native ownership flags.
        unsafe {
            let thread = PsGetCurrentThread();
            match mode {
                Mode::Shared => MiLockProcessWorkingSetShared(process, thread),
                Mode::Exclusive => MiLockProcessWorkingSet(process, thread),
                Mode::AlreadyGuarded => MiLockProcessWorkingSetUnsafe(process, thread),
            }
            Self {
                process,
                thread,
                mode,
            }
        }
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        // SAFETY: the client only borrows this acquisition and cannot
        // choose which release path to take or change thread or process.
        unsafe {
            match self.mode {
                Mode::Shared => MiUnlockProcessWorkingSetShared(self.process, self.thread),
                Mode::Exclusive => MiUnlockProcessWorkingSet(self.process, self.thread),
                Mode::AlreadyGuarded => MiUnlockProcessWorkingSetUnsafe(self.process, self.thread),
            }
        }
    }
}

pub(crate) struct Shared<'a>(&'a Hold);
pub(crate) struct Exclusive<'a>(&'a Hold);

impl Shared<'_> {
    pub(crate) fn classify(&self, address: usize) -> VadKind {
        // SAFETY: the VAD tree remains readable under this hold.
        unsafe { classify(self.0.process, address) }
    }
}

impl Exclusive<'_> {
    /// # Safety
    /// Supply an initialized, unlinked node and the matching search
    /// result for this process under uninterrupted address exclusion.
    pub(crate) unsafe fn insert(self, node: PMMADDRESS_NODE, parent: PMMADDRESS_NODE, side: i32) {
        // SAFETY: the view proves exclusive working-set ownership. The
        // address-space layer supplies the live insertion cursor.
        unsafe { insert(self.0.process, node, parent, side) }
    }

    /// # Safety
    /// The caller owns removal of this linked node under the same
    /// process's address lock. No native callback may still use it.
    pub(crate) unsafe fn remove(self, node: PMMADDRESS_NODE) {
        // SAFETY: same exclusive hold and process as the tree being edited.
        unsafe { remove(self.0.process, node) }
    }
}

/// # Safety
/// Current live process, at most APC_LEVEL, no conflicting locks. Stay
/// attached on this thread and do not unlock, convert or fault inside the
/// scope. Native nonlocal exits must not cross it.
pub(crate) unsafe fn shared<R>(
    process: PEPROCESS,
    body: impl for<'a> FnOnce(Shared<'a>) -> R,
) -> R {
    // SAFETY: the caller permits a fresh shared acquisition.
    let hold = unsafe { Hold::enter(process, Mode::Shared) };
    body(Shared(&hold))
}

/// # Safety
/// Same as shared, with exclusive acquisition legal on this thread.
pub(crate) unsafe fn exclusive<R>(
    process: PEPROCESS,
    body: impl for<'a> FnOnce(Exclusive<'a>) -> R,
) -> R {
    // SAFETY: the caller permits a fresh exclusive acquisition.
    let hold = unsafe { Hold::enter(process, Mode::Exclusive) };
    body(Exclusive(&hold))
}

/// # Safety
/// Same as exclusive, but the outer scope already disables all APCs
/// throughout this call. Never exit the outer guarded region here.
pub(crate) unsafe fn already_guarded<R>(
    process: PEPROCESS,
    body: impl for<'a> FnOnce(Exclusive<'a>) -> R,
) -> R {
    // SAFETY: the caller owns the surrounding guarded region.
    let hold = unsafe { Hold::enter(process, Mode::AlreadyGuarded) };
    body(Exclusive(&hold))
}

/// # Safety
/// Enter with a native process working set held, outside all borrowed
/// views. End every dependent lookup first. Stay attached and return
/// normally without reacquiring in the body. Revalidate after return.
pub(crate) unsafe fn for_fault(process: PEPROCESS, body: impl FnOnce()) {
    struct Resume {
        process: PEPROCESS,
        thread: PETHREAD,
        safe: u8,
        shared: u8,
    }
    impl Drop for Resume {
        fn drop(&mut self) {
            // SAFETY: replay the exact flags obtained from the native
            // unlock on this thread, including the already-guarded case.
            unsafe {
                MiLockProcessWorkingSetForFault(self.process, self.thread, self.safe, self.shared)
            }
        }
    }
    let mut safe = 0;
    let mut shared = 0;
    // SAFETY: the caller owns the native hold and retains no view.
    let thread = unsafe { PsGetCurrentThread() };
    unsafe { MiUnlockProcessWorkingSetForFault(process, thread, &mut safe, &mut shared) };
    let _resume = Resume {
        process,
        thread,
        safe,
        shared,
    };
    body();
}
