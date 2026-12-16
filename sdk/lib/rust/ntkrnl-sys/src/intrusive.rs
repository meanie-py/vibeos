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
