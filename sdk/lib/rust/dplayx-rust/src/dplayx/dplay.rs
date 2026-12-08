// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1C475CFC81B6: [u16; 12] = [
    0x0064u16, 0x0077, 0x0052, 0x0065, 0x0073, 0x0065, 0x0072, 0x0076, 0x0065, 0x0064,
    0x0031, 0x0000,
];
pub static RUSTCONV_WSTR_239D907E0490: [u16; 5] = [0x0047u16, 0x0075, 0x0069, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_332FB550977A: [u16; 13] = [
    0x0044u16, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0057, 0x0000,
];
pub static RUSTCONV_WSTR_3CA2BD913552: [u16; 12] = [
    0x0064u16, 0x0077, 0x0052, 0x0065, 0x0073, 0x0065, 0x0072, 0x0076, 0x0065, 0x0064,
    0x0032, 0x0000,
];
pub static RUSTCONV_WSTR_F3C6A8F2AC47: [u16; 4] = [0x0025u16, 0x006C, 0x0075, 0x0000];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut kludgePlayerGroupId: LONG = 1000 as LONG;

static mut connectionsInitialized: BOOL = 0;

#[repr(C)]
pub struct _DPRGOPContext {
    pub This: *mut IDirectPlayImpl,
    pub bAnsi: BOOL,
    pub idGroup: DPID,
}
pub type DPRGOPContext = _DPRGOPContext;
pub type lpDPRGOPContext = *mut DPRGOPContext;

#[repr(C)]
pub struct _DPFAGContext {
    pub This: *mut IDirectPlayImpl,
    pub idPlayer: DPID,
    pub bAnsi: BOOL,
}
pub type DPFAGContext = _DPFAGContext;
pub type lpDPFAGContext = *mut DPFAGContext;

#[repr(C)]
pub struct tagCreateEnum {
    pub lpConn: LPVOID,
    pub lpGuid: LPCGUID,
}
pub type CreateEnumData = tagCreateEnum;
pub type lpCreateEnumData = *mut CreateEnumData;

pub const DPID_NOPARENT_GROUP: DPID = 0;
pub const DPID_SYSTEM_GROUP: DPID = DPID_NOPARENT_GROUP;
pub const DPID_NAME_SERVER: DPID = 0x19a9d65b;

unsafe extern "C" fn impl_from_IDirectPlay(iface: *mut IDirectPlay) -> *mut IDirectPlayImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDirectPlayImpl, IDirectPlay_iface)) as *mut IDirectPlayImpl;
}

unsafe extern "C" fn impl_from_IDirectPlay2(mut iface: *mut IDirectPlay2) -> *mut IDirectPlayImpl {
    return (iface as *mut u8).sub(core::mem::offset_of!(IDirectPlayImpl, IDirectPlay2_iface)) as *mut IDirectPlayImpl;
}

unsafe extern "C" fn impl_from_IDirectPlay2A(mut iface: *mut IDirectPlay2A) -> *mut IDirectPlayImpl {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(IDirectPlayImpl, IDirectPlay2A_iface) as ULONG_PTR,
    ) as *mut IDirectPlayImpl;
}

unsafe extern "C" fn impl_from_IDirectPlay3A(iface: *mut IDirectPlay3A) -> *mut IDirectPlayImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IDirectPlayImpl, IDirectPlay3A_iface))
        as *mut IDirectPlayImpl;
}

unsafe extern "C" fn impl_from_IDirectPlay3(mut iface: *mut IDirectPlay3) -> *mut IDirectPlayImpl {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(IDirectPlayImpl, IDirectPlay3_iface),
    ) as *mut IDirectPlayImpl;
}

unsafe extern "C" fn impl_from_IDirectPlay4A(mut iface: *mut IDirectPlay4A) -> *mut IDirectPlayImpl {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(IDirectPlayImpl, IDirectPlay4A_iface),
    ) as *mut IDirectPlayImpl;
}

unsafe extern "C" fn impl_from_IDirectPlay4(iface: *mut IDirectPlay4) -> *mut IDirectPlayImpl {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IDirectPlayImpl, IDirectPlay4_iface)) as *mut IDirectPlayImpl;
}

unsafe extern "C" fn DP_CreateDirectPlay2(mut lpDP: LPVOID) -> BOOL {
    let mut This: *mut IDirectPlayImpl = lpDP as *mut IDirectPlayImpl;
    (*This).dp2 = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<DirectPlay2Data>() as size_t) as _,
    ) as *mut DirectPlay2Data;
    if (*This).dp2.is_null() {
        return FALSE as BOOL;
    }
    (*(*This).dp2).bConnectionOpen = FALSE as BOOL;
    (*(*This).dp2).hEnumSessionThread = INVALID_HANDLE_VALUE;
    (*(*This).dp2).dwEnumSessionLock = 0 as DWORD;
    (*(*This).dp2).bHostInterface = FALSE as BOOL;
    loop {
        (*(*This).dp2).receiveMsgs.lpQHFirst = ::core::ptr::null_mut::<DPMSG>();
        (*(*This).dp2).receiveMsgs.lpQHLast =
            core::ptr::addr_of_mut!((*(*This).dp2).receiveMsgs.lpQHFirst);
        if !((0) != 0) {
            break;
        }
    }
    loop {
        (*(*This).dp2).repliesExpected.lpQHFirst =
            ::core::ptr::null_mut::<tagDP_MSG_REPLY_STRUCT_LIST>();
        (*(*This).dp2).repliesExpected.lpQHLast =
            core::ptr::addr_of_mut!((*(*This).dp2).repliesExpected.lpQHFirst);
        if !((0) != 0) {
            break;
        }
    }
    if NS_InitializeSessionCache(core::ptr::addr_of_mut!((*(*This).dp2).lpNameServerData)) == 0 {
        return FALSE as BOOL;
    }
    (*(*This).dp2).lpSessionDesc = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<tagDPSESSIONDESC2>() as size_t) as _,
    ) as LPDPSESSIONDESC2;
    if (*(*This).dp2).lpSessionDesc.is_null() {
        return FALSE as BOOL;
    }
    (*(*(*This).dp2).lpSessionDesc).dwSize = ::core::mem::size_of::<tagDPSESSIONDESC2>() as DWORD;
    (*(*This).dp2).spData.dwSPVersion = DPSP_MAJORVERSION as DWORD;
    (*(*This).dp2).spData.lpCB = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<tagDPSP_SPCALLBACKS>() as size_t) as _,
    ) as LPDPSP_SPCALLBACKS;
    (*(*(*This).dp2).spData.lpCB).dwSize = ::core::mem::size_of::<tagDPSP_SPCALLBACKS>() as DWORD;
    (*(*(*This).dp2).spData.lpCB).dwVersion = DPSP_MAJORVERSION as DWORD;
    if (dplaysp_create(
        core::ptr::addr_of!(IID_IDirectPlaySP),
        core::ptr::addr_of_mut!((*(*This).dp2).spData.lpISP) as *mut *mut ::core::ffi::c_void,
        This,
    )) < 0
    {
        return FALSE as BOOL;
    }
    (*(*This).dp2).dplspData.dwSPVersion = DPSP_MAJORVERSION as DWORD;
    (*(*This).dp2).dplspData.lpCB = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<SP_CALLBACKS>() as size_t) as _,
    ) as LPSP_CALLBACKS;
    (*(*(*This).dp2).dplspData.lpCB).dwSize = ::core::mem::size_of::<SP_CALLBACKS>() as DWORD;
    if (dplobbysp_create(
        core::ptr::addr_of!(IID_IDPLobbySP),
        core::ptr::addr_of_mut!((*(*This).dp2).dplspData.lpISP) as *mut *mut ::core::ffi::c_void,
        This,
    )) < 0
    {
        return FALSE as BOOL;
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn DP_DestroyDirectPlay2(mut lpDP: LPVOID) -> BOOL {
    let mut This: *mut IDirectPlayImpl = lpDP as *mut IDirectPlayImpl;

    if (*(*This).dp2).hEnumSessionThread != INVALID_HANDLE_VALUE {
        TerminateThread((*(*This).dp2).hEnumSessionThread, 0);
        CloseHandle((*(*This).dp2).hEnumSessionThread);
    }

    /* Finish with the SP - have it shutdown */
    if (*(*(*This).dp2).spData.lpCB).ShutdownEx.is_some() {
        let mut data: DPSP_SHUTDOWNDATA = core::mem::zeroed();

        data.lpISP = (*(*This).dp2).spData.lpISP;

        ((*(*(*This).dp2).spData.lpCB).ShutdownEx.unwrap_unchecked())(core::ptr::addr_of_mut!(data));
    } else if (*(*(*This).dp2).spData.lpCB).Shutdown.is_some() {
        /* obsolete interface */
        ((*(*(*This).dp2).spData.lpCB).Shutdown.unwrap_unchecked())();
    }

    /* Unload the SP (if it exists) */
    if (*(*This).dp2).hServiceProvider != core::ptr::null_mut() {
        FreeLibrary((*(*This).dp2).hServiceProvider);
    }

    /* Unload the Lobby Provider (if it exists) */
    if (*(*This).dp2).hDPLobbyProvider != core::ptr::null_mut() {
        FreeLibrary((*(*This).dp2).hDPLobbyProvider);
    }

    /* FIXME: Need to delete receive and send msgs queue contents */

    NS_DeleteSessionCache((*(*This).dp2).lpNameServerData);

    free(((*(*This).dp2).dplspData.lpCB).cast());
    free(((*(*This).dp2).lpSessionDesc).cast());

    IDirectPlaySP_Release((*(*This).dp2).spData.lpISP);

    /* Delete the contents */
    free(((*This).dp2).cast());

    return (TRUE) as BOOL;
}

unsafe extern "C" fn dplay_destroy(mut obj: *mut IDirectPlayImpl) {
    DP_DestroyDirectPlay2(obj as LPVOID);
    (*(*obj).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        0 as DWORD_PTR;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*obj).lock));
    free(obj as *mut core::ffi::c_void);
}

unsafe extern "C" fn DP_NextObjectId() -> DPID {
    return InterlockedIncrement(core::ptr::addr_of_mut!(kludgePlayerGroupId)) as DPID;
}

unsafe extern "C" fn DP_CopyString(dst: *mut *mut core::ffi::c_char, src: *const core::ffi::c_void, dstAnsi: BOOL, srcAnsi: BOOL, buffer: *mut core::ffi::c_void, offset: DWORD) -> DWORD {
    let mut dstPtr: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut dstSize: DWORD = 0 as DWORD;
    let mut size: DWORD;

    if src.is_null() {
        if !buffer.is_null() {
            *dst = core::ptr::null_mut();
        }
        return 0 as DWORD;
    }

    if !buffer.is_null() {
        dstPtr = (buffer as *mut core::ffi::c_char).offset(offset as isize) as *mut core::ffi::c_void;
        dstSize = INT_MAX as DWORD;
        *dst = dstPtr as *mut core::ffi::c_char;
    }

    if dstAnsi == srcAnsi {
        if srcAnsi != 0 {
            size = (strlen(src as *const core::ffi::c_char) as DWORD).wrapping_add(1 as DWORD);
        } else {
            size = ((wcslen(src as *const WCHAR) as usize).wrapping_add(1 as usize))
                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize) as DWORD;
        }

        if !dstPtr.is_null() {
            memcpy(dstPtr, src, size as usize);
        }
    } else {
        if srcAnsi != 0 {
            size = (MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                src as LPCSTR,
                -(1 as core::ffi::c_int),
                dstPtr as LPWSTR,
                dstSize as core::ffi::c_int,
            ) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize) as DWORD;
        } else {
            size = WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                src as LPCWSTR,
                -(1 as core::ffi::c_int),
                dstPtr as LPSTR,
                dstSize as core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            ) as DWORD;
        }
    }

    return size;
}

unsafe extern "C" fn DP_DuplicateString(src: *const core::ffi::c_void, dstAnsi: BOOL, srcAnsi: BOOL) -> *mut core::ffi::c_void {
    let mut size: DWORD = 0;
    let mut dst: *mut core::ffi::c_char = core::ptr::null_mut();

    if src.is_null() {
        return core::ptr::null_mut();
    }

    size = DP_CopyString(
        core::ptr::null_mut::<*mut core::ffi::c_char>(),
        src,
        dstAnsi,
        srcAnsi,
        core::ptr::null_mut::<core::ffi::c_void>(),
        0,
    );

    dst = malloc(size as usize) as *mut core::ffi::c_char;
    if dst.is_null() {
        return core::ptr::null_mut();
    }

    DP_CopyString(
        core::ptr::addr_of_mut!(dst),
        src,
        dstAnsi,
        srcAnsi,
        dst as *mut core::ffi::c_void,
        0,
    );

    return dst as *mut core::ffi::c_void;
}

unsafe extern "C" fn DP_QueuePlayerMessage(
    This: *mut IDirectPlayImpl,
    fromId: DPID,
    player: *mut PlayerData,
    excludeId: DPID,
    msg: *mut ::core::ffi::c_void,
    copyMessage: FN_COPY_MESSAGE,
    genericSize: DWORD,
) -> HRESULT {
    let mut elem: *mut DPMSG = ::core::ptr::null_mut::<DPMSG>();
    let mut msgSize: DWORD = 0;
    if !(((*player).dwFlags & (DPLAYI_PLAYER_PLAYERLOCAL as DWORD)) != 0) {
        return DP_OK;
    }
    if ((*player).dwFlags & (DPLAYI_PLAYER_SYSPLAYER as DWORD)) != 0 {
        return DP_OK;
    }
    if (*player).dpid == excludeId {
        return DP_OK;
    }
    elem = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<DPMSG>() as size_t) as _,
    ) as *mut DPMSG;
    if elem.is_null() {
        return DPERR_OUTOFMEMORY;
    }
    msgSize = (copyMessage.unwrap_unchecked())(
        ::core::ptr::null_mut::<DPMSG_GENERIC>(),
        msg as *mut DPMSG_GENERIC,
        genericSize,
        (FALSE as i32),
    );
    (*elem).msg = malloc(msgSize as size_t) as *mut DPMSG_GENERIC;
    if (*elem).msg.is_null() {
        free(elem as *mut ::core::ffi::c_void);
        return DPERR_OUTOFMEMORY;
    }
    (copyMessage.unwrap_unchecked())(
        (*elem).msg,
        msg as *mut DPMSG_GENERIC,
        genericSize,
        (FALSE as i32),
    );

    (*elem).fromId = fromId;
    (*elem).toId = (*player).dpid;
    (*elem).copyMessage = copyMessage;
    (*elem).genericSize = genericSize;

    loop {
        (*elem).msgs.lpQNext = ::core::ptr::null_mut::<DPMSG>();
        (*elem).msgs.lpQPrev = (*(*This).dp2).receiveMsgs.lpQHLast;
        *(*(*This).dp2).receiveMsgs.lpQHLast = elem;
        (*(*This).dp2).receiveMsgs.lpQHLast = ::core::ptr::addr_of_mut!((*elem).msgs.lpQNext);
        if !((0) != 0) {
            break;
        }
    }

    if !(*player).hEvent.is_null() {
        SetEvent((*player).hEvent);
    }

    return DP_OK;
}

unsafe extern "C" fn DP_QueueMessage(
    This: *mut IDirectPlayImpl,
    fromId: DPID,
    toId: DPID,
    excludeId: DPID,
    msg: *mut core::ffi::c_void,
    copyMessage: FN_COPY_MESSAGE,
    genericSize: DWORD,
) -> HRESULT {
    let mut plist: *mut PlayerList = core::ptr::null_mut();
    let mut group: *mut GroupData = core::ptr::null_mut();
    let mut hr: HRESULT;

    plist = DP_FindPlayer(This, toId) as *mut PlayerList;
    if !plist.is_null() {
        return DP_QueuePlayerMessage(
            This,
            fromId,
            (*plist).lpPData as *mut PlayerData,
            excludeId,
            msg,
            copyMessage,
            genericSize,
        );
    }

    group = DP_FindAnyGroup(This, toId) as *mut GroupData;
    if !group.is_null() {
        plist = (*group).players.lpQHFirst;
        while !plist.is_null() {
            hr = DP_QueuePlayerMessage(
                This,
                fromId,
                (*plist).lpPData as *mut PlayerData,
                excludeId,
                msg,
                copyMessage,
                genericSize,
            );
            if hr < 0 {
                return hr;
            }
            plist = (*plist).players.lpQNext;
        }

        return DP_OK;
    }

    return DPERR_INVALIDPLAYER;
}

unsafe extern "C" fn DP_CopyGeneric(
    genericDst: *mut DPMSG_GENERIC,
    genericSrc: *mut DPMSG_GENERIC,
    genericSize: DWORD,
    ansi: BOOL,
) -> DWORD {
    if genericDst.is_null() {
        return genericSize;
    }

    memcpy(
        genericDst as *mut core::ffi::c_void,
        genericSrc as *const core::ffi::c_void,
        genericSize as usize,
    );

    return genericSize;
}

unsafe extern "C" fn DP_CopyCreatePlayerOrGroup(
    mut genericDst: *mut DPMSG_GENERIC,
    mut genericSrc: *mut DPMSG_GENERIC,
    mut genericSize: DWORD,
    mut ansi: BOOL,
) -> DWORD {
    let mut src: *mut DPMSG_CREATEPLAYERORGROUP = genericSrc as *mut DPMSG_CREATEPLAYERORGROUP;
    let mut dst: *mut DPMSG_CREATEPLAYERORGROUP = genericDst as *mut DPMSG_CREATEPLAYERORGROUP;
    let mut offset: DWORD = core::mem::size_of::<DPMSG_CREATEPLAYERORGROUP>() as DWORD;
    if !dst.is_null() {
        *dst = *src;
    }
    if !(*src).lpData.is_null() {
        if !dst.is_null() {
            (*dst).lpData = (dst as *mut core::ffi::c_char).offset(offset as isize) as LPVOID;
            memcpy(
                (*dst).lpData as *mut core::ffi::c_void,
                (*src).lpData as *const core::ffi::c_void,
                (*src).dwDataSize as usize,
            );
        }
        offset = offset.wrapping_add((*src).dwDataSize);
    }
    offset = offset.wrapping_add(DP_CopyString(
        (core::ptr::addr_of_mut!((*dst).dpnName.__bindgen_anon_1.lpszShortNameA) as *mut core::ffi::c_void).cast(),
        (*src).dpnName.__bindgen_anon_1.lpszShortNameA as *const core::ffi::c_void,
        ansi,
        (FALSE) as BOOL,
        genericDst as *mut core::ffi::c_void,
        offset,
    ));
    offset = offset.wrapping_add(DP_CopyString(
        (core::ptr::addr_of_mut!((*dst).dpnName.__bindgen_anon_2.lpszLongNameA) as *mut core::ffi::c_void).cast(),
        (*src).dpnName.__bindgen_anon_2.lpszLongNameA as *const core::ffi::c_void,
        ansi,
        (FALSE) as BOOL,
        genericDst as *mut core::ffi::c_void,
        offset,
    ));
    return offset;
}

unsafe extern "C" fn DP_CopySetPlayerOrGroupData(
    mut genericDst: *mut DPMSG_GENERIC,
    mut genericSrc: *mut DPMSG_GENERIC,
    mut genericSize: DWORD,
    mut ansi: BOOL,
) -> DWORD {
    let mut src: *mut DPMSG_SETPLAYERORGROUPDATA = genericSrc as *mut DPMSG_SETPLAYERORGROUPDATA;
    let mut dst: *mut DPMSG_SETPLAYERORGROUPDATA = genericDst as *mut DPMSG_SETPLAYERORGROUPDATA;
    let mut offset: DWORD = core::mem::size_of::<DPMSG_SETPLAYERORGROUPDATA>() as DWORD;
    if !dst.is_null() {
        *dst = *src;
    }
    if !(*src).lpData.is_null() {
        if !dst.is_null() {
            (*dst).lpData = (dst as *mut core::ffi::c_char).offset(offset as isize) as LPVOID;
            memcpy(
                (*dst).lpData as *mut core::ffi::c_void,
                (*src).lpData as *const core::ffi::c_void,
                (*src).dwDataSize as usize,
            );
        }
        offset = offset.wrapping_add((*src).dwDataSize);
    }
    return offset;
}
#[no_mangle]
pub unsafe extern "C" fn DP_HandleMessage(This: *mut IDirectPlayImpl, messageBody: *mut ::core::ffi::c_void, dwMessageBodySize: DWORD, messageHeader: *mut ::core::ffi::c_void, wCommandId: WORD, wVersion: WORD, lplpReply: *mut *mut ::core::ffi::c_void, lpdwMsgSize: *mut DWORD) -> HRESULT {
    TRACE!(
        "(%p)->(%p,0x%08lx,%p,%u,%u)\n",
        This,
        messageBody,
        dwMessageBodySize,
        messageHeader,
        wCommandId as i32,
        wVersion as i32
    );
    let mut fallthrough_to_self: bool = false;
    match (wCommandId as i32) as u32 {
        DPMSGCMD_ENUMSESSIONSREQUEST => {
            /* Reply expected */
            NS_ReplyToEnumSessionsRequest(
                messageBody as LPCVOID,
                lplpReply as *mut LPVOID,
                lpdwMsgSize as LPDWORD,
                This,
            );
        }
        DPMSGCMD_ENUMSESSIONSREPLY => {
            EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
            /* No reply expected */
            NS_AddRemoteComputerAsNameServer(
                messageHeader as LPCVOID,
                (*(*This).dp2).spData.dwSPHeaderSize,
                messageBody as LPCDPMSG_ENUMSESSIONSREPLY,
                dwMessageBodySize,
                (*(*This).dp2).lpNameServerData,
            );
            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        }
        DPMSGCMD_REQUESTNEWPLAYERID => {
            let lpcMsg: LPCDPMSG_REQUESTNEWPLAYERID = messageBody as LPCDPMSG_REQUESTNEWPLAYERID;
            let mut lpReply: LPDPMSG_NEWPLAYERIDREPLY = core::ptr::null_mut();

            *lpdwMsgSize = (*(*This).dp2)
                .spData
                .dwSPHeaderSize
                .wrapping_add(core::mem::size_of::<DPMSG_NEWPLAYERIDREPLY>() as DWORD);

            *lplpReply = calloc(
                (1 as size_t) as _,
                (*lpdwMsgSize as size_t) as _,
            );

            FIXME!(
                "Ignoring dwFlags 0x%08lx in request msg\n",
                (*lpcMsg).dwFlags
            );

            /* Setup the reply */
            lpReply = ((*lplpReply) as *mut BYTE)
                .offset((*(*This).dp2).spData.dwSPHeaderSize as isize)
                as LPDPMSG_NEWPLAYERIDREPLY;

            (*lpReply).envelope.dwMagic = DPMSGMAGIC_DPLAYMSG as DWORD;
            (*lpReply).envelope.wCommandId = DPMSGCMD_NEWPLAYERIDREPLY as WORD;
            (*lpReply).envelope.wVersion = DPMSGVER_DP6 as WORD;

            (*lpReply).dpidNewPlayerId = DP_NextObjectId();

            TRACE!(
                "Allocating new playerid 0x%08lx from remote request\n",
                (*lpReply).dpidNewPlayerId
            );
        }
        DPMSGCMD_CREATESESSION => {
            let mut msg: *mut DPMSG_CREATESESSION = core::ptr::null_mut();
            let mut playerInfo: DPPLAYERINFO = core::mem::zeroed();
            let mut offset: DWORD = 0 as DWORD;
            let mut hr: HRESULT = 0;

            if (dwMessageBodySize as usize) < core::mem::size_of::<DPMSG_CREATESESSION>() as usize {
                return DPERR_GENERIC;
            }
            msg = messageBody as *mut DPMSG_CREATESESSION;
            offset = offset.wrapping_add(core::mem::size_of::<DPMSG_CREATESESSION>() as DWORD);

            hr = DP_MSG_ReadPackedPlayer(
                messageBody as *mut core::ffi::c_char,
                core::ptr::addr_of_mut!(offset),
                dwMessageBodySize,
                core::ptr::addr_of_mut!(playerInfo),
            );
            if hr < 0 {
                return hr;
            }

            if dwMessageBodySize.wrapping_sub(offset) < 6 as DWORD {
                return DPERR_GENERIC;
            }

            EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

            if (*(*This).dp2).bConnectionOpen == 0 {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                return DP_OK;
            }

            hr = DP_CreatePlayer(
                This,
                messageHeader,
                core::ptr::addr_of_mut!((*msg).playerId),
                core::ptr::addr_of_mut!(playerInfo.name),
                playerInfo.playerData,
                playerInfo.playerDataLength,
                playerInfo.spData,
                playerInfo.spDataLength,
                playerInfo.flags & !(DPLAYI_PLAYER_PLAYERLOCAL as DWORD),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (FALSE) as BOOL,
            );

            if hr < 0 {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                return hr;
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        }
        DPMSGCMD_GETNAMETABLEREPLY
        | DPMSGCMD_NEWPLAYERIDREPLY
        | DPMSGCMD_FORWARDADDPLAYERNACK
        | DPMSGCMD_SUPERENUMPLAYERSREPLY => {
            DP_MSG_ReplyReceived(This, wCommandId, messageBody, dwMessageBodySize, messageHeader);
        }
        DPMSGCMD_GROUPDATACHANGED => {
            let mut setPlayerOrGroupDataMsg: DPMSG_SETPLAYERORGROUPDATA = core::mem::zeroed();
            let mut msg_0: *mut DPSP_MSG_GROUPDATACHANGED = core::ptr::null_mut();
            let mut group: *mut GroupData = core::ptr::null_mut();
            let mut hr_0: HRESULT = 0;
            let mut data: *mut core::ffi::c_void = core::ptr::null_mut();

            if (dwMessageBodySize as usize) < core::mem::size_of::<DPSP_MSG_GROUPDATACHANGED>() as usize {
                return DPERR_GENERIC;
            }
            msg_0 = messageBody as *mut DPSP_MSG_GROUPDATACHANGED;

            if dwMessageBodySize < (*msg_0).dataOffset {
                return DPERR_GENERIC;
            }
            if dwMessageBodySize.wrapping_sub((*msg_0).dataOffset) < (*msg_0).dataSize {
                return DPERR_GENERIC;
            }
            data = (messageBody as *mut core::ffi::c_char).offset((*msg_0).dataOffset as isize)
                as *mut core::ffi::c_void;

            EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

            if (*(*This).dp2).bConnectionOpen == 0 {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                return DP_OK;
            }

            group = DP_FindAnyGroup(This, (*msg_0).groupId) as *mut GroupData;
            if group.is_null() {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                return DPERR_GENERIC;
            }

            DP_SetGroupData(
                group as lpGroupData,
                DPSET_REMOTE as DWORD,
                data as LPVOID,
                (*msg_0).dataSize,
            );

            setPlayerOrGroupDataMsg.dwType = DPSYS_SETPLAYERORGROUPDATA as DWORD;
            setPlayerOrGroupDataMsg.dwPlayerType = DPPLAYERTYPE_GROUP as DWORD;
            setPlayerOrGroupDataMsg.dpId = (*msg_0).groupId;
            setPlayerOrGroupDataMsg.lpData = data as LPVOID;
            setPlayerOrGroupDataMsg.dwDataSize = (*msg_0).dataSize;

            hr_0 = DP_QueueMessage(
                This,
                DPID_SYSMSG as DPID,
                DPID_ALLPLAYERS as DPID,
                0 as DPID,
                core::ptr::addr_of_mut!(setPlayerOrGroupDataMsg) as *mut core::ffi::c_void,
                Some(DP_CopySetPlayerOrGroupData),
                0 as DWORD,
            );
            if hr_0 < 0 {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                return hr_0;
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        }
        DPMSGCMD_JUSTENVELOPE => {
            TRACE!(
                "GOT THE SELF MESSAGE: %p -> 0x%08lx\n",
                messageHeader,
                *(messageHeader as *const DWORD).offset(1 as isize)
            );
            NS_SetLocalAddr(
                (*(*This).dp2).lpNameServerData,
                messageHeader as LPCVOID,
                20 as DWORD,
            );
            DP_MSG_ReplyReceived(This, wCommandId, messageBody, dwMessageBodySize, messageHeader);
            /* Falls through into the FORWARDADDPLAYER-to-self block below. */
            fallthrough_to_self = true;
        }
        DPMSGCMD_FORWARDADDPLAYER => {
            /* Sending message to self to get my addr: handled after the switch. */
            fallthrough_to_self = true;
        }
        DPMSGCMD_PING => {
            let mut msg_1: *const DPSP_MSG_PING = core::ptr::null();

            if (dwMessageBodySize as usize) < core::mem::size_of::<DPSP_MSG_PING>() as usize {
                return DPERR_GENERIC;
            }
            msg_1 = messageBody as *const DPSP_MSG_PING;

            EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

            if (*(*This).dp2).bConnectionOpen == 0 {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                return DP_OK;
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

            DP_MSG_SendPingReply(
                This,
                (*msg_1).fromId,
                (*(*This).dp2).systemPlayerId,
                (*msg_1).tickCount,
            );
        }
        DPMSGCMD_ADDFORWARD => {
            let mut msg_2: *mut DPSP_MSG_ADDFORWARD = core::ptr::null_mut();
            let mut playerInfo_0: DPPLAYERINFO = core::mem::zeroed();
            let mut offset_0: DWORD = 0 as DWORD;
            let mut hr_1: HRESULT = 0;

            if (dwMessageBodySize as usize) < core::mem::size_of::<DPSP_MSG_ADDFORWARD>() as usize {
                return DPERR_GENERIC;
            }
            msg_2 = messageBody as *mut DPSP_MSG_ADDFORWARD;
            offset_0 = offset_0.wrapping_add(core::mem::size_of::<DPSP_MSG_ADDFORWARD>() as DWORD);

            hr_1 = DP_MSG_ReadPackedPlayer(
                messageBody as *mut core::ffi::c_char,
                core::ptr::addr_of_mut!(offset_0),
                dwMessageBodySize,
                core::ptr::addr_of_mut!(playerInfo_0),
            );
            if hr_1 < 0 {
                return hr_1;
            }

            EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

            if (*(*This).dp2).bConnectionOpen == 0 {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                return DP_OK;
            }

            hr_1 = DP_CreatePlayer(
                This,
                messageHeader,
                core::ptr::addr_of_mut!((*msg_2).playerId),
                core::ptr::addr_of_mut!(playerInfo_0.name),
                playerInfo_0.playerData,
                playerInfo_0.playerDataLength,
                playerInfo_0.spData,
                playerInfo_0.spDataLength,
                playerInfo_0.flags & !(DPLAYI_PLAYER_PLAYERLOCAL as DWORD),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (FALSE) as BOOL,
            );
            if hr_1 < 0 {
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                return hr_1;
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

            DP_MSG_SendAddForwardAck(This, (*msg_2).playerId);
        }
        _ => {
            FIXME!(
                "Unknown wCommandId %u. Ignoring message\n",
                wCommandId as i32
            );
        }
    }

    /* FIXME: There is code in dplaysp.c to handle dplay commands. Move to here. */

    if fallthrough_to_self {
        TRACE!("Sending message to self to get my addr\n");
        DP_MSG_ToSelf(This, 1);
    }

    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DP_HandleGameMessage(This: *mut IDirectPlayImpl, messageBody: *mut ::core::ffi::c_void, messageBodySize: DWORD, fromId: DPID, toId: DPID) -> HRESULT {
    let mut msg: *mut DPMSG_GENERIC = core::ptr::null_mut();
    let mut msgSize: DWORD = 0;
    let mut hr: HRESULT = 0;

    TRACE!(
        "(%p)->(%p,0x%08lx,0x%08lx,0x%08lx)\n",
        This,
        messageBody,
        messageBodySize,
        fromId,
        toId
    );

    msg = (messageBody as *mut core::ffi::c_char)
        .add(core::mem::size_of::<DPMSG_SYSMSGENVELOPE>()) as *mut DPMSG_GENERIC;
    msgSize = (messageBodySize as usize)
        .wrapping_sub(core::mem::size_of::<DPMSG_SYSMSGENVELOPE>()) as DWORD;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    hr = DP_QueueMessage(
        This,
        fromId,
        toId,
        0,
        msg as *mut core::ffi::c_void,
        Some(DP_CopyGeneric),
        msgSize,
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}

unsafe extern "system" fn IDirectPlayImpl_QueryInterface(iface: *mut IDirectPlay, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    return IDirectPlayX_QueryInterface!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), riid, ppv);
}

unsafe extern "system" fn IDirectPlayImpl_AddRef(iface: *mut IDirectPlay) -> ULONG {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn IDirectPlayImpl_Release(iface: *mut IDirectPlay) -> ULONG {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        &raw mut (*This).ref_ as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        dplay_destroy(This);
    }
    return ref_0;
}
unsafe extern "system" fn IDirectPlayImpl_AddPlayerToGroup(
    mut iface: *mut IDirectPlay,
    mut group: DPID,
    mut player: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    FIXME!(
        "(%p)->(0x%08lx,0x%08lx): stub\n",
        This,
        group,
        player
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_Close(iface: *mut IDirectPlay) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_CreatePlayer(
    iface: *mut IDirectPlay,
    player: *mut DPID,
    name: LPSTR,
    fullname: LPSTR,
    event: *mut HANDLE,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(%p,%s,%s,%p): stub\n", This, player, debugstr_a(name as *const i8), debugstr_a(fullname as *const i8), event);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_CreateGroup(
    iface: *mut IDirectPlay,
    group: *mut DPID,
    name: LPSTR,
    fullname: LPSTR,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(%p,%s,%s): stub\n", This, group, debugstr_a(name as *const ::core::ffi::c_char), debugstr_a(fullname as *const ::core::ffi::c_char));
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_DeletePlayerFromGroup(
    iface: *mut IDirectPlay,
    group: DPID,
    player: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(0x%08lx,0x%08lx): stub\n", This, group, player);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_DestroyPlayer(iface: *mut IDirectPlay, player: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    FIXME!("(%p)->(0x%08lx): stub\n", This, player);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_DestroyGroup(
    iface: *mut IDirectPlay,
    group: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(0x%08lx): stub\n", This, group);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_EnableNewPlayers(
    iface: *mut IDirectPlay,
    enable: BOOL,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(%d): stub\n", This, enable);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_EnumGroupPlayers(
    iface: *mut IDirectPlay,
    group: DPID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(0x%08lx,%p,%p,0x%08lx): stub\n", This, group, enumplayercb, context, flags);
    return E_NOTIMPL;
}
unsafe extern "system" fn IDirectPlayImpl_EnumGroups(
    iface: *mut IDirectPlay,
    session: DWORD,
    enumplayercb: LPDPENUMPLAYERSCALLBACK,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(0x%08lx,%p,%p,0x%08lx): stub\n", This, session, enumplayercb, context, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_EnumPlayers(
    iface: *mut IDirectPlay,
    session: DWORD,
    enumplayercb: LPDPENUMPLAYERSCALLBACK,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(0x%08lx,%p,%p,0x%08lx): stub\n", This, session, enumplayercb, context, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_EnumSessions(
    iface: *mut IDirectPlay,
    sdesc: *mut DPSESSIONDESC,
    timeout: DWORD,
    enumsessioncb: LPDPENUMSESSIONSCALLBACK,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(%p,%lu,%p,%p,0x%08lx): stub\n", This, sdesc, timeout, enumsessioncb, context, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_GetCaps(iface: *mut IDirectPlay, caps: *mut DPCAPS) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    FIXME!("(%p)->(%p): stub\n", This, caps);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_GetMessageCount(iface: *mut IDirectPlay, player: DPID, count: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    FIXME!("(%p)->(0x%08lx,%p): stub\n", This, player, count);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_GetPlayerCaps(iface: *mut IDirectPlay, player: DPID, caps: *mut DPCAPS) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    FIXME!("(%p)->(0x%08lx,%p): stub\n", This, player, caps);
    return E_NOTIMPL;
}
unsafe extern "system" fn IDirectPlayImpl_GetPlayerName(
    iface: *mut IDirectPlay,
    player: DPID,
    name: LPSTR,
    size_name: *mut DWORD,
    fullname: LPSTR,
    size_fullname: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_Initialize(iface: *mut IDirectPlay, guid: *mut GUID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, guid);
    return E_NOTIMPL;
}
unsafe extern "system" fn IDirectPlayImpl_Open(
    iface: *mut IDirectPlay,
    sdesc: *mut DPSESSIONDESC,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, sdesc);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_Receive(
    iface: *mut IDirectPlay,
    from: *mut DPID,
    to: *mut DPID,
    flags: DWORD,
    data: *mut ::core::ffi::c_void,
    size: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(%p,%p,0x%08lx,%p,%p): stub\n", This, from, to, flags, data, size);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_SaveSession(
    iface: *mut IDirectPlay,
    reserved: LPSTR,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, reserved);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_Send(
    iface: *mut IDirectPlay,
    from: DPID,
    to: DPID,
    flags: DWORD,
    data: *mut core::ffi::c_void,
    size: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    WINE_FIXME!("(%p)->(0x%08lx,0x%08lx,0x%08lx,%p,%lu): stub\n", This, from, to, flags, data, size);
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlayImpl_SetPlayerName(
    iface: *mut IDirectPlay,
    player: DPID,
    name: LPSTR,
    fullname: LPSTR,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay(iface);
    FIXME!(
        "(%p)->(0x%08lx,%s,%s): stub\n",
        This,
        player,
        debugstr_a(name as *const i8),
        debugstr_a(fullname as *const i8)
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn IDirectPlay2AImpl_QueryInterface(iface: *mut IDirectPlay2A, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_QueryInterface!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), riid, ppv);
}

unsafe extern "system" fn IDirectPlay2Impl_QueryInterface(
    iface: *mut IDirectPlay2,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_QueryInterface!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), riid, ppv);
}

unsafe extern "system" fn IDirectPlay3AImpl_QueryInterface(iface: *mut IDirectPlay3A, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_QueryInterface!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), riid, ppv);
}

unsafe extern "system" fn IDirectPlay3Impl_QueryInterface(iface: *mut IDirectPlay3, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_QueryInterface!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), riid, ppv);
}
unsafe extern "system" fn IDirectPlay4AImpl_QueryInterface(
    iface: *mut IDirectPlay4A,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_QueryInterface!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn IDirectPlay4Impl_QueryInterface(
    iface: *mut IDirectPlay4,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlay_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlay), riid) != false {
        TRACE!("(%p)->(IID_IDirectPlay %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlay_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlay2A), riid) != false {
        TRACE!("(%p)->(IID_IDirectPlay2A %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlay2A_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlay2), riid) != false {
        TRACE!("(%p)->(IID_IDirectPlay2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlay2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlay3A), riid) != false {
        TRACE!("(%p)->(IID_IDirectPlay3A %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlay3A_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlay3), riid) != false {
        TRACE!("(%p)->(IID_IDirectPlay3 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlay3_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlay4A), riid) != false {
        TRACE!("(%p)->(IID_IDirectPlay4A %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDirectPlay4), riid) != false {
        TRACE!("(%p)->(IID_IDirectPlay4 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IDirectPlay4_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_AddRef(mut iface: *mut IDirectPlay2A) -> ULONG {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut i32,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn IDirectPlay2Impl_AddRef(iface: *mut IDirectPlay2) -> ULONG {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_0;
}
unsafe extern "system" fn IDirectPlay3AImpl_AddRef(iface: *mut IDirectPlay3A) -> ULONG {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;

    return ref_0;
}

unsafe extern "system" fn IDirectPlay3Impl_AddRef(iface: *mut IDirectPlay3) -> ULONG {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn IDirectPlay4AImpl_AddRef(iface: *mut IDirectPlay4A) -> ULONG {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    // TRACE("(%p) ref=%ld\n", This, ref);

    return ref_0;
}

unsafe extern "system" fn IDirectPlay4Impl_AddRef(iface: *mut IDirectPlay4) -> ULONG {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    TRACE!("(%p) ref=%ld\n", This, ref_0);

    return ref_0;
}

unsafe extern "system" fn IDirectPlay2AImpl_Release(iface: *mut IDirectPlay2A) -> ULONG {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut i32,
    ) as ULONG;

    if ref_0 == 0 {
        dplay_destroy(This);
    }

    return ref_0;
}

unsafe extern "system" fn IDirectPlay2Impl_Release(iface: *mut IDirectPlay2) -> ULONG {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    let ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        dplay_destroy(This);
    }
    return ref_0;
}

unsafe extern "system" fn IDirectPlay3AImpl_Release(iface: *mut IDirectPlay3A) -> ULONG {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        dplay_destroy(This);
    }

    return ref_0;
}

unsafe extern "system" fn IDirectPlay3Impl_Release(iface: *mut IDirectPlay3) -> ULONG {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        dplay_destroy(This);
    }

    return ref_0;
}

unsafe extern "system" fn IDirectPlay4AImpl_Release(iface: *mut IDirectPlay4A) -> ULONG {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    if ref_0 == 0 {
        dplay_destroy(This);
    }

    return ref_0;
}

unsafe extern "system" fn IDirectPlay4Impl_Release(iface: *mut IDirectPlay4) -> ULONG {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        dplay_destroy(This);
    }
    return ref_0;
}

unsafe extern "system" fn IDirectPlay2AImpl_AddPlayerToGroup(
    iface: *mut IDirectPlay2A,
    group: DPID,
    player: DPID,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_AddPlayerToGroup!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        group,
        player,
    );
}

unsafe extern "system" fn IDirectPlay2Impl_AddPlayerToGroup(
    iface: *mut IDirectPlay2,
    group: DPID,
    player: DPID,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_AddPlayerToGroup!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        group,
        player,
    );
}

unsafe extern "system" fn IDirectPlay3AImpl_AddPlayerToGroup(
    iface: *mut IDirectPlay3A,
    group: DPID,
    player: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_AddPlayerToGroup!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        group,
        player,
    );
}

unsafe extern "system" fn IDirectPlay3Impl_AddPlayerToGroup(
    iface: *mut IDirectPlay3,
    group: DPID,
    player: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_AddPlayerToGroup!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        group,
        player,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_AddPlayerToGroup(
    iface: *mut IDirectPlay4A,
    group: DPID,
    player: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_AddPlayerToGroup!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        group,
        player,
    );
}
#[no_mangle]
pub unsafe extern "C" fn DP_AddPlayerToGroup(mut This: *mut IDirectPlayImpl, mut group: DPID, mut player: DPID) -> HRESULT {
    let mut addPlayerToGroupMsg: DPMSG_ADDPLAYERTOGROUP = tagDPMSG_ADDPLAYERTOGROUP {
        dwType: 0,
        dpIdGroup: 0,
        dpIdPlayer: 0,
    };
    let mut gdata: lpGroupData = ::core::ptr::null_mut::<GroupData>();
    let mut plist: lpPlayerList = ::core::ptr::null_mut::<PlayerList>();
    let mut newplist: lpPlayerList = ::core::ptr::null_mut::<PlayerList>();
    let mut hr: HRESULT = 0;

    /* Find the group */
    gdata = DP_FindAnyGroup(This, group);
    if gdata.is_null() {
        return DPERR_INVALIDGROUP;
    }

    /* Find the player */
    plist = DP_FindPlayer(This, player);
    if plist.is_null() {
        return DPERR_INVALIDPLAYER;
    }

    /* Create a player list (ie "shortcut" ) */
    newplist = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<PlayerList>() as size_t) as _,
    ) as lpPlayerList;
    if newplist.is_null() {
        return DPERR_CANTADDPLAYER;
    }

    /* Add the shortcut */
    (*(*plist).lpPData).uRef = (*(*plist).lpPData).uRef.wrapping_add(1);
    (*newplist).lpPData = (*plist).lpPData;

    /* Add the player to the list of players for this group */
    loop {
        (*newplist).players.lpQNext = ::core::ptr::null_mut::<PlayerList>();
        (*newplist).players.lpQPrev = (*gdata).players.lpQHLast;
        *(*gdata).players.lpQHLast = newplist as *mut PlayerList;
        (*gdata).players.lpQHLast = core::ptr::addr_of_mut!((*newplist).players.lpQNext);
        if (0) == 0 {
            break;
        }
    }

    /* Let the SP know that we've added a player to the group */
    if (*(*(*This).dp2).spData.lpCB).AddPlayerToGroup.is_some() {
        let mut data: DPSP_ADDPLAYERTOGROUPDATA = tagDPSP_ADDPLAYERTOGROUPDATA {
            idPlayer: 0,
            idGroup: 0,
            lpISP: ::core::ptr::null_mut::<IDirectPlaySP>(),
        };
        WINE_TRACE!("Calling SP AddPlayerToGroup\n");
        data.idPlayer = player;
        data.idGroup = group;
        data.lpISP = (*(*This).dp2).spData.lpISP;

        hr = Some(
            (*(*(*This).dp2).spData.lpCB)
                .AddPlayerToGroup
                .unwrap_unchecked(),
        )
        .unwrap_unchecked()(core::ptr::addr_of_mut!(data));
        if hr < 0 {
            loop {
                if !(*newplist).players.lpQNext.is_null() {
                    (*(*newplist).players.lpQNext).players.lpQPrev = (*newplist).players.lpQPrev;
                } else {
                    (*gdata).players.lpQHLast = (*newplist).players.lpQPrev;
                }
                *(*newplist).players.lpQPrev = (*newplist).players.lpQNext;
                if (0) == 0 {
                    break;
                }
            }
            (*(*plist).lpPData).uRef = (*(*plist).lpPData).uRef.wrapping_sub(1);
            free(newplist as *mut ::core::ffi::c_void);
            return hr;
        }
    }

    addPlayerToGroupMsg.dwType = DPSYS_ADDPLAYERTOGROUP as DWORD;
    addPlayerToGroupMsg.dpIdGroup = group;
    addPlayerToGroupMsg.dpIdPlayer = player;

    hr = DP_QueueMessage(
        This,
        DPID_SYSMSG as DPID,
        DPID_ALLPLAYERS as DPID,
        0 as DPID,
        core::ptr::addr_of_mut!(addPlayerToGroupMsg) as *mut ::core::ffi::c_void,
        Some(
            DP_CopyGeneric
                as unsafe extern "C" fn(
                    *mut DPMSG_GENERIC,
                    *mut DPMSG_GENERIC,
                    DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        ::core::mem::size_of::<DPMSG_ADDPLAYERTOGROUP>() as DWORD,
    );
    if hr < 0 {
        if (*(*(*This).dp2).spData.lpCB)
            .RemovePlayerFromGroup
            .is_some()
        {
            let mut data_0: DPSP_REMOVEPLAYERFROMGROUPDATA = tagDPSP_REMOVEPLAYERFROMGROUPDATA {
                idPlayer: 0,
                idGroup: 0,
                lpISP: ::core::ptr::null_mut::<IDirectPlaySP>(),
            };
            data_0.idPlayer = player;
            data_0.idGroup = group;
            data_0.lpISP = (*(*This).dp2).spData.lpISP;
            (*(*(*This).dp2).spData.lpCB)
                .RemovePlayerFromGroup
                .unwrap_unchecked()(core::ptr::addr_of_mut!(data_0));
        }
        loop {
            if !(*newplist).players.lpQNext.is_null() {
                (*(*newplist).players.lpQNext).players.lpQPrev = (*newplist).players.lpQPrev;
            } else {
                (*gdata).players.lpQHLast = (*newplist).players.lpQPrev;
            }
            *(*newplist).players.lpQPrev = (*newplist).players.lpQNext;
            if (0) == 0 {
                break;
            }
        }
        (*(*plist).lpPData).uRef = (*(*plist).lpPData).uRef.wrapping_sub(1);
        free(newplist as *mut ::core::ffi::c_void);
        return hr;
    }

    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4Impl_AddPlayerToGroup(
    iface: *mut IDirectPlay4,
    group: DPID,
    player: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut hr: HRESULT;

    WINE_TRACE!("(%p)->(0x%08lx,0x%08lx)\n", This, group, player);

    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint
        == NO_PROVIDER as ::core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED;
    }

    EnterCriticalSection(&raw mut (*This).lock);

    hr = DP_AddPlayerToGroup(This, group, player);
    if hr < 0 {
        LeaveCriticalSection(&raw mut (*This).lock);
        return hr;
    }

    /* Inform all other peers of the addition of player to the group. If there are
     * no peers keep this event quiet.
     * Also, if this event was the result of another machine sending it to us,
     * don't bother rebroadcasting it.
     */
    hr = DP_MSG_SendAddPlayerToGroup(This, DPID_ALLPLAYERS, player, group);
    if hr < 0 {
        LeaveCriticalSection(&raw mut (*This).lock);
        return hr;
    }

    LeaveCriticalSection(&raw mut (*This).lock);

    return DP_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_Close(iface: *mut IDirectPlay2A) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_Close!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface));
}

