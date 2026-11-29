//! shims.rs — union of FFI extern decls harvested from all modules (dedup by name),
//! glob-imported by every module. Local extern decls shadow these (no conflict).
#![allow(non_snake_case, dead_code)]
use crate::types::*;
use ntkrnl_sys::ddk::*;
use core::ffi::c_void;

// ---------------------------------------------------------------------------
// ONE declaration per symbol that several modules call (clashing_extern_declarations,
// 45 sites): each module used to carry its own extern copy, which silently shadows this
// glob-imported file, and the copies drifted. Symbols classpnp DEFINES are re-exported
// from the definer below, so every caller is type-checked against the real body;
// external ones are declared once here, typed from the header. Do not re-declare them
// in a module: the glob import of this file already provides them.
// ---------------------------------------------------------------------------
extern "C" {
    // drvtrace-shim (storswtr.h TracePrint(x) -> StorDebugPrint x); variadic at the call.
    pub fn TracePrint(Level: ULONG, Flags: ULONG, Format: *const i8, ...);
    // storswtr.h: void StorDebugPrint(int DebugPrintLevel, DEBUG_FLAGS DebugPrintFlags, PCCHAR, ...)
    pub fn StorDebugPrint(Level: i32, Flags: ULONG, Format: *const i8, ...);
    pub fn DbgPrintEx(ComponentId: ULONG, Level: ULONG, Format: *const i8, ...) -> ULONG;
}
extern "system" {
    // DueTime is a LARGE_INTEGER BY VALUE (ntifs.h); a copy here took a pointer.
    pub fn KeSetCoalescableTimer(Timer: *mut KTIMER, DueTime: LARGE_INTEGER, Period: ULONG, TolerableDelay: ULONG, Dpc: PKDPC) -> BOOLEAN;
    pub fn PoRegisterPowerSettingCallback(DeviceObject: PDEVICE_OBJECT, SettingGuid: *const GUID, Callback: PPOWER_SETTING_CALLBACK, Context: PVOID, Handle: *mut PVOID) -> NTSTATUS;
    pub fn PoUnregisterPowerSettingCallback(Handle: PVOID) -> NTSTATUS;
}
// ntkrnl-sys declares DbgPrint; re-exporting it keeps the two glob imports one item.
pub use ntkrnl_sys::driver_ddk::DbgPrint;
// ddk_shims defines it everywhere but i386 (see there).
#[cfg(not(target_arch = "x86"))]
pub use crate::ddk_shims::KeQueryTickCount;
#[cfg(target_arch = "x86")]
extern "system" {
    pub fn KeQueryTickCount(CurrentCount: *mut LARGE_INTEGER);
}
pub use crate::ddk_shims::{ClassAcquireRemoveLock, SrbAssignSrbFlags, SrbClearSrbFlags, SrbSetDataBuffer, SrbSetDataTransferLength, SrbSetOriginalRequest, SrbSetRequestAttribute, SrbSetSenseInfoBuffer, SrbSetSenseInfoBufferLength, SrbSetSrbFlags};
pub use crate::lock::{ClassCompleteRequest};
pub use crate::utils::{ClasspLogSystemEventWithDeviceNumber};

extern "C" {
    
    pub fn ClassFreeOrReuseSrb( fdo_extension: *mut FUNCTIONAL_DEVICE_EXTENSION, srb: *mut SCSI_REQUEST_BLOCK, );
    
    
    pub fn ClasspIsThinProvisioningError(srb: PSCSI_REQUEST_BLOCK) -> BOOLEAN;
    pub fn ClasspPerfIncrementSuccessfulIo( FdoExtension: PFUNCTIONAL_DEVICE_EXTENSION, );
    pub fn DbgGetScsiOpStr(srb: PVOID) -> PCCHAR;
    pub fn FREE_POOL(Ptr: PVOID);
    pub fn FREE_PORT_ALLOCATED_SENSE_BUFFER( fdo_extension: *mut FUNCTIONAL_DEVICE_EXTENSION, srb: *mut SCSI_REQUEST_BLOCK, );
    pub fn InterpretSenseInfoWithoutHistory( fdo: *mut DEVICE_OBJECT, irp: *mut IRP, srb: *mut SCSI_REQUEST_BLOCK, major_function: u8, control_code_or_zero: u32, retry_count: u32, status: *mut i32, retry_interval: *mut i64, ) -> u8;
    pub fn IoGetCurrentIrpStackLocation(Irp: PIRP) -> PIO_STACK_LOCATION;
    pub fn IoIsErrorUserInduced(status: i32) -> u8;
    pub fn IoMarkIrpPending(Irp: PIRP);
    pub fn PORT_ALLOCATED_SENSE( fdo_extension: *mut FUNCTIONAL_DEVICE_EXTENSION, srb: *mut SCSI_REQUEST_BLOCK, ) -> u8;
    pub fn REVERSE_BYTES(dest: *mut u32, src: *const u32);
    pub fn RetryRequest( fdo: *mut DEVICE_OBJECT, irp: *mut IRP, srb: *mut SCSI_REQUEST_BLOCK, associated: u8, time_delta_100ns: i64, );
    pub fn SRB_STATUS(status: u8) -> u8;
    
    
    
    pub fn SrbSetRequestTag(srb: PVOID, tag: ULONG);
    pub fn TEST_FLAG(Flags: ULONG, Flag: ULONG) -> BOOLEAN;
}

extern "system" {
    pub fn SrbSetCdbLength(srb: *mut core::ffi::c_void, length: u8);
    pub fn SrbSetTimeOutValue(srb: *mut core::ffi::c_void, timeout: u32);
}

#[cfg(any(target_arch="x86",target_arch="x86_64"))]
#[no_mangle] pub unsafe extern "C" fn __int2c() { core::arch::asm!("int 0x2c", options(nomem, nostack)); }
#[cfg(not(any(target_arch="x86",target_arch="x86_64")))]
#[no_mangle] pub unsafe extern "C" fn __int2c() { core::arch::asm!("brk #0", options(nomem, nostack)); }



// ---- ABI-corrected extern decls (CC matched to in-crate definition) ----
unsafe extern "system" {
    pub fn KeLowerIrql(OldIrql: KIRQL);
    pub fn KeRaiseIrql(NewIrql: KIRQL, OldIrql: *mut KIRQL);
}
extern "system" {
    pub fn ClassReleaseQueue(fdo: *mut DEVICE_OBJECT);
    pub fn ClassReleaseRemoveLock(DeviceObject: *mut DEVICE_OBJECT, Irp: *mut IRP);
    pub fn SrbGetCdb(srb: PVOID) -> PCDB;
}


// ---- export decls forced to stdcall (real kernel export CC) ----
extern "system" {
    pub fn IoFreeMdl(Mdl: PMDL);
    pub fn IoSetHardErrorOrVerifyDevice(Irp: PIRP, Fdo: PDEVICE_OBJECT);
    pub fn IoStartNextPacket(Fdo: PDEVICE_OBJECT, Cancellable: BOOLEAN);
}
