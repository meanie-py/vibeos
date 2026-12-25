// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winhttp::request::release_host;
use core::cmp::min;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const szOID_PKIX_KP_SERVER_AUTH: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"1.3.6.1.5.5.7.3.1\0")
};

static mut winsock_loaded: BOOL = 0;

#[repr(C)]
pub struct resolve_args {
    pub hostname: *const WCHAR,
    pub port: INTERNET_PORT,
    pub sa: *mut sockaddr_storage,
}
unsafe extern "C" fn sock_send(
    mut fd: ::core::ffi::c_int,
    mut msg: *const ::core::ffi::c_void,
    mut len: size_t,
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    loop {
        ret = send(
            fd as SOCKET,
            msg as *const ::core::ffi::c_char,
            len as ::core::ffi::c_int,
            flags,
        );
        if ret == -1 {
            WINE_WARN!("send error %u\n", WSAGetLastError());
        }
        if !(ret == -1
            && WSAGetLastError() as ::core::ffi::c_long == (WSAEINTR as i32))
        {
            break;
        }
    }
    return ret;
}
unsafe extern "C" fn sock_recv(fd: core::ffi::c_int, msg: *mut core::ffi::c_void, len: usize, flags: core::ffi::c_int) -> core::ffi::c_int {
    let mut ret: core::ffi::c_int;
    loop {
        ret = recv(fd as SOCKET, msg as *mut core::ffi::c_char, len as core::ffi::c_int, flags);
        if ret == -1 {
            let _ = WSAGetLastError();
        }
        if !(ret == -1 && WSAGetLastError() == (WSAEINTR as i32)) {
            break;
        }
    }
    ret
}
unsafe extern "C" fn netconn_verify_cert(
    cert: PCCERT_CONTEXT,
    server: *mut WCHAR,
    security_flags: DWORD,
    check_revocation: BOOL,
) -> DWORD {
    let store: HCERTSTORE = (*cert).hCertStore;
    let mut ret: BOOL = 0;
    let mut chainPara: CERT_CHAIN_PARA = _CERT_CHAIN_PARA {
        cbSize: ::core::mem::size_of::<CERT_CHAIN_PARA>() as DWORD,
        RequestedUsage: _CERT_USAGE_MATCH {
            dwType: 0,
            Usage: _CTL_USAGE {
                cUsageIdentifier: 0,
                rgpszUsageIdentifier: core::ptr::null_mut(),
            },
        },
    };
    let mut chain: PCCERT_CHAIN_CONTEXT = core::ptr::null_mut();
    let mut oid_server_auth: [u8; 18] = *b"1.3.6.1.5.5.7.3.1\0";
    let mut server_auth: [*mut ::core::ffi::c_char; 1] =
        [oid_server_auth.as_mut_ptr() as *mut ::core::ffi::c_char];
    let mut err: DWORD = ERROR_SUCCESS;

    chainPara.RequestedUsage.Usage.cUsageIdentifier = 1;
    chainPara.RequestedUsage.Usage.rgpszUsageIdentifier =
        server_auth.as_mut_ptr() as *mut LPSTR;
    ret = CertGetCertificateChain(
        core::ptr::null_mut(),
        cert,
        core::ptr::null_mut(),
        store,
        &mut chainPara,
        if check_revocation != 0 {
            CERT_CHAIN_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT
        } else {
            0
        },
        core::ptr::null_mut(),
        &mut chain,
    );
    if ret != 0 {
        if (*chain).TrustStatus.dwErrorStatus != 0 {
            static supportedErrors: DWORD =
                CERT_TRUST_IS_NOT_TIME_VALID | CERT_TRUST_IS_UNTRUSTED_ROOT | CERT_TRUST_IS_NOT_VALID_FOR_USAGE;

            if (*chain).TrustStatus.dwErrorStatus & CERT_TRUST_IS_NOT_TIME_VALID != 0 {
                if security_flags & SECURITY_FLAG_IGNORE_CERT_DATE_INVALID == 0 {
                    err = ERROR_WINHTTP_SECURE_CERT_DATE_INVALID;
                }
            } else if (*chain).TrustStatus.dwErrorStatus & CERT_TRUST_IS_UNTRUSTED_ROOT != 0 {
                if security_flags & SECURITY_FLAG_IGNORE_UNKNOWN_CA == 0 {
                    err = ERROR_WINHTTP_SECURE_INVALID_CA;
                }
            } else if (*chain).TrustStatus.dwErrorStatus & CERT_TRUST_IS_OFFLINE_REVOCATION != 0
                || (*chain).TrustStatus.dwErrorStatus & CERT_TRUST_REVOCATION_STATUS_UNKNOWN != 0
            {
                err = ERROR_WINHTTP_SECURE_CERT_REV_FAILED;
            } else if (*chain).TrustStatus.dwErrorStatus & CERT_TRUST_IS_REVOKED != 0 {
                err = ERROR_WINHTTP_SECURE_CERT_REVOKED;
            } else if (*chain).TrustStatus.dwErrorStatus & CERT_TRUST_IS_NOT_VALID_FOR_USAGE != 0 {
                if security_flags & SECURITY_FLAG_IGNORE_CERT_WRONG_USAGE == 0 {
                    err = ERROR_WINHTTP_SECURE_CERT_WRONG_USAGE;
                }
            } else if (*chain).TrustStatus.dwErrorStatus & !supportedErrors != 0 {
                err = ERROR_WINHTTP_SECURE_INVALID_CERT;
            }
        }
        if err == 0 {
            let mut policyPara: CERT_CHAIN_POLICY_PARA = core::mem::zeroed();
            let mut sslExtraPolicyPara: SSL_EXTRA_CERT_CHAIN_POLICY_PARA = core::mem::zeroed();
            let mut policyStatus: CERT_CHAIN_POLICY_STATUS = core::mem::zeroed();
            let mut chainCopy: CERT_CHAIN_CONTEXT = core::mem::zeroed();

            memcpy(
                &mut chainCopy as *mut _ as *mut ::core::ffi::c_void,
                chain as *const ::core::ffi::c_void,
                ::core::mem::size_of::<CERT_CHAIN_CONTEXT>() as _,
            );
            chainCopy.TrustStatus.dwErrorStatus = 0;
            sslExtraPolicyPara.u.cbSize =
                ::core::mem::size_of::<SSL_EXTRA_CERT_CHAIN_POLICY_PARA>() as DWORD;
            sslExtraPolicyPara.dwAuthType = AUTHTYPE_SERVER;
            sslExtraPolicyPara.pwszServerName = server;
            sslExtraPolicyPara.fdwChecks = security_flags;
            policyPara.cbSize = ::core::mem::size_of::<CERT_CHAIN_POLICY_PARA>() as DWORD;
            policyPara.dwFlags = 0;
            policyPara.pvExtraPolicyPara =
                &mut sslExtraPolicyPara as *mut _ as *mut ::core::ffi::c_void;
            ret = CertVerifyCertificateChainPolicy(
                CERT_CHAIN_POLICY_SSL,
                &mut chainCopy as *mut _ as PCCERT_CHAIN_CONTEXT,
                &mut policyPara,
                &mut policyStatus,
            );
            if ret != 0 && policyStatus.dwError != 0 {
                if policyStatus.dwError == (CERT_E_CN_NO_MATCH) as u32 {
                    err = ERROR_WINHTTP_SECURE_CERT_CN_INVALID;
                } else {
                    err = ERROR_WINHTTP_SECURE_INVALID_CERT;
                }
            }
        }
        CertFreeCertificateChain(chain);
    } else {
        err = ERROR_WINHTTP_SECURE_CHANNEL_ERROR;
    }
    return err;
}
#[no_mangle]
pub unsafe extern "C" fn netconn_unload() {
    if winsock_loaded != 0 {
        WSACleanup();
    }
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn winsock_startup(once: *mut INIT_ONCE, param: LPVOID, ctx: *mut *mut core::ffi::c_void) -> BOOL {
    let mut ret: core::ffi::c_int = 0;
    let mut data: WSADATA = core::mem::zeroed();
    ret = WSAStartup(MAKEWORD!(1, 1), &mut data);
    if ret == 0 {
        winsock_loaded = (TRUE as i32);
    } else {
        ERR!(b"WSAStartup failed: %d\n\0".as_ptr() as PCHAR, ret);
    }
    return (TRUE) as BOOL;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn winsock_startup(once: *mut INIT_ONCE, param: LPVOID, ctx: *mut *mut core::ffi::c_void) -> BOOL {
    let mut ret: core::ffi::c_int = 0;
    let mut data: WSADATA = core::mem::zeroed();
    ret = WSAStartup(MAKEWORD!(1, 1), &mut data);
    if ret == 0 {
        winsock_loaded = (TRUE as i32);
    } else {
        ERR!(b"WSAStartup failed: %d\n\0".as_ptr() as PCHAR, ret);
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn winsock_init() {
    static mut once: INIT_ONCE = INIT_ONCE_STATIC_INIT;
    InitOnceExecuteOnce(
        core::ptr::addr_of_mut!(once),
        Some(winsock_startup),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
}
unsafe extern "C" fn set_blocking(conn: *mut netconn, blocking: BOOL) {
    let mut state: ULONG = (blocking == 0) as ULONG;
    ioctlsocket((*conn).socket as SOCKET, FIONBIO as _, &mut state as *mut ULONG);
}
#[no_mangle]
pub unsafe extern "C" fn netconn_create(host: *mut hostdata, sockaddr: *const sockaddr_storage, timeout: ::core::ffi::c_int) -> *mut netconn {
    let mut conn: *mut netconn = core::ptr::null_mut();
    let mut addr_len: c_uint = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    conn = heap_alloc_zero(core::mem::size_of::<netconn>() as _) as *mut netconn;
    if conn.is_null() {
        return core::ptr::null_mut();
    }
    (*conn).host = host;
    (*conn).sockaddr = *sockaddr;
    (*conn).socket = socket((*sockaddr).ss_family as c_int, (SOCK_STREAM as i32), 0) as c_int;
    if (*conn).socket == -1 {
        WARN!("unable to create socket (%u)\n", WSAGetLastError());
        heap_free(conn as *mut c_void);
        return core::ptr::null_mut();
    }

    match ((*conn).sockaddr.ss_family as c_int) as u32 {
        AF_INET => {
            addr_len = core::mem::size_of::<sockaddr_in>() as c_uint;
        }
        AF_INET6 => {
            addr_len = core::mem::size_of::<sockaddr_in6>() as c_uint;
        }
        _ => {
            assert!(false);
        }
    }

    if timeout > 0 {
        set_blocking(conn, (FALSE) as BOOL);
    }

    if connect(
        (*conn).socket as SOCKET,
        core::ptr::addr_of_mut!((*conn).sockaddr) as *const sockaddr,
        addr_len as c_int,
    ) == 0
    {
        ret = (TRUE) as BOOL;
    } else {
        let err: DWORD = WSAGetLastError() as DWORD;
        if err == WSAEWOULDBLOCK as DWORD || err == WSAEINPROGRESS as DWORD {
            let mut set: FD_SET = core::mem::zeroed();
            let mut timeval: TIMEVAL = TIMEVAL {
                tv_sec: 0 as LONG,
                tv_usec: (timeout * 1000) as LONG,
            };
            let mut res: c_int;

            FD_ZERO!(&raw mut set);
            FD_SET!((*conn).socket as SOCKET, &raw mut set);
            res = select(
                (*conn).socket + 1,
                core::ptr::null_mut(),
                &raw mut set,
                core::ptr::null_mut(),
                &raw mut timeval,
            );
            if res > 0 {
                ret = (TRUE) as BOOL;
            } else if res == 0 {
                SetLastError(ERROR_WINHTTP_TIMEOUT as DWORD);
            }
        }
    }

    if timeout > 0 {
        set_blocking(conn, (TRUE) as BOOL);
    }

    if ret == 0 {
        WARN!("unable to connect to host (%u)\n", GetLastError());
        closesocket((*conn).socket as SOCKET);
        heap_free(conn as *mut c_void);
        return core::ptr::null_mut();
    }
    conn
}
#[no_mangle]
pub unsafe extern "C" fn netconn_close(conn: *mut netconn) {
    if (*conn).secure != 0 {
        heap_free((*conn).peek_msg_mem as *mut core::ffi::c_void);
        heap_free((*conn).ssl_buf as *mut core::ffi::c_void);
        heap_free((*conn).extra_buf as *mut core::ffi::c_void);
        DeleteSecurityContext(core::ptr::addr_of_mut!((*conn).ssl_ctx));
    }
    closesocket((*conn).socket as SOCKET);
    release_host((*conn).host);
    heap_free(conn as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn netconn_secure_connect(conn: *mut netconn, hostname: *mut WCHAR, security_flags: DWORD, cred_handle: *mut CredHandle, check_revocation: BOOL) -> BOOL {
    let mut out_buf: SecBuffer = _SecBuffer {
        cbBuffer: 0 as ULONG,
        BufferType: SECBUFFER_TOKEN as ULONG,
        pvBuffer: core::ptr::null_mut(),
    };
    let mut in_bufs: [SecBuffer; 2] = [
        _SecBuffer {
            cbBuffer: 0 as ULONG,
            BufferType: SECBUFFER_TOKEN as ULONG,
            pvBuffer: core::ptr::null_mut(),
        },
        _SecBuffer {
            cbBuffer: 0 as ULONG,
            BufferType: SECBUFFER_EMPTY as ULONG,
            pvBuffer: core::ptr::null_mut(),
        },
    ];
    let mut out_desc: SecBufferDesc = _SecBufferDesc {
        ulVersion: SECBUFFER_VERSION as ULONG,
        cBuffers: 1 as ULONG,
        pBuffers: &raw mut out_buf,
    };
    let mut in_desc: SecBufferDesc = _SecBufferDesc {
        ulVersion: SECBUFFER_VERSION as ULONG,
        cBuffers: 2 as ULONG,
        pBuffers: &raw mut in_bufs as PSecBuffer,
    };
    let mut read_buf: *mut BYTE = core::ptr::null_mut();
    let mut read_buf_size: SIZE_T = 2048 as SIZE_T;
    let mut attrs: ULONG = 0 as ULONG;
    let mut ctx: CtxtHandle = core::mem::zeroed();
    let mut size: SSIZE_T = 0;
    let mut cert: *const CERT_CONTEXT = core::ptr::null();
    let mut status: SECURITY_STATUS = 0;
    let mut res: DWORD = ERROR_SUCCESS as DWORD;

    let isc_req_flags: DWORD = (ISC_REQ_ALLOCATE_MEMORY
        | ISC_REQ_USE_SESSION_KEY
        | ISC_REQ_CONFIDENTIALITY
        | ISC_REQ_SEQUENCE_DETECT
        | ISC_REQ_REPLAY_DETECT
        | ISC_REQ_MANUAL_CRED_VALIDATION) as DWORD;

    read_buf = heap_alloc((read_buf_size) as _) as *mut BYTE;
    if read_buf.is_null() {
        return FALSE as BOOL;
    }

    status = InitializeSecurityContextW(
        cred_handle as PCredHandle,
        core::ptr::null_mut(),
        hostname as *mut SEC_WCHAR,
        isc_req_flags as ULONG,
        0 as ULONG,
        0 as ULONG,
        core::ptr::null_mut(),
        0 as ULONG,
        &raw mut ctx,
        &raw mut out_desc,
        &raw mut attrs,
        core::ptr::null_mut(),
    );

    assert!(status != SEC_E_OK as SECURITY_STATUS);

    while status == SEC_I_CONTINUE_NEEDED as SECURITY_STATUS
        || status == SEC_E_INCOMPLETE_MESSAGE as SECURITY_STATUS
    {
        if out_buf.cbBuffer != 0 {
            assert!(status == SEC_I_CONTINUE_NEEDED as SECURITY_STATUS);

            size = sock_send(
                (*conn).socket,
                out_buf.pvBuffer,
                out_buf.cbBuffer as size_t,
                0 as ::core::ffi::c_int,
            ) as SSIZE_T;
            if size != out_buf.cbBuffer as SSIZE_T {
                ERR!("send failed\n");
                res = ERROR_WINHTTP_SECURE_CHANNEL_ERROR as DWORD;
                break;
            }

            FreeContextBuffer(out_buf.pvBuffer as PVOID);
            out_buf.pvBuffer = core::ptr::null_mut();
            out_buf.cbBuffer = 0 as ULONG;
        }

        if status == SEC_I_CONTINUE_NEEDED as SECURITY_STATUS {
            assert!(
                (in_bufs[1 as usize].cbBuffer as SIZE_T) < read_buf_size,
            );

            memmove(
                read_buf as *mut ::core::ffi::c_void,
                (in_bufs[0 as usize].pvBuffer as *mut BYTE)
                    .offset(in_bufs[0 as usize].cbBuffer as isize)
                    .offset(-(in_bufs[1 as usize].cbBuffer as isize))
                    as *const ::core::ffi::c_void,
                in_bufs[1 as usize].cbBuffer as size_t,
            );
            in_bufs[0 as usize].cbBuffer =
                in_bufs[1 as usize].cbBuffer;

            in_bufs[1 as usize].BufferType =
                SECBUFFER_EMPTY as ULONG;
            in_bufs[1 as usize].cbBuffer =
                0 as ULONG;
            in_bufs[1 as usize].pvBuffer = core::ptr::null_mut();
        }

        assert!(in_bufs[0 as usize].BufferType == SECBUFFER_TOKEN as ULONG);
        assert!(in_bufs[1 as usize].BufferType == SECBUFFER_EMPTY as ULONG);

        if (in_bufs[0 as usize]
            .cbBuffer
            .wrapping_add(1024 as ULONG) as SIZE_T)
            > read_buf_size
        {
            let mut new_read_buf: *mut BYTE = core::ptr::null_mut();

            new_read_buf = heap_realloc(
                read_buf as *mut ::core::ffi::c_void,
                (read_buf_size + 1024 as SIZE_T) as _,
            ) as *mut BYTE;
            if new_read_buf.is_null() {
                status = E_OUTOFMEMORY as SECURITY_STATUS;
                break;
            }

            in_bufs[0 as usize].pvBuffer =
                new_read_buf as *mut ::core::ffi::c_void;
            read_buf = new_read_buf;
            read_buf_size += 1024 as SIZE_T;
        }

        size = sock_recv(
            (*conn).socket,
            read_buf.offset(in_bufs[0 as usize].cbBuffer as isize)
                as *mut ::core::ffi::c_void,
            (read_buf_size as size_t)
                .wrapping_sub(in_bufs[0 as usize].cbBuffer as size_t),
            0 as ::core::ffi::c_int,
        ) as SSIZE_T;
        if size < 1 as SSIZE_T {
            status = ERROR_WINHTTP_SECURE_CHANNEL_ERROR as SECURITY_STATUS;
            break;
        }

        in_bufs[0 as usize].cbBuffer =
            (in_bufs[0 as usize].cbBuffer as SSIZE_T + size) as ULONG;
        in_bufs[0 as usize].pvBuffer =
            read_buf as *mut ::core::ffi::c_void;
        status = InitializeSecurityContextW(
            cred_handle as PCredHandle,
            &raw mut ctx,
            hostname as *mut SEC_WCHAR,
            isc_req_flags as ULONG,
            0 as ULONG,
            0 as ULONG,
            &raw mut in_desc,
            0 as ULONG,
            core::ptr::null_mut(),
            &raw mut out_desc,
            &raw mut attrs,
            core::ptr::null_mut(),
        );

        if status == SEC_E_OK as SECURITY_STATUS {
            if in_bufs[1 as usize].BufferType == SECBUFFER_EXTRA as ULONG {
                FIXME!("SECBUFFER_EXTRA not supported\n");
            }

            status = QueryContextAttributesW(
                &raw mut ctx,
                SECPKG_ATTR_STREAM_SIZES as ULONG,
                &raw mut (*conn).ssl_sizes as *mut ::core::ffi::c_void,
            );
            if status != SEC_E_OK as SECURITY_STATUS {
                WARN!("Could not get sizes\n");
                break;
            }

            status = QueryContextAttributesW(
                &raw mut ctx,
                SECPKG_ATTR_REMOTE_CERT_CONTEXT as ULONG,
                &raw mut cert as *mut ::core::ffi::c_void,
            );
            if status == SEC_E_OK as SECURITY_STATUS {
                res = netconn_verify_cert(
                    cert as PCCERT_CONTEXT,
                    hostname,
                    security_flags,
                    check_revocation,
                );
                CertFreeCertificateContext(cert as PCCERT_CONTEXT);
                if res != ERROR_SUCCESS as DWORD {
                    WARN!("cert verify failed: %u\n", res);
                    break;
                }
            } else {
                WARN!("Could not get cert\n");
                break;
            }

            (*conn).ssl_buf = heap_alloc(
                ((*conn)
                    .ssl_sizes
                    .cbHeader
                    .wrapping_add((*conn).ssl_sizes.cbMaximumMessage)
                    .wrapping_add((*conn).ssl_sizes.cbTrailer) as SIZE_T) as _,
            ) as *mut ::core::ffi::c_char;
            if (*conn).ssl_buf.is_null() {
                res = GetLastError() as DWORD;
                break;
            }
        }
    }

    heap_free(read_buf as *mut ::core::ffi::c_void);

    if status != SEC_E_OK as SECURITY_STATUS || res != ERROR_SUCCESS as DWORD {
        WARN!("Failed to initialize security context failed: %08x\n", status);
        heap_free((*conn).ssl_buf as *mut ::core::ffi::c_void);
        (*conn).ssl_buf = core::ptr::null_mut();
        DeleteSecurityContext(&raw mut ctx);
        SetLastError(if res != 0 {
            res
        } else {
            ERROR_WINHTTP_SECURE_CHANNEL_ERROR as DWORD
        });
        return FALSE as BOOL;
    }

    (*conn).secure = TRUE as BOOL;
    (*conn).ssl_ctx = ctx;
    return TRUE as BOOL;
}
unsafe extern "C" fn send_ssl_chunk(mut conn: *mut netconn, msg: *const ::core::ffi::c_void, size: size_t) -> BOOL {
    let mut bufs: [SecBuffer; 4 as usize] = [
        _SecBuffer {
            cbBuffer: (*conn).ssl_sizes.cbHeader,
            BufferType: SECBUFFER_STREAM_HEADER as ULONG,
            pvBuffer: (*conn).ssl_buf as *mut ::core::ffi::c_void,
        },
        _SecBuffer {
            cbBuffer: size as ULONG,
            BufferType: SECBUFFER_DATA as ULONG,
            pvBuffer: (*conn).ssl_buf.offset((*conn).ssl_sizes.cbHeader as isize) as *mut ::core::ffi::c_void,
        },
        _SecBuffer {
            cbBuffer: (*conn).ssl_sizes.cbTrailer,
            BufferType: SECBUFFER_STREAM_TRAILER as ULONG,
            pvBuffer: (*conn)
                .ssl_buf
                .offset((*conn).ssl_sizes.cbHeader as isize)
                .offset(size as isize) as *mut ::core::ffi::c_void,
        },
        _SecBuffer {
            cbBuffer: 0 as ULONG,
            BufferType: SECBUFFER_EMPTY as ULONG,
            pvBuffer: core::ptr::null_mut(),
        },
    ];
    let mut buf_desc: SecBufferDesc = _SecBufferDesc {
        ulVersion: SECBUFFER_VERSION as ULONG,
        cBuffers: ARRAY_SIZE!(bufs) as ULONG,
        pBuffers: bufs.as_mut_ptr() as PSecBuffer,
    };
    let mut res: SECURITY_STATUS = 0;

    memcpy(bufs[1 as usize].pvBuffer, msg, size);
    res = EncryptMessage(
        &raw mut (*conn).ssl_ctx,
        0 as ULONG,
        &raw mut buf_desc,
        0 as ULONG,
    );
    if res != SEC_E_OK as SECURITY_STATUS {
        WARN!(b"EncryptMessage failed\n\0".as_ptr() as PCHAR);
        return FALSE as BOOL;
    }

    if sock_send(
        (*conn).socket,
        (*conn).ssl_buf as *const ::core::ffi::c_void,
        (bufs[0 as usize]
            .cbBuffer
            .wrapping_add(bufs[1 as usize].cbBuffer)
            .wrapping_add(bufs[2 as usize].cbBuffer)) as size_t,
        0 as ::core::ffi::c_int,
    ) < 1 as ::core::ffi::c_int
    {
        WARN!(b"send failed\n\0".as_ptr() as PCHAR);
        return FALSE as BOOL;
    }

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn netconn_send(mut conn: *mut netconn, mut msg: *const ::core::ffi::c_void, mut len: size_t, mut sent: *mut ::core::ffi::c_int) -> BOOL {
    if (*conn).secure != 0 {
        let mut ptr: *const BYTE = msg as *const BYTE;
        let mut chunk_size: size_t = 0;
        *sent = 0;
        while len != 0 {
            chunk_size = min(len, (*conn).ssl_sizes.cbMaximumMessage as size_t);
            if send_ssl_chunk(conn, ptr as *const ::core::ffi::c_void, chunk_size) == 0 {
                return (FALSE) as BOOL;
            }
            *sent = (*sent as size_t).wrapping_add(chunk_size) as ::core::ffi::c_int;
            ptr = ptr.offset(chunk_size as isize);
            len = len.wrapping_sub(chunk_size);
        }
        return (TRUE) as BOOL;
    }
    *sent = sock_send((*conn).socket, msg, len, 0);
    return (*sent != -1) as BOOL;
}
unsafe extern "C" fn read_ssl_chunk(conn: *mut netconn, buf: *mut core::ffi::c_void, buf_size: SIZE_T, ret_size: *mut SIZE_T, eof: *mut BOOL) -> BOOL {
    let ssl_buf_size: SIZE_T = ((*conn).ssl_sizes.cbHeader as SIZE_T)
        + ((*conn).ssl_sizes.cbMaximumMessage as SIZE_T)
        + ((*conn).ssl_sizes.cbTrailer as SIZE_T);
    let mut bufs: [_SecBuffer; 4] = [_SecBuffer {
        cbBuffer: 0,
        BufferType: 0,
        pvBuffer: core::ptr::null_mut(),
    }; 4];
    let mut buf_desc = _SecBufferDesc {
        ulVersion: SECBUFFER_VERSION as ULONG,
        cBuffers: ARRAY_SIZE!(bufs) as ULONG,
        pBuffers: bufs.as_mut_ptr() as PSecBuffer,
    };
    let mut size: SSIZE_T;
    let mut buf_len: SSIZE_T;
    let mut i: core::ffi::c_uint;
    let mut res: SECURITY_STATUS;

    assert!((*conn).extra_len < (ssl_buf_size) as _);

    if (*conn).extra_len != 0 {
        memcpy((*conn).ssl_buf as *mut core::ffi::c_void, (*conn).extra_buf as *const core::ffi::c_void, (*conn).extra_len);
        buf_len = (*conn).extra_len as SSIZE_T;
        (*conn).extra_len = 0;
        heap_free((*conn).extra_buf as *mut core::ffi::c_void);
        (*conn).extra_buf = core::ptr::null_mut();
    } else {
        buf_len = sock_recv(
            (*conn).socket,
            (*conn).ssl_buf.offset((*conn).extra_len as isize) as *mut core::ffi::c_void,
            (ssl_buf_size - ((*conn).extra_len) as SIZE_T) as usize,
            0,
        ) as SSIZE_T;
        if buf_len < 0 {
            return (FALSE) as BOOL;
        }
        if buf_len == 0 {
            *eof = (TRUE as i32);
            return (TRUE) as BOOL;
        }
    }

    *ret_size = 0;
    *eof = (FALSE as i32);

    loop {
        memset(
            bufs.as_mut_ptr() as *mut core::ffi::c_void,
            0,
            core::mem::size_of_val(&bufs),
        );
        bufs[0 as usize].BufferType = SECBUFFER_DATA as ULONG;
        bufs[0 as usize].cbBuffer = buf_len as ULONG;
        bufs[0 as usize].pvBuffer = (*conn).ssl_buf as *mut core::ffi::c_void;

        res = DecryptMessage(
            &raw mut (*conn).ssl_ctx,
            &raw mut buf_desc,
            0 as ULONG,
            core::ptr::null_mut(),
        );
        if res == SEC_E_OK {
        } else if res == SEC_I_CONTEXT_EXPIRED {
            TRACE!(b"context expired\n\0".as_ptr() as PCHAR);
            *eof = (TRUE as i32);
            return (TRUE) as BOOL;
        } else if res == SEC_E_INCOMPLETE_MESSAGE {
            assert!(buf_len < ssl_buf_size as SSIZE_T);

            size = sock_recv(
                (*conn).socket,
                (*conn).ssl_buf.offset(buf_len as isize) as *mut core::ffi::c_void,
                (ssl_buf_size - buf_len as SIZE_T) as usize,
                0,
            ) as SSIZE_T;
            if size < 1 {
                return (FALSE) as BOOL;
            }

            buf_len += size;
        } else {
            WARN!(b"failed: %08x\n\0".as_ptr() as PCHAR, res);
            return (FALSE) as BOOL;
        }
        if res == SEC_E_OK {
            break;
        }
    }

    i = 0 as core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(bufs) as usize {
        if bufs[i as usize].BufferType == SECBUFFER_DATA as ULONG {
            size = min(buf_size as SSIZE_T, bufs[i as usize].cbBuffer as SSIZE_T);
            memcpy(buf, bufs[i as usize].pvBuffer, size as usize);
            if size < bufs[i as usize].cbBuffer as SSIZE_T {
                assert!((*conn).peek_len == 0);
                (*conn).peek_msg = heap_alloc(((bufs[i as usize].cbBuffer as SSIZE_T - size) as SIZE_T) as _) as *mut core::ffi::c_char;
                (*conn).peek_msg_mem = (*conn).peek_msg;
                if (*conn).peek_msg.is_null() {
                    return (FALSE) as BOOL;
                }
                (*conn).peek_len = (bufs[i as usize].cbBuffer as SSIZE_T - size) as usize;
                memcpy(
                    (*conn).peek_msg as *mut core::ffi::c_void,
                    (bufs[i as usize].pvBuffer as *mut core::ffi::c_char).offset(size as isize) as *const core::ffi::c_void,
                    (*conn).peek_len,
                );
            }

            *ret_size = size as SIZE_T;
        }
        i = i.wrapping_add(1);
    }

    i = 0 as core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(bufs) as usize {
        if bufs[i as usize].BufferType == SECBUFFER_EXTRA as ULONG {
            (*conn).extra_buf = heap_alloc((bufs[i as usize].cbBuffer as SIZE_T) as _) as *mut core::ffi::c_char;
            if (*conn).extra_buf.is_null() {
                return (FALSE) as BOOL;
            }

            (*conn).extra_len = bufs[i as usize].cbBuffer as usize;
            memcpy((*conn).extra_buf as *mut core::ffi::c_void, bufs[i as usize].pvBuffer, (*conn).extra_len);
        }
        i = i.wrapping_add(1);
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn netconn_recv(conn: *mut netconn, buf: *mut ::core::ffi::c_void, len: size_t, flags: ::core::ffi::c_int, recvd: *mut ::core::ffi::c_int) -> BOOL {
    *recvd = 0;
    if len == 0 {
        return (TRUE) as BOOL;
    }

    if (*conn).secure != 0 {
        let mut size: SIZE_T = 0;
        let mut cread: SIZE_T = 0;
        let mut res: BOOL = 0;
        let mut eof: BOOL = 0;

        if !(*conn).peek_msg.is_null() {
            *recvd = min(len, (*conn).peek_len) as core::ffi::c_int;
            memcpy(buf, (*conn).peek_msg as *const core::ffi::c_void, (*recvd as SIZE_T) as _);
            (*conn).peek_len -= (*recvd as SIZE_T) as usize;
            (*conn).peek_msg = (*conn).peek_msg.offset(*recvd as isize);

            if (*conn).peek_len == 0 {
                heap_free((*conn).peek_msg_mem as *mut core::ffi::c_void);
                (*conn).peek_msg_mem = core::ptr::null_mut();
                (*conn).peek_msg = core::ptr::null_mut();
            }
            /* check if we have enough data from the peek buffer */
            if (flags & (MSG_WAITALL as c_int)) == 0 || *recvd as usize == len as usize {
                return (TRUE) as BOOL;
            }
        }
        size = *recvd as SIZE_T;

        loop {
            res = read_ssl_chunk(
                conn,
                (buf as *mut BYTE).offset(size as isize) as *mut core::ffi::c_void,
                (len.wrapping_sub((size) as _)) as SIZE_T,
                &raw mut cread,
                &raw mut eof,
            );
            if res == 0 {
                WARN!(b"read_ssl_chunk failed\n\0".as_ptr() as PCHAR);
                if size == 0 {
                    return (FALSE) as BOOL;
                }
                break;
            }

            if eof != 0 {
                break;
            }

            size = size.wrapping_add(cread);

            let cont = size == 0 || ((flags & (MSG_WAITALL as c_int)) != 0 && (size as usize) < len);
            if !cont {
                break;
            }
        }

        *recvd = size as core::ffi::c_int;
        return (TRUE) as BOOL;
    }

    *recvd = sock_recv((*conn).socket, buf, len, flags);
    return (*recvd != -1) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn netconn_query_data_available(conn: *mut netconn) -> ULONG {
    return (if (*conn).secure != 0 {
        (*conn).peek_len
    } else {
        0
    }) as ULONG;
}
#[no_mangle]
pub unsafe extern "C" fn netconn_set_timeout(netconn: *mut netconn, send: BOOL, value: ::core::ffi::c_int) -> DWORD {
    let opt: c_int = if send != 0 { (SO_SNDTIMEO as i32) } else { (SO_RCVTIMEO as i32) };
    let mut value = value;
    if setsockopt(
        (*netconn).socket as SOCKET,
        (SOL_SOCKET as i32),
        opt,
        core::ptr::addr_of_mut!(value) as *mut c_void as *const c_char,
        core::mem::size_of::<c_int>() as c_int,
    ) == -1
    {
        let err: DWORD = WSAGetLastError() as DWORD;
        WARN!(b"setsockopt failed (%u)\n\0".as_ptr() as PCHAR, err);
        return err;
    }
    ERROR_SUCCESS as DWORD
}
#[no_mangle]
pub unsafe extern "C" fn netconn_is_alive(netconn: *mut netconn) -> BOOL {
    let mut len: core::ffi::c_int;
    let mut b: core::ffi::c_char = 0;
    let mut err: DWORD;
    set_blocking(netconn, (FALSE) as BOOL);
    len = sock_recv(
        (*netconn).socket,
        &raw mut b as *mut core::ffi::c_void,
        1,
        (MSG_PEEK as i32),
    );
    err = WSAGetLastError() as DWORD;
    set_blocking(netconn, (TRUE) as BOOL);

    (len == 1
        || (len == -1 && err == (WSAEWOULDBLOCK as DWORD))) as BOOL
}
unsafe extern "C" fn resolve_hostname(name: *const WCHAR, port: INTERNET_PORT, sa: *mut sockaddr_storage) -> DWORD {
    let mut res: *mut ADDRINFOW = core::ptr::null_mut();
    let mut hints: ADDRINFOW = core::mem::zeroed();
    let mut ret: core::ffi::c_int;
    memset(&raw mut hints as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<ADDRINFOW>() as size_t);
    hints.ai_family = AF_INET as core::ffi::c_int;
    ret = GetAddrInfoW(name, core::ptr::null::<WCHAR>(), &raw mut hints, &raw mut res) as core::ffi::c_int;
    if ret != 0 as core::ffi::c_int {
        hints.ai_family = AF_INET6 as core::ffi::c_int;
        ret = GetAddrInfoW(name, core::ptr::null::<WCHAR>(), &raw mut hints, &raw mut res) as core::ffi::c_int;
        if ret != 0 as core::ffi::c_int {
            return ERROR_WINHTTP_NAME_NOT_RESOLVED as DWORD;
        }
    }
    memcpy(sa as *mut core::ffi::c_void, (*res).ai_addr as *const core::ffi::c_void, (*res).ai_addrlen as size_t);
    match ((*res).ai_family) as u32 {
        AF_INET => {
            (*(sa as *mut sockaddr_in)).sin_port = htons(port as u_short) as USHORT;
        }
        AF_INET6 => {
            (*(sa as *mut sockaddr_in6)).sin6_port = htons(port as u_short) as USHORT;
        }
        _ => {}
    }
    FreeAddrInfoW(res as PADDRINFOW);
    return ERROR_SUCCESS as DWORD;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn resolve_proc(arg: LPVOID) -> DWORD {
    let ra: *mut resolve_args = arg as *mut resolve_args;
    resolve_hostname((*ra).hostname, (*ra).port, (*ra).sa)
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn resolve_proc(arg: LPVOID) -> DWORD {
    let ra: *mut resolve_args = arg as *mut resolve_args;
    resolve_hostname((*ra).hostname, (*ra).port, (*ra).sa)
}
#[no_mangle]
pub unsafe extern "C" fn netconn_resolve(hostname: *mut WCHAR, port: INTERNET_PORT, sa: *mut sockaddr_storage, timeout: ::core::ffi::c_int) -> BOOL {
    let mut ret: DWORD = 0;
    if timeout != 0 {
        let mut status: DWORD = 0;
        let mut thread: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
        let mut ra: resolve_args = resolve_args {
            hostname: ::core::ptr::null::<WCHAR>(),
            port: 0,
            sa: ::core::ptr::null_mut::<sockaddr_storage>(),
        };
        ra.hostname = hostname;
        ra.port = port;
        ra.sa = sa;
        thread = CreateThread(
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            0 as DWORD,
            Some(resolve_proc),
            &raw mut ra as PVOID,
            0 as DWORD,
            ::core::ptr::null_mut::<DWORD>(),
        );
        if thread.is_null() {
            return (FALSE) as BOOL;
        }
        status = WaitForSingleObject(thread, timeout as DWORD);
        if status == WAIT_OBJECT_0 as DWORD {
            GetExitCodeThread(thread, &raw mut ret);
        } else {
            ret = ERROR_WINHTTP_TIMEOUT as DWORD;
        }
        CloseHandle(thread);
    } else {
        ret = resolve_hostname(hostname, port, sa);
    }
    if ret != 0 {
        SetLastError(ret);
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn netconn_get_certificate(conn: *mut netconn) -> *const ::core::ffi::c_void {
    let mut ret: *const CERT_CONTEXT = core::ptr::null();
    let mut res: SECURITY_STATUS;
    if (*conn).secure == 0 {
        return core::ptr::null();
    }
    res = QueryContextAttributesW(
        core::ptr::addr_of_mut!((*conn).ssl_ctx),
        SECPKG_ATTR_REMOTE_CERT_CONTEXT as ULONG,
        &mut ret as *mut *const CERT_CONTEXT as *mut core::ffi::c_void,
    );
    if res == SEC_E_OK {
        ret as *const core::ffi::c_void
    } else {
        core::ptr::null()
    }
}
#[no_mangle]
pub unsafe extern "C" fn netconn_get_cipher_strength(conn: *mut netconn) -> ::core::ffi::c_int {
    let mut conn_info: SecPkgContext_ConnectionInfo = core::mem::zeroed();
    let mut res: SECURITY_STATUS;

    if (*conn).secure == 0 {
        return 0;
    }
    res = QueryContextAttributesW(
        core::ptr::addr_of_mut!((*conn).ssl_ctx),
        SECPKG_ATTR_CONNECTION_INFO,
        &mut conn_info as *mut _ as *mut core::ffi::c_void,
    );
    if res != SEC_E_OK {
        WARN!(
            b"QueryContextAttributesW failed: %08x\n\0".as_ptr() as PCHAR,
            res,
        );
    }
    if res == SEC_E_OK {
        conn_info.dwCipherStrength as core::ffi::c_int
    } else {
        0
    }
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Hans Leidekker for CodeWeavers
//  * Copyright 2013 Jacek Caban for CodeWeavers
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include "config.h"
// #define NONAMELESSUNION
// #include "ws2tcpip.h"
// #include <stdarg.h>
// #include <stdio.h>
// #include <assert.h>
//
// #include "windef.h"
// #include "winbase.h"
// #include "winhttp.h"
// #include "schannel.h"
//
// #include "wine/debug.h"
// #include "wine/library.h"
// #include "winhttp_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(winhttp);
//
// static int sock_send(int fd, const void *msg, size_t len, int flags)
// {
//     int ret;
//     do
//     {
//         if ((ret = send(fd, msg, len, flags)) == -1) WARN("send error %u\n", WSAGetLastError());
//     }
//     while(ret == -1 && WSAGetLastError() == WSAEINTR);
//     return ret;
// }
//
// static int sock_recv(int fd, void *msg, size_t len, int flags)
// {
//     int ret;
//     do
//     {
//         if ((ret = recv(fd, msg, len, flags)) == -1) WARN("recv error %u\n", WSAGetLastError());
//     }
//     while(ret == -1 && WSAGetLastError() == WSAEINTR);
//     return ret;
// }
//
// static DWORD netconn_verify_cert( PCCERT_CONTEXT cert, WCHAR *server, DWORD security_flags, BOOL check_revocation )
// {
//     HCERTSTORE store = cert->hCertStore;
//     BOOL ret;
//     CERT_CHAIN_PARA chainPara = { sizeof(chainPara), { 0 } };
//     PCCERT_CHAIN_CONTEXT chain;
//     char oid_server_auth[] = szOID_PKIX_KP_SERVER_AUTH;
//     char *server_auth[] = { oid_server_auth };
//     DWORD err = ERROR_SUCCESS;
//
//     TRACE("verifying %s\n", debugstr_w( server ));
//     chainPara.RequestedUsage.Usage.cUsageIdentifier = 1;
//     chainPara.RequestedUsage.Usage.rgpszUsageIdentifier = server_auth;
//     ret = CertGetCertificateChain( NULL, cert, NULL, store, &chainPara,
//                                    check_revocation ? CERT_CHAIN_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT : 0,
//                                    NULL, &chain );
//     if (ret)
//     {
//         if (chain->TrustStatus.dwErrorStatus)
//         {
//             static const DWORD supportedErrors =
//                 CERT_TRUST_IS_NOT_TIME_VALID |
//                 CERT_TRUST_IS_UNTRUSTED_ROOT |
//                 CERT_TRUST_IS_NOT_VALID_FOR_USAGE;
//
//             if (chain->TrustStatus.dwErrorStatus & CERT_TRUST_IS_NOT_TIME_VALID)
//             {
//                 if (!(security_flags & SECURITY_FLAG_IGNORE_CERT_DATE_INVALID))
//                     err = ERROR_WINHTTP_SECURE_CERT_DATE_INVALID;
//             }
//             else if (chain->TrustStatus.dwErrorStatus &
//                      CERT_TRUST_IS_UNTRUSTED_ROOT)
//             {
//                 if (!(security_flags & SECURITY_FLAG_IGNORE_UNKNOWN_CA))
//                     err = ERROR_WINHTTP_SECURE_INVALID_CA;
//             }
//             else if ((chain->TrustStatus.dwErrorStatus &
//                       CERT_TRUST_IS_OFFLINE_REVOCATION) ||
//                      (chain->TrustStatus.dwErrorStatus &
//                       CERT_TRUST_REVOCATION_STATUS_UNKNOWN))
//                 err = ERROR_WINHTTP_SECURE_CERT_REV_FAILED;
//             else if (chain->TrustStatus.dwErrorStatus & CERT_TRUST_IS_REVOKED)
//                 err = ERROR_WINHTTP_SECURE_CERT_REVOKED;
//             else if (chain->TrustStatus.dwErrorStatus &
//                 CERT_TRUST_IS_NOT_VALID_FOR_USAGE)
//             {
//                 if (!(security_flags & SECURITY_FLAG_IGNORE_CERT_WRONG_USAGE))
//                     err = ERROR_WINHTTP_SECURE_CERT_WRONG_USAGE;
//             }
//             else if (chain->TrustStatus.dwErrorStatus & ~supportedErrors)
//                 err = ERROR_WINHTTP_SECURE_INVALID_CERT;
//         }
//         if (!err)
//         {
//             CERT_CHAIN_POLICY_PARA policyPara;
//             SSL_EXTRA_CERT_CHAIN_POLICY_PARA sslExtraPolicyPara;
//             CERT_CHAIN_POLICY_STATUS policyStatus;
//             CERT_CHAIN_CONTEXT chainCopy;
//
//             /* Clear chain->TrustStatus.dwErrorStatus so
//              * CertVerifyCertificateChainPolicy will verify additional checks
//              * rather than stopping with an existing, ignored error.
//              */
//             memcpy(&chainCopy, chain, sizeof(chainCopy));
//             chainCopy.TrustStatus.dwErrorStatus = 0;
//             sslExtraPolicyPara.u.cbSize = sizeof(sslExtraPolicyPara);
//             sslExtraPolicyPara.dwAuthType = AUTHTYPE_SERVER;
//             sslExtraPolicyPara.pwszServerName = server;
//             sslExtraPolicyPara.fdwChecks = security_flags;
//             policyPara.cbSize = sizeof(policyPara);
//             policyPara.dwFlags = 0;
//             policyPara.pvExtraPolicyPara = &sslExtraPolicyPara;
//             ret = CertVerifyCertificateChainPolicy( CERT_CHAIN_POLICY_SSL,
//                                                     &chainCopy, &policyPara,
//                                                     &policyStatus );
//             /* Any error in the policy status indicates that the
//              * policy couldn't be verified.
//              */
//             if (ret && policyStatus.dwError)
//             {
//                 if (policyStatus.dwError == CERT_E_CN_NO_MATCH)
//                     err = ERROR_WINHTTP_SECURE_CERT_CN_INVALID;
//                 else
//                     err = ERROR_WINHTTP_SECURE_INVALID_CERT;
//             }
//         }
//         CertFreeCertificateChain( chain );
//     }
//     else
//         err = ERROR_WINHTTP_SECURE_CHANNEL_ERROR;
//     TRACE("returning %08x\n", err);
//     return err;
// }
//
// static BOOL winsock_loaded;
//
// void netconn_unload( void )
// {
//     if (winsock_loaded) WSACleanup();
// }
//
// static BOOL WINAPI winsock_startup( INIT_ONCE *once, void *param, void **ctx )
// {
//     int ret;
//     WSADATA data;
//     if (!(ret = WSAStartup( MAKEWORD(1,1), &data ))) winsock_loaded = TRUE;
//     else ERR( "WSAStartup failed: %d\n", ret );
//     return TRUE;
// }
//
// void winsock_init(void)
// {
//     static INIT_ONCE once = INIT_ONCE_STATIC_INIT;
//     InitOnceExecuteOnce( &once, winsock_startup, NULL, NULL );
// }
//
// static void set_blocking( struct netconn *conn, BOOL blocking )
// {
//     ULONG state = !blocking;
//     ioctlsocket( conn->socket, FIONBIO, &state );
// }
//
// struct netconn *netconn_create( struct hostdata *host, const struct sockaddr_storage *sockaddr, int timeout )
// {
//     struct netconn *conn;
//     unsigned int addr_len;
//     BOOL ret = FALSE;
//
//
//     conn = heap_alloc_zero(sizeof(*conn));
//     if (!conn) return NULL;
//     conn->host = host;
//     conn->sockaddr = *sockaddr;
//     if ((conn->socket = socket( sockaddr->ss_family, SOCK_STREAM, 0 )) == -1)
//     {
//         WARN("unable to create socket (%u)\n", WSAGetLastError());
//         heap_free(conn);
//         return NULL;
//     }
//
//     switch (conn->sockaddr.ss_family)
//     {
//     case AF_INET:
//         addr_len = sizeof(struct sockaddr_in);
//         break;
//     case AF_INET6:
//         addr_len = sizeof(struct sockaddr_in6);
//         break;
//     default:
//         assert(0);
//     }
//
//     if (timeout > 0) set_blocking( conn, FALSE );
//
//     if (!connect( conn->socket, (const struct sockaddr *)&conn->sockaddr, addr_len )) ret = TRUE;
//     else
//     {
//         DWORD err = WSAGetLastError();
//         if (err == WSAEWOULDBLOCK || err == WSAEINPROGRESS)
//         {
//             FD_SET set;
//             TIMEVAL timeval = { 0, timeout * 1000 };
//             int res;
//
//             FD_ZERO( &set );
//             FD_SET( conn->socket, &set );
//             if ((res = select( conn->socket + 1, NULL, &set, NULL, &timeval )) > 0) ret = TRUE;
//             else if (!res) SetLastError( ERROR_WINHTTP_TIMEOUT );
//         }
//     }
//
//     if (timeout > 0) set_blocking( conn, TRUE );
//
//     if (!ret)
//     {
//         WARN("unable to connect to host (%u)\n", GetLastError());
//         closesocket( conn->socket );
//         heap_free( conn );
//         return NULL;
//     }
//     return conn;
// }
//
// void netconn_close( struct netconn *conn )
// {
//     if (conn->secure)
//     {
//         heap_free( conn->peek_msg_mem );
//         heap_free(conn->ssl_buf);
//         heap_free(conn->extra_buf);
//         DeleteSecurityContext(&conn->ssl_ctx);
//     }
//     closesocket( conn->socket );
//     release_host( conn->host );
//     heap_free(conn);
// }
//
// BOOL netconn_secure_connect( struct netconn *conn, WCHAR *hostname, DWORD security_flags, CredHandle *cred_handle,
//                              BOOL check_revocation)
// {
//     SecBuffer out_buf = {0, SECBUFFER_TOKEN, NULL}, in_bufs[2] = {{0, SECBUFFER_TOKEN}, {0, SECBUFFER_EMPTY}};
//     SecBufferDesc out_desc = {SECBUFFER_VERSION, 1, &out_buf}, in_desc = {SECBUFFER_VERSION, 2, in_bufs};
//     BYTE *read_buf;
//     SIZE_T read_buf_size = 2048;
//     ULONG attrs = 0;
//     CtxtHandle ctx;
//     SSIZE_T size;
//     const CERT_CONTEXT *cert;
//     SECURITY_STATUS status;
//     DWORD res = ERROR_SUCCESS;
//
//     const DWORD isc_req_flags = ISC_REQ_ALLOCATE_MEMORY|ISC_REQ_USE_SESSION_KEY|ISC_REQ_CONFIDENTIALITY
//         |ISC_REQ_SEQUENCE_DETECT|ISC_REQ_REPLAY_DETECT|ISC_REQ_MANUAL_CRED_VALIDATION;
//
//     read_buf = heap_alloc(read_buf_size);
//     if(!read_buf)
//         return FALSE;
//
//     status = InitializeSecurityContextW(cred_handle, NULL, hostname, isc_req_flags, 0, 0, NULL, 0,
//             &ctx, &out_desc, &attrs, NULL);
//
//     assert(status != SEC_E_OK);
//
//     while(status == SEC_I_CONTINUE_NEEDED || status == SEC_E_INCOMPLETE_MESSAGE) {
//         if(out_buf.cbBuffer) {
//             assert(status == SEC_I_CONTINUE_NEEDED);
//
//             TRACE("sending %u bytes\n", out_buf.cbBuffer);
//
//             size = sock_send(conn->socket, out_buf.pvBuffer, out_buf.cbBuffer, 0);
//             if(size != out_buf.cbBuffer) {
//                 ERR("send failed\n");
//                 res = ERROR_WINHTTP_SECURE_CHANNEL_ERROR;
//                 break;
//             }
//
//             FreeContextBuffer(out_buf.pvBuffer);
//             out_buf.pvBuffer = NULL;
//             out_buf.cbBuffer = 0;
//         }
//
//         if(status == SEC_I_CONTINUE_NEEDED) {
//             assert(in_bufs[1].cbBuffer < read_buf_size);
//
//             memmove(read_buf, (BYTE*)in_bufs[0].pvBuffer+in_bufs[0].cbBuffer-in_bufs[1].cbBuffer, in_bufs[1].cbBuffer);
//             in_bufs[0].cbBuffer = in_bufs[1].cbBuffer;
//
//             in_bufs[1].BufferType = SECBUFFER_EMPTY;
//             in_bufs[1].cbBuffer = 0;
//             in_bufs[1].pvBuffer = NULL;
//         }
//
//         assert(in_bufs[0].BufferType == SECBUFFER_TOKEN);
//         assert(in_bufs[1].BufferType == SECBUFFER_EMPTY);
//
//         if(in_bufs[0].cbBuffer + 1024 > read_buf_size) {
//             BYTE *new_read_buf;
//
//             new_read_buf = heap_realloc(read_buf, read_buf_size + 1024);
//             if(!new_read_buf) {
//                 status = E_OUTOFMEMORY;
//                 break;
//             }
//
//             in_bufs[0].pvBuffer = read_buf = new_read_buf;
//             read_buf_size += 1024;
//         }
//
//         size = sock_recv(conn->socket, read_buf+in_bufs[0].cbBuffer, read_buf_size-in_bufs[0].cbBuffer, 0);
//         if(size < 1) {
//             status = ERROR_WINHTTP_SECURE_CHANNEL_ERROR;
//             break;
//         }
//
//         TRACE("recv %lu bytes\n", size);
//
//         in_bufs[0].cbBuffer += size;
//         in_bufs[0].pvBuffer = read_buf;
//         status = InitializeSecurityContextW(cred_handle, &ctx, hostname,  isc_req_flags, 0, 0, &in_desc,
//                 0, NULL, &out_desc, &attrs, NULL);
//         TRACE("InitializeSecurityContext ret %08x\n", status);
//
//         if(status == SEC_E_OK) {
//             if(in_bufs[1].BufferType == SECBUFFER_EXTRA)
//                 FIXME("SECBUFFER_EXTRA not supported\n");
//
//             status = QueryContextAttributesW(&ctx, SECPKG_ATTR_STREAM_SIZES, &conn->ssl_sizes);
//             if(status != SEC_E_OK) {
//                 WARN("Could not get sizes\n");
//                 break;
//             }
//
//             status = QueryContextAttributesW(&ctx, SECPKG_ATTR_REMOTE_CERT_CONTEXT, (void*)&cert);
//             if(status == SEC_E_OK) {
//                 res = netconn_verify_cert(cert, hostname, security_flags, check_revocation);
//                 CertFreeCertificateContext(cert);
//                 if(res != ERROR_SUCCESS) {
//                     WARN("cert verify failed: %u\n", res);
//                     break;
//                 }
//             }else {
//                 WARN("Could not get cert\n");
//                 break;
//             }
//
//             conn->ssl_buf = heap_alloc(conn->ssl_sizes.cbHeader + conn->ssl_sizes.cbMaximumMessage + conn->ssl_sizes.cbTrailer);
//             if(!conn->ssl_buf) {
//                 res = GetLastError();
//                 break;
//             }
//         }
//     }
//
//     heap_free(read_buf);
//
//     if(status != SEC_E_OK || res != ERROR_SUCCESS) {
//         WARN("Failed to initialize security context failed: %08x\n", status);
//         heap_free(conn->ssl_buf);
//         conn->ssl_buf = NULL;
//         DeleteSecurityContext(&ctx);
//         SetLastError(res ? res : ERROR_WINHTTP_SECURE_CHANNEL_ERROR);
//         return FALSE;
//     }
//
//
//     TRACE("established SSL connection\n");
//     conn->secure = TRUE;
//     conn->ssl_ctx = ctx;
//     return TRUE;
// }
//
// static BOOL send_ssl_chunk(struct netconn *conn, const void *msg, size_t size)
// {
//     SecBuffer bufs[4] = {
//         {conn->ssl_sizes.cbHeader, SECBUFFER_STREAM_HEADER, conn->ssl_buf},
//         {size,  SECBUFFER_DATA, conn->ssl_buf+conn->ssl_sizes.cbHeader},
//         {conn->ssl_sizes.cbTrailer, SECBUFFER_STREAM_TRAILER, conn->ssl_buf+conn->ssl_sizes.cbHeader+size},
//         {0, SECBUFFER_EMPTY, NULL}
//     };
//     SecBufferDesc buf_desc = {SECBUFFER_VERSION, ARRAY_SIZE(bufs), bufs};
//     SECURITY_STATUS res;
//
//     memcpy(bufs[1].pvBuffer, msg, size);
//     res = EncryptMessage(&conn->ssl_ctx, 0, &buf_desc, 0);
//     if(res != SEC_E_OK) {
//         WARN("EncryptMessage failed\n");
//         return FALSE;
//     }
//
//     if(sock_send(conn->socket, conn->ssl_buf, bufs[0].cbBuffer+bufs[1].cbBuffer+bufs[2].cbBuffer, 0) < 1) {
//         WARN("send failed\n");
//         return FALSE;
//     }
//
//     return TRUE;
// }
//
// BOOL netconn_send( struct netconn *conn, const void *msg, size_t len, int *sent )
// {
//     if (conn->secure)
//     {
//         const BYTE *ptr = msg;
//         size_t chunk_size;
//
//         *sent = 0;
//
//         while(len) {
//             chunk_size = min(len, conn->ssl_sizes.cbMaximumMessage);
//             if(!send_ssl_chunk(conn, ptr, chunk_size))
//                 return FALSE;
//
//             *sent += chunk_size;
//             ptr += chunk_size;
//             len -= chunk_size;
//         }
//
//         return TRUE;
//     }
//     return ((*sent = sock_send( conn->socket, msg, len, 0 )) != -1);
// }
//
// static BOOL read_ssl_chunk(struct netconn *conn, void *buf, SIZE_T buf_size, SIZE_T *ret_size, BOOL *eof)
// {
//     const SIZE_T ssl_buf_size = conn->ssl_sizes.cbHeader+conn->ssl_sizes.cbMaximumMessage+conn->ssl_sizes.cbTrailer;
//     SecBuffer bufs[4];
//     SecBufferDesc buf_desc = {SECBUFFER_VERSION, ARRAY_SIZE(bufs), bufs};
//     SSIZE_T size, buf_len;
//     unsigned int i;
//     SECURITY_STATUS res;
//
//     assert(conn->extra_len < ssl_buf_size);
//
//     if(conn->extra_len) {
//         memcpy(conn->ssl_buf, conn->extra_buf, conn->extra_len);
//         buf_len = conn->extra_len;
//         conn->extra_len = 0;
//         heap_free(conn->extra_buf);
//         conn->extra_buf = NULL;
//     }else {
//         buf_len = sock_recv(conn->socket, conn->ssl_buf+conn->extra_len, ssl_buf_size-conn->extra_len, 0);
//         if(buf_len < 0)
//             return FALSE;
//
//         if(!buf_len) {
//             *eof = TRUE;
//             return TRUE;
//         }
//     }
//
//     *ret_size = 0;
//     *eof = FALSE;
//
//     do {
//         memset(bufs, 0, sizeof(bufs));
//         bufs[0].BufferType = SECBUFFER_DATA;
//         bufs[0].cbBuffer = buf_len;
//         bufs[0].pvBuffer = conn->ssl_buf;
//
//         res = DecryptMessage(&conn->ssl_ctx, &buf_desc, 0, NULL);
//         switch(res) {
//         case SEC_E_OK:
//             break;
//         case SEC_I_CONTEXT_EXPIRED:
//             TRACE("context expired\n");
//             *eof = TRUE;
//             return TRUE;
//         case SEC_E_INCOMPLETE_MESSAGE:
//             assert(buf_len < ssl_buf_size);
//
//             size = sock_recv(conn->socket, conn->ssl_buf+buf_len, ssl_buf_size-buf_len, 0);
//             if(size < 1)
//                 return FALSE;
//
//             buf_len += size;
//             continue;
//         default:
//             WARN("failed: %08x\n", res);
//             return FALSE;
//         }
//     } while(res != SEC_E_OK);
//
//     for(i = 0; i < ARRAY_SIZE(bufs); i++) {
//         if(bufs[i].BufferType == SECBUFFER_DATA) {
//             size = min(buf_size, bufs[i].cbBuffer);
//             memcpy(buf, bufs[i].pvBuffer, size);
//             if(size < bufs[i].cbBuffer) {
//                 assert(!conn->peek_len);
//                 conn->peek_msg_mem = conn->peek_msg = heap_alloc(bufs[i].cbBuffer - size);
//                 if(!conn->peek_msg)
//                     return FALSE;
//                 conn->peek_len = bufs[i].cbBuffer-size;
//                 memcpy(conn->peek_msg, (char*)bufs[i].pvBuffer+size, conn->peek_len);
//             }
//
//             *ret_size = size;
//         }
//     }
//
//     for(i = 0; i < ARRAY_SIZE(bufs); i++) {
//         if(bufs[i].BufferType == SECBUFFER_EXTRA) {
//             conn->extra_buf = heap_alloc(bufs[i].cbBuffer);
//             if(!conn->extra_buf)
//                 return FALSE;
//
//             conn->extra_len = bufs[i].cbBuffer;
//             memcpy(conn->extra_buf, bufs[i].pvBuffer, conn->extra_len);
//         }
//     }
//
//     return TRUE;
// }
//
// BOOL netconn_recv( struct netconn *conn, void *buf, size_t len, int flags, int *recvd )
// {
//     *recvd = 0;
//     if (!len) return TRUE;
//
//     if (conn->secure)
//     {
//         SIZE_T size, cread;
//         BOOL res, eof;
//
//         if (conn->peek_msg)
//         {
//             *recvd = min( len, conn->peek_len );
//             memcpy( buf, conn->peek_msg, *recvd );
//             conn->peek_len -= *recvd;
//             conn->peek_msg += *recvd;
//
//             if (conn->peek_len == 0)
//             {
//                 heap_free( conn->peek_msg_mem );
//                 conn->peek_msg_mem = NULL;
//                 conn->peek_msg = NULL;
//             }
//             /* check if we have enough data from the peek buffer */
//             if (!(flags & MSG_WAITALL) || *recvd == len) return TRUE;
//         }
//         size = *recvd;
//
//         do {
//             res = read_ssl_chunk(conn, (BYTE*)buf+size, len-size, &cread, &eof);
//             if(!res) {
//                 WARN("read_ssl_chunk failed\n");
//                 if(!size)
//                     return FALSE;
//                 break;
//             }
//
//             if(eof) {
//                 TRACE("EOF\n");
//                 break;
//             }
//
//             size += cread;
//         }while(!size || ((flags & MSG_WAITALL) && size < len));
//
//         TRACE("received %ld bytes\n", size);
//         *recvd = size;
//         return TRUE;
//     }
//     return ((*recvd = sock_recv( conn->socket, buf, len, flags )) != -1);
// }
//
// ULONG netconn_query_data_available( struct netconn *conn )
// {
//     return conn->secure ? conn->peek_len : 0;
// }
//
// DWORD netconn_set_timeout( struct netconn *netconn, BOOL send, int value )
// {
//     int opt = send ? SO_SNDTIMEO : SO_RCVTIMEO;
//     if (setsockopt( netconn->socket, SOL_SOCKET, opt, (void *)&value, sizeof(value) ) == -1)
//     {
//         DWORD err = WSAGetLastError();
//         WARN("setsockopt failed (%u)\n", err );
//         return err;
//     }
//     return ERROR_SUCCESS;
// }
//
// BOOL netconn_is_alive( struct netconn *netconn )
// {
//     int len;
//     char b;
//     DWORD err;
//
//     set_blocking( netconn, FALSE );
//     len = sock_recv( netconn->socket, &b, 1, MSG_PEEK );
//     err = WSAGetLastError();
//     set_blocking( netconn, TRUE );
//
//     return len == 1 || (len == -1 && err == WSAEWOULDBLOCK);
// }
//
// static DWORD resolve_hostname( const WCHAR *name, INTERNET_PORT port, struct sockaddr_storage *sa )
// {
//     ADDRINFOW *res, hints;
//     int ret;
//
//     memset( &hints, 0, sizeof(hints) );
//     /* Prefer IPv4 to IPv6 addresses, since some web servers do not listen on
//      * their IPv6 addresses even though they have IPv6 addresses in the DNS.
//      */
//     hints.ai_family = AF_INET;
//
//     ret = GetAddrInfoW( name, NULL, &hints, &res );
//     if (ret != 0)
//     {
//         TRACE("failed to get IPv4 address of %s, retrying with IPv6\n", debugstr_w(name));
//         hints.ai_family = AF_INET6;
//         ret = GetAddrInfoW( name, NULL, &hints, &res );
//         if (ret != 0)
//         {
//             TRACE("failed to get address of %s\n", debugstr_w(name));
//             return ERROR_WINHTTP_NAME_NOT_RESOLVED;
//         }
//     }
//     memcpy( sa, res->ai_addr, res->ai_addrlen );
//     switch (res->ai_family)
//     {
//     case AF_INET:
//         ((struct sockaddr_in *)sa)->sin_port = htons( port );
//         break;
//     case AF_INET6:
//         ((struct sockaddr_in6 *)sa)->sin6_port = htons( port );
//         break;
//     }
//
//     FreeAddrInfoW( res );
//     return ERROR_SUCCESS;
// }
//
//
// struct resolve_args
// {
//     const WCHAR             *hostname;
//     INTERNET_PORT            port;
//     struct sockaddr_storage *sa;
// };
//
// static DWORD __stdcall resolve_proc( LPVOID arg )
// {
//     struct resolve_args *ra = arg;
//     return resolve_hostname( ra->hostname, ra->port, ra->sa );
// }
//
// BOOL netconn_resolve( WCHAR *hostname, INTERNET_PORT port, struct sockaddr_storage *sa, int timeout )
// {
//     DWORD ret;
//
//     if (timeout)
//     {
//         DWORD status;
//         HANDLE thread;
//         struct resolve_args ra;
//
//         ra.hostname = hostname;
//         ra.port     = port;
//         ra.sa       = sa;
//
//         thread = CreateThread( NULL, 0, resolve_proc, &ra, 0, NULL );
//         if (!thread) return FALSE;
//
//         status = WaitForSingleObject( thread, timeout );
//         if (status == WAIT_OBJECT_0) GetExitCodeThread( thread, &ret );
//         else ret = ERROR_WINHTTP_TIMEOUT;
//         CloseHandle( thread );
//     }
//     else ret = resolve_hostname( hostname, port, sa );
//
//     if (ret)
//     {
//         SetLastError( ret );
//         return FALSE;
//     }
//     return TRUE;
// }
//
//
// const void *netconn_get_certificate( struct netconn *conn )
// {
//     const CERT_CONTEXT *ret;
//     SECURITY_STATUS res;
//
//     if (!conn->secure) return NULL;
//     res = QueryContextAttributesW(&conn->ssl_ctx, SECPKG_ATTR_REMOTE_CERT_CONTEXT, (void*)&ret);
//     return res == SEC_E_OK ? ret : NULL;
// }
//
// int netconn_get_cipher_strength( struct netconn *conn )
// {
//     SecPkgContext_ConnectionInfo conn_info;
//     SECURITY_STATUS res;
//
//     if (!conn->secure) return 0;
//     res = QueryContextAttributesW(&conn->ssl_ctx, SECPKG_ATTR_CONNECTION_INFO, (void*)&conn_info);
//     if(res != SEC_E_OK)
//         WARN("QueryContextAttributesW failed: %08x\n", res);
//     return res == SEC_E_OK ? conn_info.dwCipherStrength : 0;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
