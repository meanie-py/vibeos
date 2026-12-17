//! One-shot, fixed-size caller buffers. The kernel never borrows foreign
//! memory. Arrays admit all bit patterns and have no uninitialized padding.
#![deny(unsafe_op_in_unsafe_fn)]
use crate::{
    probe,
    token::{RunToken, Waitable},
};

impl<L: Waitable> RunToken<'_, L> {
    /// Capture once. A fault discards the partial local copy. Success
    /// guarantees initialized bytes, not a coherent concurrent snapshot.
    ///
    /// # Safety
    /// Supply the request's actual address space and previous mode. Use a
    /// small stack-safe N and the ABI's required alignment. In KernelMode
    /// the source must be authorized, initialized and disjoint from this
    /// stack frame. User addresses are never converted to references.
    pub unsafe fn probe_capture_bytes<const N: usize>(
        &mut self,
        src: *const u8,
        align: usize,
        mode: i8,
    ) -> Result<[u8; N], i32> {
        if N != 0 && !align.is_power_of_two() {
            return Err(probe::STATUS_DATATYPE_MISALIGNMENT);
        }
        let mut bytes = [0; N];
        // SAFETY: the destination is exactly N initialized stack bytes.
        // The existing fault handler covers the copy itself on every port.
        unsafe {
            probe::safe_copy_from_user(bytes.as_mut_ptr().cast(), src.cast(), N, align, mode)?
        };
        Ok(bytes)
    }

    /// Preflight an output before producing a value with side effects.
    /// A later fault is still reported. There is no rollback of the
    /// producer or of bytes already written by a partial transfer.
    ///
    /// # Safety
    /// Same context and size rules as probe_capture_bytes. For KernelMode, the
    /// destination must be authorized for exclusive writes throughout.
    /// The producer must preserve the address space and IRQL.
    pub unsafe fn probe_write_bytes<const N: usize>(
        &mut self,
        dst: *mut u8,
        align: usize,
        mode: i8,
        produce: impl FnOnce() -> [u8; N],
    ) -> Result<(), i32> {
        if N != 0 && !align.is_power_of_two() {
            return Err(probe::STATUS_DATATYPE_MISALIGNMENT);
        }
        // SAFETY: probe before committing an allocation or consuming an ID.
        unsafe { probe::probe_user_buffer_write(dst.cast(), N, align, mode)? };
        let bytes = produce();
        // SAFETY: a probe does not pin pages. Protect the actual copy too.
        unsafe { probe::safe_copy_raw(dst.cast(), bytes.as_ptr().cast(), N) }
    }
}
