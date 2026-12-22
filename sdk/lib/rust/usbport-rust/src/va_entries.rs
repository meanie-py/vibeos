//! usbport's C-variadic exports, as varargs-rust `va_entry!` thunks over their Rust `_v` twins
//! (drivers/usb/usbport/rust_varargs_shim.c until 2026-12-21). Stable Rust cannot `va_start`;
//! the thunk lays the argument list out contiguously, so fixed argument i is `a.get(i)` and
//! `a.va(n)` is the `va_list` after n fixed ones. Each twin takes a POINTER to that
//! `va_list`, as the shim passed `&ap`.
#![cfg(target_os = "windows")]
#![allow(non_snake_case, clippy::missing_safety_doc)]

use core::ffi::c_void;
use varargs_rust::va_entry;

va_entry!(RtlStringCbPrintfW => |a| -> i32 {
    let mut va = a.va(3);
    crate::glue::RtlStringCbPrintfW_v(a.get(0) as _, a.get(1) as _, a.get(2) as _, &mut va as *mut _ as *mut c_void) as _
});

va_entry!(RtlStringCbPrintfExW => |a| -> i32 {
    let mut va = a.va(6);
    crate::glue::RtlStringCbPrintfExW_v(a.get(0) as _, a.get(1) as _, a.get(2) as _, a.get(3) as _, a.get(4) as _, a.get(5) as _, &mut va as *mut _ as *mut c_void) as _
});

va_entry!(USBPORT_DbgPrint => |a| -> u32 {
    let mut va = a.va(3);
    crate::debug::USBPORT_DbgPrint_v(a.get(0) as _, a.get(1) as _, a.get(2) as _, &mut va as *mut _ as *mut c_void) as _
});
