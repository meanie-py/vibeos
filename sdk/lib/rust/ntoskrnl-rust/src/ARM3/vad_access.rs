//! One address creation mutex hold, one process and at most one insertion.
//! A VAD parent is a tree cursor. Keeping the process alive alone does not
//! keep that cursor usable.
#![deny(unsafe_op_in_unsafe_fn)]
use core::marker::PhantomData;

/// # Safety
/// Bind exactly one live process, one unlinked VAD and one immutable
/// placement request. Calls return normally on the same thread. No native
/// callback may unlock, re-enter or mutate the tree during search. Positions
/// own no resources and remain valid until mutation or release.
pub(crate) unsafe trait Backend {
    type Cursor;
    type Error;
    type Output;
    /// Acquire the address creation mutex and test VmDeleted under it.
    /// Both outcomes leave the mutex held.
    unsafe fn enter_and_check(&self) -> bool;
    /// Release the mutex acquired above.
    unsafe fn leave(&self);
    /// Requires live address space and continuous address exclusion.
    unsafe fn search(&self) -> Result<Self::Cursor, Self::Error>;
    /// Requires the unchanged tree and this hold's successful search.
    /// Publish only under the same process's exclusive working set lock.
    unsafe fn publish(&self, cursor: Self::Cursor) -> Self::Output;
}

// Invariant in the fresh lifetime of each acquisition, including nested
// acquisitions of the same backend type. Neither value can change thread.
type Hold<'id> = PhantomData<*mut &'id ()>;

pub(crate) struct Address<'id, B> {
    backend: &'id B,
    hold: Hold<'id>,
}

#[must_use]
pub(crate) struct Position<'id, B: Backend> {
    cursor: B::Cursor,
    hold: Hold<'id>,
}

impl<'id, B: Backend> Address<'id, B> {
    pub(crate) fn search(&self) -> Result<Position<'id, B>, B::Error> {
        // SAFETY: only with_live issues Address, after the deletion check.
        let cursor = unsafe { self.backend.search()? };
        Ok(Position {
            cursor,
            hold: PhantomData,
        })
    }

    /// Consume the only right to mutate this tree. Even another successful
    /// read-only search from this hold cannot subsequently be committed.
    pub(crate) fn insert(self, position: Position<'id, B>) -> B::Output {
        // SAFETY: no mutation or unlock is possible through the scope
        // between search and insertion. The invariant lifetimes must match.
        unsafe { self.backend.publish(position.cursor) }
    }
}

/// # Safety
/// The backend's object and lock contracts must hold for the entire call.
/// The body must not bypass this interface to change or release the tree.
/// Native nonlocal exits cannot cross the scope.
pub(crate) unsafe fn with_live<B: Backend, R>(
    backend: B,
    body: impl for<'id> FnOnce(Address<'id, B>) -> R,
) -> Option<R> {
    struct Exit<'a, B: Backend>(&'a B);
    impl<B: Backend> Drop for Exit<'_, B> {
        fn drop(&mut self) {
            // SAFETY: the scope, not the client, owns the matching release.
            unsafe { self.0.leave() }
        }
    }
    // SAFETY: the caller supplied one legal acquisition. Even a deleted
    // address space requires a matching release.
    let live = unsafe { backend.enter_and_check() };
    let _exit = Exit(&backend);
    live.then(|| {
        body(Address {
            backend: &backend,
            hold: PhantomData,
        })
    })
}
