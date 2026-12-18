//! Runtime PFN inspection only. Boot constructs the database before the RAM
//! bitmap exists and must use its separate initialization path.
#![deny(unsafe_op_in_unsafe_fn)]
use core::{marker::PhantomData, mem::size_of, ptr::NonNull};

/// # Safety
/// Own an uninterrupted PFN lock acquisition through Drop, with stable
/// metadata and the original IRQL restored on release. Each present bit
/// identifies one mapped, aligned entry within the database. Native reads
/// and updates must be legal under the lock and must not release it.
pub(crate) unsafe trait Locked {
    type Entry;
    fn base(&self) -> *mut Self::Entry;
    fn highest(&self) -> usize;
    fn bitmap_bits(&self) -> Option<u32>;
    fn present(&self, bit: u32) -> bool;
    /// Caller supplies a checked live entry with the indicated active field.
    unsafe fn swap(&self, entry: NonNull<Self::Entry>) -> usize;
    unsafe fn references(&self, entry: NonNull<Self::Entry>) -> u16;
    unsafe fn next(&self, entry: NonNull<Self::Entry>) -> *mut Self::Entry;
    /// Increment a live user page's reference count under this lock.
    unsafe fn reference(&self, number: usize);
}

pub(crate) struct Pages<'a, B: Locked> {
    db: &'a B,
    local: PhantomData<*mut ()>,
}

pub(crate) struct Frame<'a, B: Locked> {
    pages: Pages<'a, B>,
    entry: NonNull<B::Entry>,
    number: usize,
}

/// The acquisition stays in this frame even if the body forgets a view.
pub(crate) fn with_pages<B: Locked, R>(db: B, body: impl for<'a> FnOnce(Pages<'a, B>) -> R) -> R {
    body(Pages {
        db: &db,
        local: PhantomData,
    })
}

fn bitmap_index(number: usize, highest: usize, bits: Option<u32>) -> Option<u32> {
    if number > highest {
        return None;
    }
    let bit = u32::try_from(number).ok()?;
    (bit < bits?).then_some(bit)
}

fn link_index(base: usize, address: usize, stride: usize) -> Option<usize> {
    let offset = address.checked_sub(base)?;
    if stride == 0 || offset % stride != 0 {
        return None;
    }
    Some(offset / stride)
}

impl<'a, B: Locked> Pages<'a, B> {
    pub(crate) fn frame(&self, number: usize) -> Option<Frame<'a, B>> {
        let db = self.db;
        let bit = bitmap_index(number, db.highest(), db.bitmap_bits())?;
        let base = NonNull::new(db.base())?;
        let stride = size_of::<B::Entry>();
        if stride == 0 || !base.as_ptr().is_aligned() || !db.present(bit) {
            return None;
        }
        let end = number.checked_add(1)?.checked_mul(stride)?;
        base.as_ptr().addr().checked_add(end)?;
        // Preserve database provenance. Never turn an untrusted link
        // address into a dereferenceable pointer.
        let entry = NonNull::new(base.as_ptr().wrapping_add(number))?;
        Some(Frame {
            pages: Pages {
                db,
                local: PhantomData,
            },
            entry,
            number,
        })
    }

    /// Null ends a chain. A malformed or unmapped link is a different
    /// outcome and must never silently shorten the walk.
    pub(crate) fn link(&self, raw: *mut B::Entry) -> Result<Option<Frame<'a, B>>, ()> {
        if raw.is_null() {
            return Ok(None);
        }
        let n = link_index(self.db.base().addr(), raw.addr(), size_of::<B::Entry>()).ok_or(())?;
        self.frame(n).map(Some).ok_or(())
    }
}

impl<'a, B: Locked> Frame<'a, B> {
    /// # Safety
    /// The caller knows this frame carries the swap member of the union.
    pub(crate) unsafe fn swap_entry(&self) -> usize {
        // SAFETY: the entry is present and its active member is supplied.
        unsafe { self.pages.db.swap(self.entry) }
    }

    /// # Safety
    /// The caller holds a live reference to this user LRU page.
    pub(crate) unsafe fn next_user(&self) -> Result<Option<Self>, ()> {
        // SAFETY: only LRU pages carry an initialized successor.
        self.pages.link(unsafe { self.pages.db.next(self.entry) })
    }

    /// # Safety
    /// The frame is in use and its reference count is initialized.
    pub(crate) unsafe fn references(&self) -> u16 {
        unsafe { self.pages.db.references(self.entry) }
    }

    /// # Safety
    /// The selected page is still on the user LRU. Transfer one owned
    /// reference to the native caller, which must eventually release it.
    pub(crate) unsafe fn reference_for_return(self) -> Option<usize> {
        // SAFETY: the user page remains live under the same lock. Never
        // revive a zero count, wrap a full count or hand off the sentinel.
        if self.number == 0 || matches!(unsafe { self.references() }, 0 | u16::MAX) {
            return None;
        }
        unsafe { self.pages.db.reference(self.number) };
        Some(self.number)
    }
}

#[cfg(kani)]
#[kani::proof]
fn pfn_index_never_truncates() {
    let n: usize = kani::any();
    let highest: usize = kani::any();
    let bits: Option<u32> = kani::any();
    let result = bitmap_index(n, highest, bits);
    assert_eq!(
        result.is_some(),
        n <= highest && n < bits.unwrap_or(0) as usize
    );
    if let Some(bit) = result {
        assert_eq!(bit as usize, n);
    }
}

#[cfg(kani)]
#[kani::proof]
fn pfn_link_round_trip() {
    let base: usize = kani::any();
    let addr: usize = kani::any();
    let stride = if kani::any() { 36 } else { 72 };
    if let Some(n) = link_index(base, addr, stride) {
        assert_eq!(base + n * stride, addr);
    }
}
