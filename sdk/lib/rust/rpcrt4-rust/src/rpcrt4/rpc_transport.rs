use crate::rpcrt4::rpcrt4_main::I_RpcAllocate;
use crate::rpcrt4::rpcrt4_main::I_RpcFree;
use crate::rpcrt4::rpc_message::RPCRT4_BuildHttpConnectHeader;
use crate::rpcrt4::rpc_message::RPCRT4_BuildHttpFlowControlHeader;
use crate::rpcrt4::rpc_message::RPCRT4_BuildHttpHeader;
use crate::rpcrt4::rpc_message::RPCRT4_GetHeaderSize;
use crate::rpcrt4::rpc_message::RPCRT4_IsValidHttpPacket;
use crate::rpcrt4::rpc_message::RPCRT4_ParseHttpFlowControlHeader;
use crate::rpcrt4::rpc_message::RPCRT4_ParseHttpPrepareHeader1;
use crate::rpcrt4::rpc_message::RPCRT4_ParseHttpPrepareHeader2;
use crate::rpcrt4::rpc_binding::RPCRT4_ReleaseBinding;
use crate::rpcrt4::rpc_message::RPCRT4_ValidateCommonHeader;
use crate::rpcrt4::rpc_message::RPCRT4_default_authorize;
use crate::rpcrt4::rpc_message::RPCRT4_default_impersonate_client;
use crate::rpcrt4::rpc_message::RPCRT4_default_inquire_auth_client;
use crate::rpcrt4::rpc_message::RPCRT4_default_is_authorized;
use crate::rpcrt4::rpc_message::RPCRT4_default_revert_to_self;
use crate::rpcrt4::rpc_message::RPCRT4_default_secure_packet;
use crate::rpcrt4::rpc_binding::RPCRT4_strndupW;
use crate::rpcrt4::rpc_assoc::RpcAssoc_ConnectionReleased;
use crate::rpcrt4::rpc_binding::RpcAuthInfo_AddRef;
use crate::rpcrt4::rpc_binding::RpcAuthInfo_Release;
use crate::rpcrt4::rpc_binding::RpcQualityOfService_AddRef;
use crate::rpcrt4::rpc_binding::RpcQualityOfService_Release;
use crate::rpcrt4::rpcrt4_main::UuidCreate;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub s_b1: UCHAR,
    pub s_b2: UCHAR,
    pub s_b3: UCHAR,
    pub s_b4: UCHAR,
}

pub static RUSTCONV_WSTR_44E5FD0421C6: [u16; 23] = [
    0x0077u16, 0x0069, 0x006E, 0x0065, 0x005F, 0x0072, 0x0070, 0x0063, 0x0072, 0x0074,
    0x0034, 0x005F, 0x0068, 0x0074, 0x0074, 0x0070, 0x005F, 0x0074, 0x0069, 0x006D,
    0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_4D70F4A881C7: [u16; 2] = [0x003Au16, 0x0000];
pub static RUSTCONV_WSTR_4EF3AE5FBE0F: [u16; 11] = [
    0x0048u16, 0x0074, 0x0074, 0x0070, 0x0050, 0x0072, 0x006F, 0x0078, 0x0079, 0x003D,
    0x0000,
];
pub static RUSTCONV_WSTR_7533C86D6637: [u16; 10] = [0x0052u16, 0x0070, 0x0063, 0x0050, 0x0072, 0x006F, 0x0078, 0x0079, 0x003D, 0x0000];
pub static RUSTCONV_WSTR_9B9FDC01B287: [u16; 16] = [
    0x0061u16, 0x0070, 0x0070, 0x006C, 0x0069, 0x0063, 0x0061, 0x0074, 0x0069, 0x006F,
    0x006E, 0x002F, 0x0072, 0x0070, 0x0063, 0x0000,
];
pub static RUSTCONV_WSTR_AB18F4C35A17: [u16; 12] = [
    0x0052u16, 0x0050, 0x0043, 0x005F, 0x0049, 0x004E, 0x005F, 0x0044, 0x0041, 0x0054,
    0x0041, 0x0000,
];
pub static RUSTCONV_WSTR_AB686C5069C2: [u16; 21] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002D, 0x004C, 0x0065,
    0x006E, 0x0067, 0x0074, 0x0068, 0x003A, 0x0020, 0x0025, 0x0075, 0x000D, 0x000A,
    0x0000,
];
pub static RUSTCONV_WSTR_B7701D849322: [u16; 6] = [0x004Du16, 0x0053, 0x0052, 0x0050, 0x0043, 0x0000];
pub static RUSTCONV_WSTR_B9A05135A409: [u16; 13] = [
    0x0052u16, 0x0050, 0x0043, 0x005F, 0x004F, 0x0055, 0x0054, 0x005F, 0x0044, 0x0041,
    0x0054, 0x0041, 0x0000,
];
pub static RUSTCONV_WSTR_C057620377F9: [u16; 10] = [0x004Eu16, 0x0065, 0x0067, 0x006F, 0x0074, 0x0069, 0x0061, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_DA0221B5BD0B: [u16; 17] = [
    0x0041u16, 0x0075, 0x0074, 0x0068, 0x006F, 0x0072, 0x0069, 0x007A, 0x0061, 0x0074,
    0x0069, 0x006F, 0x006E, 0x003A, 0x000D, 0x000A, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_26 {
    pub str_0: *const WCHAR,
    pub len: ::core::ffi::c_uint,
    pub scheme: DWORD,
}

static mut auth_schemes: [C2RustUnnamed_26; 5] = [
        C2RustUnnamed_26 {
            str_0: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"B\0a\0s\0i\0c\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: RPC_C_HTTP_AUTHN_SCHEME_BASIC as DWORD,
        },
        C2RustUnnamed_26 {
            str_0: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"N\0T\0L\0M\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: RPC_C_HTTP_AUTHN_SCHEME_NTLM as DWORD,
        },
        C2RustUnnamed_26 {
            str_0: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"P\0a\0s\0s\0p\0o\0r\0t\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 9]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: RPC_C_HTTP_AUTHN_SCHEME_PASSPORT as DWORD,
        },
        C2RustUnnamed_26 {
            str_0: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"D\0i\0g\0e\0s\0t\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: RPC_C_HTTP_AUTHN_SCHEME_DIGEST as DWORD,
        },
        C2RustUnnamed_26 {
            str_0: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"N\0e\0g\0o\0t\0i\0a\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            len: (::core::mem::size_of::<[::core::ffi::c_ushort; 10]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_ushort>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: RPC_C_HTTP_AUTHN_SCHEME_NEGOTIATE as DWORD,
        },
    ];

static mut conn_protseq_list: [connection_ops; 4] =
    [
        connection_ops {
            name: b"ncacn_np\0" as *const u8 as *const ::core::ffi::c_char,
            epm_protocols: [
                EPM_PROTOCOL_NCACN as ::core::ffi::c_uchar,
                EPM_PROTOCOL_SMB as ::core::ffi::c_uchar,
            ],
            alloc: Some(rpcrt4_conn_np_alloc as unsafe extern "C" fn() -> *mut RpcConnection),
            open_connection_client: Some(
                rpcrt4_ncacn_np_open as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            handoff: Some(
                rpcrt4_ncacn_np_handoff
                    as unsafe extern "C" fn(*mut RpcConnection, *mut RpcConnection) -> RPC_STATUS,
            ),
            read: Some(
                rpcrt4_conn_np_read
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            ),
            write: Some(
                rpcrt4_conn_np_write
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *const ::core::ffi::c_void,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            ),
            close: Some(
                rpcrt4_conn_np_close
                    as unsafe extern "C" fn(*mut RpcConnection) -> ::core::ffi::c_int,
            ),
            close_read: Some(
                rpcrt4_conn_np_close_read as unsafe extern "C" fn(*mut RpcConnection) -> (),
            ),
            cancel_call: Some(
                rpcrt4_conn_np_cancel_call as unsafe extern "C" fn(*mut RpcConnection) -> (),
            ),
            is_server_listening: Some(
                rpcrt4_ncacn_np_is_server_listening
                    as unsafe extern "C" fn(*const ::core::ffi::c_char) -> RPC_STATUS,
            ),
            wait_for_incoming_data: Some(
                rpcrt4_conn_np_wait_for_incoming_data
                    as unsafe extern "C" fn(*mut RpcConnection) -> ::core::ffi::c_int,
            ),
            get_top_of_tower: Some(
                rpcrt4_ncacn_np_get_top_of_tower
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_uchar,
                        *const ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                    ) -> size_t,
            ),
            parse_top_of_tower: Some(
                rpcrt4_ncacn_np_parse_top_of_tower
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_uchar,
                        size_t,
                        *mut *mut ::core::ffi::c_char,
                        *mut *mut ::core::ffi::c_char,
                    ) -> RPC_STATUS,
            ),
            receive_fragment: None,
            is_authorized: Some(
                RPCRT4_default_is_authorized as unsafe extern "C" fn(*mut RpcConnection) -> BOOL,
            ),
            authorize: Some(
                RPCRT4_default_authorize
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        BOOL,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_uint,
                    ) -> RPC_STATUS,
            ),
            secure_packet: Some(
                RPCRT4_default_secure_packet
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        secure_packet_direction,
                        *mut RpcPktHdr,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                        *mut RpcAuthVerifier,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                    ) -> RPC_STATUS,
            ),
            impersonate_client: Some(
                rpcrt4_conn_np_impersonate_client
                    as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            revert_to_self: Some(
                rpcrt4_conn_np_revert_to_self
                    as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            inquire_auth_client: Some(
                RPCRT4_default_inquire_auth_client
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *mut RPC_AUTHZ_HANDLE,
                        *mut RPC_WSTR,
                        *mut ULONG,
                        *mut ULONG,
                        *mut ULONG,
                        ULONG,
                    ) -> RPC_STATUS,
            ),
        inquire_client_pid: Some(
            rpcrt4_ncalrpc_inquire_client_pid
                as unsafe extern "C" fn(*mut RpcConnection, *mut ULONG) -> RPC_STATUS,
        ),
        },
        connection_ops {
            name: b"ncalrpc\0" as *const u8 as *const ::core::ffi::c_char,
            epm_protocols: [
                EPM_PROTOCOL_NCALRPC as ::core::ffi::c_uchar,
                EPM_PROTOCOL_PIPE as ::core::ffi::c_uchar,
            ],
            alloc: Some(rpcrt4_conn_np_alloc as unsafe extern "C" fn() -> *mut RpcConnection),
            open_connection_client: Some(
                rpcrt4_ncalrpc_open as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            handoff: Some(
                rpcrt4_ncalrpc_handoff
                    as unsafe extern "C" fn(*mut RpcConnection, *mut RpcConnection) -> RPC_STATUS,
            ),
            read: Some(
                rpcrt4_conn_np_read
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            ),
            write: Some(
                rpcrt4_conn_np_write
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *const ::core::ffi::c_void,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            ),
            close: Some(
                rpcrt4_conn_np_close
                    as unsafe extern "C" fn(*mut RpcConnection) -> ::core::ffi::c_int,
            ),
            close_read: Some(
                rpcrt4_conn_np_close_read as unsafe extern "C" fn(*mut RpcConnection) -> (),
            ),
            cancel_call: Some(
                rpcrt4_conn_np_cancel_call as unsafe extern "C" fn(*mut RpcConnection) -> (),
            ),
            is_server_listening: Some(
                rpcrt4_ncalrpc_np_is_server_listening
                    as unsafe extern "C" fn(*const ::core::ffi::c_char) -> RPC_STATUS,
            ),
            wait_for_incoming_data: Some(
                rpcrt4_conn_np_wait_for_incoming_data
                    as unsafe extern "C" fn(*mut RpcConnection) -> ::core::ffi::c_int,
            ),
            get_top_of_tower: Some(
                rpcrt4_ncalrpc_get_top_of_tower
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_uchar,
                        *const ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                    ) -> size_t,
            ),
            parse_top_of_tower: Some(
                rpcrt4_ncalrpc_parse_top_of_tower
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_uchar,
                        size_t,
                        *mut *mut ::core::ffi::c_char,
                        *mut *mut ::core::ffi::c_char,
                    ) -> RPC_STATUS,
            ),
            receive_fragment: None,
            is_authorized: Some(
                rpcrt4_ncalrpc_is_authorized as unsafe extern "C" fn(*mut RpcConnection) -> BOOL,
            ),
            authorize: Some(
                rpcrt4_ncalrpc_authorize
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        BOOL,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_uint,
                    ) -> RPC_STATUS,
            ),
            secure_packet: Some(
                rpcrt4_ncalrpc_secure_packet
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        secure_packet_direction,
                        *mut RpcPktHdr,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                        *mut RpcAuthVerifier,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                    ) -> RPC_STATUS,
            ),
            impersonate_client: Some(
                rpcrt4_conn_np_impersonate_client
                    as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            revert_to_self: Some(
                rpcrt4_conn_np_revert_to_self
                    as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            inquire_auth_client: Some(
                rpcrt4_ncalrpc_inquire_auth_client
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *mut RPC_AUTHZ_HANDLE,
                        *mut RPC_WSTR,
                        *mut ULONG,
                        *mut ULONG,
                        *mut ULONG,
                        ULONG,
                    ) -> RPC_STATUS,
            ),
            inquire_client_pid: Some(
                rpcrt4_ncalrpc_inquire_client_pid
                    as unsafe extern "C" fn(*mut RpcConnection, *mut ULONG) -> RPC_STATUS,
            ),
        },
        connection_ops {
            name: b"ncacn_ip_tcp\0" as *const u8 as *const ::core::ffi::c_char,
            epm_protocols: [
                EPM_PROTOCOL_NCACN as ::core::ffi::c_uchar,
                EPM_PROTOCOL_TCP as ::core::ffi::c_uchar,
            ],
            alloc: Some(rpcrt4_conn_tcp_alloc as unsafe extern "C" fn() -> *mut RpcConnection),
            open_connection_client: Some(
                rpcrt4_ncacn_ip_tcp_open as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            handoff: Some(
                rpcrt4_conn_tcp_handoff
                    as unsafe extern "C" fn(*mut RpcConnection, *mut RpcConnection) -> RPC_STATUS,
            ),
            read: Some(
                rpcrt4_conn_tcp_read
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            ),
            write: Some(
                rpcrt4_conn_tcp_write
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *const ::core::ffi::c_void,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            ),
            close: Some(
                rpcrt4_conn_tcp_close
                    as unsafe extern "C" fn(*mut RpcConnection) -> ::core::ffi::c_int,
            ),
            close_read: Some(
                rpcrt4_conn_tcp_close_read as unsafe extern "C" fn(*mut RpcConnection) -> (),
            ),
            cancel_call: Some(
                rpcrt4_conn_tcp_cancel_call as unsafe extern "C" fn(*mut RpcConnection) -> (),
            ),
            is_server_listening: Some(
                rpcrt4_conn_tcp_is_server_listening
                    as unsafe extern "C" fn(*const ::core::ffi::c_char) -> RPC_STATUS,
            ),
            wait_for_incoming_data: Some(
                rpcrt4_conn_tcp_wait_for_incoming_data
                    as unsafe extern "C" fn(*mut RpcConnection) -> ::core::ffi::c_int,
            ),
            get_top_of_tower: Some(
                rpcrt4_ncacn_ip_tcp_get_top_of_tower
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_uchar,
                        *const ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                    ) -> size_t,
            ),
            parse_top_of_tower: Some(
                rpcrt4_ncacn_ip_tcp_parse_top_of_tower
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_uchar,
                        size_t,
                        *mut *mut ::core::ffi::c_char,
                        *mut *mut ::core::ffi::c_char,
                    ) -> RPC_STATUS,
            ),
            receive_fragment: None,
            is_authorized: Some(
                RPCRT4_default_is_authorized as unsafe extern "C" fn(*mut RpcConnection) -> BOOL,
            ),
            authorize: Some(
                RPCRT4_default_authorize
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        BOOL,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_uint,
                    ) -> RPC_STATUS,
            ),
            secure_packet: Some(
                RPCRT4_default_secure_packet
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        secure_packet_direction,
                        *mut RpcPktHdr,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                        *mut RpcAuthVerifier,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                    ) -> RPC_STATUS,
            ),
            impersonate_client: Some(
                RPCRT4_default_impersonate_client
                    as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            revert_to_self: Some(
                RPCRT4_default_revert_to_self
                    as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            inquire_auth_client: Some(
                RPCRT4_default_inquire_auth_client
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *mut RPC_AUTHZ_HANDLE,
                        *mut RPC_WSTR,
                        *mut ULONG,
                        *mut ULONG,
                        *mut ULONG,
                        ULONG,
                    ) -> RPC_STATUS,
            ),
            inquire_client_pid: None,
        },
        connection_ops {
            name: b"ncacn_http\0" as *const u8 as *const ::core::ffi::c_char,
            epm_protocols: [
                EPM_PROTOCOL_NCACN as ::core::ffi::c_uchar,
                EPM_PROTOCOL_HTTP as ::core::ffi::c_uchar,
            ],
            alloc: Some(rpcrt4_ncacn_http_alloc as unsafe extern "C" fn() -> *mut RpcConnection),
            open_connection_client: Some(
                rpcrt4_ncacn_http_open as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            handoff: Some(
                rpcrt4_ncacn_http_handoff
                    as unsafe extern "C" fn(*mut RpcConnection, *mut RpcConnection) -> RPC_STATUS,
            ),
            read: Some(
                rpcrt4_ncacn_http_read
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            ),
            write: Some(
                rpcrt4_ncacn_http_write
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *const ::core::ffi::c_void,
                        ::core::ffi::c_uint,
                    ) -> ::core::ffi::c_int,
            ),
            close: Some(
                rpcrt4_ncacn_http_close
                    as unsafe extern "C" fn(*mut RpcConnection) -> ::core::ffi::c_int,
            ),
            close_read: Some(
                rpcrt4_ncacn_http_close_read as unsafe extern "C" fn(*mut RpcConnection) -> (),
            ),
            cancel_call: Some(
                rpcrt4_ncacn_http_cancel_call as unsafe extern "C" fn(*mut RpcConnection) -> (),
            ),
            is_server_listening: Some(
                rpcrt4_ncacn_http_is_server_listening
                    as unsafe extern "C" fn(*const ::core::ffi::c_char) -> RPC_STATUS,
            ),
            wait_for_incoming_data: Some(
                rpcrt4_ncacn_http_wait_for_incoming_data
                    as unsafe extern "C" fn(*mut RpcConnection) -> ::core::ffi::c_int,
            ),
            get_top_of_tower: Some(
                rpcrt4_ncacn_http_get_top_of_tower
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_uchar,
                        *const ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                    ) -> size_t,
            ),
            parse_top_of_tower: Some(
                rpcrt4_ncacn_http_parse_top_of_tower
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_uchar,
                        size_t,
                        *mut *mut ::core::ffi::c_char,
                        *mut *mut ::core::ffi::c_char,
                    ) -> RPC_STATUS,
            ),
            receive_fragment: Some(
                rpcrt4_ncacn_http_receive_fragment
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *mut *mut RpcPktHdr,
                        *mut *mut ::core::ffi::c_void,
                    ) -> RPC_STATUS,
            ),
            is_authorized: Some(
                RPCRT4_default_is_authorized as unsafe extern "C" fn(*mut RpcConnection) -> BOOL,
            ),
            authorize: Some(
                RPCRT4_default_authorize
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        BOOL,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_uchar,
                        *mut ::core::ffi::c_uint,
                    ) -> RPC_STATUS,
            ),
            secure_packet: Some(
                RPCRT4_default_secure_packet
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        secure_packet_direction,
                        *mut RpcPktHdr,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                        *mut RpcAuthVerifier,
                        *mut ::core::ffi::c_uchar,
                        ::core::ffi::c_uint,
                    ) -> RPC_STATUS,
            ),
            impersonate_client: Some(
                RPCRT4_default_impersonate_client
                    as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            revert_to_self: Some(
                RPCRT4_default_revert_to_self
                    as unsafe extern "C" fn(*mut RpcConnection) -> RPC_STATUS,
            ),
            inquire_auth_client: Some(
                RPCRT4_default_inquire_auth_client
                    as unsafe extern "C" fn(
                        *mut RpcConnection,
                        *mut RPC_AUTHZ_HANDLE,
                        *mut RPC_WSTR,
                        *mut ULONG,
                        *mut ULONG,
                        *mut ULONG,
                        ULONG,
                    ) -> RPC_STATUS,
            ),
            inquire_client_pid: None,
        },
    ];

