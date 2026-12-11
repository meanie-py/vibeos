use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDll: HINSTANCE, dwReason: DWORD, reserved: LPVOID) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDll);
        }
        DLL_PROCESS_DETACH => {}
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RemapAndMoveUserA(
    pComputer: LPCSTR,
    dwFlags: DWORD,
    pCurrentUser: LPCSTR,
    pNewUser: LPCSTR,
) -> BOOL {
    // UNIMPLEMENTED;
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RemapAndMoveUserW(
    pComputer: LPCWSTR,
    dwFlags: DWORD,
    pCurrentUser: LPCWSTR,
    pNewUser: LPCWSTR,
) -> BOOL {
    // UNIMPLEMENTED;
    (FALSE as i32)
}
