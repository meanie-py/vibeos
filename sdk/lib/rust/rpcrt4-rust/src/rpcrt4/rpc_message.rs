use crate::rpcrt4::rpc_binding::RPCRT4_AddRefBinding;
use crate::rpcrt4::rpc_binding::RPCRT4_CloseBinding;
use crate::rpcrt4::rpc_binding::RPCRT4_OpenBinding;
use crate::rpcrt4::rpc_binding::RPCRT4_ReleaseBinding;
use crate::rpcrt4::rpc_binding::RpcAuthInfo_Create;
use crate::rpcrt4::rpc_binding::RpcAuthInfo_Release;
use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    fn calloc(nmemb: usize, size: usize) -> *mut core::ffi::c_void;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut header_sizes: [DWORD; 21] = [
        ::core::mem::size_of::<RpcPktRequestHdr>() as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        ::core::mem::size_of::<RpcPktResponseHdr>() as DWORD,
        ::core::mem::size_of::<RpcPktFaultHdr>() as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        ::core::mem::size_of::<RpcPktBindHdr>() as DWORD,
        ::core::mem::size_of::<RpcPktBindAckHdr>() as DWORD,
        ::core::mem::size_of::<RpcPktBindNAckHdr>() as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        ::core::mem::size_of::<RpcPktAuth3Hdr>() as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        0 as ::core::ffi::c_int as DWORD,
        ::core::mem::size_of::<RpcPktHttpHdr>() as DWORD,
    ];

// WINE_DEFAULT_DEBUG_CHANNEL(rpc): debug channel registration macro, no Rust declaration emitted.
pub const AUTH_ALIGNMENT: u32 = 16;
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_GetHeaderSize(Header: *const RpcPktHdr) -> DWORD {
    let header_sizes_local: [DWORD; 21] = [
        core::mem::size_of::<RpcPktRequestHdr>() as DWORD, 0, core::mem::size_of::<RpcPktResponseHdr>() as DWORD,
        core::mem::size_of::<RpcPktFaultHdr>() as DWORD, 0, 0, 0, 0, 0, 0, 0, core::mem::size_of::<RpcPktBindHdr>() as DWORD,
        core::mem::size_of::<RpcPktBindAckHdr>() as DWORD, core::mem::size_of::<RpcPktBindNAckHdr>() as DWORD,
        0, 0, core::mem::size_of::<RpcPktAuth3Hdr>() as DWORD, 0, 0, 0, core::mem::size_of::<RpcPktHttpHdr>() as DWORD
    ];
    let mut ret: ULONG = 0;

    if ((*Header).common.ptype as usize) < ARRAY_SIZE!(header_sizes_local) as usize {
        ret = header_sizes_local[(*Header).common.ptype as usize];
        if ret == 0 {
            FIXME!("unhandled packet type %u\n", (*Header).common.ptype as u32);
        }
        if ((*Header).common.flags as u32 & RPC_FLG_OBJECT_UUID) != 0 {
            ret = ret.wrapping_add(core::mem::size_of::<UUID>() as ULONG);
        }
    } else {
        WARN!("invalid packet type %u\n", (*Header).common.ptype as u32);
    }

    return ret;
}

unsafe extern "C" fn packet_has_body(Header: *const RpcPktHdr) -> BOOL {
    return ((*Header).common.ptype as ::core::ffi::c_int == PKT_FAULT as ::core::ffi::c_int
        || (*Header).common.ptype as ::core::ffi::c_int == PKT_REQUEST as ::core::ffi::c_int
        || (*Header).common.ptype as ::core::ffi::c_int == PKT_RESPONSE as ::core::ffi::c_int)
        as BOOL;
}

unsafe extern "C" fn packet_has_auth_verifier(Header: *const RpcPktHdr) -> BOOL {
    return (!((*Header).common.ptype as ::core::ffi::c_int == PKT_BIND_NACK as ::core::ffi::c_int)
        && !((*Header).common.ptype as ::core::ffi::c_int == PKT_SHUTDOWN as ::core::ffi::c_int))
        as BOOL;
}

unsafe extern "C" fn packet_does_auth_negotiation(Header: *const RpcPktHdr) -> BOOL {
    match ((*Header).common.ptype as ::core::ffi::c_int) as u32 {
        PKT_BIND
        | PKT_BIND_ACK
        | PKT_AUTH3
        | PKT_ALTER_CONTEXT
        | PKT_ALTER_CONTEXT_RESP => {
            return (TRUE) as BOOL;
        }
        _ => {
            return (FALSE) as BOOL;
        }
    }
}

unsafe extern "C" fn RPCRT4_BuildCommonHeader(
    Header: *mut RpcPktCommonHdr,
    PacketType: ::core::ffi::c_uchar,
    DataRepresentation: ULONG,
) {
    (*Header).rpc_ver = (RPC_VER_MAJOR as u8);
    (*Header).rpc_ver_minor = (RPC_VER_MINOR as u8);
    (*Header).ptype = PacketType;
    (*Header).drep[0 as usize] = LOBYTE!(LOWORD!(DataRepresentation));
    (*Header).drep[1 as usize] = HIBYTE!(LOWORD!(DataRepresentation));
    (*Header).drep[2 as usize] = LOBYTE!(HIWORD!(DataRepresentation));
    (*Header).drep[3 as usize] = HIBYTE!(HIWORD!(DataRepresentation));
    (*Header).auth_len = 0;
    (*Header).call_id = 1;
    (*Header).flags = 0;
    /* Flags and fragment length are computed in RPCRT4_Send. */
}

unsafe extern "C" fn RPCRT4_BuildRequestHeader(
    mut DataRepresentation: ULONG,
    mut BufferLength: ULONG,
    mut ProcNum: ::core::ffi::c_ushort,
    mut ObjectUuid: *mut UUID,
) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktHdr = core::ptr::null_mut::<RpcPktHdr>();
    let mut has_object: BOOL = 0;
    let mut status: RPC_STATUS = 0;
    has_object = (!ObjectUuid.is_null()
        && UuidIsNil(ObjectUuid, core::ptr::addr_of_mut!(status)) == 0)
        as ::core::ffi::c_int as BOOL;
    header = calloc(
        1 as size_t,
        (core::mem::size_of::<RpcPktRequestHdr>() as size_t).wrapping_add(
            if has_object != 0 {
                core::mem::size_of::<UUID>() as size_t
            } else {
                0 as size_t
            },
        ),
    ) as *mut RpcPktHdr;
    if header.is_null() {
        return core::ptr::null_mut::<RpcPktHdr>();
    }

    RPCRT4_BuildCommonHeader(
        core::ptr::addr_of_mut!((*header).common),
        PKT_REQUEST as ::core::ffi::c_uchar,
        DataRepresentation,
    );
    (*header).common.frag_len =
        core::mem::size_of::<RpcPktRequestHdr>() as ::core::ffi::c_ushort;
    (*header).request.alloc_hint = BufferLength as ::core::ffi::c_uint;
    (*header).request.context_id = 0 as ::core::ffi::c_ushort;
    (*header).request.opnum = ProcNum;
    if has_object != 0 {
        (*header).common.flags = ((*header).common.flags as ::core::ffi::c_int
            | RPC_FLG_OBJECT_UUID as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        (*header).common.frag_len = ((*header).common.frag_len as ::core::ffi::c_ulonglong)
            .wrapping_add(core::mem::size_of::<UUID>() as ::core::ffi::c_ulonglong)
            as ::core::ffi::c_ushort;
        memcpy(
            (core::ptr::addr_of_mut!((*header).request)).offset(1 as isize)
                as *mut ::core::ffi::c_void,
            ObjectUuid as *const ::core::ffi::c_void,
            core::mem::size_of::<UUID>() as size_t,
        );
    }

    return header;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_BuildResponseHeader(DataRepresentation: ULONG, BufferLength: ULONG) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktResponseHdr = core::ptr::null_mut();

    header = calloc(1, core::mem::size_of::<RpcPktResponseHdr>()) as *mut RpcPktResponseHdr;
    if header.is_null() {
        return core::ptr::null_mut();
    }

    RPCRT4_BuildCommonHeader(core::ptr::addr_of_mut!((*header).common), (PKT_RESPONSE) as u8, DataRepresentation);
    (*header).common.frag_len = core::mem::size_of::<RpcPktResponseHdr>() as u16;
    (*header).alloc_hint = BufferLength;

    return header as *mut RpcPktHdr;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_BuildFaultHeader(DataRepresentation: ULONG, Status: RPC_STATUS) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktFaultHdr = core::ptr::null_mut();
    header = calloc(1 as size_t, core::mem::size_of::<RpcPktFaultHdr>() as size_t) as *mut RpcPktFaultHdr;
    if header.is_null() {
        return core::ptr::null_mut();
    }
    RPCRT4_BuildCommonHeader(core::ptr::addr_of_mut!((*header).common), PKT_FAULT as u8, DataRepresentation);
    (*header).common.frag_len = core::mem::size_of::<RpcPktFaultHdr>() as u16;
    (*header).status = (Status) as u32;

    return header as *mut RpcPktHdr;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_BuildBindHeader(
    DataRepresentation: ULONG,
    MaxTransmissionSize: ::core::ffi::c_ushort,
    MaxReceiveSize: ::core::ffi::c_ushort,
    AssocGroupId: ULONG,
    AbstractId: *const RPC_SYNTAX_IDENTIFIER,
    TransferId: *const RPC_SYNTAX_IDENTIFIER,
) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktHdr = core::ptr::null_mut::<RpcPktHdr>();
    let mut ctxt_elem: *mut RpcContextElement = core::ptr::null_mut::<RpcContextElement>();

    header = calloc(
        1 as usize,
        (core::mem::size_of::<RpcPktBindHdr>() as usize).wrapping_add(
            FIELD_OFFSET!(RpcContextElement, transfer_syntaxes[1]) as usize,
        ),
    ) as *mut RpcPktHdr;
    if header.is_null() {
        return core::ptr::null_mut::<RpcPktHdr>();
    }
    ctxt_elem = (core::ptr::addr_of_mut!((*header).bind))
        .offset(1 as isize) as *mut RpcContextElement;

    RPCRT4_BuildCommonHeader(
        core::ptr::addr_of_mut!((*header).common),
        PKT_BIND as u8,
        DataRepresentation,
    );
    (*header).common.frag_len = ((core::mem::size_of::<RpcPktBindHdr>() as usize).wrapping_add(
        FIELD_OFFSET!(RpcContextElement, transfer_syntaxes[1]) as usize,
    )) as ::core::ffi::c_ushort;
    (*header).bind.max_tsize = MaxTransmissionSize;
    (*header).bind.max_rsize = MaxReceiveSize;
    (*header).bind.assoc_gid = AssocGroupId as ::core::ffi::c_uint;
    (*header).bind.num_elements = 1 as ::core::ffi::c_uchar;
    (*ctxt_elem).num_syntaxes = 1 as ::core::ffi::c_uchar;
    (*ctxt_elem).abstract_syntax = *AbstractId;
    *(core::ptr::addr_of_mut!((*ctxt_elem).transfer_syntaxes) as *mut RPC_SYNTAX_IDENTIFIER)
        .offset(0 as isize) = *TransferId;

    return header;
}

