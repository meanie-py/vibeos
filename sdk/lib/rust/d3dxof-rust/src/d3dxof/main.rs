use crate::d3dxof::d3dxof::IDirectXFileImpl_Create;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut object_creation: [object_creation_info; 1] = unsafe {
    [object_creation_info {
        clsid: &raw const CLSID_CDirectXFile,
        pfnCreateInstance: Some(
            IDirectXFileImpl_Create as unsafe extern "C" fn(*mut IUnknown, *mut LPVOID) -> HRESULT,
        ),
    }]
};


#[repr(C)]
#[derive(Copy, Clone)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: LONG,
    // "C": main.c declares it, and IDirectXFileImpl_Create, without WINAPI.
    pub pfnCreateInstance: Option<unsafe extern "C" fn(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT>,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct object_creation_info {
    pub clsid: *const CLSID,
    // "C": main.c declares it, and IDirectXFileImpl_Create, without WINAPI.
    pub pfnCreateInstance: Option<unsafe extern "C" fn(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT>,
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(IClassFactoryImpl, IClassFactory_iface)))
        as *mut IClassFactoryImpl;
}

unsafe extern "system" fn XFCF_QueryInterface(iface: LPCLASSFACTORY, riid: REFIID, ppobj: *mut LPVOID) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != false
    {
        IClassFactory_AddRef(iface);
        *ppobj = core::ptr::addr_of_mut!((*This).IClassFactory_iface) as LPVOID;
        return S_OK;
    }

    WARN!("(%p)->(%s,%p),not found\n", This, debugstr_guid(riid), ppobj);
    return E_NOINTERFACE;
}

unsafe extern "system" fn XFCF_AddRef(iface: LPCLASSFACTORY) -> ULONG {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
}
unsafe extern "system" fn XFCF_Release(iface: LPCLASSFACTORY) -> ULONG {
    let This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);

    let ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    if ref_0 == 0 {
        HeapFree(GetProcessHeap(), 0, This as LPVOID);
    }

    return ref_0;
}

unsafe extern "system" fn XFCF_CreateInstance(iface: LPCLASSFACTORY, pOuter: LPUNKNOWN, riid: REFIID, ppobj: *mut LPVOID) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);
    let mut hres: HRESULT;
    let mut punk: LPUNKNOWN = core::mem::zeroed();

    *ppobj = core::ptr::null_mut();
    hres = (((*This).pfnCreateInstance).unwrap_unchecked())(pOuter, core::ptr::addr_of_mut!(punk) as *mut LPVOID);
    if hres >= 0 {
        hres = IUnknown_QueryInterface(punk, riid, ppobj);
        IUnknown_Release(punk);
    }
    return hres;
}

unsafe extern "system" fn XFCF_LockServer(iface: LPCLASSFACTORY, dolock: BOOL) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface as *mut IClassFactory);
    WINE_FIXME!("(%p)->(%d), stub!\n", This, dolock);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DirectXFileCreate(lplpDirectXFile: *mut LPDIRECTXFILE) -> HRESULT {
    let mut hr: HRESULT;

    if lplpDirectXFile.is_null() {
        return DXFILEERR_BADVALUE;
    }

    hr = IDirectXFileImpl_Create(core::ptr::null_mut(), lplpDirectXFile as LPVOID as *mut LPVOID);

    if hr < 0 {
        return DXFILEERR_BADALLOC;
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    let mut i: ::core::ffi::c_uint = 0;
    let mut factory: *mut IClassFactoryImpl = ::core::ptr::null_mut::<IClassFactoryImpl>();
    WINE_TRACE!("(%s,%s,%p)\n", debugstr_guid(rclsid as *const _GUID), debugstr_guid(riid as *const _GUID), ppv);
    if !IsEqualGUID!(&raw const IID_IClassFactory, riid)
        && !IsEqualGUID!(&raw const IID_IUnknown, riid)
    {
        return E_NOINTERFACE;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(object_creation) as usize {
        if IsEqualGUID!(object_creation[i as usize].clsid, rclsid) {
            break;
        }
        i = i.wrapping_add(1);
    }
    if i as usize == ARRAY_SIZE!(object_creation) as usize {
        WINE_FIXME!("%s: no class found.\n", debugstr_guid(rclsid as *const _GUID));
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    factory = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        ::core::mem::size_of::<IClassFactoryImpl>() as SIZE_T,
    ) as *mut IClassFactoryImpl;
    if factory.is_null() {
        return E_OUTOFMEMORY;
    }
    (*factory).IClassFactory_iface.lpVtbl = &raw const XFCF_Vtbl;
    (*factory).ref_ = 1 as LONG;
    (*factory).pfnCreateInstance = object_creation[i as usize].pfnCreateInstance;
    *ppv = &raw mut (*factory).IClassFactory_iface as LPVOID;
    return S_OK;
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:109 `static const IClassFactoryVtbl XFCF_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static XFCF_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(XFCF_QueryInterface),
    AddRef: Some(XFCF_AddRef),
    Release: Some(XFCF_Release),
    CreateInstance: Some(XFCF_CreateInstance),
    LockServer: Some(XFCF_LockServer),
};
