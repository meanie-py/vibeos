use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn WNetLogoffA(lpProvider: LPCSTR, hwndOwner: HWND) -> DWORD {
    SetLastError(WN_NO_NETWORK);
    WN_NO_NETWORK
}

#[no_mangle]
pub unsafe extern "system" fn WNetLogoffW(lpProvider: LPCWSTR, hwndOwner: HWND) -> DWORD {
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetLogonA(lpProvider: LPCSTR, hwndOwner: HWND) -> DWORD {
    ERR!(WN_NO_NETWORK);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetLogonW(lpProvider: LPCWSTR, hwndOwner: HWND) -> DWORD {
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetVerifyPasswordA(lpszPassword: LPCSTR, pfMatch: *mut BOOL) -> DWORD {
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn WNetVerifyPasswordW(lpszPassword: LPCWSTR, pfMatch: *mut BOOL) -> DWORD {
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}
