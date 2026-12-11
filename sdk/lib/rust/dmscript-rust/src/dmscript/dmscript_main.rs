use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut ScriptAutoImplSegment_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_unimpl_instance
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

static mut ScriptTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            DMUSIC_CreateDirectMusicScriptTrack
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

static mut AudioVBScript_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_unimpl_instance
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

static mut Script_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            DMUSIC_CreateDirectMusicScriptImpl
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

static mut ScriptAutoImplPerformance_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_unimpl_instance
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

static mut ScriptSourceCodeLoader_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_unimpl_instance
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

static mut ScriptAutoImplSegmentState_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_unimpl_instance
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

static mut ScriptAutoImplAudioPathConfig_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_unimpl_instance
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

static mut ScriptAutoImplAudioPath_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_unimpl_instance
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

static mut ScriptAutoImplSong_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_unimpl_instance
                as unsafe extern "C" fn(
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut IUnknown,
                ) -> HRESULT,
        ),
    }
};

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub fnCreateInstance: Option<unsafe extern "C" fn(riid: REFIID, ppv: *mut LPVOID, pUnkOuter: *mut IUnknown) -> HRESULT>,
}

unsafe extern "C" fn create_unimpl_instance(riid: *const IID, ppv: *mut *mut core::ffi::c_void, pUnkOuter: *mut IUnknown) -> HRESULT {
    return CLASS_E_CLASSNOTAVAILABLE;
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return (iface as *mut u8).sub(core::mem::offset_of!(IClassFactoryImpl, IClassFactory_iface))
        as *mut IClassFactoryImpl;
}

unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        TRACE!("(%p)->(IID_IUnknown %p)\n", iface, ppv);
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) != false {
        TRACE!("(%p)->(IID_IClassFactory %p)\n", iface, ppv);
    } else {
        FIXME!("(%p)->(%s %p)\n", iface, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    *ppv = iface as *mut ::core::ffi::c_void;
    IUnknown_AddRef(*ppv as *mut IUnknown);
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
    TRACE!("(%p, %s, %p)\n", pUnkOuter, debugstr_dmguid(riid as *const GUID), ppv);
    return ((*This).fnCreateInstance.unwrap_unchecked())(riid, ppv, pUnkOuter);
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
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    TRACE!(
        "(%s, %s, %p)\n",
        debugstr_dmguid(rclsid as *const GUID),
        debugstr_dmguid(riid as *const GUID),
        ppv
    );
    if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicScriptAutoImpSegment) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ScriptAutoImplSegment_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicScriptTrack) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ScriptTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_AudioVBScript) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut AudioVBScript_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicScript) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut Script_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicScriptAutoImpPerformance) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ScriptAutoImplPerformance_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicScriptSourceCodeLoader) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ScriptSourceCodeLoader_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicScriptAutoImpSegmentState) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ScriptAutoImplSegmentState_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicScriptAutoImpAudioPathConfig) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ScriptAutoImplAudioPathConfig_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicScriptAutoImpAudioPath) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ScriptAutoImplAudioPath_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicScriptAutoImpSong) != 0
        && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0
    {
        if ppv.is_null() {
            return E_POINTER; // Diverges from the C, which stores through it.
        }
        *ppv = &raw mut ScriptAutoImplSong_CF as LPVOID;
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

// COM vtable tables — generated from dmscript_main.c by vtbl_gen.py
/// dmscript_main.c:107 `static const IClassFactoryVtbl classfactory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static classfactory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(ClassFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
