use crate::qmgr::qmgr::BackgroundCopyManagerConstructor;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

#[no_mangle]
pub static mut BITS_ClassFactory: ClassFactoryImpl = unsafe {
    ClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const BITS_IClassFactory_Vtbl,
        },
    }
};
unsafe extern "system" fn BITS_IClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn BITS_IClassFactory_QueryInterface(iface: *mut IClassFactory, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IUnknown) != false || IsEqualGUID!(riid, &IID_IClassFactory) != false {
        *ppvObj = &raw mut BITS_ClassFactory.IClassFactory_iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *ppvObj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn BITS_IClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn BITS_IClassFactory_CreateInstance(iface: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut res: HRESULT;
    let mut punk: *mut IUnknown = core::ptr::null_mut();

    if !pUnkOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    res = BackgroundCopyManagerConstructor(&raw mut punk as *mut LPVOID);
    if res < 0 {
        return res;
    }

    res = IUnknown_QueryInterface(punk, riid, ppvObj);
    IUnknown_Release(punk);
    return res;
}
unsafe extern "system" fn BITS_IClassFactory_LockServer(iface: *mut IClassFactory, fLock: BOOL) -> HRESULT {
    // FIXME("Not implemented\n");
    E_NOTIMPL
}

// COM vtable tables — generated from factory.c by vtbl_gen.py
/// factory.c:79 `static const IClassFactoryVtbl BITS_IClassFactory_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BITS_IClassFactory_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(BITS_IClassFactory_QueryInterface),
    AddRef: Some(BITS_IClassFactory_AddRef),
    Release: Some(BITS_IClassFactory_Release),
    CreateInstance: Some(BITS_IClassFactory_CreateInstance),
    LockServer: Some(BITS_IClassFactory_LockServer),
};
