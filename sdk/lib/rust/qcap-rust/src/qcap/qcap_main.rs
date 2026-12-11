use crate::qcap::audiorecord::audio_record_create;
use crate::qcap::avico::avi_compressor_create;
use crate::qcap::avimux::avi_mux_create;
use crate::qcap::capturegraph::capture_graph_create;
use crate::qcap::filewriter::file_writer_create;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_29796DA5A178: [u16; 8] = [0x0041u16, 0x0056, 0x0049, 0x0020, 0x004D, 0x0075, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_4307E784E493: [u16; 12] = [
    0x0046u16, 0x0069, 0x006C, 0x0065, 0x0020, 0x0077, 0x0072, 0x0069, 0x0074, 0x0065,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_76EA5E405481: [u16; 10] = [0x0053u16, 0x006D, 0x0061, 0x0072, 0x0074, 0x0020, 0x0054, 0x0065, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
    pub cPins: ULONG,
    pub rgPins: *const REGFILTERPINS,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub cPins2: ULONG,
    pub rgPins2: *const REGFILTERPINS2,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_9 {
    pub c2rust_unnamed: C2RustUnnamed_11,
    pub c2rust_unnamed_0: C2RustUnnamed_10,
}

static mut audio_record_cf: class_factory = unsafe {
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const class_factory_vtbl,
        },
        create_instance: Some(audio_record_create),
    }
};

static mut avi_compressor_cf: class_factory = unsafe {
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const class_factory_vtbl,
        },
        create_instance: Some(avi_compressor_create),
    }
};

static mut avi_mux_cf: class_factory = unsafe {
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const class_factory_vtbl,
        },
        create_instance: Some(avi_mux_create),
    }
};

static mut capture_graph_cf: class_factory = unsafe {
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const class_factory_vtbl,
        },
        create_instance: Some(capture_graph_create),
    }
};

static mut file_writer_cf: class_factory = unsafe {
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const class_factory_vtbl,
        },
        create_instance: Some(file_writer_create),
    }
};

static mut smart_tee_cf: class_factory = unsafe {
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const class_factory_vtbl,
        },
        create_instance: Some(smart_tee_create),
    }
};

static mut vfw_capture_cf: class_factory = unsafe {
    class_factory {
        IClassFactory_iface: IClassFactory {
            lpVtbl: &raw const class_factory_vtbl,
        },
        create_instance: Some(vfw_capture_create),
    }
};

static mut reg_avi_mux_sink_mt: REGPINTYPES = unsafe {
    __WIDL_strmif_generated_name_0000000E {
        clsMajorType: &raw const MEDIATYPE_Stream,
        clsMinorType: &raw const MEDIASUBTYPE_Avi,
    }
};

static mut reg_avi_mux_pins: [REGFILTERPINS2; 1] = unsafe {
    [__WIDL_strmif_generated_name_00000011 {
        dwFlags: 0,
        cInstances: 1 as UINT,
        nMediaTypes: 1 as UINT,
        lpMediaType: &raw const reg_avi_mux_sink_mt,
        nMediums: 0,
        lpMedium: ::core::ptr::null::<REGPINMEDIUM>(),
        clsPinCategory: ::core::ptr::null::<CLSID>(),
    }]
};

static mut reg_avi_mux: REGFILTER2 = unsafe {
    { let mut __lit: __WIDL_strmif_generated_name_00000012 = core::mem::zeroed(); __lit.dwVersion = 2 as DWORD; __lit.dwMerit = MERIT_DO_NOT_USE as ::core::ffi::c_int as DWORD; __lit.__bindgen_anon_1.__bindgen_anon_2 = __WIDL_strmif_generated_name_00000012__bindgen_ty_1__bindgen_ty_2 {
                cPins2: 1 as ULONG,
                rgPins2: &raw const reg_avi_mux_pins as *const REGFILTERPINS2,
            }; __lit }
};

static mut reg_video_mt: REGPINTYPES = unsafe {
    __WIDL_strmif_generated_name_0000000E {
        clsMajorType: &raw const MEDIATYPE_Video,
        clsMinorType: &raw const GUID_NULL,
    }
};

