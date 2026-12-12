#![no_std]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(clippy::missing_safety_doc)]

//! drmk.sys -- drivers/wdm/audio/drm/drmk/stubs.cpp, hand-ported (seven stubs, no API spend).
//! crate-type=staticlib -> libdrmk_rust.a, linked into drmk.sys by drmk-cargo. The seven
//! drmk.spec exports are `@ stdcall`, so each is `extern "system"` (i386 `_Name@N`).
//!
//! Every C body is `UNIMPLEMENTED; return STATUS_UNSUCCESSFUL;`. The tree compiles with
//! DBG=1, where debug.h makes UNIMPLEMENTED a live
//! `DbgPrint("WARNING:  %s at %s:%d is UNIMPLEMENTED!\n", __FUNCTION__, __RELFILE__, __LINE__)`,
//! so the print is kept rather than made a no-op macro.

use core::ffi::c_void;
use ntkrnl_sys::base::ULONG;

pub mod stubs;

extern "C" {
    fn DbgPrint(Format: *const i8, ...) -> ULONG;
}

/// debug.h `UNIMPLEMENTED` under DBG: `__NOTICE(WARNING, "is UNIMPLEMENTED!\n")`.
/// A macro, never a fn: an out-of-line debug helper is an optimization barrier.
macro_rules! UNIMPLEMENTED {
    ($func:literal) => {
        DbgPrint(
            c"WARNING:  %s at %s:%d is UNIMPLEMENTED!\n".as_ptr(),
            concat!($func, "\0").as_ptr() as *const i8,
            concat!(file!(), "\0").as_ptr() as *const i8,
            line!() as i32,
        )
    };
}
use UNIMPLEMENTED;

type PVOID = *mut c_void;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
