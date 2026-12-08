use crate::dplayx::dplay::DP_GetSPPlayerData;
use crate::dplayx::dplay::DP_HandleGameMessage;
use crate::dplayx::dplay::DP_HandleMessage;
use crate::dplayx::dplay::DP_SetSPPlayerData;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dplay): debug-channel macro, not translated here.

#[repr(C)]
pub struct IDirectPlaySPImpl {
    pub IDirectPlaySP_iface: IDirectPlaySP,
    pub ref_: LONG,
    pub remote_data: *mut core::ffi::c_void,
    pub remote_data_size: DWORD,
    pub local_data: *mut core::ffi::c_void,
    pub local_data_size: DWORD,
    pub dplay: *mut IDirectPlayImpl, // FIXME: This should perhaps be iface not impl
}

#[repr(C)]
pub struct DP_SPPLAYERDATA {
    pub lpPlayerLocalData: LPVOID,
    pub dwPlayerLocalDataSize: DWORD,

    pub lpPlayerRemoteData: LPVOID,
    pub dwPlayerRemoteDataSize: DWORD,
}

pub type LPDP_SPPLAYERDATA = *mut DP_SPPLAYERDATA;

// sdk/include/wine/debug.h: `__WINE_DBCL_FIXME = 0, /* 0x1 */`. The translation recalled 4,
// which tested a flag bit no channel sets: every FIXME here was silenced.
pub const __WINE_DBCL_FIXME: u32 = 0;

#[repr(C)]
struct __wine_debug_channel_flags_view {
    flags: u8,
}

unsafe extern "C" fn impl_from_IDirectPlaySP(mut iface: *mut IDirectPlaySP) -> *mut IDirectPlaySPImpl {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IDirectPlaySPImpl, IDirectPlaySP_iface),
    ) as *mut IDirectPlaySPImpl;
}

unsafe extern "system" fn IDirectPlaySPImpl_QueryInterface(iface: *mut IDirectPlaySP, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false || IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlaySP), riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
        IDirectPlaySP_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn IDirectPlaySPImpl_AddRef(iface: *mut IDirectPlaySP) -> ULONG {
    let This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    return ref_;
}

unsafe extern "system" fn IDirectPlaySPImpl_Release(iface: *mut IDirectPlaySP) -> ULONG {
    let This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_ == 0 {
        free((*This).remote_data);
        free((*This).local_data);
        free(This as *mut core::ffi::c_void);
    }

    ref_
}
unsafe extern "system" fn IDirectPlaySPImpl_AddMRUEntry(
    mut iface: *mut IDirectPlaySP,
    mut lpSection: LPCWSTR,
    mut lpKey: LPCWSTR,
    mut lpData: *const ::core::ffi::c_void,
    mut dwDataSize: DWORD,
    mut dwMaxEntries: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);

    /* Should be able to call the comctl32 undocumented MRU routines.
       I suspect that the interface works appropriately */

    if (*(core::ptr::addr_of!(__wine_dbch___default) as *const __wine_debug_channel_flags_view)).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut ::core::ffi::c_void = core::ptr::addr_of_mut!(__wine_dbch___default) as *mut ::core::ffi::c_void;
        let __dbcl: u32 = __WINE_DBCL_FIXME;
        ros_dbg_log(
            (__dbcl) as __wine_debug_class,
            (__dbch).cast(),
            b"dll/directx/wine/dplayx/dplaysp.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"IDirectPlaySPImpl_AddMRUEntry\0" as *const u8 as *const ::core::ffi::c_char,
            115 as ::core::ffi::c_int,
            b"(%p)->(%p,%p%p,0x%08lx,0x%08lx): stub\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            lpSection,
            lpKey,
            lpData,
            dwDataSize,
            dwMaxEntries,
        );
    }
    return DP_OK;
}

unsafe extern "system" fn IDirectPlaySPImpl_CreateAddress(
    iface: *mut IDirectPlaySP,
    guidSP: *const GUID,
    guidDataType: *const GUID,
    lpData: *const core::ffi::c_void,
    dwDataSize: DWORD,
    lpAddress: *mut core::ffi::c_void,
    lpdwAddressSize: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);

    WINE_FIXME!("(%p)->(%s,%s,%p,0x%08lx,%p,%p): stub\n", This, debugstr_guid(guidSP as *const _GUID), debugstr_guid(guidDataType as *const _GUID), lpData, dwDataSize, lpAddress, lpdwAddressSize);

    return DP_OK;
}

