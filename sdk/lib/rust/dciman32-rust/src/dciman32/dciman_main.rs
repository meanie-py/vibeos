use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DCIOpenProvider() -> HDC {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn DCICloseProvider(hdc: HDC) {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return;
}

#[no_mangle]
pub unsafe extern "system" fn DCICreatePrimary(hdc: HDC, pDciSurfaceInfo: *mut LPDCISURFACEINFO) -> i32 {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return DCI_FAIL_UNSUPPORTED;
}