unsafe extern "C" fn RPCRT4_BuildAuthHeader(DataRepresentation: ULONG) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktAuth3Hdr = core::ptr::null_mut::<RpcPktAuth3Hdr>();
    header = calloc(1, core::mem::size_of::<RpcPktAuth3Hdr>() as usize) as *mut RpcPktAuth3Hdr;
    if header.is_null() {
        return core::ptr::null_mut::<RpcPktHdr>();
    }
    RPCRT4_BuildCommonHeader(
        core::ptr::addr_of_mut!((*header).common),
        PKT_AUTH3 as u8,
        DataRepresentation,
    );
    (*header).common.frag_len = core::mem::size_of::<RpcPktAuth3Hdr>() as u16;

    return header as *mut RpcPktHdr;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_BuildBindNackHeader(mut DataRepresentation: ULONG, mut RpcVersion: ::core::ffi::c_uchar, mut RpcVersionMinor: ::core::ffi::c_uchar, mut RejectReason: ::core::ffi::c_ushort) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktBindNAckHdr;
    C_ASSERT!(core::mem::size_of::<RpcPktBindNAckHdr>() >= FIELD_OFFSET!(RpcPktBindNAckHdr, protocols[1]) as usize);

    header = calloc(1, core::mem::size_of::<RpcPktBindNAckHdr>()) as *mut RpcPktBindNAckHdr;
    if header.is_null() {
        return core::ptr::null_mut();
    }

    RPCRT4_BuildCommonHeader(
        core::ptr::addr_of_mut!((*header).common),
        PKT_BIND_NACK as u8,
        DataRepresentation,
    );
    (*header).common.frag_len = FIELD_OFFSET!(RpcPktBindNAckHdr, protocols[1]) as u16;
    (*header).reject_reason = RejectReason;
    (*header).protocols_count = 1 as u8;
    (*(*header).protocols.as_mut_ptr().add(0 as usize)).rpc_ver = RpcVersion;
    (*(*header).protocols.as_mut_ptr().add(0 as usize)).rpc_ver_minor = RpcVersionMinor;

    return header as *mut RpcPktHdr;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_BuildBindAckHeader(DataRepresentation: ULONG, MaxTransmissionSize: ::core::ffi::c_ushort, MaxReceiveSize: ::core::ffi::c_ushort, AssocGroupId: ULONG, ServerAddress: LPCSTR, ResultCount: ::core::ffi::c_uchar, Results: *const RpcResult) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktHdr = core::ptr::null_mut();
    let mut header_size: ULONG;
    let mut server_address: *mut RpcAddressString;
    let mut results: *mut RpcResultList;

    header_size = (core::mem::size_of::<RpcPktBindAckHdr>() as usize
        + ROUND_UP!(FIELD_OFFSET!(RpcAddressString, string[strlen(ServerAddress as *const ::core::ffi::c_char) as usize + 1]), 4) as usize
        + FIELD_OFFSET!(RpcResultList, results[ResultCount as usize]) as usize) as ULONG;

    header = calloc(1 as usize, header_size as usize) as *mut RpcPktHdr;
    if header.is_null() {
        return core::ptr::null_mut();
    }

    RPCRT4_BuildCommonHeader(
        core::ptr::addr_of_mut!((*header).common),
        PKT_BIND_ACK as ::core::ffi::c_uchar,
        DataRepresentation,
    );
    (*header).common.frag_len = header_size as ::core::ffi::c_ushort;
    (*header).bind_ack.max_tsize = MaxTransmissionSize;
    (*header).bind_ack.max_rsize = MaxReceiveSize;
    (*header).bind_ack.assoc_gid = AssocGroupId;
    server_address = (core::ptr::addr_of_mut!((*header).bind_ack)).offset(1 as isize) as *mut RpcAddressString;
    (*server_address).length = (strlen(ServerAddress as *const ::core::ffi::c_char) as usize + 1) as ::core::ffi::c_ushort;
    strcpy(
        core::ptr::addr_of_mut!((*server_address).string) as *mut ::core::ffi::c_char,
        ServerAddress as *const ::core::ffi::c_char,
    );
    /* results is 4-byte aligned */
    results = ((server_address as ULONG_PTR)
        + (ROUND_UP!(FIELD_OFFSET!(RpcAddressString, string[(*server_address).length as usize]), 4) as ULONG_PTR)) as *mut RpcResultList;
    (*results).num_results = ResultCount;
    memcpy(
        core::ptr::addr_of_mut!((*(*results).results.as_mut_ptr().add(0 as usize))) as *mut ::core::ffi::c_void,
        Results as *const ::core::ffi::c_void,
        ResultCount as usize * core::mem::size_of::<RpcResult>(),
    );

    return header;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_BuildHttpHeader(mut DataRepresentation: ULONG, mut flags: ::core::ffi::c_ushort, mut num_data_items: ::core::ffi::c_ushort, mut payload_size: ::core::ffi::c_uint) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktHdr = core::ptr::null_mut();
    header = calloc(
        1,
        core::mem::size_of::<RpcPktHttpHdr>() + payload_size as usize,
    ) as *mut RpcPktHdr;
    if header.is_null() {
        ERR!("failed to allocate memory\n");
        return core::ptr::null_mut();
    }

    RPCRT4_BuildCommonHeader(
        core::ptr::addr_of_mut!((*header).common),
        (PKT_HTTP) as u8,
        DataRepresentation,
    );
    (*header).common.flags = (RPC_FLG_FIRST | RPC_FLG_LAST) as u8;
    (*header).common.call_id = 0;
    (*header).common.frag_len = (core::mem::size_of::<RpcPktHttpHdr>() + payload_size as usize) as ::core::ffi::c_ushort;
    (*header).http.flags = flags;
    (*header).http.num_data_items = num_data_items;

    return header;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_BuildHttpConnectHeader(mut out_pipe: ::core::ffi::c_int, mut connection_uuid: *const UUID, mut pipe_uuid: *const UUID, mut association_uuid: *const UUID) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktHdr = ::core::ptr::null_mut::<RpcPktHdr>();
    let mut size: u32;
    let mut payload: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();

    size = (8 + 4 + core::mem::size_of::<UUID>()
        + 4 + core::mem::size_of::<UUID>() + 8) as u32;
    if out_pipe == 0 {
        size += (8 + 4
            + core::mem::size_of::<UUID>()) as u32;
    }

    header = RPCRT4_BuildHttpHeader(
        NDR_LOCAL_DATA_REPRESENTATION,
        0,
        if out_pipe != 0 { 4 } else { 6 },
        size,
    );
    if header.is_null() {
        return ::core::ptr::null_mut::<RpcPktHdr>();
    }
    payload = (core::ptr::addr_of_mut!((*header).http)).offset(1 as isize)
        as *mut ::core::ffi::c_char;

    // FIXME: what does this part of the payload do?
    // WRITE_HTTP_PAYLOAD_FIELD_UINT32(payload, COMMENT_TOKEN_ECHO____, COMMENT_TOKEN_ECHO____)
    *(payload as *mut u32) = 0x00000006 as u32;
    payload = payload.offset(4 as isize);
    *(payload as *mut u32) = 0x00000001 as u32;
    payload = payload.offset(4 as isize);

    // WRITE_HTTP_PAYLOAD_FIELD_UUID(payload, COMMENT_TOKEN_ECHO____, *connection_uuid)
    *(payload as *mut u32) = 0x00000003 as u32;
    payload = payload.offset(4 as isize);
    *(payload as *mut UUID) = *connection_uuid;
    payload = payload.offset(core::mem::size_of::<UUID>() as isize);

    // WRITE_HTTP_PAYLOAD_FIELD_UUID(payload, COMMENT_TOKEN_ECHO____, *pipe_uuid)
    *(payload as *mut u32) = 0x00000003 as u32;
    payload = payload.offset(4 as isize);
    *(payload as *mut UUID) = *pipe_uuid;
    payload = payload.offset(core::mem::size_of::<UUID>() as isize);

    if out_pipe != 0 {
        // FIXME: what does this part of the payload do?
        // WRITE_HTTP_PAYLOAD_FIELD_UINT32(payload, COMMENT_TOKEN_ECHO____, COMMENT_TOKEN_ECHO____)
        *(payload as *mut u32) = 0x00000000 as u32;
        payload = payload.offset(4 as isize);
        *(payload as *mut u32) = 0x00010000 as u32;
        payload = payload.offset(4 as isize);
    } else {
        // FIXME: what does this part of the payload do?
        // WRITE_HTTP_PAYLOAD_FIELD_UINT32(payload, COMMENT_TOKEN_ECHO____, COMMENT_TOKEN_ECHO____)
        *(payload as *mut u32) = 0x00000004 as u32;
        payload = payload.offset(4 as isize);
        *(payload as *mut u32) = 0x40000000 as u32;
        payload = payload.offset(4 as isize);

        // FIXME: what does this part of the payload do?
        // WRITE_HTTP_PAYLOAD_FIELD_UINT32(payload, COMMENT_TOKEN_ECHO____, COMMENT_TOKEN_ECHO____)
        *(payload as *mut u32) = 0x00000005 as u32;
        payload = payload.offset(4 as isize);
        *(payload as *mut u32) = 0x000493e0 as u32;
        payload = payload.offset(4 as isize);

        // WRITE_HTTP_PAYLOAD_FIELD_UUID(payload, COMMENT_TOKEN_ECHO____, *association_uuid)
        *(payload as *mut u32) = 0x0000000c as u32;
        payload = payload.offset(4 as isize);
        *(payload as *mut UUID) = *association_uuid;
        payload = payload.offset(core::mem::size_of::<UUID>() as isize);
    }

    return header;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_BuildHttpFlowControlHeader(mut server: BOOL, mut bytes_transmitted: ULONG, mut flow_control_increment: ULONG, mut pipe_uuid: *const UUID) -> *mut RpcPktHdr {
    let mut header: *mut RpcPktHdr = core::ptr::null_mut::<RpcPktHdr>();
    let mut payload: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
    header = RPCRT4_BuildHttpHeader(
        NDR_LOCAL_DATA_REPRESENTATION,
        0x2 as core::ffi::c_ushort,
        2 as core::ffi::c_ushort,
        ((5 as usize)
            .wrapping_mul(core::mem::size_of::<ULONG>() as usize)
            .wrapping_add(core::mem::size_of::<UUID>() as usize))
            as core::ffi::c_uint,
    );
    if header.is_null() {
        return core::ptr::null_mut::<RpcPktHdr>();
    }
    payload = (&raw mut (*header).http).offset(1 as core::ffi::c_int as isize)
        as *mut core::ffi::c_char;

    // WRITE_HTTP_PAYLOAD_FIELD_UINT32(payload, COMMENT_TOKEN_ECHO____, (server ? COMMENT_TOKEN_ECHO____ : COMMENT_TOKEN_ECHO____));
    *(payload as *mut core::ffi::c_uint) = 0x0000000d as core::ffi::c_uint;
    payload = payload.offset(4 as core::ffi::c_int as isize);
    *(payload as *mut core::ffi::c_uint) = (if server != 0 {
        0x0 as core::ffi::c_int
    } else {
        0x3 as core::ffi::c_int
    }) as core::ffi::c_uint;
    payload = payload.offset(4 as core::ffi::c_int as isize);

    // WRITE_HTTP_PAYLOAD_FIELD_FLOW_CONTROL(payload, bytes_transmitted, flow_control_increment, *pipe_uuid);
    *(payload as *mut core::ffi::c_uint) = 0x00000001 as core::ffi::c_uint;
    payload = payload.offset(4 as core::ffi::c_int as isize);
    *(payload as *mut core::ffi::c_uint) = bytes_transmitted as core::ffi::c_uint;
    payload = payload.offset(4 as core::ffi::c_int as isize);
    *(payload as *mut core::ffi::c_uint) = flow_control_increment as core::ffi::c_uint;
    payload = payload.offset(4 as core::ffi::c_int as isize);
    *(payload as *mut UUID) = *pipe_uuid;
    payload = payload.offset(core::mem::size_of::<UUID>() as usize as isize);

    return header;
}
#[no_mangle]
pub unsafe extern "C" fn RPC2NCA_STATUS(status: RPC_STATUS) -> NCA_STATUS {
    match (status) as u32 {
        ERROR_INVALID_HANDLE => return NCA_S_FAULT_CONTEXT_MISMATCH as NCA_STATUS,
        ERROR_OUTOFMEMORY => return NCA_S_FAULT_REMOTE_NO_MEMORY as NCA_STATUS,
        RPC_S_NOT_LISTENING => return NCA_S_SERVER_TOO_BUSY as NCA_STATUS,
        RPC_S_UNKNOWN_IF => return NCA_S_UNK_IF as NCA_STATUS,
        RPC_S_SERVER_TOO_BUSY => return NCA_S_SERVER_TOO_BUSY as NCA_STATUS,
        RPC_S_CALL_FAILED => return NCA_S_FAULT_UNSPEC as NCA_STATUS,
        RPC_S_CALL_FAILED_DNE => return NCA_S_MANAGER_NOT_ENTERED as NCA_STATUS,
        RPC_S_PROTOCOL_ERROR => return NCA_S_PROTO_ERROR as NCA_STATUS,
        RPC_S_UNSUPPORTED_TYPE => return NCA_S_UNSUPPORTED_TYPE as NCA_STATUS,
        RPC_S_INVALID_TAG => return NCA_S_FAULT_INVALID_TAG as NCA_STATUS,
        RPC_S_INVALID_BOUND => return NCA_S_FAULT_INVALID_BOUND as NCA_STATUS,
        RPC_S_PROCNUM_OUT_OF_RANGE => return NCA_S_OP_RNG_ERROR as NCA_STATUS,
        RPC_X_SS_HANDLES_MISMATCH => return NCA_S_FAULT_CONTEXT_MISMATCH as NCA_STATUS,
        RPC_S_CALL_CANCELLED => return NCA_S_FAULT_CANCEL as NCA_STATUS,
        RPC_S_COMM_FAILURE => return NCA_S_COMM_FAILURE as NCA_STATUS,
        RPC_X_WRONG_PIPE_ORDER => return NCA_S_FAULT_PIPE_ORDER as NCA_STATUS,
        RPC_X_PIPE_CLOSED => return NCA_S_FAULT_PIPE_CLOSED as NCA_STATUS,
        RPC_X_PIPE_DISCIPLINE_ERROR => return NCA_S_FAULT_PIPE_DISCIPLINE as NCA_STATUS,
        RPC_X_PIPE_EMPTY => return NCA_S_FAULT_PIPE_EMPTY as NCA_STATUS,
        STATUS_FLOAT_DIVIDE_BY_ZERO => return NCA_S_FAULT_FP_DIV_ZERO as NCA_STATUS,
        STATUS_FLOAT_INVALID_OPERATION => return NCA_S_FAULT_FP_ERROR as NCA_STATUS,
        STATUS_FLOAT_OVERFLOW => return NCA_S_FAULT_FP_OVERFLOW as NCA_STATUS,
        STATUS_FLOAT_UNDERFLOW => return NCA_S_FAULT_FP_UNDERFLOW as NCA_STATUS,
        STATUS_INTEGER_DIVIDE_BY_ZERO => return NCA_S_FAULT_INT_DIV_BY_ZERO as NCA_STATUS,
        STATUS_INTEGER_OVERFLOW => return NCA_S_FAULT_INT_OVERFLOW as NCA_STATUS,
        _ => return status as NCA_STATUS,
    }
}

