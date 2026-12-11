use crate::dpnet::dpnet_main::init_winsock;
use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn impl_from_IDirectPlay8LobbiedApplication(
    iface: *mut IDirectPlay8LobbiedApplication,
) -> *mut IDirectPlay8LobbiedApplicationImpl {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(IDirectPlay8LobbiedApplicationImpl, IDirectPlay8LobbiedApplication_iface),
    ) as *mut IDirectPlay8LobbiedApplicationImpl;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_QueryInterface(iface: *mut IDirectPlay8LobbiedApplication, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectPlay8LobbiedApplication)) != false {
        IDirectPlay8LobbiedApplication_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("(%p)->(%s,%p): not found\n", iface, debugstr_guid(riid), ret_iface);
    return E_NOINTERFACE;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_AddRef(iface: *mut IDirectPlay8LobbiedApplication) -> ULONG {
    let This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    let refCount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    return refCount;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_Release(iface: *mut IDirectPlay8LobbiedApplication) -> ULONG {
    let This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    let refCount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if refCount == 0 {
        HeapFree(GetProcessHeap(), 0, This as PVOID);
    }
    return refCount;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_Initialize(
    iface: *mut IDirectPlay8LobbiedApplication,
    pvUserContext: *mut core::ffi::c_void,
    pfn: PFNDPNMESSAGEHANDLER,
    pdpnhConnection: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);

    if pfn.is_none() {
        return DPNERR_INVALIDPOINTER;
    }
    (*This).msghandler = pfn;
    (*This).flags = dwFlags;
    (*This).usercontext = pvUserContext;
    (*This).connection = pdpnhConnection;

    init_winsock();

    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_RegisterProgram(
    iface: *mut IDirectPlay8LobbiedApplication,
    pdplProgramDesc: PDPL_PROGRAM_DESC,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    FIXME!("(%p): stub\n", This);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_UnRegisterProgram(iface: *mut IDirectPlay8LobbiedApplication, pguidApplication: *mut GUID, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_Send(
    iface: *mut IDirectPlay8LobbiedApplication,
    hConnection: DPNHANDLE,
    pBuffer: *mut BYTE,
    pBufferSize: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_SetAppAvailable(iface: *mut IDirectPlay8LobbiedApplication, fAvailable: BOOL, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_UpdateStatus(iface: *mut IDirectPlay8LobbiedApplication, hConnection: DPNHANDLE, dwStatus: DWORD, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    FIXME!("(%p): stub\n", This);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_Close(
    mut iface: *mut IDirectPlay8LobbiedApplication,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    WINE_FIXME!("(%p): stub\n", This);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_GetConnectionSettings(
    iface: *mut IDirectPlay8LobbiedApplication,
    hConnection: DPNHANDLE,
    pdplSessionInfo: *mut DPL_CONNECTION_SETTINGS,
    pdwInfoSize: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    FIXME!("(%p): stub\n", This);
    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8LobbiedApplicationImpl_SetConnectionSettings(iface: *mut IDirectPlay8LobbiedApplication, hConnection: DPNHANDLE, pdplSessionInfo: *const DPL_CONNECTION_SETTINGS, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectPlay8LobbiedApplicationImpl = impl_from_IDirectPlay8LobbiedApplication(iface);
    let _ = (hConnection, pdplSessionInfo, dwFlags);
    return DPN_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DPNET_CreateDirectPlay8LobbiedApp(mut iface: LPCLASSFACTORY, mut punkOuter: LPUNKNOWN, riid: *const IID, mut ppobj: *mut LPVOID) -> HRESULT {
    let mut app: *mut IDirectPlay8LobbiedApplicationImpl =
        core::ptr::null_mut::<IDirectPlay8LobbiedApplicationImpl>();
    WINE_TRACE!("(%p, %s, %p)\n", punkOuter, debugstr_guid(riid as *const _GUID), ppobj);
    app = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        core::mem::size_of::<IDirectPlay8LobbiedApplicationImpl>() as SIZE_T,
    ) as *mut IDirectPlay8LobbiedApplicationImpl;
    if app.is_null() {
        *ppobj = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
    (*app).IDirectPlay8LobbiedApplication_iface.lpVtbl =
        &raw const DirectPlay8LobbiedApplication_Vtbl as *const IDirectPlay8LobbiedApplicationVtbl;
    (*app).ref_ = 0 as LONG;
    return IDirectPlay8LobbiedApplicationImpl_QueryInterface(
        &raw mut (*app).IDirectPlay8LobbiedApplication_iface,
        riid,
        ppobj as *mut *mut ::core::ffi::c_void,
    );
}

// COM vtable tables — generated from lobbiedapp.c by vtbl_gen.py
/// lobbiedapp.c:170 `static const IDirectPlay8LobbiedApplicationVtbl DirectPlay8LobbiedApplication_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DirectPlay8LobbiedApplication_Vtbl: IDirectPlay8LobbiedApplicationVtbl = IDirectPlay8LobbiedApplicationVtbl {
    QueryInterface: Some(IDirectPlay8LobbiedApplicationImpl_QueryInterface),
    AddRef: Some(IDirectPlay8LobbiedApplicationImpl_AddRef),
    Release: Some(IDirectPlay8LobbiedApplicationImpl_Release),
    Initialize: Some(IDirectPlay8LobbiedApplicationImpl_Initialize),
    RegisterProgram: Some(IDirectPlay8LobbiedApplicationImpl_RegisterProgram),
    UnRegisterProgram: Some(IDirectPlay8LobbiedApplicationImpl_UnRegisterProgram),
    Send: Some(IDirectPlay8LobbiedApplicationImpl_Send),
    SetAppAvailable: Some(IDirectPlay8LobbiedApplicationImpl_SetAppAvailable),
    UpdateStatus: Some(IDirectPlay8LobbiedApplicationImpl_UpdateStatus),
    Close: Some(IDirectPlay8LobbiedApplicationImpl_Close),
    GetConnectionSettings: Some(IDirectPlay8LobbiedApplicationImpl_GetConnectionSettings),
    SetConnectionSettings: Some(IDirectPlay8LobbiedApplicationImpl_SetConnectionSettings),
};
