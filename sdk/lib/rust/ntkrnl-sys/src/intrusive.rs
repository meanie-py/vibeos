//! One LIST_ENTRY per membership. The list owns the right to unlink,
//! never the enclosing allocation. No Rust reference covers a native node.
#![deny(unsafe_op_in_unsafe_fn)]
use super::locks::FastMutex;
use crate::ddk::PLIST_ENTRY;
use core::marker::PhantomData;

type Invariant<T> = PhantomData<fn(T) -> T>;

/// A unique, detached link. Dropping the ticket neither frees the record
/// nor restores its former membership.
#[must_use]
pub struct Detached<Role>(PLIST_ENTRY, Invariant<Role>);

impl<Role> Detached<Role> {
    /// # Safety
    /// Supply the sole ticket for a detached link of this role. Its
    /// enclosing record must stay live, pinned and resident until the
    /// ticket returns to its owner, including all time spent linked.
    /// No foreign access to either link word during that interval.
    pub unsafe fn adopt(link: PLIST_ENTRY) -> Self {
        Self(link, PhantomData)
    }

    pub fn into_raw(self) -> PLIST_ENTRY {
        self.0
    }
}

/// A link seen during a scan. Only the list can turn it into a ticket.
pub struct Linked<'scan, Role>(PLIST_ENTRY, Invariant<(&'scan (), Role)>);

impl<Role> Linked<'_, Role> {
    pub fn as_ptr(&self) -> PLIST_ENTRY {
        self.0
    }
}

/// The head is also the end marker. The invariant brand prevents swapping
/// list handles across nested scopes. Holding the lock alone doesn't prove
/// a particular address is a member.
pub struct List<'scope, Role> {
    head: PLIST_ENTRY,
    _scope: Invariant<(&'scope (), Role)>,
}

impl<Role> List<'_, Role> {
    /// # Safety
    /// The initialized circular list has a pinned resident sentinel and
    /// one valid ticket per member of this role. Hold its exclusive lock
    /// (or sole ownership) throughout, including both callbacks. Nothing
    /// else may mutate links, move nodes or retire linked records.
    pub unsafe fn with_exclusive<R>(
        head: PLIST_ENTRY,
        f: impl for<'a> FnOnce(&mut List<'a, Role>) -> R,
    ) -> R {
        f(&mut List {
            head,
            _scope: PhantomData,
        })
    }

    pub fn push_back(&mut self, node: Detached<Role>) {
        let link = node.into_raw();
        // SAFETY: consuming the detached ticket prevents a second insert.
        // Read the tail before overwriting the head in the empty case.
        unsafe {
            let tail = (*self.head).Blink;
            (*link).Blink = tail;
            (*link).Flink = self.head;
            (*tail).Flink = link;
            (*self.head).Blink = link;
        }
    }

    /// Visit in FIFO order. Select with a temporary view, unlink, then
    /// transfer the ticket. The consumer can immediately reuse the link
    /// or release the record. No cursor into that record survives.
    pub fn extract_if(
        &mut self,
        mut select: impl for<'a> FnMut(Linked<'a, Role>) -> bool,
        mut take: impl FnMut(Detached<Role>),
    ) {
        // SAFETY: traverse only from this head, under its exclusive
        // borrow. The sentinel is never presented as a payload.
        unsafe {
            let mut cursor = (*self.head).Flink;
            while cursor != self.head {
                let current = cursor;
                cursor = (*current).Flink;
                if select(Linked(current, PhantomData)) {
                    take(self.unlink_member(current));
                }
            }
        }
    }

    /// # Safety
    /// Prove live membership of this exact list under this lock. Used
    /// for constant-time cancellation with a protected membership slot.
    pub(crate) unsafe fn unlink_member(&mut self, link: PLIST_ENTRY) -> Detached<Role> {
        // SAFETY: the two neighbors may be identical (one element).
        // Use raw stores, never simultaneous exclusive references.
        unsafe {
            let prev = (*link).Blink;
            let next = (*link).Flink;
            (*prev).Flink = next;
            (*next).Blink = prev;
            (*link).Flink = link;
            (*link).Blink = link;
            Detached(link, PhantomData)
        }
    }
}

use crate::{
    ddk::LIST_ENTRY,
    token::{CanSpin, RunToken},
};
use core::{cell::UnsafeCell, ptr::null_mut};

/// A private, resident list and its bookkeeping under one ordinary spin lock.
/// The self-referential sentinel lives separately from the replaceable data.
/// There is no raw-head accessor and no choice of lock at the use site.
pub struct SpinList<Role, T> {
    word: UnsafeCell<usize>,
    head: UnsafeCell<LIST_ENTRY>,
    data: UnsafeCell<T>,
    _role: Invariant<Role>,
}

