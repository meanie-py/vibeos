//! One operation on an untrusted address in the current request. Only the
//! protected native copy touches user memory. A probe alone cannot pin it.
use crate::ByteLen;
use core::{ffi::c_void, mem::MaybeUninit, slice};

type CopyBytes = unsafe extern "C" fn(*mut c_void, *mut c_void, u32) -> i32;
const STATUS_INVALID_PARAMETER: i32 = 0xc000000d_u32 as i32;

mod sealed {
    pub trait Integer {}
    impl Integer for u8 {}
    impl Integer for u16 {}
    impl Integer for u32 {}
    impl Integer for u64 {}
    impl Integer for i8 {}
    impl Integer for i16 {}
    impl Integer for i32 {}
    impl Integer for i64 {}
}

/// Fixed-width integers have no padding and admit every bit pattern.
/// Structs, pointers and restricted values require a separate decoder.
pub trait UserValue: sealed::Integer + Copy {}
impl<T: sealed::Integer + Copy> UserValue for T {}

pub struct UserBuffers {
    pub capture: CopyBytes,
    pub publish: CopyBytes,
}

#[must_use]
pub struct UserPtr<'request, T: UserValue>(UserSlice<'request, T>);

#[must_use]
pub struct UserSlice<'request, T: UserValue> {
    io: &'request UserBuffers,
    address: *mut T,
    bytes: u32,
}

fn extent<T: UserValue>(count: usize) -> Result<u32, i32> {
    ByteLen::array::<T>(count)
        .and_then(ByteLen::as_u32)
        .ok_or(STATUS_INVALID_PARAMETER)
}

impl UserBuffers {
    /// Bind one scalar for a single protected transfer.
    ///
    /// # Safety
    /// The same native and request contracts as `with_user_slice` apply.
    pub unsafe fn with_user_ptr<T: UserValue, R>(
        &self,
        address: *mut T,
        body: impl for<'a> FnOnce(UserPtr<'a, T>) -> Result<R, i32>,
    ) -> Result<R, i32> {
        // SAFETY: the caller supplies the same context for one element.
        unsafe { self.with_user_slice(address, 1, |s| body(UserPtr(s))) }
    }

    /// Bind one address and checked count to one protected transfer.
    /// Only the transfer invokes the native probe and copy.
    ///
    /// # Safety
    /// Both operations must validate the complete user range in their
    /// direction and fault-protect the copy, for arbitrary foreign addresses.
    /// Capture writes only to its kernel destination, initializing all bytes
    /// on NT success. Publish only reads its kernel source. The foreign
    /// access must be disjoint from Rust storage and must never create
    /// references. Neither routine retains pointers, unwinds or exceeds
    /// the byte count, including on a fault.
    /// Stay in the request thread and address space at legal IRQL through
    /// the closure. Match the native routines' alignment policy to the ABI.
    pub unsafe fn with_user_slice<T: UserValue, R>(
        &self,
        address: *mut T,
        count: usize,
        body: impl for<'a> FnOnce(UserSlice<'a, T>) -> Result<R, i32>,
    ) -> Result<R, i32> {
        body(UserSlice {
            io: self,
            address,
            bytes: extent::<T>(count)?,
        })
    }
}

impl<T: UserValue> UserPtr<'_, T> {
    pub fn read(self) -> Result<T, i32> {
        let mut value = MaybeUninit::uninit();
        let &mut [value] = self.0.read_into(slice::from_mut(&mut value))? else {
            return Err(STATUS_INVALID_PARAMETER);
        };
        Ok(value)
    }

    pub fn write(self, value: T) -> Result<(), i32> {
        self.0.write_from(slice::from_ref(&value))
    }
}

