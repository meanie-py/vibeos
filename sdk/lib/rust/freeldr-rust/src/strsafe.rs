//! The loaders' `RtlStringCbPrintfA` / `RtlStringCbPrintfW`, plus arm64's `RtlZeroMemory`.
//!
//! ntstrsafe.h has the printf pair as `static __inline`, so no library exports them. One
//! out-of-line copy serves the ~35 call sites rather than strsafe-rust's macros, which expand
//! at each one: freeldr.sys must fit in conventional memory.

use core::ffi::c_void;
use ntkrnl_sys::base::NTSTATUS;

const STATUS_SUCCESS: NTSTATUS = 0;
const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000_000D_u32 as NTSTATUS;
const STATUS_BUFFER_OVERFLOW: NTSTATUS = 0x8000_0005_u32 as NTSTATUS;

extern "C" {
    // cnt-rust cabi/printf_shells.rs
    fn _vsnprintf(buffer: *mut i8, count: usize, format: *const i8, ap: *mut c_void) -> i32;
    fn _vsnwprintf(buffer: *mut u16, count: usize, format: *const u16, ap: *mut c_void) -> i32;
}

/// Format into `dst[..cch]`, always NUL-terminated; a truncated result is
/// `STATUS_BUFFER_OVERFLOW`.
unsafe fn printf<T: Default>(
    dst: *mut T,
    cch: usize,
    format: *const T,
    ap: *mut c_void,
    vsnprintf: unsafe extern "C" fn(*mut T, usize, *const T, *mut c_void) -> i32,
) -> NTSTATUS {
    if dst.is_null() || cch == 0 || format.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    let n = vsnprintf(dst, cch, format, ap);
    *dst.add(cch - 1) = T::default();
    if n < 0 || n as usize >= cch {
        STATUS_BUFFER_OVERFLOW
    } else {
        STATUS_SUCCESS
    }
}

varargs_rust::va_entry!(RtlStringCbPrintfA => |a| -> NTSTATUS {
    printf(a.get(0) as *mut i8, a.get(1), a.get(2) as *const i8, a.va(3) as _, _vsnprintf)
});

// The size is in BYTES, the count `_vsnwprintf` takes in characters.
varargs_rust::va_entry!(RtlStringCbPrintfW => |a| -> NTSTATUS {
    printf(a.get(0) as *mut u16, a.get(1) / 2, a.get(2) as *const u16, a.va(3) as _, _vsnwprintf)
});

/// i386 takes this from rtlmem.s and amd64 from blrtl-rust's `mem`; arm64's blrtl has neither.
#[cfg(target_arch = "aarch64")]
#[no_mangle]
pub unsafe extern "system" fn RtlZeroMemory(Destination: *mut c_void, Length: usize) {
    core::ptr::write_bytes(Destination as *mut u8, 0, Length);
}
