use crate::dpnet::dpnet_main::init_winsock;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// `WINE_DEFAULT_DEBUG_CHANNEL(dpnet);` is a debug-channel macro with no Rust declaration to emit.
// `#define COBJMACROS` is a preprocessor flag with no Rust equivalent.
// `static const IDirectPlay8PeerVtbl DirectPlay8Peer_Vtbl` is a COM vtable table, skipped per instructions.

#[repr(C)]
pub struct IDirectPlay8PeerImpl {
    pub IDirectPlay8Peer_iface: IDirectPlay8Peer,
    pub ref_: LONG,

    pub msghandler: PFNDPNMESSAGEHANDLER,
    pub flags: DWORD,
    pub usercontext: *mut core::ffi::c_void,

    pub username: *mut WCHAR,
    pub data: *mut core::ffi::c_void,
    pub datasize: DWORD,

    pub spcaps: DPN_SP_CAPS,
}

unsafe extern "C" fn impl_from_IDirectPlay8Peer(
    iface: *mut IDirectPlay8Peer,
) -> *mut IDirectPlay8PeerImpl {
    return (iface as *mut u8)
        .wrapping_sub(core::mem::offset_of!(IDirectPlay8PeerImpl, IDirectPlay8Peer_iface))
        as *mut IDirectPlay8PeerImpl;
}

unsafe extern "system" fn IDirectPlay8PeerImpl_QueryInterface(iface: *mut IDirectPlay8Peer, riid: REFIID, ret_iface: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDirectPlay8Peer)) != false {
        IDirectPlay8Peer_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("(%p)->(%s,%p): not found\n", iface, debugstr_guid(riid), ret_iface);
    return E_NOINTERFACE;
}

unsafe extern "system" fn IDirectPlay8PeerImpl_AddRef(iface: *mut IDirectPlay8Peer) -> ULONG {
    let This: *mut IDirectPlay8PeerImpl = impl_from_IDirectPlay8Peer(iface);
    let RefCount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    return RefCount;
}

unsafe extern "system" fn IDirectPlay8PeerImpl_Release(iface: *mut IDirectPlay8Peer) -> ULONG {
    let mut This: *mut IDirectPlay8PeerImpl = impl_from_IDirectPlay8Peer(iface);
    let mut RefCount: ULONG = InterlockedDecrement(&raw mut (*This).ref_) as ULONG;

    if RefCount == 0 {
        free((*This).username as *mut core::ffi::c_void);
        free((*This).data);

        free(This as *mut core::ffi::c_void);
    }

    return RefCount;
}

