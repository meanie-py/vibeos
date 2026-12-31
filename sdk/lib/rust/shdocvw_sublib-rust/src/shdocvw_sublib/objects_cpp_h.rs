use crate::prelude::*;
use crate::shdocvw_sublib::mrulist_cpp_h::CMruClassFactory_CreateInstance;
use crate::shdocvw_sublib::mrulist_cpp_h::CMruLongList_CreateInstance;
use crate::shdocvw_sublib::mrulist_cpp_h::CMruPidlList_CreateInstance;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn cxx_operator_new(size: usize) -> LPVOID {
    return LocalAlloc(LMEM_FIXED, (size) as SIZE_T) as LPVOID;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_operator_delete__0(ptr: LPVOID) {
    LocalFree(ptr);
}
#[no_mangle]
pub unsafe extern "C" fn cxx_operator_delete__1(ptr: LPVOID, size: usize) {
    LocalFree(ptr);
}
#[no_mangle]
pub unsafe extern "C" fn SHDOCVW_Init(hInstance: HINSTANCE) {
    (*core::ptr::addr_of_mut!(gModule)).Init((ObjectMap).as_ptr(), hInstance, core::ptr::null::<GUID>());
}
#[no_mangle]
pub unsafe extern "C" fn SHDOCVW_DllCanUnloadNow() -> HRESULT {
    (*core::ptr::addr_of_mut!(gModule)).DllCanUnloadNow()
}
#[no_mangle]
pub unsafe extern "C" fn SHDOCVW_DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let hr: HRESULT = gModule.DllGetClassObject(rclsid, riid, ppv);
    if ((hr) >= 0) {
        return hr;
    }

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != false || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        let pidl = IsEqualGUID!(rclsid, core::ptr::addr_of!(CLSID_MruPidlList)) != false;
        if pidl || IsEqualGUID!(rclsid, core::ptr::addr_of!(CLSID_MruLongList)) != false
        {
            return CMruClassFactory_CreateInstance(pidl, &*(riid), ppv);
        }
    }
    else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMruDataList)) != false
    {
        return CMruLongList_CreateInstance(0, ppv, 0);
    }
    else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMruPidlList)) != false
    {
        return CMruPidlList_CreateInstance(0, ppv, 0);
    }

    return CLASS_E_CLASSNOTAVAILABLE;
}
#[no_mangle]
pub unsafe extern "C" fn SHDOCVW_DllRegisterServer() -> HRESULT {
    return gModule.DllRegisterServer((FALSE as i32));
}
#[no_mangle]
pub unsafe extern "C" fn SHDOCVW_DllUnregisterServer() -> HRESULT {
    return gModule.DllUnregisterServer((FALSE as i32));
}
