use crate::dmime::audiopath::create_dmaudiopath_config;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut Performance_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmperformance
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut Segment_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmsegment
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut SegmentState_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmsegmentstate
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut Graph_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmgraph
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut TempoTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmtempotrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut SeqTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmseqtrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut SysExTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmsysextrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut TimeSigTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmtimesigtrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut ParamControlTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmparamcontroltrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut MarkerTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmmarkertrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut LyricsTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmlyricstrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut SegTriggerTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmsegtriggertrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut AudioPathConfig_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmaudiopath_config
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

static mut WaveTrack_CF: IClassFactoryImpl = unsafe {
    IClassFactoryImpl {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const classfactory_vtbl,
        },
        fnCreateInstance: Some(
            create_dmwavetrack
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ),
    }
};

// #define COBJMACROS (object-like macro with no value; no Rust declaration needed)

// WINE_DEFAULT_DEBUG_CHANNEL(dmime): debug channel name for this file.
// The macro expands to a file-local debug-channel object carrying the name "dmime".
pub static DBG_CHANNEL_NAME_DMIME: [u8; 6] = *b"dmime\0";

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub fnCreateInstance: Option<unsafe extern "C" fn(riid: REFIID, ret_iface: *mut LPVOID) -> HRESULT>,
}
pub type PIClassFactoryImpl = *mut IClassFactoryImpl;

// static const IClassFactoryVtbl classfactory_vtbl = {...}; -- skipped (generated vtbl table)
// Performance_CF, Segment_CF, SegmentState_CF, Graph_CF, TempoTrack_CF, SeqTrack_CF,
// SysExTrack_CF, TimeSigTrack_CF, ParamControlTrack_CF, MarkerTrack_CF, LyricsTrack_CF,
// SegTriggerTrack_CF, AudioPathConfig_CF, WaveTrack_CF -- defined by c2rust file-scope data, not emitted here.

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return (iface as *mut u8).sub(core::mem::offset_of!(IClassFactoryImpl, IClassFactory_iface)) as *mut IClassFactoryImpl;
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
        FIXME!("(%p)->(%s %p)\n", iface, debugstr_guid(riid), ppv);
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
    mut iface: *mut IClassFactory,
    mut pUnkOuter: *mut IUnknown,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    WINE_TRACE!("(%p, %s, %p)\n", pUnkOuter, debugstr_dmguid(riid as *const GUID), ppv);
    if !pUnkOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    // Diverges from the C, whose create_* functions all store through a NULL `ppv`.
    if ppv.is_null() {
        return E_POINTER;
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
pub unsafe extern "system" fn DllGetClassObject(rclsid: *const CLSID, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    // Diverges from the C, which stores the factory through a NULL `ppv`. A class it would
    // not serve keeps its CLASS_E_CLASSNOTAVAILABLE / no-interface answer; the factories are
    // static, so the probe through a local needs no release.
    if ppv.is_null() {
        let mut unused: LPVOID = core::ptr::null_mut();
        let hr = DllGetClassObject(rclsid, riid, &raw mut unused);
        return if hr >= 0 { E_POINTER } else { hr };
    }
    if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicPerformance) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut Performance_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicSegment) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut Segment_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicSegmentState) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut SegmentState_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicGraph) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut Graph_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicTempoTrack) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut TempoTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicSeqTrack) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut SeqTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicSysExTrack) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut SysExTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicTimeSigTrack) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut TimeSigTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicParamControlTrack) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut ParamControlTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicMarkerTrack) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut MarkerTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicLyricsTrack) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut LyricsTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicSegTriggerTrack) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut SegTriggerTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicAudioPathConfig) != 0 &&
        IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut AudioPathConfig_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    } else if IsEqualCLSID!(rclsid, &raw const CLSID_DirectMusicWaveTrack) != 0 && IsEqualIID!(riid, &raw const IID_IClassFactory) != 0 {
        *ppv = &raw mut WaveTrack_CF as LPVOID;
        IClassFactory_AddRef(*ppv as *mut IClassFactory);
        return S_OK;
    }

    WARN!("(%s, %s, %p): no interface found.\n", debugstr_dmguid(rclsid), debugstr_dmguid(riid), ppv);
    return CLASS_E_CLASSNOTAVAILABLE;
}

// COM vtable tables — generated from dmime_main.c by vtbl_gen.py
/// dmime_main.c:102 `static const IClassFactoryVtbl classfactory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static classfactory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(ClassFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
