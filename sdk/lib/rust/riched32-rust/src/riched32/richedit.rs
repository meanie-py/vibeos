use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RICHEDIT_CLASS10A: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"RICHEDIT\0") };

// WINE_DEFAULT_DEBUG_CHANNEL(richedit): default debug channel name for DPRINT macros.

// extern LRESULT WINAPI RichEdit10ANSIWndProc(HWND, UINT, WPARAM, LPARAM):
// prototype omitted here; it belongs in the caller's extern block.

unsafe extern "C" fn RICHED32_Register() -> BOOL {
    let mut wndClass: WNDCLASSA = core::mem::zeroed();

    ZeroMemory!(
        core::ptr::addr_of_mut!(wndClass) as *mut core::ffi::c_void,
        core::mem::size_of::<WNDCLASSA>() as SIZE_T,
    );
    wndClass.style = (CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW | CS_GLOBALCLASS) as UINT;
    wndClass.lpfnWndProc =
        Some(RichEdit10ANSIWndProc);
    wndClass.cbClsExtra = 0 as ::core::ffi::c_int;
    wndClass.cbWndExtra = core::mem::size_of::<*mut core::ffi::c_void>() as ::core::ffi::c_int;
    wndClass.hCursor = LoadCursorA(
        0 as HINSTANCE,
        (IDC_ARROW as WORD as ULONG_PTR as LPSTR) as LPCSTR,
    );
    wndClass.hbrBackground = (COLOR_WINDOW + 1) as HBRUSH;
    wndClass.lpszClassName = RICHEDIT_CLASS10A.as_ptr() as LPCSTR; /* WC_RICHED32A; */

    RegisterClassA(core::ptr::addr_of_mut!(wndClass));

    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    TRACE!("\n");
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
            return RICHED32_Register();
        }
        DLL_PROCESS_DETACH => {
            if lpvReserved.is_null() {
                UnregisterClassA((RICHEDIT_CLASS10A).as_ptr(), core::ptr::null_mut());
            }
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetVersion(pdvi: *mut DLLVERSIONINFO) -> HRESULT {
    TRACE!("\n");
    if (*pdvi).cbSize as usize != core::mem::size_of::<DLLVERSIONINFO>() {
        return E_INVALIDARG;
    }

    (*pdvi).dwMajorVersion = 4;
    (*pdvi).dwMinorVersion = 0;
    (*pdvi).dwBuildNumber = 0;
    (*pdvi).dwPlatformID = 0;

    return S_OK;
}
