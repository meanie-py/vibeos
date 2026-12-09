use crate::wininet::http::server_addref;
use crate::wininet::http::server_release;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_7,
}

pub const szOID_PKIX_KP_SERVER_AUTH: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.1\0")
};

pub static mut UNISP_NAME_W: [::core::ffi::c_ushort; 45] = unsafe {
    ::core::mem::transmute::<
        [u8; 90],
        [::core::ffi::c_ushort; 45],
    >(
        *b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0U\0n\0i\0f\0i\0e\0d\0 \0S\0e\0c\0u\0r\0i\0t\0y\0 \0P\0r\0o\0t\0o\0c\0o\0l\0 \0P\0r\0o\0v\0i\0d\0e\0r\0\0\0",
    )
};

static mut compat_cred_handle: SecHandle = _SecHandle {
    dwLower: 0,
    dwUpper: 0,
};

static mut cred_handle: SecHandle = _SecHandle {
    dwLower: 0,
    dwUpper: 0,
};

static mut have_compat_cred_handle: BOOL = 0;

static mut cred_handle_initialized: BOOL = 0;

static mut init_sechandle_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut init_sechandle_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut init_sechandle_cs_debug.ProcessLocksList,
            Blink: &raw mut init_sechandle_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut init_sechandle_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const init_sechandle_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut winsock_loaded: BOOL = (FALSE as i32);

// WINE_DEFAULT_DEBUG_CHANNEL(wininet): debug channel declaration, provided by the DPRINT macros in the crate.
// init_sechandle_cs: defined by c2rust's file-scope data, not emitted here.

