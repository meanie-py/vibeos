use crate::rpcrt4::rpcrt4_main::I_RpcFree;
use crate::rpcrt4::rpc_message::RPC2NCA_STATUS;
use crate::rpcrt4::rpc_message::RPCRT4_BuildBindAckHeader;
use crate::rpcrt4::rpc_message::RPCRT4_BuildBindNackHeader;
use crate::rpcrt4::rpc_message::RPCRT4_BuildFaultHeader;
use crate::rpcrt4::rpc_message::RPCRT4_BuildResponseHeader;
use crate::rpcrt4::rpc_transport::RPCRT4_CloseConnection;
use crate::rpcrt4::rpcrt4_main::RPCRT4_GetThreadCurrentCallHandle;
use crate::rpcrt4::rpc_transport::RPCRT4_GrabConnection;
use crate::rpcrt4::rpc_transport::RPCRT4_IsServerListening;
use crate::rpcrt4::rpc_binding::RPCRT4_MakeBinding;
use crate::rpcrt4::rpcrt4_main::RPCRT4_PopThreadContextHandle;
use crate::rpcrt4::rpc_message::RPCRT4_ReceiveWithAuth;
use crate::rpcrt4::rpc_transport::RPCRT4_ReleaseConnection;
use crate::rpcrt4::rpc_message::RPCRT4_Send;
use crate::rpcrt4::rpc_message::RPCRT4_SendWithAuth;
use crate::rpcrt4::rpc_message::RPCRT4_ServerConnectionAuth;
use crate::rpcrt4::rpc_binding::RPCRT4_SetBindingObject;
use crate::rpcrt4::rpcrt4_main::RPCRT4_SetThreadCurrentCallHandle;
use crate::rpcrt4::rpc_binding::RPCRT4_strdupAtoW;
use crate::rpcrt4::rpc_binding::RPCRT4_strdupWtoA;
use crate::rpcrt4::rpc_assoc::RpcServerAssoc_GetAssociation;
use crate::rpcrt4::rpc_assoc::RpcServerAssoc_ReleaseContextHandle;
use crate::rpcrt4::rpcrt4_main::RpcStringFreeW;
use crate::rpcrt4::rpcrt4_main::UuidCompare;
use crate::rpcrt4::rpcrt4_main::UuidEqual;
use crate::rpcrt4::rpcrt4_main::UuidIsNil;
use crate::rpcrt4::rpc_transport::rpcrt4_conn_release_and_wait;
use crate::rpcrt4::rpc_transport::rpcrt4_get_protseq_ops;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_7F17078E9A5C: [u16; 19] = [
    0x0077u16, 0x0069, 0x006E, 0x0065, 0x005F, 0x0072, 0x0070, 0x0063, 0x0072, 0x0074,
    0x0034, 0x005F, 0x0073, 0x0065, 0x0072, 0x0076, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_DD38D102DC63: [u16; 15] = [
    0x0077u16, 0x0069, 0x006E, 0x0065, 0x005F, 0x0072, 0x0070, 0x0063, 0x0072, 0x0074,
    0x0034, 0x005F, 0x0069, 0x006F, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_2,
}

static mut RpcObjTypeMaps: *mut RpcObjTypeMap =
    ::core::ptr::null::<RpcObjTypeMap>() as *mut RpcObjTypeMap;

static mut protseqs: list =
    list {
        next: &raw const protseqs as *mut list,
        prev: &raw const protseqs as *mut list,
    };

static mut server_interfaces: list =
    list {
        next: &raw const server_interfaces as *mut list,
        prev: &raw const server_interfaces as *mut list,
    };

static mut server_registered_auth_info: list =
    list {
        next: &raw const server_registered_auth_info as *mut list,
        prev: &raw const server_registered_auth_info as *mut list,
    };

static mut server_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut server_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut server_cs_debug.ProcessLocksList,
            Blink: &raw mut server_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut server_cs: CRITICAL_SECTION =
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const server_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    };

static mut listen_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut listen_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut listen_cs_debug.ProcessLocksList,
            Blink: &raw mut listen_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut listen_cs: CRITICAL_SECTION =
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const listen_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    };

static mut server_auth_info_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut server_auth_info_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut server_auth_info_cs_debug.ProcessLocksList,
            Blink: &raw mut server_auth_info_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut server_auth_info_cs: CRITICAL_SECTION =
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const server_auth_info_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    };

static mut std_listen: BOOL = 0;

static mut listen_count: LONG = 0;

static mut listen_done_event: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut uuid_nil: UUID = _GUID {
    Data1: 0,
    Data2: 0,
    Data3: 0,
    Data4: [0; 8],
};

#[repr(C)]
pub struct _RpcPacket {
    pub conn: *mut _RpcConnection,
    pub hdr: *mut RpcPktHdr,
    pub msg: *mut RPC_MESSAGE,
    pub auth_data: *mut u8,
    pub auth_length: ULONG,
}
pub type RpcPacket = _RpcPacket;

#[repr(C)]
pub struct _RpcObjTypeMap {
    /* FIXME: a hash table would be better. */
    pub next: *mut _RpcObjTypeMap,
    pub Object: UUID,
    pub Type: UUID,
}
pub type RpcObjTypeMap = _RpcObjTypeMap;

#[repr(C)]
pub struct rpc_server_registered_auth_info {
    pub entry: list,
    pub auth_type: USHORT,
    pub package_name: *mut WCHAR,
    pub principal: *mut WCHAR,
    pub max_token: ULONG,
}

unsafe extern "C" fn LookupObjTypeMap(mut ObjUuid: *mut UUID) -> *mut RpcObjTypeMap {
    let mut rslt: *mut RpcObjTypeMap = RpcObjTypeMaps;
    let mut dummy: RPC_STATUS = 0;
    while !rslt.is_null() {
        if UuidCompare(ObjUuid, core::ptr::addr_of_mut!((*rslt).Object), core::ptr::addr_of_mut!(dummy)) == 0 {
            break;
        }
        rslt = (*rslt).next as *mut RpcObjTypeMap;
    }
    return rslt;
}

unsafe extern "C" fn LookupObjType(ObjUuid: *mut UUID) -> *mut UUID {
    let map: *mut RpcObjTypeMap = LookupObjTypeMap(ObjUuid);
    if !map.is_null() {
        return core::ptr::addr_of_mut!((*map).Type);
    } else {
        return core::ptr::addr_of_mut!(uuid_nil);
    }
}

unsafe extern "C" fn RPCRT4_find_interface(
    mut object: *mut UUID,
    mut if_id: *const RPC_SYNTAX_IDENTIFIER,
    mut transfer_syntax: *const RPC_SYNTAX_IDENTIFIER,
    mut check_object: BOOL,
) -> *mut RpcServerInterface {
    let mut MgrType: *mut UUID = ::core::ptr::null_mut::<UUID>();
    let mut cif: *mut RpcServerInterface = ::core::ptr::null_mut::<RpcServerInterface>();
    let mut status: RPC_STATUS = 0;
    if check_object != 0 {
        MgrType = LookupObjType(object);
    }
    EnterCriticalSection(&raw mut server_cs);
    cif = (server_interfaces.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(RpcServerInterface, entry) as ::core::ffi::c_ulong
            as isize),
    ) as *mut RpcServerInterface;
    while &raw mut (*cif).entry != &raw mut server_interfaces {
        if memcmp(
            if_id as *const ::core::ffi::c_void,
            &raw mut (*(*cif).If).InterfaceId as *const ::core::ffi::c_void,
            ::core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as size_t,
        ) == 0
            && (transfer_syntax.is_null()
                || memcmp(
                    transfer_syntax as *const ::core::ffi::c_void,
                    &raw mut (*(*cif).If).TransferSyntax as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as size_t,
                ) == 0)
            && (check_object == (FALSE as BOOL)
                || UuidEqual(MgrType, &raw mut (*cif).MgrTypeUuid, &raw mut status) != 0)
            && std_listen != 0
        {
            InterlockedIncrement(&raw mut (*cif).CurrentCalls as *mut ::core::ffi::c_long);
            break;
        } else {
            cif = ((*cif).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(RpcServerInterface, entry)
                    as ::core::ffi::c_ulong as isize),
            ) as *mut RpcServerInterface;
        }
    }
    LeaveCriticalSection(&raw mut server_cs);
    if &raw mut (*cif).entry == &raw mut server_interfaces {
        cif = ::core::ptr::null_mut::<RpcServerInterface>();
    }
    WINE_TRACE!("returning %p for object %s, if_id { %d.%d %s }\n", cif, debugstr_guid(object), (*if_id).SyntaxVersion.MajorVersion as ::core::ffi::c_int, (*if_id).SyntaxVersion.MinorVersion as ::core::ffi::c_int, debugstr_guid(&raw const (*if_id).SyntaxGUID));
    return cif;
}

