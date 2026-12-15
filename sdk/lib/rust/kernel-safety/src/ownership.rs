//! Kernel callbacks are bound once by the subsystem. The unsafe acquisition
//! sites establish provenance and execution context. Owners stay on the
//! current thread. Only a private PoolBox provides mutable access.
use crate::{UnicodeError, UnicodeParts};
use core::{
    ffi::c_void,
    mem,
    ops::{Deref, DerefMut},
    ptr::NonNull,
};

/// A matched pair of kernel object operations. Supplying callbacks grants
/// no access to an object until an unsafe constructor is called.
pub struct ObjectReferences {
    pub reference: unsafe fn(*mut c_void),
    pub dereference: unsafe fn(*mut c_void),
}

/// One ordinary Object Manager pointer reference. This keeps the object
/// alive. It does not lock or freeze its body, so there is no Deref to T.
#[must_use]
pub struct ObRef<T> {
    object: NonNull<T>,
    release: unsafe fn(*mut c_void),
}

impl ObjectReferences {
    /// Take over one previously acquired reference, e.g. from a handle lookup.
    /// Null means no reference.
    ///
    /// # Safety
    /// For non-null input the caller transfers exactly one live reference,
    /// with no other owner of that count. The callback must release one such
    /// count, stay callable and be legal at drop (IRQL, locks and reentry).
    /// The object must remain valid until release, including if leaked.
    #[inline]
    pub unsafe fn adopt<T>(&self, object: *mut T) -> Option<ObRef<T>> {
        Some(ObRef {
            object: NonNull::new(object)?,
            release: self.dereference,
        })
    }

    /// Acquire a separate reference while another owner holds the object.
    ///
    /// # Safety
    /// Non-null input must be a live object held through the increment. The
    /// callbacks must be a matching, infallible pair legal in this context.
    /// The new count must satisfy all the obligations of `adopt`.
    #[inline]
    pub unsafe fn acquire<T>(&self, object: *mut T) -> Option<ObRef<T>> {
        let object = NonNull::new(object)?;
        // SAFETY: the caller holds the object until the increment completes.
        unsafe { (self.reference)(object.as_ptr().cast()) };
        // SAFETY: the new count belongs exclusively to the returned guard.
        unsafe { self.adopt(object.as_ptr()) }
    }
}

impl<T> ObRef<T> {
    /// Access through this address still requires the object's locking and
    /// lifetime rules. The pointer itself conveys no reference count.
    #[inline]
    pub fn as_ptr(&self) -> *mut T {
        self.object.as_ptr()
    }
}

impl<T> Drop for ObRef<T> {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: the only constructors transfer one matching count. This
        // value cannot be copied and never releases that count elsewhere.
        unsafe { (self.release)(self.as_ptr().cast()) }
    }
}

/// Bind the existing ExAllocatePoolWithTag and ExFreePoolWithTag entry
/// points directly. Each allocation remembers its own tag and free routine.
pub struct TaggedPool {
    pub kind: u32,
    pub tag: u32,
    pub allocate: unsafe extern "system" fn(u32, usize, u32) -> *mut c_void,
    pub free: unsafe extern "system" fn(*mut c_void, u32),
}

/// Owns only the allocation. The outer owner handles initialized elements.
/// Keeping this separate also releases the bytes if a host destructor unwinds.
struct PoolAllocation<T> {
    base: NonNull<T>,
    tag: u32,
    free: unsafe extern "system" fn(*mut c_void, u32),
}

impl<T> Drop for PoolAllocation<T> {
    fn drop(&mut self) {
        // SAFETY: allocate_for installs the exact base, tag and matching
        // free. No element can still be borrowed when its owner drops.
        unsafe { (self.free)(self.base.as_ptr().cast(), self.tag) }
    }
}

/// One initialized, exclusively owned value in ordinary tagged kernel pool.
/// The allocation stays put when the owner moves. This is not a pinning
/// guarantee for T, which a mutable borrower can replace. Not Send or Sync.
#[must_use]
pub struct PoolBox<T> {
    allocation: PoolAllocation<T>,
}

impl TaggedPool {
    /// # Safety
    /// For any nonzero request the allocator must return null or fresh,
    /// exclusive storage of at least that many bytes, valid for reads and
    /// writes once initialized. The free callback must accept that exact
    /// base and tag even if the address is insufficiently aligned for T.
    /// Residency and IRQL must permit every access and the final free.
    #[inline]
    unsafe fn allocate_for<T>(&self, bytes: usize) -> Option<PoolAllocation<T>> {
        if bytes == 0 {
            return None;
        }
        // SAFETY: nonzero request to the caller's matched pool operations.
        let raw = unsafe { (self.allocate)(self.kind, bytes, self.tag) };
        let allocation = PoolAllocation {
            base: NonNull::new(raw.cast::<T>())?,
            tag: self.tag,
            free: self.free,
        };
        // Reject over-aligned requests the pool could not satisfy. Drop
        // frees the unmodified allocation without ever writing a T.
        if !allocation.base.as_ptr().is_aligned() {
            return None;
        }
        Some(allocation)
    }

