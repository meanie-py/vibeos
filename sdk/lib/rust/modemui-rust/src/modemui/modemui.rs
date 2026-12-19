use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut hDllInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub unsafe extern "system" fn ModemCplDlgProc(
    hwndDlg: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    UNREFERENCED_PARAMETER!(lParam);
    UNREFERENCED_PARAMETER!(wParam);

    match uMsg {
        WM_INITDIALOG => {
        }
        _ => {}
    }

    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn ModemPropPagesProvider(
    hwndDlg: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    UNREFERENCED_PARAMETER!(lParam);
    UNREFERENCED_PARAMETER!(wParam);

    match uMsg {
        WM_INITDIALOG => {
        }
        _ => {}
    }

    return 0 as INT_PTR;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    dwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    if dwReason == DLL_PROCESS_ATTACH {
        hDllInstance = hinstDLL;
        DisableThreadLibraryCalls(hinstDLL);
    }

    return (TRUE) as BOOL;
}