static mut protseq_list: [protseq_ops; 3] =
    [
        protseq_ops {
            name: b"ncacn_np\0" as *const u8 as *const ::core::ffi::c_char,
            alloc: Some(rpcrt4_protseq_np_alloc as unsafe extern "C" fn() -> *mut RpcServerProtseq),
            signal_state_changed: Some(
                rpcrt4_protseq_np_signal_state_changed
                    as unsafe extern "C" fn(*mut RpcServerProtseq) -> (),
            ),
            get_wait_array: Some(
                rpcrt4_protseq_np_get_wait_array
                    as unsafe extern "C" fn(
                        *mut RpcServerProtseq,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_uint,
                    ) -> *mut ::core::ffi::c_void,
            ),
            free_wait_array: Some(
                rpcrt4_protseq_np_free_wait_array
                    as unsafe extern "C" fn(*mut RpcServerProtseq, *mut ::core::ffi::c_void) -> (),
            ),
            wait_for_new_connection: Some(
                rpcrt4_protseq_np_wait_for_new_connection
                    as unsafe extern "C" fn(
                        *mut RpcServerProtseq,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            open_endpoint: Some(
                rpcrt4_protseq_ncacn_np_open_endpoint
                    as unsafe extern "C" fn(
                        *mut RpcServerProtseq,
                        *const ::core::ffi::c_char,
                    ) -> RPC_STATUS,
            ),
        },
        protseq_ops {
            name: b"ncalrpc\0" as *const u8 as *const ::core::ffi::c_char,
            alloc: Some(rpcrt4_protseq_np_alloc as unsafe extern "C" fn() -> *mut RpcServerProtseq),
            signal_state_changed: Some(
                rpcrt4_protseq_np_signal_state_changed
                    as unsafe extern "C" fn(*mut RpcServerProtseq) -> (),
            ),
            get_wait_array: Some(
                rpcrt4_protseq_np_get_wait_array
                    as unsafe extern "C" fn(
                        *mut RpcServerProtseq,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_uint,
                    ) -> *mut ::core::ffi::c_void,
            ),
            free_wait_array: Some(
                rpcrt4_protseq_np_free_wait_array
                    as unsafe extern "C" fn(*mut RpcServerProtseq, *mut ::core::ffi::c_void) -> (),
            ),
            wait_for_new_connection: Some(
                rpcrt4_protseq_np_wait_for_new_connection
                    as unsafe extern "C" fn(
                        *mut RpcServerProtseq,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            open_endpoint: Some(
                rpcrt4_protseq_ncalrpc_open_endpoint
                    as unsafe extern "C" fn(
                        *mut RpcServerProtseq,
                        *const ::core::ffi::c_char,
                    ) -> RPC_STATUS,
            ),
        },
        protseq_ops {
            name: b"ncacn_ip_tcp\0" as *const u8 as *const ::core::ffi::c_char,
            alloc: Some(
                rpcrt4_protseq_sock_alloc as unsafe extern "C" fn() -> *mut RpcServerProtseq,
            ),
            signal_state_changed: Some(
                rpcrt4_protseq_sock_signal_state_changed
                    as unsafe extern "C" fn(*mut RpcServerProtseq) -> (),
            ),
            get_wait_array: Some(
                rpcrt4_protseq_sock_get_wait_array
                    as unsafe extern "C" fn(
                        *mut RpcServerProtseq,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_uint,
                    ) -> *mut ::core::ffi::c_void,
            ),
            free_wait_array: Some(
                rpcrt4_protseq_sock_free_wait_array
                    as unsafe extern "C" fn(*mut RpcServerProtseq, *mut ::core::ffi::c_void) -> (),
            ),
            wait_for_new_connection: Some(
                rpcrt4_protseq_sock_wait_for_new_connection
                    as unsafe extern "C" fn(
                        *mut RpcServerProtseq,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            open_endpoint: Some(
                rpcrt4_protseq_ncacn_ip_tcp_open_endpoint
                    as unsafe extern "C" fn(
                        *mut RpcServerProtseq,
                        *const ::core::ffi::c_char,
                    ) -> RPC_STATUS,
            ),
        },
    ];

pub const DEFAULT_NCACN_HTTP_TIMEOUT: i32 = 60 * 1000;

pub const HTTP_IDLE_TIME: u32 = 60000;

#[repr(C)]
pub struct RpcConnection_np {
    pub common: RpcConnection,
    pub pipe: HANDLE,
    pub listen_event: HANDLE,
    pub listen_pipe: *mut i8,
    pub io_status: _IO_STATUS_BLOCK,
    pub event_cache: HANDLE,
    pub read_closed: BOOL,
}

#[repr(C)]
pub struct RpcServerProtseq_np {
    pub common: RpcServerProtseq,
    pub mgr_event: HANDLE,
}

#[repr(C)]
pub struct RpcConnection_tcp {
    pub common: RpcConnection,
    pub sock: i32,
    pub sock_event: HANDLE,
    pub cancel_event: HANDLE,
}

#[repr(C)]
pub struct RpcServerProtseq_sock {
    pub common: RpcServerProtseq,
    pub mgr_event: HANDLE,
}

#[repr(C)]
pub struct RpcHttpAsyncData {
    pub refs: LONG,
    pub completion_event: HANDLE,
    pub async_result: WORD,
    pub inet_buffers: INTERNET_BUFFERSW,
    pub cs: CRITICAL_SECTION,
}

#[repr(C)]
pub struct authinfo {
    pub scheme: DWORD,
    pub cred: CredHandle,
    pub ctx: CtxtHandle,
    pub exp: TimeStamp,
    pub attr: ULONG,
    pub max_token: ULONG,
    pub data: *mut i8,
    pub data_len: u32,
    pub finished: BOOL,
}

#[repr(C)]
pub struct RpcConnection_http {
    pub common: RpcConnection,
    pub app_info: HINTERNET,
    pub session: HINTERNET,
    pub in_request: HINTERNET,
    pub out_request: HINTERNET,
    pub servername: *mut WCHAR,
    pub timer_cancelled: HANDLE,
    pub cancel_event: HANDLE,
    pub last_sent_time: DWORD,
    pub bytes_received: ULONG,
    pub flow_control_mark: ULONG,
    pub flow_control_increment: ULONG,
    pub connection_uuid: UUID,
    pub in_pipe_uuid: UUID,
    pub out_pipe_uuid: UUID,
    pub async_data: *mut RpcHttpAsyncData,
}

#[repr(C)]
pub struct HttpTimerThreadData {
    pub timer_param: PVOID,
    pub last_sent_time: *mut DWORD,
    pub timer_cancelled: HANDLE,
}
pub unsafe extern "system" fn CancelIoEx_(handle: HANDLE, lpOverlapped: LPOVERLAPPED) -> BOOL {
    let mut io_status: _IO_STATUS_BLOCK = core::mem::zeroed();

    NtCancelIoFile(handle, core::ptr::addr_of_mut!(io_status));
    if io_status.__bindgen_anon_1.Status != 0 {
        SetLastError(RtlNtStatusToDosError(io_status.__bindgen_anon_1.Status) as DWORD);
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn rpcrt4_conn_np_alloc() -> *mut RpcConnection {
    let npc: *mut RpcConnection_np = calloc(1, (core::mem::size_of::<RpcConnection_np>()) as _) as *mut RpcConnection_np;
    return core::ptr::addr_of_mut!((*npc).common);
}

unsafe extern "C" fn get_np_event(connection: *mut RpcConnection_np) -> HANDLE {
    let event: HANDLE = InterlockedExchangePointer(&raw mut (*connection).event_cache as *mut *mut core::ffi::c_void, core::ptr::null_mut()) as HANDLE;
    return if !event.is_null() { event } else { CreateEventW(core::ptr::null_mut(), (TRUE) as BOOL, (FALSE) as BOOL, core::ptr::null()) };
}

unsafe extern "C" fn release_np_event(connection: *mut RpcConnection_np, event: HANDLE) {
    let mut event = event;
    event = InterlockedExchangePointer(core::ptr::addr_of_mut!((*connection).event_cache), event);
    if !event.is_null() {
        CloseHandle(event);
    }
}

unsafe extern "C" fn rpcrt4_create_pipe_security(SecDesc: *mut PSECURITY_DESCRIPTOR) -> DWORD {
    let mut ErrCode: DWORD = 0;
    let mut Dacl: PACL = core::ptr::null_mut();
    let mut DaclSize: ULONG = 0;
    let mut RelSDSize: ULONG = 0 as ULONG;
    let mut EveryoneSid: PSID = core::ptr::null_mut();
    let mut AnonymousSid: PSID = core::ptr::null_mut();
    let mut AdminsSid: PSID = core::ptr::null_mut();
    let mut AbsSD: PSECURITY_DESCRIPTOR = core::ptr::null_mut();
    let mut RelSD: PSECURITY_DESCRIPTOR = core::ptr::null_mut();
    static mut WorldAuthority: SID_IDENTIFIER_AUTHORITY = SID_IDENTIFIER_AUTHORITY {
        Value: SECURITY_WORLD_SID_AUTHORITY,
    };
    static mut NtAuthority: SID_IDENTIFIER_AUTHORITY = SID_IDENTIFIER_AUTHORITY {
        Value: SECURITY_NT_AUTHORITY,
    };

    if AllocateAndInitializeSid(
        core::ptr::addr_of_mut!(WorldAuthority),
        1 as BYTE,
        SECURITY_WORLD_RID as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(EveryoneSid),
    ) == 0
    {
        ErrCode = GetLastError();
        ERR!("rpcrt4_create_pipe_security(): Failed to allocate Everyone SID (error %lu)\n", ErrCode);
        return ErrCode;
    }

    'quit: {
        if AllocateAndInitializeSid(
            core::ptr::addr_of_mut!(NtAuthority),
            1 as BYTE,
            SECURITY_ANONYMOUS_LOGON_RID as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as DWORD,
            core::ptr::addr_of_mut!(AnonymousSid),
        ) == 0
        {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to allocate Anonymous SID (error %lu)\n", ErrCode);
            break 'quit;
        }

        if AllocateAndInitializeSid(
            core::ptr::addr_of_mut!(NtAuthority),
            2 as BYTE,
            SECURITY_BUILTIN_DOMAIN_RID as DWORD,
            DOMAIN_ALIAS_RID_ADMINS as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as DWORD,
            core::ptr::addr_of_mut!(AdminsSid),
        ) == 0
        {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to allocate Admins SID (error %lu)\n", ErrCode);
            break 'quit;
        }

        AbsSD = HeapAlloc(
            GetProcessHeap(),
            HEAP_ZERO_MEMORY as DWORD,
            core::mem::size_of::<_SECURITY_DESCRIPTOR>() as SIZE_T,
        ) as PSECURITY_DESCRIPTOR;
        if AbsSD.is_null() {
            ErrCode = ERROR_OUTOFMEMORY as DWORD;
            ERR!("rpcrt4_create_pipe_security(): Failed to allocate absolute SD\n");
            break 'quit;
        }

        if InitializeSecurityDescriptor(AbsSD, SECURITY_DESCRIPTOR_REVISION as DWORD) == 0 {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to create absolute SD (error %lu)\n", ErrCode);
            break 'quit;
        }

        DaclSize = (core::mem::size_of::<ACL>()
            + core::mem::size_of::<ACCESS_ALLOWED_ACE>()
            + RtlLengthSid(EveryoneSid) as usize
            + core::mem::size_of::<ACCESS_ALLOWED_ACE>()
            + RtlLengthSid(AnonymousSid) as usize
            + core::mem::size_of::<ACCESS_ALLOWED_ACE>()
            + RtlLengthSid(AdminsSid) as usize) as ULONG;

        Dacl = HeapAlloc(
            GetProcessHeap(),
            HEAP_ZERO_MEMORY as DWORD,
            DaclSize as SIZE_T,
        ) as PACL;
        if Dacl.is_null() {
            ErrCode = ERROR_OUTOFMEMORY as DWORD;
            ERR!("rpcrt4_create_pipe_security(): Failed to allocate DACL\n");
            break 'quit;
        }

        if InitializeAcl(Dacl, DaclSize as DWORD, ACL_REVISION as DWORD) == 0 {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to create DACL (error %lu)\n", ErrCode);
            break 'quit;
        }

        if AddAccessAllowedAce(
            Dacl,
            ACL_REVISION as DWORD,
            (GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE | READ_CONTROL) as DWORD,
            EveryoneSid,
        ) == 0
        {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to set up ACE for Everyone SID (error %lu)\n", ErrCode);
            break 'quit;
        }

        if AddAccessAllowedAce(
            Dacl,
            ACL_REVISION as DWORD,
            (GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE | READ_CONTROL) as DWORD,
            AnonymousSid,
        ) == 0
        {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to set up ACE for Anonymous SID (error %lu)\n", ErrCode);
            break 'quit;
        }

        if AddAccessAllowedAce(
            Dacl,
            ACL_REVISION as DWORD,
            GENERIC_ALL as DWORD,
            AdminsSid,
        ) == 0
        {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to set up ACE for Admins SID (error %lu)\n", ErrCode);
            break 'quit;
        }

        if SetSecurityDescriptorDacl(AbsSD, (TRUE) as BOOL, Dacl, (FALSE) as BOOL) == 0 {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to set DACL to absolute SD (error %lu)\n", ErrCode);
            break 'quit;
        }

        if SetSecurityDescriptorOwner(AbsSD, AdminsSid, (FALSE) as BOOL) == 0 {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to set SD owner (error %lu)\n", ErrCode);
            break 'quit;
        }

        if SetSecurityDescriptorGroup(AbsSD, AdminsSid, (FALSE) as BOOL) == 0 {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to set SD group (error %lu)\n", ErrCode);
            break 'quit;
        }

        if MakeSelfRelativeSD(AbsSD, core::ptr::null_mut(), core::ptr::addr_of_mut!(RelSDSize)) != 0
            || (GetLastError() != (ERROR_INSUFFICIENT_BUFFER as DWORD))
        {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): error %lu, expected ERROR_INSUFFICIENT_BUFFER\n", ErrCode);
            break 'quit;
        }

        RelSD = HeapAlloc(
            GetProcessHeap(),
            HEAP_ZERO_MEMORY as DWORD,
            RelSDSize as SIZE_T,
        ) as PSECURITY_DESCRIPTOR;
        if RelSD.is_null() {
            ErrCode = ERROR_OUTOFMEMORY as DWORD;
            ERR!("rpcrt4_create_pipe_security(): Failed to allocate relative SD\n");
            break 'quit;
        }

        if MakeSelfRelativeSD(AbsSD, RelSD, core::ptr::addr_of_mut!(RelSDSize)) == 0 {
            ErrCode = GetLastError();
            ERR!("rpcrt4_create_pipe_security(): Failed to allocate relative SD (error %lu)\n", ErrCode);
            HeapFree(GetProcessHeap(), 0 as DWORD, RelSD as PVOID);
            break 'quit;
        }

        *SecDesc = RelSD;
        ErrCode = ERROR_SUCCESS as DWORD;
    }

    if !EveryoneSid.is_null() {
        FreeSid(EveryoneSid);
    }

    if !AnonymousSid.is_null() {
        FreeSid(AnonymousSid);
    }

    if !AdminsSid.is_null() {
        FreeSid(AdminsSid);
    }

    if !Dacl.is_null() {
        HeapFree(GetProcessHeap(), 0 as DWORD, Dacl as PVOID);
    }

    if !AbsSD.is_null() {
        HeapFree(GetProcessHeap(), 0 as DWORD, AbsSD as PVOID);
    }

    return ErrCode;
}

unsafe extern "C" fn rpcrt4_conn_create_pipe(conn: *mut RpcConnection) -> RPC_STATUS {
    let connection: *mut RpcConnection_np = conn as *mut RpcConnection_np;
    let mut ErrCode: DWORD = 0;
    let mut SecurityAttributes: SECURITY_ATTRIBUTES = core::mem::zeroed();
    let mut PipeSecDesc: PSECURITY_DESCRIPTOR = core::ptr::null_mut();

    TRACE!("listening on %s\n", (*connection).listen_pipe);

    ErrCode = rpcrt4_create_pipe_security(core::ptr::addr_of_mut!(PipeSecDesc));
    if ErrCode != ERROR_SUCCESS as DWORD {
        ERR!("rpcrt4_conn_create_pipe(): Pipe security descriptor creation failed\n");
        return RPC_S_CANT_CREATE_ENDPOINT as RPC_STATUS;
    }

    SecurityAttributes.nLength = core::mem::size_of::<SECURITY_ATTRIBUTES>() as DWORD;
    SecurityAttributes.lpSecurityDescriptor = PipeSecDesc as LPVOID;
    SecurityAttributes.bInheritHandle = FALSE as BOOL;

    (*connection).pipe = CreateNamedPipeA(
        (*connection).listen_pipe as LPCSTR,
        (PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED) as DWORD,
        (PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE) as DWORD,
        PIPE_UNLIMITED_INSTANCES as DWORD,
        RPC_MAX_PACKET_SIZE as DWORD,
        RPC_MAX_PACKET_SIZE as DWORD,
        5000 as DWORD,
        core::ptr::addr_of_mut!(SecurityAttributes),
    );
    HeapFree(GetProcessHeap(), 0 as DWORD, PipeSecDesc as PVOID);
    if (*connection).pipe == INVALID_HANDLE_VALUE {
        WARN!("CreateNamedPipe failed with error %ld\n", GetLastError());
        if GetLastError() == ERROR_FILE_EXISTS as DWORD {
            return RPC_S_DUPLICATE_ENDPOINT as RPC_STATUS;
        } else {
            return RPC_S_CANT_CREATE_ENDPOINT as RPC_STATUS;
        }
    }

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_conn_open_pipe(
    mut Connection: *mut RpcConnection,
    mut pname: LPCSTR,
    mut wait: BOOL,
) -> RPC_STATUS {
    let mut npc: *mut RpcConnection_np = Connection as *mut RpcConnection_np;
    let mut pipe: HANDLE = core::ptr::null_mut();
    let mut err: DWORD = 0;
    let mut dwMode: DWORD = 0;

    loop {
        let mut dwFlags: DWORD = 0 as DWORD;
        if !(*Connection).QOS.is_null() {
            dwFlags = SECURITY_SQOS_PRESENT as DWORD;
            let __sw = (*(*(*Connection).QOS).qos).ImpersonationType;
            if __sw == RPC_C_IMP_LEVEL_DEFAULT {
                /* FIXME: what to do here? */
            } else if __sw == RPC_C_IMP_LEVEL_ANONYMOUS {
                dwFlags |= SECURITY_ANONYMOUS as DWORD;
            } else if __sw == RPC_C_IMP_LEVEL_IDENTIFY {
                dwFlags |= SECURITY_IDENTIFICATION as DWORD;
            } else if __sw == RPC_C_IMP_LEVEL_IMPERSONATE {
                dwFlags |= SECURITY_IMPERSONATION as DWORD;
            } else if __sw == RPC_C_IMP_LEVEL_DELEGATE {
                dwFlags |= SECURITY_DELEGATION as DWORD;
            }
            if (*(*(*Connection).QOS).qos).IdentityTracking == RPC_C_QOS_IDENTITY_DYNAMIC {
                dwFlags |= SECURITY_CONTEXT_TRACKING as DWORD;
            }
        }
        pipe = CreateFileA(
            pname,
            (GENERIC_READ | GENERIC_WRITE) as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
            OPEN_EXISTING as DWORD,
            dwFlags | FILE_FLAG_OVERLAPPED as DWORD,
            core::ptr::null_mut(),
        );
        if pipe != INVALID_HANDLE_VALUE {
            break;
        }
        err = GetLastError();
        if err == ERROR_PIPE_BUSY {
            if WaitNamedPipeA(pname, NMPWAIT_USE_DEFAULT_WAIT as DWORD) != 0 {
                continue;
            }
            return (RPC_S_SERVER_TOO_BUSY) as RPC_STATUS;
        } else if err == ERROR_BAD_NETPATH {
            return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
        }
        if wait == 0 || WaitNamedPipeA(pname, NMPWAIT_WAIT_FOREVER as DWORD) == 0 {
            err = GetLastError();
            WARN!("connection failed, error=%lx\n", err);
            return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
        }
    }

    /* success */
    /* pipe is connected; change to message-read mode. */
    dwMode = PIPE_READMODE_MESSAGE as DWORD;
    SetNamedPipeHandleState(
        pipe,
        core::ptr::addr_of_mut!(dwMode),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    (*npc).pipe = pipe;

    return RPC_S_OK;
}

unsafe extern "C" fn ncalrpc_pipe_name(endpoint: *const i8) -> *mut i8 {
    static prefix: [u8; 15] = *b"\\\\.\\pipe\\lrpc\\\0";
    let mut pipe_name: *mut i8 = core::ptr::null_mut();

    pipe_name = I_RpcAllocate(
        ((core::mem::size_of::<[u8; 15]>()).wrapping_add(strlen(endpoint) as usize)) as _,
    ) as *mut i8;
    strcat(
        strcpy(pipe_name, prefix.as_ptr() as *const i8),
        endpoint,
    );
    return pipe_name;
}

unsafe extern "C" fn rpcrt4_ncalrpc_open(Connection: *mut RpcConnection) -> RPC_STATUS {
    let npc: *mut RpcConnection_np = Connection as *mut RpcConnection_np;
    let mut r: RPC_STATUS;
    let mut pname: LPSTR;

    /* already connected? */
    if !(*npc).pipe.is_null() {
        return RPC_S_OK;
    }

    pname = ncalrpc_pipe_name((*Connection).Endpoint as *const ::core::ffi::c_char) as LPSTR;
    r = rpcrt4_conn_open_pipe(Connection, pname as LPCSTR, (TRUE) as BOOL);
    I_RpcFree(pname as *mut ::core::ffi::c_void);

    return r;
}

unsafe extern "C" fn rpcrt4_protseq_ncalrpc_open_endpoint(
    mut protseq: *mut RpcServerProtseq,
    mut endpoint: *const ::core::ffi::c_char,
) -> RPC_STATUS {
    let mut r: RPC_STATUS = 0;
    let mut Connection: *mut RpcConnection = ::core::ptr::null_mut::<RpcConnection>();
    let mut generated_endpoint: [::core::ffi::c_char; 22] =
        [0; 22];
    if endpoint.is_null() {
        static mut lrpc_nameless_id: LONG = 0;
        let mut process_id: DWORD = GetCurrentProcessId();
        let mut id: ULONG = InterlockedIncrement(
            &raw mut lrpc_nameless_id as *mut ::core::ffi::c_long,
        ) as ULONG;
        snprintf(
            &raw mut generated_endpoint as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t,
            b"LRPC%08lx.%08lx\0" as *const u8 as *const ::core::ffi::c_char,
            process_id,
            id,
        );
        endpoint = &raw mut generated_endpoint as *mut ::core::ffi::c_char;
    }
    r = RPCRT4_CreateConnection(
        &raw mut Connection,
        (TRUE) as BOOL,
        (*protseq).Protseq as LPCSTR,
        ::core::ptr::null::<CHAR>(),
        endpoint as LPCSTR,
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null_mut::<RpcAuthInfo>(),
        ::core::ptr::null_mut::<RpcQualityOfService>(),
        ::core::ptr::null::<WCHAR>(),
    );
    if r != RPC_S_OK as RPC_STATUS {
        return r;
    }
    (*(Connection as *mut RpcConnection_np)).listen_pipe =
        ncalrpc_pipe_name((*Connection).Endpoint as *const ::core::ffi::c_char);
    r = rpcrt4_conn_create_pipe(Connection);

    EnterCriticalSection(&raw mut (*protseq).cs);
    list_add_head(
        &raw mut (*protseq).listeners,
        &raw mut (*Connection).protseq_entry,
    );
    (*Connection).protseq = protseq as *mut _RpcServerProtseq;
    LeaveCriticalSection(&raw mut (*protseq).cs);

    return r;
}

unsafe extern "C" fn ncacn_pipe_name(
    mut server: *const c_char,
    mut endpoint: *const c_char,
) -> *mut c_char {
    static mut prefix: [c_char; 3] = [b'\\' as c_char, b'\\' as c_char, 0];
    static mut local: [c_char; 2] = [b'.' as c_char, 0];
    let mut ComputerName: [c_char; (MAX_COMPUTERNAME_LENGTH + 1) as _] =
        [0; (MAX_COMPUTERNAME_LENGTH + 1) as _];
    let mut bufLen: DWORD = ARRAY_SIZE!(ComputerName);
    let mut pipe_name: *mut c_char;

    if !server.is_null() && *server as c_int != 0 as c_int {
        /* Trim any leading UNC server prefix. */
        if *server.offset(0 as isize) as c_int == b'\\' as c_int
            && *server.offset(1 as isize) as c_int == b'\\' as c_int
        {
            server = server.offset(2 as isize);
        }

        /* If the server represents the local computer, use instead
         * the local prefix to avoid a round in UNC name resolution. */
        if GetComputerNameA(
            core::ptr::addr_of_mut!(ComputerName) as LPSTR,
            core::ptr::addr_of_mut!(bufLen),
        ) != 0
            && (stricmp(
                core::ptr::addr_of_mut!(ComputerName) as *mut c_char,
                server,
            ) == 0 as c_int)
        {
            server = core::ptr::addr_of!(local) as *const c_char;
        }
    } else {
        server = core::ptr::addr_of!(local) as *const c_char;
    }

    /* protseq=ncacn_np: named pipes */
    pipe_name = I_RpcAllocate(
        (core::mem::size_of::<[c_char; 3]>() + strlen(server) as usize
            + strlen(endpoint) as usize) as c_uint,
    ) as *mut c_char;
    strcpy(pipe_name, core::ptr::addr_of!(prefix) as *const c_char);
    strcat(pipe_name, server);
    strcat(pipe_name, endpoint);
    return pipe_name;
}

unsafe extern "C" fn rpcrt4_ncacn_np_open(Connection: *mut RpcConnection) -> RPC_STATUS {
    let npc: *mut RpcConnection_np = Connection as *mut RpcConnection_np;
    let mut r: RPC_STATUS;
    let mut pname: LPSTR;

    /* already connected? */
    if !(*npc).pipe.is_null() {
        return RPC_S_OK as RPC_STATUS;
    }

    pname = ncacn_pipe_name(
        (*Connection).NetworkAddr as *const ::core::ffi::c_char,
        (*Connection).Endpoint as *const ::core::ffi::c_char,
    ) as LPSTR;
    r = rpcrt4_conn_open_pipe(Connection, pname as LPCSTR, FALSE as BOOL);
    I_RpcFree(pname as *mut ::core::ffi::c_void);

    return r;
}

unsafe extern "C" fn rpcrt4_protseq_ncacn_np_open_endpoint(
    mut protseq: *mut RpcServerProtseq,
    mut endpoint: *const ::core::ffi::c_char,
) -> RPC_STATUS {
    let mut r: RPC_STATUS = 0;
    let mut Connection: *mut RpcConnection = core::ptr::null_mut();
    let mut generated_endpoint: [::core::ffi::c_char; 26] =
        [0 as ::core::ffi::c_char; 26];
    if endpoint.is_null() {
        static mut np_nameless_id: LONG = 0;
        let mut process_id: DWORD = GetCurrentProcessId();
        let mut id: ULONG = InterlockedExchangeAdd(
            core::ptr::addr_of_mut!(np_nameless_id) as *mut ::core::ffi::c_long,
            1 as ::core::ffi::c_long,
        ) as ULONG;
        snprintf(
            core::ptr::addr_of_mut!(generated_endpoint) as *mut ::core::ffi::c_char,
            core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t,
            b"\\\\pipe\\\\%08lx.%03lx\0" as *const u8 as *const ::core::ffi::c_char,
            process_id,
            id,
        );
        endpoint = core::ptr::addr_of_mut!(generated_endpoint) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_char;
    }
    r = RPCRT4_CreateConnection(
        core::ptr::addr_of_mut!(Connection),
        (TRUE) as BOOL,
        (*protseq).Protseq as LPCSTR,
        core::ptr::null::<CHAR>(),
        endpoint as LPCSTR,
        core::ptr::null::<WCHAR>(),
        core::ptr::null_mut::<RpcAuthInfo>(),
        core::ptr::null_mut::<RpcQualityOfService>(),
        core::ptr::null::<WCHAR>(),
    );
    if r != RPC_S_OK {
        return r;
    }
    let ref mut fresh33 = (*(Connection as *mut RpcConnection_np)).listen_pipe;
    *fresh33 = ncacn_pipe_name(
        core::ptr::null::<::core::ffi::c_char>(),
        (*Connection).Endpoint as *const ::core::ffi::c_char,
    );
    r = rpcrt4_conn_create_pipe(Connection);

    EnterCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));
    list_add_head(
        core::ptr::addr_of_mut!((*protseq).listeners),
        core::ptr::addr_of_mut!((*Connection).protseq_entry),
    );
    (*Connection).protseq = protseq as *mut _RpcServerProtseq;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));

    return r;
}

unsafe extern "C" fn rpcrt4_conn_np_handoff(old_npc: *mut RpcConnection_np, new_npc: *mut RpcConnection_np) {
    /* because of the way named pipes work, we'll transfer the connected pipe
     * to the child, then reopen the server binding to continue listening */

    (*new_npc).pipe = (*old_npc).pipe;
    (*old_npc).pipe = core::ptr::null_mut();
    assert!((((*old_npc).listen_event.is_null() as ::core::ffi::c_int) != 0));
}

unsafe extern "C" fn rpcrt4_ncacn_np_handoff(old_conn: *mut RpcConnection, new_conn: *mut RpcConnection) -> RPC_STATUS {
    let mut len: DWORD = (MAX_COMPUTERNAME_LENGTH + 1) as DWORD;
    let mut status: RPC_STATUS = 0;
    rpcrt4_conn_np_handoff(
        old_conn as *mut RpcConnection_np,
        new_conn as *mut RpcConnection_np,
    );
    status = rpcrt4_conn_create_pipe(old_conn);

    /* Store the local computer name as the NetworkAddr for ncacn_np as long as
     * we don't support named pipes over the network. */
    (*new_conn).NetworkAddr = malloc(len as usize) as LPSTR;
    if GetComputerNameA((*new_conn).NetworkAddr, core::ptr::addr_of_mut!(len)) == 0 {
        ERR!(
            "Failed to retrieve the computer name, error %lu\n",
            GetLastError()
        );
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }

    return status;
}

unsafe extern "C" fn is_pipe_listening(pipe_name: *const i8) -> RPC_STATUS {
    if WaitNamedPipeA(pipe_name as LPCSTR, 1) != 0 {
        RPC_S_OK
    } else {
        (RPC_S_NOT_LISTENING as i32)
    }
}

unsafe extern "C" fn rpcrt4_ncacn_np_is_server_listening(endpoint: *const core::ffi::c_char) -> RPC_STATUS {
    let mut pipe_name: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut status: RPC_STATUS;
    pipe_name = ncacn_pipe_name(core::ptr::null(), endpoint);
    status = is_pipe_listening(pipe_name);
    I_RpcFree(pipe_name as *mut core::ffi::c_void);
    return status;
}

unsafe extern "C" fn rpcrt4_ncalrpc_np_is_server_listening(endpoint: *const core::ffi::c_char) -> RPC_STATUS {
    let mut pipe_name: *mut core::ffi::c_char;
    let mut status: RPC_STATUS;
    pipe_name = ncalrpc_pipe_name(endpoint);
    status = is_pipe_listening(pipe_name);
    I_RpcFree(pipe_name as *mut core::ffi::c_void);
    return status;
}

unsafe extern "C" fn rpcrt4_ncalrpc_handoff(old_conn: *mut RpcConnection, new_conn: *mut RpcConnection) -> RPC_STATUS {
    let mut len: DWORD = MAX_COMPUTERNAME_LENGTH + 1;
    let mut status: RPC_STATUS = 0;

    TRACE!("%s\n", (*old_conn).Endpoint);

    rpcrt4_conn_np_handoff(old_conn as *mut RpcConnection_np, new_conn as *mut RpcConnection_np);
    status = rpcrt4_conn_create_pipe(old_conn);

    /* Store the local computer name as the NetworkAddr for ncalrpc. */
    (*new_conn).NetworkAddr = malloc(len as usize) as LPSTR;
    if GetComputerNameA((*new_conn).NetworkAddr, core::ptr::addr_of_mut!(len)) == 0 {
        ERR!("Failed to retrieve the computer name, error %lu\n", GetLastError());
        return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
    }

    return status;
}

unsafe extern "C" fn rpcrt4_conn_np_read(conn: *mut RpcConnection, buffer: *mut core::ffi::c_void, count: core::ffi::c_uint) -> core::ffi::c_int {
    let connection: *mut RpcConnection_np = conn as *mut RpcConnection_np;
    let mut event: HANDLE;
    let mut status: NTSTATUS;

    event = get_np_event(connection);
    if event.is_null() {
        return -1;
    }

    if (*connection).read_closed != 0 {
        status = STATUS_CANCELLED;
    } else {
        status = NtReadFile(
            (*connection).pipe,
            event,
            None,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*connection).io_status),
            buffer as PVOID,
            count as ULONG,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }
    if status == STATUS_PENDING {
        /* check read_closed again before waiting to avoid a race */
        if (*connection).read_closed != 0 {
            let mut io_status: _IO_STATUS_BLOCK = core::mem::zeroed();
            NtCancelIoFile((*connection).pipe, core::ptr::addr_of_mut!(io_status));
        }
        WaitForSingleObject(event, INFINITE as DWORD);
        status = (*connection).io_status.__bindgen_anon_1.Status;
    }
    release_np_event(connection, event);
    return (if status != 0 && status != STATUS_BUFFER_OVERFLOW {
        -1
    } else {
        (*connection).io_status.Information as core::ffi::c_int
    }) as core::ffi::c_int;
}

unsafe extern "C" fn rpcrt4_conn_np_write(conn: *mut RpcConnection, buffer: *const core::ffi::c_void, count: u32) -> i32 {
    let connection: *mut RpcConnection_np = conn as *mut RpcConnection_np;
    let mut io_status: _IO_STATUS_BLOCK = core::mem::zeroed();
    let mut event: HANDLE;
    let mut status: NTSTATUS;

    event = get_np_event(connection);
    if event.is_null() {
        return -(1 as i32);
    }

    status = NtWriteFile(
        (*connection).pipe,
        event,
        None,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(io_status),
        buffer as *mut core::ffi::c_void,
        count as ULONG,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if status == STATUS_PENDING {
        WaitForSingleObject(event, INFINITE as DWORD);
        status = io_status.__bindgen_anon_1.Status;
    }
    release_np_event(connection, event);
    if status != 0 {
        return -(1 as i32);
    }

    assert!(io_status.Information == count as ULONG_PTR);
    return count as i32;
}

unsafe extern "C" fn rpcrt4_conn_np_close(conn: *mut RpcConnection) -> ::core::ffi::c_int {
    let connection: *mut RpcConnection_np = conn as *mut RpcConnection_np;
    if !(*connection).pipe.is_null() {
        FlushFileBuffers((*connection).pipe);
        CloseHandle((*connection).pipe);
        (*connection).pipe = core::ptr::null_mut();
    }
    if !(*connection).listen_event.is_null() {
        CloseHandle((*connection).listen_event);
        (*connection).listen_event = core::ptr::null_mut();
    }
    if !(*connection).event_cache.is_null() {
        CloseHandle((*connection).event_cache);
        (*connection).event_cache = core::ptr::null_mut();
    }
    return 0;
}

unsafe extern "C" fn rpcrt4_conn_np_close_read(conn: *mut RpcConnection) {
    let connection: *mut RpcConnection_np = conn as *mut RpcConnection_np;
    let mut io_status: _IO_STATUS_BLOCK = core::mem::zeroed();
    (*connection).read_closed = (TRUE as i32);
    NtCancelIoFile((*connection).pipe, core::ptr::addr_of_mut!(io_status));
}

unsafe extern "C" fn rpcrt4_conn_np_cancel_call(conn: *mut RpcConnection) {
    let connection: *mut RpcConnection_np = conn as *mut RpcConnection_np;
    CancelIoEx((*connection).pipe, core::ptr::null_mut());
}

unsafe extern "C" fn rpcrt4_conn_np_wait_for_incoming_data(conn: *mut RpcConnection) -> i32 {
    return rpcrt4_conn_np_read(conn, core::ptr::null_mut(), 0);
}

unsafe extern "C" fn rpcrt4_ncacn_np_get_top_of_tower(
    mut tower_data: *mut ::core::ffi::c_uchar,
    mut networkaddr: *const ::core::ffi::c_char,
    mut endpoint: *const ::core::ffi::c_char,
) -> size_t {
    let mut smb_floor: *mut twr_empty_floor_t = ::core::ptr::null_mut::<twr_empty_floor_t>();
    let mut nb_floor: *mut twr_empty_floor_t = ::core::ptr::null_mut::<twr_empty_floor_t>();
    let mut size: size_t = 0;
    let mut networkaddr_size: size_t = 0;
    let mut endpoint_size: size_t = 0;
    WINE_TRACE!("(%p, %s, %s)\n", tower_data, networkaddr, endpoint);
    networkaddr_size = if !networkaddr.is_null() {
        strlen(networkaddr) + 1
    } else {
        1
    };
    endpoint_size = if !endpoint.is_null() {
        strlen(endpoint) + 1
    } else {
        1
    };
    size = (::core::mem::size_of::<twr_empty_floor_t>() as usize)
        .wrapping_add(endpoint_size as usize)
        .wrapping_add(::core::mem::size_of::<twr_empty_floor_t>() as usize)
        .wrapping_add(networkaddr_size as usize) as size_t;
    if tower_data.is_null() {
        return size;
    }
    smb_floor = tower_data as *mut twr_empty_floor_t;
    tower_data = tower_data.offset(::core::mem::size_of::<twr_empty_floor_t>() as usize as isize);
    (*smb_floor).count_lhs = ::core::mem::size_of::<u_int8>() as u_int16;
    (*smb_floor).protid = EPM_PROTOCOL_SMB as u_int8;
    (*smb_floor).count_rhs = endpoint_size as u_int16;
    if !endpoint.is_null() {
        memcpy(
            tower_data as *mut ::core::ffi::c_void,
            endpoint as *const ::core::ffi::c_void,
            endpoint_size,
        );
    } else {
        *tower_data.offset(0 as isize) = 0 as ::core::ffi::c_uchar;
    }
    tower_data = tower_data.offset(endpoint_size as isize);
    nb_floor = tower_data as *mut twr_empty_floor_t;
    tower_data = tower_data.offset(::core::mem::size_of::<twr_empty_floor_t>() as usize as isize);
    (*nb_floor).count_lhs = ::core::mem::size_of::<u_int8>() as u_int16;
    (*nb_floor).protid = EPM_PROTOCOL_NETBIOS as u_int8;
    (*nb_floor).count_rhs = networkaddr_size as u_int16;
    if !networkaddr.is_null() {
        memcpy(
            tower_data as *mut ::core::ffi::c_void,
            networkaddr as *const ::core::ffi::c_void,
            networkaddr_size,
        );
    } else {
        *tower_data.offset(0 as isize) = 0 as ::core::ffi::c_uchar;
    }
    return size;
}

unsafe extern "C" fn rpcrt4_ncacn_np_parse_top_of_tower(
    mut tower_data: *const c_uchar,
    mut tower_size: size_t,
    mut networkaddr: *mut *mut c_char,
    mut endpoint: *mut *mut c_char,
) -> RPC_STATUS {
    let mut smb_floor: *const twr_empty_floor_t = tower_data as *const twr_empty_floor_t;
    let mut nb_floor: *const twr_empty_floor_t = core::ptr::null::<twr_empty_floor_t>();

    if tower_size < core::mem::size_of::<twr_empty_floor_t>() as size_t {
        return (EPT_S_NOT_REGISTERED) as RPC_STATUS;
    }

    tower_data = tower_data.offset(core::mem::size_of::<twr_empty_floor_t>() as usize as isize);
    tower_size = tower_size.wrapping_sub(core::mem::size_of::<twr_empty_floor_t>() as usize as size_t);

    if (*smb_floor).count_lhs as size_t != core::mem::size_of::<u_int8>() as size_t
        || (*smb_floor).protid as c_int != EPM_PROTOCOL_SMB as c_int
        || (*smb_floor).count_rhs as size_t > tower_size
        || *tower_data.offset(
            (((*smb_floor).count_rhs as c_int) - 1 as c_int) as isize,
        ) as c_int
            != '\0' as c_int
    {
        return (EPT_S_NOT_REGISTERED) as RPC_STATUS;
    }

    if !endpoint.is_null() {
        *endpoint = I_RpcAllocate((*smb_floor).count_rhs as c_uint) as *mut c_char;
        if (*endpoint).is_null() {
            return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
        }
        memcpy(
            *endpoint as *mut c_void,
            tower_data as *const c_void,
            (*smb_floor).count_rhs as size_t,
        );
    }
    tower_data = tower_data.offset((*smb_floor).count_rhs as c_int as isize);
    tower_size = tower_size.wrapping_sub((*smb_floor).count_rhs as size_t);

    if tower_size < core::mem::size_of::<twr_empty_floor_t>() as size_t {
        return (EPT_S_NOT_REGISTERED) as RPC_STATUS;
    }

    nb_floor = tower_data as *const twr_empty_floor_t;

    tower_data = tower_data.offset(core::mem::size_of::<twr_empty_floor_t>() as usize as isize);
    tower_size = tower_size.wrapping_sub(core::mem::size_of::<twr_empty_floor_t>() as usize as size_t);

    if (*nb_floor).count_lhs as size_t != core::mem::size_of::<u_int8>() as size_t
        || (*nb_floor).protid as c_int != EPM_PROTOCOL_NETBIOS as c_int
        || (*nb_floor).count_rhs as size_t > tower_size
        || *tower_data.offset(
            (((*nb_floor).count_rhs as c_int) - 1 as c_int) as isize,
        ) as c_int
            != '\0' as c_int
    {
        return (EPT_S_NOT_REGISTERED) as RPC_STATUS;
    }

    if !networkaddr.is_null() {
        *networkaddr = I_RpcAllocate((*nb_floor).count_rhs as c_uint) as *mut c_char;
        if (*networkaddr).is_null() {
            if !endpoint.is_null() {
                I_RpcFree(*endpoint as *mut c_void);
                *endpoint = core::ptr::null_mut::<c_char>();
            }
            return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
        }
        memcpy(
            *networkaddr as *mut c_void,
            tower_data as *const c_void,
            (*nb_floor).count_rhs as size_t,
        );
    }

    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_conn_np_impersonate_client(conn: *mut RpcConnection) -> RPC_STATUS {
    let npc: *mut RpcConnection_np = conn as *mut RpcConnection_np;
    let mut ret: BOOL;

    if !(*conn).AuthInfo.is_null() && SecIsValidHandle!(core::ptr::addr_of_mut!((*conn).ctx)) != 0 {
        return RPCRT4_default_impersonate_client(conn);
    }

    ret = ImpersonateNamedPipeClient((*npc).pipe);
    if ret == 0 {
        let error: DWORD = GetLastError();
        ERR!("ImpersonateNamedPipeClient failed with error %lu\n", error);
        match error {
            ERROR_CANNOT_IMPERSONATE => {
                return (RPC_S_NO_CONTEXT_AVAILABLE) as RPC_STATUS;
            }
            // The C returns success here; report the failure.
            _ => return error as RPC_STATUS,
        }
    }
    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_conn_np_revert_to_self(conn: *mut RpcConnection) -> RPC_STATUS {
    let mut ret: BOOL;

    if !(*conn).AuthInfo.is_null() && SecIsValidHandle!(core::ptr::addr_of_mut!((*conn).ctx)) != 0 {
        return RPCRT4_default_revert_to_self(conn);
    }

    ret = RevertToSelf();
    if ret == 0 {
        WARN!("RevertToSelf failed with error %lu\n", GetLastError());
        return (RPC_S_NO_CONTEXT_AVAILABLE) as RPC_STATUS;
    }
    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_protseq_np_alloc() -> *mut RpcServerProtseq {
    let mut ps: *mut RpcServerProtseq_np = calloc(1, (core::mem::size_of::<RpcServerProtseq_np>()) as _) as *mut RpcServerProtseq_np;
    if !ps.is_null() {
        (*ps).mgr_event = CreateEventW(core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
    }
    return core::ptr::addr_of_mut!((*ps).common) as *mut RpcServerProtseq;
}

unsafe extern "C" fn rpcrt4_protseq_np_signal_state_changed(protseq: *mut RpcServerProtseq) {
    let npps: *mut RpcServerProtseq_np = (protseq as *mut u8).sub(core::mem::offset_of!(RpcServerProtseq_np, common)) as *mut RpcServerProtseq_np;
    SetEvent((*npps).mgr_event);
}

unsafe extern "C" fn rpcrt4_protseq_np_get_wait_array(protseq: *mut RpcServerProtseq, prev_array: *mut core::ffi::c_void, count: *mut u32) -> *mut core::ffi::c_void {
    let mut objs: *mut HANDLE = prev_array as *mut HANDLE;
    let mut conn: *mut RpcConnection_np;
    let npps: *mut RpcServerProtseq_np = (protseq as *mut u8).sub(core::mem::offset_of!(RpcServerProtseq_np, common)) as *mut RpcServerProtseq_np;

    EnterCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));

    /* open and count connections */
    *count = 1;
    conn = ((*protseq).listeners.next as *mut u8).sub(core::mem::offset_of!(RpcConnection_np, common.protseq_entry)) as *mut RpcConnection_np;
    while core::ptr::addr_of_mut!((*conn).common.protseq_entry) != core::ptr::addr_of_mut!((*protseq).listeners) {
        'body: {
            if (*conn).pipe.is_null() && rpcrt4_conn_create_pipe(core::ptr::addr_of_mut!((*conn).common)) != RPC_S_OK {
                break 'body;
            }
            if (*conn).listen_event.is_null() {
                let mut status: NTSTATUS = 0;
                let mut event: HANDLE = core::ptr::null_mut();

                event = get_np_event(conn);
                if event.is_null() {
                    break 'body;
                }

                status = NtFsControlFile(
                    (*conn).pipe,
                    event,
                    None,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!((*conn).io_status),
                    FSCTL_PIPE_LISTEN,
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null_mut(),
                    0,
                );
                match status {
                    STATUS_SUCCESS | STATUS_PIPE_CONNECTED => {
                        (*conn).io_status.__bindgen_anon_1.Status = status;
                        SetEvent(event);
                    }
                    STATUS_PENDING => {}
                    _ => {
                        ERR!("pipe listen error %lx\n", status);
                        break 'body;
                    }
                }

                (*conn).listen_event = event;
            }
            *count = (*count).wrapping_add(1);
        }
        conn = ((*conn).common.protseq_entry.next as *mut u8).sub(core::mem::offset_of!(RpcConnection_np, common.protseq_entry)) as *mut RpcConnection_np;
    }

    /* make array of connections */
    objs = realloc(objs as *mut core::ffi::c_void, (*count as usize) * core::mem::size_of::<HANDLE>()) as *mut HANDLE;
    if objs.is_null() {
        ERR!("couldn't allocate objs\n");
        LeaveCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));
        return core::ptr::null_mut();
    }

    *objs.offset(0 as isize) = (*npps).mgr_event;
    *count = 1;
    conn = ((*protseq).listeners.next as *mut u8).sub(core::mem::offset_of!(RpcConnection_np, common.protseq_entry)) as *mut RpcConnection_np;
    while core::ptr::addr_of_mut!((*conn).common.protseq_entry) != core::ptr::addr_of_mut!((*protseq).listeners) {
        if !(*conn).listen_event.is_null() {
            let fresh31 = *count;
            *count = (*count).wrapping_add(1);
            *objs.offset(fresh31 as isize) = (*conn).listen_event;
        }
        conn = ((*conn).common.protseq_entry.next as *mut u8).sub(core::mem::offset_of!(RpcConnection_np, common.protseq_entry)) as *mut RpcConnection_np;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));
    return objs as *mut core::ffi::c_void;
}

unsafe extern "C" fn rpcrt4_protseq_np_free_wait_array(
    mut protseq: *mut RpcServerProtseq,
    mut array: *mut core::ffi::c_void,
) {
    free(array);
}

unsafe extern "C" fn rpcrt4_protseq_np_wait_for_new_connection(protseq: *mut RpcServerProtseq, count: ::core::ffi::c_uint, wait_array: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    let mut b_handle: HANDLE = core::ptr::null_mut();
    let mut objs: *mut HANDLE = wait_array as *mut HANDLE;
    let mut res: DWORD = 0;
    let mut cconn: *mut RpcConnection = core::ptr::null_mut();
    let mut conn: *mut RpcConnection_np = core::ptr::null_mut();

    if objs.is_null() {
        return -1;
    }

    loop {
        res = WaitForMultipleObjectsEx(count as DWORD, objs, (FALSE) as BOOL, INFINITE, (TRUE) as BOOL);
        if !(res == WAIT_IO_COMPLETION) {
            break;
        }
    }

    if res == WAIT_OBJECT_0 {
        return 0;
    } else if res == WAIT_FAILED {
        ERR!("wait failed with error %ld\n", GetLastError());
        return -1;
    } else {
        b_handle = *objs.offset(res.wrapping_sub(WAIT_OBJECT_0) as isize);
        EnterCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));
        conn = ((*protseq).listeners.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(RpcConnection_np, common.protseq_entry) as isize),
        ) as *mut RpcConnection_np;
        while core::ptr::addr_of_mut!((*conn).common.protseq_entry) != core::ptr::addr_of_mut!((*protseq).listeners) {
            if b_handle == (*conn).listen_event {
                release_np_event(conn, (*conn).listen_event);
                (*conn).listen_event = core::ptr::null_mut();
                if (*conn).io_status.__bindgen_anon_1.Status == STATUS_SUCCESS
                    || (*conn).io_status.__bindgen_anon_1.Status == STATUS_PIPE_CONNECTED
                {
                    cconn = rpcrt4_spawn_connection(core::ptr::addr_of_mut!((*conn).common));
                } else {
                    ERR!("listen failed %lx\n", (*conn).io_status.__bindgen_anon_1.Status);
                }
                break;
            } else {
                conn = ((*conn).common.protseq_entry.next as *mut ::core::ffi::c_char).offset(
                    -(core::mem::offset_of!(RpcConnection_np, common.protseq_entry) as isize),
                ) as *mut RpcConnection_np;
            }
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));
        if cconn.is_null() {
            ERR!("failed to locate connection for handle %p\n", b_handle);
            return -1;
        }
        RPCRT4_new_client(cconn);
        return 1;
    }
}
unsafe extern "C" fn rpcrt4_ncalrpc_get_top_of_tower(
    mut tower_data: *mut c_uchar,
    networkaddr: *const c_char,
    endpoint: *const c_char,
) -> size_t {
    let mut pipe_floor: *mut twr_empty_floor_t;
    let mut size: size_t;
    let mut endpoint_size: size_t;

    endpoint_size = strlen(endpoint) + 1;
    size = core::mem::size_of::<twr_empty_floor_t>() + endpoint_size;

    if tower_data.is_null() {
        return size;
    }

    pipe_floor = tower_data as *mut twr_empty_floor_t;

    tower_data = tower_data.offset(core::mem::size_of::<twr_empty_floor_t>() as isize);

    (*pipe_floor).count_lhs = core::mem::size_of::<u_int8>() as u_int16;
    (*pipe_floor).protid = EPM_PROTOCOL_PIPE as u_int8;
    (*pipe_floor).count_rhs = endpoint_size as u_int16;

    memcpy(
        tower_data as *mut c_void,
        endpoint as *const c_void,
        endpoint_size,
    );

    return size;
}