unsafe extern "system" fn IDirectPlay2Impl_Close(iface: *mut IDirectPlay2) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_Close!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface));
}

unsafe extern "system" fn IDirectPlay3AImpl_Close(iface: *mut IDirectPlay3A) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_Close!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface));
}

unsafe extern "system" fn IDirectPlay3Impl_Close(iface: *mut IDirectPlay3) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_Close!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface));
}
unsafe extern "system" fn IDirectPlay4AImpl_Close(iface: *mut IDirectPlay4A) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_Close!(&raw mut (*This).IDirectPlay4_iface);
}

unsafe extern "system" fn IDirectPlay4Impl_Close(iface: *mut IDirectPlay4) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut hr: HRESULT = DP_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    (*(*This).dp2).bConnectionOpen = (FALSE as i32);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    /* FIXME: Need to find a new host I assume (how?) */
    /* FIXME: Need to destroy all local groups */
    /* FIXME: Need to migrate all remotely visible players to the new host */

    /* Invoke the SP callback to inform of session close */
    if (*(*(*This).dp2).spData.lpCB).CloseEx.is_some() {
        let mut data: DPSP_CLOSEDATA = core::mem::zeroed();
        WINE_TRACE!("Calling SP CloseEx\n");
        data.lpISP = (*(*This).dp2).spData.lpISP;
        hr = (*(*(*This).dp2).spData.lpCB)
            .CloseEx
            .unwrap_unchecked()(core::ptr::addr_of_mut!(data));
    } else if (*(*(*This).dp2).spData.lpCB).Close.is_some() {
        WINE_TRACE!("Calling SP Close (obsolete interface)\n");
        hr = (*(*(*This).dp2).spData.lpCB)
            .Close
            .unwrap_unchecked()();
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn DP_CreateGroup(This: *mut IDirectPlayImpl, msgHeader: *mut ::core::ffi::c_void, lpid: *const DPID, lpName: *const DPNAME, data: *mut ::core::ffi::c_void, dataSize: DWORD, dwFlags: DWORD, idParent: DPID, bAnsi: BOOL) -> HRESULT {
    let mut groupList: *mut GroupList = ::core::ptr::null_mut::<GroupList>();
    let mut parent: *mut GroupData = ::core::ptr::null_mut::<GroupData>();
    let mut lpGData: lpGroupData = ::core::ptr::null_mut::<GroupData>();
    let mut hr: HRESULT = 0;

    if (DPID_SYSTEM_GROUP) as DPID != *lpid {
        parent = DP_FindAnyGroup(This, idParent) as *mut GroupData;
        if parent.is_null() {
            return DPERR_INVALIDGROUP;
        }
    }

    /* Allocate the new space and add to end of high level group list */
    lpGData = calloc(
        ((1) as size_t) as _,
        (::core::mem::size_of::<GroupData>() as size_t) as _,
    ) as lpGroupData;

    if lpGData.is_null() {
        return DPERR_OUTOFMEMORY;
    }

    loop {
        (*lpGData).groups.lpQHFirst = ::core::ptr::null_mut::<GroupList>();
        (*lpGData).groups.lpQHLast = ::core::ptr::addr_of_mut!((*lpGData).groups.lpQHFirst);
        if (0) == 0 {
            break;
        }
    }
    loop {
        (*lpGData).players.lpQHFirst = ::core::ptr::null_mut::<PlayerList>();
        (*lpGData).players.lpQHLast = ::core::ptr::addr_of_mut!((*lpGData).players.lpQHFirst);
        if (0) == 0 {
            break;
        }
    }

    /* Set the desired player ID - no sanity checking to see if it exists */
    (*lpGData).dpid = *lpid;

    (*lpGData).name = DP_DuplicateName(lpName, (FALSE) as BOOL, bAnsi);
    if (*lpGData).name.is_null() {
        free(lpGData as *mut ::core::ffi::c_void);
        return DPERR_OUTOFMEMORY;
    }

    (*lpGData).nameA = DP_DuplicateName(lpName, (TRUE) as BOOL, bAnsi);
    if (*lpGData).nameA.is_null() {
        free((*lpGData).name as *mut ::core::ffi::c_void);
        free(lpGData as *mut ::core::ffi::c_void);
        return DPERR_OUTOFMEMORY;
    }

    (*lpGData).parent = idParent;

    /* FIXME: Should we validate the dwFlags? */
    (*lpGData).dwFlags = dwFlags;

    /* Initialize the SP data section */
    (*lpGData).lpSPPlayerData = DPSP_CreateSPPlayerData();
    if (*lpGData).lpSPPlayerData.is_null() {
        free((*lpGData).nameA as *mut ::core::ffi::c_void);
        free((*lpGData).name as *mut ::core::ffi::c_void);
        free(lpGData as *mut ::core::ffi::c_void);
        return DPERR_OUTOFMEMORY;
    }

    if (DPID_SYSTEM_GROUP) as DPID == *lpid {
        (*(*This).dp2).lpSysGroup = lpGData;
    } else {
        /* Insert into the parent group */
        groupList = calloc(
            ((1) as size_t) as _,
            (::core::mem::size_of::<GroupList>() as size_t) as _,
        ) as *mut GroupList;
        if groupList.is_null() {
            free((*lpGData).nameA as *mut ::core::ffi::c_void);
            free((*lpGData).name as *mut ::core::ffi::c_void);
            free(lpGData as *mut ::core::ffi::c_void);
            return DPERR_OUTOFMEMORY;
        }
        (*groupList).lpGData = lpGData;

        loop {
            (*groupList).groups.lpQNext = ::core::ptr::null_mut::<GroupList>();
            (*groupList).groups.lpQPrev = (*parent).groups.lpQHLast;
            *(*parent).groups.lpQHLast = groupList;
            (*parent).groups.lpQHLast = ::core::ptr::addr_of_mut!((*groupList).groups.lpQNext);
            if (0) == 0 {
                break;
            }
        }
    }

    /* Something is now referencing this data */
    (*lpGData).uRef = (*lpGData).uRef.wrapping_add(1);

    DP_SetGroupData(lpGData, DPSET_REMOTE, data, dataSize);

    /* FIXME: We should only create the system group if GetCaps returns
     *        DPCAPS_GROUPOPTIMIZED.
     */

    /* Let the SP know that we've created this group */
    if (*(*(*This).dp2).spData.lpCB).CreateGroup.is_some() {
        let mut data_0: DPSP_CREATEGROUPDATA = tagDPSP_CREATEGROUPDATA {
            idGroup: 0,
            dwFlags: 0,
            lpSPMessageHeader: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            lpISP: ::core::ptr::null_mut::<IDirectPlaySP>(),
        };
        let mut dwCreateFlags: DWORD = (0) as DWORD;

        WINE_TRACE!("Calling SP CreateGroup\n");

        if parent.is_null() {
            dwCreateFlags |= (DPLAYI_GROUP_SYSGROUP) as DWORD;
        }

        if msgHeader.is_null() {
            dwCreateFlags |= (DPLAYI_PLAYER_PLAYERLOCAL) as DWORD;
        }

        if dwFlags & (DPGROUP_HIDDEN) as DWORD != 0 {
            dwCreateFlags |= (DPLAYI_GROUP_HIDDEN) as DWORD;
        }

        data_0.idGroup = *lpid;
        data_0.dwFlags = dwCreateFlags;
        data_0.lpSPMessageHeader = msgHeader as LPVOID;
        data_0.lpISP = (*(*This).dp2).spData.lpISP;

        hr = (*(*(*This).dp2).spData.lpCB)
            .CreateGroup
            .unwrap_unchecked()(::core::ptr::addr_of_mut!(data_0));
        if hr < (0) as HRESULT {
            if !groupList.is_null() {
                loop {
                    if !(*groupList).groups.lpQNext.is_null() {
                        (*(*groupList).groups.lpQNext).groups.lpQPrev =
                            (*groupList).groups.lpQPrev;
                    } else {
                        (*parent).groups.lpQHLast = (*groupList).groups.lpQPrev;
                    }
                    *(*groupList).groups.lpQPrev = (*groupList).groups.lpQNext;
                    if (0) == 0 {
                        break;
                    }
                }
                free(groupList as *mut ::core::ffi::c_void);
            } else {
                (*(*This).dp2).lpSysGroup = ::core::ptr::null_mut::<GroupData>();
            }
            free((*lpGData).nameA as *mut ::core::ffi::c_void);
            free((*lpGData).name as *mut ::core::ffi::c_void);
            free(lpGData as *mut ::core::ffi::c_void);
            return hr;
        }
    }

    WINE_TRACE!("Created group id 0x%08lx\n", *lpid);

    return DP_OK as HRESULT;
}

unsafe extern "C" fn DP_DeleteGroup(This: *mut IDirectPlayImpl, dpid: DPID) {
    let mut lpGList: lpGroupList = core::ptr::null_mut();
    loop {
        loop {
            lpGList = (*(*(*This).dp2).lpSysGroup).groups.lpQHFirst as lpGroupList;
            while !lpGList.is_null() {
                if (*(*lpGList).lpGData).dpid == dpid {
                    break;
                }
                lpGList = (*lpGList).groups.lpQNext as lpGroupList;
                if lpGList == (*(*(*This).dp2).lpSysGroup).groups.lpQHFirst as lpGroupList {
                    lpGList = core::ptr::null_mut();
                    break;
                }
            }
            if (0) == 0 {
                break;
            }
        }
        if !lpGList.is_null() {
            loop {
                if !(*lpGList).groups.lpQNext.is_null() {
                    (*(*lpGList).groups.lpQNext).groups.lpQPrev = (*lpGList).groups.lpQPrev;
                } else {
                    (*(*(*This).dp2).lpSysGroup).groups.lpQHLast = (*lpGList).groups.lpQPrev;
                }
                *(*lpGList).groups.lpQPrev = (*lpGList).groups.lpQNext;
                if (0) == 0 {
                    break;
                }
            }
        }
        if (0) == 0 {
            break;
        }
    }

    if lpGList.is_null() {
        ERR!("DPID 0x%08lx not found\n", dpid);
        return;
    }

    (*(*lpGList).lpGData).uRef = (*(*lpGList).lpGData).uRef.wrapping_sub(1);
    if (*(*lpGList).lpGData).uRef != 0 {
        DebugBreak();
    }

    /* Delete player */
    free((*(*lpGList).lpGData).lpSPPlayerData as *mut core::ffi::c_void);
    free((*(*lpGList).lpGData).nameA as *mut core::ffi::c_void);
    free((*(*lpGList).lpGData).name as *mut core::ffi::c_void);
    free((*lpGList).lpGData as *mut core::ffi::c_void);

    /* Remove and Delete Player List object */
    free(lpGList as *mut core::ffi::c_void);
}

unsafe extern "C" fn DP_FindAnyGroup(This: *mut IDirectPlayImpl, dpid: DPID) -> lpGroupData {
    let mut lpGroups: lpGroupList = core::ptr::null_mut();

    if dpid == DPID_SYSTEM_GROUP {
        return (*(*This).dp2).lpSysGroup;
    }

    if (*(*This).dp2).lpSysGroup.is_null() {
        return core::ptr::null_mut();
    }

    loop {
        lpGroups = (*(*(*This).dp2).lpSysGroup).groups.lpQHFirst as lpGroupList;
        while !lpGroups.is_null() {
            if (*(*lpGroups).lpGData).dpid == dpid {
                break;
            }
            lpGroups = (*lpGroups).groups.lpQNext as lpGroupList;
            if lpGroups == (*(*(*This).dp2).lpSysGroup).groups.lpQHFirst as lpGroupList {
                lpGroups = core::ptr::null_mut();
                break;
            }
        }
        if !(0 != 0) {
            break;
        }
    }

    if lpGroups.is_null() {
        return core::ptr::null_mut();
    }

    return (*lpGroups).lpGData;
}

unsafe extern "C" fn DP_IF_CreateGroup(
    mut This: *mut IDirectPlayImpl,
    mut lpMsgHdr: *mut ::core::ffi::c_void,
    mut lpidGroup: *mut DPID,
    mut lpGroupName: *mut DPNAME,
    mut lpData: *mut ::core::ffi::c_void,
    mut dwDataSize: DWORD,
    mut dwFlags: DWORD,
    mut bAnsi: BOOL,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    TRACE!(
        "(%p)->(%p,%p,%p,%p,0x%08lx,0x%08lx,%u)\n",
        This,
        lpMsgHdr,
        lpidGroup,
        lpGroupName,
        lpData,
        dwDataSize,
        dwFlags,
        bAnsi
    );
    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint
        == NO_PROVIDER as ::core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED;
    }
    EnterCriticalSection(&raw mut (*This).lock);
    if DPID_UNKNOWN == *lpidGroup {
        if (*(*This).dp2).bHostInterface != 0 {
            *lpidGroup = DP_NextObjectId();
        } else {
            *lpidGroup = DP_GetRemoteNextObjectId();
        }
    }
    hr = DP_CreateGroup(
        This,
        lpMsgHdr,
        lpidGroup,
        lpGroupName,
        lpData,
        dwDataSize,
        dwFlags,
        DPID_NOPARENT_GROUP as DPID,
        bAnsi,
    );
    if hr < 0 as HRESULT {
        LeaveCriticalSection(&raw mut (*This).lock);
        return hr;
    }
    if lpMsgHdr.is_null()
        && !(*(*This).dp2).lpSessionDesc.is_null()
        && ((*(*(*This).dp2).lpSessionDesc).dwFlags & DPSESSION_MULTICASTSERVER as DWORD) != 0
    {
        let mut msg: DPMSG_CREATEPLAYERORGROUP = tagDPMSG_CREATEPLAYERORGROUP {
            dwType: 0,
            dwPlayerType: 0,
            dpId: 0,
            dwCurrentPlayers: 0,
            lpData: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            dwDataSize: 0,
            dpnName: tagDPNAME {
                dwSize: 0,
                dwFlags: 0,
                __bindgen_anon_1: tagDPNAME__bindgen_ty_1 { lpszShortName: ::core::ptr::null_mut::<WCHAR>(),
                },
                __bindgen_anon_2: tagDPNAME__bindgen_ty_2 { lpszLongName: ::core::ptr::null_mut::<WCHAR>(),
                },
            },
            dpIdParent: 0,
            dwFlags: 0,
        };
        msg.dwType = DPSYS_CREATEPLAYERORGROUP as DWORD;
        msg.dwPlayerType = DPPLAYERTYPE_GROUP as DWORD;
        msg.dpId = *lpidGroup;
        msg.dwCurrentPlayers = 0 as DWORD;
        msg.lpData = lpData as LPVOID;
        msg.dwDataSize = dwDataSize;
        msg.dpnName = *lpGroupName;
        msg.dpIdParent = DPID_NOPARENT_GROUP as DPID;
        msg.dwFlags = dwFlags & DPGROUP_HIDDEN as DWORD;
        IDirectPlayX_SendEx!(
            &raw mut (*This).IDirectPlay4_iface,
            DPID_SERVERPLAYER as DPID,
            DPID_ALLPLAYERS as DPID,
            0 as DWORD,
            &raw mut msg as LPVOID,
            ::core::mem::size_of::<DPMSG_CREATEPLAYERORGROUP>() as DWORD,
            0 as DWORD,
            0 as DWORD,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ::core::ptr::null_mut::<DWORD>(),
        );
    }
    LeaveCriticalSection(&raw mut (*This).lock);
    return DP_OK as HRESULT;
}

unsafe extern "system" fn IDirectPlay2AImpl_CreateGroup(iface: *mut IDirectPlay2A, lpidGroup: *mut DPID, name: *mut DPNAME, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_CreateGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), lpidGroup, name, data, size, flags);
}

