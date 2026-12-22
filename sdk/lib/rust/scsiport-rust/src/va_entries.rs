//! scsiport's two C-variadic exports, as varargs-rust `va_entry!` thunks over their Rust `_v`
//! twins in scsiport.rs (drivers/storage/port/scsiport/rust_varargs_shim.c until
//! 2026-12-21). Stable Rust cannot `va_start`; the thunk lays the argument list out
//! contiguously, so fixed argument i is `a.get(i)` and `a.va(n)` is the `va_list` after n
//! fixed ones. ScsiDebugPrint_v takes that `va_list` BY VALUE and ScsiPortNotification_v a
//! POINTER to it, each as the shim passed it.
#![cfg(target_os = "windows")]
#![allow(non_snake_case, clippy::missing_safety_doc)]

use core::ffi::c_void;
use varargs_rust::va_entry;

use crate::scsiport::{ScsiDebugPrint_v, ScsiPortNotification_v};

// void __cdecl ScsiDebugPrint(ULONG DebugPrintLevel, const char *DebugMessage, ...)
va_entry!(ScsiDebugPrint => |a| -> () { ScsiDebugPrint_v(a.get(0) as _, a.get(1) as _, a.va(2) as _) });
// void __cdecl ScsiPortNotification(SCSI_NOTIFICATION_TYPE NotificationType, PVOID HwDeviceExtension, ...)
va_entry!(ScsiPortNotification => |a| -> () {
    let mut va = a.va(2);
    ScsiPortNotification_v(a.get(0) as _, a.get(1) as _, &mut va as *mut _ as *mut c_void)
});
