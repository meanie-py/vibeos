use crate::hnetcfg::port::NetFwOpenPorts_create;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_service {
    pub INetFwService_iface: INetFwService,
    pub refs: LONG,
}

pub type Pfw_service = *mut fw_service;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_services {
    pub INetFwServices_iface: INetFwServices,
    pub refs: LONG,
}

pub type Pfw_services = *mut fw_services;

unsafe extern "C" fn impl_from_INetFwService(iface: *mut INetFwService) -> *mut fw_service {
    CONTAINING_RECORD!(iface, fw_service, INetFwService_iface)
}

unsafe extern "system" fn fw_service_AddRef(iface: *mut INetFwService) -> ULONG {
    let fw_service: *mut fw_service = impl_from_INetFwService(iface);
    return InterlockedIncrement(&raw mut (*fw_service).refs as *mut LONG) as ULONG;
}

unsafe extern "system" fn fw_service_Release(iface: *mut INetFwService) -> ULONG {
    let fw_service: *mut fw_service = impl_from_INetFwService(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*fw_service).refs));
    if refs == 0 {
        free(fw_service as *mut core::ffi::c_void);
    }
    refs as ULONG
}

unsafe extern "system" fn fw_service_QueryInterface(
    iface: *mut INetFwService,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    if IsEqualGUID!(riid, &raw const IID_INetFwService)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwService_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn fw_service_GetTypeInfoCount(
    iface: *mut INetFwService,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    let _ = pctinfo;
    E_NOTIMPL
}

unsafe extern "system" fn fw_service_GetTypeInfo(
    iface: *mut INetFwService,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn fw_service_GetIDsOfNames(
    iface: *mut INetFwService,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut fw_service = impl_from_INetFwService(iface);
    let _ = (riid, rgszNames, cNames, lcid, rgDispId);
    E_NOTIMPL
}
unsafe extern "system" fn fw_service_Invoke(
    iface: *mut INetFwService,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn fw_service_get_Name(
    iface: *mut INetFwService,
    name: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);
    E_NOTIMPL
}
unsafe extern "system" fn fw_service_get_Type(
    iface: *mut INetFwService,
    type_: *mut NET_FW_SERVICE_TYPE,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    let _ = type_;
    return E_NOTIMPL;
}
unsafe extern "system" fn fw_service_get_Customized(
    iface: *mut INetFwService,
    customized: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    E_NOTIMPL
}
unsafe extern "system" fn fw_service_get_IpVersion(
    iface: *mut INetFwService,
    ipVersion: *mut NET_FW_IP_VERSION,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn fw_service_put_IpVersion(
    iface: *mut INetFwService,
    ipVersion: NET_FW_IP_VERSION,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn fw_service_get_Scope(
    iface: *mut INetFwService,
    scope: *mut NET_FW_SCOPE,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_service_put_Scope(
    iface: *mut INetFwService,
    scope: NET_FW_SCOPE,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);
    E_NOTIMPL
}

unsafe extern "system" fn fw_service_get_RemoteAddresses(
    iface: *mut INetFwService,
    remoteAddrs: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn fw_service_put_RemoteAddresses(
    iface: *mut INetFwService,
    remoteAddrs: BSTR,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);
    WINE_FIXME!("%p %s\n", This, debugstr_w(remoteAddrs as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn fw_service_get_Enabled(
    iface: *mut INetFwService,
    enabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    E_NOTIMPL
}
unsafe extern "system" fn fw_service_put_Enabled(
    iface: *mut INetFwService,
    enabled: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_service_get_GloballyOpenPorts(
    iface: *mut INetFwService,
    openPorts: *mut *mut INetFwOpenPorts,
) -> HRESULT {
    let This: *mut fw_service = impl_from_INetFwService(iface);

    return NetFwOpenPorts_create(core::ptr::null_mut(), openPorts as *mut LPVOID);
}

unsafe extern "C" fn NetFwService_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    let mut fp: *mut fw_service;

    fp = malloc(core::mem::size_of::<fw_service>()) as *mut fw_service;
    if fp.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fp).INetFwService_iface.lpVtbl = &raw const fw_service_vtbl;
    (*fp).refs = 1;

    *ppObj = &raw mut (*fp).INetFwService_iface as LPVOID;

    return S_OK;
}

unsafe extern "C" fn impl_from_INetFwServices(iface: *mut INetFwServices) -> *mut fw_services {
    return CONTAINING_RECORD!(iface, fw_services, INetFwServices_iface);
}

unsafe extern "system" fn fw_services_AddRef(iface: *mut INetFwServices) -> ULONG {
    let fw_services: *mut fw_services = impl_from_INetFwServices(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*fw_services).refs)) as ULONG;
}

unsafe extern "system" fn fw_services_Release(iface: *mut INetFwServices) -> ULONG {
    let fw_services: *mut fw_services = impl_from_INetFwServices(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*fw_services).refs));
    if refs == 0 {
        free(fw_services as *mut core::ffi::c_void);
    }
    refs as ULONG
}

unsafe extern "system" fn fw_services_QueryInterface(
    iface: *mut INetFwServices,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_services = impl_from_INetFwServices(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_INetFwServices))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwServices_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn fw_services_GetTypeInfoCount(
    iface: *mut INetFwServices,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut fw_services = impl_from_INetFwServices(iface);
    let _ = pctinfo;
    E_NOTIMPL
}

unsafe extern "system" fn fw_services_GetTypeInfo(
    iface: *mut INetFwServices,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_services = impl_from_INetFwServices(iface);

    E_NOTIMPL
}
unsafe extern "system" fn fw_services_GetIDsOfNames(
    iface: *mut INetFwServices,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_services = impl_from_INetFwServices(iface);
    WINE_FIXME!("%p %s %p %u %lu %p\n", This, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    return E_NOTIMPL;
}

unsafe extern "system" fn fw_services_Invoke(
    iface: *mut INetFwServices,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_services = impl_from_INetFwServices(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_services_get_Count(
    iface: *mut INetFwServices,
    count: *mut LONG,
) -> HRESULT {
    let This: *mut fw_services = impl_from_INetFwServices(iface);

    *count = 0;
    return S_OK;
}
unsafe extern "system" fn fw_services_Item(
    iface: *mut INetFwServices,
    svcType: NET_FW_SERVICE_TYPE,
    service: *mut *mut INetFwService,
) -> HRESULT {
    let This: *mut fw_services = impl_from_INetFwServices(iface);
    return NetFwService_create(core::ptr::null_mut(), service as *mut LPVOID);
}

unsafe extern "system" fn fw_services_get__NewEnum(
    iface: *mut INetFwServices,
    newEnum: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut fw_services = impl_from_INetFwServices(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn NetFwServices_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    let mut fp: *mut fw_services;

    fp = malloc(core::mem::size_of::<fw_services>()) as *mut fw_services;
    if fp.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fp).INetFwServices_iface.lpVtbl = &raw const fw_services_vtbl as *const INetFwServicesVtbl;
    (*fp).refs = 1;

    *ppObj = &raw mut (*fp).INetFwServices_iface as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from service.c by vtbl_gen.py
/// service.c:264 `static const INetFwServiceVtbl fw_service_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_service_vtbl: INetFwServiceVtbl = INetFwServiceVtbl {
    QueryInterface: Some(fw_service_QueryInterface),
    AddRef: Some(fw_service_AddRef),
    Release: Some(fw_service_Release),
    GetTypeInfoCount: Some(fw_service_GetTypeInfoCount),
    GetTypeInfo: Some(fw_service_GetTypeInfo),
    GetIDsOfNames: Some(fw_service_GetIDsOfNames),
    Invoke: Some(fw_service_Invoke),
    get_Name: Some(fw_service_get_Name),
    get_Type: Some(fw_service_get_Type),
    get_Customized: Some(fw_service_get_Customized),
    get_IpVersion: Some(fw_service_get_IpVersion),
    put_IpVersion: Some(fw_service_put_IpVersion),
    get_Scope: Some(fw_service_get_Scope),
    put_Scope: Some(fw_service_put_Scope),
    get_RemoteAddresses: Some(fw_service_get_RemoteAddresses),
    put_RemoteAddresses: Some(fw_service_put_RemoteAddresses),
    get_Enabled: Some(fw_service_get_Enabled),
    put_Enabled: Some(fw_service_put_Enabled),
    get_GloballyOpenPorts: Some(fw_service_get_GloballyOpenPorts),
};

/// service.c:447 `static const INetFwServicesVtbl fw_services_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_services_vtbl: INetFwServicesVtbl = INetFwServicesVtbl {
    QueryInterface: Some(fw_services_QueryInterface),
    AddRef: Some(fw_services_AddRef),
    Release: Some(fw_services_Release),
    GetTypeInfoCount: Some(fw_services_GetTypeInfoCount),
    GetTypeInfo: Some(fw_services_GetTypeInfo),
    GetIDsOfNames: Some(fw_services_GetIDsOfNames),
    Invoke: Some(fw_services_Invoke),
    get_Count: Some(fw_services_get_Count),
    Item: Some(fw_services_Item),
    get__NewEnum: Some(fw_services_get__NewEnum),
};
