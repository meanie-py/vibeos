//! The few Win32 types and imports libwine uses. Declared here rather than through a bindgen
//! island: the surface is a dozen names.

pub use core::ffi::{c_char, c_int, c_long, c_void};

pub type BOOL = i32;
pub type DWORD = u32;
pub type ULONG = u32;
pub type HRESULT = i32;
pub type NTSTATUS = i32;
pub type WCHAR = u16;
pub type HANDLE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HRSRC = *mut c_void;
pub type HGLOBAL = *mut c_void;
pub type HLOCAL = *mut c_void;
pub type LONG_PTR = isize;
/// A C `va_list`: `char *` on i386, amd64 and arm64 Windows alike.
pub type va_list = *mut c_char;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;
pub const S_OK: HRESULT = 0;
pub const E_OUTOFMEMORY: HRESULT = 0x8007_000Eu32 as i32;
pub const E_NOINTERFACE: HRESULT = 0x8000_4002u32 as i32;
pub const MAX_PATH: usize = 260;
pub const CP_ACP: u32 = 0;
pub const CP_UTF8: u32 = 65001;
pub const HEAP_ZERO_MEMORY: ULONG = 0x8;
pub const LMEM_MOVEABLE: u32 = 0x2;

#[repr(C)]
pub struct UNICODE_STRING {
    pub Length: u16,
    pub MaximumLength: u16,
    pub Buffer: *mut WCHAR,
}

extern "system" {
    pub fn GetLastError() -> DWORD;
    pub fn SetLastError(dwErrCode: DWORD);
    pub fn GetEnvironmentVariableA(lpName: *const c_char, lpBuffer: *mut c_char, nSize: DWORD) -> DWORD;
    pub fn GetEnvironmentVariableW(lpName: *const WCHAR, lpBuffer: *mut WCHAR, nSize: DWORD) -> DWORD;
    pub fn GetCurrentProcessId() -> DWORD;
    pub fn GetCurrentThreadId() -> DWORD;
    pub fn LocalAlloc(uFlags: u32, uBytes: usize) -> HLOCAL;
    pub fn LocalReAlloc(hMem: HLOCAL, uBytes: usize, uFlags: u32) -> HLOCAL;
    pub fn LocalFree(hMem: HLOCAL) -> HLOCAL;
    pub fn GetProcessHeap() -> HANDLE;
    pub fn HeapAlloc(hHeap: HANDLE, dwFlags: DWORD, dwBytes: usize) -> *mut c_void;
    pub fn HeapFree(hHeap: HANDLE, dwFlags: DWORD, lpMem: *mut c_void) -> BOOL;
    pub fn MultiByteToWideChar(
        CodePage: u32,
        dwFlags: DWORD,
        lpMultiByteStr: *const c_char,
        cbMultiByte: c_int,
        lpWideCharStr: *mut WCHAR,
        cchWideChar: c_int,
    ) -> c_int;
    pub fn LoadLibraryA(lpLibFileName: *const c_char) -> HMODULE;
    pub fn LoadLibraryW(lpLibFileName: *const WCHAR) -> HMODULE;
    pub fn FreeLibrary(hLibModule: HMODULE) -> BOOL;
    pub fn GetProcAddress(hModule: HMODULE, lpProcName: *const c_char) -> *mut c_void;
    pub fn GetModuleFileNameW(hModule: HMODULE, lpFilename: *mut WCHAR, nSize: DWORD) -> DWORD;
    pub fn FindResourceW(hModule: HMODULE, lpName: *const WCHAR, lpType: *const WCHAR) -> HRSRC;
    pub fn LoadResource(hModule: HMODULE, hResInfo: HRSRC) -> HGLOBAL;
    pub fn SizeofResource(hModule: HMODULE, hResInfo: HRSRC) -> DWORD;
    pub fn EnumResourceNamesW(
        hModule: HMODULE,
        lpType: *const WCHAR,
        lpEnumFunc: unsafe extern "system" fn(HMODULE, *const WCHAR, *mut WCHAR, LONG_PTR) -> BOOL,
        lParam: LONG_PTR,
    ) -> BOOL;

    // ntdll
    pub fn RtlAllocateHeap(HeapHandle: HANDLE, Flags: ULONG, Size: usize) -> *mut c_void;
    pub fn RtlFreeHeap(HeapHandle: HANDLE, Flags: ULONG, BaseAddress: *mut c_void) -> u8;
    pub fn RtlNtStatusToDosError(Status: NTSTATUS) -> ULONG;
    pub fn RtlDosPathNameToNtPathName_U_WithStatus(
        DosName: *const WCHAR,
        NtName: *mut UNICODE_STRING,
        PartName: *mut *mut WCHAR,
        RelativeName: *mut c_void,
    ) -> NTSTATUS;
    pub fn vDbgPrintExWithPrefix(
        Prefix: *const c_char,
        ComponentId: ULONG,
        Level: ULONG,
        Format: *const c_char,
        ap: va_list,
    ) -> ULONG;
}

extern "C" {
    // msvcrt
    pub fn _vsnprintf(buffer: *mut c_char, count: usize, format: *const c_char, argptr: va_list) -> c_int;
    pub fn strlen(s: *const c_char) -> usize;
}

/// The length of a NUL-terminated byte string.
pub unsafe fn cstr_bytes<'a>(s: *const c_char) -> &'a [u8] {
    core::slice::from_raw_parts(s.cast::<u8>(), strlen(s))
}
