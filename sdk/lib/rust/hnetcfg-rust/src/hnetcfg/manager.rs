use crate::hnetcfg::policy::NetFwPolicy_create;
use crate::hnetcfg::apps::get_typeinfo;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_manager {
    pub INetFwMgr_iface: INetFwMgr,
    pub refs: LONG,
}

pub type Pfw_manager = *mut fw_manager;

unsafe extern "C" fn impl_from_INetFwMgr(iface: *mut INetFwMgr) -> *mut fw_manager {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(fw_manager, INetFwMgr_iface) as ULONG_PTR,
    ) as *mut fw_manager;
}

unsafe extern "system" fn fw_manager_AddRef(iface: *mut INetFwMgr) -> ULONG {
    let fw_manager: *mut fw_manager = impl_from_INetFwMgr(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*fw_manager).refs) as *mut LONG) as ULONG;
}
unsafe extern "system" fn fw_manager_Release(iface: *mut INetFwMgr) -> ULONG {
    let fw_manager: *mut fw_manager = impl_from_INetFwMgr(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*fw_manager).refs as *mut LONG) as LONG;
    if refs == 0 {
        free(fw_manager as *mut core::ffi::c_void);
    }
    refs as ULONG
}

unsafe extern "system" fn fw_manager_QueryInterface(
    iface: *mut INetFwMgr,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_manager = impl_from_INetFwMgr(iface);

    if IsEqualGUID!(riid, &raw const IID_INetFwMgr)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwMgr_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn fw_manager_GetTypeInfoCount(
    iface: *mut INetFwMgr,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut fw_manager = impl_from_INetFwMgr(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn fw_manager_GetTypeInfo(
    iface: *mut INetFwMgr,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_manager = impl_from_INetFwMgr(iface);

    return get_typeinfo(INetFwMgr_tid, ppTInfo);
}
unsafe extern "system" fn fw_manager_GetIDsOfNames(
    iface: *mut INetFwMgr,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_manager = impl_from_INetFwMgr(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwMgr_tid, &raw mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn fw_manager_Invoke(
    iface: *mut INetFwMgr,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_manager = impl_from_INetFwMgr(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwMgr_tid, &raw mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_Invoke(
            typeinfo,
            (&raw mut (*This).INetFwMgr_iface).cast(),
            dispIdMember,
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

unsafe extern "system" fn fw_manager_get_LocalPolicy(
    iface: *mut INetFwMgr,
    localPolicy: *mut *mut INetFwPolicy,
) -> HRESULT {
    let This: *mut fw_manager = impl_from_INetFwMgr(iface);

    return NetFwPolicy_create(core::ptr::null_mut(), localPolicy as *mut LPVOID);
}
unsafe extern "system" fn fw_manager_get_CurrentProfileType(
    iface: *mut INetFwMgr,
    profileType: *mut NET_FW_PROFILE_TYPE,
) -> HRESULT {
    let This: *mut fw_manager = impl_from_INetFwMgr(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_manager_RestoreDefaults(iface: *mut INetFwMgr) -> HRESULT {
    let mut This: *mut fw_manager = impl_from_INetFwMgr(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn fw_manager_IsPortAllowed(
    iface: *mut INetFwMgr,
    imageFileName: BSTR,
    ipVersion: NET_FW_IP_VERSION,
    portNumber: LONG,
    localAddress: BSTR,
    ipProtocol: NET_FW_IP_PROTOCOL,
    allowed: *mut VARIANT,
    restricted: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut fw_manager = impl_from_INetFwMgr(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn fw_manager_IsIcmpTypeAllowed(
    iface: *mut INetFwMgr,
    ipVersion: NET_FW_IP_VERSION,
    localAddress: BSTR,
    type_: BYTE,
    allowed: *mut VARIANT,
    restricted: *mut VARIANT,
) -> HRESULT {
    let This: *mut fw_manager = impl_from_INetFwMgr(iface);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn NetFwMgr_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    let mut fm: *mut fw_manager = core::ptr::null_mut();

    fm = (malloc(core::mem::size_of::<fw_manager>())).cast();
    if fm.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fm).INetFwMgr_iface.lpVtbl = &raw const fw_manager_vtbl as *const INetFwMgrVtbl;
    (*fm).refs = 1;

    *ppObj = &raw mut (*fm).INetFwMgr_iface as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from manager.c by vtbl_gen.py
/// manager.c:225 `static const INetFwMgrVtbl fw_manager_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_manager_vtbl: INetFwMgrVtbl = INetFwMgrVtbl {
    QueryInterface: Some(fw_manager_QueryInterface),
    AddRef: Some(fw_manager_AddRef),
    Release: Some(fw_manager_Release),
    GetTypeInfoCount: Some(fw_manager_GetTypeInfoCount),
    GetTypeInfo: Some(fw_manager_GetTypeInfo),
    GetIDsOfNames: Some(fw_manager_GetIDsOfNames),
    Invoke: Some(fw_manager_Invoke),
    get_LocalPolicy: Some(fw_manager_get_LocalPolicy),
    get_CurrentProfileType: Some(fw_manager_get_CurrentProfileType),
    RestoreDefaults: Some(fw_manager_RestoreDefaults),
    IsPortAllowed: Some(fw_manager_IsPortAllowed),
    IsIcmpTypeAllowed: Some(fw_manager_IsIcmpTypeAllowed),
};
