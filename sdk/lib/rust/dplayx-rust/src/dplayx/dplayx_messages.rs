use crate::dplayx::dplayx_global::DPLAYX_HresultToString;
use crate::dplayx::dplay::DP_AddPlayerToGroup;
use crate::dplayx::dplay::DP_CreateGroup;
use crate::dplayx::dplay::DP_CreatePlayer;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const __WINE_DEFAULT_DEBUG_CHANNEL_NAME: &[u8] = b"dplay\0";

#[repr(C)]
pub struct MSGTHREADINFO {
    pub hStart: HANDLE,
    pub hDeath: HANDLE,
    pub hSettingRead: HANDLE,
    pub hNotifyEvent: HANDLE,
}
pub type LPMSGTHREADINFO = *mut MSGTHREADINFO;
#[no_mangle]
pub unsafe extern "C" fn CreateLobbyMessageReceptionThread(mut hNotifyEvent: HANDLE, mut hStart: HANDLE, mut hDeath: HANDLE, mut hConnRead: HANDLE) -> DWORD {
    let mut dwMsgThreadId: DWORD = 0;
    let mut lpThreadInfo: LPMSGTHREADINFO = core::ptr::null_mut();
    let mut hThread: HANDLE = core::ptr::null_mut();

    lpThreadInfo = malloc(core::mem::size_of::<MSGTHREADINFO>() as usize) as LPMSGTHREADINFO;
    if lpThreadInfo.is_null() {
        return 0;
    }

    'error: {
        /* The notify event may or may not exist. Depends if async comm or not */
        if !hNotifyEvent.is_null()
            && DuplicateHandle(
                GetCurrentProcess(),
                hNotifyEvent,
                GetCurrentProcess(),
                core::ptr::addr_of_mut!((*lpThreadInfo).hNotifyEvent),
                0,
                (FALSE) as BOOL,
                DUPLICATE_SAME_ACCESS,
            ) == 0
        {
            ERR!("Unable to duplicate event handle\n");
            break 'error;
        }

        /* These 3 handles don't need to be duplicated because we don't keep a
         * reference to them where they're created. They're created specifically
         * for the message thread
         */
        (*lpThreadInfo).hStart = hStart;
        (*lpThreadInfo).hDeath = hDeath;
        (*lpThreadInfo).hSettingRead = hConnRead;

        hThread = CreateThread(
            core::ptr::null_mut(),                 /* Security attribs */
            0,                /* Stack */
            Some(DPL_MSG_ThreadMain), /* Msg reception function */
            lpThreadInfo as LPVOID,                /* Msg reception func parameter */
            0,                /* Flags */
            core::ptr::addr_of_mut!(dwMsgThreadId), /* Updated with thread id */
        );
        if hThread.is_null() {
            ERR!("Unable to create msg thread\n");
            break 'error;
        }

        CloseHandle(hThread);

        return dwMsgThreadId;
    }

    free(lpThreadInfo as *mut core::ffi::c_void);

    return 0;
}

unsafe extern "system" fn DPL_MSG_ThreadMain(lpContext: LPVOID) -> DWORD {
    let mut lpThreadInfo: LPMSGTHREADINFO = lpContext as LPMSGTHREADINFO;
    let mut dwWaitResult: DWORD;

    'end_of_thread: {
        /* Wait to ensure that the lobby application is started w/ 1 min timeout */
        dwWaitResult = WaitForSingleObject((*lpThreadInfo).hStart, 10000 /* 10 sec */);
        if dwWaitResult == WAIT_TIMEOUT {
            break 'end_of_thread;
        }

        /* Close this handle as it's not needed anymore */
        CloseHandle((*lpThreadInfo).hStart);
        (*lpThreadInfo).hStart = core::ptr::null_mut();

        /* Wait until the lobby knows what it is */
        dwWaitResult = WaitForSingleObject((*lpThreadInfo).hSettingRead, INFINITE);
        if dwWaitResult == WAIT_TIMEOUT {
            ERR!("App Read connection setting timeout fail (0x%08lx)\n", dwWaitResult);
        }

        /* Close this handle as it's not needed anymore */
        CloseHandle((*lpThreadInfo).hSettingRead);
        (*lpThreadInfo).hSettingRead = core::ptr::null_mut();

        loop {
            let mut lobbyMsg: MSG = core::mem::zeroed();
            GetMessageW(
                core::ptr::addr_of_mut!(lobbyMsg),
                core::ptr::null_mut(),
                0,
                0,
            );
        }
    }

    TRACE!("Msg thread exiting!\n");
    free(lpThreadInfo as *mut core::ffi::c_void);

    return 0;
}

unsafe extern "C" fn DP_MSG_BuildAndLinkReplyStruct(
    mut This: *mut IDirectPlayImpl,
    mut lpReplyStructList: *mut DP_MSG_REPLY_STRUCT_LIST,
    mut replyCommandIds: *mut WORD,
    mut replyCommandIdCount: DWORD,
) -> HANDLE {
    (*lpReplyStructList).replyExpected.hReceipt = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
    );
    (*lpReplyStructList).replyExpected.expectedReplies = replyCommandIds;
    (*lpReplyStructList).replyExpected.expectedReplyCount = replyCommandIdCount;
    (*lpReplyStructList).replyExpected.lpReplyMsg = core::ptr::null_mut();
    (*lpReplyStructList).replyExpected.dwMsgBodySize = 0;

    /* Insert into the message queue while locked */
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    DPQ_INSERT!(
        (*(*This).dp2).repliesExpected,
        lpReplyStructList,
        repliesExpected
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return (*lpReplyStructList).replyExpected.hReceipt;
}

