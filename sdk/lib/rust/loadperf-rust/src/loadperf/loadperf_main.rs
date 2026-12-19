use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn strdupAW(str: *const ::core::ffi::c_char) -> *mut WCHAR {
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    if !str.is_null() {
        let mut len: INT = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            str as LPCSTR,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        ) as INT;
        ret = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as *mut WCHAR;
        if ret.is_null() {
            return ::core::ptr::null_mut::<WCHAR>();
        }
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            str as LPCSTR,
            -(1 as ::core::ffi::c_int),
            ret as LPWSTR,
            len as ::core::ffi::c_int,
        );
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InstallPerfDllA(computer: LPCSTR, ini: LPCSTR, flags: ULONG_PTR) -> DWORD {
    let mut ret: DWORD = 0;
    let mut computerW: LPWSTR = core::ptr::null_mut();
    let mut iniW: LPWSTR = core::ptr::null_mut();

    if !computer.is_null() {
        computerW = strdupAW(computer) as LPWSTR;
        if computerW.is_null() {
            return ERROR_OUTOFMEMORY as DWORD;
        }
    }
    if !ini.is_null() {
        iniW = strdupAW(ini) as LPWSTR;
        if iniW.is_null() {
            HeapFree(GetProcessHeap(), 0 as DWORD, computerW as PVOID);
            return ERROR_OUTOFMEMORY as DWORD;
        }
    }

    ret = InstallPerfDllW(computerW as LPCWSTR, iniW as LPCWSTR, flags);

    HeapFree(GetProcessHeap(), 0 as DWORD, computerW as PVOID);
    HeapFree(GetProcessHeap(), 0 as DWORD, iniW as PVOID);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InstallPerfDllW(
    computer: LPCWSTR,
    ini: LPCWSTR,
    flags: ULONG_PTR,
) -> DWORD {
    FIXME!("(%s, %s, %Ix)\n", debugstr_w(computer), debugstr_w(ini), flags);
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn LoadPerfCounterTextStringsA(cmdline: LPCSTR, quiet: BOOL) -> DWORD {
    let mut ret: DWORD;
    let mut cmdlineW: LPWSTR = core::ptr::null_mut();

    if !cmdline.is_null() {
        cmdlineW = strdupAW(cmdline as *const i8) as LPWSTR;
        if cmdlineW.is_null() {
            return ERROR_OUTOFMEMORY as DWORD;
        }
    }

    ret = LoadPerfCounterTextStringsW(cmdlineW as LPCWSTR, quiet);

    HeapFree(GetProcessHeap(), 0 as DWORD, cmdlineW as PVOID);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn LoadPerfCounterTextStringsW(
    cmdline: LPCWSTR,
    quiet: BOOL,
) -> DWORD {
    FIXME!("(%s, %d): stub\n", debugstr_w(cmdline), quiet);
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn UnloadPerfCounterTextStringsA(
    cmdline: LPCSTR,
    quiet: BOOL,
) -> DWORD {
    let mut ret: DWORD;
    let mut cmdlineW: LPWSTR = core::ptr::null_mut();

    if !cmdline.is_null() {
        cmdlineW = strdupAW(cmdline as *const i8) as LPWSTR;
        if cmdlineW.is_null() {
            return ERROR_OUTOFMEMORY as DWORD;
        }
    }

    ret = UnloadPerfCounterTextStringsW(cmdlineW as LPCWSTR, quiet);

    HeapFree(GetProcessHeap(), 0 as DWORD, cmdlineW as LPVOID);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn UnloadPerfCounterTextStringsW(
    cmdline: LPCWSTR,
    quiet: BOOL,
) -> DWORD {
    FIXME!("(%s, %d): stub\n", debugstr_w(cmdline), quiet);
    ERROR_SUCCESS
}
