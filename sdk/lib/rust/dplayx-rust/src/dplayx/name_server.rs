use crate::dplayx::dplay::DP_DuplicateSessionDesc;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dplay): debug-channel registration, no Rust declaration emitted.

// DPQ_ENTRY(NSCacheData): intrusive queue link used for walkNext and next.
#[repr(C)]
pub struct DPQ_ENTRY_NSCacheData {
    // dplayx_queue.h DPQ_ENTRY: field names and types as the C declares them.
    pub lpQNext: *mut NSCacheData,
    pub lpQPrev: *mut *mut NSCacheData,
}

// DPQ_HEAD(NSCacheData): queue head used for walkFirst and first.
#[repr(C)]
pub struct DPQ_HEAD_NSCacheData {
    // dplayx_queue.h DPQ_HEAD: field names and types as the C declares them.
    pub lpQHFirst: *mut NSCacheData,
    pub lpQHLast: *mut *mut NSCacheData,
}

#[repr(C)]
pub struct NSCacheData {
    pub walkNext: DPQ_ENTRY_NSCacheData,
    pub next: DPQ_ENTRY_NSCacheData,

    pub ref_: i32,

    pub dwTime: u32,
    pub data: LPDPSESSIONDESC2,
    pub dataA: LPDPSESSIONDESC2,

    pub lpNSAddrHdr: LPVOID,
}

pub type PNSCacheData = *mut NSCacheData;
pub type lpNSCacheData = *mut NSCacheData;

#[repr(C)]
pub struct NSCache {
    pub present: lpNSCacheData, // keep track of what is to be looked at when walking

    pub walkFirst: DPQ_HEAD_NSCacheData,
    pub first: DPQ_HEAD_NSCacheData,

    pub bNsIsLocal: i32, // BOOL
    pub lpLocalAddrHdr: LPVOID,  // FIXME: Not yet used
    pub lpRemoteAddrHdr: LPVOID, // FIXME: Not yet used
}

pub type PNSCache = *mut NSCache;
pub type lpNSCache = *mut NSCache;

// static DPQ_DECL_DELETECB( cbReleaseNSNode, lpNSCacheData );

// dplayx_queue.h's DPQ_DECL_COMPARECB: `BOOL name( const GUID* elem1, const GUID* elem2 )`.
// Hand-written: the macro-headed definition is outside what the translator extracts.
unsafe extern "C" fn cbUglyPig(elem1: *const GUID, elem2: *const GUID) -> BOOL {
    IsEqualGUID!(elem1, elem2) as BOOL
}

/* Delete a name server node which has been allocated on the heap */
// dplayx_queue.h's DPQ_DECL_DELETECB: `void name( lpNSCacheData elem )`. Hand-written, as above.
unsafe extern "C" fn cbReleaseNSNode(elem: lpNSCacheData) {
    let r#ref = InterlockedDecrement(core::ptr::addr_of_mut!((*elem).ref_));

    if r#ref != 0 {
        return;
    }

    free((*elem).dataA as *mut c_void);
    free((*elem).data as *mut c_void);
    free((*elem).lpNSAddrHdr);
    free(elem as *mut c_void);
}
// Function prototype only (no definition); the caller emits the function itself.
// compat_wcsnlen / wcsnlen #define: REACTOS-only static inline function and alias, skipped (function definitions are not emitted here).

