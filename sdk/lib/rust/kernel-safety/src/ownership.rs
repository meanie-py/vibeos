//! Kernel callbacks are bound once by the subsystem. The unsafe acquisition
//! sites establish provenance and execution context. Owners stay on the
//! current thread. Only a private PoolBox provides mutable access.
use crate::{ByteLen, UnicodeError, UnicodeParts};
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
    /// Hand one count to a native owner. This consumes the guard without
    /// releasing. The recipient must eventually return that exact count.
    #[must_use]
    pub fn into_raw(self) -> *mut T {
        let object = self.as_ptr();
        mem::forget(self);
        object
    }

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

/// Owns the base and free obligation of a tagged pool allocation. T records
/// the native pointer type only. The allocation may contain a partial header
/// or uninitialized storage. No Deref, slice, or element destructor.
#[must_use]
pub struct PoolBuffer<T> {
    base: NonNull<T>,
    tag: u32,
    free: unsafe extern "system" fn(*mut c_void, u32),
}

impl<T> PoolBuffer<T> {
    /// Take ownership of a native allocation. Null transfers nothing.
    ///
    /// # Safety
    /// A non-null pointer must be the original base of a live allocation
    /// with exactly one free obligation, transferred here. Supply its tag
    /// and matching non-unwinding free callback. All native uses must end
    /// before drop. Keep the pool resident and free legal at every exit
    /// (IRQL and locks). No element may require destruction by this owner.
    #[inline]
    pub unsafe fn adopt(
        base: *mut T,
        tag: u32,
        free: unsafe extern "system" fn(*mut c_void, u32),
    ) -> Option<Self> {
        Some(Self {
            base: NonNull::new(base)?,
            tag,
            free,
        })
    }

    /// The caller still checks size, alignment and initialization before
    /// accessing any data. The address expires with this owner.
    #[inline]
    pub fn as_ptr(&self) -> *mut T {
        self.base.as_ptr()
    }

    /// Transfer the original base and its single free obligation to a
    /// native owner that already knows the tag and release routine.
    #[must_use]
    pub fn into_raw(self) -> *mut T {
        let base = self.as_ptr();
        mem::forget(self);
        base
    }
}

impl<T> Drop for PoolBuffer<T> {
    fn drop(&mut self) {
        // SAFETY: construction pairs the exact base and tag with its free.
        // The owner's contract excludes outstanding access at destruction.
        unsafe { (self.free)(self.base.as_ptr().cast(), self.tag) }
    }
}

/// One initialized, exclusively owned value in ordinary tagged kernel pool.
/// The allocation stays put when the owner moves. This is not a pinning
/// guarantee for T, which a mutable borrower can replace. Not Send or Sync.
#[must_use]
pub struct PoolBox<T> {
    allocation: PoolBuffer<T>,
}