unsafe extern "C" fn RPCRT4_release_server_interface(sif: *mut RpcServerInterface) {
    if InterlockedDecrement(
        core::ptr::addr_of_mut!((*sif).CurrentCalls) as *mut core::ffi::c_long,
    ) == 0
        && (*sif).Delete != 0
    {
        /* sif must have been removed from server_interfaces before
         * CallsCompletedEvent is set */
        if !(*sif).CallsCompletedEvent.is_null() {
            SetEvent((*sif).CallsCompletedEvent);
        }
        free(sif as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn handle_bind_error(
    mut conn: *mut RpcConnection,
    mut error: RPC_STATUS,
) -> *mut RpcPktHdr {
    let mut reject_reason: ::core::ffi::c_uint = 0;
    match (error) as u32 {
        RPC_S_SERVER_TOO_BUSY => {
            reject_reason = REJECT_TEMPORARY_CONGESTION as ::core::ffi::c_uint;
        }
        ERROR_OUTOFMEMORY | RPC_S_OUT_OF_RESOURCES => {
            reject_reason = REJECT_LOCAL_LIMIT_EXCEEDED as ::core::ffi::c_uint;
        }
        RPC_S_PROTOCOL_ERROR => {
            reject_reason = REJECT_PROTOCOL_VERSION_NOT_SUPPORTED as ::core::ffi::c_uint;
        }
        RPC_S_UNKNOWN_AUTHN_SERVICE => {
            reject_reason = REJECT_UNKNOWN_AUTHN_SERVICE as ::core::ffi::c_uint;
        }
        ERROR_ACCESS_DENIED => {
            reject_reason = REJECT_INVALID_CHECKSUM as ::core::ffi::c_uint;
        }
        RPC_S_INVALID_BOUND => {
            reject_reason = REJECT_REASON_NOT_SPECIFIED as ::core::ffi::c_uint;
        }
        _ => {
            WINE_FIXME!("unexpected status value %ld\n", error);
            reject_reason = REJECT_REASON_NOT_SPECIFIED as ::core::ffi::c_uint;
        }
    }
    return RPCRT4_BuildBindNackHeader(
        NDR_LOCAL_DATA_REPRESENTATION,
        (RPC_VER_MAJOR as u8),
        (RPC_VER_MINOR as u8),
        reject_reason as ::core::ffi::c_ushort,
    );
}

unsafe extern "C" fn process_bind_packet_no_send(
    conn: *mut RpcConnection,
    hdr: *mut RpcPktBindHdr,
    msg: *mut RPC_MESSAGE,
    auth_data: *mut ::core::ffi::c_uchar,
    auth_length: ULONG,
    ack_response: *mut *mut RpcPktHdr,
    auth_data_out: *mut *mut ::core::ffi::c_uchar,
    auth_length_out: *mut ULONG,
) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    let mut ctxt_elem: *mut RpcContextElement = ::core::ptr::null_mut::<RpcContextElement>();
    let mut i: ::core::ffi::c_uint;
    let mut results: *mut RpcResult = ::core::ptr::null_mut::<RpcResult>();

    /* validate data */
    i = 0;
    ctxt_elem = (*msg).Buffer as *mut RpcContextElement;
    while i < (*hdr).num_elements as ::core::ffi::c_uint {
        if (ctxt_elem as *mut ::core::ffi::c_char)
            .offset_from((*msg).Buffer as *mut ::core::ffi::c_char) as ::core::ffi::c_int
            as ::core::ffi::c_uint
            > (*msg).BufferLength
            || ((&raw mut (*ctxt_elem).transfer_syntaxes as *mut RPC_SYNTAX_IDENTIFIER)
                .offset((*ctxt_elem).num_syntaxes as isize)
                as *mut RPC_SYNTAX_IDENTIFIER as *mut ::core::ffi::c_char)
                .offset_from((*msg).Buffer as *mut ::core::ffi::c_char)
                as ::core::ffi::c_int as ::core::ffi::c_uint
                > (*msg).BufferLength
        {
            ERR!(
                "inconsistent data in packet - packet length %d, num elements %d\n",
                (*msg).BufferLength,
                (*hdr).num_elements as core::ffi::c_uint
            );
            return (RPC_S_INVALID_BOUND) as RPC_STATUS;
        }
        i = i.wrapping_add(1);
        ctxt_elem = (&raw mut (*ctxt_elem).transfer_syntaxes as *mut RPC_SYNTAX_IDENTIFIER)
            .offset((*ctxt_elem).num_syntaxes as isize)
            as *mut RPC_SYNTAX_IDENTIFIER as *mut RpcContextElement;
    }

    if ((*hdr).max_tsize as ::core::ffi::c_int) < (RPC_MIN_PACKET_SIZE as i32)
        || UuidIsNil(&raw mut (*conn).ActiveInterface.SyntaxGUID, &raw mut status) == 0
        || !(*conn).server_binding.is_null()
    {
        TRACE!(
            "packet size less than min size, or active interface syntax guid non-null\n"
        );
        return (RPC_S_INVALID_BOUND) as RPC_STATUS;
    }

    results = malloc(
        ((*hdr).num_elements as size_t).wrapping_mul(::core::mem::size_of::<RpcResult>() as size_t),
    ) as *mut RpcResult;
    if results.is_null() {
        return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
    }

    i = 0;
    ctxt_elem = (*msg).Buffer as *mut RpcContextElement;
    while i < (*hdr).num_elements as ::core::ffi::c_uint {
        let mut sif: *mut RpcServerInterface = ::core::ptr::null_mut::<RpcServerInterface>();
        let mut j: ::core::ffi::c_uint;

        j = 0;
        while sif.is_null() && j < (*ctxt_elem).num_syntaxes as ::core::ffi::c_uint {
            sif = RPCRT4_find_interface(
                ::core::ptr::null_mut::<UUID>(),
                &raw mut (*ctxt_elem).abstract_syntax,
                (&raw mut (*ctxt_elem).transfer_syntaxes as *mut RPC_SYNTAX_IDENTIFIER)
                    .offset(j as isize) as *mut RPC_SYNTAX_IDENTIFIER,
                (FALSE) as BOOL,
            );
            if !sif.is_null() {
                break;
            }
            j = j.wrapping_add(1);
        }
        if !sif.is_null() {
            RPCRT4_release_server_interface(sif);
            TRACE!(
                "accepting bind request on connection %p for %s\n",
                conn,
                debugstr_guid(&raw mut (*ctxt_elem).abstract_syntax.SyntaxGUID)
            );
            (*results.offset(i as isize)).result = (RESULT_ACCEPT as u16);
            (*results.offset(i as isize)).reason = (REASON_NONE as u16);
            (*results.offset(i as isize)).transfer_syntax =
                *(&raw mut (*ctxt_elem).transfer_syntaxes as *mut RPC_SYNTAX_IDENTIFIER)
                    .offset(j as isize);

            /* save the interface for later use */
            /* FIXME: save linked list */
            (*conn).ActiveInterface = (*ctxt_elem).abstract_syntax;
        } else if {
            sif = RPCRT4_find_interface(
                ::core::ptr::null_mut::<UUID>(),
                &raw mut (*ctxt_elem).abstract_syntax,
                ::core::ptr::null::<RPC_SYNTAX_IDENTIFIER>(),
                (FALSE) as BOOL,
            );
            !sif.is_null()
        } {
            RPCRT4_release_server_interface(sif);
            TRACE!(
                "not accepting bind request on connection %p for %s - no transfer syntaxes supported\n",
                conn,
                debugstr_guid(&raw mut (*ctxt_elem).abstract_syntax.SyntaxGUID)
            );
            (*results.offset(i as isize)).result = (RESULT_PROVIDER_REJECTION as u16);
            (*results.offset(i as isize)).reason = (REASON_TRANSFER_SYNTAXES_NOT_SUPPORTED as u16);
            memset(
                &raw mut (*results.offset(i as isize)).transfer_syntax as *mut ::core::ffi::c_void,
                0,
                ::core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as size_t,
            );
        } else {
            TRACE!(
                "not accepting bind request on connection %p for %s - abstract syntax not supported\n",
                conn,
                debugstr_guid(&raw mut (*ctxt_elem).abstract_syntax.SyntaxGUID)
            );
            (*results.offset(i as isize)).result = (RESULT_PROVIDER_REJECTION as u16);
            (*results.offset(i as isize)).reason = (REASON_ABSTRACT_SYNTAX_NOT_SUPPORTED as u16);
            memset(
                &raw mut (*results.offset(i as isize)).transfer_syntax as *mut ::core::ffi::c_void,
                0,
                ::core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as size_t,
            );
        }
        i = i.wrapping_add(1);
        ctxt_elem = (&raw mut (*ctxt_elem).transfer_syntaxes as *mut RPC_SYNTAX_IDENTIFIER)
            .offset((*ctxt_elem).num_syntaxes as isize)
            as *mut RPC_SYNTAX_IDENTIFIER as *mut RpcContextElement;
    }

    /* create temporary binding */
    status = RPCRT4_MakeBinding(&raw mut (*conn).server_binding, conn);
    if status != RPC_S_OK {
        free((results).cast());
        return status;
    }

    status = RpcServerAssoc_GetAssociation(
        rpcrt4_conn_get_name(conn),
        (*conn).NetworkAddr as LPCSTR,
        (*conn).Endpoint as LPCSTR,
        (*conn).NetworkOptions as LPCWSTR,
        (*hdr).assoc_gid as ULONG,
        &raw mut (*(*conn).server_binding).Assoc,
    );
    if status != RPC_S_OK {
        free((results).cast());
        return status;
    }

    if auth_length != 0 {
        status = RPCRT4_ServerConnectionAuth(
            conn,
            (TRUE) as BOOL,
            auth_data as *mut RpcAuthVerifier,
            auth_length,
            auth_data_out,
            auth_length_out,
        );
        if status != RPC_S_OK {
            free((results).cast());
            return status;
        }
    }

    *ack_response = RPCRT4_BuildBindAckHeader(
        NDR_LOCAL_DATA_REPRESENTATION,
        (RPC_MAX_PACKET_SIZE as u16),
        (RPC_MAX_PACKET_SIZE as u16),
        (*(*(*conn).server_binding).Assoc).assoc_group_id,
        (*conn).Endpoint as LPCSTR,
        (*hdr).num_elements,
        results,
    );
    free((results).cast());

    if !(*ack_response).is_null() {
        (*conn).MaxTransmissionSize = (*hdr).max_tsize as USHORT;
    } else {
        status = (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
    }

    return status;
}

unsafe extern "C" fn process_bind_packet(conn: *mut RpcConnection, hdr: *mut RpcPktBindHdr, msg: *mut RPC_MESSAGE, auth_data: *mut ::core::ffi::c_uchar, auth_length: ULONG) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    let mut response: *mut RpcPktHdr = core::ptr::null_mut();
    let mut auth_data_out: *mut ::core::ffi::c_uchar = core::ptr::null_mut();
    let mut auth_length_out: ULONG = 0 as ULONG;

    status = process_bind_packet_no_send(conn, hdr, msg, auth_data, auth_length,
        core::ptr::addr_of_mut!(response),
        core::ptr::addr_of_mut!(auth_data_out),
        core::ptr::addr_of_mut!(auth_length_out));
    if status != RPC_S_OK as RPC_STATUS {
        response = handle_bind_error(conn, status);
    }
    if !response.is_null() {
        status = RPCRT4_SendWithAuth(conn, response, core::ptr::null_mut(), 0 as ::core::ffi::c_uint,
            auth_data_out as *const ::core::ffi::c_void, auth_length_out as ::core::ffi::c_uint);
    } else {
        status = ERROR_OUTOFMEMORY as RPC_STATUS;
    }
    free(response as *mut ::core::ffi::c_void);

    return status;
}

/// Not in the C, whose only trace of a server routine that raised is a WARN that is off by
/// default: the client sees a bare status and nothing names the server. Says which process,
/// call and instruction, whenever a call faults. It must not take the loader lock (the
/// faulting call may have left it held, and the client still needs its reply), so the module
/// comes from the memory manager: `module` + (`rip` - `base`) is what to symbolize.
unsafe fn report_server_fault(record: &ntdll_sys::nt::EXCEPTION_RECORD, conn: *mut RpcConnection, proc_num: ::core::ffi::c_uint) {
    use ntdll_sys::nt;
    #[repr(C)]
    struct SectionName { name: nt::UNICODE_STRING, text: [u16; 260] }

    let process = -1isize as nt::HANDLE;
    let rip = record.ExceptionAddress;
    let mut region: nt::MEMORY_BASIC_INFORMATION = core::mem::zeroed();
    let mut module: SectionName = core::mem::zeroed();
    if nt::NtQueryVirtualMemory(process, rip, nt::MemoryBasicInformation,
            addr_of_mut!(region).cast(), core::mem::size_of_val(&region) as _, core::ptr::null_mut()) < 0
    {
        region.AllocationBase = core::ptr::null_mut();
    }
    if nt::NtQueryVirtualMemory(process, rip, nt::MemorySectionName,
            addr_of_mut!(module).cast(), core::mem::size_of_val(&module) as _, core::ptr::null_mut()) < 0
    {
        module.name = core::mem::zeroed();
    }
    // An access violation's parameters are { 0 read / 1 write / 8 execute, address }.
    let (access, address) = if record.NumberParameters >= 2 {
        (record.ExceptionInformation[0], record.ExceptionInformation[1])
    } else {
        (0, 0)
    };
    win32macros_rust::dprint::DbgPrint(
        c"[RPC-FAULT] server pid %u image=%wZ interface=%s ProcNum=%u code=0x%08lx access=%u address=%p rip=%p base=%p module=%wZ\n".as_ptr(),
        GetCurrentProcessId(),
        addr_of!((*(*nt::NtCurrentPeb()).ProcessParameters).ImagePathName),
        debugstr_guid(addr_of!((*conn).ActiveInterface.SyntaxGUID)),
        proc_num,
        record.ExceptionCode,
        access as u32,
        address as *const c_void,
        rip,
        region.AllocationBase,
        addr_of!(module.name),
    );
}

unsafe extern "C" fn process_request_packet(conn: *mut RpcConnection, hdr: *mut RpcPktRequestHdr, msg: *mut RPC_MESSAGE) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    let mut response: *mut RpcPktHdr = core::ptr::null_mut();
    let mut sif: *mut RpcServerInterface = core::ptr::null_mut();
    let mut func: RPC_DISPATCH_FUNCTION = None;
    let mut exception: BOOL = 0;
    let mut object_uuid: *mut UUID = core::ptr::null_mut();
    let mut context_handle: NDR_SCONTEXT = core::ptr::null_mut();
    let mut buf: *mut core::ffi::c_void = (*msg).Buffer;

    /* fail if the connection isn't bound with an interface */
    if UuidIsNil(core::ptr::addr_of_mut!((*conn).ActiveInterface.SyntaxGUID), core::ptr::addr_of_mut!(status)) != 0 {
        /* FIXME: should send BindNack instead */
        response = RPCRT4_BuildFaultHeader(NDR_LOCAL_DATA_REPRESENTATION, status);

        RPCRT4_Send(conn, response, core::ptr::null_mut(), 0);
        free(response as *mut core::ffi::c_void);
        return RPC_S_OK;
    }

    if (*hdr).common.flags as ::core::ffi::c_int & (RPC_FLG_OBJECT_UUID as i32) != 0 {
        object_uuid = hdr.offset(1 as isize) as *mut UUID;
    } else {
        object_uuid = core::ptr::null_mut();
    }

    sif = RPCRT4_find_interface(object_uuid, core::ptr::addr_of_mut!((*conn).ActiveInterface), core::ptr::null(), (TRUE) as BOOL);
    if sif.is_null() {
        WARN!("interface %s no longer registered, returning fault packet\n", debugstr_guid(core::ptr::addr_of_mut!((*conn).ActiveInterface.SyntaxGUID)));
        response = RPCRT4_BuildFaultHeader(NDR_LOCAL_DATA_REPRESENTATION, (NCA_S_UNK_IF) as RPC_STATUS);

        RPCRT4_Send(conn, response, core::ptr::null_mut(), 0);
        free(response as *mut core::ffi::c_void);
        return RPC_S_OK;
    }
    (*msg).RpcInterfaceInformation = (*sif).If as *mut core::ffi::c_void;
    /* copy the endpoint vector from sif to msg so that midl-generated code will use it */
    (*msg).ManagerEpv = (*sif).MgrEpv;
    if !object_uuid.is_null() {
        RPCRT4_SetBindingObject(((*msg).Handle).cast(), object_uuid);
    }

    /* find dispatch function */
    (*msg).ProcNum = (*hdr).opnum as ::core::ffi::c_uint;
    if (*sif).Flags & RPC_IF_OLE as UINT != 0 {
        /* native ole32 always gives us a dispatch table with a single entry
        * (I assume that's a wrapper for IRpcStubBuffer::Invoke) */
        func = *(*(*(*sif).If).DispatchTable).DispatchTable;
    } else {
        if (*msg).ProcNum >= (*(*(*sif).If).DispatchTable).DispatchTableCount {
            WARN!("invalid procnum (%d/%d)\n", (*msg).ProcNum, (*(*(*sif).If).DispatchTable).DispatchTableCount);
            response = RPCRT4_BuildFaultHeader(NDR_LOCAL_DATA_REPRESENTATION, (NCA_S_OP_RNG_ERROR) as RPC_STATUS);

            RPCRT4_Send(conn, response, core::ptr::null_mut(), 0);
            free(response as *mut core::ffi::c_void);
        }
        func = *(*(*(*sif).If).DispatchTable).DispatchTable.offset((*msg).ProcNum as isize);
    }

    /* put in the drep. FIXME: is this more universally applicable?
      perhaps we should move this outward... */
    (*msg).DataRepresentation = MAKELONG!(
        MAKEWORD!((*hdr).common.drep[0 as usize], (*hdr).common.drep[1 as usize]),
        MAKEWORD!((*hdr).common.drep[2 as usize], (*hdr).common.drep[3 as usize]),
    ) as ULONG;

    exception = (FALSE) as BOOL;

    /* dispatch */
    RPCRT4_SetThreadCurrentCallHandle(((*msg).Handle).cast());
    // __TRY { func(msg) } __EXCEPT_ALL: a server routine that raises becomes a fault PDU
    // sent back to the client, not an unhandled exception on the server's pool thread.
    let mut record: ntdll_sys::nt::EXCEPTION_RECORD = core::mem::zeroed();
    let caught = ntdll_sys::seh::try_except(
        &mut record,
        |_| {
            if func.is_some() {
                (func.unwrap_unchecked())(msg as PRPC_MESSAGE);
            }
        },
        |record, pointers| {
            *record = *(*(pointers as *const ntdll_sys::nt::EXCEPTION_POINTERS)).ExceptionRecord;
            ntdll_sys::seh::EXCEPTION_EXECUTE_HANDLER
        },
    );
    if let Err(code) = caught {
        report_server_fault(&record, conn, (*msg).ProcNum);
        let code = code as RPC_STATUS;
        WARN!("exception caught with code 0x%08lx = %ld\n", code, code);
        exception = (TRUE) as BOOL;
        if code as u32 == STATUS_ACCESS_VIOLATION as u32 {
            status = (ERROR_NOACCESS) as RPC_STATUS;
        } else {
            status = code;
        }
        response = RPCRT4_BuildFaultHeader((*msg).DataRepresentation, (RPC2NCA_STATUS(status)) as RPC_STATUS);
    }
    /* __ENDTRY */
    RPCRT4_SetThreadCurrentCallHandle(core::ptr::null_mut());

    /* release any unmarshalled context handles */
    loop {
        context_handle = RPCRT4_PopThreadContextHandle();
        if context_handle.is_null() {
            break;
        }
        RpcServerAssoc_ReleaseContextHandle((*(*conn).server_binding).Assoc, context_handle, (TRUE) as BOOL);
    }

    if exception == 0 {
        response = RPCRT4_BuildResponseHeader((*msg).DataRepresentation, (*msg).BufferLength);
    }

    /* send response packet */
    if !response.is_null() {
        status = RPCRT4_Send(
            conn,
            response,
            if exception != 0 { core::ptr::null_mut() } else { (*msg).Buffer },
            if exception != 0 { 0 } else { (*msg).BufferLength },
        );
        free(response as *mut core::ffi::c_void);
    } else {
        ERR!("out of memory\n");
    }

    (*msg).RpcInterfaceInformation = core::ptr::null_mut();
    RPCRT4_release_server_interface(sif);

    if (*msg).Buffer == buf {
        buf = core::ptr::null_mut();
    }

    I_RpcFree(buf);

    return status;
}

unsafe extern "C" fn process_auth3_packet(
    conn: *mut RpcConnection,
    hdr: *mut RpcPktCommonHdr,
    msg: *mut RPC_MESSAGE,
    auth_data: *mut ::core::ffi::c_uchar,
    auth_length: ULONG,
) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    if UuidIsNil(
        core::ptr::addr_of_mut!((*conn).ActiveInterface.SyntaxGUID),
        &mut status as *mut RPC_STATUS,
    ) != 0
        || auth_length == 0
        || (*msg).BufferLength != 0
    {
        status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
    } else {
        status = RPCRT4_ServerConnectionAuth(
            conn,
            (FALSE) as BOOL,
            auth_data as *mut RpcAuthVerifier,
            auth_length,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }

    return RPC_S_OK;
}

unsafe extern "C" fn RPCRT4_process_packet(
    conn: *mut RpcConnection,
    hdr: *mut RpcPktHdr,
    msg: *mut RPC_MESSAGE,
    auth_data: *mut u8,
    auth_length: ULONG,
) {
    (*msg).Handle = (*conn).server_binding as RPC_BINDING_HANDLE;

    match ((*hdr).common.ptype) as u32 {
        PKT_BIND => {
            TRACE!("got bind packet\n");
            process_bind_packet(conn, &raw mut (*hdr).bind, msg, auth_data, auth_length);
        }
        PKT_REQUEST => {
            TRACE!("got request packet\n");
            process_request_packet(conn, &raw mut (*hdr).request, msg);
        }
        PKT_AUTH3 => {
            TRACE!("got auth3 packet\n");
            process_auth3_packet(conn, &raw mut (*hdr).common, msg, auth_data, auth_length);
        }
        _ => {
            FIXME!("unhandled packet type %u\n", (*hdr).common.ptype as core::ffi::c_uint);
        }
    }

    /* clean up */
    I_RpcFree((*msg).Buffer);
    free(hdr as *mut core::ffi::c_void);
    free(msg as *mut core::ffi::c_void);
    free(auth_data as *mut core::ffi::c_void);
}

unsafe extern "system" fn RPCRT4_worker_thread(the_arg: LPVOID) -> DWORD {
    let pkt: *mut RpcPacket = the_arg as *mut RpcPacket;
    RPCRT4_process_packet(
        (*pkt).conn,
        (*pkt).hdr,
        (*pkt).msg,
        (*pkt).auth_data,
        (*pkt).auth_length,
    );
    RPCRT4_ReleaseConnection((*pkt).conn);
    free(pkt as *mut core::ffi::c_void);
    return 0;
}

unsafe extern "system" fn RPCRT4_io_thread(the_arg: LPVOID) -> DWORD {
    let mut conn: *mut RpcConnection = the_arg as *mut RpcConnection;
    let mut hdr: *mut RpcPktHdr = core::ptr::null_mut();
    let mut msg: *mut RPC_MESSAGE = core::ptr::null_mut();
    let mut status: RPC_STATUS = 0;
    let mut packet: *mut RpcPacket = core::ptr::null_mut();
    let mut auth_data: *mut u8 = core::ptr::null_mut();
    let mut auth_length: ULONG = 0;

    SetThreadDescription(GetCurrentThread(), RUSTCONV_WSTR_DD38D102DC63.as_ptr());

    'exit: {
        loop {
            msg = calloc(
                (1 as usize) as _,
                (core::mem::size_of::<RPC_MESSAGE>() as usize) as _,
            ) as *mut RPC_MESSAGE;
            if msg.is_null() {
                break;
            }

            status = RPCRT4_ReceiveWithAuth(
                conn,
                core::ptr::addr_of_mut!(hdr),
                msg,
                core::ptr::addr_of_mut!(auth_data),
                core::ptr::addr_of_mut!(auth_length),
            );
            if status != RPC_S_OK as RPC_STATUS {
                WARN!("receive failed with error %lx\n", status);
                free(msg as *mut core::ffi::c_void);
                break;
            }

            let ptype = (*hdr).common.ptype as ::core::ffi::c_int;
            if ptype == PKT_BIND as ::core::ffi::c_int {
                TRACE!("got bind packet\n");

                status = process_bind_packet(
                    conn,
                    core::ptr::addr_of_mut!((*hdr).bind),
                    msg,
                    auth_data,
                    auth_length,
                );
            } else if ptype == PKT_REQUEST as ::core::ffi::c_int {
                TRACE!("got request packet\n");

                packet = malloc(
                    core::mem::size_of::<RpcPacket>() as usize,
                ) as *mut RpcPacket;
                if packet.is_null() {
                    I_RpcFree((*msg).Buffer);
                    free(hdr as *mut core::ffi::c_void);
                    free(msg as *mut core::ffi::c_void);
                    free(auth_data as *mut core::ffi::c_void);
                    break 'exit;
                }
                (*packet).conn = RPCRT4_GrabConnection(conn) as *mut _RpcConnection;
                (*packet).hdr = hdr;
                (*packet).msg = msg;
                (*packet).auth_data = auth_data;
                (*packet).auth_length = auth_length;
                if QueueUserWorkItem(
                    Some(RPCRT4_worker_thread),
                    packet as PVOID,
                    WT_EXECUTELONGFUNCTION as ULONG,
                ) == 0
                {
                    ERR!(
                        "couldn't queue work item for worker thread, error was %ld\n",
                        GetLastError()
                    );
                    free(packet as *mut core::ffi::c_void);
                    status = RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
                } else {
                    continue;
                }
            } else if ptype == PKT_AUTH3 as ::core::ffi::c_int {
                TRACE!("got auth3 packet\n");

                status = process_auth3_packet(
                    conn,
                    core::ptr::addr_of_mut!((*hdr).common),
                    msg,
                    auth_data,
                    auth_length,
                );
            } else {
                FIXME!(
                    "unhandled packet type %u\n",
                    (*hdr).common.ptype as ::core::ffi::c_int
                );
            }

            I_RpcFree((*msg).Buffer);
            free(hdr as *mut core::ffi::c_void);
            free(msg as *mut core::ffi::c_void);
            free(auth_data as *mut core::ffi::c_void);

            if status != RPC_S_OK as RPC_STATUS {
                WARN!("processing packet failed with error %lu\n", status);
                break;
            }
        }
    }
    RPCRT4_ReleaseConnection(conn);
    return 0 as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_new_client(conn: *mut RpcConnection) {
    let thread: HANDLE = CreateThread(
        core::ptr::null_mut(),
        0,
        Some(RPCRT4_io_thread),
        conn as LPVOID,
        0,
        core::ptr::null_mut(),
    );
    if thread.is_null() {
        let err: DWORD = GetLastError();
        ERR!("failed to create thread, error=%08lx\n", err);
        RPCRT4_ReleaseConnection(conn);
    }
    /* we could set conn->thread, but then we'd have to make the io_thread wait
     * for that, otherwise the thread might finish, destroy the connection, and
     * free the memory we'd write to before we did, causing crashes and stuff -
     * so let's implement that later, when we really need conn->thread */

    CloseHandle(thread);
}

unsafe extern "system" fn RPCRT4_server_thread(the_arg: LPVOID) -> DWORD {
    let mut res: ::core::ffi::c_int;
    let mut count: ::core::ffi::c_uint = core::mem::zeroed();
    let mut objs: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let cps: *mut RpcServerProtseq = the_arg as *mut RpcServerProtseq;
    let mut conn: *mut RpcConnection;
    let mut set_ready_event: BOOL = (FALSE) as BOOL;

    TRACE!("(the_arg == %p)\n", the_arg);

    SetThreadDescription(
        GetCurrentThread(),
        RUSTCONV_WSTR_7F17078E9A5C.as_ptr(),
    );

    loop {
        objs = ((*(*cps).ops).get_wait_array)
            .unwrap_unchecked()(cps, objs, core::ptr::addr_of_mut!(count));

        if set_ready_event != 0 {
            /* signal to function that changed state that we are now sync'ed */
            SetEvent((*cps).server_ready_event);
            set_ready_event = (FALSE) as BOOL;
        }

        /* start waiting */
        res = ((*(*cps).ops).wait_for_new_connection)
            .unwrap_unchecked()(cps, count, objs);

        if res == -1 || (res == 0 && std_listen == 0) {
            /* cleanup */
            ((*(*cps).ops).free_wait_array)
                .unwrap_unchecked()(cps, objs);
            break;
        } else if res == 0 {
            set_ready_event = (TRUE) as BOOL;
        }
    }

    TRACE!("closing connections\n");

    EnterCriticalSection(core::ptr::addr_of_mut!((*cps).cs));
    conn = ((*cps).listeners.next as *mut u8).offset(
        -(core::mem::offset_of!(RpcConnection, protseq_entry) as isize),
    ) as *mut RpcConnection;
    while core::ptr::addr_of_mut!((*conn).protseq_entry)
        != core::ptr::addr_of_mut!((*cps).listeners)
    {
        RPCRT4_CloseConnection(conn);
        conn = ((*conn).protseq_entry.next as *mut u8).offset(
            -(core::mem::offset_of!(RpcConnection, protseq_entry) as isize),
        ) as *mut RpcConnection;
    }
    conn = ((*cps).connections.next as *mut u8).offset(
        -(core::mem::offset_of!(RpcConnection, protseq_entry) as isize),
    ) as *mut RpcConnection;
    while core::ptr::addr_of_mut!((*conn).protseq_entry)
        != core::ptr::addr_of_mut!((*cps).connections)
    {
        RPCRT4_GrabConnection(conn);
        rpcrt4_conn_close_read(conn);
        conn = ((*conn).protseq_entry.next as *mut u8).offset(
            -(core::mem::offset_of!(RpcConnection, protseq_entry) as isize),
        ) as *mut RpcConnection;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*cps).cs));

    if res == 0 && std_listen == 0 {
        SetEvent((*cps).server_ready_event);
    }

    TRACE!("waiting for active connections to close\n");

    EnterCriticalSection(core::ptr::addr_of_mut!((*cps).cs));
    while list_empty(core::ptr::addr_of_mut!((*cps).connections)) == 0 {
        conn = (list_head(core::ptr::addr_of_mut!((*cps).connections))
            as *mut u8)
            .offset(-(core::mem::offset_of!(RpcConnection, protseq_entry) as isize))
            as *mut RpcConnection;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*cps).cs));
        rpcrt4_conn_release_and_wait(conn);
        EnterCriticalSection(core::ptr::addr_of_mut!((*cps).cs));
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*cps).cs));

    TRACE!("done\n");

    return 0;
}