unsafe extern "C" fn rpcrt4_ncalrpc_parse_top_of_tower(
    mut tower_data: *const u8,
    mut tower_size: usize,
    mut networkaddr: *mut *mut i8,
    mut endpoint: *mut *mut i8,
) -> RPC_STATUS {
    let pipe_floor: *const twr_empty_floor_t = tower_data as *const twr_empty_floor_t;

    if tower_size < core::mem::size_of::<twr_empty_floor_t>() {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }

    tower_data = tower_data.add(core::mem::size_of::<twr_empty_floor_t>());
    tower_size -= core::mem::size_of::<twr_empty_floor_t>();

    if ((*pipe_floor).count_lhs as usize != core::mem::size_of::<u_int8>())
        || ((*pipe_floor).protid as i32 != (EPM_PROTOCOL_PIPE as i32))
        || ((*pipe_floor).count_rhs as usize > tower_size)
        || (*tower_data.offset(
            ((*pipe_floor).count_rhs as isize) - (1 as isize),
        ) as i32 != '\0' as i32)
    {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }

    if !networkaddr.is_null() {
        *networkaddr = core::ptr::null_mut();
    }

    if !endpoint.is_null() {
        *endpoint = I_RpcAllocate((*pipe_floor).count_rhs as u32) as *mut i8;
        if (*endpoint).is_null() {
            return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
        }
        memcpy(
            *endpoint as *mut core::ffi::c_void,
            tower_data as *const core::ffi::c_void,
            (*pipe_floor).count_rhs as usize,
        );
    }

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_ncalrpc_is_authorized(conn: *mut RpcConnection) -> BOOL {
    (FALSE as i32)
}

unsafe extern "C" fn rpcrt4_ncalrpc_authorize(conn: *mut RpcConnection, first_time: BOOL, in_buffer: *mut u8, in_size: u32, out_buffer: *mut u8, out_size: *mut u32) -> RPC_STATUS {
    *out_size = 0;
    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_ncalrpc_secure_packet(
    conn: *mut RpcConnection,
    dir: secure_packet_direction,
    hdr: *mut RpcPktHdr,
    hdr_size: u32,
    stub_data: *mut u8,
    stub_data_size: u32,
    auth_hdr: *mut RpcAuthVerifier,
    auth_value: *mut u8,
    auth_value_size: u32,
) -> RPC_STATUS {
    RPC_S_OK
}

unsafe extern "C" fn rpcrt4_ncalrpc_inquire_auth_client(
    conn: *mut RpcConnection,
    privs: *mut RPC_AUTHZ_HANDLE,
    server_princ_name: *mut RPC_WSTR,
    authn_level: *mut ULONG,
    authn_svc: *mut ULONG,
    authz_svc: *mut ULONG,
    flags: ULONG,
) -> RPC_STATUS {
    if !privs.is_null() {
        *privs = core::ptr::null_mut();
    }
    if !server_princ_name.is_null() {
        *server_princ_name = core::ptr::null_mut();
    }
    if !authn_level.is_null() {
        *authn_level = RPC_C_AUTHN_LEVEL_PKT_PRIVACY as ULONG;
    }
    if !authn_svc.is_null() {
        *authn_svc = RPC_C_AUTHN_WINNT as ULONG;
    }
    if !authz_svc.is_null() {
        *authz_svc = RPC_C_AUTHZ_NONE as ULONG;
    }
    if flags != 0 {
        FIXME!("flags 0x%lx not implemented\n", flags);
    }

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_ncalrpc_inquire_client_pid(conn: *mut RpcConnection, pid: *mut ULONG) -> RPC_STATUS {
    let connection: *mut RpcConnection_np = conn as *mut RpcConnection_np;

    return if GetNamedPipeClientProcessId((*connection).pipe, pid) != 0 { RPC_S_OK } else { (RPC_S_INVALID_BINDING as i32) };
}

unsafe extern "C" fn rpcrt4_ip_tcp_get_top_of_tower(
    mut tower_data: *mut ::core::ffi::c_uchar,
    mut networkaddr: *const ::core::ffi::c_char,
    mut tcp_protid: ::core::ffi::c_uchar,
    mut endpoint: *const ::core::ffi::c_char,
) -> size_t {
    let mut tcp_floor: *mut twr_tcp_floor_t = core::ptr::null_mut::<twr_tcp_floor_t>();
    let mut ipv4_floor: *mut twr_ipv4_floor_t = core::ptr::null_mut::<twr_ipv4_floor_t>();
    let mut ai: *mut addrinfo = core::ptr::null_mut::<addrinfo>();
    let mut hints: addrinfo = core::mem::zeroed();
    let mut ret: ::core::ffi::c_int = 0;
    let mut size: size_t = core::mem::size_of::<twr_tcp_floor_t>() as size_t
        + core::mem::size_of::<twr_ipv4_floor_t>() as size_t;

    TRACE!(
        "(%p, %s, %s)\n",
        tower_data,
        networkaddr,
        endpoint
    );

    if tower_data.is_null() {
        return size;
    }

    tcp_floor = tower_data as *mut twr_tcp_floor_t;
    tower_data = tower_data.offset(core::mem::size_of::<twr_tcp_floor_t>() as usize as isize);

    ipv4_floor = tower_data as *mut twr_ipv4_floor_t;

    (*tcp_floor).count_lhs = core::mem::size_of::<u_int8>() as u_int16;
    (*tcp_floor).protid = tcp_protid as u_int8;
    (*tcp_floor).count_rhs = core::mem::size_of::<u_int16>() as u_int16;

    (*ipv4_floor).count_lhs = core::mem::size_of::<u_int8>() as u_int16;
    (*ipv4_floor).protid = EPM_PROTOCOL_IP as u_int8;
    (*ipv4_floor).count_rhs = core::mem::size_of::<u_int32>() as u_int16;

    hints.ai_flags = (AI_NUMERICHOST as i32);
    /* FIXME: only support IPv4 at the moment. how is IPv6 represented by the EPM? */
    hints.ai_family = (PF_INET as i32);
    hints.ai_socktype = (SOCK_STREAM as i32);
    hints.ai_protocol = (IPPROTO_TCP as i32);
    hints.ai_addrlen = 0;
    hints.ai_addr = core::ptr::null_mut::<sockaddr>();
    hints.ai_canonname = core::ptr::null_mut::<::core::ffi::c_char>();
    hints.ai_next = core::ptr::null_mut::<addrinfo>();

    static mut wsa_inited: BOOL = 0;
    if wsa_inited == 0 {
        let mut wsadata: WSADATA = core::mem::zeroed();
        WSAStartup(
            MAKEWORD!(2, 2),
            core::ptr::addr_of_mut!(wsadata),
        );
        /* Note: WSAStartup can be called more than once so we don't bother with
         * making accesses to wsa_inited thread-safe */
        wsa_inited = (TRUE as i32);
    }

    ret = getaddrinfo(
        networkaddr as PCSTR,
        endpoint as PCSTR,
        core::ptr::addr_of_mut!(hints),
        core::ptr::addr_of_mut!(ai),
    ) as ::core::ffi::c_int;
    if ret != 0 {
        ret = getaddrinfo(
            b"0.0.0.0\0" as *const u8 as PCSTR,
            endpoint as PCSTR,
            core::ptr::addr_of_mut!(hints),
            core::ptr::addr_of_mut!(ai),
        ) as ::core::ffi::c_int;
        if ret != 0 {
            ERR!(
                "getaddrinfo failed, error %u\n",
                WSAGetLastError()
            );
            return 0;
        }
    }

    if (*ai).ai_family == (PF_INET as i32) {
        let mut sin: *const sockaddr_in = (*ai).ai_addr as *const sockaddr_in;
        (*tcp_floor).port = (*sin).sin_port as u_int16;
        (*ipv4_floor).ipv4addr = (*sin).sin_addr.S_un.S_addr as u_int32;
    } else {
        ERR!(
            "unexpected protocol family %d\n",
            (*ai).ai_family
        );
        freeaddrinfo(ai);
        return 0;
    }

    freeaddrinfo(ai);

    return size;
}

unsafe extern "C" fn rpcrt4_ip_tcp_parse_top_of_tower(
    mut tower_data: *const ::core::ffi::c_uchar,
    mut tower_size: size_t,
    mut networkaddr: *mut *mut ::core::ffi::c_char,
    mut tcp_protid: ::core::ffi::c_uchar,
    mut endpoint: *mut *mut ::core::ffi::c_char,
) -> RPC_STATUS {
    let mut tcp_floor: *const twr_tcp_floor_t = tower_data as *const twr_tcp_floor_t;
    let mut ipv4_floor: *const twr_ipv4_floor_t = ::core::ptr::null::<twr_ipv4_floor_t>();
    let mut in_addr: in_addr = in_addr {
        S_un: in_addr__bindgen_ty_1 { S_un_b: in_addr__bindgen_ty_1__bindgen_ty_1 {
                s_b1: 0,
                s_b2: 0,
                s_b3: 0,
                s_b4: 0,
            },
        },
    };

    TRACE!(
        "(%p, %d, %p, %p)\n",
        tower_data,
        tower_size as ::core::ffi::c_int,
        networkaddr,
        endpoint
    );

    if (tower_size as usize) < ::core::mem::size_of::<twr_tcp_floor_t>() as usize {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }
    tower_data = tower_data.offset(::core::mem::size_of::<twr_tcp_floor_t>() as usize as isize);
    tower_size = (tower_size as ::core::ffi::c_ulonglong).wrapping_sub(
        ::core::mem::size_of::<twr_tcp_floor_t>() as usize as ::core::ffi::c_ulonglong,
    ) as size_t as size_t;
    if (tower_size as usize) < ::core::mem::size_of::<twr_ipv4_floor_t>() as usize {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }
    ipv4_floor = tower_data as *const twr_ipv4_floor_t;
    if (*tcp_floor).count_lhs as usize != ::core::mem::size_of::<u_int8>() as usize
        || (*tcp_floor).protid as ::core::ffi::c_int != tcp_protid as ::core::ffi::c_int
        || (*tcp_floor).count_rhs as usize != ::core::mem::size_of::<u_int16>() as usize
        || (*ipv4_floor).count_lhs as usize != ::core::mem::size_of::<u_int8>() as usize
        || (*ipv4_floor).protid as ::core::ffi::c_int != EPM_PROTOCOL_IP as ::core::ffi::c_int
        || (*ipv4_floor).count_rhs as usize != ::core::mem::size_of::<u_int32>() as usize
    {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }
    if !endpoint.is_null() {
        *endpoint = I_RpcAllocate(6 as ::core::ffi::c_uint)
            as *mut ::core::ffi::c_char;
        if (*endpoint).is_null() {
            return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
        }
        sprintf(
            *endpoint,
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            ntohs((*tcp_floor).port as u_short) as ::core::ffi::c_int,
        );
    }
    if !networkaddr.is_null() {
        *networkaddr = I_RpcAllocate(INET_ADDRSTRLEN as ::core::ffi::c_uint)
            as *mut ::core::ffi::c_char;
        if (*networkaddr).is_null() {
            if !endpoint.is_null() {
                I_RpcFree(*endpoint as *mut ::core::ffi::c_void);
                *endpoint = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
        }
        in_addr.S_un.S_addr = (*ipv4_floor).ipv4addr as ULONG;
        if inet_ntop(
            AF_INET as ::core::ffi::c_int,
            &raw mut in_addr as *const ::core::ffi::c_void,
            *networkaddr,
            INET_ADDRSTRLEN as size_t,
        )
        .is_null()
        {
            ERR!(
                "inet_ntop: %u\n",
                WSAGetLastError()
            );
            I_RpcFree(*networkaddr as *mut ::core::ffi::c_void);
            *networkaddr = ::core::ptr::null_mut::<::core::ffi::c_char>();
            if !endpoint.is_null() {
                I_RpcFree(*endpoint as *mut ::core::ffi::c_void);
                *endpoint = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            return EPT_S_NOT_REGISTERED as RPC_STATUS;
        }
    }

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_sock_wait_init(tcpc: *mut RpcConnection_tcp) -> BOOL {
    static mut wsa_inited: BOOL = 0;
    if wsa_inited == 0 {
        let mut wsadata: WSADATA = core::mem::zeroed();
        WSAStartup(MAKEWORD!(2, 2), core::ptr::addr_of_mut!(wsadata));
        /* Note: WSAStartup can be called more than once so we don't bother with
         * making accesses to wsa_inited thread-safe */
        wsa_inited = (TRUE as i32);
    }
    (*tcpc).sock_event = CreateEventW(
        core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null::<WCHAR>(),
    );
    (*tcpc).cancel_event = CreateEventW(
        core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null::<WCHAR>(),
    );
    if (*tcpc).sock_event.is_null() || (*tcpc).cancel_event.is_null() {
        ERR!("event creation failed\n");
        if !(*tcpc).sock_event.is_null() {
            CloseHandle((*tcpc).sock_event);
        }
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn rpcrt4_sock_wait_for_recv(tcpc: *mut RpcConnection_tcp) -> BOOL {
    let mut wait_handles: [HANDLE; 2] = [core::ptr::null_mut(); 2];
    let mut res: DWORD = 0;
    if WSAEventSelect((*tcpc).sock as SOCKET, (*tcpc).sock_event, (FD_READ | FD_CLOSE) as i32) == SOCKET_ERROR
    {
        ERR!("WSAEventSelect() failed with error %d\n", WSAGetLastError());
        return (FALSE) as BOOL;
    }
    wait_handles[0 as usize] = (*tcpc).sock_event;
    wait_handles[1 as usize] = (*tcpc).cancel_event;
    res = WaitForMultipleObjects(2 as DWORD, wait_handles.as_mut_ptr(), (FALSE) as BOOL, INFINITE as DWORD);
    match res {
        WAIT_OBJECT_0 => {
            return (TRUE) as BOOL;
        }
        _ if res == (WAIT_OBJECT_0 + 1) => {
            return (FALSE) as BOOL;
        }
        _ => {
            ERR!("WaitForMultipleObjects() failed with error %ld\n", GetLastError());
            return (FALSE) as BOOL;
        }
    }
}

unsafe extern "C" fn rpcrt4_sock_wait_for_send(mut tcpc: *mut RpcConnection_tcp) -> BOOL {
    let mut res: DWORD = 0;
    if WSAEventSelect(
        (*tcpc).sock as SOCKET,
        (*tcpc).sock_event,
        (FD_WRITE | FD_CLOSE) as ::core::ffi::c_long,
    ) == SOCKET_ERROR
    {
        ERR!("WSAEventSelect() failed with error %d\n", WSAGetLastError());
        return (FALSE) as BOOL;
    }
    res = WaitForSingleObject((*tcpc).sock_event, INFINITE as DWORD);
    match res {
        WAIT_OBJECT_0 => return (TRUE as i32),
        _ => {
            ERR!("WaitForMultipleObjects() failed with error %ld\n", GetLastError());
            return (FALSE) as BOOL;
        }
    }
}

unsafe extern "C" fn rpcrt4_conn_tcp_alloc() -> *mut RpcConnection {
    let mut tcpc: *mut RpcConnection_tcp;
    tcpc = calloc((1 as size_t) as _, (core::mem::size_of::<RpcConnection_tcp>() as size_t) as _) as *mut RpcConnection_tcp;
    if tcpc.is_null() {
        return core::ptr::null_mut();
    }
    (*tcpc).sock = -1;
    if rpcrt4_sock_wait_init(tcpc) == 0 {
        free(tcpc as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of_mut!((*tcpc).common);
}

unsafe extern "C" fn rpcrt4_ncacn_ip_tcp_open(Connection: *mut RpcConnection) -> RPC_STATUS {
    let tcpc: *mut RpcConnection_tcp = Connection as *mut RpcConnection_tcp;
    let mut sock: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut ai: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut ai_cur: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
    let mut hints: addrinfo = addrinfo {
        ai_flags: 0,
        ai_family: 0,
        ai_socktype: 0,
        ai_protocol: 0,
        ai_addrlen: 0,
        ai_canonname: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ai_addr: ::core::ptr::null_mut::<sockaddr>(),
        ai_next: ::core::ptr::null_mut::<addrinfo>(),
    };

    if (*tcpc).sock != -1 {
        return RPC_S_OK as RPC_STATUS;
    }

    hints.ai_flags = 0;
    hints.ai_family = (PF_UNSPEC as i32);
    hints.ai_socktype = (SOCK_STREAM as i32);
    hints.ai_protocol = (IPPROTO_TCP as i32);
    hints.ai_addrlen = 0 as size_t;
    hints.ai_addr = ::core::ptr::null_mut::<sockaddr>();
    hints.ai_canonname = ::core::ptr::null_mut::<::core::ffi::c_char>();
    hints.ai_next = ::core::ptr::null_mut::<addrinfo>();

    ret = getaddrinfo(
        (*Connection).NetworkAddr as PCSTR,
        (*Connection).Endpoint as PCSTR,
        core::ptr::addr_of_mut!(hints),
        core::ptr::addr_of_mut!(ai),
    ) as ::core::ffi::c_int;
    if ret != 0 {
        ERR!(
            "getaddrinfo for %s:%s failed, error %u\n",
            (*Connection).NetworkAddr,
            (*Connection).Endpoint,
            WSAGetLastError()
        );
        return RPC_S_SERVER_UNAVAILABLE as RPC_STATUS;
    }

    ai_cur = ai;
    while !ai_cur.is_null() {
        let mut val: ::core::ffi::c_int = 0;
        let mut nonblocking: u_long = 0;

        if (*ai_cur).ai_family != (AF_INET as i32) && (*ai_cur).ai_family != (AF_INET6 as i32) {
            TRACE!("skipping non-IP/IPv6 address family\n");
            // skipping non-IP/IPv6 address family
        } else {
            if ((TRACE_ON!(__wine_dbch_rpc)) != 0) {
                let mut host: [::core::ffi::c_char; 256] = [0; 256];
                let mut service: [::core::ffi::c_char; 256] = [0; 256];
                getnameinfo(
                    (*ai_cur).ai_addr,
                    (*ai_cur).ai_addrlen as socklen_t,
                    host.as_mut_ptr(),
                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as DWORD,
                    service.as_mut_ptr(),
                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as DWORD,
                    (NI_NUMERICHOST | NI_NUMERICSERV) as INT,
                );
                TRACE!(
                    "trying %s:%s\n",
                    host.as_mut_ptr(),
                    service.as_mut_ptr()
                );
            }

            sock = socket(
                (*ai_cur).ai_family,
                (*ai_cur).ai_socktype,
                (*ai_cur).ai_protocol,
            ) as ::core::ffi::c_int;
            if sock == -1 {
                WARN!(
                    "socket() failed: %u\n",
                    WSAGetLastError()
                );
            } else if 0 > connect(
                sock as SOCKET,
                (*ai_cur).ai_addr,
                (*ai_cur).ai_addrlen as ::core::ffi::c_int,
            ) {
                WARN!(
                    "connect() failed: %u\n",
                    WSAGetLastError()
                );
                closesocket(sock as SOCKET);
            } else {
                /* RPC depends on having minimal latency so disable the Nagle algorithm */
                val = 1;
                setsockopt(
                    sock as SOCKET,
                    (IPPROTO_TCP as i32),
                    (TCP_NODELAY as i32),
                    core::ptr::addr_of_mut!(val) as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_int,
                );
                nonblocking = 1 as u_long;
                ioctlsocket(
                    sock as SOCKET,
                    FIONBIO as ::core::ffi::c_long,
                    core::ptr::addr_of_mut!(nonblocking),
                );

                (*tcpc).sock = sock;

                freeaddrinfo(ai as PADDRINFOA);
                if ((TRACE_ON!(__wine_dbch_rpc)) != 0) {
                    TRACE!("connected\n");
                }
                return RPC_S_OK as RPC_STATUS;
            }
        }
        ai_cur = (*ai_cur).ai_next;
    }

    freeaddrinfo(ai as PADDRINFOA);
    ERR!(
        "couldn't connect to %s:%s\n",
        (*Connection).NetworkAddr,
        (*Connection).Endpoint
    );
    return RPC_S_SERVER_UNAVAILABLE as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_protseq_ncacn_ip_tcp_open_endpoint(protseq: *mut RpcServerProtseq, endpoint: *const ::core::ffi::c_char) -> RPC_STATUS {
    let mut status: RPC_STATUS = (RPC_S_CANT_CREATE_ENDPOINT) as RPC_STATUS;
    let mut sock: ::core::ffi::c_int;
    let mut ret: ::core::ffi::c_int;
    let mut ai: *mut addrinfo = core::ptr::null_mut();
    let mut ai_cur: *mut addrinfo;
    let mut hints: addrinfo = core::mem::zeroed();

    hints.ai_flags = (AI_PASSIVE as i32); /* for non-localhost addresses */
    hints.ai_family = (PF_UNSPEC as i32);
    hints.ai_socktype = (SOCK_STREAM as i32);
    hints.ai_protocol = (IPPROTO_TCP as i32);
    hints.ai_addrlen = 0;
    hints.ai_addr = core::ptr::null_mut();
    hints.ai_canonname = core::ptr::null_mut();
    hints.ai_next = core::ptr::null_mut();

    ret = getaddrinfo(
        core::ptr::null(),
        if !endpoint.is_null() { endpoint } else { b"0\0".as_ptr() as *const ::core::ffi::c_char },
        core::ptr::addr_of_mut!(hints),
        core::ptr::addr_of_mut!(ai),
    ) as ::core::ffi::c_int;
    if ret != 0 {
        ERR!("getaddrinfo for port %s failed, error %u\n", endpoint, WSAGetLastError());
        if (ret == (EAI_SERVICE as BOOL)) || (ret == (EAI_NONAME as BOOL)) {
            return (RPC_S_INVALID_ENDPOINT_FORMAT) as RPC_STATUS;
        }
        return (RPC_S_CANT_CREATE_ENDPOINT) as RPC_STATUS;
    }

    ai_cur = ai;
    while !ai_cur.is_null() {
        let mut tcpc: *mut RpcConnection_tcp = core::ptr::null_mut();
        let mut create_status: RPC_STATUS;
        let mut sa: sockaddr_storage = core::mem::zeroed();
        let mut sa_len: socklen_t;
        let mut service: [::core::ffi::c_char; (NI_MAXSERV as _)] = [0; (NI_MAXSERV as _)];
        let mut nonblocking: u_long;

        'cur: {
            if (*ai_cur).ai_family != (AF_INET as i32) && (*ai_cur).ai_family != (AF_INET6 as i32) {
                /* skipping non-IP/IPv6 address family */
                break 'cur;
            }

            if ((TRACE_ON!(__wine_dbch_rpc)) != 0) {
                let mut host: [::core::ffi::c_char; 256] = [0; 256];
                getnameinfo(
                    (*ai_cur).ai_addr,
                    (*ai_cur).ai_addrlen as socklen_t,
                    core::ptr::addr_of_mut!(host) as PCHAR,
                    core::mem::size_of::<[::core::ffi::c_char; 256]>() as DWORD,
                    core::ptr::addr_of_mut!(service) as PCHAR,
                    core::mem::size_of::<[::core::ffi::c_char; (NI_MAXSERV as _)]>() as DWORD,
                    (NI_NUMERICHOST | NI_NUMERICSERV) as INT,
                );
            }

            sock = socket(
                (*ai_cur).ai_family,
                (*ai_cur).ai_socktype,
                (*ai_cur).ai_protocol,
            ) as ::core::ffi::c_int;
            if sock == -1 {
                WARN!("socket() failed: %u\n", WSAGetLastError());
                status = (RPC_S_CANT_CREATE_ENDPOINT) as RPC_STATUS;
                break 'cur;
            }

            ret = bind(
                sock as SOCKET,
                (*ai_cur).ai_addr,
                (*ai_cur).ai_addrlen as ::core::ffi::c_int,
            );
            if ret < 0 {
                WARN!("bind failed: %u\n", WSAGetLastError());
                closesocket(sock as SOCKET);
                if WSAGetLastError() == (WSAEADDRINUSE as i32) {
                    status = (RPC_S_DUPLICATE_ENDPOINT) as RPC_STATUS;
                } else {
                    status = (RPC_S_CANT_CREATE_ENDPOINT) as RPC_STATUS;
                }
                break 'cur;
            }

            sa_len = core::mem::size_of::<sockaddr_storage>() as socklen_t;
            if getsockname(
                sock as SOCKET,
                core::ptr::addr_of_mut!(sa) as *mut sockaddr,
                core::ptr::addr_of_mut!(sa_len),
            ) != 0
            {
                WARN!("getsockname() failed: %u\n", WSAGetLastError());
                closesocket(sock as SOCKET);
                status = (RPC_S_CANT_CREATE_ENDPOINT) as RPC_STATUS;
                break 'cur;
            }

            ret = getnameinfo(
                core::ptr::addr_of_mut!(sa) as *mut sockaddr,
                sa_len,
                core::ptr::null_mut(),
                0 as DWORD,
                core::ptr::addr_of_mut!(service) as PCHAR,
                core::mem::size_of::<[::core::ffi::c_char; (NI_MAXSERV as _)]>() as DWORD,
                (NI_NUMERICSERV) as INT,
            ) as ::core::ffi::c_int;
            if ret != 0 {
                WARN!("getnameinfo failed, error %u\n", WSAGetLastError());
                closesocket(sock as SOCKET);
                status = (RPC_S_CANT_CREATE_ENDPOINT) as RPC_STATUS;
                break 'cur;
            }

            create_status = RPCRT4_CreateConnection(
                core::ptr::addr_of_mut!(tcpc) as *mut *mut RpcConnection,
                (TRUE) as BOOL,
                (*protseq).Protseq as LPCSTR,
                core::ptr::null(),
                core::ptr::addr_of_mut!(service) as *mut ::core::ffi::c_char as LPCSTR,
                core::ptr::null(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null(),
            );
            if create_status != RPC_S_OK {
                closesocket(sock as SOCKET);
                status = create_status;
                break 'cur;
            }

            (*tcpc).sock = sock;
            ret = listen(
                sock as SOCKET,
                (*protseq).MaxCalls as ::core::ffi::c_int,
            );
            if ret < 0 {
                WARN!("listen failed: %u\n", WSAGetLastError());
                RPCRT4_ReleaseConnection(core::ptr::addr_of_mut!((*tcpc).common));
                status = (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
                break 'cur;
            }
            /* need a non-blocking socket, otherwise accept() has a potential
             * race-condition (poll() says it is readable, connection drops,
             * and accept() blocks until the next connection comes...)
             */
            nonblocking = 1;
            ret = ioctlsocket(
                sock as SOCKET,
                FIONBIO as ::core::ffi::c_long,
                core::ptr::addr_of_mut!(nonblocking),
            );
            if ret < 0 {
                WARN!("couldn't make socket non-blocking, error %d\n", ret);
                RPCRT4_ReleaseConnection(core::ptr::addr_of_mut!((*tcpc).common));
                status = (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
                break 'cur;
            }

            EnterCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));
            list_add_tail(
                core::ptr::addr_of_mut!((*protseq).listeners),
                core::ptr::addr_of_mut!((*tcpc).common.protseq_entry),
            );
            (*tcpc).common.protseq = protseq as *mut _RpcServerProtseq;
            LeaveCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));

            freeaddrinfo(ai as PADDRINFOA);

            /* since IPv4 and IPv6 share the same port space, we only need one
             * successful bind to listen for both */
            TRACE!("listening on %s\n", endpoint);
            return RPC_S_OK;
        }
        ai_cur = (*ai_cur).ai_next;
    }

    freeaddrinfo(ai as PADDRINFOA);
    ERR!("couldn't listen on port %s\n", endpoint);
    return status;
}

unsafe extern "C" fn rpcrt4_conn_tcp_handoff(old_conn: *mut RpcConnection, new_conn: *mut RpcConnection) -> RPC_STATUS {
    let mut ret: ::core::ffi::c_int;
    let mut address: sockaddr_in = core::mem::zeroed();
    let mut addrsize: socklen_t;
    let server: *mut RpcConnection_tcp = old_conn as *mut RpcConnection_tcp;
    let client: *mut RpcConnection_tcp = new_conn as *mut RpcConnection_tcp;
    let mut nonblocking: u_long;

    addrsize = core::mem::size_of::<sockaddr_in>() as socklen_t;
    ret = accept(
        (*server).sock as SOCKET,
        core::ptr::addr_of_mut!(address) as *mut sockaddr,
        core::ptr::addr_of_mut!(addrsize),
    ) as ::core::ffi::c_int;
    if ret < 0 {
        ERR!("Failed to accept a TCP connection: error %d\n", ret);
        return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
    }

    nonblocking = 1 as u_long;
    ioctlsocket(
        ret as SOCKET,
        FIONBIO as ::core::ffi::c_long,
        core::ptr::addr_of_mut!(nonblocking),
    );
    (*client).sock = ret;

    (*client).common.NetworkAddr = malloc(INET6_ADDRSTRLEN as size_t) as LPSTR;
    ret = getnameinfo(
        core::ptr::addr_of_mut!(address) as *mut sockaddr,
        addrsize,
        (*client).common.NetworkAddr as PCHAR,
        INET6_ADDRSTRLEN as DWORD,
        core::ptr::null_mut::<CHAR>(),
        0 as DWORD,
        (NI_NUMERICHOST) as INT,
    ) as ::core::ffi::c_int;
    if ret != 0 {
        ERR!("Failed to retrieve the IP address, error %d\n", ret);
        return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
    }

    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_conn_tcp_read(Connection: *mut RpcConnection, buffer: *mut core::ffi::c_void, count: core::ffi::c_uint) -> core::ffi::c_int {
    let tcpc: *mut RpcConnection_tcp = Connection as *mut RpcConnection_tcp;
    let mut bytes_read: core::ffi::c_int = 0;
    while bytes_read as core::ffi::c_uint != count {
        let r: core::ffi::c_int = recv(
            (*tcpc).sock as SOCKET,
            (buffer as *mut core::ffi::c_char).offset(bytes_read as isize),
            count.wrapping_sub(bytes_read as core::ffi::c_uint) as core::ffi::c_int,
            0,
        );
        if r == 0 {
            return -1;
        } else if r > 0 {
            bytes_read += r;
        } else if WSAGetLastError() == (WSAEINTR as i32) {
            continue;
        } else if WSAGetLastError() != (WSAEWOULDBLOCK as i32) {
            WARN!("recv() failed: %u\n", WSAGetLastError());
            return -1;
        } else {
            if rpcrt4_sock_wait_for_recv(tcpc) == 0 {
                return -1;
            }
        }
    }
    TRACE!(
        "%d %p %u -> %d\n",
        (*tcpc).sock,
        buffer,
        count,
        bytes_read
    );
    return bytes_read;
}

unsafe extern "C" fn rpcrt4_conn_tcp_write(
    Connection: *mut RpcConnection,
    buffer: *const ::core::ffi::c_void,
    count: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let tcpc: *mut RpcConnection_tcp = Connection as *mut RpcConnection_tcp;
    let mut bytes_written: ::core::ffi::c_int = 0;
    while bytes_written as ::core::ffi::c_uint != count {
        let r: ::core::ffi::c_int = send(
            (*tcpc).sock as SOCKET,
            (buffer as *const ::core::ffi::c_char).offset(bytes_written as isize),
            count.wrapping_sub(bytes_written as ::core::ffi::c_uint) as ::core::ffi::c_int,
            0,
        );
        if r >= 0 {
            bytes_written += r;
        } else if WSAGetLastError() == (WSAEINTR as i32) {
            continue;
        } else if WSAGetLastError() != (WSAEWOULDBLOCK as i32) {
            return -1;
        } else {
            if rpcrt4_sock_wait_for_send(tcpc) == 0 {
                return -1;
            }
        }
    }
    return bytes_written;
}

unsafe extern "C" fn rpcrt4_conn_tcp_close(conn: *mut RpcConnection) -> i32 {
    let connection: *mut RpcConnection_tcp = conn as *mut RpcConnection_tcp;

    if (*connection).sock != -1 {
        closesocket((*connection).sock as SOCKET);
    }
    (*connection).sock = -1;
    CloseHandle((*connection).sock_event);
    CloseHandle((*connection).cancel_event);
    return 0;
}

unsafe extern "C" fn rpcrt4_conn_tcp_close_read(mut conn: *mut RpcConnection) {
    let mut connection: *mut RpcConnection_tcp = conn as *mut RpcConnection_tcp;
    shutdown((*connection).sock as SOCKET, (SD_RECEIVE as i32));
}

unsafe extern "C" fn rpcrt4_conn_tcp_cancel_call(conn: *mut RpcConnection) {
    let connection: *mut RpcConnection_tcp = conn as *mut RpcConnection_tcp;

    SetEvent((*connection).cancel_event);
}

unsafe extern "C" fn rpcrt4_conn_tcp_is_server_listening(endpoint: *const i8) -> RPC_STATUS {
    // FIXME("\n");
    (RPC_S_ACCESS_DENIED as i32)
}

unsafe extern "C" fn rpcrt4_conn_tcp_wait_for_incoming_data(Connection: *mut RpcConnection) -> i32 {
    let tcpc: *mut RpcConnection_tcp = Connection as *mut RpcConnection_tcp;

    if rpcrt4_sock_wait_for_recv(tcpc) == 0 {
        return -(1);
    }
    return 0;
}

unsafe extern "C" fn rpcrt4_ncacn_ip_tcp_get_top_of_tower(
    mut tower_data: *mut u8,
    mut networkaddr: *const i8,
    mut endpoint: *const i8,
) -> usize {
    return rpcrt4_ip_tcp_get_top_of_tower(
        tower_data,
        networkaddr,
        EPM_PROTOCOL_TCP as u8,
        endpoint,
    );
}

unsafe extern "C" fn rpcrt4_protseq_sock_alloc() -> *mut RpcServerProtseq {
    let mut ps: *mut RpcServerProtseq_sock = calloc(
        1,
        (core::mem::size_of::<RpcServerProtseq_sock>()) as _,
    ) as *mut RpcServerProtseq_sock;
    if !ps.is_null() {
        static mut wsa_inited: BOOL = 0;
        if wsa_inited == 0 {
            let mut wsadata: WSADATA = core::mem::zeroed();
            WSAStartup(
                MAKEWORD!(2, 2),
                &mut wsadata as *mut WSADATA,
            );
            /* Note: WSAStartup can be called more than once so we don't bother with
             * making accesses to wsa_inited thread-safe */
            wsa_inited = (TRUE as i32);
        }
        (*ps).mgr_event = CreateEventW(
            core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
            (FALSE) as BOOL,
            (FALSE) as BOOL,
            core::ptr::null_mut::<WCHAR>(),
        );
    }
    return core::ptr::addr_of_mut!((*ps).common) as *mut RpcServerProtseq;
}

unsafe extern "C" fn rpcrt4_protseq_sock_signal_state_changed(protseq: *mut RpcServerProtseq) {
    let sockps: *mut RpcServerProtseq_sock = CONTAINING_RECORD!(protseq, RpcServerProtseq_sock, common);
    SetEvent((*sockps).mgr_event);
}

unsafe extern "C" fn rpcrt4_protseq_sock_get_wait_array(protseq: *mut RpcServerProtseq, prev_array: *mut core::ffi::c_void, count: *mut core::ffi::c_uint) -> *mut core::ffi::c_void {
    let mut objs: *mut HANDLE = prev_array as *mut HANDLE;
    let mut conn: *mut RpcConnection_tcp = core::ptr::null_mut::<RpcConnection_tcp>();
    let sockps: *mut RpcServerProtseq_sock = CONTAINING_RECORD!(protseq, RpcServerProtseq_sock, common);

    EnterCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));

    /* open and count connections */
    *count = 1 as core::ffi::c_uint;
    conn = ((*protseq).listeners.next as *mut u8).offset(
        -(core::mem::offset_of!(RpcConnection_tcp, common.protseq_entry) as isize)
    ) as *mut RpcConnection_tcp;
    while core::ptr::addr_of_mut!((*conn).common.protseq_entry) != core::ptr::addr_of_mut!((*protseq).listeners) {
        if (*conn).sock != -(1 as core::ffi::c_int) {
            *count = (*count).wrapping_add(1);
        }
        conn = ((*conn).common.protseq_entry.next as *mut u8).offset(
            -(core::mem::offset_of!(RpcConnection_tcp, common.protseq_entry) as isize)
        ) as *mut RpcConnection_tcp;
    }

    // LIST_FOR_EACH_ENTRY(conn, &protseq->listeners, RpcConnection_tcp, common.protseq_entry):
    // the container is entry - offset_of!(.., common.protseq_entry) at EVERY step. The
    // expansion used offset_of!(.., common) for the step and the second walk, so every
    // listener after the first was a garbage pointer (rpc/server winetests: AV here).
    /* make array of connections */
    objs = realloc(
        objs as *mut core::ffi::c_void,
        (*count as usize).wrapping_mul(core::mem::size_of::<HANDLE>() as usize),
    ) as *mut HANDLE;
    if objs.is_null() {
        ERR!("couldn't allocate objs\n");
        LeaveCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));
        return core::ptr::null_mut();
    }

    *objs.offset(0 as isize) = (*sockps).mgr_event;
    *count = 1 as core::ffi::c_uint;
    conn = ((*protseq).listeners.next as *mut u8).offset(
        -(core::mem::offset_of!(RpcConnection_tcp, common.protseq_entry) as isize)
    ) as *mut RpcConnection_tcp;
    while core::ptr::addr_of_mut!((*conn).common.protseq_entry) != core::ptr::addr_of_mut!((*protseq).listeners) {
        if (*conn).sock != -(1 as core::ffi::c_int) {
            let res: core::ffi::c_int = WSAEventSelect(
                (*conn).sock as SOCKET,
                (*conn).sock_event,
                FD_ACCEPT as core::ffi::c_long,
            );
            if res == SOCKET_ERROR as core::ffi::c_int {
                ERR!("WSAEventSelect() failed with error %d\n", WSAGetLastError());
            } else {
                *objs.offset(*count as isize) = (*conn).sock_event;
                *count = (*count).wrapping_add(1);
            }
        }
        conn = ((*conn).common.protseq_entry.next as *mut u8).offset(
            -(core::mem::offset_of!(RpcConnection_tcp, common.protseq_entry) as isize)
        ) as *mut RpcConnection_tcp;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*protseq).cs));
    return objs as *mut core::ffi::c_void;
}

unsafe extern "C" fn rpcrt4_protseq_sock_free_wait_array(
    mut protseq: *mut RpcServerProtseq,
    mut array: *mut ::core::ffi::c_void,
) {
    free(array);
}

unsafe extern "C" fn rpcrt4_protseq_sock_wait_for_new_connection(
    mut protseq: *mut RpcServerProtseq,
    mut count: ::core::ffi::c_uint,
    mut wait_array: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut b_handle: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut objs: *mut HANDLE = wait_array as *mut HANDLE;
    let mut res: DWORD = 0;
    let mut cconn: *mut RpcConnection = ::core::ptr::null_mut::<RpcConnection>();
    let mut conn: *mut RpcConnection_tcp = ::core::ptr::null_mut::<RpcConnection_tcp>();

    if objs.is_null() {
        return -(1 as ::core::ffi::c_int);
    }

    loop {
        res = WaitForMultipleObjectsEx(
            count as DWORD,
            objs,
            (FALSE) as BOOL,
            INFINITE,
            (TRUE) as BOOL,
        );
        if !(res == WAIT_IO_COMPLETION) {
            break;
        }
    }

    if res == WAIT_OBJECT_0 {
        return 0 as ::core::ffi::c_int;
    }
    if res == WAIT_FAILED {
        ERR!("wait failed with error %ld\n", GetLastError());
        return -(1 as ::core::ffi::c_int);
    }

    b_handle = *objs.offset((res - WAIT_OBJECT_0) as isize);

    /* find which connection got a RPC */
    EnterCriticalSection(&raw mut (*protseq).cs);
    conn = ((*protseq).listeners.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(RpcConnection_tcp, common.protseq_entry) as isize),
    ) as *mut RpcConnection_tcp;
    while &raw mut (*conn).common.protseq_entry != &raw mut (*protseq).listeners {
        if b_handle == (*conn).sock_event {
            cconn = rpcrt4_spawn_connection(&raw mut (*conn).common);
            break;
        } else {
            conn = ((*conn).common.protseq_entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(RpcConnection_tcp, common.protseq_entry) as isize),
            ) as *mut RpcConnection_tcp;
        }
    }
    LeaveCriticalSection(&raw mut (*protseq).cs);

    if cconn.is_null() {
        ERR!("failed to locate connection for handle %p\n", b_handle);
        return -(1 as ::core::ffi::c_int);
    }

    RPCRT4_new_client(cconn);
    return 1 as ::core::ffi::c_int;
}

unsafe extern "C" fn rpcrt4_ncacn_ip_tcp_parse_top_of_tower(tower_data: *const u8, tower_size: usize, networkaddr: *mut *mut i8, endpoint: *mut *mut i8) -> RPC_STATUS {
    return rpcrt4_ip_tcp_parse_top_of_tower(tower_data, tower_size, networkaddr, EPM_PROTOCOL_TCP as u8, endpoint);
}

unsafe extern "C" fn RpcHttpAsyncData_AddRef(data: *mut RpcHttpAsyncData) -> ULONG {
    return InterlockedIncrement(core::ptr::addr_of_mut!((*data).refs) as *mut LONG) as ULONG;
}

unsafe extern "C" fn RpcHttpAsyncData_Release(data: *mut RpcHttpAsyncData) -> ULONG {
    let mut refs: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*data).refs) as *mut LONG) as ULONG;
    if refs == 0 {
        CloseHandle((*data).completion_event);
        free((*data).inet_buffers.lpvBuffer);
        (*(*data).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*data).cs));
        free(data as *mut core::ffi::c_void);
    }
    return refs;
}

