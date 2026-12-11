use crate::dmband::bandtrack::create_dmbandtrack;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut Band_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmband
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut BandTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmbandtrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(dmband): debug channel declaration, emitted by the Wine debug macro; not reproduced here.

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub fnCreateInstance: Option<unsafe extern "C" fn(riid: *const GUID, ret_iface: *mut LPVOID) -> HRESULT>,
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return CONTAINING_RECORD!(iface, IClassFactoryImpl, IClassFactory_iface);
}

unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        TRACE!("(%p)->(IID_IUnknown %p)\n", iface, ppv);
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) != false {
        TRACE!("(%p)->(IID_IClassFactory %p)\n", iface, ppv);
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    *ppv = iface as LPVOID;
    IClassFactory_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn ClassFactory_CreateInstance(iface: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);

    if !pUnkOuter.is_null() {
        *ppv = core::ptr::null_mut();
        return CLASS_E_NOAGGREGATION;
    }

    return (((*This).fnCreateInstance).unwrap_unchecked())(riid, ppv);
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    // TRACE("(%d)\n", dolock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicBand) != 0 {
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(Band_CF.IClassFactory_iface), riid, ppv);
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicBandTrack) != 0 {
        return IClassFactory_QueryInterface(core::ptr::addr_of_mut!(BandTrack_CF.IClassFactory_iface), riid, ppv);
    }

    WARN!(
        "(%s, %s, %p): no interface found.\n",
        debugstr_dmguid(rclsid),
        debugstr_dmguid(riid),
        ppv
    );
    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from dmband_main.c by vtbl_gen.py
/// dmband_main.c:92 `static const IClassFactoryVtbl classfactory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static classfactory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(ClassFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