unsafe extern "C" fn RPCRT4_sync_with_server_thread(ps: *mut RpcServerProtseq) {
    WaitForSingleObject((*ps).mgr_mutex, INFINITE as DWORD);
    (*(*ps).ops).signal_state_changed.unwrap_unchecked()(ps);
    WaitForSingleObject((*ps).server_ready_event, INFINITE as DWORD);
    ReleaseMutex((*ps).mgr_mutex);
}

unsafe extern "C" fn RPCRT4_start_listen_protseq(
    mut ps: *mut RpcServerProtseq,
    mut auto_listen: BOOL,
) -> RPC_STATUS {
    let mut status: RPC_STATUS = RPC_S_OK as RPC_STATUS;

    EnterCriticalSection(&raw mut listen_cs);
    'done: {
        if !(*ps).server_thread.is_null() {
            break 'done;
        }

        if (*ps).mgr_mutex.is_null() {
            (*ps).mgr_mutex = CreateMutexW(
                ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                (FALSE) as BOOL,
                ::core::ptr::null::<WCHAR>(),
            );
        }
        if (*ps).server_ready_event.is_null() {
            (*ps).server_ready_event = CreateEventW(
                ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                (FALSE) as BOOL,
                (FALSE) as BOOL,
                ::core::ptr::null::<WCHAR>(),
            );
        }
        (*ps).server_thread = CreateThread(
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            0 as DWORD,
            Some(RPCRT4_server_thread),
            ps as PVOID,
            0 as DWORD,
            ::core::ptr::null_mut::<DWORD>(),
        );
        if (*ps).server_thread.is_null() {
            status = RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
        }
    }
    LeaveCriticalSection(&raw mut listen_cs);
    return status;
}