unsafe extern "system" fn IDirectPlay8PeerImpl_Initialize(
    iface: *mut IDirectPlay8Peer,
    pvUserContext: *mut ::core::ffi::c_void,
    pfn: PFNDPNMESSAGEHANDLER,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8PeerImpl = impl_from_IDirectPlay8Peer(iface);
    WINE_TRACE!("(%p)->(%p,%p,%lx): stub\n", iface, pvUserContext, pfn, dwFlags);
    if pfn.is_none() {
        return DPNERR_INVALIDPARAM;
    }
    (*This).usercontext = pvUserContext;
    (*This).msghandler = pfn;
    (*This).flags = dwFlags;
    init_winsock();
    return DPN_OK;
}
#[no_mangle]
pub unsafe extern "C" fn enum_services_providers(service: *const GUID, info_buffer: *mut DPN_SERVICE_PROVIDER_INFO, buf_size: *mut DWORD, returned: *mut DWORD) -> HRESULT {
    static serviceproviders: [u16; 49] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0044,
    0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x0050, 0x006C, 0x0061, 0x0079, 0x0038,
    0x005C, 0x0053, 0x0065, 0x0072, 0x0076, 0x0069, 0x0063, 0x0065, 0x0020, 0x0050,
    0x0072, 0x006F, 0x0076, 0x0069, 0x0064, 0x0065, 0x0072, 0x0073, 0x0000,
];
    static friendly: [u16; 14] = [
    0x0046u16, 0x0072, 0x0069, 0x0065, 0x006E, 0x0064, 0x006C, 0x0079, 0x0020, 0x004E,
    0x0061, 0x006D, 0x0065, 0x0000,
];
    static dp_adapterW: [u16; 29] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0020, 0x0041, 0x0072, 0x0065, 0x0061,
    0x0020, 0x0043, 0x006F, 0x006E, 0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0020, 0x002D, 0x0020, 0x0049, 0x0050, 0x0076, 0x0034, 0x0000,
];
    static adapter_guid: GUID = GUID {
        Data1: 0x4ce725f6 as DWORD,
        Data2: 0xd3c0 as WORD,
        Data3: 0xdade as WORD,
        Data4: [
            0xba as u8,
            0x6f as u8,
            0x11 as u8,
            0xf9 as u8,
            0x65 as u8,
            0xbc as u8,
            0x42 as u8,
            0x99 as u8,
        ],
    };
    let mut req_size: DWORD = 0 as DWORD;
    let mut res: LONG;
    let mut key: HKEY = ::core::ptr::null_mut();
    let mut next_key: LONG;
    let mut index: DWORD = 0 as DWORD;
    let mut provider: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut size: DWORD;

    if returned.is_null() || buf_size.is_null() {
        return E_POINTER as HRESULT;
    }

    if service.is_null() {
        *returned = 0 as DWORD;

        res = RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            &raw const serviceproviders as LPCWSTR,
            0 as DWORD,
            KEY_READ as REGSAM,
            &raw mut key,
        ) as LONG;
        if res == ERROR_FILE_NOT_FOUND as LONG {
            return DPNERR_DOESNOTEXIST as HRESULT;
        }

        next_key = RegEnumKeyW(
            key,
            index,
            &raw mut provider as LPWSTR,
            MAX_PATH as DWORD,
        ) as LONG;
        while next_key == ERROR_SUCCESS as LONG {
            size = 0 as DWORD;
            res = RegGetValueW(
                key,
                &raw mut provider as *mut WCHAR as LPCWSTR,
                &raw const friendly as LPCWSTR,
                RRF_RT_REG_SZ as DWORD,
                ::core::ptr::null_mut::<DWORD>(),
                NULL,
                &raw mut size,
            ) as LONG;
            if res == ERROR_SUCCESS as LONG {
                req_size = req_size.wrapping_add(
                    (::core::mem::size_of::<DPN_SERVICE_PROVIDER_INFO>() as DWORD).wrapping_add(size),
                );

                *returned = (*returned).wrapping_add(1);
            }

            index = index.wrapping_add(1);
            next_key = RegEnumKeyW(
                key,
                index,
                &raw mut provider as LPWSTR,
                MAX_PATH as DWORD,
            ) as LONG;
        }
    } else if IsEqualGUID!(service, &raw const CLSID_DP8SP_TCPIP) != false {
        req_size = (::core::mem::size_of::<DPN_SERVICE_PROVIDER_INFO>() as DWORD)
            .wrapping_add(::core::mem::size_of::<[u16; 29]>() as DWORD);
    } else {
        return DPNERR_DOESNOTEXIST as HRESULT;
    }

    if *buf_size < req_size {
        RegCloseKey(key);

        *buf_size = req_size;
        return DPNERR_BUFFERTOOSMALL as HRESULT;
    }

    if service.is_null() {
        let mut offset: i32 = 0 as i32;
        let mut count: i32 = 0 as i32;
        let mut infoend: *mut i8 = (info_buffer as *mut i8).offset(
            (::core::mem::size_of::<DPN_SERVICE_PROVIDER_INFO>() as usize)
                .wrapping_mul(*returned as usize) as isize,
        );

        index = 0 as DWORD;
        next_key = RegEnumKeyW(
            key,
            index,
            &raw mut provider as LPWSTR,
            MAX_PATH as DWORD,
        ) as LONG;
        while next_key == ERROR_SUCCESS as LONG {
            size = 0 as DWORD;
            res = RegGetValueW(
                key,
                &raw mut provider as *mut WCHAR as LPCWSTR,
                &raw const friendly as LPCWSTR,
                RRF_RT_REG_SZ as DWORD,
                ::core::ptr::null_mut::<DWORD>(),
                NULL,
                &raw mut size,
            ) as LONG;
            if res == ERROR_SUCCESS as LONG {
                (*info_buffer.offset(count as isize)).guid = CLSID_DP8SP_TCPIP;
                (*info_buffer.offset(count as isize)).pwszName =
                    infoend.offset(offset as isize) as LPWSTR;

                RegGetValueW(
                    key,
                    &raw mut provider as *mut WCHAR as LPCWSTR,
                    &raw const friendly as LPCWSTR,
                    RRF_RT_REG_SZ as DWORD,
                    ::core::ptr::null_mut::<DWORD>(),
                    (*info_buffer.offset(count as isize)).pwszName as PVOID,
                    &raw mut size,
                );

                offset = (offset as DWORD).wrapping_add(size) as i32;
                count += 1;
            }

            index = index.wrapping_add(1);
            next_key = RegEnumKeyW(
                key,
                index,
                &raw mut provider as LPWSTR,
                MAX_PATH as DWORD,
            ) as LONG;
        }
    } else {
        (*info_buffer).pwszName = info_buffer.add(1 as usize) as LPWSTR;
        lstrcpyW(
            (*info_buffer).pwszName,
            &raw const dp_adapterW as LPCWSTR,
        );
        (*info_buffer).guid = adapter_guid;
        *returned = 1 as DWORD;
    }

    RegCloseKey(key);

    return DPN_OK as HRESULT;
}

