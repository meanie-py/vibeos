//! Consume one callback return in the originating thread and address space.
//! No Rust reference is ever formed to the returned address.
use crate::ByteLen;
use core::{ffi::c_void, marker::PhantomData, mem::MaybeUninit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyError {
    Length,
    Address,
    Copy(i32),
}

/// The kernel determines the usable extent even for extensible replies.
#[derive(Clone, Copy)]
pub enum ReplySize {
    Exact(ByteLen),
    Prefix(ByteLen),
}

impl ReplySize {
    pub fn expected(self) -> ByteLen {
        match self {
            Self::Exact(n) | Self::Prefix(n) => n,
        }
    }

    /// The usable output span, independent of any excess bytes.
    pub fn checked_len(self, returned: u32) -> Result<u32, ReplyError> {
        match self {
            Self::Exact(n) if n.as_u32() == Some(returned) => Ok(returned),
            Self::Prefix(n) if n.get() <= returned as usize => Ok(n.get() as u32),
            _ => Err(ReplyError::Length),
        }
    }
}

fn suffix(bytes: u32, len: usize) -> Result<(u32, u32), ReplyError> {
    let count = u32::try_from(len).map_err(|_| ReplyError::Length)?;
    let start = bytes.checked_sub(count).ok_or(ReplyError::Length)?;
    Ok((start, count))
}

type Reader = unsafe extern "C" fn(*mut c_void, *mut c_void, u32) -> i32;

#[must_use]
pub struct CallbackReply<'call> {
    address: *mut c_void,
    bytes: u32,
    read: Reader,
    _scope: PhantomData<&'call mut ()>,
}