unsafe extern "C" fn prepare_async_request(async_data: *mut RpcHttpAsyncData) {
    ResetEvent((*async_data).completion_event);
    RpcHttpAsyncData_AddRef(async_data);
}

unsafe extern "C" fn wait_async_request(mut async_data: *mut RpcHttpAsyncData, mut call_ret: BOOL, mut cancel_event: HANDLE) -> RPC_STATUS {
    let mut handles: [HANDLE; 2] = [(*async_data).completion_event, cancel_event];
    let mut res: DWORD;

    if call_ret != 0 {
        RpcHttpAsyncData_Release(async_data);
        return RPC_S_OK;
    }

    if GetLastError() != ERROR_IO_PENDING {
        RpcHttpAsyncData_Release(async_data);
        ERR!("Request failed with error %ld\n", GetLastError());
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    res = WaitForMultipleObjects(2, &raw mut handles as *mut HANDLE, (FALSE) as BOOL, (DEFAULT_NCACN_HTTP_TIMEOUT) as DWORD);
    if res != WAIT_OBJECT_0 {

        return (RPC_S_CALL_CANCELLED) as RPC_STATUS;
    }

    if (*async_data).async_result != 0 {
        ERR!("Async request failed with error %d\n", (*async_data).async_result as i32);
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_ncacn_http_alloc() -> *mut RpcConnection {
    let mut httpc: *mut RpcConnection_http = core::ptr::null_mut::<RpcConnection_http>();
    httpc = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<RpcConnection_http>() as size_t) as _,
    ) as *mut RpcConnection_http;
    if httpc.is_null() {
        return core::ptr::null_mut::<RpcConnection>();
    }
    (*httpc).async_data = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<RpcHttpAsyncData>() as size_t) as _,
    ) as *mut RpcHttpAsyncData;
    if (*httpc).async_data.is_null() {
        free(httpc as *mut core::ffi::c_void);
        return core::ptr::null_mut::<RpcConnection>();
    }
    (*httpc).cancel_event = CreateEventW(
        core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
        FALSE as BOOL,
        FALSE as BOOL,
        core::ptr::null::<WCHAR>(),
    );
    (*(*httpc).async_data).refs = 1 as LONG;
    (*(*httpc).async_data).inet_buffers.dwStructSize =
        core::mem::size_of::<INTERNET_BUFFERSW>() as DWORD;
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*(*httpc).async_data).cs),
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*(*httpc).async_data).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": RpcHttpAsyncData.cs").as_ptr() as DWORD_PTR;
    return core::ptr::addr_of_mut!((*httpc).common);
}

