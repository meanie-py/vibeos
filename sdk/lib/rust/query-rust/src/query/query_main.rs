use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: REFCLSID,
    iid: REFIID,
    ppv: *mut LPVOID,
) -> HRESULT {
    FIXME!("%s %s %p\n", debugstr_guid(rclsid), debugstr_guid(iid), ppv);
    CLASS_E_CLASSNOTAVAILABLE
}

#[no_mangle]
pub unsafe extern "system" fn CIState(
    pwcsCat: *const WCHAR,
    pwcsMachine: *const WCHAR,
    pCiState: *mut CI_STATE,
) -> HRESULT {
    FIXME!("%s %s %p\n", debugstr_w(pwcsCat), debugstr_w(pwcsMachine), pCiState);
    (CI_E_NOT_RUNNING) as i32
}

#[no_mangle]
pub unsafe extern "system" fn LocateCatalogsA(
    pwszScope: *const CHAR,
    iBm: ULONG,
    pwszMachine: *mut CHAR,
    pcMachine: *mut ULONG,
    pwszCat: *mut CHAR,
    pcCat: *mut ULONG,
) -> HRESULT {
    FIXME!("%s %lu %p %p %p %p\n", debugstr_a(pwszScope), iBm, pwszMachine, pcMachine, pwszCat, pcCat);
    (CI_E_NOT_RUNNING) as i32
}

#[no_mangle]
pub unsafe extern "system" fn LocateCatalogsW(
    pwszScope: *const WCHAR,
    iBm: ULONG,
    pwszMachine: *mut WCHAR,
    pcMachine: *mut ULONG,
    pwszCat: *mut WCHAR,
    pcCat: *mut ULONG,
) -> HRESULT {
    FIXME!("%s %lu %p %p %p %p\n", debugstr_w(pwszScope), iBm, pwszMachine, pcMachine, pwszCat, pcCat);
    (CI_E_NOT_RUNNING) as i32
}

#[no_mangle]
pub unsafe extern "system" fn LoadIFilter(
    pwcsPath: *const u16,
    pUnkOuter: *mut IUnknown,
    ppIUnk: *mut LPVOID,
) -> HRESULT {
    FIXME!("%s %p %p\n", debugstr_w(pwcsPath), pUnkOuter, ppIUnk);
    *ppIUnk = core::ptr::null_mut();
    return E_NOTIMPL;
}
