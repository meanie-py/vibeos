//! advapi32_vista.dll — Rust body. The C was DllMain.c plus advapi32's reg/reg.c compiled with
//! `_ADVAPI32_VISTA_`; the Rust compiles the same slice from its one source,
//! advapi32-rust/src/reg/reg_vista.rs, through `#[path]`, so this DLL keeps its own predefined
//! key cache (as the C's second copy of reg.c's statics did) and imports the rest of the
//! registry API from advapi32.dll (`externs`).
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(unused_unsafe, dead_code, unused_imports, unused_variables, unused_parens, unused_mut)]
#![allow(unused_assignments, static_mut_refs)]
#![allow(clippy::all)]

#[macro_use]
extern crate winedebug_rust;

// advapi32-rust's crate-root `wide!` (the shared prelude names it as `crate::wide!`).
#[macro_export]
macro_rules! wide {
    ($s:literal) => {{
        const B: &[u8] = $s.as_bytes();
        const N: usize = B.len() + 1;
        const W: [u16; N] = {
            let mut a = [0u16; N];
            let mut i = 0;
            while i < B.len() {
                a[i] = B[i] as u16;
                i += 1;
            }
            a
        };
        &W
    }};
}

/// advapi32-rust's prelude, shared verbatim: its `pub use crate::externs::*` lands on the
/// module below, so the slice's calls out of itself are advapi32.dll imports here.
#[path = "../../advapi32-rust/src/prelude.rs"]
pub mod prelude;

/// What reg_vista.rs calls outside the slice. In advapi32-rust these are its own Rust
/// definitions (re-exported by its externs.rs); here they are advapi32.dll imports, exactly
/// the C's `_ADVAPI32_VISTA_` build. Signatures copied from advapi32-rust/src/reg/reg.rs.
pub mod externs {
    use crate::prelude::*;
    use core::ffi::c_int;
    // kernel32, as advapi32-rust/src/externs.rs declares them (copied verbatim).
    extern "system" {
    pub fn ExpandEnvironmentStringsW(lpSrc: LPCWSTR, lpDst: LPWSTR, nSize: DWORD) -> DWORD;
    pub fn FindResourceW(hModule: HMODULE, lpName: LPCWSTR, lpType: LPCWSTR) -> HANDLE;
    pub fn FreeLibrary(hLibModule: HMODULE) -> BOOL;
    pub fn GetLastError() -> ULONG;
    pub fn GetProcessHeap() -> HANDLE;
    pub fn HeapAlloc(hHeap: HANDLE, dwFlags: DWORD, dwBytes: SIZE_T) -> PVOID;
    pub fn HeapFree(hHeap: HANDLE, dwFlags: DWORD, lpMem: PVOID) -> BOOL;
    pub fn LoadLibraryExW(lpLibFileName: LPCWSTR, hFile: HANDLE, dwFlags: DWORD) -> HMODULE;
    pub fn LoadResource(hModule: HMODULE, hResInfo: HANDLE) -> HANDLE;
    pub fn LockResource(hResData: HANDLE) -> LPVOID;
    pub fn WideCharToMultiByte( CodePage: UINT, dwFlags: DWORD, lpWideCharStr: LPCWSTR, cchWideChar: c_int, lpMultiByteStr: LPSTR, cbMultiByte: c_int, lpDefaultChar: LPCSTR, lpUsedDefaultChar: *mut BOOL, ) -> c_int;
    pub fn lstrcpynW(lpString1: LPWSTR, lpString2: LPCWSTR, iMaxLength: c_int) -> LPWSTR;
    pub fn lstrlenW(lpString: LPCWSTR) -> c_int;
    }
    pub use crate::reg_vista::{RegCleanup, RegInitialize};
    extern "system" {
        pub fn RegCloseKey(hKey: HKEY) -> LONG;
        pub fn RegCreateKeyExW(
            hKey: HKEY,
            lpSubKey: LPCWSTR,
            Reserved: DWORD,
            lpClass: LPWSTR,
            dwOptions: DWORD,
            samDesired: REGSAM,
            lpSecurityAttributes: LPSECURITY_ATTRIBUTES,
            phkResult: PHKEY,
            lpdwDisposition: LPDWORD,
        ) -> LONG;
        pub fn RegDeleteKeyW(hKey: HKEY, lpSubKey: LPCWSTR) -> LONG;
        pub fn RegDeleteValueW(hKey: HKEY, lpValueName: LPCWSTR) -> LONG;
        pub fn RegEnumKeyExW(hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, lpcbName: LPDWORD,
                             lpReserved: LPDWORD, lpClass: LPWSTR, lpcbClass: LPDWORD,
                             lpftLastWriteTime: PFILETIME) -> LONG;
        pub fn RegEnumValueW(hKey: HKEY, index: DWORD, value: LPWSTR, val_count: PDWORD,
                             reserved: PDWORD, type_: PDWORD, data: LPBYTE, count: PDWORD) -> LONG;
        pub fn RegOpenKeyExW(hKey: HKEY, lpSubKey: LPCWSTR, ulOptions: DWORD, samDesired: REGSAM,
                             phkResult: PHKEY) -> LONG;
        pub fn RegQueryInfoKeyW(hKey: HKEY, lpClass: LPWSTR, lpcClass: LPDWORD, lpReserved: LPDWORD,
                                lpcSubKeys: LPDWORD, lpcMaxSubKeyLen: LPDWORD, lpcMaxClassLen: LPDWORD,
                                lpcValues: LPDWORD, lpcMaxValueNameLen: LPDWORD, lpcMaxValueLen: LPDWORD,
                                lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME) -> LONG;
        pub fn RegQueryValueExW(hkeyorg: HKEY, name: LPCWSTR, reserved: LPDWORD, type_: LPDWORD,
                                data: LPBYTE, count: LPDWORD) -> LONG;
        pub fn RegSetValueExW(hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD,
                              lpData: *const BYTE, cbData: DWORD) -> LONG;
    }
}

#[path = "../../advapi32-rust/src/reg/reg_vista.rs"]
pub mod reg_vista;

/// DllMain.c, by hand: the C is these eight lines.
pub mod dllmain {
    use crate::prelude::*;
    extern "system" {
        fn DisableThreadLibraryCalls(hLibModule: HMODULE) -> BOOL;
    }
    #[no_mangle]
    pub unsafe extern "system" fn DllMain(hDll: HANDLE, dwReason: DWORD, lpReserved: LPVOID) -> BOOL {
        /* For now, there isn't much to do */
        if dwReason == DLL_PROCESS_ATTACH {
            DisableThreadLibraryCalls(hDll as HMODULE);
            if crate::reg_vista::RegInitialize() == 0 {
                return FALSE;
            }
        }
        TRUE
    }
}

// staticlib needs a panic handler + eh personality (no_std cohab); std supplies them under test.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}