impl TaggedPool {
    /// Allocate a checked byte extent aligned for T. T gives only the
    /// alignment, and the returned buffer is still uninitialized.
    ///
    /// # Safety
    /// For any nonzero request the allocator must return null or fresh,
    /// exclusive storage of at least that many bytes, valid for reads and
    /// writes once initialized. The free callback must accept that exact
    /// base and tag even if the address is insufficiently aligned for T.
    /// Both callbacks must remain available and never unwind. End all
    /// external access before drop. Residency and IRQL must permit every
    /// access and the final free.
    #[inline]
    pub unsafe fn try_buffer<T>(&self, bytes: ByteLen) -> Option<PoolBuffer<T>> {
        let bytes = bytes.get();
        if bytes == 0 {
            return None;
        }
        // SAFETY: nonzero request to the caller's matched pool operations.
        let raw = unsafe { (self.allocate)(self.kind, bytes, self.tag) };
        // SAFETY: the matched pair accepts the original allocation even
        // if we have to release it immediately for insufficient alignment.
        let allocation = unsafe { PoolBuffer::adopt(raw.cast::<T>(), self.tag, self.free) }?;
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
        let allocation = unsafe { self.try_buffer::<T>(ByteLen::array::<T>(1)?) }?;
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

/// A single delivery owns a nonpaged allocation. The native header is
/// opaque storage, never a Rust value or a Rust reference. Its address is
/// also the allocation base, including when NT returns just a KAPC pointer.
#[repr(C)]
struct Packet<H, T> {
    header: mem::MaybeUninit<H>,
    tag: u32,
    release: unsafe extern "system" fn(*mut c_void, u32),
    payload: T,
}

/// A local owner. Publication consumes the owner before the queue can
/// invoke a callback. Only the unique terminal callback may recover it.
#[must_use]
pub struct Callback<H: 'static, T: Send + 'static>(PoolBox<Packet<H, T>>);

impl<H: 'static, T: Send + 'static> Callback<H, T> {
    /// # Safety
    /// Meet `TaggedPool::try_boxed`'s requirements. The allocator, payload,
    /// destructor and free must work on every possible destination CPU and
    /// IRQL. The native header must need no Rust destruction.
    pub unsafe fn new(pool: &TaggedPool, payload: T) -> Option<Self> {
        let packet = Packet {
            header: mem::MaybeUninit::zeroed(),
            tag: pool.tag,
            release: pool.free,
            payload,
        };
        // SAFETY: the caller supplies nonpaged storage and matching free.
        unsafe { pool.try_boxed(packet) }.map(Self)
    }

    pub fn payload(&self) -> &T {
        &self.0.payload
    }

    /// Access the uninitialized native header for in-place setup. A raw
    /// pointer does not grant a right to access it after publication.
    pub fn header(&self) -> *mut H {
        self.0.allocation.base.as_ptr().cast()
    }

    /// Try to recover a published one-shot operation without waiting.
    /// If native cancellation loses, delivery still owns the allocation.
    ///
    /// # Safety
    /// The header must belong to this exact live submission. Serialize
    /// cancellation against delivery and other cancellers. A true result
    /// must exclude any pending, running or future callback and establish
    /// all other prerequisites of `reclaim`. Never use for periodic timers.
    pub unsafe fn cancel(header: *mut H, remove: impl FnOnce(*mut H) -> bool) -> Option<Self> {
        if remove(header) {
            // SAFETY: only the winning canceller can reclaim this header.
            Some(unsafe { Self::reclaim(header) })
        } else {
            None
        }
    }

    /// Publish to an infallible queue. No later access through the submitter.
    ///
    /// # Safety
    /// Same requirements as `submit` with unconditional acceptance.
    pub unsafe fn publish(self, publish: impl FnOnce(*mut H)) {
        let raw = self.header();
        mem::forget(self);
        publish(raw);
    }

    /// Publish a single operation. On refusal the original owner returns.
    /// On acceptance delivery may already have finished and freed the packet.
    ///
    /// # Safety
    /// Initialize H in place. Access only the header through the supplied
    /// pointer. On false, no callback or foreign access may remain. On true,
    /// transfer to exactly one delivery or rundown path. Do not unwind or
    /// access the packet after publishing it.
    pub unsafe fn submit(self, publish: impl FnOnce(*mut H) -> bool) -> Result<(), Self> {
        let raw = self.header();
        let owner = mem::ManuallyDrop::new(self);
        if publish(raw) {
            Ok(())
        } else {
            Err(mem::ManuallyDrop::into_inner(owner))
        }
    }

    /// # Safety
    /// Pass the exact live header from one accepted submit of this concrete
    /// type. NT must have stopped accessing the packet and synchronized with
    /// publication. Exactly one terminal path can take this ownership.
    pub unsafe fn reclaim(header: *mut H) -> Self {
        // SAFETY: repr(C) puts the header at offset zero. The native
        // subsystem never touches the private metadata beyond the header.
        unsafe {
            let base = NonNull::new_unchecked(header.cast::<Packet<H, T>>());
            let tag = (*base.as_ptr()).tag;
            let free = (*base.as_ptr()).release;
            Self(PoolBox {
                allocation: PoolBuffer { base, tag, free },
            })
        }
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
    allocation: Option<PoolBuffer<u16>>,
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
            let storage = unsafe {
                self.try_buffer::<u16>(ByteLen::new(capacity.into()).ok_or(CaptureError::NoMemory)?)
            }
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

/// Private, allocation-free stack of terminal callbacks. Collect under
/// a lock, then release payloads and pool storage after unlocking. No
/// exposed cursor and no competing pop, so no atomic ABA protocol.
pub struct Retired<H: 'static, T: Send + 'static> {
    head: *mut H,
    next: unsafe fn(*mut H) -> *mut *mut H,
    _owner: core::marker::PhantomData<Callback<H, T>>,
}

impl<H: 'static, T: Send + 'static> Retired<H, T> {
    /// # Safety
    /// For every header allocation, including an uninitialized header,
    /// next must project the same aligned pointer slot strictly within H
    /// without reading it, reentering or unwinding. That slot is unused
    /// after cancellation. Keep destruction legal where this stack drops.
    pub unsafe fn new(next: unsafe fn(*mut H) -> *mut *mut H) -> Self {
        Self {
            head: core::ptr::null_mut(),
            next,
            _owner: core::marker::PhantomData,
        }
    }

    pub fn push(&mut self, owner: Callback<H, T>) {
        // SAFETY: publication consumes the unique terminal owner. This
        // private stack is the only possible recipient.
        unsafe {
            owner.publish(|p| {
                (self.next)(p).write(self.head);
                self.head = p;
            })
        }
    }
}

impl<H: 'static, T: Send + 'static> Drop for Retired<H, T> {
    fn drop(&mut self) {
        while !self.head.is_null() {
            let p = self.head;
            // SAFETY: unlink before dropping the sole recovered owner.
            // No access to p after destruction, including its link slot.
            unsafe {
                self.head = (self.next)(p).read();
                drop(Callback::<H, T>::reclaim(p));
            }
        }
    }
}

/// A counted string that also denotes exactly one NUL-terminated name.
/// Its allocation always includes a final zero, even when the count fills
/// the largest possible even USHORT and capacity cannot include that zero.
#[must_use]
pub struct TerminatedUnicode(CapturedUnicode);

#[derive(Debug, PartialEq, Eq)]
pub enum NameError {
    Invalid,
    TooLong,
    NoMemory,
    Copy(i32),
}

impl TerminatedUnicode {
    pub fn units(&self) -> &[u16] {
        self.0.units()
    }

    pub fn parts(&self) -> UnicodeParts {
        self.0.parts()
    }

    /// Transfer the original allocation and its matching free obligation.
    #[must_use]
    pub fn into_parts(self) -> UnicodeParts {
        self.0.into_parts()
    }
}

// Keep the allocation size wide. Narrow only the descriptor fields.
pub(crate) fn name_layout(units: usize) -> Result<(u16, u16, usize), NameError> {
    let length = units
        .checked_mul(2)
        .and_then(|n| u16::try_from(n).ok())
        .ok_or(NameError::TooLong)?;
    let bytes = usize::from(length) + 2;
    Ok((length, length.checked_add(2).unwrap_or(length), bytes))
}

impl TaggedPool {
    /// Capture directly into private initialized storage. The producer
    /// sees only the counted region, never the terminator. Copy errors
    /// discard the allocation before any name is exposed.
    ///
    /// # Safety
    /// Meet the allocator and residency contract of try_boxed. The storage
    /// must be private through destruction or transfer. Any foreign copy
    /// must finish within fill and retain no pointer into the destination.
    pub unsafe fn try_name_with(
        &self,
        units: usize,
        fill: impl FnOnce(&mut [u16]) -> Result<(), i32>,
    ) -> Result<TerminatedUnicode, NameError> {
        let (length, capacity, bytes) = name_layout(units)?;
        // SAFETY: bytes includes the terminator. Initialize the entire
        // allocation before lending a slice to any producer.
        let allocation =
            unsafe { self.try_buffer::<u16>(ByteLen::new(bytes).ok_or(NameError::NoMemory)?) }
                .ok_or(NameError::NoMemory)?;
        let text = unsafe {
            let p = allocation.base.as_ptr();
            p.write_bytes(0, units + 1);
            core::slice::from_raw_parts_mut(p, units)
        };
        fill(text).map_err(NameError::Copy)?;
        if text.contains(&0) {
            return Err(NameError::Invalid);
        }
        Ok(TerminatedUnicode(CapturedUnicode {
            allocation: Some(allocation),
            length,
            capacity,
        }))
    }

    /// Concatenate counted parts without truncation or interior zeros.
    ///
    /// # Safety
    /// Same pool requirements as try_name_with. No input aliases the new
    /// allocation. The output must be freed with this pool's tag.
    pub unsafe fn join_name(&self, parts: &[&[u16]]) -> Result<TerminatedUnicode, NameError> {
        let units = parts
            .iter()
            .try_fold(0usize, |n, p| n.checked_add(p.len()))
            .ok_or(NameError::TooLong)?;
        // SAFETY: the exact sum above bounds each copy, even for empty parts.
        unsafe {
            self.try_name_with(units, |dest| {
                let mut rest = dest;
                for part in parts {
                    let (prefix, tail) = rest.split_at_mut(part.len());
                    prefix.copy_from_slice(part);
                    rest = tail;
                }
                Ok(())
            })
        }
    }

    /// Keep a variable-sized native output allocation through one call.
    /// No T is assumed initialized and no value destructor is invoked.
    ///
    /// # Safety
    /// Supply a matched pool pair as for try_boxed. Use at most bytes of
    /// storage. Do not transfer ownership, retain pointers or allow native
    /// access after use_buffer returns. T describes the required alignment.
    pub unsafe fn with_scratch<T, R>(
        &self,
        bytes: usize,
        use_buffer: impl FnOnce(*mut T) -> R,
    ) -> Option<R> {
        // SAFETY: try_buffer checks the alignment and owns failure cleanup.
        let storage = unsafe { self.try_buffer::<T>(ByteLen::new(bytes)?) }?;
        Some(use_buffer(storage.base.as_ptr()))
    }
}