// SAFETY: the only access is an exclusive callback under this object's
// spin lock. Data and membership can cross CPUs between acquisitions.
unsafe impl<Role: Send, T: Send> Sync for SpinList<Role, T> {}

impl<Role, T> SpinList<Role, T> {
    pub const fn new(data: T) -> Self {
        Self {
            word: UnsafeCell::new(0),
            head: UnsafeCell::new(LIST_ENTRY {
                Flink: null_mut(),
                Blink: null_mut(),
            }),
            data: UnsafeCell::new(data),
            _role: PhantomData,
        }
    }

    /// # Safety
    /// The static, records and all data touched must be resident and legal
    /// at DISPATCH_LEVEL. Observe spin lock ordering and do not reenter.
    /// The role must allow other CPUs to process the linked records.
    /// Maintain the lifetime contract of Detached::adopt across calls.
    pub unsafe fn with<L: CanSpin, R>(
        &'static self,
        token: &mut RunToken<'_, L>,
        body: impl for<'a> FnOnce(&mut List<'a, Role>, &mut T) -> R,
    ) -> R {
        // SAFETY: only this method locks the private word. Initialize the
        // sentinel at its final address under that same lock. Neither
        // argument can escape, and replacing T cannot move the sentinel.
        unsafe {
            token.with_spin_lock(self.word.get(), || {
                let head = self.head.get();
                if (*head).Flink.is_null() {
                    head.write(LIST_ENTRY {
                        Flink: head,
                        Blink: head,
                    });
                }
                List::with_exclusive(head, |list| body(list, &mut *self.data.get()))
            })
        }
    }
}

impl<Role> List<'_, Role> {
    /// Visit members in order until the visitor returns false. A visitor
    /// cannot mutate membership or retain a view for the next iteration.
    pub fn visit_while(&self, mut visit: impl for<'a> FnMut(Linked<'a, Role>) -> bool) {
        // SAFETY: the originating scope excludes concurrent link mutation.
        unsafe {
            let mut cursor = (*self.head).Flink;
            while cursor != self.head && visit(Linked(cursor, PhantomData)) {
                cursor = (*cursor).Flink;
            }
        }
    }

    /// Return the matching ticket, if present. Compare addresses only.
    /// Follow and unlink the cursor obtained from the list itself.
    pub fn remove(&mut self, target: PLIST_ENTRY) -> Option<Detached<Role>> {
        // SAFETY: reaching this cursor from the sentinel establishes live
        // membership under the exclusive borrow, even for a singleton.
        unsafe {
            let mut cursor = (*self.head).Flink;
            while cursor != self.head {
                if cursor == target {
                    return Some(self.unlink_member(cursor));
                }
                cursor = (*cursor).Flink;
            }
        }
        None
    }
}

/// Fast-mutex counterpart of SpinList for waitable contexts. Keep the
/// self-referential head separate from any replaceable Rust value.
pub struct FastList<Role> {
    lock: FastMutex<()>,
    head: UnsafeCell<LIST_ENTRY>,
    _role: Invariant<Role>,
}

// SAFETY: initialization publishes the sentinel with the mutex. The only
// access thereafter is serialized, and membership may travel across CPUs.
unsafe impl<Role: Send> Sync for FastList<Role> {}

impl<Role> FastList<Role> {
    pub const fn new() -> Self {
        Self {
            lock: FastMutex::new(()),
            head: UnsafeCell::new(LIST_ENTRY {
                Flink: null_mut(),
                Blink: null_mut(),
            }),
            _role: PhantomData,
        }
    }

    /// # Safety
    /// Initialize once during startup in permanent resident storage.
    pub unsafe fn initialize(&'static self) {
        // SAFETY: the mutex initializer excludes both a second initializer
        // and any acquisition before the final head address is published.
        unsafe {
            self.lock.initialize(|_| {
                let head = self.head.get();
                head.write(LIST_ENTRY {
                    Flink: head,
                    Blink: head,
                });
            });
        }
    }

    /// # Safety
    /// Obey fast mutex ordering and APC_LEVEL restrictions, including
    /// nonrecursion. Maintain Detached::adopt's contract across calls.
    pub unsafe fn with<L: crate::token::Waitable, R>(
        &'static self,
        token: &mut RunToken<'_, L>,
        body: impl for<'a> FnOnce(&mut List<'a, Role>) -> R,
    ) -> R {
        // SAFETY: only this method grants access to the initialized head,
        // and the exclusive list borrow ends before the mutex is released.
        unsafe {
            self.lock
                .with(token, |_| List::with_exclusive(self.head.get(), body))
        }
    }
}
