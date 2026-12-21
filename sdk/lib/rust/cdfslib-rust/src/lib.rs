//! cdfslib -- Rust translation of sdk/lib/fslib/cdfslib/cdfslib.c (the C stays on disk,
//! out of the build). staticlib -> libcdfslib_rust.a, linked by the ucdfs and autochk cells.
//! Both entry points are NTAPI (stdcall on i386: `_CdfsFormat@28`, `_CdfsChkdsk@44`), the
//! signatures of fmifs.h's FORMATEX / CHKDSKEX callbacks into a filesystem library.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case)]

use core::ffi::c_void;

/// `BOOLEAN`: an unsigned char, `TRUE` 1.
type BOOLEAN = u8;
const FALSE: BOOLEAN = 0;
const TRUE: BOOLEAN = 1;
const STATUS_SUCCESS: u32 = 0;

/// `BOOLEAN NTAPI CdfsFormat(PUNICODE_STRING DriveRoot, PFMIFSCALLBACK Callback,
/// BOOLEAN QuickFormat, BOOLEAN BackwardCompatible, MEDIA_TYPE MediaType,
/// PUNICODE_STRING Label, ULONG ClusterSize)`: not possible for CDFS (ISO-9660).
#[no_mangle]
pub extern "system" fn CdfsFormat(
    _drive_root: *mut c_void,
    _callback: *mut c_void,
    _quick_format: BOOLEAN,
    _backward_compatible: BOOLEAN,
    _media_type: i32,
    _label: *mut c_void,
    _cluster_size: u32,
) -> BOOLEAN {
    FALSE
}

/// `BOOLEAN NTAPI CdfsChkdsk(PUNICODE_STRING DriveRoot, PFMIFSCALLBACK Callback,
/// BOOLEAN FixErrors, BOOLEAN Verbose, BOOLEAN CheckOnlyIfDirty, BOOLEAN ScanDrive,
/// PVOID, PVOID, PVOID, PVOID, PULONG ExitStatus)`: nothing to check; reports success.
///
/// # Safety
/// `exit_status` must be null or valid for a ULONG write.
#[no_mangle]
pub unsafe extern "system" fn CdfsChkdsk(
    _drive_root: *mut c_void,
    _callback: *mut c_void,
    _fix_errors: BOOLEAN,
    _verbose: BOOLEAN,
    _check_only_if_dirty: BOOLEAN,
    _scan_drive: BOOLEAN,
    _unknown1: *mut c_void,
    _unknown2: *mut c_void,
    _unknown3: *mut c_void,
    _unknown4: *mut c_void,
    exit_status: *mut u32,
) -> BOOLEAN {
    win32macros_rust::UNIMPLEMENTED!();
    // The C writes through it unchecked; ExitStatus is an out-parameter a caller with no use
    // for it may pass as NULL, so a null one is skipped rather than faulted on.
    if !exit_status.is_null() {
        *exit_status = STATUS_SUCCESS;
    }
    TRUE
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}
