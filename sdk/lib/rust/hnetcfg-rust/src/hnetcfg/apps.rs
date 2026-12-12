use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut typeinfo: [*mut ITypeInfo; type_id_last_tid as usize] =
    [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; type_id_last_tid as usize];

// DIVERGES FROM THE C (apps.c:110): the C table has 11 entries but `tid_id[tid]` is indexed
// by `enum type_id` (hnetcfg_private.h), which has 13 -- it lacks INetFwRule/INetFwRules. So
// in the C, INetFwRule_tid (8) loads IUPnPNAT's typeinfo, INetFwRules_tid (9)
// IStaticPortMappingCollection's, IUPnPNAT_tid (10) IStaticPortMapping's, and
// IStaticPortMappingCollection_tid (11) / IStaticPortMapping_tid (12) read past the end.
// Here the table follows the enum.
static mut tid_id: [*const IID; type_id_last_tid as usize] = unsafe {
    [
        &raw const IID_INetFwAuthorizedApplication,
        &raw const IID_INetFwAuthorizedApplications,
        &raw const IID_INetFwMgr,
        &raw const IID_INetFwOpenPort,
        &raw const IID_INetFwOpenPorts,
        &raw const IID_INetFwPolicy,
        &raw const IID_INetFwPolicy2,
        &raw const IID_INetFwProfile,
        &raw const IID_INetFwRule,
        &raw const IID_INetFwRules,
        &raw const IID_IUPnPNAT,
        &raw const IID_IStaticPortMappingCollection,
        &raw const IID_IStaticPortMapping,
    ]
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_app {
    pub INetFwAuthorizedApplication_iface: INetFwAuthorizedApplication,
    pub refs: LONG,
    pub filename: BSTR,
}
pub type Pfw_app = *mut fw_app;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_apps {
    pub INetFwAuthorizedApplications_iface: INetFwAuthorizedApplications,
    pub refs: LONG,
}
pub type Pfw_apps = *mut fw_apps;

unsafe extern "C" fn impl_from_INetFwAuthorizedApplication(
    iface: *mut INetFwAuthorizedApplication,
) -> *mut fw_app {
    return CONTAINING_RECORD!(iface, fw_app, INetFwAuthorizedApplication_iface);
}

unsafe extern "system" fn fw_app_AddRef(iface: *mut INetFwAuthorizedApplication) -> ULONG {
    let fw_app: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);
    return InterlockedIncrement(&raw mut (*fw_app).refs) as ULONG;
}