unsafe extern "system" fn IDirectPlay2Impl_CreateGroup(iface: *mut IDirectPlay2, lpidGroup: *mut DPID, name: *mut DPNAME, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_CreateGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), lpidGroup, name, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_CreateGroup(iface: *mut IDirectPlay3A, group: *mut DPID, name: *mut DPNAME, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_CreateGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group, name, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_CreateGroup(iface: *mut IDirectPlay3, lpidGroup: *mut DPID, name: *mut DPNAME, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_CreateGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), lpidGroup, name, data, size, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_CreateGroup(iface: *mut IDirectPlay4A, lpidGroup: *mut DPID, lpGroupName: *mut DPNAME, lpData: *mut core::ffi::c_void, dwDataSize: DWORD, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    *lpidGroup = DPID_UNKNOWN as DPID;
    return DP_IF_CreateGroup(This, core::ptr::null_mut(), lpidGroup, lpGroupName, lpData, dwDataSize, dwFlags, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_CreateGroup( iface: *mut IDirectPlay4, lpidGroup: *mut DPID, lpGroupName: *mut DPNAME, lpData: LPVOID, dwDataSize: DWORD, dwFlags: DWORD, ) -> HRESULT { let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface); *lpidGroup = DPID_UNKNOWN; return DP_IF_CreateGroup( This, core::ptr::null_mut(), lpidGroup, lpGroupName, lpData, dwDataSize, dwFlags, (FALSE) as BOOL, ); }

unsafe extern "C" fn DP_SetGroupData(lpGData: lpGroupData, dwFlags: DWORD, lpData: LPVOID, dwDataSize: DWORD) {
    /* Clear out the data with this player */
    if (dwFlags & DPSET_LOCAL) != 0 {
        if (*lpGData).dwLocalDataSize != 0 {
            free((*lpGData).lpLocalData as *mut core::ffi::c_void);
            (*lpGData).lpLocalData = core::ptr::null_mut();
            (*lpGData).dwLocalDataSize = 0;
        }
    } else {
        if (*lpGData).dwRemoteDataSize != 0 {
            free((*lpGData).lpRemoteData as *mut core::ffi::c_void);
            (*lpGData).lpRemoteData = core::ptr::null_mut();
            (*lpGData).dwRemoteDataSize = 0;
        }
    }

    /* Reallocate for new data */
    if !lpData.is_null() {
        if (dwFlags & DPSET_LOCAL) != 0 {
            (*lpGData).lpLocalData = lpData;
            (*lpGData).dwLocalDataSize = dwDataSize;
        } else {
            (*lpGData).lpRemoteData = malloc(dwDataSize as usize) as LPVOID;
            CopyMemory!(
                (*lpGData).lpRemoteData as *mut core::ffi::c_void,
                lpData as *const core::ffi::c_void,
                dwDataSize as usize,
            );
            (*lpGData).dwRemoteDataSize = dwDataSize;
        }
    }
}

unsafe extern "C" fn DP_CreateSPPlayer(
    This: *mut IDirectPlayImpl,
    dpid: DPID,
    flags: DWORD,
    msgHeader: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut hr: HRESULT = 0;

    /* Let the SP know that we've created this player */
    if (*(*(*This).dp2).spData.lpCB).CreatePlayer.is_some() {
        let mut data: DPSP_CREATEPLAYERDATA = tagDPSP_CREATEPLAYERDATA {
            idPlayer: 0,
            dwFlags: 0,
            lpSPMessageHeader: core::ptr::null_mut::<core::ffi::c_void>(),
            lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
        };

        data.idPlayer = dpid;
        data.dwFlags = flags;
        data.lpSPMessageHeader = msgHeader as LPVOID;
        data.lpISP = (*(*This).dp2).spData.lpISP;

        hr = (*(*(*This).dp2).spData.lpCB).CreatePlayer.unwrap_unchecked()(core::ptr::addr_of_mut!(data));
        if (hr) < 0 {
            ERR!(
                "Failed to create player with sp: %s\n",
                DPLAYX_HresultToString(hr)
            );
            return hr;
        }
    }

    /* Now let the SP know that this player is a member of the system group */
    if (*(*(*This).dp2).spData.lpCB).AddPlayerToGroup.is_some() {
        let mut data_0: DPSP_ADDPLAYERTOGROUPDATA = tagDPSP_ADDPLAYERTOGROUPDATA {
            idPlayer: 0,
            idGroup: 0,
            lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
        };

        data_0.idPlayer = dpid;
        data_0.idGroup = DPID_SYSTEM_GROUP as DPID;
        data_0.lpISP = (*(*This).dp2).spData.lpISP;

        hr = (*(*(*This).dp2).spData.lpCB).AddPlayerToGroup.unwrap_unchecked()(core::ptr::addr_of_mut!(data_0));
        if (hr) < 0 {
            ERR!(
                "Failed to add player to sys group with sp: %s\n",
                DPLAYX_HresultToString(hr)
            );
            if (*(*(*This).dp2).spData.lpCB).DeletePlayer.is_some() {
                let mut data_1: DPSP_DELETEPLAYERDATA = tagDPSP_DELETEPLAYERDATA {
                    idPlayer: 0,
                    dwFlags: 0,
                    lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
                };
                data_1.idPlayer = dpid;
                data_1.dwFlags = 0 as DWORD;
                data_1.lpISP = (*(*This).dp2).spData.lpISP;
                (*(*(*This).dp2).spData.lpCB).DeletePlayer.unwrap_unchecked()(core::ptr::addr_of_mut!(data_1));
            }
            return hr;
        }
    }

    return DP_OK;
}

unsafe extern "C" fn DP_DeleteSPPlayer(This: *mut IDirectPlayImpl, dpid: DPID) {
    if (*(*(*This).dp2).spData.lpCB).RemovePlayerFromGroup.is_some() {
        let mut data: DPSP_REMOVEPLAYERFROMGROUPDATA = tagDPSP_REMOVEPLAYERFROMGROUPDATA {
            idPlayer: 0,
            idGroup: 0,
            lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
        };
        data.idPlayer = dpid;
        data.idGroup = DPID_SYSTEM_GROUP;
        data.lpISP = (*(*This).dp2).spData.lpISP;
        (*(*(*This).dp2).spData.lpCB)
            .RemovePlayerFromGroup
            .unwrap_unchecked()(core::ptr::addr_of_mut!(data));
    }
    if (*(*(*This).dp2).spData.lpCB).DeletePlayer.is_some() {
        let mut data_0: DPSP_DELETEPLAYERDATA = tagDPSP_DELETEPLAYERDATA {
            idPlayer: 0,
            dwFlags: 0,
            lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
        };
        data_0.idPlayer = dpid;
        data_0.dwFlags = 0;
        data_0.lpISP = (*(*This).dp2).spData.lpISP;
        (*(*(*This).dp2).spData.lpCB)
            .DeletePlayer
            .unwrap_unchecked()(core::ptr::addr_of_mut!(data_0));
    }
}
#[no_mangle]
pub unsafe extern "C" fn DP_CreatePlayer(mut This: *mut IDirectPlayImpl, mut msgHeader: *mut ::core::ffi::c_void, mut lpid: *mut DPID, mut lpName: *mut DPNAME, mut data: *mut ::core::ffi::c_void, mut dataSize: DWORD, mut spData: *mut ::core::ffi::c_void, mut spDataSize: DWORD, mut dwFlags: DWORD, mut hEvent: HANDLE, mut playerData: *mut *mut PlayerData, mut bAnsi: BOOL) -> HRESULT {
    let mut lpPData: lpPlayerData = ::core::ptr::null_mut::<PlayerData>();
    let mut lpPList: lpPlayerList = ::core::ptr::null_mut::<PlayerList>();
    let mut hr: HRESULT = 0;

    /* Allocate the storage for the player and associate it with list element */
    lpPData = calloc((1 as size_t) as _, (core::mem::size_of::<PlayerData>() as size_t) as _) as lpPlayerData;
    if lpPData.is_null() {
        return DPERR_OUTOFMEMORY;
    }

    /* Set the desired player ID */
    (*lpPData).dpid = *lpid;

    (*lpPData).name = DP_DuplicateName(lpName, (FALSE) as BOOL, bAnsi);
    if (*lpPData).name.is_null() {
        free(lpPData as *mut ::core::ffi::c_void);
        return DPERR_OUTOFMEMORY;
    }

    (*lpPData).nameA = DP_DuplicateName(lpName, (TRUE) as BOOL, bAnsi);
    if (*lpPData).nameA.is_null() {
        free((*lpPData).name as *mut ::core::ffi::c_void);
        free(lpPData as *mut ::core::ffi::c_void);
        return DPERR_OUTOFMEMORY;
    }

    (*lpPData).dwFlags = dwFlags;

    /* If we were given an event handle, duplicate it */
    if hEvent != core::ptr::null_mut() {
        if DuplicateHandle(
            GetCurrentProcess(),
            hEvent,
            GetCurrentProcess(),
            core::ptr::addr_of_mut!((*lpPData).hEvent),
            0,
            (FALSE) as BOOL,
            DUPLICATE_SAME_ACCESS,
        ) == 0
        {
            /* FIXME: Memory leak */
            ERR!("Can't duplicate player msg handle %p\n", hEvent);
        }
    }

    /* Initialize the SP data section */
    (*lpPData).lpSPPlayerData = DPSP_CreateSPPlayerData();

    /* Create the list object and link it in */
    lpPList = calloc((1 as size_t) as _, (core::mem::size_of::<PlayerList>() as size_t) as _) as lpPlayerList;
    if lpPList.is_null() {
        free((*lpPData).lpSPPlayerData as *mut ::core::ffi::c_void);
        CloseHandle((*lpPData).hEvent);
        free((*lpPData).nameA as *mut ::core::ffi::c_void);
        free((*lpPData).name as *mut ::core::ffi::c_void);
        free(lpPData as *mut ::core::ffi::c_void);
        return DPERR_OUTOFMEMORY;
    }

    (*lpPData).uRef = 1;
    (*lpPList).lpPData = lpPData;

    /* Add the player to the system group */
    loop {
        (*lpPList).players.lpQNext = ::core::ptr::null_mut::<PlayerList>();
        (*lpPList).players.lpQPrev = (*(*(*This).dp2).lpSysGroup).players.lpQHLast;
        *(*(*(*This).dp2).lpSysGroup).players.lpQHLast = lpPList as *mut PlayerList;
        (*(*(*This).dp2).lpSysGroup).players.lpQHLast = core::ptr::addr_of_mut!((*lpPList).players.lpQNext);
        if !((0) != 0) {
            break;
        }
    }

    DP_SetPlayerData(lpPData, DPSET_REMOTE, data as LPVOID, dataSize);

    hr = IDirectPlaySP_SetSPPlayerData(
        (*(*This).dp2).spData.lpISP,
        *lpid,
        spData as LPVOID,
        spDataSize,
        DPSET_REMOTE,
    );
    if hr < 0 {
        free((*lpPData).lpRemoteData as *mut ::core::ffi::c_void);
        loop {
            if !(*lpPList).players.lpQNext.is_null() {
                (*(*lpPList).players.lpQNext).players.lpQPrev = (*lpPList).players.lpQPrev;
            } else {
                (*(*(*This).dp2).lpSysGroup).players.lpQHLast = (*lpPList).players.lpQPrev;
            }
            *(*lpPList).players.lpQPrev = (*lpPList).players.lpQNext;
            if !((0) != 0) {
                break;
            }
        }
        free(lpPList as *mut ::core::ffi::c_void);
        free((*lpPData).lpSPPlayerData as *mut ::core::ffi::c_void);
        CloseHandle((*lpPData).hEvent);
        free((*lpPData).nameA as *mut ::core::ffi::c_void);
        free((*lpPData).name as *mut ::core::ffi::c_void);
        free(lpPData as *mut ::core::ffi::c_void);
        return hr;
    }

    hr = DP_CreateSPPlayer(This, *lpid, dwFlags, msgHeader);
    if hr < 0 {
        free((*lpPData).lpRemoteData as *mut ::core::ffi::c_void);
        loop {
            if !(*lpPList).players.lpQNext.is_null() {
                (*(*lpPList).players.lpQNext).players.lpQPrev = (*lpPList).players.lpQPrev;
            } else {
                (*(*(*This).dp2).lpSysGroup).players.lpQHLast = (*lpPList).players.lpQPrev;
            }
            *(*lpPList).players.lpQPrev = (*lpPList).players.lpQNext;
            if !((0) != 0) {
                break;
            }
        }
        free(lpPList as *mut ::core::ffi::c_void);
        free((*lpPData).lpSPPlayerData as *mut ::core::ffi::c_void);
        CloseHandle((*lpPData).hEvent);
        free((*lpPData).nameA as *mut ::core::ffi::c_void);
        free((*lpPData).name as *mut ::core::ffi::c_void);
        free(lpPData as *mut ::core::ffi::c_void);
        return hr;
    }

    if !dwFlags & DPLAYI_PLAYER_SYSPLAYER != 0 {
        let mut msg: DPMSG_CREATEPLAYERORGROUP = core::mem::zeroed();
        let mut currentPlayers: DWORD = 0;

        currentPlayers = (*(*(*This).dp2).lpSessionDesc).dwCurrentPlayers;
        if !dwFlags & DPLAYI_PLAYER_PLAYERLOCAL != 0 {
            currentPlayers = currentPlayers.wrapping_add(1);
        }

        msg.dwType = DPSYS_CREATEPLAYERORGROUP as DWORD;
        msg.dwPlayerType = DPPLAYERTYPE_PLAYER as DWORD;
        msg.dpId = *lpid;
        msg.dwCurrentPlayers = currentPlayers;
        msg.lpData = data as LPVOID;
        msg.dwDataSize = dataSize;
        msg.dpnName = *(*lpPData).name;
        msg.dpIdParent = 0 as DPID;
        msg.dwFlags = dwFlags;

        hr = DP_QueueMessage(
            This,
            DPID_SYSMSG as DPID,
            DPID_ALLPLAYERS as DPID,
            *lpid,
            core::ptr::addr_of_mut!(msg) as *mut ::core::ffi::c_void,
            Some(
                DP_CopyCreatePlayerOrGroup
                    as unsafe extern "C" fn(
                        *mut DPMSG_GENERIC,
                        *mut DPMSG_GENERIC,
                        DWORD,
                        BOOL,
                    ) -> DWORD,
            ),
            0 as DWORD,
        );
        if hr < 0 {
            DP_DeleteSPPlayer(This, *lpid);
            free((*lpPData).lpLocalData as *mut ::core::ffi::c_void);
            free((*lpPData).lpRemoteData as *mut ::core::ffi::c_void);
            loop {
                if !(*lpPList).players.lpQNext.is_null() {
                    (*(*lpPList).players.lpQNext).players.lpQPrev = (*lpPList).players.lpQPrev;
                } else {
                    (*(*(*This).dp2).lpSysGroup).players.lpQHLast = (*lpPList).players.lpQPrev;
                }
                *(*lpPList).players.lpQPrev = (*lpPList).players.lpQNext;
                if !((0) != 0) {
                    break;
                }
            }
            free(lpPList as *mut ::core::ffi::c_void);
            CloseHandle((*lpPData).hEvent);
            free((*lpPData).nameA as *mut ::core::ffi::c_void);
            free((*lpPData).name as *mut ::core::ffi::c_void);
            free(lpPData as *mut ::core::ffi::c_void);
            return hr;
        }

        (*(*(*This).dp2).lpSessionDesc).dwCurrentPlayers =
            (*(*(*This).dp2).lpSessionDesc).dwCurrentPlayers.wrapping_add(1);
    }

    if !playerData.is_null() {
        *playerData = lpPData as *mut PlayerData;
    }

    return DP_OK;
}

unsafe extern "C" fn DP_DeletePlayer(This: *mut IDirectPlayImpl, dpid: DPID) {
    let mut lpPList: lpPlayerList = core::ptr::null_mut();

    loop {
        loop {
            lpPList = (*(*(*This).dp2).lpSysGroup).players.lpQHFirst as lpPlayerList;
            while !lpPList.is_null() {
                if (*(*lpPList).lpPData).dpid == dpid {
                    break;
                }
                lpPList = (*lpPList).players.lpQNext as lpPlayerList;
                if lpPList == (*(*(*This).dp2).lpSysGroup).players.lpQHFirst {
                    lpPList = core::ptr::null_mut();
                    break;
                }
            }
            if !((0) != 0) {
                break;
            }
        }
        if !lpPList.is_null() {
            loop {
                if !(*lpPList).players.lpQNext.is_null() {
                    (*(*lpPList).players.lpQNext).players.lpQPrev = (*lpPList).players.lpQPrev;
                } else {
                    (*(*(*This).dp2).lpSysGroup).players.lpQHLast = (*lpPList).players.lpQPrev;
                }
                *(*lpPList).players.lpQPrev = (*lpPList).players.lpQNext;
                if !((0) != 0) {
                    break;
                }
            }
        }
        if !((0) != 0) {
            break;
        }
    }

    if lpPList.is_null() {
        ERR!("DPID 0x%08lx not found\n", dpid);
        return;
    }

    /* Verify that this is the last reference to the data */
    (*(*lpPList).lpPData).uRef = (*(*lpPList).lpPData).uRef.wrapping_sub(1);
    if (*(*lpPList).lpPData).uRef != 0 {
        DebugBreak();
    }

    /* Delete player */
    free((*(*lpPList).lpPData).nameA as *mut core::ffi::c_void);
    free((*(*lpPList).lpPData).name as *mut core::ffi::c_void);

    CloseHandle((*(*lpPList).lpPData).hEvent);
    free((*lpPList).lpPData as *mut core::ffi::c_void);

    /* Delete Player List object */
    free(lpPList as *mut core::ffi::c_void);
}

unsafe extern "C" fn DP_FindPlayer(mut This: *mut IDirectPlayImpl, mut dpid: DPID) -> lpPlayerList {
    let mut lpPlayers: lpPlayerList = core::ptr::null_mut::<PlayerList>();
    WINE_TRACE!("(%p)->(0x%08lx)\n", This, dpid);
    if (*(*This).dp2).lpSysGroup.is_null() {
        return core::ptr::null_mut::<PlayerList>();
    }
    loop {
        lpPlayers = (*(*(*This).dp2).lpSysGroup).players.lpQHFirst as lpPlayerList;
        while !lpPlayers.is_null() {
            if (*(*lpPlayers).lpPData).dpid == dpid {
                break;
            }
            lpPlayers = (*lpPlayers).players.lpQNext as lpPlayerList;
            if lpPlayers == (*(*(*This).dp2).lpSysGroup).players.lpQHFirst as lpPlayerList {
                lpPlayers = core::ptr::null_mut::<PlayerList>();
                break;
            }
        }
        if !((0) != 0) {
            break;
        }
    }
    return lpPlayers;
}

unsafe extern "C" fn DP_CopyName(
    mut dst: *mut DPNAME,
    mut src: *const DPNAME,
    mut dstAnsi: BOOL,
    mut srcAnsi: BOOL,
) -> DWORD {
    let mut offset: DWORD = core::mem::size_of::<DPNAME>() as DWORD;

    if src.is_null() {
        if !dst.is_null() {
            memset(
                dst as *mut core::ffi::c_void,
                0 as core::ffi::c_int,
                core::mem::size_of::<DPNAME>() as usize,
            );
            (*dst).dwSize = core::mem::size_of::<DPNAME>() as DWORD;
        }
        return offset;
    }

    if !dst.is_null() {
        *dst = *src;
        (*dst).dwSize = core::mem::size_of::<DPNAME>() as DWORD;
    }

    offset = offset.wrapping_add(DP_CopyString(
        core::ptr::addr_of_mut!((*dst).__bindgen_anon_1.lpszShortNameA),
        (*src).__bindgen_anon_1.lpszShortNameA as *const core::ffi::c_void,
        dstAnsi,
        srcAnsi,
        dst as *mut core::ffi::c_void,
        offset,
    ));
    offset = offset.wrapping_add(DP_CopyString(
        core::ptr::addr_of_mut!((*dst).__bindgen_anon_2.lpszLongNameA),
        (*src).__bindgen_anon_2.lpszLongNameA as *const core::ffi::c_void,
        dstAnsi,
        srcAnsi,
        dst as *mut core::ffi::c_void,
        offset,
    ));

    return offset;
}

unsafe extern "C" fn DP_DuplicateName(
    src: *const DPNAME,
    dstAnsi: BOOL,
    srcAnsi: BOOL,
) -> *mut DPNAME {
    let mut dst: *mut DPNAME;
    let mut size: DWORD;

    size = DP_CopyName(core::ptr::null_mut::<DPNAME>(), src, dstAnsi, srcAnsi);

    dst = malloc(size as usize) as *mut DPNAME;
    if dst.is_null() {
        return core::ptr::null_mut();
    }

    DP_CopyName(dst, src, dstAnsi, srcAnsi);

    return dst;
}

unsafe extern "C" fn DP_SetPlayerData(
    lpPData: lpPlayerData,
    dwFlags: DWORD,
    lpData: LPVOID,
    dwDataSize: DWORD,
) {
    /* Clear out the data with this player */
    if (dwFlags & (DPSET_LOCAL as DWORD)) != 0 {
        if (*lpPData).dwLocalDataSize != (0 as DWORD) {
            free((*lpPData).lpLocalData as *mut ::core::ffi::c_void);
            (*lpPData).lpLocalData = core::ptr::null_mut();
            (*lpPData).dwLocalDataSize = 0 as DWORD;
        }
    } else {
        if (*lpPData).dwRemoteDataSize != (0 as DWORD) {
            free((*lpPData).lpRemoteData as *mut ::core::ffi::c_void);
            (*lpPData).lpRemoteData = core::ptr::null_mut();
            (*lpPData).dwRemoteDataSize = 0 as DWORD;
        }
    }

    /* Reallocate for new data */
    if !lpData.is_null() {
        if (dwFlags & (DPSET_LOCAL as DWORD)) != 0 {
            (*lpPData).lpLocalData = lpData;
            (*lpPData).dwLocalDataSize = dwDataSize;
        } else {
            (*lpPData).lpRemoteData = malloc(dwDataSize as usize) as LPVOID;
            CopyMemory!(
                (*lpPData).lpRemoteData as *mut ::core::ffi::c_void,
                lpData as *const ::core::ffi::c_void,
                dwDataSize as usize,
            );
            (*lpPData).dwRemoteDataSize = dwDataSize;
        }
    }
}

unsafe extern "C" fn DP_IF_CreatePlayer(
    This: *mut IDirectPlayImpl,
    lpidPlayer: *mut DPID,
    lpPlayerName: *mut DPNAME,
    hEvent: HANDLE,
    lpData: *mut core::ffi::c_void,
    dwDataSize: DWORD,
    dwFlags: DWORD,
    bAnsi: BOOL,
) -> HRESULT {
    let mut player: *mut PlayerData = core::ptr::null_mut::<PlayerData>();
    let mut hr: HRESULT = DP_OK as HRESULT;
    let mut dwCreateFlags: DWORD;

    if (*(*This).dp2).connectionInitialized as core::ffi::c_uint
        == NO_PROVIDER as core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED as HRESULT;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    if (*(*This).dp2).bConnectionOpen == 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDPARAM as HRESULT;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if lpidPlayer.is_null() {
        return DPERR_INVALIDPARAMS as HRESULT;
    }

    /* Determine the creation flags for the player. These will be passed
     * to the name server if requesting a player id and to the SP when
     * informing it of the player creation
     */
    dwCreateFlags = dwFlags | (DPLAYI_PLAYER_PLAYERLOCAL as DWORD);

    /* Verify we know how to handle all the flags */
    if !((dwFlags & (DPPLAYER_SERVERPLAYER as DWORD) != 0)
        || (dwFlags & (DPPLAYER_SPECTATOR as DWORD) != 0))
    {
        /* Assume non fatal failure */
        ERR!("unknown dwFlags = 0x%08lx\n", dwFlags);
    }

    /* If the name is not specified, we must provide one */
    if !(dwFlags & (DPPLAYER_SERVERPLAYER as DWORD) != 0) {
        /* If we are the session master, we dish out the group/player ids */
        if (*(*This).dp2).bHostInterface != 0 {
            *lpidPlayer = DP_NextObjectId();
        } else {
            hr = DP_MSG_SendRequestPlayerId(This, dwCreateFlags, lpidPlayer as LPDPID);

            if hr < (0 as HRESULT) {
                ERR!("Request for ID failed: %s\n", DPLAYX_HresultToString(hr));
                return hr;
            }
        }
    } else {
        /* FIXME: Would be nice to perhaps verify that we don't already have
         *        this player.
         */
        *lpidPlayer = DPID_SERVERPLAYER as DPID;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    /* We pass creation flags, so we can distinguish sysplayers and not count them in the current
       player total */
    hr = DP_CreatePlayer(
        This,
        core::ptr::null_mut(),
        lpidPlayer,
        lpPlayerName,
        lpData,
        dwDataSize,
        core::ptr::null_mut(),
        0 as DWORD,
        dwCreateFlags,
        hEvent,
        core::ptr::addr_of_mut!(player),
        bAnsi,
    );
    if hr < (0 as HRESULT) {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return hr;
    }

    hr = DP_MSG_SendCreatePlayer(
        This,
        DPID_ALLPLAYERS as DPID,
        *lpidPlayer,
        dwCreateFlags,
        (*player).name,
        lpData,
        dwDataSize,
        (*(*This).dp2).systemPlayerId,
    );
    if hr < (0 as HRESULT) {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return hr;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}

unsafe extern "system" fn IDirectPlay2AImpl_CreatePlayer(
    iface: *mut IDirectPlay2A,
    lpidPlayer: *mut DPID,
    name: *mut DPNAME,
    event: HANDLE,
    data: *mut core::ffi::c_void,
    size: DWORD,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_CreatePlayer!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        lpidPlayer,
        name,
        event,
        data,
        size,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay2Impl_CreatePlayer(iface: *mut IDirectPlay2, lpidPlayer: *mut DPID, name: *mut DPNAME, event: HANDLE, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_CreatePlayer!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), lpidPlayer, name, event, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_CreatePlayer(iface: *mut IDirectPlay3A, lpidPlayer: *mut DPID, name: *mut DPNAME, event: HANDLE, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_CreatePlayer!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), lpidPlayer, name, event, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_CreatePlayer(
    iface: *mut IDirectPlay3,
    lpidPlayer: *mut DPID,
    name: *mut DPNAME,
    event: HANDLE,
    data: *mut core::ffi::c_void,
    size: DWORD,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_CreatePlayer!(
        &raw mut (*This).IDirectPlay4_iface,
        lpidPlayer,
        name,
        event,
        data,
        size,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_CreatePlayer(
    iface: *mut IDirectPlay4A,
    lpidPlayer: *mut DPID,
    lpPlayerName: *mut DPNAME,
    hEvent: HANDLE,
    lpData: *mut ::core::ffi::c_void,
    dwDataSize: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_CreatePlayer(
        This,
        lpidPlayer,
        lpPlayerName,
        hEvent,
        lpData,
        dwDataSize,
        dwFlags,
        (TRUE) as BOOL,
    );
}
unsafe extern "system" fn IDirectPlay4Impl_CreatePlayer(iface: *mut IDirectPlay4, lpidPlayer: *mut DPID, lpPlayerName: *mut DPNAME, hEvent: HANDLE, lpData: *mut core::ffi::c_void, dwDataSize: DWORD, dwFlags: DWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_CreatePlayer(This, lpidPlayer, lpPlayerName, hEvent, lpData, dwDataSize, dwFlags, (FALSE) as BOOL);
}

unsafe extern "C" fn DP_GetRemoteNextObjectId() -> DPID {
    // FIXME( ":stub\n" );
    DP_NextObjectId()
}

unsafe extern "system" fn IDirectPlay2AImpl_DeletePlayerFromGroup(iface: *mut IDirectPlay2A, group: DPID, player: DPID) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_DeletePlayerFromGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group, player);
}

unsafe extern "system" fn IDirectPlay2Impl_DeletePlayerFromGroup(
    iface: *mut IDirectPlay2,
    group: DPID,
    player: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_DeletePlayerFromGroup!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        group,
        player,
    );
}

unsafe extern "system" fn IDirectPlay3AImpl_DeletePlayerFromGroup(iface: *mut IDirectPlay3A, group: DPID, player: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_DeletePlayerFromGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group, player);
}

unsafe extern "system" fn IDirectPlay3Impl_DeletePlayerFromGroup(iface: *mut IDirectPlay3, group: DPID, player: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_DeletePlayerFromGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, player);
}

unsafe extern "system" fn IDirectPlay4AImpl_DeletePlayerFromGroup(iface: *mut IDirectPlay4A, group: DPID, player: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_DeletePlayerFromGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, player);
}

unsafe extern "system" fn IDirectPlay4Impl_DeletePlayerFromGroup(
    mut iface: *mut IDirectPlay4,
    mut group: DPID,
    mut player: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut hr: HRESULT = DP_OK;
    let mut gdata: lpGroupData = ::core::ptr::null_mut::<GroupData>();
    let mut plist: lpPlayerList = ::core::ptr::null_mut::<PlayerList>();
    WINE_TRACE!("(%p)->(0x%08lx,0x%08lx)\n", This, group, player);
    EnterCriticalSection(&raw mut (*This).lock);
    gdata = DP_FindAnyGroup(This, group);
    if gdata.is_null() {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_INVALIDGROUP;
    }
    if DP_FindPlayer(This, player).is_null() {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_INVALIDPLAYER;
    }
    loop {
        loop {
            plist = (*gdata).players.lpQHFirst as lpPlayerList;
            while !plist.is_null() {
                if (*(*plist).lpPData).dpid == player {
                    break;
                }
                plist = (*plist).players.lpQNext as lpPlayerList;
                if plist == (*gdata).players.lpQHFirst {
                    plist = ::core::ptr::null_mut::<PlayerList>();
                    break;
                }
            }
            if !((0) != 0) {
                break;
            }
        }
        if !plist.is_null() {
            loop {
                if !(*plist).players.lpQNext.is_null() {
                    (*(*plist).players.lpQNext).players.lpQPrev = (*plist).players.lpQPrev;
                } else {
                    (*gdata).players.lpQHLast = (*plist).players.lpQPrev;
                }
                *(*plist).players.lpQPrev = (*plist).players.lpQNext;
                if !((0) != 0) {
                    break;
                }
            }
        }
        if !((0) != 0) {
            break;
        }
    }
    if plist.is_null() {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_INVALIDPLAYER;
    }
    (*(*plist).lpPData).uRef = (*(*plist).lpPData).uRef.wrapping_sub(1);
    free(plist as *mut ::core::ffi::c_void);
    if (*(*(*This).dp2).spData.lpCB).RemovePlayerFromGroup.is_some() {
        let mut data: DPSP_REMOVEPLAYERFROMGROUPDATA = tagDPSP_REMOVEPLAYERFROMGROUPDATA {
            idPlayer: 0,
            idGroup: 0,
            lpISP: ::core::ptr::null_mut::<IDirectPlaySP>(),
        };
        WINE_TRACE!("Calling SP RemovePlayerFromGroup\n");
        data.idPlayer = player;
        data.idGroup = group;
        data.lpISP = (*(*This).dp2).spData.lpISP;
        hr = ((*(*(*This).dp2).spData.lpCB)
            .RemovePlayerFromGroup
            .unwrap_unchecked())(&raw mut data);
    }
    WINE_FIXME!("Need to send a message\n");
    LeaveCriticalSection(&raw mut (*This).lock);
    return hr;
}

unsafe extern "system" fn cbRemoveGroupOrPlayer(dpId: DPID, dwPlayerType: DWORD, lpName: LPCDPNAME, dwFlags: DWORD, lpContext: LPVOID) -> BOOL {
    let lpCtxt: lpDPRGOPContext = lpContext as lpDPRGOPContext;

    if dwPlayerType == DPPLAYERTYPE_GROUP {
        if (IDirectPlayX_DeleteGroupFromGroup!(
            core::ptr::addr_of_mut!((*(*lpCtxt).This).IDirectPlay4_iface),
            (*lpCtxt).idGroup,
            dpId,
        )) < 0
        {
            ERR!(
                "Unable to delete group 0x%08lx from group 0x%08lx\n",
                dpId,
                (*lpCtxt).idGroup
            );
        }
    } else if (IDirectPlayX_DeletePlayerFromGroup!(
        core::ptr::addr_of_mut!((*(*lpCtxt).This).IDirectPlay4_iface),
        (*lpCtxt).idGroup,
        dpId,
    )) < 0
    {
        ERR!(
            "Unable to delete player 0x%08lx from grp 0x%08lx\n",
            dpId,
            (*lpCtxt).idGroup
        );
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn DP_IF_DestroyGroup(
    mut This: *mut IDirectPlayImpl,
    mut lpMsgHdr: *mut ::core::ffi::c_void,
    mut idGroup: DPID,
    mut bAnsi: BOOL,
) -> HRESULT {
    let mut lpGData: lpGroupData = core::ptr::null_mut::<GroupData>();
    let mut context: DPRGOPContext = DPRGOPContext {
        This: core::ptr::null_mut::<IDirectPlayImpl>(),
        bAnsi: 0,
        idGroup: 0,
    };
    WINE_FIXME!("(%p)->(%p,0x%08lx,%u): semi stub\n", This, lpMsgHdr, idGroup, bAnsi);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    lpGData = DP_FindAnyGroup(This, idGroup);
    if lpGData.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDPLAYER;
    }
    context.This = This;
    context.bAnsi = bAnsi;
    context.idGroup = idGroup;
    IDirectPlayX_EnumGroupPlayers!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        idGroup,
        core::ptr::null_mut::<GUID>(),
        { let f: LPDPENUMPLAYERSCALLBACK2 = Some(cbRemoveGroupOrPlayer); f },
        core::ptr::addr_of_mut!(context) as LPVOID,
        0,
    );
    IDirectPlayX_EnumGroupsInGroup!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        idGroup,
        core::ptr::null_mut::<GUID>(),
        { let f: LPDPENUMPLAYERSCALLBACK2 = Some(cbRemoveGroupOrPlayer); f },
        core::ptr::addr_of_mut!(context) as LPVOID,
        0,
    );
    if idGroup != DPID_SYSTEM_GROUP && (*lpGData).parent != DPID_SYSTEM_GROUP {
        IDirectPlayX_DeleteGroupFromGroup!(
            core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
            (*lpGData).parent,
            idGroup,
        );
    }
    DP_DeleteGroup(This, idGroup);
    if (*(*(*This).dp2).spData.lpCB).DeleteGroup.is_some() {
        let mut data: DPSP_DELETEGROUPDATA = tagDPSP_DELETEGROUPDATA {
            idGroup: 0,
            dwFlags: 0,
            lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
        };
        WINE_FIXME!("data.dwFlags is incorrect\n");
        data.idGroup = idGroup;
        data.dwFlags = 0;
        data.lpISP = (*(*This).dp2).spData.lpISP;
        (*(*(*This).dp2).spData.lpCB)
            .DeleteGroup
            .unwrap_unchecked()(core::ptr::addr_of_mut!(data));
    }
    WINE_FIXME!("Send out a DESTORYPLAYERORGROUP message\n");
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_DestroyGroup(iface: *mut IDirectPlay2A, group: DPID) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_DestroyGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group);
}

unsafe extern "system" fn IDirectPlay2Impl_DestroyGroup(iface: *mut IDirectPlay2, group: DPID) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_DestroyGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group);
}

unsafe extern "system" fn IDirectPlay3AImpl_DestroyGroup(iface: *mut IDirectPlay3A, group: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_DestroyGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group);
}

unsafe extern "system" fn IDirectPlay3Impl_DestroyGroup(iface: *mut IDirectPlay3, group: DPID) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_DestroyGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group);
}

unsafe extern "system" fn IDirectPlay4AImpl_DestroyGroup(iface: *mut IDirectPlay4A, idGroup: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_DestroyGroup(This, core::ptr::null_mut(), idGroup, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_DestroyGroup(iface: *mut IDirectPlay4, idGroup: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_DestroyGroup(This, core::ptr::null_mut(), idGroup, (FALSE) as BOOL);
}

unsafe extern "C" fn DP_IF_DestroyPlayer(
    mut This: *mut IDirectPlayImpl,
    mut lpMsgHdr: *mut ::core::ffi::c_void,
    mut idPlayer: DPID,
    mut bAnsi: BOOL,
) -> HRESULT {
    let mut cbContext: DPFAGContext = core::mem::zeroed();
    WINE_FIXME!("(%p)->(%p,0x%08lx,%u): semi stub\n", This, lpMsgHdr, idPlayer, bAnsi);
    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint
        == NO_PROVIDER as ::core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED as HRESULT;
    }
    EnterCriticalSection(&raw mut (*This).lock);
    if DP_FindPlayer(This, idPlayer).is_null() {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_INVALIDPLAYER as HRESULT;
    }
    cbContext.This = This;
    cbContext.idPlayer = idPlayer;
    cbContext.bAnsi = bAnsi;
    IDirectPlayX_EnumGroups!(
        &raw mut (*This).IDirectPlay4_iface,
        ::core::ptr::null_mut::<GUID>(),
        { let f: LPDPENUMPLAYERSCALLBACK2 = Some(cbDeletePlayerFromAllGroups); f },
        &raw mut cbContext as LPVOID,
        DPENUMGROUPS_ALL as DWORD,
    );
    DP_DeletePlayer(This, idPlayer);
    if (*(*(*This).dp2).spData.lpCB).DeletePlayer.is_some() {
        let mut data: DPSP_DELETEPLAYERDATA = tagDPSP_DELETEPLAYERDATA {
            idPlayer: 0,
            dwFlags: 0,
            lpISP: ::core::ptr::null_mut::<IDirectPlaySP>(),
        };
        WINE_FIXME!("data.dwFlags is incorrect\n");
        data.idPlayer = idPlayer;
        data.dwFlags = 0 as DWORD;
        data.lpISP = (*(*This).dp2).spData.lpISP;
        Some(
            (*(*(*This).dp2).spData.lpCB)
                .DeletePlayer
                .unwrap_unchecked(),
        )
        .unwrap_unchecked()(&raw mut data);
    }
    WINE_FIXME!("Send a DELETEPLAYERORGROUP msg\n");
    LeaveCriticalSection(&raw mut (*This).lock);
    return DP_OK as HRESULT;
}
unsafe extern "system" fn cbDeletePlayerFromAllGroups(dpId: DPID, dwPlayerType: DWORD, lpName: LPCDPNAME, dwFlags: DWORD, lpContext: LPVOID) -> BOOL {
    let lpCtxt: lpDPFAGContext = lpContext as lpDPFAGContext;

    if dwPlayerType == DPPLAYERTYPE_GROUP {
        IDirectPlayX_DeletePlayerFromGroup!(
            core::ptr::addr_of_mut!((*(*lpCtxt).This).IDirectPlay4_iface),
            dpId,
            (*lpCtxt).idPlayer,
        );

        /* Enumerate all groups in this group since this will normally only
         * be called for top level groups
         */
        IDirectPlayX_EnumGroupsInGroup!(
            core::ptr::addr_of_mut!((*(*lpCtxt).This).IDirectPlay4_iface),
            dpId,
            core::ptr::null_mut(),
            { let f: LPDPENUMPLAYERSCALLBACK2 = Some(cbDeletePlayerFromAllGroups); f },
            lpContext,
            DPENUMGROUPS_ALL,
        );
    } else {
        ERR!("Group callback has dwPlayerType = 0x%08lx\n", dwPlayerType);
    }

    return (TRUE) as BOOL;
}

unsafe extern "system" fn IDirectPlay2AImpl_DestroyPlayer(iface: *mut IDirectPlay2A, player: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_DestroyPlayer!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player);
}

