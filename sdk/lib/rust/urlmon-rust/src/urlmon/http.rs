// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_7976BA3DA815: [u16; 4] = [0x002Au16, 0x002F, 0x002A, 0x0000];
pub static RUSTCONV_WSTR_826F849197B1: [u16; 4] = [0x0050u16, 0x0055, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_DA5B461B9DEA: [u16; 5] = [0x0050u16, 0x004F, 0x0053, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_DAC520962E01: [u16; 10] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x002F, 0x0068, 0x0074, 0x006D, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_E74DEDC2DB88: [u16; 4] = [0x0047u16, 0x0045, 0x0054, 0x0000];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut default_headersW: [WCHAR; 31] = unsafe {
    ::core::mem::transmute::<
        [u8; 62],
        [WCHAR; 31],
    >(
        *b"A\0c\0c\0e\0p\0t\0-\0E\0n\0c\0o\0d\0i\0n\0g\0:\0 \0g\0z\0i\0p\0,\0 \0d\0e\0f\0l\0a\0t\0e\0\0\0",
    )
};

// #define NO_SHLWAPI_REG: valueless flag macro, no Rust constant emitted.

// WINE_DEFAULT_DEBUG_CHANNEL(urlmon): function-like macro that declares the
// default debug channel; handled by the crate's DPRINT macros.
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "urlmon";

#[repr(C)]
pub struct HttpProtocol {
    pub base: Protocol,

    pub IUnknown_inner: IUnknown,
    pub IInternetProtocolEx_iface: IInternetProtocolEx,
    pub IInternetPriority_iface: IInternetPriority,
    pub IWinInetHttpInfo_iface: IWinInetHttpInfo,

    pub https: BOOL,
    pub http_negotiate: *mut IHttpNegotiate,
    pub full_header: *mut WCHAR,

    pub ref_: LONG,
    pub outer: *mut IUnknown,
}

pub type PHttpProtocol = *mut HttpProtocol;

// default_headersW: defined by c2rust's file-scope data, not emitted here.

// COM vtable tables (AsyncProtocolVtbl, HttpProtocolUnkVtbl, HttpProtocolVtbl,
// HttpPriorityVtbl, WinInetHttpInfoVtbl) are skipped; they are generated from
// the bindgen structs by vtbl_gen.py.

#[allow(non_snake_case)]

#[allow(unused)]
const WSZ_BIND_VERB_COLS: usize = 5;

unsafe extern "C" fn impl_from_IUnknown(mut iface: *mut IUnknown) -> *mut HttpProtocol {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(HttpProtocol, IUnknown_inner))
        as *mut HttpProtocol;
}

unsafe extern "C" fn impl_from_IInternetProtocolEx(
    mut iface: *mut IInternetProtocolEx,
) -> *mut HttpProtocol {
    return (iface as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(HttpProtocol, IInternetProtocolEx_iface) as ULONG_PTR)
        as *mut HttpProtocol;
}

unsafe extern "C" fn impl_from_IInternetPriority(iface: *mut IInternetPriority) -> *mut HttpProtocol {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(HttpProtocol, IInternetPriority_iface)) as *mut HttpProtocol;
}

unsafe extern "C" fn impl_from_IWinInetHttpInfo(
    iface: *mut IWinInetHttpInfo,
) -> *mut HttpProtocol {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(HttpProtocol, IWinInetHttpInfo_iface),
    ) as *mut HttpProtocol;
}

