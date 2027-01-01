//! libcntpr's `va_list` printf shells: `_vsnprintf`, `vsprintf`, `_vsnwprintf`, `vswprintf`,
//! `_vscprintf`, `_vscwprintf`, over this crate's `streamout`/`wstreamout` engine.
//!
//! Transcribed from `sdk/lib/crt/printf/_sxprintf.c` (the body every `_vs*printf.c` includes,
//! at `USE_VARARGS=1`, `IS_SECAPI=0`) and `_vsc[w]printf.c`.
//!
//! The `...` shells (`sprintf`, `_snprintf`, `swprintf`, `_swprintf`, `_snwprintf`) are the same
//! `_sxprintf` body at `USE_VARARGS=0`, whose only extra step is `va_start`. They are
//! varargs-rust `va_entry!` thunks at the bottom of this file, each handing its `va_list` to
//! the `USE_VARARGS=1` twin above with the same count; msvcrt retired its copies of these the
//! same way (`msvcrt-crt-rust/src/va_entries.rs`).
//!
//! **`va_list` is `*mut u8` by value**, as on all three of our Windows targets: a fixed-arity
//! function that RECEIVES an already-started cursor is ordinary code, so no `c_variadic` is
//! needed. That ABI fact is Windows-only, so the module is `cfg(windows)`. On cnt-difftest's
//! Linux host, a `#[no_mangle] vsprintf` would also shadow glibc's with an incompatible
//! `va_list`.
//!
//! Grading: cnt-difftest cannot drive these on the host (the SysV `va_list` is an array). The
//! C side is identical code, compiled into the kernel cells and libcntpr until this flip, so
//! the guest is the oracle: every kernel `_vsnprintf` caller (cmlib, the debug printers) runs
//! through here at boot.

use core::ptr;

use super::streamout::{streamout, wstreamout, File};

const _IOWRT: i32 = 0x0002;
const _IOSTRG: i32 = 0x0040;
const INT_MAX: usize = 0x7fff_ffff;

/// `_sxprintf` at `USE_VARARGS=1`, `IS_SECAPI=0`, for a unit of `UNIT` bytes.
///
/// `stream._cnt = (int)(sizeOfBuffer * sizeof(_TCHAR))` is a size_t product truncated to int.
/// For the no-count wide shells that is `(int)(INT_MAX * 2)` = -2. The engine compares `_cnt`
/// against `sizeof` UNSIGNED (C's promotion), so -2 means "unbounded", as in the C. The
/// trailing-NUL guard below makes the same unsigned comparison.
#[inline(always)]
unsafe fn sxprintf<const UNIT: usize>(
    buffer: *mut u8,
    count: usize,
    no_format: bool,
    run: impl FnOnce(*mut File) -> i32,
) -> i32 {
    // As Windows does since Vista. A null buffer of size 0 still counts the characters.
    if no_format || (buffer.is_null() && count != 0) {
        return -1;
    }
    let mut stream = File {
        _ptr: buffer,
        _cnt: count.wrapping_mul(UNIT) as i32,
        _base: buffer,
        _flag: _IOSTRG | _IOWRT,
        // Uninitialised in the C; the engine never reads it.
        _file: 0,
        _charbuf: 0,
        _bufsiz: 0,
        _tmpfname: ptr::null_mut(),
    };
    let result = run(&mut stream);
    // `if ((stream._cnt >= sizeof(_TCHAR)) && (stream._ptr)) *(_TCHAR*)stream._ptr = _T('\0');`
    if (stream._cnt as isize as usize) >= UNIT && !stream._ptr.is_null() {
        ptr::write_bytes(stream._ptr, 0, UNIT);
    }
    result
}

/// `int __cdecl _vsnprintf(char*, size_t count, const char*, va_list)`.
#[no_mangle]
pub unsafe extern "C" fn _vsnprintf(
    buffer: *mut u8,
    count: usize,
    format: *const u8,
    argptr: *mut u8,
) -> i32 {
    sxprintf::<1>(buffer, count, format.is_null(), |s| streamout(s, format, argptr))
}

/// `int __cdecl vsprintf(char*, const char*, va_list)`: `_sxprintf` with `count = INT_MAX`.
#[no_mangle]
pub unsafe extern "C" fn vsprintf(buffer: *mut u8, format: *const u8, argptr: *mut u8) -> i32 {
    sxprintf::<1>(buffer, INT_MAX, format.is_null(), |s| streamout(s, format, argptr))
}

/// `int __cdecl _vsnwprintf(wchar_t*, size_t count, const wchar_t*, va_list)`.
#[no_mangle]
pub unsafe extern "C" fn _vsnwprintf(
    buffer: *mut u16,
    count: usize,
    format: *const u16,
    argptr: *mut u8,
) -> i32 {
    sxprintf::<2>(buffer as *mut u8, count, format.is_null(), |s| wstreamout(s, format, argptr))
}

