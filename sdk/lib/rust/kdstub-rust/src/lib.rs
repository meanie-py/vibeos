//! kdstub-rust — `drivers/base/kdstub/kdstub.c`, the Kernel Debugger over Network extension
//! stub (MIT, Copyright 2022 Hervé Poussineau). The DLL's whole ABI is `kdstub.spec`'s
//! `@ stdcall KdInitializeLibrary(ptr ptr ptr)`; the C returns STATUS_NOT_IMPLEMENTED.

#![no_std]
#![allow(non_snake_case)]

use core::ffi::{c_char, c_void};

type NTSTATUS = i32;
const STATUS_NOT_IMPLEMENTED: NTSTATUS = 0xC000_0002u32 as i32;

/// `NTAPI` is stdcall on i386, so `extern "system"` gives the spec's `_KdInitializeLibrary@12`.
/// The pointer parameters are `PKDNET_EXTENSIBILITY_IMPORTS`, `PCHAR` and
/// `PDEBUG_DEVICE_DESCRIPTOR`; the stub reads none of them.
#[no_mangle]
pub unsafe extern "system" fn KdInitializeLibrary(
    _ImportTable: *mut c_void,
    _LoaderOptions: *mut c_char,
    _Device: *mut c_void,
) -> NTSTATUS {
    STATUS_NOT_IMPLEMENTED
}

// A standalone `#![no_std]` staticlib needs its own panic handler. kdstub.dll imports
// nothing, so it cannot reach panic-common's KeBugCheckEx/DbgPrint, and the body above has
// no panicking path anyway: halt in place.
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

// `core` emits `.eh_frame` refs to `rust_eh_personality`; panic = abort never unwinds.
#[unsafe(no_mangle)]
pub extern "C" fn rust_eh_personality() {}