unsafe extern "C" fn RPCRT4_start_listen(auto_listen: BOOL) -> RPC_STATUS {
    let mut status: RPC_STATUS = (RPC_S_ALREADY_LISTENING) as RPC_STATUS;
    let mut cps: *mut RpcServerProtseq;

    EnterCriticalSection(core::ptr::addr_of_mut!(listen_cs));
    if auto_listen != 0 || listen_done_event.is_null() {
        status = RPC_S_OK;
        if auto_listen == 0 {
            listen_done_event = CreateEventW(
                core::ptr::null_mut(),
                (TRUE) as BOOL,
                (FALSE) as BOOL,
                core::ptr::null(),
            );
        }
        listen_count += 1;
        if listen_count == 1 {
            std_listen = (TRUE as i32);
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(listen_cs));
    if status != 0 {
        return status;
    }

    if std_listen != 0 {
        EnterCriticalSection(core::ptr::addr_of_mut!(server_cs));
        cps = (protseqs.next as *mut u8)
            .offset(-(core::mem::offset_of!(RpcServerProtseq, entry) as isize))
            as *mut RpcServerProtseq;
        while core::ptr::addr_of_mut!((*cps).entry) != core::ptr::addr_of_mut!(protseqs) {
            status = RPCRT4_start_listen_protseq(cps, (TRUE) as BOOL);
            if status != RPC_S_OK {
                break;
            }

            /* make sure server is actually listening on the interface before
             * returning */
            RPCRT4_sync_with_server_thread(cps);

            cps = ((*cps).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(RpcServerProtseq, entry) as isize))
                as *mut RpcServerProtseq;
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!(server_cs));
    }

    status
}

