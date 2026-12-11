use crate::hnetcfg::apps::NetFwAuthorizedApplications_create;
use crate::hnetcfg::port::NetFwOpenPorts_create;
use crate::hnetcfg::service::NetFwServices_create;
use crate::hnetcfg::apps::get_typeinfo;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_profile {
    pub INetFwProfile_iface: INetFwProfile,
    pub refs: LONG,
}
pub type Pfw_profile = *mut fw_profile;
unsafe extern "C" fn impl_from_INetFwProfile(iface: *mut INetFwProfile) -> *mut fw_profile {
    CONTAINING_RECORD!(iface, fw_profile, INetFwProfile_iface)
}
unsafe extern "system" fn fw_profile_AddRef(iface: *mut INetFwProfile) -> ULONG {
    let fw_profile: *mut fw_profile = impl_from_INetFwProfile(iface);
    return InterlockedIncrement(&raw mut (*fw_profile).refs as *mut LONG) as ULONG;
}

unsafe extern "system" fn fw_profile_Release(iface: *mut INetFwProfile) -> ULONG {
    let fw_profile: *mut fw_profile = impl_from_INetFwProfile(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*fw_profile).refs);
    if refs == 0 {
        free(fw_profile as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn fw_profile_QueryInterface(
    iface: *mut INetFwProfile,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    if IsEqualGUID!(riid, &raw const IID_INetFwProfile)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwProfile_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn fw_profile_GetTypeInfoCount(
    iface: *mut INetFwProfile,
    pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut fw_profile = impl_from_INetFwProfile(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn fw_profile_GetTypeInfo(
    iface: *mut INetFwProfile,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);
    TRACE!("%p %u %lu %p\n", This, iTInfo, lcid, ppTInfo);
    return get_typeinfo(INetFwProfile_tid, ppTInfo);
}
unsafe extern "system" fn fw_profile_GetIDsOfNames(
    iface: *mut INetFwProfile,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwProfile_tid, &raw mut typeinfo);
    if 0 <= hr {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn fw_profile_Invoke(
    iface: *mut INetFwProfile,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p %ld %s %ld %d %p %p %p %p\n", This, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);

    hr = get_typeinfo(INetFwProfile_tid, &mut typeinfo);
    if hr >= 0 as HRESULT {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*This).INetFwProfile_iface) as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn fw_profile_get_Type(
    mut iface: *mut INetFwProfile,
    mut type_0: *mut NET_FW_PROFILE_TYPE,
) -> HRESULT {
    let mut This: *mut fw_profile = impl_from_INetFwProfile(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn fw_profile_get_FirewallEnabled(
    iface: *mut INetFwProfile,
    enabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    *enabled = VARIANT_FALSE;
    return S_OK;
}

unsafe extern "system" fn fw_profile_put_FirewallEnabled(
    iface: *mut INetFwProfile,
    enabled: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_profile_get_ExceptionsNotAllowed(
    iface: *mut INetFwProfile,
    notAllowed: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_profile_put_ExceptionsNotAllowed(
    iface: *mut INetFwProfile,
    notAllowed: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn fw_profile_get_NotificationsDisabled(
    iface: *mut INetFwProfile,
    disabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    E_NOTIMPL
}
unsafe extern "system" fn fw_profile_put_NotificationsDisabled(
    iface: *mut INetFwProfile,
    disabled: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_profile_get_UnicastResponsesToMulticastBroadcastDisabled(
    iface: *mut INetFwProfile,
    disabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    E_NOTIMPL
}
unsafe extern "system" fn fw_profile_put_UnicastResponsesToMulticastBroadcastDisabled(
    iface: *mut INetFwProfile,
    disabled: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    E_NOTIMPL
}
unsafe extern "system" fn fw_profile_get_RemoteAdminSettings(
    mut iface: *mut INetFwProfile,
    mut remoteAdminSettings: *mut *mut INetFwRemoteAdminSettings,
) -> HRESULT {
    let mut This: *mut fw_profile = impl_from_INetFwProfile(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn fw_profile_get_IcmpSettings(
    iface: *mut INetFwProfile,
    icmpSettings: *mut *mut INetFwIcmpSettings,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_profile_get_GloballyOpenPorts(
    iface: *mut INetFwProfile,
    openPorts: *mut *mut INetFwOpenPorts,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    return NetFwOpenPorts_create(core::ptr::null_mut(), openPorts as *mut LPVOID);
}

unsafe extern "system" fn fw_profile_get_Services(
    iface: *mut INetFwProfile,
    Services: *mut *mut INetFwServices,
) -> HRESULT {
    let mut This: *mut fw_profile = impl_from_INetFwProfile(iface);

    return NetFwServices_create(core::ptr::null_mut(), Services as *mut LPVOID);
}

unsafe extern "system" fn fw_profile_get_AuthorizedApplications(
    iface: *mut INetFwProfile,
    apps: *mut *mut INetFwAuthorizedApplications,
) -> HRESULT {
    let This: *mut fw_profile = impl_from_INetFwProfile(iface);

    return NetFwAuthorizedApplications_create(core::ptr::null_mut(), apps as *mut LPVOID);
}
#[no_mangle]
pub unsafe extern "C" fn NetFwProfile_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    let mut fp: *mut fw_profile;

    fp = malloc(core::mem::size_of::<fw_profile>()) as *mut fw_profile;
    if fp.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fp).INetFwProfile_iface.lpVtbl = &raw const fw_profile_vtbl as *const INetFwProfileVtbl;
    (*fp).refs = 1;

    *ppObj = &raw mut (*fp).INetFwProfile_iface as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from profile.c by vtbl_gen.py
/// profile.c:306 `static const INetFwProfileVtbl fw_profile_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_profile_vtbl: INetFwProfileVtbl = INetFwProfileVtbl {
    QueryInterface: Some(fw_profile_QueryInterface),
    AddRef: Some(fw_profile_AddRef),
    Release: Some(fw_profile_Release),
    GetTypeInfoCount: Some(fw_profile_GetTypeInfoCount),
    GetTypeInfo: Some(fw_profile_GetTypeInfo),
    GetIDsOfNames: Some(fw_profile_GetIDsOfNames),
    Invoke: Some(fw_profile_Invoke),
    get_Type: Some(fw_profile_get_Type),
    get_FirewallEnabled: Some(fw_profile_get_FirewallEnabled),
    put_FirewallEnabled: Some(fw_profile_put_FirewallEnabled),
    get_ExceptionsNotAllowed: Some(fw_profile_get_ExceptionsNotAllowed),
    put_ExceptionsNotAllowed: Some(fw_profile_put_ExceptionsNotAllowed),
    get_NotificationsDisabled: Some(fw_profile_get_NotificationsDisabled),
    put_NotificationsDisabled: Some(fw_profile_put_NotificationsDisabled),
    get_UnicastResponsesToMulticastBroadcastDisabled: Some(fw_profile_get_UnicastResponsesToMulticastBroadcastDisabled),
    put_UnicastResponsesToMulticastBroadcastDisabled: Some(fw_profile_put_UnicastResponsesToMulticastBroadcastDisabled),
    get_RemoteAdminSettings: Some(fw_profile_get_RemoteAdminSettings),
    get_IcmpSettings: Some(fw_profile_get_IcmpSettings),
    get_GloballyOpenPorts: Some(fw_profile_get_GloballyOpenPorts),
    get_Services: Some(fw_profile_get_Services),
    get_AuthorizedApplications: Some(fw_profile_get_AuthorizedApplications),
};
