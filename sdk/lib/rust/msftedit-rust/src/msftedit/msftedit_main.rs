// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_A5D19B228349: [u16; 13] = [
    0x0072u16, 0x0069, 0x0063, 0x0068, 0x0065, 0x0064, 0x0032, 0x0030, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];

use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DllMain(inst: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    static mut richedit: HMODULE = core::ptr::null_mut();

    match reason {
        DLL_PROCESS_ATTACH => {
            /* explicitly load riched20 since it creates the window classes at dll attach time */
            richedit = LoadLibraryW(RUSTCONV_WSTR_A5D19B228349.as_ptr()) as HMODULE;
            DisableThreadLibraryCalls(inst as HMODULE);
        }
        DLL_PROCESS_DETACH => {
            FreeLibrary(richedit);
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetVersion(info: *mut DLLVERSIONINFO) -> HRESULT {
    if (*info).cbSize as usize != core::mem::size_of::<DLLVERSIONINFO>() as usize {
        FIXME!("support DLLVERSIONINFO2\n");
    }

    /* this is what WINXP SP2 reports */
    (*info).dwMajorVersion = 41 as DWORD;
    (*info).dwMinorVersion = 15 as DWORD;
    (*info).dwBuildNumber = 1507 as DWORD;
    (*info).dwPlatformID = 1 as DWORD;
    return NOERROR;
}