unsafe extern "system" fn IDirectPlay8PeerImpl_EnumServiceProviders(
    iface: *mut IDirectPlay8Peer,
    pguidServiceProvider: *const GUID,
    pguidApplication: *const GUID,
    pSPInfoBuffer: *mut DPN_SERVICE_PROVIDER_INFO,
    pcbEnumData: *mut DWORD,
    pcReturned: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    if dwFlags != 0 {
        FIXME!("Unhandled flags %lx\n", dwFlags);
    }

    if !pguidApplication.is_null() {
        FIXME!(
            "Application guid %s is currently being ignored\n",
            debugstr_guid(pguidApplication)
        );
    }

    return enum_services_providers(pguidServiceProvider, pSPInfoBuffer, pcbEnumData, pcReturned);
}
unsafe extern "system" fn IDirectPlay8PeerImpl_CancelAsyncOperation(
    iface: *mut IDirectPlay8Peer,
    hAsyncHandle: DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%lx): stub\n", iface, hAsyncHandle, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_Connect(
    iface: *mut IDirectPlay8Peer,
    pdnAppDesc: *const DPN_APPLICATION_DESC,
    pHostAddr: *mut IDirectPlay8Address,
    pDeviceInfo: *mut IDirectPlay8Address,
    pdnSecurity: *const DPN_SECURITY_DESC,
    pdnCredentials: *const DPN_SECURITY_CREDENTIALS,
    pvUserConnectData: *const core::ffi::c_void,
    dwUserConnectDataSize: DWORD,
    pvPlayerContext: *mut core::ffi::c_void,
    pvAsyncContext: *mut core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%p,%p,%p,%p,%p,%lx,%p,%p,%p,%lx): stub\n", iface, pdnAppDesc, pHostAddr, pDeviceInfo, pdnSecurity, pdnCredentials, pvUserConnectData, dwUserConnectDataSize, pvPlayerContext, pvAsyncContext, phAsyncHandle, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_SendTo(
    iface: *mut IDirectPlay8Peer,
    dpnId: DPNID,
    pBufferDesc: *const DPN_BUFFER_DESC,
    cBufferDesc: DWORD,
    dwTimeOut: DWORD,
    pvAsyncContext: *mut core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%lx,%lx,%p,%p,%lx): stub\n", iface, dpnId, pBufferDesc, cBufferDesc, dwTimeOut, pvAsyncContext, phAsyncHandle, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetSendQueueInfo(
    iface: *mut IDirectPlay8Peer,
    dpnid: DPNID,
    pdwNumMsgs: *mut DWORD,
    pdwNumBytes: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%p,%lx): stub\n", iface, dpnid, pdwNumMsgs, pdwNumBytes, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_Host(
    iface: *mut IDirectPlay8Peer,
    pdnAppDesc: *const DPN_APPLICATION_DESC,
    prgpDeviceInfo: *mut *mut IDirectPlay8Address,
    cDeviceInfo: DWORD,
    pdpSecurity: *const DPN_SECURITY_DESC,
    pdpCredentials: *const DPN_SECURITY_CREDENTIALS,
    pvPlayerContext: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%p,%lx,%p,%p,%p,%lx): stub\n", iface, pdnAppDesc, prgpDeviceInfo, cDeviceInfo, pdpSecurity, pdpCredentials, pvPlayerContext, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetApplicationDesc(
    iface: *mut IDirectPlay8Peer,
    pAppDescBuffer: *mut DPN_APPLICATION_DESC,
    pcbDataSize: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%p,%lx): stub\n", iface, pAppDescBuffer, pcbDataSize, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_SetApplicationDesc(
    iface: *mut IDirectPlay8Peer,
    pad: *const DPN_APPLICATION_DESC,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%lx): stub\n", iface, pad, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_CreateGroup(
    iface: *mut IDirectPlay8Peer,
    pdpnGroupInfo: *const DPN_GROUP_INFO,
    pvGroupContext: *mut core::ffi::c_void,
    pvAsyncContext: *mut core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%p,%p,%p,%lx): stub\n", iface, pdpnGroupInfo, pvGroupContext, pvAsyncContext, phAsyncHandle, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_DestroyGroup(
    iface: *mut IDirectPlay8Peer,
    idGroup: DPNID,
    pvAsyncContext: *mut core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%p,%lx): stub\n", iface, idGroup, pvAsyncContext, phAsyncHandle, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_AddPlayerToGroup(
    iface: *mut IDirectPlay8Peer,
    idGroup: DPNID,
    idClient: DPNID,
    pvAsyncContext: *mut core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%lx,%p,%p,%lx): stub\n", iface, idGroup, idClient, pvAsyncContext, phAsyncHandle, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_RemovePlayerFromGroup(
    iface: *mut IDirectPlay8Peer,
    idGroup: DPNID,
    idClient: DPNID,
    pvAsyncContext: *mut core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%lx,%p,%p,%lx): stub\n", iface, idGroup, idClient, pvAsyncContext, phAsyncHandle, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_SetGroupInfo(
    iface: *mut IDirectPlay8Peer,
    dpnid: DPNID,
    pdpnGroupInfo: *mut DPN_GROUP_INFO,
    pvAsyncContext: *mut core::ffi::c_void,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%p,%p,%lx): stub\n", iface, dpnid, pdpnGroupInfo, pvAsyncContext, phAsyncHandle, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetGroupInfo(
    iface: *mut IDirectPlay8Peer,
    dpnid: DPNID,
    pdpnGroupInfo: *mut DPN_GROUP_INFO,
    pdwSize: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%p,%lx): stub\n", iface, dpnid, pdpnGroupInfo, pdwSize, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_EnumPlayersAndGroups(
    iface: *mut IDirectPlay8Peer,
    prgdpnid: *mut DPNID,
    pcdpnid: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%p,%lx): stub\n", iface, prgdpnid, pcdpnid, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_EnumGroupMembers(
    iface: *mut IDirectPlay8Peer,
    dpnid: DPNID,
    prgdpnid: *mut DPNID,
    pcdpnid: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%p,%lx): stub\n", iface, dpnid, prgdpnid, pcdpnid, dwFlags);
    DPNERR_GENERIC
}