unsafe extern "system" fn IDirectPlay2Impl_DestroyPlayer(iface: *mut IDirectPlay2, player: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_DestroyPlayer!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player);
}

unsafe extern "system" fn IDirectPlay3AImpl_DestroyPlayer(iface: *mut IDirectPlay3A, player: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_DestroyPlayer!(&raw mut (*This).IDirectPlay4A_iface, player);
}

unsafe extern "system" fn IDirectPlay3Impl_DestroyPlayer(iface: *mut IDirectPlay3, player: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_DestroyPlayer!(&raw mut (*This).IDirectPlay4_iface, player);
}

unsafe extern "system" fn IDirectPlay4AImpl_DestroyPlayer(iface: *mut IDirectPlay4A, idPlayer: DPID) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_DestroyPlayer(This, core::ptr::null_mut(), idPlayer, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_DestroyPlayer(iface: *mut IDirectPlay4, idPlayer: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_DestroyPlayer(This, core::ptr::null_mut(), idPlayer, (FALSE) as BOOL);
}
unsafe extern "system" fn IDirectPlay2AImpl_EnumGroupPlayers(
    iface: *mut IDirectPlay2A,
    group: DPID,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_EnumGroupPlayers!(
        &raw mut (*This).IDirectPlay4A_iface,
        group,
        instance,
        enumplayercb,
        context,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay2Impl_EnumGroupPlayers(
    iface: *mut IDirectPlay2,
    group: DPID,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_EnumGroupPlayers!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        group,
        instance,
        enumplayercb,
        context,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay3AImpl_EnumGroupPlayers(
    iface: *mut IDirectPlay3A,
    group: DPID,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_EnumGroupPlayers!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        group,
        instance,
        enumplayercb,
        context,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay3Impl_EnumGroupPlayers(iface: *mut IDirectPlay3, group: DPID, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_EnumGroupPlayers!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, instance, enumplayercb, context, flags);
}

unsafe extern "C" fn DP_IF_EnumGroupPlayers(
    mut This: *mut IDirectPlayImpl,
    mut group: DPID,
    mut instance: *mut GUID,
    mut enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    mut context: *mut ::core::ffi::c_void,
    mut flags: DWORD,
    mut ansi: BOOL,
) -> HRESULT {
    let mut gdata: lpGroupData = ::core::ptr::null_mut::<GroupData>();
    let mut plist: lpPlayerList = ::core::ptr::null_mut::<PlayerList>();
    WINE_FIXME!("(%p)->(0x%08lx,%p,%p,%p,0x%08lx): semi stub\n", This, group, instance, enumplayercb, context, flags);
    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint
        == NO_PROVIDER as ::core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED;
    }
    EnterCriticalSection(&raw mut (*This).lock);
    gdata = DP_FindAnyGroup(This, group);
    if gdata.is_null() {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_INVALIDGROUP;
    }
    plist = (*gdata).players.lpQHFirst as lpPlayerList;
    while !plist.is_null() {
        let mut playerFlags: DWORD = 0;
        if !(((*(*plist).lpPData).dwFlags & DPLAYI_PLAYER_SYSPLAYER as DWORD) != 0) {
            if !(((*(*plist).lpPData).dwFlags & flags)
                != (flags & !DPENUMPLAYERS_REMOTE as DWORD))
            {
                if !(((*(*plist).lpPData).dwFlags & DPENUMPLAYERS_LOCAL as DWORD) != 0
                    && (flags & DPENUMPLAYERS_REMOTE as DWORD) != 0)
                {
                    playerFlags = (*(*plist).lpPData).dwFlags;
                    playerFlags &= !(DPENUMPLAYERS_GROUP
                        | DPENUMPLAYERS_LOCAL
                        | DPENUMPLAYERS_OWNER) as DWORD;
                    playerFlags |= flags;
                    if (enumplayercb.unwrap_unchecked())(
                        (*(*plist).lpPData).dpid,
                        DPPLAYERTYPE_PLAYER as DWORD,
                        (if ansi != 0 {
                            (*(*plist).lpPData).nameA
                        } else {
                            (*(*plist).lpPData).name
                        }) as LPCDPNAME,
                        playerFlags,
                        context as LPVOID,
                    ) == 0
                    {
                        break;
                    }
                }
            }
        }
        plist = (*plist).players.lpQNext as lpPlayerList;
    }
    LeaveCriticalSection(&raw mut (*This).lock);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4AImpl_EnumGroupPlayers(
    iface: *mut IDirectPlay4A,
    group: DPID,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_EnumGroupPlayers(This, group, instance, enumplayercb, context, flags, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_EnumGroupPlayers(
    iface: *mut IDirectPlay4,
    group: DPID,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_EnumGroupPlayers(This, group, instance, enumplayercb, context, flags, (FALSE) as BOOL);
}

unsafe extern "system" fn IDirectPlay2AImpl_EnumGroups(iface: *mut IDirectPlay2A, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_EnumGroups!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), instance, enumplayercb, context, flags);
}

unsafe extern "system" fn IDirectPlay2Impl_EnumGroups(iface: *mut IDirectPlay2, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: LPVOID, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_EnumGroups!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), instance, enumplayercb, context, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_EnumGroups(iface: *mut IDirectPlay3A, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_EnumGroups!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), instance, enumplayercb, context, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_EnumGroups(
    iface: *mut IDirectPlay3,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_EnumGroups!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        instance,
        enumplayercb,
        context,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_EnumGroups(iface: *mut IDirectPlay4A, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: *mut ::core::ffi::c_void, flags: DWORD) -> HRESULT {
    return IDirectPlayX_EnumGroupsInGroup!(iface, DPID_SYSTEM_GROUP, instance, enumplayercb, context, flags);
}

unsafe extern "system" fn IDirectPlay4Impl_EnumGroups(
    iface: *mut IDirectPlay4,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    return IDirectPlayX_EnumGroupsInGroup!(
        iface,
        DPID_SYSTEM_GROUP,
        instance,
        enumplayercb,
        context,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay2AImpl_EnumPlayers(iface: *mut IDirectPlay2A, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_EnumPlayers!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), instance, enumplayercb, context, flags);
}

unsafe extern "system" fn IDirectPlay2Impl_EnumPlayers(
    iface: *mut IDirectPlay2,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_EnumPlayers!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        instance as LPGUID,
        enumplayercb,
        context as LPVOID,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay3AImpl_EnumPlayers(iface: *mut IDirectPlay3A, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_EnumPlayers!(&raw mut (*This).IDirectPlay4A_iface, instance, enumplayercb, context, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_EnumPlayers(iface: *mut IDirectPlay3, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_EnumPlayers!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), instance, enumplayercb, context, flags);
}
unsafe extern "system" fn IDirectPlay4AImpl_EnumPlayers(
    iface: *mut IDirectPlay4A,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    return IDirectPlayX_EnumGroupPlayers!(
        iface as *mut IDirectPlay4,
        DPID_SYSTEM_GROUP as DPID,
        instance as LPGUID,
        enumplayercb,
        context as LPVOID,
        flags,
    );
}
unsafe extern "system" fn IDirectPlay4Impl_EnumPlayers(
    iface: *mut IDirectPlay4,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    return IDirectPlayX_EnumGroupPlayers!(
        iface,
        DPID_SYSTEM_GROUP,
        instance,
        enumplayercb,
        context,
        flags,
    );
}

unsafe extern "C" fn DP_InvokeEnumSessionCallbacks(
    mut lpEnumSessionsCallback2: LPDPENUMSESSIONSCALLBACK2,
    mut lpNSInfo: LPVOID,
    mut timeout: *mut DWORD,
    mut lpContext: LPVOID,
    mut ansi: BOOL,
) -> BOOL {
    let mut lpSessionDesc: LPDPSESSIONDESC2 = core::ptr::null_mut();
    WINE_FIXME!(": not checking for conditions\n");
    loop {
        lpSessionDesc = NS_WalkSessions(lpNSInfo, core::ptr::null_mut(), ansi);
        if lpSessionDesc.is_null() {
            break;
        }
        WINE_TRACE!("EnumSessionsCallback2 invoked\n");
        if (lpEnumSessionsCallback2.unwrap_unchecked())(
            lpSessionDesc as LPCDPSESSIONDESC2,
            timeout as LPDWORD,
            0,
            lpContext,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
    }
    return (lpEnumSessionsCallback2.unwrap_unchecked())(
        core::ptr::null::<DPSESSIONDESC2>(),
        timeout as LPDWORD,
        DPESC_TIMEDOUT,
        lpContext,
    );
}

unsafe extern "system" fn DP_EnumSessionsSendAsyncRequestThread(lpContext: LPVOID) -> DWORD {
    let data: *mut EnumSessionAsyncCallbackData = lpContext as *mut EnumSessionAsyncCallbackData;
    let hSuicideRequest: HANDLE = (*data).hSuicideRequest;
    let dwTimeout: DWORD = (*data).dwTimeout;

    loop {
        let mut hr: HRESULT = 0;

        /* Sleep up to dwTimeout waiting for request to terminate thread */
        if WaitForSingleObject(hSuicideRequest, dwTimeout) == WAIT_OBJECT_0 {
            break;
        }

        /* Now resend the enum request */
        hr = NS_SendSessionRequestBroadcast(
            core::ptr::addr_of_mut!((*data).requestGuid) as LPCGUID,
            (*data).dwEnumSessionFlags,
            (*data).password,
            (*data).lpSpData,
        );

        if (hr < 0) {
            ERR!("Enum broadcase request failed: %s\n", DPLAYX_HresultToString(hr));
            /* FIXME: Should we kill this thread? How to inform the main thread? */
        }
    }

    /* Clean up the thread data */
    CloseHandle(hSuicideRequest);
    free((*data).password as *mut core::ffi::c_void);
    free(lpContext as *mut core::ffi::c_void);

    return 1;
}

unsafe extern "C" fn DP_KillEnumSessionThread(mut This: *mut IDirectPlayImpl) {
    if (*(*This).dp2).hEnumSessionThread != INVALID_HANDLE_VALUE {
        WINE_TRACE!("Killing EnumSession thread %p\n", (*(*This).dp2).hEnumSessionThread);
        SetEvent((*(*This).dp2).hKillEnumSessionThreadEvent);
        CloseHandle((*(*This).dp2).hKillEnumSessionThreadEvent);
        CloseHandle((*(*This).dp2).hEnumSessionThread);
        (*(*This).dp2).hEnumSessionThread = INVALID_HANDLE_VALUE;
    }
}

unsafe extern "system" fn IDirectPlay2AImpl_EnumSessions(iface: *mut IDirectPlay2A, sdesc: *mut DPSESSIONDESC2, timeout: DWORD, enumsessioncb: LPDPENUMSESSIONSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_EnumSessions!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), sdesc as LPDPSESSIONDESC2, timeout, enumsessioncb, context as LPVOID, flags);
}

unsafe extern "system" fn IDirectPlay2Impl_EnumSessions(iface: *mut IDirectPlay2, sdesc: *mut DPSESSIONDESC2, timeout: DWORD, enumsessioncb: LPDPENUMSESSIONSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_EnumSessions!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), sdesc as LPDPSESSIONDESC2, timeout, enumsessioncb, context as LPVOID, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_EnumSessions(
    iface: *mut IDirectPlay3A,
    sdesc: *mut DPSESSIONDESC2,
    timeout: DWORD,
    enumsessioncb: LPDPENUMSESSIONSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_EnumSessions!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        sdesc,
        timeout,
        enumsessioncb,
        context,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay3Impl_EnumSessions(iface: *mut IDirectPlay3, sdesc: *mut DPSESSIONDESC2, timeout: DWORD, enumsessioncb: LPDPENUMSESSIONSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_EnumSessions!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), sdesc, timeout, enumsessioncb, context, flags);
}

unsafe extern "C" fn DP_IF_EnumSessions(
    mut This: *mut IDirectPlayImpl,
    mut sdesc: *mut DPSESSIONDESC2,
    mut timeout: DWORD,
    mut enumsessioncb: LPDPENUMSESSIONSCALLBACK2,
    mut context: *mut ::core::ffi::c_void,
    mut flags: DWORD,
    mut ansi: BOOL,
) -> HRESULT {
    let mut data: *mut EnumSessionAsyncCallbackData =
        ::core::ptr::null_mut::<EnumSessionAsyncCallbackData>();
    let mut password: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut defaultTimeout: DWORD = 0;
    let mut connection: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut caps: DPCAPS = tagDPCAPS {
        dwSize: 0,
        dwFlags: 0,
        dwMaxBufferSize: 0,
        dwMaxQueueSize: 0,
        dwMaxPlayers: 0,
        dwHundredBaud: 0,
        dwLatency: 0,
        dwMaxLocalPlayers: 0,
        dwHeaderLength: 0,
        dwTimeout: 0,
    };
    let mut size: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut tid: DWORD = 0;
    WINE_TRACE!("(%p)->(%p,0x%08lx,%p,%p,0x%08lx)\n", This, sdesc, timeout, enumsessioncb, context, flags);
    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint
        == NO_PROVIDER as ::core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED;
    }
    if sdesc.is_null() {
        return DPERR_INVALIDPARAM;
    }
    if (*sdesc).dwSize as usize != ::core::mem::size_of::<DPSESSIONDESC2>() as usize {
        return DPERR_INVALIDPARAM;
    }
    EnterCriticalSection(&raw mut (*This).lock);
    if (*(*This).dp2).bConnectionOpen != 0 {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_GENERIC;
    }
    LeaveCriticalSection(&raw mut (*This).lock);
    if (*(*This).dp2).bDPLSPInitialized != 0 && (*(*This).dp2).bSPInitialized == 0 {
        WINE_WARN!("Hack providing TCP/IP SP for lobby provider activated\n");
        if DP_BuildSPCompoundAddr(
            &raw const DPSPGUID_TCPIP as LPGUID,
            &raw mut connection,
            &raw mut size,
        ) == 0
        {
            WINE_ERR!("Can't build compound addr\n");
            return DPERR_GENERIC;
        }
        hr = IDirectPlayX_InitializeConnection!(
            &raw mut (*This).IDirectPlay4_iface,
            connection as LPVOID,
            0 as DWORD,
        );
        if hr < 0 {
            return hr;
        }
        free(connection);
        (*(*This).dp2).bSPInitialized = TRUE as BOOL;
    }
    caps.dwSize = ::core::mem::size_of::<DPCAPS>() as DWORD;
    IDirectPlayX_GetCaps!(
        &raw mut (*This).IDirectPlay4_iface,
        &raw mut caps,
        0 as DWORD,
    );
    defaultTimeout = caps.dwTimeout;
    if defaultTimeout == 0 {
        defaultTimeout = DPMSG_WAIT_5_SECS as DWORD;
    }
    if flags & DPENUMSESSIONS_STOPASYNC as DWORD != 0 {
        DP_KillEnumSessionThread(This);
        return DP_OK;
    }
    password = DP_DuplicateString(
        (*sdesc).__bindgen_anon_2.lpszPassword as *const ::core::ffi::c_void,
        FALSE as BOOL,
        ansi,
    ) as *mut WCHAR;
    if password.is_null() && !(*sdesc).__bindgen_anon_2.lpszPassword.is_null() {
        return DPERR_OUTOFMEMORY;
    }
    loop {
        if flags & DPENUMSESSIONS_ASYNC as DWORD == 0 {
            EnterCriticalSection(&raw mut (*This).lock);
            NS_InvalidateSessionCache((*(*This).dp2).lpNameServerData);
            LeaveCriticalSection(&raw mut (*This).lock);
            hr = NS_SendSessionRequestBroadcast(
                &raw mut (*sdesc).guidApplication as LPCGUID,
                flags,
                password,
                &raw mut (*(*This).dp2).spData,
            );
            if hr < 0 {
                free(password as *mut ::core::ffi::c_void);
                return hr;
            }
            SleepEx(
                if timeout != 0 {
                    timeout
                } else {
                    defaultTimeout
                },
                FALSE as BOOL,
            );
        }
        EnterCriticalSection(&raw mut (*This).lock);
        NS_PruneSessionCache((*(*This).dp2).lpNameServerData);
        NS_ResetSessionEnumeration((*(*This).dp2).lpNameServerData);
        LeaveCriticalSection(&raw mut (*This).lock);
        if DP_InvokeEnumSessionCallbacks(
            enumsessioncb,
            (*(*This).dp2).lpNameServerData,
            &raw mut timeout,
            context as LPVOID,
            ansi,
        ) == 0
        {
            break;
        }
    }
    if flags & DPENUMSESSIONS_ASYNC as DWORD == 0 {
        free(password as *mut ::core::ffi::c_void);
        return DP_OK;
    }
    if (*(*This).dp2).dwEnumSessionLock != 0 {
        free(password as *mut ::core::ffi::c_void);
        return DPERR_CONNECTING;
    }
    if (*(*This).dp2).hEnumSessionThread != INVALID_HANDLE_VALUE {
        free(password as *mut ::core::ffi::c_void);
        return DP_OK;
    }
    (*(*This).dp2).dwEnumSessionLock = (*(*This).dp2).dwEnumSessionLock.wrapping_add(1);
    hr = NS_SendSessionRequestBroadcast(
        &raw mut (*sdesc).guidApplication as LPCGUID,
        flags,
        password,
        &raw mut (*(*This).dp2).spData,
    );
    if hr < 0 {
        (*(*This).dp2).dwEnumSessionLock = (*(*This).dp2).dwEnumSessionLock.wrapping_sub(1);
        free(password as *mut ::core::ffi::c_void);
        return hr;
    }
    data = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<EnumSessionAsyncCallbackData>() as size_t) as _,
    ) as *mut EnumSessionAsyncCallbackData;
    (*data).lpSpData = &raw mut (*(*This).dp2).spData as LPSPINITDATA;
    (*data).requestGuid = (*sdesc).guidApplication;
    (*data).dwEnumSessionFlags = flags;
    (*data).dwTimeout = if timeout != 0 {
        timeout
    } else {
        defaultTimeout
    };
    (*data).password = password;
    (*(*This).dp2).hKillEnumSessionThreadEvent = CreateEventW(
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        TRUE as BOOL,
        FALSE as BOOL,
        ::core::ptr::null::<WCHAR>(),
    );
    if DuplicateHandle(
        GetCurrentProcess(),
        (*(*This).dp2).hKillEnumSessionThreadEvent,
        GetCurrentProcess(),
        &raw mut (*data).hSuicideRequest,
        0 as DWORD,
        FALSE as BOOL,
        DUPLICATE_SAME_ACCESS as DWORD,
    ) == 0
    {
        WINE_ERR!("Can't duplicate thread killing handle\n");
    }
    WINE_TRACE!(": creating EnumSessionsRequest thread\n");
    (*(*This).dp2).hEnumSessionThread = CreateThread(
        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        0 as DWORD,
        Some(DP_EnumSessionsSendAsyncRequestThread),
        data as PVOID,
        0 as DWORD,
        &raw mut tid,
    );
    if (*(*This).dp2).hEnumSessionThread.is_null() {
        free(password as *mut ::core::ffi::c_void);
    }
    (*(*This).dp2).dwEnumSessionLock = (*(*This).dp2).dwEnumSessionLock.wrapping_sub(1);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4AImpl_EnumSessions(
    iface: *mut IDirectPlay4A,
    sdesc: *mut DPSESSIONDESC2,
    timeout: DWORD,
    enumsessioncb: LPDPENUMSESSIONSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_EnumSessions(This, sdesc, timeout, enumsessioncb, context, flags, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_EnumSessions(iface: *mut IDirectPlay4, sdesc: *mut DPSESSIONDESC2, timeout: DWORD, enumsessioncb: LPDPENUMSESSIONSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_EnumSessions(This, sdesc, timeout, enumsessioncb, context, flags, (FALSE) as BOOL);
}

unsafe extern "system" fn IDirectPlay2AImpl_GetCaps(iface: *mut IDirectPlay2A, caps: *mut DPCAPS, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_GetCaps!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), caps, flags);
}
unsafe extern "system" fn IDirectPlay2Impl_GetCaps(
    iface: *mut IDirectPlay2,
    caps: *mut DPCAPS,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_GetCaps!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        caps,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay3AImpl_GetCaps(iface: *mut IDirectPlay3A, caps: *mut DPCAPS, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetCaps!(&raw mut (*This).IDirectPlay4A_iface, caps, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_GetCaps(iface: *mut IDirectPlay3, caps: *mut DPCAPS, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetCaps!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), caps, flags);
}
unsafe extern "system" fn IDirectPlay4AImpl_GetCaps(iface: *mut IDirectPlay4A, caps: *mut DPCAPS, flags: DWORD) -> HRESULT {
    return IDirectPlayX_GetPlayerCaps!(iface, DPID_ALLPLAYERS, caps, flags);
}

unsafe extern "system" fn IDirectPlay4Impl_GetCaps(iface: *mut IDirectPlay4, caps: *mut DPCAPS, flags: DWORD) -> HRESULT {
    return IDirectPlayX_GetPlayerCaps!(iface, DPID_ALLPLAYERS, caps, flags);
}

unsafe extern "system" fn IDirectPlay2AImpl_GetGroupData(
    iface: *mut IDirectPlay2A,
    group: DPID,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_GetGroupData!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        group,
        data,
        size,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay2Impl_GetGroupData(
    iface: *mut IDirectPlay2,
    group: DPID,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_GetGroupData!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        group,
        data as LPVOID,
        size as LPDWORD,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay3AImpl_GetGroupData(iface: *mut IDirectPlay3A, group: DPID, data: LPVOID, size: LPDWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetGroupData!(&raw mut (*This).IDirectPlay4A_iface, group, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_GetGroupData(iface: *mut IDirectPlay3, group: DPID, data: LPVOID, size: LPDWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetGroupData!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, data, size, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_GetGroupData(iface: *mut IDirectPlay4A, group: DPID, data: LPVOID, size: LPDWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_GetGroupData!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, data, size, flags);
}

unsafe extern "system" fn IDirectPlay4Impl_GetGroupData(
    iface: *mut IDirectPlay4,
    group: DPID,
    data: *mut ::core::ffi::c_void,
    size: *mut DWORD,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut gdata: lpGroupData = core::ptr::null_mut::<GroupData>();
    let mut bufsize: DWORD = 0;
    let mut src: *mut ::core::ffi::c_void = core::ptr::null_mut::<::core::ffi::c_void>();
    WINE_TRACE!("(%p)->(0x%08lx,%p,%p,0x%08lx)\n", This, group, data, size, flags);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    gdata = DP_FindAnyGroup(This, group);
    if gdata.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDGROUP;
    }

    /* How much buffer is required? */
    if flags & DPSET_LOCAL as DWORD != 0 {
        bufsize = (*gdata).dwLocalDataSize;
        src = (*gdata).lpLocalData as *mut ::core::ffi::c_void;
    } else {
        bufsize = (*gdata).dwRemoteDataSize;
        src = (*gdata).lpRemoteData as *mut ::core::ffi::c_void;
    }

    *size = bufsize;

    /* Is the user requesting to know how big a buffer is required? */
    if data.is_null() || *size < bufsize {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_BUFFERTOOSMALL;
    }

    CopyMemory!(data, src, bufsize as usize);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK;
}

unsafe extern "C" fn DP_IF_GetGroupName(This: *mut IDirectPlayImpl, idGroup: DPID, lpData: *mut core::ffi::c_void, lpdwDataSize: *mut DWORD, bAnsi: BOOL) -> HRESULT {
    let mut lpGData: lpGroupData = core::ptr::null_mut::<GroupData>();
    let mut dwRequiredDataSize: DWORD = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    lpGData = DP_FindAnyGroup(This, idGroup);
    if lpGData.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDGROUP;
    }

    dwRequiredDataSize = DP_CopyName(
        core::ptr::null_mut::<DPNAME>(),
        if bAnsi != 0 {
            (*lpGData).nameA
        } else {
            (*lpGData).name
        },
        bAnsi,
        bAnsi,
    );

    if lpData.is_null() || *lpdwDataSize < dwRequiredDataSize {
        *lpdwDataSize = dwRequiredDataSize;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_BUFFERTOOSMALL;
    }

    DP_CopyName(
        lpData as *mut DPNAME,
        if bAnsi != 0 {
            (*lpGData).nameA
        } else {
            (*lpGData).name
        },
        bAnsi,
        bAnsi,
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_GetGroupName(iface: *mut IDirectPlay2A, group: DPID, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_GetGroupName!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group, data, size);
}

unsafe extern "system" fn IDirectPlay2Impl_GetGroupName(iface: *mut IDirectPlay2, group: DPID, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_GetGroupName!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, data, size);
}

unsafe extern "system" fn IDirectPlay3AImpl_GetGroupName(iface: *mut IDirectPlay3A, group: DPID, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetGroupName!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group, data, size);
}

unsafe extern "system" fn IDirectPlay3Impl_GetGroupName(iface: *mut IDirectPlay3, group: DPID, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetGroupName!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, data, size);
}

unsafe extern "system" fn IDirectPlay4AImpl_GetGroupName(
    mut iface: *mut IDirectPlay4A,
    mut idGroup: DPID,
    mut lpData: *mut ::core::ffi::c_void,
    mut lpdwDataSize: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_GetGroupName(This, idGroup, lpData, lpdwDataSize, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_GetGroupName(
    iface: *mut IDirectPlay4,
    idGroup: DPID,
    lpData: LPVOID,
    lpdwDataSize: LPDWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_GetGroupName(This, idGroup, lpData, lpdwDataSize, (FALSE) as BOOL);
}

unsafe extern "system" fn IDirectPlay2AImpl_GetMessageCount(iface: *mut IDirectPlay2A, player: DPID, count: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_GetMessageCount!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, count);
}
unsafe extern "system" fn IDirectPlay2Impl_GetMessageCount(iface: *mut IDirectPlay2, player: DPID, count: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_GetMessageCount!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, count);
}

unsafe extern "system" fn IDirectPlay3AImpl_GetMessageCount(iface: *mut IDirectPlay3A, player: DPID, count: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetMessageCount!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, count);
}

unsafe extern "system" fn IDirectPlay3Impl_GetMessageCount(iface: *mut IDirectPlay3, player: DPID, count: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetMessageCount!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, count);
}

unsafe extern "system" fn IDirectPlay4AImpl_GetMessageCount(iface: *mut IDirectPlay4A, player: DPID, count: *mut DWORD) -> HRESULT {
    return IDirectPlayX_GetMessageQueue!(iface as *mut IDirectPlay4, 0, player, DPMESSAGEQUEUE_RECEIVE, count as LPDWORD, core::ptr::null_mut());
}

unsafe extern "system" fn IDirectPlay4Impl_GetMessageCount(iface: *mut IDirectPlay4, player: DPID, count: *mut DWORD) -> HRESULT {
    return IDirectPlayX_GetMessageQueue!(iface, 0, player, DPMESSAGEQUEUE_RECEIVE, count, core::ptr::null_mut());
}

unsafe extern "system" fn IDirectPlay2AImpl_GetPlayerAddress(
    mut iface: *mut IDirectPlay2A,
    mut player: DPID,
    mut data: LPVOID,
    mut size: LPDWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_GetPlayerAddress!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        player,
        data,
        size,
    );
}

unsafe extern "system" fn IDirectPlay2Impl_GetPlayerAddress(iface: *mut IDirectPlay2, player: DPID, data: LPVOID, size: LPDWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_GetPlayerAddress!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, data, size);
}

