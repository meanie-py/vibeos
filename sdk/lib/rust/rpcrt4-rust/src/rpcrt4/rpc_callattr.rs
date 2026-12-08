use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(rpc); (debug-channel macro, no Rust declaration emitted)

pub const CA_QUERY_SERVER_PRINCIPAL_NAME: u32 = 0x02;

pub const CA_QUERY_CLIENT_PRINCIPAL_NAME: u32 = 0x04;

pub const CA_QUERY_CALL_LOCAL_ADDRESS: u32 = 0x08;

pub const CA_QUERY_CLIENT_PID: u32 = 0x10;

pub const CA_CALL_STATUS_IN_PROGRESS: u32 = 1;

pub const CA_CALL_TYPE_NORMAL: u32 = 1; // rctNormal

pub const CA_LOCALITY_LOCAL: u32 = 1; // rcclLocal

pub const CA_LOCALITY_UNKNOWN: u32 = 3; // rcclClientUnknownLocality

#[repr(C)]
pub struct rpc_call_attrs_local_address {
    pub Version: u32,
    pub Buffer: *mut core::ffi::c_void,
    pub BufferSize: ULONG,
    pub AddressFormat: ULONG,
}

#[repr(C)]
pub struct rpc_call_attrs {
    pub Version: u32,
    pub Flags: ULONG,
    pub ServerPrincipalNameBufferLength: ULONG,
    pub ServerPrincipalName: *mut core::ffi::c_void,
    pub ClientPrincipalNameBufferLength: ULONG,
    pub ClientPrincipalName: *mut core::ffi::c_void,
    pub AuthenticationLevel: ULONG,
    pub AuthenticationService: ULONG,
    pub NullSession: BOOL,
    /* ---- end of V1 ---- */
    pub KernelModeCaller: BOOL,
    pub ProtocolSequence: ULONG,
    pub IsClientLocal: ULONG,
    pub ClientPID: HANDLE,
    pub CallStatus: ULONG,
    pub CallType: ULONG,
    pub CallLocalAddress: *mut rpc_call_attrs_local_address,
    pub OpNum: u16,
    pub InterfaceUuid: UUID,
    /* ---- end of V2 ---- */
    pub ClientIdentifierBufferLength: ULONG,
    pub ClientIdentifier: *mut u8,
}