unsafe extern "C" fn netconn_verify_cert(
    conn: *mut netconn_t,
    cert: PCCERT_CONTEXT,
    store: HCERTSTORE,
) -> DWORD {
    let mut ret: BOOL = 0;
    let mut chainPara: CERT_CHAIN_PARA = core::mem::zeroed();
    chainPara.cbSize = core::mem::size_of::<CERT_CHAIN_PARA>() as DWORD;
    chainPara.RequestedUsage.dwType = 0;
    let mut chain: PCCERT_CHAIN_CONTEXT = core::ptr::null();
    let mut oid_server_auth: [core::ffi::c_char; 18] = [
        '1' as core::ffi::c_char,
        '.' as core::ffi::c_char,
        '3' as core::ffi::c_char,
        '.' as core::ffi::c_char,
        '6' as core::ffi::c_char,
        '.' as core::ffi::c_char,
        '1' as core::ffi::c_char,
        '.' as core::ffi::c_char,
        '5' as core::ffi::c_char,
        '.' as core::ffi::c_char,
        '5' as core::ffi::c_char,
        '.' as core::ffi::c_char,
        '7' as core::ffi::c_char,
        '.' as core::ffi::c_char,
        '3' as core::ffi::c_char,
        '.' as core::ffi::c_char,
        '1' as core::ffi::c_char,
        0 as core::ffi::c_char,
    ];
    let mut server_auth: [*mut core::ffi::c_char; 1] =
        [core::ptr::addr_of_mut!(oid_server_auth) as *mut core::ffi::c_char];
    let mut err: DWORD = ERROR_SUCCESS;
    let mut errors: DWORD = 0;

    const supportedErrors: DWORD = CERT_TRUST_IS_NOT_TIME_VALID
        | CERT_TRUST_IS_UNTRUSTED_ROOT
        | CERT_TRUST_IS_PARTIAL_CHAIN
        | CERT_TRUST_IS_NOT_SIGNATURE_VALID
        | CERT_TRUST_IS_NOT_VALID_FOR_USAGE;

    chainPara.RequestedUsage.Usage.cUsageIdentifier = 1;
    chainPara.RequestedUsage.Usage.rgpszUsageIdentifier =
        core::ptr::addr_of_mut!(server_auth) as *mut LPSTR;
    ret = CertGetCertificateChain(
        core::ptr::null_mut(),
        cert,
        core::ptr::null_mut(),
        store,
        core::ptr::addr_of_mut!(chainPara),
        0,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(chain),
    );
    if ret == 0 {
        return GetLastError();
    }

    errors = (*chain).TrustStatus.dwErrorStatus;

    loop {
        /* This seems strange, but that's what tests show */
        if (errors & CERT_TRUST_IS_PARTIAL_CHAIN) != 0 {
            WARN!("ERROR_INTERNET_SEC_CERT_REV_FAILED\n");
            err = ERROR_INTERNET_SEC_CERT_REV_FAILED;
            if (*conn).mask_errors != 0 {
                (*conn).security_flags |= _SECURITY_FLAG_CERT_REV_FAILED;
            }
            if ((*conn).security_flags & SECURITY_FLAG_IGNORE_REVOCATION) == 0 {
                break;
            }
        }

        if ((*chain).TrustStatus.dwErrorStatus & !supportedErrors) != 0 {
            WARN!(
                "error status %lx\n",
                (*chain).TrustStatus.dwErrorStatus & !supportedErrors
            );
            err = if (*conn).mask_errors != 0 && err != 0 {
                ERROR_INTERNET_SEC_CERT_ERRORS
            } else {
                ERROR_INTERNET_SEC_INVALID_CERT
            };
            errors &= supportedErrors;
            if (*conn).mask_errors == 0 {
                break;
            }
            WARN!("unknown error flags\n");
        }

        if (errors & CERT_TRUST_IS_NOT_TIME_VALID) != 0 {
            WARN!("CERT_TRUST_IS_NOT_TIME_VALID\n");
            if ((*conn).security_flags & SECURITY_FLAG_IGNORE_CERT_DATE_INVALID) == 0 {
                err = if (*conn).mask_errors != 0 && err != 0 {
                    ERROR_INTERNET_SEC_CERT_ERRORS
                } else {
                    ERROR_INTERNET_SEC_CERT_DATE_INVALID
                };
                if (*conn).mask_errors == 0 {
                    break;
                }
                (*conn).security_flags |= _SECURITY_FLAG_CERT_INVALID_DATE;
            }
            errors &= !CERT_TRUST_IS_NOT_TIME_VALID;
        }

        if (errors & CERT_TRUST_IS_UNTRUSTED_ROOT) != 0 {
            WARN!("CERT_TRUST_IS_UNTRUSTED_ROOT\n");
            if ((*conn).security_flags & SECURITY_FLAG_IGNORE_UNKNOWN_CA) == 0 {
                err = if (*conn).mask_errors != 0 && err != 0 {
                    ERROR_INTERNET_SEC_CERT_ERRORS
                } else {
                    ERROR_INTERNET_INVALID_CA
                };
                if (*conn).mask_errors == 0 {
                    break;
                }
                (*conn).security_flags |= _SECURITY_FLAG_CERT_INVALID_CA;
            }
            errors &= !CERT_TRUST_IS_UNTRUSTED_ROOT;
        }

        if (errors & CERT_TRUST_IS_PARTIAL_CHAIN) != 0 {
            WARN!("CERT_TRUST_IS_PARTIAL_CHAIN\n");
            if ((*conn).security_flags & SECURITY_FLAG_IGNORE_UNKNOWN_CA) == 0 {
                err = if (*conn).mask_errors != 0 && err != 0 {
                    ERROR_INTERNET_SEC_CERT_ERRORS
                } else {
                    ERROR_INTERNET_INVALID_CA
                };
                if (*conn).mask_errors == 0 {
                    break;
                }
                (*conn).security_flags |= _SECURITY_FLAG_CERT_INVALID_CA;
            }
            errors &= !CERT_TRUST_IS_PARTIAL_CHAIN;
        }

        if (errors & CERT_TRUST_IS_NOT_SIGNATURE_VALID) != 0 {
            WARN!("CERT_TRUST_IS_NOT_SIGNATURE_VALID\n");
            if ((*conn).security_flags & SECURITY_FLAG_IGNORE_UNKNOWN_CA) == 0 {
                err = if (*conn).mask_errors != 0 && err != 0 {
                    ERROR_INTERNET_SEC_CERT_ERRORS
                } else {
                    ERROR_INTERNET_INVALID_CA
                };
                if (*conn).mask_errors == 0 {
                    break;
                }
                (*conn).security_flags |= _SECURITY_FLAG_CERT_INVALID_CA;
            }
            errors &= !CERT_TRUST_IS_NOT_SIGNATURE_VALID;
        }

        if (errors & CERT_TRUST_IS_NOT_VALID_FOR_USAGE) != 0 {
            WARN!("CERT_TRUST_IS_NOT_VALID_FOR_USAGE\n");
            if ((*conn).security_flags & SECURITY_FLAG_IGNORE_WRONG_USAGE) == 0 {
                err = if (*conn).mask_errors != 0 && err != 0 {
                    ERROR_INTERNET_SEC_CERT_ERRORS
                } else {
                    ERROR_INTERNET_SEC_INVALID_CERT
                };
                if (*conn).mask_errors == 0 {
                    break;
                }
                WARN!("CERT_TRUST_IS_NOT_VALID_FOR_USAGE, unknown error flags\n");
            }
            errors &= !CERT_TRUST_IS_NOT_VALID_FOR_USAGE;
        }

        if err == ERROR_INTERNET_SEC_CERT_REV_FAILED {
            ASSERT!(((*conn).security_flags & SECURITY_FLAG_IGNORE_REVOCATION) != 0);
            err = ERROR_SUCCESS;
        }

        if !((0) != 0) {
            break;
        }
    }

    if err == 0 || (*conn).mask_errors != 0 {
        let mut policyPara: CERT_CHAIN_POLICY_PARA = core::mem::zeroed();
        let mut sslExtraPolicyPara: SSL_EXTRA_CERT_CHAIN_POLICY_PARA = core::mem::zeroed();
        let mut policyStatus: CERT_CHAIN_POLICY_STATUS = core::mem::zeroed();
        let mut chainCopy: CERT_CHAIN_CONTEXT = core::mem::zeroed();

        /* Clear chain->TrustStatus.dwErrorStatus so
         * CertVerifyCertificateChainPolicy will verify additional checks
         * rather than stopping with an existing, ignored error.
         */
        memcpy(
            core::ptr::addr_of_mut!(chainCopy) as *mut core::ffi::c_void,
            chain as *const core::ffi::c_void,
            core::mem::size_of::<CERT_CHAIN_CONTEXT>() as usize,
        );
        chainCopy.TrustStatus.dwErrorStatus = 0;
        sslExtraPolicyPara.__bindgen_anon_1.cbSize =
            core::mem::size_of::<SSL_EXTRA_CERT_CHAIN_POLICY_PARA>() as DWORD;
        sslExtraPolicyPara.dwAuthType = AUTHTYPE_SERVER;
        sslExtraPolicyPara.pwszServerName = (*(*conn).server).name;
        sslExtraPolicyPara.fdwChecks = (*conn).security_flags;
        policyPara.cbSize = core::mem::size_of::<CERT_CHAIN_POLICY_PARA>() as DWORD;
        policyPara.dwFlags = 0;
        policyPara.pvExtraPolicyPara =
            core::ptr::addr_of_mut!(sslExtraPolicyPara) as *mut core::ffi::c_void;
        ret = CertVerifyCertificateChainPolicy(
            CERT_CHAIN_POLICY_SSL,
            core::ptr::addr_of_mut!(chainCopy) as PCCERT_CHAIN_CONTEXT,
            core::ptr::addr_of_mut!(policyPara),
            core::ptr::addr_of_mut!(policyStatus),
        );
        /* Any error in the policy status indicates that the
         * policy couldn't be verified.
         */
        if ret != 0 {
            if policyStatus.dwError == (CERT_E_CN_NO_MATCH) as u32 {
                WARN!("CERT_E_CN_NO_MATCH\n");
                if (*conn).mask_errors != 0 {
                    (*conn).security_flags |= _SECURITY_FLAG_CERT_INVALID_CN;
                }
                err = if (*conn).mask_errors != 0 && err != 0 {
                    ERROR_INTERNET_SEC_CERT_ERRORS
                } else {
                    ERROR_INTERNET_SEC_CERT_CN_INVALID
                };
            } else if policyStatus.dwError != 0 {
                WARN!("policyStatus.dwError %lx\n", policyStatus.dwError);
                if (*conn).mask_errors != 0 {
                    WARN!(
                        "unknown error flags for policy status %lx\n",
                        policyStatus.dwError
                    );
                }
                err = if (*conn).mask_errors != 0 && err != 0 {
                    ERROR_INTERNET_SEC_CERT_ERRORS
                } else {
                    ERROR_INTERNET_SEC_INVALID_CERT
                };
            }
        } else {
            err = GetLastError();
        }
    }

    if err != 0 {
        WARN!("failed %lu\n", err);
        CertFreeCertificateChain(chain);
        if !(*(*conn).server).cert_chain.is_null() {
            CertFreeCertificateChain((*(*conn).server).cert_chain as PCCERT_CHAIN_CONTEXT);
            (*(*conn).server).cert_chain = core::ptr::null::<CERT_CHAIN_CONTEXT>();
        }
        if (*conn).mask_errors != 0 {
            (*(*conn).server).security_flags |=
                (*conn).security_flags & _SECURITY_ERROR_FLAGS_MASK;
        }
        return err;
    }

    /* FIXME: Reuse cached chain */
    if !(*(*conn).server).cert_chain.is_null() {
        CertFreeCertificateChain(chain);
    } else {
        (*(*conn).server).cert_chain = chain as *const CERT_CHAIN_CONTEXT;
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn ensure_cred_handle() -> BOOL {
    let mut res: SECURITY_STATUS = SEC_E_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!(init_sechandle_cs));

    if cred_handle_initialized == 0 {
        let mut cred: SCHANNEL_CRED = SCHANNEL_CRED {
            dwVersion: SCHANNEL_CRED_VERSION as DWORD,
            cCreds: 0,
            paCred: core::ptr::null_mut::<PCCERT_CONTEXT>(),
            hRootStore: core::ptr::null_mut::<core::ffi::c_void>(),
            cMappers: 0,
            aphMappers: core::ptr::null_mut::<*mut _HMAPPER>(),
            cSupportedAlgs: 0,
            palgSupportedAlgs: core::ptr::null_mut::<ALG_ID>(),
            grbitEnabledProtocols: 0,
            dwMinimumCipherStrength: 0,
            dwMaximumCipherStrength: 0,
            dwSessionLifespan: 0,
            dwFlags: 0,
            dwCredFormat: 0,
        };
        let mut prots: SecPkgCred_SupportedProtocols = SecPkgCred_SupportedProtocols {
            grbitProtocol: 0,
        };

        res = AcquireCredentialsHandleW(
            core::ptr::null_mut::<SEC_WCHAR>(),
            (UNISP_NAME_W).as_mut_ptr() as *mut WCHAR,
            SECPKG_CRED_OUTBOUND as ULONG,
            core::ptr::null_mut::<_LUID>(),
            core::ptr::addr_of_mut!(cred) as PVOID,
            None,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(cred_handle),
            core::ptr::null_mut::<SECURITY_INTEGER>(),
        );
        if res == SEC_E_OK {
            res = QueryCredentialsAttributesA(
                core::ptr::addr_of_mut!(cred_handle),
                SECPKG_ATTR_SUPPORTED_PROTOCOLS as ULONG,
                core::ptr::addr_of_mut!(prots) as *mut core::ffi::c_void,
            );
            if res != SEC_E_OK
                || (prots.grbitProtocol & (SP_PROT_TLS1_1PLUS_CLIENT as DWORD)) != 0
            {
                cred.grbitEnabledProtocols =
                    prots.grbitProtocol & !(SP_PROT_TLS1_1PLUS_CLIENT as DWORD);
                res = AcquireCredentialsHandleW(
                    core::ptr::null_mut::<SEC_WCHAR>(),
                    (UNISP_NAME_W).as_mut_ptr() as *mut WCHAR,
                    SECPKG_CRED_OUTBOUND as ULONG,
                    core::ptr::null_mut::<_LUID>(),
                    core::ptr::addr_of_mut!(cred) as PVOID,
                    None,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(compat_cred_handle),
                    core::ptr::null_mut::<SECURITY_INTEGER>(),
                );
                have_compat_cred_handle = (res == SEC_E_OK) as ::core::ffi::c_int as BOOL;
            }
        }

        cred_handle_initialized = (res == SEC_E_OK) as ::core::ffi::c_int as BOOL;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(init_sechandle_cs));

    if res != SEC_E_OK {
        WARN!("Failed: %08lx\n", res);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "system" fn winsock_startup(
    once: *mut INIT_ONCE,
    param: *mut core::ffi::c_void,
    context: *mut *mut core::ffi::c_void,
) -> BOOL {
    let mut wsa_data: WSADATA = core::mem::zeroed();
    let mut res: DWORD;

    {
        res = WSAStartup(MAKEWORD!(2, 2), core::ptr::addr_of_mut!(wsa_data)) as DWORD;
    }
    if res == ERROR_SUCCESS as DWORD {
        winsock_loaded = TRUE as BOOL;
    } else {
        ERR!("WSAStartup failed: %lu\n", res);
    }
    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn init_winsock() {
    static mut init_once: INIT_ONCE = INIT_ONCE_STATIC_INIT;
    InitOnceExecuteOnce(
        core::ptr::addr_of_mut!(init_once),
        Some(
            winsock_startup,
        ),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
}

unsafe extern "C" fn set_socket_blocking(conn: *mut netconn_t, is_blocking: BOOL) {
    if (*conn).is_blocking != is_blocking {
        let mut arg: ULONG = (is_blocking == 0) as ::core::ffi::c_int as ULONG;
        ioctlsocket(
            (*conn).socket as SOCKET,
            FIONBIO as ::core::ffi::c_long,
            &raw mut arg,
        );
    }
    (*conn).is_blocking = is_blocking;
}

unsafe extern "C" fn create_netconn_socket(server: *mut server_t, netconn: *mut netconn_t, timeout: DWORD) -> DWORD {
    let mut result: core::ffi::c_int = 0;
    let mut flag: ULONG = 0;
    let mut res: DWORD = 0;

    init_winsock();

    assert!((*server).addr_len != 0);
    (*netconn).socket = socket((*server).addr.ss_family as core::ffi::c_int, SOCK_STREAM as core::ffi::c_int, 0 as core::ffi::c_int) as core::ffi::c_int;
    result = (*netconn).socket;
    if result != -(1 as core::ffi::c_int) {
        set_socket_blocking(netconn, FALSE as BOOL);
        result = connect((*netconn).socket as SOCKET, core::ptr::addr_of_mut!((*server).addr) as *mut sockaddr, (*server).addr_len);
        if result == -(1 as core::ffi::c_int) {
            res = WSAGetLastError() as DWORD;
            if res == WSAEINPROGRESS as DWORD || res == WSAEWOULDBLOCK as DWORD {
                let mut set: fd_set = core::mem::zeroed();
                let mut res: core::ffi::c_int = 0;
                let mut len: socklen_t = core::mem::size_of::<core::ffi::c_int>() as socklen_t;
                let mut timeout_timeval: TIMEVAL = timeval {
                    tv_sec: 0 as LONG,
                    tv_usec: timeout.wrapping_mul(1000 as DWORD) as LONG,
                };

                FD_ZERO!(core::ptr::addr_of_mut!(set));
                FD_SET!((*netconn).socket as SOCKET, core::ptr::addr_of_mut!(set));
                res = select((*netconn).socket + 1 as core::ffi::c_int, core::ptr::null_mut(), core::ptr::addr_of_mut!(set), core::ptr::null_mut(), core::ptr::addr_of_mut!(timeout_timeval));
                if res == 0 || res == SOCKET_ERROR as core::ffi::c_int {
                    closesocket((*netconn).socket as SOCKET);
                    (*netconn).socket = -(1 as core::ffi::c_int);
                    return ERROR_INTERNET_CANNOT_CONNECT as DWORD;
                }
                if getsockopt((*netconn).socket as SOCKET, SOL_SOCKET as core::ffi::c_int, SO_ERROR as core::ffi::c_int, core::ptr::addr_of_mut!(res) as *mut core::ffi::c_void as *mut core::ffi::c_char, core::ptr::addr_of_mut!(len)) == 0 && res == 0 {
                    result = 0 as core::ffi::c_int;
                }
            }
        }
        if result == -(1 as core::ffi::c_int) {
            closesocket((*netconn).socket as SOCKET);
            (*netconn).socket = -(1 as core::ffi::c_int);
        }
    }
    if result == -(1 as core::ffi::c_int) {
        return ERROR_INTERNET_CANNOT_CONNECT as DWORD;
    }

    flag = 1 as ULONG;
    result = setsockopt((*netconn).socket as SOCKET, IPPROTO_TCP as core::ffi::c_int, TCP_NODELAY as core::ffi::c_int, core::ptr::addr_of_mut!(flag) as *mut core::ffi::c_void as *const core::ffi::c_char, core::mem::size_of::<ULONG>() as core::ffi::c_int);
    if result < 0 as core::ffi::c_int {
        WARN!("setsockopt(TCP_NODELAY) failed\n");
    }

    return ERROR_SUCCESS as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn create_netconn(server: *mut server_t, security_flags: DWORD, mask_errors: BOOL, timeout: DWORD, ret: *mut *mut netconn_t) -> DWORD {
    let mut netconn: *mut netconn_t;
    let mut result: ::core::ffi::c_int;

    netconn = calloc((1 as size_t) as _, (::core::mem::size_of::<netconn_t>() as size_t) as _) as *mut netconn_t;
    if netconn.is_null() {
        return ERROR_OUTOFMEMORY as DWORD;
    }

    (*netconn).socket = -(1 as ::core::ffi::c_int);
    (*netconn).security_flags = security_flags | (*server).security_flags;
    (*netconn).mask_errors = mask_errors;
    list_init(core::ptr::addr_of_mut!((*netconn).pool_entry));
    SecInvalidateHandle!(core::ptr::addr_of_mut!((*netconn).ssl_ctx));

    result = create_netconn_socket(server, netconn, timeout) as ::core::ffi::c_int;
    if result != (ERROR_SUCCESS as ::core::ffi::c_int) {
        free(netconn as *mut ::core::ffi::c_void);
        return result as DWORD;
    }

    server_addref(server);
    (*netconn).server = server;
    *ret = netconn;
    return result as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn is_valid_netconn(netconn: *mut netconn_t) -> BOOL {
    return (!netconn.is_null() && (*netconn).socket != -1) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn close_netconn(netconn: *mut netconn_t) {
    closesocket((*netconn).socket as SOCKET);
    (*netconn).socket = -1;
}
#[no_mangle]
pub unsafe extern "C" fn free_netconn(netconn: *mut netconn_t) {
    server_release((*netconn).server);

    if (*netconn).secure != 0 {
        free((*netconn).peek_msg_mem as *mut ::core::ffi::c_void);
        (*netconn).peek_msg_mem = ::core::ptr::null_mut();
        (*netconn).peek_msg = ::core::ptr::null_mut();
        (*netconn).peek_len = 0;
        free((*netconn).ssl_buf as *mut ::core::ffi::c_void);
        (*netconn).ssl_buf = ::core::ptr::null_mut();
        free((*netconn).extra_buf as *mut ::core::ffi::c_void);
        (*netconn).extra_buf = ::core::ptr::null_mut();
        (*netconn).extra_len = 0;
    }
    if SecIsValidHandle!(core::ptr::addr_of_mut!((*netconn).ssl_ctx)) != 0 {
        DeleteSecurityContext(core::ptr::addr_of_mut!((*netconn).ssl_ctx));
    }

    close_netconn(netconn);
    free(netconn as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn NETCON_unload() {
    if cred_handle_initialized != 0 {
        FreeCredentialsHandle(core::ptr::addr_of_mut!(cred_handle));
    }
    if have_compat_cred_handle != 0 {
        FreeCredentialsHandle(core::ptr::addr_of_mut!(compat_cred_handle));
    }
    DeleteCriticalSection(core::ptr::addr_of_mut!(init_sechandle_cs));
    if winsock_loaded != 0 {
        WSACleanup();
    }
}
#[no_mangle]
pub unsafe extern "C" fn sock_send(mut fd: i32, mut msg: *const core::ffi::c_void, mut len: usize, mut flags: i32) -> i32 {
    let mut ret: i32 = 0;
    loop {
        ret = send(
            fd as SOCKET,
            msg as *const i8,
            len as i32,
            flags,
        );
        if !(ret == -1 && WSAGetLastError() == (WSAEINTR as i32)) {
            break;
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn sock_recv(
    mut fd: ::core::ffi::c_int,
    mut msg: *mut ::core::ffi::c_void,
    mut len: usize,
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    loop {
        ret = recv(
            fd as SOCKET,
            msg as *mut ::core::ffi::c_char,
            len as ::core::ffi::c_int,
            flags,
        );
        if !(ret == -1 && WSAGetLastError() == (WSAEINTR as i32)) {
            break;
        }
    }
    return ret;
}

unsafe extern "C" fn netcon_secure_connect_setup(connection: *mut netconn_t, compat_mode: BOOL) -> DWORD {
    let mut out_buf: SecBuffer = SecBuffer {
        cbBuffer: 0,
        BufferType: SECBUFFER_TOKEN,
        pvBuffer: core::ptr::null_mut(),
    };
    let mut in_bufs: [SecBuffer; 2] = [
        SecBuffer {
            cbBuffer: 0,
            BufferType: SECBUFFER_TOKEN,
            pvBuffer: core::ptr::null_mut(),
        },
        SecBuffer {
            cbBuffer: 0,
            BufferType: SECBUFFER_EMPTY,
            pvBuffer: core::ptr::null_mut(),
        },
    ];
    let mut out_desc: SecBufferDesc = SecBufferDesc {
        ulVersion: SECBUFFER_VERSION,
        cBuffers: 1,
        pBuffers: core::ptr::addr_of_mut!(out_buf),
    };
    let mut in_desc: SecBufferDesc = SecBufferDesc {
        ulVersion: SECBUFFER_VERSION,
        cBuffers: 2,
        pBuffers: core::ptr::addr_of_mut!(in_bufs) as PSecBuffer,
    };
    let mut cred: *mut SecHandle = core::ptr::addr_of_mut!(cred_handle);
    let mut read_buf: *mut BYTE = core::ptr::null_mut();
    let mut read_buf_size: SIZE_T = 2048;
    let mut attrs: ULONG = 0;
    let mut ctx: CtxtHandle = core::mem::zeroed();
    let mut size: SSIZE_T = 0;
    let mut bits: i32 = 0;
    let mut cert: *const CERT_CONTEXT = core::ptr::null();
    let mut status: SECURITY_STATUS = 0;
    let mut res: DWORD = ERROR_SUCCESS;

    let isc_req_flags: DWORD = ISC_REQ_ALLOCATE_MEMORY
        | ISC_REQ_USE_SESSION_KEY
        | ISC_REQ_CONFIDENTIALITY
        | ISC_REQ_SEQUENCE_DETECT
        | ISC_REQ_REPLAY_DETECT
        | ISC_REQ_MANUAL_CRED_VALIDATION;

    if ensure_cred_handle() == 0 {
        return ERROR_INTERNET_SECURITY_CHANNEL_ERROR;
    }

    if compat_mode != 0 {
        if have_compat_cred_handle == 0 {
            return ERROR_INTERNET_SECURITY_CHANNEL_ERROR;
        }
        cred = core::ptr::addr_of_mut!(compat_cred_handle);
    }

    read_buf = malloc(read_buf_size as size_t) as *mut BYTE;
    if read_buf.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    status = InitializeSecurityContextW(
        cred as PCredHandle,
        core::ptr::null_mut(),
        (*(*connection).server).name as *mut SEC_WCHAR,
        isc_req_flags as ULONG,
        0,
        0,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(ctx),
        core::ptr::addr_of_mut!(out_desc),
        core::ptr::addr_of_mut!(attrs),
        core::ptr::null_mut(),
    );

    assert!(status != SEC_E_OK);

    set_socket_blocking(connection, (TRUE) as BOOL);

    while status == SEC_I_CONTINUE_NEEDED || status == SEC_E_INCOMPLETE_MESSAGE {
        if out_buf.cbBuffer != 0 {
            assert!(status == SEC_I_CONTINUE_NEEDED);

            size = sock_send(
                (*connection).socket,
                out_buf.pvBuffer,
                out_buf.cbBuffer as size_t,
                0,
            ) as SSIZE_T;
            if size != out_buf.cbBuffer as SSIZE_T {
                ERR!("send failed\n");
                status = (ERROR_INTERNET_SECURITY_CHANNEL_ERROR as i32);
                break;
            }

            FreeContextBuffer(out_buf.pvBuffer);
            out_buf.pvBuffer = core::ptr::null_mut();
            out_buf.cbBuffer = 0;
        }

        if status == SEC_I_CONTINUE_NEEDED {
            assert!((in_bufs[1].cbBuffer as SIZE_T) < read_buf_size);

            memmove(
                read_buf as *mut core::ffi::c_void,
                (in_bufs[0].pvBuffer as *mut BYTE)
                    .offset(in_bufs[0].cbBuffer as isize)
                    .offset(-(in_bufs[1].cbBuffer as isize))
                    as *const core::ffi::c_void,
                in_bufs[1].cbBuffer as size_t,
            );
            in_bufs[0].cbBuffer = in_bufs[1].cbBuffer;
        }

        assert!(in_bufs[0].BufferType == SECBUFFER_TOKEN);
        in_bufs[1].BufferType = SECBUFFER_EMPTY;
        in_bufs[1].cbBuffer = 0;
        in_bufs[1].pvBuffer = core::ptr::null_mut();

        if (in_bufs[0].cbBuffer.wrapping_add(1024) as SIZE_T)
            > read_buf_size
        {
            let mut new_read_buf: *mut BYTE = core::ptr::null_mut();

            new_read_buf = realloc(
                read_buf as *mut core::ffi::c_void,
                (read_buf_size as size_t).wrapping_add(1024),
            ) as *mut BYTE;
            if new_read_buf.is_null() {
                status = E_OUTOFMEMORY;
                break;
            }

            read_buf = new_read_buf;
            in_bufs[0].pvBuffer = read_buf as *mut core::ffi::c_void;
            read_buf_size = read_buf_size.wrapping_add(1024);
        }

        size = sock_recv(
            (*connection).socket,
            read_buf.offset(in_bufs[0].cbBuffer as isize) as *mut core::ffi::c_void,
            (read_buf_size as size_t).wrapping_sub(in_bufs[0].cbBuffer as size_t),
            0,
        ) as SSIZE_T;
        if size < 1 as SSIZE_T {
            WARN!("recv error\n");
            res = ERROR_INTERNET_SECURITY_CHANNEL_ERROR;
            break;
        } else {
            TRACE!("recv %Iu bytes\n", size);
        }

        in_bufs[0].cbBuffer =
            (in_bufs[0].cbBuffer as SSIZE_T + size) as ULONG;
        in_bufs[0].pvBuffer = read_buf as *mut core::ffi::c_void;
        status = InitializeSecurityContextW(
            cred as PCredHandle,
            core::ptr::addr_of_mut!(ctx),
            (*(*connection).server).name as *mut SEC_WCHAR,
            isc_req_flags as ULONG,
            0,
            0,
            core::ptr::addr_of_mut!(in_desc),
            0,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(out_desc),
            core::ptr::addr_of_mut!(attrs),
            core::ptr::null_mut(),
        );

        TRACE!("InitializeSecurityContext ret %08lx\n", status);

        if status == SEC_E_OK {
            if SecIsValidHandle!(core::ptr::addr_of_mut!((*connection).ssl_ctx)) != 0 {
                DeleteSecurityContext(core::ptr::addr_of_mut!((*connection).ssl_ctx));
            }
            (*connection).ssl_ctx = ctx;

            if in_bufs[1].BufferType == SECBUFFER_EXTRA {
                FIXME!("SECBUFFER_EXTRA not supported\n");
            }

            status = QueryContextAttributesW(
                core::ptr::addr_of_mut!(ctx),
                SECPKG_ATTR_STREAM_SIZES,
                core::ptr::addr_of_mut!((*connection).ssl_sizes) as *mut core::ffi::c_void,
            );
            if status != SEC_E_OK {
                WARN!("Could not get sizes\n");
                break;
            }

            status = QueryContextAttributesW(
                core::ptr::addr_of_mut!(ctx),
                SECPKG_ATTR_REMOTE_CERT_CONTEXT,
                core::ptr::addr_of_mut!(cert) as *mut core::ffi::c_void,
            );
            if status == SEC_E_OK {
                res = netconn_verify_cert(connection, cert as PCCERT_CONTEXT, (*cert).hCertStore);
                CertFreeCertificateContext(cert as PCCERT_CONTEXT);
                if res != ERROR_SUCCESS {
                    WARN!("cert verify failed: %lu\n", res);
                    break;
                }
            } else {
                WARN!("Could not get cert\n");
                break;
            }

            (*connection).ssl_buf = malloc(
                (*connection)
                    .ssl_sizes
                    .cbHeader
                    .wrapping_add((*connection).ssl_sizes.cbMaximumMessage)
                    .wrapping_add((*connection).ssl_sizes.cbTrailer) as size_t,
            ) as *mut core::ffi::c_char;
            if (*connection).ssl_buf.is_null() {
                res = GetLastError();
                break;
            }
        }
    }

    free(read_buf as *mut core::ffi::c_void);

    if status != SEC_E_OK || res != ERROR_SUCCESS {
        WARN!("Failed to establish SSL connection: %08lx (%lu)\n", status, res);
        free((*connection).ssl_buf as *mut core::ffi::c_void);
        (*connection).ssl_buf = core::ptr::null_mut();
        return if res != 0 { res } else { ERROR_INTERNET_SECURITY_CHANNEL_ERROR };
    }

    TRACE!("established SSL connection\n");

    (*connection).secure = (TRUE as i32);
    (*connection).security_flags |= SECURITY_FLAG_SECURE;

    bits = NETCON_GetCipherStrength(connection);
    if bits >= 128 {
        (*connection).security_flags |= SECURITY_FLAG_STRENGTH_STRONG;
    } else if bits >= 56 {
        (*connection).security_flags |= SECURITY_FLAG_STRENGTH_MEDIUM;
    } else {
        (*connection).security_flags |= SECURITY_FLAG_STRENGTH_WEAK;
    }

    if (*connection).mask_errors != 0 {
        (*(*connection).server).security_flags = (*connection).security_flags;
    }
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn NETCON_secure_connect(connection: *mut netconn_t, server: *mut server_t) -> DWORD {
    let mut res: DWORD;

    /* can't connect if we are already connected */
    if (*connection).secure != 0 {
        ERR!("already connected\n");
        return ERROR_INTERNET_CANNOT_CONNECT;
    }

    if server != (*connection).server {
        server_release((*connection).server);
        server_addref(server);
        (*connection).server = server;
    }

    /* connect with given TLS options */
    res = netcon_secure_connect_setup(connection, (FALSE) as BOOL);
    if res == ERROR_SUCCESS {
        return res;
    }

    /* FIXME: when got version alert and FIN from server */
    /* fallback to connect without TLSv1.1/TLSv1.2        */
    if res == ERROR_INTERNET_SECURITY_CHANNEL_ERROR && have_compat_cred_handle != 0 {
        closesocket(((*connection).socket) as SOCKET);
        res = create_netconn_socket((*connection).server, connection, 500);
        if res != ERROR_SUCCESS {
            return res;
        }
        res = netcon_secure_connect_setup(connection, (TRUE) as BOOL);
    }
    return res;
}

unsafe extern "C" fn send_ssl_chunk(conn: *mut netconn_t, msg: *const c_void, size: size_t) -> BOOL {
    let mut bufs: [SecBuffer; 4] = [
        SecBuffer {
            cbBuffer: (*conn).ssl_sizes.cbHeader,
            BufferType: SECBUFFER_STREAM_HEADER,
            pvBuffer: (*conn).ssl_buf as *mut c_void,
        },
        SecBuffer {
            cbBuffer: size as ULONG,
            BufferType: SECBUFFER_DATA,
            pvBuffer: (*conn).ssl_buf.offset((*conn).ssl_sizes.cbHeader as isize) as *mut c_void,
        },
        SecBuffer {
            cbBuffer: (*conn).ssl_sizes.cbTrailer,
            BufferType: SECBUFFER_STREAM_TRAILER,
            pvBuffer: (*conn)
                .ssl_buf
                .offset((*conn).ssl_sizes.cbHeader as isize)
                .offset(size as isize) as *mut c_void,
        },
        SecBuffer {
            cbBuffer: 0,
            BufferType: SECBUFFER_EMPTY,
            pvBuffer: core::ptr::null_mut(),
        },
    ];
    let mut buf_desc: SecBufferDesc = SecBufferDesc {
        ulVersion: SECBUFFER_VERSION,
        cBuffers: ARRAY_SIZE!(bufs) as ULONG,
        pBuffers: core::ptr::addr_of_mut!(bufs) as PSecBuffer,
    };
    let mut res: SECURITY_STATUS;

    memcpy(bufs[1 as usize].pvBuffer, msg, size);
    res = EncryptMessage(
        core::ptr::addr_of_mut!((*conn).ssl_ctx),
        0,
        core::ptr::addr_of_mut!(buf_desc),
        0,
    );
    if res != SEC_E_OK {
        WARN!("EncryptMessage failed\n");
        return (FALSE) as BOOL;
    }

    if sock_send(
        (*conn).socket,
        (*conn).ssl_buf as *const c_void,
        bufs[0 as usize]
            .cbBuffer
            .wrapping_add(bufs[1 as usize].cbBuffer)
            .wrapping_add(bufs[2 as usize].cbBuffer) as size_t,
        0,
    ) < 1
    {
        WARN!("send failed\n");
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn NETCON_send(
    connection: *mut netconn_t,
    msg: *const ::core::ffi::c_void,
    mut len: size_t,
    flags: ::core::ffi::c_int,
    sent: *mut ::core::ffi::c_int,
) -> DWORD {
    /* send is always blocking. */
    set_socket_blocking(connection, (TRUE) as BOOL);

    if (*connection).secure == 0 {
        *sent = sock_send((*connection).socket, msg, len, flags);
        return if *sent == -1 {
            WSAGetLastError() as DWORD
        } else {
            ERROR_SUCCESS as DWORD
        };
    } else {
        let mut ptr: *const BYTE = msg as *const BYTE;
        let mut chunk_size: size_t = 0;

        *sent = 0;

        while len != 0 {
            chunk_size = min!(len, (*connection).ssl_sizes.cbMaximumMessage as size_t);
            if send_ssl_chunk(connection, ptr as *const ::core::ffi::c_void, chunk_size) == 0 {
                return ERROR_INTERNET_SECURITY_CHANNEL_ERROR as DWORD;
            }

            *sent = (*sent as size_t).wrapping_add(chunk_size) as ::core::ffi::c_int;
            ptr = ptr.offset(chunk_size as isize);
            len = len.wrapping_sub(chunk_size);
        }

        return ERROR_SUCCESS as DWORD;
    }
}

unsafe extern "C" fn read_ssl_chunk(conn: *mut netconn_t, buf: *mut ::core::ffi::c_void, buf_size: SIZE_T, blocking: BOOL, ret_size: *mut SIZE_T, eof: *mut BOOL) -> BOOL {
    let ssl_buf_size: SIZE_T = ((*conn).ssl_sizes.cbHeader as SIZE_T)
        + ((*conn).ssl_sizes.cbMaximumMessage as SIZE_T)
        + ((*conn).ssl_sizes.cbTrailer as SIZE_T);
    let mut bufs: [SecBuffer; 4] = core::mem::zeroed();
    let mut buf_desc: SecBufferDesc = SecBufferDesc {
        ulVersion: SECBUFFER_VERSION,
        cBuffers: ARRAY_SIZE!(bufs) as ULONG,
        pBuffers: core::ptr::addr_of_mut!(bufs) as *mut SecBuffer,
    };
    let mut size: SSIZE_T = 0;
    let mut buf_len: SSIZE_T = 0;
    let mut i: ::core::ffi::c_int;
    let mut res: SECURITY_STATUS;

    assert!(((((*conn).extra_len < (ssl_buf_size) as _) as ::core::ffi::c_int) != 0));

    if (*conn).extra_len != 0 {
        memcpy((*conn).ssl_buf as *mut ::core::ffi::c_void, (*conn).extra_buf as *const ::core::ffi::c_void, (*conn).extra_len);
        buf_len = (*conn).extra_len as SSIZE_T;
        (*conn).extra_len = 0;
        free((*conn).extra_buf as *mut ::core::ffi::c_void);
        (*conn).extra_buf = core::ptr::null_mut();
    }

    set_socket_blocking(conn, (blocking != 0 && buf_len == 0) as BOOL);
    size = sock_recv(
        (*conn).socket,
        (*conn).ssl_buf.offset(buf_len as isize) as *mut ::core::ffi::c_void,
        (ssl_buf_size as size_t).wrapping_sub(buf_len as size_t),
        0,
    ) as SSIZE_T;
    if size < 0 {
        if buf_len == 0 {
            if WSAGetLastError() as ::core::ffi::c_long == (WSAEWOULDBLOCK as i32) {
                TRACE!("would block\n");
                return (WSAEWOULDBLOCK) as BOOL;
            }
            WARN!("recv failed\n");
            return (ERROR_INTERNET_CONNECTION_ABORTED) as BOOL;
        }
    } else {
        buf_len += size;
    }

    if buf_len == 0 {
        TRACE!("EOF\n");
        *eof = (TRUE as i32);
        *ret_size = 0;
        return (ERROR_SUCCESS) as BOOL;
    }

    *eof = (FALSE as i32);

    loop {
        'body: {
            memset(
                core::ptr::addr_of_mut!(bufs) as *mut ::core::ffi::c_void,
                0,
                core::mem::size_of::<[SecBuffer; 4]>() as size_t,
            );
            bufs[0 as usize].BufferType = SECBUFFER_DATA;
            bufs[0 as usize].cbBuffer = buf_len as ULONG;
            bufs[0 as usize].pvBuffer = (*conn).ssl_buf as *mut ::core::ffi::c_void;

            res = DecryptMessage(
                core::ptr::addr_of_mut!((*conn).ssl_ctx),
                core::ptr::addr_of_mut!(buf_desc),
                0,
                core::ptr::null_mut(),
            );
            match res {
                SEC_E_OK => {}
                SEC_I_CONTEXT_EXPIRED => {
                    TRACE!("context expired\n");
                    *eof = (TRUE as i32);
                    return (ERROR_SUCCESS) as BOOL;
                }
                SEC_E_INCOMPLETE_MESSAGE => {
                    assert!((((((buf_len) as u32) < (ssl_buf_size) as u32) as ::core::ffi::c_int) != 0));

                    set_socket_blocking(conn, blocking);
                    size = sock_recv(
                        (*conn).socket,
                        (*conn).ssl_buf.offset(buf_len as isize) as *mut ::core::ffi::c_void,
                        (ssl_buf_size as size_t).wrapping_sub(buf_len as size_t),
                        0,
                    ) as SSIZE_T;
                    if size < 1 {
                        if size < 0 && WSAGetLastError() as ::core::ffi::c_long == (WSAEWOULDBLOCK as i32) {
                            TRACE!("would block\n");

                            /* FIXME: Optimize extra_buf usage. */
                            (*conn).extra_buf = malloc(buf_len as size_t) as *mut ::core::ffi::c_char;
                            if (*conn).extra_buf.is_null() {
                                return (ERROR_NOT_ENOUGH_MEMORY) as BOOL;
                            }

                            (*conn).extra_len = buf_len as size_t;
                            memcpy((*conn).extra_buf as *mut ::core::ffi::c_void, (*conn).ssl_buf as *const ::core::ffi::c_void, (*conn).extra_len);
                            return (WSAEWOULDBLOCK) as BOOL;
                        }

                        return (ERROR_INTERNET_CONNECTION_ABORTED) as BOOL;
                    }

                    buf_len += size;
                    break 'body;
                }
                _ => {
                    WARN!("failed: %08lx\n", res);
                    return (ERROR_INTERNET_CONNECTION_ABORTED) as BOOL;
                }
            }
        }
        if !(res != SEC_E_OK) {
            break;
        }
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(bufs) as usize {
        if bufs[i as usize].BufferType == SECBUFFER_DATA {
            size = min!(buf_size, bufs[i as usize].cbBuffer as SIZE_T) as SSIZE_T;
            memcpy(buf, bufs[i as usize].pvBuffer, size as size_t);
            if size < bufs[i as usize].cbBuffer as SSIZE_T {
                assert!(((((*conn).peek_len == 0) as ::core::ffi::c_int) != 0));
                (*conn).peek_msg = malloc((bufs[i as usize].cbBuffer as SSIZE_T - size) as size_t) as *mut ::core::ffi::c_char;
                (*conn).peek_msg_mem = (*conn).peek_msg;
                if (*conn).peek_msg.is_null() {
                    return (ERROR_NOT_ENOUGH_MEMORY) as BOOL;
                }
                (*conn).peek_len = (bufs[i as usize].cbBuffer as SSIZE_T - size) as size_t;
                memcpy(
                    (*conn).peek_msg as *mut ::core::ffi::c_void,
                    (bufs[i as usize].pvBuffer as *mut ::core::ffi::c_char).offset(size as isize) as *const ::core::ffi::c_void,
                    (*conn).peek_len,
                );
            }

            *ret_size = size as SIZE_T;
        }
        i += 1;
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(bufs) as usize {
        if bufs[i as usize].BufferType == SECBUFFER_EXTRA {
            (*conn).extra_buf = malloc(bufs[i as usize].cbBuffer as size_t) as *mut ::core::ffi::c_char;
            if (*conn).extra_buf.is_null() {
                return (ERROR_NOT_ENOUGH_MEMORY) as BOOL;
            }

            (*conn).extra_len = bufs[i as usize].cbBuffer as size_t;
            memcpy((*conn).extra_buf as *mut ::core::ffi::c_void, bufs[i as usize].pvBuffer, (*conn).extra_len);
        }
        i += 1;
    }

    return (ERROR_SUCCESS) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn NETCON_recv(connection: *mut netconn_t, buf: *mut core::ffi::c_void, len: size_t, blocking: BOOL, recvd: *mut core::ffi::c_int) -> DWORD {
    *recvd = 0;
    if len == 0 {
        return ERROR_SUCCESS as DWORD;
    }

    if (*connection).secure == 0 {
        set_socket_blocking(connection, blocking);
        *recvd = sock_recv((*connection).socket, buf, len, 0);
        return (if *recvd == -1 {
            WSAGetLastError()
        } else {
            (ERROR_SUCCESS as i32)
        }) as DWORD;
    } else {
        let mut size: SIZE_T = 0 as SIZE_T;
        let mut eof: BOOL = 0;
        let mut res: DWORD = 0;

        if !(*connection).peek_msg.is_null() {
            size = min!(len, (*connection).peek_len) as SIZE_T;
            memcpy(buf, (*connection).peek_msg as *const core::ffi::c_void, size as size_t);
            (*connection).peek_len -= size as size_t;
            (*connection).peek_msg = (*connection).peek_msg.add(size as usize);

            if (*connection).peek_len == 0 {
                free((*connection).peek_msg_mem as *mut core::ffi::c_void);
                (*connection).peek_msg = core::ptr::null_mut();
                (*connection).peek_msg_mem = core::ptr::null_mut();
            }

            *recvd = size as core::ffi::c_int;
            return ERROR_SUCCESS as DWORD;
        }

        loop {
            res = read_ssl_chunk(
                connection,
                buf as *mut BYTE as *mut core::ffi::c_void,
                len as SIZE_T,
                blocking,
                core::ptr::addr_of_mut!(size),
                core::ptr::addr_of_mut!(eof),
            ) as DWORD;
            if res != ERROR_SUCCESS as DWORD {
                if res == WSAEWOULDBLOCK as DWORD {
                    if size != 0 {
                        res = ERROR_SUCCESS as DWORD;
                    }
                } else {
                    WARN!("read_ssl_chunk failed\n");
                }
                break;
            } else if !(size == 0 && eof == 0) {
                break;
            }
        }

        *recvd = size as core::ffi::c_int;
        return res;
    }
}
#[no_mangle]
pub unsafe extern "C" fn NETCON_is_alive(netconn: *mut netconn_t) -> BOOL {
    let mut len: core::ffi::c_int = 0;
    let mut b: core::ffi::c_char = 0;

    set_socket_blocking(netconn, (FALSE) as BOOL);
    len = sock_recv(
        (*netconn).socket,
        core::ptr::addr_of_mut!(b) as *mut core::ffi::c_void,
        1 as size_t,
        (MSG_PEEK as i32),
    );

    return (len == 1
        || (len == -1 && WSAGetLastError() == (WSAEWOULDBLOCK as i32)))
        as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn NETCON_GetCert(connection: *mut netconn_t) -> LPCVOID {
    let mut ret: *const CERT_CONTEXT = core::ptr::null::<CERT_CONTEXT>();
    let mut res: SECURITY_STATUS = 0;
    res = QueryContextAttributesW(
        core::ptr::addr_of_mut!((*connection).ssl_ctx),
        SECPKG_ATTR_REMOTE_CERT_CONTEXT as ULONG,
        core::ptr::addr_of_mut!(ret) as *mut core::ffi::c_void,
    );
    return if res == SEC_E_OK {
        ret as LPCVOID
    } else {
        core::ptr::null_mut()
    };
}
#[no_mangle]
pub unsafe extern "C" fn NETCON_GetCipherStrength(connection: *mut netconn_t) -> ::core::ffi::c_int {
    let mut conn_info: SecPkgContext_ConnectionInfo = core::mem::zeroed();
    let mut res: SECURITY_STATUS = 0;
    if (*connection).secure == 0 {
        return 0;
    }
    res = QueryContextAttributesW(
        core::ptr::addr_of_mut!((*connection).ssl_ctx),
        SECPKG_ATTR_CONNECTION_INFO as ULONG,
        core::ptr::addr_of_mut!(conn_info) as *mut ::core::ffi::c_void,
    );
    if res != SEC_E_OK {
        WARN!("QueryContextAttributesW failed: %08lx\n", res);
    }
    return (if res == SEC_E_OK {
        conn_info.dwCipherStrength
    } else {
        0
    }) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn NETCON_set_timeout(
    connection: *mut netconn_t,
    send: BOOL,
    mut value: DWORD,
) -> DWORD {
    let mut result: ::core::ffi::c_int;
    result = setsockopt(
        (*connection).socket as SOCKET,
        (SOL_SOCKET as i32),
        if send != 0 {
            (SO_SNDTIMEO as i32)
        } else {
            (SO_RCVTIMEO as i32)
        },
        core::ptr::addr_of_mut!(value) as *mut ::core::ffi::c_void as *const ::core::ffi::c_char,
        ::core::mem::size_of::<DWORD>() as ::core::ffi::c_int,
    );
    if result == -1 {
        WARN!("setsockopt failed\n");
        return WSAGetLastError() as DWORD;
    }
    return ERROR_SUCCESS as DWORD;
}