unsafe extern "system" fn IDirectPlay3AImpl_GetPlayerAddress(
    iface: *mut IDirectPlay3A,
    player: DPID,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetPlayerAddress!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        player,
        data,
        size,
    );
}
unsafe extern "system" fn IDirectPlay3Impl_GetPlayerAddress(
    iface: *mut IDirectPlay3,
    player: DPID,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetPlayerAddress!(
        &raw mut (*This).IDirectPlay4_iface,
        player,
        data,
        size,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_GetPlayerAddress(iface: *mut IDirectPlay4A, player: DPID, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    FIXME!("(%p)->(0x%08lx,%p,%p): stub\n", This, player, data, size);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4Impl_GetPlayerAddress(
    mut iface: *mut IDirectPlay4,
    mut player: DPID,
    mut data: *mut ::core::ffi::c_void,
    mut size: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    WINE_FIXME!("(%p)->(0x%08lx,%p,%p): stub\n", This, player, data, size);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_GetPlayerCaps(iface: *mut IDirectPlay2A, player: DPID, caps: *mut DPCAPS, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_GetPlayerCaps!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, caps, flags);
}

unsafe extern "system" fn IDirectPlay2Impl_GetPlayerCaps(
    iface: *mut IDirectPlay2,
    player: DPID,
    caps: *mut DPCAPS,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_GetPlayerCaps!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        player,
        caps,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay3AImpl_GetPlayerCaps(iface: *mut IDirectPlay3A, player: DPID, caps: *mut DPCAPS, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetPlayerCaps!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, caps, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_GetPlayerCaps(
    iface: *mut IDirectPlay3,
    player: DPID,
    caps: *mut DPCAPS,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetPlayerCaps!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        player,
        caps,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_GetPlayerCaps(iface: *mut IDirectPlay4A, player: DPID, caps: *mut DPCAPS, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_GetPlayerCaps!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, caps, flags);
}

unsafe extern "system" fn IDirectPlay4Impl_GetPlayerCaps(iface: *mut IDirectPlay4, player: DPID, caps: *mut DPCAPS, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut data: DPSP_GETCAPSDATA = core::mem::zeroed();

    if caps.is_null() {
        return DPERR_INVALIDPARAMS;
    }

    if (*(*This).dp2).connectionInitialized == NO_PROVIDER {
        return DPERR_UNINITIALIZED;
    }

    if (*caps).dwSize as usize != core::mem::size_of::<DPCAPS>() {
        return DPERR_INVALIDPARAMS;
    }

    /* Query the service provider */
    data.idPlayer = player;
    data.dwFlags = flags;
    data.lpCaps = caps;
    data.lpISP = (*(*This).dp2).spData.lpISP;

    return (*(*(*This).dp2).spData.lpCB).GetCaps.unwrap_unchecked()(&raw mut data);
}

unsafe extern "system" fn IDirectPlay2AImpl_GetPlayerData(
    iface: *mut IDirectPlay2A,
    player: DPID,
    data: LPVOID,
    size: LPDWORD,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_GetPlayerData!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        player,
        data,
        size,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay2Impl_GetPlayerData(
    iface: *mut IDirectPlay2,
    player: DPID,
    data: *mut ::core::ffi::c_void,
    size: *mut DWORD,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_GetPlayerData!(
        &raw mut (*This).IDirectPlay4_iface,
        player,
        data,
        size,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay3AImpl_GetPlayerData(iface: *mut IDirectPlay3A, player: DPID, data: *mut core::ffi::c_void, size: *mut DWORD, flags: DWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetPlayerData!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, data, size, flags);
}
unsafe extern "system" fn IDirectPlay3Impl_GetPlayerData(iface: *mut IDirectPlay3, player: DPID, data: *mut core::ffi::c_void, size: *mut DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetPlayerData!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, data, size, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_GetPlayerData(
    iface: *mut IDirectPlay4A,
    player: DPID,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_GetPlayerData!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        player,
        data,
        size,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay4Impl_GetPlayerData(
    iface: *mut IDirectPlay4,
    player: DPID,
    data: *mut ::core::ffi::c_void,
    size: *mut DWORD,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut plist: lpPlayerList = core::ptr::null_mut();
    let mut bufsize: DWORD = 0;
    let mut src: *mut ::core::ffi::c_void = core::ptr::null_mut();

    if (*(*This).dp2).connectionInitialized == NO_PROVIDER {
        return DPERR_UNINITIALIZED;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    plist = DP_FindPlayer(This, player);
    if plist.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDPLAYER;
    }

    if flags & DPSET_LOCAL != 0 {
        bufsize = (*(*plist).lpPData).dwLocalDataSize;
        src = (*(*plist).lpPData).lpLocalData as *mut ::core::ffi::c_void;
    } else {
        bufsize = (*(*plist).lpPData).dwRemoteDataSize;
        src = (*(*plist).lpPData).lpRemoteData as *mut ::core::ffi::c_void;
    }

    *size = bufsize;

    /* Is the user requesting to know how big a buffer is required? */
    if data.is_null() || *size < bufsize {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_BUFFERTOOSMALL;
    }

    CopyMemory!(data, src, bufsize as usize);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK;
}

unsafe extern "C" fn DP_IF_GetPlayerName(
    mut This: *mut IDirectPlayImpl,
    mut idPlayer: DPID,
    mut lpData: *mut ::core::ffi::c_void,
    mut lpdwDataSize: *mut DWORD,
    mut bAnsi: BOOL,
) -> HRESULT {
    let mut lpPList: lpPlayerList = ::core::ptr::null_mut::<PlayerList>();
    let mut dwRequiredDataSize: DWORD = 0;
    if (*(*This).dp2).connectionInitialized as u32 == NO_PROVIDER {
        return DPERR_UNINITIALIZED;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    lpPList = DP_FindPlayer(This, idPlayer);
    if lpPList.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDPLAYER;
    }
    dwRequiredDataSize = DP_CopyName(
        ::core::ptr::null_mut::<DPNAME>(),
        if bAnsi != 0 {
            (*(*lpPList).lpPData).nameA
        } else {
            (*(*lpPList).lpPData).name
        },
        bAnsi,
        bAnsi,
    );
    if lpData.is_null() || *lpdwDataSize < dwRequiredDataSize {
        *lpdwDataSize = dwRequiredDataSize;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_BUFFERTOOSMALL;
    }
    DP_CopyName(
        lpData as *mut DPNAME,
        if bAnsi != 0 {
            (*(*lpPList).lpPData).nameA
        } else {
            (*(*lpPList).lpPData).name
        },
        bAnsi,
        bAnsi,
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_GetPlayerName(iface: *mut IDirectPlay2A, player: DPID, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_GetPlayerName!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, data, size);
}

unsafe extern "system" fn IDirectPlay2Impl_GetPlayerName(
    iface: *mut IDirectPlay2,
    player: DPID,
    data: LPVOID,
    size: LPDWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_GetPlayerName!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, data, size);
}

unsafe extern "system" fn IDirectPlay3AImpl_GetPlayerName(iface: *mut IDirectPlay3A, player: DPID, data: *mut ::core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetPlayerName!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, data, size);
}

unsafe extern "system" fn IDirectPlay3Impl_GetPlayerName(iface: *mut IDirectPlay3, player: DPID, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetPlayerName!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, data, size);
}

unsafe extern "system" fn IDirectPlay4AImpl_GetPlayerName(iface: *mut IDirectPlay4A, idPlayer: DPID, lpData: LPVOID, lpdwDataSize: LPDWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_GetPlayerName(This, idPlayer, lpData, lpdwDataSize, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_GetPlayerName(iface: *mut IDirectPlay4, idPlayer: DPID, lpData: LPVOID, lpdwDataSize: LPDWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_GetPlayerName(This, idPlayer, lpData, lpdwDataSize, (FALSE) as BOOL);
}

unsafe extern "C" fn DP_GetSessionDesc(
    This: *mut IDirectPlayImpl,
    lpData: *mut ::core::ffi::c_void,
    lpdwDataSize: *mut DWORD,
    bAnsi: BOOL,
) -> HRESULT {
    let mut dwRequiredSize: DWORD;

    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint == NO_PROVIDER {
        return DPERR_UNINITIALIZED;
    }

    if (lpData.is_null()) && (lpdwDataSize.is_null()) {
        return DPERR_INVALIDPARAMS;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    dwRequiredSize = DP_CopySessionDesc(
        core::ptr::null_mut(),
        (*(*This).dp2).lpSessionDesc as LPCDPSESSIONDESC2,
        bAnsi,
        bAnsi,
    );

    if (lpData.is_null()) || (*lpdwDataSize < dwRequiredSize) {
        *lpdwDataSize = dwRequiredSize;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_BUFFERTOOSMALL;
    }

    DP_CopySessionDesc(
        lpData as LPDPSESSIONDESC2,
        (*(*This).dp2).lpSessionDesc as LPCDPSESSIONDESC2,
        bAnsi,
        bAnsi,
    );

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_GetSessionDesc(
    iface: *mut IDirectPlay2A,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_GetSessionDesc!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        data as LPVOID,
        size as LPDWORD,
    );
}

unsafe extern "system" fn IDirectPlay2Impl_GetSessionDesc(iface: *mut IDirectPlay2, data: LPVOID, size: LPDWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_GetSessionDesc!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), data, size);
}

unsafe extern "system" fn IDirectPlay3AImpl_GetSessionDesc(iface: *mut IDirectPlay3A, data: LPVOID, size: LPDWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetSessionDesc!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), data, size);
}

unsafe extern "system" fn IDirectPlay3Impl_GetSessionDesc(iface: *mut IDirectPlay3, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetSessionDesc!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), data, size);
}

unsafe extern "system" fn IDirectPlay4AImpl_GetSessionDesc(iface: *mut IDirectPlay4A, lpData: *mut core::ffi::c_void, lpdwDataSize: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_GetSessionDesc(This, lpData, lpdwDataSize, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_GetSessionDesc(iface: *mut IDirectPlay4, lpData: *mut core::ffi::c_void, lpdwDataSize: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_GetSessionDesc(This, lpData, lpdwDataSize, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay2AImpl_Initialize(iface: *mut IDirectPlay2A, guid: *mut GUID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_Initialize!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), guid);
}

unsafe extern "system" fn IDirectPlay2Impl_Initialize(iface: *mut IDirectPlay2, guid: *mut GUID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_Initialize!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), guid);
}

unsafe extern "system" fn IDirectPlay3AImpl_Initialize(iface: *mut IDirectPlay3A, guid: *mut GUID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_Initialize!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), guid);
}

unsafe extern "system" fn IDirectPlay3Impl_Initialize(iface: *mut IDirectPlay3, guid: *mut GUID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_Initialize!(&raw mut (*This).IDirectPlay4_iface, guid);
}

unsafe extern "system" fn IDirectPlay4AImpl_Initialize(
    iface: *mut IDirectPlay4A,
    guid: *mut GUID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    WINE_TRACE!("(%p)->(%p): no-op\n", This, guid);
    return DPERR_ALREADYINITIALIZED;
}

unsafe extern "system" fn IDirectPlay4Impl_Initialize(iface: *mut IDirectPlay4, guid: *mut GUID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    // TRACE: (%p)->(%p): no-op
    let _ = guid;
    return DPERR_ALREADYINITIALIZED;
}

unsafe extern "C" fn DP_SecureOpen(
    This: *mut IDirectPlayImpl,
    lpsd: *const DPSESSIONDESC2,
    dwFlags: DWORD,
    lpSecurity: *const DPSECURITYDESC,
    lpCredentials: *const DPCREDENTIALS,
    bAnsi: BOOL,
) -> HRESULT {
    let mut spMessageHeader: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*lpsd).dwSize as usize != core::mem::size_of::<DPSESSIONDESC2>() as usize {
        return DPERR_INVALIDPARAMS;
    }

    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint
        == NO_PROVIDER as ::core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED;
    }

    EnterCriticalSection(&raw mut (*This).lock);
    if (*(*This).dp2).bConnectionOpen != 0 {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_ALREADYINITIALIZED;
    }
    LeaveCriticalSection(&raw mut (*This).lock);

    /* If we're enumerating, kill the thread */
    DP_KillEnumSessionThread(This);

    if (dwFlags & DPOPEN_CREATE) != 0 {
        /* Rightoo - this computer is the host and the local computer needs to be
           the name server so that others can join this session */
        NS_SetLocalComputerAsNameServer(lpsd, (*(*This).dp2).lpNameServerData);

        (*(*This).dp2).bHostInterface = TRUE as BOOL;

        hr = DP_SetSessionDesc(
            This,
            lpsd,
            0 as DWORD,
            TRUE as BOOL,
            bAnsi,
        );
        if hr < 0 {
            ERR!(
                "Unable to set session desc: %s\n",
                DPLAYX_HresultToString(hr)
            );
            return hr;
        }
    } else {
        let mut sessionDesc: *mut DPSESSIONDESC2 = core::ptr::null_mut::<DPSESSIONDESC2>();

        EnterCriticalSection(&raw mut (*This).lock);

        NS_ResetSessionEnumeration((*(*This).dp2).lpNameServerData);

        LeaveCriticalSection(&raw mut (*This).lock);

        loop {
            sessionDesc = NS_WalkSessions(
                (*(*This).dp2).lpNameServerData,
                &raw mut spMessageHeader,
                bAnsi,
            ) as *mut DPSESSIONDESC2;
            if sessionDesc.is_null() {
                return DPERR_NOSESSIONS;
            }
            if IsEqualGUID!(
                &raw const (*sessionDesc).guidInstance,
                &raw const (*lpsd).guidInstance,
            ) != false
            {
                break;
            }
        }

        /* No need to enter the critical section here as the messaging thread won't access the data
         * while bConnectionOpen is FALSE. */

        free((*(*This).dp2).lpSessionDesc as *mut core::ffi::c_void);
        (*(*This).dp2).lpSessionDesc =
            DP_DuplicateSessionDesc(sessionDesc, bAnsi, bAnsi) as LPDPSESSIONDESC2;
        if (*(*This).dp2).lpSessionDesc.is_null() {
            return DPERR_OUTOFMEMORY;
        }
    }

    /* Invoke the conditional callback for the service provider */
    if (*(*(*This).dp2).spData.lpCB).Open.is_some() {
        let mut data: DPSP_OPENDATA = tagDPSP_OPENDATA {
            bCreate: 0,
            lpSPMessageHeader: core::ptr::null_mut::<core::ffi::c_void>(),
            lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
            bReturnStatus: 0,
            dwOpenFlags: 0,
            dwSessionFlags: 0,
        };

        data.bCreate = ((dwFlags & DPOPEN_CREATE) != 0) as BOOL;
        data.lpSPMessageHeader = spMessageHeader as LPVOID;
        data.lpISP = (*(*This).dp2).spData.lpISP;
        data.bReturnStatus = ((dwFlags & (DPOPEN_RETURNSTATUS as DWORD)) != 0) as BOOL;
        data.dwOpenFlags = dwFlags;
        data.dwSessionFlags = (*(*(*This).dp2).lpSessionDesc).dwFlags;

        hr = Some(
            (*(*(*This).dp2).spData.lpCB)
                .Open
                .unwrap_unchecked(),
        )
        .unwrap_unchecked()(&raw mut data);
        if hr < 0 {
            ERR!(
                "Unable to open session: %s\n",
                DPLAYX_HresultToString(hr)
            );
            return hr;
        }
    }

    {
        /* Create the system group of which everything is a part of */
        let mut systemGroup: DPID = DPID_SYSTEM_GROUP as DPID;

        hr = DP_IF_CreateGroup(
            This,
            core::ptr::null_mut(),
            &raw mut systemGroup,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0 as DWORD,
            0 as DWORD,
            TRUE as BOOL,
        );
        if hr < 0 {
            if (*(*(*This).dp2).spData.lpCB).CloseEx.is_some() {
                let mut data_0: DPSP_CLOSEDATA = tagDPSP_CLOSEDATA {
                    lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
                };
                data_0.lpISP = (*(*This).dp2).spData.lpISP;
                Some(
                    (*(*(*This).dp2).spData.lpCB)
                        .CloseEx
                        .unwrap_unchecked(),
                )
                .unwrap_unchecked()(&raw mut data_0);
            }
            return hr;
        }
    }

    if (dwFlags & DPOPEN_JOIN) != 0 {
        let mut createFlags: DWORD =
            (DPLAYI_PLAYER_SYSPLAYER | DPLAYI_PLAYER_PLAYERLOCAL) as DWORD;
        let mut password: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        password = DP_DuplicateString(
            (*lpsd).__bindgen_anon_2.lpszPassword as *const core::ffi::c_void,
            FALSE as BOOL,
            bAnsi,
        ) as *mut WCHAR;
        if password.is_null() && !(*lpsd).__bindgen_anon_2.lpszPassword.is_null() {
            DP_IF_DestroyGroup(
                This,
                core::ptr::null_mut(),
                DPID_SYSTEM_GROUP as DPID,
                TRUE as BOOL,
            );
            if (*(*(*This).dp2).spData.lpCB).CloseEx.is_some() {
                let mut data_1: DPSP_CLOSEDATA = tagDPSP_CLOSEDATA {
                    lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
                };
                data_1.lpISP = (*(*This).dp2).spData.lpISP;
                Some(
                    (*(*(*This).dp2).spData.lpCB)
                        .CloseEx
                        .unwrap_unchecked(),
                )
                .unwrap_unchecked()(&raw mut data_1);
            }
            return DPERR_OUTOFMEMORY;
        }

        /* Create the server player for this interface. This way we can receive
         * messages for this session.
         */
        /* FIXME: I suppose that we should be setting an event for a receive
         *        type of thing. That way the messaging thread could know to wake
         *        up. DPlay would then trigger the hEvent for the player the
         *        message is directed to.
         */
        hr = DP_MSG_SendRequestPlayerId(This, createFlags, &raw mut (*(*This).dp2).systemPlayerId);
        if hr < 0 {
            ERR!(
                "Request for ID failed: %s\n",
                DPLAYX_HresultToString(hr)
            );
            free(password as *mut core::ffi::c_void);
            DP_IF_DestroyGroup(
                This,
                core::ptr::null_mut(),
                DPID_SYSTEM_GROUP as DPID,
                TRUE as BOOL,
            );
            if (*(*(*This).dp2).spData.lpCB).CloseEx.is_some() {
                let mut data_2: DPSP_CLOSEDATA = tagDPSP_CLOSEDATA {
                    lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
                };
                data_2.lpISP = (*(*This).dp2).spData.lpISP;
                Some(
                    (*(*(*This).dp2).spData.lpCB)
                        .CloseEx
                        .unwrap_unchecked(),
                )
                .unwrap_unchecked()(&raw mut data_2);
            }
            return hr;
        }

        /* No need to enter the critical section here as the messaging thread won't access the data
         * while bConnectionOpen is FALSE. */

        hr = DP_CreatePlayer(
            This,
            core::ptr::null_mut(),
            &raw mut (*(*This).dp2).systemPlayerId,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0 as DWORD,
            core::ptr::null_mut(),
            0 as DWORD,
            createFlags,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            bAnsi,
        );
        if hr < 0 {
            free(password as *mut core::ffi::c_void);
            DP_IF_DestroyGroup(
                This,
                core::ptr::null_mut(),
                DPID_SYSTEM_GROUP as DPID,
                TRUE as BOOL,
            );
            if (*(*(*This).dp2).spData.lpCB).CloseEx.is_some() {
                let mut data_3: DPSP_CLOSEDATA = tagDPSP_CLOSEDATA {
                    lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
                };
                data_3.lpISP = (*(*This).dp2).spData.lpISP;
                Some(
                    (*(*(*This).dp2).spData.lpCB)
                        .CloseEx
                        .unwrap_unchecked(),
                )
                .unwrap_unchecked()(&raw mut data_3);
            }
            return hr;
        }

        hr = DP_MSG_ForwardPlayerCreation(This, (*(*This).dp2).systemPlayerId, password);
        free(password as *mut core::ffi::c_void);
        if hr < 0 {
            DP_DeletePlayer(This, (*(*This).dp2).systemPlayerId);
            DP_IF_DestroyGroup(
                This,
                core::ptr::null_mut(),
                DPID_SYSTEM_GROUP as DPID,
                TRUE as BOOL,
            );
            if (*(*(*This).dp2).spData.lpCB).CloseEx.is_some() {
                let mut data_4: DPSP_CLOSEDATA = tagDPSP_CLOSEDATA {
                    lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
                };
                data_4.lpISP = (*(*This).dp2).spData.lpISP;
                Some(
                    (*(*(*This).dp2).spData.lpCB)
                        .CloseEx
                        .unwrap_unchecked(),
                )
                .unwrap_unchecked()(&raw mut data_4);
            }
            return hr;
        }
    } else if (dwFlags & DPOPEN_CREATE) != 0 {
        let mut createFlags_0: DWORD =
            (DPLAYI_PLAYER_APPSERVER | DPLAYI_PLAYER_PLAYERLOCAL) as DWORD;

        (*(*This).dp2).systemPlayerId = DP_NextObjectId();

        hr = DP_CreatePlayer(
            This,
            core::ptr::null_mut(),
            &raw mut (*(*This).dp2).systemPlayerId,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0 as DWORD,
            core::ptr::null_mut(),
            0 as DWORD,
            createFlags_0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            bAnsi,
        );
        if hr < 0 {
            DP_IF_DestroyGroup(
                This,
                core::ptr::null_mut(),
                DPID_SYSTEM_GROUP as DPID,
                TRUE as BOOL,
            );
            if (*(*(*This).dp2).spData.lpCB).CloseEx.is_some() {
                let mut data_5: DPSP_CLOSEDATA = tagDPSP_CLOSEDATA {
                    lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
                };
                data_5.lpISP = (*(*This).dp2).spData.lpISP;
                Some(
                    (*(*(*This).dp2).spData.lpCB)
                        .CloseEx
                        .unwrap_unchecked(),
                )
                .unwrap_unchecked()(&raw mut data_5);
            }
            return hr;
        }
    }

    EnterCriticalSection(&raw mut (*This).lock);

    (*(*This).dp2).bConnectionOpen = TRUE as BOOL;

    LeaveCriticalSection(&raw mut (*This).lock);

    return DP_OK;
}
unsafe extern "system" fn IDirectPlay2AImpl_Open(iface: *mut IDirectPlay2A, sdesc: *mut DPSESSIONDESC2, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_Open!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), sdesc, flags);
}

unsafe extern "system" fn IDirectPlay2Impl_Open(iface: *mut IDirectPlay2, sdesc: *mut DPSESSIONDESC2, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_Open!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), sdesc, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_Open(iface: *mut IDirectPlay3A, sdesc: *mut DPSESSIONDESC2, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_Open!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), sdesc, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_Open(iface: *mut IDirectPlay3, sdesc: *mut DPSESSIONDESC2, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_Open!(&raw mut (*This).IDirectPlay4_iface, sdesc, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_Open(iface: *mut IDirectPlay4A, sdesc: *mut DPSESSIONDESC2, flags: DWORD) -> HRESULT {
    return IDirectPlayX_SecureOpen!(iface, sdesc, flags, core::ptr::null_mut(), core::ptr::null_mut());
}

unsafe extern "system" fn IDirectPlay4Impl_Open(
    iface: *mut IDirectPlay4,
    sdesc: *mut DPSESSIONDESC2,
    flags: DWORD,
) -> HRESULT {
    return IDirectPlayX_SecureOpen!(
        iface,
        sdesc,
        flags,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
}

unsafe extern "C" fn DP_IF_Receive(This: *mut IDirectPlayImpl, lpidFrom: *mut DPID, lpidTo: *mut DPID, dwFlags: DWORD, lpData: *mut ::core::ffi::c_void, lpdwDataSize: *mut DWORD, bAnsi: BOOL) -> HRESULT {
    let mut lpMsg: LPDPMSG = ::core::ptr::null_mut::<DPMSG>();
    let mut msgSize: DWORD = 0;
    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint == NO_PROVIDER as ::core::ffi::c_uint {
        return DPERR_UNINITIALIZED;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    lpMsg = (*(*This).dp2).receiveMsgs.lpQHFirst as LPDPMSG;
    while !lpMsg.is_null() {
        if !((dwFlags & DPRECEIVE_TOPLAYER) != 0 && (*lpMsg).toId != *lpidTo) {
            if !((dwFlags & DPRECEIVE_FROMPLAYER) != 0 && (*lpMsg).fromId != *lpidFrom) {
                break;
            }
        }
        lpMsg = (*lpMsg).msgs.lpQNext as LPDPMSG;
    }
    if lpMsg.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_NOMESSAGES;
    }
    msgSize = (*lpMsg).copyMessage.unwrap_unchecked()(
        ::core::ptr::null_mut::<DPMSG_GENERIC>(),
        (*lpMsg).msg,
        (*lpMsg).genericSize,
        bAnsi,
    );
    if *lpdwDataSize < msgSize || lpData.is_null() {
        *lpdwDataSize = msgSize;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_BUFFERTOOSMALL;
    }
    *lpidFrom = (*lpMsg).fromId;
    *lpidTo = (*lpMsg).toId;
    *lpdwDataSize = msgSize;
    (*lpMsg).copyMessage.unwrap_unchecked()(
        lpData as *mut DPMSG_GENERIC,
        (*lpMsg).msg,
        (*lpMsg).genericSize,
        bAnsi,
    );
    if (dwFlags & DPRECEIVE_PEEK) == 0 {
        loop {
            if !(*lpMsg).msgs.lpQNext.is_null() {
                (*(*lpMsg).msgs.lpQNext).msgs.lpQPrev = (*lpMsg).msgs.lpQPrev;
            } else {
                (*(*This).dp2).receiveMsgs.lpQHLast = (*lpMsg).msgs.lpQPrev;
            }
            *(*lpMsg).msgs.lpQPrev = (*lpMsg).msgs.lpQNext;
            if (0) == 0 {
                break;
            }
        }
        free((*lpMsg).msg as *mut ::core::ffi::c_void);
        free(lpMsg as *mut ::core::ffi::c_void);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_Receive(
    iface: *mut IDirectPlay2A,
    from: *mut DPID,
    to: *mut DPID,
    flags: DWORD,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_Receive!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        from,
        to,
        flags,
        data,
        size,
    );
}

unsafe extern "system" fn IDirectPlay2Impl_Receive(iface: *mut IDirectPlay2, from: *mut DPID, to: *mut DPID, flags: DWORD, data: LPVOID, size: LPDWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_Receive!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), from, to, flags, data, size);
}

unsafe extern "system" fn IDirectPlay3AImpl_Receive(iface: *mut IDirectPlay3A, from: *mut DPID, to: *mut DPID, flags: DWORD, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_Receive!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), from, to, flags, data, size);
}

unsafe extern "system" fn IDirectPlay3Impl_Receive(iface: *mut IDirectPlay3, from: *mut DPID, to: *mut DPID, flags: DWORD, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_Receive!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), from, to, flags, data, size);
}

unsafe extern "system" fn IDirectPlay4AImpl_Receive(
    iface: *mut IDirectPlay4A,
    lpidFrom: *mut DPID,
    lpidTo: *mut DPID,
    dwFlags: DWORD,
    lpData: *mut core::ffi::c_void,
    lpdwDataSize: *mut DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_Receive(This, lpidFrom, lpidTo, dwFlags, lpData, lpdwDataSize, (TRUE) as BOOL);
}
unsafe extern "system" fn IDirectPlay4Impl_Receive(
    iface: *mut IDirectPlay4,
    lpidFrom: *mut DPID,
    lpidTo: *mut DPID,
    dwFlags: DWORD,
    lpData: *mut core::ffi::c_void,
    lpdwDataSize: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_Receive(This, lpidFrom, lpidTo, dwFlags, lpData, lpdwDataSize, (FALSE) as BOOL);
}

unsafe extern "system" fn IDirectPlay2AImpl_Send(iface: *mut IDirectPlay2A, from: DPID, to: DPID, flags: DWORD, data: *mut core::ffi::c_void, size: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_Send!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), from, to, flags, data, size);
}

unsafe extern "system" fn IDirectPlay2Impl_Send(iface: *mut IDirectPlay2, from: DPID, to: DPID, flags: DWORD, data: *mut core::ffi::c_void, size: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_Send!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), from, to, flags, data, size);
}

unsafe extern "system" fn IDirectPlay3AImpl_Send(
    iface: *mut IDirectPlay3A,
    from: DPID,
    to: DPID,
    flags: DWORD,
    data: *mut core::ffi::c_void,
    size: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_Send!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        from,
        to,
        flags,
        data,
        size,
    );
}

unsafe extern "system" fn IDirectPlay3Impl_Send(iface: *mut IDirectPlay3, from: DPID, to: DPID, flags: DWORD, data: *mut core::ffi::c_void, size: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_Send!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), from, to, flags, data, size);
}