unsafe extern "system" fn IDirectPlaySPImpl_EnumAddress(
    iface: *mut IDirectPlaySP,
    lpEnumAddressCallback: LPDPENUMADDRESSCALLBACK,
    lpAddress: *const ::core::ffi::c_void,
    dwAddressSize: DWORD,
    lpContext: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
    WINE_TRACE!("(%p)->(%p,%p,0x%08lx,%p)\n", This, lpEnumAddressCallback, lpAddress, dwAddressSize, lpContext);
    DPL_EnumAddress(
        lpEnumAddressCallback,
        lpAddress as LPCVOID,
        dwAddressSize,
        lpContext as LPVOID,
    );
    return DP_OK;
}

unsafe extern "system" fn IDirectPlaySPImpl_EnumMRUEntries(
    iface: *mut IDirectPlaySP,
    lpSection: LPCWSTR,
    lpKey: LPCWSTR,
    lpEnumMRUCallback: LPENUMMRUCALLBACK,
    lpContext: *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);

    TRACE!(
        "(%p)->(%p,%p,%p,%p): stub\n",
        This,
        lpSection,
        lpKey,
        lpEnumMRUCallback,
        lpContext
    );

    /* Should be able to call the comctl32 undocumented MRU routines.
       I suspect that the interface works appropriately */

    return DP_OK;
}
unsafe extern "system" fn IDirectPlaySPImpl_GetPlayerFlags(
    mut iface: *mut IDirectPlaySP,
    mut idPlayer: DPID,
    mut lpdwPlayerFlags: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
    WINE_FIXME!("(%p)->(0x%08lx,%p): stub\n", This, idPlayer, lpdwPlayerFlags);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlaySPImpl_GetSPPlayerData(iface: *mut IDirectPlaySP, idPlayer: DPID, lplpData: *mut *mut ::core::ffi::c_void, lpdwDataSize: *mut DWORD, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
    let mut hr: HRESULT;
    let mut lpPlayerData: LPDP_SPPLAYERDATA = core::ptr::null_mut();

    hr = DP_GetSPPlayerData((*This).dplay, idPlayer, core::ptr::addr_of_mut!(lpPlayerData) as *mut *mut ::core::ffi::c_void);

    if hr < 0 {
        return DPERR_INVALIDPLAYER;
    }

    /* What to do in the case where there is nothing set yet? */
    if dwFlags == DPSET_LOCAL {
        *lplpData = (*lpPlayerData).lpPlayerLocalData as *mut ::core::ffi::c_void;
        *lpdwDataSize = (*lpPlayerData).dwPlayerLocalDataSize;
    } else if dwFlags == DPSET_REMOTE {
        *lplpData = (*lpPlayerData).lpPlayerRemoteData as *mut ::core::ffi::c_void;
        *lpdwDataSize = (*lpPlayerData).dwPlayerRemoteDataSize;
    }

    if (*lplpData).is_null() {
        hr = DPERR_GENERIC;
    }

    return hr;
}

unsafe extern "system" fn IDirectPlaySPImpl_HandleMessage(
    iface: *mut IDirectPlaySP,
    lpMessageBody: *mut ::core::ffi::c_void,
    dwMessageBodySize: DWORD,
    lpMessageHeader: *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
    let lpMsg: LPDPMSG_SENDENVELOPE = lpMessageBody as LPDPMSG_SENDENVELOPE;
    let mut hr: HRESULT = DPERR_GENERIC as HRESULT;
    let mut wCommandId: WORD;
    let mut wVersion: WORD;
    let mut data: DPSP_REPLYDATA = DPSP_REPLYDATA {
        lpSPMessageHeader: core::ptr::null_mut(),
        lpMessage: core::ptr::null_mut(),
        dwMessageSize: 0,
        idNameServer: 0,
        lpISP: core::ptr::null_mut(),
    };

    if dwMessageBodySize < (core::mem::size_of::<DPMSG_SENDENVELOPE>() as DWORD) {
        return DPERR_GENERIC as HRESULT;
    }

    if (*lpMsg).dwMagic != (DPMSGMAGIC_DPLAYMSG as DWORD) {
        let gameMsg: LPDPMSG_SYSMSGENVELOPE = lpMessageBody as LPDPMSG_SYSMSGENVELOPE;
        return DP_HandleGameMessage(
            (*This).dplay,
            lpMessageBody,
            dwMessageBodySize,
            (*gameMsg).dwPlayerFrom,
            (*gameMsg).dwPlayerTo,
        );
    }

    wCommandId = (*lpMsg).wCommandId;
    wVersion = (*lpMsg).wVersion;

    if (*lpMsg).dwMagic != (DPMSGMAGIC_DPLAYMSG as DWORD) {
        ERR!("Unknown magic 0x%08lx!\n", (*lpMsg).dwMagic);
        return DPERR_GENERIC as HRESULT;
    }

    /* Pass everything else to Direct Play */
    data.lpMessage = core::ptr::null_mut();
    data.dwMessageSize = 0 as DWORD;

    /* Pass this message to the dplay interface to handle */
    hr = DP_HandleMessage(
        (*This).dplay,
        lpMessageBody,
        dwMessageBodySize,
        lpMessageHeader,
        wCommandId,
        wVersion,
        core::ptr::addr_of_mut!(data.lpMessage),
        core::ptr::addr_of_mut!(data.dwMessageSize),
    );

    if hr < (0 as HRESULT) {
        ERR!("Command processing failed %s\n", DPLAYX_HresultToString(hr));
    }

    /* Do we want a reply? */
    if !data.lpMessage.is_null() {
        data.lpSPMessageHeader = lpMessageHeader;
        data.idNameServer = 0 as DPID;
        data.lpISP = iface;

        hr = (*(*(*(*This).dplay).dp2).spData.lpCB)
            .Reply
            .unwrap_unchecked()(core::ptr::addr_of_mut!(data));

        if hr < (0 as HRESULT) {
            ERR!("Reply failed %s\n", DPLAYX_HresultToString(hr));
        }
    }

    return hr;
}

unsafe extern "system" fn IDirectPlaySPImpl_SetSPPlayerData(
    iface: *mut IDirectPlaySP,
    idPlayer: DPID,
    lpData: *mut ::core::ffi::c_void,
    dwDataSize: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
    let mut hr: HRESULT;
    let mut lpPlayerEntry: LPDP_SPPLAYERDATA = core::ptr::null_mut();
    let mut lpPlayerData: LPVOID;
    WINE_TRACE!("(%p)->(0x%08lx,%p,0x%08lx,0x%08lx)\n", This, idPlayer, lpData, dwDataSize, dwFlags);

    hr = DP_GetSPPlayerData(
        (*This).dplay,
        idPlayer,
        core::ptr::addr_of_mut!(lpPlayerEntry) as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 {
        /* Player must not exist */
        return DPERR_INVALIDPLAYER;
    }

    lpPlayerData = malloc(dwDataSize as usize) as LPVOID;
    CopyMemory!(lpPlayerData, lpData, dwDataSize as usize);

    if dwFlags == DPSET_LOCAL {
        (*lpPlayerEntry).lpPlayerLocalData = lpPlayerData;
        (*lpPlayerEntry).dwPlayerLocalDataSize = dwDataSize;
    } else if dwFlags == DPSET_REMOTE {
        (*lpPlayerEntry).lpPlayerRemoteData = lpPlayerData;
        (*lpPlayerEntry).dwPlayerRemoteDataSize = dwDataSize;
    }

    hr = DP_SetSPPlayerData(
        (*This).dplay,
        idPlayer,
        lpPlayerEntry as *mut ::core::ffi::c_void,
    );

    return hr;
}
unsafe extern "system" fn IDirectPlaySPImpl_CreateCompoundAddress(
    mut iface: *mut IDirectPlaySP,
    mut lpElements: *const DPCOMPOUNDADDRESSELEMENT,
    mut dwElementCount: DWORD,
    mut lpAddress: *mut ::core::ffi::c_void,
    mut lpdwAddressSize: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
    WINE_FIXME!("(%p)->(%p,0x%08lx,%p,%p): stub\n", This, lpElements, dwElementCount, lpAddress, lpdwAddressSize);
    return DP_OK;
}
unsafe extern "system" fn IDirectPlaySPImpl_GetSPData(
    iface: *mut IDirectPlaySP,
    lplpData: *mut *mut core::ffi::c_void,
    lpdwDataSize: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
    let mut hr: HRESULT = DP_OK;
    WINE_TRACE!("(%p)->(%p,%p,0x%08lx)\n", This, lplpData, lpdwDataSize, dwFlags);
    if dwFlags != DPSET_REMOTE as DWORD {
        WINE_TRACE!("Undocumented dwFlags 0x%08lx used\n", dwFlags);
    }
    if dwFlags == DPSET_REMOTE as DWORD {
        *lpdwDataSize = (*This).remote_data_size;
        *lplpData = (*This).remote_data;
        if (*This).remote_data.is_null() {
            hr = DPERR_GENERIC;
        }
    } else if dwFlags == DPSET_LOCAL as DWORD {
        *lpdwDataSize = (*This).local_data_size;
        *lplpData = (*This).local_data;
        if (*This).local_data.is_null() {
            hr = DPERR_GENERIC;
        }
    }
    return hr;
}

unsafe extern "system" fn IDirectPlaySPImpl_SetSPData(iface: *mut IDirectPlaySP, lpData: LPVOID, dwDataSize: DWORD, dwFlags: DWORD) -> HRESULT {
  let This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
  let mut lpSpData: LPVOID;

  /* ... but most service providers call this with 1 */
  /* Guess that this is using a DPSET_LOCAL or DPSET_REMOTE type of
   * thing?
   */
  if dwFlags != DPSET_REMOTE {
  }

  lpSpData = malloc(dwDataSize as usize) as LPVOID;
  CopyMemory!(lpSpData, lpData, dwDataSize as usize);

  /* If we have data already allocated, free it and replace it */
  if dwFlags == DPSET_REMOTE {
    free((*This).remote_data);
    (*This).remote_data_size = dwDataSize;
    (*This).remote_data = lpSpData;
  } else if dwFlags == DPSET_LOCAL {
    free((*This).local_data);
    (*This).local_data = lpSpData;
    (*This).local_data_size = dwDataSize;
  }

  return DP_OK;
}
unsafe extern "system" fn IDirectPlaySPImpl_SendComplete(iface: *mut IDirectPlaySP, unknownA: *mut core::ffi::c_void, unknownB: DWORD) {
    let mut This: *mut IDirectPlaySPImpl = impl_from_IDirectPlaySP(iface);
}
#[no_mangle]
pub unsafe extern "C" fn dplaysp_create(riid: *const IID, ppv: *mut *mut core::ffi::c_void, dp: *mut IDirectPlayImpl) -> HRESULT {
    let mut obj: *mut IDirectPlaySPImpl = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    TRACE!("(%s, %p)\n", debugstr_guid(riid), ppv);
    *ppv = core::ptr::null_mut();
    obj = calloc((1 as usize) as _, (core::mem::size_of::<IDirectPlaySPImpl>() as usize) as _) as *mut IDirectPlaySPImpl;
    if obj.is_null() {
        return DPERR_OUTOFMEMORY;
    }
    (*obj).IDirectPlaySP_iface.lpVtbl = core::ptr::addr_of!(directPlaySPVT) as *const IDirectPlaySPVtbl;
    (*obj).ref_ = 1 as LONG;
    (*obj).dplay = dp;
    hr = IDirectPlaySP_QueryInterface(core::ptr::addr_of_mut!((*obj).IDirectPlaySP_iface), riid, ppv);
    IDirectPlaySP_Release(core::ptr::addr_of_mut!((*obj).IDirectPlaySP_iface));
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn DPSP_CreateSPPlayerData() -> LPVOID {
    WINE_TRACE!("Creating SPPlayer data struct\n");
    return calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<DP_SPPLAYERDATA>() as size_t) as _,
    ) as LPVOID;
}

// COM vtable tables — generated from dplaysp.c by vtbl_gen.py
/// dplaysp.c:677 `static const IDirectPlaySPVtbl directPlaySPVT`  (slot order: rust:types_amd64.rs)
pub static directPlaySPVT: IDirectPlaySPVtbl = IDirectPlaySPVtbl {
    QueryInterface: Some(IDirectPlaySPImpl_QueryInterface),
    AddRef: Some(IDirectPlaySPImpl_AddRef),
    Release: Some(IDirectPlaySPImpl_Release),
    AddMRUEntry: Some(IDirectPlaySPImpl_AddMRUEntry),
    CreateAddress: Some(IDirectPlaySPImpl_CreateAddress),
    EnumAddress: Some(IDirectPlaySPImpl_EnumAddress),
    EnumMRUEntries: Some(IDirectPlaySPImpl_EnumMRUEntries),
    GetPlayerFlags: Some(IDirectPlaySPImpl_GetPlayerFlags),
    GetSPPlayerData: Some(IDirectPlaySPImpl_GetSPPlayerData),
    HandleMessage: Some(IDirectPlaySPImpl_HandleMessage),
    SetSPPlayerData: Some(IDirectPlaySPImpl_SetSPPlayerData),
    CreateCompoundAddress: Some(IDirectPlaySPImpl_CreateCompoundAddress),
    GetSPData: Some(IDirectPlaySPImpl_GetSPData),
    SetSPData: Some(IDirectPlaySPImpl_SetSPData),
    SendComplete: Some(IDirectPlaySPImpl_SendComplete),
};
