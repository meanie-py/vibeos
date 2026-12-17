use crate::prelude::*;
use core::ffi::c_void;

// C's `_tmain` is `wmain` here: filebrowser is a UNICODE module (CMake `UNICODE _UNICODE`),
// and crt0_w's wWinMain calls `wmain`. Exporting `main` left wWinMain undefined at link.
#[no_mangle]
pub unsafe extern "C" fn wmain(argc: ::core::ffi::c_int, argv: *mut *mut u16) -> ::core::ffi::c_int {
    let mut parseResults: EXPLORER_CMDLINE_PARSE_RESULTS = core::mem::zeroed::<EXPLORER_CMDLINE_PARSE_RESULTS>();

    if SHExplorerParseCmdLine(core::ptr::addr_of_mut!(parseResults)) != 0 {
        parseResults.dwFlags |= SH_EXPLORER_CMDLINE_FLAG_SEPARATE as DWORD;
        parseResults.nCmdShow = (SW_SHOWNORMAL as i32);
        return SHCreateFromDesktop(core::ptr::addr_of_mut!(parseResults)) as ::core::ffi::c_int;
    }

    if !parseResults.strPath.is_null() {
        SHFree(parseResults.strPath as LPVOID);
    }

    if !parseResults.pidlPath.is_null() {
        ILFree(parseResults.pidlPath as PIDLIST_RELATIVE);
    }

    if !parseResults.pidlRoot.is_null() {
        ILFree(parseResults.pidlRoot as PIDLIST_RELATIVE);
    }

    return 0;
}