unsafe extern "C" fn RPCRT4_stop_listen(auto_listen: BOOL) -> RPC_STATUS {
    let mut stop_listen: BOOL = (FALSE) as BOOL;
    let mut status: RPC_STATUS = RPC_S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!(listen_cs));
    if std_listen == 0 && (auto_listen != 0 || listen_done_event.is_null()) {
        status = (RPC_S_NOT_LISTENING) as RPC_STATUS;
    } else {
        stop_listen = (listen_count != 0 && {
            listen_count -= 1;
            listen_count == 0
        }) as BOOL;
        assert!(listen_count >= 0);
        if stop_listen != 0 {
            std_listen = (FALSE as i32);
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(listen_cs));

    if status != 0 {
        return status;
    }

    if stop_listen != 0 {
        let mut cps: *mut RpcServerProtseq = core::ptr::null_mut::<RpcServerProtseq>();
        EnterCriticalSection(core::ptr::addr_of_mut!(server_cs));
        cps = (protseqs.next as *mut u8).offset(
            -(core::mem::offset_of!(RpcServerProtseq, entry) as isize),
        ) as *mut RpcServerProtseq;
        while core::ptr::addr_of_mut!((*cps).entry) != core::ptr::addr_of_mut!(protseqs) {
            RPCRT4_sync_with_server_thread(cps);
            cps = ((*cps).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(RpcServerProtseq, entry) as isize),
            ) as *mut RpcServerProtseq;
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!(server_cs));
    }

    if auto_listen == 0 {
        EnterCriticalSection(core::ptr::addr_of_mut!(listen_cs));
        SetEvent(listen_done_event);
        LeaveCriticalSection(core::ptr::addr_of_mut!(listen_cs));
    }
    return RPC_S_OK;
}

unsafe extern "C" fn RPCRT4_protseq_is_endpoint_registered(
    mut protseq: *mut RpcServerProtseq,
    mut endpoint: *const ::core::ffi::c_char,
) -> BOOL {
    let mut conn: *mut RpcConnection = ::core::ptr::null_mut::<RpcConnection>();
    let mut registered: BOOL = (FALSE) as BOOL;
    EnterCriticalSection(&raw mut (*protseq).cs);
    conn = ((*protseq).listeners.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(RpcConnection, protseq_entry) as isize),
    ) as *mut RpcConnection;
    while &raw mut (*conn).protseq_entry != &raw mut (*protseq).listeners {
        if endpoint.is_null()
            || strcmp(endpoint, (*conn).Endpoint as *const ::core::ffi::c_char) == 0
        {
            registered = (TRUE) as BOOL;
            break;
        }
        conn = (((*conn).protseq_entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(RpcConnection, protseq_entry) as isize),
        )) as *mut RpcConnection;
    }
    LeaveCriticalSection(&raw mut (*protseq).cs);
    return registered;
}

unsafe extern "C" fn RPCRT4_use_protseq(ps: *mut RpcServerProtseq, endpoint: *const i8) -> RPC_STATUS {
    let mut status: RPC_STATUS;

    EnterCriticalSection(core::ptr::addr_of_mut!((*ps).cs));

    if RPCRT4_protseq_is_endpoint_registered(ps, endpoint) != 0 {
        status = RPC_S_OK as RPC_STATUS;
    } else {
        status = (*(*ps).ops)
            .open_endpoint
            .unwrap_unchecked()(ps, endpoint);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*ps).cs));

    if status != RPC_S_OK as RPC_STATUS {
        return status;
    }

    if std_listen != 0 {
        status = RPCRT4_start_listen_protseq(ps, FALSE as i32);
        if status == RPC_S_OK as RPC_STATUS {
            RPCRT4_sync_with_server_thread(ps);
        }
    }

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerInqBindings(BindingVector: *mut *mut RPC_BINDING_VECTOR) -> RPC_STATUS {
    let mut status: RPC_STATUS;
    let mut count: DWORD;
    let mut ps: *mut RpcServerProtseq;
    let mut conn: *mut RpcConnection;

    if !BindingVector.is_null() {
        TRACE!("(*BindingVector == ^%p)\n", *BindingVector);
    } else {
        ERR!("(BindingVector == NULL!!?)\n");
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(server_cs));
    /* count connections */
    count = 0;
    ps = (protseqs.next as *mut u8).sub(core::mem::offset_of!(RpcServerProtseq, entry)) as *mut RpcServerProtseq;
    while core::ptr::addr_of_mut!((*ps).entry) != core::ptr::addr_of_mut!(protseqs) {
        EnterCriticalSection(core::ptr::addr_of_mut!((*ps).cs));
        conn = ((*ps).listeners.next as *mut u8).sub(core::mem::offset_of!(RpcConnection, protseq_entry)) as *mut RpcConnection;
        while core::ptr::addr_of_mut!((*conn).protseq_entry) != core::ptr::addr_of_mut!((*ps).listeners) {
            count = count.wrapping_add(1);
            conn = ((*conn).protseq_entry.next as *mut u8).sub(core::mem::offset_of!(RpcConnection, protseq_entry)) as *mut RpcConnection;
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*ps).cs));
        ps = ((*ps).entry.next as *mut u8).sub(core::mem::offset_of!(RpcServerProtseq, entry)) as *mut RpcServerProtseq;
    }

    if count != 0 {
        /* export bindings */
        *BindingVector = malloc(
            (core::mem::size_of::<RPC_BINDING_VECTOR>() as DWORD).wrapping_add(
                (core::mem::size_of::<RPC_BINDING_HANDLE>() as DWORD)
                    .wrapping_mul(count.wrapping_sub(1)),
            ) as size_t,
        ) as *mut RPC_BINDING_VECTOR;
        (**BindingVector).Count = count as ULONG;
        count = 0;
        ps = (protseqs.next as *mut u8).sub(core::mem::offset_of!(RpcServerProtseq, entry)) as *mut RpcServerProtseq;
        while core::ptr::addr_of_mut!((*ps).entry) != core::ptr::addr_of_mut!(protseqs) {
            EnterCriticalSection(core::ptr::addr_of_mut!((*ps).cs));
            conn = ((*ps).listeners.next as *mut u8).sub(core::mem::offset_of!(RpcConnection, protseq_entry)) as *mut RpcConnection;
            while core::ptr::addr_of_mut!((*conn).protseq_entry) != core::ptr::addr_of_mut!((*ps).listeners) {
                RPCRT4_MakeBinding(
                    (core::ptr::addr_of_mut!((**BindingVector).BindingH) as *mut RPC_BINDING_HANDLE)
                        .offset(count as isize) as *mut RPC_BINDING_HANDLE
                        as *mut *mut RpcBinding,
                    conn,
                );
                count = count.wrapping_add(1);
                conn = ((*conn).protseq_entry.next as *mut u8).sub(core::mem::offset_of!(RpcConnection, protseq_entry)) as *mut RpcConnection;
            }
            LeaveCriticalSection(core::ptr::addr_of_mut!((*ps).cs));
            ps = ((*ps).entry.next as *mut u8).sub(core::mem::offset_of!(RpcServerProtseq, entry)) as *mut RpcServerProtseq;
        }
        status = RPC_S_OK as RPC_STATUS;
    } else {
        *BindingVector = core::ptr::null_mut::<RPC_BINDING_VECTOR>();
        status = (RPC_S_NO_BINDINGS) as RPC_STATUS;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(server_cs));
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerUseProtseqEpA(
    Protseq: RPC_CSTR,
    MaxCalls: UINT,
    Endpoint: RPC_CSTR,
    SecurityDescriptor: LPVOID,
) -> RPC_STATUS {
    let mut policy: RPC_POLICY = core::mem::zeroed();

    /* This should provide the default behaviour */
    policy.Length = core::mem::size_of::<RPC_POLICY>() as _;
    policy.EndpointFlags = 0;
    policy.NICFlags = 0;

    return RpcServerUseProtseqEpExA(
        Protseq,
        MaxCalls,
        Endpoint,
        SecurityDescriptor,
        core::ptr::addr_of_mut!(policy),
    );
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerUseProtseqEpW(
    Protseq: RPC_WSTR,
    MaxCalls: UINT,
    Endpoint: RPC_WSTR,
    SecurityDescriptor: LPVOID,
) -> RPC_STATUS {
    let mut policy: RPC_POLICY = core::mem::zeroed();

    /* This should provide the default behaviour */
    policy.Length = core::mem::size_of::<RPC_POLICY>() as _;
    policy.EndpointFlags = 0;
    policy.NICFlags = 0;

    return RpcServerUseProtseqEpExW(
        Protseq,
        MaxCalls,
        Endpoint,
        SecurityDescriptor,
        core::ptr::addr_of_mut!(policy),
    );
}

unsafe extern "C" fn alloc_serverprotoseq(MaxCalls: UINT, Protseq: *const ::core::ffi::c_char, ps: *mut *mut RpcServerProtseq) -> RPC_STATUS {
    let ops: *const protseq_ops = rpcrt4_get_protseq_ops(Protseq);

    if ops.is_null() {
        return RPC_S_PROTSEQ_NOT_SUPPORTED as RPC_STATUS;
    }

    *ps = ((*ops).alloc.unwrap_unchecked())();
    if (*ps).is_null() {
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }
    (**ps).MaxCalls = MaxCalls;
    (**ps).Protseq = strdup(Protseq) as LPSTR;
    (**ps).ops = ops;
    list_init(&raw mut (**ps).listeners);
    list_init(&raw mut (**ps).connections);
    InitializeCriticalSectionEx(
        &raw mut (**ps).cs,
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(**ps).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), "\0").as_ptr() as DWORD_PTR;

    list_add_head(&raw mut protseqs, &raw mut (**ps).entry);

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn destroy_serverprotoseq(ps: *mut RpcServerProtseq) {
    free((*ps).Protseq as *mut core::ffi::c_void);
    (*(*ps).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*ps).cs));
    CloseHandle((*ps).mgr_mutex);
    CloseHandle((*ps).server_ready_event);
    list_remove(core::ptr::addr_of_mut!((*ps).entry));
    free(ps as *mut core::ffi::c_void);
}

