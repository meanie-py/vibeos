use crate::wuapi::downloader::UpdateDownloader_create;
use crate::wuapi::installer::UpdateInstaller_create;
use crate::wuapi::searcher::UpdateSearcher_create;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS (no Rust equivalent; C-object macro flag, nothing to emit)
// WINE_DEFAULT_DEBUG_CHANNEL(wuapi) (debug-channel registration, no Rust equivalent)

#[repr(C)]
#[derive(Copy, Clone)]
pub struct update_session {
    pub IUpdateSession_iface: IUpdateSession,
    pub refs: LONG,
}

unsafe extern "C" fn impl_from_IUpdateSession(iface: *mut IUpdateSession) -> *mut update_session {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(update_session, IUpdateSession_iface))
        as *mut update_session;
}

unsafe extern "system" fn update_session_AddRef(iface: *mut IUpdateSession) -> ULONG {
    let update_session: *mut update_session = impl_from_IUpdateSession(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*update_session).refs) as *mut i32) as ULONG;
}

unsafe extern "system" fn update_session_Release(iface: *mut IUpdateSession) -> ULONG {
    let mut update_session: *mut update_session = impl_from_IUpdateSession(iface);
    let mut refs: LONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*update_session).refs) as *mut ::core::ffi::c_long,
    ) as LONG;
    if refs == 0 {
        WINE_TRACE!("destroying %p\n", update_session);
        HeapFree(GetProcessHeap(), 0 as DWORD, update_session as PVOID);
    }
    return refs as ULONG;
}

unsafe extern "system" fn update_session_QueryInterface(
    iface: *mut IUpdateSession,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut update_session = impl_from_IUpdateSession(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUpdateSession)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    IUpdateSession_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn update_session_GetTypeInfoCount(
    iface: *mut IUpdateSession,
    pctinfo: *mut UINT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_session_GetTypeInfo(
    iface: *mut IUpdateSession,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_session_GetIDsOfNames(
    iface: *mut IUpdateSession,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_session_Invoke(
    iface: *mut IUpdateSession,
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
unsafe extern "system" fn update_session_get_ClientApplicationID(
    This: *mut IUpdateSession,
    retval: *mut BSTR,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_session_put_ClientApplicationID(
    This: *mut IUpdateSession,
    value: BSTR,
) -> HRESULT {
    FIXME!("%p, %s\n", This, debugstr_w(value));
    S_OK
}
unsafe extern "system" fn update_session_get_ReadOnly(
    This: *mut IUpdateSession,
    retval: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_session_get_WebProxy(
    This: *mut IUpdateSession,
    retval: *mut *mut IWebProxy,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn update_session_put_WebProxy(
    This: *mut IUpdateSession,
    value: *mut IWebProxy,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}

unsafe extern "system" fn update_session_CreateUpdateSearcher(
    This: *mut IUpdateSession,
    retval: *mut *mut IUpdateSearcher,
) -> HRESULT {
    return UpdateSearcher_create(retval as *mut LPVOID);
}
unsafe extern "system" fn update_session_CreateUpdateDownloader(
    This: *mut IUpdateSession,
    retval: *mut *mut IUpdateDownloader,
) -> HRESULT {
    return UpdateDownloader_create(retval as *mut LPVOID);
}
unsafe extern "system" fn update_session_CreateUpdateInstaller(
    This: *mut IUpdateSession,
    retval: *mut *mut IUpdateInstaller,
) -> HRESULT {
    return UpdateInstaller_create(retval as *mut LPVOID);
}
#[no_mangle]
pub unsafe extern "C" fn UpdateSession_create(ppObj: *mut LPVOID) -> HRESULT {
    let mut session: *mut update_session;

    session = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of::<update_session>() as SIZE_T) as *mut update_session;
    if session.is_null() {
        return E_OUTOFMEMORY;
    }

    (*session).IUpdateSession_iface.lpVtbl = core::ptr::addr_of!(update_session_vtbl) as *const IUpdateSessionVtbl;
    (*session).refs = 1;

    *ppObj = core::ptr::addr_of_mut!((*session).IUpdateSession_iface) as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from session.c by vtbl_gen.py
/// session.c:200 `static const IUpdateSessionVtbl update_session_vtbl`  (slot order: rust:types_amd64.rs)
pub static update_session_vtbl: IUpdateSessionVtbl = IUpdateSessionVtbl {
    QueryInterface: Some(update_session_QueryInterface),
    AddRef: Some(update_session_AddRef),
    Release: Some(update_session_Release),
    GetTypeInfoCount: Some(update_session_GetTypeInfoCount),
    GetTypeInfo: Some(update_session_GetTypeInfo),
    GetIDsOfNames: Some(update_session_GetIDsOfNames),
    Invoke: Some(update_session_Invoke),
    get_ClientApplicationID: Some(update_session_get_ClientApplicationID),
    put_ClientApplicationID: Some(update_session_put_ClientApplicationID),
    get_ReadOnly: Some(update_session_get_ReadOnly),
    get_WebProxy: Some(update_session_get_WebProxy),
    put_WebProxy: Some(update_session_put_WebProxy),
    CreateUpdateSearcher: Some(update_session_CreateUpdateSearcher),
    CreateUpdateDownloader: Some(update_session_CreateUpdateDownloader),
    CreateUpdateInstaller: Some(update_session_CreateUpdateInstaller),
};