unsafe extern "system" fn IDirectPlay8PeerImpl_SetPeerInfo(
    iface: *mut IDirectPlay8Peer,
    pdpnPlayerInfo: *const DPN_PLAYER_INFO,
    pvAsyncContext: LPVOID,
    phAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8PeerImpl = impl_from_IDirectPlay8Peer(iface);

    if pdpnPlayerInfo.is_null() {
        return E_POINTER;
    }

    if !phAsyncHandle.is_null() {
        FIXME!("Async handle currently not supported.\n");
    }

    if ((*pdpnPlayerInfo).dwInfoFlags & DPNINFO_NAME as DWORD) != 0 {
        free((*This).username as *mut core::ffi::c_void);
        (*This).username = core::ptr::null_mut();

        if !(*pdpnPlayerInfo).pwszName.is_null() {
            (*This).username = wcsdup((*pdpnPlayerInfo).pwszName as *const u16) as *mut WCHAR;
            if (*This).username.is_null() {
                return E_OUTOFMEMORY;
            }
        }
    }

    if ((*pdpnPlayerInfo).dwInfoFlags & DPNINFO_DATA as DWORD) != 0 {
        free((*This).data);

        (*This).datasize = (*pdpnPlayerInfo).dwDataSize;
        (*This).data = malloc((*pdpnPlayerInfo).dwDataSize as usize) as LPVOID;
        if (*This).data.is_null() {
            return E_OUTOFMEMORY;
        }

        memcpy(
            (*This).data,
            (*pdpnPlayerInfo).pvData as *const core::ffi::c_void,
            (*pdpnPlayerInfo).dwDataSize as usize,
        );
    }

    S_OK
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetPeerInfo(
    iface: *mut IDirectPlay8Peer,
    dpnid: DPNID,
    pdpnPlayerInfo: *mut DPN_PLAYER_INFO,
    pdwSize: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%p,%lx): stub\n", iface, dpnid, pdpnPlayerInfo, pdwSize, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetPeerAddress(
    iface: *mut IDirectPlay8Peer,
    dpnid: DPNID,
    pAddress: *mut *mut IDirectPlay8Address,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%lx): stub\n", iface, dpnid, pAddress, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetLocalHostAddresses(
    iface: *mut IDirectPlay8Peer,
    prgpAddress: *mut *mut IDirectPlay8Address,
    pcAddress: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%p,%lx): stub\n", iface, prgpAddress, pcAddress, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_Close(
    iface: *mut IDirectPlay8Peer,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx): stub\n", iface, dwFlags);
    DPN_OK
}

