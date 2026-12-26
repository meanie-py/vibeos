//! What chkdsk.rs uses of vfatlib-rust's prelude, for a host that has no ntdll.
#![allow(non_camel_case_types, non_snake_case, dead_code)]
use core::ffi::{c_char, c_int, c_void};
pub type ULONG = u32;
pub type NTSTATUS = i32;
pub type BOOLEAN = u8;
pub type WCHAR = u16;
pub type PVOID = *mut c_void;
pub type PULONG = *mut u32;
pub type PCHAR = *mut c_char;
#[repr(C)]
pub struct _UNICODE_STRING {
    pub Length: u16,
    pub MaximumLength: u16,
    pub Buffer: *mut u16,
}
pub type PUNICODE_STRING = *mut _UNICODE_STRING;
pub type PFMIFSCALLBACK = Option<unsafe extern "system" fn(u32, ULONG, PVOID) -> BOOLEAN>;
pub const VOLUMEINUSE: u32 = 8;
pub const FSCHECK_LIST_FILES: i32 = 2;
pub const FSCHECK_VERBOSE: i32 = 4;
pub const FSCHECK_READ_WRITE: i32 = 0x10;
pub const STATUS_SUCCESS: NTSTATUS = 0;
pub const STATUS_DISK_CORRUPT_ERROR: NTSTATUS = 0xC000_0032_u32 as i32;
/// The vendored checker's; the size of its `long` is the host's.
#[repr(C)]
pub struct DOS_FS {
    pub nfats: c_int,
    pub fat_start: i64,
    pub fat_size: i64,
    pub fat_bits: u32,
    pub eff_fat_bits: u32,
    pub root_cluster: u32,
    pub root_start: i64,
    pub root_entries: u32,
    pub data_start: i64,
    pub cluster_size: u32,
    pub data_clusters: u32,
    pub fsinfo_start: i64,
    pub free_clusters: core::ffi::c_long,
    pub backupboot_start: i64,
    pub fat: *mut u8,
    pub cluster_owner: *mut c_void,
    pub label: *mut c_char,
}
pub type PBOOLEAN = *mut BOOLEAN;
pub const STATUS_ACCESS_DENIED: NTSTATUS = 0xC0000022_u32 as NTSTATUS;
extern "C" {
    pub fn file_unused();
    pub fn fix_bad(fs: *mut DOS_FS);
    pub fn fs_changed() -> c_int;
    pub fn fs_close(write: c_int) -> c_int;
    pub fn fs_dismount();
    pub fn fs_flush(state_byte: i32) -> NTSTATUS; // vendor/dosfstools/io.c
    pub fn fs_finish() -> NTSTATUS; // vendor/dosfstools/io.c
    pub fn fs_marked() -> i32; // vendor/dosfstools/io.c
    pub fn fs_forget(); // vendor/dosfstools/io.c
    pub fn fs_stop_writes(Stop: BOOLEAN) -> NTSTATUS; // vendor/dosfstools/io.c
    pub fn fs_read(pos: i64, size: i32, data: *mut core::ffi::c_void);
    pub fn fs_write(pos: i64, size: i32, data: *mut core::ffi::c_void);
    pub fn fs_safe(on: i32); // vendor/dosfstools/io.c
    pub fn fs_risky() -> i32; // vendor/dosfstools/io.c
    pub fn fs_changed_from(pos: i64) -> i32; // vendor/dosfstools/io.c
    pub fn fs_isdirty() -> BOOLEAN;
    pub fn fs_lock(LockVolume: BOOLEAN) -> NTSTATUS;
    pub fn fs_open(DriveRoot: PUNICODE_STRING, read_write: c_int) -> NTSTATUS;
    pub fn qfree(root: *mut PVOID);
    pub fn read_boot(fs: *mut DOS_FS);
    pub fn read_fat(fs: *mut DOS_FS);
    pub fn reclaim_file(fs: *mut DOS_FS);
    pub fn reclaim_free(fs: *mut DOS_FS);
    pub fn scan_root(fs: *mut DOS_FS) -> c_int;
    pub fn update_free(fs: *mut DOS_FS) -> u32;
    pub fn VfatPrint(Format: PCHAR, ...);
}

extern "C" {
    fn shim_guard(body: unsafe extern "C" fn(*mut c_void), context: *mut c_void) -> NTSTATUS;
}
pub unsafe fn run_guarded(
    body: unsafe extern "C" fn(*mut c_void),
    context: *mut c_void,
) -> NTSTATUS {
    shim_guard(body, context)
}
