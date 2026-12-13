use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(mscms): debug channel declaration, handled by the crate's DPRINT/TRACE macros.
// #ifdef HAVE_LCMS2 static lcms_error_handler: a function definition, not emitted in the preamble.

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinst: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    TRACE!("(%p, %d, %p)\n", hinst, reason, reserved);

    match reason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinst);
            // HAVE_LCMS2 is undefined: the C builds only the ERR arm (no cmsSetLogErrorHandler).
            ERR!("No support for liblcms2, expect problems\n");
        }
        // The C's DETACH arm is `if (reserved) break;` then free_handle_tables() under
        // HAVE_LCMS2 only: nothing is built.
        DLL_PROCESS_DETACH => {}
        _ => {}
    }
    (TRUE as i32)
}
