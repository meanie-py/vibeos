// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_9A3D90824BA6: [u16; 57] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0050,
    0x0043, 0x0048, 0x0065, 0x0061, 0x006C, 0x0074, 0x0068, 0x005C, 0x0045, 0x0072,
    0x0072, 0x006F, 0x0072, 0x0052, 0x0065, 0x0070, 0x006F, 0x0072, 0x0074, 0x0069,
    0x006E, 0x0067, 0x005C, 0x0045, 0x0078, 0x0063, 0x006C, 0x0075, 0x0073, 0x0069,
    0x006F, 0x006E, 0x004C, 0x0069, 0x0073, 0x0074, 0x0000,
];

use core::ffi::c_void;

extern "system" {
    fn MultiByteToWideChar(CodePage: UINT, dwFlags: DWORD, lpMultiByteStr: LPCSTR, cbMultiByte: i32, lpWideCharStr: LPWSTR, cchWideChar: i32) -> i32;
    fn GetProcessHeap() -> HANDLE;
    fn HeapAlloc(hHeap: HANDLE, dwFlags: DWORD, dwBytes: SIZE_T) -> LPVOID;
    fn HeapFree(hHeap: HANDLE, dwFlags: DWORD, lpMem: LPVOID) -> BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn AddERExcludedApplicationW(mut lpAppFileName: LPCWSTR) -> BOOL {
    TRACE!("(%s)\n", wine_dbgstr_w(lpAppFileName));
    let mut bslash: *mut WCHAR = core::ptr::null_mut();
    let mut value: DWORD = 1;
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut res: LONG = 0;

    bslash = wcsrchr(lpAppFileName, '\\' as u16) as *mut WCHAR;
    if !bslash.is_null() {
        lpAppFileName = bslash.offset(1) as LPCWSTR;
    }
    if *lpAppFileName == 0 {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    res = RegCreateKeyW(
        HKEY_LOCAL_MACHINE,
        RUSTCONV_WSTR_9A3D90824BA6.as_ptr(),
        &raw mut hkey,
    ) as LONG;
    if res == 0 {
        RegSetValueExW(
            hkey,
            lpAppFileName,
            0,
            REG_DWORD,
            core::ptr::addr_of_mut!(value) as LPBYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        );
        RegCloseKey(hkey);
    }

    return (res == 0) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn AddERExcludedApplicationA(lpAppFileName: LPCSTR) -> BOOL {
    TRACE!("(%s)\n", wine_dbgstr_a(lpAppFileName));
    let mut len: i32 = MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, lpAppFileName, -1, core::ptr::null_mut(), 0);
    let mut wstr: *mut WCHAR;
    let mut ret: BOOL;

    if len == 0 {
        return (FALSE) as BOOL;
    }
    wstr = HeapAlloc(GetProcessHeap(), 0 as DWORD, (core::mem::size_of::<WCHAR>() as SIZE_T).wrapping_mul(len as SIZE_T)) as *mut WCHAR;
    MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, lpAppFileName, -1, wstr as LPWSTR, len);
    ret = AddERExcludedApplicationW(wstr as LPCWSTR);
    HeapFree(GetProcessHeap(), 0 as DWORD, wstr as LPVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ReportFault(
    mut pep: LPEXCEPTION_POINTERS,
    mut dwOpt: DWORD,
) -> EFaultRepRetVal {
    FIXME!("%p 0x%lx stub\n", pep, dwOpt);
    return 0; // frrvOk
}
