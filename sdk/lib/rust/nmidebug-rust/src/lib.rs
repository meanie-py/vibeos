//! nmidebug-rust: the NMI Debug Driver, from `drivers/base/nmidebug/nmidebug.c`. Produces
//! `nmidebug.sys`; the final link is driven by `nmidebug-cargo` (reactos-link
//! `ModuleKind::KernelDll`, entry = `DriverEntry`, no exports).
//!
//! It lets someone debugging a hung machine stop it with an NMI (a board's NMI button, a
//! service processor, QEMU's `inject-nmi`) and then let it run on.
//!
//! DIVERGES from the C. That callback edited the bytes of `KiBugCheckData[4]` and called their
//! address as a function, then claimed every NMI. The page is not executable, so on amd64 the
//! first NMI became bugcheck 0xFC or a hang; had the call returned, a hardware error would have
//! been claimed and lost. Here an NMI is claimed only when a debugger is there to take it. Otherwise the
//! kernel sees that nobody did, and reports it.

#![no_std]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use ntkrnl_sys::ddk::*;

const STATUS_SUCCESS: NTSTATUS = 0;

#[link(name = "ntoskrnl.exe", kind = "raw-dylib", modifiers = "+verbatim")]
extern "C" {
    static KdDebuggerEnabled: BOOLEAN;
    static KdDebuggerNotPresent: BOOLEAN;
}

extern "system" {
    fn KeRegisterNmiCallback(CallbackRoutine: PVOID, Context: PVOID) -> PVOID;
    fn DbgBreakPoint();
}

unsafe extern "system" fn NmiDbgCallback(_Context: PVOID, Handled: BOOLEAN) -> BOOLEAN {
    // Another callback knew what this NMI was for.
    if Handled != 0 {
        return 1;
    }

    // Both change at run time, as a debugger connects and leaves.
    let Enabled = core::ptr::read_volatile(&raw const KdDebuggerEnabled) != 0;
    let Absent = core::ptr::read_volatile(&raw const KdDebuggerNotPresent) != 0;
    if !Enabled || Absent {
        return 0;
    }

    DbgBreakPoint();
    1
}

#[no_mangle]
pub unsafe extern "system" fn DriverEntry(
    DriverObject: *mut _DRIVER_OBJECT,
    RegistryPath: *mut _UNICODE_STRING,
) -> NTSTATUS {
    // PAGED_CODE();
    let _ = (DriverObject, RegistryPath);

    // Register NMI callback.
    KeRegisterNmiCallback(NmiDbgCallback as *const () as PVOID, core::ptr::null_mut());

    // Return success.
    STATUS_SUCCESS
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}
