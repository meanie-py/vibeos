#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code)]
#![no_std]
//! Host stand-in for the ntkrnl_sys items kbdimage.rs names. Pool = libc; Zw* are never called
//! (the harness drives KbdBuildImage directly, not KbdLoadImage).
extern "C" {
    fn calloc(n: usize, s: usize) -> *mut core::ffi::c_void;
    fn malloc(n: usize) -> *mut core::ffi::c_void;
    fn free(p: *mut core::ffi::c_void);
    fn abort() -> !;
}
pub mod ddk {
    use core::ffi::c_void;
    pub type HANDLE = *mut c_void;
    #[repr(C)] #[derive(Copy, Clone)] pub struct LARGE_INTEGER { pub QuadPart: i64 }
    #[repr(C)] pub struct IO_STATUS_BLOCK { pub Status: i32, pub Information: usize }
    #[repr(C)] pub struct FILE_STANDARD_INFORMATION { pub AllocationSize: LARGE_INTEGER, pub EndOfFile: LARGE_INTEGER, pub NumberOfLinks: u32, pub DeletePending: u8, pub Directory: u8 }
    pub const _FILE_INFORMATION_CLASS_FileStandardInformation: i32 = 5;
    pub unsafe fn ExAllocatePoolWithTag(_t: i32, n: usize, _tag: u32) -> *mut c_void { super::malloc(n) }
    pub unsafe fn ExFreePoolWithTag(p: *mut c_void, _tag: u32) { super::free(p) }
    pub unsafe fn ZwQueryInformationFile(_h: HANDLE, _i: *mut IO_STATUS_BLOCK, _p: *mut c_void, _l: u32, _c: i32) -> i32 { super::abort() }
    pub unsafe fn ZwReadFile(_h: HANDLE, _e: HANDLE, _a: Option<unsafe extern "C" fn()>, _c: *mut c_void, _i: *mut IO_STATUS_BLOCK,
        _b: *mut c_void, _l: u32, _o: *mut LARGE_INTEGER, _k: *mut u32) -> i32 { super::abort() }
}
pub mod inline { pub mod mm {
    pub unsafe fn ExAllocatePoolZero(_t: i32, n: usize, _tag: u32) -> *mut core::ffi::c_void { super::super::calloc(1, n) }
} }
