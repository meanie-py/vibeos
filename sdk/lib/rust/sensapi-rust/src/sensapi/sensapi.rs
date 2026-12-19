use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn IsDestinationReachableA(
    lpszDestination: LPCSTR,
    lpQOCInfo: LPQOCINFO,
) -> BOOL {
    FIXME!("%s,%p\n", lpszDestination, lpQOCInfo);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn IsDestinationReachableW(
    lpszDestination: LPCWSTR,
    lpQOCInfo: LPQOCINFO,
) -> BOOL {
    FIXME!("%s,%p\n", debugstr_w(lpszDestination), lpQOCInfo);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn IsNetworkAlive(mut lpdwFlags: LPDWORD) -> BOOL {
    WINE_TRACE!("yes, using LAN type network.\n");
    if !lpdwFlags.is_null() {
        *lpdwFlags = NETWORK_ALIVE_LAN as DWORD;
    }
    return (TRUE) as BOOL;
}