impl CallbackReply<'_> {
    /// Bind a successful callback's output to one scoped copy.
    ///
    /// # Safety
    /// Supply the address and length from the same invocation and a kernel
    /// expectation for its result. Stay in the returning thread and address
    /// space at a legal IRQL until the copy finishes, without reentry.
    /// The reader must validate the user range and fault-protect the copy.
    /// It must accept arbitrary source addresses, initialize the requested
    /// bytes on NT success, write at most that many bytes on failure and
    /// retain neither pointer. It must never unwind.
    #[inline]
    pub unsafe fn with<R>(
        address: *mut c_void,
        returned: u32,
        size: ReplySize,
        read: Reader,
        consume: impl for<'call> FnOnce(CallbackReply<'call>) -> Result<R, ReplyError>,
    ) -> Result<R, ReplyError> {
        let bytes = size.checked_len(returned)?;
        if address.is_null() || address.addr().checked_add(bytes as usize).is_none() {
            return Err(ReplyError::Address);
        }
        consume(CallbackReply {
            address,
            bytes,
            read,
            _scope: PhantomData,
        })
    }

    /// Copy the last output bytes of the expected layout. Excess bytes
    /// reported by the callback never shift the source. On error the
    /// destination may be partially written and must be discarded.
    #[inline]
    pub fn copy_suffix_into(self, dst: &mut [MaybeUninit<u8>]) -> Result<(), ReplyError> {
        let (start, n) = suffix(self.bytes, dst.len())?;
        if n == 0 {
            return Ok(());
        }
        let src = self.address.cast::<u8>().wrapping_add(start as usize);
        // SAFETY: the reader validates the source at copy time. The only
        // write extent comes from this exclusive kernel destination.
        let status = unsafe { (self.read)(dst.as_mut_ptr().cast(), src.cast(), n) };
        if status < 0 {
            Err(ReplyError::Copy(status))
        } else {
            Ok(())
        }
    }

    /// A complete fixed-width result. Arbitrary bytes never become a
    /// caller-selected Rust T. A partial copy publishes no value.
    #[inline]
    pub fn copy<const N: usize>(self) -> Result<[u8; N], ReplyError> {
        if N != self.bytes as usize {
            return Err(ReplyError::Length);
        }
        let mut out = [MaybeUninit::uninit(); N];
        self.copy_suffix_into(&mut out)?;
        // SAFETY: the protected reader initialized every byte on success.
        Ok(out.map(|byte| unsafe { byte.assume_init() }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn read(dst: *mut c_void, src: *mut c_void, n: u32) -> i32 {
        // SAFETY: the test supplies a live array and a disjoint destination.
        unsafe { core::ptr::copy_nonoverlapping(src.cast::<u8>(), dst.cast(), n as usize) };
        0
    }

    unsafe extern "C" fn partial(dst: *mut c_void, _: *mut c_void, n: u32) -> i32 {
        if n > 0 {
            // SAFETY: the caller supplied at least one writable byte.
            unsafe { dst.cast::<u8>().write(9) };
        }
        -17
    }

    #[test]
    fn metadata_errors_skip_the_consumer() {
        let mut bytes = [0u8; 4];
        let p = bytes.as_mut_ptr().cast();
        let len = ByteLen::new(4).unwrap();
        for (src, n, expected, error) in [
            (p, 3, ReplySize::Prefix(len), ReplyError::Length),
            (p, 5, ReplySize::Exact(len), ReplyError::Length),
            (
                core::ptr::null_mut(),
                4,
                ReplySize::Exact(len),
                ReplyError::Address,
            ),
            (
                core::ptr::without_provenance_mut(usize::MAX - 1),
                4,
                ReplySize::Prefix(len),
                ReplyError::Address,
            ),
        ] {
            // SAFETY: partial ignores every source, including invalid addresses.
            let r = unsafe { CallbackReply::with(src, n, expected, partial, |_| Ok(())) };
            assert_eq!(r, Err(error));
        }
    }

    #[test]
    fn expected_layout_controls_the_suffix_and_partial_results_stay_private() {
        let mut bytes = [1u8, 2, 3, 4, 5, 6];
        let p = bytes.as_mut_ptr().cast();
        let len = ByteLen::new(4).unwrap();
        let mut dst = [MaybeUninit::uninit(); 2];
        // SAFETY: these reads stay within the first four bytes of the test array.
        unsafe {
            CallbackReply::with(p, 6, ReplySize::Prefix(len), read, |r| {
                r.copy_suffix_into(&mut dst)
            })
            .unwrap();
            assert_eq!(dst.map(|b| b.assume_init()), [3, 4]);
            assert_eq!(
                CallbackReply::with(p, 4, ReplySize::Exact(len), read, |r| r.copy::<4>()),
                Ok([1, 2, 3, 4])
            );
            assert_eq!(
                CallbackReply::with(p, 4, ReplySize::Exact(len), partial, |r| r.copy::<4>()),
                Err(ReplyError::Copy(-17))
            );
            assert_eq!(
                CallbackReply::with(p, 4, ReplySize::Exact(len), partial, |r| r.copy::<3>()),
                Err(ReplyError::Length)
            );
            assert_eq!(
                CallbackReply::with(p, 4, ReplySize::Prefix(len), partial, |r| r
                    .copy_suffix_into(&mut [MaybeUninit::uninit(); 5])),
                Err(ReplyError::Length)
            );
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn reply_bounds() {
    let expected: usize = kani::any();
    let returned: u32 = kani::any();
    if let Some(n) = ByteLen::new(expected) {
        assert_eq!(
            ReplySize::Exact(n).checked_len(returned).is_ok(),
            expected == returned as usize
        );
        let prefix = ReplySize::Prefix(n).checked_len(returned);
        assert_eq!(prefix.is_ok(), expected <= returned as usize);
        if let Ok(end) = prefix {
            assert_eq!(end as usize, expected);
            let len: usize = kani::any();
            let span = suffix(end, len);
            assert_eq!(span.is_ok(), len <= expected);
            if let Ok((start, count)) = span {
                assert_eq!(count as usize, len);
                assert_eq!(start + count, end);
                assert!(start + count <= returned);
            }
        }
    }
}
