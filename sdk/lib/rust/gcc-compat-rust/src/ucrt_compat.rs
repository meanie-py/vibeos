//! `ucrt_compat.c`: llvm-mingw's libc++ is built against the UCRT and calls its internal
//! `__stdio_common_*` entry points and a few C99 names; these forward to msvcrt.

use core::ffi::{c_char, c_int, c_void};

type wchar_t = u16;

extern "C" {
    // libmingwex's
    fn __mingw_vsscanf(str: *const c_char, format: *const c_char, argptr: *mut c_void) -> c_int;
    // msvcrt's
    fn _vswprintf_c(str: *mut wchar_t, len: usize, format: *const wchar_t, valist: *mut c_void) -> c_int;
    fn strtod(nptr: *const c_char, endptr: *mut *mut c_char) -> f64;
    fn _wcstoi64(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: c_int) -> i64;
    fn _wcstoui64(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: c_int) -> u64;
}

/// libc++'s sscanf path. The options, length and locale are ignored, as in the C.
#[no_mangle]
pub unsafe extern "C" fn __stdio_common_vsscanf(
    _options: u64,
    input: *const c_char,
    _length: usize,
    format: *const c_char,
    _locale: *mut c_void,
    valist: *mut c_void,
) -> c_int {
    __mingw_vsscanf(input, format, valist)
}

/// libc++'s swprintf path.
#[no_mangle]
pub unsafe extern "C" fn __stdio_common_vswprintf(
    _options: u64,
    str: *mut wchar_t,
    len: usize,
    format: *const wchar_t,
    _locale: *mut c_void,
    valist: *mut c_void,
) -> c_int {
    _vswprintf_c(str, len, format, valist)
}

/// C99 `strtof`: `strtod`, narrowed.
#[no_mangle]
pub unsafe extern "C" fn strtof(nptr: *const c_char, endptr: *mut *mut c_char) -> f32 {
    strtod(nptr, endptr) as f32
}

/// C99 `wcstoll`: msvcrt's `_wcstoi64`.
#[no_mangle]
pub unsafe extern "C" fn wcstoll(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: c_int) -> i64 {
    _wcstoi64(nptr, endptr, base)
}

/// C99 `wcstoull`: msvcrt's `_wcstoui64`.
#[no_mangle]
pub unsafe extern "C" fn wcstoull(nptr: *const wchar_t, endptr: *mut *mut wchar_t, base: c_int) -> u64 {
    _wcstoui64(nptr, endptr, base)
}

/// libc++'s locale setup. ReactOS's msvcrt has no per-thread locale, so the previous setting
/// is always the global one (0).
#[no_mangle]
pub unsafe extern "C" fn _configthreadlocale(_per_thread_locale_type: c_int) -> c_int {
    0
}
