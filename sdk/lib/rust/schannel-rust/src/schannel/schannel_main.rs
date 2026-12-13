use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    if fdwReason == DLL_PROCESS_ATTACH as DWORD {
        DisableThreadLibraryCalls(hinstDLL as HMODULE);
        SECUR32_initSchannelSP();
    }
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SslEmptyCacheA(target: LPSTR, flags: DWORD) -> BOOL {
    FIXME!("%s %x\n", debugstr_a(target), flags);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SslEmptyCacheW(target: LPWSTR, flags: DWORD) -> BOOL {
    FIXME!("%s %x\n", debugstr_w(target), flags);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn schan_InitSecurityInterfaceW() -> PSecurityFunctionTableW {
    TRACE!("InitSecurityInterfaceW() called\n");
    return core::ptr::addr_of_mut!(schanTableW);
}

#[no_mangle]
pub unsafe extern "system" fn schan_InitSecurityInterfaceA() -> PSecurityFunctionTableA {
    TRACE!("InitSecurityInterfaceA() called\n");
    return core::ptr::addr_of_mut!(schanTableA);
}
