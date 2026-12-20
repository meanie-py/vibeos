//! An ARM64 coherent common buffer has two obligations. Revoke its exact
//! mapping before returning the contiguous allocation. If the backend cannot
//! confirm revocation, leave the allocation unavailable for reuse.

use core::{ffi::c_void, mem, ptr::NonNull};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mapping {
    pub(crate) requester: u32,
    pub(crate) physical: u64,
    pub(crate) bytes: u64,
}

/// On table exhaustion the failing page acquired no reference. The
/// requested start may be inside the first page, including the failing one.
#[inline]
pub(crate) fn mapped_prefix(start: u64, failed_page: u64) -> u64 {
    failed_page.saturating_sub(start)
}

pub(crate) trait BufferOps: Copy {
    /// # Safety
    /// The caller owns the physical range and can map it at this IRQL.
    /// On failure report the number of bytes in the installed prefix.
    unsafe fn map(self, range: Mapping) -> Result<(), u64>;
    /// # Safety
    /// The range is exactly one outstanding mapping. DMA has stopped.
    /// Return true only when the storage may be reused.
    unsafe fn revoke(self, range: Mapping) -> bool;
    /// # Safety
    /// The caller transfers the original allocation, with all access ended.
    unsafe fn free(self, base: NonNull<c_void>);
}

#[must_use]
pub(crate) struct CommonBuffer<O: BufferOps> {
    base: NonNull<c_void>,
    mapped: Mapping,
    ops: O,
}

impl<O: BufferOps> CommonBuffer<O> {
    /// # Safety
    /// Transfer sole ownership of an initialized contiguous allocation
    /// matching range. The adapter and domain must stay live and stable.
    /// The backend must record the exact prefix on error. All operations,
    /// including release on any local exit, must be legal at this IRQL.
    #[inline]
    pub(crate) unsafe fn map(base: NonNull<c_void>, range: Mapping, ops: O) -> Option<Self> {
        // SAFETY: the caller owns the entire range. A failed map can still
        // owe a revoke for the pages before the failing table allocation.
        let result = unsafe { ops.map(range) };
        let mut buffer = Self {
            base,
            mapped: range,
            ops,
        };
        if let Err(prefix) = result {
            buffer.mapped.bytes = prefix;
            return None;
        }
        Some(buffer)
    }

    /// Hand both obligations to the driver through the native DMA ABI.
    #[must_use]
    pub(crate) fn into_raw(self) -> *mut c_void {
        let base = self.base.as_ptr();
        mem::forget(self);
        base
    }

    /// # Safety
    /// Reclaim exactly one prior handoff with its original base, requester,
    /// address and length. All device and CPU uses must have ended. The
    /// domain and backend must still be live and release legal at this IRQL.
    #[inline]
    pub(crate) unsafe fn reclaim(base: NonNull<c_void>, mapped: Mapping, ops: O) -> Self {
        Self { base, mapped, ops }
    }
}

impl<O: BufferOps> Drop for CommonBuffer<O> {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: construction transfers one allocation and the exact live
        // prefix. A zero prefix owns no page references.
        if self.mapped.bytes == 0 || unsafe { self.ops.revoke(self.mapped) } {
            // SAFETY: the allocation is private and revocation succeeded.
            unsafe { self.ops.free(self.base) };
        }
    }
}

#[cfg(any(test, kani))]
fn lifecycle(failure: Option<u32>, handoff: bool, revoked: bool) {
    use core::cell::Cell;

    struct Model {
        range: Mapping,
        base: NonNull<c_void>,
        prefix: Option<u32>,
        revoked: bool,
        phase: Cell<u8>,
    }

    impl BufferOps for &Model {
        unsafe fn map(self, range: Mapping) -> Result<(), u64> {
            assert_eq!(range, self.range);
            assert_eq!(self.phase.replace(1), 0);
            match self.prefix {
                Some(n) => Err(n as u64),
                None => Ok(()),
            }
        }
        unsafe fn revoke(self, mut range: Mapping) -> bool {
            assert_eq!(self.phase.replace(2), 1);
            let n = self.prefix.map(u64::from).unwrap_or(self.range.bytes);
            assert!(n != 0 && range.bytes == n);
            range.bytes = self.range.bytes;
            assert_eq!(range, self.range);
            self.revoked
        }
        unsafe fn free(self, base: NonNull<c_void>) {
            assert_eq!(base, self.base);
            let expected = if self.prefix == Some(0) { 1 } else { 2 };
            assert_eq!(self.phase.replace(3), expected);
        }
    }

    let mut storage = 0u8;
    let base = NonNull::from(&mut storage).cast();
    let range = Mapping {
        requester: 17,
        physical: 0x1000,
        bytes: u32::MAX as u64,
    };
    let model = Model {
        range,
        base,
        prefix: failure,
        revoked,
        phase: Cell::new(0),
    };
    // SAFETY: the model uses the local address only as an identity token.
    let result = unsafe { CommonBuffer::map(base, range, &model) };
    assert_eq!(result.is_none(), failure.is_some());
    if let Some(buffer) = result {
        if handoff {
            let returned = NonNull::new(buffer.into_raw()).unwrap();
            assert_eq!(model.phase.get(), 1);
            // SAFETY: sole handoff, reclaimed once with the same tuple.
            drop(unsafe { CommonBuffer::reclaim(returned, range, &model) });
        } else {
            drop(buffer);
        }
    }
    assert_eq!(
        model.phase.get(),
        if revoked || failure == Some(0) { 3 } else { 2 }
    );
}

#[cfg(test)]
#[test]
fn dma_handoff_and_partial_rollback() {
    assert_eq!(mapped_prefix(0x1010, 0x1000), 0);
    assert_eq!(mapped_prefix(0x1010, 0x3000), 0x1ff0);
    lifecycle(None, true, true);
    lifecycle(None, false, true);
    lifecycle(Some(0), false, false);
    lifecycle(Some(4096), false, true);
    lifecycle(Some(8192), false, false);
    lifecycle(None, true, false);
}

#[cfg(kani)]
#[kani::proof]
fn dma_revoke_before_free() {
    let (start, failed): (u64, u64) = kani::any();
    let prefix = mapped_prefix(start, failed);
    if failed <= start {
        assert_eq!(prefix, 0);
    } else {
        assert_eq!(start + prefix, failed);
    }
    lifecycle(kani::any(), kani::any(), kani::any());
}