unsafe extern "C" fn rpcrt4_http_keep_connection_active_timer_proc(mut param: PVOID, mut dummy: BOOLEAN) {
    let mut in_request: HINTERNET = param as HINTERNET;
    let mut idle_pkt: *mut RpcPktHdr;
    idle_pkt = RPCRT4_BuildHttpHeader(
        NDR_LOCAL_DATA_REPRESENTATION,
        0x0001,
        0,
        0,
    );
    if !idle_pkt.is_null() {
        let mut bytes_written: DWORD = 0;
        InternetWriteFile(
            in_request,
            idle_pkt as LPCVOID,
            (*idle_pkt).common.frag_len as DWORD,
            &raw mut bytes_written,
        );
        free(idle_pkt as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn rpcrt4_http_timer_calc_timeout(last_sent_time: *mut DWORD) -> DWORD {
    let cur_time: DWORD = GetTickCount();
    let cached_last_sent_time: DWORD = *last_sent_time;
    return (HTTP_IDLE_TIME as DWORD).wrapping_sub(
        if cur_time.wrapping_sub(cached_last_sent_time) > HTTP_IDLE_TIME as DWORD {
            0 as DWORD
        } else {
            cur_time.wrapping_sub(cached_last_sent_time)
        },
    );
}

unsafe extern "system" fn rpcrt4_http_timer_thread(param: PVOID) -> DWORD {
    let data_in: *mut HttpTimerThreadData = param as *mut HttpTimerThreadData;
    let mut data: HttpTimerThreadData = core::mem::zeroed();
    let mut timeout: DWORD;

    SetThreadDescription(GetCurrentThread(), RUSTCONV_WSTR_44E5FD0421C6.as_ptr());

    data = core::ptr::read(data_in);
    free(data_in as *mut core::ffi::c_void);

    timeout = HTTP_IDLE_TIME;
    while WaitForSingleObject(data.timer_cancelled, timeout) == WAIT_TIMEOUT {
        'body: {
            /* are we too soon after last send? */
            if GetTickCount().wrapping_sub(*data.last_sent_time) < HTTP_IDLE_TIME {
                break 'body;
            }
            rpcrt4_http_keep_connection_active_timer_proc(data.timer_param, (TRUE) as BOOLEAN);
        }
        timeout = rpcrt4_http_timer_calc_timeout(data.last_sent_time);
    }

    CloseHandle(data.timer_cancelled);
    return 0;
}

unsafe extern "system" fn rpcrt4_http_internet_callback(
    hInternet: HINTERNET,
    dwContext: DWORD_PTR,
    dwInternetStatus: DWORD,
    lpvStatusInformation: LPVOID,
    dwStatusInformationLength: DWORD,
) {
    let async_data: *mut RpcHttpAsyncData = dwContext as *mut RpcHttpAsyncData;
    match dwInternetStatus {
        INTERNET_STATUS_REQUEST_COMPLETE => {
            TRACE!("INTERNET_STATUS_REQUEST_COMPLETED\n");
            if !async_data.is_null() {
                let async_result: *mut INTERNET_ASYNC_RESULT =
                    lpvStatusInformation as *mut INTERNET_ASYNC_RESULT;
                (*async_data).async_result = (if (*async_result).dwResult != 0 {
                    ERROR_SUCCESS as DWORD
                } else {
                    (*async_result).dwError
                }) as WORD;
                SetEvent((*async_data).completion_event);
                RpcHttpAsyncData_Release(async_data);
            }
        }
        _ => {}
    }
}

unsafe extern "C" fn rpcrt4_http_check_response(hor: HINTERNET) -> RPC_STATUS {
    let mut ret: BOOL = 0;
    let mut status_code: DWORD = 0;
    let mut size: DWORD = 0;
    let mut index: DWORD = 0;
    let mut buf: [WCHAR; 32] = [0; 32];
    let mut status_text: *mut WCHAR = core::ptr::addr_of_mut!(buf) as *mut WCHAR;

    index = 0 as DWORD;
    size = core::mem::size_of::<DWORD>() as DWORD;
    ret = HttpQueryInfoW(
        hor,
        (HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER) as DWORD,
        core::ptr::addr_of_mut!(status_code) as LPVOID,
        core::ptr::addr_of_mut!(size),
        core::ptr::addr_of_mut!(index),
    );
    if ret == 0 {
        return GetLastError() as RPC_STATUS;
    }
    if status_code == HTTP_STATUS_OK as DWORD {
        return RPC_S_OK as RPC_STATUS;
    }
    index = 0 as DWORD;
    size = core::mem::size_of::<[WCHAR; 32]>() as DWORD;
    ret = HttpQueryInfoW(
        hor,
        HTTP_QUERY_STATUS_TEXT as DWORD,
        status_text as LPVOID,
        core::ptr::addr_of_mut!(size),
        core::ptr::addr_of_mut!(index),
    );
    if ret == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER as DWORD {
        status_text = malloc(size as size_t) as *mut WCHAR;
        ret = HttpQueryInfoW(
            hor,
            HTTP_QUERY_STATUS_TEXT as DWORD,
            status_text as LPVOID,
            core::ptr::addr_of_mut!(size),
            core::ptr::addr_of_mut!(index),
        );
    }

    ERR!(
        "server returned: %ld %s\n",
        status_code,
        if ret != 0 {
            debugstr_w(status_text)
        } else {
            b"<status text unavailable>\0" as *const u8 as *const i8
        }
    );
    if status_text != core::ptr::addr_of_mut!(buf) as *mut WCHAR {
        free(status_text as *mut core::ffi::c_void);
    }

    if status_code == HTTP_STATUS_DENIED as DWORD {
        return ERROR_ACCESS_DENIED as RPC_STATUS;
    }
    return RPC_S_SERVER_UNAVAILABLE as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_http_internet_connect(
    mut httpc: *mut RpcConnection_http,
) -> RPC_STATUS {
    let mut proxy: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut user: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut password: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut servername: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut option: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut port: INTERNET_PORT = 0;
    if !(*httpc).common.QOS.is_null()
        && (*(*(*httpc).common.QOS).qos).AdditionalSecurityInfoType
            == RPC_C_AUTHN_INFO_TYPE_HTTP as ULONG
    {
        let mut http_cred: *const RPC_HTTP_TRANSPORT_CREDENTIALS_W =
            (*(*(*httpc).common.QOS).qos).u.HttpCredentials;
        if !(*http_cred).TransportCredentials.is_null() {
            let mut p: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
            let mut cred: *const SEC_WINNT_AUTH_IDENTITY_W = (*http_cred).TransportCredentials;
            let mut len: ULONG = (*cred)
                .DomainLength
                .wrapping_add(1 as ULONG)
                .wrapping_add((*cred).UserLength);
            user = malloc(
                (len.wrapping_add(1 as ULONG) as size_t)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
            ) as LPWSTR;
            if user.is_null() {
                return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
            }
            p = user as *mut WCHAR;
            if (*cred).DomainLength != 0 {
                memcpy(
                    p as *mut ::core::ffi::c_void,
                    (*cred).Domain as *const ::core::ffi::c_void,
                    ((*cred).DomainLength as size_t)
                        .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                );
                p = p.offset((*cred).DomainLength as isize);
                *p = '\\' as i32 as WCHAR;
                p = p.offset(1);
            }
            memcpy(
                p as *mut ::core::ffi::c_void,
                (*cred).User as *const ::core::ffi::c_void,
                ((*cred).UserLength as size_t)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
            );
            *p.offset((*cred).UserLength as isize) = 0 as WCHAR;

            password = RPCRT4_strndupW(
                (*cred).Password as LPCWSTR,
                (*cred).PasswordLength as INT,
            );
        }
    }

    option = (*httpc).common.NetworkOptions as *const WCHAR;
    while !option.is_null() {
        if _wcsnicmp(
            option as *const wchar_t,
            RUSTCONV_WSTR_7533C86D6637.as_ptr(),
            ((ARRAY_SIZE!(RUSTCONV_WSTR_7533C86D6637) - 1) as size_t),
        ) == 0
        {
            let mut value_start: *const WCHAR = option
                .offset(ARRAY_SIZE!(RUSTCONV_WSTR_7533C86D6637) as isize)
                .offset(-(1 as isize));
            let mut value_end: *const WCHAR = ::core::ptr::null::<WCHAR>();
            let mut p_0: *const WCHAR = ::core::ptr::null::<WCHAR>();

            value_end = wcschr(option as *const wchar_t, ',' as i32 as wchar_t)
                as *const WCHAR;
            if value_end.is_null() {
                value_end = value_start
                    .offset(lstrlenW(value_start as LPCWSTR) as isize);
            }
            p_0 = value_start;
            while p_0 < value_end {
                if *p_0 as i32 == ':' as i32 {
                    port = wcstol(
                        p_0.offset(1 as isize),
                        ::core::ptr::null_mut::<*mut wchar_t>(),
                        10 as ::core::ffi::c_int,
                    ) as INTERNET_PORT;
                    value_end = p_0;
                    break;
                } else {
                    p_0 = p_0.offset(1);
                }
            }

            servername = RPCRT4_strndupW(
                value_start as LPCWSTR,
                value_end.offset_from(value_start) as INT,
            );
        } else if _wcsnicmp(
            option as *const wchar_t,
            RUSTCONV_WSTR_4EF3AE5FBE0F.as_ptr(),
            ((ARRAY_SIZE!(RUSTCONV_WSTR_4EF3AE5FBE0F) - 1) as size_t),
        ) == 0
        {
            let mut value_start_0: *const WCHAR = option
                .offset(ARRAY_SIZE!(RUSTCONV_WSTR_4EF3AE5FBE0F) as isize)
                .offset(-(1 as isize));
            let mut value_end_0: *const WCHAR = ::core::ptr::null::<WCHAR>();

            value_end_0 = wcschr(option as *const wchar_t, ',' as i32 as wchar_t)
                as *const WCHAR;
            if value_end_0.is_null() {
                value_end_0 = value_start_0
                    .offset(lstrlenW(value_start_0 as LPCWSTR) as isize);
            }

            proxy = RPCRT4_strndupW(
                value_start_0 as LPCWSTR,
                value_end_0.offset_from(value_start_0) as INT,
            );
        } else {
            FIXME!(
                "unhandled option %s\n",
                debugstr_w(option as LPCWSTR)
            );
        }
        option = if !wcschr(option as *const wchar_t, ',' as i32 as wchar_t)
            .is_null()
        {
            (wcschr(option as *const wchar_t, ',' as i32 as wchar_t)
                as *const WCHAR)
                .offset(1 as isize)
        } else {
            ::core::ptr::null::<WCHAR>()
        };
    }

    (*httpc).app_info = InternetOpenW(
        RUSTCONV_WSTR_B7701D849322.as_ptr(),
        (if !proxy.is_null() {
            INTERNET_OPEN_TYPE_PROXY
        } else {
            INTERNET_OPEN_TYPE_PRECONFIG
        }) as DWORD,
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        INTERNET_FLAG_ASYNC as DWORD,
    );
    if (*httpc).app_info.is_null() {
        free(password as *mut ::core::ffi::c_void);
        free(user as *mut ::core::ffi::c_void);
        free(proxy as *mut ::core::ffi::c_void);
        free(servername as *mut ::core::ffi::c_void);
        ERR!(
            "InternetOpenW failed with error %ld\n",
            GetLastError()
        );
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }
    InternetSetStatusCallbackW(
        (*httpc).app_info,
        Some(
            rpcrt4_http_internet_callback,
        ),
    );

    /* if no RpcProxy option specified, set the HTTP server address to the
     * RPC server address */
    if servername.is_null() {
        servername = malloc(
            (strlen((*httpc).common.NetworkAddr as *const ::core::ffi::c_char)
                .wrapping_add(1 as size_t))
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as LPWSTR;
        if servername.is_null() {
            free(password as *mut ::core::ffi::c_void);
            free(user as *mut ::core::ffi::c_void);
            free(proxy as *mut ::core::ffi::c_void);
            return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
        }
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            (*httpc).common.NetworkAddr as LPCSTR,
            -(1 as ::core::ffi::c_int),
            servername,
            (strlen((*httpc).common.NetworkAddr as *const ::core::ffi::c_char)
                .wrapping_add(1 as size_t))
                as ::core::ffi::c_int,
        );
    }

    port = (if !(*httpc).common.QOS.is_null()
        && (*(*(*httpc).common.QOS).qos).AdditionalSecurityInfoType
            == RPC_C_AUTHN_INFO_TYPE_HTTP as ULONG
        && ((*(*(*(*httpc).common.QOS).qos).u.HttpCredentials).Flags
            & RPC_C_HTTP_FLAG_USE_SSL as ULONG)
            != 0
    {
        INTERNET_DEFAULT_HTTPS_PORT
    } else {
        INTERNET_DEFAULT_HTTP_PORT
    }) as INTERNET_PORT;

    (*httpc).session = InternetConnectW(
        (*httpc).app_info,
        servername as LPCWSTR,
        port,
        user as LPCWSTR,
        password as LPCWSTR,
        INTERNET_SERVICE_HTTP as DWORD,
        0 as DWORD,
        0 as DWORD_PTR,
    );

    free(password as *mut ::core::ffi::c_void);
    free(user as *mut ::core::ffi::c_void);
    free(proxy as *mut ::core::ffi::c_void);

    if (*httpc).session.is_null() {
        ERR!(
            "InternetConnectW failed with error %ld\n",
            GetLastError()
        );
        free(servername as *mut ::core::ffi::c_void);
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }
    (*httpc).servername = servername;
    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_http_async_read(
    req: HINTERNET,
    async_data: *mut RpcHttpAsyncData,
    cancel_event: HANDLE,
    buffer: *mut core::ffi::c_void,
    count: core::ffi::c_uint,
) -> core::ffi::c_int {
    let mut buf: *mut core::ffi::c_char = buffer as *mut core::ffi::c_char;
    let mut ret: BOOL;
    let mut bytes_left: core::ffi::c_uint = count;
    let mut status: RPC_STATUS = RPC_S_OK;

    (*async_data).inet_buffers.lpvBuffer = malloc(count as usize) as LPVOID;

    while bytes_left != 0 {
        (*async_data).inet_buffers.dwBufferLength = bytes_left as DWORD;
        prepare_async_request(async_data);
        ret = InternetReadFileExW(
            req,
            core::ptr::addr_of_mut!((*async_data).inet_buffers),
            IRF_ASYNC as DWORD,
            0 as DWORD_PTR,
        );
        status = wait_async_request(async_data, ret, cancel_event);
        if status != RPC_S_OK {
            if status == (RPC_S_CALL_CANCELLED as RPC_STATUS) {
                TRACE!("call cancelled\n");
            }
            break;
        }

        if (*async_data).inet_buffers.dwBufferLength == 0 {
            break;
        }
        memcpy(
            buf as *mut core::ffi::c_void,
            (*async_data).inet_buffers.lpvBuffer as *const core::ffi::c_void,
            (*async_data).inet_buffers.dwBufferLength as usize,
        );

        bytes_left = bytes_left.wrapping_sub((*async_data).inet_buffers.dwBufferLength as core::ffi::c_uint);
        buf = buf.offset((*async_data).inet_buffers.dwBufferLength as isize);
    }

    free((*async_data).inet_buffers.lpvBuffer as *mut core::ffi::c_void);
    (*async_data).inet_buffers.lpvBuffer = core::ptr::null_mut();

    if status == RPC_S_OK {
        count as core::ffi::c_int
    } else {
        -(1 as core::ffi::c_int)
    }
}

unsafe extern "C" fn send_echo_request(mut req: HINTERNET, mut async_data: *mut RpcHttpAsyncData, mut cancel_event: HANDLE) -> RPC_STATUS {
    let mut buf: [BYTE; 20] = [0; 20];
    let mut ret: BOOL = 0;
    let mut status: RPC_STATUS = 0;
    WINE_TRACE!("sending echo request to server\n");
    prepare_async_request(async_data);
    ret = HttpSendRequestW(
        req,
        core::ptr::null::<WCHAR>(),
        0 as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
    );
    status = wait_async_request(async_data, ret, cancel_event);
    if status != RPC_S_OK as RPC_STATUS {
        return status;
    }

    status = rpcrt4_http_check_response(req);
    if status != RPC_S_OK as RPC_STATUS {
        return status;
    }

    rpcrt4_http_async_read(
        req,
        async_data,
        cancel_event,
        &raw mut buf as *mut BYTE as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[BYTE; 20]>() as ::core::ffi::c_uint,
    );
    /* FIXME: do something with retrieved data */

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn insert_content_length_header(request: HINTERNET, len: DWORD) -> RPC_STATUS {
    let mut header: [WCHAR; ARRAY_SIZE!(RUSTCONV_WSTR_AB686C5069C2) as usize + 10] = core::mem::zeroed();

    swprintf(header.as_mut_ptr(), RUSTCONV_WSTR_AB686C5069C2.as_ptr(), len);
    if HttpAddRequestHeadersW(
        request,
        header.as_mut_ptr() as LPCWSTR,
        (-(1 as i32)) as DWORD,
        (HTTP_ADDREQ_FLAG_REPLACE | HTTP_ADDREQ_FLAG_ADD) as DWORD,
    ) != 0
    {
        return RPC_S_OK as RPC_STATUS;
    }
    return RPC_S_SERVER_UNAVAILABLE as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_http_prepare_in_pipe(
    mut in_request: HINTERNET,
    mut async_data: *mut RpcHttpAsyncData,
    mut cancel_event: HANDLE,
    mut connection_uuid: *const UUID,
    mut in_pipe_uuid: *const UUID,
    mut association_uuid: *const UUID,
    mut authorized: BOOL,
) -> RPC_STATUS {
    let mut ret: BOOL;
    let mut status: RPC_STATUS;
    let mut hdr: *mut RpcPktHdr = core::ptr::null_mut();
    let mut buffers_in: INTERNET_BUFFERSW = core::mem::zeroed();
    let mut bytes_written: DWORD = 0;

    if authorized == 0 {
        /* ask wininet to authorize, if necessary */
        status = send_echo_request(in_request, async_data, cancel_event);
        if status != RPC_S_OK {
            return status;
        }
    }
    memset(
        core::ptr::addr_of_mut!(buffers_in) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<INTERNET_BUFFERSW>(),
    );
    buffers_in.dwStructSize = core::mem::size_of::<INTERNET_BUFFERSW>() as DWORD;
    /* FIXME: get this from the registry */
    buffers_in.dwBufferTotal = 1024 * 1024 * 1024; /* 1Gb */
    status = insert_content_length_header(in_request, buffers_in.dwBufferTotal);
    if status != RPC_S_OK {
        return status;
    }

    prepare_async_request(async_data);
    ret = HttpSendRequestExW(
        in_request,
        core::ptr::addr_of_mut!(buffers_in),
        core::ptr::null_mut(),
        0,
        0,
    );
    status = wait_async_request(async_data, ret, cancel_event);
    if status != RPC_S_OK {
        return status;
    }

    TRACE!("sending HTTP connect header to server\n");
    hdr = RPCRT4_BuildHttpConnectHeader((FALSE as i32), connection_uuid, in_pipe_uuid, association_uuid);
    if hdr.is_null() {
        return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
    }
    ret = InternetWriteFile(
        in_request,
        hdr as LPCVOID,
        (*hdr).common.frag_len as DWORD,
        core::ptr::addr_of_mut!(bytes_written),
    );
    free(hdr as *mut core::ffi::c_void);
    if ret == 0 {
        ERR!("InternetWriteFile failed with error %ld\n", GetLastError());
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_http_read_http_packet(request: HINTERNET, async_data: *mut RpcHttpAsyncData, cancel_event: HANDLE, hdr: *mut RpcPktHdr, data: *mut *mut BYTE) -> RPC_STATUS {
    let mut data_len: c_ushort;
    let mut size: c_uint;

    if rpcrt4_http_async_read(request, async_data, cancel_event, hdr as *mut c_void, core::mem::size_of::<RpcPktCommonHdr>() as c_uint) < 0 {
        return RPC_S_SERVER_UNAVAILABLE as RPC_STATUS;
    }
    if ((*hdr).common.ptype as c_int) as u32 != PKT_HTTP || ((*hdr).common.frag_len as usize) < core::mem::size_of::<RpcPktHttpHdr>() {
        ERR!("wrong packet type received %d or wrong frag_len %d\n", (*hdr).common.ptype as c_int, (*hdr).common.frag_len as c_int);
        return RPC_S_PROTOCOL_ERROR as RPC_STATUS;
    }

    size = (core::mem::size_of::<RpcPktHttpHdr>()).wrapping_sub(core::mem::size_of::<RpcPktCommonHdr>()) as c_uint;
    if rpcrt4_http_async_read(request, async_data, cancel_event, (&raw mut (*hdr).common).offset(1 as isize) as *mut c_void, size) < 0 {
        return RPC_S_SERVER_UNAVAILABLE as RPC_STATUS;
    }

    data_len = ((*hdr).common.frag_len as usize).wrapping_sub(core::mem::size_of::<RpcPktHttpHdr>()) as c_ushort;
    if data_len != 0 {
        *data = malloc(data_len as usize) as *mut BYTE;
        if (*data).is_null() {
            return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
        }
        if rpcrt4_http_async_read(request, async_data, cancel_event, *data as *mut c_void, data_len as c_uint) < 0 {
            free(*data as *mut c_void);
            return RPC_S_SERVER_UNAVAILABLE as RPC_STATUS;
        }
    } else {
        *data = core::ptr::null_mut();
    }

    if RPCRT4_IsValidHttpPacket(hdr, *data, data_len) == 0 {
        ERR!("invalid http packet\n");
        free(*data as *mut c_void);
        return RPC_S_PROTOCOL_ERROR as RPC_STATUS;
    }

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_http_prepare_out_pipe(
    out_request: HINTERNET,
    async_data: *mut RpcHttpAsyncData,
    cancel_event: HANDLE,
    connection_uuid: *const UUID,
    out_pipe_uuid: *const UUID,
    flow_control_increment: *mut ULONG,
    authorized: BOOL,
) -> RPC_STATUS {
    let mut ret: BOOL;
    let mut status: RPC_STATUS;
    let mut hdr: *mut RpcPktHdr;
    let mut data_from_server: *mut BYTE = core::mem::zeroed();
    let mut pkt_from_server: RpcPktHdr = core::mem::zeroed();
    let mut field1: ULONG = core::mem::zeroed();
    let mut field3: ULONG = core::mem::zeroed();
    let mut buf: [BYTE; 20] = [0; 20];

    if authorized == 0 {
        /* ask wininet to authorize, if necessary */
        status = send_echo_request(out_request, async_data, cancel_event);
        if status != RPC_S_OK {
            return status;
        }
    } else {
        rpcrt4_http_async_read(
            out_request,
            async_data,
            cancel_event,
            core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_void,
            core::mem::size_of::<[BYTE; 20]>() as ::core::ffi::c_uint,
        );
    }

    hdr = RPCRT4_BuildHttpConnectHeader(
        (TRUE as i32),
        connection_uuid,
        out_pipe_uuid,
        core::ptr::null::<UUID>(),
    );
    if hdr.is_null() {
        return (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
    }

    status = insert_content_length_header(out_request, ((*hdr).common.frag_len) as DWORD);
    if status != RPC_S_OK {
        free(hdr as *mut ::core::ffi::c_void);
        return status;
    }

    prepare_async_request(async_data);
    ret = HttpSendRequestW(
        out_request,
        core::ptr::null::<WCHAR>(),
        0,
        hdr as LPVOID,
        ((*hdr).common.frag_len) as _,
    );
    status = wait_async_request(async_data, ret, cancel_event);
    free(hdr as *mut ::core::ffi::c_void);
    if status != RPC_S_OK {
        return status;
    }

    status = rpcrt4_http_check_response(out_request);
    if status != RPC_S_OK {
        return status;
    }

    status = rpcrt4_http_read_http_packet(
        out_request,
        async_data,
        cancel_event,
        core::ptr::addr_of_mut!(pkt_from_server),
        core::ptr::addr_of_mut!(data_from_server),
    );
    if status != RPC_S_OK {
        return status;
    }
    status = RPCRT4_ParseHttpPrepareHeader1(
        core::ptr::addr_of_mut!(pkt_from_server),
        data_from_server,
        core::ptr::addr_of_mut!(field1),
    );
    free(data_from_server as *mut ::core::ffi::c_void);
    if status != RPC_S_OK {
        return status;
    }

    loop {
        status = rpcrt4_http_read_http_packet(
            out_request,
            async_data,
            cancel_event,
            core::ptr::addr_of_mut!(pkt_from_server),
            core::ptr::addr_of_mut!(data_from_server),
        );
        if status != RPC_S_OK {
            return status;
        }
        if pkt_from_server.http.flags != 0x0001 {
            break;
        }

        /* idle packet, wait for the real one */
        free(data_from_server as *mut ::core::ffi::c_void);
        if pkt_from_server.http.num_data_items != 0 {
            ERR!(
                "HTTP idle packet should have no data items instead of %d\n",
                pkt_from_server.http.num_data_items as core::ffi::c_uint
            );
            return (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
        }
    }

    status = RPCRT4_ParseHttpPrepareHeader2(
        core::ptr::addr_of_mut!(pkt_from_server),
        data_from_server,
        core::ptr::addr_of_mut!(field1),
        flow_control_increment,
        core::ptr::addr_of_mut!(field3),
    );
    free(data_from_server as *mut ::core::ffi::c_void);
    if status != RPC_S_OK {
        return status;
    }

    return RPC_S_OK;
}

unsafe extern "C" fn encode_base64(
    mut bin: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_uint,
    mut base64: *mut WCHAR,
) -> UINT {
    let enc: *const u8 = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/\0".as_ptr();
    let mut i: UINT = 0;
    let mut x: UINT = 0;

    while len > 0 {
        /* first 6 bits, all from bin[0] */
        *base64.offset(i as isize) = *enc.offset(
            (((*bin.offset(0 as isize) as u8 as UINT) & 0xfc)
                >> 2) as isize,
        ) as WCHAR;
        i = i.wrapping_add(1);
        x = ((*bin.offset(0 as isize) as u8 as UINT) & 3)
            << 4;

        /* next 6 bits, 2 from bin[0] and 4 from bin[1] */
        if len == 1 {
            *base64.offset(i as isize) = *enc.offset(x as isize) as WCHAR;
            i = i.wrapping_add(1);
            *base64.offset(i as isize) = '=' as WCHAR;
            i = i.wrapping_add(1);
            *base64.offset(i as isize) = '=' as WCHAR;
            i = i.wrapping_add(1);
            break;
        }
        *base64.offset(i as isize) = *enc.offset(
            (x | (((*bin.offset(1 as isize) as u8 as UINT) & 0xf0)
                >> 4)) as isize,
        ) as WCHAR;
        i = i.wrapping_add(1);
        x = ((*bin.offset(1 as isize) as u8 as UINT) & 0x0f)
            << 2;

        /* next 6 bits 4 from bin[1] and 2 from bin[2] */
        if len == 2 {
            *base64.offset(i as isize) = *enc.offset(x as isize) as WCHAR;
            i = i.wrapping_add(1);
            *base64.offset(i as isize) = '=' as WCHAR;
            i = i.wrapping_add(1);
            break;
        }
        *base64.offset(i as isize) = *enc.offset(
            (x | (((*bin.offset(2 as isize) as u8 as UINT) & 0xc0)
                >> 6)) as isize,
        ) as WCHAR;
        i = i.wrapping_add(1);

        /* last 6 bits, all from bin [2] */
        *base64.offset(i as isize) = *enc.offset(
            ((*bin.offset(2 as isize) as u8 as UINT) & 0x3f)
                as isize,
        ) as WCHAR;
        i = i.wrapping_add(1);
        bin = bin.offset(3 as isize);
        len = len.wrapping_sub(3);
    }
    *base64.offset(i as isize) = 0 as WCHAR;
    return i;
}

unsafe extern "C" fn decode_char(mut c: WCHAR) -> ::core::ffi::c_char {
    if c as ::core::ffi::c_int >= 'A' as ::core::ffi::c_int && c as ::core::ffi::c_int <= 'Z' as ::core::ffi::c_int {
        return (c as ::core::ffi::c_int - 'A' as ::core::ffi::c_int) as ::core::ffi::c_char;
    }
    if c as ::core::ffi::c_int >= 'a' as ::core::ffi::c_int && c as ::core::ffi::c_int <= 'z' as ::core::ffi::c_int {
        return (c as ::core::ffi::c_int - 'a' as ::core::ffi::c_int + 26) as ::core::ffi::c_char;
    }
    if c as ::core::ffi::c_int >= '0' as ::core::ffi::c_int && c as ::core::ffi::c_int <= '9' as ::core::ffi::c_int {
        return (c as ::core::ffi::c_int - '0' as ::core::ffi::c_int + 52) as ::core::ffi::c_char;
    }
    if c as ::core::ffi::c_int == '+' as ::core::ffi::c_int {
        return 62 as ::core::ffi::c_char;
    }
    if c as ::core::ffi::c_int == '/' as ::core::ffi::c_int {
        return 63 as ::core::ffi::c_char;
    }
    return 64 as ::core::ffi::c_char;
}

unsafe extern "C" fn decode_base64(base64: *const WCHAR, mut len: u32, buf: *mut i8) -> u32 {
    let mut i: u32 = 0;
    let mut c0: i8;
    let mut c1: i8;
    let mut c2: i8;
    let mut c3: i8;
    let mut p: *const WCHAR = base64;

    while len > 4 {
        c0 = decode_char(*p.offset(0 as isize));
        if c0 as i32 > 63 { return 0; }
        c1 = decode_char(*p.offset(1 as isize));
        if c1 as i32 > 63 { return 0; }
        c2 = decode_char(*p.offset(2 as isize));
        if c2 as i32 > 63 { return 0; }
        c3 = decode_char(*p.offset(3 as isize));
        if c3 as i32 > 63 { return 0; }

        if !buf.is_null() {
            *buf.offset(i.wrapping_add(0) as isize) =
                (((c0 as i32) << 2) | ((c1 as i32) >> 4)) as i8;
            *buf.offset(i.wrapping_add(1) as isize) =
                (((c1 as i32) << 4) | ((c2 as i32) >> 2)) as i8;
            *buf.offset(i.wrapping_add(2) as isize) =
                (((c2 as i32) << 6) | (c3 as i32)) as i8;
        }
        len = len.wrapping_sub(4);
        i = i.wrapping_add(3);
        p = p.offset(4 as isize);
    }
    if *p.offset(2 as isize) == '=' as u16 {
        c0 = decode_char(*p.offset(0 as isize));
        if c0 as i32 > 63 { return 0; }
        c1 = decode_char(*p.offset(1 as isize));
        if c1 as i32 > 63 { return 0; }

        if !buf.is_null() {
            *buf.offset(i as isize) =
                (((c0 as i32) << 2) | ((c1 as i32) >> 4)) as i8;
        }
        i = i.wrapping_add(1);
    } else if *p.offset(3 as isize) == '=' as u16 {
        c0 = decode_char(*p.offset(0 as isize));
        if c0 as i32 > 63 { return 0; }
        c1 = decode_char(*p.offset(1 as isize));
        if c1 as i32 > 63 { return 0; }
        c2 = decode_char(*p.offset(2 as isize));
        if c2 as i32 > 63 { return 0; }

        if !buf.is_null() {
            *buf.offset(i.wrapping_add(0) as isize) =
                (((c0 as i32) << 2) | ((c1 as i32) >> 4)) as i8;
            *buf.offset(i.wrapping_add(1) as isize) =
                (((c1 as i32) << 4) | ((c2 as i32) >> 2)) as i8;
        }
        i = i.wrapping_add(2);
    } else {
        c0 = decode_char(*p.offset(0 as isize));
        if c0 as i32 > 63 { return 0; }
        c1 = decode_char(*p.offset(1 as isize));
        if c1 as i32 > 63 { return 0; }
        c2 = decode_char(*p.offset(2 as isize));
        if c2 as i32 > 63 { return 0; }
        c3 = decode_char(*p.offset(3 as isize));
        if c3 as i32 > 63 { return 0; }

        if !buf.is_null() {
            *buf.offset(i.wrapping_add(0) as isize) =
                (((c0 as i32) << 2) | ((c1 as i32) >> 4)) as i8;
            *buf.offset(i.wrapping_add(1) as isize) =
                (((c1 as i32) << 4) | ((c2 as i32) >> 2)) as i8;
            *buf.offset(i.wrapping_add(2) as isize) =
                (((c2 as i32) << 6) | (c3 as i32)) as i8;
        }
        i = i.wrapping_add(3);
    }
    return i;
}

unsafe extern "C" fn alloc_authinfo() -> *mut authinfo {
    let mut ret: *mut authinfo;

    ret = malloc(core::mem::size_of::<authinfo>()) as *mut authinfo;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    SecInvalidateHandle(core::ptr::addr_of_mut!((*ret).cred));
    SecInvalidateHandle(core::ptr::addr_of_mut!((*ret).ctx));
    memset(
        core::ptr::addr_of_mut!((*ret).exp) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<TimeStamp>(),
    );
    (*ret).scheme = 0;
    (*ret).attr = 0;
    (*ret).max_token = 0;
    (*ret).data = core::ptr::null_mut();
    (*ret).data_len = 0;
    (*ret).finished = (FALSE as i32);
    return ret;
}

unsafe extern "C" fn destroy_authinfo(info: *mut authinfo) {
    if info.is_null() {
        return;
    }

    if SecIsValidHandle!(core::ptr::addr_of_mut!((*info).ctx)) != 0 {
        DeleteSecurityContext(core::ptr::addr_of_mut!((*info).ctx));
    }
    if SecIsValidHandle!(core::ptr::addr_of_mut!((*info).cred)) != 0 {
        FreeCredentialsHandle(core::ptr::addr_of_mut!((*info).cred));
    }

    free((*info).data as *mut core::ffi::c_void);
    free(info as *mut core::ffi::c_void);
}

unsafe extern "C" fn auth_scheme_from_header(header: *const WCHAR) -> DWORD {
    let mut i: u32;
    i = 0;
    while (i as usize) < ARRAY_SIZE!(auth_schemes) as usize {
        if _wcsnicmp(
            header,
            auth_schemes[i as usize].str_0,
            auth_schemes[i as usize].len as usize,
        ) == 0
            && (*header.add(auth_schemes[i as usize].len as usize) == ' ' as WCHAR
                || *header.add(auth_schemes[i as usize].len as usize) == 0)
        {
            return auth_schemes[i as usize].scheme;
        }
        i = i.wrapping_add(1);
    }
    return 0;
}

unsafe extern "C" fn get_authvalue(request: HINTERNET, scheme: DWORD, buffer: *mut WCHAR, buflen: DWORD) -> BOOL {
    let mut len: DWORD;
    let mut index: DWORD = 0;
    loop {
        len = buflen;
        if HttpQueryInfoW(request, HTTP_QUERY_WWW_AUTHENTICATE, buffer as LPVOID, core::ptr::addr_of_mut!(len), core::ptr::addr_of_mut!(index)) == 0 {
            return (FALSE) as BOOL;
        }
        if auth_scheme_from_header(buffer) == scheme {
            break;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn do_authorization(
    mut request: HINTERNET,
    mut servername: *mut SEC_WCHAR,
    mut creds: *const RPC_HTTP_TRANSPORT_CREDENTIALS_W,
    mut auth_ptr: *mut *mut authinfo,
) -> RPC_STATUS {
    let mut info: *mut authinfo = *auth_ptr;
    let mut id: *mut SEC_WINNT_AUTH_IDENTITY_W = (*creds).TransportCredentials;
    let mut status: RPC_STATUS = (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;

    if info.is_null() && {
        info = alloc_authinfo();
        info.is_null()
    } {
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    'sw: {
        match *(*creds).AuthnSchemes.offset(0 as isize) {
            RPC_C_HTTP_AUTHN_SCHEME_BASIC => {
                let mut userlen: ::core::ffi::c_int = WideCharToMultiByte(
                    CP_UTF8 as UINT,
                    0 as DWORD,
                    (*id).User as LPCWSTR,
                    (*id).UserLength as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<CHAR>(),
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
                let mut passlen: ::core::ffi::c_int = WideCharToMultiByte(
                    CP_UTF8 as UINT,
                    0 as DWORD,
                    (*id).Password as LPCWSTR,
                    (*id).PasswordLength as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<CHAR>(),
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );

                (*info).data_len =
                    (userlen + passlen + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                (*info).data = malloc((*info).data_len as size_t) as *mut ::core::ffi::c_char;
                if (*info).data.is_null() {
                    status = (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
                    break 'sw;
                }
                WideCharToMultiByte(
                    CP_UTF8 as UINT,
                    0 as DWORD,
                    (*id).User as LPCWSTR,
                    (*id).UserLength as ::core::ffi::c_int,
                    (*info).data as LPSTR,
                    userlen,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
                *(*info).data.offset(userlen as isize) = ':' as i32 as ::core::ffi::c_char;
                WideCharToMultiByte(
                    CP_UTF8 as UINT,
                    0 as DWORD,
                    (*id).Password as LPCWSTR,
                    (*id).PasswordLength as ::core::ffi::c_int,
                    (*info)
                        .data
                        .offset(userlen as isize)
                        .offset(1 as isize),
                    passlen,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );

                (*info).scheme = RPC_C_HTTP_AUTHN_SCHEME_BASIC as DWORD;
                (*info).finished = TRUE as BOOL;
                status = RPC_S_OK as RPC_STATUS;
                break 'sw;
            }
            RPC_C_HTTP_AUTHN_SCHEME_NTLM | RPC_C_HTTP_AUTHN_SCHEME_NEGOTIATE => {
                static mut ntlmW: [SEC_WCHAR; 5] = [0x004Eu16, 0x0054, 0x004C, 0x004D, 0x0000];
                static mut negotiateW: *const u16 = RUSTCONV_WSTR_C057620377F9.as_ptr();

                let mut ret: SECURITY_STATUS = 0;
                let mut out_desc: SecBufferDesc = ::core::mem::zeroed();
                let mut in_desc: SecBufferDesc = ::core::mem::zeroed();
                let mut out: SecBuffer = ::core::mem::zeroed();
                let mut in_0: SecBuffer = ::core::mem::zeroed();
                let mut flags: ULONG = (ISC_REQ_CONNECTION
                    | ISC_REQ_USE_DCE_STYLE
                    | ISC_REQ_MUTUAL_AUTH
                    | ISC_REQ_DELEGATE) as ULONG;
                let mut scheme: *mut SEC_WCHAR = ::core::ptr::null_mut::<SEC_WCHAR>();
                let mut scheme_len: ::core::ffi::c_int = 0;
                let mut p: *const WCHAR = ::core::ptr::null::<WCHAR>();
                let mut auth_value: [WCHAR; 2048] = [0; 2048];
                let mut size: DWORD = ::core::mem::size_of::<[WCHAR; 2048]>() as DWORD;
                let mut first: BOOL = FALSE as BOOL;

                if *(*creds).AuthnSchemes.offset(0 as isize)
                    == RPC_C_HTTP_AUTHN_SCHEME_NTLM as ULONG
                {
                    scheme = core::ptr::addr_of_mut!(ntlmW) as *mut SEC_WCHAR;
                } else {
                    scheme = negotiateW as *mut SEC_WCHAR;
                }
                scheme_len = lstrlenW(scheme as LPCWSTR);

                if (*auth_ptr).is_null() {
                    let mut exp: TimeStamp = ::core::mem::zeroed();
                    let mut pkg_info: *mut SecPkgInfoW = ::core::ptr::null_mut::<SecPkgInfoW>();

                    ret = AcquireCredentialsHandleW(
                        ::core::ptr::null_mut::<SEC_WCHAR>(),
                        scheme,
                        SECPKG_CRED_OUTBOUND as ULONG,
                        ::core::ptr::null_mut::<_LUID>(),
                        id as PVOID,
                        None,
                        NULL,
                        core::ptr::addr_of_mut!((*info).cred),
                        core::ptr::addr_of_mut!(exp),
                    );
                    if ret != SEC_E_OK as SECURITY_STATUS {
                        break 'sw;
                    }

                    ret = QuerySecurityPackageInfoW(scheme, core::ptr::addr_of_mut!(pkg_info));
                    if ret != SEC_E_OK as SECURITY_STATUS {
                        break 'sw;
                    }

                    (*info).max_token = (*pkg_info).cbMaxToken;
                    FreeContextBuffer(pkg_info as PVOID);
                    first = TRUE as BOOL;
                } else {
                    if (*info).finished != 0
                        || get_authvalue(
                            request,
                            *(*creds).AuthnSchemes.offset(0 as isize) as DWORD,
                            core::ptr::addr_of_mut!(auth_value) as *mut WCHAR,
                            size,
                        ) == 0
                    {
                        break 'sw;
                    }
                    if auth_scheme_from_header(core::ptr::addr_of_mut!(auth_value) as *mut WCHAR)
                        != (*info).scheme
                    {
                        ERR!("authentication scheme changed\n");
                        break 'sw;
                    }
                }

                in_0.BufferType = SECBUFFER_TOKEN as ULONG;
                in_0.cbBuffer = 0 as ULONG;
                in_0.pvBuffer = NULL;

                in_desc.ulVersion = 0 as ULONG;
                in_desc.cBuffers = 1 as ULONG;
                in_desc.pBuffers = core::ptr::addr_of_mut!(in_0) as PSecBuffer;

                p = (core::ptr::addr_of_mut!(auth_value) as *mut WCHAR).offset(scheme_len as isize)
                    as *const WCHAR;
                if first == 0 && *p as ::core::ffi::c_int == ' ' as i32 {
                    p = p.offset(1);
                    let mut len: ::core::ffi::c_int = lstrlenW(p);
                    in_0.cbBuffer = decode_base64(
                        p,
                        len as ::core::ffi::c_uint,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ) as ULONG;
                    in_0.pvBuffer = malloc(in_0.cbBuffer as size_t);
                    if in_0.pvBuffer.is_null() {
                        break 'sw;
                    }
                    decode_base64(
                        p,
                        len as ::core::ffi::c_uint,
                        in_0.pvBuffer as *mut ::core::ffi::c_char,
                    );
                }

                out.BufferType = SECBUFFER_TOKEN as ULONG;
                out.cbBuffer = (*info).max_token;
                out.pvBuffer = malloc(out.cbBuffer as size_t);
                if out.pvBuffer.is_null() {
                    free(in_0.pvBuffer);
                    break 'sw;
                }

                out_desc.ulVersion = 0 as ULONG;
                out_desc.cBuffers = 1 as ULONG;
                out_desc.pBuffers = core::ptr::addr_of_mut!(out) as PSecBuffer;

                ret = InitializeSecurityContextW(
                    if first != 0 {
                        core::ptr::addr_of_mut!((*info).cred)
                    } else {
                        ::core::ptr::null_mut::<_SecHandle>()
                    },
                    if first != 0 {
                        ::core::ptr::null_mut::<_SecHandle>()
                    } else {
                        core::ptr::addr_of_mut!((*info).ctx)
                    },
                    if first != 0 {
                        servername
                    } else {
                        ::core::ptr::null_mut::<SEC_WCHAR>()
                    },
                    flags,
                    0 as ULONG,
                    SECURITY_NETWORK_DREP as ULONG,
                    if !in_0.pvBuffer.is_null() {
                        core::ptr::addr_of_mut!(in_desc)
                    } else {
                        ::core::ptr::null_mut::<_SecBufferDesc>()
                    },
                    0 as ULONG,
                    core::ptr::addr_of_mut!((*info).ctx),
                    core::ptr::addr_of_mut!(out_desc),
                    core::ptr::addr_of_mut!((*info).attr),
                    core::ptr::addr_of_mut!((*info).exp),
                );
                free(in_0.pvBuffer);

                if ret == SEC_E_OK as SECURITY_STATUS {
                    free((*info).data as *mut ::core::ffi::c_void);
                    (*info).data = out.pvBuffer as *mut ::core::ffi::c_char;
                    (*info).data_len = out.cbBuffer as ::core::ffi::c_uint;
                    (*info).finished = TRUE as BOOL;

                    status = RPC_S_OK as RPC_STATUS;
                } else if ret == SEC_I_CONTINUE_NEEDED as SECURITY_STATUS {
                    free((*info).data as *mut ::core::ffi::c_void);
                    (*info).data = out.pvBuffer as *mut ::core::ffi::c_char;
                    (*info).data_len = out.cbBuffer as ::core::ffi::c_uint;

                    status = RPC_S_OK as RPC_STATUS;
                } else {
                    ERR!("InitializeSecurityContextW failed with error 0x%08lx\n", ret);
                    free(out.pvBuffer);
                    break 'sw;
                }
                (*info).scheme = *(*creds).AuthnSchemes.offset(0 as isize) as DWORD;
                break 'sw;
            }
            _ => {
                FIXME!(
                    "scheme %lu not supported\n",
                    *(*creds).AuthnSchemes.offset(0 as isize)
                );
                break 'sw;
            }
        }
    }

    if status != RPC_S_OK as RPC_STATUS {
        destroy_authinfo(info);
        *auth_ptr = ::core::ptr::null_mut::<authinfo>();
        return status;
    }
    *auth_ptr = info;
    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn insert_authorization_header(
    mut request: HINTERNET,
    mut scheme: ULONG,
    mut data: *mut ::core::ffi::c_char,
    mut data_len: ::core::ffi::c_int,
) -> RPC_STATUS {
    static authW: [WCHAR; 15] = [
    0x0041u16, 0x0075, 0x0074, 0x0068, 0x006F, 0x0072, 0x0069, 0x007A, 0x0061, 0x0074,
    0x0069, 0x006F, 0x006E, 0x003A, 0x0020,
];
    static basicW: [WCHAR; 6] = [0x0042u16, 0x0061, 0x0073, 0x0069, 0x0063, 0x0020];
    static negotiateW: [WCHAR; 10] = [0x004Eu16, 0x0065, 0x0067, 0x006F, 0x0074, 0x0069, 0x0061, 0x0074, 0x0065, 0x0020];
    static ntlmW: [WCHAR; 5] = [0x004Eu16, 0x0054, 0x004C, 0x004D, 0x0020];
    let mut scheme_len: ::core::ffi::c_int = 0;
    let mut auth_len: ::core::ffi::c_int = ARRAY_SIZE!(authW) as ::core::ffi::c_int;
    let mut len: ::core::ffi::c_int = ((data_len + 2)
        * 4)
        / 3;
    let mut scheme_str: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut header: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut ptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut status: RPC_STATUS = RPC_S_SERVER_UNAVAILABLE as RPC_STATUS;

    match scheme {
        RPC_C_HTTP_AUTHN_SCHEME_BASIC => {
            scheme_str = core::ptr::addr_of!(basicW) as *const WCHAR;
            scheme_len = ARRAY_SIZE!(basicW) as ::core::ffi::c_int;
        }
        RPC_C_HTTP_AUTHN_SCHEME_NEGOTIATE => {
            scheme_str = core::ptr::addr_of!(negotiateW) as *const WCHAR;
            scheme_len = ARRAY_SIZE!(negotiateW) as ::core::ffi::c_int;
        }
        RPC_C_HTTP_AUTHN_SCHEME_NTLM => {
            scheme_str = core::ptr::addr_of!(ntlmW) as *const WCHAR;
            scheme_len = ARRAY_SIZE!(ntlmW) as ::core::ffi::c_int;
        }
        _ => {
            ERR!("unknown scheme %lu\n", scheme);
            return RPC_S_SERVER_UNAVAILABLE as RPC_STATUS;
        }
    }

    header = malloc(
        ((auth_len + scheme_len + len + 2) as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
    ) as *mut WCHAR;
    if !header.is_null() {
        memcpy(
            header as *mut ::core::ffi::c_void,
            core::ptr::addr_of!(authW) as *const WCHAR as *const ::core::ffi::c_void,
            (auth_len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
        );
        ptr = header.offset(auth_len as isize);
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            scheme_str as *const ::core::ffi::c_void,
            (scheme_len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
        );
        ptr = ptr.offset(scheme_len as isize);
        len = encode_base64(data, data_len as ::core::ffi::c_uint, ptr) as ::core::ffi::c_int;
        *ptr.offset(len as isize) = '\r' as WCHAR;
        len += 1;
        *ptr.offset(len as isize) = '\n' as WCHAR;
        len += 1;
        *ptr.offset(len as isize) = 0 as WCHAR;
        if HttpAddRequestHeadersW(
            request,
            header as LPCWSTR,
            (1 as u32).wrapping_neg() as DWORD,
            (HTTP_ADDREQ_FLAG_ADD | HTTP_ADDREQ_FLAG_REPLACE) as DWORD,
        ) != 0
        {
            status = RPC_S_OK as RPC_STATUS;
        }
        free(header as *mut ::core::ffi::c_void);
    }
    return status;
}

unsafe extern "C" fn drain_content(request: HINTERNET, async_data: *mut RpcHttpAsyncData, cancel_event: HANDLE) {
    let mut count: DWORD;
    let mut len: DWORD = 0 as DWORD;
    let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let mut buf: [::core::ffi::c_char; 2048] = [0; 2048];

    HttpQueryInfoW(
        request,
        (HTTP_QUERY_FLAG_NUMBER | HTTP_QUERY_CONTENT_LENGTH) as DWORD,
        core::ptr::addr_of_mut!(len) as LPVOID,
        core::ptr::addr_of_mut!(size),
        core::ptr::null_mut::<DWORD>(),
    );
    if len == 0 {
        return;
    }
    loop {
        count = min!(
            core::mem::size_of_val(&buf) as DWORD,
            len,
        );
        if rpcrt4_http_async_read(
            request,
            async_data,
            cancel_event,
            core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_void,
            count as ::core::ffi::c_uint,
        ) <= 0 as ::core::ffi::c_int
        {
            return;
        }
        len = len.wrapping_sub(count);
    }
}

unsafe extern "C" fn authorize_request(httpc: *mut RpcConnection_http, request: HINTERNET) -> RPC_STATUS {
    let mut info: *mut authinfo = core::ptr::null_mut();
    let mut status: RPC_STATUS;
    let mut ret: BOOL;

    loop {
        status = do_authorization(
            request,
            (*httpc).servername,
            (*(*(*httpc).common.QOS).qos).u.HttpCredentials,
            core::ptr::addr_of_mut!(info),
        );
        if status != RPC_S_OK {
            break;
        }

        status = insert_authorization_header(
            request,
            (*info).scheme,
            (*info).data,
            (*info).data_len as core::ffi::c_int,
        );
        if status != RPC_S_OK {
            break;
        }

        prepare_async_request((*httpc).async_data);
        ret = HttpSendRequestW(
            request,
            core::ptr::null::<WCHAR>(),
            0,
            core::ptr::null_mut(),
            0,
        );
        status = wait_async_request((*httpc).async_data, ret, (*httpc).cancel_event);
        if status != RPC_S_OK || (*info).finished != 0 {
            break;
        }

        status = rpcrt4_http_check_response(request);
        if status != RPC_S_OK && status != (ERROR_ACCESS_DENIED as RPC_STATUS) {
            break;
        }
        drain_content(request, (*httpc).async_data, (*httpc).cancel_event);
    }

    if (*info).scheme != RPC_C_HTTP_AUTHN_SCHEME_BASIC {
        HttpAddRequestHeadersW(
            request,
            RUSTCONV_WSTR_DA0221B5BD0B.as_ptr(),
            (1 as u32).wrapping_neg(),
            HTTP_ADDREQ_FLAG_REPLACE | HTTP_ADDREQ_FLAG_ADD,
        );
    }

    destroy_authinfo(info);
    return status;
}

unsafe extern "C" fn has_credentials(mut httpc: *mut RpcConnection_http) -> BOOL {
    let mut creds: *mut RPC_HTTP_TRANSPORT_CREDENTIALS_W =
        ::core::ptr::null_mut::<RPC_HTTP_TRANSPORT_CREDENTIALS_W>();
    let mut id: *mut SEC_WINNT_AUTH_IDENTITY_W =
        ::core::ptr::null_mut::<SEC_WINNT_AUTH_IDENTITY_W>();
    if (*httpc).common.QOS.is_null()
        || (*(*(*httpc).common.QOS).qos).AdditionalSecurityInfoType
            != RPC_C_AUTHN_INFO_TYPE_HTTP as ULONG
    {
        return (FALSE) as BOOL;
    }
    creds = (*(*(*httpc).common.QOS).qos).u.HttpCredentials;
    if (*creds).AuthenticationTarget != RPC_C_HTTP_AUTHN_TARGET_SERVER as ULONG
        || (*creds).NumberOfAuthnSchemes == 0
    {
        return (FALSE) as BOOL;
    }
    id = (*creds).TransportCredentials;
    if id.is_null() || (*id).User.is_null() || (*id).Password.is_null() {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn is_secure(httpc: *mut RpcConnection_http) -> BOOL {
    return (!(*httpc).common.QOS.is_null()
        && ((*(*(*httpc).common.QOS).qos).AdditionalSecurityInfoType
            == RPC_C_AUTHN_INFO_TYPE_HTTP as ULONG)
        && (((*(*(*(*httpc).common.QOS).qos).u.HttpCredentials).Flags
            & RPC_C_HTTP_FLAG_USE_SSL as ULONG)
            != 0)) as BOOL;
}

unsafe extern "C" fn set_auth_cookie(httpc: *mut RpcConnection_http, value: *const WCHAR) -> RPC_STATUS {
    static mut httpW: [WCHAR; 5] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0000];
    static mut httpsW: [WCHAR; 6] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x0000];
    let mut uc: URL_COMPONENTSW = core::mem::zeroed();
    let mut len: DWORD = 0;
    let mut url: *mut WCHAR;
    let mut ret: BOOL;

    if value.is_null() {
        return RPC_S_OK;
    }

    uc.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    uc.lpszScheme = (if is_secure(httpc) != 0 {
        core::ptr::addr_of_mut!(httpsW) as *mut WCHAR
    } else {
        core::ptr::addr_of_mut!(httpW) as *mut WCHAR
    }) as LPWSTR;
    uc.dwSchemeLength = 0;
    uc.lpszHostName = (*httpc).servername as LPWSTR;
    uc.dwHostNameLength = 0;
    uc.nPort = 0;
    uc.lpszUserName = core::ptr::null_mut();
    uc.dwUserNameLength = 0;
    uc.lpszPassword = core::ptr::null_mut();
    uc.dwPasswordLength = 0;
    uc.lpszUrlPath = core::ptr::null_mut();
    uc.dwUrlPathLength = 0;
    uc.lpszExtraInfo = core::ptr::null_mut();
    uc.dwExtraInfoLength = 0;

    if InternetCreateUrlW(
        core::ptr::addr_of_mut!(uc),
        0,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(len),
    ) == 0
        && GetLastError() != ERROR_INSUFFICIENT_BUFFER
    {
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    url = malloc(len as usize) as *mut WCHAR;
    if url.is_null() {
        return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
    }

    len = len / (core::mem::size_of::<WCHAR>() as DWORD) - 1;
    if InternetCreateUrlW(
        core::ptr::addr_of_mut!(uc),
        0,
        url as LPWSTR,
        core::ptr::addr_of_mut!(len),
    ) == 0
    {
        free(url as *mut core::ffi::c_void);
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    ret = InternetSetCookieW(url as LPCWSTR, core::ptr::null(), value as LPCWSTR);
    free(url as *mut core::ffi::c_void);
    if ret == 0 {
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_ncacn_http_open(Connection: *mut RpcConnection) -> RPC_STATUS {
    let httpc: *mut RpcConnection_http = Connection as *mut RpcConnection_http;
    static wszRpcProxyPrefix: [WCHAR; 19] = [
    0x002Fu16, 0x0072, 0x0070, 0x0063, 0x002F, 0x0072, 0x0070, 0x0063, 0x0070, 0x0072,
    0x006F, 0x0078, 0x0079, 0x002E, 0x0064, 0x006C, 0x006C, 0x003F, 0x0000,
];
    let mut wszAcceptTypes: [LPCWSTR; 2] = [RUSTCONV_WSTR_9B9FDC01B287.as_ptr(), core::ptr::null()];
    let mut flags: DWORD = 0;
    let mut url: *mut WCHAR = core::ptr::null_mut();
    let mut status: RPC_STATUS;
    let mut secure: BOOL;
    let mut credentials: BOOL;
    let mut timer_data: *mut HttpTimerThreadData;
    let mut thread: HANDLE;

    if (*Connection).server != 0 {
        ERR!("ncacn_http servers not supported yet\n");
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    if !(*httpc).in_request.is_null() {
        return RPC_S_OK;
    }

    (*(*httpc).async_data).completion_event = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
    );

    UuidCreate(core::ptr::addr_of_mut!((*httpc).connection_uuid));
    UuidCreate(core::ptr::addr_of_mut!((*httpc).in_pipe_uuid));
    UuidCreate(core::ptr::addr_of_mut!((*httpc).out_pipe_uuid));

    status = rpcrt4_http_internet_connect(httpc);
    if status != RPC_S_OK {
        return status;
    }

    url = malloc(
        (core::mem::size_of::<[WCHAR; 19]>() as size_t).wrapping_add(
            (strlen((*Connection).NetworkAddr as *const ::core::ffi::c_char)
                + 1
                + strlen((*Connection).Endpoint as *const ::core::ffi::c_char))
                * (core::mem::size_of::<WCHAR>() as size_t),
        ),
    ) as *mut WCHAR;
    if url.is_null() {
        return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
    }
    memcpy(
        url as *mut ::core::ffi::c_void,
        core::ptr::addr_of!(wszRpcProxyPrefix) as *const ::core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 19]>() as size_t,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        (*Connection).NetworkAddr as LPCSTR,
        -(1),
        url.offset(ARRAY_SIZE!(wszRpcProxyPrefix) as isize - 1),
        (strlen((*Connection).NetworkAddr as *const ::core::ffi::c_char)
            + 1) as ::core::ffi::c_int,
    );
    lstrcatW(url as LPWSTR, RUSTCONV_WSTR_4D70F4A881C7.as_ptr());
    MultiByteToWideChar(
        CP_ACP,
        0,
        (*Connection).Endpoint as LPCSTR,
        -(1),
        url.offset(lstrlenW(url as LPCWSTR) as isize),
        (strlen((*Connection).Endpoint as *const ::core::ffi::c_char)
            + 1) as ::core::ffi::c_int,
    );

    secure = is_secure(httpc);
    credentials = has_credentials(httpc);

    flags = INTERNET_FLAG_KEEP_CONNECTION | INTERNET_FLAG_PRAGMA_NOCACHE | INTERNET_FLAG_NO_CACHE_WRITE
        | INTERNET_FLAG_NO_AUTO_REDIRECT;
    if secure != 0 {
        flags |= INTERNET_FLAG_SECURE;
    }
    if credentials != 0 {
        flags |= INTERNET_FLAG_NO_AUTH;
    }

    status = set_auth_cookie(httpc, (*Connection).CookieAuth as *const WCHAR);
    if status != RPC_S_OK {
        free(url as *mut ::core::ffi::c_void);
        return status;
    }
    (*httpc).in_request = HttpOpenRequestW(
        (*httpc).session,
        RUSTCONV_WSTR_AB18F4C35A17.as_ptr(),
        url as LPCWSTR,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::addr_of_mut!(wszAcceptTypes) as *mut LPCWSTR,
        flags,
        (*httpc).async_data as DWORD_PTR,
    );
    if (*httpc).in_request.is_null() {
        ERR!(
            "HttpOpenRequestW failed with error %ld\n",
            GetLastError()
        );
        free(url as *mut ::core::ffi::c_void);
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    if credentials != 0 {
        status = authorize_request(httpc, (*httpc).in_request);
        if status != RPC_S_OK {
            free(url as *mut ::core::ffi::c_void);
            return status;
        }
        status = rpcrt4_http_check_response((*httpc).in_request);
        if status != RPC_S_OK {
            free(url as *mut ::core::ffi::c_void);
            return status;
        }
        drain_content(
            (*httpc).in_request,
            (*httpc).async_data,
            (*httpc).cancel_event,
        );
    }

    (*httpc).out_request = HttpOpenRequestW(
        (*httpc).session,
        RUSTCONV_WSTR_B9A05135A409.as_ptr(),
        url as LPCWSTR,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::addr_of_mut!(wszAcceptTypes) as *mut LPCWSTR,
        flags,
        (*httpc).async_data as DWORD_PTR,
    );
    free(url as *mut ::core::ffi::c_void);
    if (*httpc).out_request.is_null() {
        ERR!(
            "HttpOpenRequestW failed with error %ld\n",
            GetLastError()
        );
        return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
    }

    if credentials != 0 {
        status = authorize_request(httpc, (*httpc).out_request);
        if status != RPC_S_OK {
            return status;
        }
    }

    status = rpcrt4_http_prepare_in_pipe(
        (*httpc).in_request,
        (*httpc).async_data,
        (*httpc).cancel_event,
        core::ptr::addr_of_mut!((*httpc).connection_uuid),
        core::ptr::addr_of_mut!((*httpc).in_pipe_uuid),
        core::ptr::addr_of_mut!((*(*Connection).assoc).http_uuid),
        credentials,
    );
    if status != RPC_S_OK {
        return status;
    }

    status = rpcrt4_http_prepare_out_pipe(
        (*httpc).out_request,
        (*httpc).async_data,
        (*httpc).cancel_event,
        core::ptr::addr_of_mut!((*httpc).connection_uuid),
        core::ptr::addr_of_mut!((*httpc).out_pipe_uuid),
        core::ptr::addr_of_mut!((*httpc).flow_control_increment),
        credentials,
    );
    if status != RPC_S_OK {
        return status;
    }

    (*httpc).flow_control_mark = (*httpc).flow_control_increment / 2;
    (*httpc).last_sent_time = GetTickCount();
    (*httpc).timer_cancelled = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
    );

    timer_data = malloc(core::mem::size_of::<HttpTimerThreadData>() as size_t)
        as *mut HttpTimerThreadData;
    if timer_data.is_null() {
        return (ERROR_OUTOFMEMORY) as RPC_STATUS;
    }
    (*timer_data).timer_param = (*httpc).in_request as PVOID;
    (*timer_data).last_sent_time = core::ptr::addr_of_mut!((*httpc).last_sent_time);
    (*timer_data).timer_cancelled = (*httpc).timer_cancelled;
    thread = CreateThread(
        core::ptr::null_mut(),
        0,
        Some(rpcrt4_http_timer_thread),
        timer_data as PVOID,
        0,
        core::ptr::null_mut(),
    );
    if thread.is_null() {
        free(timer_data as *mut ::core::ffi::c_void);
        return GetLastError() as RPC_STATUS;
    }
    CloseHandle(thread);

    return RPC_S_OK;
}

unsafe extern "C" fn rpcrt4_ncacn_http_handoff(old_conn: *mut RpcConnection, new_conn: *mut RpcConnection) -> RPC_STATUS {
    assert!(0 != 0);
    return (RPC_S_SERVER_UNAVAILABLE) as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_ncacn_http_read(
    Connection: *mut RpcConnection,
    buffer: *mut core::ffi::c_void,
    count: core::ffi::c_uint,
) -> core::ffi::c_int {
    let httpc: *mut RpcConnection_http = Connection as *mut RpcConnection_http;
    return rpcrt4_http_async_read(
        (*httpc).out_request,
        (*httpc).async_data,
        (*httpc).cancel_event,
        buffer,
        count,
    );
}

unsafe extern "C" fn rpcrt4_ncacn_http_receive_fragment(
    Connection: *mut RpcConnection,
    Header: *mut *mut RpcPktHdr,
    Payload: *mut *mut core::ffi::c_void,
) -> RPC_STATUS {
    let httpc: *mut RpcConnection_http = Connection as *mut RpcConnection_http;
    let mut status: RPC_STATUS = 0;
    let mut hdr_length: DWORD = 0;
    let mut dwRead: LONG = 0;
    let mut common_hdr: RpcPktCommonHdr = core::mem::zeroed();

    *Header = core::ptr::null_mut();

    TRACE!("(%p, %p, %p)\n", Connection, Header, Payload);

    'again: loop {
        'fail: {
            /* read packet common header */
            dwRead = rpcrt4_ncacn_http_read(
                Connection,
                core::ptr::addr_of_mut!(common_hdr) as *mut core::ffi::c_void,
                core::mem::size_of::<RpcPktCommonHdr>() as core::ffi::c_uint,
            ) as LONG;
            if dwRead as usize != core::mem::size_of::<RpcPktCommonHdr>() {
                WARN!("Short read of header, %ld bytes\n", dwRead);
                status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                break 'fail;
            }
            if memcmp(
                core::ptr::addr_of!(common_hdr) as *const core::ffi::c_void,
                b"HTTP/1.1\0".as_ptr() as *const core::ffi::c_char as *const core::ffi::c_void,
                core::mem::size_of::<[core::ffi::c_char; 9]>() as usize,
            ) == 0
                || memcmp(
                    core::ptr::addr_of!(common_hdr) as *const core::ffi::c_void,
                    b"HTTP/1.0\0".as_ptr() as *const core::ffi::c_char as *const core::ffi::c_void,
                    core::mem::size_of::<[core::ffi::c_char; 9]>() as usize,
                ) == 0
            {
                FIXME!(
                    "server returned %s\n",
                    debugstr_a(core::ptr::addr_of!(common_hdr) as *const core::ffi::c_char)
                );
                status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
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

            *Header = malloc(hdr_length as usize) as *mut RpcPktHdr;
            if (*Header).is_null() {
                status = (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
                break 'fail;
            }
            memcpy(
                *Header as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(common_hdr) as *const core::ffi::c_void,
                core::mem::size_of::<RpcPktCommonHdr>() as usize,
            );

            /* read the rest of packet header */
            dwRead = rpcrt4_ncacn_http_read(
                Connection,
                (core::ptr::addr_of_mut!((**Header).common))
                    .offset(1 as isize) as *mut core::ffi::c_void,
                (hdr_length as usize)
                    .wrapping_sub(core::mem::size_of::<RpcPktCommonHdr>() as usize)
                    as core::ffi::c_uint,
            ) as LONG;
            if dwRead as usize
                != (hdr_length as usize)
                    .wrapping_sub(core::mem::size_of::<RpcPktCommonHdr>() as usize)
            {
                WARN!(
                    "bad header length, %ld bytes, hdr_length %ld\n",
                    dwRead,
                    hdr_length
                );
                status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                break 'fail;
            }

            if (common_hdr.frag_len as DWORD).wrapping_sub(hdr_length) != 0 {
                *Payload = malloc(
                    (common_hdr.frag_len as DWORD).wrapping_sub(hdr_length) as usize,
                ) as *mut core::ffi::c_void;
                if (*Payload).is_null() {
                    status = (RPC_S_OUT_OF_RESOURCES) as RPC_STATUS;
                    break 'fail;
                }

                dwRead = rpcrt4_ncacn_http_read(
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
                    status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                    break 'fail;
                }
            } else {
                *Payload = core::ptr::null_mut();
            }

            if ((**Header).common.ptype) as u32 == PKT_HTTP {
                if RPCRT4_IsValidHttpPacket(
                    *Header,
                    *Payload as *mut u8,
                    (common_hdr.frag_len as DWORD).wrapping_sub(hdr_length) as u16,
                ) == 0
                {
                    ERR!(
                        "invalid http packet of length %d bytes\n",
                        (**Header).common.frag_len as core::ffi::c_int
                    );
                    status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                    break 'fail;
                }
                if (**Header).http.flags == 0x0001 {
                    TRACE!("http idle packet, waiting for real packet\n");
                    if (**Header).http.num_data_items != 0 {
                        ERR!(
                            "HTTP idle packet should have no data items instead of %d\n",
                            (**Header).http.num_data_items as core::ffi::c_int
                        );
                        status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                        break 'fail;
                    }
                } else if (**Header).http.flags == 0x0002 {
                    let mut bytes_transmitted: ULONG = 0;
                    let mut flow_control_increment: ULONG = 0;
                    let mut pipe_uuid: UUID = core::mem::zeroed();
                    status = RPCRT4_ParseHttpFlowControlHeader(
                        *Header,
                        *Payload as *mut u8,
                        (*Connection).server,
                        core::ptr::addr_of_mut!(bytes_transmitted),
                        core::ptr::addr_of_mut!(flow_control_increment),
                        core::ptr::addr_of_mut!(pipe_uuid),
                    );
                    if status != RPC_S_OK {
                        break 'fail;
                    }
                    TRACE!(
                        "received http flow control header (0x%lx, 0x%lx, %s)\n",
                        bytes_transmitted,
                        flow_control_increment,
                        debugstr_guid(core::ptr::addr_of_mut!(pipe_uuid))
                    );
                } else {
                    FIXME!(
                        "unrecognised http packet with flags 0x%04x\n",
                        (**Header).http.flags as core::ffi::c_int
                    );
                    status = (RPC_S_PROTOCOL_ERROR) as RPC_STATUS;
                    break 'fail;
                }
                free(*Header as *mut core::ffi::c_void);
                *Header = core::ptr::null_mut();
                free(*Payload);
                *Payload = core::ptr::null_mut();
                continue 'again;
            }

            /* success */
            status = RPC_S_OK;

            (*httpc).bytes_received = (*httpc)
                .bytes_received
                .wrapping_add(common_hdr.frag_len as ULONG);

            TRACE!(
                "httpc->bytes_received = 0x%lx\n",
                (*httpc).bytes_received
            );

            if (*httpc).bytes_received > (*httpc).flow_control_mark {
                let mut hdr: *mut RpcPktHdr = RPCRT4_BuildHttpFlowControlHeader(
                    (*httpc).common.server,
                    (*httpc).bytes_received,
                    (*httpc).flow_control_increment,
                    core::ptr::addr_of_mut!((*httpc).out_pipe_uuid),
                );
                if !hdr.is_null() {
                    let mut bytes_written: DWORD = 0;
                    let mut ret2: BOOL = 0;
                    TRACE!(
                        "sending flow control packet at 0x%lx\n",
                        (*httpc).bytes_received
                    );
                    ret2 = InternetWriteFile(
                        (*httpc).in_request,
                        hdr as LPCVOID,
                        (*hdr).common.frag_len as DWORD,
                        core::ptr::addr_of_mut!(bytes_written),
                    );
                    free(hdr as *mut core::ffi::c_void);
                    if ret2 != 0 {
                        (*httpc).flow_control_mark = (*httpc).bytes_received.wrapping_add(
                            (*httpc)
                                .flow_control_increment
                                .wrapping_div(2 as ULONG),
                        );
                    }
                }
            }
        }

        if status != RPC_S_OK {
            free(*Header as *mut core::ffi::c_void);
            *Header = core::ptr::null_mut();
            free(*Payload);
            *Payload = core::ptr::null_mut();
        }
        return status;
    }
}

unsafe extern "C" fn rpcrt4_ncacn_http_write(
    Connection: *mut RpcConnection,
    buffer: *const core::ffi::c_void,
    count: core::ffi::c_uint,
) -> core::ffi::c_int {
    let httpc: *mut RpcConnection_http = Connection as *mut RpcConnection_http;
    let mut bytes_written: DWORD = 0;
    let mut ret: BOOL = 0;

    (*httpc).last_sent_time = !(0 as DWORD); /* disable idle packet sending */
    ret = InternetWriteFile(
        (*httpc).in_request,
        buffer as LPCVOID,
        count as DWORD,
        core::ptr::addr_of_mut!(bytes_written),
    );
    (*httpc).last_sent_time = GetTickCount();

    return if ret != 0 {
        bytes_written as core::ffi::c_int
    } else {
        -(1 as core::ffi::c_int)
    };
}

unsafe extern "C" fn rpcrt4_ncacn_http_close(Connection: *mut RpcConnection) -> i32 {
    let httpc: *mut RpcConnection_http = Connection as *mut RpcConnection_http;
    TRACE!("\n");
    SetEvent((*httpc).timer_cancelled);
    if !(*httpc).in_request.is_null() {
        InternetCloseHandle((*httpc).in_request);
    }
    (*httpc).in_request = core::ptr::null_mut();
    if !(*httpc).out_request.is_null() {
        InternetCloseHandle((*httpc).out_request);
    }
    (*httpc).out_request = core::ptr::null_mut();
    if !(*httpc).app_info.is_null() {
        InternetCloseHandle((*httpc).app_info);
    }
    (*httpc).app_info = core::ptr::null_mut();
    if !(*httpc).session.is_null() {
        InternetCloseHandle((*httpc).session);
    }
    (*httpc).session = core::ptr::null_mut();
    RpcHttpAsyncData_Release((*httpc).async_data);
    if !(*httpc).cancel_event.is_null() {
        CloseHandle((*httpc).cancel_event);
    }
    free((*httpc).servername as *mut core::ffi::c_void);
    (*httpc).servername = core::ptr::null_mut();

    return 0;
}

unsafe extern "C" fn rpcrt4_ncacn_http_close_read(conn: *mut RpcConnection) {
    rpcrt4_ncacn_http_close(conn);
}

unsafe extern "C" fn rpcrt4_ncacn_http_cancel_call(Connection: *mut RpcConnection) {
    let httpc: *mut RpcConnection_http = Connection as *mut RpcConnection_http;
    SetEvent((*httpc).cancel_event);
}

unsafe extern "C" fn rpcrt4_ncacn_http_is_server_listening(endpoint: *const i8) -> RPC_STATUS {
    // FIXME("\n");
    (RPC_S_ACCESS_DENIED as i32)
}

unsafe extern "C" fn rpcrt4_ncacn_http_wait_for_incoming_data(
    Connection: *mut RpcConnection,
) -> ::core::ffi::c_int {
    let httpc: *mut RpcConnection_http = Connection as *mut RpcConnection_http;
    let mut ret: BOOL;
    let mut status: RPC_STATUS;
    prepare_async_request((*httpc).async_data);
    ret = InternetQueryDataAvailable(
        (*httpc).out_request,
        core::ptr::addr_of_mut!((*(*httpc).async_data).inet_buffers.dwBufferLength),
        IRF_ASYNC as DWORD,
        0 as DWORD_PTR,
    );
    status = wait_async_request((*httpc).async_data, ret, (*httpc).cancel_event);
    return if status == RPC_S_OK as RPC_STATUS {
        0 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    };
}

unsafe extern "C" fn rpcrt4_ncacn_http_get_top_of_tower(
    tower_data: *mut core::ffi::c_uchar,
    networkaddr: *const core::ffi::c_char,
    endpoint: *const core::ffi::c_char,
) -> usize {
    return rpcrt4_ip_tcp_get_top_of_tower(
        tower_data,
        networkaddr,
        EPM_PROTOCOL_HTTP as core::ffi::c_uchar,
        endpoint,
    );
}

unsafe extern "C" fn rpcrt4_ncacn_http_parse_top_of_tower(
    mut tower_data: *const ::core::ffi::c_uchar,
    mut tower_size: size_t,
    mut networkaddr: *mut *mut ::core::ffi::c_char,
    mut endpoint: *mut *mut ::core::ffi::c_char,
) -> RPC_STATUS {
    return rpcrt4_ip_tcp_parse_top_of_tower(
        tower_data,
        tower_size,
        networkaddr,
        EPM_PROTOCOL_HTTP as ::core::ffi::c_uchar,
        endpoint,
    );
}
#[no_mangle]
pub unsafe extern "C" fn rpcrt4_get_protseq_ops(protseq: *const ::core::ffi::c_char) -> *const protseq_ops {
    let mut i: core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!(protseq_list) as usize {
        if strcmp(protseq_list[i as usize].name, protseq) == 0 {
            return (core::ptr::addr_of!(protseq_list) as *const protseq_ops).offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return core::ptr::null::<protseq_ops>();
}

unsafe extern "C" fn rpcrt4_get_conn_protseq_ops(
    mut protseq: *const ::core::ffi::c_char,
) -> *const connection_ops {
    let mut i: ::core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!(conn_protseq_list) as usize {
        if strcmp(conn_protseq_list[i as usize].name, protseq) == 0 {
            return &raw const conn_protseq_list[i as usize] as *const connection_ops;
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null::<connection_ops>();
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_OpenClientConnection(Connection: *mut RpcConnection) -> RPC_STATUS {
    assert!((*Connection).server == 0);
    return (*(*Connection).ops)
        .open_connection_client
        .unwrap_unchecked()(Connection);
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_CloseConnection(Connection: *mut RpcConnection) -> RPC_STATUS {
    if SecIsValidHandle!(core::ptr::addr_of_mut!((*Connection).ctx)) != 0 {
        DeleteSecurityContext(core::ptr::addr_of_mut!((*Connection).ctx));
        SecInvalidateHandle(core::ptr::addr_of_mut!((*Connection).ctx));
    }
    rpcrt4_conn_close(Connection);
    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_CreateConnection(
    Connection: *mut *mut RpcConnection,
    server: BOOL,
    Protseq: LPCSTR,
    NetworkAddr: LPCSTR,
    Endpoint: LPCSTR,
    NetworkOptions: LPCWSTR,
    AuthInfo: *mut RpcAuthInfo,
    QOS: *mut RpcQualityOfService,
    CookieAuth: LPCWSTR,
) -> RPC_STATUS {
    static mut next_id: LONG = 0;
    let mut ops: *const connection_ops = core::ptr::null::<connection_ops>();
    let mut NewConnection: *mut RpcConnection = core::ptr::null_mut::<RpcConnection>();

    ops = rpcrt4_get_conn_protseq_ops(Protseq as *const ::core::ffi::c_char);
    if ops.is_null() {
        FIXME!("not supported for protseq %s\n", Protseq);
        return RPC_S_PROTSEQ_NOT_SUPPORTED as RPC_STATUS;
    }

    NewConnection = (*ops).alloc.unwrap_unchecked()();
    (*NewConnection).ref_ = 1 as LONG;
    (*NewConnection).server = server;
    (*NewConnection).ops = ops;
    (*NewConnection).NetworkAddr =
        strdup(NetworkAddr as *const ::core::ffi::c_char) as LPSTR;
    (*NewConnection).Endpoint =
        strdup(Endpoint as *const ::core::ffi::c_char) as LPSTR;
    (*NewConnection).NetworkOptions =
        wcsdup(NetworkOptions as *const wchar_t) as LPWSTR;
    (*NewConnection).CookieAuth =
        wcsdup(CookieAuth as *const wchar_t) as LPWSTR;
    (*NewConnection).MaxTransmissionSize = RPC_MAX_PACKET_SIZE as USHORT;
    (*NewConnection).NextCallId = 1 as USHORT;

    SecInvalidateHandle(&raw mut (*NewConnection).ctx as PSecHandle);
    if !AuthInfo.is_null() {
        RpcAuthInfo_AddRef(AuthInfo);
    }
    (*NewConnection).AuthInfo = AuthInfo;
    (*NewConnection).auth_context_id =
        InterlockedIncrement(core::ptr::addr_of_mut!(next_id) as *mut ::core::ffi::c_long)
            as ULONG;
    if !QOS.is_null() {
        RpcQualityOfService_AddRef(QOS);
    }
    (*NewConnection).QOS = QOS;

    list_init(&raw mut (*NewConnection).conn_pool_entry);
    list_init(&raw mut (*NewConnection).protseq_entry);

    TRACE!("connection: %p\n", NewConnection);

    *Connection = NewConnection;

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn rpcrt4_spawn_connection(old_connection: *mut RpcConnection) -> *mut RpcConnection {
    let mut connection: *mut RpcConnection = core::ptr::null_mut();
    let mut err: RPC_STATUS;

    err = RPCRT4_CreateConnection(
        core::ptr::addr_of_mut!(connection),
        (*old_connection).server,
        rpcrt4_conn_get_name(old_connection) as LPCSTR,
        (*old_connection).NetworkAddr as LPCSTR,
        (*old_connection).Endpoint as LPCSTR,
        core::ptr::null::<WCHAR>(),
        (*old_connection).AuthInfo,
        (*old_connection).QOS,
        (*old_connection).CookieAuth as LPCWSTR,
    );
    if err != RPC_S_OK as RPC_STATUS {
        return core::ptr::null_mut();
    }

    rpcrt4_conn_handoff(old_connection, connection);
    if !(*old_connection).protseq.is_null() {
        EnterCriticalSection(core::ptr::addr_of_mut!((*(*old_connection).protseq).cs));
        (*connection).protseq = (*old_connection).protseq;
        list_add_tail(
            core::ptr::addr_of_mut!((*(*old_connection).protseq).connections),
            core::ptr::addr_of_mut!((*connection).protseq_entry),
        );
        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*old_connection).protseq).cs));
    }
    return connection;
}
#[no_mangle]
pub unsafe extern "C" fn rpcrt4_conn_release_and_wait(connection: *mut RpcConnection) {
    let mut event: HANDLE = core::ptr::null_mut();

    if (*connection).ref_ > 1 {
        (*connection).wait_release = CreateEventW(
            core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
            (TRUE) as BOOL,
            (FALSE) as BOOL,
            core::ptr::null::<WCHAR>(),
        );
        event = (*connection).wait_release;
    }

    RPCRT4_ReleaseConnection(connection);

    if !event.is_null() {
        WaitForSingleObject(event, INFINITE);
        CloseHandle(event);
    }
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_GrabConnection(mut connection: *mut RpcConnection) -> *mut RpcConnection {
    let mut ref_0: LONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*connection).ref_) as *mut ::core::ffi::c_long,
    ) as LONG;
    TRACE!("%p ref=%lu\n", connection, ref_0);
    return connection;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ReleaseConnection(connection: *mut RpcConnection) {
    let mut ref_0: LONG = 0;
    if !(*connection).protseq.is_null() {
        EnterCriticalSection(core::ptr::addr_of_mut!((*(*connection).protseq).cs));
        ref_0 = InterlockedDecrement(core::ptr::addr_of_mut!((*connection).ref_) as *mut LONG) as LONG;
        if ref_0 == 0 {
            list_remove(core::ptr::addr_of_mut!((*connection).protseq_entry));
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!((*(*connection).protseq).cs));
    } else {
        ref_0 = InterlockedDecrement(core::ptr::addr_of_mut!((*connection).ref_) as *mut LONG) as LONG;
    }

    WINE_TRACE!("%p ref=%lu\n", connection, ref_0);

    if ref_0 == 0 {
        RPCRT4_CloseConnection(connection);
        free((*connection).Endpoint as *mut ::core::ffi::c_void);
        free((*connection).NetworkAddr as *mut ::core::ffi::c_void);
        free((*connection).NetworkOptions as *mut ::core::ffi::c_void);
        free((*connection).CookieAuth as *mut ::core::ffi::c_void);
        if !(*connection).AuthInfo.is_null() {
            RpcAuthInfo_Release((*connection).AuthInfo);
        }
        if !(*connection).QOS.is_null() {
            RpcQualityOfService_Release((*connection).QOS);
        }

        /* server-only */
        if !(*connection).server_binding.is_null() {
            RPCRT4_ReleaseBinding((*connection).server_binding as *mut RpcBinding);
        } else if !(*connection).assoc.is_null() {
            RpcAssoc_ConnectionReleased((*connection).assoc as *mut RpcAssoc);
        }

        if !(*connection).wait_release.is_null() {
            SetEvent((*connection).wait_release);
        }

        free(connection as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_IsServerListening(protseq: *const ::core::ffi::c_char, endpoint: *const ::core::ffi::c_char) -> RPC_STATUS {
    let mut ops: *const connection_ops = core::ptr::null::<connection_ops>();
    ops = rpcrt4_get_conn_protseq_ops(protseq);
    if ops.is_null() {
        FIXME!("not supported for protseq %s\n", protseq);
        return (RPC_S_INVALID_BINDING) as RPC_STATUS;
    }

    return (*ops).is_server_listening.unwrap_unchecked()(endpoint);
}
#[no_mangle]
pub unsafe extern "C" fn RpcTransport_GetTopOfTower(tower_data: *mut ::core::ffi::c_uchar, tower_size: *mut size_t, protseq: *const ::core::ffi::c_char, networkaddr: *const ::core::ffi::c_char, endpoint: *const ::core::ffi::c_char) -> RPC_STATUS {
    let mut tower_data = tower_data;
    let mut protocol_floor: *mut twr_empty_floor_t = core::ptr::null_mut();
    let protseq_ops: *const connection_ops = rpcrt4_get_conn_protseq_ops(protseq);

    *tower_size = 0 as size_t;

    if protseq_ops.is_null() {
        return RPC_S_INVALID_RPC_PROTSEQ as RPC_STATUS;
    }

    if tower_data.is_null() {
        *tower_size = core::mem::size_of::<twr_empty_floor_t>() as usize as size_t;
        *tower_size = (*tower_size).wrapping_add((*protseq_ops)
            .get_top_of_tower
            .unwrap_unchecked()(
            core::ptr::null_mut::<u8>(),
            networkaddr,
            endpoint,
        ));
        return RPC_S_OK as RPC_STATUS;
    }

    protocol_floor = tower_data as *mut twr_empty_floor_t;
    (*protocol_floor).count_lhs = core::mem::size_of::<u_int8>() as u_int16;
    (*protocol_floor).protid =
        (*protseq_ops).epm_protocols[0 as usize] as u_int8;
    (*protocol_floor).count_rhs = 0 as u_int16;

    tower_data = tower_data.offset(core::mem::size_of::<twr_empty_floor_t>() as usize as isize);

    *tower_size = (*protseq_ops)
        .get_top_of_tower
        .unwrap_unchecked()(tower_data, networkaddr, endpoint);
    if *tower_size == 0 {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }

    *tower_size = (*tower_size as core::ffi::c_ulonglong)
        .wrapping_add(
            core::mem::size_of::<twr_empty_floor_t>() as usize as core::ffi::c_ulonglong
        ) as size_t;

    return RPC_S_OK as RPC_STATUS;
}
#[no_mangle]
pub unsafe extern "C" fn RpcTransport_ParseTopOfTower(mut tower_data: *const ::core::ffi::c_uchar, mut tower_size: size_t, mut protseq: *mut *mut ::core::ffi::c_char, mut networkaddr: *mut *mut ::core::ffi::c_char, mut endpoint: *mut *mut ::core::ffi::c_char) -> RPC_STATUS {
    let mut protocol_floor: *const twr_empty_floor_t = ::core::ptr::null::<twr_empty_floor_t>();
    let mut floor4: *const twr_empty_floor_t = ::core::ptr::null::<twr_empty_floor_t>();
    let mut protseq_ops: *const connection_ops = ::core::ptr::null::<connection_ops>();
    let mut status: RPC_STATUS = 0;
    let mut i: ::core::ffi::c_uint = 0;

    if (tower_size as usize) < ::core::mem::size_of::<twr_empty_floor_t>() as usize {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }
    protocol_floor = tower_data as *const twr_empty_floor_t;
    tower_data = tower_data.offset(::core::mem::size_of::<twr_empty_floor_t>() as usize as isize);
    tower_size = (tower_size as ::core::ffi::c_ulonglong)
        .wrapping_sub(
            ::core::mem::size_of::<twr_empty_floor_t>() as usize as ::core::ffi::c_ulonglong,
        ) as size_t as size_t;
    if (*protocol_floor).count_lhs as usize != ::core::mem::size_of::<u_int8>() as usize
        || (*protocol_floor).count_rhs as size_t > tower_size
    {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }
    tower_data = tower_data.offset((*protocol_floor).count_rhs as ::core::ffi::c_int as isize);
    tower_size = tower_size.wrapping_sub((*protocol_floor).count_rhs as size_t);

    floor4 = tower_data as *const twr_empty_floor_t;
    if (tower_size as usize) < ::core::mem::size_of::<twr_empty_floor_t>() as usize
        || (*floor4).count_lhs as usize != ::core::mem::size_of::<u_int8>() as usize
    {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }

    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(conn_protseq_list) as usize {
        if (*protocol_floor).protid as ::core::ffi::c_int
            == conn_protseq_list[i as usize].epm_protocols[0 as usize]
                as ::core::ffi::c_int
            && (*floor4).protid as ::core::ffi::c_int
                == conn_protseq_list[i as usize].epm_protocols[1 as usize]
                    as ::core::ffi::c_int
        {
            protseq_ops = (::core::ptr::addr_of!(conn_protseq_list) as *const connection_ops)
                .offset(i as isize) as *const connection_ops;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }

    if protseq_ops.is_null() {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }

    status = (*protseq_ops)
        .parse_top_of_tower
        .unwrap_unchecked()(
        tower_data, tower_size, networkaddr, endpoint
    );

    if status == RPC_S_OK as RPC_STATUS && !protseq.is_null() {
        *protseq = I_RpcAllocate(
            (strlen((*protseq_ops).name) as usize + 1 as usize)
                as ::core::ffi::c_uint,
        ) as *mut ::core::ffi::c_char;
        strcpy(*protseq, (*protseq_ops).name);
    }

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcNetworkIsProtseqValidW(mut protseq: RPC_WSTR) -> RPC_STATUS {
    let mut ps: [::core::ffi::c_char; 0x10] = [0; 0x10];
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        protseq as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        &raw mut ps as LPSTR,
        ::core::mem::size_of::<[::core::ffi::c_char; 0x10]>() as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    if !rpcrt4_get_conn_protseq_ops(&raw mut ps as *mut ::core::ffi::c_char).is_null() {
        return RPC_S_OK as RPC_STATUS;
    }
    WINE_FIXME!("Unknown protseq %s\n", debugstr_w(protseq as *const WCHAR));
    return RPC_S_INVALID_RPC_PROTSEQ as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcNetworkIsProtseqValidA(mut protseq: RPC_CSTR) -> RPC_STATUS {
    let mut protseqW: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut(),
    };
    if RtlCreateUnicodeStringFromAsciiz(
        core::ptr::addr_of_mut!(protseqW),
        protseq as *mut i8 as LPCSTR,
    ) != 0
    {
        let mut ret: RPC_STATUS = RpcNetworkIsProtseqValidW(protseqW.Buffer as RPC_WSTR);
        RtlFreeUnicodeString(core::ptr::addr_of_mut!(protseqW));
        return ret;
    }
    return RPC_S_OUT_OF_MEMORY as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcProtseqVectorFreeA(protseqs: *mut *mut RPC_PROTSEQ_VECTORA) -> RPC_STATUS {
    if !(*protseqs).is_null() {
        let mut i: core::ffi::c_uint = 0;
        while i < (**protseqs).Count {
            free((*core::ptr::addr_of!((**protseqs).Protseq[0]).add(i as usize)) as *mut core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free(*protseqs as *mut core::ffi::c_void);
        *protseqs = core::ptr::null_mut::<RPC_PROTSEQ_VECTORA>();
    }
    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcProtseqVectorFreeW(protseqs: *mut *mut RPC_PROTSEQ_VECTORW) -> RPC_STATUS {
    if !(*protseqs).is_null() {
        let mut i: ::core::ffi::c_uint = 0;
        while i < (**protseqs).Count {
            free(
                *(core::ptr::addr_of_mut!((**protseqs).Protseq) as *mut LPWSTR).add(i as usize)
                    as *mut ::core::ffi::c_void,
            );
            i = i.wrapping_add(1);
        }
        free(*protseqs as *mut ::core::ffi::c_void);
        *protseqs = core::ptr::null_mut::<RPC_PROTSEQ_VECTORW>();
    }
    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcNetworkInqProtseqsW(protseqs: *mut *mut RPC_PROTSEQ_VECTORW) -> RPC_STATUS {
    let mut pvector: *mut RPC_PROTSEQ_VECTORW = core::ptr::null_mut();
    let mut i: u32;
    let mut status: RPC_STATUS = (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
    'end: {
        *protseqs = malloc(
            core::mem::size_of::<RPC_PROTSEQ_VECTORW>()
                + core::mem::size_of::<*mut u16>() * (ARRAY_SIZE!(protseq_list)) as usize,
        ) as *mut RPC_PROTSEQ_VECTORW;
        if (*protseqs).is_null() {
            break 'end;
        }
        pvector = *protseqs;
        (*pvector).Count = 0;
        i = 0;
        while (i as usize) < ARRAY_SIZE!(protseq_list) as usize {
            let slot = core::ptr::addr_of_mut!((*pvector).Protseq) as *mut *mut u16;
            *slot.add(i as usize) = malloc(
                (strlen(protseq_list[i as usize].name) + 1)
                    * core::mem::size_of::<u16>(),
            ) as *mut u16;
            if (*slot.add(i as usize)).is_null() {
                break 'end;
            }
            MultiByteToWideChar(
                CP_ACP,
                0,
                protseq_list[i as usize].name as *mut CHAR,
                -(1),
                *slot.add(i as usize) as *mut u16,
                (strlen(protseq_list[i as usize].name) + 1)
                    as i32,
            );
            (*pvector).Count = (*pvector).Count.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        status = RPC_S_OK;
    }
    if status != RPC_S_OK {
        RpcProtseqVectorFreeW(protseqs);
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcNetworkInqProtseqsA(protseqs: *mut *mut RPC_PROTSEQ_VECTORA) -> RPC_STATUS {
    let mut pvector: *mut RPC_PROTSEQ_VECTORA = core::ptr::null_mut();
    let mut i: core::ffi::c_uint;
    let mut status: RPC_STATUS = (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;

    *protseqs = malloc(
        core::mem::size_of::<RPC_PROTSEQ_VECTORW>()
            + core::mem::size_of::<*mut core::ffi::c_uchar>() * (ARRAY_SIZE!(protseq_list)) as usize,
    ) as *mut RPC_PROTSEQ_VECTORA;
    'end: {
        if (*protseqs).is_null() {
            break 'end;
        }
        pvector = *protseqs;
        (*pvector).Count = 0;
        i = 0;
        while (i as usize) < ARRAY_SIZE!(protseq_list) as usize {
            (*core::ptr::addr_of_mut!((*pvector).Protseq[0]).add(i as usize)) = malloc(
                strlen(protseq_list[i as usize].name) + 1,
            ) as *mut core::ffi::c_uchar;
            if (*core::ptr::addr_of!((*pvector).Protseq[0]).add(i as usize)).is_null() {
                break 'end;
            }
            strcpy(
                (*core::ptr::addr_of!((*pvector).Protseq[0]).add(i as usize)) as *mut core::ffi::c_char,
                protseq_list[i as usize].name,
            );
            (*pvector).Count += 1;
            i += 1;
        }
        status = RPC_S_OK;
    }
    if status != RPC_S_OK {
        RpcProtseqVectorFreeA(protseqs);
    }
    return status;
}