unsafe extern "system" fn IDirectPlay8PeerImpl_EnumHosts(
    iface: *mut IDirectPlay8Peer,
    pApplicationDesc: PDPN_APPLICATION_DESC,
    pAddrHost: *mut IDirectPlay8Address,
    pDeviceInfo: *mut IDirectPlay8Address,
    pUserEnumData: *mut core::ffi::c_void,
    dwUserEnumDataSize: DWORD,
    dwEnumCount: DWORD,
    dwRetryInterval: DWORD,
    dwTimeOut: DWORD,
    pvUserContext: *mut core::ffi::c_void,
    pAsyncHandle: *mut DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlay8PeerImpl = impl_from_IDirectPlay8Peer(iface);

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
unsafe extern "system" fn IDirectPlay8PeerImpl_DestroyPeer(
    iface: *mut IDirectPlay8Peer,
    dpnidClient: DPNID,
    pvDestroyData: *const core::ffi::c_void,
    dwDestroyDataSize: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%lx,%lx): stub\n", iface, dpnidClient, pvDestroyData, dwDestroyDataSize, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_ReturnBuffer(
    iface: *mut IDirectPlay8Peer,
    hBufferHandle: DPNHANDLE,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%lx): stub\n", iface, hBufferHandle, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetPlayerContext(
    iface: *mut IDirectPlay8Peer,
    dpnid: DPNID,
    ppvPlayerContext: *mut *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%lx): stub\n", iface, dpnid, ppvPlayerContext, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetGroupContext(
    iface: *mut IDirectPlay8Peer,
    dpnid: DPNID,
    ppvGroupContext: *mut *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%lx): stub\n", iface, dpnid, ppvGroupContext, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetCaps(
    iface: *mut IDirectPlay8Peer,
    pdpCaps: *mut DPN_CAPS,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%lx): stub\n", iface, pdpCaps, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_SetCaps(
    iface: *mut IDirectPlay8Peer,
    pdpCaps: *const DPN_CAPS,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%lx): stub\n", iface, pdpCaps, dwFlags);
    DPNERR_GENERIC
}

