use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    dwReason: DWORD,
    lpvReserved: LPVOID,
) -> INT {
    UNREFERENCED_PARAMETER!(hinstDLL);
    UNREFERENCED_PARAMETER!(dwReason);
    UNREFERENCED_PARAMETER!(lpvReserved);

    return (TRUE) as INT;
}