pub type PRPC_CALL_ATTRS = *mut rpc_call_attrs;
unsafe extern "C" fn fill_name(
    src: *const WCHAR,
    buflen: *mut ULONG,
    buf: *mut ::core::ffi::c_void,
    unicode: BOOL,
) -> RPC_STATUS {
    let mut needed: ULONG = 0;

    if *buflen != 0 && buf.is_null() {
        return ERROR_INVALID_PARAMETER as RPC_STATUS;
    }

    if src.is_null() {
        *buflen = 0 as ULONG;
        return RPC_S_OK as RPC_STATUS;
    }

    if unicode != 0 {
        needed = ((lstrlenW(src as LPCWSTR) + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as ULONG;
    } else {
        let mut n: ::core::ffi::c_int = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            src as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        if n <= 0 as ::core::ffi::c_int {
            return (if GetLastError() != 0 {
                GetLastError()
            } else {
                ERROR_INVALID_PARAMETER as DWORD
            }) as RPC_STATUS;
        }
        needed = n as ULONG;
    }

    if *buflen < needed {
        *buflen = needed;
        return ERROR_MORE_DATA as RPC_STATUS;
    }

    if unicode != 0 {
        memcpy(buf, src as *const ::core::ffi::c_void, needed as usize);
    } else if WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        src as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        buf as LPSTR,
        needed as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) == 0
    {
        return GetLastError() as RPC_STATUS;
    }
    *buflen = needed;
    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn protseq_to_id(protseq: *const i8) -> ULONG {
    if protseq.is_null() {
        return 0 as ULONG;
    }
    if strcmp(protseq, b"ncacn_ip_tcp\0".as_ptr() as *const i8) == 0 {
        return RPC_PROTSEQ_TCP as ULONG;
    }
    if strcmp(protseq, b"ncacn_np\0".as_ptr() as *const i8) == 0 {
        return RPC_PROTSEQ_NMP as ULONG;
    }
    if strcmp(protseq, b"ncalrpc\0".as_ptr() as *const i8) == 0 {
        return RPC_PROTSEQ_LRPC as ULONG;
    }
    if strcmp(protseq, b"ncacn_http\0".as_ptr() as *const i8) == 0 {
        return RPC_PROTSEQ_HTTP as ULONG;
    }
    return 0 as ULONG;
}

unsafe extern "C" fn inq_call_attributes(
    mut ClientBinding: RPC_BINDING_HANDLE,
    mut RpcCallAttributes: *mut ::core::ffi::c_void,
    mut unicode: BOOL,
) -> RPC_STATUS {
    let mut attrs: *mut rpc_call_attrs = RpcCallAttributes as *mut rpc_call_attrs;
    let mut bind: *mut RpcBinding = ClientBinding as *mut RpcBinding;
    let mut conn: *mut RpcConnection = ::core::ptr::null_mut::<RpcConnection>();
    let mut status: RPC_STATUS = 0;
    let mut ret: RPC_STATUS = RPC_S_OK as RPC_STATUS;
    let mut version: ::core::ffi::c_uint = 0;
    let mut flags: ULONG = 0;

    if attrs.is_null() {
        return RPC_S_INVALID_ARG as RPC_STATUS;
    }

    version = (*attrs).Version;
    flags = (*attrs).Flags;
    if version < 1 as ::core::ffi::c_uint
        || version > 3 as ::core::ffi::c_uint
    {
        return RPC_S_INVALID_ARG as RPC_STATUS;
    }
    /* V2-only queries cannot be honoured in the smaller V1 struct (and would
     * write past it), so refuse them there. */
    if version < 2 as ::core::ffi::c_uint
        && flags & (CA_QUERY_CALL_LOCAL_ADDRESS | CA_QUERY_CLIENT_PID) as ULONG != 0
    {
        return RPC_S_INVALID_ARG as RPC_STATUS;
    }
    if version >= 2 as ::core::ffi::c_uint
        && flags & CA_QUERY_CALL_LOCAL_ADDRESS as ULONG != 0
        && (*attrs).CallLocalAddress.is_null()
    {
        return RPC_S_INVALID_ARG as RPC_STATUS;
    }

    if bind.is_null() {
        bind = RPCRT4_GetThreadCurrentCallHandle();
    }
    if bind.is_null() {
        return (if !ClientBinding.is_null() {
            RPC_S_INVALID_BINDING
        } else {
            RPC_S_NO_CALL_ACTIVE
        }) as RPC_STATUS;
    }
    if (*bind).server == 0 {
        return RPC_S_INVALID_BINDING as RPC_STATUS;
    }
    conn = (*bind).FromConn;
    if conn.is_null() {
        return RPC_S_INVALID_BINDING as RPC_STATUS;
    }

    if !(*bind).Protseq.is_null()
        && strncmp(
            (*bind).Protseq as *const ::core::ffi::c_char,
            b"ncadg_\0".as_ptr() as *const ::core::ffi::c_char,
            6 as size_t,
        ) == 0
    {
        return RPC_S_CANNOT_SUPPORT as RPC_STATUS;
    }

    /* Names. Server name only if the connection recorded one; client name is
     * not tracked, so the documented "unsupported" result (length 0) applies. */
    if flags & CA_QUERY_SERVER_PRINCIPAL_NAME as ULONG != 0 {
        let name: *const WCHAR = (if !(*conn).AuthInfo.is_null() {
            (*(*conn).AuthInfo).server_principal_name
        } else {
            ::core::ptr::null_mut::<WCHAR>()
        }) as *const WCHAR;
        status = fill_name(
            name,
            ::core::ptr::addr_of_mut!((*attrs).ServerPrincipalNameBufferLength),
            (*attrs).ServerPrincipalName,
            unicode,
        );
        if status == ERROR_MORE_DATA as RPC_STATUS {
            ret = status;
        } else if status != 0 {
            return status;
        }
    }
    if flags & CA_QUERY_CLIENT_PRINCIPAL_NAME as ULONG != 0 {
        status = fill_name(
            ::core::ptr::null::<WCHAR>(),
            ::core::ptr::addr_of_mut!((*attrs).ClientPrincipalNameBufferLength),
            (*attrs).ClientPrincipalName,
            unicode,
        );
        if status != 0 {
            return status;
        }
    }

    (*attrs).AuthenticationLevel = RPC_C_AUTHN_LEVEL_NONE as ULONG;
    (*attrs).AuthenticationService = RPC_C_AUTHN_NONE as ULONG;
    status = rpcrt4_conn_inquire_auth_client(
        conn,
        ::core::ptr::null_mut::<RPC_AUTHZ_HANDLE>(),
        ::core::ptr::null_mut::<RPC_WSTR>(),
        ::core::ptr::addr_of_mut!((*attrs).AuthenticationLevel),
        ::core::ptr::addr_of_mut!((*attrs).AuthenticationService),
        ::core::ptr::null_mut::<ULONG>(),
        0 as ULONG,
    );
    if status == RPC_S_BINDING_HAS_NO_AUTH as RPC_STATUS {
        (*attrs).AuthenticationLevel = RPC_C_AUTHN_LEVEL_NONE as ULONG;
        (*attrs).AuthenticationService = RPC_C_AUTHN_NONE as ULONG;
    } else if status != 0 {
        return status;
    }
    (*attrs).NullSession = FALSE as BOOL;

    if version >= 2 as ::core::ffi::c_uint {
        let is_lrpc: BOOL = (!(*bind).Protseq.is_null()
            && strcmp(
                (*bind).Protseq as *const ::core::ffi::c_char,
                b"ncalrpc\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0) as BOOL;

        (*attrs).KernelModeCaller = FALSE as BOOL;
        (*attrs).ProtocolSequence =
            protseq_to_id((*bind).Protseq as *const ::core::ffi::c_char);
        (*attrs).IsClientLocal = (if is_lrpc != 0 {
            CA_LOCALITY_LOCAL
        } else {
            CA_LOCALITY_UNKNOWN
        }) as ULONG;
        (*attrs).ClientPID = ::core::ptr::null_mut();
        if flags & CA_QUERY_CLIENT_PID as ULONG != 0
            && is_lrpc != 0
            && (*(*conn).ops).inquire_client_pid.is_some()
        {
            let mut pid: ULONG = 0 as ULONG;
            status = (*(*conn).ops)
                .inquire_client_pid
                .unwrap_unchecked()(
                conn,
                ::core::ptr::addr_of_mut!(pid),
            );
            if status != 0 {
                return status;
            }
            (*attrs).ClientPID = ULongToHandle!(pid as ::core::ffi::c_long) as HANDLE;
        }
        (*attrs).CallStatus = CA_CALL_STATUS_IN_PROGRESS as ULONG;
        (*attrs).CallType = CA_CALL_TYPE_NORMAL as ULONG;
        if flags & CA_QUERY_CALL_LOCAL_ADDRESS as ULONG != 0 {
            /* local address not tracked */
            (*(*attrs).CallLocalAddress).BufferSize = 0 as ULONG;
            /* rlafInvalid */
            (*(*attrs).CallLocalAddress).AddressFormat = 0 as ULONG;
        }
        /* not tracked */
        (*attrs).OpNum = 0 as ::core::ffi::c_ushort;
        (*attrs).InterfaceUuid = (*conn).ActiveInterface.SyntaxGUID as UUID;
    }
    if version >= 3 as ::core::ffi::c_uint {
        (*attrs).ClientIdentifierBufferLength = 0 as ULONG;
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerInqCallAttributesW(ClientBinding: RPC_BINDING_HANDLE, RpcCallAttributes: *mut core::ffi::c_void) -> RPC_STATUS {
    return inq_call_attributes(ClientBinding, RpcCallAttributes, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn RpcServerInqCallAttributesA(ClientBinding: RPC_BINDING_HANDLE, RpcCallAttributes: *mut core::ffi::c_void) -> RPC_STATUS {
    return inq_call_attributes(ClientBinding, RpcCallAttributes, (FALSE) as BOOL);
}
