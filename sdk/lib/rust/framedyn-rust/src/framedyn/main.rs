//! framedyn entry point (dll/win32/framedyn/main.c), hand-ported.

use crate::prelude::*;

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    fdwReason: DWORD,
    _lpvReserved: LPVOID,
) -> BOOL {
    if fdwReason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(hinstDLL);
    }
    TRUE as BOOL
}
