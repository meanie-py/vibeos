//! One close obligation in the kernel handle table. A handle stays opaque.
//! Object references obtained through it have their own lifetime.
use core::{ffi::c_void, mem, ptr, ptr::NonNull};

type Raw = *mut c_void;
type Close = unsafe extern "system" fn(Raw) -> i32;
const STATUS_INVALID_HANDLE: i32 = 0xc0000008u32 as i32;

/// Bind once per subsystem to the native handle classifier, ZwClose and
/// the passive execution token. The shared borrow permits nested opens.
pub struct KernelHandles<P> {
    pub is_kernel: fn(Raw) -> bool,
    pub current_irql: fn(&P) -> u8,
    pub close: Close,
}

/// Single-threaded and non-cloneable. The borrow prevents raising IRQL
/// through the same token until the handle is closed or transferred.
#[must_use]
pub struct OwnedKernelHandle<'p, P> {
    raw: NonNull<c_void>,
    passive: &'p P,
    current_irql: fn(&P) -> u8,
    close: Close,
}

impl<P> KernelHandles<P> {
    /// Run a native open, retaining its exact success or failure status.
    /// On failure even a written output slot conveys no ownership.
    ///
    /// # Safety
    /// P must witness PASSIVE_LEVEL for this thread. Bind the matching
    /// native operations. The opener must request OBJ_KERNEL_HANDLE, use
    /// the out pointer only during this call and transfer one live,
    /// closable kernel handle on success. A tag check alone cannot prove
    /// ownership. No other code may close or protect the handle from close.
    /// Keep close legal (IRQL, locks, reentry) through drop, including
    /// across untyped native calls. Neither native operation may unwind.
    #[inline]
    pub unsafe fn open<'p>(
        &self,
        passive: &'p P,
        open: impl FnOnce(*mut Raw) -> i32,
    ) -> Result<(i32, OwnedKernelHandle<'p, P>), i32> {
        debug_assert_eq!(
            (self.current_irql)(passive),
            0,
            "kernel open above PASSIVE_LEVEL"
        );
        let mut raw = ptr::null_mut();
        let status = open(&raw mut raw);
        if status < 0 {
            return Err(status);
        }
        // Never route a null, process-local or pseudo handle to ZwClose.
        let raw = NonNull::new(raw)
            .filter(|h| (self.is_kernel)(h.as_ptr()))
            .ok_or(STATUS_INVALID_HANDLE)?;
        Ok((
            status,
            OwnedKernelHandle {
                raw,
                passive,
                current_irql: self.current_irql,
                close: self.close,
            },
        ))
    }
}

impl<P> OwnedKernelHandle<'_, P> {
    /// Borrow the value for a native operation. It gives no right to
    /// close the handle or use it after this owner is dropped.
    #[inline]
    pub fn as_raw(&self) -> Raw {
        self.raw.as_ptr()
    }

    /// Give the handle and its one close obligation to a native owner.
    #[inline]
    #[must_use]
    pub fn into_raw(self) -> Raw {
        let raw = self.as_raw();
        mem::forget(self);
        raw
    }
}

impl<P> Drop for OwnedKernelHandle<'_, P> {
    #[inline]
    fn drop(&mut self) {
        debug_assert_eq!(
            (self.current_irql)(self.passive),
            0,
            "ZwClose above PASSIVE_LEVEL"
        );
        // SAFETY: the opener transferred one kernel handle and the token
        // is still borrowed. The native close result is not the operation's
        // return status. Use this owner only for unconditional cleanup.
        unsafe { (self.close)(self.raw.as_ptr()) };
    }
}
