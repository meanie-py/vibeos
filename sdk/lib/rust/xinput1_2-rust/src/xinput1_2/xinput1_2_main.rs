use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn DllMain(mut inst: HINSTANCE, mut reason: DWORD, mut reserved: LPVOID) -> BOOL {
    match reason {
        // `case DLL_WINE_PREATTACH: return FALSE;` is `#ifndef __REACTOS__` in the C: not compiled.
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(inst as HMODULE);
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}
