use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn NPGetConnection(
    lpLocalName: LPWSTR,
    lpRemoteName: LPWSTR,
    lpBufferSize: LPDWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPGetCaps(nIndex: DWORD) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPGetUser(
    lpName: LPWSTR,
    lpUserName: LPWSTR,
    lpBufferSize: LPDWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPAddConnection(
    lpNetResource: LPNETRESOURCE,
    lpPassword: LPWSTR,
    lpUserName: LPWSTR,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPCancelConnection(lpName: LPWSTR, fForce: BOOL) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPPropertyDialog(
    hwndParent: HWND,
    iButtonDlg: DWORD,
    nPropSel: DWORD,
    lpFileName: LPWSTR,
    nType: DWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPGetDirectoryType(
    lpName: LPWSTR,
    lpType: LPINT,
    bFlushCache: BOOL,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPDirectoryNotify(
    hwnd: HWND,
    lpDir: LPWSTR,
    dwOper: DWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPGetPropertyText(
    iButton: DWORD,
    nPropSel: DWORD,
    lpName: LPWSTR,
    lpButtonName: LPWSTR,
    nButtonNameLen: DWORD,
    nType: DWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPOpenEnum(
    dwScope: DWORD,
    dwType: DWORD,
    dwUsage: DWORD,
    lpNetResource: LPNETRESOURCE,
    lphEnum: LPHANDLE,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPEnumResource(
    hEnum: HANDLE,
    lpcCount: LPDWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPCloseEnum(hEnum: HANDLE) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPFormatNetworkName(
    lpRemoteName: LPWSTR,
    lpFormattedName: LPWSTR,
    lpnLength: LPDWORD,
    dwFlags: DWORD,
    dwAveCharPerLine: DWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPAddConnection3(
    hwndOwner: HWND,
    lpNetResource: LPNETRESOURCE,
    lpPassword: LPWSTR,
    lpUserName: LPWSTR,
    dwFlags: DWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPGetUniversalName(
    lpLocalPath: LPCWSTR,
    dwInfoLevel: DWORD,
    lpBuffer: LPVOID,
    lpBufferSize: LPDWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn NPGetResourceParent(
    lpNetResource: LPNETRESOURCE,
    lpBuffer: LPVOID,
    lpcbBuffer: LPDWORD,
) -> DWORD {
    // UNIMPLEMENTED;
    0
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    dwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH => {
            // break;
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}
