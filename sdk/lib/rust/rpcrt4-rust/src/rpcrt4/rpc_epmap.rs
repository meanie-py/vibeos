use crate::rpcrt4::rpcrt4_main::I_RpcAllocate;
use crate::rpcrt4::rpcrt4_main::I_RpcFree;
use crate::rpcrt4::rpc_binding::RPCRT4_ResolveBinding;
use crate::rpcrt4::rpc_binding::RPCRT4_strdupWtoA;
use crate::rpcrt4::rpc_binding::RpcAuthInfo_Release;
use crate::rpcrt4::rpc_binding::RpcBindingCopy;
use crate::rpcrt4::rpc_binding::RpcBindingFree;
use crate::rpcrt4::rpc_binding::RpcBindingFromStringBindingA;
use crate::rpcrt4::rpc_transport::RpcTransport_GetTopOfTower;
use crate::rpcrt4::rpc_transport::RpcTransport_ParseTopOfTower;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct epm_endpoints_tag {
    pub protseq: *const ::core::ffi::c_char,
    pub endpoint: *const ::core::ffi::c_char,
}

pub static RUSTCONV_WSTR_BA65D0F5BA9D: [u16; 6] = [0x0052u16, 0x0070, 0x0063, 0x0053, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static mut epm_endpoints: [epm_endpoints_tag; 5] = [
    epm_endpoints_tag {
        protseq: b"ncacn_np\0" as *const u8 as *const ::core::ffi::c_char,
        endpoint: b"\\pipe\\epmapper\0" as *const u8 as *const ::core::ffi::c_char,
    },
    epm_endpoints_tag {
        protseq: b"ncacn_ip_tcp\0" as *const u8 as *const ::core::ffi::c_char,
        endpoint: b"135\0" as *const u8 as *const ::core::ffi::c_char,
    },
    epm_endpoints_tag {
        protseq: b"ncacn_ip_udp\0" as *const u8 as *const ::core::ffi::c_char,
        endpoint: b"135\0" as *const u8 as *const ::core::ffi::c_char,
    },
    epm_endpoints_tag {
        protseq: b"ncalrpc\0" as *const u8 as *const ::core::ffi::c_char,
        endpoint: b"epmapper\0" as *const u8 as *const ::core::ffi::c_char,
    },
    epm_endpoints_tag {
        protseq: b"ncacn_http\0" as *const u8 as *const ::core::ffi::c_char,
        endpoint: b"593\0" as *const u8 as *const ::core::ffi::c_char,
    },
];

// WINE_DEFAULT_DEBUG_CHANNEL(ole): debug channel name for this file.

#[repr(C)]
pub struct EpmEndpoints {
    pub protseq: *const i8,
    pub endpoint: *const i8,
}

// The table holds raw pointers to static byte strings; they are immutable and never written.
unsafe impl Sync for EpmEndpoints {}

unsafe extern "C" fn start_rpcss() -> BOOL {
    let mut scm: SC_HANDLE = core::ptr::null_mut();
    let mut service: SC_HANDLE = core::ptr::null_mut();
    let mut status: SERVICE_STATUS_PROCESS = core::mem::zeroed();
    let mut ret: BOOL = (FALSE) as BOOL;

    scm = OpenSCManagerW(core::ptr::null_mut(), core::ptr::null_mut(), 0);
    if scm.is_null() {
        ERR!("failed to open service manager\n");
        return (FALSE) as BOOL;
    }
    service = OpenServiceW(scm, RUSTCONV_WSTR_BA65D0F5BA9D.as_ptr(), SERVICE_START | SERVICE_QUERY_STATUS);
    if service.is_null() {
        ERR!("failed to open RpcSs service\n");
        CloseServiceHandle(scm);
        return (FALSE) as BOOL;
    }
    if StartServiceW(service, 0, core::ptr::null_mut()) != 0 || GetLastError() == ERROR_SERVICE_ALREADY_RUNNING {
        let mut start_time: ULONGLONG = GetTickCount64();
        loop {
            let mut dummy: DWORD = 0;

            if QueryServiceStatusEx(service, SC_STATUS_PROCESS_INFO,
                core::ptr::addr_of_mut!(status) as *mut BYTE,
                core::mem::size_of::<SERVICE_STATUS_PROCESS>() as DWORD,
                core::ptr::addr_of_mut!(dummy)) == 0
            {
                break;
            }
            if status.dwCurrentState == SERVICE_RUNNING {
                ret = (TRUE) as BOOL;
                break;
            }
            if GetTickCount64().wrapping_sub(start_time) > 30000 {
                break;
            }
            Sleep(100);

            if !(status.dwCurrentState == SERVICE_START_PENDING) {
                break;
            }
        }

        if status.dwCurrentState != SERVICE_RUNNING {
            WARN!("RpcSs failed to start %lu\n", status.dwCurrentState);
        }
    } else {
        ERR!("failed to start RpcSs service\n");
    }

    CloseServiceHandle(service);
    CloseServiceHandle(scm);
    return ret;
}

unsafe extern "C" fn is_epm_destination_local(handle: RPC_BINDING_HANDLE) -> BOOL {
    let bind: *mut RpcBinding = handle as *mut RpcBinding;
    let protseq: *const i8 = (*bind).Protseq as *const i8;
    let network_addr: *const i8 = (*bind).NetworkAddr as *const i8;
    return ((strcmp(protseq, b"ncalrpc\0".as_ptr() as *const i8) == 0)
        || ((strcmp(protseq, b"ncacn_np\0".as_ptr() as *const i8) == 0)
            && (network_addr.is_null()
                || strcmp(network_addr, b".\0".as_ptr() as *const i8) == 0)))
        as BOOL;
}

unsafe extern "C" fn get_epm_handle_client(
    handle: RPC_BINDING_HANDLE,
    epm_handle: *mut RPC_BINDING_HANDLE,
) -> RPC_STATUS {
    let bind: *mut RpcBinding = handle as *mut RpcBinding;
    let mut pszEndpoint: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut status: RPC_STATUS;
    let mut epm_bind: *mut RpcBinding;
    let mut i: ::core::ffi::c_uint;

    if (*bind).server != 0 {
        return RPC_S_INVALID_BINDING as RPC_STATUS;
    }

    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < (ARRAY_SIZE!(epm_endpoints) as usize) {
        if strcmp(
            (*bind).Protseq as *const ::core::ffi::c_char,
            epm_endpoints[i as usize].protseq,
        ) == 0
        {
            pszEndpoint = epm_endpoints[i as usize].endpoint;
        }
        i = i.wrapping_add(1);
    }

    if pszEndpoint.is_null() {
        WINE_FIXME!("no endpoint for the endpoint-mapper found for protseq %s\n", debugstr_a((*bind).Protseq as *const ::core::ffi::c_char));
        return RPC_S_PROTSEQ_NOT_SUPPORTED as RPC_STATUS;
    }

    status = RpcBindingCopy(handle, epm_handle);
    if status != RPC_S_OK as RPC_STATUS {
        return status;
    }

    epm_bind = *epm_handle as *mut RpcBinding;
    if !(*epm_bind).AuthInfo.is_null() {
        RpcAuthInfo_Release((*epm_bind).AuthInfo);
        (*epm_bind).AuthInfo = ::core::ptr::null_mut::<RpcAuthInfo>();
    }
    RPCRT4_ResolveBinding(epm_bind, pszEndpoint as LPCSTR);

    WINE_TRACE!("RPC_S_OK\n");

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn get_epm_handle_server(epm_handle: *mut RPC_BINDING_HANDLE) -> RPC_STATUS {
    let mut string_binding: [u8; 29] = *b"ncacn_np:.[\\\\pipe\\\\epmapper]\0";

    return RpcBindingFromStringBindingA(string_binding.as_mut_ptr() as RPC_CSTR, epm_handle);
}

unsafe extern "system" fn rpc_filter(__eptr: *mut EXCEPTION_POINTERS) -> LONG {
    match (*(*__eptr).ExceptionRecord).ExceptionCode {
        EXCEPTION_ACCESS_VIOLATION | EXCEPTION_ILLEGAL_INSTRUCTION => {
            return (EXCEPTION_CONTINUE_SEARCH) as LONG;
        }
        _ => {
            return (EXCEPTION_EXECUTE_HANDLER) as LONG;
        }
    }
}

unsafe extern "C" fn epm_register(
    IfSpec: RPC_IF_HANDLE,
    BindingVector: *mut RPC_BINDING_VECTOR,
    UuidVector: *mut UUID_VECTOR,
    Annotation: RPC_CSTR,
    replace: BOOL,
) -> RPC_STATUS {
    let If: PRPC_SERVER_INTERFACE = IfSpec as PRPC_SERVER_INTERFACE;
    let mut i: ULONG = 0;
    let mut status: RPC_STATUS = RPC_S_OK;
    let mut status2: error_status_t = 0;
    let mut code: DWORD = 0;
    let mut entries: *mut ept_entry_t = core::ptr::null_mut();
    let mut handle: handle_t = core::ptr::null_mut();

    i = 0;
    while i < (*BindingVector).Count {
        let mut bind: *mut RpcBinding = *(&raw mut (*BindingVector).BindingH as *mut RPC_BINDING_HANDLE)
            .offset(i as isize) as *mut RpcBinding;
        i = i.wrapping_add(1);
    }
    if !UuidVector.is_null() {
        i = 0;
        while i < (*UuidVector).Count {
            TRACE!(
                " obj[%ld]=%s\n",
                i,
                debugstr_guid(*(&raw mut (*UuidVector).Uuid as *mut *mut UUID).offset(i as isize))
            );
            i = i.wrapping_add(1);
        }
    }

    if (*BindingVector).Count == 0 {
        return RPC_S_OK;
    }

    entries = calloc(
        ((*BindingVector).Count.wrapping_mul(
            if !UuidVector.is_null() {
                (*UuidVector).Count
            } else {
                1
            },
        ) as size_t) as _,
        (core::mem::size_of::<ept_entry_t>() as size_t) as _,
    ) as *mut ept_entry_t;
    if entries.is_null() {
        return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
    }

    status = get_epm_handle_server(&raw mut handle);
    if status != RPC_S_OK {
        free(entries as *mut core::ffi::c_void);
        return status;
    }

    i = 0;
    while i < (*BindingVector).Count {
        let mut j: core::ffi::c_uint = 0;
        let mut bind_0: *mut RpcBinding = *(&raw mut (*BindingVector).BindingH as *mut RPC_BINDING_HANDLE)
            .offset(i as isize) as *mut RpcBinding;
        j = 0;
        while (j as ULONG)
            < (if !UuidVector.is_null() {
                (*UuidVector).Count
            } else {
                1
            })
        {
            status = TowerConstruct(
                &raw mut (*If).InterfaceId,
                &raw mut (*If).TransferSyntax,
                (*bind_0).Protseq as *const core::ffi::c_char,
                (*bind_0).Endpoint as *const core::ffi::c_char,
                (*bind_0).NetworkAddr as *const core::ffi::c_char,
                &raw mut (*entries.offset(
                    i.wrapping_mul(if !UuidVector.is_null() {
                        (*UuidVector).Count
                    } else {
                        1
                    })
                    .wrapping_add(j as ULONG) as isize,
                ))
                .tower,
            );
            if status != RPC_S_OK {
                break;
            }

            if !UuidVector.is_null() {
                memcpy(
                    &raw mut (*entries.offset(i.wrapping_mul((*UuidVector).Count) as isize)).object
                        as *mut core::ffi::c_void,
                    (&raw mut (*UuidVector).Uuid as *mut *mut UUID).offset(j as isize)
                        as *mut *mut UUID as *const core::ffi::c_void,
                    core::mem::size_of::<GUID>() as size_t,
                );
            } else {
                memset(
                    &raw mut (*entries.offset(i as isize)).object as *mut core::ffi::c_void,
                    0 as core::ffi::c_int,
                    core::mem::size_of::<GUID>() as size_t,
                );
            }
            if !Annotation.is_null() {
                memcpy(
                    &raw mut (*entries.offset(i as isize)).annotation as *mut core::ffi::c_char
                        as *mut core::ffi::c_void,
                    Annotation as *const core::ffi::c_void,
                    min!(
                        strlen(Annotation as *mut core::ffi::c_char) as size_t
                            + 1 as size_t,
                        (ept_max_annotation_size as _),
                    ),
                );
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    if status == RPC_S_OK {
        loop {
            if ept_insert_guarded(
                Some(rpc_filter),
                &raw mut code,
                handle,
                ((*BindingVector).Count as unsigned32).wrapping_mul(
                    if !UuidVector.is_null() {
                        (*UuidVector).Count as unsigned32
                    } else {
                        1 as unsigned32
                    },
                ),
                entries,
                replace as boolean32,
                &raw mut status2,
            ) == 0
            {
                status2 = code as error_status_t;
            }
            if status2 == RPC_S_SERVER_UNAVAILABLE as error_status_t
                && is_epm_destination_local(handle as RPC_BINDING_HANDLE) != 0
            {
                if start_rpcss() != 0 {
                    continue;
                }
            }
            if status2 != RPC_S_OK as error_status_t {
                ERR!("ept_insert failed with error %ld\n", status2);
            }
            status = status2 as RPC_STATUS;
            break;
        }
    }
    RpcBindingFree(&raw mut handle);

    i = 0;
    while i < (*BindingVector).Count {
        let mut j_0: core::ffi::c_uint = 0;
        j_0 = 0;
        while (j_0 as ULONG)
            < (if !UuidVector.is_null() {
                (*UuidVector).Count
            } else {
                1
            })
        {
            I_RpcFree(
                (*entries.offset(
                    i.wrapping_mul(if !UuidVector.is_null() {
                        (*UuidVector).Count
                    } else {
                        1
                    })
                    .wrapping_add(j_0 as ULONG) as isize,
                ))
                .tower as *mut core::ffi::c_void,
            );
            j_0 = j_0.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    free(entries as *mut core::ffi::c_void);

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcEpRegisterA(IfSpec: RPC_IF_HANDLE, BindingVector: *mut RPC_BINDING_VECTOR, UuidVector: *mut UUID_VECTOR, Annotation: RPC_CSTR) -> RPC_STATUS {
    return epm_register(IfSpec, BindingVector, UuidVector, Annotation, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn RpcEpRegisterNoReplaceA(
    IfSpec: RPC_IF_HANDLE,
    BindingVector: *mut RPC_BINDING_VECTOR,
    UuidVector: *mut UUID_VECTOR,
    Annotation: RPC_CSTR,
) -> RPC_STATUS {
    return epm_register(IfSpec, BindingVector, UuidVector, Annotation, (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn RpcEpRegisterW(
    IfSpec: RPC_IF_HANDLE,
    BindingVector: *mut RPC_BINDING_VECTOR,
    UuidVector: *mut UUID_VECTOR,
    Annotation: RPC_WSTR,
) -> RPC_STATUS {
    let annA: LPSTR = RPCRT4_strdupWtoA(Annotation as LPCWSTR);
    let mut status: RPC_STATUS;

    status = epm_register(IfSpec, BindingVector, UuidVector, annA as RPC_CSTR, (TRUE) as BOOL);

    free(annA as *mut ::core::ffi::c_void);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcEpRegisterNoReplaceW(
    IfSpec: RPC_IF_HANDLE,
    BindingVector: *mut RPC_BINDING_VECTOR,
    UuidVector: *mut UUID_VECTOR,
    Annotation: RPC_WSTR,
) -> RPC_STATUS {
    let annA: LPSTR = RPCRT4_strdupWtoA(Annotation as LPCWSTR);
    let status: RPC_STATUS;

    status = epm_register(IfSpec, BindingVector, UuidVector, annA as RPC_CSTR, (FALSE) as BOOL);

    free(annA as *mut ::core::ffi::c_void);
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcEpUnregister(
    mut IfSpec: RPC_IF_HANDLE,
    mut BindingVector: *mut RPC_BINDING_VECTOR,
    mut UuidVector: *mut UUID_VECTOR,
) -> RPC_STATUS {
    let mut If: PRPC_SERVER_INTERFACE = IfSpec as PRPC_SERVER_INTERFACE;
    let mut i: ULONG = 0;
    let mut status: RPC_STATUS = RPC_S_OK as RPC_STATUS;
    let mut status2: error_status_t = 0;
    let mut code: DWORD = 0;
    let mut entries: *mut ept_entry_t = core::ptr::null_mut::<ept_entry_t>();
    let mut handle: handle_t = core::ptr::null_mut::<core::ffi::c_void>();

    TRACE!("(%p,%p,%p)\n", IfSpec, BindingVector, UuidVector);
    TRACE!(" ifid=%s\n", debugstr_guid(&raw mut (*If).InterfaceId.SyntaxGUID));

    i = 0 as ULONG;
    while i < (*BindingVector).Count {
        let mut bind: *mut RpcBinding = *(&raw mut (*BindingVector).BindingH as *mut RPC_BINDING_HANDLE)
            .offset(i as isize) as *mut RpcBinding;
        TRACE!(" protseq[%ld]=%s\n", i, debugstr_a((*bind).Protseq as *const core::ffi::c_char));
        TRACE!(" endpoint[%ld]=%s\n", i, debugstr_a((*bind).Endpoint as *const core::ffi::c_char));
        i = i.wrapping_add(1);
    }
    if !UuidVector.is_null() {
        i = 0 as ULONG;
        while i < (*UuidVector).Count {
            TRACE!(
                " obj[%ld]=%s\n",
                i,
                debugstr_guid(*(&raw mut (*UuidVector).Uuid as *mut *mut UUID).offset(i as isize))
            );
            i = i.wrapping_add(1);
        }
    }

    entries = calloc(
        ((*BindingVector).Count.wrapping_mul(
            if !UuidVector.is_null() {
                (*UuidVector).Count
            } else {
                1 as ULONG
            },
        ) as size_t) as _,
        (core::mem::size_of::<ept_entry_t>() as size_t) as _,
    ) as *mut ept_entry_t;
    if entries.is_null() {
        return RPC_S_OUT_OF_MEMORY as RPC_STATUS;
    }

    status = get_epm_handle_server(&raw mut handle);
    if status != RPC_S_OK as RPC_STATUS {
        free(entries as *mut core::ffi::c_void);
        return status;
    }

    i = 0 as ULONG;
    while i < (*BindingVector).Count {
        let mut j: core::ffi::c_uint = 0;
        let mut bind_0: *mut RpcBinding = *(&raw mut (*BindingVector).BindingH as *mut RPC_BINDING_HANDLE)
            .offset(i as isize) as *mut RpcBinding;
        j = 0 as core::ffi::c_uint;
        while (j as ULONG)
            < (if !UuidVector.is_null() {
                (*UuidVector).Count
            } else {
                1 as ULONG
            })
        {
            status = TowerConstruct(
                &raw mut (*If).InterfaceId,
                &raw mut (*If).TransferSyntax,
                (*bind_0).Protseq as *const core::ffi::c_char,
                (*bind_0).Endpoint as *const core::ffi::c_char,
                (*bind_0).NetworkAddr as *const core::ffi::c_char,
                &raw mut (*entries.offset(
                    i.wrapping_mul(
                        if !UuidVector.is_null() {
                            (*UuidVector).Count
                        } else {
                            1 as ULONG
                        },
                    )
                    .wrapping_add(j as ULONG) as isize,
                ))
                .tower,
            );
            if status != RPC_S_OK as RPC_STATUS {
                break;
            }

            if !UuidVector.is_null() {
                memcpy(
                    &raw mut (*entries.offset(
                        i.wrapping_mul((*UuidVector).Count).wrapping_add(j as ULONG) as isize,
                    ))
                    .object as *mut core::ffi::c_void,
                    (&raw mut (*UuidVector).Uuid as *mut *mut UUID).offset(j as isize)
                        as *mut *mut UUID as *const core::ffi::c_void,
                    core::mem::size_of::<GUID>() as size_t,
                );
            } else {
                memset(
                    &raw mut (*entries.offset(i as isize)).object as *mut core::ffi::c_void,
                    0 as core::ffi::c_int,
                    core::mem::size_of::<GUID>() as size_t,
                );
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    if status == RPC_S_OK as RPC_STATUS {
        if ept_insert_guarded(
            Some(rpc_filter),
            &raw mut code,
            handle,
            ((*BindingVector).Count as unsigned32).wrapping_mul(
                if !UuidVector.is_null() {
                    (*UuidVector).Count as unsigned32
                } else {
                    1 as unsigned32
                },
            ),
            entries,
            TRUE as boolean32,
            &raw mut status2,
        ) == 0
        {
            status2 = code as error_status_t;
        }
        if status2 == RPC_S_SERVER_UNAVAILABLE as error_status_t {
            status2 = EPT_S_NOT_REGISTERED as error_status_t;
        }
        if status2 != RPC_S_OK as error_status_t {
            ERR!("ept_insert failed with error %ld\n", status2);
        }
        status = status2 as RPC_STATUS;
    }
    RpcBindingFree(&raw mut handle);

    i = 0 as ULONG;
    while i < (*BindingVector).Count {
        let mut j_0: core::ffi::c_uint = 0;
        j_0 = 0 as core::ffi::c_uint;
        while (j_0 as ULONG)
            < (if !UuidVector.is_null() {
                (*UuidVector).Count
            } else {
                1 as ULONG
            })
        {
            I_RpcFree(
                (*entries.offset(
                    i.wrapping_mul(
                        if !UuidVector.is_null() {
                            (*UuidVector).Count
                        } else {
                            1 as ULONG
                        },
                    )
                    .wrapping_add(j_0 as ULONG) as isize,
                ))
                .tower as *mut core::ffi::c_void,
            );
            j_0 = j_0.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    free(entries as *mut core::ffi::c_void);

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcEpResolveBinding(
    Binding: RPC_BINDING_HANDLE,
    IfSpec: RPC_IF_HANDLE,
) -> RPC_STATUS {
    let mut If: PRPC_CLIENT_INTERFACE = IfSpec as PRPC_CLIENT_INTERFACE;
    let mut bind: *mut RpcBinding = Binding as *mut RpcBinding;
    let mut status: RPC_STATUS = 0;
    let mut status2: error_status_t = 0;
    let mut code: DWORD = 0;
    let mut handle: handle_t = core::ptr::null_mut();
    let mut entry_handle: ept_lookup_handle_t = core::ptr::null_mut();
    let mut tower: *mut twr_t = core::ptr::null_mut::<twr_t>();
    let mut towers: [*mut twr_t; 4 as usize] =
        [core::ptr::null_mut::<twr_t>(); 4 as usize];
    let mut num_towers: unsigned32 = 0;
    let mut i: unsigned32 = 0;
    let mut uuid: GUID = GUID_NULL;
    let mut resolved_endpoint: *mut ::core::ffi::c_char = core::ptr::null_mut();

    /* just return for fully bound handles */
    if !(*bind).Endpoint.is_null()
        && *(*bind).Endpoint.offset(0 as isize) as ::core::ffi::c_int
            != '\0' as i32
    {
        return RPC_S_OK as RPC_STATUS;
    }

    status = get_epm_handle_client(Binding, core::ptr::addr_of_mut!(handle));
    if status != RPC_S_OK as RPC_STATUS {
        return status;
    }

    status = TowerConstruct(
        core::ptr::addr_of_mut!((*If).InterfaceId),
        core::ptr::addr_of_mut!((*If).TransferSyntax),
        (*bind).Protseq as *const ::core::ffi::c_char,
        (*(handle as *mut RpcBinding)).Endpoint as *const ::core::ffi::c_char,
        (*bind).NetworkAddr as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(tower),
    );
    if status != RPC_S_OK as RPC_STATUS {
        WARN!("couldn't get tower\n");
        RpcBindingFree(core::ptr::addr_of_mut!(handle));
        return status;
    }

    loop {
        if ept_map_guarded(
            Some(rpc_filter),
            core::ptr::addr_of_mut!(code),
            handle,
            core::ptr::addr_of_mut!(uuid),
            tower as twr_p_t,
            core::ptr::addr_of_mut!(entry_handle),
            ARRAY_SIZE!(towers) as unsigned32,
            core::ptr::addr_of_mut!(num_towers),
            core::ptr::addr_of_mut!(towers) as *mut twr_p_t,
            core::ptr::addr_of_mut!(status2),
        ) == 0
        {
            status2 = code as error_status_t;
        }
        /* FIXME: translate status2? */
        if status2 == RPC_S_SERVER_UNAVAILABLE as error_status_t
            && is_epm_destination_local(handle as RPC_BINDING_HANDLE) != 0
        {
            if start_rpcss() != 0 {
                continue;
            }
        }
        break;
    }

    RpcBindingFree(core::ptr::addr_of_mut!(handle));
    I_RpcFree(tower as *mut ::core::ffi::c_void);

    if status2 != RPC_S_OK as error_status_t {
        ERR!(
            "ept_map failed for ifid %s, protseq %s, networkaddr %s\n",
            debugstr_guid(core::ptr::addr_of_mut!((*If).TransferSyntax.SyntaxGUID)),
            (*bind).Protseq,
            (*bind).NetworkAddr
        );
        return status2 as RPC_STATUS;
    }

    i = 0 as unsigned32;
    while i < num_towers {
        /* only parse the tower if we haven't already found a suitable
         * endpoint, otherwise just free the tower */
        if resolved_endpoint.is_null() {
            status = TowerExplode(
                towers[i as usize],
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(resolved_endpoint),
                core::ptr::null_mut(),
            );
        }
        I_RpcFree(towers[i as usize] as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }

    if !resolved_endpoint.is_null() {
        RPCRT4_ResolveBinding(Binding as *mut RpcBinding, resolved_endpoint as LPCSTR);
        I_RpcFree(resolved_endpoint as *mut ::core::ffi::c_void);
        return RPC_S_OK as RPC_STATUS;
    }

    WARN!("couldn't find an endpoint\n");
    return EPT_S_NOT_REGISTERED as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn TowerExplode(
    tower: *const twr_t,
    object: PRPC_SYNTAX_IDENTIFIER,
    syntax: PRPC_SYNTAX_IDENTIFIER,
    protseq: *mut *mut ::core::ffi::c_char,
    endpoint: *mut *mut ::core::ffi::c_char,
    address: *mut *mut ::core::ffi::c_char,
) -> RPC_STATUS {
    let mut tower_size: usize = 0;
    let mut status: RPC_STATUS = 0;
    let mut p: *const u8 = core::ptr::null::<u8>();
    let mut floor_count: u_int16 = 0;
    let mut object_floor: *const twr_uuid_floor_t = core::ptr::null::<twr_uuid_floor_t>();
    let mut syntax_floor: *const twr_uuid_floor_t = core::ptr::null::<twr_uuid_floor_t>();

    WINE_TRACE!("(%p, %p, %p, %p, %p, %p)\n", tower, object, syntax, protseq, endpoint, address);

    if !protseq.is_null() {
        *protseq = core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !endpoint.is_null() {
        *endpoint = core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !address.is_null() {
        *address = core::ptr::null_mut::<::core::ffi::c_char>();
    }

    tower_size = (*tower).tower_length as usize;

    if tower_size < core::mem::size_of::<u_int16>() {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }

    p = (core::ptr::addr_of!((*tower).tower_octet_string) as *const u8)
        .offset(0 as isize) as *const u8;

    floor_count = *(p as *const u_int16);
    p = p.offset(core::mem::size_of::<u_int16>() as isize);
    tower_size = tower_size.wrapping_sub(core::mem::size_of::<u_int16>());

    WINE_TRACE!("floor_count: %d\n", floor_count as ::core::ffi::c_int);

    if tower_size
        < core::mem::size_of::<twr_uuid_floor_t>()
            .wrapping_add(core::mem::size_of::<twr_uuid_floor_t>())
    {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }

    object_floor = p as *const twr_uuid_floor_t;
    p = p.offset(core::mem::size_of::<twr_uuid_floor_t>() as isize);
    tower_size = tower_size.wrapping_sub(core::mem::size_of::<twr_uuid_floor_t>());
    syntax_floor = p as *const twr_uuid_floor_t;
    p = p.offset(core::mem::size_of::<twr_uuid_floor_t>() as isize);
    tower_size = tower_size.wrapping_sub(core::mem::size_of::<twr_uuid_floor_t>());

    if (*object_floor).count_lhs as usize
        != (core::mem::size_of::<u_int8>())
            .wrapping_add(core::mem::size_of::<GUID>())
            .wrapping_add(core::mem::size_of::<u_int16>())
        || (*object_floor).protid as ::core::ffi::c_int != EPM_PROTOCOL_UUID as ::core::ffi::c_int
        || (*object_floor).count_rhs as usize != core::mem::size_of::<u_int16>()
    {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }

    if (*syntax_floor).count_lhs as usize
        != (core::mem::size_of::<u_int8>())
            .wrapping_add(core::mem::size_of::<GUID>())
            .wrapping_add(core::mem::size_of::<u_int16>())
        || (*syntax_floor).protid as ::core::ffi::c_int != EPM_PROTOCOL_UUID as ::core::ffi::c_int
        || (*syntax_floor).count_rhs as usize != core::mem::size_of::<u_int16>()
    {
        return EPT_S_NOT_REGISTERED as RPC_STATUS;
    }

    status = RpcTransport_ParseTopOfTower(p, tower_size, protseq, address, endpoint);
    if status == RPC_S_OK as RPC_STATUS && !syntax.is_null() && !object.is_null() {
        (*syntax).SyntaxGUID = (*syntax_floor).uuid;
        (*syntax).SyntaxVersion.MajorVersion =
            (*syntax_floor).major_version as ::core::ffi::c_ushort;
        (*syntax).SyntaxVersion.MinorVersion =
            (*syntax_floor).minor_version as ::core::ffi::c_ushort;
        (*object).SyntaxGUID = (*object_floor).uuid;
        (*object).SyntaxVersion.MajorVersion =
            (*object_floor).major_version as ::core::ffi::c_ushort;
        (*object).SyntaxVersion.MinorVersion =
            (*object_floor).minor_version as ::core::ffi::c_ushort;
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn TowerConstruct(
    object: *const RPC_SYNTAX_IDENTIFIER,
    syntax: *const RPC_SYNTAX_IDENTIFIER,
    protseq: *const ::core::ffi::c_char,
    endpoint: *const ::core::ffi::c_char,
    address: *const ::core::ffi::c_char,
    tower: *mut *mut twr_t,
) -> RPC_STATUS {
    let mut tower_size: size_t = 0;
    let mut status: RPC_STATUS = 0;
    let mut p: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut object_floor: *mut twr_uuid_floor_t = ::core::ptr::null_mut::<twr_uuid_floor_t>();
    let mut syntax_floor: *mut twr_uuid_floor_t = ::core::ptr::null_mut::<twr_uuid_floor_t>();

    WINE_TRACE!("(%p, %p, %s, %s, %s, %p)\n", object, syntax, debugstr_a(protseq), debugstr_a(endpoint), debugstr_a(address), tower);

    *tower = ::core::ptr::null_mut::<twr_t>();

    status = RpcTransport_GetTopOfTower(
        ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
        core::ptr::addr_of_mut!(tower_size),
        protseq,
        address,
        endpoint,
    );

    if status != RPC_S_OK as RPC_STATUS {
        return status;
    }

    tower_size = tower_size
        .wrapping_add(::core::mem::size_of::<u_int16>() as size_t)
        .wrapping_add(::core::mem::size_of::<twr_uuid_floor_t>() as size_t)
        .wrapping_add(::core::mem::size_of::<twr_uuid_floor_t>() as size_t);

    *tower = I_RpcAllocate(
        (core::mem::offset_of!(twr_t, tower_octet_string) + tower_size as usize)
            as ::core::ffi::c_uint,
    ) as *mut twr_t;
    if (*tower).is_null() {
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }

    (**tower).tower_length = tower_size as _;
    p = core::ptr::addr_of_mut!((**tower).tower_octet_string) as *mut ::core::ffi::c_uchar;
    p = p.offset(0 as isize);
    *(p as *mut u_int16) = 5 as u_int16; /* number of floors */
    p = p.offset(::core::mem::size_of::<u_int16>() as isize);
    object_floor = p as *mut twr_uuid_floor_t;
    p = p.offset(::core::mem::size_of::<twr_uuid_floor_t>() as isize);
    syntax_floor = p as *mut twr_uuid_floor_t;
    p = p.offset(::core::mem::size_of::<twr_uuid_floor_t>() as isize);

    (*object_floor).count_lhs = (::core::mem::size_of::<u_int8>() as usize)
        .wrapping_add(::core::mem::size_of::<GUID>() as usize)
        .wrapping_add(::core::mem::size_of::<u_int16>() as usize)
        as u_int16;
    (*object_floor).protid = EPM_PROTOCOL_UUID as u_int8;
    (*object_floor).count_rhs = ::core::mem::size_of::<u_int16>() as u_int16;
    (*object_floor).uuid = (*object).SyntaxGUID;
    (*object_floor).major_version = (*object).SyntaxVersion.MajorVersion as u_int16;
    (*object_floor).minor_version = (*object).SyntaxVersion.MinorVersion as u_int16;

    (*syntax_floor).count_lhs = (::core::mem::size_of::<u_int8>() as usize)
        .wrapping_add(::core::mem::size_of::<GUID>() as usize)
        .wrapping_add(::core::mem::size_of::<u_int16>() as usize)
        as u_int16;
    (*syntax_floor).protid = EPM_PROTOCOL_UUID as u_int8;
    (*syntax_floor).count_rhs = ::core::mem::size_of::<u_int16>() as u_int16;
    (*syntax_floor).uuid = (*syntax).SyntaxGUID;
    (*syntax_floor).major_version = (*syntax).SyntaxVersion.MajorVersion as u_int16;
    (*syntax_floor).minor_version = (*syntax).SyntaxVersion.MinorVersion as u_int16;

    status = RpcTransport_GetTopOfTower(
        p,
        core::ptr::addr_of_mut!(tower_size),
        protseq,
        address,
        endpoint,
    );
    if status != RPC_S_OK as RPC_STATUS {
        I_RpcFree(*tower as *mut ::core::ffi::c_void);
        *tower = ::core::ptr::null_mut::<twr_t>();
        return status;
    }
    return RPC_S_OK as RPC_STATUS;
}
#[no_mangle]
pub unsafe extern "system" fn MIDL_user_allocate(len: SIZE_T) -> *mut core::ffi::c_void {
    malloc((len) as _)
}
#[no_mangle]
pub unsafe extern "system" fn MIDL_user_free(ptr: *mut core::ffi::c_void) {
    free(ptr);
}
