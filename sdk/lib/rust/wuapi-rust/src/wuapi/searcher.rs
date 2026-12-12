use crate::prelude::*;
use core::ffi::c_void;

extern "system" {
    fn HeapFree(hHeap: HANDLE, dwFlags: DWORD, lpMem: LPVOID) -> BOOL;
    fn GetProcessHeap() -> HANDLE;
}

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wuapi): debug channel name for ERR!/WARN!/DPRINT1!
pub const WINE_DEFAULT_DEBUG_CHANNEL: &str = "wuapi";

#[repr(C)]
#[derive(Copy, Clone)]
pub struct update_searcher {
    pub IUpdateSearcher_iface: IUpdateSearcher,
    pub refs: LONG,
}

unsafe extern "C" fn impl_from_IUpdateSearcher(iface: *mut IUpdateSearcher) -> *mut update_searcher {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(update_searcher, IUpdateSearcher_iface),
    ) as *mut update_searcher;
}

unsafe extern "system" fn update_searcher_AddRef(iface: *mut IUpdateSearcher) -> ULONG {
    let update_searcher: *mut update_searcher = impl_from_IUpdateSearcher(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*update_searcher).refs)) as ULONG;
}

unsafe extern "system" fn update_searcher_Release(iface: *mut IUpdateSearcher) -> ULONG {
    let mut update_searcher: *mut update_searcher = impl_from_IUpdateSearcher(iface);
    let mut refs: LONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*update_searcher).refs) as *mut i32,
    ) as LONG;
    if refs == 0 {
        WINE_TRACE!("destroying %p\n", update_searcher);
        HeapFree(GetProcessHeap(), 0 as DWORD, update_searcher as PVOID);
    }
    return refs as ULONG;
}
unsafe extern "system" fn update_searcher_QueryInterface(
    iface: *mut IUpdateSearcher,
    riid: *const GUID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut update_searcher = impl_from_IUpdateSearcher(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUpdateSearcher)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    IUpdateSearcher_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn update_searcher_GetTypeInfoCount(
    iface: *mut IUpdateSearcher,
    pctinfo: *mut UINT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_GetTypeInfo(
    iface: *mut IUpdateSearcher,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_GetIDsOfNames(
    iface: *mut IUpdateSearcher,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_Invoke(
    iface: *mut IUpdateSearcher,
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
unsafe extern "system" fn update_searcher_get_CanAutomaticallyUpgradeService(
    This: *mut IUpdateSearcher,
    retval: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_put_CanAutomaticallyUpgradeService(
    This: *mut IUpdateSearcher,
    value: VARIANT_BOOL,
) -> HRESULT {
    FIXME!("%p, %d\n", This, value);
    S_OK
}
unsafe extern "system" fn update_searcher_get_ClientApplicationID(
    This: *mut IUpdateSearcher,
    retval: *mut BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_put_ClientApplicationID(
    This: *mut IUpdateSearcher,
    value: BSTR,
) -> HRESULT {
    FIXME!("%p, %s\n", This, debugstr_w(value));
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_get_IncludePotentiallySupersededUpdates(
    This: *mut IUpdateSearcher,
    retval: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_put_IncludePotentiallySupersededUpdates(
    This: *mut IUpdateSearcher,
    value: VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_get_ServerSelection(
    This: *mut IUpdateSearcher,
    retval: *mut ServerSelection,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_put_ServerSelection(
    This: *mut IUpdateSearcher,
    value: ServerSelection,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_BeginSearch(
    This: *mut IUpdateSearcher,
    criteria: BSTR,
    onCompleted: *mut IUnknown,
    state: VARIANT,
    retval: *mut *mut ISearchJob,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_EndSearch(
    This: *mut IUpdateSearcher,
    searchJob: *mut ISearchJob,
    retval: *mut *mut ISearchResult,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_EscapeString(
    This: *mut IUpdateSearcher,
    unescaped: BSTR,
    retval: *mut BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_QueryHistory(
    This: *mut IUpdateSearcher,
    startIndex: LONG,
    count: LONG,
    retval: *mut *mut IUpdateHistoryEntryCollection,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_Search(
    This: *mut IUpdateSearcher,
    criteria: BSTR,
    retval: *mut *mut ISearchResult,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_get_Online(
    This: *mut IUpdateSearcher,
    retval: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_put_Online(
    This: *mut IUpdateSearcher,
    value: VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_GetTotalHistoryCount(
    This: *mut IUpdateSearcher,
    retval: *mut LONG,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_get_ServiceID(
    This: *mut IUpdateSearcher,
    retval: *mut BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_searcher_put_ServiceID(
    This: *mut IUpdateSearcher,
    value: BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn UpdateSearcher_create(ppObj: *mut LPVOID) -> HRESULT {
    let mut searcher: *mut update_searcher = core::ptr::null_mut();
    searcher = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<update_searcher>() as SIZE_T,
    ) as *mut update_searcher;
    if searcher.is_null() {
        return E_OUTOFMEMORY;
    }

    (*searcher).IUpdateSearcher_iface.lpVtbl = core::ptr::addr_of!(update_searcher_vtbl);
    (*searcher).refs = 1;

    *ppObj = core::ptr::addr_of_mut!((*searcher).IUpdateSearcher_iface) as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from searcher.c by vtbl_gen.py
/// searcher.c:288 `static const IUpdateSearcherVtbl update_searcher_vtbl`  (slot order: rust:types_amd64.rs)
pub static update_searcher_vtbl: IUpdateSearcherVtbl = IUpdateSearcherVtbl {
    QueryInterface: Some(update_searcher_QueryInterface),
    AddRef: Some(update_searcher_AddRef),
    Release: Some(update_searcher_Release),
    GetTypeInfoCount: Some(update_searcher_GetTypeInfoCount),
    GetTypeInfo: Some(update_searcher_GetTypeInfo),
    GetIDsOfNames: Some(update_searcher_GetIDsOfNames),
    Invoke: Some(update_searcher_Invoke),
    get_CanAutomaticallyUpgradeService: Some(update_searcher_get_CanAutomaticallyUpgradeService),
    put_CanAutomaticallyUpgradeService: Some(update_searcher_put_CanAutomaticallyUpgradeService),
    get_ClientApplicationID: Some(update_searcher_get_ClientApplicationID),
    put_ClientApplicationID: Some(update_searcher_put_ClientApplicationID),
    get_IncludePotentiallySupersededUpdates: Some(update_searcher_get_IncludePotentiallySupersededUpdates),
    put_IncludePotentiallySupersededUpdates: Some(update_searcher_put_IncludePotentiallySupersededUpdates),
    get_ServerSelection: Some(update_searcher_get_ServerSelection),
    put_ServerSelection: Some(update_searcher_put_ServerSelection),
    BeginSearch: Some(update_searcher_BeginSearch),
    EndSearch: Some(update_searcher_EndSearch),
    EscapeString: Some(update_searcher_EscapeString),
    QueryHistory: Some(update_searcher_QueryHistory),
    Search: Some(update_searcher_Search),
    get_Online: Some(update_searcher_get_Online),
    put_Online: Some(update_searcher_put_Online),
    GetTotalHistoryCount: Some(update_searcher_GetTotalHistoryCount),
    get_ServiceID: Some(update_searcher_get_ServiceID),
    put_ServiceID: Some(update_searcher_put_ServiceID),
};