unsafe extern "C" fn query_http_info(This: *mut HttpProtocol, option: DWORD) -> LPWSTR {
    let mut ret: LPWSTR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut res: BOOL;

    res = HttpQueryInfoW(
        (*This).base.request,
        option,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(len),
        core::ptr::null_mut(),
    );
    if res == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
        ret = malloc(len as usize) as LPWSTR;
        res = HttpQueryInfoW(
            (*This).base.request,
            option,
            ret as LPVOID,
            core::ptr::addr_of_mut!(len),
            core::ptr::null_mut(),
        );
    }
    if res == 0 {
        WINE_TRACE!("HttpQueryInfoW(%ld) failed: %08lx\n", option, GetLastError());
        free(ret as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    return ret;
}

unsafe extern "C" fn set_security_flag(This: *mut HttpProtocol, mut flags: DWORD) -> BOOL {
    let mut res: BOOL;
    res = InternetSetOptionW(
        (*This).base.request,
        INTERNET_OPTION_SECURITY_FLAGS as DWORD,
        core::ptr::addr_of_mut!(flags) as LPVOID,
        core::mem::size_of::<DWORD>() as DWORD,
    );
    if res == 0 {
        ERR!("Failed to set security flags: %lx\n", flags);
    }

    return res;
}

unsafe extern "C" fn internet_error_to_hres(error: DWORD) -> HRESULT {
    match error {
        ERROR_INTERNET_SEC_CERT_DATE_INVALID | ERROR_INTERNET_SEC_CERT_CN_INVALID | ERROR_INTERNET_INVALID_CA | ERROR_INTERNET_CLIENT_AUTH_CERT_NEEDED | ERROR_INTERNET_SEC_INVALID_CERT | ERROR_INTERNET_SEC_CERT_ERRORS | ERROR_INTERNET_SEC_CERT_REV_FAILED | ERROR_INTERNET_SEC_CERT_NO_REV | ERROR_INTERNET_SEC_CERT_REVOKED => {
            return INET_E_INVALID_CERTIFICATE;
        }
        ERROR_INTERNET_HTTP_TO_HTTPS_ON_REDIR | ERROR_INTERNET_HTTPS_TO_HTTP_ON_REDIR | ERROR_HTTP_REDIRECT_NEEDS_CONFIRMATION => {
            return INET_E_REDIRECT_FAILED;
        }
        // Not in the C, which reports a download failure. Windows says the resource was not
        // found when the host has no address or does not answer, and callers test for that.
        ERROR_INTERNET_NAME_NOT_RESOLVED | ERROR_INTERNET_CANNOT_CONNECT => {
            return INET_E_RESOURCE_NOT_FOUND;
        }
        _ => {
            return INET_E_DOWNLOAD_FAILURE;
        }
    }
}

unsafe extern "C" fn handle_http_error(This: *mut HttpProtocol, error: DWORD) -> HRESULT {
    let mut serv_prov: *mut IServiceProvider = core::ptr::null_mut();
    let mut wfb_ui: *mut IWindowForBindingUI = core::ptr::null_mut();
    let mut http_security: *mut IHttpSecurity = core::ptr::null_mut();
    let mut security_problem: BOOL;
    let mut dlg_flags: DWORD;
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut res: DWORD;
    let mut hres: HRESULT;

    match error {
        ERROR_INTERNET_SEC_CERT_DATE_INVALID
        | ERROR_INTERNET_SEC_CERT_CN_INVALID
        | ERROR_INTERNET_HTTP_TO_HTTPS_ON_REDIR
        | ERROR_INTERNET_HTTPS_TO_HTTP_ON_REDIR
        | ERROR_INTERNET_INVALID_CA
        | ERROR_INTERNET_CLIENT_AUTH_CERT_NEEDED
        | ERROR_INTERNET_SEC_INVALID_CERT
        | ERROR_INTERNET_SEC_CERT_ERRORS
        | ERROR_INTERNET_SEC_CERT_REV_FAILED
        | ERROR_INTERNET_SEC_CERT_NO_REV
        | ERROR_INTERNET_SEC_CERT_REVOKED
        | ERROR_HTTP_REDIRECT_NEEDS_CONFIRMATION => {
            security_problem = (TRUE) as BOOL;
        }
        _ => {
            security_problem = (FALSE) as BOOL;
        }
    }

    hres = IInternetProtocolSink_QueryInterface(
        (*This).base.protocol_sink,
        core::ptr::addr_of!(IID_IServiceProvider),
        core::ptr::addr_of_mut!(serv_prov) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        ERR!("Failed to get IServiceProvider.\n");
        return E_ABORT;
    }

    if security_problem != 0 {
        hres = IServiceProvider_QueryService(
            serv_prov,
            core::ptr::addr_of!(IID_IHttpSecurity),
            core::ptr::addr_of!(IID_IHttpSecurity),
            core::ptr::addr_of_mut!(http_security) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IHttpSecurity_OnSecurityProblem(http_security, error);
            IHttpSecurity_Release(http_security);

            if hres != S_FALSE {
                let mut res: BOOL = (FALSE) as BOOL;

                IServiceProvider_Release(serv_prov);

                if hres == S_OK {
                    if error == ERROR_INTERNET_SEC_CERT_DATE_INVALID {
                        res = set_security_flag(This, SECURITY_FLAG_IGNORE_CERT_DATE_INVALID);
                    } else if error == ERROR_INTERNET_SEC_CERT_CN_INVALID {
                        res = set_security_flag(This, SECURITY_FLAG_IGNORE_CERT_CN_INVALID);
                    } else if error == ERROR_INTERNET_INVALID_CA {
                        res = set_security_flag(This, SECURITY_FLAG_IGNORE_UNKNOWN_CA);
                    }

                    if res != 0 {
                        return RPC_E_RETRY;
                    }

                    return E_ABORT;
                }

                if hres == E_ABORT {
                    return E_ABORT;
                }
                if hres == RPC_E_RETRY {
                    return RPC_E_RETRY;
                }

                return internet_error_to_hres(error);
            }
        }
    }

    'sw: {
        match error {
            ERROR_INTERNET_SEC_CERT_REV_FAILED => {
                if hres != S_FALSE {
                    /* Silently ignore the error. We will get more detailed error from wininet anyway. */
                    set_security_flag(This, SECURITY_FLAG_IGNORE_REVOCATION);
                    hres = RPC_E_RETRY;
                    break 'sw;
                }
                /* fallthrough */
            }
            _ => {}
        }

        // default:
        hres = IServiceProvider_QueryService(
            serv_prov,
            core::ptr::addr_of!(IID_IWindowForBindingUI),
            core::ptr::addr_of!(IID_IWindowForBindingUI),
            core::ptr::addr_of_mut!(wfb_ui) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            let iid_reason: *const IID;

            if security_problem != 0 {
                iid_reason = core::ptr::addr_of!(IID_IHttpSecurity);
            } else if error == ERROR_INTERNET_INCORRECT_PASSWORD {
                iid_reason = core::ptr::addr_of!(IID_IAuthenticate);
            } else {
                iid_reason = core::ptr::addr_of!(IID_IWindowForBindingUI);
            }

            hres = IWindowForBindingUI_GetWindow(wfb_ui, iid_reason, core::ptr::addr_of_mut!(hwnd));
            IWindowForBindingUI_Release(wfb_ui);
        }

        if hres < 0 {
            hwnd = core::ptr::null_mut();
        }

        dlg_flags = FLAGS_ERROR_UI_FLAGS_CHANGE_OPTIONS | FLAGS_ERROR_UI_FLAGS_GENERATE_DATA;
        if ((*This).base.bindf & BINDF_NO_UI) != 0 {
            dlg_flags |= FLAGS_ERROR_UI_FLAGS_NO_UI;
        }

        res = InternetErrorDlg(
            hwnd,
            (*This).base.request,
            error,
            dlg_flags,
            core::ptr::null_mut(),
        );
        hres = if res == ERROR_INTERNET_FORCE_RETRY || res == ERROR_SUCCESS {
            RPC_E_RETRY
        } else {
            internet_error_to_hres(error)
        };
    }

    IServiceProvider_Release(serv_prov);
    return hres;
}

