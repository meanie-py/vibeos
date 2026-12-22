//! util.c's C-variadic ISC log helpers, as varargs-rust `va_entry!` thunks over their Rust `_v`
//! twins in dhcp/util.rs (base/services/dhcpcsvc/rust_varargs_shim.c until 2026-12-21).
//! Stable Rust cannot `va_start`; the thunk lays the argument list out contiguously, so fixed
//! argument i is `a.get(i)` and `a.va(n)` is the `va_list` after n fixed ones. Each `_v`
//! takes that `va_list` BY VALUE, as the shim passed it (`(void *)ap`).
#![cfg(target_os = "windows")]
#![allow(non_snake_case, clippy::missing_safety_doc)]

use varargs_rust::va_entry;

use crate::dhcp::util::{debug_v, error_v, note_v, warn_v, warning_v};

// int note(const char *format, ...)
va_entry!(note => |a| -> i32 { note_v(a.get(0) as _, a.va(1) as _) });
// int warn(const char *format, ...)
va_entry!(warn => |a| -> i32 { warn_v(a.get(0) as _, a.va(1) as _) });
// int warning(const char *format, ...)
va_entry!(warning => |a| -> i32 { warning_v(a.get(0) as _, a.va(1) as _) });
// int debug(const char *format, ...)
va_entry!(debug => |a| -> i32 { debug_v(a.get(0) as _, a.va(1) as _) });
// void error(const char *format, ...)
va_entry!(error => |a| -> () { error_v(a.get(0) as _, a.va(1) as _) });