unsafe extern "system" fn fw_app_Release(iface: *mut INetFwAuthorizedApplication) -> ULONG {
    let fw_app: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*fw_app).refs as *mut ::core::ffi::c_long) as LONG;
    if refs == 0 {
        SysFreeString((*fw_app).filename);
        free(fw_app as *mut ::core::ffi::c_void);
    }
    return refs as ULONG;
}
unsafe extern "system" fn fw_app_QueryInterface(
    iface: *mut INetFwAuthorizedApplication,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    if IsEqualGUID!(riid, &raw const IID_INetFwAuthorizedApplication)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwAuthorizedApplication_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn fw_app_GetTypeInfoCount(
    iface: *mut INetFwAuthorizedApplication,
    pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    *pctinfo = 1;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_typeinfo(tid: type_id, ret: *mut *mut ITypeInfo) -> HRESULT {
    let mut hr: HRESULT;

    if typelib.is_null() {
        let mut lib: *mut ITypeLib = core::ptr::null_mut::<ITypeLib>();

        hr = LoadRegTypeLib(
            &raw const LIBID_NetFwPublicTypeLib,
            1,
            0,
            LOCALE_SYSTEM_DEFAULT,
            &raw mut lib,
        );
        if hr < 0 {
            ERR!("LoadRegTypeLib failed: %08lx\n", hr);
            return hr;
        }
        if InterlockedCompareExchangePointer(
            &raw mut typelib as *mut *mut core::ffi::c_void as *mut *mut core::ffi::c_void,
            lib as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
            == false
        {
            ITypeLib_Release(lib);
        }
    }
    if typeinfo[tid as usize].is_null() {
        let mut info: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();

        hr = ITypeLib_GetTypeInfoOfGuid(typelib, tid_id[tid as usize], &raw mut info);
        if hr < 0 {
            ERR!(
                "GetTypeInfoOfGuid(%s) failed: %08lx\n",
                debugstr_guid(tid_id[tid as usize]),
                hr
            );
            return hr;
        }
        if InterlockedCompareExchangePointer(
            (&raw mut typeinfo as *mut *mut ITypeInfo).offset(tid as isize) as *mut *mut core::ffi::c_void
                as *mut *mut core::ffi::c_void,
            info as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
            == false
        {
            ITypeInfo_Release(info);
        }
    }
    *ret = typeinfo[tid as usize];
    ITypeInfo_AddRef(typeinfo[tid as usize]);
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn release_typelib() {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(typeinfo) as usize {
        if !typeinfo[i as usize].is_null() {
            ITypeInfo_Release(typeinfo[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    if !typelib.is_null() {
        ITypeLib_Release(typelib);
    }
}

unsafe extern "system" fn fw_app_GetTypeInfo(
    iface: *mut INetFwAuthorizedApplication,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);
    TRACE!(
        "%p %u %lu %p\n",
        This,
        iTInfo,
        lcid,
        ppTInfo
    );
    return get_typeinfo(INetFwAuthorizedApplication_tid, ppTInfo);
}

unsafe extern "system" fn fw_app_GetIDsOfNames(
    iface: *mut INetFwAuthorizedApplication,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);
    let mut typeinfo_local: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwAuthorizedApplication_tid, &mut typeinfo_local);
    if hr >= 0 as HRESULT {
        hr = ITypeInfo_GetIDsOfNames(typeinfo_local, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo_local);
    }
    return hr;
}

unsafe extern "system" fn fw_app_Invoke(
    iface: *mut INetFwAuthorizedApplication,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);
    let mut typeinfo_local: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwAuthorizedApplication_tid, &mut typeinfo_local);
    if ((hr) >= 0) {
        hr = ITypeInfo_Invoke(
            typeinfo_local,
            core::ptr::addr_of_mut!((*This).INetFwAuthorizedApplication_iface) as *mut _,
            dispIdMember,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo_local);
    }
    return hr;
}

unsafe extern "system" fn fw_app_get_Name(
    iface: *mut INetFwAuthorizedApplication,
    name: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);
    WINE_FIXME!("%p, %p\n", This, name);
    E_NOTIMPL
}

unsafe extern "system" fn fw_app_put_Name(
    iface: *mut INetFwAuthorizedApplication,
    name: BSTR,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    return S_OK;
}

unsafe extern "system" fn fw_app_get_ProcessImageFileName(
    iface: *mut INetFwAuthorizedApplication,
    imageFileName: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    if imageFileName.is_null() {
        return E_POINTER;
    }

    *imageFileName = SysAllocString((*This).filename as *const OLECHAR);
    return if !(*imageFileName).is_null() || (*This).filename.is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "system" fn fw_app_put_ProcessImageFileName(
    iface: *mut INetFwAuthorizedApplication,
    image: BSTR,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);
    let mut info: *mut UNIVERSAL_NAME_INFOW;
    let mut sz: DWORD;
    let mut longsz: DWORD;
    let mut path: *mut WCHAR;
    let mut new_path: *mut WCHAR;
    let mut res: DWORD;

    if image.is_null() || *image.offset(0 as isize) == 0 {
        return E_INVALIDARG;
    }

    sz = 0;
    res = WNetGetUniversalNameW(image, UNIVERSAL_NAME_INFO_LEVEL, core::ptr::null_mut(), &mut sz);
    if res == WN_MORE_DATA {
        path = malloc(sz as usize) as *mut WCHAR;
        if path.is_null() {
            return E_OUTOFMEMORY;
        }

        info = &mut path as *mut *mut WCHAR as *mut UNIVERSAL_NAME_INFOW;
        res = WNetGetUniversalNameW(image, UNIVERSAL_NAME_INFO_LEVEL, &mut info as *mut _ as LPVOID, &mut sz);
        if res == NO_ERROR {
            SysFreeString((*This).filename);
            (*This).filename = SysAllocString((*info).lpUniversalName);
        }
        free(path as *mut core::ffi::c_void);
        return HRESULT_FROM_WIN32!(res);
    }

    sz = GetFullPathNameW(image, 0, core::ptr::null_mut(), core::ptr::null_mut());
    sz += 1;
    path = malloc(sz as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if path.is_null() {
        return E_OUTOFMEMORY;
    }
    GetFullPathNameW(image, sz, path, core::ptr::null_mut());

    longsz = GetLongPathNameW(path, path, sz);
    if longsz > sz {
        new_path = realloc(path as *mut core::ffi::c_void, longsz as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if new_path.is_null() {
            free(path as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
        path = new_path;
        GetLongPathNameW(path, path, longsz);
    }

    SysFreeString((*This).filename);
    (*This).filename = SysAllocString(path);
    free(path as *mut core::ffi::c_void);
    return if !(*This).filename.is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "system" fn fw_app_get_IpVersion(
    iface: *mut INetFwAuthorizedApplication,
    ipVersion: *mut NET_FW_IP_VERSION,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    if ipVersion.is_null() {
        return E_POINTER;
    }
    *ipVersion = NET_FW_IP_VERSION_ANY;
    return S_OK;
}
unsafe extern "system" fn fw_app_put_IpVersion(
    iface: *mut INetFwAuthorizedApplication,
    ipVersion: NET_FW_IP_VERSION,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    S_OK
}
unsafe extern "system" fn fw_app_get_Scope(
    iface: *mut INetFwAuthorizedApplication,
    scope: *mut NET_FW_SCOPE,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn fw_app_put_Scope(
    iface: *mut INetFwAuthorizedApplication,
    scope: NET_FW_SCOPE,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    S_OK
}
unsafe extern "system" fn fw_app_get_RemoteAddresses(
    iface: *mut INetFwAuthorizedApplication,
    remoteAddrs: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    FIXME!("%p, %p\n", This, remoteAddrs);
    return E_NOTIMPL;
}

unsafe extern "system" fn fw_app_put_RemoteAddresses(
    iface: *mut INetFwAuthorizedApplication,
    remoteAddrs: BSTR,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);
    E_NOTIMPL
}

unsafe extern "system" fn fw_app_get_Enabled(
    iface: *mut INetFwAuthorizedApplication,
    enabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);

    *enabled = VARIANT_FALSE;
    return S_OK;
}
unsafe extern "system" fn fw_app_put_Enabled(
    iface: *mut INetFwAuthorizedApplication,
    enabled: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_app = impl_from_INetFwAuthorizedApplication(iface);
    WINE_FIXME!("%p, %d\n", This, enabled as i32);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn NetFwAuthorizedApplication_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    let mut fa: *mut fw_app = core::ptr::null_mut::<fw_app>();

    fa = malloc(core::mem::size_of::<fw_app>() as usize) as *mut fw_app;
    if fa.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fa).INetFwAuthorizedApplication_iface.lpVtbl =
        core::ptr::addr_of!(fw_app_vtbl) as *const INetFwAuthorizedApplicationVtbl;
    (*fa).refs = 1;
    (*fa).filename = core::ptr::null_mut();

    *ppObj = core::ptr::addr_of_mut!((*fa).INetFwAuthorizedApplication_iface) as LPVOID;

    return S_OK;
}

unsafe extern "C" fn impl_from_INetFwAuthorizedApplications(
    iface: *mut INetFwAuthorizedApplications,
) -> *mut fw_apps {
    CONTAINING_RECORD!(iface, fw_apps, INetFwAuthorizedApplications_iface)
}

unsafe extern "system" fn fw_apps_AddRef(iface: *mut INetFwAuthorizedApplications) -> ULONG {
    let fw_apps: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*fw_apps).refs) as *mut LONG) as ULONG;
}

unsafe extern "system" fn fw_apps_Release(iface: *mut INetFwAuthorizedApplications) -> ULONG {
    let fw_apps: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*fw_apps).refs as *mut LONG);
    if refs == 0 {
        free(fw_apps as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}
unsafe extern "system" fn fw_apps_QueryInterface(
    iface: *mut INetFwAuthorizedApplications,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);

    if IsEqualGUID!(riid, &raw const IID_INetFwAuthorizedApplications)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwAuthorizedApplications_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn fw_apps_GetTypeInfoCount(
    iface: *mut INetFwAuthorizedApplications,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_apps_GetTypeInfo(
    iface: *mut INetFwAuthorizedApplications,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);
    return get_typeinfo(INetFwAuthorizedApplications_tid, ppTInfo);
}

unsafe extern "system" fn fw_apps_GetIDsOfNames(
    iface: *mut INetFwAuthorizedApplications,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);
    let mut typeinfo_local: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwAuthorizedApplications_tid, &mut typeinfo_local);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo_local, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo_local);
    }
    return hr;
}

