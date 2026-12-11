// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_5F9C75954783: [u16; 14] = [
    0x0053u16, 0x0061, 0x006D, 0x0070, 0x006C, 0x0065, 0x0047, 0x0072, 0x0061, 0x0062,
    0x0062, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_BEF73D15D5A6: [u16; 14] = [
    0x004Eu16, 0x0075, 0x006C, 0x006C, 0x0020, 0x0052, 0x0065, 0x006E, 0x0064, 0x0065,
    0x0072, 0x0065, 0x0072, 0x0000,
];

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
    pub s1: C2RustUnnamed_11,
    pub s2: C2RustUnnamed_10,
}

static mut object_creation: [object_creation_info; 4] = unsafe {
    [
        object_creation_info {
            clsid: &raw const CLSID_AMTimeline,
            create_instance: Some(
                timeline_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_MediaDet,
            create_instance: Some(
                media_detector_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_NullRenderer,
            create_instance: Some(
                null_renderer_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_SampleGrabber,
            create_instance: Some(
                sample_grabber_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
    ]
};

static mut reg_null_mt: REGPINTYPES = unsafe {
    __WIDL_strmif_generated_name_0000000E {
        clsMajorType: &raw const GUID_NULL,
        clsMinorType: &raw const GUID_NULL,
    }
};

static mut reg_sample_grabber_pins: [REGFILTERPINS2; 2] = unsafe {
    [
        __WIDL_strmif_generated_name_00000011 {
            dwFlags: 0,
            cInstances: 1 as UINT,
            nMediaTypes: 1 as UINT,
            lpMediaType: &raw const reg_null_mt,
            nMediums: 0,
            lpMedium: ::core::ptr::null::<REGPINMEDIUM>(),
            clsPinCategory: ::core::ptr::null::<CLSID>(),
        },
        __WIDL_strmif_generated_name_00000011 {
            dwFlags: REG_PINFLAG_B_OUTPUT as ::core::ffi::c_int as DWORD,
            cInstances: 1 as UINT,
            nMediaTypes: 1 as UINT,
            lpMediaType: &raw const reg_null_mt,
            nMediums: 0,
            lpMedium: ::core::ptr::null::<REGPINMEDIUM>(),
            clsPinCategory: ::core::ptr::null::<CLSID>(),
        },
    ]
};

static mut reg_sample_grabber: REGFILTER2 = unsafe {
    __WIDL_strmif_generated_name_00000012 {
        dwVersion: 2 as DWORD,
        dwMerit: MERIT_DO_NOT_USE as ::core::ffi::c_int as DWORD,
        __bindgen_anon_1: __WIDL_strmif_generated_name_00000012__bindgen_ty_1 {
            __bindgen_anon_2: __WIDL_strmif_generated_name_00000012__bindgen_ty_1__bindgen_ty_2 {
                cPins2: 2 as ULONG,
                rgPins2: &raw const reg_sample_grabber_pins as *const REGFILTERPINS2,
            },
        },
    }
};

static mut reg_null_renderer_pins: [REGFILTERPINS2; 1] = unsafe {
    [__WIDL_strmif_generated_name_00000011 {
        dwFlags: REG_PINFLAG_B_OUTPUT as ::core::ffi::c_int as DWORD,
        cInstances: 1 as UINT,
        nMediaTypes: 1 as UINT,
        lpMediaType: &raw const reg_null_mt,
        nMediums: 0,
        lpMedium: ::core::ptr::null::<REGPINMEDIUM>(),
        clsPinCategory: ::core::ptr::null::<CLSID>(),
    }]
};

static mut reg_null_renderer: REGFILTER2 = unsafe {
    __WIDL_strmif_generated_name_00000012 {
        dwVersion: 2 as DWORD,
        dwMerit: MERIT_DO_NOT_USE as ::core::ffi::c_int as DWORD,
        __bindgen_anon_1: __WIDL_strmif_generated_name_00000012__bindgen_ty_1 {
            __bindgen_anon_2: __WIDL_strmif_generated_name_00000012__bindgen_ty_1__bindgen_ty_2 {
                cPins2: 1 as ULONG,
                rgPins2: &raw const reg_null_renderer_pins as *const REGFILTERPINS2,
            },
        },
    }
};

// WINE_NO_NAMELESS_EXTENSION: valueless feature-flag define, no Rust constant emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(quartz): debug-channel macro invocation, no declaration emitted.

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: LONG,
    // C: `HRESULT (*create_instance)(...)`, a cdecl pointer, not WINAPI.
    pub create_instance: Option<unsafe extern "C" fn(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT>,
}
pub type PIClassFactoryImpl = *mut IClassFactoryImpl;

#[repr(C)]
pub struct object_creation_info {
    pub clsid: *const CLSID,
    // C: `HRESULT (*create_instance)(...)`, a cdecl pointer, not WINAPI.
    pub create_instance: Option<unsafe extern "C" fn(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT>,
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(instance: HINSTANCE, reason: DWORD, reserved: *mut core::ffi::c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH as DWORD {
        DisableThreadLibraryCalls(instance as HMODULE);
    } else if reason == DLL_PROCESS_DETACH as DWORD && reserved.is_null() {
        strmbase_release_typelibs();
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IClassFactoryImpl, IClassFactory_iface)) as *mut IClassFactoryImpl;
}

unsafe extern "system" fn DSCF_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppobj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IClassFactory))
    {
        IClassFactory_AddRef(iface);
        *ppobj = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *ppobj = core::ptr::null_mut();
    WARN!("(%p)->(%s,%p), not found\n", iface, debugstr_guid(riid), ppobj);
    return E_NOINTERFACE;
}

unsafe extern "system" fn DSCF_AddRef(iface: *mut IClassFactory) -> ULONG {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
}
unsafe extern "system" fn DSCF_Release(iface: *mut IClassFactory) -> ULONG {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_0 == 0 {
        CoTaskMemFree(This as LPVOID);
    }

    return ref_0;
}

unsafe extern "system" fn DSCF_CreateInstance(iface: *mut IClassFactory, pOuter: *mut IUnknown, riid: REFIID, ppobj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    let mut hres: HRESULT;
    let mut punk: LPUNKNOWN = core::ptr::null_mut();

    *ppobj = core::ptr::null_mut();
    if !pOuter.is_null() && !IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) {
        return E_NOINTERFACE;
    }

    hres = ((*This).create_instance).unwrap_unchecked()(pOuter, core::ptr::addr_of_mut!(punk));
    if hres >= 0 {
        hres = IUnknown_QueryInterface(punk, riid, ppobj);
        IUnknown_Release(punk);
    }
    return hres;
}

unsafe extern "system" fn DSCF_LockServer(iface: *mut IClassFactory, dolock: BOOL) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    WINE_FIXME!("(%p)->(%d),stub!\n", This, dolock);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut i: u32;
    let mut factory: *mut IClassFactoryImpl = core::ptr::null_mut();

    WINE_TRACE!("(%s,%s,%p)\n", debugstr_guid(rclsid as *const _GUID), debugstr_guid(riid as *const _GUID), ppv);

    if !IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid)
        && !IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid)
    {
        return E_NOINTERFACE;
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(object_creation) as usize {
        if IsEqualGUID!(object_creation[i as usize].clsid, rclsid) {
            break;
        }
        i = i.wrapping_add(1);
    }

    if (i as usize) == ARRAY_SIZE!(object_creation) as usize {
        WINE_FIXME!("%s: no class found.\n", debugstr_guid(rclsid as *const _GUID));
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    factory = CoTaskMemAlloc(core::mem::size_of::<IClassFactoryImpl>() as SIZE_T)
        as *mut IClassFactoryImpl;
    if factory.is_null() {
        return E_OUTOFMEMORY;
    }

    (*factory).IClassFactory_iface.lpVtbl = core::ptr::addr_of!(DSCF_Vtbl);
    (*factory).ref_ = 1 as LONG;

    (*factory).create_instance = object_creation[i as usize].create_instance;

    *ppv = core::ptr::addr_of_mut!((*factory).IClassFactory_iface) as LPVOID;
    return S_OK;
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
        core::ptr::addr_of!(CLSID_SampleGrabber),
        RUSTCONV_WSTR_5F9C75954783.as_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(reg_sample_grabber),
    );
    IFilterMapper2_RegisterFilter(
        mapper,
        core::ptr::addr_of!(CLSID_NullRenderer),
        RUSTCONV_WSTR_BEF73D15D5A6.as_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(reg_null_renderer),
    );

    IFilterMapper2_Release(mapper);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    let mut mapper: *mut IFilterMapper2 = core::ptr::null_mut::<IFilterMapper2>();
    let mut hr: HRESULT = 0;

    hr = __wine_unregister_resources();
    if hr < 0 {
        return hr;
    }

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_FilterMapper2),
        core::ptr::null_mut::<IUnknown>(),
        CLSCTX_INPROC_SERVER as DWORD,
        core::ptr::addr_of!(IID_IFilterMapper2),
        core::ptr::addr_of_mut!(mapper) as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    IFilterMapper2_UnregisterFilter(
        mapper,
        core::ptr::null::<CLSID>(),
        core::ptr::null::<OLECHAR>(),
        core::ptr::addr_of!(CLSID_SampleGrabber),
    );
    IFilterMapper2_UnregisterFilter(
        mapper,
        core::ptr::null::<CLSID>(),
        core::ptr::null::<OLECHAR>(),
        core::ptr::addr_of!(CLSID_NullRenderer),
    );

    IFilterMapper2_Release(mapper);
    return S_OK;
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:129 `static const IClassFactoryVtbl DSCF_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static DSCF_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(DSCF_QueryInterface),
    AddRef: Some(DSCF_AddRef),
    Release: Some(DSCF_Release),
    CreateInstance: Some(DSCF_CreateInstance),
    LockServer: Some(DSCF_LockServer),
};