unsafe extern "C" fn NCA2RPC_STATUS(status: NCA_STATUS) -> RPC_STATUS {
    match status {
        NCA_S_COMM_FAILURE => return RPC_S_COMM_FAILURE as RPC_STATUS,
        NCA_S_OP_RNG_ERROR => return RPC_S_PROCNUM_OUT_OF_RANGE as RPC_STATUS,
        NCA_S_UNK_IF => return RPC_S_UNKNOWN_IF as RPC_STATUS,
        NCA_S_YOU_CRASHED => return RPC_S_CALL_FAILED as RPC_STATUS,
        NCA_S_PROTO_ERROR => return RPC_S_PROTOCOL_ERROR as RPC_STATUS,
        NCA_S_OUT_ARGS_TOO_BIG => return ERROR_NOT_ENOUGH_SERVER_MEMORY as RPC_STATUS,
        NCA_S_SERVER_TOO_BUSY => return RPC_S_SERVER_TOO_BUSY as RPC_STATUS,
        NCA_S_UNSUPPORTED_TYPE => return RPC_S_UNSUPPORTED_TYPE as RPC_STATUS,
        NCA_S_FAULT_INT_DIV_BY_ZERO => return RPC_S_ZERO_DIVIDE as RPC_STATUS,
        NCA_S_FAULT_ADDR_ERROR => return RPC_S_ADDRESS_ERROR as RPC_STATUS,
        NCA_S_FAULT_FP_DIV_ZERO => return RPC_S_FP_DIV_ZERO as RPC_STATUS,
        NCA_S_FAULT_FP_UNDERFLOW => return RPC_S_FP_UNDERFLOW as RPC_STATUS,
        NCA_S_FAULT_FP_OVERFLOW => return RPC_S_FP_OVERFLOW as RPC_STATUS,
        NCA_S_FAULT_INVALID_TAG => return RPC_S_INVALID_TAG as RPC_STATUS,
        NCA_S_FAULT_INVALID_BOUND => return RPC_S_INVALID_BOUND as RPC_STATUS,
        NCA_S_RPC_VERSION_MISMATCH => return RPC_S_PROTOCOL_ERROR as RPC_STATUS,
        NCA_S_UNSPEC_REJECT => return RPC_S_CALL_FAILED_DNE as RPC_STATUS,
        NCA_S_BAD_ACTID => return RPC_S_CALL_FAILED_DNE as RPC_STATUS,
        NCA_S_WHO_ARE_YOU_FAILED => return RPC_S_CALL_FAILED as RPC_STATUS,
        NCA_S_MANAGER_NOT_ENTERED => return RPC_S_CALL_FAILED_DNE as RPC_STATUS,
        NCA_S_FAULT_CANCEL => return RPC_S_CALL_CANCELLED as RPC_STATUS,
        NCA_S_FAULT_ILL_INST => return RPC_S_ADDRESS_ERROR as RPC_STATUS,
        NCA_S_FAULT_FP_ERROR => return RPC_S_FP_OVERFLOW as RPC_STATUS,
        NCA_S_FAULT_INT_OVERFLOW => return RPC_S_ADDRESS_ERROR as RPC_STATUS,
        NCA_S_FAULT_UNSPEC => return RPC_S_CALL_FAILED as RPC_STATUS,
        NCA_S_FAULT_PIPE_EMPTY => return RPC_X_PIPE_EMPTY as RPC_STATUS,
        NCA_S_FAULT_PIPE_CLOSED => return RPC_X_PIPE_CLOSED as RPC_STATUS,
        NCA_S_FAULT_PIPE_ORDER => return RPC_X_WRONG_PIPE_ORDER as RPC_STATUS,
        NCA_S_FAULT_PIPE_DISCIPLINE => return RPC_X_PIPE_DISCIPLINE_ERROR as RPC_STATUS,
        NCA_S_FAULT_PIPE_COMM_ERROR => return RPC_S_COMM_FAILURE as RPC_STATUS,
        NCA_S_FAULT_PIPE_MEMORY => return ERROR_OUTOFMEMORY as RPC_STATUS,
        NCA_S_FAULT_CONTEXT_MISMATCH => return ERROR_INVALID_HANDLE as RPC_STATUS,
        NCA_S_FAULT_REMOTE_NO_MEMORY => return ERROR_NOT_ENOUGH_SERVER_MEMORY as RPC_STATUS,
        _ => return status as RPC_STATUS,
    };
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_IsValidHttpPacket(mut hdr: *mut RpcPktHdr, mut data: *mut ::core::ffi::c_uchar, mut data_len: ::core::ffi::c_ushort) -> BOOL {
    let mut i: ::core::ffi::c_ushort = 0;
    let mut p: *mut BYTE = data as *mut BYTE;
    while (i as ::core::ffi::c_int) < (*hdr).http.num_data_items as ::core::ffi::c_int {
        let mut type_0: ULONG = 0;

        if (data_len as usize) < ::core::mem::size_of::<ULONG>() as usize {
            return (FALSE) as BOOL;
        }
        type_0 = *(p as *mut ULONG);
        p = p.offset(::core::mem::size_of::<ULONG>() as usize as isize);
        data_len = (data_len as usize - ::core::mem::size_of::<ULONG>() as usize) as ::core::ffi::c_ushort;

        match type_0 {
            0x3 | 0xc => {
                if (data_len as usize) < ::core::mem::size_of::<GUID>() as usize {
                    return (FALSE) as BOOL;
                }
                p = p.offset(::core::mem::size_of::<GUID>() as usize as isize);
                data_len = (data_len as usize - ::core::mem::size_of::<GUID>() as usize) as ::core::ffi::c_ushort;
            }
            0x0 | 0x2 | 0x4 | 0x5 | 0x6 | 0xd => {
                if (data_len as usize) < ::core::mem::size_of::<ULONG>() as usize {
                    return (FALSE) as BOOL;
                }
                p = p.offset(::core::mem::size_of::<ULONG>() as usize as isize);
                data_len = (data_len as usize - ::core::mem::size_of::<ULONG>() as usize) as ::core::ffi::c_ushort;
            }
            0x1 => {
                if (data_len as usize) < 24 as usize {
                    return (FALSE) as BOOL;
                }
                p = p.offset(24 as isize);
                data_len = (data_len as usize - 24 as usize) as ::core::ffi::c_ushort;
            }
            _ => {
                FIXME!("unimplemented type 0x%lx\n", type_0);
            }
        }
        i = i.wrapping_add(1);
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn RPCRT4_NextHttpHeaderField(mut data: *mut u8) -> *mut u8 {
    let mut type_: ULONG = 0;
    type_ = *(data as *mut ULONG);
    data = data.add(core::mem::size_of::<ULONG>());

    match type_ {
        0x3 | 0xc => {
            return data.add(core::mem::size_of::<GUID>());
        }
        0x0
        | 0x2
        | 0x4
        | 0x5
        | 0x6
        | 0xd => {
            return data.add(core::mem::size_of::<ULONG>());
        }
        0x1 => {
            return data.add(24);
        }
        _ => {
            FIXME!("unimplemented type 0x%lx\n", type_);
            return data;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ParseHttpPrepareHeader1(header: *mut RpcPktHdr, data: *mut ::core::ffi::c_uchar, field1: *mut ULONG) -> RPC_STATUS {
    let mut type_: ULONG;
    if (*header).http.flags != 0x0 {
        ERR!("invalid flags 0x%x\n", (*header).http.flags as core::ffi::c_uint);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    if (*header).http.num_data_items != 1 {
        ERR!("invalid number of data items %d\n", (*header).http.num_data_items as core::ffi::c_uint);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    type_ = READ_HTTP_PAYLOAD_FIELD_TYPE!(data);
    if type_ != 0x00000002 {
        ERR!("invalid type 0x%08lx\n", type_);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    *field1 = *(GET_HTTP_PAYLOAD_FIELD_DATA!(data) as *mut ULONG);
    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ParseHttpPrepareHeader2(header: *mut RpcPktHdr, data: *mut ::core::ffi::c_uchar, field1: *mut ULONG, bytes_until_next_packet: *mut ULONG, field3: *mut ULONG) -> RPC_STATUS {
    let mut data = data;
    let mut type_: ULONG;
    if (*header).http.flags != 0x0 {
        ERR!("invalid flags 0x%x\n", (*header).http.flags as core::ffi::c_uint);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    if (*header).http.num_data_items != 3 {
        ERR!("invalid number of data items %d\n", (*header).http.num_data_items as core::ffi::c_uint);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }

    type_ = READ_HTTP_PAYLOAD_FIELD_TYPE!(data);
    if type_ != 0x00000006 {
        ERR!("invalid type for field 1: 0x%08lx\n", type_);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    *field1 = *(GET_HTTP_PAYLOAD_FIELD_DATA!(data) as *mut ULONG);
    data = RPCRT4_NextHttpHeaderField(data);

    type_ = READ_HTTP_PAYLOAD_FIELD_TYPE!(data);
    if type_ != 0x00000000 {
        ERR!("invalid type for field 2: 0x%08lx\n", type_);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    *bytes_until_next_packet = *(GET_HTTP_PAYLOAD_FIELD_DATA!(data) as *mut ULONG);
    data = RPCRT4_NextHttpHeaderField(data);

    type_ = READ_HTTP_PAYLOAD_FIELD_TYPE!(data);
    if type_ != 0x00000002 {
        ERR!("invalid type for field 3: 0x%08lx\n", type_);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    *field3 = *(GET_HTTP_PAYLOAD_FIELD_DATA!(data) as *mut ULONG);

    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ParseHttpFlowControlHeader(header: *mut RpcPktHdr, mut data: *mut ::core::ffi::c_uchar, server: BOOL, bytes_transmitted: *mut ULONG, flow_control_increment: *mut ULONG, pipe_uuid: *mut UUID) -> RPC_STATUS {
    let mut r#type: ULONG;
    if (*header).http.flags != 0x2 {
        ERR!("invalid flags 0x%x\n", (*header).http.flags as core::ffi::c_uint);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    if (*header).http.num_data_items != 2 {
        ERR!("invalid number of data items %d\n", (*header).http.num_data_items as core::ffi::c_uint);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }

    r#type = READ_HTTP_PAYLOAD_FIELD_TYPE!(data);
    if r#type != 0x0000000d {
        ERR!("invalid type for field 1: 0x%08lx\n", r#type);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    if *(GET_HTTP_PAYLOAD_FIELD_DATA!(data) as *mut ULONG)
        != (if server != 0 { 0x3 } else { 0x0 })
    {
        ERR!(
            "invalid type for 0xd field data: 0x%08lx\n",
            *(GET_HTTP_PAYLOAD_FIELD_DATA!(data) as *mut ULONG)
        );
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    data = RPCRT4_NextHttpHeaderField(data);

    r#type = READ_HTTP_PAYLOAD_FIELD_TYPE!(data);
    if r#type != 0x00000001 {
        ERR!("invalid type for field 2: 0x%08lx\n", r#type);
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }
    *bytes_transmitted = *(GET_HTTP_PAYLOAD_FIELD_DATA!(data) as *mut ULONG);
    *flow_control_increment = *(GET_HTTP_PAYLOAD_FIELD_DATA!(data)
        .offset(4 as isize) as *mut ULONG);
    *pipe_uuid = *(GET_HTTP_PAYLOAD_FIELD_DATA!(data)
        .offset(8 as isize) as *mut UUID);

    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_default_secure_packet(Connection: *mut RpcConnection, dir: secure_packet_direction, hdr: *mut RpcPktHdr, hdr_size: ::core::ffi::c_uint, stub_data: *mut ::core::ffi::c_uchar, stub_data_size: ::core::ffi::c_uint, auth_hdr: *mut RpcAuthVerifier, auth_value: *mut ::core::ffi::c_uchar, auth_value_size: ::core::ffi::c_uint) -> RPC_STATUS {
    let mut message: SecBufferDesc = _SecBufferDesc {
        ulVersion: 0,
        cBuffers: 0,
        pBuffers: ::core::ptr::null_mut::<_SecBuffer>(),
    };
    let mut buffers: [SecBuffer; 4] = [_SecBuffer {
        cbBuffer: 0,
        BufferType: 0,
        pvBuffer: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    }; 4];
    let mut sec_status: SECURITY_STATUS = 0;

    message.ulVersion = SECBUFFER_VERSION as ULONG;
    message.cBuffers = ARRAY_SIZE!(buffers) as ULONG;
    message.pBuffers = core::ptr::addr_of_mut!(buffers) as *mut SecBuffer as PSecBuffer;

    buffers[0 as usize].cbBuffer = hdr_size as ULONG;
    buffers[0 as usize].BufferType =
        (SECBUFFER_DATA | SECBUFFER_READONLY_WITH_CHECKSUM) as ULONG;
    buffers[0 as usize].pvBuffer = hdr as *mut ::core::ffi::c_void;
    buffers[1 as usize].cbBuffer = stub_data_size as ULONG;
    buffers[1 as usize].BufferType = SECBUFFER_DATA as ULONG;
    buffers[1 as usize].pvBuffer = stub_data as *mut ::core::ffi::c_void;
    buffers[2 as usize].cbBuffer =
        core::mem::size_of::<RpcAuthVerifier>() as ULONG;
    buffers[2 as usize].BufferType =
        (SECBUFFER_DATA | SECBUFFER_READONLY_WITH_CHECKSUM) as ULONG;
    buffers[2 as usize].pvBuffer = auth_hdr as *mut ::core::ffi::c_void;
    buffers[3 as usize].cbBuffer = auth_value_size as ULONG;
    buffers[3 as usize].BufferType = SECBUFFER_TOKEN as ULONG;
    buffers[3 as usize].pvBuffer = auth_value as *mut ::core::ffi::c_void;

    if dir as ::core::ffi::c_uint == SECURE_PACKET_SEND as ::core::ffi::c_uint {
        if (*auth_hdr).auth_level as ::core::ffi::c_int == (RPC_C_AUTHN_LEVEL_PKT_PRIVACY as i32)
            && packet_has_body(hdr) != 0
        {
            sec_status = EncryptMessage(
                core::ptr::addr_of_mut!((*Connection).ctx),
                0 as ULONG,
                core::ptr::addr_of_mut!(message),
                0 as ULONG, /* FIXME */
            );
            if sec_status != SEC_E_OK {
                ERR!("EncryptMessage failed with 0x%08lx\n", sec_status);
                return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
            }
        } else if (*auth_hdr).auth_level as ::core::ffi::c_int != (RPC_C_AUTHN_LEVEL_NONE as i32) {
            sec_status = MakeSignature(
                core::ptr::addr_of_mut!((*Connection).ctx),
                0 as ULONG,
                core::ptr::addr_of_mut!(message),
                0 as ULONG, /* FIXME */
            );
            if sec_status != SEC_E_OK {
                ERR!("MakeSignature failed with 0x%08lx\n", sec_status);
                return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
            }
        }
    } else if dir as ::core::ffi::c_uint == SECURE_PACKET_RECEIVE as ::core::ffi::c_uint {
        if (*auth_hdr).auth_level as ::core::ffi::c_int == (RPC_C_AUTHN_LEVEL_PKT_PRIVACY as i32)
            && packet_has_body(hdr) != 0
        {
            sec_status = DecryptMessage(
                core::ptr::addr_of_mut!((*Connection).ctx),
                core::ptr::addr_of_mut!(message),
                0 as ULONG, /* FIXME */
                core::ptr::null_mut::<ULONG>(),
            );
            if sec_status != SEC_E_OK {
                ERR!("DecryptMessage failed with 0x%08lx\n", sec_status);
                return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
            }
        } else if (*auth_hdr).auth_level as ::core::ffi::c_int != (RPC_C_AUTHN_LEVEL_NONE as i32) {
            sec_status = VerifySignature(
                core::ptr::addr_of_mut!((*Connection).ctx),
                core::ptr::addr_of_mut!(message),
                0 as ULONG, /* FIXME */
                core::ptr::null_mut::<ULONG>(),
            );
            if sec_status != SEC_E_OK {
                ERR!("VerifySignature failed with 0x%08lx\n", sec_status);
                return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
            }
        }
    }

    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_SendWithAuth(Connection: *mut RpcConnection, Header: *mut RpcPktHdr, Buffer: *mut ::core::ffi::c_void, mut BufferLength: ::core::ffi::c_uint, Auth: *const ::core::ffi::c_void, AuthLength: ::core::ffi::c_uint) -> RPC_STATUS {
    let mut buffer_pos: PUCHAR = ::core::ptr::null_mut::<UCHAR>();
    let mut hdr_size: DWORD = 0;
    let mut count: LONG = 0;
    let mut pkt: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut alen: LONG = 0;
    let mut status: RPC_STATUS = 0;

    RPCRT4_SetThreadCurrentConnection(Connection);

    buffer_pos = Buffer as PUCHAR;
    /* The packet building functions save the packet header size, so we can use it. */
    hdr_size = (*Header).common.frag_len as DWORD;
    if AuthLength != 0 {
        (*Header).common.auth_len = AuthLength as ::core::ffi::c_ushort;
    } else if !(*Connection).AuthInfo.is_null() && packet_has_auth_verifier(Header) != 0 {
        if (*(*Connection).AuthInfo).AuthnLevel == RPC_C_AUTHN_LEVEL_PKT_PRIVACY as ULONG
            && packet_has_body(Header) != 0
        {
            (*Header).common.auth_len = (*Connection).encryption_auth_len as ::core::ffi::c_ushort;
        } else {
            (*Header).common.auth_len = (*Connection).signature_auth_len as ::core::ffi::c_ushort;
        }
    } else {
        (*Header).common.auth_len = 0 as ::core::ffi::c_ushort;
    }
    (*Header).common.flags |= RPC_FLG_FIRST as ::core::ffi::c_uchar;
    (*Header).common.flags &= !(RPC_FLG_LAST as ::core::ffi::c_uchar);

    alen = RPC_AUTH_VERIFIER_LEN!(core::ptr::addr_of_mut!((*Header).common)) as LONG;

    while ((*Header).common.flags & RPC_FLG_LAST as ::core::ffi::c_uchar) == 0 {
        let mut auth_pad_len: ::core::ffi::c_uchar = if (*Header).common.auth_len != 0 {
            ROUND_UP_AMOUNT!(BufferLength, AUTH_ALIGNMENT) as ::core::ffi::c_uchar
        } else {
            0 as ::core::ffi::c_uchar
        };
        let mut pkt_size: ::core::ffi::c_uint = (BufferLength as DWORD)
            .wrapping_add(hdr_size)
            .wrapping_add(alen as DWORD)
            .wrapping_add(auth_pad_len as DWORD) as ::core::ffi::c_uint;

        /* decide if we need to split the packet into fragments */
        if pkt_size <= (*Connection).MaxTransmissionSize as ::core::ffi::c_uint {
            (*Header).common.flags |= RPC_FLG_LAST as ::core::ffi::c_uchar;
            (*Header).common.frag_len = pkt_size as ::core::ffi::c_ushort;
        } else {
            auth_pad_len = 0 as ::core::ffi::c_uchar;
            /* make sure packet payload will be a multiple of 16 */
            (*Header).common.frag_len = (((*Connection).MaxTransmissionSize as DWORD)
                .wrapping_sub(hdr_size)
                .wrapping_sub(alen as DWORD)
                & !((AUTH_ALIGNMENT - 1) as DWORD))
                .wrapping_add(hdr_size)
                .wrapping_add(alen as DWORD) as ::core::ffi::c_ushort;
        }

        pkt = calloc(
            1 as size_t,
            (*Header).common.frag_len as size_t,
        ) as *mut ::core::ffi::c_uchar;

        memcpy(
            pkt as *mut ::core::ffi::c_void,
            Header as *const ::core::ffi::c_void,
            hdr_size as size_t,
        );

        'write: {
            /* fragment consisted of header only and is the last one */
            if hdr_size == (*Header).common.frag_len as DWORD {
                break 'write;
            }

            memcpy(
                pkt.offset(hdr_size as isize) as *mut ::core::ffi::c_void,
                buffer_pos as *const ::core::ffi::c_void,
                ((*Header).common.frag_len as DWORD)
                    .wrapping_sub(hdr_size)
                    .wrapping_sub(auth_pad_len as DWORD)
                    .wrapping_sub(alen as DWORD) as size_t,
            );

            /* add the authorization info */
            if (*Header).common.auth_len != 0 {
                let mut auth_hdr: *mut RpcAuthVerifier =
                    pkt.offset(((*Header).common.frag_len as LONG - alen) as isize)
                        as *mut ::core::ffi::c_uchar as *mut RpcAuthVerifier;

                (*auth_hdr).auth_type = (*(*Connection).AuthInfo).AuthnSvc as ::core::ffi::c_uchar;
                (*auth_hdr).auth_level =
                    (*(*Connection).AuthInfo).AuthnLevel as ::core::ffi::c_uchar;
                (*auth_hdr).auth_pad_length = auth_pad_len;
                (*auth_hdr).auth_reserved = 0 as ::core::ffi::c_uchar;
                /* a unique number... */
                (*auth_hdr).auth_context_id = (*Connection).auth_context_id as ::core::ffi::c_uint;

                if AuthLength != 0 {
                    memcpy(
                        auth_hdr.offset(1 as isize)
                            as *mut ::core::ffi::c_void,
                        Auth,
                        AuthLength as size_t,
                    );
                } else {
                    status = rpcrt4_conn_secure_packet(
                        Connection,
                        (SECURE_PACKET_SEND as ::core::ffi::c_int) as secure_packet_direction,
                        pkt as *mut RpcPktHdr,
                        hdr_size as ::core::ffi::c_uint,
                        pkt.offset(hdr_size as isize),
                        ((*Header).common.frag_len as DWORD)
                            .wrapping_sub(hdr_size)
                            .wrapping_sub(alen as DWORD) as ::core::ffi::c_uint,
                        auth_hdr,
                        auth_hdr.offset(1 as isize)
                            as *mut ::core::ffi::c_uchar,
                        (*Header).common.auth_len as ::core::ffi::c_uint,
                    );
                    if status != RPC_S_OK as RPC_STATUS {
                        free(pkt as *mut ::core::ffi::c_void);
                        RPCRT4_SetThreadCurrentConnection(::core::ptr::null_mut::<RpcConnection>());
                        return status;
                    }
                }
            }
        }

        count = rpcrt4_conn_write(
            Connection,
            pkt as *const ::core::ffi::c_void,
            (*Header).common.frag_len as ::core::ffi::c_uint,
        ) as LONG;
        free(pkt as *mut ::core::ffi::c_void);
        if count < 0 as LONG {
            WARN!("rpcrt4_conn_write failed (auth)\n");
            RPCRT4_SetThreadCurrentConnection(::core::ptr::null_mut::<RpcConnection>());
            return RPC_S_CALL_FAILED as RPC_STATUS;
        }

        buffer_pos = buffer_pos.offset(
            ((*Header).common.frag_len as DWORD)
                .wrapping_sub(hdr_size)
                .wrapping_sub(alen as DWORD)
                .wrapping_sub(auth_pad_len as DWORD) as isize,
        );
        BufferLength = (BufferLength as DWORD).wrapping_sub(
            ((*Header).common.frag_len as DWORD)
                .wrapping_sub(hdr_size)
                .wrapping_sub(alen as DWORD)
                .wrapping_sub(auth_pad_len as DWORD),
        ) as ::core::ffi::c_uint;
        (*Header).common.flags &= !(RPC_FLG_FIRST as ::core::ffi::c_uchar);
    }

    RPCRT4_SetThreadCurrentConnection(::core::ptr::null_mut::<RpcConnection>());
    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "C" fn RPCRT4_default_authorize(conn: *mut RpcConnection, first_time: BOOL, in_buffer: *mut ::core::ffi::c_uchar, in_size: ::core::ffi::c_uint, out_buffer: *mut ::core::ffi::c_uchar, out_size: *mut ::core::ffi::c_uint) -> RPC_STATUS {
    let mut r: SECURITY_STATUS = 0;
    let mut out_desc: SecBufferDesc = core::mem::zeroed();
    let mut inp_desc: SecBufferDesc = core::mem::zeroed();
    let mut secctx_sizes: SecPkgContext_Sizes = core::mem::zeroed();
    let mut continue_needed: BOOL;
    let mut context_req: ULONG;
    let mut in_0: SecBuffer = core::mem::zeroed();
    let mut out: SecBuffer = core::mem::zeroed();

    if out_buffer.is_null() {
        *out_size = (*(*conn).AuthInfo).cbMaxToken as ::core::ffi::c_uint;
        return RPC_S_OK;
    }

    in_0.BufferType = SECBUFFER_TOKEN;
    in_0.pvBuffer = in_buffer as *mut ::core::ffi::c_void;
    in_0.cbBuffer = in_size as ULONG;

    out.BufferType = SECBUFFER_TOKEN;
    out.pvBuffer = out_buffer as *mut ::core::ffi::c_void;
    out.cbBuffer = *out_size as ULONG;

    out_desc.ulVersion = 0;
    out_desc.cBuffers = 1;
    out_desc.pBuffers = core::ptr::addr_of_mut!(out) as PSecBuffer;

    inp_desc.ulVersion = 0;
    inp_desc.cBuffers = 1;
    inp_desc.pBuffers = core::ptr::addr_of_mut!(in_0) as PSecBuffer;

    'failed: {
        if (*conn).server != 0 {
            context_req = ASC_REQ_CONNECTION | ASC_REQ_USE_DCE_STYLE | ASC_REQ_DELEGATE;

            if (*(*conn).AuthInfo).AuthnLevel == RPC_C_AUTHN_LEVEL_PKT_INTEGRITY {
                context_req |= ASC_REQ_INTEGRITY;
            } else if (*(*conn).AuthInfo).AuthnLevel == RPC_C_AUTHN_LEVEL_PKT_PRIVACY {
                context_req |= ASC_REQ_CONFIDENTIALITY | ASC_REQ_INTEGRITY;
            }

            r = AcceptSecurityContext(
                core::ptr::addr_of_mut!((*(*conn).AuthInfo).cred),
                if first_time != 0 {
                    core::ptr::null_mut()
                } else {
                    core::ptr::addr_of_mut!((*conn).ctx)
                },
                core::ptr::addr_of_mut!(inp_desc),
                context_req,
                SECURITY_NETWORK_DREP,
                core::ptr::addr_of_mut!((*conn).ctx),
                core::ptr::addr_of_mut!(out_desc),
                core::ptr::addr_of_mut!((*conn).attr),
                core::ptr::addr_of_mut!((*conn).exp),
            );
            if r == SEC_E_OK || r == SEC_I_COMPLETE_NEEDED {
                /* authorisation done, so nothing more to send */
                out.cbBuffer = 0;
            }
        } else {
            context_req = ISC_REQ_CONNECTION
                | ISC_REQ_USE_DCE_STYLE
                | ISC_REQ_MUTUAL_AUTH
                | ISC_REQ_DELEGATE;

            if (*(*conn).AuthInfo).AuthnLevel == RPC_C_AUTHN_LEVEL_PKT_INTEGRITY {
                context_req |= ISC_REQ_INTEGRITY;
            } else if (*(*conn).AuthInfo).AuthnLevel == RPC_C_AUTHN_LEVEL_PKT_PRIVACY {
                context_req |= ISC_REQ_CONFIDENTIALITY | ISC_REQ_INTEGRITY;
            }

            r = InitializeSecurityContextW(
                core::ptr::addr_of_mut!((*(*conn).AuthInfo).cred),
                if first_time != 0 {
                    core::ptr::null_mut()
                } else {
                    core::ptr::addr_of_mut!((*conn).ctx)
                },
                if first_time != 0 {
                    (*(*conn).AuthInfo).server_principal_name as *mut SEC_WCHAR
                } else {
                    core::ptr::null_mut::<SEC_WCHAR>()
                },
                context_req,
                0,
                SECURITY_NETWORK_DREP,
                if first_time != 0 {
                    core::ptr::null_mut()
                } else {
                    core::ptr::addr_of_mut!(inp_desc)
                },
                0,
                core::ptr::addr_of_mut!((*conn).ctx),
                core::ptr::addr_of_mut!(out_desc),
                core::ptr::addr_of_mut!((*conn).attr),
                core::ptr::addr_of_mut!((*conn).exp),
            );
        }
        if r < 0 {
            WARN!("InitializeSecurityContext failed with error 0x%08lx\n", r);
            break 'failed;
        }

        continue_needed = ((r == SEC_I_CONTINUE_NEEDED) || (r == SEC_I_COMPLETE_AND_CONTINUE)) as BOOL;

        if (r == SEC_I_COMPLETE_NEEDED) || (r == SEC_I_COMPLETE_AND_CONTINUE) {
            r = CompleteAuthToken(core::ptr::addr_of_mut!((*conn).ctx), core::ptr::addr_of_mut!(out_desc));
            if r < 0 {
                WARN!("CompleteAuthToken failed with error 0x%08lx\n", r);
                break 'failed;
            }
        }

        if continue_needed == 0 {
            r = QueryContextAttributesA(
                core::ptr::addr_of_mut!((*conn).ctx),
                SECPKG_ATTR_SIZES,
                core::ptr::addr_of_mut!(secctx_sizes) as *mut ::core::ffi::c_void,
            );
            if r < 0 {
                WARN!("QueryContextAttributes failed with error 0x%08lx\n", r);
                break 'failed;
            }
            (*conn).signature_auth_len = secctx_sizes.cbMaxSignature;
            (*conn).encryption_auth_len = secctx_sizes.cbSecurityTrailer;
        }

        *out_size = out.cbBuffer as ::core::ffi::c_uint;
        return RPC_S_OK;
    }

    *out_size = 0;
    return (ERROR_ACCESS_DENIED) as RPC_STATUS; /* FIXME: is this correct? */
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ClientConnectionAuth(
    mut conn: *mut RpcConnection,
    mut challenge: *mut BYTE,
    mut count: ULONG,
) -> RPC_STATUS {
    let mut resp_hdr: *mut RpcPktHdr = core::ptr::null_mut();
    let mut status: RPC_STATUS;
    let mut out_buffer: *mut ::core::ffi::c_uchar;
    let mut out_len: ::core::ffi::c_uint = 0;

    TRACE!(
        "challenge %s, %ld bytes\n",
        challenge,
        count
    );

    status = rpcrt4_conn_authorize(
        conn,
        (FALSE) as BOOL,
        challenge as *mut ::core::ffi::c_uchar,
        count as ::core::ffi::c_uint,
        core::ptr::null_mut::<::core::ffi::c_uchar>(),
        core::ptr::addr_of_mut!(out_len),
    );
    if status != 0 {
        return status;
    }
    out_buffer = malloc(out_len as usize) as *mut ::core::ffi::c_uchar;
    if out_buffer.is_null() {
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }
    status = rpcrt4_conn_authorize(
        conn,
        (FALSE) as BOOL,
        challenge as *mut ::core::ffi::c_uchar,
        count as ::core::ffi::c_uint,
        out_buffer,
        core::ptr::addr_of_mut!(out_len),
    );
    if status != 0 {
        return status;
    }

    resp_hdr = RPCRT4_BuildAuthHeader(NDR_LOCAL_DATA_REPRESENTATION);

    if !resp_hdr.is_null() {
        status = RPCRT4_SendWithAuth(
            conn,
            resp_hdr,
            core::ptr::null_mut(),
            0,
            out_buffer as *const ::core::ffi::c_void,
            out_len,
        );
    } else {
        status = RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }

    free(out_buffer as *mut ::core::ffi::c_void);
    free(resp_hdr as *mut ::core::ffi::c_void);

    return status;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ServerConnectionAuth(conn: *mut RpcConnection, start: BOOL, auth_data_in: *mut RpcAuthVerifier, auth_length_in: ULONG, auth_data_out: *mut *mut ::core::ffi::c_uchar, auth_length_out: *mut ULONG) -> RPC_STATUS {
    let mut out_buffer: *mut u8 = core::ptr::null_mut();
    let mut out_size: u32 = 0;
    let mut status: RPC_STATUS = 0;

    if start != 0 {
        /* remove any existing authentication information */
        if !(*conn).AuthInfo.is_null() {
            RpcAuthInfo_Release((*conn).AuthInfo);
            (*conn).AuthInfo = core::ptr::null_mut();
        }
        if SecIsValidHandle!(core::ptr::addr_of_mut!((*conn).ctx)) != 0 {
            DeleteSecurityContext(core::ptr::addr_of_mut!((*conn).ctx));
            SecInvalidateHandle(core::ptr::addr_of_mut!((*conn).ctx));
        }
        if auth_length_in as usize >= core::mem::size_of::<RpcAuthVerifier>() {
            let mut cred: CredHandle = core::mem::zeroed();
            let mut exp: TimeStamp = core::mem::zeroed();
            let mut max_token: ULONG = 0;

            status = RPCRT4_ServerGetRegisteredAuthInfo(
                ((*auth_data_in).auth_type) as USHORT,
                core::ptr::addr_of_mut!(cred),
                core::ptr::addr_of_mut!(exp),
                core::ptr::addr_of_mut!(max_token),
            );
            if status != RPC_S_OK {
                ERR!(
                    "unknown authentication service %u\n",
                    (*auth_data_in).auth_type as core::ffi::c_uint
                );
                return status;
            }

            status = RpcAuthInfo_Create(
                ((*auth_data_in).auth_level) as ULONG,
                ((*auth_data_in).auth_type) as ULONG,
                cred,
                exp,
                max_token,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!((*conn).AuthInfo),
            );
            if status != RPC_S_OK {
                FreeCredentialsHandle(core::ptr::addr_of_mut!(cred));
                return status;
            }

            /* FIXME: should auth_data_in->auth_context_id be checked in the !start case? */
            (*conn).auth_context_id = (*auth_data_in).auth_context_id;
        }
    }

    if (auth_length_in as usize) < core::mem::size_of::<RpcAuthVerifier>() {
        return RPC_S_OK;
    }

    if (*conn).AuthInfo.is_null() {
        /* should have filled in authentication info by now */
        return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    }

    status = rpcrt4_conn_authorize(
        conn,
        start,
        auth_data_in.offset(1 as isize) as *mut u8,
        auth_length_in - core::mem::size_of::<RpcAuthVerifier>() as ULONG,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(out_size),
    );
    if status != 0 {
        return status;
    }

    out_buffer = malloc(out_size as usize) as *mut u8;
    if out_buffer.is_null() {
        return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
    }

    status = rpcrt4_conn_authorize(
        conn,
        start,
        auth_data_in.offset(1 as isize) as *mut u8,
        auth_length_in - core::mem::size_of::<RpcAuthVerifier>() as ULONG,
        out_buffer,
        core::ptr::addr_of_mut!(out_size),
    );
    if status != RPC_S_OK {
        free(out_buffer as *mut core::ffi::c_void);
        return status;
    }

    if out_size != 0 && auth_length_out.is_null() {
        ERR!(
            "expected authentication to be complete but SSP returned data of %u bytes to be sent back to client\n",
            out_size
        );
        free(out_buffer as *mut core::ffi::c_void);
        return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
    } else {
        *auth_data_out = out_buffer;
        *auth_length_out = out_size as ULONG;
    }

    status
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_default_is_authorized(Connection: *mut RpcConnection) -> BOOL {
    return (!(*Connection).AuthInfo.is_null() && SecIsValidHandle!(core::ptr::addr_of_mut!((*Connection).ctx)) != 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_default_impersonate_client(conn: *mut RpcConnection) -> RPC_STATUS {
    let mut sec_status: SECURITY_STATUS = 0;
    if (*conn).AuthInfo.is_null() || SecIsValidHandle!(core::ptr::addr_of_mut!((*conn).ctx)) == 0 {
        return (RPC_S_NO_CONTEXT_AVAILABLE) as RPC_STATUS;
    }
    sec_status = ImpersonateSecurityContext(core::ptr::addr_of_mut!((*conn).ctx));
    if sec_status != SEC_E_OK {
        WARN!("ImpersonateSecurityContext returned 0x%08lx\n", sec_status);
    }
    if sec_status == SEC_E_UNSUPPORTED_FUNCTION {
        return (RPC_S_CANNOT_SUPPORT) as RPC_STATUS;
    } else if sec_status == SEC_E_NO_IMPERSONATION {
        return (RPC_S_NO_CONTEXT_AVAILABLE) as RPC_STATUS;
    } else if sec_status == SEC_E_OK {
        return RPC_S_OK;
    } else {
        return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
    }
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_default_revert_to_self(conn: *mut RpcConnection) -> RPC_STATUS {
    let mut sec_status: SECURITY_STATUS = 0;
    if (*conn).AuthInfo.is_null() || ((SecIsValidHandle!(core::ptr::addr_of_mut!((*conn).ctx))) == 0) {
        return (RPC_S_NO_CONTEXT_AVAILABLE) as RPC_STATUS;
    }
    sec_status = RevertSecurityContext(core::ptr::addr_of_mut!((*conn).ctx));
    if sec_status != SEC_E_OK {
        WARN!("RevertSecurityContext returned 0x%08lx\n", sec_status);
    }
    if sec_status == SEC_E_UNSUPPORTED_FUNCTION {
        return (RPC_S_CANNOT_SUPPORT) as RPC_STATUS;
    } else if sec_status == SEC_E_NO_IMPERSONATION {
        return (RPC_S_NO_CONTEXT_AVAILABLE) as RPC_STATUS;
    } else if sec_status == SEC_E_OK {
        return RPC_S_OK;
    } else {
        return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
    }
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_default_inquire_auth_client(mut conn: *mut RpcConnection, mut privs: *mut RPC_AUTHZ_HANDLE, mut server_princ_name: *mut RPC_WSTR, mut authn_level: *mut ULONG, mut authn_svc: *mut ULONG, mut authz_svc: *mut ULONG, mut flags: ULONG) -> RPC_STATUS {
    if (*conn).AuthInfo.is_null() {
        return RPC_S_BINDING_HAS_NO_AUTH as RPC_STATUS;
    }
    if !privs.is_null() {
        FIXME!("privs not implemented\n");
        *privs = core::ptr::null_mut();
    }
    if !server_princ_name.is_null() {
        *server_princ_name = wcsdup(
            (*(*conn).AuthInfo).server_principal_name as *const u16,
        ) as RPC_WSTR;
        if (*server_princ_name).is_null() {
            return ERROR_OUTOFMEMORY as RPC_STATUS;
        }
    }
    if !authn_level.is_null() {
        *authn_level = (*(*conn).AuthInfo).AuthnLevel;
    }
    if !authn_svc.is_null() {
        *authn_svc = (*(*conn).AuthInfo).AuthnSvc;
    }
    if !authz_svc.is_null() {
        FIXME!("authorization service not implemented\n");
        *authz_svc = RPC_C_AUTHZ_NONE as ULONG;
    }
    if flags != 0 {
        FIXME!("flags 0x%lx not implemented\n", flags);
    }
    return RPC_S_OK as RPC_STATUS;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_Send(Connection: *mut RpcConnection, Header: *mut RpcPktHdr, Buffer: *mut ::core::ffi::c_void, BufferLength: ::core::ffi::c_uint) -> RPC_STATUS {
    let mut r: RPC_STATUS;

    if packet_does_auth_negotiation(Header) != 0
        && !(*Connection).AuthInfo.is_null()
        && rpcrt4_conn_is_authorized(Connection) == 0
    {
        let mut out_size: core::ffi::c_uint = 0 as core::ffi::c_uint;
        let mut out_buffer: *mut core::ffi::c_uchar;

        r = rpcrt4_conn_authorize(
            Connection,
            (TRUE) as BOOL,
            core::ptr::null_mut(),
            0 as core::ffi::c_uint,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(out_size),
        );
        if r != RPC_S_OK as RPC_STATUS {
            return r;
        }

        out_buffer = malloc(out_size as usize) as *mut core::ffi::c_uchar;
        if out_buffer.is_null() {
            return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
        }

        /* tack on a negotiate packet */
        r = rpcrt4_conn_authorize(
            Connection,
            (TRUE) as BOOL,
            core::ptr::null_mut(),
            0 as core::ffi::c_uint,
            out_buffer,
            core::ptr::addr_of_mut!(out_size),
        );
        if r == RPC_S_OK as RPC_STATUS {
            r = RPCRT4_SendWithAuth(
                Connection,
                Header,
                Buffer,
                BufferLength,
                out_buffer as *const core::ffi::c_void,
                out_size,
            );
        }

        free(out_buffer as *mut core::ffi::c_void);
    } else {
        r = RPCRT4_SendWithAuth(
            Connection,
            Header,
            Buffer,
            BufferLength,
            core::ptr::null::<core::ffi::c_void>(),
            0 as core::ffi::c_uint,
        );
    }

    return r;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ValidateCommonHeader(hdr: *const RpcPktCommonHdr) -> RPC_STATUS {
    let mut hdr_length: DWORD;

    /* verify if the header really makes sense */
    if (*hdr).rpc_ver as ::core::ffi::c_int != (RPC_VER_MAJOR as i32)
        || (*hdr).rpc_ver_minor as ::core::ffi::c_int != (RPC_VER_MINOR as i32)
    {
        WARN!("unhandled packet version\n");
        return RPC_S_PROTOCOL_ERROR as RPC_STATUS;
    }

    hdr_length = RPCRT4_GetHeaderSize(hdr as *const RpcPktHdr);
    if hdr_length == 0 as DWORD {
        WARN!("header length == 0\n");
        return RPC_S_PROTOCOL_ERROR as RPC_STATUS;
    }

    if ((*hdr).frag_len as DWORD) < hdr_length {
        WARN!("bad frag length %d\n", (*hdr).frag_len as ::core::ffi::c_int);
        return RPC_S_PROTOCOL_ERROR as RPC_STATUS;
    }

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn RPCRT4_default_receive_fragment(
    Connection: *mut RpcConnection,
    Header: *mut *mut RpcPktHdr,
    Payload: *mut *mut core::ffi::c_void,
) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    let mut hdr_length: DWORD = 0;
    let mut dwRead: LONG = 0;
    let mut common_hdr: RpcPktCommonHdr = core::mem::zeroed();

    *Header = core::ptr::null_mut();
    *Payload = core::ptr::null_mut();

    'fail: {
        /* read packet common header */
        dwRead = rpcrt4_conn_read(
            Connection,
            core::ptr::addr_of_mut!(common_hdr) as *mut core::ffi::c_void,
            core::mem::size_of::<RpcPktCommonHdr>() as core::ffi::c_uint,
        ) as LONG;
        if dwRead as usize != core::mem::size_of::<RpcPktCommonHdr>() as usize {
            WARN!(
                "Short read of header, %ld bytes\n",
                dwRead
            );
            status = (RPC_S_CALL_FAILED) as RPC_STATUS;
            break 'fail;
        }

        status = RPCRT4_ValidateCommonHeader(core::ptr::addr_of_mut!(common_hdr));
        if status != RPC_S_OK {
            break 'fail;
        }

        hdr_length = RPCRT4_GetHeaderSize(
            core::ptr::addr_of_mut!(common_hdr) as *mut RpcPktHdr,
        );
        if hdr_length == 0 {
            WARN!("header length == 0\n");
            status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
            break 'fail;
        }

        *Header = malloc(hdr_length as size_t) as *mut RpcPktHdr;
        memcpy(
            *Header as *mut core::ffi::c_void,
            core::ptr::addr_of!(common_hdr) as *const core::ffi::c_void,
            core::mem::size_of::<RpcPktCommonHdr>() as size_t,
        );

        /* read the rest of packet header */
        dwRead = rpcrt4_conn_read(
            Connection,
            (core::ptr::addr_of_mut!((**Header).common)).offset(1 as isize)
                as *mut core::ffi::c_void,
            (hdr_length as usize)
                .wrapping_sub(core::mem::size_of::<RpcPktCommonHdr>() as usize)
                as core::ffi::c_uint,
        ) as LONG;
        if dwRead as usize
            != (hdr_length as usize).wrapping_sub(core::mem::size_of::<RpcPktCommonHdr>() as usize)
        {
            WARN!(
                "bad header length, %ld bytes, hdr_length %ld\n",
                dwRead,
                hdr_length
            );
            status = (RPC_S_CALL_FAILED) as RPC_STATUS;
            break 'fail;
        }

        if (common_hdr.frag_len as DWORD).wrapping_sub(hdr_length) != 0 {
            *Payload = malloc(
                (common_hdr.frag_len as DWORD).wrapping_sub(hdr_length) as size_t,
            );
            if (*Payload).is_null() {
                status = (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
                break 'fail;
            }

            dwRead = rpcrt4_conn_read(
                Connection,
                *Payload,
                (common_hdr.frag_len as DWORD).wrapping_sub(hdr_length) as core::ffi::c_uint,
            ) as LONG;
            if dwRead as DWORD != (common_hdr.frag_len as DWORD).wrapping_sub(hdr_length) {
                WARN!(
                    "bad data length, %ld/%ld\n",
                    dwRead,
                    (common_hdr.frag_len as DWORD).wrapping_sub(hdr_length)
                );
                status = (RPC_S_CALL_FAILED) as RPC_STATUS;
                break 'fail;
            }
        } else {
            *Payload = core::ptr::null_mut();
        }

        /* success */
        status = RPC_S_OK;
    }

    // fail:
    if status != RPC_S_OK {
        free(*Header as *mut core::ffi::c_void);
        *Header = core::ptr::null_mut();
        free(*Payload);
        *Payload = core::ptr::null_mut();
    }
    return status;
}

unsafe extern "C" fn RPCRT4_receive_fragment(Connection: *mut RpcConnection, Header: *mut *mut RpcPktHdr, Payload: *mut *mut core::ffi::c_void) -> RPC_STATUS {
    if (*(*Connection).ops).receive_fragment.is_some() {
        return (*(*Connection).ops).receive_fragment.unwrap_unchecked()(Connection, Header, Payload);
    } else {
        return RPCRT4_default_receive_fragment(Connection, Header, Payload);
    }
}

#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ReceiveWithAuth(Connection: *mut RpcConnection, Header: *mut *mut RpcPktHdr, pMsg: PRPC_MESSAGE, auth_data_out: *mut *mut ::core::ffi::c_uchar, auth_length_out: *mut ULONG) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    let mut hdr_length: DWORD = 0;
    let mut first_flag: u16 = 0;
    let mut data_length: ULONG = 0;
    let mut buffer_length: ULONG = 0;
    let mut auth_length: ULONG = 0;
    let mut auth_data: *mut u8 = core::ptr::null_mut();
    let mut CurrentHeader: *mut RpcPktHdr = core::ptr::null_mut();
    let mut payload: *mut core::ffi::c_void = core::ptr::null_mut();

    *Header = core::ptr::null_mut();
    (*pMsg).Buffer = core::ptr::null_mut();
    if !auth_data_out.is_null() {
        *auth_data_out = core::ptr::null_mut();
    }
    if !auth_length_out.is_null() {
        *auth_length_out = 0;
    }

    RPCRT4_SetThreadCurrentConnection(Connection);

    status = RPCRT4_receive_fragment(Connection, Header, core::ptr::addr_of_mut!(payload));
    'fail: {
        if status != RPC_S_OK {
            break 'fail;
        }

        hdr_length = RPCRT4_GetHeaderSize(*Header);

        /* read packet body */
        match ((**Header).common.ptype as ::core::ffi::c_int) as u32 {
            x if (x) as u32 == PKT_RESPONSE => {
                (*pMsg).BufferLength = (**Header).response.alloc_hint;
            }
            x if (x) as u32 == PKT_REQUEST => {
                (*pMsg).BufferLength = (**Header).request.alloc_hint;
            }
            _ => {
                (*pMsg).BufferLength = ((**Header).common.frag_len as DWORD)
                    .wrapping_sub(hdr_length)
                    .wrapping_sub(RPC_AUTH_VERIFIER_LEN!(&(**Header).common) as DWORD);
            }
        }

        (*pMsg).Buffer = I_RpcAllocate((*pMsg).BufferLength);
        if (*pMsg).Buffer.is_null() {
            status = (ERROR_OUTOFMEMORY) as RPC_STATUS;
            break 'fail;
        }

        first_flag = RPC_FLG_FIRST as u16;
        auth_length = (**Header).common.auth_len as ULONG;
        if auth_length != 0 {
            auth_data = malloc(
                RPC_AUTH_VERIFIER_LEN!(&(**Header).common) as usize,
            ) as *mut u8;
            if auth_data.is_null() {
                status = (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
                break 'fail;
            }
        }
        CurrentHeader = *Header;
        buffer_length = 0;
        loop {
            let header_auth_len: u32 = RPC_AUTH_VERIFIER_LEN!(&(*CurrentHeader).common) as u32;

            /* verify header fields */

            if ((*CurrentHeader).common.frag_len as DWORD) < hdr_length
                || ((*CurrentHeader).common.frag_len as DWORD).wrapping_sub(hdr_length)
                    < header_auth_len as DWORD
            {
                WARN!(
                    "frag_len %d too small for hdr_length %ld and auth_len %d\n",
                    (*CurrentHeader).common.frag_len as ::core::ffi::c_int,
                    hdr_length,
                    (*CurrentHeader).common.auth_len as ::core::ffi::c_int
                );
                status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                break 'fail;
            }

            if (*CurrentHeader).common.auth_len as ULONG != auth_length {
                WARN!(
                    "auth_len header field changed from %ld to %d\n",
                    auth_length,
                    (*CurrentHeader).common.auth_len as ::core::ffi::c_int
                );
                status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                break 'fail;
            }

            if ((*CurrentHeader).common.flags as ::core::ffi::c_int & (RPC_FLG_FIRST as i32))
                != first_flag as ::core::ffi::c_int
            {
                /* invalid packet flags */
                status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                break 'fail;
            }

            data_length = ((*CurrentHeader).common.frag_len as DWORD)
                .wrapping_sub(hdr_length)
                .wrapping_sub(header_auth_len as DWORD) as ULONG;
            // The reassembled size is the SUM of wire fragment lengths: a wrap of this u32 sum
            // skipped the realloc below and the memcpy ran up to 64 KiB past the buffer (a
            // 64-bit host can hold ~4 GiB of fragments). The C and Wine have the same gap.
            let Some(total) = data_length.checked_add(buffer_length) else {
                WARN!("reassembled message length overflows\n");
                status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                break 'fail;
            };
            if total > (*pMsg).BufferLength as ULONG {
                /* allocation hint exceeded */
                (*pMsg).BufferLength = total as ::core::ffi::c_uint;
                status = I_RpcReAllocateBuffer(pMsg);
                if status != RPC_S_OK {
                    break 'fail;
                }
            }

            memcpy(
                ((*pMsg).Buffer as *mut u8).add(buffer_length as usize) as *mut core::ffi::c_void,
                payload,
                data_length as usize,
            );

            if header_auth_len != 0 {
                if (header_auth_len as usize) < ::core::mem::size_of::<RpcAuthVerifier>()
                    || header_auth_len as usize
                        > RPC_AUTH_VERIFIER_LEN!(&(**Header).common) as usize
                {
                    WARN!("bad auth verifier length %d\n", header_auth_len as ::core::ffi::c_int);
                    status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                    break 'fail;
                }

                /* FIXME: we should accumulate authentication data for the bind,
                 * bind_ack, alter_context and alter_context_response if necessary.
                 * however, the details of how this is done is very sketchy in the
                 * DCE/RPC spec. for all other packet types that have authentication
                 * verifier data then it is just duplicated in all the fragments */
                memcpy(
                    auth_data as *mut core::ffi::c_void,
                    (payload as *mut u8).add(data_length as usize) as *const core::ffi::c_void,
                    header_auth_len as usize,
                );

                /* these packets are handled specially, not by the generic SecurePacket
                 * function */
                if packet_does_auth_negotiation(*Header) == 0 && rpcrt4_conn_is_authorized(Connection) != 0 {
                    status = rpcrt4_conn_secure_packet(
                        Connection,
                        SECURE_PACKET_RECEIVE,
                        CurrentHeader,
                        hdr_length as ::core::ffi::c_uint,
                        ((*pMsg).Buffer as *mut u8).add(buffer_length as usize),
                        data_length as ::core::ffi::c_uint,
                        auth_data as *mut RpcAuthVerifier,
                        auth_data.add(::core::mem::size_of::<RpcAuthVerifier>()),
                        (header_auth_len as usize)
                            .wrapping_sub(::core::mem::size_of::<RpcAuthVerifier>())
                            as ::core::ffi::c_uint,
                    );
                    if status != RPC_S_OK {
                        break 'fail;
                    }
                }
            }

            buffer_length = buffer_length.wrapping_add(data_length);
            if ((*CurrentHeader).common.flags as ::core::ffi::c_int & (RPC_FLG_LAST as i32)) == 0 {
                /* next header */

                if *Header != CurrentHeader {
                    free((CurrentHeader).cast());
                    CurrentHeader = core::ptr::null_mut();
                }
                free(payload);
                payload = core::ptr::null_mut();

                status = RPCRT4_receive_fragment(
                    Connection,
                    core::ptr::addr_of_mut!(CurrentHeader),
                    core::ptr::addr_of_mut!(payload),
                );
                if status != RPC_S_OK {
                    break 'fail;
                }

                first_flag = 0 as u16;
            } else {
                break;
            }
        }
        (*pMsg).BufferLength = buffer_length;

        /* success */
        status = RPC_S_OK;
    }

    // fail:
    RPCRT4_SetThreadCurrentConnection(core::ptr::null_mut());
    if CurrentHeader != *Header {
        free((CurrentHeader).cast());
    }
    if status != RPC_S_OK {
        I_RpcFree((*pMsg).Buffer);
        (*pMsg).Buffer = core::ptr::null_mut();
        free((*Header).cast());
        *Header = core::ptr::null_mut();
    }
    if !auth_data_out.is_null() && status == RPC_S_OK {
        *auth_length_out = auth_length;
        *auth_data_out = auth_data;
    } else {
        free(auth_data as *mut core::ffi::c_void);
    }
    free(payload);
    return status;
}

unsafe extern "C" fn RPCRT4_Receive(
    Connection: *mut RpcConnection,
    Header: *mut *mut RpcPktHdr,
    pMsg: PRPC_MESSAGE,
) -> RPC_STATUS {
    RPCRT4_ReceiveWithAuth(Connection, Header, pMsg, core::ptr::null_mut(), core::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcNegotiateTransferSyntax(pMsg: PRPC_MESSAGE) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = (*pMsg).Handle as *mut RpcBinding;
    let mut conn: *mut RpcConnection = core::ptr::null_mut();
    let mut status: RPC_STATUS = RPC_S_OK as RPC_STATUS;

    if bind.is_null() || (*bind).server != 0 {
        ERR!("no binding\n");
        return RPC_S_INVALID_BINDING as RPC_STATUS;
    }

    /* if we already have a connection, we don't need to negotiate again */
    if (*pMsg).ReservedForRuntime.is_null() {
        let mut cif: *mut RPC_CLIENT_INTERFACE = (*pMsg).RpcInterfaceInformation as *mut RPC_CLIENT_INTERFACE;
        if cif.is_null() {
            return RPC_S_INTERFACE_NOT_FOUND as RPC_STATUS;
        }

        if (*bind).Endpoint.is_null() || *(*bind).Endpoint.offset(0 as isize) == 0 {
            status = RpcEpResolveBinding(bind as RPC_BINDING_HANDLE, cif as RPC_IF_HANDLE);
            if status != RPC_S_OK as RPC_STATUS {
                return status;
            }
        }

        status = RPCRT4_OpenBinding(
            bind,
            core::ptr::addr_of_mut!(conn),
            core::ptr::addr_of_mut!((*cif).TransferSyntax),
            core::ptr::addr_of_mut!((*cif).InterfaceId),
            core::ptr::null_mut::<BOOL>(),
        );

        if status == RPC_S_OK as RPC_STATUS {
            (*pMsg).ReservedForRuntime = conn as *mut core::ffi::c_void;
            RPCRT4_AddRefBinding(bind);
        }
    }

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcGetBuffer(pMsg: PRPC_MESSAGE) -> RPC_STATUS {
    let status: RPC_STATUS;
    let bind: *mut RpcBinding = (*pMsg).Handle as *mut RpcBinding;

    if bind.is_null() {
        WARN!("no binding\n");
        return (RPC_S_INVALID_BINDING) as RPC_STATUS;
    }

    (*pMsg).Buffer = I_RpcAllocate((*pMsg).BufferLength);

    if (*pMsg).Buffer.is_null() {
        return (ERROR_OUTOFMEMORY) as RPC_STATUS;
    }

    if (*bind).server == 0 {
        status = I_RpcNegotiateTransferSyntax(pMsg);
        if status != RPC_S_OK {
            I_RpcFree((*pMsg).Buffer);
        }
    } else {
        status = RPC_S_OK;
    }

    return status;
}

unsafe extern "C" fn I_RpcReAllocateBuffer(pMsg: PRPC_MESSAGE) -> RPC_STATUS {
    (*pMsg).Buffer = realloc((*pMsg).Buffer, (*pMsg).BufferLength as usize);
    return if !(*pMsg).Buffer.is_null() { RPC_S_OK } else { (ERROR_OUTOFMEMORY as i32) };
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcFreeBuffer(pMsg: PRPC_MESSAGE) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = (*pMsg).Handle as *mut RpcBinding;
    TRACE!("(%p) Buffer=%p\n", pMsg, (*pMsg).Buffer);
    if bind.is_null() {
        ERR!("no binding\n");
        return (RPC_S_INVALID_BINDING) as RPC_STATUS;
    }
    if !(*pMsg).ReservedForRuntime.is_null() {
        let mut conn: *mut RpcConnection = (*pMsg).ReservedForRuntime as *mut RpcConnection;
        RPCRT4_CloseBinding(bind, conn);
        RPCRT4_ReleaseBinding(bind);
        (*pMsg).ReservedForRuntime = core::ptr::null_mut();
    }
    I_RpcFree((*pMsg).Buffer);
    return RPC_S_OK;
}

unsafe extern "system" fn async_apc_notifier_proc(ulParam: ULONG_PTR) {
    let state: *mut RPC_ASYNC_STATE = ulParam as *mut RPC_ASYNC_STATE;
    (*state).u.APC.NotificationRoutine.unwrap_unchecked()(
        state,
        core::ptr::null_mut(),
        (*state).Event,
    );
}
unsafe extern "system" fn async_notifier_proc(p: LPVOID) -> DWORD {
    let conn: *mut RpcConnection = p as *mut RpcConnection;
    let state: *mut RPC_ASYNC_STATE = (*conn).async_state;

    if !state.is_null()
        && (*(*conn).ops)
            .wait_for_incoming_data
            .unwrap_unchecked()(conn)
            != -1
    {
        (*state).Event = RpcCallComplete;
        match (*state).NotificationType as u32 {
            RpcNotificationTypeEvent => {
                TRACE!("RpcNotificationTypeEvent %p\n", (*state).u.hEvent);
                SetEvent((*state).u.hEvent);
            }
            RpcNotificationTypeApc => {
                TRACE!("RpcNotificationTypeApc %p\n", (*state).u.APC.hThread);
                QueueUserAPC(
                    Some(async_apc_notifier_proc),
                    (*state).u.APC.hThread,
                    state as ULONG_PTR,
                );
            }
            RpcNotificationTypeIoc => {
                TRACE!(
                    "RpcNotificationTypeIoc %p, 0x%lx, 0x%Ix, %p\n",
                    (*state).u.IOC.hIOPort,
                    (*state).u.IOC.dwNumberOfBytesTransferred,
                    (*state).u.IOC.dwCompletionKey,
                    (*state).u.IOC.lpOverlapped
                );
                PostQueuedCompletionStatus(
                    (*state).u.IOC.hIOPort,
                    (*state).u.IOC.dwNumberOfBytesTransferred,
                    (*state).u.IOC.dwCompletionKey as ULONG_PTR,
                    (*state).u.IOC.lpOverlapped,
                );
            }
            RpcNotificationTypeHwnd => {
                TRACE!(
                    "RpcNotificationTypeHwnd %p 0x%x\n",
                    (*state).u.HWND.hWnd,
                    (*state).u.HWND.Msg
                );
                PostMessageW(
                    (*state).u.HWND.hWnd,
                    (*state).u.HWND.Msg,
                    0 as WPARAM,
                    0 as LPARAM,
                );
            }
            RpcNotificationTypeCallback => {
                TRACE!("RpcNotificationTypeCallback %p\n", (*state).u.NotificationRoutine);
                (*state)
                    .u
                    .NotificationRoutine
                    .unwrap_unchecked()(
                    state as *mut _RPC_ASYNC_STATE,
                    core::ptr::null_mut(),
                    (*state).Event,
                );
            }
            RpcNotificationTypeNone => {
                TRACE!("RpcNotificationTypeNone\n");
            }
            _ => {
                FIXME!(
                    "unknown NotificationType: %d/0x%x\n",
                    (*state).NotificationType as u32,
                    (*state).NotificationType as u32
                );
            }
        }
    }

    return 0 as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcSend(pMsg: PRPC_MESSAGE) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = (*pMsg).Handle as *mut RpcBinding;
    let mut cif: *mut RPC_CLIENT_INTERFACE = core::ptr::null_mut();
    let mut conn: *mut RpcConnection = core::ptr::null_mut();
    let mut status: RPC_STATUS = 0;
    let mut hdr: *mut RpcPktHdr = core::ptr::null_mut();
    let mut from_cache: BOOL = (TRUE) as BOOL;

    if bind.is_null() || (*bind).server != 0 || (*pMsg).ReservedForRuntime.is_null() {
        return (RPC_S_INVALID_BINDING) as RPC_STATUS;
    }

    loop {
        conn = (*pMsg).ReservedForRuntime as *mut RpcConnection;
        hdr = RPCRT4_BuildRequestHeader(
            (*pMsg).DataRepresentation,
            (*pMsg).BufferLength as ULONG,
            ((*pMsg).ProcNum & !RPC_FLAGS_VALID_BIT) as u16,
            core::ptr::addr_of_mut!((*bind).ObjectUuid),
        );
        if hdr.is_null() {
            return (ERROR_OUTOFMEMORY) as RPC_STATUS;
        }

        let fresh_call_id = (*conn).NextCallId;
        (*conn).NextCallId = fresh_call_id.wrapping_add(1);
        (*hdr).common.call_id = fresh_call_id as ::core::ffi::c_uint;

        status = RPCRT4_Send(
            conn,
            hdr,
            (*pMsg).Buffer,
            (*pMsg).BufferLength,
        );
        free(hdr as *mut core::ffi::c_void);

        if status == RPC_S_OK || (*conn).server != 0 || from_cache == 0 {
            break;
        }

        WARN!("Send failed, trying to reconnect\n");
        cif = (*pMsg).RpcInterfaceInformation as *mut RPC_CLIENT_INTERFACE;
        RPCRT4_ReleaseConnection(conn);
        (*pMsg).ReservedForRuntime = core::ptr::null_mut();
        status = RPCRT4_OpenBinding(
            bind,
            core::ptr::addr_of_mut!(conn),
            core::ptr::addr_of_mut!((*cif).TransferSyntax),
            core::ptr::addr_of_mut!((*cif).InterfaceId),
            core::ptr::addr_of_mut!(from_cache),
        );
        if status != RPC_S_OK {
            break;
        }
        (*pMsg).ReservedForRuntime = conn as *mut core::ffi::c_void;
    }

    if status == RPC_S_OK && (((*pMsg).RpcFlags & RPC_BUFFER_ASYNC) != 0) {
        if QueueUserWorkItem(
            Some(async_notifier_proc),
            conn as PVOID,
            (WT_EXECUTEDEFAULT | WT_EXECUTELONGFUNCTION) as ULONG,
        ) == 0
        {
            status = (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
        }
    }

    return status;
}

unsafe extern "C" fn is_hard_error(mut status: RPC_STATUS) -> BOOL {
    match (status) as u32 {
        0
        | ERROR_ACCESS_DENIED
        | ERROR_INVALID_PARAMETER
        | RPC_S_PROTOCOL_ERROR
        | RPC_S_CALL_FAILED
        | RPC_S_CALL_FAILED_DNE
        | RPC_S_SEC_PKG_ERROR => return (TRUE as i32),
        _ => return (FALSE as i32),
    }
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcReceive(pMsg: PRPC_MESSAGE) -> RPC_STATUS {
    let bind: *mut RpcBinding = (*pMsg).Handle as *mut RpcBinding;
    let mut status: RPC_STATUS = 0;
    let mut hdr: *mut RpcPktHdr = core::ptr::null_mut();
    let mut conn: *mut RpcConnection;

    if bind.is_null() || (*bind).server != 0 || (*pMsg).ReservedForRuntime.is_null() {
        return (RPC_S_INVALID_BINDING) as RPC_STATUS;
    }

    conn = (*pMsg).ReservedForRuntime as *mut RpcConnection;
    status = RPCRT4_Receive(conn, core::ptr::addr_of_mut!(hdr), pMsg);
    'fail: {
        if status != RPC_S_OK {
            WARN!("receive failed with error %lx\n", status);
            break 'fail;
        }

        match ((*hdr).common.ptype) as u32 {
            PKT_RESPONSE => {}
            PKT_FAULT => {
                // Not in the C, which prints the status alone: which client, calling what.
                // The server's side of the same fault is `[RPC-FAULT]` in rpc_server.rs.
                ERR!("we got fault packet with status 0x%x (client pid %u, interface %s, ProcNum %u)\n",
                    (*hdr).fault.status, GetCurrentProcessId(),
                    debugstr_guid(core::ptr::addr_of!((*conn).ActiveInterface.SyntaxGUID)),
                    (*pMsg).ProcNum & !RPC_FLAGS_VALID_BIT);
                status = NCA2RPC_STATUS((*hdr).fault.status);
                if is_hard_error(status) != 0 {
                    break 'fail;
                }
            }
            _ => {
                WARN!("bad packet type %d\n", (*hdr).common.ptype as core::ffi::c_uint);
                status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                break 'fail;
            }
        }

        /* success */
        free((hdr).cast());
        return status;
    }

    free((hdr).cast());
    RPCRT4_ReleaseConnection(conn);
    (*pMsg).ReservedForRuntime = core::ptr::null_mut();
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcSendReceive(pMsg: PRPC_MESSAGE) -> RPC_STATUS {
    let mut status: RPC_STATUS;
    let mut original_buffer: *mut core::ffi::c_void;

    original_buffer = (*pMsg).Buffer;
    status = I_RpcSend(pMsg);
    if status == RPC_S_OK {
        status = I_RpcReceive(pMsg);
    }
    /* free the buffer replaced by a new buffer in I_RpcReceive */
    if status == RPC_S_OK {
        I_RpcFree(original_buffer);
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcAsyncSetHandle(
    mut pMsg: PRPC_MESSAGE,
    mut pAsync: PRPC_ASYNC_STATE,
) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = (*pMsg).Handle as *mut RpcBinding;
    let mut conn: *mut RpcConnection = core::ptr::null_mut::<RpcConnection>();

    if bind.is_null() || (*bind).server != 0 || (*pMsg).ReservedForRuntime.is_null() {
        return RPC_S_INVALID_BINDING as RPC_STATUS;
    }

    conn = (*pMsg).ReservedForRuntime as *mut RpcConnection;
    (*conn).async_state = pAsync as *mut RPC_ASYNC_STATE;

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcAsyncAbortCall(
    pAsync: PRPC_ASYNC_STATE,
    ExceptionCode: ULONG,
) -> RPC_STATUS {
    // FIXME("(%p, %ld): stub\n", pAsync, ExceptionCode);
    (RPC_S_INVALID_ASYNC_HANDLE as i32)
}