unsafe extern "system" fn fw_apps_Invoke(
    iface: *mut INetFwAuthorizedApplications,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);
    let mut typeinfo_local: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwAuthorizedApplications_tid, &mut typeinfo_local);
    if ((hr) >= 0) {
        hr = ITypeInfo_Invoke(
            typeinfo_local,
            core::ptr::addr_of_mut!((*This).INetFwAuthorizedApplications_iface) as *mut _,
            dispIdMember,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo_local);
    }
    return hr;
}
unsafe extern "system" fn fw_apps_get_Count(
    iface: *mut INetFwAuthorizedApplications,
    count: *mut LONG,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);

    WINE_FIXME!("%p, %p\n", This, count);
    E_NOTIMPL
}
unsafe extern "system" fn fw_apps_Add(
    iface: *mut INetFwAuthorizedApplications,
    app: *mut INetFwAuthorizedApplication,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);

    WINE_FIXME!("%p, %p\n", This, app);
    return S_OK;
}
unsafe extern "system" fn fw_apps_Remove(
    iface: *mut INetFwAuthorizedApplications,
    imageFileName: BSTR,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);
    WINE_FIXME!("%p, %s\n", This, debugstr_w(imageFileName as *const WCHAR));
    S_OK
}
unsafe extern "system" fn fw_apps_Item(
    iface: *mut INetFwAuthorizedApplications,
    imageFileName: BSTR,
    app: *mut *mut INetFwAuthorizedApplication,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);
    let _ = This;
    let _ = imageFileName;
    return NetFwAuthorizedApplication_create(
        core::ptr::null_mut::<IUnknown>(),
        app as *mut LPVOID,
    );
}
unsafe extern "system" fn fw_apps_get__NewEnum(
    iface: *mut INetFwAuthorizedApplications,
    newEnum: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut fw_apps = impl_from_INetFwAuthorizedApplications(iface);

    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn NetFwAuthorizedApplications_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    let mut fa: *mut fw_apps = core::ptr::null_mut::<fw_apps>();

    fa = malloc(core::mem::size_of::<fw_apps>() as usize) as *mut fw_apps;
    if fa.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fa).INetFwAuthorizedApplications_iface.lpVtbl =
        core::ptr::addr_of!(fw_apps_vtbl) as *const INetFwAuthorizedApplicationsVtbl;
    (*fa).refs = 1;

    *ppObj = core::ptr::addr_of_mut!((*fa).INetFwAuthorizedApplications_iface) as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from apps.c by vtbl_gen.py
