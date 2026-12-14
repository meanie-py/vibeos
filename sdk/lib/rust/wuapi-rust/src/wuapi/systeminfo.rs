use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wuapi): debug channel "wuapi" is handled by the crate's DPRINT/TRACE macros.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct systeminfo {
    pub ISystemInformation_iface: ISystemInformation,
    pub refs: LONG,
}

unsafe extern "C" fn impl_from_ISystemInformation(iface: *mut ISystemInformation) -> *mut systeminfo {
    return CONTAINING_RECORD!(iface, systeminfo, ISystemInformation_iface);
}

unsafe extern "system" fn systeminfo_AddRef(iface: *mut ISystemInformation) -> ULONG {
    let mut This: *mut systeminfo = impl_from_ISystemInformation(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refs) as *mut i32) as ULONG;
}

unsafe extern "system" fn systeminfo_Release(iface: *mut ISystemInformation) -> ULONG {
    let This: *mut systeminfo = impl_from_ISystemInformation(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refs) as *mut core::ffi::c_long) as LONG;
    if refs == 0 {
        WINE_TRACE!("destroying %p\n", This);
        HeapFree(GetProcessHeap(), 0 as DWORD, This as PVOID);
    }
    return refs as ULONG;
}

unsafe extern "system" fn systeminfo_QueryInterface(
    iface: *mut ISystemInformation,
    riid: REFIID,
    ppvObject: *mut LPVOID,
) -> HRESULT {
    let This: *mut systeminfo = impl_from_ISystemInformation(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISystemInformation)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as LPVOID;
    } else {
        return E_NOINTERFACE;
    }
    ISystemInformation_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn systeminfo_GetTypeInfoCount(
    iface: *mut ISystemInformation,
    pctinfo: *mut UINT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn systeminfo_GetTypeInfo(
    iface: *mut ISystemInformation,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn systeminfo_GetIDsOfNames(
    iface: *mut ISystemInformation,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn systeminfo_Invoke(
    iface: *mut ISystemInformation,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn systeminfo_get_OemHardwareSupportLink(
    iface: *mut ISystemInformation,
    retval: *mut BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "system" fn systeminfo_get_RebootRequired(iface: *mut ISystemInformation, retval: *mut VARIANT_BOOL) -> HRESULT {
    *retval = VARIANT_FALSE;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn SystemInformation_create(ppObj: *mut LPVOID) -> HRESULT {
    let mut info: *mut systeminfo;

    info = HeapAlloc(GetProcessHeap(), 0, (core::mem::size_of::<systeminfo>()) as SIZE_T) as *mut systeminfo;
    if info.is_null() {
        return E_OUTOFMEMORY;
    }

    (*info).ISystemInformation_iface.lpVtbl = &raw const systeminfo_vtbl as *const ISystemInformationVtbl;
    (*info).refs = 1;

    *ppObj = &raw mut (*info).ISystemInformation_iface as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from systeminfo.c by vtbl_gen.py
/// systeminfo.c:133 `static const ISystemInformationVtbl systeminfo_vtbl`  (slot order: rust:types_amd64.rs)
pub static systeminfo_vtbl: ISystemInformationVtbl = ISystemInformationVtbl {
    QueryInterface: Some(systeminfo_QueryInterface),
    AddRef: Some(systeminfo_AddRef),
    Release: Some(systeminfo_Release),
    GetTypeInfoCount: Some(systeminfo_GetTypeInfoCount),
    GetTypeInfo: Some(systeminfo_GetTypeInfo),
    GetIDsOfNames: Some(systeminfo_GetIDsOfNames),
    Invoke: Some(systeminfo_Invoke),
    get_OemHardwareSupportLink: Some(systeminfo_get_OemHardwareSupportLink),
    get_RebootRequired: Some(systeminfo_get_RebootRequired),
};
