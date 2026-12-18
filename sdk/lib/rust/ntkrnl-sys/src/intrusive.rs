//! One LIST_ENTRY per membership. The list owns the right to unlink,
//! never the enclosing allocation. No Rust reference covers a native node.
#![deny(unsafe_op_in_unsafe_fn)]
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

    pub fn push_front(&mut self, node: Detached<Role>) {
        let link = node.into_raw();
        // SAFETY: the ticket is unique, and the old first link (possibly
        // the sentinel itself) remains live under this exclusive borrow.
        unsafe {
            let first = (*self.head).Flink;
            (*link).Flink = first;
            (*link).Blink = self.head;
            (*first).Blink = link;
            (*self.head).Flink = link;
        }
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

    /// Visit from the front. Select with a temporary view, unlink, then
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

    /// Match RemoveEntryList for native owners that receive the original
    /// link words back. They are stale after removal and confer no rights
    /// to access former neighbors. Stop as soon as the first match is out.
    pub fn take_first_native(
        &mut self,
        mut select: impl for<'a> FnMut(Linked<'a, Role>) -> bool,
    ) -> Option<Detached<Role>> {
        let mut found = None;
        self.visit_while(|view| {
            let link = view.as_ptr();
            if select(view) {
                found = Some(link);
                return false;
            }
            true
        });
        // SAFETY: the scan proved membership, and the caller cannot
        // change the links between selection and detachment.
        found.map(|link| unsafe { self.detach(link) })
    }

    /// # Safety
    /// The link must be a live non-sentinel member of this exact list.
    unsafe fn detach(&mut self, link: PLIST_ENTRY) -> Detached<Role> {
        // SAFETY: the two neighbors may be identical (one element).
        // Use raw stores, never simultaneous exclusive references.
        unsafe {
            let prev = (*link).Blink;
            let next = (*link).Flink;
            (*prev).Flink = next;
            (*next).Blink = prev;
            Detached(link, PhantomData)
        }
    }

    /// # Safety
    /// Prove live membership of this exact list under this lock. Used
    /// for constant-time cancellation with a protected membership slot.
    pub(crate) unsafe fn unlink_member(&mut self, link: PLIST_ENTRY) -> Detached<Role> {
        // SAFETY: the detached ticket now owns both link words.
        unsafe {
            let ticket = self.detach(link);
            (*link).Flink = link;
            (*link).Blink = link;
            ticket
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