/// apps.c:411 `static const INetFwAuthorizedApplicationVtbl fw_app_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_app_vtbl: INetFwAuthorizedApplicationVtbl = INetFwAuthorizedApplicationVtbl {
    QueryInterface: Some(fw_app_QueryInterface),
    AddRef: Some(fw_app_AddRef),
    Release: Some(fw_app_Release),
    GetTypeInfoCount: Some(fw_app_GetTypeInfoCount),
    GetTypeInfo: Some(fw_app_GetTypeInfo),
    GetIDsOfNames: Some(fw_app_GetIDsOfNames),
    Invoke: Some(fw_app_Invoke),
    get_Name: Some(fw_app_get_Name),
    put_Name: Some(fw_app_put_Name),
    get_ProcessImageFileName: Some(fw_app_get_ProcessImageFileName),
    put_ProcessImageFileName: Some(fw_app_put_ProcessImageFileName),
    get_IpVersion: Some(fw_app_get_IpVersion),
    put_IpVersion: Some(fw_app_put_IpVersion),
    get_Scope: Some(fw_app_get_Scope),
    put_Scope: Some(fw_app_put_Scope),
    get_RemoteAddresses: Some(fw_app_get_RemoteAddresses),
    put_RemoteAddresses: Some(fw_app_put_RemoteAddresses),
    get_Enabled: Some(fw_app_get_Enabled),
    put_Enabled: Some(fw_app_put_Enabled),
};

/// apps.c:631 `static const INetFwAuthorizedApplicationsVtbl fw_apps_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_apps_vtbl: INetFwAuthorizedApplicationsVtbl = INetFwAuthorizedApplicationsVtbl {
    QueryInterface: Some(fw_apps_QueryInterface),
    AddRef: Some(fw_apps_AddRef),
    Release: Some(fw_apps_Release),
    GetTypeInfoCount: Some(fw_apps_GetTypeInfoCount),
    GetTypeInfo: Some(fw_apps_GetTypeInfo),
    GetIDsOfNames: Some(fw_apps_GetIDsOfNames),
    Invoke: Some(fw_apps_Invoke),
    get_Count: Some(fw_apps_get_Count),
    Add: Some(fw_apps_Add),
    Remove: Some(fw_apps_Remove),
    Item: Some(fw_apps_Item),
    get__NewEnum: Some(fw_apps_get__NewEnum),
};
