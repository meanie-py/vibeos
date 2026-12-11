use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn MultinetGetConnectionPerformanceA(
    lpNetResource: LPNETRESOURCEA,
    lpNetConnectInfoStruct: LPNETCONNECTINFOSTRUCT,
) -> DWORD {
    FIXME!("(%p, %p): stub\n", lpNetResource, lpNetConnectInfoStruct);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn MultinetGetConnectionPerformanceW(
    lpNetResource: LPNETRESOURCEW,
    lpNetConnectInfoStruct: LPNETCONNECTINFOSTRUCT,
) -> DWORD {
    FIXME!("(%p, %p): stub\n", lpNetResource, lpNetConnectInfoStruct);
    SetLastError(WN_NO_NETWORK);
    return WN_NO_NETWORK;
}

#[no_mangle]
pub unsafe extern "system" fn MultinetGetErrorTextA(x: DWORD, y: DWORD, z: DWORD) -> DWORD {
    FIXME!("(%x, %x, %x): stub\n", x, y, z);
    0
}

#[no_mangle]
pub unsafe extern "system" fn MultinetGetErrorTextW(x: DWORD, y: DWORD, z: DWORD) -> DWORD {
    FIXME!("(%x, %x, %x ): stub\n", x, y, z);
    0
}