unsafe extern "system" fn IDirectPlay4AImpl_Send( iface: *mut IDirectPlay4A, from: DPID, to: DPID, flags: DWORD, data: *mut core::ffi::c_void, size: DWORD, ) -> HRESULT { return IDirectPlayX_SendEx!( iface, from, to, flags, data, size, 0, 0, core::ptr::null_mut(), core::ptr::null_mut(), ); }
unsafe extern "system" fn IDirectPlay4Impl_Send(
    iface: *mut IDirectPlay4,
    from: DPID,
    to: DPID,
    flags: DWORD,
    data: *mut core::ffi::c_void,
    size: DWORD,
) -> HRESULT {
    return IDirectPlayX_SendEx!(
        iface,
        from,
        to,
        flags,
        data,
        size,
        0,
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
}

unsafe extern "system" fn IDirectPlay2AImpl_SetGroupData(iface: *mut IDirectPlay2A, group: DPID, data: LPVOID, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_SetGroupData!(&raw mut (*This).IDirectPlay4A_iface, group, data, size, flags);
}

unsafe extern "system" fn IDirectPlay2Impl_SetGroupData(iface: *mut IDirectPlay2, group: DPID, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_SetGroupData!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_SetGroupData(iface: *mut IDirectPlay3A, group: DPID, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_SetGroupData!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_SetGroupData(iface: *mut IDirectPlay3, group: DPID, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_SetGroupData!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, data, size, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_SetGroupData(
    iface: *mut IDirectPlay4A,
    group: DPID,
    data: *mut core::ffi::c_void,
    size: DWORD,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_SetGroupData!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        group,
        data,
        size,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay4Impl_SetGroupData(
    iface: *mut IDirectPlay4,
    group: DPID,
    data: *mut core::ffi::c_void,
    size: DWORD,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut gdata: lpGroupData = core::ptr::null_mut();

    TRACE!(
        "(%p)->(0x%08lx,%p,0x%08lx,0x%08lx)\n",
        This,
        group,
        data,
        size,
        flags
    );

    /* Parameter check */
    if data.is_null() && size != 0 {
        return DPERR_INVALIDPARAMS;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    /* Find the pointer to the data for this player */
    gdata = DP_FindAnyGroup(This, group);
    if gdata.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDOBJECT;
    }

    if flags & DPSET_LOCAL == 0 {
        /* FIXME: If this is a remote update need to allow it but not
         *        send a message.
         */
    }

    DP_SetGroupData(gdata, flags, data as LPVOID, size);

    /* FIXME: Only send a message if this group is local to the session otherwise
     * it will have been rejected above
     */
    if flags & DPSET_LOCAL == 0 {
        FIXME!("Send msg?\n");
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK;
}

unsafe extern "C" fn DP_IF_SetGroupName(
    This: *mut IDirectPlayImpl,
    idGroup: DPID,
    lpGroupName: *mut DPNAME,
    dwFlags: DWORD,
    bAnsi: BOOL,
) -> HRESULT {
    let mut lpGData: lpGroupData = core::ptr::null_mut::<GroupData>();
    let mut nameA: *mut DPNAME = core::ptr::null_mut::<DPNAME>();
    let mut name: *mut DPNAME = core::ptr::null_mut::<DPNAME>();
    WINE_TRACE!("(%p)->(0x%08lx,%p,0x%08lx,%u)\n", This, idGroup, lpGroupName, dwFlags, bAnsi);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    lpGData = DP_FindAnyGroup(This, idGroup);
    if lpGData.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDGROUP;
    }
    name = DP_DuplicateName(lpGroupName, (FALSE) as BOOL, bAnsi);
    if name.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_OUTOFMEMORY;
    }
    nameA = DP_DuplicateName(lpGroupName, (TRUE) as BOOL, bAnsi);
    if nameA.is_null() {
        free(name as *mut ::core::ffi::c_void);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_OUTOFMEMORY;
    }
    (*lpGData).name = name;
    (*lpGData).nameA = nameA;
    WINE_FIXME!("Message not sent and dwFlags ignored\n");
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_SetGroupName(
    iface: *mut IDirectPlay2A,
    group: DPID,
    name: *mut DPNAME,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_SetGroupName!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        group,
        name,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay2Impl_SetGroupName(iface: *mut IDirectPlay2, group: DPID, name: *mut DPNAME, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_SetGroupName!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, name, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_SetGroupName(iface: *mut IDirectPlay3A, group: DPID, name: *mut DPNAME, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_SetGroupName!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group, name, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_SetGroupName(
    iface: *mut IDirectPlay3,
    group: DPID,
    name: *mut DPNAME,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_SetGroupName!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        group,
        name,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_SetGroupName(iface: *mut IDirectPlay4A, idGroup: DPID, lpGroupName: *mut DPNAME, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_SetGroupName(This, idGroup, lpGroupName, dwFlags, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_SetGroupName(iface: *mut IDirectPlay4, idGroup: DPID, lpGroupName: *mut DPNAME, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_SetGroupName(This, idGroup, lpGroupName, dwFlags, (FALSE) as BOOL);
}

unsafe extern "system" fn IDirectPlay2AImpl_SetPlayerData(iface: *mut IDirectPlay2A, player: DPID, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_SetPlayerData!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, data, size, flags);
}

unsafe extern "system" fn IDirectPlay2Impl_SetPlayerData(iface: *mut IDirectPlay2, player: DPID, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_SetPlayerData!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_SetPlayerData(iface: *mut IDirectPlay3A, player: DPID, data: *mut ::core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_SetPlayerData!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_SetPlayerData(
    mut iface: *mut IDirectPlay3,
    mut player: DPID,
    mut data: *mut core::ffi::c_void,
    mut size: DWORD,
    mut flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_SetPlayerData!(
        &raw mut (*This).IDirectPlay4_iface,
        player,
        data,
        size,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_SetPlayerData(iface: *mut IDirectPlay4A, player: DPID, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_SetPlayerData!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, data, size, flags);
}

unsafe extern "system" fn IDirectPlay4Impl_SetPlayerData(
    iface: *mut IDirectPlay4,
    player: DPID,
    data: LPVOID,
    size: DWORD,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut plist: lpPlayerList = core::ptr::null_mut();

    if (*(*This).dp2).connectionInitialized == NO_PROVIDER {
        return DPERR_UNINITIALIZED;
    }

    /* Parameter check */
    if data.is_null() && size != 0 {
        return DPERR_INVALIDPARAMS;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    /* Find the pointer to the data for this player */
    plist = DP_FindPlayer(This, player);
    if plist.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDPLAYER;
    }

    if (flags & DPSET_LOCAL) == 0 {
        /* FIXME: If this is a remote update need to allow it but not
         *        send a message.
         */
    }

    DP_SetPlayerData((*plist).lpPData, flags, data, size);

    if (flags & DPSET_LOCAL) == 0 {
        FIXME!("Send msg?\n");
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK;
}

unsafe extern "C" fn DP_IF_SetPlayerName(
    This: *mut IDirectPlayImpl,
    idPlayer: DPID,
    lpPlayerName: *mut DPNAME,
    dwFlags: DWORD,
    bAnsi: BOOL,
) -> HRESULT {
    let mut lpPList: lpPlayerList = core::ptr::null_mut();
    let mut nameA: *mut DPNAME = core::ptr::null_mut();
    let mut name: *mut DPNAME = core::ptr::null_mut();

    // TRACE/FIXME debug-channel logging from the anchor is omitted: the C source
    // carries no visible logging macros at these points (blank lines only).

    if (*(*This).dp2).connectionInitialized == NO_PROVIDER {
        return DPERR_UNINITIALIZED;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    lpPList = DP_FindPlayer(This, idPlayer);
    if lpPList.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDGROUP;
    }

    name = DP_DuplicateName(lpPlayerName, (FALSE) as BOOL, bAnsi);
    if name.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_OUTOFMEMORY;
    }

    nameA = DP_DuplicateName(lpPlayerName, (TRUE) as BOOL, bAnsi);
    if nameA.is_null() {
        free(name as *mut core::ffi::c_void);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_OUTOFMEMORY;
    }

    (*(*lpPList).lpPData).name = name;
    (*(*lpPList).lpPData).nameA = nameA;

    // Should send a DPMSG_SETPLAYERORGROUPNAME message
    // FIXME: Message not sent and dwFlags ignored

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK;
}

unsafe extern "system" fn IDirectPlay2AImpl_SetPlayerName(iface: *mut IDirectPlay2A, player: DPID, name: *mut DPNAME, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_SetPlayerName!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, name, flags);
}
unsafe extern "system" fn IDirectPlay2Impl_SetPlayerName(iface: *mut IDirectPlay2, player: DPID, name: *mut DPNAME, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_SetPlayerName!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, name, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_SetPlayerName(iface: *mut IDirectPlay3A, player: DPID, name: *mut DPNAME, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_SetPlayerName!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, name, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_SetPlayerName(iface: *mut IDirectPlay3, player: DPID, name: *mut DPNAME, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_SetPlayerName!(&raw mut (*This).IDirectPlay4_iface, player, name, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_SetPlayerName(iface: *mut IDirectPlay4A, idPlayer: DPID, lpPlayerName: *mut DPNAME, dwFlags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_SetPlayerName(This, idPlayer, lpPlayerName, dwFlags, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_SetPlayerName(
    iface: *mut IDirectPlay4,
    idPlayer: DPID,
    lpPlayerName: *mut DPNAME,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_SetPlayerName(This, idPlayer, lpPlayerName, dwFlags, (FALSE) as BOOL);
}

unsafe extern "C" fn DP_SetSessionDesc(
    mut This: *mut IDirectPlayImpl,
    mut lpSessDesc: *const DPSESSIONDESC2,
    mut dwFlags: DWORD,
    mut bInitial: BOOL,
    mut bAnsi: BOOL,
) -> HRESULT {
    let mut lpTempSessDesc: LPDPSESSIONDESC2 = core::ptr::null_mut();
    TRACE!("(%p)->(%p,0x%08lx,%u,%u)\n", This, lpSessDesc, dwFlags, bInitial, bAnsi);
    if (*(*This).dp2).connectionInitialized == NO_PROVIDER {
        return DPERR_UNINITIALIZED;
    }
    if dwFlags != 0 {
        return DPERR_INVALIDPARAMS;
    }
    /* Only the host is allowed to update the session desc */
    if (*(*This).dp2).bHostInterface == 0 {
        return DPERR_ACCESSDENIED;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    lpTempSessDesc = DP_DuplicateSessionDesc(lpSessDesc, bAnsi, bAnsi) as LPDPSESSIONDESC2;
    if lpTempSessDesc.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_OUTOFMEMORY;
    }
    /* Free the old */
    free((*(*This).dp2).lpSessionDesc as *mut core::ffi::c_void);
    (*(*This).dp2).lpSessionDesc = lpTempSessDesc;
    /* If this is an external invocation of the interface, we should be
     * letting everyone know that things have changed. Otherwise this is
     * just an initialization and it doesn't need to be propagated.
     */
    if bInitial == 0 {
        FIXME!("Need to send a DPMSG_SETSESSIONDESC msg to everyone\n");
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    return DP_OK;
}
unsafe extern "system" fn IDirectPlay2AImpl_SetSessionDesc(iface: *mut IDirectPlay2A, sdesc: *mut DPSESSIONDESC2, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay2A(iface);
    return IDirectPlayX_SetSessionDesc!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), sdesc, flags);
}

unsafe extern "system" fn IDirectPlay2Impl_SetSessionDesc(iface: *mut IDirectPlay2, sdesc: *mut DPSESSIONDESC2, flags: DWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay2(iface);
    return IDirectPlayX_SetSessionDesc!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), sdesc, flags);
}

unsafe extern "system" fn IDirectPlay3AImpl_SetSessionDesc(iface: *mut IDirectPlay3A, sdesc: *mut DPSESSIONDESC2, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_SetSessionDesc!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), sdesc, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_SetSessionDesc(iface: *mut IDirectPlay3, sdesc: *mut DPSESSIONDESC2, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_SetSessionDesc!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), sdesc, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_SetSessionDesc(
    iface: *mut IDirectPlay4A,
    lpSessDesc: *mut DPSESSIONDESC2,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_SetSessionDesc(This, lpSessDesc, dwFlags, (FALSE) as BOOL, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_SetSessionDesc(
    iface: *mut IDirectPlay4,
    lpSessDesc: *mut DPSESSIONDESC2,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_SetSessionDesc(This, lpSessDesc, dwFlags, (FALSE) as BOOL, (TRUE) as BOOL);
}

unsafe extern "C" fn DP_CopySessionDesc(
    lpSessionDest: LPDPSESSIONDESC2,
    lpSessionSrc: LPCDPSESSIONDESC2,
    dstAnsi: BOOL,
    srcAnsi: BOOL,
) -> DWORD {
    let mut offset: DWORD = core::mem::size_of::<DPSESSIONDESC2>() as DWORD;

    if !lpSessionDest.is_null() {
        CopyMemory!(
            lpSessionDest as *mut core::ffi::c_void,
            lpSessionSrc as *const core::ffi::c_void,
            core::mem::size_of::<DPSESSIONDESC2>() as size_t,
        );
    }

    offset = offset.wrapping_add(DP_CopyString(
        &raw mut (*lpSessionDest).__bindgen_anon_1.lpszSessionNameA,
        (*lpSessionSrc).__bindgen_anon_1.lpszSessionNameA as *const core::ffi::c_void,
        dstAnsi,
        srcAnsi,
        lpSessionDest as *mut core::ffi::c_void,
        offset,
    ));
    offset = offset.wrapping_add(DP_CopyString(
        &raw mut (*lpSessionDest).__bindgen_anon_2.lpszPasswordA,
        (*lpSessionSrc).__bindgen_anon_2.lpszPasswordA as *const core::ffi::c_void,
        dstAnsi,
        srcAnsi,
        lpSessionDest as *mut core::ffi::c_void,
        offset,
    ));

    return offset;
}
#[no_mangle]
pub unsafe extern "C" fn DP_DuplicateSessionDesc(src: *const DPSESSIONDESC2, dstAnsi: BOOL, srcAnsi: BOOL) -> *mut DPSESSIONDESC2 {
    let mut dst: *mut DPSESSIONDESC2 = core::ptr::null_mut();
    let mut size: DWORD = 0;

    size = DP_CopySessionDesc(
        core::ptr::null_mut(),
        src as LPCDPSESSIONDESC2,
        dstAnsi,
        srcAnsi,
    );

    dst = malloc(size as usize) as *mut DPSESSIONDESC2;
    if dst.is_null() {
        return core::ptr::null_mut();
    }

    DP_CopySessionDesc(
        dst as LPDPSESSIONDESC2,
        src as LPCDPSESSIONDESC2,
        dstAnsi,
        srcAnsi,
    );

    return dst;
}

unsafe extern "system" fn IDirectPlay3AImpl_AddGroupToGroup(iface: *mut IDirectPlay3A, parent: DPID, group: DPID) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_AddGroupToGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), parent, group);
}

unsafe extern "system" fn IDirectPlay3Impl_AddGroupToGroup(iface: *mut IDirectPlay3, parent: DPID, group: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_AddGroupToGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), parent, group);
}

unsafe extern "system" fn IDirectPlay4AImpl_AddGroupToGroup(iface: *mut IDirectPlay4A, parent: DPID, group: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_AddGroupToGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), parent, group);
}

unsafe extern "system" fn IDirectPlay4Impl_AddGroupToGroup(
    iface: *mut IDirectPlay4,
    parent: DPID,
    group: DPID,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut gdata: lpGroupData = core::ptr::null_mut();
    let mut glist: lpGroupList = core::ptr::null_mut();

    if (*(*This).dp2).connectionInitialized == NO_PROVIDER {
        return DPERR_UNINITIALIZED;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if DP_FindAnyGroup(This, parent).is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDGROUP;
    }

    gdata = DP_FindAnyGroup(This, group);
    if gdata.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDGROUP;
    }

    /* Create a player list (ie "shortcut" ) */
    glist = calloc(
        1,
        (core::mem::size_of::<GroupList>() as size_t) as _,
    ) as lpGroupList;
    if glist.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_CANTADDPLAYER;
    }

    /* Add the shortcut */
    (*gdata).uRef = (*gdata).uRef.wrapping_add(1);
    (*glist).lpGData = gdata;

    /* Add the player to the list of players for this group */
    loop {
        (*glist).groups.lpQNext = core::ptr::null_mut();
        (*glist).groups.lpQPrev = (*gdata).groups.lpQHLast;
        *(*gdata).groups.lpQHLast = glist as *mut GroupList;
        (*gdata).groups.lpQHLast = core::ptr::addr_of_mut!((*glist).groups.lpQNext);
        if (0) == 0 {
            break;
        }
    }

    /* Send a ADDGROUPTOGROUP message */

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK;
}

unsafe extern "C" fn DP_IF_CreateGroupInGroup(
    mut This: *mut IDirectPlayImpl,
    mut lpMsgHdr: *mut ::core::ffi::c_void,
    mut idParentGroup: DPID,
    mut lpidGroup: *mut DPID,
    mut lpGroupName: *mut DPNAME,
    mut lpData: *mut ::core::ffi::c_void,
    mut dwDataSize: DWORD,
    mut dwFlags: DWORD,
    mut bAnsi: BOOL,
) -> HRESULT {
    let mut hr: HRESULT;

    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint
        == NO_PROVIDER as ::core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED as HRESULT;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    hr = DP_CreateGroup(
        This,
        lpMsgHdr,
        lpidGroup,
        lpGroupName,
        lpData,
        dwDataSize,
        dwFlags,
        idParentGroup,
        bAnsi,
    );

    if hr < (0 as HRESULT) {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return hr;
    }

    /* Inform all other peers of the creation of a new group. If there are
     * no peers keep this quiet.
     */
    if !(*(*This).dp2).lpSessionDesc.is_null()
        && ((*(*(*This).dp2).lpSessionDesc).dwFlags & (DPSESSION_MULTICASTSERVER as DWORD)) != 0
    {
        let mut msg: DPMSG_CREATEPLAYERORGROUP = core::mem::zeroed();

        msg.dwType = DPSYS_CREATEPLAYERORGROUP as DWORD;
        msg.dwPlayerType = DPPLAYERTYPE_GROUP as DWORD;
        msg.dpId = *lpidGroup;
        msg.dwCurrentPlayers = idParentGroup as DWORD; /* FIXME: Incorrect? */
        msg.lpData = lpData as LPVOID;
        msg.dwDataSize = dwDataSize;
        msg.dpnName = *lpGroupName;

        /* FIXME: Correct to just use send effectively? */
        /* FIXME: Should size include data w/ message or just message "header" */
        /* FIXME: Check return code */
        IDirectPlayX_SendEx!(
            core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
            DPID_SERVERPLAYER as DPID,
            DPID_ALLPLAYERS as DPID,
            0 as DWORD,
            core::ptr::addr_of_mut!(msg) as LPVOID,
            ::core::mem::size_of::<DPMSG_CREATEPLAYERORGROUP>() as DWORD,
            0 as DWORD,
            0 as DWORD,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ::core::ptr::null_mut::<DWORD>(),
        );
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK as HRESULT;
}

unsafe extern "system" fn IDirectPlay3AImpl_CreateGroupInGroup(iface: *mut IDirectPlay3A, parent: DPID, group: *mut DPID, name: *mut DPNAME, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_CreateGroupInGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), parent, group, name, data, size, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_CreateGroupInGroup(iface: *mut IDirectPlay3, parent: DPID, group: *mut DPID, name: *mut DPNAME, data: *mut core::ffi::c_void, size: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_CreateGroupInGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), parent, group, name, data, size, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_CreateGroupInGroup(
    iface: *mut IDirectPlay4A,
    idParentGroup: DPID,
    lpidGroup: *mut DPID,
    lpGroupName: *mut DPNAME,
    lpData: *mut ::core::ffi::c_void,
    dwDataSize: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);

    *lpidGroup = DPID_UNKNOWN as DPID;

    return DP_IF_CreateGroupInGroup(
        This,
        core::ptr::null_mut(),
        idParentGroup,
        lpidGroup,
        lpGroupName,
        lpData,
        dwDataSize,
        dwFlags,
        TRUE as BOOL,
    );
}

unsafe extern "system" fn IDirectPlay4Impl_CreateGroupInGroup(
    iface: *mut IDirectPlay4,
    idParentGroup: DPID,
    lpidGroup: *mut DPID,
    lpGroupName: *mut DPNAME,
    lpData: *mut core::ffi::c_void,
    dwDataSize: DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);

    *lpidGroup = DPID_UNKNOWN;

    return DP_IF_CreateGroupInGroup(
        This,
        core::ptr::null_mut(),
        idParentGroup,
        lpidGroup,
        lpGroupName,
        lpData,
        dwDataSize,
        dwFlags,
        (FALSE) as BOOL,
    );
}

unsafe extern "system" fn IDirectPlay3AImpl_DeleteGroupFromGroup(iface: *mut IDirectPlay3A, parent: DPID, group: DPID) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_DeleteGroupFromGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), parent, group);
}

unsafe extern "system" fn IDirectPlay3Impl_DeleteGroupFromGroup(
    iface: *mut IDirectPlay3,
    parent: DPID,
    group: DPID,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_DeleteGroupFromGroup!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        parent,
        group,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_DeleteGroupFromGroup(iface: *mut IDirectPlay4A, parent: DPID, group: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_DeleteGroupFromGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), parent, group);
}
unsafe extern "system" fn IDirectPlay4Impl_DeleteGroupFromGroup(
    mut iface: *mut IDirectPlay4,
    mut parent: DPID,
    mut group: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut glist: lpGroupList = ::core::ptr::null_mut::<GroupList>();
    let mut parentdata: lpGroupData = ::core::ptr::null_mut::<GroupData>();
    WINE_TRACE!("(%p)->(0x%08lx,0x%08lx)\n", This, parent, group);

    EnterCriticalSection(&raw mut (*This).lock);

    parentdata = DP_FindAnyGroup(This, parent);
    if parentdata.is_null() {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_INVALIDGROUP;
    }

    // Remove the group from the parent group queue (do { ... } while(0) expansion)
    loop {
        loop {
            glist = (*parentdata).groups.lpQHFirst as lpGroupList;
            while !glist.is_null() {
                if (*(*glist).lpGData).dpid == group {
                    break;
                }
                glist = (*glist).groups.lpQNext as lpGroupList;
                if glist == (*parentdata).groups.lpQHFirst {
                    glist = ::core::ptr::null_mut::<GroupList>();
                    break;
                }
            }
            if (0) == 0 {
                break;
            }
        }
        if !glist.is_null() {
            loop {
                if !(*glist).groups.lpQNext.is_null() {
                    (*(*glist).groups.lpQNext).groups.lpQPrev = (*glist).groups.lpQPrev;
                } else {
                    (*parentdata).groups.lpQHLast = (*glist).groups.lpQPrev;
                }
                *(*glist).groups.lpQPrev = (*glist).groups.lpQNext;
                if (0) == 0 {
                    break;
                }
            }
        }
        if (0) == 0 {
            break;
        }
    }

    if glist.is_null() {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_INVALIDGROUP;
    }

    // Decrement the ref count
    (*(*glist).lpGData).uRef = (*(*glist).lpGData).uRef.wrapping_sub(1);

    // Free up the list item
    free(glist as *mut ::core::ffi::c_void);

    // Should send a DELETEGROUPFROMGROUP message
    WINE_FIXME!("message not sent\n");

    LeaveCriticalSection(&raw mut (*This).lock);

    return DP_OK;
}

unsafe extern "C" fn DP_BuildSPCompoundAddr(
    lpcSpGuid: LPGUID,
    lplpAddrBuf: *mut LPVOID,
    lpdwBufSize: LPDWORD,
) -> BOOL {
    let mut dpCompoundAddress: DPCOMPOUNDADDRESSELEMENT = core::mem::zeroed();
    let mut hr: HRESULT;

    dpCompoundAddress.dwDataSize = core::mem::size_of::<GUID>() as DWORD;
    dpCompoundAddress.guidDataType = DPAID_ServiceProvider;
    dpCompoundAddress.lpData = lpcSpGuid as LPVOID;

    *lplpAddrBuf = core::ptr::null_mut();
    *lpdwBufSize = 0;

    hr = DPL_CreateCompoundAddress(
        core::ptr::addr_of_mut!(dpCompoundAddress) as LPCDPCOMPOUNDADDRESSELEMENT,
        1,
        *lplpAddrBuf,
        lpdwBufSize,
        (TRUE) as BOOL,
    );

    if hr != DPERR_BUFFERTOOSMALL {
        ERR!("can't get buffer size: %s\n", DPLAYX_HresultToString(hr));
        return (FALSE) as BOOL;
    }

    /* Now allocate the buffer */
    *lplpAddrBuf = calloc(1, (*lpdwBufSize as usize) as _) as LPVOID;

    hr = DPL_CreateCompoundAddress(
        core::ptr::addr_of_mut!(dpCompoundAddress) as LPCDPCOMPOUNDADDRESSELEMENT,
        1,
        *lplpAddrBuf,
        lpdwBufSize,
        (TRUE) as BOOL,
    );
    if hr < 0 {
        ERR!("can't create address: %s\n", DPLAYX_HresultToString(hr));
        free(*lplpAddrBuf);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "system" fn IDirectPlay3AImpl_EnumConnections(iface: *mut IDirectPlay3A, application: *const GUID, enumcb: LPDPENUMCONNECTIONSCALLBACK, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_EnumConnections!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), application, enumcb, context, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_EnumConnections(
    iface: *mut IDirectPlay3,
    application: *const GUID,
    enumcb: LPDPENUMCONNECTIONSCALLBACK,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_EnumConnections!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        application,
        enumcb,
        context,
        flags,
    );
}

unsafe extern "C" fn DP_GetRegString(
    mut key: HKEY,
    mut name: *const ::core::ffi::c_void,
    mut defaultValue: *const ::core::ffi::c_char,
    mut outValue: *mut *mut ::core::ffi::c_void,
    mut ansi: BOOL,
) -> BOOL {
    let mut size: DWORD = 0;
    let mut status: LSTATUS;
    let mut value: *mut ::core::ffi::c_void;

    if ansi != 0 {
        status = RegGetValueA(
            key,
            core::ptr::null::<CHAR>(),
            name as LPCSTR,
            RRF_RT_REG_SZ as DWORD,
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(size),
        );
    } else {
        status = RegGetValueW(
            key,
            core::ptr::null::<WCHAR>(),
            name as LPCWSTR,
            RRF_RT_REG_SZ as DWORD,
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(size),
        );
    }

    if status == (ERROR_SUCCESS as LSTATUS) {
        value = malloc(size as size_t);
        if value.is_null() {
            return (FALSE) as BOOL;
        }

        if ansi != 0 {
            status = RegGetValueA(
                key,
                core::ptr::null::<CHAR>(),
                name as LPCSTR,
                RRF_RT_REG_SZ as DWORD,
                core::ptr::null_mut::<DWORD>(),
                value as PVOID,
                core::ptr::addr_of_mut!(size),
            );
        } else {
            status = RegGetValueW(
                key,
                core::ptr::null::<WCHAR>(),
                name as LPCWSTR,
                RRF_RT_REG_SZ as DWORD,
                core::ptr::null_mut::<DWORD>(),
                value as PVOID,
                core::ptr::addr_of_mut!(size),
            );
        }

        if status == (ERROR_SUCCESS as LSTATUS) {
            *outValue = value;
            return (TRUE) as BOOL;
        }

        free(value);
    }

    value = DP_DuplicateString(
        defaultValue as *const ::core::ffi::c_void,
        ansi,
        (TRUE) as BOOL,
    );
    if value.is_null() {
        return (FALSE) as BOOL;
    }

    *outValue = value;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn DP_GetRegStringW(key: HKEY, name: *const WCHAR, defaultValue: *const ::core::ffi::c_char, outValue: *mut *mut WCHAR) -> BOOL {
    return DP_GetRegString(key, name as *const ::core::ffi::c_void, defaultValue, outValue as *mut *mut ::core::ffi::c_void, (FALSE) as BOOL);
}

unsafe extern "C" fn DP_GetRegStringA(
    key: HKEY,
    name: *const core::ffi::c_char,
    defaultValue: *const core::ffi::c_char,
    outValue: *mut *mut core::ffi::c_char,
) -> BOOL {
    return DP_GetRegString(
        key,
        name as *const core::ffi::c_void,
        defaultValue,
        outValue as *mut *mut core::ffi::c_void,
        (TRUE) as BOOL,
    );
}

unsafe extern "C" fn DP_GetRegDword(key: HKEY, name: *const WCHAR, value: *mut DWORD) -> BOOL {
    let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let mut buffer: *mut WCHAR;

    if ERROR_SUCCESS == (RegGetValueW(key, core::ptr::null(), name, RRF_RT_DWORD, core::ptr::null_mut(), value as *mut core::ffi::c_void, core::ptr::addr_of_mut!(size))) as u32 {
        return (TRUE) as BOOL;
    }

    buffer = malloc(size as usize) as *mut WCHAR;
    if buffer.is_null() {
        return (FALSE) as BOOL;
    }

    if ERROR_SUCCESS != (RegGetValueW(key, core::ptr::null(), name, RRF_RT_REG_SZ, core::ptr::null_mut(), buffer as *mut core::ffi::c_void, core::ptr::addr_of_mut!(size))) as u32 {
        free(buffer as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    if 1 != swscanf(buffer, RUSTCONV_WSTR_F3C6A8F2AC47.as_ptr(), value) {
        free(buffer as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    free(buffer as *mut core::ffi::c_void);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn DP_ReadConnections(
    searchSubKey: *const ::core::ffi::c_char,
    dwFlags: DWORD,
    addressDataType: *const GUID,
    connections: *mut list,
) {
    let mut hkResult: HKEY = core::ptr::null_mut();
    let mut subKeyName: [::core::ffi::c_char; 51] = [0; 51];
    let mut dwIndex: DWORD = 0;
    let mut sizeOfSubKeyName: DWORD = 50;
    let mut filetime: FILETIME = core::mem::zeroed();

    /* Need to loop over the service providers in the registry */
    if RegOpenKeyExA(
        HKEY_LOCAL_MACHINE,
        searchSubKey,
        0,
        KEY_READ,
        &raw mut hkResult,
    ) != (ERROR_SUCCESS as i32)
    {
        /* Hmmm. Does this mean that there are no service providers? */
        ERR!(": no service providers?\n");
        return;
    }

    /* Traverse all the service providers we have available */
    dwIndex = 0;
    while RegEnumKeyExA(
        hkResult,
        dwIndex,
        &raw mut subKeyName as *mut ::core::ffi::c_char,
        &raw mut sizeOfSubKeyName,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &raw mut filetime,
    ) != (ERROR_NO_MORE_ITEMS as i32)
    {
        'body: {
            let mut hkServiceProvider: HKEY = core::ptr::null_mut();
            let mut spGuid: *mut WCHAR = core::ptr::null_mut();
            let mut hr: HRESULT = 0;

            let mut dpCompoundAddress: DPCOMPOUNDADDRESSELEMENT = core::mem::zeroed();
            let mut connection: *mut DPCONNECTION = core::ptr::null_mut();

            /* Get a handle for this particular service provider */
            if RegOpenKeyExA(
                hkResult,
                &raw mut subKeyName as *mut ::core::ffi::c_char,
                0,
                KEY_READ,
                &raw mut hkServiceProvider,
            ) != (ERROR_SUCCESS as i32)
            {
                ERR!(": what the heck is going on?\n");
                break 'body;
            }

            connection = calloc(
                1,
                (core::mem::size_of::<DPCONNECTION>() as size_t) as _,
            ) as *mut DPCONNECTION;
            if connection.is_null() {
                RegCloseKey(hkServiceProvider);
                break 'body;
            }

            (*connection).flags = dwFlags;

            if DP_GetRegStringW(
                hkServiceProvider,
                RUSTCONV_WSTR_239D907E0490.as_ptr(),
                core::ptr::null::<::core::ffi::c_char>(),
                &raw mut spGuid,
            ) == 0
            {
                ERR!(": missing GUID registry data members\n");
                free(connection as *mut ::core::ffi::c_void);
                RegCloseKey(hkServiceProvider);
                break 'body;
            }
            CLSIDFromString(spGuid as LPCOLESTR, &raw mut (*connection).spGuid);
            free(spGuid as *mut ::core::ffi::c_void);

            /* Fill in the DPNAME struct for the service provider */

            (*connection).name.dwSize = core::mem::size_of::<DPNAME>() as DWORD;
            if DP_GetRegStringW(
                hkServiceProvider,
                RUSTCONV_WSTR_332FB550977A.as_ptr(),
                &raw mut subKeyName as *mut ::core::ffi::c_char,
                &raw mut (*connection).name.__bindgen_anon_1.lpszShortName,
            ) == 0
            {
                free(connection as *mut ::core::ffi::c_void);
                RegCloseKey(hkServiceProvider);
                break 'body;
            }

            (*connection).nameA.dwSize = core::mem::size_of::<DPNAME>() as DWORD;
            if DP_GetRegStringA(
                hkServiceProvider,
                b"DescriptionA\0".as_ptr() as *const ::core::ffi::c_char,
                &raw mut subKeyName as *mut ::core::ffi::c_char,
                &raw mut (*connection).nameA.__bindgen_anon_1.lpszShortNameA,
            ) == 0
            {
                free((*connection).name.__bindgen_anon_1.lpszShortName as *mut ::core::ffi::c_void);
                free(connection as *mut ::core::ffi::c_void);
                RegCloseKey(hkServiceProvider);
                break 'body;
            }

            if DP_GetRegDword(
                hkServiceProvider,
                RUSTCONV_WSTR_1C475CFC81B6.as_ptr(),
                &raw mut (*connection).reserved1,
            ) == 0
            {
                free((*connection).nameA.__bindgen_anon_1.lpszShortNameA as *mut ::core::ffi::c_void);
                free((*connection).name.__bindgen_anon_1.lpszShortName as *mut ::core::ffi::c_void);
                free(connection as *mut ::core::ffi::c_void);
                RegCloseKey(hkServiceProvider);
                break 'body;
            }

            if DP_GetRegDword(
                hkServiceProvider,
                RUSTCONV_WSTR_3CA2BD913552.as_ptr(),
                &raw mut (*connection).reserved2,
            ) == 0
            {
                free((*connection).nameA.__bindgen_anon_1.lpszShortNameA as *mut ::core::ffi::c_void);
                free((*connection).name.__bindgen_anon_1.lpszShortName as *mut ::core::ffi::c_void);
                free(connection as *mut ::core::ffi::c_void);
                RegCloseKey(hkServiceProvider);
                break 'body;
            }

            if DP_GetRegStringA(
                hkServiceProvider,
                b"Path\0".as_ptr() as *const ::core::ffi::c_char,
                core::ptr::null::<::core::ffi::c_char>(),
                &raw mut (*connection).path,
            ) == 0
            {
                free((*connection).nameA.__bindgen_anon_1.lpszShortNameA as *mut ::core::ffi::c_void);
                free((*connection).name.__bindgen_anon_1.lpszShortName as *mut ::core::ffi::c_void);
                free(connection as *mut ::core::ffi::c_void);
                RegCloseKey(hkServiceProvider);
                break 'body;
            }

            RegCloseKey(hkServiceProvider);

            /* Create the compound address for the service provider.
             * NOTE: This is a gruesome architectural scar right now.  DP
             * uses DPL and DPL uses DP.  Nasty stuff. This may be why the
             * native dll just gets around this little bit by allocating an
             * 80 byte buffer which isn't even filled with a valid compound
             * address. Oh well. Creating a proper compound address is the
             * way to go anyways despite this method taking slightly more
             * heap space and realtime :) */

            dpCompoundAddress.guidDataType = *addressDataType;
            dpCompoundAddress.dwDataSize = core::mem::size_of::<GUID>() as DWORD;
            dpCompoundAddress.lpData = &raw mut (*connection).spGuid as LPVOID;

            hr = DPL_CreateCompoundAddress(
                &raw mut dpCompoundAddress as LPCDPCOMPOUNDADDRESSELEMENT,
                1,
                (*connection).address as LPVOID,
                &raw mut (*connection).addressSize,
                (TRUE) as BOOL,
            );
            if hr != DPERR_BUFFERTOOSMALL {
                ERR!("can't get buffer size: %s\n", DPLAYX_HresultToString(hr));
                free((*connection).path as *mut ::core::ffi::c_void);
                free((*connection).nameA.__bindgen_anon_1.lpszShortNameA as *mut ::core::ffi::c_void);
                free((*connection).name.__bindgen_anon_1.lpszShortName as *mut ::core::ffi::c_void);
                free(connection as *mut ::core::ffi::c_void);
                break 'body;
            }

            /* Now allocate the buffer */
            (*connection).address = calloc(
                (1 as size_t) as _,
                ((*connection).addressSize as size_t) as _,
            );

            hr = DPL_CreateCompoundAddress(
                &raw mut dpCompoundAddress as LPCDPCOMPOUNDADDRESSELEMENT,
                1,
                (*connection).address as LPVOID,
                &raw mut (*connection).addressSize,
                (TRUE) as BOOL,
            );
            if hr != DP_OK {
                ERR!("can't create address: %s\n", DPLAYX_HresultToString(hr));
                free((*connection).address);
                free((*connection).path as *mut ::core::ffi::c_void);
                free((*connection).nameA.__bindgen_anon_1.lpszShortNameA as *mut ::core::ffi::c_void);
                free((*connection).name.__bindgen_anon_1.lpszShortName as *mut ::core::ffi::c_void);
                free(connection as *mut ::core::ffi::c_void);
                break 'body;
            }

            list_add_tail(connections, &raw mut (*connection).entry);
        }
        dwIndex = dwIndex.wrapping_add(1);
        sizeOfSubKeyName = 51;
    }
}

unsafe extern "system" fn DP_InitConnections(initOnce: *mut INIT_ONCE, param: *mut core::ffi::c_void, context: *mut *mut core::ffi::c_void) -> BOOL {
    let connections: *mut list = param as *mut list;

    DP_ReadConnections(
        b"SOFTWARE\\Microsoft\\DirectPlay\\Service Providers\0".as_ptr() as *const i8,
        DPCONNECTION_DIRECTPLAY as DWORD,
        core::ptr::addr_of!(DPAID_ServiceProvider),
        connections,
    );

    DP_ReadConnections(
        b"SOFTWARE\\Microsoft\\DirectPlay\\Lobby Providers\0".as_ptr() as *const i8,
        DPCONNECTION_DIRECTPLAYLOBBY as DWORD,
        core::ptr::addr_of!(DPAID_LobbyProvider),
        connections,
    );

    connectionsInitialized = TRUE as BOOL;

    return TRUE as BOOL;
}

unsafe extern "C" fn DP_GetConnections() -> *mut list {
    // LIST_INIT(connections): an empty list is a head pointing at itself.
    static mut connections: list = list {
        next: &raw mut connections,
        prev: &raw mut connections,
    };
    // INIT_ONCE_STATIC_INIT is `{0}`.
    static mut initOnce: INIT_ONCE = unsafe { core::mem::zeroed() };

    InitOnceExecuteOnce(
        &raw mut initOnce,
        Some(
            DP_InitConnections,
        ),
        &raw mut connections as LPVOID,
        core::ptr::null_mut::<LPVOID>(),
    );

    return &raw mut connections;
}
#[no_mangle]
pub unsafe extern "C" fn DP_FreeConnections() {
    let mut connections: *mut list = core::ptr::null_mut();
    if connectionsInitialized == 0 {
        return;
    }
    connections = DP_GetConnections();
    while list_empty(connections) == 0 {
        let mut connection: *mut DPCONNECTION = LIST_ENTRY!(
            list_tail(connections),
            DPCONNECTION,
            entry
        );
        list_remove(&raw mut (*connection).entry);
        free((*connection).nameA.__bindgen_anon_1.lpszShortNameA as *mut core::ffi::c_void);
        free((*connection).name.__bindgen_anon_1.lpszShortName as *mut core::ffi::c_void);
        free((*connection).path as *mut core::ffi::c_void);
        free((*connection).address);
        free(connection as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn DP_IF_EnumConnections(
    This: *mut IDirectPlayImpl,
    lpguidApplication: *const GUID,
    lpEnumCallback: LPDPENUMCONNECTIONSCALLBACK,
    lpContext: *mut core::ffi::c_void,
    mut dwFlags: DWORD,
    ansi: BOOL,
) -> HRESULT {
    let mut connection: *mut DPCONNECTION = core::ptr::null_mut::<DPCONNECTION>();
    let mut connections: *mut list = core::ptr::null_mut::<list>();

    // Diverges from the C, which calls a NULL callback once per connection and faults
    // (modrun dplayx `invalid`).
    if lpEnumCallback.is_none() {
        return DPERR_INVALIDPARAMS;
    }
    TRACE!(
        "(%p)->(%p,%p,%p,0x%08lx)\n",
        This,
        lpguidApplication,
        lpEnumCallback,
        lpContext,
        dwFlags
    );

    /* A default dwFlags (0) is backwards compatible -- DPCONNECTION_DIRECTPLAY */
    if dwFlags == 0 as DWORD {
        dwFlags = DPCONNECTION_DIRECTPLAY as DWORD;
    }

    if !(((dwFlags & (DPCONNECTION_DIRECTPLAY as DWORD)) != 0)
        || ((dwFlags & (DPCONNECTION_DIRECTPLAYLOBBY as DWORD)) != 0))
    {
        return DPERR_INVALIDFLAGS;
    }

    if lpEnumCallback.is_none() {
        return DPERR_INVALIDPARAMS;
    }

    connections = DP_GetConnections();

    connection = ((*connections).next as *mut u8)
        .sub(core::mem::offset_of!(DPCONNECTION, entry))
        as *mut DPCONNECTION;
    while core::ptr::addr_of_mut!((*connection).entry) != connections {
        if !(((*connection).flags & dwFlags) == 0) {
            if (lpEnumCallback.unwrap_unchecked())(
                core::ptr::addr_of_mut!((*connection).spGuid) as LPCGUID,
                (*connection).address as LPVOID,
                (*connection).addressSize,
                (if ansi != 0 {
                    core::ptr::addr_of_mut!((*connection).nameA)
                } else {
                    core::ptr::addr_of_mut!((*connection).name)
                }) as LPCDPNAME,
                dwFlags,
                lpContext as LPVOID,
            ) == 0
            {
                break;
            }
        }
        connection = ((*connection).entry.next as *mut u8)
            .sub(core::mem::offset_of!(DPCONNECTION, entry))
            as *mut DPCONNECTION;
    }

    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4AImpl_EnumConnections(
    iface: *mut IDirectPlay4A,
    lpguidApplication: *const GUID,
    lpEnumCallback: LPDPENUMCONNECTIONSCALLBACK,
    lpContext: *mut core::ffi::c_void,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_EnumConnections(This, lpguidApplication, lpEnumCallback, lpContext, dwFlags, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_EnumConnections(
    iface: *mut IDirectPlay4,
    application: *const GUID,
    enumcb: LPDPENUMCONNECTIONSCALLBACK,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_EnumConnections(This, application, enumcb, context, flags, (FALSE) as BOOL);
}

unsafe extern "system" fn IDirectPlay3AImpl_EnumGroupsInGroup(iface: *mut IDirectPlay3A, group: DPID, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_EnumGroupsInGroup!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group, instance, enumplayercb, context, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_EnumGroupsInGroup(
    iface: *mut IDirectPlay3,
    group: DPID,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_EnumGroupsInGroup!(
        &raw mut (*This).IDirectPlay4_iface,
        group,
        instance,
        enumplayercb,
        context,
        flags,
    );
}

unsafe extern "C" fn DP_IF_EnumGroupsInGroup(
    mut This: *mut IDirectPlayImpl,
    mut group: DPID,
    mut instance: *mut GUID,
    mut enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    mut context: *mut ::core::ffi::c_void,
    mut flags: DWORD,
    mut ansi: BOOL,
) -> HRESULT {
    let mut glist: lpGroupList = core::ptr::null_mut::<GroupList>();
    let mut gdata: lpGroupData = core::ptr::null_mut::<GroupData>();
    WINE_FIXME!("(%p)->(0x%08lx,%p,%p,%p,0x%08lx): semi stub\n", This, group, instance, enumplayercb, context, flags);
    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint
        == NO_PROVIDER as ::core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED;
    }
    EnterCriticalSection(&raw mut (*This).lock);
    gdata = DP_FindAnyGroup(This, group);
    if gdata.is_null() {
        LeaveCriticalSection(&raw mut (*This).lock);
        return DPERR_INVALIDGROUP;
    }
    glist = (*gdata).groups.lpQHFirst as lpGroupList;
    while !glist.is_null() {
        let mut groupFlags: DWORD = 0;
        if !(((*(*glist).lpGData).dwFlags & flags)
            != (flags & !(DPENUMGROUPS_REMOTE as DWORD)))
        {
            if !(((*(*glist).lpGData).dwFlags & (DPENUMGROUPS_LOCAL as DWORD) != 0)
                && (flags & (DPENUMGROUPS_REMOTE as DWORD) != 0))
            {
                groupFlags = (*(*glist).lpGData).dwFlags;
                groupFlags &= !((DPENUMGROUPS_LOCAL | DPLAYI_GROUP_DPLAYOWNS) as DWORD);
                groupFlags |= flags;
                if Some(enumplayercb.unwrap_unchecked())
                    .unwrap_unchecked()(
                    (*(*glist).lpGData).dpid,
                    DPPLAYERTYPE_GROUP as DWORD,
                    (if ansi != 0 {
                        (*(*glist).lpGData).nameA
                    } else {
                        (*(*glist).lpGData).name
                    }) as LPCDPNAME,
                    groupFlags,
                    context as LPVOID,
                ) == 0
                {
                    break;
                }
            }
        }
        glist = (*glist).groups.lpQNext as lpGroupList;
    }
    LeaveCriticalSection(&raw mut (*This).lock);
    return DP_OK;
}
unsafe extern "system" fn IDirectPlay4AImpl_EnumGroupsInGroup(
    iface: *mut IDirectPlay4A,
    group: DPID,
    instance: *mut GUID,
    enumplayercb: LPDPENUMPLAYERSCALLBACK2,
    context: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_IF_EnumGroupsInGroup(This, group, instance, enumplayercb, context, flags, (TRUE) as BOOL);
}
unsafe extern "system" fn IDirectPlay4Impl_EnumGroupsInGroup(iface: *mut IDirectPlay4, group: DPID, instance: *mut GUID, enumplayercb: LPDPENUMPLAYERSCALLBACK2, context: *mut core::ffi::c_void, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_IF_EnumGroupsInGroup(This, group, instance, enumplayercb, context, flags, (FALSE) as BOOL);
}

unsafe extern "system" fn IDirectPlay3AImpl_GetGroupConnectionSettings(iface: *mut IDirectPlay3A, flags: DWORD, group: DPID, data: LPVOID, size: LPDWORD) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetGroupConnectionSettings!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), flags, group, data, size);
}

unsafe extern "system" fn IDirectPlay3Impl_GetGroupConnectionSettings(
    iface: *mut IDirectPlay3,
    flags: DWORD,
    group: DPID,
    data: LPVOID,
    size: LPDWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetGroupConnectionSettings!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        flags,
        group,
        data,
        size,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_GetGroupConnectionSettings(
    iface: *mut IDirectPlay4A,
    flags: DWORD,
    group: DPID,
    data: LPVOID,
    size: LPDWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    let _ = (flags, group, data, size);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4Impl_GetGroupConnectionSettings(
    mut iface: *mut IDirectPlay4,
    mut flags: DWORD,
    mut group: DPID,
    mut data: *mut ::core::ffi::c_void,
    mut size: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    WINE_FIXME!("(%p)->(0x%08lx,0x%08lx,%p,%p): stub\n", This, flags, group, data, size);
    return DP_OK;
}
unsafe extern "system" fn DP_GetSpLpGuidFromCompoundAddress(
    guidDataType: REFGUID,
    dwDataSize: DWORD,
    lpData: LPCVOID,
    lpContext: LPVOID,
) -> BOOL {
    /* Looking for the GUID of the provider to load */
    if IsEqualGUID!(guidDataType, core::ptr::addr_of!(DPAID_ServiceProvider)) != false
        || IsEqualGUID!(guidDataType, core::ptr::addr_of!(DPAID_LobbyProvider)) != false
    {
        TRACE!(
            "Found SP/LP (%s) %s (data size = 0x%08lx)\n",
            debugstr_guid(guidDataType),
            debugstr_guid(lpData as *const GUID),
            dwDataSize
        );

        if dwDataSize as usize != core::mem::size_of::<GUID>() {
            ERR!("Invalid sp/lp guid size 0x%08lx\n", dwDataSize);
        }

        memcpy(lpContext, lpData, dwDataSize as usize);

        /* There shouldn't be more than 1 GUID/compound address */
        return (FALSE) as BOOL;
    }

    /* Still waiting for what we want */
    return (TRUE) as BOOL;
}

unsafe extern "C" fn DP_LoadSP(
    mut lpcGuid: LPCGUID,
    mut lpSpData: LPSPINITDATA,
    mut lpbIsDpSp: LPBOOL,
) -> HMODULE {
    let mut connection: *mut DPCONNECTION = ::core::ptr::null_mut::<DPCONNECTION>();
    let mut connections: *mut list = ::core::ptr::null_mut::<list>();
    WINE_TRACE!(" request to load %s\n", debugstr_guid(lpcGuid as *const _GUID));
    connections = DP_GetConnections();
    connection = ((*connections).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(DPCONNECTION, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut DPCONNECTION;
    while &raw mut (*connection).entry != connections {
        if IsEqualGUID!(
            &raw mut (*connection).spGuid as *const GUID,
            lpcGuid as *const GUID,
        ) == false
        {
            connection = ((*connection).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(DPCONNECTION, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut DPCONNECTION;
            continue;
        }
        if (*connection).flags & (DPCONNECTION_DIRECTPLAY as DWORD) != 0 {
            (*lpSpData).lpszName = (*connection).name.__bindgen_anon_1.lpszShortName;
            (*lpSpData).dwReserved1 = (*connection).reserved1;
            (*lpSpData).dwReserved2 = (*connection).reserved2;
        }
        *lpbIsDpSp = (((*connection).flags & (DPCONNECTION_DIRECTPLAY as DWORD)) != 0)
            as ::core::ffi::c_int as BOOL;
        WINE_TRACE!("Loading %s\n", (*connection).path);
        return LoadLibraryA((*connection).path as LPCSTR) as HMODULE;
    }
    return 0 as HMODULE;
}

unsafe extern "C" fn DP_InitializeDPSP(This: *mut IDirectPlayImpl, hServiceProvider: HMODULE) -> HRESULT {
    let mut hr: HRESULT;
    let mut SPInit: LPDPSP_SPINIT;

    /* Initialize the service provider by calling SPInit */
    SPInit = core::mem::transmute::<FARPROC, LPDPSP_SPINIT>(GetProcAddress(
        hServiceProvider as HINSTANCE,
        b"SPInit\0".as_ptr() as LPCSTR,
    ));

    if SPInit.is_none() {
        ERR!("Service provider doesn't provide SPInit interface?\n");
        FreeLibrary(hServiceProvider);
        return DPERR_UNAVAILABLE;
    }

    hr = (SPInit.unwrap_unchecked())(core::ptr::addr_of_mut!(
        (*(*This).dp2).spData
    ));

    if hr < 0 {
        ERR!(
            "DP SP Initialization failed: %s\n",
            DPLAYX_HresultToString(hr)
        );
        FreeLibrary(hServiceProvider);
        return hr;
    }

    /* FIXME: Need to verify the sanity of the returned callback table
     *        using IsBadCodePtr */
    (*(*This).dp2).bSPInitialized = (TRUE as i32);

    /* This interface is now initialized as a DP object */
    (*(*This).dp2).connectionInitialized = DP_SERVICE_PROVIDER;

    /* Store the handle of the module so that we can unload it later */
    (*(*This).dp2).hServiceProvider = hServiceProvider;

    return hr;
}

unsafe extern "C" fn DP_InitializeDPLSP(This: *mut IDirectPlayImpl, hLobbyProvider: HMODULE) -> HRESULT {
    let mut hr: HRESULT;
    let mut DPLSPInit: LPSP_INIT;

    /* Initialize the service provider by calling SPInit */
    DPLSPInit = core::mem::transmute::<FARPROC, LPSP_INIT>(GetProcAddress(
        hLobbyProvider as HINSTANCE,
        b"DPLSPInit\0".as_ptr() as LPCSTR,
    ));

    if DPLSPInit.is_none() {
        ERR!("Service provider doesn't provide DPLSPInit interface?\n");
        FreeLibrary(hLobbyProvider);
        return DPERR_UNAVAILABLE;
    }

    hr = DPLSPInit.unwrap_unchecked()(core::ptr::addr_of_mut!((*(*This).dp2).dplspData));

    if hr < 0 {
        ERR!(
            "DPL SP Initialization failed: %s\n",
            DPLAYX_HresultToString(hr)
        );
        FreeLibrary(hLobbyProvider);
        return hr;
    }

    /* FIXME: Need to verify the sanity of the returned callback table
     *        using IsBadCodePtr */

    (*(*This).dp2).bDPLSPInitialized = (TRUE as i32);

    /* This interface is now initialized as a lobby object */
    (*(*This).dp2).connectionInitialized = DP_LOBBY_PROVIDER;

    /* Store the handle of the module so that we can unload it later */
    (*(*This).dp2).hDPLobbyProvider = hLobbyProvider;

    return hr;
}

unsafe extern "system" fn IDirectPlay3AImpl_InitializeConnection(
    iface: *mut IDirectPlay3A,
    connection: *mut ::core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_InitializeConnection!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        connection,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay3Impl_InitializeConnection(
    iface: *mut IDirectPlay3,
    connection: *mut ::core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_InitializeConnection!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        connection as LPVOID,
        flags,
    );
}
unsafe extern "system" fn IDirectPlay4AImpl_InitializeConnection(
    iface: *mut IDirectPlay4A,
    connection: *mut core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_InitializeConnection!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        connection,
        flags,
    );
}

unsafe extern "system" fn IDirectPlay4Impl_InitializeConnection(
    iface: *mut IDirectPlay4,
    connection: *mut ::core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut servprov: HMODULE = core::ptr::null_mut();
    let mut sp: GUID = core::mem::zeroed();
    let size: DWORD = 80; /* FIXME: Need to calculate it correctly */
    let mut is_dp_sp: BOOL = 0; /* TRUE if Direct Play SP, FALSE if Direct Play Lobby SP */
    let mut hr: HRESULT = 0;

    TRACE!(
        "(%p)->(%p,0x%08lx)\n",
        This,
        connection,
        flags
    );

    if connection.is_null() {
        return DPERR_INVALIDPARAMS;
    }

    if flags != 0 {
        return DPERR_INVALIDFLAGS;
    }

    if ((*(*This).dp2).connectionInitialized as ::core::ffi::c_uint)
        != (NO_PROVIDER as ::core::ffi::c_uint)
    {
        return DPERR_ALREADYINITIALIZED;
    }

    /* Find out what the requested SP is and how large this buffer is */
    hr = DPL_EnumAddress(
        Some(
            DP_GetSpLpGuidFromCompoundAddress,
        ),
        connection as LPCVOID,
        size,
        core::ptr::addr_of_mut!(sp) as LPVOID,
    );

    if (hr < 0) {
        ERR!("Invalid compound address?\n");
        return DPERR_UNAVAILABLE;
    }

    /* Load the service provider */
    servprov = DP_LoadSP(
        core::ptr::addr_of_mut!(sp) as LPCGUID,
        core::ptr::addr_of_mut!((*(*This).dp2).spData),
        core::ptr::addr_of_mut!(is_dp_sp),
    );

    if servprov.is_null() {
        ERR!(
            "Unable to load service provider %s\n",
            debugstr_guid(core::ptr::addr_of_mut!(sp))
        );
        return DPERR_UNAVAILABLE;
    }

    if is_dp_sp != 0 {
        /* Fill in what we can of the Service Provider required information.
         * The rest was be done in DP_LoadSP
         */
        (*(*This).dp2).spData.lpAddress = connection as LPDPADDRESS;
        (*(*This).dp2).spData.dwAddressSize = size;
        (*(*This).dp2).spData.lpGuid = core::ptr::addr_of_mut!(sp) as LPGUID;
        hr = DP_InitializeDPSP(This, servprov);
    } else {
        (*(*This).dp2).dplspData.lpAddress = connection as LPDPADDRESS;
        hr = DP_InitializeDPLSP(This, servprov);
    }

    if (hr < 0) {
        return hr;
    }

    return DP_OK;
}

unsafe extern "system" fn IDirectPlay3AImpl_SecureOpen(
    iface: *mut IDirectPlay3A,
    sdesc: *const DPSESSIONDESC2,
    flags: DWORD,
    security: *const DPSECURITYDESC,
    credentials: *const DPCREDENTIALS,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_SecureOpen!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        sdesc,
        flags,
        security,
        credentials,
    );
}

unsafe extern "system" fn IDirectPlay3Impl_SecureOpen(
    iface: *mut IDirectPlay3,
    sdesc: *const DPSESSIONDESC2,
    flags: DWORD,
    security: *const DPSECURITYDESC,
    credentials: *const DPCREDENTIALS,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_SecureOpen!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        sdesc,
        flags,
        security,
        credentials,
    );
}
unsafe extern "system" fn IDirectPlay4AImpl_SecureOpen(
    mut iface: *mut IDirectPlay4A,
    mut lpsd: *const DPSESSIONDESC2,
    mut dwFlags: DWORD,
    mut lpSecurity: *const DPSECURITYDESC,
    mut lpCredentials: *const DPCREDENTIALS,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return DP_SecureOpen(This, lpsd, dwFlags, lpSecurity, lpCredentials, (TRUE) as BOOL);
}

unsafe extern "system" fn IDirectPlay4Impl_SecureOpen(
    iface: *mut IDirectPlay4,
    lpsd: *const DPSESSIONDESC2,
    dwFlags: DWORD,
    lpSecurity: *const DPSECURITYDESC,
    lpCredentials: *const DPCREDENTIALS,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_SecureOpen(This, lpsd, dwFlags, lpSecurity, lpCredentials, (FALSE) as BOOL);
}
unsafe extern "system" fn IDirectPlay3AImpl_SendChatMessage(iface: *mut IDirectPlay3A, from: DPID, to: DPID, flags: DWORD, chatmsg: *mut DPCHAT) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_SendChatMessage!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), from, to, flags, chatmsg);
}

unsafe extern "system" fn IDirectPlay3Impl_SendChatMessage(iface: *mut IDirectPlay3, from: DPID, to: DPID, flags: DWORD, chatmsg: *mut DPCHAT) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_SendChatMessage!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), from, to, flags, chatmsg);
}

unsafe extern "system" fn IDirectPlay4AImpl_SendChatMessage(iface: *mut IDirectPlay4A, from: DPID, to: DPID, flags: DWORD, chatmsg: *mut DPCHAT) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        FIXME!("(%p)->(0x%08lx,0x%08lx,0x%08lx,%p): stub\n", This, from, to, flags, chatmsg);
    }
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4Impl_SendChatMessage(
    iface: *mut IDirectPlay4,
    from: DPID,
    to: DPID,
    flags: DWORD,
    chatmsg: *mut DPCHAT,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    return DP_OK as HRESULT;
}

unsafe extern "system" fn IDirectPlay3AImpl_SetGroupConnectionSettings(
    iface: *mut IDirectPlay3A,
    flags: DWORD,
    group: DPID,
    connection: *mut DPLCONNECTION,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_SetGroupConnectionSettings!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface),
        flags,
        group,
        connection,
    );
}

unsafe extern "system" fn IDirectPlay3Impl_SetGroupConnectionSettings(
    iface: *mut IDirectPlay3,
    flags: DWORD,
    group: DPID,
    connection: *mut DPLCONNECTION,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_SetGroupConnectionSettings!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        flags,
        group,
        connection,
    );
}

unsafe extern "system" fn IDirectPlay4AImpl_SetGroupConnectionSettings(
    iface: *mut IDirectPlay4A,
    flags: DWORD,
    group: DPID,
    connection: *mut DPLCONNECTION,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    WINE_FIXME!("(%p)->(0x%08lx,0x%08lx,%p): stub\n", This, flags, group, connection);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4Impl_SetGroupConnectionSettings(
    iface: *mut IDirectPlay4,
    flags: DWORD,
    group: DPID,
    connection: *mut DPLCONNECTION,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    FIXME!(
        "(%p)->(0x%08lx,0x%08lx,%p): stub\n",
        This,
        flags,
        group,
        connection
    );
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay3AImpl_StartSession(iface: *mut IDirectPlay3A, flags: DWORD, group: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_StartSession!(&raw mut (*This).IDirectPlay4A_iface, flags, group);
}

unsafe extern "system" fn IDirectPlay3Impl_StartSession(iface: *mut IDirectPlay3, flags: DWORD, group: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_StartSession!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), flags, group);
}

unsafe extern "system" fn IDirectPlay4AImpl_StartSession(
    iface: *mut IDirectPlay4A,
    flags: DWORD,
    group: DPID,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_StartSession!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        flags,
        group,
    );
}

unsafe extern "system" fn IDirectPlay4Impl_StartSession(iface: *mut IDirectPlay4, flags: DWORD, group: DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    FIXME!("(%p)->(0x%08lx,0x%08lx): stub\n", This, flags, group);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay3AImpl_GetGroupFlags(iface: *mut IDirectPlay3A, group: DPID, flags: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetGroupFlags!(&raw mut (*This).IDirectPlay4A_iface, group, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_GetGroupFlags(iface: *mut IDirectPlay3, group: DPID, flags: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetGroupFlags!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_GetGroupFlags(
    iface: *mut IDirectPlay4A,
    group: DPID,
    flags: *mut DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_GetGroupFlags!(&raw mut (*This).IDirectPlay4_iface, group, flags);
}

unsafe extern "system" fn IDirectPlay4Impl_GetGroupFlags(
    iface: *mut IDirectPlay4,
    group: DPID,
    flags: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    WINE_FIXME!("(%p)->(0x%08lx,%p): stub\n", This, group, flags);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay3AImpl_GetGroupParent(iface: *mut IDirectPlay3A, group: DPID, parent: *mut DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetGroupParent!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), group, parent);
}

unsafe extern "system" fn IDirectPlay3Impl_GetGroupParent(iface: *mut IDirectPlay3, group: DPID, parent: *mut DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetGroupParent!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, parent);
}

unsafe extern "system" fn IDirectPlay4AImpl_GetGroupParent(iface: *mut IDirectPlay4A, group: DPID, parent: *mut DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_GetGroupParent!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, parent);
}

unsafe extern "system" fn IDirectPlay4Impl_GetGroupParent(
    iface: *mut IDirectPlay4,
    group: DPID,
    parent: *mut DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut gdata: lpGroupData = core::ptr::null_mut::<GroupData>();
    WINE_TRACE!("(%p)->(0x%08lx,%p)\n", This, group, parent);
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    gdata = DP_FindAnyGroup(This, group);
    if gdata.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDGROUP;
    }
    *parent = (*gdata).dpid;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay3AImpl_GetPlayerAccount(iface: *mut IDirectPlay3A, player: DPID, flags: DWORD, data: *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetPlayerAccount!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, flags, data, size);
}

unsafe extern "system" fn IDirectPlay3Impl_GetPlayerAccount(
    iface: *mut IDirectPlay3,
    player: DPID,
    flags: DWORD,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetPlayerAccount!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        player,
        flags,
        data as LPVOID,
        size as LPDWORD,
    );
}
unsafe extern "system" fn IDirectPlay4AImpl_GetPlayerAccount(
    iface: *mut IDirectPlay4A,
    player: DPID,
    flags: DWORD,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    WINE_FIXME!("(%p)->(0x%08lx,0x%08lx,%p,%p): stub\n", This, player, flags, data, size);
    return DP_OK;
}
unsafe extern "system" fn IDirectPlay4Impl_GetPlayerAccount(
    iface: *mut IDirectPlay4,
    player: DPID,
    flags: DWORD,
    data: *mut core::ffi::c_void,
    size: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    WINE_FIXME!("(%p)->(0x%08lx,0x%08lx,%p,%p): stub\n", This, player, flags, data, size);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay3AImpl_GetPlayerFlags(iface: *mut IDirectPlay3A, player: DPID, flags: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3A(iface);
    return IDirectPlayX_GetPlayerFlags!(core::ptr::addr_of_mut!((*This).IDirectPlay4A_iface), player, flags);
}

unsafe extern "system" fn IDirectPlay3Impl_GetPlayerFlags(iface: *mut IDirectPlay3, player: DPID, flags: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay3(iface);
    return IDirectPlayX_GetPlayerFlags!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), player, flags);
}

unsafe extern "system" fn IDirectPlay4AImpl_GetPlayerFlags(
    iface: *mut IDirectPlay4A,
    player: DPID,
    flags: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_GetPlayerFlags!(
        core::ptr::addr_of_mut!((*This).IDirectPlay4_iface),
        player,
        flags,
    );
}
unsafe extern "system" fn IDirectPlay4Impl_GetPlayerFlags(
    iface: *mut IDirectPlay4,
    player: DPID,
    flags: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    WINE_FIXME!("(%p)->(0x%08lx,%p): stub\n", This, player, flags);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4AImpl_GetGroupOwner(iface: *mut IDirectPlay4A, group: DPID, owner: *mut DPID) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_GetGroupOwner!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, owner);
}

unsafe extern "system" fn IDirectPlay4Impl_GetGroupOwner(
    iface: *mut IDirectPlay4,
    group: DPID,
    owner: *mut DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    WINE_FIXME!("(%p)->(0x%08lx,%p): stub\n", This, group, owner);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4AImpl_SetGroupOwner(iface: *mut IDirectPlay4A, group: DPID, owner: DPID) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_SetGroupOwner!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), group, owner);
}

