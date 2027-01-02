//! Scoped reads and owned kernel resources, without kernel imports.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

// The host models compile the win32k adapter inside this crate.
#[cfg(any(test, kani))]
extern crate self as kernel_safety;

mod user_buffer;
pub use user_buffer::{UserBuffers, UserPtr, UserSlice, UserValue};
mod reply;
pub use reply::{CallbackReply, ReplyError, ReplySize};
mod byte_len;
pub use byte_len::ByteLen;
mod handle;
pub use handle::{KernelHandles, OwnedKernelHandle};
mod maybe;
pub use maybe::MaybeRef;
mod ownership;
mod spin;
use core::sync::atomic;
mod workers;
pub use workers::WorkerCounts;
mod charge;
pub use charge::{Account, Charge};
mod rundown;
pub mod wow64;
pub use ownership::{
    Callback, CaptureError, CapturedUnicode, NameError, ObRef, ObjectReferences, PoolBox, PoolBuffer,
    Retired, TaggedPool, TerminatedUnicode,
};
pub use rundown::{references_out, DpcRundown};
pub use spin::SpinLock;

#[cfg(test)]
#[path = "../../mountmgr-rust/src/name_scan.rs"]
mod mount_names;
#[cfg(any(test, kani))]
#[path = "../../config-rust/src/key_name.rs"]
mod registry_names;
#[cfg(test)]
#[path = "../../ramdisk-rust/src/access.rs"]
mod ramdisk_access;
#[cfg(test)]
#[path = "../../ramdisk-rust/src/range.rs"]
mod ramdisk_range;
#[cfg(any(test, kani))]
mod models;
#[cfg(any(test, kani))]
#[path = "../tests/native/mod.rs"]
mod native;
#[cfg(any(test, kani))]
use native::{base, bugcodes, constants, ddk, driver_ddk, guards, inline, intrusive, ke, probe, token};

/// A snapshot of UNICODE_STRING fields. Both lengths are bytes.
#[derive(Clone, Copy)]
pub struct UnicodeParts {
    pub buffer: *const u16,
    pub length: u16,
    pub maximum_length: u16,
}

#[derive(Debug, PartialEq, Eq)]
pub enum UnicodeError {
    InvalidLength,
    InvalidBuffer,
}

impl UnicodeParts {
    fn checked_units(self) -> Result<usize, UnicodeError> {
        if self.length > self.maximum_length || self.length % 2 != 0 {
            return Err(UnicodeError::InvalidLength);
        }
        if self.length == 0 {
            return Ok(0);
        }
        let bytes = usize::from(self.length);
        if self.buffer.is_null()
            || !self.buffer.is_aligned()
            || self.buffer.addr().checked_add(bytes).is_none()
            || bytes > isize::MAX as usize
        {
            return Err(UnicodeError::InvalidBuffer);
        }
        Ok(bytes / 2)
    }

    /// Inspect counted code units, including embedded zeros and lone surrogates.
    /// Empty input never touches the buffer. Spare capacity need not be even.
    ///
    /// # Safety
    /// For nonempty input passing the shape checks, the caller must guarantee
    /// that the first `length` bytes belong to one live allocation, initialized
    /// and readable at this IRQL, with no writes or exclusive access for the
    /// duration of `read`. Capture user input into stable kernel storage first.
    /// The callback must preserve these conditions, including during reentry.
    #[inline]
    pub unsafe fn with_units<R>(
        self,
        read: impl for<'view> FnOnce(&'view [u16]) -> R,
    ) -> Result<R, UnicodeError> {
        let count = self.checked_units()?;
        if count == 0 {
            return Ok(read(&[]));
        }
        // SAFETY: The checks establish alignment, non-nullness and extent
        // arithmetic. The caller supplies provenance, stability and validity.
        // R is independent of the temporary shared borrow.
        let units = unsafe { core::slice::from_raw_parts(self.buffer, count) };
        Ok(read(units))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr;

    #[test]
    fn counted_prefix_preserves_non_text_units() {
        let units = [0xd800, 0, 0xdc00, 42];
        let parts = UnicodeParts {
            buffer: units.as_ptr(),
            length: 6,
            maximum_length: 7,
        };
        // SAFETY: units is initialized and immutable throughout the call.
        assert_eq!(unsafe { parts.with_units(|s| s == &units[..3]) }, Ok(true));
    }

    #[test]
    fn largest_even_length() {
        let units = [7; 32767];
        let parts = UnicodeParts {
            buffer: units.as_ptr(),
            length: 65534,
            maximum_length: 65535,
        };
        // SAFETY: the whole counted prefix is backed by units.
        assert_eq!(unsafe { parts.with_units(|s| s.len()) }, Ok(32767));
    }

    #[test]
    fn empty_and_rejected_inputs_do_not_access_storage() {
        let empty = UnicodeParts {
            buffer: ptr::null(),
            length: 0,
            maximum_length: 0,
        };
        // SAFETY: an empty descriptor has no storage obligation.
        assert_eq!(unsafe { empty.with_units(|s| s.len()) }, Ok(0));
        let bad = UnicodeParts {
            length: 2,
            maximum_length: 2,
            ..empty
        };
        for (parts, expected) in [
            (
                UnicodeParts { length: 1, ..bad },
                UnicodeError::InvalidLength,
            ),
            (
                UnicodeParts {
                    maximum_length: 1,
                    ..bad
                },
                UnicodeError::InvalidLength,
            ),
            (bad, UnicodeError::InvalidBuffer),
            (
                UnicodeParts {
                    buffer: ptr::without_provenance(1),
                    ..bad
                },
                UnicodeError::InvalidBuffer,
            ),
            (
                UnicodeParts {
                    buffer: ptr::without_provenance(usize::MAX - 1),
                    ..bad
                },
                UnicodeError::InvalidBuffer,
            ),
        ] {
            // SAFETY: each descriptor fails a shape check before borrowing.
            assert_eq!(
                unsafe { parts.with_units(|_| panic!("callback ran")) },
                Err::<(), _>(expected)
            );
        }
    }
}
