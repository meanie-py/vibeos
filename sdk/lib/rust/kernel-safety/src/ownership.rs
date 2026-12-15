//! Kernel callbacks are bound once by the subsystem. The unsafe acquisition
//! sites establish provenance and execution context. Neither owner is Send
//! or Sync, and neither exposes a safe way to mutate the underlying object.
use crate::{UnicodeError, UnicodeParts};
use core::{ffi::c_void, mem::ManuallyDrop, ptr::NonNull};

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
/// points directly. A capture remembers its own tag and free routine.
pub struct TaggedPool {
    pub kind: u32,
    pub tag: u32,
    pub allocate: unsafe extern "system" fn(u32, usize, u32) -> *mut c_void,
    pub free: unsafe extern "system" fn(*mut c_void, u32),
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
    parts: UnicodeParts,
    tag: u32,
    free: unsafe extern "system" fn(*mut c_void, u32),
}

impl TaggedPool {
    /// Copy a trusted kernel name, preserving its whole-unit capacity.
    ///
    /// # Safety
    /// The source must meet `UnicodeParts::with_units` through allocation
    /// and copying, including any reentry. Do not pass user buffers.
    /// For a nonzero byte request allocation must return null or transfer
    /// exclusive, u16-aligned storage of at least that size, disjoint from
    /// the source. It must remain live and readable until the matching free
    /// or ownership transfer. Keep the pool resident and the callbacks
    /// callable at the relevant IRQL for all uses, including destruction.
    #[inline]
    pub unsafe fn capture(&self, source: UnicodeParts) -> Result<CapturedUnicode, CaptureError> {
        let count = source.checked_units().map_err(CaptureError::Invalid)?;
        let capacity = source.maximum_length & !1;
        let mut buffer = core::ptr::null_mut();
        if capacity != 0 {
            // SAFETY: this pool accepts the nonzero byte request. No
            // reference to the source is held across the allocator call.
            buffer = unsafe { (self.allocate)(self.kind, usize::from(capacity), self.tag) }
                .cast::<u16>();
            if buffer.is_null() {
                return Err(CaptureError::NoMemory);
            }
            // SAFETY: checked_units guarantees an even count within capacity.
            // The caller supplies readable input and fresh, aligned storage.
            // Never touch an empty input, even with nonzero spare capacity.
            unsafe {
                if count != 0 {
                    core::ptr::copy_nonoverlapping(source.buffer, buffer, count);
                }
                let spare = usize::from(capacity / 2) - count;
                buffer.add(count).write_bytes(0, spare);
            }
        }
        Ok(CapturedUnicode {
            parts: UnicodeParts {
                buffer,
                length: source.length,
                maximum_length: capacity,
            },
            tag: self.tag,
            free: self.free,
        })
    }
}

impl CapturedUnicode {
    /// Borrow just the initialized text for at most the owner's lifetime.
    #[inline]
    pub fn units(&self) -> &[u16] {
        if self.parts.length == 0 {
            return &[];
        }
        // SAFETY: capture initialized the counted prefix in private storage.
        // The owner cannot be dropped or transferred during this borrow.
        unsafe {
            core::slice::from_raw_parts(self.parts.buffer, usize::from(self.parts.length / 2))
        }
    }

    /// A non-owning ABI snapshot. Foreign readers may not retain, write
    /// or free the buffer while the capture owns it.
    pub fn parts(&self) -> UnicodeParts {
        self.parts
    }

    /// Transfer the buffer to a foreign owner responsible for the matching
    /// free. Outstanding Rust borrows prevent this move.
    #[must_use]
    pub fn into_parts(self) -> UnicodeParts {
        ManuallyDrop::new(self).parts
    }
}

impl Drop for CapturedUnicode {
    fn drop(&mut self) {
        if !self.parts.buffer.is_null() {
            // SAFETY: only capture installs the pointer and matching free.
            // into_parts consumes self and suppresses this destructor.
            unsafe { (self.free)(self.parts.buffer.cast_mut().cast(), self.tag) }
        }
    }
}
