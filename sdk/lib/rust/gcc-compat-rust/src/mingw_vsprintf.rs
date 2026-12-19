//! `__mingw_vsprintf.c` (MIT, Copyright 2024 Timo Kreuzer).

use core::ffi::{c_char, c_int, c_void};

extern "C" {
    fn vsprintf(dest: *mut c_char, format: *const c_char, arglist: *mut c_void) -> c_int;
}

/// `int __cdecl __mingw_vsprintf(char*, const char*, va_list)`: msvcrt's vsprintf.
#[no_mangle]
pub unsafe extern "C" fn __mingw_vsprintf(dest: *mut c_char, format: *const c_char, arglist: *mut c_void) -> c_int {
    vsprintf(dest, format, arglist)
}