pub unsafe extern "C" fn compat_wcsnlen(str: *const u16, size: usize) -> usize {
    let mut i: usize = 0;
    while i < size && *str.add(i) != 0 {
        i = i.wrapping_add(1);
    }
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn NS_SetLocalComputerAsNameServer(lpsd: LPCDPSESSIONDESC2, lpNSInfo: LPVOID) {
    let mut lpCache: lpNSCache = lpNSInfo as lpNSCache;
    (*lpCache).bNsIsLocal = TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn NS_AddRemoteComputerAsNameServer(
    lpcNSAddrHdr: LPCVOID,
    dwHdrSize: DWORD,
    lpcMsg: LPCDPMSG_ENUMSESSIONSREPLY,
    msgSize: DWORD,
    lpNSInfo: LPVOID,
) {
    let mut lpCache: lpNSCache = lpNSInfo as lpNSCache;
    let mut lpCacheNode: lpNSCacheData = core::ptr::null_mut::<NSCacheData>();
    let mut dpsd: DPSESSIONDESC2 = core::mem::zeroed();
    let mut maxNameLength: DWORD = 0;
    let mut nameLength: DWORD = 0;

    WINE_TRACE!("%p, %p, %p\n", lpcNSAddrHdr, lpcMsg, lpNSInfo);

    if (msgSize as usize)
        < core::mem::size_of::<DPMSG_ENUMSESSIONSREPLY>() + core::mem::size_of::<WCHAR>()
    {
        return;
    }

    maxNameLength = (((msgSize as usize) - core::mem::size_of::<DPMSG_ENUMSESSIONSREPLY>())
        / core::mem::size_of::<WCHAR>()) as DWORD;
    nameLength = compat_wcsnlen(
        lpcMsg.offset(1 as isize) as *mut WCHAR,
        maxNameLength as size_t,
    ) as DWORD;
    if nameLength == maxNameLength {
        return;
    }

    /* See if we can find this session. If we can, remove it as it's a dup */
    loop {
        // do { ... } while(COMMENT_TOKEN_ECHO____)
        lpCacheNode = (*lpCache).first.lpQHFirst as lpNSCacheData;
        while !lpCacheNode.is_null() {
            if cbUglyPig(
                core::ptr::addr_of_mut!((*(*lpCacheNode).data).guidInstance),
                core::ptr::addr_of!((*lpcMsg).sd.guidInstance),
            ) != 0
            {
                break;
            }
            lpCacheNode = (*lpCacheNode).next.lpQNext as lpNSCacheData;
            if !(lpCacheNode == (*lpCache).first.lpQHFirst) {
                continue;
            }
            lpCacheNode = core::ptr::null_mut::<NSCacheData>();
            break;
        }
        if !(0 != 0) {
            break;
        }
    }

    if !lpCacheNode.is_null() {
        loop {
            // do { ... } while(COMMENT_TOKEN_ECHO____)
            if !(*lpCacheNode).next.lpQNext.is_null() {
                (*(*lpCacheNode).next.lpQNext).next.lpQPrev = (*lpCacheNode).next.lpQPrev;
            } else {
                (*lpCache).first.lpQHLast = (*lpCacheNode).next.lpQPrev;
            }
            *(*lpCacheNode).next.lpQPrev = (*lpCacheNode).next.lpQNext;
            if !(0 != 0) {
                break;
            }
        }
    }

    if !(0 != 0) {
        // unreachable in the faithful single-pass case; kept for the outer do-while
    }

    if lpCacheNode != core::ptr::null_mut::<NSCacheData>() {
        WINE_TRACE!("Duplicate session entry for %s removed - updated version kept\n", debugstr_guid(core::ptr::addr_of_mut!((*(*lpCacheNode).data).guidInstance)));
        cbReleaseNSNode(lpCacheNode);
    }

    /* Add this to the list */
    lpCacheNode = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<NSCacheData>() as size_t) as _,
    ) as lpNSCacheData;

    if lpCacheNode.is_null() {
        ERR!("no memory for NS node\n");
        return;
    }

    (*lpCacheNode).lpNSAddrHdr = malloc(dwHdrSize as size_t) as LPVOID;
    CopyMemory!(
        (*lpCacheNode).lpNSAddrHdr,
        lpcNSAddrHdr,
        dwHdrSize as size_t,
    );

    dpsd = (*lpcMsg).sd;
    dpsd.__bindgen_anon_1.lpszSessionName =
        lpcMsg.offset(1 as isize) as *mut WCHAR as LPWSTR;
    dpsd.__bindgen_anon_2.lpszPassword = core::ptr::null_mut::<WCHAR>();

    (*lpCacheNode).data = DP_DuplicateSessionDesc(
        core::ptr::addr_of_mut!(dpsd),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
    ) as LPDPSESSIONDESC2;

    if (*lpCacheNode).data.is_null() {
        ERR!("no memory for SESSIONDESC2\n");
        free(lpCacheNode as *mut ::core::ffi::c_void);
        return;
    }

    (*lpCacheNode).dataA = DP_DuplicateSessionDesc(
        core::ptr::addr_of_mut!(dpsd),
        (TRUE) as BOOL,
        (FALSE) as BOOL,
    ) as LPDPSESSIONDESC2;

    if (*lpCacheNode).dataA.is_null() {
        ERR!("no memory for SESSIONDESC2\n");
        free((*lpCacheNode).data as *mut ::core::ffi::c_void);
        free(lpCacheNode as *mut ::core::ffi::c_void);
        return;
    }

    (*lpCacheNode).ref_ = 1 as LONG;
    (*lpCacheNode).dwTime = timeGetTime();

    loop {
        // do { ... } while(COMMENT_TOKEN_ECHO____)
        (*lpCacheNode).next.lpQNext = core::ptr::null_mut::<NSCacheData>();
        (*lpCacheNode).next.lpQPrev = (*lpCache).first.lpQHLast;
        *(*lpCache).first.lpQHLast = lpCacheNode as *mut NSCacheData;
        (*lpCache).first.lpQHLast = core::ptr::addr_of_mut!((*lpCacheNode).next.lpQNext);
        if !(0 != 0) {
            break;
        }
    }

    /* Use this message as an opportunity to weed out any old sessions so
     * that we don't enum them again
     */
    NS_PruneSessionCache(lpNSInfo);
}
#[no_mangle]
pub unsafe extern "C" fn NS_SetLocalAddr(lpNSInfo: LPVOID, lpHdr: LPCVOID, dwHdrSize: DWORD) {
    let mut lpCache: lpNSCache = lpNSInfo as lpNSCache;

    (*lpCache).lpLocalAddrHdr = malloc(dwHdrSize as usize) as LPVOID;

    CopyMemory!((*lpCache).lpLocalAddrHdr, lpHdr, dwHdrSize as usize);
}
#[no_mangle]
pub unsafe extern "C" fn NS_SendSessionRequestBroadcast(
    lpcGuid: LPCGUID,
    dwFlags: DWORD,
    password: *mut WCHAR,
    lpSpData: *const SPINITDATA,
) -> HRESULT {
    let mut data: DPSP_ENUMSESSIONSDATA = core::mem::zeroed();
    let mut lpMsg: LPDPMSG_ENUMSESSIONSREQUEST = core::ptr::null_mut();
    let mut passwordSize: DWORD = 0;

    if !password.is_null() {
        passwordSize = ((wcslen(password) as DWORD) + 1)
            * (core::mem::size_of::<WCHAR>() as DWORD);
    }

    data.dwMessageSize = (*lpSpData).dwSPHeaderSize
        + (core::mem::size_of::<DPMSG_ENUMSESSIONSREQUEST>() as DWORD)
        + passwordSize;
    data.lpMessage = calloc(1, (data.dwMessageSize as size_t) as _) as LPVOID;
    data.lpISP = (*lpSpData).lpISP;
    data.bReturnStatus = ((dwFlags & DPENUMSESSIONS_RETURNSTATUS) != 0) as BOOL;

    lpMsg = (data.lpMessage as *mut BYTE).offset((*lpSpData).dwSPHeaderSize as isize)
        as LPDPMSG_ENUMSESSIONSREQUEST;

    /* Setup EnumSession request message */
    (*lpMsg).envelope.dwMagic = DPMSGMAGIC_DPLAYMSG;
    (*lpMsg).envelope.wCommandId = (DPMSGCMD_ENUMSESSIONSREQUEST as u16);
    (*lpMsg).envelope.wVersion = (DPMSGVER_DP6 as u16);

    (*lpMsg).passwordOffset = if !password.is_null() {
        core::mem::size_of::<DPMSG_ENUMSESSIONSREQUEST>() as DWORD
    } else {
        0 as DWORD
    };
    (*lpMsg).dwFlags = dwFlags;

    (*lpMsg).guidApplication = *lpcGuid;

    memcpy(
        lpMsg.offset(1 as isize) as *mut core::ffi::c_void,
        password as *const core::ffi::c_void,
        passwordSize as size_t,
    );

    return (*(*lpSpData).lpCB)
        .EnumSessions
        .unwrap_unchecked()(core::ptr::addr_of_mut!(data));
}
#[no_mangle]
pub unsafe extern "C" fn NS_InvalidateSessionCache(lpNSInfo: LPVOID) {
    let mut lpCache: lpNSCache = lpNSInfo as lpNSCache;
    if lpCache.is_null() {
        ERR!(": invalidate nonexistent cache\n");
        return;
    }
    loop {
        while !(*lpCache).first.lpQHFirst.is_null() {
            let mut holder: lpNSCacheData = (*lpCache).first.lpQHFirst as lpNSCacheData;
            loop {
                if !(*holder).next.lpQNext.is_null() {
                    (*(*holder).next.lpQNext).next.lpQPrev = (*holder).next.lpQPrev;
                } else {
                    (*lpCache).first.lpQHLast = (*holder).next.lpQPrev;
                }
                *(*holder).next.lpQPrev = (*holder).next.lpQNext;
                if !(0 != 0) {
                    break;
                }
            }
            cbReleaseNSNode(holder);
        }
        if !(0 != 0) {
            break;
        }
    }
    (*lpCache).bNsIsLocal = (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn NS_InitializeSessionCache(lplpNSInfo: *mut LPVOID) -> BOOL {
    let mut lpCache: lpNSCache = calloc((1 as size_t) as _, (core::mem::size_of::<NSCache>() as size_t) as _) as lpNSCache;

    *lplpNSInfo = lpCache as LPVOID;

    if lpCache.is_null() {
        return (FALSE) as BOOL;
    }

    loop {
        (*lpCache).walkFirst.lpQHFirst = core::ptr::null_mut::<NSCacheData>();
        (*lpCache).walkFirst.lpQHLast = core::ptr::addr_of_mut!((*lpCache).walkFirst.lpQHFirst);
        if !(0 != 0) {
            break;
        }
    }
    loop {
        (*lpCache).first.lpQHFirst = core::ptr::null_mut::<NSCacheData>();
        (*lpCache).first.lpQHLast = core::ptr::addr_of_mut!((*lpCache).first.lpQHFirst);
        if !(0 != 0) {
            break;
        }
    }
    (*lpCache).present = core::ptr::null_mut::<NSCacheData>();

    (*lpCache).bNsIsLocal = (FALSE as i32);

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn NS_DeleteSessionCache(lpNSInfo: LPVOID) {
    NS_InvalidateSessionCache(lpNSInfo as lpNSCache as LPVOID);
    NS_ResetSessionEnumeration(lpNSInfo as lpNSCache as LPVOID);
}
#[no_mangle]
pub unsafe extern "C" fn NS_ResetSessionEnumeration(lpNSInfo: LPVOID) {
    let mut cache: *mut NSCache = lpNSInfo as *mut NSCache;
    let mut data: *mut NSCacheData = core::ptr::null_mut::<NSCacheData>();
    loop {
        while !(*cache).walkFirst.lpQHFirst.is_null() {
            let mut holder: lpNSCacheData = (*cache).walkFirst.lpQHFirst as lpNSCacheData;
            loop {
                if !(*holder).walkNext.lpQNext.is_null() {
                    (*(*holder).walkNext.lpQNext).walkNext.lpQPrev = (*holder).walkNext.lpQPrev;
                } else {
                    (*cache).walkFirst.lpQHLast = (*holder).walkNext.lpQPrev;
                }
                *(*holder).walkNext.lpQPrev = (*holder).walkNext.lpQNext;
                let _ = 0;
                break;
            }
            cbReleaseNSNode(holder);
        }
        let _ = 0;
        break;
    }

    data = (*cache).first.lpQHFirst as *mut NSCacheData;
    while !data.is_null() {
        InterlockedIncrement(
            core::ptr::addr_of_mut!((*data).ref_) as *mut core::ffi::c_long,
        );
        loop {
            (*data).walkNext.lpQNext = core::ptr::null_mut::<NSCacheData>();
            (*data).walkNext.lpQPrev = (*cache).walkFirst.lpQHLast;
            *(*cache).walkFirst.lpQHLast = data;
            (*cache).walkFirst.lpQHLast = core::ptr::addr_of_mut!((*data).walkNext.lpQNext);
            let _ = 0;
            break;
        }
        data = (*data).next.lpQNext as *mut NSCacheData;
    }

    (*(lpNSInfo as lpNSCache)).present =
        (*(lpNSInfo as lpNSCache)).walkFirst.lpQHFirst as lpNSCacheData;
}
#[no_mangle]
pub unsafe extern "C" fn NS_WalkSessions(lpNSInfo: LPVOID, spMessageHeader: *mut *mut core::ffi::c_void, ansi: BOOL) -> LPDPSESSIONDESC2 {
    let mut lpSessionDesc: LPDPSESSIONDESC2;
    let lpCache: lpNSCache = lpNSInfo as lpNSCache;

    /* Test for end of the list */
    if (*lpCache).present.is_null() {
        return core::ptr::null_mut();
    }

    lpSessionDesc = if ansi != 0 {
        (*(*lpCache).present).dataA
    } else {
        (*(*lpCache).present).data
    };

    if !spMessageHeader.is_null() {
        *spMessageHeader = (*(*lpCache).present).lpNSAddrHdr as *mut core::ffi::c_void;
    }

    /* Advance tracking pointer */
    (*lpCache).present = (*(*lpCache).present).walkNext.lpQNext as lpNSCacheData;

    return lpSessionDesc;
}
#[no_mangle]
pub unsafe extern "C" fn NS_PruneSessionCache(mut lpNSInfo: LPVOID) {
    let mut lpCache: lpNSCache = lpNSInfo as lpNSCache;
    let dwPresentTime: DWORD = timeGetTime() as DWORD;
    let dwPrunePeriod: DWORD = DPMSG_WAIT_60_SECS as DWORD;
    loop {
        let mut lpFirstData: lpNSCacheData = ::core::ptr::null_mut::<NSCacheData>();
        if (*lpCache).first.lpQHFirst.is_null() {
            break;
        }
        if dwPresentTime.wrapping_sub((*(*lpCache).first.lpQHFirst).dwTime) < dwPrunePeriod {
            break;
        } else {
            lpFirstData = (*lpCache).first.lpQHFirst as lpNSCacheData;
            loop {
                if !(*(*lpCache).first.lpQHFirst).next.lpQNext.is_null() {
                    (*(*(*lpCache).first.lpQHFirst).next.lpQNext).next.lpQPrev =
                        (*(*lpCache).first.lpQHFirst).next.lpQPrev;
                } else {
                    (*lpCache).first.lpQHLast = (*(*lpCache).first.lpQHFirst).next.lpQPrev;
                }
                *(*(*lpCache).first.lpQHFirst).next.lpQPrev =
                    (*(*lpCache).first.lpQHFirst).next.lpQNext;
                if !(0 != 0) {
                    break;
                }
            }
            cbReleaseNSNode(lpFirstData);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn NS_ReplyToEnumSessionsRequest(
    lpcMsg: *const ::core::ffi::c_void,
    lplpReplyData: *mut *mut ::core::ffi::c_void,
    lpdwReplySize: *mut DWORD,
    lpDP: *mut IDirectPlayImpl,
) {
    let mut rmsg: LPDPMSG_ENUMSESSIONSREPLY = ::core::ptr::null_mut::<tagDPMSG_ENUMSESSIONSREPLY>();
    let mut dwVariableSize: DWORD = 0;
    let mut dwVariableLen: DWORD = 0;
    WINE_FIXME!(": few fixed + need to check request for response, might need UNICODE input ability.\n");
    dwVariableLen = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        (*(*(*lpDP).dp2).lpSessionDesc).__bindgen_anon_1.lpszSessionNameA as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    dwVariableSize =
        (dwVariableLen as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
    *lpdwReplySize = ((*(*lpDP).dp2).spData.dwSPHeaderSize as usize)
        .wrapping_add(::core::mem::size_of::<tagDPMSG_ENUMSESSIONSREPLY>() as usize)
        .wrapping_add(dwVariableSize as usize) as DWORD;
    *lplpReplyData = calloc(
        (1 as size_t) as _,
        (*lpdwReplySize as size_t) as _,
    );
    rmsg = (*lplpReplyData as *mut BYTE).offset((*(*lpDP).dp2).spData.dwSPHeaderSize as isize)
        as LPDPMSG_ENUMSESSIONSREPLY;
    (*rmsg).envelope.dwMagic = DPMSGMAGIC_DPLAYMSG as DWORD;
    (*rmsg).envelope.wCommandId = DPMSGCMD_ENUMSESSIONSREPLY as WORD;
    (*rmsg).envelope.wVersion = DPMSGVER_DP6 as WORD;
    CopyMemory!(
        &raw mut (*rmsg).sd as *mut ::core::ffi::c_void,
        (*(*lpDP).dp2).lpSessionDesc as *const ::core::ffi::c_void,
        (*(*(*lpDP).dp2).lpSessionDesc).dwSize as size_t,
    );
    (*rmsg).dwUnknown = 0x0000005c as DWORD;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        (*(*(*lpDP).dp2).lpSessionDesc).__bindgen_anon_1.lpszSessionNameA as LPCSTR,
        -(1 as ::core::ffi::c_int),
        rmsg.offset(1 as isize) as LPWSTR,
        dwVariableLen as ::core::ffi::c_int,
    );
}
