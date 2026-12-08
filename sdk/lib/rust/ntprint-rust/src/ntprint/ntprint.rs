use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct monitorinfo_t {
    pub mi2: LPMONITOR_INFO_2W,
    pub installed: DWORD,
}

pub type Pmonitorinfo_t = *mut monitorinfo_t;
#[no_mangle]
pub unsafe extern "system" fn DllMain(
    mut hinstDLL: HINSTANCE,
    mut fdwReason: DWORD,
    mut lpvReserved: LPVOID,
) -> BOOL {
    WINE_TRACE!("(%p, %d, %p)\n", hinstDLL, fdwReason, lpvReserved);
    match fdwReason {
        // `case DLL_WINE_PREATTACH:` is inside `#ifndef __REACTOS__` in the C, so it is not
        // compiled here (and the constant is Wine's, defined nowhere in the ReactOS SDK).
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
        }
        _ => {}
    }
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn PSetupCreateMonitorInfo(unknown1: DWORD, server: *mut WCHAR) -> HANDLE {
    let mut mi: *mut monitorinfo_t = core::ptr::null_mut();
    let mut needed: DWORD = 0;
    let mut res: DWORD = 0;

    mi = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<monitorinfo_t>() as SIZE_T) as *mut monitorinfo_t;
    if mi.is_null() {
        /* FIXME: SetLastError() needed? */
        return core::ptr::null_mut();
    }

    /* Get the needed size for all Monitors */
    res = EnumMonitorsW(server as LPWSTR, 2, core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(needed), core::ptr::addr_of_mut!((*mi).installed)) as DWORD;
    if res == 0 && (GetLastError() == ERROR_INSUFFICIENT_BUFFER) {
        (*mi).mi2 = HeapAlloc(GetProcessHeap(), 0, needed as SIZE_T) as LPMONITOR_INFO_2W;
        res = EnumMonitorsW(server as LPWSTR, 2, (*mi).mi2 as LPBYTE, needed, core::ptr::addr_of_mut!(needed), core::ptr::addr_of_mut!((*mi).installed)) as DWORD;
    }

    if res == 0 {
        HeapFree(GetProcessHeap(), 0, mi as PVOID);
        return core::ptr::null_mut();
    }

    return mi as HANDLE;
}

#[no_mangle]
pub unsafe extern "system" fn PSetupDestroyMonitorInfo(monitorinfo: HANDLE) {
    let mut mi: *mut monitorinfo_t = monitorinfo as *mut monitorinfo_t;
    WINE_TRACE!("(%p)\n", mi);
    if !mi.is_null() {
        if (*mi).installed != 0 {
            HeapFree(GetProcessHeap(), 0 as DWORD, (*mi).mi2 as PVOID);
        }
        HeapFree(GetProcessHeap(), 0 as DWORD, mi as PVOID);
    }
}

#[no_mangle]
pub unsafe extern "system" fn PSetupEnumMonitor(
    monitorinfo: HANDLE,
    index: DWORD,
    buffer: LPWSTR,
    psize: LPDWORD,
) -> BOOL {
    let mi: *mut monitorinfo_t = monitorinfo as *mut monitorinfo_t;
    let mut nameW: LPWSTR;
    let mut len: DWORD;

    TRACE!(
        "(%p, %u, %p, %p) => %d\n",
        mi,
        index,
        buffer,
        psize,
        if !psize.is_null() { *psize } else { 0 as DWORD }
    );

    if index < (*mi).installed {
        nameW = (*(*mi).mi2.add(index as usize)).pName;
        len = (lstrlenW(nameW as LPCWSTR) + 1) as DWORD;
        if len <= *psize {
            memcpy(
                buffer as *mut core::ffi::c_void,
                nameW as *const core::ffi::c_void,
                (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            TRACE!("#%u: %s\n", index, debugstr_w(buffer as *const WCHAR));
            return TRUE as BOOL;
        }
        *psize = len;
        SetLastError((ERROR_INSUFFICIENT_BUFFER) as DWORD);
        return FALSE as BOOL;
    }
    SetLastError((ERROR_NO_MORE_ITEMS) as DWORD);
    return FALSE as BOOL;
}
