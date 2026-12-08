use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dplay): debug-channel declaration, no runtime data emitted here.

#[repr(C)]
pub struct IDPLobbySPImpl {
    pub IDPLobbySP_iface: IDPLobbySP,
    pub ref_: LONG,
    pub dplay: *mut IDirectPlayImpl,
}

pub type PIDPLobbySPImpl = *mut IDPLobbySPImpl;

unsafe extern "C" fn impl_from_IDPLobbySP(iface: *mut IDPLobbySP) -> *mut IDPLobbySPImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDPLobbySPImpl, IDPLobbySP_iface)) as *mut IDPLobbySPImpl;
}

unsafe extern "system" fn IDPLobbySPImpl_QueryInterface(
    iface: *mut IDPLobbySP,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IDPLobbySP), riid) != false
    {
        *ppv = iface as *mut core::ffi::c_void;
        IDPLobbySP_AddRef!(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn IDPLobbySPImpl_AddRef(iface: *mut IDPLobbySP) -> ULONG {
    let This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn IDPLobbySPImpl_Release(iface: *mut IDPLobbySP) -> ULONG {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn IDPLobbySPImpl_AddGroupToGroup(
    iface: *mut IDPLobbySP,
    argtg: *mut SPDATA_ADDREMOTEGROUPTOGROUP,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, argtg);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_AddPlayerToGroup(
    iface: *mut IDPLobbySP,
    arptg: *mut SPDATA_ADDREMOTEPLAYERTOGROUP,
) -> HRESULT {
    let This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    FIXME!("(%p)->(%p):stub\n", This, arptg);
    return DP_OK;
}
unsafe extern "system" fn IDPLobbySPImpl_CreateGroup(
    mut iface: *mut IDPLobbySP,
    mut crg: *mut SPDATA_CREATEREMOTEGROUP,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, crg);
    return DP_OK;
}
unsafe extern "system" fn IDPLobbySPImpl_CreateGroupInGroup(
    iface: *mut IDPLobbySP,
    crgig: *mut SPDATA_CREATEREMOTEGROUPINGROUP,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, crgig);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_DeleteGroupFromGroup(
    mut iface: *mut IDPLobbySP,
    mut drgfg: *mut SPDATA_DELETEREMOTEGROUPFROMGROUP,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, drgfg);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_DeletePlayerFromGroup(
    mut iface: *mut IDPLobbySP,
    mut drpfg: *mut SPDATA_DELETEREMOTEPLAYERFROMGROUP,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    FIXME!("(%p)->(%p):stub\n", This, drpfg);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_DestroyGroup(
    iface: *mut IDPLobbySP,
    drg: *mut SPDATA_DESTROYREMOTEGROUP,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, drg);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_EnumSessionsResponse(
    iface: *mut IDPLobbySP,
    er: *mut SPDATA_ENUMSESSIONSRESPONSE,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    FIXME!("(%p)->(%p):stub\n", This, er);
    return DP_OK;
}
unsafe extern "system" fn IDPLobbySPImpl_GetSPDataPointer(
    mut iface: *mut IDPLobbySP,
    mut lplpData: *mut LPVOID,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, lplpData);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_HandleMessage(
    mut iface: *mut IDPLobbySP,
    mut hm: *mut SPDATA_HANDLEMESSAGE,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    FIXME!("(%p)->(%p):stub\n", This, hm);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_SendChatMessage(
    mut iface: *mut IDPLobbySP,
    mut cm: *mut SPDATA_CHATMESSAGE,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, cm);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_SetGroupName(
    mut iface: *mut IDPLobbySP,
    mut srgn: *mut SPDATA_SETREMOTEGROUPNAME,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, srgn);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_SetPlayerName(iface: *mut IDPLobbySP, srpn: *mut SPDATA_SETREMOTEPLAYERNAME) -> HRESULT {
    let This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    FIXME!("(%p)->(%p):stub\n", This, srpn);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_SetSessionDesc(
    iface: *mut IDPLobbySP,
    ssd: *mut SPDATA_SETSESSIONDESC,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, ssd);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_SetSPDataPointer(iface: *mut IDPLobbySP, lpData: *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    FIXME!("(%p)->(%p):stub\n", This, lpData);
    return DP_OK;
}

unsafe extern "system" fn IDPLobbySPImpl_StartSession(
    mut iface: *mut IDPLobbySP,
    mut ssc: *mut SPDATA_STARTSESSIONCOMMAND,
) -> HRESULT {
    let mut This: *mut IDPLobbySPImpl = impl_from_IDPLobbySP(iface);
    WINE_FIXME!("(%p)->(%p):stub\n", This, ssc);
    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn dplobbysp_create(
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
    mut dp: *mut IDirectPlayImpl,
) -> HRESULT {
    let mut obj: *mut IDPLobbySPImpl = ::core::ptr::null_mut::<IDPLobbySPImpl>();
    let mut hr: HRESULT = 0;

    *ppv = ::core::ptr::null_mut();
    obj = malloc(::core::mem::size_of::<IDPLobbySPImpl>() as size_t) as *mut IDPLobbySPImpl;
    if obj.is_null() {
        return DPERR_OUTOFMEMORY;
    }

    (*obj).IDPLobbySP_iface.lpVtbl = &raw const dpLobbySPVT as *const IDPLobbySPVtbl;
    (*obj).ref_ = 1;
    (*obj).dplay = dp;

    hr = IDPLobbySP_QueryInterface!(&raw mut (*obj).IDPLobbySP_iface, riid, ppv);
    IDPLobbySP_Release!(&raw mut (*obj).IDPLobbySP_iface);

    return hr;
}

// COM vtable tables — generated from lobbysp.c by vtbl_gen.py
/// lobbysp.c:207 `static const IDPLobbySPVtbl dpLobbySPVT`  (slot order: rust:types_amd64.rs)
pub static dpLobbySPVT: IDPLobbySPVtbl = IDPLobbySPVtbl {
    QueryInterface: Some(IDPLobbySPImpl_QueryInterface),
    AddRef: Some(IDPLobbySPImpl_AddRef),
    Release: Some(IDPLobbySPImpl_Release),
    AddGroupToGroup: Some(IDPLobbySPImpl_AddGroupToGroup),
    AddPlayerToGroup: Some(IDPLobbySPImpl_AddPlayerToGroup),
    CreateGroup: Some(IDPLobbySPImpl_CreateGroup),
    CreateGroupInGroup: Some(IDPLobbySPImpl_CreateGroupInGroup),
    DeleteGroupFromGroup: Some(IDPLobbySPImpl_DeleteGroupFromGroup),
    DeletePlayerFromGroup: Some(IDPLobbySPImpl_DeletePlayerFromGroup),
    DestroyGroup: Some(IDPLobbySPImpl_DestroyGroup),
    EnumSessionsResponse: Some(IDPLobbySPImpl_EnumSessionsResponse),
    GetSPDataPointer: Some(IDPLobbySPImpl_GetSPDataPointer),
    HandleMessage: Some(IDPLobbySPImpl_HandleMessage),
    SendChatMessage: Some(IDPLobbySPImpl_SendChatMessage),
    SetGroupName: Some(IDPLobbySPImpl_SetGroupName),
    SetPlayerName: Some(IDPLobbySPImpl_SetPlayerName),
    SetSessionDesc: Some(IDPLobbySPImpl_SetSessionDesc),
    SetSPDataPointer: Some(IDPLobbySPImpl_SetSPDataPointer),
    StartSession: Some(IDPLobbySPImpl_StartSession),
};
