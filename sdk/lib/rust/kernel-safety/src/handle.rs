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

#[cfg(any(test, kani))]
mod tests {
    use super::*;
    use crate::{
        ke,
        token::{with_token, Passive, RunToken},
    };
    use core::cell::Cell;

    unsafe extern "system" fn close(raw: Raw) -> i32 {
        // SAFETY: every accepted test handle points to its own live counter.
        let closes = unsafe { &*raw.cast::<Cell<u8>>() };
        assert_eq!(closes.get(), 0);
        closes.set(1);
        -3 // Cleanup must never replace an operation's return status.
    }

    fn handles<'b>() -> KernelHandles<RunToken<'b, Passive>> {
        KernelHandles {
            is_kernel: |p| p.addr() != 1,
            current_irql: |_| ke::KeGetCurrentIrql(),
            close,
        }
    }

    fn lifecycle(status: i32, transfer: bool, early: bool) {
        let closes = Cell::new(0u8);
        let raw = ptr::from_ref(&closes).cast_mut().cast();
        ke::set_level(0);
        // SAFETY: a passive frame with a private slot, valid until the end
        // of this function. Failed opens deliberately leave the slot set.
        let result = unsafe {
            with_token::<Passive, _>(|passive| {
                let (result, owner) = handles().open(&passive, |out| {
                    out.write(raw);
                    status
                })?;
                assert_eq!(owner.as_raw(), raw);
                assert_eq!(closes.get(), 0);
                if early {
                    return Err(-2);
                }
                if transfer {
                    let handed_off = owner.into_raw();
                    assert_eq!(handed_off, raw);
                    assert_eq!(closes.get(), 0);
                    close(handed_off);
                }
                Ok(result)
            })
        };
        let expected = if status < 0 {
            Err(status)
        } else if early {
            Err(-2)
        } else {
            Ok(status)
        };
        assert_eq!(result, expected);
        assert_eq!(closes.get(), u8::from(status >= 0));
    }

    #[cfg(kani)]
    #[kani::proof]
    fn kernel_handle_ownership() {
        lifecycle(kani::any(), kani::any(), kani::any());
    }

    #[test]
    fn failed_open_early_return_and_native_transfer() {
        for status in [i32::MIN, -1, 0, 1, i32::MAX] {
            for transfer in [false, true] {
                for early in [false, true] {
                    lifecycle(status, transfer, early);
                }
            }
        }
    }

    #[test]
    fn no_close_for_a_null_or_rejected_slot() {
        ke::set_level(0);
        // SAFETY: the mock classifier rejects the sentinel before any
        // access. The mock close must never be called for these values.
        unsafe {
            with_token::<Passive, _>(|passive| {
                for raw in [ptr::null_mut(), ptr::without_provenance_mut(1)] {
                    let result = handles().open(&passive, |out| {
                        out.write(raw);
                        0
                    });
                    assert!(matches!(result, Err(STATUS_INVALID_HANDLE)));
                }
            });
        }
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "ZwClose above PASSIVE_LEVEL")]
    fn native_raise_is_caught_before_close() {
        let closes = Cell::new(0u8);
        ke::set_level(0);
        // SAFETY: a live counter. Simulate an untyped IRQL change to
        // exercise the debug check without issuing an actual kernel call.
        unsafe {
            with_token::<Passive, _>(|passive| {
                let (_, h) = handles()
                    .open(&passive, |out| {
                        out.write(ptr::from_ref(&closes).cast_mut().cast());
                        0
                    })
                    .unwrap();
                ke::set_level(2);
                drop(h);
            });
        }
    }
}