unsafe extern "C" fn send_http_request(This: *mut HttpProtocol) -> ULONG {
    let mut send_buffer: INTERNET_BUFFERSW = core::mem::zeroed();
    send_buffer.dwStructSize = core::mem::size_of::<INTERNET_BUFFERSW>() as DWORD;
    let mut res: BOOL = 0;

    send_buffer.lpcszHeader = (*This).full_header as LPCWSTR;
    send_buffer.dwHeadersTotal = lstrlenW((*This).full_header as LPCWSTR) as DWORD;
    send_buffer.dwHeadersLength = send_buffer.dwHeadersTotal;

    if (*This).base.bind_info.dwBindVerb != BINDVERB_GET as DWORD {
        let tymed = (*This).base.bind_info.stgmedData.tymed;
        match tymed {
            _ if tymed == TYMED_HGLOBAL => {
                /* Native does not use GlobalLock/GlobalUnlock, so we won't either */
                send_buffer.lpvBuffer =
                    (*This).base.bind_info.stgmedData.__bindgen_anon_1.hGlobal as LPVOID;
                send_buffer.dwBufferTotal = (*This).base.bind_info.cbstgmedData;
                send_buffer.dwBufferLength = send_buffer.dwBufferTotal;
            }
            _ if tymed == TYMED_ISTREAM => {
                let mut offset: LARGE_INTEGER = core::mem::zeroed();

                send_buffer.dwBufferTotal = (*This).base.bind_info.cbstgmedData;
                if (*This).base.post_stream.is_null() {
                    (*This).base.post_stream =
                        (*This).base.bind_info.stgmedData.__bindgen_anon_1.pstm;
                    IStream_AddRef((*This).base.post_stream);
                }

                offset.QuadPart = 0 as LONGLONG;
                IStream_Seek(
                    (*This).base.post_stream,
                    offset,
                    STREAM_SEEK_SET as DWORD,
                    core::ptr::null_mut::<ULARGE_INTEGER>(),
                );
            }
            _ => {
                FIXME!(
                    "Unsupported This->base.bind_info.stgmedData.tymed %ld\n",
                    (*This).base.bind_info.stgmedData.tymed
                );
            }
        }
    }

    if !(*This).base.post_stream.is_null() {
        res = HttpSendRequestExW(
            (*This).base.request,
            core::ptr::addr_of_mut!(send_buffer),
            core::ptr::null_mut::<_INTERNET_BUFFERSW>(),
            0 as DWORD,
            0 as DWORD_PTR,
        );
    } else {
        res = HttpSendRequestW(
            (*This).base.request,
            send_buffer.lpcszHeader,
            send_buffer.dwHeadersLength,
            send_buffer.lpvBuffer,
            send_buffer.dwBufferLength,
        );
    }

    return if res != 0 {
        0 as ULONG
    } else {
        GetLastError() as ULONG
    };
}

unsafe extern "C" fn impl_from_Protocol(prot: *mut Protocol) -> *mut HttpProtocol {
    return (prot as usize).wrapping_sub(core::mem::offset_of!(HttpProtocol, base)) as *mut HttpProtocol;
}