unsafe extern "system" fn IDirectPlay4Impl_SetGroupOwner(
    iface: *mut IDirectPlay4,
    group: DPID,
    owner: DPID,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    WINE_FIXME!("(%p)->(0x%08lx,0x%08lx): stub\n", This, group, owner);
    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4AImpl_SendEx(iface: *mut IDirectPlay4A, from: DPID, to: DPID, flags: DWORD, data: *mut core::ffi::c_void, size: DWORD, priority: DWORD, timeout: DWORD, context: *mut core::ffi::c_void, msgid: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_SendEx!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), from, to, flags, data, size, priority, timeout, context, msgid);
}

unsafe extern "system" fn IDirectPlay4Impl_SendEx(iface: *mut IDirectPlay4, from: DPID, to: DPID, flags: DWORD, data: *mut core::ffi::c_void, size: DWORD, priority: DWORD, timeout: DWORD, context: *mut core::ffi::c_void, msgid: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut envelope: DPMSG_SYSMSGENVELOPE = core::mem::zeroed();
    let mut buffers: [SGBUFFER; 3] = core::mem::zeroed();
    let mut hr: HRESULT;

    if (*(*This).dp2).connectionInitialized == NO_PROVIDER {
        return DPERR_UNINITIALIZED;
    }

    /* FIXME: Add parameter checking */
    /* FIXME: First call to this needs to acquire a message id which will be
     *        used for multiple sends
     */

    /* NOTE: Can't send messages to yourself - this will be trapped in receive */

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    /* Verify that the message is being sent from a valid local player. The
     * from player may be anonymous DPID_UNKNOWN
     */
    if from != DPID_UNKNOWN && DP_FindPlayer(This, from).is_null() {
        WARN!("INFO: Invalid from player 0x%08lx\n", from);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDPLAYER;
    }

    hr = DP_QueueMessage(
        This,
        from,
        to,
        from,
        data,
        Some(DP_CopyGeneric as unsafe extern "C" fn(*mut DPMSG_GENERIC, *mut DPMSG_GENERIC, DWORD, BOOL) -> DWORD),
        size,
    );
    if hr < 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return hr;
    }

    envelope.dwPlayerFrom = from;
    envelope.dwPlayerTo = to;

    buffers[0 as usize].len = (*(*This).dp2).spData.dwSPHeaderSize as UINT;
    buffers[0 as usize].pData = core::ptr::null_mut::<UCHAR>();
    buffers[1 as usize].len = core::mem::size_of::<DPMSG_SYSMSGENVELOPE>() as UINT;
    buffers[1 as usize].pData = core::ptr::addr_of_mut!(envelope) as *mut UCHAR;
    buffers[2 as usize].len = size as UINT;
    buffers[2 as usize].pData = data as PUCHAR;

    /* Verify that the message is being sent to a valid player, group or to
     * everyone. If it's valid, send it to those players.
     */
    if !DP_FindPlayer(This, to).is_null() {
        if (*(*(*This).dp2).spData.lpCB).SendEx.is_some() {
            let mut sendData: DPSP_SENDEXDATA = core::mem::zeroed();

            sendData.lpISP = (*(*This).dp2).spData.lpISP;
            sendData.dwFlags = flags;
            sendData.idPlayerTo = to;
            sendData.idPlayerFrom = from;
            sendData.lpSendBuffers = (if (flags & DPSEND_GUARANTEED) != 0 {
                core::ptr::addr_of_mut!(buffers) as *mut SGBUFFER
            } else {
                (core::ptr::addr_of_mut!(buffers) as *mut SGBUFFER).offset(1 as isize)
            }) as LPSGBUFFER;
            sendData.cBuffers = (if (flags & DPSEND_GUARANTEED) != 0 {
                3
            } else {
                2
            }) as DWORD;
            sendData.dwMessageSize = DP_MSG_ComputeMessageSize(
                sendData.lpSendBuffers as *mut SGBUFFER,
                sendData.cBuffers,
            );
            sendData.dwPriority = priority;
            sendData.dwTimeout = timeout;
            sendData.lpDPContext = context as LPVOID;
            sendData.lpdwSPMsgID = msgid as LPDWORD;
            sendData.bSystemMessage = FALSE as BOOL;

            hr = (*(*(*This).dp2).spData.lpCB)
                .SendEx
                .unwrap_unchecked()(core::ptr::addr_of_mut!(sendData));

            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

            return hr;
        } else {
            FIXME!("Use obsolete send\n");
        }
    } else if !DP_FindAnyGroup(This, to).is_null() {
        /* See if SP has the ability to multicast. If so, use it */
        if (*(*(*This).dp2).spData.lpCB).SendToGroupEx.is_some() {
            let mut sendData_0: DPSP_SENDTOGROUPEXDATA = core::mem::zeroed();

            sendData_0.lpISP = (*(*This).dp2).spData.lpISP;
            sendData_0.dwFlags = flags;
            sendData_0.idGroupTo = to;
            sendData_0.idPlayerFrom = from;
            sendData_0.lpSendBuffers = (if (flags & DPSEND_GUARANTEED) != 0 {
                core::ptr::addr_of_mut!(buffers) as *mut SGBUFFER
            } else {
                (core::ptr::addr_of_mut!(buffers) as *mut SGBUFFER).offset(1 as isize)
            }) as LPSGBUFFER;
            sendData_0.cBuffers = (if (flags & DPSEND_GUARANTEED) != 0 {
                3
            } else {
                2
            }) as DWORD;
            sendData_0.dwMessageSize = DP_MSG_ComputeMessageSize(
                sendData_0.lpSendBuffers as *mut SGBUFFER,
                sendData_0.cBuffers,
            );
            sendData_0.dwPriority = priority;
            sendData_0.dwTimeout = timeout;
            sendData_0.lpDPContext = context as LPVOID;
            sendData_0.lpdwSPMsgID = msgid as LPDWORD;

            hr = (*(*(*This).dp2).spData.lpCB)
                .SendToGroupEx
                .unwrap_unchecked()(core::ptr::addr_of_mut!(sendData_0));

            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

            return hr;
        } else if (*(*(*This).dp2).spData.lpCB).SendToGroup.is_some() {
            /* obsolete interface */
            FIXME!("Use obsolete group send to group\n");
        } else {
            /* No multicast, multiplicate */
            FIXME!("Send to all players using EnumPlayersInGroup\n");
        }
    } else {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return DPERR_INVALIDPLAYER;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return DP_OK;
}

unsafe extern "system" fn IDirectPlay4AImpl_GetMessageQueue(iface: *mut IDirectPlay4A, from: DPID, to: DPID, flags: DWORD, msgs: *mut DWORD, bytes: *mut DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_GetMessageQueue!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), from, to, flags, msgs, bytes);
}
unsafe extern "system" fn IDirectPlay4Impl_GetMessageQueue(
    mut iface: *mut IDirectPlay4,
    mut from: DPID,
    mut to: DPID,
    mut flags: DWORD,
    mut msgs: *mut DWORD,
    mut bytes: *mut DWORD,
) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);
    let mut playerFrom: *mut PlayerList = core::ptr::null_mut::<PlayerList>();
    let mut playerTo: *mut PlayerList = core::ptr::null_mut::<PlayerList>();
    let mut hr: HRESULT = DP_OK as HRESULT;

    TRACE!(
        "(%p)->(0x%08lx,0x%08lx,0x%08lx,%p,%p)\n",
        This,
        from,
        to,
        flags,
        msgs,
        bytes
    );

    if (*(*This).dp2).connectionInitialized as ::core::ffi::c_uint
        == NO_PROVIDER as ::core::ffi::c_uint
    {
        return DPERR_UNINITIALIZED as HRESULT;
    }

    if flags == 0 {
        flags = DPMESSAGEQUEUE_SEND as DWORD;
    }

    if flags != DPMESSAGEQUEUE_SEND as DWORD && flags != DPMESSAGEQUEUE_RECEIVE as DWORD {
        return DPERR_INVALIDFLAGS as HRESULT;
    }

    EnterCriticalSection(&raw mut (*This).lock);

    if to != 0 {
        playerTo = DP_FindPlayer(This, to) as *mut PlayerList;
        if playerTo.is_null() {
            LeaveCriticalSection(&raw mut (*This).lock);
            return DPERR_INVALIDPLAYER as HRESULT;
        }
    }

    if from != 0 {
        playerFrom = DP_FindPlayer(This, from) as *mut PlayerList;
        if playerFrom.is_null() {
            LeaveCriticalSection(&raw mut (*This).lock);
            return DPERR_INVALIDPLAYER as HRESULT;
        }
    }

    if flags & DPMESSAGEQUEUE_RECEIVE as DWORD != 0 {
        let mut byteCount: DWORD = 0 as DWORD;
        let mut msgCount: DWORD = 0 as DWORD;
        let mut msg: *mut DPMSG = core::ptr::null_mut::<DPMSG>();

        if !playerTo.is_null()
            && (*(*playerTo).lpPData).dwFlags & DPPLAYER_LOCAL as DWORD == 0
        {
            LeaveCriticalSection(&raw mut (*This).lock);
            return DPERR_INVALIDPLAYER as HRESULT;
        }

        msg = (*(*This).dp2).receiveMsgs.lpQHFirst;
        while !msg.is_null() {
            if !(from != 0 && (*msg).fromId != from) {
                if !(to != 0 && (*msg).toId != to) {
                    msgCount = msgCount.wrapping_add(1);
                    byteCount = byteCount.wrapping_add(
                        (*msg).copyMessage.unwrap_unchecked()(
                            core::ptr::null_mut::<DPMSG_GENERIC>(),
                            (*msg).msg,
                            (*msg).genericSize,
                            FALSE as BOOL,
                        ),
                    );
                }
            }
            msg = (*msg).msgs.lpQNext;
        }

        if !msgs.is_null() {
            *msgs = msgCount;
        }
        if !bytes.is_null() {
            *bytes = byteCount;
        }

        LeaveCriticalSection(&raw mut (*This).lock);

        return DP_OK as HRESULT;
    }

    /* FIXME: Do we need to do from and to sanity checking here? */
    /* FIXME: What about sends which are not immediate? */

    if (*(*(*This).dp2).spData.lpCB).GetMessageQueue.is_some() {
        let mut data: DPSP_GETMESSAGEQUEUEDATA = tagDPSP_GETMESSAGEQUEUEDATA {
            lpISP: core::ptr::null_mut::<IDirectPlaySP>(),
            dwFlags: 0,
            idFrom: 0,
            idTo: 0,
            lpdwNumMsgs: core::ptr::null_mut::<DWORD>(),
            lpdwNumBytes: core::ptr::null_mut::<DWORD>(),
        };

        /* FIXME: None of this is documented :( */
        FIXME!("Calling SP GetMessageQueue - is it right?\n");
        data.lpISP = (*(*This).dp2).spData.lpISP;
        data.dwFlags = flags;
        data.idFrom = from;
        data.idTo = to;
        data.lpdwNumMsgs = msgs as LPDWORD;
        data.lpdwNumBytes = bytes as LPDWORD;

        hr = Some(
            (*(*(*This).dp2).spData.lpCB)
                .GetMessageQueue
                .unwrap_unchecked(),
        )
        .unwrap_unchecked()(&raw mut data);
    } else {
        FIXME!("No SP for GetMessageQueue - fake some data\n");
    }

    LeaveCriticalSection(&raw mut (*This).lock);

    return hr;
}

unsafe extern "C" fn dplay_cancelmsg(
    This: *mut IDirectPlayImpl,
    msgid: DWORD,
    flags: DWORD,
    minprio: DWORD,
    maxprio: DWORD,
) -> HRESULT {
    let mut hr: HRESULT = DP_OK;

    if (*(*(*This).dp2).spData.lpCB).Cancel.is_some() {
        let mut data: DPSP_CANCELDATA = core::mem::zeroed();

        /* FIXME: Undocumented callback */

        data.lpISP = (*(*This).dp2).spData.lpISP;
        data.dwFlags = flags;
        data.lprglpvSPMsgID = core::ptr::null_mut();
        data.cSPMsgID = msgid;
        data.dwMinPriority = minprio;
        data.dwMaxPriority = maxprio;

        hr = (*(*(*This).dp2).spData.lpCB).Cancel.unwrap_unchecked()(core::ptr::addr_of_mut!(data));
    } else {
        FIXME!("SP doesn't implement Cancel\n");
    }

    return hr;
}

unsafe extern "system" fn IDirectPlay4AImpl_CancelMessage(
    iface: *mut IDirectPlay4A,
    msgid: DWORD,
    flags: DWORD,
) -> HRESULT {
    let This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_CancelMessage!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), msgid, flags);
}

unsafe extern "system" fn IDirectPlay4Impl_CancelMessage(iface: *mut IDirectPlay4, msgid: DWORD, flags: DWORD) -> HRESULT {
    let mut msgid = msgid;
    let mut flags = flags;
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);

    if flags != 0 {
        return DPERR_INVALIDFLAGS;
    }

    if msgid == 0 {
        flags |= DPCANCELSEND_ALL;
    }

    return dplay_cancelmsg(This, msgid, flags, 0, 0);
}

unsafe extern "system" fn IDirectPlay4AImpl_CancelPriority(iface: *mut IDirectPlay4A, minprio: DWORD, maxprio: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4A(iface);
    return IDirectPlayX_CancelPriority!(core::ptr::addr_of_mut!((*This).IDirectPlay4_iface), minprio, maxprio, flags);
}

