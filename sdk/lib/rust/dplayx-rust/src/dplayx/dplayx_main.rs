use crate::dplayx::dplayx_global::DPLAYX_ConstructData;
use crate::dplayx::dplayx_global::DPLAYX_DestructData;
use crate::dplayx::dplay::DP_FreeConnections;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut gdwDPlaySPRefCount: DWORD = 0 as DWORD;
#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    fdwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    WINE_TRACE!("(%p,%ld,%p)\n", hinstDLL, fdwReason, lpvReserved);

    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
            /* First instance perform construction of global processor data */
            return DPLAYX_ConstructData();
        }
        DLL_PROCESS_DETACH => {
            DP_FreeConnections();
            /* Last instance performs destruction of global processor data */
            return DPLAYX_DestructData();
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}
