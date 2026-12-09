use crate::dmcompos::chordmap::create_dmchordmap;
use crate::dmcompos::chordmaptrack::create_dmchordmaptrack;
use crate::dmcompos::composer::create_dmcomposer;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut ChordMap_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmchordmap
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut Composer_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmcomposer
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut ChordMapTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmchordmaptrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut Template_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_direct_music_template
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut SignPostTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmsignposttrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub fnCreateInstance: Option<unsafe extern "C" fn(riid: REFIID, ret_iface: *mut LPVOID) -> HRESULT>,
}
pub type PIClassFactoryImpl = *mut IClassFactoryImpl;

unsafe extern "C" fn create_direct_music_template(riid: *const IID, mut ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT {
    WINE_FIXME!("(%s, %p) stub\n", debugstr_dmguid(riid as *const GUID), ret_iface);
    return CLASS_E_CLASSNOTAVAILABLE;
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return (iface as *mut u8).sub(core::mem::offset_of!(IClassFactoryImpl, IClassFactory_iface))
        as *mut IClassFactoryImpl;
}

unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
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

        *ppv = iface as *mut core::ffi::c_void;
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
}
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn ClassFactory_CreateInstance(
    iface: *mut IClassFactory,
    pUnkOuter: *mut IUnknown,
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);

    if !pUnkOuter.is_null() {
        // Diverges from the C, which stores through a NULL `ppv`.
        if ppv.is_null() {
            return E_POINTER;
        }
        *ppv = core::ptr::null_mut();
        return CLASS_E_NOAGGREGATION;
    }

    return (*This).fnCreateInstance.unwrap_unchecked()(riid, ppv);
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    // TRACE("(%d)\n", dolock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut LPVOID,
) -> HRESULT {
    TRACE!("(%s, %s, %p)\n", debugstr_dmguid(rclsid), debugstr_dmguid(riid), ppv);
    if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicChordMap) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ChordMap_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicComposer) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut Composer_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicChordMapTrack) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ChordMapTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicTemplate) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut Template_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicSignPostTrack) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut SignPostTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    }

    WARN!(
        "(%s, %s, %p): no interface found.\n",
        debugstr_dmguid(rclsid),
        debugstr_dmguid(riid),
        ppv
    );
    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from dmcompos_main.c by vtbl_gen.py
/// dmcompos_main.c:112 `static const IClassFactoryVtbl classfactory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static classfactory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(ClassFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