unsafe extern "C" fn HttpProtocol_open_request(
    mut prot: *mut Protocol,
    mut uri: *mut IUri,
    mut request_flags: DWORD,
    mut internet_session: HINTERNET,
    mut bind_info: *mut IInternetBindInfo,
) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_Protocol(prot);
    let mut addl_header: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut post_cookie: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut rootdoc_url: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut service_provider: *mut IServiceProvider = core::ptr::null_mut::<IServiceProvider>();
    let mut http_negotiate2: *mut IHttpNegotiate2 = core::ptr::null_mut::<IHttpNegotiate2>();
    let mut url: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut host: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut user: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut pass: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut path: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut accept_mimes: [LPOLESTR; 257] =
        [core::ptr::null_mut::<OLECHAR>(); 257];
    let mut accept_types: *mut *const WCHAR = core::ptr::null_mut::<*const WCHAR>();
    let mut security_id: [BYTE; 512] = [0; 512];
    let mut len: DWORD = 0;
    let mut port: DWORD = 0;
    let mut flags: DWORD = 0;
    let mut num: ULONG = 0;
    let mut error: ULONG = 0;
    let mut res: BOOL = 0;
    let mut b: BOOL = 0;
    let mut hres: HRESULT = 0;

    static mut wszBindVerb: [*const WCHAR; (BINDVERB_CUSTOM) as _] = [
        RUSTCONV_WSTR_E74DEDC2DB88.as_ptr(),
        RUSTCONV_WSTR_DA5B461B9DEA.as_ptr(),
        RUSTCONV_WSTR_826F849197B1.as_ptr(),
    ];

    hres = IUri_GetPort(uri, &raw mut port);
    if hres < 0 {
        return hres;
    }

    hres = IUri_GetHost(uri, &raw mut host);
    if hres < 0 {
        return hres;
    }

    hres = IUri_GetUserName(uri, &raw mut user);
    if hres >= 0 {
        hres = IUri_GetPassword(uri, &raw mut pass);

        if hres >= 0 {
            (*This).base.connection = InternetConnectW(
                internet_session,
                host as LPCWSTR,
                port as INTERNET_PORT,
                user as LPCWSTR,
                pass as LPCWSTR,
                INTERNET_SERVICE_HTTP as DWORD,
                (if (*This).https != 0 {
                    INTERNET_FLAG_SECURE
                } else {
                    0
                }) as DWORD,
                &raw mut (*This).base as DWORD_PTR,
            );
            SysFreeString(pass);
        }
        SysFreeString(user);
    }
    SysFreeString(host);
    if hres < 0 {
        return hres;
    }
    if (*This).base.connection.is_null() {
        WARN!("InternetConnect failed: %ld\n", GetLastError());
        return INET_E_CANNOT_CONNECT;
    }

    num = 0;
    hres = IInternetBindInfo_GetBindString(
        bind_info,
        BINDSTRING_ROOTDOC_URL as ULONG,
        &raw mut rootdoc_url,
        1 as ULONG,
        &raw mut num,
    );
    if hres == S_OK && num != 0 {
        CoTaskMemFree(rootdoc_url as LPVOID);
    }

    num = (ARRAY_SIZE!(accept_mimes) as ULONG).wrapping_sub(1);
    hres = IInternetBindInfo_GetBindString(
        bind_info,
        BINDSTRING_ACCEPT_MIMES as ULONG,
        &raw mut accept_mimes as *mut LPOLESTR,
        num,
        &raw mut num,
    );
    if hres == INET_E_USE_DEFAULT_SETTING {
        static mut default_accept_mimes: [*const WCHAR; 2] =
            [RUSTCONV_WSTR_7976BA3DA815.as_ptr(), core::ptr::null::<WCHAR>()];

        accept_types = &raw mut default_accept_mimes as *mut *const WCHAR;
        num = 0;
    } else if hres == S_OK {
        accept_types = &raw mut accept_mimes as *mut LPOLESTR as *mut *const WCHAR;
    } else {
        WARN!(
            "GetBindString BINDSTRING_ACCEPT_MIMES failed: %08lx\n",
            hres
        );
        return INET_E_NO_VALID_MEDIA;
    }
    accept_mimes[num as usize] = core::ptr::null_mut();

    if (*This).https != 0 {
        request_flags |= INTERNET_FLAG_SECURE as DWORD;
    }

    hres = IUri_GetPathAndQuery(uri, &raw mut path);
    if hres >= 0 {
        (*This).base.request = HttpOpenRequestW(
            (*This).base.connection,
            if (*This).base.bind_info.dwBindVerb < BINDVERB_CUSTOM {
                wszBindVerb[(*This).base.bind_info.dwBindVerb as usize] as LPCWSTR
            } else {
                (*This).base.bind_info.szCustomVerb as LPCWSTR
            },
            path as LPCWSTR,
            core::ptr::null::<WCHAR>(),
            core::ptr::null::<WCHAR>(),
            accept_types as *mut LPCWSTR,
            request_flags,
            &raw mut (*This).base as DWORD_PTR,
        );
        SysFreeString(path);
    }
    loop {
        let fresh = num;
        num = num.wrapping_sub(1);
        if fresh == 0 {
            break;
        }
        CoTaskMemFree(accept_mimes[num as usize] as LPVOID);
    }
    if hres < 0 {
        return hres;
    }
    if (*This).base.request.is_null() {
        WARN!("HttpOpenRequest failed: %ld\n", GetLastError());
        return INET_E_RESOURCE_NOT_FOUND;
    }

    hres = IInternetProtocolSink_QueryInterface(
        (*This).base.protocol_sink,
        &raw const IID_IServiceProvider,
        &raw mut service_provider as *mut *mut core::ffi::c_void,
    );
    if hres != S_OK {
        WARN!(
            "IInternetProtocolSink_QueryInterface IID_IServiceProvider failed: %08lx\n",
            hres
        );
        return hres;
    }

    hres = IServiceProvider_QueryService(
        service_provider,
        &raw const IID_IHttpNegotiate,
        &raw const IID_IHttpNegotiate,
        &raw mut (*This).http_negotiate as *mut *mut core::ffi::c_void,
    );
    if hres != S_OK {
        WARN!(
            "IServiceProvider_QueryService IID_IHttpNegotiate failed: %08lx\n",
            hres
        );
        IServiceProvider_Release(service_provider);
        return hres;
    }

    hres = IUri_GetAbsoluteUri(uri, &raw mut url);
    if hres < 0 {
        IServiceProvider_Release(service_provider);
        return hres;
    }

    hres = IHttpNegotiate_BeginningTransaction(
        (*This).http_negotiate,
        url as LPCWSTR,
        &raw const default_headersW as LPCWSTR,
        0 as DWORD,
        &raw mut addl_header,
    );
    SysFreeString(url);
    if hres != S_OK {
        WARN!("IHttpNegotiate_BeginningTransaction failed: %08lx\n", hres);
        IServiceProvider_Release(service_provider);
        return hres;
    }

    len = (if !addl_header.is_null() {
        lstrlenW(addl_header as LPCWSTR)
    } else {
        0
    }) as DWORD;

    (*This).full_header = malloc(
        (len as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>())
            .wrapping_add(core::mem::size_of::<[WCHAR; 31]>()),
    ) as *mut WCHAR;
    if (*This).full_header.is_null() {
        IServiceProvider_Release(service_provider);
        return E_OUTOFMEMORY;
    }

    if len != 0 {
        memcpy(
            (*This).full_header as *mut core::ffi::c_void,
            addl_header as *const core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
    }
    CoTaskMemFree(addl_header as LPVOID);
    memcpy(
        (*This).full_header.offset(len as isize) as *mut core::ffi::c_void,
        &raw const default_headersW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 31]>(),
    );

    hres = IServiceProvider_QueryService(
        service_provider,
        &raw const IID_IHttpNegotiate2,
        &raw const IID_IHttpNegotiate2,
        &raw mut http_negotiate2 as *mut *mut core::ffi::c_void,
    );
    IServiceProvider_Release(service_provider);
    if hres != S_OK {
        WARN!(
            "IServiceProvider_QueryService IID_IHttpNegotiate2 failed: %08lx\n",
            hres
        );
        /* No goto done as per native */
    } else {
        len = ARRAY_SIZE!(security_id) as DWORD;
        hres = IHttpNegotiate2_GetRootSecurityId(
            http_negotiate2,
            &raw mut security_id as *mut BYTE,
            &raw mut len,
            0 as DWORD_PTR,
        );
        IHttpNegotiate2_Release(http_negotiate2);
        if hres != S_OK {
            WARN!("IHttpNegotiate2_GetRootSecurityId failed: %08lx\n", hres);
        }
    }

    /* FIXME: Handle security_id. Native calls undocumented function IsHostInProxyBypassList. */

    if (*This).base.bind_info.dwBindVerb == BINDVERB_POST {
        num = 0;
        hres = IInternetBindInfo_GetBindString(
            bind_info,
            BINDSTRING_POST_COOKIE as ULONG,
            &raw mut post_cookie,
            1 as ULONG,
            &raw mut num,
        );
        if hres == S_OK && num != 0 {
            if InternetSetOptionW(
                (*This).base.request,
                INTERNET_OPTION_SECONDARY_CACHE_KEY as DWORD,
                post_cookie as LPVOID,
                lstrlenW(post_cookie as LPCWSTR) as DWORD,
            ) == 0
            {
                WARN!(
                    "InternetSetOption INTERNET_OPTION_SECONDARY_CACHE_KEY failed: %ld\n",
                    GetLastError()
                );
            }
            CoTaskMemFree(post_cookie as LPVOID);
        }
    }

    flags = INTERNET_ERROR_MASK_COMBINED_SEC_CERT as DWORD;
    res = InternetSetOptionW(
        (*This).base.request,
        INTERNET_OPTION_ERROR_MASK as DWORD,
        &raw mut flags as LPVOID,
        core::mem::size_of::<DWORD>() as DWORD,
    );
    if res == 0 {
        WARN!(
            "InternetSetOption(INTERNET_OPTION_ERROR_MASK) failed: %lu\n",
            GetLastError()
        );
    }

    b = TRUE as BOOL;
    res = InternetSetOptionW(
        (*This).base.request,
        INTERNET_OPTION_HTTP_DECODING as DWORD,
        &raw mut b as LPVOID,
        core::mem::size_of::<BOOL>() as DWORD,
    );
    if res == 0 {
        WARN!(
            "InternetSetOption(INTERNET_OPTION_HTTP_DECODING) failed: %lu\n",
            GetLastError()
        );
    }

    loop {
        error = send_http_request(This);

        match error {
            ERROR_IO_PENDING => {
                return S_OK;
            }
            ERROR_SUCCESS => {
                /*
                 * If sending response ended synchronously, it means that we have the whole data
                 * available locally (most likely in cache).
                 */
                return protocol_syncbinding(&raw mut (*This).base);
            }
            _ => {
                hres = handle_http_error(This, error as DWORD);
            }
        }
        if !(hres == RPC_E_RETRY) {
            break;
        }
    }

    WARN!("HttpSendRequest failed: %ld\n", error);
    return hres;
}

