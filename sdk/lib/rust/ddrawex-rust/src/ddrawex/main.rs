use crate::ddrawex::ddraw::ddrawex_factory_CreateDirectDraw;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CLSID_DirectDrawFactory: GUID = _GUID {
    Data1: 0x4fd2a832 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x86c8 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDirectDrawFactory: GUID = _GUID {
    Data1: 0x4fd2a833 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x86c8 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ddrawex_class_factory {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: LONG,
    pub pfnCreateInstance: Option<unsafe extern "system" fn(outer: *mut IUnknown, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT>,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ddrawex_factory {
    pub IDirectDrawFactory_iface: IDirectDrawFactory,
    pub ref_: LONG,
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut ddrawex_class_factory {
    return CONTAINING_RECORD!(iface, ddrawex_class_factory, IClassFactory_iface);
}
unsafe extern "system" fn ddrawex_class_factory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IClassFactory)) || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) {
        IClassFactory_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn ddrawex_class_factory_AddRef(iface: *mut IClassFactory) -> ULONG {
    let factory: *mut ddrawex_class_factory = impl_from_IClassFactory(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*factory).ref_) as *mut LONG) as ULONG;

    return refcount;
}
unsafe extern "system" fn ddrawex_class_factory_Release(iface: *mut IClassFactory) -> ULONG {
    let factory: *mut ddrawex_class_factory = impl_from_IClassFactory(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*factory).ref_) as *mut core::ffi::c_long) as ULONG;

    if refcount == 0 {
        free(factory as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn ddrawex_class_factory_CreateInstance(
    iface: *mut IClassFactory,
    outer_unknown: *mut IUnknown,
    riid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let factory: *mut ddrawex_class_factory = impl_from_IClassFactory(iface);

    return (((*factory).pfnCreateInstance).unwrap_unchecked())(outer_unknown, riid, out);
}
unsafe extern "system" fn ddrawex_class_factory_LockServer(
    iface: *mut IClassFactory,
    dolock: BOOL,
) -> HRESULT {
    FIXME!("iface %p, dolock %#x stub!\n", iface, dolock);
    S_OK
}
unsafe extern "C" fn impl_from_IDirectDrawFactory(iface: *mut IDirectDrawFactory) -> *mut ddrawex_factory {
    CONTAINING_RECORD!(iface, ddrawex_factory, IDirectDrawFactory_iface)
}
unsafe extern "system" fn ddrawex_factory_QueryInterface(iface: *mut IDirectDrawFactory, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectDrawFactory)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        IDirectDrawFactory_AddRef!(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn ddrawex_factory_AddRef(iface: *mut IDirectDrawFactory) -> ULONG {
    let factory: *mut ddrawex_factory = impl_from_IDirectDrawFactory(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*factory).ref_)) as ULONG;

    return refcount;
}
unsafe extern "system" fn ddrawex_factory_Release(iface: *mut IDirectDrawFactory) -> ULONG {
    let factory: *mut ddrawex_factory = impl_from_IDirectDrawFactory(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*factory).ref_)) as ULONG;

    if refcount == 0 {
        free(factory as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn ddrawex_factory_DirectDrawEnumerate(
    iface: *mut IDirectDrawFactory,
    cb: LPDDENUMCALLBACKW,
    ctx: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, cb %p, ctx %p stub!\n", iface, cb, ctx);
    E_FAIL
}

unsafe extern "system" fn ddrawex_factory_create(outer_unknown: *mut IUnknown, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut factory: *mut ddrawex_factory;
    let mut hr: HRESULT;

    if !outer_unknown.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    factory = calloc(1, (core::mem::size_of::<ddrawex_factory>()) as _) as *mut ddrawex_factory;
    if factory.is_null() {
        return E_OUTOFMEMORY;
    }

    (*factory).IDirectDrawFactory_iface.lpVtbl = &ddrawex_factory_vtbl as *const _ as *mut _;

    hr = ddrawex_factory_QueryInterface(&mut (*factory).IDirectDrawFactory_iface, riid, out);
    if hr < 0 {
        free(factory as *mut core::ffi::c_void);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut factory: *mut ddrawex_class_factory = core::ptr::null_mut();

    if !IsEqualGUID!(&IID_IClassFactory, riid) && !IsEqualGUID!(&IID_IUnknown, riid) {
        return E_NOINTERFACE;
    }

    if !IsEqualGUID!(&CLSID_DirectDrawFactory, rclsid) {
        return CLASS_E_CLASSNOTAVAILABLE;
    }

    factory = calloc(
        1,
        (core::mem::size_of::<ddrawex_class_factory>()) as _,
    ) as *mut ddrawex_class_factory;
    if factory.is_null() {
        return E_OUTOFMEMORY;
    }

    (*factory).IClassFactory_iface.lpVtbl = &ddrawex_class_factory_vtbl;
    (*factory).ref_ = 1;

    (*factory).pfnCreateInstance = Some(ddrawex_factory_create);

    *out = factory as *mut core::ffi::c_void;

    S_OK
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:108 `static const IClassFactoryVtbl ddrawex_class_factory_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ddrawex_class_factory_vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ddrawex_class_factory_QueryInterface),
    AddRef: Some(ddrawex_class_factory_AddRef),
    Release: Some(ddrawex_class_factory_Release),
    CreateInstance: Some(ddrawex_class_factory_CreateInstance),
    LockServer: Some(ddrawex_class_factory_LockServer),
};

/// main.c:177 `static const IDirectDrawFactoryVtbl ddrawex_factory_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddrawex_factory_vtbl: IDirectDrawFactoryVtbl = IDirectDrawFactoryVtbl {
    QueryInterface: Some(ddrawex_factory_QueryInterface),
    AddRef: Some(ddrawex_factory_AddRef),
    Release: Some(ddrawex_factory_Release),
    CreateDirectDraw: Some(ddrawex_factory_CreateDirectDraw),
    _DirectDrawEnumerate: Some(ddrawex_factory_DirectDrawEnumerate),
};
