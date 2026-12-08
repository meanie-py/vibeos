use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_0,
}

static mut assoc_list_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut assoc_list_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut assoc_list_cs_debug.ProcessLocksList,
            Blink: &raw mut assoc_list_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut assoc_list_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const assoc_list_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut client_assoc_list: list = unsafe {
    list {
        next: &raw const client_assoc_list as *mut list,
        prev: &raw const client_assoc_list as *mut list,
    }
};

static mut server_assoc_list: list = unsafe {
    list {
        next: &raw const server_assoc_list as *mut list,
        prev: &raw const server_assoc_list as *mut list,
    }
};

static mut last_assoc_group_id: LONG = 0;

#[repr(C)]
pub struct RpcContextHandle {
    pub entry: list,
    pub user_context: PVOID,
    pub rundown_routine: NDR_RUNDOWN,
    pub ctx_guard: PVOID,
    pub uuid: UUID,
    pub lock: CRITICAL_SECTION,
    pub refs: u32,
}

unsafe extern "C" fn RpcAssoc_Alloc(
    mut Protseq: LPCSTR,
    mut NetworkAddr: LPCSTR,
    mut Endpoint: LPCSTR,
    mut NetworkOptions: LPCWSTR,
    mut assoc_out: *mut *mut RpcAssoc,
) -> RPC_STATUS {
    let mut assoc: *mut RpcAssoc = core::ptr::null_mut::<RpcAssoc>();
    assoc = malloc(core::mem::size_of::<RpcAssoc>() as size_t) as *mut RpcAssoc;
    if assoc.is_null() {
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }
    (*assoc).refs = 1 as LONG;
    list_init(core::ptr::addr_of_mut!((*assoc).free_connection_pool));
    list_init(core::ptr::addr_of_mut!((*assoc).context_handle_list));
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*assoc).cs),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*assoc).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": RpcAssoc.cs", "\0").as_ptr() as DWORD_PTR;
    (*assoc).Protseq = strdup(Protseq as *const ::core::ffi::c_char) as LPSTR;
    (*assoc).NetworkAddr = strdup(NetworkAddr as *const ::core::ffi::c_char) as LPSTR;
    (*assoc).Endpoint = strdup(Endpoint as *const ::core::ffi::c_char) as LPSTR;
    (*assoc).NetworkOptions = wcsdup(NetworkOptions as *const u16) as LPWSTR;
    (*assoc).assoc_group_id = 0 as ULONG;
    (*assoc).connection_cnt = 0 as LONG;
    UuidCreate(core::ptr::addr_of_mut!((*assoc).http_uuid));
    list_init(core::ptr::addr_of_mut!((*assoc).entry));
    *assoc_out = assoc;
    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn compare_networkoptions(opts1: LPCWSTR, opts2: LPCWSTR) -> BOOL {
    if opts1.is_null() && opts2.is_null() {
        return (TRUE) as BOOL;
    }
    if opts1.is_null() || opts2.is_null() {
        return (FALSE) as BOOL;
    }
    return (wcscmp(opts1 as *const u16, opts2 as *const u16) == 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_GetAssociation(Protseq: LPCSTR, NetworkAddr: LPCSTR, Endpoint: LPCSTR, NetworkOptions: LPCWSTR, assoc_out: *mut *mut RpcAssoc) -> RPC_STATUS {
    let mut assoc: *mut RpcAssoc = core::ptr::null_mut::<RpcAssoc>();
    let mut status: RPC_STATUS = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));
    assoc = ((*core::ptr::addr_of_mut!(client_assoc_list)).next as *mut u8).offset(
        -(core::mem::offset_of!(RpcAssoc, entry) as isize),
    ) as *mut RpcAssoc;
    while core::ptr::addr_of_mut!((*assoc).entry) != core::ptr::addr_of_mut!(client_assoc_list) {
        if strcmp(
            Protseq as *const i8,
            (*assoc).Protseq as *const i8,
        ) == 0
            && strcmp(
                NetworkAddr as *const i8,
                (*assoc).NetworkAddr as *const i8,
            ) == 0
            && strcmp(
                Endpoint as *const i8,
                (*assoc).Endpoint as *const i8,
            ) == 0
            && compare_networkoptions(NetworkOptions, (*assoc).NetworkOptions as LPCWSTR) != 0
        {
            (*assoc).refs += 1;
            *assoc_out = assoc;
            LeaveCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));
            WINE_TRACE!("using existing assoc %p\n", assoc);
            return RPC_S_OK;
        }
        assoc = ((*assoc).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(RpcAssoc, entry) as isize),
        ) as *mut RpcAssoc;
    }

    status = RpcAssoc_Alloc(
        Protseq,
        NetworkAddr,
        Endpoint,
        NetworkOptions,
        core::ptr::addr_of_mut!(assoc),
    );
    if status != RPC_S_OK {
        LeaveCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));
        return status;
    }
    list_add_head(
        core::ptr::addr_of_mut!(client_assoc_list),
        core::ptr::addr_of_mut!((*assoc).entry),
    );
    *assoc_out = assoc;

    LeaveCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));

    WINE_TRACE!("new assoc %p\n", assoc);

    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RpcServerAssoc_GetAssociation(mut Protseq: LPCSTR, mut NetworkAddr: LPCSTR, mut Endpoint: LPCSTR, mut NetworkOptions: LPCWSTR, mut assoc_gid: ULONG, mut assoc_out: *mut *mut RpcAssoc) -> RPC_STATUS {
    let mut assoc: *mut RpcAssoc = core::ptr::null_mut::<RpcAssoc>();
    let mut status: RPC_STATUS = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));
    if assoc_gid != 0 {
        assoc = (server_assoc_list.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(RpcAssoc, entry) as isize),
        ) as *mut RpcAssoc;
        while core::ptr::addr_of_mut!((*assoc).entry)
            != core::ptr::addr_of_mut!(server_assoc_list)
        {
            /* FIXME: NetworkAddr shouldn't be NULL */
            if (*assoc).assoc_group_id == assoc_gid
                && strcmp(
                    Protseq as *const core::ffi::c_char,
                    (*assoc).Protseq as *const core::ffi::c_char,
                ) == 0
                && (NetworkAddr.is_null()
                    || (*assoc).NetworkAddr.is_null()
                    || strcmp(
                        NetworkAddr as *const core::ffi::c_char,
                        (*assoc).NetworkAddr as *const core::ffi::c_char,
                    ) == 0)
                && strcmp(
                    Endpoint as *const core::ffi::c_char,
                    (*assoc).Endpoint as *const core::ffi::c_char,
                ) == 0
                && (((*assoc).NetworkOptions.is_null() as core::ffi::c_int)
                    == (NetworkOptions.is_null() as core::ffi::c_int)
                    && (NetworkOptions.is_null()
                        || wcscmp(
                            NetworkOptions as *const u16,
                            (*assoc).NetworkOptions as *const u16,
                        ) == 0))
            {
                (*assoc).refs += 1;
                *assoc_out = assoc;
                LeaveCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));
                WINE_TRACE!("using existing assoc %p\n", assoc);
                return RPC_S_OK;
            }
            assoc = ((*assoc).entry.next as *mut core::ffi::c_char).offset(
                -(core::mem::offset_of!(RpcAssoc, entry) as isize),
            ) as *mut RpcAssoc;
        }
        *assoc_out = core::ptr::null_mut::<RpcAssoc>();
        LeaveCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));
        return (RPC_S_NO_CONTEXT_AVAILABLE) as RPC_STATUS;
    }

    status = RpcAssoc_Alloc(
        Protseq,
        NetworkAddr,
        Endpoint,
        NetworkOptions,
        core::ptr::addr_of_mut!(assoc),
    );
    if status != RPC_S_OK {
        LeaveCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));
        return status;
    }
    (*assoc).assoc_group_id = InterlockedIncrement(
        core::ptr::addr_of_mut!(last_assoc_group_id) as *mut core::ffi::c_long,
    ) as ULONG;
    list_add_head(
        core::ptr::addr_of_mut!(server_assoc_list),
        core::ptr::addr_of_mut!((*assoc).entry),
    );
    *assoc_out = assoc;

    LeaveCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));

    WINE_TRACE!("new assoc %p\n", assoc);

    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RpcAssoc_Release(assoc: *mut RpcAssoc) -> ULONG {
    let mut refs: ULONG = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));
    (*assoc).refs = (*assoc).refs.wrapping_sub(1);
    refs = ((*assoc).refs) as ULONG;
    if refs == 0 {
        list_remove(core::ptr::addr_of_mut!((*assoc).entry));
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(assoc_list_cs));

    if refs == 0 {
        let mut Connection: *mut RpcConnection = core::ptr::null_mut();
        let mut cursor2: *mut RpcConnection = core::ptr::null_mut();
        let mut context_handle: *mut RpcContextHandle = core::ptr::null_mut();
        let mut context_handle_cursor: *mut RpcContextHandle = core::ptr::null_mut();

        Connection = ((*assoc).free_connection_pool.next as *mut u8)
            .sub(core::mem::offset_of!(RpcConnection, conn_pool_entry))
            as *mut RpcConnection;
        cursor2 = ((*Connection).conn_pool_entry.next as *mut u8)
            .sub(core::mem::offset_of!(RpcConnection, conn_pool_entry))
            as *mut RpcConnection;
        while core::ptr::addr_of_mut!((*Connection).conn_pool_entry)
            != core::ptr::addr_of_mut!((*assoc).free_connection_pool)
        {
            list_remove(core::ptr::addr_of_mut!((*Connection).conn_pool_entry));
            RPCRT4_ReleaseConnection(Connection);
            Connection = cursor2;
            cursor2 = ((*Connection).conn_pool_entry.next as *mut u8)
                .sub(core::mem::offset_of!(RpcConnection, conn_pool_entry))
                as *mut RpcConnection;
        }

        context_handle = ((*assoc).context_handle_list.next as *mut u8)
            .sub(core::mem::offset_of!(RpcContextHandle, entry))
            as *mut RpcContextHandle;
        context_handle_cursor = ((*context_handle).entry.next as *mut u8)
            .sub(core::mem::offset_of!(RpcContextHandle, entry))
            as *mut RpcContextHandle;
        while core::ptr::addr_of_mut!((*context_handle).entry)
            != core::ptr::addr_of_mut!((*assoc).context_handle_list)
        {
            RpcContextHandle_Destroy(context_handle);
            context_handle = context_handle_cursor;
            context_handle_cursor = ((*context_handle).entry.next as *mut u8)
                .sub(core::mem::offset_of!(RpcContextHandle, entry))
                as *mut RpcContextHandle;
        }

        free((*assoc).NetworkOptions as *mut core::ffi::c_void);
        free((*assoc).Endpoint as *mut core::ffi::c_void);
        free((*assoc).NetworkAddr as *mut core::ffi::c_void);
        free((*assoc).Protseq as *mut core::ffi::c_void);

        (*(*assoc).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*assoc).cs));

        free(assoc as *mut core::ffi::c_void);
    }

    return refs;
}