unsafe extern "C" fn DP_MSG_FindAndUnlinkReplyStruct(
    mut This: *mut IDirectPlayImpl,
    mut commandId: WORD,
) -> *mut DP_MSG_REPLY_STRUCT_LIST {
    let mut reply: *mut DP_MSG_REPLY_STRUCT_LIST = core::ptr::null_mut();
    let mut i: DWORD;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    reply = DPQ_FIRST!((*(*This).dp2).repliesExpected) as *mut DP_MSG_REPLY_STRUCT_LIST;
    while !reply.is_null() {
        i = 0;
        while i < (*reply).replyExpected.expectedReplyCount {
            if *(*reply).replyExpected.expectedReplies.offset(i as isize) == commandId {
                DPQ_REMOVE!((*(*This).dp2).repliesExpected, reply, repliesExpected);
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
                return reply;
            }
            i = i.wrapping_add(1);
        }
        reply = DPQ_NEXT!((*reply).repliesExpected) as *mut DP_MSG_REPLY_STRUCT_LIST;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return core::ptr::null_mut();
}

unsafe extern "C" fn DP_MSG_UnlinkReplyStruct(This: *mut IDirectPlayImpl, lpReplyStructList: *mut DP_MSG_REPLY_STRUCT_LIST) {
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    DPQ_REMOVE!((*(*This).dp2).repliesExpected, lpReplyStructList, repliesExpected);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
}

unsafe extern "C" fn DP_MSG_CleanReplyStruct(
    lpReplyStructList: LPDP_MSG_REPLY_STRUCT_LIST,
    lplpReplyMsg: *mut LPVOID,
    lpdwMsgBodySize: LPDWORD,
    replyMsgHeader: *mut *mut core::ffi::c_void,
) {
    CloseHandle((*lpReplyStructList).replyExpected.hReceipt);

    *lplpReplyMsg = (*lpReplyStructList).replyExpected.lpReplyMsg;
    *lpdwMsgBodySize = (*lpReplyStructList).replyExpected.dwMsgBodySize;
    *replyMsgHeader = (*lpReplyStructList).replyExpected.replyMsgHeader;
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_ComputeMessageSize( buffers: *mut SGBUFFER, bufferCount: DWORD ) -> DWORD {
    let mut size: DWORD = 0;
    let mut i: DWORD;
    i = 0;
    while i < bufferCount {
        size = size.wrapping_add((*buffers.offset(i as isize)).len);
        i = i.wrapping_add(1);
    }
    return size;
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_SendRequestPlayerId(
    mut This: *mut IDirectPlayImpl,
    mut dwFlags: DWORD,
    mut lpdpidAllocatedId: *mut DPID,
) -> HRESULT {
    let mut lpMsg: LPVOID = core::ptr::null_mut::<core::ffi::c_void>();
    let mut msgHeader: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();
    let mut msgBody: DPMSG_REQUESTNEWPLAYERID = core::mem::zeroed();
    let mut dwMsgSize: DWORD = 0;
    let mut hr: HRESULT = DP_OK;

    /* Compose dplay message envelope */
    msgBody.envelope.dwMagic = DPMSGMAGIC_DPLAYMSG;
    msgBody.envelope.wCommandId = (DPMSGCMD_REQUESTNEWPLAYERID as u16);
    msgBody.envelope.wVersion = (DPMSGVER_DP6 as u16);

    /* Compose the body of the message */
    msgBody.dwFlags = dwFlags;

    /* Send the message */
    {
        let mut replyCommand: WORD = (DPMSGCMD_NEWPLAYERIDREPLY) as WORD;
        let mut buffers: [SGBUFFER; 2] = core::mem::zeroed();
        let mut data: DPSP_SENDEXDATA = core::mem::zeroed();

        buffers[0].len = (*(*This).dp2).spData.dwSPHeaderSize as UINT;
        buffers[1].len =
            core::mem::size_of::<DPMSG_REQUESTNEWPLAYERID>() as UINT;
        buffers[1].pData =
            core::ptr::addr_of_mut!(msgBody) as *mut UCHAR as PUCHAR;

        data.lpISP = (*(*This).dp2).spData.lpISP;
        data.dwFlags = DPSEND_GUARANTEED;
        data.idPlayerTo = 0; /* Name server */
        data.idPlayerFrom = 0; /* Sending from DP */
        data.lpSendBuffers = core::ptr::addr_of_mut!(buffers) as *mut SGBUFFER as LPSGBUFFER;
        data.cBuffers = ARRAYSIZE!(buffers) as DWORD;
        data.dwMessageSize = DP_MSG_ComputeMessageSize(data.lpSendBuffers as *mut SGBUFFER, data.cBuffers);
        data.bSystemMessage = (TRUE as i32); /* Allow reply to be sent */

        hr = DP_MSG_ExpectReply(
            This,
            core::ptr::addr_of_mut!(data),
            DPMSG_DEFAULT_WAIT_TIME,
            core::ptr::addr_of_mut!(replyCommand),
            1,
            core::ptr::addr_of_mut!(lpMsg),
            core::ptr::addr_of_mut!(dwMsgSize),
            core::ptr::addr_of_mut!(msgHeader),
        );
    }

    /* Need to examine the data and extract the new player id */
    if hr >= 0 {
        let mut lpcReply: LPCDPMSG_NEWPLAYERIDREPLY = core::ptr::null::<DPMSG_NEWPLAYERIDREPLY>();

        if (dwMsgSize as usize) < core::mem::size_of::<DPMSG_NEWPLAYERIDREPLY>() as usize {
            free(msgHeader);
            free(lpMsg as *mut core::ffi::c_void);
            return DPERR_GENERIC;
        }
        lpcReply = lpMsg as LPCDPMSG_NEWPLAYERIDREPLY;

        if (*lpcReply).result < 0 {
            hr = (*lpcReply).result;
            free(msgHeader);
            free(lpMsg as *mut core::ffi::c_void);
            return hr;
        }

        *lpdpidAllocatedId = (*lpcReply).dpidNewPlayerId;

        free(msgHeader);
        free(lpMsg as *mut core::ffi::c_void);
    }

    return hr;
}

unsafe extern "C" fn DP_MSG_ReadString(
    mut data: *mut ::core::ffi::c_char,
    mut inoutOffset: *mut DWORD,
    mut maxSize: DWORD,
    mut string: *mut *mut WCHAR,
) -> HRESULT {
    let mut offset: DWORD = *inoutOffset;
    let mut maxLength: DWORD = 0;
    let mut length: DWORD = 0;
    if maxSize.wrapping_sub(offset) < core::mem::size_of::<WCHAR>() as DWORD {
        return DPERR_GENERIC;
    }
    maxLength = maxSize.wrapping_sub(offset) / core::mem::size_of::<WCHAR>() as DWORD;
    length = wcsnlen(
        data.offset(offset as isize) as *mut WCHAR,
        maxLength as usize,
    ) as DWORD;
    if length == maxLength {
        return DPERR_GENERIC;
    }
    *string = data.offset(offset as isize) as *mut WCHAR;
    *inoutOffset = offset.wrapping_add(
        (length.wrapping_add(1 as DWORD) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
    );

    return DP_OK;
}

unsafe extern "C" fn DP_MSG_ReadSizedString(data: *mut core::ffi::c_char, inoutOffset: *mut DWORD, maxSize: DWORD, size: DWORD, string: *mut *mut WCHAR) -> HRESULT {
    let length: DWORD = (size / core::mem::size_of::<WCHAR>() as DWORD).wrapping_sub(1);
    let offset: DWORD = *inoutOffset;

    if maxSize.wrapping_sub(offset) < size {
        return DPERR_GENERIC;
    }

    if *(data.add(offset as usize) as *mut WCHAR).add(length as usize) != 0x0000u16 {
        return DPERR_GENERIC;
    }

    *string = data.add(offset as usize) as *mut WCHAR;
    *inoutOffset = offset.wrapping_add(size);

    return DP_OK;
}

unsafe extern "C" fn DP_MSG_ReadInteger(
    data: *mut ::core::ffi::c_char,
    inoutOffset: *mut DWORD,
    maxSize: DWORD,
    size: DWORD,
    value: *mut DWORD,
) -> HRESULT {
    let offset: DWORD = *inoutOffset;

    match size {
        0 => {
            *value = 0 as DWORD;
        }
        1 => {
            if maxSize.wrapping_sub(offset) < 1 as DWORD {
                return DPERR_GENERIC;
            }
            *value = core::ptr::read_unaligned(data.offset(offset as isize) as *const BYTE) as DWORD;
            *inoutOffset = offset.wrapping_add(1 as DWORD);
        }
        2 => {
            if maxSize.wrapping_sub(offset) < 2 as DWORD {
                return DPERR_GENERIC;
            }
            *value = core::ptr::read_unaligned(data.offset(offset as isize) as *const WORD) as DWORD;
            *inoutOffset = offset.wrapping_add(2 as DWORD);
        }
        3 => {
            if maxSize.wrapping_sub(offset) < 4 as DWORD {
                return DPERR_GENERIC;
            }
            *value = core::ptr::read_unaligned(data.offset(offset as isize) as *const DWORD);
            *inoutOffset = offset.wrapping_add(4 as DWORD);
        }
        _ => {}
    }

    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_ReadPackedPlayer(
    data: *mut core::ffi::c_char,
    inoutOffset: *mut DWORD,
    maxSize: DWORD,
    playerInfo: *mut DPPLAYERINFO,
) -> HRESULT {
    let mut packedPlayer: *mut DPLAYI_PACKEDPLAYER = core::ptr::null_mut();
    let mut offset: DWORD = *inoutOffset;
    let mut hr: HRESULT = 0;

    memset(
        playerInfo as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<DPPLAYERINFO>() as usize,
    );

    if ((maxSize.wrapping_sub(offset)) as usize) < core::mem::size_of::<DPLAYI_PACKEDPLAYER>() as usize {
        return DPERR_GENERIC;
    }
    packedPlayer = data.offset(offset as isize) as *mut core::ffi::c_char as *mut DPLAYI_PACKEDPLAYER;
    offset = (offset as u64)
        .wrapping_add(core::mem::size_of::<DPLAYI_PACKEDPLAYER>() as u64) as DWORD;

    (*playerInfo).flags = (*packedPlayer).flags;
    (*playerInfo).id = (*packedPlayer).id;
    (*playerInfo).versionOrSystemPlayerId = (*packedPlayer).version;
    (*playerInfo).playerDataLength = (*packedPlayer).playerDataLength;
    (*playerInfo).spDataLength = (*packedPlayer).spDataLength;
    (*playerInfo).playerCount = (*packedPlayer).playerCount;
    (*playerInfo).parentId = (*packedPlayer).parentId;

    if (*packedPlayer).shortNameLength != 0 {
        hr = DP_MSG_ReadSizedString(
            data,
            core::ptr::addr_of_mut!(offset),
            maxSize,
            (*packedPlayer).shortNameLength,
            core::ptr::addr_of_mut!((*playerInfo).name.__bindgen_anon_1.lpszShortName),
        );
        if hr < 0 {
            return hr;
        }
    }

    if (*packedPlayer).longNameLength != 0 {
        hr = DP_MSG_ReadSizedString(
            data,
            core::ptr::addr_of_mut!(offset),
            maxSize,
            (*packedPlayer).longNameLength,
            core::ptr::addr_of_mut!((*playerInfo).name.__bindgen_anon_2.lpszLongName),
        );
        if hr < 0 {
            return hr;
        }
    }

    if (*playerInfo).spDataLength != 0 {
        if maxSize.wrapping_sub(offset) < (*playerInfo).spDataLength {
            return DPERR_GENERIC;
        }
        (*playerInfo).spData =
            data.offset(offset as isize) as *mut core::ffi::c_char as *mut core::ffi::c_void;
        offset = offset.wrapping_add((*playerInfo).spDataLength);
    }

    if (*playerInfo).playerDataLength != 0 {
        if maxSize.wrapping_sub(offset) < (*playerInfo).playerDataLength {
            return DPERR_GENERIC;
        }
        (*playerInfo).playerData =
            data.offset(offset as isize) as *mut core::ffi::c_char as *mut core::ffi::c_void;
        offset = offset.wrapping_add((*playerInfo).playerDataLength);
    }

    if (*playerInfo).playerCount != 0 {
        if (UINT_MAX as usize).wrapping_div(core::mem::size_of::<DPID>() as usize)
            < (*playerInfo).playerCount as usize
        {
            return DPERR_GENERIC;
        }
        if ((maxSize.wrapping_sub(offset)) as usize)
            < ((*playerInfo).playerCount as usize)
                .wrapping_mul(core::mem::size_of::<DPID>() as usize)
        {
            return DPERR_GENERIC;
        }
        (*playerInfo).playerIds =
            data.offset(offset as isize) as *mut core::ffi::c_char as *mut DPID;
        offset = (offset as u64).wrapping_add(
            ((*playerInfo).playerCount as u64)
                .wrapping_mul(core::mem::size_of::<DPID>() as u64),
        ) as DWORD;
    }

    *inoutOffset = offset;

    return S_OK;
}

unsafe extern "C" fn DP_MSG_ReadSuperPackedPlayer(
    data: *mut ::core::ffi::c_char,
    inoutOffset: *mut DWORD,
    maxSize: DWORD,
    playerInfo: *mut DPPLAYERINFO,
) -> HRESULT {
    let mut packedPlayer: *mut DPLAYI_SUPERPACKEDPLAYER = ::core::ptr::null_mut();
    let mut offset: DWORD = *inoutOffset;
    let mut hr: HRESULT = 0;

    memset(
        playerInfo as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<DPPLAYERINFO>() as usize,
    );

    if (maxSize.wrapping_sub(offset) as usize) < ::core::mem::size_of::<DPLAYI_SUPERPACKEDPLAYER>() as usize {
        return DPERR_GENERIC;
    }
    packedPlayer = data.add(offset as usize) as *mut DPLAYI_SUPERPACKEDPLAYER;
    offset = (offset as usize).wrapping_add(::core::mem::size_of::<DPLAYI_SUPERPACKEDPLAYER>() as usize) as DWORD;

    (*playerInfo).flags = (*packedPlayer).flags;
    (*playerInfo).id = (*packedPlayer).id;
    (*playerInfo).versionOrSystemPlayerId = (*packedPlayer).versionOrSystemPlayerId;

    if ((*packedPlayer).infoMask & (DPLAYI_SUPERPACKEDPLAYER_SHORT_NAME_PRESENT as DWORD)) != 0 {
        hr = DP_MSG_ReadString(
            data,
            ::core::ptr::addr_of_mut!(offset),
            maxSize,
            ::core::ptr::addr_of_mut!((*playerInfo).name.__bindgen_anon_1.lpszShortName),
        );
        if hr < 0 {
            return hr;
        }
    }

    if ((*packedPlayer).infoMask & (DPLAYI_SUPERPACKEDPLAYER_LONG_NAME_PRESENT as DWORD)) != 0 {
        hr = DP_MSG_ReadString(
            data,
            ::core::ptr::addr_of_mut!(offset),
            maxSize,
            ::core::ptr::addr_of_mut!((*playerInfo).name.__bindgen_anon_2.lpszLongName),
        );
        if hr < 0 {
            return hr;
        }
    }

    hr = DP_MSG_ReadInteger(
        data,
        ::core::ptr::addr_of_mut!(offset),
        maxSize,
        DPLAYI_SUPERPACKEDPLAYER_PLAYER_DATA_LENGTH_SIZE!((*packedPlayer).infoMask),
        ::core::ptr::addr_of_mut!((*playerInfo).playerDataLength),
    );
    if hr < 0 {
        return hr;
    }

    if (*playerInfo).playerDataLength != 0 {
        if maxSize.wrapping_sub(offset) < (*playerInfo).playerDataLength {
            return DPERR_GENERIC;
        }
        (*playerInfo).playerData =
            data.add(offset as usize) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
        offset = offset.wrapping_add((*playerInfo).playerDataLength);
    }

    hr = DP_MSG_ReadInteger(
        data,
        ::core::ptr::addr_of_mut!(offset),
        maxSize,
        DPLAYI_SUPERPACKEDPLAYER_SP_DATA_LENGTH_SIZE!((*packedPlayer).infoMask),
        ::core::ptr::addr_of_mut!((*playerInfo).spDataLength),
    );
    if hr < 0 {
        return hr;
    }

    if (*playerInfo).spDataLength != 0 {
        if maxSize.wrapping_sub(offset) < (*playerInfo).spDataLength {
            return DPERR_GENERIC;
        }
        (*playerInfo).spData =
            data.add(offset as usize) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void;
        offset = offset.wrapping_add((*playerInfo).spDataLength);
    }

    hr = DP_MSG_ReadInteger(
        data,
        ::core::ptr::addr_of_mut!(offset),
        maxSize,
        DPLAYI_SUPERPACKEDPLAYER_PLAYER_COUNT_SIZE!((*packedPlayer).infoMask),
        ::core::ptr::addr_of_mut!((*playerInfo).playerCount),
    );
    if hr < 0 {
        return hr;
    }

    if (*playerInfo).playerCount != 0 {
        if (UINT_MAX as usize).wrapping_div(::core::mem::size_of::<DPID>() as usize)
            < (*playerInfo).playerCount as usize
        {
            return DPERR_GENERIC;
        }
        if (maxSize.wrapping_sub(offset) as usize)
            < ((*playerInfo).playerCount as usize)
                .wrapping_mul(::core::mem::size_of::<DPID>() as usize)
        {
            return DPERR_GENERIC;
        }
        (*playerInfo).playerIds = data.add(offset as usize) as *mut ::core::ffi::c_char as *mut DPID;
        offset = (offset as usize).wrapping_add(
            ((*playerInfo).playerCount as usize)
                .wrapping_mul(::core::mem::size_of::<DPID>() as usize),
        ) as DWORD;
    }

    if ((*packedPlayer).infoMask & (DPLAYI_SUPERPACKEDPLAYER_PARENT_ID_PRESENT as DWORD)) != 0 {
        if (maxSize.wrapping_sub(offset) as usize) < ::core::mem::size_of::<DPID>() as usize {
            return DPERR_GENERIC;
        }
        (*playerInfo).parentId =
            *(data.add(offset as usize) as *mut ::core::ffi::c_char as *mut DPID);
        offset = (offset as usize)
            .wrapping_add(::core::mem::size_of::<DPID>() as usize) as DWORD;
    }

    hr = DP_MSG_ReadInteger(
        data,
        ::core::ptr::addr_of_mut!(offset),
        maxSize,
        DPLAYI_SUPERPACKEDPLAYER_SHORTCUT_COUNT_SIZE!((*packedPlayer).infoMask),
        ::core::ptr::addr_of_mut!((*playerInfo).shortcutCount),
    );
    if hr < 0 {
        return hr;
    }

    if (*playerInfo).shortcutCount != 0 {
        if (UINT_MAX as usize).wrapping_div(::core::mem::size_of::<DPID>() as usize)
            < (*playerInfo).shortcutCount as usize
        {
            return DPERR_GENERIC;
        }
        if (maxSize.wrapping_sub(offset) as usize)
            < ((*playerInfo).shortcutCount as usize)
                .wrapping_mul(::core::mem::size_of::<DPID>() as usize)
        {
            return DPERR_GENERIC;
        }
        (*playerInfo).shortcutIds =
            data.add(offset as usize) as *mut ::core::ffi::c_char as *mut DPID;
        offset = (offset as usize).wrapping_add(
            ((*playerInfo).shortcutCount as usize)
                .wrapping_mul(::core::mem::size_of::<DPID>() as usize),
        ) as DWORD;
    }

    *inoutOffset = offset;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_ForwardPlayerCreation(
    This: *mut IDirectPlayImpl,
    dpidServer: DPID,
    password: *mut WCHAR,
) -> HRESULT {
    let mut lpMsg: LPVOID = core::ptr::null_mut();
    let mut msgBody: DPMSG_FORWARDADDPLAYER = core::mem::zeroed();
    let mut dwMsgSize: DWORD = 0;
    let mut playerInfo: DPLAYI_PACKEDPLAYER = core::mem::zeroed();
    let mut spPlayerData: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut spPlayerDataSize: DWORD = 0;
    let mut msgHeader: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IDirectPlaySP_GetSPPlayerData(
        (*(*This).dp2).spData.lpISP,
        dpidServer,
        core::ptr::addr_of_mut!(spPlayerData),
        core::ptr::addr_of_mut!(spPlayerDataSize),
        DPSET_REMOTE,
    );
    if hr < 0 {
        return hr;
    }

    msgBody.envelope.dwMagic = DPMSGMAGIC_DPLAYMSG as DWORD;
    msgBody.envelope.wCommandId = DPMSGCMD_FORWARDADDPLAYER as WORD;
    msgBody.envelope.wVersion = DPMSGVER_DP6 as WORD;
    msgBody.toId = 0 as DPID;
    msgBody.playerId = dpidServer;
    msgBody.groupId = 0 as DPID;
    msgBody.createOffset = core::mem::size_of::<DPMSG_FORWARDADDPLAYER>() as DWORD;
    msgBody.passwordOffset = (core::mem::size_of::<DPMSG_FORWARDADDPLAYER>() as usize)
        .wrapping_add(core::mem::size_of::<DPLAYI_PACKEDPLAYER>() as usize)
        .wrapping_add(spPlayerDataSize as usize) as DWORD;

    playerInfo.size = (core::mem::size_of::<DPLAYI_PACKEDPLAYER>() as usize)
        .wrapping_add(spPlayerDataSize as usize) as DWORD;
    playerInfo.flags = (DPLAYI_PLAYER_SYSPLAYER | DPLAYI_PLAYER_PLAYERLOCAL) as DWORD;
    playerInfo.id = dpidServer;
    playerInfo.shortNameLength = 0 as DWORD;
    playerInfo.longNameLength = 0 as DWORD;
    playerInfo.spDataLength = spPlayerDataSize;
    playerInfo.playerDataLength = 0 as DWORD;
    playerInfo.playerCount = 0 as DWORD;
    playerInfo.systemPlayerId = dpidServer;
    playerInfo.fixedSize = core::mem::size_of::<DPLAYI_PACKEDPLAYER>() as DWORD;
    playerInfo.version = DPMSGVER_DP6 as DWORD;
    playerInfo.parentId = 0 as DPID;

    /* Send the message */
    {
        let mut replyCommands: [WORD; 3] = [
            DPMSGCMD_GETNAMETABLEREPLY as WORD,
            DPMSGCMD_SUPERENUMPLAYERSREPLY as WORD,
            DPMSGCMD_FORWARDADDPLAYERNACK as WORD,
        ];
        let mut buffers: [SGBUFFER; 6] = core::mem::zeroed();
        let mut data: DPSP_SENDEXDATA = core::mem::zeroed();

        buffers[0 as usize].len =
            (*(*This).dp2).spData.dwSPHeaderSize as UINT;
        buffers[1 as usize].len =
            core::mem::size_of::<DPMSG_FORWARDADDPLAYER>() as UINT;
        buffers[1 as usize].pData =
            core::ptr::addr_of_mut!(msgBody) as *mut UCHAR as PUCHAR;
        buffers[2 as usize].len =
            core::mem::size_of::<DPLAYI_PACKEDPLAYER>() as UINT;
        buffers[2 as usize].pData =
            core::ptr::addr_of_mut!(playerInfo) as *mut UCHAR as PUCHAR;
        buffers[3 as usize].len = spPlayerDataSize as UINT;
        buffers[3 as usize].pData =
            spPlayerData as *mut UCHAR as PUCHAR;
        buffers[4 as usize].len = ((if !password.is_null() {
            (lstrlenW(password as LPCWSTR) + 1)
        } else {
            1
        }) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as usize)
            as UINT;
        buffers[4 as usize].pData = (if !password.is_null() {
            password as *const WCHAR
        } else {
            RUSTCONV_WSTR_96A296D224F2.as_ptr()
        }) as *mut UCHAR as PUCHAR;
        buffers[5 as usize].len =
            core::mem::size_of::<DWORD>() as UINT;
        buffers[5 as usize].pData =
            core::ptr::addr_of_mut!((*(*(*This).dp2).lpSessionDesc).dwReserved1)
                as *mut UCHAR as PUCHAR;

        data.lpISP = (*(*This).dp2).spData.lpISP;
        data.dwFlags = DPSEND_GUARANTEED as DWORD;
        data.idPlayerTo = 0 as DPID; /* Name server */
        data.idPlayerFrom = dpidServer; /* Sending from session server */
        data.lpSendBuffers = core::ptr::addr_of_mut!(buffers) as *mut SGBUFFER as LPSGBUFFER;
        data.cBuffers = ARRAYSIZE!(buffers) as DWORD;
        data.dwMessageSize =
            DP_MSG_ComputeMessageSize(data.lpSendBuffers as *mut SGBUFFER, data.cBuffers);
        data.bSystemMessage = TRUE as BOOL; /* Allow reply to be sent */

        hr = DP_MSG_ExpectReply(
            This,
            core::ptr::addr_of_mut!(data),
            DPMSG_WAIT_60_SECS as DWORD,
            core::ptr::addr_of_mut!(replyCommands) as *mut WORD,
            ARRAYSIZE!(replyCommands) as DWORD,
            core::ptr::addr_of_mut!(lpMsg),
            core::ptr::addr_of_mut!(dwMsgSize),
            core::ptr::addr_of_mut!(msgHeader),
        );
    }

    /* Need to examine the data and extract the new player id */
    if !lpMsg.is_null() {
        let mut envelope: *mut DPMSG_SENDENVELOPE = core::ptr::null_mut();

        if (dwMsgSize as usize) < (core::mem::size_of::<DPMSG_SENDENVELOPE>() as usize) {
            free(msgHeader);
            free(lpMsg);
            return DPERR_GENERIC;
        }
        envelope = lpMsg as *mut DPMSG_SENDENVELOPE;

        if (*envelope).wCommandId as ::core::ffi::c_int == (DPMSGCMD_SUPERENUMPLAYERSREPLY as i32) {
            let mut enumPlayersReply: *mut DPSP_MSG_SUPERENUMPLAYERSREPLY =
                core::ptr::null_mut();
            let mut offset: DWORD = 0;
            let mut i: ::core::ffi::c_int = 0;

            if (dwMsgSize as usize) < (core::mem::size_of::<DPSP_MSG_SUPERENUMPLAYERSREPLY>() as usize) {
                free(msgHeader);
                free(lpMsg);
                return DPERR_GENERIC;
            }
            enumPlayersReply = envelope as *mut DPSP_MSG_SUPERENUMPLAYERSREPLY;

            offset = (*enumPlayersReply).packedOffset;
            i = 0;
            while (i as DWORD) < (*enumPlayersReply).playerCount {
                let mut playerInfo: DPPLAYERINFO = core::mem::zeroed();

                hr = DP_MSG_ReadSuperPackedPlayer(
                    enumPlayersReply as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(offset),
                    dwMsgSize,
                    core::ptr::addr_of_mut!(playerInfo),
                );
                if hr < 0 {
                    free(msgHeader);
                    free(lpMsg);
                    return hr;
                }

                if !(playerInfo.id == dpidServer) {
                    hr = DP_CreatePlayer(
                        This,
                        msgHeader,
                        core::ptr::addr_of_mut!(playerInfo.id),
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
                        free(msgHeader);
                        free(lpMsg);
                        return hr;
                    }
                }
                i += 1;
            }

            i = 0;
            while (i as DWORD) < (*enumPlayersReply).groupCount {
                let mut playerInfo: DPPLAYERINFO = core::mem::zeroed();
                let mut j: ::core::ffi::c_int = 0;

                hr = DP_MSG_ReadSuperPackedPlayer(
                    enumPlayersReply as *mut ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(offset),
                    dwMsgSize,
                    core::ptr::addr_of_mut!(playerInfo),
                );
                if hr < 0 {
                    free(msgHeader);
                    free(lpMsg);
                    return hr;
                }

                hr = DP_CreateGroup(
                    This,
                    msgHeader,
                    core::ptr::addr_of_mut!(playerInfo.id),
                    core::ptr::addr_of_mut!(playerInfo.name),
                    playerInfo.playerData,
                    playerInfo.playerDataLength,
                    playerInfo.flags & !(DPLAYI_PLAYER_PLAYERLOCAL as DWORD),
                    playerInfo.parentId,
                    (FALSE) as BOOL,
                );
                if hr < 0 {
                    free(msgHeader);
                    free(lpMsg);
                    return hr;
                }

                j = 0;
                while (j as DWORD) < playerInfo.playerCount {
                    hr = DP_AddPlayerToGroup(
                        This,
                        playerInfo.id,
                        *playerInfo.playerIds.offset(j as isize),
                    );
                    if hr < 0 {
                        free(msgHeader);
                        free(lpMsg);
                        return hr;
                    }
                    j += 1;
                }
                i += 1;
            }
        } else if (*envelope).wCommandId as ::core::ffi::c_int == (DPMSGCMD_GETNAMETABLEREPLY as i32) {
            WINE_FIXME!("Name Table reply received: stub\n");
        } else if (*envelope).wCommandId as ::core::ffi::c_int == (DPMSGCMD_FORWARDADDPLAYERNACK as i32) {
            let mut addForwardReply: *mut DPSP_MSG_ADDFORWARDREPLY = core::mem::zeroed();

            if (dwMsgSize as usize) < (core::mem::size_of::<DPSP_MSG_ADDFORWARDREPLY>() as usize) {
                free(msgHeader);
                free(lpMsg);
                return DPERR_GENERIC;
            }
            addForwardReply = envelope as *mut DPSP_MSG_ADDFORWARDREPLY;

            hr = (*addForwardReply).error;

            free(msgHeader);
            free(lpMsg);

            return hr;
        }
        free(msgHeader);
        free(lpMsg);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_SendCreatePlayer(
    mut This: *mut IDirectPlayImpl,
    mut toId: DPID,
    mut id: DPID,
    mut flags: DWORD,
    mut name: *mut DPNAME,
    mut playerData: *mut core::ffi::c_void,
    mut playerDataSize: DWORD,
    mut systemPlayerId: DPID,
) -> HRESULT {
    let mut sendData: DPSP_SENDTOGROUPEXDATA = core::mem::zeroed();
    let mut playerInfo: DPLAYI_PACKEDPLAYER = core::mem::zeroed();
    let mut buffers: [SGBUFFER; 8] = core::mem::zeroed();
    let mut reserved: [UCHAR; 6] = [0 as UCHAR; 6];
    let mut shortNameLength: DWORD = 0 as DWORD;
    let mut longNameLength: DWORD = 0 as DWORD;
    let mut msg: DPMSG_CREATESESSION = core::mem::zeroed();
    let mut spPlayerDataSize: DWORD = 0;
    let mut spPlayerData: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = IDirectPlaySP_GetSPPlayerData(
        (*(*This).dp2).spData.lpISP,
        id,
        core::ptr::addr_of_mut!(spPlayerData),
        core::ptr::addr_of_mut!(spPlayerDataSize),
        DPSET_REMOTE as DWORD,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    if !(*name).__bindgen_anon_1.lpszShortName.is_null() {
        shortNameLength = ((lstrlenW((*name).__bindgen_anon_1.lpszShortName as LPCWSTR)
            + 1 as i32) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
    }

    if !(*name).__bindgen_anon_2.lpszLongName.is_null() {
        longNameLength = ((lstrlenW((*name).__bindgen_anon_2.lpszLongName as LPCWSTR)
            + 1 as i32) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
    }

    msg.envelope.dwMagic = DPMSGMAGIC_DPLAYMSG as DWORD;
    msg.envelope.wCommandId = DPMSGCMD_CREATESESSION as WORD;
    msg.envelope.wVersion = DPMSGVER_DP6 as WORD;
    msg.toId = 0 as DPID;
    msg.playerId = id;
    msg.groupId = 0 as DPID;
    msg.createOffset = core::mem::size_of::<DPMSG_CREATESESSION>() as DWORD;
    msg.passwordOffset = 0 as DWORD;

    playerInfo.size = (core::mem::size_of::<DPLAYI_PACKEDPLAYER>() as usize)
        .wrapping_add(shortNameLength as usize)
        .wrapping_add(longNameLength as usize)
        .wrapping_add(spPlayerDataSize as usize)
        .wrapping_add(playerDataSize as usize) as DWORD;
    playerInfo.flags = flags;
    playerInfo.id = id;
    playerInfo.shortNameLength = shortNameLength;
    playerInfo.longNameLength = longNameLength;
    playerInfo.spDataLength = spPlayerDataSize;
    playerInfo.playerDataLength = playerDataSize;
    playerInfo.playerCount = 0 as DWORD;
    playerInfo.systemPlayerId = systemPlayerId;
    playerInfo.fixedSize = core::mem::size_of::<DPLAYI_PACKEDPLAYER>() as DWORD;
    playerInfo.version = DPMSGVER_DP6 as DWORD;
    playerInfo.parentId = 0 as DPID;

    buffers[0].len = (*(*This).dp2).spData.dwSPHeaderSize as UINT;
    buffers[0].pData = core::ptr::null_mut::<UCHAR>();
    buffers[1].len = core::mem::size_of::<DPMSG_CREATESESSION>() as UINT;
    buffers[1].pData = core::ptr::addr_of_mut!(msg) as *mut UCHAR as PUCHAR;
    buffers[2].len = core::mem::size_of::<DPLAYI_PACKEDPLAYER>() as UINT;
    buffers[2].pData = core::ptr::addr_of_mut!(playerInfo) as *mut UCHAR as PUCHAR;
    buffers[3].len = shortNameLength as UINT;
    buffers[3].pData =
        (*name).__bindgen_anon_1.lpszShortName as *mut UCHAR as PUCHAR;
    buffers[4].len = longNameLength as UINT;
    buffers[4].pData =
        (*name).__bindgen_anon_2.lpszLongName as *mut UCHAR as PUCHAR;
    buffers[5].len = spPlayerDataSize as UINT;
    buffers[5].pData = spPlayerData as PUCHAR;
    buffers[6].len = playerDataSize as UINT;
    buffers[6].pData = playerData as PUCHAR;
    buffers[7].len = core::mem::size_of::<[UCHAR; 6]>() as UINT;
    buffers[7].pData = core::ptr::addr_of_mut!(reserved) as *mut UCHAR as PUCHAR;

    sendData.lpISP = (*(*This).dp2).spData.lpISP;
    sendData.dwFlags = DPSEND_GUARANTEED as DWORD;
    sendData.idGroupTo = toId;
    sendData.idPlayerFrom = (*(*This).dp2).systemPlayerId;
    sendData.lpSendBuffers = core::ptr::addr_of_mut!(buffers) as *mut SGBUFFER as LPSGBUFFER;
    sendData.cBuffers = ARRAYSIZE!(buffers) as DWORD;
    sendData.dwMessageSize = DP_MSG_ComputeMessageSize(sendData.lpSendBuffers, sendData.cBuffers);
    sendData.dwPriority = 0 as DWORD;
    sendData.dwTimeout = 0 as DWORD;
    sendData.lpDPContext = core::ptr::null_mut();
    sendData.lpdwSPMsgID = core::ptr::null_mut();

    hr = ((*(*(*This).dp2).spData.lpCB).SendToGroupEx.unwrap_unchecked())(
        core::ptr::addr_of_mut!(sendData),
    );
    if hr < 0 as HRESULT {
        ERR!("SendToGroupEx failed: %s\n", DPLAYX_HresultToString(hr));
        return hr;
    }

    return DP_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_SendAddPlayerToGroup(This: *mut IDirectPlayImpl, toId: DPID, playerId: DPID, groupId: DPID) -> HRESULT {
    let mut sendData: DPSP_SENDTOGROUPEXDATA = core::mem::zeroed();
    let mut msg: DPSP_MSG_ADDPLAYERTOGROUP = core::mem::zeroed();
    let mut buffers: [SGBUFFER; 2] = core::mem::zeroed();
    let mut hr: HRESULT;

    msg.envelope.dwMagic = DPMSGMAGIC_DPLAYMSG;
    msg.envelope.wCommandId = (DPMSGCMD_ADDPLAYERTOGROUP as u16);
    msg.envelope.wVersion = (DPMSGVER_DP6 as u16);
    msg.toId = 0;
    msg.playerId = playerId;
    msg.groupId = groupId;
    msg.createOffset = 0;
    msg.passwordOffset = 0;

    buffers[0 as usize].len = (*(*This).dp2).spData.dwSPHeaderSize;
    buffers[0 as usize].pData = core::ptr::null_mut();
    buffers[1 as usize].len = core::mem::size_of::<DPSP_MSG_ADDPLAYERTOGROUP>() as UINT;
    buffers[1 as usize].pData = core::ptr::addr_of_mut!(msg) as *mut UCHAR;

    sendData.lpISP = (*(*This).dp2).spData.lpISP;
    sendData.dwFlags = DPSEND_GUARANTEED;
    sendData.idGroupTo = toId;
    sendData.idPlayerFrom = (*(*This).dp2).systemPlayerId;
    sendData.lpSendBuffers = core::ptr::addr_of_mut!(buffers) as *mut SGBUFFER;
    sendData.cBuffers = ARRAYSIZE!(buffers);
    sendData.dwMessageSize = DP_MSG_ComputeMessageSize(sendData.lpSendBuffers, sendData.cBuffers);
    sendData.dwPriority = 0;
    sendData.dwTimeout = 0;
    sendData.lpDPContext = core::ptr::null_mut();
    sendData.lpdwSPMsgID = core::ptr::null_mut();

    hr = (*(*(*This).dp2).spData.lpCB).SendToGroupEx.unwrap_unchecked()(core::ptr::addr_of_mut!(sendData));
    if hr < 0 {
        ERR!("SendToGroupEx failed: %s\n", DPLAYX_HresultToString(hr));
        return hr;
    }

    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_SendPingReply(
    mut This: *mut IDirectPlayImpl,
    mut toId: DPID,
    mut fromId: DPID,
    mut tickCount: DWORD,
) -> HRESULT {
    let mut buffers: [SGBUFFER; 2 as usize] = core::mem::zeroed();
    let mut sendData: DPSP_SENDEXDATA = core::mem::zeroed();
    let mut msg: DPSP_MSG_PING = core::mem::zeroed();
    let mut hr: HRESULT;

    msg.envelope.dwMagic = DPMSGMAGIC_DPLAYMSG;
    msg.envelope.wCommandId = (DPMSGCMD_PINGREPLY as u16);
    msg.envelope.wVersion = (DPMSGVER_DP6 as u16);
    msg.fromId = fromId;
    msg.tickCount = tickCount;

    buffers[0 as usize].len = (*(*This).dp2).spData.dwSPHeaderSize;
    buffers[0 as usize].pData = core::ptr::null_mut();
    buffers[1 as usize].len = core::mem::size_of::<DPSP_MSG_PING>() as UINT;
    buffers[1 as usize].pData = core::ptr::addr_of_mut!(msg) as *mut UCHAR;

    sendData.lpISP = (*(*This).dp2).spData.lpISP;
    sendData.dwFlags = 0;
    sendData.idPlayerTo = toId;
    sendData.idPlayerFrom = (*(*This).dp2).systemPlayerId;
    sendData.lpSendBuffers = core::ptr::addr_of_mut!(buffers) as *mut SGBUFFER;
    sendData.cBuffers = ARRAYSIZE!(buffers);
    sendData.dwMessageSize = DP_MSG_ComputeMessageSize(sendData.lpSendBuffers, sendData.cBuffers);
    sendData.dwPriority = 0;
    sendData.dwTimeout = 0;
    sendData.lpDPContext = core::ptr::null_mut();
    sendData.lpdwSPMsgID = core::ptr::null_mut();
    sendData.bSystemMessage = (TRUE as i32);

    hr = ((*(*(*This).dp2).spData.lpCB).SendEx.unwrap_unchecked())(
        core::ptr::addr_of_mut!(sendData),
    );
    if (hr) < 0 {
        ERR!("Send failed: %s\n", DPLAYX_HresultToString(hr));
        return hr;
    }

    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_SendAddForwardAck(mut This: *mut IDirectPlayImpl, mut id: DPID) -> HRESULT {
    let mut buffers: [SGBUFFER; 2 as usize] = core::mem::zeroed();
    let mut msg: DPSP_MSG_ADDFORWARDACK = core::mem::zeroed();
    let mut sendData: DPSP_SENDEXDATA = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    msg.envelope.dwMagic = DPMSGMAGIC_DPLAYMSG as DWORD;
    msg.envelope.wCommandId = DPMSGCMD_ADDFORWARDACK as WORD;
    msg.envelope.wVersion = DPMSGVER_DP6 as WORD;
    msg.id = id;

    buffers[0 as usize].len = (*(*This).dp2).spData.dwSPHeaderSize as UINT;
    buffers[0 as usize].pData = core::ptr::null_mut::<UCHAR>();
    buffers[1 as usize].len = core::mem::size_of::<DPSP_MSG_ADDFORWARDACK>() as UINT;
    buffers[1 as usize].pData = &raw mut msg as *mut UCHAR;

    sendData.lpISP = (*(*This).dp2).spData.lpISP;
    sendData.dwFlags = DPSEND_GUARANTEED as DWORD;
    sendData.idPlayerTo = 0 as DPID;
    sendData.idPlayerFrom = (*(*This).dp2).systemPlayerId;
    sendData.lpSendBuffers = &raw mut buffers as *mut SGBUFFER;
    sendData.cBuffers = ARRAYSIZE!(buffers) as DWORD;
    sendData.dwMessageSize = DP_MSG_ComputeMessageSize(sendData.lpSendBuffers, sendData.cBuffers);
    sendData.dwPriority = 0 as DWORD;
    sendData.dwTimeout = 0 as DWORD;
    sendData.lpDPContext = core::ptr::null_mut::<core::ffi::c_void>() as LPVOID;
    sendData.lpdwSPMsgID = core::ptr::null_mut::<DWORD>();
    sendData.bSystemMessage = TRUE as BOOL;

    hr = Some((*(*(*This).dp2).spData.lpCB).SendEx.unwrap_unchecked())
        .unwrap_unchecked()(&raw mut sendData);
    if (hr) < 0 as HRESULT {
        ERR!("Send failed: %s\n", DPLAYX_HresultToString(hr));
        return hr;
    }

    return DP_OK as HRESULT;
}

unsafe extern "C" fn DP_MSG_ExpectReply(
    This: *mut IDirectPlayImpl,
    lpData: *mut DPSP_SENDEXDATA,
    dwWaitTime: DWORD,
    replyCommandIds: *mut WORD,
    replyCommandIdCount: DWORD,
    lplpReplyMsg: *mut *mut ::core::ffi::c_void,
    lpdwMsgBodySize: *mut DWORD,
    replyMsgHeader: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut hMsgReceipt: HANDLE;
    let mut replyStructList: DP_MSG_REPLY_STRUCT_LIST = core::mem::zeroed();
    let mut dwWaitReturn: DWORD;

    /* Setup for receipt */
    hMsgReceipt = DP_MSG_BuildAndLinkReplyStruct(
        This,
        core::ptr::addr_of_mut!(replyStructList),
        replyCommandIds,
        replyCommandIdCount,
    );

    hr = ((*(*(*This).dp2).spData.lpCB).SendEx.unwrap_unchecked())(lpData);

    if hr < 0 {
        ERR!(
            "Send failed: %s\n",
            DPLAYX_HresultToString(hr)
        );
        DP_MSG_UnlinkReplyStruct(This, core::ptr::addr_of_mut!(replyStructList));
        DP_MSG_CleanReplyStruct(
            core::ptr::addr_of_mut!(replyStructList),
            lplpReplyMsg as *mut LPVOID,
            lpdwMsgBodySize as LPDWORD,
            replyMsgHeader,
        );
        return hr;
    }

    /* The reply message will trigger the hMsgReceipt event effectively switching
     * control back to this thread. See DP_MSG_ReplyReceived.
     */
    dwWaitReturn = WaitForSingleObject(hMsgReceipt, dwWaitTime);
    if dwWaitReturn != WAIT_OBJECT_0 {
        ERR!("Wait failed 0x%08lx\n", dwWaitReturn);
        DP_MSG_UnlinkReplyStruct(This, core::ptr::addr_of_mut!(replyStructList));
        DP_MSG_CleanReplyStruct(
            core::ptr::addr_of_mut!(replyStructList),
            lplpReplyMsg as *mut LPVOID,
            lpdwMsgBodySize as LPDWORD,
            replyMsgHeader,
        );
        return DPERR_TIMEOUT;
    }

    /* Clean Up */
    DP_MSG_CleanReplyStruct(
        core::ptr::addr_of_mut!(replyStructList),
        lplpReplyMsg as *mut LPVOID,
        lpdwMsgBodySize as LPDWORD,
        replyMsgHeader,
    );
    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_ReplyReceived(This: *mut IDirectPlayImpl, wCommandId: WORD, lpcMsgBody: LPCVOID, dwMsgBodySize: DWORD, msgHeader: *const ::core::ffi::c_void) {
    let mut lpReplyList: LPDP_MSG_REPLY_STRUCT_LIST = core::ptr::null_mut();

    /* Find, and immediately remove (to avoid double triggering), the appropriate entry. Call locked to
     * avoid problems.
     */
    lpReplyList = DP_MSG_FindAndUnlinkReplyStruct(This, wCommandId);

    if !lpReplyList.is_null() {
        (*lpReplyList).replyExpected.dwMsgBodySize = dwMsgBodySize;
        (*lpReplyList).replyExpected.lpReplyMsg = malloc(dwMsgBodySize as usize) as LPVOID;
        (*lpReplyList).replyExpected.replyMsgHeader =
            malloc((*(*This).dp2).spData.dwSPHeaderSize as usize) as *mut core::ffi::c_void;
        CopyMemory!(
            (*lpReplyList).replyExpected.lpReplyMsg as *mut core::ffi::c_void,
            lpcMsgBody,
            dwMsgBodySize as usize,
        );
        CopyMemory!(
            (*lpReplyList).replyExpected.replyMsgHeader,
            msgHeader,
            (*(*This).dp2).spData.dwSPHeaderSize as usize,
        );

        /* Signal the thread which sent the message that it has a reply */
        SetEvent((*lpReplyList).replyExpected.hReceipt);
    } else {
        ERR!("No receipt event set - only expecting in reply mode\n");
        DebugBreak();
    }
}
#[no_mangle]
pub unsafe extern "C" fn DP_MSG_ToSelf(mut This: *mut IDirectPlayImpl, mut dpidSelf: DPID) {
    let mut lpMsg: LPVOID = core::ptr::null_mut::<core::ffi::c_void>();
    let mut msgHeader: *mut core::ffi::c_void = core::ptr::null_mut::<core::ffi::c_void>();
    let mut msgBody: DPMSG_SENDENVELOPE = core::mem::zeroed();
    let mut dwMsgSize: DWORD = 0;

    /* Compose dplay message envelope */
    msgBody.dwMagic = DPMSGMAGIC_DPLAYMSG;
    msgBody.wCommandId = (DPMSGCMD_JUSTENVELOPE as u16);
    msgBody.wVersion = (DPMSGVER_DP6 as u16);

    /* Send the message to ourselves */
    {
        let mut replyCommand: WORD = (DPMSGCMD_JUSTENVELOPE) as WORD;
        let mut buffers: [SGBUFFER; 2] = core::mem::zeroed();
        let mut data: DPSP_SENDEXDATA = core::mem::zeroed();

        buffers[0 as usize].len = (*(*This).dp2).spData.dwSPHeaderSize;
        buffers[1 as usize].len =
            core::mem::size_of::<DPMSG_SENDENVELOPE>() as DWORD;
        buffers[1 as usize].pData =
            core::ptr::addr_of_mut!(msgBody) as *mut UCHAR;

        data.lpISP = (*(*This).dp2).spData.lpISP;
        data.dwFlags = 0;
        data.idPlayerTo = dpidSelf; /* Sending to session server */
        data.idPlayerFrom = 0; /* Sending from session server */
        data.lpSendBuffers = buffers.as_mut_ptr();
        data.cBuffers = ARRAYSIZE!(buffers);
        data.dwMessageSize = DP_MSG_ComputeMessageSize(data.lpSendBuffers, data.cBuffers);
        data.bSystemMessage = (TRUE as i32); /* Allow reply to be sent */

        DP_MSG_ExpectReply(
            This,
            core::ptr::addr_of_mut!(data),
            DPMSG_WAIT_5_SECS,
            core::ptr::addr_of_mut!(replyCommand),
            1,
            core::ptr::addr_of_mut!(lpMsg),
            core::ptr::addr_of_mut!(dwMsgSize),
            core::ptr::addr_of_mut!(msgHeader),
        );
    }
}