unsafe extern "C" fn HttpProtocol_end_request(protocol: *mut Protocol) -> HRESULT {
    let mut res: BOOL;

    res = HttpEndRequestW((*protocol).request, core::ptr::null_mut(), 0, 0);
    if res == 0 && GetLastError() != ERROR_IO_PENDING {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn is_redirect_response(status_code: DWORD) -> BOOL {
    if status_code == HTTP_STATUS_REDIRECT
        || status_code == HTTP_STATUS_MOVED
        || status_code == HTTP_STATUS_REDIRECT_KEEP_VERB
        || status_code == HTTP_STATUS_REDIRECT_METHOD
    {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn HttpProtocol_start_downloading(prot: *mut Protocol) -> HRESULT {
    let This: *mut HttpProtocol = impl_from_Protocol(prot);
    let mut content_type: LPWSTR;
    let mut content_length: LPWSTR;
    let mut ranges: LPWSTR;
    let mut len: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let mut status_code: DWORD = 0;
    let mut res: BOOL;
    let mut hres: HRESULT;

    if (*This).http_negotiate.is_null() {
        WARN!("Expected IHttpNegotiate pointer to be non-NULL\n");
        return S_OK;
    }

    res = HttpQueryInfoW((*This).base.request, HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER,
            (core::ptr::addr_of_mut!(status_code)).cast(), core::ptr::addr_of_mut!(len), core::ptr::null_mut());
    if res != 0 {
        let mut response_headers: LPWSTR;

        if ((*This).base.bind_info.dwOptions & (BINDINFO_OPTIONS_DISABLEAUTOREDIRECTS as DWORD)) != 0 && is_redirect_response(status_code) != 0 {
            let mut location: LPWSTR;

            location = query_http_info(This, HTTP_QUERY_LOCATION);
            (*This).base.flags |= FLAG_RESULT_REPORTED | FLAG_LAST_DATA_REPORTED;
            IInternetProtocolSink_ReportResult((*This).base.protocol_sink, INET_E_REDIRECT_FAILED, 0, location as LPCWSTR);
            free(location as *mut core::ffi::c_void);
            return INET_E_REDIRECT_FAILED;
        }

        response_headers = query_http_info(This, HTTP_QUERY_RAW_HEADERS_CRLF);
        if !response_headers.is_null() {
            hres = IHttpNegotiate_OnResponse((*This).http_negotiate, status_code, response_headers as LPCWSTR,
                    core::ptr::null(), core::ptr::null_mut());
            free(response_headers as *mut core::ffi::c_void);
            if hres != S_OK {
                WARN!("IHttpNegotiate_OnResponse failed: %08lx\n", hres);
                return S_OK;
            }
        }
    } else {
        WARN!("HttpQueryInfo failed: %ld\n", GetLastError());
    }

    ranges = query_http_info(This, HTTP_QUERY_ACCEPT_RANGES);
    if !ranges.is_null() {
        IInternetProtocolSink_ReportProgress((*This).base.protocol_sink, BINDSTATUS_ACCEPTRANGES, core::ptr::null());
        free(ranges as *mut core::ffi::c_void);
    }

    content_type = query_http_info(This, HTTP_QUERY_CONTENT_TYPE);
    if !content_type.is_null() {
        /* remove the charset, if present */
        let mut p: LPWSTR = wcschr(content_type, ';' as WCHAR);
        if !p.is_null() {
            *p = 0 as WCHAR;
        }

        IInternetProtocolSink_ReportProgress((*This).base.protocol_sink,
                (if (*This).base.bindf & BINDF_FROMURLMON != 0 {
                    BINDSTATUS_MIMETYPEAVAILABLE
                } else {
                    BINDSTATUS_RAWMIMETYPE
                }) as ULONG,
                content_type as LPCWSTR);
        free(content_type as *mut core::ffi::c_void);
    } else {
        WARN!("HttpQueryInfo failed: %ld\n", GetLastError());
        IInternetProtocolSink_ReportProgress((*This).base.protocol_sink,
                (if (*This).base.bindf & BINDF_FROMURLMON != 0 {
                    BINDSTATUS_MIMETYPEAVAILABLE
                } else {
                    BINDSTATUS_RAWMIMETYPE
                }) as ULONG, RUSTCONV_WSTR_DAC520962E01.as_ptr());
    }

    content_length = query_http_info(This, HTTP_QUERY_CONTENT_LENGTH);
    if !content_length.is_null() {
        (*This).base.content_length = wcstol(content_length, core::ptr::null_mut(), 10) as ULONG;
        free(content_length as *mut core::ffi::c_void);
    }

    return S_OK;
}

unsafe extern "C" fn HttpProtocol_close_connection(prot: *mut Protocol) {
    let This: *mut HttpProtocol = impl_from_Protocol(prot);

    if !(*This).http_negotiate.is_null() {
        IHttpNegotiate_Release((*This).http_negotiate);
        (*This).http_negotiate = core::ptr::null_mut();
    }

    free((*This).full_header as *mut core::ffi::c_void);
    (*This).full_header = core::ptr::null_mut();
}

unsafe extern "C" fn HttpProtocol_on_error(mut prot: *mut Protocol, mut error: DWORD) {
    let mut This: *mut HttpProtocol = impl_from_Protocol(prot);
    let mut hres: HRESULT = 0;

    TRACE!("(%p) %ld\n", prot, error);

    if (*prot).flags & FLAG_FIRST_CONTINUE_COMPLETE as DWORD != 0 {
        FIXME!("Not handling error %ld\n", error);
        return;
    }

    loop {
        hres = handle_http_error(This, error);
        if !(hres == RPC_E_RETRY) {
            break;
        }
        error = send_http_request(This) as DWORD;
        if error == ERROR_IO_PENDING as DWORD || error == ERROR_SUCCESS as DWORD {
            return;
        }
    }

    protocol_abort(prot, hres);
    protocol_close_connection(prot);
    return;
}

unsafe extern "system" fn HttpProtocolUnk_QueryInterface(iface: *mut IUnknown, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HttpProtocol = impl_from_IUnknown(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IUnknown_inner) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolRoot), riid) != false {
        TRACE!("(%p)->(IID_IInternetProtocolRoot %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocol), riid) != false {
        TRACE!("(%p)->(IID_IInternetProtocol %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetProtocolEx), riid) != false {
        TRACE!("(%p)->(IID_IInternetProtocolEx %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IInternetPriority), riid) != false {
        TRACE!("(%p)->(IID_IInternetPriority %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IInternetPriority_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IWinInetInfo), riid) != false {
        TRACE!("(%p)->(IID_IWinInetInfo %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWinInetHttpInfo_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IWinInetHttpInfo), riid) != false {
        TRACE!("(%p)->(IID_IWinInetHttpInfo %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IWinInetHttpInfo_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("not supported interface %s\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HttpProtocolUnk_AddRef(mut iface: *mut IUnknown) -> ULONG {
    let mut This: *mut HttpProtocol = impl_from_IUnknown(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    return ref_0 as ULONG;
}
unsafe extern "system" fn HttpProtocolUnk_Release(mut iface: *mut IUnknown) -> ULONG {
    let mut This: *mut HttpProtocol = impl_from_IUnknown(iface);
    let mut ref_0: LONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        protocol_close_connection(core::ptr::addr_of_mut!((*This).base));
        free(This as *mut ::core::ffi::c_void);
        URLMON_UnlockModule();
    }
    return ref_0 as ULONG;
}
unsafe extern "system" fn HttpProtocol_QueryInterface(iface: *mut IInternetProtocolEx, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    return IUnknown_QueryInterface((*This).outer, riid, ppv);
}

unsafe extern "system" fn HttpProtocol_AddRef(iface: *mut IInternetProtocolEx) -> ULONG {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    TRACE!("(%p)\n", This);
    return IUnknown_AddRef((*This).outer);
}

unsafe extern "system" fn HttpProtocol_Release(iface: *mut IInternetProtocolEx) -> ULONG {
    let This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    return IUnknown_Release((*This).outer);
}

unsafe extern "system" fn HttpProtocol_Start(iface: *mut IInternetProtocolEx, szUrl: LPCWSTR, pOIProtSink: *mut IInternetProtocolSink, pOIBindInfo: *mut IInternetBindInfo, grfPI: DWORD, dwReserved: HANDLE_PTR) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = CreateUri(szUrl, 0 as DWORD, 0 as DWORD_PTR, core::ptr::addr_of_mut!(uri));
    if hres < 0 as HRESULT {
        return hres;
    }

    hres = IInternetProtocolEx_StartEx(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface), uri, pOIProtSink,
            pOIBindInfo, grfPI, dwReserved as *mut HANDLE);

    IUri_Release(uri);
    return hres;
}

unsafe extern "system" fn HttpProtocol_Continue(iface: *mut IInternetProtocolEx, pProtocolData: *mut PROTOCOLDATA) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);

    return protocol_continue(core::ptr::addr_of_mut!((*This).base), pProtocolData);
}

unsafe extern "system" fn HttpProtocol_Abort(iface: *mut IInternetProtocolEx, hrReason: HRESULT, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    TRACE!("(%p)->(%08lx %08lx)\n", This, hrReason, dwOptions);
    return protocol_abort(core::ptr::addr_of_mut!((*This).base), hrReason);
}

unsafe extern "system" fn HttpProtocol_Terminate(iface: *mut IInternetProtocolEx, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    protocol_close_connection(&raw mut (*This).base);
    return S_OK;
}

unsafe extern "system" fn HttpProtocol_Suspend(iface: *mut IInternetProtocolEx) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HttpProtocol_Resume(iface: *mut IInternetProtocolEx) -> HRESULT {
    let This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn HttpProtocol_Read(
    iface: *mut IInternetProtocolEx,
    pv: *mut ::core::ffi::c_void,
    cb: ULONG,
    pcbRead: *mut ULONG,
) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_TRACE!("(%p)->(%p %lu %p)\n", This, pv, cb, pcbRead);
    return protocol_read(&raw mut (*This).base, pv, cb, pcbRead);
}
unsafe extern "system" fn HttpProtocol_Seek(
    iface: *mut IInternetProtocolEx,
    dlibMove: LARGE_INTEGER,
    dwOrigin: DWORD,
    plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    WINE_FIXME!("(%p)->(%ld %ld %p)\n", This, dlibMove.__bindgen_anon_1.LowPart, dwOrigin, plibNewPosition);
    return E_NOTIMPL;
}

unsafe extern "system" fn HttpProtocol_LockRequest(iface: *mut IInternetProtocolEx, dwOptions: DWORD) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);

    let _ = dwOptions;

    return protocol_lock_request(core::ptr::addr_of_mut!((*This).base));
}

unsafe extern "system" fn HttpProtocol_UnlockRequest(iface: *mut IInternetProtocolEx) -> HRESULT {
    let This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);

    return protocol_unlock_request(core::ptr::addr_of_mut!((*This).base));
}

unsafe extern "system" fn HttpProtocol_StartEx(iface: *mut IInternetProtocolEx, pUri: *mut IUri, pOIProtSink: *mut IInternetProtocolSink, pOIBindInfo: *mut IInternetBindInfo, grfPI: DWORD, dwReserved: *mut HANDLE) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetProtocolEx(iface);
    let mut scheme: DWORD = 0;
    let mut hres: HRESULT;

    TRACE!("(%p)->(%p %p %p %08lx %p)\n", This, pUri, pOIProtSink, pOIBindInfo, grfPI, dwReserved);

    hres = IUri_GetScheme(pUri, core::ptr::addr_of_mut!(scheme));
    if hres < 0 {
        return hres;
    }
    if scheme != (if (*This).https != 0 { URL_SCHEME_HTTPS } else { URL_SCHEME_HTTP }) as DWORD {
        return MK_E_SYNTAX;
    }

    return protocol_start(core::ptr::addr_of_mut!((*This).base), core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface) as *mut IInternetProtocol, pUri, pOIProtSink, pOIBindInfo);
}

unsafe extern "system" fn HttpPriority_QueryInterface(iface: *mut IInternetPriority, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocolEx_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface), riid, ppv);
}