unsafe extern "C" fn RpcAssoc_BindConnection(
    assoc: *const RpcAssoc,
    conn: *mut RpcConnection,
    InterfaceId: *const RPC_SYNTAX_IDENTIFIER,
    TransferSyntax: *const RPC_SYNTAX_IDENTIFIER,
) -> RPC_STATUS {
    let mut hdr: *mut RpcPktHdr = core::ptr::null_mut();
    let mut response_hdr: *mut RpcPktHdr = core::ptr::null_mut();
    let mut msg: RPC_MESSAGE = core::mem::zeroed();
    let mut status: RPC_STATUS;
    let mut auth_data: *mut u8 = core::ptr::null_mut();
    let mut auth_length: ULONG = 0;

    hdr = RPCRT4_BuildBindHeader(NDR_LOCAL_DATA_REPRESENTATION,
                                 (RPC_MAX_PACKET_SIZE as u16), (RPC_MAX_PACKET_SIZE as u16),
                                 (*assoc).assoc_group_id,
                                 InterfaceId, TransferSyntax);

    status = RPCRT4_Send(conn, hdr, core::ptr::null_mut(), 0);
    free(hdr as *mut core::ffi::c_void);
    if status != RPC_S_OK {
        return status;
    }

    status = RPCRT4_ReceiveWithAuth(conn, core::ptr::addr_of_mut!(response_hdr), core::ptr::addr_of_mut!(msg), core::ptr::addr_of_mut!(auth_data), core::ptr::addr_of_mut!(auth_length));
    if status != RPC_S_OK {
        ERR!("receive failed with error %ld\n", status);
        return status;
    }

    match ((*response_hdr).common.ptype as i32) as u32 {
        PKT_BIND_ACK => {
            let server_address: *mut RpcAddressString = msg.Buffer as *mut RpcAddressString;
            if (msg.BufferLength as usize) >= (FIELD_OFFSET!(RpcAddressString, string[0]) as usize)
                || (msg.BufferLength as usize) >= ROUND_UP!((FIELD_OFFSET!(RpcAddressString, string[(*server_address).length as usize]) as usize), 4)
            {
                let remaining: u16 = ((msg.BufferLength as usize)
                    .wrapping_sub((ROUND_UP!((FIELD_OFFSET!(RpcAddressString, string[(*server_address).length as usize]) as usize), 4)) as usize)) as u16;
                let results: *mut RpcResultList = ((server_address as ULONG_PTR)
                    .wrapping_add(ROUND_UP!((FIELD_OFFSET!(RpcAddressString, string[(*server_address).length as usize]) as usize), 4) as ULONG_PTR))
                    as *mut RpcResultList;
                if (*results).num_results == 1
                    && (remaining as usize) >= (FIELD_OFFSET!(RpcResultList, results[(*results).num_results as usize]) as usize)
                {
                    match ((*results).results[0].result as i32) as u32 {
                        RESULT_ACCEPT => {
                            /* respond to authorization request */
                            if (auth_length as usize) > core::mem::size_of::<RpcAuthVerifier>() {
                                status = RPCRT4_ClientConnectionAuth(conn,
                                                                auth_data.add(core::mem::size_of::<RpcAuthVerifier>()),
                                                                auth_length);
                            }
                            if status == RPC_S_OK {
                                (*conn).assoc_group_id = (*response_hdr).bind_ack.assoc_gid as ULONG;
                                (*conn).MaxTransmissionSize = (*response_hdr).bind_ack.max_tsize as USHORT;
                                (*conn).ActiveInterface = *InterfaceId;
                            }
                        }
                        RESULT_PROVIDER_REJECTION => {
                            match ((*results).results[0].reason as i32) as u32 {
                                REASON_ABSTRACT_SYNTAX_NOT_SUPPORTED => {
                                    ERR!("syntax %s, %d.%d not supported\n",
                                        debugstr_guid(core::ptr::addr_of!((*InterfaceId).SyntaxGUID)),
                                        (*InterfaceId).SyntaxVersion.MajorVersion as i32,
                                        (*InterfaceId).SyntaxVersion.MinorVersion as i32);
                                    status = (RPC_S_UNKNOWN_IF) as RPC_STATUS;
                                }
                                REASON_TRANSFER_SYNTAXES_NOT_SUPPORTED => {
                                    ERR!("transfer syntax not supported\n");
                                    status = (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
                                }
                                REASON_NONE | _ => {
                                    status = (RPC_S_CALL_FAILED_DNE) as RPC_STATUS;
                                }
                            }
                        }
                        RESULT_USER_REJECTION | _ => {
                            ERR!("rejection result %d\n", (*results).results[0].result as i32);
                            status = (RPC_S_CALL_FAILED_DNE) as RPC_STATUS;
                        }
                    }
                } else {
                    ERR!("incorrect results size\n");
                    status = (RPC_S_CALL_FAILED_DNE) as RPC_STATUS;
                }
            } else {
                ERR!("bind ack packet too small (%d)\n", msg.BufferLength);
                status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
            }
        }
        PKT_BIND_NACK => {
            match ((*response_hdr).bind_nack.reject_reason as i32) as u32 {
                REJECT_LOCAL_LIMIT_EXCEEDED | REJECT_TEMPORARY_CONGESTION => {
                    ERR!("server too busy\n");
                    status = (RPC_S_SERVER_TOO_BUSY) as RPC_STATUS;
                }
                REJECT_PROTOCOL_VERSION_NOT_SUPPORTED => {
                    ERR!("protocol version not supported\n");
                    status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                }
                REJECT_UNKNOWN_AUTHN_SERVICE => {
                    ERR!("unknown authentication service\n");
                    status = (RPC_S_UNKNOWN_AUTHN_SERVICE) as RPC_STATUS;
                }
                REJECT_INVALID_CHECKSUM => {
                    ERR!("invalid checksum\n");
                    status = (RPC_S_ACCESS_DENIED) as RPC_STATUS;
                }
                _ => {
                    ERR!("rejected bind for reason %d\n", (*response_hdr).bind_nack.reject_reason as i32);
                    status = (RPC_S_CALL_FAILED_DNE) as RPC_STATUS;
                }
            }
        }
        _ => {
            ERR!("wrong packet type received %d\n", (*response_hdr).common.ptype as i32);
            status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
        }
    }

    I_RpcFree(msg.Buffer);
    free(response_hdr as *mut core::ffi::c_void);
    free(auth_data as *mut core::ffi::c_void);
    return status;
}

unsafe extern "C" fn RpcAssoc_GetIdleConnection(
    mut assoc: *mut RpcAssoc,
    mut InterfaceId: *const RPC_SYNTAX_IDENTIFIER,
    mut TransferSyntax: *const RPC_SYNTAX_IDENTIFIER,
    mut AuthInfo: *const RpcAuthInfo,
    mut QOS: *const RpcQualityOfService,
) -> *mut RpcConnection {
    let mut Connection: *mut RpcConnection = core::ptr::null_mut::<RpcConnection>();
    EnterCriticalSection(&raw mut (*assoc).cs);
    /* try to find a compatible connection from the connection pool */
    Connection = ((*assoc).free_connection_pool.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(RpcConnection, conn_pool_entry)
            as core::ffi::c_ulonglong as isize),
    ) as *mut RpcConnection;
    while &raw mut (*Connection).conn_pool_entry != &raw mut (*assoc).free_connection_pool {
        if memcmp(
            &raw mut (*Connection).ActiveInterface as *const core::ffi::c_void,
            InterfaceId as *const core::ffi::c_void,
            core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as size_t,
        ) == 0
            && RpcAuthInfo_IsEqual((*Connection).AuthInfo, AuthInfo) != 0
            && RpcQualityOfService_IsEqual((*Connection).QOS, QOS) != 0
        {
            list_remove(&raw mut (*Connection).conn_pool_entry);
            LeaveCriticalSection(&raw mut (*assoc).cs);
            WINE_TRACE!("got connection from pool %p\n", Connection);
            return Connection;
        }
        Connection = ((*Connection).conn_pool_entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(RpcConnection, conn_pool_entry)
                as core::ffi::c_ulonglong as isize),
        ) as *mut RpcConnection;
    }
    LeaveCriticalSection(&raw mut (*assoc).cs);
    return core::ptr::null_mut::<RpcConnection>();
}
#[no_mangle]
pub unsafe extern "C" fn RpcAssoc_GetClientConnection(assoc: *mut RpcAssoc, InterfaceId: *const RPC_SYNTAX_IDENTIFIER, TransferSyntax: *const RPC_SYNTAX_IDENTIFIER, AuthInfo: *mut RpcAuthInfo, QOS: *mut RpcQualityOfService, CookieAuth: LPCWSTR, Connection: *mut *mut RpcConnection, from_cache: *mut BOOL) -> RPC_STATUS {
    let mut NewConnection: *mut RpcConnection = core::ptr::null_mut::<RpcConnection>();
    let mut status: RPC_STATUS = 0;

    *Connection = RpcAssoc_GetIdleConnection(assoc, InterfaceId, TransferSyntax, AuthInfo, QOS);
    if !(*Connection).is_null() {
        WINE_TRACE!("return idle connection %p for association %p\n", *Connection, assoc);
        if !from_cache.is_null() {
            *from_cache = TRUE as BOOL;
        }
        return RPC_S_OK as RPC_STATUS;
    }

    /* create a new connection */
    status = RPCRT4_CreateConnection(
        &raw mut NewConnection,
        (FALSE) as BOOL,
        (*assoc).Protseq as LPCSTR,
        (*assoc).NetworkAddr as LPCSTR,
        (*assoc).Endpoint as LPCSTR,
        (*assoc).NetworkOptions as LPCWSTR,
        AuthInfo,
        QOS,
        CookieAuth,
    );
    if status != RPC_S_OK as RPC_STATUS {
        return status;
    }

    (*NewConnection).assoc = assoc as *mut _RpcAssoc;
    status = RPCRT4_OpenClientConnection(NewConnection);
    if status != RPC_S_OK as RPC_STATUS {
        RPCRT4_ReleaseConnection(NewConnection);
        return status;
    }

    status = RpcAssoc_BindConnection(assoc, NewConnection, InterfaceId, TransferSyntax);
    if status != RPC_S_OK as RPC_STATUS {
        RPCRT4_ReleaseConnection(NewConnection);
        return status;
    }

    InterlockedIncrement(
        core::ptr::addr_of_mut!((*assoc).connection_cnt) as *mut ::core::ffi::c_long,
    );

    WINE_TRACE!("return new connection %p for association %p\n", *Connection, assoc);

    *Connection = NewConnection;
    if !from_cache.is_null() {
        *from_cache = FALSE as BOOL;
    }
    return RPC_S_OK as RPC_STATUS;
}
#[no_mangle]
pub unsafe extern "C" fn RpcAssoc_ReleaseIdleConnection(assoc: *mut RpcAssoc, Connection: *mut RpcConnection) {
    assert!((*Connection).server == 0);
    (*Connection).async_state = core::ptr::null_mut();
    EnterCriticalSection(core::ptr::addr_of_mut!((*assoc).cs));
    if (*assoc).assoc_group_id == 0 {
        (*assoc).assoc_group_id = (*Connection).assoc_group_id;
    }
    list_add_head(
        core::ptr::addr_of_mut!((*assoc).free_connection_pool),
        core::ptr::addr_of_mut!((*Connection).conn_pool_entry),
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!((*assoc).cs));
}
#[no_mangle]
pub unsafe extern "C" fn RpcAssoc_ConnectionReleased(assoc: *mut RpcAssoc) {
    if InterlockedDecrement(core::ptr::addr_of_mut!((*assoc).connection_cnt)) != 0 {
        return;
    }

    (*assoc).assoc_group_id = 0;
}
#[no_mangle]
pub unsafe extern "C" fn RpcServerAssoc_AllocateContextHandle(assoc: *mut RpcAssoc, CtxGuard: *mut core::ffi::c_void, SContext: *mut NDR_SCONTEXT) -> RPC_STATUS {
    let mut context_handle: *mut RpcContextHandle;

    context_handle = calloc((1 as usize) as _, (core::mem::size_of::<RpcContextHandle>() as usize) as _) as *mut RpcContextHandle;
    if context_handle.is_null() {
        return RPC_S_OUT_OF_MEMORY as RPC_STATUS;
    }

    (*context_handle).ctx_guard = CtxGuard;
    InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*context_handle).lock), 0 as DWORD, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD);
    (*(*context_handle).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = concat!(file!(), ": RpcContextHandle.lock\0").as_ptr() as DWORD_PTR;
    (*context_handle).refs = 1 as core::ffi::c_uint;

    /* lock here to mirror unmarshall, so we don't need to special-case the
     * freeing of a non-marshalled context handle */
    EnterCriticalSection(core::ptr::addr_of_mut!((*context_handle).lock));

    EnterCriticalSection(core::ptr::addr_of_mut!((*assoc).cs));
    list_add_tail(core::ptr::addr_of_mut!((*assoc).context_handle_list), core::ptr::addr_of_mut!((*context_handle).entry));
    LeaveCriticalSection(core::ptr::addr_of_mut!((*assoc).cs));

    *SContext = context_handle as NDR_SCONTEXT;
    return RPC_S_OK as RPC_STATUS;
}
#[no_mangle]
pub unsafe extern "C" fn RpcContextHandle_IsGuardCorrect(SContext: NDR_SCONTEXT, CtxGuard: *mut core::ffi::c_void) -> BOOL {
    let context_handle: *mut RpcContextHandle = SContext as *mut RpcContextHandle;
    return ((*context_handle).ctx_guard == CtxGuard) as i32;
}
#[no_mangle]
pub unsafe extern "C" fn RpcServerAssoc_FindContextHandle(
    assoc: *mut RpcAssoc,
    uuid: *const UUID,
    CtxGuard: *mut core::ffi::c_void,
    Flags: ULONG,
    SContext: *mut NDR_SCONTEXT,
) -> RPC_STATUS {
    let mut context_handle: *mut RpcContextHandle = core::ptr::null_mut::<RpcContextHandle>();

    EnterCriticalSection(&raw mut (*assoc).cs);
    context_handle = ((*assoc).context_handle_list.next as *mut u8).offset(
        -(core::mem::offset_of!(RpcContextHandle, entry) as isize),
    ) as *mut RpcContextHandle;
    while &raw mut (*context_handle).entry != &raw mut (*assoc).context_handle_list {
        if RpcContextHandle_IsGuardCorrect(context_handle as NDR_SCONTEXT, CtxGuard) != 0
            && memcmp(
                &raw mut (*context_handle).uuid as *const core::ffi::c_void,
                uuid as *const core::ffi::c_void,
                core::mem::size_of::<UUID>() as usize,
            ) == 0
        {
            *SContext = context_handle as NDR_SCONTEXT;
            let fresh15 = (*context_handle).refs;
            (*context_handle).refs = (*context_handle).refs.wrapping_add(1);
            if fresh15 != 0 {
                LeaveCriticalSection(&raw mut (*assoc).cs);
                EnterCriticalSection(&raw mut (*context_handle).lock);
                return RPC_S_OK;
            }
        }
        context_handle = ((*context_handle).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(RpcContextHandle, entry) as isize),
        ) as *mut RpcContextHandle;
    }
    LeaveCriticalSection(&raw mut (*assoc).cs);

    ERR!(
        "no context handle found for uuid %s, guard %p\n",
        debugstr_guid(uuid),
        CtxGuard
    );
    return (ERROR_INVALID_HANDLE) as RPC_STATUS;
}
#[no_mangle]
pub unsafe extern "C" fn RpcServerAssoc_UpdateContextHandle(
    mut assoc: *mut RpcAssoc,
    mut SContext: NDR_SCONTEXT,
    mut CtxGuard: *mut ::core::ffi::c_void,
    mut rundown_routine: NDR_RUNDOWN,
) -> RPC_STATUS {
    let mut context_handle: *mut RpcContextHandle = SContext as *mut RpcContextHandle;
    let mut status: RPC_STATUS = 0;
    if RpcContextHandle_IsGuardCorrect(context_handle as NDR_SCONTEXT, CtxGuard) == 0 {
        return (ERROR_INVALID_HANDLE) as RPC_STATUS;
    }
    EnterCriticalSection(&raw mut (*assoc).cs);
    if UuidIsNil(&raw mut (*context_handle).uuid, &raw mut status) != 0 {
        /* add a ref for the data being valid */
        (*context_handle).refs = (*context_handle).refs.wrapping_add(1);
        UuidCreate(&raw mut (*context_handle).uuid);
        (*context_handle).rundown_routine = rundown_routine;
        WINE_TRACE!("allocated uuid %s for context handle %p\n", debugstr_guid(&raw mut (*context_handle).uuid), context_handle);
    }
    LeaveCriticalSection(&raw mut (*assoc).cs);

    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RpcContextHandle_GetUuid(SContext: NDR_SCONTEXT, uuid: *mut UUID) {
    let context_handle: *mut RpcContextHandle = SContext as *mut RpcContextHandle;
    *uuid = (*context_handle).uuid;
}

unsafe extern "C" fn RpcContextHandle_Destroy(context_handle: *mut RpcContextHandle) {
    if !(*context_handle).user_context.is_null() && (*context_handle).rundown_routine.is_some() {
        (*context_handle)
            .rundown_routine
            .unwrap_unchecked()((*context_handle).user_context);
    }

    (*(*context_handle).lock.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*context_handle).lock));

    free(context_handle as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn RpcServerAssoc_ReleaseContextHandle(assoc: *mut RpcAssoc, SContext: NDR_SCONTEXT, release_lock: BOOL) -> ::core::ffi::c_uint {
    let context_handle: *mut RpcContextHandle = SContext as *mut RpcContextHandle;
    let refs: ::core::ffi::c_uint;
    if release_lock != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*context_handle).lock));
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*assoc).cs));
    (*context_handle).refs = (*context_handle).refs.wrapping_sub(1);
    refs = (*context_handle).refs;
    if refs == 0 {
        list_remove(core::ptr::addr_of_mut!((*context_handle).entry));
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*assoc).cs));

    if refs == 0 {
        RpcContextHandle_Destroy(context_handle);
    }

    return refs;
}
