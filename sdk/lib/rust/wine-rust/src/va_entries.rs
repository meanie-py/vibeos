//! libwine's four C-variadic entry points, as varargs-rust `va_entry!` thunks over their
//! `libwine_dbg_v*` bodies in debug.rs (sdk/lib/libwine/rust_varargs_shim.c, and the `wine`,
//! `wine_dll_register` and `wine_dll_canunload` C libraries that compiled it, until
//! 2026-12-21). Stable Rust cannot `va_start`; the thunk lays the argument list out
//! contiguously, so fixed argument i is `a.get(i)` and `a.va(n)` is the `va_list` after n fixed
//! ones. The bodies take that `va_list` BY VALUE, as the shim passed it.
#![cfg(target_os = "windows")]
#![allow(non_snake_case, clippy::missing_safety_doc)]

use varargs_rust::va_entry;

use crate::debug::{libwine_dbg_vlog, libwine_dbg_vprintf, libwine_dbg_vsprintf};

// int wine_dbg_printf(const char *format, ...)
va_entry!(wine_dbg_printf => |a| -> i32 { libwine_dbg_vprintf(a.get(0) as _, a.va(1) as _) });
// const char *wine_dbg_sprintf(const char *format, ...)
va_entry!(wine_dbg_sprintf => |a| -> *const core::ffi::c_char {
    libwine_dbg_vsprintf(a.get(0) as _, a.va(1) as _)
});
// int wine_dbg_log(int cls, struct __wine_debug_channel *channel, const char *func,
//                  const char *format, ...): no file, line 0, as the C passed them.
va_entry!(wine_dbg_log => |a| -> i32 {
    libwine_dbg_vlog(a.get(0) as _, a.get(1) as _, core::ptr::null(), a.get(2) as _, 0, a.get(3) as _, a.va(4) as _)
});
// int ros_dbg_log(int cls, struct __wine_debug_channel *channel, const char *file,
//                 const char *func, const int line, const char *format, ...)
va_entry!(ros_dbg_log => |a| -> i32 {
    libwine_dbg_vlog(a.get(0) as _, a.get(1) as _, a.get(2) as _, a.get(3) as _, a.get(4) as _, a.get(5) as _, a.va(6) as _)
});