unsafe extern "system" fn HttpPriority_AddRef(iface: *mut IInternetPriority) -> ULONG {
    let mut This: *mut HttpProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn HttpPriority_Release(iface: *mut IInternetPriority) -> ULONG {
    let mut This: *mut HttpProtocol = impl_from_IInternetPriority(iface);
    return IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn HttpPriority_SetPriority(iface: *mut IInternetPriority, nPriority: LONG) -> HRESULT {
    let This: *mut HttpProtocol = impl_from_IInternetPriority(iface);

    (*This).base.priority = nPriority;
    return S_OK;
}

unsafe extern "system" fn HttpPriority_GetPriority(iface: *mut IInternetPriority, pnPriority: *mut LONG) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IInternetPriority(iface);

    *pnPriority = (*This).base.priority;
    return S_OK;
}

unsafe extern "system" fn HttpInfo_QueryInterface(iface: *mut IWinInetHttpInfo, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IWinInetHttpInfo(iface);
    return IInternetProtocolEx_QueryInterface(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface), riid, ppv);
}

unsafe extern "system" fn HttpInfo_AddRef(iface: *mut IWinInetHttpInfo) -> ULONG {
    let mut This: *mut HttpProtocol = impl_from_IWinInetHttpInfo(iface);
    return IInternetProtocolEx_AddRef(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn HttpInfo_Release(iface: *mut IWinInetHttpInfo) -> ULONG {
    let This: *mut HttpProtocol = impl_from_IWinInetHttpInfo(iface);
    return IInternetProtocolEx_Release(core::ptr::addr_of_mut!((*This).IInternetProtocolEx_iface));
}

unsafe extern "system" fn HttpInfo_QueryOption(iface: *mut IWinInetHttpInfo, dwOption: DWORD, pBuffer: *mut core::ffi::c_void, pcbBuffer: *mut DWORD) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IWinInetHttpInfo(iface);

    if (*This).base.request.is_null() {
        return E_FAIL;
    }

    if InternetQueryOptionW((*This).base.request, dwOption, pBuffer, pcbBuffer) == 0 {
        return S_FALSE;
    }
    return S_OK;
}

unsafe extern "system" fn HttpInfo_QueryInfo(
    iface: *mut IWinInetHttpInfo,
    dwOption: DWORD,
    pBuffer: *mut core::ffi::c_void,
    pcbBuffer: *mut DWORD,
    pdwFlags: *mut DWORD,
    pdwReserved: *mut DWORD,
) -> HRESULT {
    let mut This: *mut HttpProtocol = impl_from_IWinInetHttpInfo(iface);

    TRACE!(
        "(%p)->(%lx %p %p %p %p)\n",
        This,
        dwOption,
        pBuffer,
        pcbBuffer,
        pdwFlags,
        pdwReserved
    );

    if (*This).base.request.is_null() {
        return E_FAIL;
    }
    if HttpQueryInfoA(
        (*This).base.request,
        dwOption,
        pBuffer as LPVOID,
        pcbBuffer as LPDWORD,
        pdwFlags as LPDWORD,
    ) == 0
    {
        return S_FALSE;
    }
    return S_OK;
}

unsafe extern "C" fn create_http_protocol(
    mut https: BOOL,
    mut outer: *mut IUnknown,
    mut ppobj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut ret: *mut HttpProtocol = core::ptr::null_mut::<HttpProtocol>();
    ret = calloc(1, (core::mem::size_of::<HttpProtocol>() as usize) as _) as *mut HttpProtocol;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).base.vtbl = core::ptr::addr_of!(AsyncProtocolVtbl);
    (*ret).IUnknown_inner.lpVtbl = core::ptr::addr_of!(HttpProtocolUnkVtbl);
    (*ret).IInternetProtocolEx_iface.lpVtbl = core::ptr::addr_of!(HttpProtocolVtbl);
    (*ret).IInternetPriority_iface.lpVtbl = core::ptr::addr_of!(HttpPriorityVtbl);
    (*ret).IWinInetHttpInfo_iface.lpVtbl = core::ptr::addr_of!(WinInetHttpInfoVtbl);

    (*ret).https = https;
    (*ret).ref_ = 1 as LONG;
    (*ret).outer = if !outer.is_null() {
        outer
    } else {
        core::ptr::addr_of_mut!((*ret).IUnknown_inner)
    };

    *ppobj = core::ptr::addr_of_mut!((*ret).IUnknown_inner) as *mut core::ffi::c_void;

    URLMON_LockModule();
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HttpProtocol_Construct(outer: *mut IUnknown, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    TRACE!("(%p %p)\n", outer, ppv);
    return create_http_protocol((FALSE) as BOOL, outer, ppv);
}
#[no_mangle]
pub unsafe extern "C" fn HttpSProtocol_Construct(outer: *mut IUnknown, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return create_http_protocol((TRUE) as BOOL, outer, ppv);
}

// COM vtable tables — generated from http.c by vtbl_gen.py
/// http.c:618 `static const ProtocolVtbl AsyncProtocolVtbl`  (slot order: rust:types_amd64.rs)
pub static AsyncProtocolVtbl: ProtocolVtbl = ProtocolVtbl {
    open_request: Some(HttpProtocol_open_request),
    end_request: Some(HttpProtocol_end_request),
    start_downloading: Some(HttpProtocol_start_downloading),
    close_connection: Some(HttpProtocol_close_connection),
    on_error: Some(HttpProtocol_on_error),
};

/// http.c:686 `static const IUnknownVtbl HttpProtocolUnkVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static HttpProtocolUnkVtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(HttpProtocolUnk_QueryInterface),
    AddRef: Some(HttpProtocolUnk_AddRef),
    Release: Some(HttpProtocolUnk_Release),
};

