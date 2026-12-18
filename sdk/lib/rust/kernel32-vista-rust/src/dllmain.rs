//! kernel32_vista.dll's entry point (dll/win32/kernel32/kernel32_vista/DllMain.c).
//!
//! Behind the `dllmain` feature, which only kernel32_vista.dll's link turns on: this crate
//! also links into kernel32.dll, whose own DllMain is kernel32-rust's, so an unconditional
//! `#[no_mangle] DllMain` here would collide there.

use crate::common::*;

extern "system" {
    // kernel32.dll's export; kernel32_vista.dll imports kernel32.
    fn DisableThreadLibraryCalls(hLibModule: HMODULE) -> BOOL;
}

/// The cell links with `entry = DllMain` (`_DllMain@12` on i386), so this is the image's
/// entry point. The C: "For now, there isn't much to do".
#[no_mangle]
pub unsafe extern "system" fn DllMain(hDll: HANDLE, dwReason: DWORD, _lpReserved: LPVOID) -> BOOL {
    if dwReason == DLL_PROCESS_ATTACH {
        DisableThreadLibraryCalls(hDll as HMODULE);
    }
    TRUE as BOOL
}
