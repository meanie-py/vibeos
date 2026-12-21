//! netid's C-variadic entry point, as a varargs-rust `va_entry!` thunk over its Rust body
//! (dll/win32/netid/netid_varargs_shim.c until 2026-12-21). Stable Rust cannot `va_start`;
//! the thunk lays the argument list out contiguously, so fixed argument i is `a.get(i)` and
//! `a.va(n)` is the `va_list` after n fixed ones. The body takes a POINTER to that list, as
//! it took the shim's `&args`.
#![cfg(target_os = "windows")]
#![allow(non_snake_case, clippy::missing_safety_doc)]

use core::ffi::c_void;
use varargs_rust::va_entry;

use crate::netid::netid::netid_FormatMessageBox_body;

// int WINAPIV FormatMessageBox(HWND hDlg, UINT uType, DWORD dwMessage, ...)
va_entry!(FormatMessageBox => |a| -> i32 {
    let mut va = a.va(3);
    netid_FormatMessageBox_body(a.get(0) as _, a.get(1) as _, a.get(2) as _, &mut va as *mut _ as *mut c_void)
});
