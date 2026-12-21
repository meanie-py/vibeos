//! aclui's C-variadic entry point, as a varargs-rust `va_entry!` thunk over its Rust `_v`
//! twin (dll/win32/aclui/rust_varargs_shim.c until 2026-12-21). Stable Rust cannot
//! `va_start`; the thunk lays the argument list out contiguously, so fixed argument i is
//! `a.get(i)` and `a.va(n)` is the `va_list` after n fixed ones. LoadAndFormatString_v takes
//! that `va_list` BY VALUE, as the shim passed it (`(void *)ap`).
#![cfg(target_os = "windows")]
#![allow(non_snake_case, clippy::missing_safety_doc)]

use core::ffi::c_void;
use varargs_rust::va_entry;

extern "C" {
    fn LoadAndFormatString_v(hInstance: *mut c_void, uID: u32, lpTarget: *mut c_void, ap: *mut c_void) -> u32;
}

// DWORD LoadAndFormatString(HINSTANCE hInstance, UINT uID, LPWSTR *lpTarget, ...)
va_entry!(LoadAndFormatString => |a| -> u32 {
    LoadAndFormatString_v(a.get(0) as _, a.get(1) as _, a.get(2) as _, a.va(3) as _)
});