impl<T: UserValue> UserSlice<'_, T> {
    /// One capture. Partial writes stay in MaybeUninit on failure. The
    /// returned borrow refers only to the caller's kernel allocation.
    pub fn read_into(self, dst: &mut [MaybeUninit<T>]) -> Result<&mut [T], i32> {
        if core::mem::size_of_val(dst) != self.bytes as usize {
            return Err(STATUS_INVALID_PARAMETER);
        }
        if self.bytes != 0 {
            // SAFETY: the exclusive destination has exactly this extent.
            // The request backend probes and copies from the foreign address.
            let status = unsafe {
                (self.io.capture)(dst.as_mut_ptr().cast(), self.address.cast(), self.bytes)
            };
            if status < 0 {
                return Err(status);
            }
        }
        // SAFETY: the entire matching destination is initialized on success.
        // MaybeUninit<T> has T's layout, and T admits arbitrary bytes.
        Ok(unsafe { slice::from_raw_parts_mut(dst.as_mut_ptr().cast(), dst.len()) })
    }

    /// One publication. A fault can leave a prefix visible to the caller.
    pub fn write_from(self, src: &[T]) -> Result<(), i32> {
        if core::mem::size_of_val(src) != self.bytes as usize {
            return Err(STATUS_INVALID_PARAMETER);
        }
        if self.bytes == 0 {
            return Ok(());
        }
        // SAFETY: the source has exactly this many initialized bytes. The
        // legacy ABI uses PVOID even for its read-only kernel argument.
        let status = unsafe {
            (self.io.publish)(
                self.address.cast(),
                src.as_ptr().cast_mut().cast(),
                self.bytes,
            )
        };
        if status < 0 {
            Err(status)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr;

    unsafe extern "C" fn copy(dst: *mut c_void, src: *mut c_void, n: u32) -> i32 {
        // SAFETY: these tests pass disjoint live arrays of the requested size.
        unsafe { ptr::copy_nonoverlapping(src.cast::<u8>(), dst.cast(), n as usize) };
        1
    }

    unsafe extern "C" fn fault(dst: *mut c_void, _: *mut c_void, _: u32) -> i32 {
        // SAFETY: only nonempty copies reach this stand-in.
        unsafe { dst.cast::<u8>().write(9) };
        -17
    }

    unsafe extern "C" fn unreachable_copy(_: *mut c_void, _: *mut c_void, _: u32) -> i32 {
        -45
    }

    #[test]
    fn scalar_and_array_round_trip() {
        let mut user = [0x10002u32, u32::MAX];
        let mut captured = [MaybeUninit::uninit(); 2];
        let io = UserBuffers {
            capture: copy,
            publish: copy,
        };
        // SAFETY: private live slots, disjoint from the kernel destinations.
        unsafe {
            let values = io
                .with_user_slice(user.as_mut_ptr(), 2, |s| s.read_into(&mut captured))
                .unwrap();
            assert_eq!(values, &[0x10002, u32::MAX]);
            io.with_user_ptr(user.as_mut_ptr(), |p| p.write(3)).unwrap();
            assert_eq!(values[0], 0x10002);
            assert_eq!(io.with_user_ptr(user.as_mut_ptr(), |p| p.read()), Ok(3));
            values.reverse();
            io.with_user_slice(user.as_mut_ptr(), 2, |s| s.write_from(values))
                .unwrap();
            assert_eq!(user, [u32::MAX, 0x10002]);
        }
    }

    #[test]
    fn partial_fault_never_returns_a_value() {
        let mut user = [0u8; 4];
        let mut captured = [MaybeUninit::uninit(); 4];
        let io = UserBuffers {
            capture: fault,
            publish: fault,
        };
        // SAFETY: the fault stand-in writes just the first byte of each slot.
        unsafe {
            assert_eq!(
                io.with_user_ptr(user.as_mut_ptr().cast::<u32>(), |p| p.read()),
                Err(-17)
            );
            assert_eq!(
                io.with_user_slice(user.as_mut_ptr(), 4, |s| s.read_into(&mut captured)),
                Err(-17)
            );
            assert_eq!(
                io.with_user_slice(user.as_mut_ptr(), 4, |s| s.write_from(&[1; 4])),
                Err(-17)
            );
            assert_eq!(user, [9, 0, 0, 0]);
        }
    }

    #[test]
    fn empty_overflow_and_mismatched_lengths_skip_the_backend() {
        let p = ptr::null_mut::<u16>();
        let io = UserBuffers {
            capture: unreachable_copy,
            publish: unreachable_copy,
        };
        // SAFETY: the backend accesses no storage, even on unexpected calls.
        unsafe {
            assert_eq!(
                io.with_user_slice(p, 0, |s| s.read_into(&mut []).map(|v| v.len())),
                Ok(0)
            );
            assert_eq!(io.with_user_slice(p, 0, |s| s.write_from(&[])), Ok(()));
            for count in [usize::MAX, u32::MAX as usize / 2 + 1] {
                assert_eq!(
                    io.with_user_slice(p, count, |_| Ok(())),
                    Err(STATUS_INVALID_PARAMETER)
                );
            }
            assert_eq!(
                io.with_user_slice(p, 1, |s| s.read_into(&mut []).map(|_| ())),
                Err(STATUS_INVALID_PARAMETER)
            );
            assert_eq!(
                io.with_user_slice(p, 1, |s| s.write_from(&[1, 2])),
                Err(STATUS_INVALID_PARAMETER)
            );
        }
    }
}

#[cfg(kani)]
#[kani::proof]
fn user_copy_extent() {
    let count: usize = kani::any();
    let wide = count as u128 * 4;
    let checked = extent::<u32>(count);
    let limit = core::cmp::min(isize::MAX as u128, u32::MAX as u128);
    assert_eq!(checked.is_ok(), wide <= limit);
    if let Ok(n) = checked {
        assert_eq!(n as u128, wide);
    }
}