/// http.c:835 `static const IInternetProtocolExVtbl HttpProtocolVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static HttpProtocolVtbl: IInternetProtocolExVtbl = IInternetProtocolExVtbl {
    QueryInterface: Some(HttpProtocol_QueryInterface),
    AddRef: Some(HttpProtocol_AddRef),
    Release: Some(HttpProtocol_Release),
    Start: Some(HttpProtocol_Start),
    Continue: Some(HttpProtocol_Continue),
    Abort: Some(HttpProtocol_Abort),
    Terminate: Some(HttpProtocol_Terminate),
    Suspend: Some(HttpProtocol_Suspend),
    Resume: Some(HttpProtocol_Resume),
    Read: Some(HttpProtocol_Read),
    Seek: Some(HttpProtocol_Seek),
    LockRequest: Some(HttpProtocol_LockRequest),
    UnlockRequest: Some(HttpProtocol_UnlockRequest),
    StartEx: Some(HttpProtocol_StartEx),
};

/// http.c:890 `static const IInternetPriorityVtbl HttpPriorityVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static HttpPriorityVtbl: IInternetPriorityVtbl = IInternetPriorityVtbl {
    QueryInterface: Some(HttpPriority_QueryInterface),
    AddRef: Some(HttpPriority_AddRef),
    Release: Some(HttpPriority_Release),
    SetPriority: Some(HttpPriority_SetPriority),
    GetPriority: Some(HttpPriority_GetPriority),
};

/// http.c:945 `static const IWinInetHttpInfoVtbl WinInetHttpInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static WinInetHttpInfoVtbl: IWinInetHttpInfoVtbl = IWinInetHttpInfoVtbl {
    QueryInterface: Some(HttpInfo_QueryInterface),
    AddRef: Some(HttpInfo_AddRef),
    Release: Some(HttpInfo_Release),
    QueryOption: Some(HttpInfo_QueryOption),
    QueryInfo: Some(HttpInfo_QueryInfo),
};
