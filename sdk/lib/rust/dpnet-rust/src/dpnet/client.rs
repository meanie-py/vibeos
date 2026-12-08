use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct IDirectPlay8LobbyClientImpl {
    pub IDirectPlay8LobbyClient_iface: IDirectPlay8LobbyClient,
    pub ref_: LONG,
    pub msghandler: PFNDPNMESSAGEHANDLER,
    pub flags: DWORD,
    pub usercontext: *mut core::ffi::c_void,
}
pub type PIDirectPlay8LobbyClientImpl = *mut IDirectPlay8LobbyClientImpl;

unsafe extern "C" fn impl_from_IDirectPlay8LobbyClient(
    iface: *mut IDirectPlay8LobbyClient,
) -> *mut IDirectPlay8LobbyClientImpl {
    return CONTAINING_RECORD!(iface, IDirectPlay8LobbyClientImpl, IDirectPlay8LobbyClient_iface);
}

unsafe extern "C" fn impl_from_IDirectPlay8Client(iface: *mut IDirectPlay8Client) -> *mut IDirectPlay8ClientImpl {
    return CONTAINING_RECORD!(iface, IDirectPlay8ClientImpl, IDirectPlay8Client_iface);
}

unsafe extern "system" fn IDirectPlay8ClientImpl_QueryInterface(iface: *mut IDirectPlay8Client, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectPlay8Client)) != false {
        IDirectPlay8Client_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("(%p)->(%s,%p): not found\n", iface, debugstr_guid(riid), ret_iface);
    return E_NOINTERFACE;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_AddRef(iface: *mut IDirectPlay8Client) -> ULONG {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut i32,
    ) as ULONG;

    return ref_0;
}
unsafe extern "system" fn IDirectPlay8ClientImpl_Release(mut iface: *mut IDirectPlay8Client) -> ULONG {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%lu\n", This, ref_0);
    if ref_0 == 0 {
        free((*This).username as *mut ::core::ffi::c_void);
        free((*This).data);
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}
unsafe extern "system" fn IDirectPlay8ClientImpl_Initialize(
    mut iface: *mut IDirectPlay8Client,
    pvUserContext: *mut ::core::ffi::c_void,
    pfn: PFNDPNMESSAGEHANDLER,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    WINE_TRACE!("(%p):(%p,%p,%lx)\n", This, pvUserContext, pfn, dwFlags);
    if pfn.is_none() {
        return DPNERR_INVALIDPARAM;
    }
    (*This).usercontext = pvUserContext;
    (*This).msghandler = pfn;
    (*This).flags = dwFlags;
    init_winsock();
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_EnumServiceProviders(
    iface: *mut IDirectPlay8Client,
    pguidServiceProvider: *const GUID,
    pguidApplication: *const GUID,
    pSPInfoBuffer: *mut DPN_SERVICE_PROVIDER_INFO,
    pcbEnumData: PDWORD,
    pcReturned: PDWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let This = impl_from_IDirectPlay8Client(iface);

    if dwFlags != 0 {
        FIXME!("Unhandled flags %lx\n", dwFlags);
    }

    if !pguidApplication.is_null() {
        FIXME!("Application guid %s is currently being ignored\n", debugstr_guid(pguidApplication));
    }

    return enum_services_providers(pguidServiceProvider, pSPInfoBuffer, pcbEnumData, pcReturned);
}

unsafe extern "system" fn IDirectPlay8ClientImpl_EnumHosts(
    iface: *mut IDirectPlay8Client,
    pApplicationDesc: PDPN_APPLICATION_DESC,
    pAddrHost: *mut IDirectPlay8Address,
    pDeviceInfo: *mut IDirectPlay8Address,
    pUserEnumData: *mut ::core::ffi::c_void,
    dwUserEnumDataSize: DWORD,
    dwEnumCount: DWORD,
    dwRetryInterval: DWORD,
    dwTimeOut: DWORD,
    pvUserContext: *mut ::core::ffi::c_void,
    pAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);

    if (*This).msghandler.is_none() {
        return DPNERR_UNINITIALIZED;
    }

    if (dwFlags & DPNENUMHOSTS_SYNC) != 0 && !pAsyncHandle.is_null() {
        return DPNERR_INVALIDPARAM;
    }

    if dwUserEnumDataSize > (*This).spcaps.dwMaxEnumPayloadSize {
        return DPNERR_ENUMQUERYTOOLARGE;
    }

    return if (dwFlags & DPNENUMHOSTS_SYNC) != 0 {
        DPN_OK
    } else {
        DPNSUCCESS_PENDING
    };
}

unsafe extern "system" fn IDirectPlay8ClientImpl_CancelAsyncOperation(
    mut iface: *mut IDirectPlay8Client,
    hAsyncHandle: DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    FIXME!("(%p):(%lu,%lx): Stub\n", This, hAsyncHandle, dwFlags);
    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8ClientImpl_Connect(
    iface: *mut IDirectPlay8Client,
    pdnAppDesc: *const DPN_APPLICATION_DESC,
    pHostAddr: *mut IDirectPlay8Address,
    pDeviceInfo: *mut IDirectPlay8Address,
    pdnSecurity: *const DPN_SECURITY_DESC,
    pdnCredentials: *const DPN_SECURITY_CREDENTIALS,
    pvUserConnectData: *const core::ffi::c_void,
    dwUserConnectDataSize: DWORD,
    pvAsyncContext: *mut core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    WINE_FIXME!("(%p):(%p,%p,%lx): Stub\n", This, pvAsyncContext, phAsyncHandle, dwFlags);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_Send(
    iface: *mut IDirectPlay8Client,
    prgBufferDesc: *const DPN_BUFFER_DESC,
    cBufferDesc: DWORD,
    dwTimeOut: DWORD,
    pvAsyncContext: *mut ::core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_GetSendQueueInfo(iface: *mut IDirectPlay8Client, pdwNumMsgs: PDWORD, pdwNumBytes: PDWORD, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    FIXME!("(%p):(%lx): Stub\n", This, dwFlags);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_GetApplicationDesc(
    iface: *mut IDirectPlay8Client,
    pAppDescBuffer: *mut DPN_APPLICATION_DESC,
    pcbDataSize: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    FIXME!("(%p):(%lx): Stub\n", This, dwFlags);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_SetClientInfo(
    iface: *mut IDirectPlay8Client,
    pdpnPlayerInfo: *const DPN_PLAYER_INFO,
    pvAsyncContext: *mut ::core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);

    if pdpnPlayerInfo.is_null() {
        return E_POINTER;
    }

    if !phAsyncHandle.is_null() {
        FIXME!("Async handle currently not supported.\n");
    }

    if ((*pdpnPlayerInfo).dwInfoFlags & DPNINFO_NAME) != 0 {
        free((*This).username as *mut ::core::ffi::c_void);
        (*This).username = ::core::ptr::null_mut::<WCHAR>();

        if !(*pdpnPlayerInfo).pwszName.is_null() {
            (*This).username = wcsdup((*pdpnPlayerInfo).pwszName as *const wchar_t) as *mut WCHAR;
            if (*This).username.is_null() {
                return E_OUTOFMEMORY;
            }
        }
    }

    if ((*pdpnPlayerInfo).dwInfoFlags & DPNINFO_DATA) != 0 {
        free((*This).data);
        (*This).data = ::core::ptr::null_mut();
        (*This).datasize = 0;

        if (*pdpnPlayerInfo).pvData.is_null() && (*pdpnPlayerInfo).dwDataSize != 0 {
            return E_POINTER;
        }

        if (*pdpnPlayerInfo).dwDataSize != 0 && !(*pdpnPlayerInfo).pvData.is_null() {
            (*This).data = malloc((*pdpnPlayerInfo).dwDataSize as size_t);
            if (*This).data.is_null() {
                return E_OUTOFMEMORY;
            }

            (*This).datasize = (*pdpnPlayerInfo).dwDataSize;

            memcpy(
                (*This).data,
                (*pdpnPlayerInfo).pvData as *const ::core::ffi::c_void,
                (*pdpnPlayerInfo).dwDataSize as size_t,
            );
        }
    }

    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_GetServerInfo(iface: *mut IDirectPlay8Client, pdpnPlayerInfo: *mut DPN_PLAYER_INFO, pdwSize: *mut DWORD, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    FIXME!("(%p):(%lx): Stub\n", This, dwFlags);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_GetServerAddress(
    iface: *mut IDirectPlay8Client,
    pAddress: *mut *mut IDirectPlay8Address,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    WINE_FIXME!("(%p):(%lx): Stub\n", This, dwFlags);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_Close(iface: *mut IDirectPlay8Client, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    (*This).msghandler = None;
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_ReturnBuffer(
    iface: *mut IDirectPlay8Client,
    hBufferHandle: DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    FIXME!("(%p):(%lx): Stub\n", This, dwFlags);
    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8ClientImpl_GetCaps(
    iface: *mut IDirectPlay8Client,
    pdpCaps: *mut DPN_CAPS,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    WINE_FIXME!("(%p):(%lx): Stub\n", This, dwFlags);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_SetCaps(
    iface: *mut IDirectPlay8Client,
    pdpCaps: *const DPN_CAPS,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    WINE_FIXME!("(%p):(%lx): Stub\n", This, dwFlags);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_SetSPCaps(iface: *mut IDirectPlay8Client, pguidSP: *const GUID, pdpspCaps: *const DPN_SP_CAPS, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);

    // Diverges from the C: it reads the caps through a NULL pointer; that is
    // DPNERR_INVALIDPOINTER here, as the module answers every other NULL out-pointer.
    if pdpspCaps.is_null() {
        return DPNERR_INVALIDPOINTER;
    }

    if (*This).msghandler.is_none() || (*pdpspCaps).dwSize != (core::mem::size_of::<DPN_SP_CAPS>() as DWORD) {
        return DPNERR_INVALIDPARAM;
    }

    /* Only dwSystemBufferSize is set by this call. */
    (*This).spcaps.dwSystemBufferSize = (*pdpspCaps).dwSystemBufferSize;

    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_GetSPCaps(iface: *mut IDirectPlay8Client, pguidSP: *const GUID, pdpspCaps: *mut DPN_SP_CAPS, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);

    // Diverges from the C: it reads the caps through a NULL pointer; that is
    // DPNERR_INVALIDPOINTER here, as the module answers every other NULL out-pointer.
    if pdpspCaps.is_null() {
        return DPNERR_INVALIDPOINTER;
    }

    if (*This).msghandler.is_none() {
        return DPNERR_UNINITIALIZED;
    }

    if (*pdpspCaps).dwSize != core::mem::size_of::<DPN_SP_CAPS>() as DWORD {
        return DPNERR_INVALIDPARAM;
    }

    *pdpspCaps = (*This).spcaps;

    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_GetConnectionInfo(iface: *mut IDirectPlay8Client, pdpConnectionInfo: *mut DPN_CONNECTION_INFO, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    FIXME!("(%p):(%lx): Stub\n", This, dwFlags);
    return DPN_OK;
}

unsafe extern "system" fn IDirectPlay8ClientImpl_RegisterLobby(iface: *mut IDirectPlay8Client, dpnHandle: DPNHANDLE, pIDP8LobbiedApplication: *mut IDirectPlay8LobbiedApplication, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8ClientImpl = impl_from_IDirectPlay8Client(iface);
    FIXME!("(%p):(%lx): Stub\n", This, dwFlags);
    return DPN_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DPNET_CreateDirectPlay8Client(iface: LPCLASSFACTORY, pUnkOuter: LPUNKNOWN, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let mut client: *mut IDirectPlay8ClientImpl = ::core::ptr::null_mut::<IDirectPlay8ClientImpl>();
    let mut hr: HRESULT = 0;

    *ppv = core::ptr::null_mut();

    if !pUnkOuter.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    client = calloc(1 as size_t, ::core::mem::size_of::<IDirectPlay8ClientImpl>() as size_t) as *mut IDirectPlay8ClientImpl;
    if client.is_null() {
        return E_OUTOFMEMORY;
    }

    (*client).IDirectPlay8Client_iface.lpVtbl = &raw const DirectPlay8Client_Vtbl as *const IDirectPlay8ClientVtbl;
    (*client).ref_ = 1 as LONG;

    init_dpn_sp_caps(&raw mut (*client).spcaps);

    hr = IDirectPlay8ClientImpl_QueryInterface(&raw mut (*client).IDirectPlay8Client_iface, riid, ppv);
    IDirectPlay8ClientImpl_Release(&raw mut (*client).IDirectPlay8Client_iface);

    return hr;
}

unsafe extern "system" fn lobbyclient_QueryInterface(iface: *mut IDirectPlay8LobbyClient, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);

    *obj = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectPlay8LobbyClient)) != false
    {
        *obj = core::ptr::addr_of_mut!((*This).IDirectPlay8LobbyClient_iface) as *mut core::ffi::c_void;
        IUnknown_AddRef(*obj as *mut IUnknown);

        return DPN_OK;
    }

    WARN!("(%p)->(%s,%p),not found\n", This, debugstr_guid(riid), obj);
    return E_NOINTERFACE;
}

unsafe extern "system" fn lobbyclient_AddRef(iface: *mut IDirectPlay8LobbyClient) -> ULONG {
    let This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);
    let ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int // __WINE_DBCL_TRACE
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = 3 as __wine_debug_class; // __WINE_DBCL_TRACE
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/dpnet/client.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"lobbyclient_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            437 as ::core::ffi::c_int,
            b"(%p) ref=%lu\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0;
}

unsafe extern "system" fn lobbyclient_Release(iface: *mut IDirectPlay8LobbyClient) -> ULONG {
    let This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);
    let ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%lu\n", This, ref_0);
    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn lobbyclient_Initialize(iface: *mut IDirectPlay8LobbyClient, context: *mut ::core::ffi::c_void, msghandler: PFNDPNMESSAGEHANDLER, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);
    WINE_TRACE!("(%p):(%p,%p,%lx)\n", This, context, msghandler, flags);
    if msghandler.is_none() {
        return E_POINTER;
    }
    (*This).usercontext = context;
    (*This).msghandler = msghandler;
    (*This).flags = flags;
    init_winsock();
    return DPN_OK;
}

unsafe extern "system" fn lobbyclient_EnumLocalPrograms(iface: *mut IDirectPlay8LobbyClient, guidapplication: *mut GUID, enumdata: *mut BYTE, enumDataSize: *mut DWORD, items: *mut DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);

    if !enumDataSize.is_null() {
        *enumDataSize = 0;
    }

    return S_OK;
}
unsafe extern "system" fn lobbyclient_ConnectApplication(
    iface: *mut IDirectPlay8LobbyClient,
    connectioninfo: *mut DPL_CONNECT_INFO,
    connectioncontext: *mut core::ffi::c_void,
    application: *mut DPNHANDLE,
    timeout: DWORD,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);
    WINE_FIXME!("(%p)->(%p %p %p %lu 0x%08lx)\n", This, connectioninfo, connectioncontext, application, timeout, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn lobbyclient_Send(iface: *mut IDirectPlay8LobbyClient, connection: DPNHANDLE, buffer: *mut BYTE, buffersize: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);

    FIXME!("(%p)->(%lu %p %lu 0x%08lx)\n", This, connection, buffer, buffersize, flags);

    return E_NOTIMPL;
}

unsafe extern "system" fn lobbyclient_ReleaseApplication(iface: *mut IDirectPlay8LobbyClient, connection: DPNHANDLE, flags: DWORD) -> HRESULT {
    let This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);
    TRACE!("(%p)->(%lu 0x%08lx)\n", This, connection, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn lobbyclient_Close(
    mut iface: *mut IDirectPlay8LobbyClient,
    mut flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);
    WINE_FIXME!("(%p)->(0x%08lx)\n", This, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn lobbyclient_GetConnectionSettings(iface: *mut IDirectPlay8LobbyClient, connection: DPNHANDLE, sessioninfo: *mut DPL_CONNECTION_SETTINGS, infosize: *mut DWORD, flags: DWORD) -> HRESULT {
    let This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn lobbyclient_SetConnectionSettings(iface: *mut IDirectPlay8LobbyClient, connection: DPNHANDLE, sessioninfo: *const DPL_CONNECTION_SETTINGS, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8LobbyClientImpl = impl_from_IDirectPlay8LobbyClient(iface);

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn DPNET_CreateDirectPlay8LobbyClient(mut iface: *mut IClassFactory, mut outer: *mut IUnknown, riid: *const IID, mut obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut client: *mut IDirectPlay8LobbyClientImpl =
        ::core::ptr::null_mut::<IDirectPlay8LobbyClientImpl>();
    let mut ret: HRESULT = 0;
    WINE_TRACE!("%p (%p, %s, %p)\n", iface, outer, debugstr_guid(riid as *const _GUID), obj);
    client = calloc(
        1 as size_t,
        ::core::mem::size_of::<IDirectPlay8LobbyClientImpl>() as size_t,
    ) as *mut IDirectPlay8LobbyClientImpl;
    if client.is_null() {
        *obj = NULL;
        return E_OUTOFMEMORY;
    }
    (*client).IDirectPlay8LobbyClient_iface.lpVtbl =
        &raw const DirectPlay8LobbiedClient_Vtbl as *const IDirectPlay8LobbyClientVtbl;
    (*client).ref_ = 1 as LONG;
    ret = lobbyclient_QueryInterface(&raw mut (*client).IDirectPlay8LobbyClient_iface, riid, obj);
    lobbyclient_Release(&raw mut (*client).IDirectPlay8LobbyClient_iface);
    return ret;
}

// COM vtable tables — generated from client.c by vtbl_gen.py
/// client.c:358 `static const IDirectPlay8ClientVtbl DirectPlay8Client_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DirectPlay8Client_Vtbl: IDirectPlay8ClientVtbl = IDirectPlay8ClientVtbl {
    QueryInterface: Some(IDirectPlay8ClientImpl_QueryInterface),
    AddRef: Some(IDirectPlay8ClientImpl_AddRef),
    Release: Some(IDirectPlay8ClientImpl_Release),
    Initialize: Some(IDirectPlay8ClientImpl_Initialize),
    EnumServiceProviders: Some(IDirectPlay8ClientImpl_EnumServiceProviders),
    EnumHosts: Some(IDirectPlay8ClientImpl_EnumHosts),
    CancelAsyncOperation: Some(IDirectPlay8ClientImpl_CancelAsyncOperation),
    Connect: Some(IDirectPlay8ClientImpl_Connect),
    Send: Some(IDirectPlay8ClientImpl_Send),
    GetSendQueueInfo: Some(IDirectPlay8ClientImpl_GetSendQueueInfo),
    GetApplicationDesc: Some(IDirectPlay8ClientImpl_GetApplicationDesc),
    SetClientInfo: Some(IDirectPlay8ClientImpl_SetClientInfo),
    GetServerInfo: Some(IDirectPlay8ClientImpl_GetServerInfo),
    GetServerAddress: Some(IDirectPlay8ClientImpl_GetServerAddress),
    Close: Some(IDirectPlay8ClientImpl_Close),
    ReturnBuffer: Some(IDirectPlay8ClientImpl_ReturnBuffer),
    GetCaps: Some(IDirectPlay8ClientImpl_GetCaps),
    SetCaps: Some(IDirectPlay8ClientImpl_SetCaps),
    SetSPCaps: Some(IDirectPlay8ClientImpl_SetSPCaps),
    GetSPCaps: Some(IDirectPlay8ClientImpl_GetSPCaps),
    GetConnectionInfo: Some(IDirectPlay8ClientImpl_GetConnectionInfo),
    RegisterLobby: Some(IDirectPlay8ClientImpl_RegisterLobby),
};

/// client.c:545 `static const IDirectPlay8LobbyClientVtbl DirectPlay8LobbiedClient_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DirectPlay8LobbiedClient_Vtbl: IDirectPlay8LobbyClientVtbl = IDirectPlay8LobbyClientVtbl {
    QueryInterface: Some(lobbyclient_QueryInterface),
    AddRef: Some(lobbyclient_AddRef),
    Release: Some(lobbyclient_Release),
    Initialize: Some(lobbyclient_Initialize),
    EnumLocalPrograms: Some(lobbyclient_EnumLocalPrograms),
    ConnectApplication: Some(lobbyclient_ConnectApplication),
    Send: Some(lobbyclient_Send),
    ReleaseApplication: Some(lobbyclient_ReleaseApplication),
    Close: Some(lobbyclient_Close),
    GetConnectionSettings: Some(lobbyclient_GetConnectionSettings),
    SetConnectionSettings: Some(lobbyclient_SetConnectionSettings),
};