unsafe extern "system" fn IDirectPlay4Impl_CancelPriority(iface: *mut IDirectPlay4, minprio: DWORD, maxprio: DWORD, flags: DWORD) -> HRESULT {
    let mut This: *mut IDirectPlayImpl = impl_from_IDirectPlay4(iface);

    if flags != 0 {
        return DPERR_INVALIDFLAGS;
    }

    return dplay_cancelmsg(This, 0, DPCANCELSEND_PRIORITY, minprio, maxprio);
}
#[no_mangle]
pub unsafe extern "C" fn dplay_create(riid: *const IID, mut ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut IDirectPlayImpl = ::core::ptr::null_mut::<IDirectPlayImpl>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%s, %p)\n", debugstr_guid(riid as *const _GUID), ppv);
    *ppv = core::ptr::null_mut();
    obj = malloc(core::mem::size_of::<IDirectPlayImpl>() as size_t)
        as *mut IDirectPlayImpl;
    if obj.is_null() {
        return DPERR_OUTOFMEMORY;
    }
    (*obj).IDirectPlay_iface.lpVtbl = &raw const dp_vt as *const IDirectPlayVtbl;
    (*obj).IDirectPlay2A_iface.lpVtbl = &raw const dp2A_vt as *const IDirectPlay2Vtbl;
    (*obj).IDirectPlay2_iface.lpVtbl = &raw const dp2_vt as *const IDirectPlay2Vtbl;
    (*obj).IDirectPlay3A_iface.lpVtbl = &raw const dp3A_vt as *const IDirectPlay3Vtbl;
    (*obj).IDirectPlay3_iface.lpVtbl = &raw const dp3_vt as *const IDirectPlay3Vtbl;
    (*obj).IDirectPlay4A_iface.lpVtbl = &raw const dp4A_vt as *const IDirectPlay4Vtbl;
    (*obj).IDirectPlay4_iface.lpVtbl = &raw const dp4_vt as *const IDirectPlay4Vtbl;
    (*obj).ref_ = 1 as LONG;

    InitializeCriticalSectionEx(
        &raw mut (*obj).lock,
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*obj).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": IDirectPlayImpl.lock\0")
            .as_ptr() as DWORD_PTR;

    if DP_CreateDirectPlay2(obj as LPVOID) != 0 {
        hr = IDirectPlayX_QueryInterface!(&raw mut (*obj).IDirectPlay4_iface, riid, ppv);
    } else {
        hr = DPERR_NOMEMORY;
    }
    IDirectPlayX_Release!(&raw mut (*obj).IDirectPlay4_iface);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn DP_GetSPPlayerData(mut lpDP: *mut IDirectPlayImpl, mut idPlayer: DPID, mut lplpData: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut group: *mut GroupData = core::ptr::null_mut::<GroupData>();
    let mut lpPlayer: lpPlayerList = core::ptr::null_mut::<PlayerList>();

    EnterCriticalSection(core::ptr::addr_of_mut!((*lpDP).lock));

    lpPlayer = DP_FindPlayer(lpDP, idPlayer);
    if !lpPlayer.is_null() {
        *lplpData = (*(*lpPlayer).lpPData).lpSPPlayerData as *mut core::ffi::c_void;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*lpDP).lock));
        return DP_OK;
    }

    group = DP_FindAnyGroup(lpDP, idPlayer) as *mut GroupData;
    if !group.is_null() {
        *lplpData = (*group).lpSPPlayerData as *mut core::ffi::c_void;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*lpDP).lock));
        return DP_OK;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*lpDP).lock));

    return DPERR_INVALIDPLAYER;
}
#[no_mangle]
pub unsafe extern "C" fn DP_SetSPPlayerData(lpDP: *mut IDirectPlayImpl, idPlayer: DPID, lpData: *mut ::core::ffi::c_void) -> HRESULT {
    let mut group: *mut GroupData = core::ptr::null_mut::<GroupData>();
    let mut lpPlayer: lpPlayerList = core::ptr::null_mut::<PlayerList>();

    EnterCriticalSection(core::ptr::addr_of_mut!((*lpDP).lock));

    lpPlayer = DP_FindPlayer(lpDP, idPlayer);
    if !lpPlayer.is_null() {
        (*(*lpPlayer).lpPData).lpSPPlayerData = lpData as LPVOID;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*lpDP).lock));
        return DP_OK;
    }

    group = DP_FindAnyGroup(lpDP, idPlayer) as *mut GroupData;
    if !group.is_null() {
        (*group).lpSPPlayerData = lpData as LPVOID;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*lpDP).lock));
        return DP_OK;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*lpDP).lock));

    return DPERR_INVALIDPLAYER;
}

unsafe extern "C" fn DirectPlayEnumerateAW(
    mut lpEnumCallbackA: LPDPENUMDPCALLBACKA,
    mut lpEnumCallbackW: LPDPENUMDPCALLBACKW,
    mut lpContext: LPVOID,
) -> HRESULT {
    let mut connection: *mut DPCONNECTION = core::ptr::null_mut::<DPCONNECTION>();
    let mut connections: *mut list = core::ptr::null_mut::<list>();
    if lpEnumCallbackA.is_none() && lpEnumCallbackW.is_none() {
        return DPERR_INVALIDPARAMS;
    }
    connections = DP_GetConnections();
    connection = ((*connections).next as *mut u8)
        .offset(-(core::mem::offset_of!(DPCONNECTION, entry) as isize))
        as *mut DPCONNECTION;
    while &raw mut (*connection).entry != connections {
        if !(((*connection).flags & DPCONNECTION_DIRECTPLAY) == 0) {
            if lpEnumCallbackA.is_some() {
                if (lpEnumCallbackA.unwrap_unchecked())(
                    &raw mut (*connection).spGuid,
                    (*connection).nameA.__bindgen_anon_1.lpszShortNameA,
                    6,
                    0,
                    lpContext,
                ) == 0
                {
                    break;
                }
            } else if (lpEnumCallbackW.unwrap_unchecked())(
                &raw mut (*connection).spGuid,
                (*connection).name.__bindgen_anon_1.lpszShortName,
                6,
                0,
                lpContext,
            ) == 0
            {
                break;
            }
        }
        connection = ((*connection).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(DPCONNECTION, entry) as isize))
            as *mut DPCONNECTION;
    }
    return DP_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DirectPlayEnumerateA(lpEnumCallback: LPDPENUMDPCALLBACKA, lpContext: LPVOID) -> HRESULT {
    return DirectPlayEnumerateAW(lpEnumCallback, None, lpContext);
}

#[no_mangle]
pub unsafe extern "system" fn DirectPlayEnumerateW(lpEnumCallback: LPDPENUMDPCALLBACKW, lpContext: LPVOID) -> HRESULT {
    return DirectPlayEnumerateAW(None, lpEnumCallback, lpContext);
}
unsafe extern "system" fn cbDPCreateEnumConnections(
    mut lpguidSP: LPCGUID,
    mut lpConnection: LPVOID,
    mut dwConnectionSize: DWORD,
    mut lpName: LPCDPNAME,
    mut dwFlags: DWORD,
    mut lpContext: LPVOID,
) -> BOOL {
    let mut lpData: lpCreateEnumData = lpContext as lpCreateEnumData;
    if IsEqualGUID!(lpguidSP, (*lpData).lpGuid) != false {
        (*lpData).lpConn = malloc(dwConnectionSize as usize) as LPVOID;
        CopyMemory!((*lpData).lpConn, lpConnection, dwConnectionSize as usize);

        /* Found the record that we were looking for */
        return (FALSE) as BOOL;
    }

    /* Haven't found what were looking for yet */
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DirectPlayCreate(
    mut lpGUID: LPGUID,
    mut lplpDP: *mut LPDIRECTPLAY,
    mut pUnk: *mut IUnknown,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut lpDP3A: LPDIRECTPLAY3A = core::ptr::null_mut();
    let mut cbData: CreateEnumData = CreateEnumData {
        lpConn: core::ptr::null_mut(),
        lpGuid: core::ptr::null(),
    };

    if !pUnk.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    if lplpDP.is_null() || lpGUID.is_null() {
        return DPERR_INVALIDPARAMS;
    }

    if dplay_create(
        &raw const IID_IDirectPlay,
        lplpDP as *mut LPVOID,
    ) != DP_OK
    {
        return DPERR_UNAVAILABLE;
    }

    if IsEqualGUID!(&raw const GUID_NULL, lpGUID as *const GUID) != false {
        /* The GUID_NULL means don't bind a service provider. Just return the
           interface as is */
        return DP_OK;
    }

    /* Bind the desired service provider since lpGUID is non NULL */

    /* We're going to use a DP3 interface */
    hr = IDirectPlayX_QueryInterface!(
        *lplpDP,
        &raw const IID_IDirectPlay3A,
        &raw mut lpDP3A as *mut LPVOID,
    );
    if hr < 0 {
        ERR!(
            "Failed to get DP3 interface: %s\n",
            DPLAYX_HresultToString(hr)
        );
        return hr;
    }

    cbData.lpConn = core::ptr::null_mut();
    cbData.lpGuid = lpGUID as LPCGUID;

    /* We were given a service provider, find info about it... */
    hr = IDirectPlayX_EnumConnections!(
        lpDP3A,
        core::ptr::null(),
        { let f: LPDPENUMCONNECTIONSCALLBACK = Some(cbDPCreateEnumConnections); f },
        &raw mut cbData as LPVOID,
        DPCONNECTION_DIRECTPLAY,
    );
    if hr < 0 || cbData.lpConn.is_null() {
        ERR!(
            "Failed to get Enum for SP: %s\n",
            DPLAYX_HresultToString(hr)
        );
        IDirectPlayX_Release!(lpDP3A);
        return DPERR_UNAVAILABLE;
    }

    /* Initialize the service provider */
    hr = IDirectPlayX_InitializeConnection!(
        lpDP3A,
        cbData.lpConn,
        0,
    );
    if hr < 0 {
        ERR!(
            "Failed to Initialize SP: %s\n",
            DPLAYX_HresultToString(hr)
        );
        free(cbData.lpConn as *mut core::ffi::c_void);
        IDirectPlayX_Release!(lpDP3A);
        return hr;
    }

    /* Release our version of the interface now that we're done with it */
    IDirectPlayX_Release!(lpDP3A);
    free(cbData.lpConn as *mut core::ffi::c_void);

    return DP_OK;
}

// COM vtable tables — generated from dplay.c by vtbl_gen.py
/// dplay.c:917 `static const IDirectPlayVtbl dp_vt`  (slot order: rust:types_amd64.rs)
pub static dp_vt: IDirectPlayVtbl = IDirectPlayVtbl {
    QueryInterface: Some(IDirectPlayImpl_QueryInterface),
    AddRef: Some(IDirectPlayImpl_AddRef),
    Release: Some(IDirectPlayImpl_Release),
    AddPlayerToGroup: Some(IDirectPlayImpl_AddPlayerToGroup),
    Close: Some(IDirectPlayImpl_Close),
    CreatePlayer: Some(IDirectPlayImpl_CreatePlayer),
    CreateGroup: Some(IDirectPlayImpl_CreateGroup),
    DeletePlayerFromGroup: Some(IDirectPlayImpl_DeletePlayerFromGroup),
    DestroyPlayer: Some(IDirectPlayImpl_DestroyPlayer),
    DestroyGroup: Some(IDirectPlayImpl_DestroyGroup),
    EnableNewPlayers: Some(IDirectPlayImpl_EnableNewPlayers),
    EnumGroupPlayers: Some(IDirectPlayImpl_EnumGroupPlayers),
    EnumGroups: Some(IDirectPlayImpl_EnumGroups),
    EnumPlayers: Some(IDirectPlayImpl_EnumPlayers),
    EnumSessions: Some(IDirectPlayImpl_EnumSessions),
    GetCaps: Some(IDirectPlayImpl_GetCaps),
    GetMessageCount: Some(IDirectPlayImpl_GetMessageCount),
    GetPlayerCaps: Some(IDirectPlayImpl_GetPlayerCaps),
    GetPlayerName: Some(IDirectPlayImpl_GetPlayerName),
    Initialize: Some(IDirectPlayImpl_Initialize),
    Open: Some(IDirectPlayImpl_Open),
    Receive: Some(IDirectPlayImpl_Receive),
    SaveSession: Some(IDirectPlayImpl_SaveSession),
    Send: Some(IDirectPlayImpl_Send),
    SetPlayerName: Some(IDirectPlayImpl_SetPlayerName),
};

/// dplay.c:6141 `static const IDirectPlay2Vtbl dp2_vt`  (slot order: rust:types_amd64.rs)
pub static dp2_vt: IDirectPlay2Vtbl = IDirectPlay2Vtbl {
    QueryInterface: Some(IDirectPlay2Impl_QueryInterface),
    AddRef: Some(IDirectPlay2Impl_AddRef),
    Release: Some(IDirectPlay2Impl_Release),
    AddPlayerToGroup: Some(IDirectPlay2Impl_AddPlayerToGroup),
    Close: Some(IDirectPlay2Impl_Close),
    CreateGroup: Some(IDirectPlay2Impl_CreateGroup),
    CreatePlayer: Some(IDirectPlay2Impl_CreatePlayer),
    DeletePlayerFromGroup: Some(IDirectPlay2Impl_DeletePlayerFromGroup),
    DestroyGroup: Some(IDirectPlay2Impl_DestroyGroup),
    DestroyPlayer: Some(IDirectPlay2Impl_DestroyPlayer),
    EnumGroupPlayers: Some(IDirectPlay2Impl_EnumGroupPlayers),
    EnumGroups: Some(IDirectPlay2Impl_EnumGroups),
    EnumPlayers: Some(IDirectPlay2Impl_EnumPlayers),
    EnumSessions: Some(IDirectPlay2Impl_EnumSessions),
    GetCaps: Some(IDirectPlay2Impl_GetCaps),
    GetGroupData: Some(IDirectPlay2Impl_GetGroupData),
    GetGroupName: Some(IDirectPlay2Impl_GetGroupName),
    GetMessageCount: Some(IDirectPlay2Impl_GetMessageCount),
    GetPlayerAddress: Some(IDirectPlay2Impl_GetPlayerAddress),
    GetPlayerCaps: Some(IDirectPlay2Impl_GetPlayerCaps),
    GetPlayerData: Some(IDirectPlay2Impl_GetPlayerData),
    GetPlayerName: Some(IDirectPlay2Impl_GetPlayerName),
    GetSessionDesc: Some(IDirectPlay2Impl_GetSessionDesc),
    Initialize: Some(IDirectPlay2Impl_Initialize),
    Open: Some(IDirectPlay2Impl_Open),
    Receive: Some(IDirectPlay2Impl_Receive),
    Send: Some(IDirectPlay2Impl_Send),
    SetGroupData: Some(IDirectPlay2Impl_SetGroupData),
    SetGroupName: Some(IDirectPlay2Impl_SetGroupName),
    SetPlayerData: Some(IDirectPlay2Impl_SetPlayerData),
    SetPlayerName: Some(IDirectPlay2Impl_SetPlayerName),
    SetSessionDesc: Some(IDirectPlay2Impl_SetSessionDesc),
};

/// dplay.c:6177 `static const IDirectPlay2Vtbl dp2A_vt`  (slot order: rust:types_amd64.rs)
pub static dp2A_vt: IDirectPlay2Vtbl = IDirectPlay2Vtbl {
    QueryInterface: Some(IDirectPlay2AImpl_QueryInterface),
    AddRef: Some(IDirectPlay2AImpl_AddRef),
    Release: Some(IDirectPlay2AImpl_Release),
    AddPlayerToGroup: Some(IDirectPlay2AImpl_AddPlayerToGroup),
    Close: Some(IDirectPlay2AImpl_Close),
    CreateGroup: Some(IDirectPlay2AImpl_CreateGroup),
    CreatePlayer: Some(IDirectPlay2AImpl_CreatePlayer),
    DeletePlayerFromGroup: Some(IDirectPlay2AImpl_DeletePlayerFromGroup),
    DestroyGroup: Some(IDirectPlay2AImpl_DestroyGroup),
    DestroyPlayer: Some(IDirectPlay2AImpl_DestroyPlayer),
    EnumGroupPlayers: Some(IDirectPlay2AImpl_EnumGroupPlayers),
    EnumGroups: Some(IDirectPlay2AImpl_EnumGroups),
    EnumPlayers: Some(IDirectPlay2AImpl_EnumPlayers),
    EnumSessions: Some(IDirectPlay2AImpl_EnumSessions),
    GetCaps: Some(IDirectPlay2AImpl_GetCaps),
    GetGroupData: Some(IDirectPlay2AImpl_GetGroupData),
    GetGroupName: Some(IDirectPlay2AImpl_GetGroupName),
    GetMessageCount: Some(IDirectPlay2AImpl_GetMessageCount),
    GetPlayerAddress: Some(IDirectPlay2AImpl_GetPlayerAddress),
    GetPlayerCaps: Some(IDirectPlay2AImpl_GetPlayerCaps),
    GetPlayerData: Some(IDirectPlay2AImpl_GetPlayerData),
    GetPlayerName: Some(IDirectPlay2AImpl_GetPlayerName),
    GetSessionDesc: Some(IDirectPlay2AImpl_GetSessionDesc),
    Initialize: Some(IDirectPlay2AImpl_Initialize),
    Open: Some(IDirectPlay2AImpl_Open),
    Receive: Some(IDirectPlay2AImpl_Receive),
    Send: Some(IDirectPlay2AImpl_Send),
    SetGroupData: Some(IDirectPlay2AImpl_SetGroupData),
    SetGroupName: Some(IDirectPlay2AImpl_SetGroupName),
    SetPlayerData: Some(IDirectPlay2AImpl_SetPlayerData),
    SetPlayerName: Some(IDirectPlay2AImpl_SetPlayerName),
    SetSessionDesc: Some(IDirectPlay2AImpl_SetSessionDesc),
};

/// dplay.c:6213 `static const IDirectPlay3Vtbl dp3_vt`  (slot order: rust:types_amd64.rs)
pub static dp3_vt: IDirectPlay3Vtbl = IDirectPlay3Vtbl {
    QueryInterface: Some(IDirectPlay3Impl_QueryInterface),
    AddRef: Some(IDirectPlay3Impl_AddRef),
    Release: Some(IDirectPlay3Impl_Release),
    AddPlayerToGroup: Some(IDirectPlay3Impl_AddPlayerToGroup),
    Close: Some(IDirectPlay3Impl_Close),
    CreateGroup: Some(IDirectPlay3Impl_CreateGroup),
    CreatePlayer: Some(IDirectPlay3Impl_CreatePlayer),
    DeletePlayerFromGroup: Some(IDirectPlay3Impl_DeletePlayerFromGroup),
    DestroyGroup: Some(IDirectPlay3Impl_DestroyGroup),
    DestroyPlayer: Some(IDirectPlay3Impl_DestroyPlayer),
    EnumGroupPlayers: Some(IDirectPlay3Impl_EnumGroupPlayers),
    EnumGroups: Some(IDirectPlay3Impl_EnumGroups),
    EnumPlayers: Some(IDirectPlay3Impl_EnumPlayers),
    EnumSessions: Some(IDirectPlay3Impl_EnumSessions),
    GetCaps: Some(IDirectPlay3Impl_GetCaps),
    GetGroupData: Some(IDirectPlay3Impl_GetGroupData),
    GetGroupName: Some(IDirectPlay3Impl_GetGroupName),
    GetMessageCount: Some(IDirectPlay3Impl_GetMessageCount),
    GetPlayerAddress: Some(IDirectPlay3Impl_GetPlayerAddress),
    GetPlayerCaps: Some(IDirectPlay3Impl_GetPlayerCaps),
    GetPlayerData: Some(IDirectPlay3Impl_GetPlayerData),
    GetPlayerName: Some(IDirectPlay3Impl_GetPlayerName),
    GetSessionDesc: Some(IDirectPlay3Impl_GetSessionDesc),
    Initialize: Some(IDirectPlay3Impl_Initialize),
    Open: Some(IDirectPlay3Impl_Open),
    Receive: Some(IDirectPlay3Impl_Receive),
    Send: Some(IDirectPlay3Impl_Send),
    SetGroupData: Some(IDirectPlay3Impl_SetGroupData),
    SetGroupName: Some(IDirectPlay3Impl_SetGroupName),
    SetPlayerData: Some(IDirectPlay3Impl_SetPlayerData),
    SetPlayerName: Some(IDirectPlay3Impl_SetPlayerName),
    SetSessionDesc: Some(IDirectPlay3Impl_SetSessionDesc),
    AddGroupToGroup: Some(IDirectPlay3Impl_AddGroupToGroup),
    CreateGroupInGroup: Some(IDirectPlay3Impl_CreateGroupInGroup),
    DeleteGroupFromGroup: Some(IDirectPlay3Impl_DeleteGroupFromGroup),
    EnumConnections: Some(IDirectPlay3Impl_EnumConnections),
    EnumGroupsInGroup: Some(IDirectPlay3Impl_EnumGroupsInGroup),
    GetGroupConnectionSettings: Some(IDirectPlay3Impl_GetGroupConnectionSettings),
    InitializeConnection: Some(IDirectPlay3Impl_InitializeConnection),
    SecureOpen: Some(IDirectPlay3Impl_SecureOpen),
    SendChatMessage: Some(IDirectPlay3Impl_SendChatMessage),
    SetGroupConnectionSettings: Some(IDirectPlay3Impl_SetGroupConnectionSettings),
    StartSession: Some(IDirectPlay3Impl_StartSession),
    GetGroupFlags: Some(IDirectPlay3Impl_GetGroupFlags),
    GetGroupParent: Some(IDirectPlay3Impl_GetGroupParent),
    GetPlayerAccount: Some(IDirectPlay3Impl_GetPlayerAccount),
    GetPlayerFlags: Some(IDirectPlay3Impl_GetPlayerFlags),
};

/// dplay.c:6264 `static const IDirectPlay3Vtbl dp3A_vt`  (slot order: rust:types_amd64.rs)
pub static dp3A_vt: IDirectPlay3Vtbl = IDirectPlay3Vtbl {
    QueryInterface: Some(IDirectPlay3AImpl_QueryInterface),
    AddRef: Some(IDirectPlay3AImpl_AddRef),
    Release: Some(IDirectPlay3AImpl_Release),
    AddPlayerToGroup: Some(IDirectPlay3AImpl_AddPlayerToGroup),
    Close: Some(IDirectPlay3AImpl_Close),
    CreateGroup: Some(IDirectPlay3AImpl_CreateGroup),
    CreatePlayer: Some(IDirectPlay3AImpl_CreatePlayer),
    DeletePlayerFromGroup: Some(IDirectPlay3AImpl_DeletePlayerFromGroup),
    DestroyGroup: Some(IDirectPlay3AImpl_DestroyGroup),
    DestroyPlayer: Some(IDirectPlay3AImpl_DestroyPlayer),
    EnumGroupPlayers: Some(IDirectPlay3AImpl_EnumGroupPlayers),
    EnumGroups: Some(IDirectPlay3AImpl_EnumGroups),
    EnumPlayers: Some(IDirectPlay3AImpl_EnumPlayers),
    EnumSessions: Some(IDirectPlay3AImpl_EnumSessions),
    GetCaps: Some(IDirectPlay3AImpl_GetCaps),
    GetGroupData: Some(IDirectPlay3AImpl_GetGroupData),
    GetGroupName: Some(IDirectPlay3AImpl_GetGroupName),
    GetMessageCount: Some(IDirectPlay3AImpl_GetMessageCount),
    GetPlayerAddress: Some(IDirectPlay3AImpl_GetPlayerAddress),
    GetPlayerCaps: Some(IDirectPlay3AImpl_GetPlayerCaps),
    GetPlayerData: Some(IDirectPlay3AImpl_GetPlayerData),
    GetPlayerName: Some(IDirectPlay3AImpl_GetPlayerName),
    GetSessionDesc: Some(IDirectPlay3AImpl_GetSessionDesc),
    Initialize: Some(IDirectPlay3AImpl_Initialize),
    Open: Some(IDirectPlay3AImpl_Open),
    Receive: Some(IDirectPlay3AImpl_Receive),
    Send: Some(IDirectPlay3AImpl_Send),
    SetGroupData: Some(IDirectPlay3AImpl_SetGroupData),
    SetGroupName: Some(IDirectPlay3AImpl_SetGroupName),
    SetPlayerData: Some(IDirectPlay3AImpl_SetPlayerData),
    SetPlayerName: Some(IDirectPlay3AImpl_SetPlayerName),
    SetSessionDesc: Some(IDirectPlay3AImpl_SetSessionDesc),
    AddGroupToGroup: Some(IDirectPlay3AImpl_AddGroupToGroup),
    CreateGroupInGroup: Some(IDirectPlay3AImpl_CreateGroupInGroup),
    DeleteGroupFromGroup: Some(IDirectPlay3AImpl_DeleteGroupFromGroup),
    EnumConnections: Some(IDirectPlay3AImpl_EnumConnections),
    EnumGroupsInGroup: Some(IDirectPlay3AImpl_EnumGroupsInGroup),
    GetGroupConnectionSettings: Some(IDirectPlay3AImpl_GetGroupConnectionSettings),
    InitializeConnection: Some(IDirectPlay3AImpl_InitializeConnection),
    SecureOpen: Some(IDirectPlay3AImpl_SecureOpen),
    SendChatMessage: Some(IDirectPlay3AImpl_SendChatMessage),
    SetGroupConnectionSettings: Some(IDirectPlay3AImpl_SetGroupConnectionSettings),
    StartSession: Some(IDirectPlay3AImpl_StartSession),
    GetGroupFlags: Some(IDirectPlay3AImpl_GetGroupFlags),
    GetGroupParent: Some(IDirectPlay3AImpl_GetGroupParent),
    GetPlayerAccount: Some(IDirectPlay3AImpl_GetPlayerAccount),
    GetPlayerFlags: Some(IDirectPlay3AImpl_GetPlayerFlags),
};

/// dplay.c:6315 `static const IDirectPlay4Vtbl dp4_vt`  (slot order: rust:types_amd64.rs)
pub static dp4_vt: IDirectPlay4Vtbl = IDirectPlay4Vtbl {
    QueryInterface: Some(IDirectPlay4Impl_QueryInterface),
    AddRef: Some(IDirectPlay4Impl_AddRef),
    Release: Some(IDirectPlay4Impl_Release),
    AddPlayerToGroup: Some(IDirectPlay4Impl_AddPlayerToGroup),
    Close: Some(IDirectPlay4Impl_Close),
    CreateGroup: Some(IDirectPlay4Impl_CreateGroup),
    CreatePlayer: Some(IDirectPlay4Impl_CreatePlayer),
    DeletePlayerFromGroup: Some(IDirectPlay4Impl_DeletePlayerFromGroup),
    DestroyGroup: Some(IDirectPlay4Impl_DestroyGroup),
    DestroyPlayer: Some(IDirectPlay4Impl_DestroyPlayer),
    EnumGroupPlayers: Some(IDirectPlay4Impl_EnumGroupPlayers),
    EnumGroups: Some(IDirectPlay4Impl_EnumGroups),
    EnumPlayers: Some(IDirectPlay4Impl_EnumPlayers),
    EnumSessions: Some(IDirectPlay4Impl_EnumSessions),
    GetCaps: Some(IDirectPlay4Impl_GetCaps),
    GetGroupData: Some(IDirectPlay4Impl_GetGroupData),
    GetGroupName: Some(IDirectPlay4Impl_GetGroupName),
    GetMessageCount: Some(IDirectPlay4Impl_GetMessageCount),
    GetPlayerAddress: Some(IDirectPlay4Impl_GetPlayerAddress),
    GetPlayerCaps: Some(IDirectPlay4Impl_GetPlayerCaps),
    GetPlayerData: Some(IDirectPlay4Impl_GetPlayerData),
    GetPlayerName: Some(IDirectPlay4Impl_GetPlayerName),
    GetSessionDesc: Some(IDirectPlay4Impl_GetSessionDesc),
    Initialize: Some(IDirectPlay4Impl_Initialize),
    Open: Some(IDirectPlay4Impl_Open),
    Receive: Some(IDirectPlay4Impl_Receive),
    Send: Some(IDirectPlay4Impl_Send),
    SetGroupData: Some(IDirectPlay4Impl_SetGroupData),
    SetGroupName: Some(IDirectPlay4Impl_SetGroupName),
    SetPlayerData: Some(IDirectPlay4Impl_SetPlayerData),
    SetPlayerName: Some(IDirectPlay4Impl_SetPlayerName),
    SetSessionDesc: Some(IDirectPlay4Impl_SetSessionDesc),
    AddGroupToGroup: Some(IDirectPlay4Impl_AddGroupToGroup),
    CreateGroupInGroup: Some(IDirectPlay4Impl_CreateGroupInGroup),
    DeleteGroupFromGroup: Some(IDirectPlay4Impl_DeleteGroupFromGroup),
    EnumConnections: Some(IDirectPlay4Impl_EnumConnections),
    EnumGroupsInGroup: Some(IDirectPlay4Impl_EnumGroupsInGroup),
    GetGroupConnectionSettings: Some(IDirectPlay4Impl_GetGroupConnectionSettings),
    InitializeConnection: Some(IDirectPlay4Impl_InitializeConnection),
    SecureOpen: Some(IDirectPlay4Impl_SecureOpen),
    SendChatMessage: Some(IDirectPlay4Impl_SendChatMessage),
    SetGroupConnectionSettings: Some(IDirectPlay4Impl_SetGroupConnectionSettings),
    StartSession: Some(IDirectPlay4Impl_StartSession),
    GetGroupFlags: Some(IDirectPlay4Impl_GetGroupFlags),
    GetGroupParent: Some(IDirectPlay4Impl_GetGroupParent),
    GetPlayerAccount: Some(IDirectPlay4Impl_GetPlayerAccount),
    GetPlayerFlags: Some(IDirectPlay4Impl_GetPlayerFlags),
    GetGroupOwner: Some(IDirectPlay4Impl_GetGroupOwner),
    SetGroupOwner: Some(IDirectPlay4Impl_SetGroupOwner),
    SendEx: Some(IDirectPlay4Impl_SendEx),
    GetMessageQueue: Some(IDirectPlay4Impl_GetMessageQueue),
    CancelMessage: Some(IDirectPlay4Impl_CancelMessage),
    CancelPriority: Some(IDirectPlay4Impl_CancelPriority),
};

/// dplay.c:6372 `static const IDirectPlay4Vtbl dp4A_vt`  (slot order: rust:types_amd64.rs)
pub static dp4A_vt: IDirectPlay4Vtbl = IDirectPlay4Vtbl {
    QueryInterface: Some(IDirectPlay4AImpl_QueryInterface),
    AddRef: Some(IDirectPlay4AImpl_AddRef),
    Release: Some(IDirectPlay4AImpl_Release),
    AddPlayerToGroup: Some(IDirectPlay4AImpl_AddPlayerToGroup),
    Close: Some(IDirectPlay4AImpl_Close),
    CreateGroup: Some(IDirectPlay4AImpl_CreateGroup),
    CreatePlayer: Some(IDirectPlay4AImpl_CreatePlayer),
    DeletePlayerFromGroup: Some(IDirectPlay4AImpl_DeletePlayerFromGroup),
    DestroyGroup: Some(IDirectPlay4AImpl_DestroyGroup),
    DestroyPlayer: Some(IDirectPlay4AImpl_DestroyPlayer),
    EnumGroupPlayers: Some(IDirectPlay4AImpl_EnumGroupPlayers),
    EnumGroups: Some(IDirectPlay4AImpl_EnumGroups),
    EnumPlayers: Some(IDirectPlay4AImpl_EnumPlayers),
    EnumSessions: Some(IDirectPlay4AImpl_EnumSessions),
    GetCaps: Some(IDirectPlay4AImpl_GetCaps),
    GetGroupData: Some(IDirectPlay4AImpl_GetGroupData),
    GetGroupName: Some(IDirectPlay4AImpl_GetGroupName),
    GetMessageCount: Some(IDirectPlay4AImpl_GetMessageCount),
    GetPlayerAddress: Some(IDirectPlay4AImpl_GetPlayerAddress),
    GetPlayerCaps: Some(IDirectPlay4AImpl_GetPlayerCaps),
    GetPlayerData: Some(IDirectPlay4AImpl_GetPlayerData),
    GetPlayerName: Some(IDirectPlay4AImpl_GetPlayerName),
    GetSessionDesc: Some(IDirectPlay4AImpl_GetSessionDesc),
    Initialize: Some(IDirectPlay4AImpl_Initialize),
    Open: Some(IDirectPlay4AImpl_Open),
    Receive: Some(IDirectPlay4AImpl_Receive),
    Send: Some(IDirectPlay4AImpl_Send),
    SetGroupData: Some(IDirectPlay4AImpl_SetGroupData),
    SetGroupName: Some(IDirectPlay4AImpl_SetGroupName),
    SetPlayerData: Some(IDirectPlay4AImpl_SetPlayerData),
    SetPlayerName: Some(IDirectPlay4AImpl_SetPlayerName),
    SetSessionDesc: Some(IDirectPlay4AImpl_SetSessionDesc),
    AddGroupToGroup: Some(IDirectPlay4AImpl_AddGroupToGroup),
    CreateGroupInGroup: Some(IDirectPlay4AImpl_CreateGroupInGroup),
    DeleteGroupFromGroup: Some(IDirectPlay4AImpl_DeleteGroupFromGroup),
    EnumConnections: Some(IDirectPlay4AImpl_EnumConnections),
    EnumGroupsInGroup: Some(IDirectPlay4AImpl_EnumGroupsInGroup),
    GetGroupConnectionSettings: Some(IDirectPlay4AImpl_GetGroupConnectionSettings),
    InitializeConnection: Some(IDirectPlay4AImpl_InitializeConnection),
    SecureOpen: Some(IDirectPlay4AImpl_SecureOpen),
    SendChatMessage: Some(IDirectPlay4AImpl_SendChatMessage),
    SetGroupConnectionSettings: Some(IDirectPlay4AImpl_SetGroupConnectionSettings),
    StartSession: Some(IDirectPlay4AImpl_StartSession),
    GetGroupFlags: Some(IDirectPlay4AImpl_GetGroupFlags),
    GetGroupParent: Some(IDirectPlay4AImpl_GetGroupParent),
    GetPlayerAccount: Some(IDirectPlay4AImpl_GetPlayerAccount),
    GetPlayerFlags: Some(IDirectPlay4AImpl_GetPlayerFlags),
    GetGroupOwner: Some(IDirectPlay4AImpl_GetGroupOwner),
    SetGroupOwner: Some(IDirectPlay4AImpl_SetGroupOwner),
    SendEx: Some(IDirectPlay4AImpl_SendEx),
    GetMessageQueue: Some(IDirectPlay4AImpl_GetMessageQueue),
    CancelMessage: Some(IDirectPlay4AImpl_CancelMessage),
    CancelPriority: Some(IDirectPlay4AImpl_CancelPriority),
};

// dplayx_queue.h's DPQ_DECL_DELETECB: `void name( LPVOID elem )`. Hand-written: the
// macro-headed definition is outside what the translator extracts. dplobby.c uses it too.
pub unsafe extern "C" fn cbDeleteElemFromHeap(elem: LPVOID) {
    free(elem);
}