unsafe extern "system" fn IDirectPlay8PeerImpl_SetSPCaps(iface: *mut IDirectPlay8Peer, pguidSP: *const GUID, pdpspCaps: *const DPN_SP_CAPS, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlay8PeerImpl = impl_from_IDirectPlay8Peer(iface);

    // Diverges from the C: it reads the caps through a NULL pointer; that is
    // DPNERR_INVALIDPOINTER here, as the module answers every other NULL out-pointer.
    if pdpspCaps.is_null() {
        return DPNERR_INVALIDPOINTER;
    }

    if (*This).msghandler.is_none() || (*pdpspCaps).dwSize as usize != core::mem::size_of::<DPN_SP_CAPS>() {
        return DPNERR_INVALIDPARAM;
    }

    /* Only dwSystemBufferSize is set by this call. */
    (*This).spcaps.dwSystemBufferSize = (*pdpspCaps).dwSystemBufferSize;

    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetSPCaps(iface: *mut IDirectPlay8Peer, pguidSP: *const GUID, pdpspCaps: *mut DPN_SP_CAPS, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectPlay8PeerImpl = impl_from_IDirectPlay8Peer(iface);

    // Diverges from the C: it reads the caps through a NULL pointer; that is
    // DPNERR_INVALIDPOINTER here, as the module answers every other NULL out-pointer.
    if pdpspCaps.is_null() {
        return DPNERR_INVALIDPOINTER;
    }

    if (*This).msghandler.is_none() {
        return DPNERR_UNINITIALIZED;
    }

    if (*pdpspCaps).dwSize as usize != core::mem::size_of::<DPN_SP_CAPS>() {
        return DPNERR_INVALIDPARAM;
    }

    *pdpspCaps = (*This).spcaps;

    return DPN_OK;
}
unsafe extern "system" fn IDirectPlay8PeerImpl_GetConnectionInfo(
    iface: *mut IDirectPlay8Peer,
    dpnid: DPNID,
    pdpConnectionInfo: *mut DPN_CONNECTION_INFO,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%lx): stub\n", iface, dpnid, pdpConnectionInfo, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_RegisterLobby(
    iface: *mut IDirectPlay8Peer,
    dpnHandle: DPNHANDLE,
    pIDP8LobbiedApplication: *mut IDirectPlay8LobbiedApplication,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%lx,%p,%lx): stub\n", iface, dpnHandle, pIDP8LobbiedApplication, dwFlags);
    DPNERR_GENERIC
}
unsafe extern "system" fn IDirectPlay8PeerImpl_TerminateSession(
    iface: *mut IDirectPlay8Peer,
    pvTerminateData: *mut core::ffi::c_void,
    dwTerminateDataSize: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%p,%lx,%lx): stub\n", iface, pvTerminateData, dwTerminateDataSize, dwFlags);
    DPNERR_GENERIC
}
#[no_mangle]
pub unsafe extern "C" fn init_dpn_sp_caps(dpnspcaps: *mut DPN_SP_CAPS) {
    (*dpnspcaps).dwSize = core::mem::size_of::<DPN_SP_CAPS>() as DWORD;
    (*dpnspcaps).dwFlags = (DPNSPCAPS_SUPPORTSDPNSRV
        | DPNSPCAPS_SUPPORTSBROADCAST
        | DPNSPCAPS_SUPPORTSALLADAPTERS
        | DPNSPCAPS_SUPPORTSTHREADPOOL) as DWORD;
    (*dpnspcaps).dwNumThreads = 3 as DWORD;
    (*dpnspcaps).dwDefaultEnumCount = 5 as DWORD;
    (*dpnspcaps).dwDefaultEnumRetryInterval = 1500 as DWORD;
    (*dpnspcaps).dwDefaultEnumTimeout = 1500 as DWORD;
    (*dpnspcaps).dwMaxEnumPayloadSize = 983 as DWORD;
    (*dpnspcaps).dwBuffersPerThread = 1 as DWORD;
    (*dpnspcaps).dwSystemBufferSize = 0x10000 as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn DPNET_CreateDirectPlay8Peer(iface: LPCLASSFACTORY, pUnkOuter: LPUNKNOWN, riid: *const IID, ppobj: *mut LPVOID) -> HRESULT {
    let mut Client: *mut IDirectPlay8PeerImpl;
    let mut ret: HRESULT;

    Client = calloc(1, core::mem::size_of::<IDirectPlay8PeerImpl>()) as *mut IDirectPlay8PeerImpl;

    *ppobj = core::ptr::null_mut();

    if Client.is_null() {
        WARN!("Not enough memory\n");
        return E_OUTOFMEMORY;
    }

    (*Client).IDirectPlay8Peer_iface.lpVtbl = &raw const DirectPlay8Peer_Vtbl as *const IDirectPlay8PeerVtbl;
    (*Client).ref_ = 1;
    (*Client).usercontext = core::ptr::null_mut();
    (*Client).msghandler = None;
    (*Client).flags = 0;

    init_dpn_sp_caps(&raw mut (*Client).spcaps);

    ret = IDirectPlay8Peer_QueryInterface(&raw mut (*Client).IDirectPlay8Peer_iface, riid, ppobj);
    IDirectPlay8Peer_Release(&raw mut (*Client).IDirectPlay8Peer_iface);

    return ret;
}

// COM vtable tables — generated from peer.c by vtbl_gen.py
/// peer.c:581 `static const IDirectPlay8PeerVtbl DirectPlay8Peer_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DirectPlay8Peer_Vtbl: IDirectPlay8PeerVtbl = IDirectPlay8PeerVtbl {
    QueryInterface: Some(IDirectPlay8PeerImpl_QueryInterface),
    AddRef: Some(IDirectPlay8PeerImpl_AddRef),
    Release: Some(IDirectPlay8PeerImpl_Release),
    Initialize: Some(IDirectPlay8PeerImpl_Initialize),
    EnumServiceProviders: Some(IDirectPlay8PeerImpl_EnumServiceProviders),
    CancelAsyncOperation: Some(IDirectPlay8PeerImpl_CancelAsyncOperation),
    Connect: Some(IDirectPlay8PeerImpl_Connect),
    SendTo: Some(IDirectPlay8PeerImpl_SendTo),
    GetSendQueueInfo: Some(IDirectPlay8PeerImpl_GetSendQueueInfo),
    Host: Some(IDirectPlay8PeerImpl_Host),
    GetApplicationDesc: Some(IDirectPlay8PeerImpl_GetApplicationDesc),
    SetApplicationDesc: Some(IDirectPlay8PeerImpl_SetApplicationDesc),
    CreateGroup: Some(IDirectPlay8PeerImpl_CreateGroup),
    DestroyGroup: Some(IDirectPlay8PeerImpl_DestroyGroup),
    AddPlayerToGroup: Some(IDirectPlay8PeerImpl_AddPlayerToGroup),
    RemovePlayerFromGroup: Some(IDirectPlay8PeerImpl_RemovePlayerFromGroup),
    SetGroupInfo: Some(IDirectPlay8PeerImpl_SetGroupInfo),
    GetGroupInfo: Some(IDirectPlay8PeerImpl_GetGroupInfo),
    EnumPlayersAndGroups: Some(IDirectPlay8PeerImpl_EnumPlayersAndGroups),
    EnumGroupMembers: Some(IDirectPlay8PeerImpl_EnumGroupMembers),
    SetPeerInfo: Some(IDirectPlay8PeerImpl_SetPeerInfo),
    GetPeerInfo: Some(IDirectPlay8PeerImpl_GetPeerInfo),
    GetPeerAddress: Some(IDirectPlay8PeerImpl_GetPeerAddress),
    GetLocalHostAddresses: Some(IDirectPlay8PeerImpl_GetLocalHostAddresses),
    Close: Some(IDirectPlay8PeerImpl_Close),
    EnumHosts: Some(IDirectPlay8PeerImpl_EnumHosts),
    DestroyPeer: Some(IDirectPlay8PeerImpl_DestroyPeer),
    ReturnBuffer: Some(IDirectPlay8PeerImpl_ReturnBuffer),
    GetPlayerContext: Some(IDirectPlay8PeerImpl_GetPlayerContext),
    GetGroupContext: Some(IDirectPlay8PeerImpl_GetGroupContext),
    GetCaps: Some(IDirectPlay8PeerImpl_GetCaps),
    SetCaps: Some(IDirectPlay8PeerImpl_SetCaps),
    SetSPCaps: Some(IDirectPlay8PeerImpl_SetSPCaps),
    GetSPCaps: Some(IDirectPlay8PeerImpl_GetSPCaps),
    GetConnectionInfo: Some(IDirectPlay8PeerImpl_GetConnectionInfo),
    RegisterLobby: Some(IDirectPlay8PeerImpl_RegisterLobby),
    TerminateSession: Some(IDirectPlay8PeerImpl_TerminateSession),
};