/// `int _vsnwprintf_s(wchar_t*, size_t size, size_t count, const wchar_t*, va_list)`. Text cut
/// at `count`, or at the buffer's end when `count` is `_TRUNCATE`, is kept and gives -1; text
/// that does not fit otherwise empties the buffer.
#[cfg(feature = "ntdll-errno")]
#[no_mangle]
pub unsafe extern "C" fn _vsnwprintf_s(
    buffer: *mut u16,
    size: usize,
    count: usize,
    format: *const u16,
    argptr: *mut u8,
) -> i32 {
    if buffer.is_null() && size == 0 && count == 0 && !format.is_null() {
        return 0;
    }
    if buffer.is_null() || size == 0 || format.is_null() {
        if !buffer.is_null() && size != 0 {
            *buffer = 0;
        }
        *_errno() = 22; // EINVAL
        return -1;
    }
    let room = count.min(size);
    let n = _vsnwprintf(buffer, room, format, argptr);
    if n >= 0 && (n as usize) < size {
        // All of it fitted; _vsnwprintf leaves the terminator off when it filled `room`.
        *buffer.add(n as usize) = 0;
        return n;
    }
    if count == usize::MAX {
        *buffer.add(size - 1) = 0;
    } else if count < size {
        *buffer.add(count) = 0;
    } else {
        *buffer = 0;
        *_errno() = 34; // ERANGE
    }
    -1
}

#[cfg(feature = "ntdll-errno")]
extern "C" {
    fn _errno() -> *mut i32;
}

/// `int __cdecl vswprintf(wchar_t*, const wchar_t*, va_list)`: the `_CRT_NON_CONFORMING_SWPRINTFS`
/// form vswprintf.c builds (no count), so `count = INT_MAX` and `_cnt` wraps to -2 as described
/// above.
#[no_mangle]
pub unsafe extern "C" fn vswprintf(buffer: *mut u16, format: *const u16, argptr: *mut u8) -> i32 {
    sxprintf::<2>(buffer as *mut u8, INT_MAX, format.is_null(), |s| wstreamout(s, format, argptr))
}

/// The counting nul-stream `_vsc[w]printf` build: `_IOSTRG` with a NULL `_base`, which the engine
/// treats as "count, store nothing".
#[inline(always)]
fn nulfile() -> File {
    File {
        _ptr: ptr::null_mut(),
        _cnt: 0,
        _base: ptr::null_mut(),
        _flag: _IOSTRG | _IOWRT,
        _file: 0,
        _charbuf: 0,
        _bufsiz: 0,
        _tmpfname: ptr::null_mut(),
    }
}

/// `int __cdecl _vscprintf(const char*, va_list)`.
#[no_mangle]
pub unsafe extern "C" fn _vscprintf(format: *const u8, argptr: *mut u8) -> i32 {
    let mut f = nulfile();
    streamout(&mut f, format, argptr)
}

/// `int __cdecl _vscwprintf(const wchar_t*, va_list)`.
#[no_mangle]
pub unsafe extern "C" fn _vscwprintf(format: *const u16, argptr: *mut u8) -> i32 {
    let mut f = nulfile();
    wstreamout(&mut f, format, argptr)
}

// ---- The `...` shells: `_sxprintf.c` at USE_VARARGS=0 ----
//
// `USE_COUNT 0` (sprintf.c, swprintf.c, _swprintf.c) means `count = INT_MAX`, which is what
// vsprintf / vswprintf pass. swprintf.c defines _CRT_NON_CONFORMING_SWPRINTFS, so like
// _swprintf.c it takes no count.
use varargs_rust::va_entry;
// int sprintf(char *buffer, const char *format, ...)
va_entry!(sprintf => |a| -> i32 { vsprintf(a.get(0) as _, a.get(1) as _, a.va(2) as _) });
// int _snprintf(char *buffer, size_t count, const char *format, ...)
va_entry!(_snprintf => |a| -> i32 { _vsnprintf(a.get(0) as _, a.get(1) as _, a.get(2) as _, a.va(3) as _) });
// int swprintf(wchar_t *buffer, const wchar_t *format, ...)  [non-conforming: no count]
va_entry!(swprintf => |a| -> i32 { vswprintf(a.get(0) as _, a.get(1) as _, a.va(2) as _) });
// int _swprintf(wchar_t *buffer, const wchar_t *format, ...)
va_entry!(_swprintf => |a| -> i32 { vswprintf(a.get(0) as _, a.get(1) as _, a.va(2) as _) });
// int _snwprintf(wchar_t *buffer, size_t count, const wchar_t *format, ...)
va_entry!(_snwprintf => |a| -> i32 { _vsnwprintf(a.get(0) as _, a.get(1) as _, a.get(2) as _, a.va(3) as _) });