    /// Move one value into the pool. On exhaustion, insufficient alignment
    /// or a zero-sized T, drop the input and return None.
    ///
    /// # Safety
    /// The callbacks must be a matched, non-unwinding pair. Allocation must
    /// return null or exclusive storage for size_of::<T>() bytes, with no
    /// aliases, and free must accept the returned base and tag. Keep the
    /// pool resident and both T's destructor and free legal at the IRQL of
    /// every possible drop, including failure. Foreign users must stop all
    /// access before the box is borrowed again or destroyed.
    #[inline]
    pub unsafe fn try_boxed<T>(&self, value: T) -> Option<PoolBox<T>> {
        // SAFETY: the caller supplies the matched allocator. Its result is
        // exclusive, correctly sized and checked for null and alignment.
        let allocation = unsafe { self.allocate_for::<T>(mem::size_of::<T>()) }?;
        // SAFETY: first write to fresh storage. No fallible step follows it.
        unsafe { allocation.base.as_ptr().write(value) };
        Some(PoolBox { allocation })
    }
}

impl<T> Deref for PoolBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: try_boxed initialized T before publishing the box. The
        // borrow prevents replacement and destruction for its duration.
        unsafe { self.allocation.base.as_ref() }
    }
}

impl<T> DerefMut for PoolBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the exclusive borrow also covers the private allocation.
        unsafe { self.allocation.base.as_mut() }
    }
}

impl<T> Drop for PoolBox<T> {
    fn drop(&mut self) {
        // SAFETY: this owner initialized exactly one T. Its allocation
        // field drops after this method, even if T needs the pool in Drop.
        unsafe { self.allocation.base.as_ptr().drop_in_place() }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum CaptureError {
    Invalid(UnicodeError),
    NoMemory,
}

/// An immutable private copy in a matching kernel pool. Spare capacity
/// is rounded down to whole WCHARs and zeroed. Only the count is text.
#[must_use]
pub struct CapturedUnicode {
    allocation: Option<PoolAllocation<u16>>,
    length: u16,
    capacity: u16,
}

impl TaggedPool {
    /// Copy a trusted kernel name, preserving its whole-unit capacity.
    ///
    /// # Safety
    /// The source must meet `UnicodeParts::with_units` through allocation
    /// and copying, including any reentry. Do not pass user buffers.
    /// For a nonzero byte request allocation must return null or transfer
    /// exclusive storage of at least that size, disjoint from the source.
    /// It must remain live and readable until the matching free or ownership
    /// transfer. Keep the pool resident and the callbacks callable at the
    /// relevant IRQL for all uses, including failure and destruction.
    #[inline]
    pub unsafe fn capture(&self, source: UnicodeParts) -> Result<CapturedUnicode, CaptureError> {
        let count = source.checked_units().map_err(CaptureError::Invalid)?;
        let capacity = source.maximum_length & !1;
        let allocation = if capacity == 0 {
            None
        } else {
            // SAFETY: the caller supplies the pool pair. No reference to
            // the source is held across the allocator call.
            let storage = unsafe { self.allocate_for::<u16>(usize::from(capacity)) }
                .ok_or(CaptureError::NoMemory)?;
            let buffer = storage.base.as_ptr();
            // SAFETY: checked_units guarantees a whole count within capacity.
            // The input is readable and the destination is fresh and aligned.
            unsafe {
                if count != 0 {
                    core::ptr::copy_nonoverlapping(source.buffer, buffer, count);
                }
                let spare = usize::from(capacity / 2) - count;
                buffer.add(count).write_bytes(0, spare);
            }
            Some(storage)
        };
        Ok(CapturedUnicode {
            allocation,
            length: source.length,
            capacity,
        })
    }
}

impl CapturedUnicode {
    /// Borrow just the initialized text for at most the owner's lifetime.
    #[inline]
    pub fn units(&self) -> &[u16] {
        let Some(storage) = &self.allocation else {
            return &[];
        };
        // SAFETY: capture initialized the counted prefix in private storage.
        // The owner cannot be dropped or transferred during this borrow.
        unsafe { core::slice::from_raw_parts(storage.base.as_ptr(), usize::from(self.length / 2)) }
    }

    /// A non-owning ABI snapshot. Foreign readers may not retain, write
    /// or free the buffer while the capture owns it.
    pub fn parts(&self) -> UnicodeParts {
        UnicodeParts {
            buffer: self
                .allocation
                .as_ref()
                .map_or(core::ptr::null(), |a| a.base.as_ptr()),
            length: self.length,
            maximum_length: self.capacity,
        }
    }

    /// Transfer the buffer to a foreign owner responsible for the matching
    /// free. Outstanding Rust borrows prevent this move.
    #[must_use]
    pub fn into_parts(self) -> UnicodeParts {
        let parts = self.parts();
        mem::forget(self);
        parts
    }
}
