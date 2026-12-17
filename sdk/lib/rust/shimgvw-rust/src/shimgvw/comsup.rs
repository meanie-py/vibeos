use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut LockCount: LONG = 0;

#[no_mangle]
pub static mut ObjectCount: LONG = 0;

// Note: `INITGUID` is a bare define with no value and is omitted.
#[no_mangle]
pub unsafe extern "C" fn DllInitServer() {
    ObjectCount = 0 as LONG;
    LockCount = 0 as LONG;
}

// rpcproxy.h (not in the island), the non-USE_NEW_WINE_REGISTER_RESOURCES form shimgvw
// compiles against: cdecl, taking the module. Defined by the `wine` static lib it links.
unsafe extern "C" {
    fn __wine_register_resources(module: HMODULE) -> HRESULT;
    fn __wine_unregister_resources(module: HMODULE) -> HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    return __wine_register_resources(g_hInstance as HMODULE);
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    return __wine_unregister_resources(g_hInstance as HMODULE);
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    if (ObjectCount != 0) || (LockCount != 0) {
        return S_FALSE;
    } else {
        return S_OK;
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: *const CLSID, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let mut hr: HRESULT;

    /* There are no classes to export, so always return CLASS_E_CLASSNOTAVAILABLE*/
    *ppv = core::ptr::null_mut();
    hr = CLASS_E_CLASSNOTAVAILABLE;

    return hr;
}
