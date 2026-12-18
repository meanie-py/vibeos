//! `rand_s.c` (MIT, Copyright 2026 Timo Kreuzer): msvcrt has no `rand_s` before NT6, so
//! libc++'s random_device gets `rand()`. Its import slot is defined too, because libc++ calls
//! through `__imp_rand_s` (it was compiled against a DLL import).

use core::ffi::{c_int, c_uint};

const EINVAL: c_int = 22;

extern "C" {
    fn rand() -> c_int;
}

/// `errno_t __cdecl rand_s(unsigned int *RandomValue)`.
#[no_mangle]
pub unsafe extern "C" fn rand_s(RandomValue: *mut c_uint) -> c_int {
    if RandomValue.is_null() {
        return EINVAL;
    }
    *RandomValue = rand() as c_uint;
    0
}

// The C's `void *_imp__rand_s` (i386, which the C compiler decorates to `__imp__rand_s`) and
// `void *__imp_rand_s` (64-bit). rustc applies the same i386 underscore to `#[no_mangle]`.
#[cfg(target_arch = "x86")]
#[no_mangle]
pub static mut _imp__rand_s: unsafe extern "C" fn(*mut c_uint) -> c_int = rand_s;
#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub static mut __imp_rand_s: unsafe extern "C" fn(*mut c_uint) -> c_int = rand_s;
