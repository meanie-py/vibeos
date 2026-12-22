//! rtl's six C-variadic entry points, as varargs-rust `va_entry!` thunks over their va_list
//! workers in debug.rs and wine_debug.rs (sdk/lib/rtl/dbgprint_variadic.c until 2026-12-21).
//! librtl links into ntoskrnl AND ntdll, so these are the kernel's and user mode's DbgPrint.
//! Stable Rust cannot `va_start`; the thunk lays the argument list out contiguously, so fixed
//! argument i is `a.get(i)` and `a.va(n)` is the `va_list` after n fixed ones, passed BY
//! VALUE as the C passed `ap`.
#![cfg(target_os = "windows")]
#![allow(non_snake_case, clippy::missing_safety_doc)]

use ntkrnl_sys::base::*;
use varargs_rust::va_entry;

use crate::debug::vDbgPrintExWithPrefixInternal;
use crate::wine_debug::{rtldiag_ros_dbg_log_v, rtldiag_wine_dbg_printf_v, wine_dbg_vsprintf};

/// DPFLTR_ERROR_LEVEL (ndk/kdtypes.h); ComponentId -1 is "no component", as the C passed it.
const DPFLTR_ERROR_LEVEL: ULONG = 0;
const NO_COMPONENT: ULONG = !0;

// ULONG __cdecl DbgPrint(PCCH Format, ...)
va_entry!(DbgPrint => |a| -> ULONG {
    vDbgPrintExWithPrefixInternal(b"\0".as_ptr() as _, NO_COMPONENT, DPFLTR_ERROR_LEVEL, a.get(0) as _, a.va(1) as _, 1)
});
// ULONG __cdecl DbgPrintEx(ULONG ComponentId, ULONG Level, PCCH Format, ...)
va_entry!(DbgPrintEx => |a| -> ULONG {
    vDbgPrintExWithPrefixInternal(b"\0".as_ptr() as _, a.get(0) as _, a.get(1) as _, a.get(2) as _, a.va(3) as _, 1)
});
// ULONG __cdecl DbgPrintReturnControlC(PCCH Format, ...): no breakpoint on Ctrl-C.
va_entry!(DbgPrintReturnControlC => |a| -> ULONG {
    vDbgPrintExWithPrefixInternal(b"\0".as_ptr() as _, NO_COMPONENT, DPFLTR_ERROR_LEVEL, a.get(0) as _, a.va(1) as _, 0)
});
// const char * __cdecl wine_dbg_sprintf(const char *format, ...)
va_entry!(wine_dbg_sprintf => |a| -> *const core::ffi::c_char { wine_dbg_vsprintf(a.get(0) as _, a.va(1) as _) });
// int __cdecl wine_dbg_printf(const char *format, ...)
va_entry!(wine_dbg_printf => |a| -> core::ffi::c_int { rtldiag_wine_dbg_printf_v(a.get(0) as _, a.va(1) as _) });
// int __cdecl ros_dbg_log(enum __wine_debug_class cls, struct __wine_debug_channel *channel,
//                         const char *file, const char *func, const int line, const char *format, ...)
va_entry!(ros_dbg_log => |a| -> core::ffi::c_int {
    rtldiag_ros_dbg_log_v(a.get(0) as _, a.get(1) as _, a.get(2) as _, a.get(3) as _, a.get(4) as _, a.get(5) as _, a.va(6) as _)
});
