//! `strsafe_wrapper.c` (LGPL-2.1+, Copyright 2015 Ismael Ferreras Morezuelas): mbedTLS's
//! `vsnprintf_s`/`_vsnprintf_s` over strsafe's `StringCchVPrintfEx`. mbedTLS 3.x calls the
//! plain name and 2.16 called the underscored one; msvcrt exports only the latter, so both
//! names come from here over one body.
//!
//! A `va_list` is a `char *` on all three of our Windows targets, so it is received and handed
//! on as a pointer.

use core::ffi::{c_char, c_int, c_void};
use strsafe_rust::{printf_ex_worker_a, vsnprintf_a, S_OK};

#[no_mangle]
pub unsafe extern "C" fn vsnprintf_s(
    buffer: *mut c_char,
    sizeOfBuffer: usize,
    count: usize,
    format: *const c_char,
    argptr: *mut c_void,
) -> c_int {
    _vsnprintf_s(buffer, sizeOfBuffer, count, format, argptr)
}

/// Returns the characters written, not counting the NUL, or -1. The C ignores `count`, and
/// so does this: StringCchVPrintfEx bounds by the buffer alone.
#[no_mangle]
pub unsafe extern "C" fn _vsnprintf_s(
    buffer: *mut c_char,
    sizeOfBuffer: usize,
    _count: usize,
    format: *const c_char,
    argptr: *mut c_void,
) -> c_int {
    let mut cchRemaining: usize = 0;
    // `StringCchVPrintfEx(buffer, sizeOfBuffer, NULL, &cchRemaining, 0, format, argptr)`.
    let ret = printf_ex_worker_a(
        buffer,
        sizeOfBuffer,
        core::ptr::null_mut(),
        &mut cchRemaining,
        0,
        format,
        |d, n, f| vsnprintf_a(d, n, f, argptr),
    );
    // Buffer of 8, "ABC" written: 5 remain (NUL included), and 8 - 5 = 3 is the answer.
    if ret == S_OK {
        (sizeOfBuffer - cchRemaining) as c_int
    } else {
        -1
    }
}
