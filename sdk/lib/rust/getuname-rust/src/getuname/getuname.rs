// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_26F3EF6F710E: [u16; 10] = [0x0055u16, 0x006E, 0x0064, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0064, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub unsafe extern "system" fn GetUName(wCharCode: WORD, lpBuf: LPWSTR) -> i32 {
    let mut szDescription: [WCHAR; 256] = [0; 256];
    let mut res: i32 = LoadStringW(hInstance, wCharCode as u32, core::ptr::addr_of_mut!(szDescription) as LPWSTR, 256);
    if res != 0 {
        wcscpy(lpBuf, core::ptr::addr_of_mut!(szDescription) as *mut u16);
        return 0;
    } else {
        wcscpy(lpBuf, RUSTCONV_WSTR_26F3EF6F710E.as_ptr());
        return 0;
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    dwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    match dwReason {
        DLL_PROCESS_ATTACH => {
            hInstance = hinstDLL;
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}