static mut reg_smart_tee_pins: [REGFILTERPINS2; 3] = unsafe {
    [
        __WIDL_strmif_generated_name_00000011 {
            dwFlags: 0,
            cInstances: 1 as UINT,
            nMediaTypes: 1 as UINT,
            lpMediaType: &raw const reg_video_mt,
            nMediums: 0,
            lpMedium: ::core::ptr::null::<REGPINMEDIUM>(),
            clsPinCategory: ::core::ptr::null::<CLSID>(),
        },
        __WIDL_strmif_generated_name_00000011 {
            dwFlags: REG_PINFLAG_B_OUTPUT as ::core::ffi::c_int as DWORD,
            cInstances: 1 as UINT,
            nMediaTypes: 1 as UINT,
            lpMediaType: &raw const reg_video_mt,
            nMediums: 0,
            lpMedium: ::core::ptr::null::<REGPINMEDIUM>(),
            clsPinCategory: ::core::ptr::null::<CLSID>(),
        },
        __WIDL_strmif_generated_name_00000011 {
            dwFlags: REG_PINFLAG_B_OUTPUT as ::core::ffi::c_int as DWORD,
            cInstances: 1 as UINT,
            nMediaTypes: 1 as UINT,
            lpMediaType: &raw const reg_video_mt,
            nMediums: 0,
            lpMedium: ::core::ptr::null::<REGPINMEDIUM>(),
            clsPinCategory: ::core::ptr::null::<CLSID>(),
        },
    ]
};

static mut reg_smart_tee: REGFILTER2 = unsafe {
    { let mut __lit: __WIDL_strmif_generated_name_00000012 = core::mem::zeroed(); __lit.dwVersion = 2 as DWORD; __lit.dwMerit = MERIT_DO_NOT_USE as ::core::ffi::c_int as DWORD; __lit.__bindgen_anon_1.__bindgen_anon_2 = __WIDL_strmif_generated_name_00000012__bindgen_ty_1__bindgen_ty_2 {
                cPins2: 3 as ULONG,
                rgPins2: &raw const reg_smart_tee_pins as *const REGFILTERPINS2,
            }; __lit }
};

static mut reg_file_writer_sink_mt: REGPINTYPES = unsafe {
    __WIDL_strmif_generated_name_0000000E {
        clsMajorType: &raw const GUID_NULL,
        clsMinorType: &raw const GUID_NULL,
    }
};

static mut reg_file_writer_pins: [REGFILTERPINS2; 1] = unsafe {
    [__WIDL_strmif_generated_name_00000011 {
        dwFlags: 0,
        cInstances: 1 as UINT,
        nMediaTypes: 1 as UINT,
        lpMediaType: &raw const reg_file_writer_sink_mt,
        nMediums: 0,
        lpMedium: ::core::ptr::null::<REGPINMEDIUM>(),
        clsPinCategory: ::core::ptr::null::<CLSID>(),
    }]
};

static mut reg_file_writer: REGFILTER2 = unsafe {
    { let mut __lit: __WIDL_strmif_generated_name_00000012 = core::mem::zeroed(); __lit.dwVersion = 2 as DWORD; __lit.dwMerit = MERIT_DO_NOT_USE as ::core::ffi::c_int as DWORD; __lit.__bindgen_anon_1.__bindgen_anon_2 = __WIDL_strmif_generated_name_00000012__bindgen_ty_1__bindgen_ty_2 {
                cPins2: 1 as ULONG,
                rgPins2: &raw const reg_file_writer_pins as *const REGFILTERPINS2,
            }; __lit }
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz): function-like macro that declares the debug channel; skipped here.

#[repr(C)]
pub struct class_factory {
    pub IClassFactory_iface: IClassFactory,
    pub create_instance: Option<
        unsafe extern "C" fn(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT,
    >,
}

// class_factory_vtbl: COM vtable table, generated by vtbl_gen.py; skipped.
// audio_record_cf, avi_compressor_cf, avi_mux_cf, capture_graph_cf, file_writer_cf,
// smart_tee_cf, vfw_capture_cf, reg_avi_mux_sink_mt, reg_avi_mux_pins, reg_avi_mux,
// reg_video_mt, reg_smart_tee_pins, reg_smart_tee, reg_file_writer_sink_mt,
// reg_file_writer_pins, reg_file_writer: defined by c2rust file-scope data; not emitted.

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut class_factory {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(class_factory, IClassFactory_iface)) as *mut class_factory;
}

unsafe extern "system" fn class_factory_QueryInterface(iface: *mut IClassFactory, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IClassFactory)) != false {
        *out = iface as *mut core::ffi::c_void;
        IClassFactory_AddRef(iface);
        return S_OK;
    }

    *out = core::ptr::null_mut();
    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
    return E_NOINTERFACE;
}
unsafe extern "system" fn class_factory_AddRef(iface: *mut IClassFactory) -> ULONG {
    2
}
unsafe extern "system" fn class_factory_Release(iface: *mut IClassFactory) -> ULONG {
    1
}

