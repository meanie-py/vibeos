use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wuapi);

#[repr(C)]
#[derive(Copy, Clone)]
pub struct automatic_updates {
    pub IAutomaticUpdates_iface: IAutomaticUpdates,
    pub refs: LONG,
}

unsafe extern "C" fn impl_from_IAutomaticUpdates(mut iface: *mut IAutomaticUpdates) -> *mut automatic_updates {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(automatic_updates, IAutomaticUpdates_iface)) as *mut automatic_updates;
}

unsafe extern "system" fn automatic_updates_AddRef(iface: *mut IAutomaticUpdates) -> ULONG {
    let automatic_updates: *mut automatic_updates = impl_from_IAutomaticUpdates(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*automatic_updates).refs)) as ULONG;
}

unsafe extern "system" fn automatic_updates_Release(iface: *mut IAutomaticUpdates) -> ULONG {
    let automatic_updates = impl_from_IAutomaticUpdates(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*automatic_updates).refs));
    if refs == 0 {
        HeapFree(GetProcessHeap(), 0 as DWORD, automatic_updates as PVOID);
    }
    return refs as ULONG;
}

unsafe extern "system" fn automatic_updates_QueryInterface(
    iface: *mut IAutomaticUpdates,
    riid: *const GUID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut automatic_updates = impl_from_IAutomaticUpdates(iface);
    WINE_TRACE!("%p %s %p\n", This, debugstr_guid(riid), ppvObject);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IAutomaticUpdates)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        WINE_FIXME!("interface %s not implemented\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }
    IAutomaticUpdates_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn automatic_updates_GetTypeInfoCount(
    iface: *mut IAutomaticUpdates,
    pctinfo: *mut UINT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn automatic_updates_GetTypeInfo(
    iface: *mut IAutomaticUpdates,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn automatic_updates_GetIDsOfNames(
    iface: *mut IAutomaticUpdates,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn automatic_updates_Invoke(
    iface: *mut IAutomaticUpdates,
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
unsafe extern "system" fn automatic_updates_DetectNow(
    This: *mut IAutomaticUpdates,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn automatic_updates_Pause(This: *mut IAutomaticUpdates) -> HRESULT {
    FIXME!("\n");
    S_OK
}
unsafe extern "system" fn automatic_updates_Resume(This: *mut IAutomaticUpdates) -> HRESULT {
    FIXME!("\n");
    S_OK
}
unsafe extern "system" fn automatic_updates_ShowSettingsDialog(
    This: *mut IAutomaticUpdates,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn automatic_updates_EnableService(
    This: *mut IAutomaticUpdates,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn automatic_updates_get_ServiceEnabled(
    This: *mut IAutomaticUpdates,
    retval: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("%p\n", retval);
    E_NOTIMPL
}
unsafe extern "system" fn automatic_updates_get_Settings(
    This: *mut IAutomaticUpdates,
    retval: *mut *mut IAutomaticUpdatesSettings,
) -> HRESULT {
    FIXME!("%p\n", retval);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn AutomaticUpdates_create(mut ppObj: *mut LPVOID) -> HRESULT {
    let mut updates: *mut automatic_updates;

    updates = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<automatic_updates>() as SIZE_T) as *mut automatic_updates;
    if updates.is_null() {
        return E_OUTOFMEMORY;
    }

    (*updates).IAutomaticUpdates_iface.lpVtbl = core::ptr::addr_of!(automatic_updates_vtbl) as *const IAutomaticUpdatesVtbl;
    (*updates).refs = 1;

    *ppObj = core::ptr::addr_of_mut!((*updates).IAutomaticUpdates_iface) as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from updates.c by vtbl_gen.py
/// updates.c:187 `static const IAutomaticUpdatesVtbl automatic_updates_vtbl`  (slot order: rust:types_amd64.rs)
pub static automatic_updates_vtbl: IAutomaticUpdatesVtbl = IAutomaticUpdatesVtbl {
    QueryInterface: Some(automatic_updates_QueryInterface),
    AddRef: Some(automatic_updates_AddRef),
    Release: Some(automatic_updates_Release),
    GetTypeInfoCount: Some(automatic_updates_GetTypeInfoCount),
    GetTypeInfo: Some(automatic_updates_GetTypeInfo),
    GetIDsOfNames: Some(automatic_updates_GetIDsOfNames),
    Invoke: Some(automatic_updates_Invoke),
    DetectNow: Some(automatic_updates_DetectNow),
    Pause: Some(automatic_updates_Pause),
    Resume: Some(automatic_updates_Resume),
    ShowSettingsDialog: Some(automatic_updates_ShowSettingsDialog),
    get_Settings: Some(automatic_updates_get_Settings),
    get_ServiceEnabled: Some(automatic_updates_get_ServiceEnabled),
    EnableService: Some(automatic_updates_EnableService),
};