unsafe extern "C" fn RPCRT4_get_or_create_serverprotseq(
    mut MaxCalls: UINT,
    mut Protseq: *const ::core::ffi::c_char,
    mut ps: *mut *mut RpcServerProtseq,
) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    let mut cps: *mut RpcServerProtseq = core::ptr::null_mut::<RpcServerProtseq>();
    EnterCriticalSection(core::ptr::addr_of_mut!(server_cs));
    cps = ((*core::ptr::addr_of_mut!(protseqs)).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(RpcServerProtseq, entry) as isize),
    ) as *mut RpcServerProtseq;
    while core::ptr::addr_of_mut!((*cps).entry) != core::ptr::addr_of_mut!(protseqs) {
        if strcmp((*cps).Protseq as *const ::core::ffi::c_char, Protseq) == 0 {
            WINE_TRACE!("found existing protseq object for %s\n", Protseq);
            *ps = cps;
            LeaveCriticalSection(core::ptr::addr_of_mut!(server_cs));
            return S_OK;
        }
        cps = ((*cps).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(RpcServerProtseq, entry) as isize),
        ) as *mut RpcServerProtseq;
    }
    status = alloc_serverprotoseq(MaxCalls, Protseq, ps);
    LeaveCriticalSection(core::ptr::addr_of_mut!(server_cs));
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerUseProtseqEpExA(
    Protseq: RPC_CSTR,
    MaxCalls: UINT,
    Endpoint: RPC_CSTR,
    SecurityDescriptor: LPVOID,
    lpPolicy: PRPC_POLICY,
) -> RPC_STATUS {
    let mut ps: *mut RpcServerProtseq = core::ptr::null_mut::<RpcServerProtseq>();
    let mut status: RPC_STATUS = 0;
    WINE_TRACE!("(%s,%u,%s,%p,{%u,%lu,%lu})\n", debugstr_a(Protseq as *const i8), MaxCalls, debugstr_a(Endpoint as *const i8), SecurityDescriptor, (*lpPolicy).Length, (*lpPolicy).EndpointFlags, (*lpPolicy).NICFlags);

    status = RPCRT4_get_or_create_serverprotseq(MaxCalls, Protseq as *const i8, core::ptr::addr_of_mut!(ps));
    if status != RPC_S_OK {
        return status;
    }

    return RPCRT4_use_protseq(ps, Endpoint as *const i8);
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerUseProtseqEpExW(
    mut Protseq: RPC_WSTR,
    mut MaxCalls: UINT,
    mut Endpoint: RPC_WSTR,
    mut SecurityDescriptor: LPVOID,
    mut lpPolicy: PRPC_POLICY,
) -> RPC_STATUS {
    let mut ps: *mut RpcServerProtseq = ::core::ptr::null_mut::<RpcServerProtseq>();
    let mut status: RPC_STATUS = 0;
    let mut ProtseqA: LPSTR = ::core::ptr::null_mut::<CHAR>();
    let mut EndpointA: LPSTR = ::core::ptr::null_mut::<CHAR>();
    WINE_TRACE!("(%s,%u,%s,%p,{%u,%lu,%lu})\n", debugstr_w(Protseq as *const WCHAR), MaxCalls, debugstr_w(Endpoint as *const WCHAR), SecurityDescriptor, (*lpPolicy).Length, (*lpPolicy).EndpointFlags, (*lpPolicy).NICFlags);
    ProtseqA = RPCRT4_strdupWtoA(Protseq as LPCWSTR);
    status = RPCRT4_get_or_create_serverprotseq(
        MaxCalls,
        ProtseqA as *const ::core::ffi::c_char,
        &raw mut ps,
    );
    free(ProtseqA as *mut ::core::ffi::c_void);
    if status != RPC_S_OK {
        return status;
    }
    EndpointA = RPCRT4_strdupWtoA(Endpoint as LPCWSTR);
    status = RPCRT4_use_protseq(ps, EndpointA as *const ::core::ffi::c_char);
    free(EndpointA as *mut ::core::ffi::c_void);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerUseProtseqA(
    Protseq: RPC_CSTR,
    MaxCalls: UINT,
    SecurityDescriptor: *mut core::ffi::c_void,
) -> RPC_STATUS {
    let mut status: RPC_STATUS;
    let mut ps: *mut RpcServerProtseq = core::ptr::null_mut();

    status = RPCRT4_get_or_create_serverprotseq(
        MaxCalls,
        Protseq as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(ps),
    );
    if status != RPC_S_OK {
        return status;
    }

    return RPCRT4_use_protseq(ps, core::ptr::null());
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerUseProtseqW(Protseq: RPC_WSTR, MaxCalls: UINT, SecurityDescriptor: LPVOID) -> RPC_STATUS {
    let mut status: RPC_STATUS;
    let mut ps: *mut RpcServerProtseq = core::ptr::null_mut();
    let mut ProtseqA: LPSTR;

    ProtseqA = RPCRT4_strdupWtoA(Protseq as LPCWSTR);
    status = RPCRT4_get_or_create_serverprotseq(MaxCalls, ProtseqA as *const core::ffi::c_char, core::ptr::addr_of_mut!(ps));
    free(ProtseqA as *mut core::ffi::c_void);
    if status != RPC_S_OK {
        return status;
    }

    return RPCRT4_use_protseq(ps, core::ptr::null());
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_destroy_all_protseqs() {
    let mut cps: *mut RpcServerProtseq = ::core::ptr::null_mut::<RpcServerProtseq>();
    let mut cursor2: *mut RpcServerProtseq = ::core::ptr::null_mut::<RpcServerProtseq>();

    if listen_count != 0 {
        std_listen = (FALSE as i32);
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(server_cs));
    cps = (core::ptr::addr_of_mut!(protseqs).read().next as *mut u8)
        .offset(-(core::mem::offset_of!(RpcServerProtseq, entry) as isize))
        as *mut RpcServerProtseq;
    cursor2 = (((*cps).entry.next) as *mut u8)
        .offset(-(core::mem::offset_of!(RpcServerProtseq, entry) as isize))
        as *mut RpcServerProtseq;
    while core::ptr::addr_of_mut!((*cps).entry) != core::ptr::addr_of_mut!(protseqs) {
        if listen_count != 0 {
            RPCRT4_sync_with_server_thread(cps);
        }
        destroy_serverprotoseq(cps);
        cps = cursor2;
        cursor2 = (((*cps).entry.next) as *mut u8)
            .offset(-(core::mem::offset_of!(RpcServerProtseq, entry) as isize))
            as *mut RpcServerProtseq;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(server_cs));
    DeleteCriticalSection(core::ptr::addr_of_mut!(server_cs));
    DeleteCriticalSection(core::ptr::addr_of_mut!(listen_cs));
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerRegisterIf(IfSpec: RPC_IF_HANDLE, MgrTypeUuid: *mut UUID, MgrEpv: *mut RPC_MGR_EPV) -> RPC_STATUS {
    return RpcServerRegisterIf3(IfSpec, MgrTypeUuid, MgrEpv, 0 as UINT, RPC_C_LISTEN_MAX_CALLS_DEFAULT as UINT, ((1 as u32).wrapping_neg() as UINT), None, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerRegisterIfEx(
    IfSpec: RPC_IF_HANDLE,
    MgrTypeUuid: *mut UUID,
    MgrEpv: *mut RPC_MGR_EPV,
    Flags: UINT,
    MaxCalls: UINT,
    // C's `RPC_IF_CALLBACK_FN*` is the function pointer itself (the typedef is a function
    // type); the Rust alias is already `Option<fn>`, so it is passed, never dereferenced.
    IfCallbackFn: RPC_IF_CALLBACK_FN,
) -> RPC_STATUS {
    return RpcServerRegisterIf3(
        IfSpec,
        MgrTypeUuid,
        MgrEpv,
        Flags,
        MaxCalls,
        (-(1 as i32)) as UINT,
        IfCallbackFn,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerRegisterIf2(
    IfSpec: RPC_IF_HANDLE,
    MgrTypeUuid: *mut UUID,
    MgrEpv: *mut RPC_MGR_EPV,
    Flags: UINT,
    MaxCalls: UINT,
    MaxRpcSize: UINT,
    // C's `RPC_IF_CALLBACK_FN*` is the function pointer itself (the typedef is a function
    // type); the Rust alias is already `Option<fn>`, so it is passed, never dereferenced.
    IfCallbackFn: RPC_IF_CALLBACK_FN,
) -> RPC_STATUS {
    RpcServerRegisterIf3(IfSpec, MgrTypeUuid, MgrEpv, Flags, MaxCalls, MaxRpcSize, IfCallbackFn, core::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerRegisterIf3(
    IfSpec: RPC_IF_HANDLE,
    MgrTypeUuid: *mut UUID,
    MgrEpv: *mut RPC_MGR_EPV,
    Flags: UINT,
    MaxCalls: UINT,
    MaxRpcSize: UINT,
    IfCallbackFn: RPC_IF_CALLBACK_FN,
    SecurityDescriptor: *mut ::core::ffi::c_void,
) -> RPC_STATUS {
    let mut If: PRPC_SERVER_INTERFACE = IfSpec as PRPC_SERVER_INTERFACE;
    let mut sif: *mut RpcServerInterface = core::ptr::null_mut();
    let mut i: UINT = 0;

    if !SecurityDescriptor.is_null() {
        FIXME!("Unsupported SecurityDescriptor argument.\n");
    }

    if !(*If).DispatchTable.is_null() {
        i = 0;
        while i < (*(*If).DispatchTable).DispatchTableCount {
            i = i.wrapping_add(1);
        }
    }

    sif = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<RpcServerInterface>() as size_t) as _,
    ) as *mut RpcServerInterface;
    (*sif).If = If as *mut RPC_SERVER_INTERFACE;
    if !MgrTypeUuid.is_null() {
        (*sif).MgrTypeUuid = *MgrTypeUuid;
        (*sif).MgrEpv = (MgrEpv).cast();
    } else {
        memset(
            (core::ptr::addr_of_mut!((*sif).MgrTypeUuid) as *mut LPVOID).cast(),
            0,
            core::mem::size_of::<UUID>() as size_t,
        );
        (*sif).MgrEpv = (*If).DefaultManagerEpv;
    }
    (*sif).Flags = Flags;
    (*sif).MaxCalls = MaxCalls;
    (*sif).MaxRpcSize = MaxRpcSize;
    (*sif).IfCallbackFn = IfCallbackFn;

    EnterCriticalSection(core::ptr::addr_of_mut!(server_cs));
    list_add_head(
        core::ptr::addr_of_mut!(server_interfaces),
        core::ptr::addr_of_mut!((*sif).entry),
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!(server_cs));

    if ((*sif).Flags & RPC_IF_AUTOLISTEN as UINT) != 0 {
        RPCRT4_start_listen((TRUE) as BOOL);
    }

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerUnregisterIf(
    mut IfSpec: RPC_IF_HANDLE,
    mut MgrTypeUuid: *mut UUID,
    mut WaitForCallsToComplete: UINT,
) -> RPC_STATUS {
    let mut If: PRPC_SERVER_INTERFACE = IfSpec as PRPC_SERVER_INTERFACE;
    let mut event: HANDLE = core::ptr::null_mut();
    let mut found: BOOL = (FALSE) as BOOL;
    let mut completed: BOOL = (TRUE) as BOOL;
    let mut cif: *mut RpcServerInterface = core::ptr::null_mut();
    let mut status: RPC_STATUS = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(server_cs));
    cif = ((*core::ptr::addr_of_mut!(server_interfaces)).next as *mut u8).offset(
        -(core::mem::offset_of!(RpcServerInterface, entry) as isize),
    ) as *mut RpcServerInterface;
    while core::ptr::addr_of_mut!((*cif).entry) != core::ptr::addr_of_mut!(server_interfaces) {
        if ((IfSpec.is_null() && ((*cif).Flags & RPC_IF_AUTOLISTEN as UINT) == 0)
            || (!IfSpec.is_null()
                && memcmp(
                    core::ptr::addr_of_mut!((*If).InterfaceId) as *const core::ffi::c_void,
                    core::ptr::addr_of_mut!((*(*cif).If).InterfaceId) as *const core::ffi::c_void,
                    core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as size_t,
                ) == 0))
            && UuidEqual(
                MgrTypeUuid,
                core::ptr::addr_of_mut!((*cif).MgrTypeUuid),
                core::ptr::addr_of_mut!(status),
            ) != 0
        {
            list_remove(core::ptr::addr_of_mut!((*cif).entry));
            if (*cif).CurrentCalls != 0 {
                completed = (FALSE) as BOOL;
                (*cif).Delete = (TRUE as i32);
                if WaitForCallsToComplete != 0 {
                    event = CreateEventW(
                        core::ptr::null_mut(),
                        (FALSE) as BOOL,
                        (FALSE) as BOOL,
                        core::ptr::null::<WCHAR>(),
                    );
                    (*cif).CallsCompletedEvent = event;
                }
            }
            found = (TRUE) as BOOL;
            break;
        } else {
            cif = ((*cif).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(RpcServerInterface, entry) as isize),
            ) as *mut RpcServerInterface;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(server_cs));

    if found == 0 {
        ERR!(
            "not found for object %s\n",
            debugstr_guid(MgrTypeUuid)
        );
        return RPC_S_UNKNOWN_IF as RPC_STATUS;
    }

    if completed != 0 {
        free(cif as *mut core::ffi::c_void);
    } else if !event.is_null() {
        WaitForSingleObject(event, INFINITE as DWORD);
        CloseHandle(event);
    }

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerUnregisterIfEx(
    IfSpec: RPC_IF_HANDLE,
    MgrTypeUuid: *mut UUID,
    RundownContextHandles: i32,
) -> RPC_STATUS {
    // FIXME("(IfSpec == (RPC_IF_HANDLE)^%p, MgrTypeUuid == %s, RundownContextHandles == %d): stub\n", IfSpec, debugstr_guid(MgrTypeUuid), RundownContextHandles);
    RPC_S_OK
}

#[no_mangle]
pub unsafe extern "system" fn RpcObjectSetType(mut ObjUuid: *mut UUID, mut TypeUuid: *mut UUID) -> RPC_STATUS {
    let mut map: *mut RpcObjTypeMap = RpcObjTypeMaps;
    let mut prev: *mut RpcObjTypeMap = core::ptr::null_mut();
    let mut dummy: RPC_STATUS = 0;
    TRACE!(
        "(ObjUUID == %s, TypeUuid == %s).\n",
        debugstr_guid(ObjUuid),
        debugstr_guid(TypeUuid)
    );
    if ObjUuid.is_null() || UuidIsNil(ObjUuid, core::ptr::addr_of_mut!(dummy)) != 0 {
        /* nil uuid cannot be remapped */
        return (RPC_S_INVALID_OBJECT) as RPC_STATUS;
    }

    /* find the mapping for this object if there is one ... */
    while !map.is_null() {
        if UuidCompare(
            ObjUuid,
            core::ptr::addr_of_mut!((*map).Object),
            core::ptr::addr_of_mut!(dummy),
        ) == 0
        {
            break;
        }
        prev = map;
        map = (*map).next as *mut RpcObjTypeMap;
    }
    if TypeUuid.is_null()
        || UuidIsNil(TypeUuid, core::ptr::addr_of_mut!(dummy)) != 0
    {
        /* ... and drop it from the list */
        if !map.is_null() {
            if !prev.is_null() {
                (*prev).next = (*map).next;
            } else {
                RpcObjTypeMaps = (*map).next as *mut RpcObjTypeMap;
            }
            free(map as *mut core::ffi::c_void);
        }
    } else {
        /* ... , fail if we found it ... */
        if !map.is_null() {
            return (RPC_S_ALREADY_REGISTERED) as RPC_STATUS;
        }
        /* ... otherwise create a new one and add it in. */
        map = malloc(core::mem::size_of::<RpcObjTypeMap>()) as *mut RpcObjTypeMap;
        (*map).Object = *ObjUuid;
        (*map).Type = *TypeUuid;
        (*map).next = core::ptr::null_mut();
        if !prev.is_null() {
            (*prev).next = map; /* prev is the last map in the linklist */
        } else {
            RpcObjTypeMaps = map;
        }
    }

    return RPC_S_OK;
}

unsafe extern "C" fn find_security_package(
    auth_type: ULONG,
    packages_buf: *mut *mut SecPkgInfoW,
    ret: *mut *mut SecPkgInfoW,
) -> RPC_STATUS {
    let mut sec_status: SECURITY_STATUS = 0;
    let mut packages: *mut SecPkgInfoW = core::ptr::null_mut();
    let mut package_count: ULONG = 0;
    let mut i: ULONG = 0;

    sec_status = EnumerateSecurityPackagesW(
        core::ptr::addr_of_mut!(package_count),
        core::ptr::addr_of_mut!(packages),
    );
    if sec_status != SEC_E_OK {
        ERR!(
            "EnumerateSecurityPackagesW failed with error 0x%08lx\n",
            sec_status
        );
        return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
    }

    i = 0;
    while i < package_count {
        if (*packages.offset(i as isize)).wRPCID as ULONG == auth_type {
            break;
        }
        i = i.wrapping_add(1);
    }

    if i == package_count {
        WARN!("unsupported AuthnSvc %lu\n", auth_type);
        FreeContextBuffer(packages as PVOID);
        return (RPC_S_UNKNOWN_AUTHN_SERVICE) as RPC_STATUS;
    }

    TRACE!(
        "found package %s for service %lu\n",
        debugstr_w((*packages.offset(i as isize)).Name),
        auth_type
    );

    *packages_buf = packages;
    *ret = packages.offset(i as isize);
    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ServerGetRegisteredAuthInfo(
    mut auth_type: USHORT,
    mut cred: *mut CredHandle,
    mut exp: *mut TimeStamp,
    mut max_token: *mut ULONG,
) -> RPC_STATUS {
    let mut status: RPC_STATUS = (RPC_S_UNKNOWN_AUTHN_SERVICE) as RPC_STATUS;
    let mut auth_info: *mut rpc_server_registered_auth_info = core::ptr::null_mut();
    let mut sec_status: SECURITY_STATUS = 0;
    EnterCriticalSection(core::ptr::addr_of_mut!(server_auth_info_cs));
    auth_info = (server_registered_auth_info.next as *mut u8).sub(
        core::mem::offset_of!(rpc_server_registered_auth_info, entry),
    ) as *mut rpc_server_registered_auth_info;
    while core::ptr::addr_of_mut!((*auth_info).entry) != core::ptr::addr_of_mut!(server_registered_auth_info) {
        if (*auth_info).auth_type == auth_type {
            sec_status = AcquireCredentialsHandleW(
                (*auth_info).principal as *mut SEC_WCHAR,
                (*auth_info).package_name as *mut SEC_WCHAR,
                SECPKG_CRED_INBOUND,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                None,
                core::ptr::null_mut(),
                cred as PCredHandle,
                exp as PTimeStamp,
            );
            if sec_status != SEC_E_OK {
                status = (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
                break;
            } else {
                *max_token = (*auth_info).max_token;
                status = RPC_S_OK;
                break;
            }
        } else {
            auth_info = ((*auth_info).entry.next as *mut u8).sub(
                core::mem::offset_of!(rpc_server_registered_auth_info, entry),
            ) as *mut rpc_server_registered_auth_info;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(server_auth_info_cs));
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ServerFreeAllRegisteredAuthInfo() {
    let mut auth_info: *mut rpc_server_registered_auth_info =
        core::ptr::null_mut::<rpc_server_registered_auth_info>();
    let mut cursor2: *mut rpc_server_registered_auth_info =
        core::ptr::null_mut::<rpc_server_registered_auth_info>();
    EnterCriticalSection(core::ptr::addr_of_mut!(server_auth_info_cs));
    auth_info = ((*core::ptr::addr_of_mut!(server_registered_auth_info)).next as *mut u8).offset(
        -(core::mem::offset_of!(rpc_server_registered_auth_info, entry) as isize),
    ) as *mut rpc_server_registered_auth_info;
    cursor2 = (((*auth_info).entry.next) as *mut u8).offset(
        -(core::mem::offset_of!(rpc_server_registered_auth_info, entry) as isize),
    ) as *mut rpc_server_registered_auth_info;
    while (core::ptr::addr_of_mut!((*auth_info).entry) as *mut u8)
        != (core::ptr::addr_of_mut!(server_registered_auth_info) as *mut u8)
    {
        free((*auth_info).package_name as *mut core::ffi::c_void);
        free((*auth_info).principal as *mut core::ffi::c_void);
        free(auth_info as *mut core::ffi::c_void);
        auth_info = cursor2;
        cursor2 = (((*auth_info).entry.next) as *mut u8).offset(
            -(core::mem::offset_of!(rpc_server_registered_auth_info, entry) as isize),
        ) as *mut rpc_server_registered_auth_info;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(server_auth_info_cs));
    DeleteCriticalSection(core::ptr::addr_of_mut!(server_auth_info_cs));
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerRegisterAuthInfoA(
    ServerPrincName: RPC_CSTR,
    AuthnSvc: ULONG,
    GetKeyFn: RPC_AUTH_KEY_RETRIEVAL_FN,
    Arg: LPVOID,
) -> RPC_STATUS {
    let mut principal_name: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut status: RPC_STATUS = 0;
    WINE_TRACE!("(%s,%lu,%p,%p)\n", ServerPrincName, AuthnSvc, GetKeyFn, Arg);
    if !ServerPrincName.is_null() && {
        principal_name = RPCRT4_strdupAtoW(ServerPrincName as LPCSTR) as *mut WCHAR;
        principal_name.is_null()
    } {
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }
    status = RpcServerRegisterAuthInfoW(principal_name as RPC_WSTR, AuthnSvc, GetKeyFn, Arg);
    free(principal_name as *mut ::core::ffi::c_void);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerRegisterAuthInfoW(
    mut ServerPrincName: RPC_WSTR,
    mut AuthnSvc: ULONG,
    mut GetKeyFn: RPC_AUTH_KEY_RETRIEVAL_FN,
    mut Arg: LPVOID,
) -> RPC_STATUS {
    let mut auth_info: *mut rpc_server_registered_auth_info =
        core::ptr::null_mut::<rpc_server_registered_auth_info>();
    let mut packages: *mut SecPkgInfoW = core::ptr::null_mut::<SecPkgInfoW>();
    let mut package: *mut SecPkgInfoW = core::ptr::null_mut::<SecPkgInfoW>();
    let mut package_name: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut max_token: ULONG = 0;
    let mut status: RPC_STATUS = 0;

    TRACE!(
        "(%s,%lu,%p,%p)\n",
        debugstr_w(ServerPrincName as *const WCHAR),
        AuthnSvc,
        GetKeyFn,
        Arg
    );

    status = find_security_package(AuthnSvc, &raw mut packages, &raw mut package);
    if status != RPC_S_OK {
        return status;
    }

    package_name = wcsdup((*package).Name as *const WCHAR) as *mut WCHAR;
    max_token = (*package).cbMaxToken;
    FreeContextBuffer(packages as PVOID);
    if package_name.is_null() {
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }

    auth_info = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<rpc_server_registered_auth_info>() as size_t) as _,
    ) as *mut rpc_server_registered_auth_info;
    if auth_info.is_null() {
        free(package_name as *mut core::ffi::c_void);
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }

    if !ServerPrincName.is_null() && {
        (*auth_info).principal = wcsdup(ServerPrincName as *const WCHAR) as *mut WCHAR;
        (*auth_info).principal.is_null()
    } {
        free(package_name as *mut core::ffi::c_void);
        free(auth_info as *mut core::ffi::c_void);
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }

    (*auth_info).auth_type = AuthnSvc as USHORT;
    (*auth_info).package_name = package_name;
    (*auth_info).max_token = max_token;

    EnterCriticalSection(&raw mut server_auth_info_cs);
    list_add_tail(
        &raw mut server_registered_auth_info,
        &raw mut (*auth_info).entry,
    );
    LeaveCriticalSection(&raw mut server_auth_info_cs);

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerInqDefaultPrincNameA(AuthnSvc: ULONG, PrincName: *mut RPC_CSTR) -> RPC_STATUS {
    let mut ret: RPC_STATUS;
    let mut principalW: RPC_WSTR = core::ptr::null_mut();

    ret = RpcServerInqDefaultPrincNameW(AuthnSvc, core::ptr::addr_of_mut!(principalW));
    if ret == RPC_S_OK {
        *PrincName = RPCRT4_strdupWtoA(principalW as *const u16) as RPC_CSTR;
        if (*PrincName).is_null() {
            return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
        }
        RpcStringFreeW(core::ptr::addr_of_mut!(principalW));
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerInqDefaultPrincNameW(AuthnSvc: ULONG, PrincName: *mut RPC_WSTR) -> RPC_STATUS {
    let mut len: ULONG = 0;

    if AuthnSvc != RPC_C_AUTHN_WINNT {
        return (RPC_S_UNKNOWN_AUTHN_SERVICE) as RPC_STATUS;
    }

    GetUserNameExW(NameSamCompatible, core::ptr::null_mut(), &raw mut len);
    if GetLastError() != ERROR_MORE_DATA {
        return (RPC_S_INTERNAL_ERROR) as RPC_STATUS;
    }

    *PrincName = malloc(len.wrapping_mul(core::mem::size_of::<WCHAR>() as ULONG) as size_t) as RPC_WSTR;
    if (*PrincName).is_null() {
        return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
    }

    GetUserNameExW(NameSamCompatible, *PrincName, &raw mut len);
    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerListen(MinimumCallThreads: UINT, MaxCalls: UINT, DontWait: UINT) -> RPC_STATUS {
    let mut status: RPC_STATUS = RPC_S_OK;
    if list_empty(core::ptr::addr_of_mut!(protseqs)) != 0 {
        return (RPC_S_NO_PROTSEQS_REGISTERED) as RPC_STATUS;
    }
    status = RPCRT4_start_listen((FALSE) as BOOL);
    if DontWait != 0 || status != RPC_S_OK {
        return status;
    }
    return RpcMgmtWaitServerListen();
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtWaitServerListen() -> RPC_STATUS {
    let mut protseq: *mut RpcServerProtseq = core::ptr::null_mut();
    let mut event: HANDLE = core::ptr::null_mut();
    let mut wait_thread: HANDLE = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(listen_cs));
    event = listen_done_event;
    LeaveCriticalSection(core::ptr::addr_of_mut!(listen_cs));

    if event.is_null() {
        return (RPC_S_NOT_LISTENING) as RPC_STATUS;
    }

    WaitForSingleObject(event, INFINITE);

    EnterCriticalSection(core::ptr::addr_of_mut!(listen_cs));
    /* wait for server threads to finish */
    while 1 != 0 {
        if listen_count != 0 {
            break;
        }

        wait_thread = core::ptr::null_mut();
        EnterCriticalSection(core::ptr::addr_of_mut!(server_cs));
        protseq = (protseqs.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(RpcServerProtseq, entry) as isize),
        ) as *mut RpcServerProtseq;
        while core::ptr::addr_of_mut!((*protseq).entry) != core::ptr::addr_of_mut!(protseqs) {
            wait_thread = (*protseq).server_thread;
            if !wait_thread.is_null() {
                (*protseq).server_thread = core::ptr::null_mut();
                break;
            } else {
                protseq = ((*protseq).entry.next as *mut core::ffi::c_char).offset(
                    -(core::mem::offset_of!(RpcServerProtseq, entry) as isize),
                ) as *mut RpcServerProtseq;
            }
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!(server_cs));
        if wait_thread.is_null() {
            break;
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!(listen_cs));
        WaitForSingleObject(wait_thread, INFINITE);
        CloseHandle(wait_thread);
        EnterCriticalSection(core::ptr::addr_of_mut!(listen_cs));
    }
    if listen_done_event == event {
        listen_done_event = core::ptr::null_mut();
        CloseHandle(event);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(listen_cs));
    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtStopServerListening(Binding: RPC_BINDING_HANDLE) -> RPC_STATUS {
    if !Binding.is_null() {
        return (RPC_S_WRONG_KIND_OF_BINDING) as RPC_STATUS;
    }

    return RPCRT4_stop_listen((FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtEnableIdleCleanup() -> RPC_STATUS {
    // FIXME("(): stub\n");
    RPC_S_OK
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcServerStartListening(hWnd: HWND) -> RPC_STATUS {
    // FIXME( "(%p): stub\n", hWnd );
    RPC_S_OK
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcServerStopListening() -> RPC_STATUS {
    // FIXME( "(): stub\n" );
    RPC_S_OK
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcWindowProc(
    hWnd: *mut core::ffi::c_void,
    Message: UINT,
    wParam: UINT,
    lParam: ULONG,
) -> UINT {
    // FIXME( "(%p,%08x,%08x,%08lx): stub\n", hWnd, Message, wParam, lParam );
    0
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtInqIfIds(
    Binding: RPC_BINDING_HANDLE,
    IfIdVector: *mut *mut RPC_IF_ID_VECTOR,
) -> RPC_STATUS {
    // FIXME("(%p,%p): stub\n", Binding, IfIdVector);
    (RPC_S_INVALID_BINDING as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtInqStats(Binding: RPC_BINDING_HANDLE, Statistics: *mut *mut RPC_STATS_VECTOR) -> RPC_STATUS {
    let mut stats: *mut RPC_STATS_VECTOR;

    stats = malloc(core::mem::size_of::<RPC_STATS_VECTOR>()) as *mut RPC_STATS_VECTOR;
    if !stats.is_null() {
        (*stats).Count = 1;
        (*stats).Stats[0] = 0;
        *Statistics = stats;
        return RPC_S_OK;
    }
    return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtStatsVectorFree(StatsVector: *mut *mut RPC_STATS_VECTOR) -> RPC_STATUS {
    if !StatsVector.is_null() {
        free(*StatsVector as *mut core::ffi::c_void);
        *StatsVector = core::ptr::null_mut::<RPC_STATS_VECTOR>();
    }
    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtEpEltInqBegin(
    Binding: RPC_BINDING_HANDLE,
    InquiryType: ULONG,
    IfId: *mut RPC_IF_ID,
    VersOption: ULONG,
    ObjectUuid: *mut UUID,
    InquiryContext: *mut RPC_EP_INQ_HANDLE,
) -> RPC_STATUS {
    // FIXME("(%p,%lu,%p,%lu,%p,%p): stub\n", Binding, InquiryType, IfId, VersOption, ObjectUuid, InquiryContext);
    (RPC_S_INVALID_BINDING as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtIsServerListening(Binding: RPC_BINDING_HANDLE) -> RPC_STATUS {
    let mut status: RPC_STATUS = (RPC_S_NOT_LISTENING) as RPC_STATUS;
    TRACE!("(%p)\n", Binding);
    if !Binding.is_null() {
        let mut rpc_binding: *mut RpcBinding = Binding as *mut RpcBinding;
        status = RPCRT4_IsServerListening(
            (*rpc_binding).Protseq as *const i8,
            (*rpc_binding).Endpoint as *const i8,
        );
    } else {
        EnterCriticalSection(core::ptr::addr_of_mut!(listen_cs));
        if !listen_done_event.is_null() && std_listen != 0 {
            status = RPC_S_OK;
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!(listen_cs));
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtSetAuthorizationFn(
    r#fn: RPC_MGMT_AUTHORIZATION_FN,
) -> RPC_STATUS {
    // FIXME("(%p): stub\n", fn);
    RPC_S_OK
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtSetServerStackSize(ThreadStackSize: ULONG) -> RPC_STATUS {
    // FIXME("(0x%lx): stub\n", ThreadStackSize);
    RPC_S_OK
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcGetCurrentCallHandle() -> RPC_BINDING_HANDLE {
    // TRACE("\n");
    (RPCRT4_GetThreadCurrentCallHandle()).cast()
}