unsafe extern "system" fn class_factory_CreateInstance(iface: *mut IClassFactory, outer: *mut IUnknown, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let factory: *mut class_factory = impl_from_IClassFactory(iface);
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("iface %p, outer %p, iid %s, out %p.\n", iface, outer, debugstr_guid(iid), out);

    if !outer.is_null() && !IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) {
        return E_NOINTERFACE;
    }

    *out = core::ptr::null_mut();
    hr = (((*factory).create_instance).unwrap_unchecked())(outer, core::ptr::addr_of_mut!(unk));
    if hr >= 0 {
        hr = IUnknown_QueryInterface(unk, iid, out);
        IUnknown_Release(unk);
    }
    return hr;
}
unsafe extern "system" fn class_factory_LockServer(
    iface: *mut IClassFactory,
    lock: BOOL,
) -> HRESULT {
    // TRACE("iface %p, lock %d.\n", iface, lock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    clsid: *const CLSID,
    iid: *const IID,
    mut out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut factory: *mut class_factory = ::core::ptr::null_mut::<class_factory>();
    WINE_TRACE!("clsid %s, iid %s, out %p.\n", debugstr_guid(clsid as *const _GUID), debugstr_guid(iid as *const _GUID), out);
    if IsEqualGUID!(clsid, &raw const CLSID_AudioRecord) != false {
        factory = &raw mut audio_record_cf;
    } else if IsEqualGUID!(clsid, &raw const CLSID_AVICo) != false {
        factory = &raw mut avi_compressor_cf;
    } else if IsEqualGUID!(clsid, &raw const CLSID_AviDest) != false {
        factory = &raw mut avi_mux_cf;
    } else if IsEqualGUID!(clsid, &raw const CLSID_CaptureGraphBuilder) != false {
        factory = &raw mut capture_graph_cf;
    } else if IsEqualGUID!(clsid, &raw const CLSID_CaptureGraphBuilder2) != false {
        factory = &raw mut capture_graph_cf;
    } else if IsEqualGUID!(clsid, &raw const CLSID_FileWriter) != false {
        factory = &raw mut file_writer_cf;
    } else if IsEqualGUID!(clsid, &raw const CLSID_SmartTee) != false {
        factory = &raw mut smart_tee_cf;
    } else if IsEqualGUID!(clsid, &raw const CLSID_VfwCapture) != false {
        factory = &raw mut vfw_capture_cf;
    } else {
        WINE_FIXME!("%s not implemented, returning CLASS_E_CLASSNOTAVAILABLE.\n", debugstr_guid(clsid as *const _GUID));
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    return IClassFactory_QueryInterface(&raw mut (*factory).IClassFactory_iface, iid, out);
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    let mut mapper: *mut IFilterMapper2 = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = __wine_register_resources();
    if hr < 0 {
        return hr;
    }

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_FilterMapper2),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IFilterMapper2),
        core::ptr::addr_of_mut!(mapper) as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    IFilterMapper2_RegisterFilter(
        mapper,
        core::ptr::addr_of!(CLSID_AviDest),
        RUSTCONV_WSTR_29796DA5A178.as_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(reg_avi_mux),
    );
    IFilterMapper2_RegisterFilter(
        mapper,
        core::ptr::addr_of!(CLSID_FileWriter),
        RUSTCONV_WSTR_4307E784E493.as_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(reg_file_writer),
    );
    IFilterMapper2_RegisterFilter(
        mapper,
        core::ptr::addr_of!(CLSID_SmartTee),
        RUSTCONV_WSTR_76EA5E405481.as_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(reg_smart_tee),
    );

    IFilterMapper2_Release(mapper);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    let mut mapper: *mut IFilterMapper2 = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = __wine_unregister_resources();
    if hr < 0 {
        return hr;
    }

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_FilterMapper2),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IFilterMapper2),
        core::ptr::addr_of_mut!(mapper) as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    IFilterMapper2_UnregisterFilter(
        mapper,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::addr_of!(CLSID_AviDest),
    );
    IFilterMapper2_UnregisterFilter(
        mapper,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::addr_of!(CLSID_FileWriter),
    );
    IFilterMapper2_UnregisterFilter(
        mapper,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::addr_of!(CLSID_SmartTee),
    );

    IFilterMapper2_Release(mapper);
    return S_OK;
}

// COM vtable tables — generated from qcap_main.c by vtbl_gen.py
/// qcap_main.c:91 `static const IClassFactoryVtbl class_factory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static class_factory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(class_factory_QueryInterface),
    AddRef: Some(class_factory_AddRef),
    Release: Some(class_factory_Release),
    CreateInstance: Some(class_factory_CreateInstance),
    LockServer: Some(class_factory_LockServer),
};
