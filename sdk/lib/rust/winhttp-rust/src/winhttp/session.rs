// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winhttp::handle::addref_object;
use crate::winhttp::handle::alloc_handle;
use crate::winhttp::cookie::destroy_cookies;
use crate::winhttp::cookie::domain;
use crate::winhttp::handle::free_handle;
use crate::winhttp::handle::grab_object;
use crate::winhttp::net::netconn_get_cipher_strength;
use crate::winhttp::net::netconn_set_timeout;
use crate::winhttp::handle::release_object;
use crate::winhttp::net::winsock_init;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut getW: [WCHAR; 4] = [
    'G' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut http1_1: [WCHAR; 9] = [
    'H' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut session_vtbl: object_vtbl = unsafe {
    object_vtbl {
        destroy: Some(session_destroy as unsafe extern "C" fn(*mut object_header) -> ()),
        query_option: Some(
            session_query_option
                as unsafe extern "C" fn(
                    *mut object_header,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                ) -> BOOL,
        ),
        set_option: Some(
            session_set_option
                as unsafe extern "C" fn(
                    *mut object_header,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    DWORD,
                ) -> BOOL,
        ),
    }
};

static mut connect_vtbl: object_vtbl = unsafe {
    object_vtbl {
        destroy: Some(connect_destroy as unsafe extern "C" fn(*mut object_header) -> ()),
        query_option: Some(
            connect_query_option
                as unsafe extern "C" fn(
                    *mut object_header,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                ) -> BOOL,
        ),
        set_option: None,
    }
};

static mut request_vtbl: object_vtbl = unsafe {
    object_vtbl {
        destroy: Some(request_destroy as unsafe extern "C" fn(*mut object_header) -> ()),
        query_option: Some(
            request_query_option
                as unsafe extern "C" fn(
                    *mut object_header,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                ) -> BOOL,
        ),
        set_option: Some(
            request_set_option
                as unsafe extern "C" fn(
                    *mut object_header,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    DWORD,
                ) -> BOOL,
        ),
    }
};

static mut Connections: [WCHAR; 72] = [
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut WinHttpSettings: [WCHAR; 16] = [
    'W' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'H' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut WINHTTP_SETTINGS_MAGIC: DWORD = 0x18 as DWORD;

static mut WININET_SETTINGS_MAGIC: DWORD = 0x46 as DWORD;

static mut PROXY_TYPE_DIRECT: DWORD = 1 as DWORD;

static mut PROXY_TYPE_PROXY: DWORD = 2 as DWORD;

static mut PROXY_USE_PAC_SCRIPT: DWORD = 4 as DWORD;

static mut PROXY_AUTODETECT_SETTINGS: DWORD = 8 as DWORD;

static mut proxy_resolver_vtbl: object_vtbl = unsafe {
    object_vtbl {
        destroy: Some(proxy_resolver_destroy as unsafe extern "C" fn(*mut object_header) -> ()),
        query_option: Some(
            proxy_resolver_query_option
                as unsafe extern "C" fn(
                    *mut object_header,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                ) -> BOOL,
        ),
        set_option: Some(
            proxy_resolver_set_option
                as unsafe extern "C" fn(
                    *mut object_header,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    DWORD,
                ) -> BOOL,
        ),
    }
};

static mut wkday: [[WCHAR; 4]; 7] = [
    [
        'S' as i32 as WCHAR,
        'u' as i32 as WCHAR,
        'n' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'M' as i32 as WCHAR,
        'o' as i32 as WCHAR,
        'n' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'T' as i32 as WCHAR,
        'u' as i32 as WCHAR,
        'e' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'W' as i32 as WCHAR,
        'e' as i32 as WCHAR,
        'd' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'T' as i32 as WCHAR,
        'h' as i32 as WCHAR,
        'u' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'F' as i32 as WCHAR,
        'r' as i32 as WCHAR,
        'i' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'S' as i32 as WCHAR,
        'a' as i32 as WCHAR,
        't' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
];

static mut month: [[WCHAR; 4]; 12] = [
    [
        'J' as i32 as WCHAR,
        'a' as i32 as WCHAR,
        'n' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'F' as i32 as WCHAR,
        'e' as i32 as WCHAR,
        'b' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'M' as i32 as WCHAR,
        'a' as i32 as WCHAR,
        'r' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'A' as i32 as WCHAR,
        'p' as i32 as WCHAR,
        'r' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'M' as i32 as WCHAR,
        'a' as i32 as WCHAR,
        'y' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'J' as i32 as WCHAR,
        'u' as i32 as WCHAR,
        'n' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'J' as i32 as WCHAR,
        'u' as i32 as WCHAR,
        'l' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'A' as i32 as WCHAR,
        'u' as i32 as WCHAR,
        'g' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'S' as i32 as WCHAR,
        'e' as i32 as WCHAR,
        'p' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'O' as i32 as WCHAR,
        'c' as i32 as WCHAR,
        't' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'N' as i32 as WCHAR,
        'o' as i32 as WCHAR,
        'v' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
    [
        'D' as i32 as WCHAR,
        'e' as i32 as WCHAR,
        'c' as i32 as WCHAR,
        0 as ::core::ffi::c_int as WCHAR,
    ],
];

pub const DEFAULT_RESOLVE_TIMEOUT: u32 = 0;
pub const DEFAULT_CONNECT_TIMEOUT: u32 = 20000;
pub const DEFAULT_SEND_TIMEOUT: u32 = 30000;
pub const DEFAULT_RECEIVE_TIMEOUT: u32 = 30000;
pub const DEFAULT_RECEIVE_RESPONSE_TIMEOUT: u32 = !0u32;
pub const MAX_HOST_NAME_LENGTH: i32 = 256;
pub const INTERNET_MAX_URL_LENGTH: i32 = 2084;
pub const WINHTTP_HANDLE_TYPE_PROXY_RESOLVER: u32 = 4;

#[repr(C)]
pub struct connection_settings_header {
    pub magic: DWORD,
    pub unknown: DWORD,
    pub flags: DWORD,
}

#[repr(C)]
pub struct AUTO_PROXY_SCRIPT_BUFFER {
    pub dwStructSize: DWORD,
    pub lpszScriptBuffer: LPSTR,
    pub dwScriptBufferSize: DWORD,
}

pub const RESOLVER_IDLE: i32 = 0;
pub const RESOLVER_PENDING: i32 = 1;
pub const RESOLVER_DONE: i32 = 2;

#[repr(C)]
pub struct proxy_resolver {
    pub hdr: object_header,
    pub session: *mut session,
    pub cs: CRITICAL_SECTION,
    pub state: i32,
    pub error: DWORD,
    pub result: WINHTTP_PROXY_RESULT,
}

#[repr(C)]
pub struct resolve_work {
    pub resolver: *mut proxy_resolver,
    pub url: *mut WCHAR,
    pub options: WINHTTP_AUTOPROXY_OPTIONS,
    pub config_url: *mut WCHAR,
}
#[no_mangle]
pub unsafe extern "C" fn send_callback(hdr: *mut object_header, status: DWORD, info: LPVOID, buflen: DWORD) {
    if (*hdr).callback.is_some() && ((*hdr).notify_mask & status) != 0 {
        (*hdr).callback.unwrap_unchecked()(
            (*hdr).handle,
            (*hdr).context,
            status,
            info as LPVOID,
            buflen,
        );
    }
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpCheckPlatform() -> BOOL {
    // TRACE("\n");
    (TRUE as i32)
}
unsafe extern "C" fn session_destroy(hdr: *mut object_header) {
    let session: *mut session = hdr as *mut session;

    if !(*session).unload_event.is_null() {
        SetEvent((*session).unload_event);
    }
    destroy_cookies(session);

    (*(*session).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0 as DWORD_PTR;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*session).cs));
    heap_free((*session).agent as *mut core::ffi::c_void);
    heap_free((*session).proxy_server as *mut core::ffi::c_void);
    heap_free((*session).proxy_bypass as *mut core::ffi::c_void);
    heap_free((*session).proxy_username as *mut core::ffi::c_void);
    heap_free((*session).proxy_password as *mut core::ffi::c_void);
    heap_free(session as *mut core::ffi::c_void);
}
unsafe extern "C" fn session_query_option(hdr: *mut object_header, option: DWORD, buffer: *mut core::ffi::c_void, buflen: *mut DWORD) -> BOOL {
    let session = hdr as *mut session;
    match option {
        WINHTTP_OPTION_REDIRECT_POLICY => {
            if buffer.is_null() || *buflen < core::mem::size_of::<DWORD>() as DWORD {
                *buflen = core::mem::size_of::<DWORD>() as DWORD;
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                return (FALSE) as BOOL;
            }

            *(buffer as *mut DWORD) = (*hdr).redirect_policy;
            *buflen = core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RESOLVE_TIMEOUT => {
            *(buffer as *mut DWORD) = (*session).resolve_timeout as DWORD;
            *buflen = core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_CONNECT_TIMEOUT => {
            *(buffer as *mut DWORD) = (*session).connect_timeout as DWORD;
            *buflen = core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SEND_TIMEOUT => {
            *(buffer as *mut DWORD) = (*session).send_timeout as DWORD;
            *buflen = core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_TIMEOUT => {
            *(buffer as *mut DWORD) = (*session).receive_timeout as DWORD;
            *buflen = core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT => {
            *(buffer as *mut DWORD) = (*session).receive_response_timeout as DWORD;
            *buflen = core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        _ => {
            FIXME!(b"unimplemented option %u\n\0".as_ptr() as *const core::ffi::c_char, option);
            SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            return (FALSE) as BOOL;
        }
    }
}
unsafe extern "C" fn session_set_option(
    hdr: *mut object_header,
    option: DWORD,
    buffer: *mut ::core::ffi::c_void,
    buflen: DWORD,
) -> BOOL {
    let session: *mut session = hdr as *mut session;
    match option {
        WINHTTP_OPTION_PROXY => {
            let pi: *mut WINHTTP_PROXY_INFO = buffer as *mut WINHTTP_PROXY_INFO;
            FIXME!("%u %s %s\n", (*pi).dwAccessType, debugstr_w((*pi).lpszProxy as *const WCHAR), debugstr_w((*pi).lpszProxyBypass as *const WCHAR));
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_REDIRECT_POLICY => {
            let mut policy: DWORD = 0;
            if buflen as usize != ::core::mem::size_of::<DWORD>() as usize {
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                return (FALSE) as BOOL;
            }
            policy = *(buffer as *mut DWORD);
            TRACE!("0x%x\n", policy);
            (*hdr).redirect_policy = policy;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SECURE_PROTOCOLS => {
            if buflen as usize != ::core::mem::size_of::<DWORD>() as usize {
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                return (FALSE) as BOOL;
            }
            EnterCriticalSection(core::ptr::addr_of_mut!((*session).cs));
            (*session).secure_protocols = *(buffer as *mut DWORD);
            LeaveCriticalSection(core::ptr::addr_of_mut!((*session).cs));
            TRACE!("0x%x\n", (*session).secure_protocols);
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_DISABLE_FEATURE => {
            SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD);
            return (FALSE) as BOOL;
        }
        WINHTTP_OPTION_RESOLVE_TIMEOUT => {
            (*session).resolve_timeout = *(buffer as *mut DWORD) as ::core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_CONNECT_TIMEOUT => {
            (*session).connect_timeout = *(buffer as *mut DWORD) as ::core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SEND_TIMEOUT => {
            (*session).send_timeout = *(buffer as *mut DWORD) as ::core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_TIMEOUT => {
            (*session).receive_timeout = *(buffer as *mut DWORD) as ::core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT => {
            (*session).receive_response_timeout = *(buffer as *mut DWORD) as ::core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_CONFIGURE_PASSPORT_AUTH => {
            (*session).passport_flags = *(buffer as *mut DWORD);
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_UNLOAD_NOTIFY_EVENT => {
            TRACE!("WINHTTP_OPTION_UNLOAD_NOTIFY_EVENT: %p\n", *(buffer as *mut HANDLE));
            (*session).unload_event = *(buffer as *mut HANDLE);
            return TRUE as BOOL;
        }
        WINHTTP_OPTION_MAX_CONNS_PER_SERVER => {
            FIXME!("WINHTTP_OPTION_MAX_CONNS_PER_SERVER: %d\n", *(buffer as *mut DWORD));
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_MAX_CONNS_PER_1_0_SERVER => {
            FIXME!("WINHTTP_OPTION_MAX_CONNS_PER_1_0_SERVER: %d\n", *(buffer as *mut DWORD));
            return (TRUE) as BOOL;
        }
        _ => {
            FIXME!("unimplemented option %u\n", option);
            SetLastError(ERROR_WINHTTP_INVALID_OPTION as DWORD);
            return (FALSE) as BOOL;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpOpen(
    agent: LPCWSTR,
    access: DWORD,
    proxy: LPCWSTR,
    bypass: LPCWSTR,
    flags: DWORD,
) -> HINTERNET {
    let mut session: *mut session = core::ptr::null_mut();
    let mut handle: HINTERNET = core::ptr::null_mut();

    session = heap_alloc_zero((core::mem::size_of::<session>() as SIZE_T) as _) as *mut session;
    if session.is_null() {
        return core::ptr::null_mut();
    }

    (*session).hdr.type_ = WINHTTP_HANDLE_TYPE_SESSION;
    (*session).hdr.vtbl = &raw const session_vtbl;
    (*session).hdr.flags = flags;
    (*session).hdr.refs = 1;
    (*session).hdr.redirect_policy = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
    list_init(&raw mut (*session).hdr.children);
    (*session).resolve_timeout = (DEFAULT_RESOLVE_TIMEOUT as i32);
    (*session).connect_timeout = (DEFAULT_CONNECT_TIMEOUT as i32);
    (*session).send_timeout = (DEFAULT_SEND_TIMEOUT as i32);
    (*session).receive_timeout = (DEFAULT_RECEIVE_TIMEOUT as i32);
    (*session).receive_response_timeout = (DEFAULT_RECEIVE_RESPONSE_TIMEOUT) as i32;
    list_init(&raw mut (*session).cookie_cache);
    InitializeCriticalSection(&raw mut (*session).cs);
    (*(*session).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        b"dll/win32/winhttp/session.c: session.cs\0".as_ptr() as DWORD_PTR;

    'end: {
        if !agent.is_null() {
            (*session).agent = strdupW(agent);
            if (*session).agent.is_null() {
                break 'end;
            }
        }

        if access == WINHTTP_ACCESS_TYPE_DEFAULT_PROXY {
            let mut info: WINHTTP_PROXY_INFO = core::mem::zeroed();

            WinHttpGetDefaultProxyConfiguration(&raw mut info);
            (*session).access = info.dwAccessType;
            if !info.lpszProxy.is_null() {
                (*session).proxy_server = strdupW(info.lpszProxy as LPCWSTR);
                if (*session).proxy_server.is_null() {
                    GlobalFree(info.lpszProxy as HGLOBAL);
                    GlobalFree(info.lpszProxyBypass as HGLOBAL);
                    break 'end;
                }
            }
            if !info.lpszProxyBypass.is_null() {
                (*session).proxy_bypass = strdupW(info.lpszProxyBypass as LPCWSTR);
                if (*session).proxy_bypass.is_null() {
                    GlobalFree(info.lpszProxy as HGLOBAL);
                    GlobalFree(info.lpszProxyBypass as HGLOBAL);
                    break 'end;
                }
            }
        } else if access == WINHTTP_ACCESS_TYPE_NAMED_PROXY {
            (*session).access = access;
            if !proxy.is_null() {
                (*session).proxy_server = strdupW(proxy);
                if (*session).proxy_server.is_null() {
                    break 'end;
                }
            }
            if !bypass.is_null() {
                (*session).proxy_bypass = strdupW(bypass);
                if (*session).proxy_bypass.is_null() {
                    break 'end;
                }
            }
        }

        handle = alloc_handle(&raw mut (*session).hdr);
        if handle.is_null() {
            break 'end;
        }
        (*session).hdr.handle = handle;

        winsock_init();
    }

    release_object(&raw mut (*session).hdr);
    if !handle.is_null() {
        SetLastError(ERROR_SUCCESS);
    }
    return handle;
}
unsafe extern "C" fn connect_destroy(hdr: *mut object_header) {
    let connect: *mut connect = hdr as *mut connect;

    release_object(core::ptr::addr_of_mut!((*(*connect).session).hdr));

    heap_free((*connect).hostname as *mut core::ffi::c_void);
    heap_free((*connect).servername as *mut core::ffi::c_void);
    heap_free((*connect).username as *mut core::ffi::c_void);
    heap_free((*connect).password as *mut core::ffi::c_void);
    heap_free(connect as *mut core::ffi::c_void);
}
unsafe extern "C" fn connect_query_option(
    hdr: *mut object_header,
    option: DWORD,
    buffer: *mut ::core::ffi::c_void,
    buflen: *mut DWORD,
) -> BOOL {
    let connect: *mut connect = hdr as *mut connect;
    match option {
        WINHTTP_OPTION_PARENT_HANDLE => {
            if buffer.is_null() || (*buflen as usize) < ::core::mem::size_of::<HINTERNET>() {
                *buflen = ::core::mem::size_of::<HINTERNET>() as DWORD;
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                return (FALSE) as BOOL;
            }
            let fresh = *(buffer as *mut HINTERNET);
            let _ = fresh;
            *(buffer as *mut HINTERNET) = (*((*connect).session as *mut object_header)).handle;
            *buflen = ::core::mem::size_of::<HINTERNET>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RESOLVE_TIMEOUT => {
            *(buffer as *mut DWORD) = (*(*connect).session).resolve_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_CONNECT_TIMEOUT => {
            *(buffer as *mut DWORD) = (*(*connect).session).connect_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SEND_TIMEOUT => {
            *(buffer as *mut DWORD) = (*(*connect).session).send_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_TIMEOUT => {
            *(buffer as *mut DWORD) = (*(*connect).session).receive_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT => {
            *(buffer as *mut DWORD) = (*(*connect).session).receive_response_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        _ => {
            FIXME!("unimplemented option %u\n", option);
            SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            return (FALSE) as BOOL;
        }
    }
}
unsafe extern "C" fn domain_matches(server: LPCWSTR, domain: LPCWSTR) -> BOOL {
    static localW: [WCHAR; 8] = [0x003Cu16, 0x006C, 0x006F, 0x0063, 0x0061, 0x006C, 0x003E, 0x0000];
    let mut ret: BOOL = FALSE as BOOL;

    if strcmpiW(domain, localW.as_ptr()) == 0 && strchrW(server, '.' as WCHAR).is_null() {
        ret = TRUE as BOOL;
    } else if *domain == '*' as WCHAR {
        if *domain.offset(1 as isize) == '.' as WCHAR {
            let mut dot: LPCWSTR;

            dot = strchrW(server, '.' as WCHAR) as LPCWSTR;
            if !dot.is_null() {
                let len: i32 = strlenW(dot.offset(1 as isize)) as i32;

                if len > strlenW(domain.offset(2 as isize)) as i32 {
                    let mut ptr: LPCWSTR;

                    ptr = dot.offset(
                        (len as isize)
                            + (1 as isize)
                            - (strlenW(domain.offset(2 as isize)) as isize),
                    );
                    if strcmpiW(ptr, domain.offset(2 as isize)) == 0 {
                        ret = (*ptr.offset(-(1 as isize)) == '.' as WCHAR) as BOOL;
                    }
                } else {
                    ret = (strcmpiW(
                        dot.offset(1 as isize),
                        domain.offset(2 as isize),
                    ) == 0) as BOOL;
                }
            }
        }
    } else {
        ret = (strcmpiW(server, domain) == 0) as BOOL;
    }
    ret
}
unsafe extern "C" fn should_bypass_proxy(session: *mut session, server: LPCWSTR) -> BOOL {
    let mut ptr: LPCWSTR;
    let mut ret: BOOL = (FALSE) as BOOL;

    if (*session).proxy_bypass.is_null() {
        return (FALSE) as BOOL;
    }
    ptr = (*session).proxy_bypass as LPCWSTR;
    loop {
        let tmp: LPCWSTR = ptr;

        ptr = strchrW(ptr, ';' as WCHAR);
        if ptr.is_null() {
            ptr = strchrW(tmp, ' ' as WCHAR);
        }
        if !ptr.is_null() {
            if (ptr.offset_from(tmp) as isize) < (MAX_HOST_NAME_LENGTH as isize) {
                let mut domain: [WCHAR; (MAX_HOST_NAME_LENGTH) as usize] = [0 as WCHAR; (MAX_HOST_NAME_LENGTH) as usize];

                memcpy(
                    domain.as_mut_ptr() as *mut ::core::ffi::c_void,
                    tmp as *const ::core::ffi::c_void,
                    (ptr.offset_from(tmp) as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
                );
                domain[ptr.offset_from(tmp) as usize] = 0;
                ret = domain_matches(server, domain.as_ptr() as LPCWSTR);
            }
            ptr = ptr.offset(1 as isize);
        } else if *tmp != 0 {
            ret = domain_matches(server, tmp);
        }
        if !(!ptr.is_null() && ret == 0) {
            break;
        }
    }
    ret
}
#[no_mangle]
pub unsafe extern "C" fn set_server_for_hostname(connect: *mut connect, server: *const WCHAR, port: INTERNET_PORT) -> BOOL {
    let session: *mut session = (*connect).session;
    let mut ret: BOOL = (TRUE) as BOOL;
    'end: {
        if !(*session).proxy_server.is_null() && should_bypass_proxy(session, server) == 0 {
            let mut colon: LPCWSTR;
            colon = strchrW((*session).proxy_server, ':' as WCHAR);
            if !colon.is_null() {
                if (*connect).servername.is_null()
                    || strncmpiW(
                        (*connect).servername,
                        (*session).proxy_server,
                        (colon.offset_from((*session).proxy_server) - 1) as usize,
                    ) != 0
                {
                    heap_free((*connect).servername as *mut core::ffi::c_void);
                    (*connect).resolved = (FALSE as i32);
                    (*connect).servername = heap_alloc(
                        ((colon.offset_from((*session).proxy_server) + 1) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>()),
                    ) as *mut WCHAR;
                    if (*connect).servername.is_null() {
                        ret = (FALSE) as BOOL;
                        break 'end;
                    }
                    memcpy(
                        (*connect).servername as *mut core::ffi::c_void,
                        (*session).proxy_server as *const core::ffi::c_void,
                        (colon.offset_from((*session).proxy_server) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                    *(*connect)
                        .servername
                        .offset(colon.offset_from((*session).proxy_server)) = 0;
                    if *colon.offset(1 as isize) != 0 {
                        (*connect).serverport =
                            atoiW(colon.offset(1 as isize)) as INTERNET_PORT;
                    } else {
                        (*connect).serverport = (INTERNET_DEFAULT_PORT as u16);
                    }
                }
            } else if (*connect).servername.is_null()
                || strcmpiW((*connect).servername, (*session).proxy_server) != 0
            {
                heap_free((*connect).servername as *mut core::ffi::c_void);
                (*connect).resolved = (FALSE as i32);
                (*connect).servername = strdupW((*session).proxy_server);
                if (*connect).servername.is_null() {
                    ret = (FALSE) as BOOL;
                    break 'end;
                }
                (*connect).serverport = (INTERNET_DEFAULT_PORT as u16);
            }
        } else if !server.is_null() {
            heap_free((*connect).servername as *mut core::ffi::c_void);
            (*connect).resolved = (FALSE as i32);
            (*connect).servername = strdupW(server);
            if (*connect).servername.is_null() {
                ret = (FALSE) as BOOL;
                break 'end;
            }
            (*connect).serverport = port;
        }
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpConnect(
    hsession: HINTERNET,
    server: LPCWSTR,
    port: INTERNET_PORT,
    reserved: DWORD,
) -> HINTERNET {
    let mut connect: *mut connect = core::ptr::null_mut();
    let mut session: *mut session = core::ptr::null_mut();
    let mut hconnect: HINTERNET = core::ptr::null_mut();
    if server.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return core::ptr::null_mut();
    }
    session = grab_object(hsession) as *mut session;
    if session.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return core::ptr::null_mut();
    }
    if (*session).hdr.type_ != WINHTTP_HANDLE_TYPE_SESSION {
        release_object(&raw mut (*session).hdr);
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE);
        return core::ptr::null_mut();
    }
    connect = heap_alloc_zero((core::mem::size_of::<connect>() as SIZE_T) as _) as *mut connect;
    if connect.is_null() {
        release_object(&raw mut (*session).hdr);
        return core::ptr::null_mut();
    }
    (*connect).hdr.type_ = WINHTTP_HANDLE_TYPE_CONNECT;
    (*connect).hdr.vtbl = &raw const connect_vtbl;
    (*connect).hdr.refs = 1;
    (*connect).hdr.flags = (*session).hdr.flags;
    (*connect).hdr.callback = (*session).hdr.callback;
    (*connect).hdr.notify_mask = (*session).hdr.notify_mask;
    (*connect).hdr.context = (*session).hdr.context;
    (*connect).hdr.redirect_policy = (*session).hdr.redirect_policy;
    list_init(&raw mut (*connect).hdr.children);

    addref_object(&raw mut (*session).hdr);
    (*connect).session = session;
    list_add_head(
        &raw mut (*session).hdr.children,
        &raw mut (*connect).hdr.entry,
    );

    'end: {
        (*connect).hostname = strdupW(server);
        if (*connect).hostname.is_null() {
            break 'end;
        }
        (*connect).hostport = port;
        if set_server_for_hostname(connect, server, port) == 0 {
            break 'end;
        }

        hconnect = alloc_handle(&raw mut (*connect).hdr);
        if hconnect.is_null() {
            break 'end;
        }
        (*connect).hdr.handle = hconnect;

        send_callback(
            &raw mut (*session).hdr,
            WINHTTP_CALLBACK_STATUS_HANDLE_CREATED,
            &raw mut hconnect as *mut core::ffi::c_void,
            core::mem::size_of::<HINTERNET>() as DWORD,
        );
    }

    release_object(&raw mut (*connect).hdr);
    release_object(&raw mut (*session).hdr);
    if !hconnect.is_null() {
        SetLastError(ERROR_SUCCESS);
    }
    return hconnect;
}
unsafe extern "C" fn request_destroy(hdr: *mut object_header) {
    let request: *mut request = hdr as *mut request;
    let mut i: core::ffi::c_uint = 0;
    let mut j: core::ffi::c_uint = 0;

    if !(*request).task_thread.is_null() {
        let thread: HANDLE = (*request).task_thread;
        (*request).task_thread = core::ptr::null_mut();
        SetEvent((*request).task_cancel);
        CloseHandle(thread);
        return;
    }
    release_object(&raw mut (*(*request).connect).hdr);

    if (*request).cred_handle_initialized != 0 {
        FreeCredentialsHandle(&raw mut (*request).cred_handle);
    }
    CertFreeCertificateContext((*request).server_cert as PCCERT_CONTEXT);
    CertFreeCertificateContext((*request).client_cert as PCCERT_CONTEXT);

    destroy_authinfo((*request).authinfo);
    destroy_authinfo((*request).proxy_authinfo);

    heap_free((*request).verb as *mut core::ffi::c_void);
    heap_free((*request).path as *mut core::ffi::c_void);
    heap_free((*request).version as *mut core::ffi::c_void);
    heap_free((*request).raw_headers as *mut core::ffi::c_void);
    heap_free((*request).status_text as *mut core::ffi::c_void);
    i = 0;
    while (i as DWORD) < (*request).num_headers {
        heap_free((*(*request).headers.offset(i as isize)).field as *mut core::ffi::c_void);
        heap_free((*(*request).headers.offset(i as isize)).value as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    heap_free((*request).headers as *mut core::ffi::c_void);
    i = 0;
    while i < TARGET_MAX as core::ffi::c_uint {
        j = 0;
        while j < SCHEME_MAX as core::ffi::c_uint {
            heap_free((*request).creds[i as usize][j as usize].username as *mut core::ffi::c_void);
            heap_free((*request).creds[i as usize][j as usize].password as *mut core::ffi::c_void);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    heap_free(request as *mut core::ffi::c_void);
}
unsafe extern "C" fn str_to_buffer(buffer: *mut WCHAR, str: *const WCHAR, buflen: LPDWORD) {
    let mut len: ::core::ffi::c_int = 0;
    if !str.is_null() {
        len = strlenW(str) as ::core::ffi::c_int;
    }
    if !buffer.is_null() && *buflen > len as DWORD {
        if !str.is_null() {
            memcpy(
                buffer as *mut ::core::ffi::c_void,
                str as *const ::core::ffi::c_void,
                (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
            );
        }
        *buffer.offset(len as isize) = 0;
    }
    *buflen = (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()) as DWORD;
}
unsafe extern "C" fn blob_to_str(encoding: DWORD, blob: *mut CERT_NAME_BLOB) -> *mut WCHAR {
    let mut ret: *mut WCHAR;
    let mut size: DWORD;
    let format: DWORD = CERT_SIMPLE_NAME_STR | CERT_NAME_STR_CRLF_FLAG;

    size = CertNameToStrW(encoding, blob, format, core::ptr::null_mut(), 0);
    ret = LocalAlloc(0, (size as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as *mut WCHAR;
    if !ret.is_null() {
        CertNameToStrW(encoding, blob, format, ret, size);
    }

    ret
}
unsafe extern "C" fn copy_sockaddr(addr: *const sockaddr, addr_storage: *mut SOCKADDR_STORAGE) -> BOOL {
    match ((*addr).sa_family as ::core::ffi::c_int) as u32 {
        AF_INET => {
            let addr_in: *mut sockaddr_in = addr_storage as *mut sockaddr_in;

            memcpy(
                addr_in as *mut ::core::ffi::c_void,
                addr as *const ::core::ffi::c_void,
                ::core::mem::size_of::<sockaddr_in>() as size_t,
            );
            memset(
                addr_in.add(1) as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<SOCKADDR_STORAGE>() - ::core::mem::size_of::<sockaddr_in>(),
            );
            return (TRUE) as BOOL;
        }
        AF_INET6 => {
            let addr_in6: *mut sockaddr_in6 = addr_storage as *mut sockaddr_in6;

            memcpy(
                addr_in6 as *mut ::core::ffi::c_void,
                addr as *const ::core::ffi::c_void,
                ::core::mem::size_of::<sockaddr_in6>() as size_t,
            );
            memset(
                addr_in6.add(1) as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<SOCKADDR_STORAGE>() - ::core::mem::size_of::<sockaddr_in6>(),
            );
            return (TRUE) as BOOL;
        }
        _ => {
            ERR!(
                b"unhandled family %u\n\0".as_ptr() as PCHAR,
                (*addr).sa_family as u32,
            );
            return (FALSE) as BOOL;
        }
    }
}
unsafe extern "C" fn request_query_option(
    hdr: *mut object_header,
    option: DWORD,
    buffer: *mut ::core::ffi::c_void,
    buflen: *mut DWORD,
) -> BOOL {
    let request: *mut request = hdr as *mut request;
    match option {
        WINHTTP_OPTION_SECURITY_FLAGS => {
            let mut flags: DWORD = 0;
            let mut bits: ::core::ffi::c_int = 0;
            if buffer.is_null() || (*buflen as usize) < ::core::mem::size_of::<DWORD>() as usize {
                *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
                SetLastError(ERROR_INSUFFICIENT_BUFFER);
                return (FALSE) as BOOL;
            }
            flags = (*request).security_flags;
            if !(*request).netconn.is_null() {
                bits = netconn_get_cipher_strength((*request).netconn);
                if bits >= 128 {
                    flags |= SECURITY_FLAG_STRENGTH_STRONG as DWORD;
                } else if bits >= 56 {
                    flags |= SECURITY_FLAG_STRENGTH_MEDIUM as DWORD;
                } else {
                    flags |= SECURITY_FLAG_STRENGTH_WEAK as DWORD;
                }
            }
            *(buffer as *mut DWORD) = flags;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SERVER_CERT_CONTEXT => {
            let mut cert: *const CERT_CONTEXT = ::core::ptr::null::<CERT_CONTEXT>();
            if buffer.is_null()
                || (*buflen as usize) < ::core::mem::size_of::<*const CERT_CONTEXT>() as usize
            {
                *buflen = ::core::mem::size_of::<*const CERT_CONTEXT>() as DWORD;
                SetLastError(ERROR_INSUFFICIENT_BUFFER);
                return (FALSE) as BOOL;
            }
            cert = CertDuplicateCertificateContext((*request).server_cert as PCCERT_CONTEXT)
                as *const CERT_CONTEXT;
            if cert.is_null() {
                return (FALSE) as BOOL;
            }
            *(buffer as *mut *mut CERT_CONTEXT) = cert as *mut CERT_CONTEXT;
            *buflen = ::core::mem::size_of::<*const CERT_CONTEXT>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SECURITY_CERTIFICATE_STRUCT => {
            let cert_0: *const CERT_CONTEXT = (*request).server_cert;
            let mut oidInfo: *const CRYPT_OID_INFO = ::core::ptr::null::<CRYPT_OID_INFO>();
            let ci: *mut WINHTTP_CERTIFICATE_INFO = buffer as *mut WINHTTP_CERTIFICATE_INFO;
            FIXME!("partial stub\n");
            if buffer.is_null()
                || (*buflen as usize) < ::core::mem::size_of::<WINHTTP_CERTIFICATE_INFO>() as usize
            {
                *buflen = ::core::mem::size_of::<WINHTTP_CERTIFICATE_INFO>() as DWORD;
                SetLastError(ERROR_INSUFFICIENT_BUFFER);
                return (FALSE) as BOOL;
            }
            if cert_0.is_null() {
                return (FALSE) as BOOL;
            }
            (*ci).ftExpiry = (*(*cert_0).pCertInfo).NotAfter;
            (*ci).ftStart = (*(*cert_0).pCertInfo).NotBefore;
            (*ci).lpszSubjectInfo = blob_to_str(
                (*cert_0).dwCertEncodingType,
                &raw mut (*(*cert_0).pCertInfo).Subject,
            ) as LPWSTR;
            (*ci).lpszIssuerInfo = blob_to_str(
                (*cert_0).dwCertEncodingType,
                &raw mut (*(*cert_0).pCertInfo).Issuer,
            ) as LPWSTR;
            (*ci).lpszProtocolName = ::core::ptr::null_mut::<WCHAR>();
            oidInfo = CryptFindOIDInfo(
                CRYPT_OID_INFO_OID_KEY as DWORD,
                (*(*cert_0).pCertInfo).SignatureAlgorithm.pszObjId as *mut ::core::ffi::c_void,
                0 as DWORD,
            ) as *const CRYPT_OID_INFO;
            if !oidInfo.is_null() {
                (*ci).lpszSignatureAlgName = (*oidInfo).pwszName as LPWSTR;
            } else {
                (*ci).lpszSignatureAlgName = ::core::ptr::null_mut::<WCHAR>();
            }
            (*ci).lpszEncryptionAlgName = ::core::ptr::null_mut::<WCHAR>();
            (*ci).dwKeySize = (if !(*request).netconn.is_null() {
                netconn_get_cipher_strength((*request).netconn)
            } else {
                0
            }) as DWORD;
            *buflen = ::core::mem::size_of::<WINHTTP_CERTIFICATE_INFO>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SECURITY_KEY_BITNESS => {
            if buffer.is_null() || (*buflen as usize) < ::core::mem::size_of::<DWORD>() as usize {
                *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
                SetLastError(ERROR_INSUFFICIENT_BUFFER);
                return (FALSE) as BOOL;
            }
            *(buffer as *mut DWORD) = (if !(*request).netconn.is_null() {
                netconn_get_cipher_strength((*request).netconn)
            } else {
                0
            }) as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_CONNECTION_INFO => {
            let info: *mut WINHTTP_CONNECTION_INFO = buffer as *mut WINHTTP_CONNECTION_INFO;
            let mut local: sockaddr = sockaddr {
                sa_family: 0,
                sa_data: [0; 14],
            };
            let mut len: socklen_t = ::core::mem::size_of::<sockaddr>() as socklen_t;
            let remote: *const sockaddr =
                &raw mut (*(*request).connect).sockaddr as *const sockaddr;
            if buffer.is_null()
                || (*buflen as usize) < ::core::mem::size_of::<WINHTTP_CONNECTION_INFO>() as usize
            {
                *buflen = ::core::mem::size_of::<WINHTTP_CONNECTION_INFO>() as DWORD;
                SetLastError(ERROR_INSUFFICIENT_BUFFER);
                return (FALSE) as BOOL;
            }
            if (*request).netconn.is_null() {
                SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_STATE);
                return (FALSE) as BOOL;
            }
            if getsockname(
                (*(*request).netconn).socket as SOCKET,
                &raw mut local,
                &raw mut len,
            ) != 0
            {
                return FALSE as BOOL;
            }
            if copy_sockaddr(&raw mut local, &raw mut (*info).LocalAddress) == 0 {
                return (FALSE) as BOOL;
            }
            if copy_sockaddr(remote, &raw mut (*info).RemoteAddress) == 0 {
                return (FALSE) as BOOL;
            }
            (*info).cbSize = ::core::mem::size_of::<WINHTTP_CONNECTION_INFO>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RESOLVE_TIMEOUT => {
            *(buffer as *mut DWORD) = (*request).resolve_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_CONNECT_TIMEOUT => {
            *(buffer as *mut DWORD) = (*request).connect_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SEND_TIMEOUT => {
            *(buffer as *mut DWORD) = (*request).send_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_TIMEOUT => {
            *(buffer as *mut DWORD) = (*request).receive_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return TRUE as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT => {
            *(buffer as *mut DWORD) = (*request).receive_response_timeout as DWORD;
            *buflen = ::core::mem::size_of::<DWORD>() as DWORD;
            return TRUE as BOOL;
        }
        WINHTTP_OPTION_USERNAME => {
            str_to_buffer(
                buffer as *mut WCHAR,
                (*(*request).connect).username,
                buflen as LPDWORD,
            );
            return TRUE as BOOL;
        }
        WINHTTP_OPTION_PASSWORD => {
            str_to_buffer(
                buffer as *mut WCHAR,
                (*(*request).connect).password,
                buflen as LPDWORD,
            );
            return TRUE as BOOL;
        }
        WINHTTP_OPTION_PROXY_USERNAME => {
            str_to_buffer(
                buffer as *mut WCHAR,
                (*(*(*request).connect).session).proxy_username,
                buflen as LPDWORD,
            );
            return TRUE as BOOL;
        }
        WINHTTP_OPTION_PROXY_PASSWORD => {
            str_to_buffer(
                buffer as *mut WCHAR,
                (*(*(*request).connect).session).proxy_password,
                buflen as LPDWORD,
            );
            return TRUE as BOOL;
        }
        _ => {
            FIXME!("unimplemented option %u\n", option);
            SetLastError(ERROR_INVALID_PARAMETER);
            return FALSE as BOOL;
        }
    }
}
unsafe extern "C" fn buffer_to_str(buffer: *mut WCHAR, buflen: DWORD) -> *mut WCHAR {
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    ret = heap_alloc(
        ((buflen.wrapping_add(1 as DWORD) as SIZE_T)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as *mut WCHAR;
    if !ret.is_null() {
        memcpy(
            ret as *mut core::ffi::c_void,
            buffer as *const core::ffi::c_void,
            (buflen as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T) as usize,
        );
        *ret.offset(buflen as isize) = 0 as WCHAR;
        return ret;
    }
    SetLastError(ERROR_OUTOFMEMORY as DWORD);
    core::ptr::null_mut()
}
unsafe extern "C" fn request_set_option(hdr: *mut object_header, option: DWORD, buffer: *mut core::ffi::c_void, buflen: DWORD) -> BOOL {
    let request: *mut request = hdr as *mut request;
    match option {
        WINHTTP_OPTION_PROXY => {
            let _pi: *mut WINHTTP_PROXY_INFO = buffer as *mut WINHTTP_PROXY_INFO;
            FIXME!(b"%u %s %s\n\0".as_ptr() as PCHAR, (*_pi).dwAccessType as c_int, debugstr_w((*_pi).lpszProxy as *const WCHAR), debugstr_w((*_pi).lpszProxyBypass as *const WCHAR));
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_DISABLE_FEATURE => {
            let mut disable: DWORD = 0;
            if buflen as usize != core::mem::size_of::<DWORD>() {
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                return (FALSE) as BOOL;
            }
            disable = *(buffer as *mut DWORD);
            TRACE!(b"0x%x\n\0".as_ptr() as PCHAR, disable as c_int);
            (*hdr).disable_flags |= disable;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_AUTOLOGON_POLICY => {
            let mut policy: DWORD = 0;
            if buflen as usize != core::mem::size_of::<DWORD>() {
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                return (FALSE) as BOOL;
            }
            policy = *(buffer as *mut DWORD);
            TRACE!(b"0x%x\n\0".as_ptr() as PCHAR, policy as c_int);
            (*hdr).logon_policy = policy;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_REDIRECT_POLICY => {
            let mut policy_0: DWORD = 0;
            if buflen as usize != core::mem::size_of::<DWORD>() {
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                return (FALSE) as BOOL;
            }
            policy_0 = *(buffer as *mut DWORD);
            TRACE!(b"0x%x\n\0".as_ptr() as PCHAR, policy_0 as c_int);
            (*hdr).redirect_policy = policy_0;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SECURITY_FLAGS => {
            let mut flags: DWORD = 0;
            let accepted: DWORD = (SECURITY_FLAG_IGNORE_CERT_CN_INVALID
                | SECURITY_FLAG_IGNORE_CERT_DATE_INVALID
                | SECURITY_FLAG_IGNORE_UNKNOWN_CA
                | SECURITY_FLAG_IGNORE_CERT_WRONG_USAGE) as DWORD;
            if (buflen as usize) < core::mem::size_of::<DWORD>() {
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                return (FALSE) as BOOL;
            }
            flags = *(buffer as *mut DWORD);
            TRACE!(b"0x%x\n\0".as_ptr() as PCHAR, flags as c_int);
            if flags != 0 && flags & !accepted != 0 {
                SetLastError(ERROR_INVALID_PARAMETER as DWORD);
                return (FALSE) as BOOL;
            }
            (*request).security_flags = flags;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RESOLVE_TIMEOUT => {
            (*request).resolve_timeout = *(buffer as *mut DWORD) as core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_CONNECT_TIMEOUT => {
            (*request).connect_timeout = *(buffer as *mut DWORD) as core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_SEND_TIMEOUT => {
            (*request).send_timeout = *(buffer as *mut DWORD) as core::ffi::c_int;
            return TRUE as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_TIMEOUT => {
            (*request).receive_timeout = *(buffer as *mut DWORD) as core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT => {
            (*request).receive_response_timeout = *(buffer as *mut DWORD) as core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_USERNAME => {
            let connect: *mut connect = (*request).connect;
            heap_free((*connect).username as *mut core::ffi::c_void);
            (*connect).username = buffer_to_str(buffer as *mut WCHAR, buflen);
            if (*connect).username.is_null() {
                return (FALSE) as BOOL;
            }
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_PASSWORD => {
            let connect: *mut connect = (*request).connect;
            heap_free((*connect).password as *mut core::ffi::c_void);
            (*connect).password = buffer_to_str(buffer as *mut WCHAR, buflen);
            if (*connect).password.is_null() {
                return (FALSE) as BOOL;
            }
            return (TRUE) as BOOL;
        }
        WINHTTP_OPTION_PROXY_USERNAME => {
            let session: *mut session = (*(*request).connect).session;
            heap_free((*session).proxy_username as *mut core::ffi::c_void);
            (*session).proxy_username = buffer_to_str(buffer as *mut WCHAR, buflen);
            if (*session).proxy_username.is_null() {
                return FALSE as BOOL;
            }
            return TRUE as BOOL;
        }
        WINHTTP_OPTION_PROXY_PASSWORD => {
            let session: *mut session = (*(*request).connect).session;
            heap_free((*session).proxy_password as *mut core::ffi::c_void);
            (*session).proxy_password = buffer_to_str(buffer as *mut WCHAR, buflen);
            if (*session).proxy_password.is_null() {
                return FALSE as BOOL;
            }
            return TRUE as BOOL;
        }
        WINHTTP_OPTION_CLIENT_CERT_CONTEXT => {
            let mut cert: *const CERT_CONTEXT = core::ptr::null::<CERT_CONTEXT>();
            if (*hdr).flags & WINHTTP_FLAG_SECURE as DWORD == 0 {
                SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_STATE as DWORD);
                return FALSE as BOOL;
            }
            if buffer.is_null() {
                CertFreeCertificateContext((*request).client_cert as PCCERT_CONTEXT);
                (*request).client_cert = core::ptr::null::<CERT_CONTEXT>();
            } else if buflen as usize >= core::mem::size_of::<*const CERT_CONTEXT>() {
                cert = CertDuplicateCertificateContext(buffer as PCCERT_CONTEXT) as *const CERT_CONTEXT;
                if cert.is_null() {
                    return FALSE as BOOL;
                }
                CertFreeCertificateContext((*request).client_cert as PCCERT_CONTEXT);
                (*request).client_cert = cert;
            } else {
                SetLastError(ERROR_INVALID_PARAMETER as DWORD);
                return FALSE as BOOL;
            }

            if (*request).cred_handle_initialized != 0 {
                FreeCredentialsHandle(&raw mut (*request).cred_handle);
                (*request).cred_handle_initialized = (FALSE as i32);
            }

            return TRUE as BOOL;
        }
        WINHTTP_OPTION_ENABLE_FEATURE => {
            if buflen as usize == core::mem::size_of::<DWORD>()
                && *(buffer as *mut DWORD) == WINHTTP_ENABLE_SSL_REVOCATION as DWORD
            {
                (*request).check_revocation = (TRUE as i32);
                SetLastError(NO_ERROR as DWORD);
                return TRUE as BOOL;
            } else {
                SetLastError(ERROR_INVALID_PARAMETER as DWORD);
                return FALSE as BOOL;
            }
        }
        WINHTTP_OPTION_CONNECT_RETRIES => {
            FIXME!(b"WINHTTP_OPTION_CONNECT_RETRIES\n\0".as_ptr() as PCHAR);
            return TRUE as BOOL;
        }
        _ => {
            FIXME!(b"unimplemented option %u\n\0".as_ptr() as PCHAR, option as c_int);
            SetLastError(ERROR_WINHTTP_INVALID_OPTION as DWORD);
            return FALSE as BOOL;
        }
    }
}
unsafe extern "C" fn add_accept_types_header(request: *mut request, mut types: *mut *const WCHAR) -> BOOL {
    static acceptW: [u16; 7] = [0x0041u16, 0x0063, 0x0063, 0x0065, 0x0070, 0x0074, 0x0000];
    static flags: DWORD = WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_COALESCE_WITH_COMMA;

    if types.is_null() {
        return (TRUE) as BOOL;
    }
    while !(*types).is_null() {
        if process_header(request, acceptW.as_ptr(), *types, flags, (TRUE) as BOOL) == 0 {
            return (FALSE) as BOOL;
        }
        types = types.offset(1);
    }
    (TRUE as i32)
}
unsafe extern "C" fn get_request_path(object: *const WCHAR) -> *mut WCHAR {
    let mut len: i32 = if !object.is_null() {
        strlenW(object) as i32
    } else {
        0 as i32
    };
    let mut p: *mut WCHAR;
    let mut ret: *mut WCHAR;

    if object.is_null() || *object.offset(0 as isize) != '/' as WCHAR {
        len += 1;
    }
    ret = heap_alloc((((len + 1 as i32) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as *mut WCHAR;
    p = ret;
    if p.is_null() {
        return core::ptr::null_mut();
    }
    if object.is_null() || *object.offset(0 as isize) != '/' as WCHAR {
        *p = '/' as WCHAR;
        p = p.offset(1);
    }
    if !object.is_null() {
        strcpyW(p, object);
    }
    *ret.offset(len as isize) = 0 as WCHAR;
    ret
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpOpenRequest(hconnect: HINTERNET, verb: LPCWSTR, object: LPCWSTR, version: LPCWSTR, referrer: LPCWSTR, types: *mut LPCWSTR, flags: DWORD) -> HINTERNET {
    let mut request: *mut request = core::ptr::null_mut();
    let mut connect: *mut connect = core::ptr::null_mut();
    let mut hrequest: HINTERNET = core::ptr::null_mut();
    let mut verb = verb;
    let mut version = version;

    if !types.is_null() && TRACE_ON!(__wine_dbch_winhttp) != 0 {
        let mut iter: *const LPCWSTR = types;
        while !(*iter).is_null() {
            TRACE!(b"    %s\n\0".as_ptr() as PCHAR, debugstr_w(*iter));
            iter = iter.add(1);
        }
    }

    connect = grab_object(hconnect) as *mut connect;
    if connect.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return core::ptr::null_mut();
    }
    if (*connect).hdr.type_ != WINHTTP_HANDLE_TYPE_CONNECT {
        release_object(&raw mut (*connect).hdr);
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE);
        return core::ptr::null_mut();
    }
    request = heap_alloc_zero((core::mem::size_of::<request>() as SIZE_T) as _) as *mut request;
    if request.is_null() {
        release_object(&raw mut (*connect).hdr);
        return core::ptr::null_mut();
    }
    (*request).hdr.type_ = WINHTTP_HANDLE_TYPE_REQUEST;
    (*request).hdr.vtbl = &raw const request_vtbl;
    (*request).hdr.refs = 1;
    (*request).hdr.flags = flags;
    (*request).hdr.callback = (*connect).hdr.callback;
    (*request).hdr.notify_mask = (*connect).hdr.notify_mask;
    (*request).hdr.context = (*connect).hdr.context;
    (*request).hdr.redirect_policy = (*connect).hdr.redirect_policy;
    list_init(&raw mut (*request).hdr.children);
    list_init(&raw mut (*request).task_queue);

    addref_object(&raw mut (*connect).hdr);
    (*request).connect = connect;
    list_add_head(&raw mut (*connect).hdr.children, &raw mut (*request).hdr.entry);

    (*request).resolve_timeout = (*(*connect).session).resolve_timeout;
    (*request).connect_timeout = (*(*connect).session).connect_timeout;
    (*request).send_timeout = (*(*connect).session).send_timeout;
    (*request).receive_timeout = (*(*connect).session).receive_timeout;
    (*request).receive_response_timeout = (*(*connect).session).receive_response_timeout;

    if verb.is_null() || *verb.offset(0 as isize) == 0 {
        verb = &raw const getW as *const WCHAR as LPCWSTR;
    }

    'end: {
        (*request).verb = strdupW(verb as *const WCHAR);
        if (*request).verb.is_null() {
            break 'end;
        }
        (*request).path = get_request_path(object as *const WCHAR);
        if (*request).path.is_null() {
            break 'end;
        }

        if version.is_null() || *version.offset(0 as isize) == 0 {
            version = &raw const http1_1 as *const WCHAR as LPCWSTR;
        }
        (*request).version = strdupW(version as *const WCHAR);
        if (*request).version.is_null() {
            break 'end;
        }
        if add_accept_types_header(request, types) == 0 {
            break 'end;
        }

        hrequest = alloc_handle(&raw mut (*request).hdr);
        if hrequest.is_null() {
            break 'end;
        }
        (*request).hdr.handle = hrequest;

        send_callback(
            &raw mut (*request).hdr,
            WINHTTP_CALLBACK_STATUS_HANDLE_CREATED,
            &raw mut hrequest as *mut core::ffi::c_void,
            core::mem::size_of::<HINTERNET>() as DWORD,
        );
    }

    release_object(&raw mut (*request).hdr);
    release_object(&raw mut (*connect).hdr);
    if !hrequest.is_null() {
        SetLastError(ERROR_SUCCESS);
    }
    return hrequest;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpCloseHandle(handle: HINTERNET) -> BOOL {
    let mut hdr: *mut object_header;

    if {
        hdr = grab_object(handle);
        hdr.is_null()
    } {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }
    release_object(hdr);
    free_handle(handle);
    SetLastError(ERROR_SUCCESS as DWORD);
    return (TRUE) as BOOL;
}
unsafe extern "C" fn query_option(
    hdr: *mut object_header,
    option: DWORD,
    buffer: *mut core::ffi::c_void,
    buflen: *mut DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    if buflen.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    match option {
        WINHTTP_OPTION_CONTEXT_VALUE => {
            if buffer.is_null() || (*buflen as usize) < core::mem::size_of::<DWORD_PTR>() {
                *buflen = core::mem::size_of::<DWORD_PTR>() as DWORD;
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                return (FALSE) as BOOL;
            }
            *(buffer as *mut DWORD_PTR) = (*hdr).context;
            *buflen = core::mem::size_of::<DWORD_PTR>() as DWORD;
            return (TRUE) as BOOL;
        }
        _ => {
            if (*(*hdr).vtbl).query_option.is_some() {
                ret = (*(*hdr).vtbl)
                    .query_option
                    .unwrap_unchecked()(
                    hdr, option, buffer, buflen
                );
            } else {
                FIXME!("unimplemented option %u\n", option);
                SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD);
                return (FALSE) as BOOL;
            }
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpQueryOption(
    handle: HINTERNET,
    option: DWORD,
    buffer: LPVOID,
    buflen: LPDWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hdr: *mut object_header;

    hdr = grab_object(handle);
    if hdr.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }

    ret = query_option(hdr, option, buffer, buflen);

    release_object(hdr);
    if ret != 0 {
        SetLastError(ERROR_SUCCESS);
    }
    return ret;
}
unsafe extern "C" fn set_option(hdr: *mut object_header, option: DWORD, buffer: *mut core::ffi::c_void, buflen: DWORD) -> BOOL {
    let mut ret: BOOL = (TRUE) as BOOL;

    if buffer.is_null() && buflen != 0 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    match option {
        WINHTTP_OPTION_CONTEXT_VALUE => {
            if buflen as usize != core::mem::size_of::<DWORD_PTR>() {
                SetLastError(ERROR_INSUFFICIENT_BUFFER);
                return (FALSE) as BOOL;
            }

            (*hdr).context = *(buffer as *mut DWORD_PTR);
            return (TRUE) as BOOL;
        }
        _ => {
            if let Some(f) = (*(*hdr).vtbl).set_option {
                ret = f(hdr, option, buffer, buflen);
            } else {
                FIXME!(b"unimplemented option %u\n\0".as_ptr() as PCHAR, option as c_int);
                SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE);
                return (FALSE) as BOOL;
            }
        }
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpSetOption(handle: HINTERNET, option: DWORD, buffer: LPVOID, buflen: DWORD) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hdr: *mut object_header = core::ptr::null_mut();

    hdr = grab_object(handle);
    if hdr.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }

    ret = set_option(hdr, option, buffer, buflen);

    release_object(hdr);
    if ret != 0 {
        SetLastError(ERROR_SUCCESS);
    }
    return ret;
}
unsafe extern "C" fn get_computer_name(format: COMPUTER_NAME_FORMAT) -> LPSTR {
    let mut ret: LPSTR;
    let mut size: DWORD = 0;

    GetComputerNameExA(format, core::ptr::null_mut(), &mut size);
    if GetLastError() != ERROR_MORE_DATA {
        return core::ptr::null_mut();
    }
    ret = heap_alloc((size as SIZE_T) as _) as LPSTR;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    if GetComputerNameExA(format, ret, &mut size) == 0 {
        heap_free(ret as LPVOID);
        return core::ptr::null_mut();
    }
    ret
}
unsafe extern "C" fn is_domain_suffix(domain: *const ::core::ffi::c_char, suffix: *const ::core::ffi::c_char) -> BOOL {
    let len_domain = strlen(domain) as ::core::ffi::c_int;
    let len_suffix = strlen(suffix) as ::core::ffi::c_int;

    if len_suffix > len_domain { return (FALSE) as BOOL; }
    if _strnicmp(
        domain.offset(len_domain as isize).offset(-(len_suffix as isize)),
        suffix,
        (-(1 as ::core::ffi::c_int)) as usize,
    ) == 0 { return (TRUE) as BOOL; }
    (FALSE as i32)
}
unsafe extern "C" fn reverse_lookup(ai: *const addrinfo, hostname: *mut ::core::ffi::c_char, len: size_t) -> ::core::ffi::c_int {
    return getnameinfo((*ai).ai_addr, (*ai).ai_addrlen as socklen_t, hostname as PCHAR, len as DWORD, core::ptr::null_mut(), 0, 0) as ::core::ffi::c_int;
}
unsafe extern "C" fn build_wpad_url(mut hostname: *const ::core::ffi::c_char, mut ai: *const addrinfo) -> *mut WCHAR {
    static mut httpW: [u16; 8] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0000];
    static mut wpadW: [u16; 10] = [0x002Fu16, 0x0077, 0x0070, 0x0061, 0x0064, 0x002E, 0x0064, 0x0061, 0x0074, 0x0000];
    let mut name: [::core::ffi::c_char; (NI_MAXHOST) as _] = [0; (NI_MAXHOST) as _];
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut len: ::core::ffi::c_int;

    while !ai.is_null() && (*ai).ai_family != (AF_INET as i32) && (*ai).ai_family != (AF_INET6 as i32) {
        ai = (*ai).ai_next;
    }
    if ai.is_null() {
        return core::ptr::null_mut();
    }

    if reverse_lookup(ai, name.as_mut_ptr(), NI_MAXHOST as size_t) == 0 {
        hostname = name.as_ptr();
    }

    len = (strlenW(httpW.as_ptr()) + ((strlen(hostname) as ::core::ffi::c_int)) as usize + strlenW(wpadW.as_ptr())) as i32;
    p = GlobalAlloc(
        0 as _,
        (((len + 1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as _,
    ) as *mut WCHAR;
    ret = p;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    strcpyW(p, httpW.as_ptr());
    p = p.add(strlenW(httpW.as_ptr()) as usize);
    while *hostname != 0 {
        *p = *hostname as WCHAR;
        p = p.add(1);
        hostname = hostname.add(1);
    }
    strcpyW(p, wpadW.as_ptr());
    ret
}
unsafe extern "C" fn get_system_proxy_autoconfig_url(buf: *mut core::ffi::c_char, buflen: DWORD) -> BOOL {
    // session.c:1386 `#if defined(MAC_OS_X_VERSION_10_6)` (CoreFoundation proxy lookup) is never
    // compiled for this target; only the `#else` body is kept.
    {
        static mut first: BOOL = (TRUE as i32);
        if first != 0 {
            FIXME!("no support on this platform\n");
            first = (FALSE as i32);
        } else { TRACE!("no support on this platform\n"); }
        return (FALSE) as BOOL;
    }
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpDetectAutoProxyConfigUrl(
    mut flags: DWORD,
    mut url: *mut LPWSTR,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut system_url: [::core::ffi::c_char; (INTERNET_MAX_URL_LENGTH + 1) as usize] =
        [0; (INTERNET_MAX_URL_LENGTH + 1) as usize];
    TRACE!("0x%08x, %p\n", flags, url);
    if flags == 0 || url.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    if get_system_proxy_autoconfig_url(
        &raw mut system_url as *mut ::core::ffi::c_char,
        ::core::mem::size_of_val(&system_url) as DWORD,
    ) != 0
    {
        let mut urlW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        urlW = strdupAW(&raw mut system_url as *mut ::core::ffi::c_char);
        if urlW.is_null() {
            return (FALSE) as BOOL;
        }
        *url = urlW as LPWSTR;
        SetLastError(ERROR_SUCCESS as DWORD);
        return (TRUE) as BOOL;
    }
    if flags & (WINHTTP_AUTO_DETECT_TYPE_DHCP as DWORD) != 0 {
        static mut fixme_shown: ::core::ffi::c_int = 0;
        let fresh15 = fixme_shown;
        fixme_shown = fixme_shown + 1;
        if fresh15 == 0 {
            FIXME!("discovery via DHCP not supported\n");
        }
    }
    if flags & (WINHTTP_AUTO_DETECT_TYPE_DNS_A as DWORD) != 0 {
        let mut fqdn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut domain: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        fqdn = get_computer_name(ComputerNamePhysicalDnsFullyQualified);
        if fqdn.is_null() {
            return (FALSE) as BOOL;
        }
        domain = get_computer_name(ComputerNamePhysicalDnsDomain);
        if domain.is_null() {
            heap_free(fqdn as *mut ::core::ffi::c_void);
            return (FALSE) as BOOL;
        }
        p = fqdn;
        loop {
            p = strchr(p, '.' as i32);
            if !(!p.is_null()
                && is_domain_suffix(p.offset(1 as isize), domain) != 0)
            {
                break;
            }
            let mut ai: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
            let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut res: ::core::ffi::c_int = 0;
            name = heap_alloc(
                ((::core::mem::size_of::<[::core::ffi::c_char; 5]>() as SIZE_T)
                    .wrapping_add(strlen(p) as SIZE_T)) as _,
            ) as *mut ::core::ffi::c_char;
            if name.is_null() {
                heap_free(fqdn as *mut ::core::ffi::c_void);
                heap_free(domain as *mut ::core::ffi::c_void);
                return (FALSE) as BOOL;
            }
            strcpy(name, b"wpad\0" as *const u8 as *const ::core::ffi::c_char);
            strcat(name, p);
            res = getaddrinfo(
                name as PCSTR,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null::<ADDRINFOA>(),
                &raw mut ai,
            ) as ::core::ffi::c_int;
            if res == 0 {
                *url = build_wpad_url(name, ai) as LPWSTR;
                freeaddrinfo(ai as PADDRINFOA);
                if !(*url).is_null() {
                    TRACE!("returning %s\n", debugstr_w(*url as *const WCHAR));
                    heap_free(name as *mut ::core::ffi::c_void);
                    ret = (TRUE) as BOOL;
                    break;
                }
            }
            heap_free(name as *mut ::core::ffi::c_void);
            p = p.offset(1);
        }
        heap_free(domain as *mut ::core::ffi::c_void);
        heap_free(fqdn as *mut ::core::ffi::c_void);
    }
    if ret == 0 {
        SetLastError(ERROR_WINHTTP_AUTODETECTION_FAILED as DWORD);
        *url = ::core::ptr::null_mut::<WCHAR>();
    } else {
        SetLastError(ERROR_SUCCESS as DWORD);
    }
    return ret;
}
unsafe extern "C" fn copy_char_to_wchar_sz(mut src: *const BYTE, len: DWORD, mut dst: *mut WCHAR) {
    let begin: *const BYTE = src;
    while (src.offset_from(begin) as i64) < len as i64 {
        *dst = *src as WCHAR;
        src = src.add(1);
        dst = dst.add(1);
    }
    *dst = 0;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpGetDefaultProxyConfiguration(
    mut info: *mut WINHTTP_PROXY_INFO,
) -> BOOL {
    let mut l: LONG = 0;
    let mut key: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut got_from_reg: BOOL = FALSE as BOOL;
    let mut direct: BOOL = TRUE as BOOL;
    let mut envproxy: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    WINE_TRACE!("%p\n", info);
    l = RegOpenKeyExW(
        HKEY_LOCAL_MACHINE as HKEY,
        &raw const Connections as LPCWSTR,
        0 as DWORD,
        KEY_READ as REGSAM,
        &raw mut key,
    ) as LONG;
    if l == 0 {
        let mut type_0: DWORD = 0;
        let mut size: DWORD = 0 as DWORD;
        l = RegQueryValueExW(
            key,
            &raw const WinHttpSettings as LPCWSTR,
            ::core::ptr::null_mut::<DWORD>(),
            &raw mut type_0,
            ::core::ptr::null_mut::<BYTE>(),
            &raw mut size,
        ) as LONG;
        if l == 0
            && type_0 == REG_BINARY as DWORD
            && size as usize
                >= (::core::mem::size_of::<connection_settings_header>() as usize).wrapping_add(
                    (2 as usize)
                        .wrapping_mul(::core::mem::size_of::<DWORD>() as usize),
                )
        {
            let mut buf: *mut BYTE = heap_alloc((size as SIZE_T) as _) as *mut BYTE;
            if !buf.is_null() {
                let mut hdr: *mut connection_settings_header =
                    buf as *mut connection_settings_header;
                let mut len: *mut DWORD =
                    hdr.offset(1 as isize) as *mut DWORD;
                l = RegQueryValueExW(
                    key,
                    &raw const WinHttpSettings as LPCWSTR,
                    ::core::ptr::null_mut::<DWORD>(),
                    ::core::ptr::null_mut::<DWORD>(),
                    buf as LPBYTE,
                    &raw mut size,
                ) as LONG;
                if l == 0
                    && (*hdr).magic == WINHTTP_SETTINGS_MAGIC as DWORD
                    && (*hdr).unknown == 0 as DWORD
                {
                    if (*hdr).flags & PROXY_TYPE_PROXY as DWORD != 0 {
                        let mut sane: BOOL = FALSE as BOOL;
                        let mut proxy: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
                        let mut proxy_bypass: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
                        if (len as *mut BYTE).offset_from(buf) as ::core::ffi::c_longlong
                            + *len as ::core::ffi::c_longlong
                            <= size as ::core::ffi::c_longlong
                        {
                            sane = TRUE as BOOL;
                            proxy = GlobalAlloc(
                                0 as UINT,
                                ((*len).wrapping_add(1 as DWORD) as SIZE_T)
                                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
                            ) as LPWSTR;
                            if !proxy.is_null() {
                                copy_char_to_wchar_sz(
                                    len.offset(1 as isize) as *mut BYTE,
                                    *len,
                                    proxy as *mut WCHAR,
                                );
                            }
                            len = (len.offset(1 as isize) as *mut BYTE)
                                .offset(*len as isize)
                                as *mut DWORD;
                        }
                        if sane != 0 {
                            if (len as *mut BYTE).offset_from(buf) as ::core::ffi::c_longlong
                                + *len as ::core::ffi::c_longlong
                                <= size as ::core::ffi::c_longlong
                            {
                                proxy_bypass = GlobalAlloc(
                                    0 as UINT,
                                    ((*len).wrapping_add(1 as DWORD)
                                        as SIZE_T)
                                        .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
                                ) as LPWSTR;
                                if !proxy_bypass.is_null() {
                                    copy_char_to_wchar_sz(
                                        len.offset(1 as isize) as *mut BYTE,
                                        *len,
                                        proxy_bypass as *mut WCHAR,
                                    );
                                }
                            } else {
                                sane = FALSE as BOOL;
                                GlobalFree(proxy as HGLOBAL);
                                proxy = ::core::ptr::null_mut::<WCHAR>();
                            }
                        }
                        (*info).lpszProxy = proxy;
                        (*info).lpszProxyBypass = proxy_bypass;
                        if sane != 0 {
                            got_from_reg = TRUE as BOOL;
                            direct = FALSE as BOOL;
                            (*info).dwAccessType = WINHTTP_ACCESS_TYPE_NAMED_PROXY as DWORD;
                            WINE_TRACE!("http proxy (from registry) = %s, bypass = %s\n", debugstr_w((*info).lpszProxy as *const WCHAR), debugstr_w((*info).lpszProxyBypass as *const WCHAR));
                        }
                    }
                }
                heap_free(buf as *mut ::core::ffi::c_void);
            }
        }
        RegCloseKey(key);
    }
    if got_from_reg == 0 && {
        envproxy = getenv(b"http_proxy\0" as *const u8 as *const ::core::ffi::c_char);
        !envproxy.is_null()
    } {
        let mut colon: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut http_proxy: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        colon = strchr(envproxy, ':' as i32);
        if colon.is_null() {
            http_proxy = envproxy;
        } else if *colon.offset(1 as isize) as ::core::ffi::c_int
            == '/' as i32
            && *colon.offset(2 as isize) as ::core::ffi::c_int == '/' as i32
        {
            if strncmp(
                envproxy,
                b"http://\0" as *const u8 as *const ::core::ffi::c_char,
                7 as size_t,
            ) == 0
            {
                http_proxy = envproxy.offset(7 as isize);
            } else { WINE_WARN!("unsupported scheme in $http_proxy: %s\n", envproxy); }
        } else {
            http_proxy = envproxy;
        }
        if !http_proxy.is_null()
            && *http_proxy.offset(0 as isize) as ::core::ffi::c_int != 0
        {
            let mut http_proxyW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
            let mut len_0: ::core::ffi::c_int = 0;
            len_0 = MultiByteToWideChar(
                CP_UNIXCP as UINT,
                0 as DWORD,
                http_proxy as LPCSTR,
                -(1 as ::core::ffi::c_int),
                ::core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            );
            http_proxyW = GlobalAlloc(
                0 as UINT,
                (len_0 as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as *mut WCHAR;
            if !http_proxyW.is_null() {
                MultiByteToWideChar(
                    CP_UNIXCP as UINT,
                    0 as DWORD,
                    http_proxy as LPCSTR,
                    -(1 as ::core::ffi::c_int),
                    http_proxyW as LPWSTR,
                    len_0,
                );
                direct = FALSE as BOOL;
                (*info).dwAccessType = WINHTTP_ACCESS_TYPE_NAMED_PROXY as DWORD;
                (*info).lpszProxy = http_proxyW as LPWSTR;
                (*info).lpszProxyBypass = ::core::ptr::null_mut::<WCHAR>();
                WINE_TRACE!("http proxy (from environment) = %s\n", debugstr_w((*info).lpszProxy as *const WCHAR));
            }
        }
    }
    if direct != 0 {
        (*info).dwAccessType = WINHTTP_ACCESS_TYPE_NO_PROXY as DWORD;
        (*info).lpszProxy = ::core::ptr::null_mut::<WCHAR>();
        (*info).lpszProxyBypass = ::core::ptr::null_mut::<WCHAR>();
    }
    SetLastError(ERROR_SUCCESS as DWORD);
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpGetIEProxyConfigForCurrentUser(config: *mut WINHTTP_CURRENT_USER_IE_PROXY_CONFIG) -> BOOL {
    static settingsW: [WCHAR; 26] = [
    0x0044u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0043, 0x006F, 0x006E,
    0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0053, 0x0065, 0x0074,
    0x0074, 0x0069, 0x006E, 0x0067, 0x0073, 0x0000,
];
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut hdr: *mut connection_settings_header = core::ptr::null_mut();
    let mut type_: DWORD = 0;
    let mut offset: DWORD = 0;
    let mut len: DWORD = 0;
    let mut size: DWORD = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    if config.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    memset(config as *mut core::ffi::c_void, 0, core::mem::size_of::<WINHTTP_CURRENT_USER_IE_PROXY_CONFIG>());
    (*config).fAutoDetect = (TRUE as i32);

    'done: {
        if RegOpenKeyExW(HKEY_CURRENT_USER, Connections.as_ptr(), 0, KEY_READ, &raw mut hkey) != 0
            || RegQueryValueExW(hkey, settingsW.as_ptr(), core::ptr::null_mut(), &raw mut type_, core::ptr::null_mut(), &raw mut size) != 0
            || type_ != REG_BINARY
            || (size as usize) < core::mem::size_of::<connection_settings_header>()
        {
            ret = (TRUE) as BOOL;
            break 'done;
        }
        hdr = heap_alloc((size as SIZE_T) as _) as *mut connection_settings_header;
        if hdr.is_null() {
            break 'done;
        }
        if RegQueryValueExW(hkey, settingsW.as_ptr(), core::ptr::null_mut(), &raw mut type_, hdr as LPBYTE, &raw mut size) != 0
            || (*hdr).magic != WININET_SETTINGS_MAGIC
        {
            ret = (TRUE) as BOOL;
            break 'done;
        }

        (*config).fAutoDetect = (((*hdr).flags & PROXY_AUTODETECT_SETTINGS) != 0) as BOOL;
        offset = core::mem::size_of::<connection_settings_header>() as DWORD;
        if offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD) > size {
            break 'done;
        }
        len = core::ptr::read_unaligned((hdr as *const u8).add(offset as usize) as *const DWORD);
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
        if len != 0 && ((*hdr).flags & PROXY_TYPE_PROXY) != 0 {
            (*config).lpszProxy = GlobalAlloc(
                0,
                (len.wrapping_add(1) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as LPWSTR;
            if (*config).lpszProxy.is_null() {
                break 'done;
            }
            copy_char_to_wchar_sz((hdr as *const BYTE).add(offset as usize), len, (*config).lpszProxy as *mut WCHAR);
        }
        offset = offset.wrapping_add(len);
        if offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD) > size {
            break 'done;
        }
        len = core::ptr::read_unaligned((hdr as *const u8).add(offset as usize) as *const DWORD);
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
        if len != 0 && ((*hdr).flags & PROXY_TYPE_PROXY) != 0 {
            (*config).lpszProxyBypass = GlobalAlloc(
                0,
                (len.wrapping_add(1) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as LPWSTR;
            if (*config).lpszProxyBypass.is_null() {
                break 'done;
            }
            copy_char_to_wchar_sz((hdr as *const BYTE).add(offset as usize), len, (*config).lpszProxyBypass as *mut WCHAR);
        }
        offset = offset.wrapping_add(len);
        if offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD) > size {
            break 'done;
        }
        len = core::ptr::read_unaligned((hdr as *const u8).add(offset as usize) as *const DWORD);
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as DWORD);
        if len != 0 && ((*hdr).flags & PROXY_USE_PAC_SCRIPT) != 0 {
            (*config).lpszAutoConfigUrl = GlobalAlloc(
                0,
                (len.wrapping_add(1) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as LPWSTR;
            if (*config).lpszAutoConfigUrl.is_null() {
                break 'done;
            }
            copy_char_to_wchar_sz((hdr as *const BYTE).add(offset as usize), len, (*config).lpszAutoConfigUrl as *mut WCHAR);
        }
        ret = (TRUE) as BOOL;
    }

    RegCloseKey(hkey);
    heap_free(hdr as *mut core::ffi::c_void);
    if ret == 0 {
        GlobalFree((*config).lpszAutoConfigUrl as HGLOBAL);
        (*config).lpszAutoConfigUrl = core::ptr::null_mut();
        GlobalFree((*config).lpszProxy as HGLOBAL);
        (*config).lpszProxy = core::ptr::null_mut();
        GlobalFree((*config).lpszProxyBypass as HGLOBAL);
        (*config).lpszProxyBypass = core::ptr::null_mut();
    } else {
        SetLastError(ERROR_SUCCESS);
    }
    ret
}
unsafe extern "C" fn parse_script_result(result: *const core::ffi::c_char, info: *mut WINHTTP_PROXY_INFO) -> BOOL {
    let mut p: *const core::ffi::c_char;
    let mut q: *mut WCHAR;
    let mut len: core::ffi::c_int;
    (*info).dwAccessType = (WINHTTP_ACCESS_TYPE_NO_PROXY) as DWORD;
    (*info).lpszProxy = core::ptr::null_mut();
    (*info).lpszProxyBypass = core::ptr::null_mut();
    p = result;
    while *p as core::ffi::c_int == ' ' as core::ffi::c_int {
        p = p.offset(1);
    }
    len = strlen(p) as core::ffi::c_int;
    if len >= (5) as core::ffi::c_int
        && _strnicmp(
            p,
            b"PROXY\0".as_ptr() as *const core::ffi::c_char,
            (core::mem::size_of::<[core::ffi::c_char; 6]>() - (1)) as usize,
        ) == 0
    {
        p = p.offset((5) as isize);
        while *p as core::ffi::c_int == ' ' as core::ffi::c_int {
            p = p.offset(1);
        }
        if *p == 0 || *p as core::ffi::c_int == ';' as core::ffi::c_int {
            return (TRUE) as BOOL;
        }
        q = strdupAW(p);
        (*info).lpszProxy = q as LPWSTR;
        if (*info).lpszProxy.is_null() {
            return (FALSE) as BOOL;
        }
        (*info).dwAccessType = (WINHTTP_ACCESS_TYPE_NAMED_PROXY) as DWORD;
        while *q != 0 {
            if *q as core::ffi::c_int == ' ' as core::ffi::c_int
                || *q as core::ffi::c_int == ';' as core::ffi::c_int
            {
                *q = (0) as WCHAR;
                break;
            } else {
                q = q.offset(1);
            }
        }
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn download_script(url: *const WCHAR, out_size: *mut DWORD) -> *mut core::ffi::c_char {
    let typeW: [WCHAR; 4] = [0x002Au16, 0x002F, 0x002A, 0x0000];
    let mut acceptW: [*const WCHAR; 2] = [typeW.as_ptr(), core::ptr::null()];
    let mut ses: HINTERNET = core::ptr::null_mut();
    let mut con: HINTERNET = core::ptr::null_mut();
    let mut req: HINTERNET = core::ptr::null_mut();
    let mut hostname: *mut WCHAR = core::ptr::null_mut();
    let mut uc: URL_COMPONENTSW = core::mem::zeroed();
    let mut status: DWORD = 0;
    let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let mut offset: DWORD = 0;
    let mut to_read: DWORD = 0;
    let mut bytes_read: DWORD = 0;
    let mut flags: DWORD = 0;
    let mut tmp: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut buffer: *mut core::ffi::c_char = core::ptr::null_mut();

    *out_size = 0;

    memset(
        &mut uc as *mut URL_COMPONENTSW as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<URL_COMPONENTSW>() as size_t,
    );
    uc.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    uc.dwHostNameLength = (-(1 as i32)) as DWORD;
    uc.dwUrlPathLength = (-(1 as i32)) as DWORD;
    if WinHttpCrackUrl(url, 0, 0, &mut uc) == 0 {
        return core::ptr::null_mut();
    }
    hostname = heap_alloc(
        ((uc.dwHostNameLength.wrapping_add(1) as SIZE_T)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as *mut WCHAR;
    if hostname.is_null() {
        return core::ptr::null_mut();
    }
    memcpy(
        hostname as *mut core::ffi::c_void,
        uc.lpszHostName as *const core::ffi::c_void,
        (uc.dwHostNameLength as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    *hostname.add(uc.dwHostNameLength as usize) = 0;

    'done: {
        ses = WinHttpOpen(
            core::ptr::null(),
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            core::ptr::null(),
            core::ptr::null(),
            0,
        );
        if ses.is_null() {
            break 'done;
        }
        con = WinHttpConnect(ses, hostname, uc.nPort, 0);
        if con.is_null() {
            break 'done;
        }
        if uc.nScheme == (INTERNET_SCHEME_HTTPS as i32) {
            flags |= WINHTTP_FLAG_SECURE;
        }
        req = WinHttpOpenRequest(
            con,
            core::ptr::null(),
            uc.lpszUrlPath,
            core::ptr::null(),
            core::ptr::null(),
            acceptW.as_mut_ptr(),
            flags,
        );
        if req.is_null() {
            break 'done;
        }
        if WinHttpSendRequest(
            req,
            core::ptr::null(),
            0,
            core::ptr::null_mut(),
            0,
            0,
            0,
        ) == 0
        {
            break 'done;
        }

        if WinHttpReceiveResponse(req, core::ptr::null_mut()) == 0 {
            break 'done;
        }
        if WinHttpQueryHeaders(
            req,
            (WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER),
            core::ptr::null(),
            &mut status as *mut DWORD as LPVOID,
            &mut size,
            core::ptr::null_mut(),
        ) == 0
            || status != HTTP_STATUS_OK
        {
            break 'done;
        }

        size = 4096;
        buffer = heap_alloc((size as SIZE_T) as _) as *mut core::ffi::c_char;
        if buffer.is_null() {
            break 'done;
        }
        to_read = size;
        offset = 0;
        loop {
            if WinHttpReadData(
                req,
                buffer.add(offset as usize) as LPVOID,
                to_read,
                &mut bytes_read,
            ) == 0
            {
                break 'done;
            }
            if bytes_read == 0 {
                break;
            }
            to_read = to_read.wrapping_sub(bytes_read);
            offset = offset.wrapping_add(bytes_read);
            *out_size = (*out_size).wrapping_add(bytes_read);
            if to_read == 0 {
                to_read = size;
                size = size.wrapping_mul(2);
                tmp = heap_realloc(buffer as *mut core::ffi::c_void, (size as SIZE_T) as _)
                    as *mut core::ffi::c_char;
                if tmp.is_null() {
                    break 'done;
                }
                buffer = tmp;
            }
        }
    }

    WinHttpCloseHandle(req);
    WinHttpCloseHandle(con);
    WinHttpCloseHandle(ses);
    heap_free(hostname as *mut core::ffi::c_void);
    if buffer.is_null() {
        SetLastError(ERROR_WINHTTP_UNABLE_TO_DOWNLOAD_SCRIPT);
    }
    buffer
}
unsafe extern "C" fn run_script(script: *mut core::ffi::c_char, size: DWORD, url: *const WCHAR, info: *mut WINHTTP_PROXY_INFO) -> BOOL {
    let mut ret: BOOL;
    let mut result: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut urlA: *mut core::ffi::c_char;
    let mut len_result: DWORD = 0;
    let mut buffer: AUTO_PROXY_SCRIPT_BUFFER = core::mem::zeroed();
    let mut uc: URL_COMPONENTSW = core::mem::zeroed();

    buffer.dwStructSize = core::mem::size_of::<AUTO_PROXY_SCRIPT_BUFFER>() as DWORD;
    buffer.lpszScriptBuffer = script as LPSTR;
    buffer.dwScriptBufferSize = size;

    urlA = strdupWA(url);
    if urlA.is_null() {
        return (FALSE) as BOOL;
    }
    ret = InternetInitializeAutoProxyDll(
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &raw mut buffer as *mut c_void,
    );
    if ret == 0 {
        heap_free(urlA as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    memset(
        &raw mut uc as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<URL_COMPONENTSW>() as size_t,
    );
    uc.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    uc.dwHostNameLength = -(1 as core::ffi::c_int) as DWORD;

    if WinHttpCrackUrl(url as LPCWSTR, 0, 0, &raw mut uc) != 0 {
        let mut hostnameA: *mut core::ffi::c_char =
            strdupWA_sized(uc.lpszHostName as *const WCHAR, uc.dwHostNameLength);

        ret = InternetGetProxyInfo(
            urlA as LPCSTR,
            strlen(urlA) as DWORD,
            hostnameA as LPSTR,
            strlen(hostnameA) as DWORD,
            &raw mut result,
            &raw mut len_result,
        );
        if ret != 0 {
            ret = parse_script_result(result, info);
            heap_free(result as *mut core::ffi::c_void);
        }

        heap_free(hostnameA as *mut core::ffi::c_void);
    }
    heap_free(urlA as *mut core::ffi::c_void);
    return InternetDeInitializeAutoProxyDll(core::ptr::null_mut(), 0);
}
unsafe extern "C" fn get_proxy_for_url(
    url: *const WCHAR,
    options: *mut WINHTTP_AUTOPROXY_OPTIONS,
    info: *mut WINHTTP_PROXY_INFO,
) -> BOOL {
    let mut detected_pac_url: *mut WCHAR = core::ptr::null_mut();
    let mut pac_url: *const WCHAR;
    let mut script: *mut core::ffi::c_char;
    let mut size: DWORD = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    if url.is_null()
        || options.is_null()
        || info.is_null()
        || ((*options).dwFlags & (WINHTTP_AUTOPROXY_AUTO_DETECT as DWORD | WINHTTP_AUTOPROXY_CONFIG_URL as DWORD)) == 0
        || ((*options).dwFlags & (WINHTTP_AUTOPROXY_AUTO_DETECT as DWORD) != 0 && (*options).dwAutoDetectFlags == 0)
        || ((*options).dwFlags & (WINHTTP_AUTOPROXY_AUTO_DETECT as DWORD) != 0
            && (*options).dwFlags & (WINHTTP_AUTOPROXY_CONFIG_URL as DWORD) != 0)
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    'done: {
        if (*options).dwFlags & (WINHTTP_AUTOPROXY_AUTO_DETECT as DWORD) != 0
            && WinHttpDetectAutoProxyConfigUrl((*options).dwAutoDetectFlags, &raw mut detected_pac_url) == 0
        {
            break 'done;
        }

        if (*options).dwFlags & (WINHTTP_AUTOPROXY_CONFIG_URL as DWORD) != 0 {
            pac_url = (*options).lpszAutoConfigUrl as *const WCHAR;
        } else {
            pac_url = detected_pac_url;
        }

        script = download_script(pac_url, &raw mut size);
        if !script.is_null() {
            ret = run_script(script, size, url, info);
            heap_free(script as *mut core::ffi::c_void);
        }
    }

    GlobalFree(detected_pac_url as HGLOBAL);
    if ret != 0 {
        SetLastError(ERROR_SUCCESS as DWORD);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpGetProxyForUrl(
    hsession: HINTERNET,
    url: LPCWSTR,
    options: *mut WINHTTP_AUTOPROXY_OPTIONS,
    info: *mut WINHTTP_PROXY_INFO,
) -> BOOL {
    let mut session: *mut session = core::ptr::null_mut();
    let mut ret: BOOL = 0;
    session = grab_object(hsession) as *mut session;
    if session.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }
    if (*session).hdr.type_ != WINHTTP_HANDLE_TYPE_SESSION as DWORD {
        release_object(core::ptr::addr_of_mut!((*session).hdr));
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD);
        return (FALSE) as BOOL;
    }
    ret = get_proxy_for_url(url, options, info);
    release_object(core::ptr::addr_of_mut!((*session).hdr));
    if ret != 0 {
        SetLastError(ERROR_SUCCESS as DWORD);
    }
    return ret;
}
unsafe extern "C" fn free_proxy_result(result: *mut WINHTTP_PROXY_RESULT) {
    let mut i: DWORD;
    if result.is_null() {
        return;
    }
    i = 0 as DWORD;
    while i < (*result).cEntries {
        GlobalFree((*(*result).pEntries.offset(i as isize)).pwszProxy as HGLOBAL);
        i = i.wrapping_add(1);
    }
    GlobalFree((*result).pEntries as HGLOBAL);
    (*result).cEntries = 0 as DWORD;
    (*result).pEntries = core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpFreeProxyResult(result: *mut WINHTTP_PROXY_RESULT) {
    // TRACE("%p\n", result);
    free_proxy_result(result);
}
unsafe extern "C" fn globaldup_sized(src: *const WCHAR, len: DWORD) -> *mut WCHAR {
    let dst: *mut WCHAR = GlobalAlloc(
        0 as UINT,
        (len.wrapping_add(1 as DWORD) as SIZE_T)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    if !dst.is_null() {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        *dst.add(len as usize) = 0 as WCHAR;
    }
    dst
}
unsafe extern "C" fn copy_proxy_result(src: *const WINHTTP_PROXY_RESULT, dst: *mut WINHTTP_PROXY_RESULT) -> DWORD {
    let mut i: DWORD = 0;
    (*dst).cEntries = 0 as DWORD;
    (*dst).pEntries = core::ptr::null_mut();
    if (*src).cEntries == 0 {
        return ERROR_SUCCESS as DWORD;
    }
    (*dst).pEntries = GlobalAlloc(
        GMEM_ZEROINIT as UINT,
        ((*src).cEntries as SIZE_T).wrapping_mul(core::mem::size_of::<WINHTTP_PROXY_RESULT_ENTRY>() as SIZE_T),
    ) as *mut WINHTTP_PROXY_RESULT_ENTRY;
    if (*dst).pEntries.is_null() {
        return ERROR_OUTOFMEMORY as DWORD;
    }
    (*dst).cEntries = (*src).cEntries;
    i = 0 as DWORD;
    while i < (*src).cEntries {
        *(*dst).pEntries.offset(i as isize) = *(*src).pEntries.offset(i as isize);
        (*(*dst).pEntries.offset(i as isize)).pwszProxy = core::ptr::null_mut();
        if !(*(*src).pEntries.offset(i as isize)).pwszProxy.is_null() && {
            (*(*dst).pEntries.offset(i as isize)).pwszProxy = globaldup_sized(
                (*(*src).pEntries.offset(i as isize)).pwszProxy as *const WCHAR,
                strlenW((*(*src).pEntries.offset(i as isize)).pwszProxy as *const WCHAR) as DWORD,
            );
            (*(*dst).pEntries.offset(i as isize)).pwszProxy.is_null()
        } {
            free_proxy_result(dst);
            return ERROR_OUTOFMEMORY as DWORD;
        }
        i = i.wrapping_add(1);
    }
    ERROR_SUCCESS as DWORD
}
unsafe extern "C" fn proxy_list_to_result(scheme: INTERNET_SCHEME, list: *const WCHAR, result: *mut WINHTTP_PROXY_RESULT) -> DWORD {
    static httpW: [WCHAR; 5] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0000];
    static httpsW: [WCHAR; 6] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x0000];
    static http_prefixW: [WCHAR; 8] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0000];
    static https_prefixW: [WCHAR; 9] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x003A, 0x002F, 0x002F, 0x0000];
    let mut p: *const WCHAR;
    let mut end: *const WCHAR;
    let mut max_entries: DWORD = 1 as DWORD;
    let mut n: DWORD = 0 as DWORD;

    p = list;
    while *p != 0 {
        if *p == ';' as WCHAR || *p == ' ' as WCHAR || *p == '\t' as WCHAR {
            max_entries = max_entries.wrapping_add(1);
        }
        p = p.offset(1);
    }
    (*result).pEntries = GlobalAlloc(GMEM_ZEROINIT as UINT, (max_entries as SIZE_T).wrapping_mul(core::mem::size_of::<WINHTTP_PROXY_RESULT_ENTRY>() as SIZE_T)) as *mut WINHTTP_PROXY_RESULT_ENTRY;
    if (*result).pEntries.is_null() {
        return ERROR_OUTOFMEMORY as DWORD;
    }

    p = list;
    while *p != 0 { // nolint: dowhile-continue (C is a while with `n++` in the body; each `continue` skips a malformed entry uncounted, session.c:2069)
        let mut tok: *const WCHAR = core::ptr::null();
        let mut host: *const WCHAR;
        let mut colon: *const WCHAR = core::ptr::null();
        let mut eq: *const WCHAR;
        let mut slash: *const WCHAR;
        let mut proxy_scheme: INTERNET_SCHEME = (INTERNET_SCHEME_HTTP) as INTERNET_SCHEME;
        let mut port: DWORD;
        let mut host_len: DWORD;
        let mut specific: BOOL = FALSE as BOOL;

        while *p == ';' as WCHAR || *p == ' ' as WCHAR || *p == '\t' as WCHAR {
            p = p.offset(1);
        }
        if *p == 0 {
            break;
        }
        tok = p;
        end = p;
        while *end != 0 && *end != ';' as WCHAR && *end != ' ' as WCHAR && *end != '\t' as WCHAR {
            end = end.offset(1);
        }
        p = end;

        eq = tok;
        while eq < end && *eq != '=' as WCHAR && *eq != ':' as WCHAR && *eq != '/' as WCHAR {
            eq = eq.offset(1);
        }
        if eq < end && *eq == '=' as WCHAR {
            let plen: DWORD = eq.offset_from(tok) as DWORD;
            if plen == 4 && strncmpiW(tok, httpW.as_ptr(), 4) == 0 {
                specific = (scheme == (INTERNET_SCHEME_HTTP as INTERNET_SCHEME)) as BOOL;
            } else if plen == 5 && strncmpiW(tok, httpsW.as_ptr(), 5) == 0 {
                specific = (scheme == (INTERNET_SCHEME_HTTPS as INTERNET_SCHEME)) as BOOL;
            }
            if specific == 0 {
                continue;
            }
            tok = eq.offset(1 as isize);
        }
        if end.offset_from(tok) >= 8 as isize && strncmpiW(tok, https_prefixW.as_ptr(), 8) == 0 {
            proxy_scheme = (INTERNET_SCHEME_HTTPS) as INTERNET_SCHEME;
            tok = tok.offset(8 as isize);
        } else if end.offset_from(tok) >= 7 as isize && strncmpiW(tok, http_prefixW.as_ptr(), 7) == 0 {
            tok = tok.offset(7 as isize);
        }

        host = tok;
        slash = host;
        while slash < end && *slash != '/' as WCHAR {
            slash = slash.offset(1);
        }
        colon = core::ptr::null();
        if *host == '[' as WCHAR {
            let mut rb: *const WCHAR = host;
            while rb < slash && *rb != ']' as WCHAR {
                rb = rb.offset(1);
            }
            if rb < slash && rb.offset(1 as isize) < slash && *rb.offset(1 as isize) == ':' as WCHAR {
                colon = rb.offset(1 as isize);
            }
        } else {
            let mut c: *const WCHAR = host;
            while c < slash {
                if *c == ':' as WCHAR {
                    colon = c;
                }
                c = c.offset(1);
            }
        }
        host_len = (if !colon.is_null() { colon } else { slash }).offset_from(host) as DWORD;
        if host_len == 0 {
            continue;
        }

        port = (if proxy_scheme == (INTERNET_SCHEME_HTTPS as INTERNET_SCHEME) { 443 } else { 80 }) as DWORD;
        if !colon.is_null() && colon.offset(1 as isize) < slash {
            let mut c: *const WCHAR;
            let mut v: DWORD = 0 as DWORD;
            c = colon.offset(1 as isize);
            while c < slash && *c >= '0' as WCHAR && *c <= '9' as WCHAR && v < 65536 {
                v = v.wrapping_mul(10 as DWORD).wrapping_add((*c as DWORD) - ('0' as DWORD));
                c = c.offset(1);
            }
            if c != slash || v == 0 || v > 65535 {
                continue;
            }
            port = v;
        }

        (*(*result).pEntries.offset(n as isize)).pwszProxy = globaldup_sized(host, host_len) as PWSTR;
        if (*(*result).pEntries.offset(n as isize)).pwszProxy.is_null() {
            (*result).cEntries = n;
            free_proxy_result(result);
            return ERROR_OUTOFMEMORY as DWORD;
        }
        (*(*result).pEntries.offset(n as isize)).fProxy = TRUE as BOOL;
        (*(*result).pEntries.offset(n as isize)).fBypass = FALSE as BOOL;
        (*(*result).pEntries.offset(n as isize)).ProxyScheme = proxy_scheme;
        (*(*result).pEntries.offset(n as isize)).ProxyPort = port as INTERNET_PORT;
        n = n.wrapping_add(1);
    }
    (*result).cEntries = n;
    if n == 0 {
        (*result).cEntries = 1 as DWORD;
        (*(*result).pEntries.offset(0 as isize)).fProxy = FALSE as BOOL;
    }
    return ERROR_SUCCESS as DWORD;
}
unsafe extern "C" fn direct_result(bypassed: BOOL, result: *mut WINHTTP_PROXY_RESULT) -> DWORD {
    (*result).pEntries = GlobalAlloc(GMEM_ZEROINIT as UINT, core::mem::size_of::<WINHTTP_PROXY_RESULT_ENTRY>() as SIZE_T) as *mut WINHTTP_PROXY_RESULT_ENTRY;
    if (*result).pEntries.is_null() {
        return ERROR_OUTOFMEMORY as DWORD;
    }
    (*result).cEntries = 1 as DWORD;
    (*(*result).pEntries.add(0 as usize)).fProxy = FALSE as BOOL;
    (*(*result).pEntries.add(0 as usize)).fBypass = bypassed;
    return ERROR_SUCCESS as DWORD;
}
unsafe extern "C" fn resolve_proxy_for_url(
    session: *mut session,
    url: *const WCHAR,
    options: *mut WINHTTP_AUTOPROXY_OPTIONS,
    result: *mut WINHTTP_PROXY_RESULT,
) -> DWORD {
    let mut info: WINHTTP_PROXY_INFO = core::mem::zeroed();
    let mut uc: URL_COMPONENTSW = core::mem::zeroed();
    let mut scheme: INTERNET_SCHEME = (INTERNET_SCHEME_HTTP) as INTERNET_SCHEME;
    let mut host: *mut WCHAR = core::ptr::null_mut();
    let mut err: DWORD = ERROR_SUCCESS as DWORD;

    memset(
        result as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<WINHTTP_PROXY_RESULT>() as usize,
    );
    memset(
        core::ptr::addr_of_mut!(uc) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<URL_COMPONENTSW>() as usize,
    );
    uc.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    uc.dwHostNameLength = (-(1 as ::core::ffi::c_int)) as DWORD;
    if WinHttpCrackUrl(
        url as LPCWSTR,
        0 as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(uc),
    ) == 0
    {
        return GetLastError();
    }
    scheme = uc.nScheme;
    host = globaldup_sized(uc.lpszHostName as *const WCHAR, uc.dwHostNameLength);
    if host.is_null() {
        return ERROR_OUTOFMEMORY as DWORD;
    }

    'done: {
        if (*options).dwFlags & ((WINHTTP_AUTOPROXY_AUTO_DETECT | WINHTTP_AUTOPROXY_CONFIG_URL) as DWORD) != 0
        {
            memset(
                core::ptr::addr_of_mut!(info) as *mut core::ffi::c_void,
                0 as core::ffi::c_int,
                core::mem::size_of::<WINHTTP_PROXY_INFO>() as usize,
            );
            if get_proxy_for_url(url, options, core::ptr::addr_of_mut!(info)) != 0 {
                if info.dwAccessType == WINHTTP_ACCESS_TYPE_NAMED_PROXY as DWORD && !info.lpszProxy.is_null()
                {
                    err = proxy_list_to_result(
                        scheme,
                        info.lpszProxy as *const WCHAR,
                        result,
                    );
                } else {
                    err = direct_result(FALSE as BOOL, result);
                }
                heap_free(info.lpszProxy as *mut core::ffi::c_void);
                heap_free(info.lpszProxyBypass as *mut core::ffi::c_void);
                GlobalFree(host as HGLOBAL);
                return err;
            }
            err = GetLastError();
            if err == 0 {
                err = ERROR_WINHTTP_AUTO_PROXY_SERVICE_ERROR as DWORD;
            }
            if (*options).dwFlags & (WINHTTP_AUTOPROXY_ALLOW_STATIC as DWORD) == 0 {
                break 'done;
            }
            err = ERROR_SUCCESS as DWORD;
        }

        /* static settings of the session (explicit proxy or the WinHTTP default) */
        if (*session).access == WINHTTP_ACCESS_TYPE_NAMED_PROXY as DWORD && !(*session).proxy_server.is_null()
        {
            if should_bypass_proxy(session, host as LPCWSTR) != 0 {
                err = direct_result(TRUE as BOOL, result);
            } else {
                err = proxy_list_to_result(scheme, (*session).proxy_server, result);
            }
        } else {
            err = direct_result(FALSE as BOOL, result);
        }
    }

    GlobalFree(host as HGLOBAL);
    return err;
}
unsafe extern "C" fn proxy_resolver_destroy(hdr: *mut object_header) {
    let resolver: *mut proxy_resolver = hdr as *mut proxy_resolver;

    free_proxy_result(core::ptr::addr_of_mut!((*resolver).result));
    release_object(core::ptr::addr_of_mut!((*(*resolver).session).hdr));
    (*(*resolver).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
    DeleteCriticalSection(core::ptr::addr_of_mut!((*resolver).cs));
    heap_free(resolver as *mut core::ffi::c_void);
}
unsafe extern "C" fn proxy_resolver_query_option( hdr: *mut object_header, option: DWORD, buffer: *mut core::ffi::c_void, buflen: *mut DWORD, ) -> BOOL { FIXME!(b"unimplemented option %u\n\0".as_ptr() as PCHAR, option as c_int); SetLastError(ERROR_WINHTTP_INVALID_OPTION); return (FALSE) as BOOL; }
unsafe extern "C" fn proxy_resolver_set_option(hdr: *mut object_header, option: DWORD, buffer: *mut core::ffi::c_void, buflen: DWORD) -> BOOL {
    FIXME!(b"unimplemented option %u\n\0".as_ptr() as PCHAR, option as c_int);
    SetLastError(ERROR_WINHTTP_INVALID_OPTION as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpCreateProxyResolver(
    hsession: HINTERNET,
    hresolver: *mut HINTERNET,
) -> DWORD {
    let mut resolver: *mut proxy_resolver = core::ptr::null_mut();
    let mut session: *mut session = core::ptr::null_mut();
    let mut handle: HINTERNET = core::ptr::null_mut();
    let mut ret: DWORD = ERROR_SUCCESS as DWORD;

    if hresolver.is_null() {
        return ERROR_INVALID_PARAMETER as DWORD;
    }
    *hresolver = core::ptr::null_mut();

    session = grab_object(hsession) as *mut session;
    if session.is_null() {
        return ERROR_INVALID_HANDLE as DWORD;
    }
    if (*session).hdr.type_ != WINHTTP_HANDLE_TYPE_SESSION as DWORD {
        release_object(&raw mut (*session).hdr);
        return ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD;
    }
    resolver = heap_alloc_zero(core::mem::size_of::<proxy_resolver>() as _) as *mut proxy_resolver;
    if resolver.is_null() {
        release_object(&raw mut (*session).hdr);
        return ERROR_OUTOFMEMORY as DWORD;
    }
    (*resolver).hdr.type_ = WINHTTP_HANDLE_TYPE_PROXY_RESOLVER as DWORD;
    (*resolver).hdr.vtbl = &raw const proxy_resolver_vtbl;
    (*resolver).hdr.refs = 1 as LONG;
    (*resolver).hdr.flags = (*session).hdr.flags;
    (*resolver).hdr.callback = (*session).hdr.callback;
    (*resolver).hdr.notify_mask = (*session).hdr.notify_mask;
    (*resolver).hdr.context = (*session).hdr.context;
    (*resolver).hdr.redirect_policy = (*session).hdr.redirect_policy;
    list_init(&raw mut (*resolver).hdr.children);
    InitializeCriticalSection(&raw mut (*resolver).cs);
    (*(*resolver).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        b"dll/win32/winhttp/session.c: proxy_resolver.cs\0".as_ptr() as DWORD_PTR;
    (*resolver).state = RESOLVER_IDLE;

    addref_object(&raw mut (*session).hdr);
    (*resolver).session = session;
    list_add_head(
        &raw mut (*session).hdr.children,
        &raw mut (*resolver).hdr.entry,
    );

    handle = alloc_handle(&raw mut (*resolver).hdr);
    if handle.is_null() {
        ret = ERROR_OUTOFMEMORY as DWORD;
    } else {
        (*resolver).hdr.handle = handle;
        send_callback(
            &raw mut (*session).hdr,
            WINHTTP_CALLBACK_STATUS_HANDLE_CREATED as DWORD,
            &raw mut handle as *mut core::ffi::c_void,
            core::mem::size_of::<HINTERNET>() as DWORD,
        );
        *hresolver = handle;
    }

    release_object(&raw mut (*resolver).hdr);
    release_object(&raw mut (*session).hdr);
    return ret;
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn resolve_proc(arg: *mut core::ffi::c_void) -> DWORD {
    let work = arg as *mut resolve_work;
    let resolver = (*work).resolver;
    let mut result: WINHTTP_PROXY_RESULT = core::mem::zeroed();
    let mut err: DWORD;

    err = resolve_proxy_for_url(
        (*resolver).session,
        (*work).url,
        core::ptr::addr_of_mut!((*work).options),
        core::ptr::addr_of_mut!(result),
    );

    EnterCriticalSection(core::ptr::addr_of_mut!((*resolver).cs));
    free_proxy_result(core::ptr::addr_of_mut!((*resolver).result));
    (*resolver).result = result;
    (*resolver).error = err;
    (*resolver).state = RESOLVER_DONE;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*resolver).cs));

    send_callback(
        core::ptr::addr_of_mut!((*resolver).hdr),
        WINHTTP_CALLBACK_STATUS_GETPROXYFORURL_COMPLETE,
        core::ptr::null_mut(),
        0,
    );

    release_object(core::ptr::addr_of_mut!((*resolver).hdr));
    heap_free((*work).url as *mut core::ffi::c_void);
    heap_free((*work).config_url as *mut core::ffi::c_void);
    heap_free(work as *mut core::ffi::c_void);
    return 0;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn resolve_proc(arg: *mut core::ffi::c_void) -> DWORD {
    let work = arg as *mut resolve_work;
    let resolver = (*work).resolver;
    let mut result: WINHTTP_PROXY_RESULT = core::mem::zeroed();
    let mut err: DWORD;

    err = resolve_proxy_for_url(
        (*resolver).session,
        (*work).url,
        core::ptr::addr_of_mut!((*work).options),
        core::ptr::addr_of_mut!(result),
    );

    EnterCriticalSection(core::ptr::addr_of_mut!((*resolver).cs));
    free_proxy_result(core::ptr::addr_of_mut!((*resolver).result));
    (*resolver).result = result;
    (*resolver).error = err;
    (*resolver).state = RESOLVER_DONE;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*resolver).cs));

    send_callback(
        core::ptr::addr_of_mut!((*resolver).hdr),
        WINHTTP_CALLBACK_STATUS_GETPROXYFORURL_COMPLETE,
        core::ptr::null_mut(),
        0,
    );

    release_object(core::ptr::addr_of_mut!((*resolver).hdr));
    heap_free((*work).url as *mut core::ffi::c_void);
    heap_free((*work).config_url as *mut core::ffi::c_void);
    heap_free(work as *mut core::ffi::c_void);
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpGetProxyForUrlEx(
    hresolver: HINTERNET,
    url: *const WCHAR,
    options: *mut WINHTTP_AUTOPROXY_OPTIONS,
    ctx: DWORD_PTR,
) -> DWORD {
    let mut resolver: *mut proxy_resolver = core::ptr::null_mut();
    let mut work: *mut resolve_work = core::ptr::null_mut();
    let mut flags: DWORD = 0;
    let mut ret: DWORD = 0;

    resolver = grab_object(hresolver) as *mut proxy_resolver;
    if resolver.is_null() {
        return ERROR_INVALID_HANDLE as DWORD;
    }
    if (*resolver).hdr.type_ != WINHTTP_HANDLE_TYPE_PROXY_RESOLVER as DWORD {
        release_object(&raw mut (*resolver).hdr);
        return ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD;
    }

    'invalid: {
        if url.is_null() || options.is_null() {
            break 'invalid;
        }
        flags = (*options).dwFlags;
        if (flags & (WINHTTP_AUTOPROXY_AUTO_DETECT | WINHTTP_AUTOPROXY_CONFIG_URL | WINHTTP_AUTOPROXY_ALLOW_STATIC) as DWORD) == 0
            || ((flags & WINHTTP_AUTOPROXY_AUTO_DETECT as DWORD) != 0 && (*options).dwAutoDetectFlags == 0)
            || ((flags & WINHTTP_AUTOPROXY_AUTO_DETECT as DWORD) != 0 && (flags & WINHTTP_AUTOPROXY_CONFIG_URL as DWORD) != 0)
            || ((flags & WINHTTP_AUTOPROXY_CONFIG_URL as DWORD) != 0 && (*options).lpszAutoConfigUrl.is_null())
        {
            break 'invalid;
        }
        if (*resolver).hdr.flags & WINHTTP_FLAG_ASYNC as DWORD == 0 {
            release_object(&raw mut (*resolver).hdr);
            return ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD;
        }

        work = heap_alloc_zero((core::mem::size_of::<resolve_work>() as SIZE_T) as _) as *mut resolve_work;
        if work.is_null() {
            release_object(&raw mut (*resolver).hdr);
            return ERROR_OUTOFMEMORY as DWORD;
        }
        (*work).options = *options;
        if {
            (*work).url = strdupW(url);
            (*work).url.is_null()
        } || (!(*options).lpszAutoConfigUrl.is_null() && {
            (*work).config_url = strdupW((*options).lpszAutoConfigUrl as *const WCHAR);
            (*work).config_url.is_null()
        }) {
            heap_free((*work).url as *mut core::ffi::c_void);
            heap_free(work as *mut core::ffi::c_void);
            release_object(&raw mut (*resolver).hdr);
            return ERROR_OUTOFMEMORY as DWORD;
        }
        (*work).options.lpszAutoConfigUrl = (*work).config_url as LPCWSTR;
        (*work).resolver = resolver;

        'fail: {
            EnterCriticalSection(&raw mut (*resolver).cs);
            if (*resolver).state as core::ffi::c_uint == RESOLVER_PENDING as core::ffi::c_uint {
                LeaveCriticalSection(&raw mut (*resolver).cs);
                ret = ERROR_WINHTTP_INCORRECT_HANDLE_STATE as DWORD;
                break 'fail;
            }
            free_proxy_result(&raw mut (*resolver).result);
            (*resolver).error = ERROR_SUCCESS as DWORD;
            (*resolver).state = RESOLVER_PENDING;
            (*resolver).hdr.context = ctx;
            LeaveCriticalSection(&raw mut (*resolver).cs);

            let thread: HANDLE = CreateThread(
                core::ptr::null_mut(),
                0 as DWORD,
                Some(resolve_proc),
                work as PVOID,
                0 as DWORD,
                core::ptr::null_mut(),
            );
            if thread.is_null() {
                ret = GetLastError();
                EnterCriticalSection(&raw mut (*resolver).cs);
                (*resolver).state = RESOLVER_IDLE;
                LeaveCriticalSection(&raw mut (*resolver).cs);
                break 'fail;
            }
            CloseHandle(thread);
            return ERROR_IO_PENDING as DWORD;
        }

        heap_free((*work).url as *mut core::ffi::c_void);
        heap_free((*work).config_url as *mut core::ffi::c_void);
        heap_free(work as *mut core::ffi::c_void);
        release_object(&raw mut (*resolver).hdr);
        return ret;
    }

    release_object(&raw mut (*resolver).hdr);
    return ERROR_INVALID_PARAMETER as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpGetProxyResult(hresolver: HINTERNET, result: *mut WINHTTP_PROXY_RESULT) -> DWORD {
    let mut resolver: *mut proxy_resolver = core::ptr::null_mut();
    let mut ret: DWORD = 0;
    resolver = grab_object(hresolver) as *mut proxy_resolver;
    if resolver.is_null() {
        return ERROR_INVALID_HANDLE as DWORD;
    }
    if (*resolver).hdr.type_ != WINHTTP_HANDLE_TYPE_PROXY_RESOLVER as DWORD {
        release_object(&raw mut (*resolver).hdr);
        return ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD;
    }
    if result.is_null() {
        release_object(&raw mut (*resolver).hdr);
        return ERROR_INVALID_PARAMETER as DWORD;
    }
    EnterCriticalSection(&raw mut (*resolver).cs);
    let state = (*resolver).state as u32;
    if state == RESOLVER_DONE as u32 {
        if (*resolver).error != 0 {
            ret = (*resolver).error;
        } else {
            ret = copy_proxy_result(&raw mut (*resolver).result, result);
        }
    } else if state == RESOLVER_PENDING as u32 {
        ret = ERROR_IO_PENDING as DWORD;
    } else {
        ret = ERROR_WINHTTP_INCORRECT_HANDLE_STATE as DWORD;
    }
    LeaveCriticalSection(&raw mut (*resolver).cs);
    release_object(&raw mut (*resolver).hdr);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpSetDefaultProxyConfiguration(info: *mut WINHTTP_PROXY_INFO) -> BOOL {
    let mut l: LONG = 0;
    let mut key: HKEY = core::ptr::null_mut();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut src: *const WCHAR = core::ptr::null();

    if info.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    match (*info).dwAccessType {
        WINHTTP_ACCESS_TYPE_NO_PROXY => {}
        WINHTTP_ACCESS_TYPE_NAMED_PROXY => {
            if (*info).lpszProxy.is_null() {
                SetLastError(ERROR_INVALID_PARAMETER as DWORD);
                return (FALSE) as BOOL;
            }
            src = (*info).lpszProxy as *const WCHAR;
            while *src != 0 {
                if *src as ::core::ffi::c_int > 0x7f {
                    SetLastError(ERROR_INVALID_PARAMETER as DWORD);
                    return (FALSE) as BOOL;
                }
                src = src.offset(1);
            }
            if !(*info).lpszProxyBypass.is_null() {
                src = (*info).lpszProxyBypass as *const WCHAR;
                while *src != 0 {
                    if *src as ::core::ffi::c_int > 0x7f {
                        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
                        return (FALSE) as BOOL;
                    }
                    src = src.offset(1);
                }
            }
        }
        _ => {
            SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            return (FALSE) as BOOL;
        }
    }

    l = RegCreateKeyExW(
        HKEY_LOCAL_MACHINE as HKEY,
        &raw const Connections as LPCWSTR,
        0 as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        KEY_WRITE as REGSAM,
        core::ptr::null_mut(),
        &raw mut key,
        core::ptr::null_mut(),
    ) as LONG;
    if l == 0 {
        let mut size: DWORD = (core::mem::size_of::<connection_settings_header>() as DWORD)
            + (2 as DWORD) * (core::mem::size_of::<DWORD>() as DWORD);
        let mut buf: *mut BYTE = core::ptr::null_mut();

        if (*info).dwAccessType == WINHTTP_ACCESS_TYPE_NAMED_PROXY as DWORD {
            size += strlenW((*info).lpszProxy as *const WCHAR) as DWORD;
            if !(*info).lpszProxyBypass.is_null() {
                size += strlenW((*info).lpszProxyBypass as *const WCHAR) as DWORD;
            }
        }
        buf = heap_alloc((size as SIZE_T) as _) as *mut BYTE;
        if !buf.is_null() {
            let hdr: *mut connection_settings_header = buf as *mut connection_settings_header;
            let mut len: *mut DWORD = hdr.offset(1 as isize) as *mut DWORD;

            (*hdr).magic = WINHTTP_SETTINGS_MAGIC as DWORD;
            (*hdr).unknown = 0 as DWORD;
            if (*info).dwAccessType == WINHTTP_ACCESS_TYPE_NAMED_PROXY as DWORD {
                let mut dst: *mut BYTE = core::ptr::null_mut();

                (*hdr).flags = PROXY_TYPE_PROXY as DWORD;
                *len = strlenW((*info).lpszProxy as *const WCHAR) as DWORD;
                len = len.offset(1);
                dst = len as *mut BYTE;
                src = (*info).lpszProxy as *const WCHAR;
                while *src != 0 {
                    *dst = *src as BYTE;
                    src = src.offset(1);
                    dst = dst.offset(1);
                }
                len = dst as *mut DWORD;
                if !(*info).lpszProxyBypass.is_null() {
                    *len = strlenW((*info).lpszProxyBypass as *const WCHAR) as DWORD;
                    len = len.offset(1);
                    dst = len as *mut BYTE;
                    src = (*info).lpszProxyBypass as *const WCHAR;
                    while *src != 0 {
                        *dst = *src as BYTE;
                        src = src.offset(1);
                        dst = dst.offset(1);
                    }
                    len = dst as *mut DWORD;
                } else {
                    *len = 0 as DWORD;
                    len = len.offset(1);
                }
            } else {
                (*hdr).flags = PROXY_TYPE_DIRECT as DWORD;
                *len = 0 as DWORD;
                len = len.offset(1);
                *len = 0 as DWORD;
                len = len.offset(1);
            }
            l = RegSetValueExW(
                key,
                &raw const WinHttpSettings as LPCWSTR,
                0 as DWORD,
                REG_BINARY as DWORD,
                buf,
                size,
            ) as LONG;
            if l == 0 {
                ret = (TRUE) as BOOL;
            }
            heap_free(buf as *mut ::core::ffi::c_void);
        }
        RegCloseKey(key);
    }
    if ret != 0 {
        SetLastError(ERROR_SUCCESS as DWORD);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpSetStatusCallback(
    handle: HINTERNET,
    callback: WINHTTP_STATUS_CALLBACK,
    flags: DWORD,
    reserved: DWORD_PTR,
) -> usize {
    let mut hdr: *mut object_header = core::ptr::null_mut();
    let mut ret: WINHTTP_STATUS_CALLBACK;

    hdr = grab_object(handle);
    if hdr.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        // session.c:2579 `return ((WINHTTP_STATUS_CALLBACK)(-1));`. An all-ones value is not a valid
        // fn pointer, so this export returns the pointer-sized slot value as an integer.
        return usize::MAX;
    }
    ret = (*hdr).callback;
    (*hdr).callback = callback;
    (*hdr).notify_mask = flags;

    release_object(hdr);
    SetLastError(ERROR_SUCCESS as DWORD);
    let _ = reserved;
    core::mem::transmute::<WINHTTP_STATUS_CALLBACK, usize>(ret)
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpSetTimeouts(handle: HINTERNET, mut resolve: ::core::ffi::c_int, mut connect: ::core::ffi::c_int, mut send: ::core::ffi::c_int, mut receive: ::core::ffi::c_int) -> BOOL {
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut hdr: *mut object_header;

    if resolve < -1 || connect < -1 || send < -1 || receive < -1
    {
        SetLastError( ERROR_INVALID_PARAMETER );
        return (FALSE) as BOOL;
    }

    hdr = grab_object( handle );
    if hdr.is_null()
    {
        SetLastError( ERROR_INVALID_HANDLE );
        return (FALSE) as BOOL;
    }

    match (*hdr).type_
    {
        WINHTTP_HANDLE_TYPE_REQUEST =>
        {
            let request: *mut request = hdr as *mut request;
            (*request).connect_timeout = connect;

            if resolve < 0 { resolve = 0; }
            (*request).resolve_timeout = resolve;

            if send < 0 { send = 0; }
            (*request).send_timeout = send;

            if receive < 0 { receive = 0; }
            (*request).receive_timeout = receive;

            if !(*request).netconn.is_null()
            {
                if netconn_set_timeout( (*request).netconn, (TRUE) as BOOL, send ) != 0 { ret = (FALSE) as BOOL; }
                if netconn_set_timeout( (*request).netconn, (FALSE) as BOOL, receive ) != 0 { ret = (FALSE) as BOOL; }
            }
        }
        WINHTTP_HANDLE_TYPE_SESSION =>
        {
            let session: *mut session = hdr as *mut session;
            (*session).connect_timeout = connect;

            if resolve < 0 { resolve = 0; }
            (*session).resolve_timeout = resolve;

            if send < 0 { send = 0; }
            (*session).send_timeout = send;

            if receive < 0 { receive = 0; }
            (*session).receive_timeout = receive;
        }
        _ =>
        {
            SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
            ret = (FALSE) as BOOL;
        }
    }
    release_object( hdr );
    if ret != 0 { SetLastError( ERROR_SUCCESS ); }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpTimeFromSystemTime(time: *const SYSTEMTIME, string: LPWSTR) -> BOOL {
    static FORMAT: [u16; 35] = [
    0x0025u16, 0x0073, 0x002C, 0x0020, 0x0025, 0x0030, 0x0032, 0x0064, 0x0020, 0x0025,
    0x0073, 0x0020, 0x0025, 0x0034, 0x0064, 0x0020, 0x0025, 0x0030, 0x0032, 0x0064,
    0x003A, 0x0025, 0x0030, 0x0032, 0x0064, 0x003A, 0x0025, 0x0030, 0x0032, 0x0064,
    0x0020, 0x0047, 0x004D, 0x0054, 0x0000,
];

    if time.is_null() || string.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    sprintfW(
        string,
        FORMAT.as_ptr(),
        wkday[(*time).wDayOfWeek as usize].as_ptr(),
        (*time).wDay as core::ffi::c_int,
        month[((*time).wMonth as usize) - (1 as usize)].as_ptr(),
        (*time).wYear as core::ffi::c_int,
        (*time).wHour as core::ffi::c_int,
        (*time).wMinute as core::ffi::c_int,
        (*time).wSecond as core::ffi::c_int,
    );

    SetLastError(ERROR_SUCCESS as DWORD);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpTimeToSystemTime(string: LPCWSTR, time: *mut SYSTEMTIME) -> BOOL {
    let mut i: u32;
    let mut s: *const WCHAR = string as *const WCHAR;
    let mut end: *mut WCHAR = core::ptr::null_mut();

    if string.is_null() || time.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    GetSystemTime(time);

    SetLastError(ERROR_SUCCESS);

    while *s != 0 && isalphaW(*s) == 0 {
        s = s.add(1);
    }
    if *s.add(0) == '\0' as WCHAR
        || *s.add(1) == '\0' as WCHAR
        || *s.add(2) == '\0' as WCHAR
    {
        return (TRUE) as BOOL;
    }
    (*time).wDayOfWeek = 7 as WORD;

    i = 0 as u32;
    while i < 7 as u32 {
        if toupperW(wkday[i as usize][0 as usize]) == toupperW(*s.add(0))
            && toupperW(wkday[i as usize][1 as usize]) == toupperW(*s.add(1))
            && toupperW(wkday[i as usize][2 as usize]) == toupperW(*s.add(2))
        {
            (*time).wDayOfWeek = i as WORD;
            break;
        }
        i += 1;
    }

    if (*time).wDayOfWeek > 6 as WORD {
        return (TRUE) as BOOL;
    }
    while *s != 0 && isdigitW(*s) == 0 {
        s = s.add(1);
    }
    (*time).wDay = strtolW(s, &mut end, 10) as WORD;
    s = end;

    while *s != 0 && isalphaW(*s) == 0 {
        s = s.add(1);
    }
    if *s.add(0) == '\0' as WCHAR
        || *s.add(1) == '\0' as WCHAR
        || *s.add(2) == '\0' as WCHAR
    {
        return (TRUE) as BOOL;
    }
    (*time).wMonth = 0 as WORD;

    i = 0 as u32;
    while i < 12 as u32 {
        if toupperW(month[i as usize][0 as usize]) == toupperW(*s.add(0))
            && toupperW(month[i as usize][1 as usize]) == toupperW(*s.add(1))
            && toupperW(month[i as usize][2 as usize]) == toupperW(*s.add(2))
        {
            (*time).wMonth = (i + 1 as u32) as WORD;
            break;
        }
        i += 1;
    }
    if (*time).wMonth == 0 as WORD {
        return (TRUE) as BOOL;
    }

    while *s != 0 && isdigitW(*s) == 0 {
        s = s.add(1);
    }
    if *s == '\0' as WCHAR {
        return (TRUE) as BOOL;
    }
    (*time).wYear = strtolW(s, &mut end, 10) as WORD;
    s = end;

    while *s != 0 && isdigitW(*s) == 0 {
        s = s.add(1);
    }
    if *s == '\0' as WCHAR {
        return (TRUE) as BOOL;
    }
    (*time).wHour = strtolW(s, &mut end, 10) as WORD;
    s = end;

    while *s != 0 && isdigitW(*s) == 0 {
        s = s.add(1);
    }
    if *s == '\0' as WCHAR {
        return (TRUE) as BOOL;
    }
    (*time).wMinute = strtolW(s, &mut end, 10) as WORD;
    s = end;

    while *s != 0 && isdigitW(*s) == 0 {
        s = s.add(1);
    }
    if *s == '\0' as WCHAR {
        return (TRUE) as BOOL;
    }
    (*time).wSecond = strtolW(s, &mut end, 10) as WORD;

    (*time).wMilliseconds = 0 as WORD;
    return (TRUE) as BOOL;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Hans Leidekker for CodeWeavers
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
// #include <stdarg.h>
// #include <stdlib.h>
//
// #ifdef HAVE_CORESERVICES_CORESERVICES_H
// #define GetCurrentThread MacGetCurrentThread
// #define LoadResource MacLoadResource
// #include <CoreServices/CoreServices.h>
// #undef GetCurrentThread
// #undef LoadResource
// #endif
//
// #include "windef.h"
// #include "winbase.h"
// #include "winsock2.h"
// #include "ws2ipdef.h"
// #include "ws2tcpip.h"
// #include "winhttp.h"
// #include "winreg.h"
// #include "wine/winternl.h"
// #define COBJMACROS
// #include "ole2.h"
// #include "dispex.h"
// #include "activscp.h"
//
// #include "wine/debug.h"
// #include "winhttp_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(winhttp);
//
// #define DEFAULT_RESOLVE_TIMEOUT             0
// #define DEFAULT_CONNECT_TIMEOUT             20000
// #define DEFAULT_SEND_TIMEOUT                30000
// #define DEFAULT_RECEIVE_TIMEOUT             30000
// #define DEFAULT_RECEIVE_RESPONSE_TIMEOUT    ~0u
//
// void send_callback( struct object_header *hdr, DWORD status, void *info, DWORD buflen )
// {
//     if (hdr->callback && (hdr->notify_mask & status))
//     {
//         TRACE("%p, 0x%08x, %p, %u\n", hdr, status, info, buflen);
//         hdr->callback( hdr->handle, hdr->context, status, info, buflen );
//         TRACE("returning from 0x%08x callback\n", status);
//     }
// }
//
// /***********************************************************************
//  *          WinHttpCheckPlatform (winhttp.@)
//  */
// BOOL WINAPI WinHttpCheckPlatform( void )
// {
//     TRACE("\n");
//     return TRUE as BOOL;
// }
//
// /***********************************************************************
//  *          session_destroy (internal)
//  */
// static void session_destroy( struct object_header *hdr )
// {
//     struct session *session = (struct session *)hdr;
//
//     TRACE("%p\n", session);
//
//     if (session->unload_event) SetEvent( session->unload_event );
//     destroy_cookies( session );
//
//     session->cs.DebugInfo->Spare[0] = 0;
//     DeleteCriticalSection( &session->cs );
//     heap_free( session->agent );
//     heap_free( session->proxy_server );
//     heap_free( session->proxy_bypass );
//     heap_free( session->proxy_username );
//     heap_free( session->proxy_password );
//     heap_free( session );
// }
//
// static BOOL session_query_option( struct object_header *hdr, DWORD option, void *buffer, DWORD *buflen )
// {
//     struct session *session = (struct session *)hdr;
//
//     switch (option)
//     {
//     case WINHTTP_OPTION_REDIRECT_POLICY:
//     {
//         if (!buffer || *buflen < sizeof(DWORD))
//         {
//             *buflen = sizeof(DWORD);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         *(DWORD *)buffer = hdr->redirect_policy;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_RESOLVE_TIMEOUT:
//         *(DWORD *)buffer = session->resolve_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_CONNECT_TIMEOUT:
//         *(DWORD *)buffer = session->connect_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_SEND_TIMEOUT:
//         *(DWORD *)buffer = session->send_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_TIMEOUT:
//         *(DWORD *)buffer = session->receive_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT:
//         *(DWORD *)buffer = session->receive_response_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     default:
//         FIXME("unimplemented option %u\n", option);
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
// }
//
// static BOOL session_set_option( struct object_header *hdr, DWORD option, void *buffer, DWORD buflen )
// {
//     struct session *session = (struct session *)hdr;
//
//     switch (option)
//     {
//     case WINHTTP_OPTION_PROXY:
//     {
//         WINHTTP_PROXY_INFO *pi = buffer;
//
//         FIXME("%u %s %s\n", pi->dwAccessType, debugstr_w(pi->lpszProxy), debugstr_w(pi->lpszProxyBypass));
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_REDIRECT_POLICY:
//     {
//         DWORD policy;
//
//         if (buflen != sizeof(policy))
//         {
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         policy = *(DWORD *)buffer;
//         TRACE("0x%x\n", policy);
//         hdr->redirect_policy = policy;
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_SECURE_PROTOCOLS:
//     {
//         if (buflen != sizeof(session->secure_protocols))
//         {
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//         EnterCriticalSection( &session->cs );
//         session->secure_protocols = *(DWORD *)buffer;
//         LeaveCriticalSection( &session->cs );
//         TRACE("0x%x\n", session->secure_protocols);
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_DISABLE_FEATURE:
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE as BOOL;
//
//     case WINHTTP_OPTION_RESOLVE_TIMEOUT:
//         session->resolve_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_CONNECT_TIMEOUT:
//         session->connect_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_SEND_TIMEOUT:
//         session->send_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_TIMEOUT:
//         session->receive_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT:
//         session->receive_response_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_CONFIGURE_PASSPORT_AUTH:
//         session->passport_flags = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_UNLOAD_NOTIFY_EVENT:
//         TRACE("WINHTTP_OPTION_UNLOAD_NOTIFY_EVENT: %p\n", *(HANDLE *)buffer);
//         session->unload_event = *(HANDLE *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_MAX_CONNS_PER_SERVER:
//         FIXME("WINHTTP_OPTION_MAX_CONNS_PER_SERVER: %d\n", *(DWORD *)buffer);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_MAX_CONNS_PER_1_0_SERVER:
//         FIXME("WINHTTP_OPTION_MAX_CONNS_PER_1_0_SERVER: %d\n", *(DWORD *)buffer);
//         return TRUE as BOOL;
//
//     default:
//         FIXME("unimplemented option %u\n", option);
//         SetLastError( ERROR_WINHTTP_INVALID_OPTION );
//         return FALSE as BOOL;
//     }
// }
//
// static const struct object_vtbl session_vtbl =
// {
//     session_destroy,
//     session_query_option,
//     session_set_option
// };
//
// void winsock_init(void);
//
// /***********************************************************************
//  *          WinHttpOpen (winhttp.@)
//  */
// HINTERNET WINAPI WinHttpOpen( LPCWSTR agent, DWORD access, LPCWSTR proxy, LPCWSTR bypass, DWORD flags )
// {
//     struct session *session;
//     HINTERNET handle = NULL;
//
//     TRACE("%s, %u, %s, %s, 0x%08x\n", debugstr_w(agent), access, debugstr_w(proxy), debugstr_w(bypass), flags);
//
//     if (!(session = heap_alloc_zero( sizeof(struct session) ))) return NULL;
//
//     session->hdr.type = WINHTTP_HANDLE_TYPE_SESSION;
//     session->hdr.vtbl = &session_vtbl;
//     session->hdr.flags = flags;
//     session->hdr.refs = 1;
//     session->hdr.redirect_policy = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
//     list_init( &session->hdr.children );
//     session->resolve_timeout = DEFAULT_RESOLVE_TIMEOUT;
//     session->connect_timeout = DEFAULT_CONNECT_TIMEOUT;
//     session->send_timeout = DEFAULT_SEND_TIMEOUT;
//     session->receive_timeout = DEFAULT_RECEIVE_TIMEOUT;
//     session->receive_response_timeout = DEFAULT_RECEIVE_RESPONSE_TIMEOUT;
//     list_init( &session->cookie_cache );
//     InitializeCriticalSection( &session->cs );
//     session->cs.DebugInfo->Spare[0] = (DWORD_PTR)(__FILE__ ": session.cs");
//
//     if (agent && !(session->agent = strdupW( agent ))) goto end;
//     if (access == WINHTTP_ACCESS_TYPE_DEFAULT_PROXY)
//     {
//         WINHTTP_PROXY_INFO info;
//
//         WinHttpGetDefaultProxyConfiguration( &info );
//         session->access = info.dwAccessType;
//         if (info.lpszProxy && !(session->proxy_server = strdupW( info.lpszProxy )))
//         {
//             GlobalFree( (LPWSTR)info.lpszProxy );
//             GlobalFree( (LPWSTR)info.lpszProxyBypass );
//             goto end;
//         }
//         if (info.lpszProxyBypass && !(session->proxy_bypass = strdupW( info.lpszProxyBypass )))
//         {
//             GlobalFree( (LPWSTR)info.lpszProxy );
//             GlobalFree( (LPWSTR)info.lpszProxyBypass );
//             goto end;
//         }
//     }
//     else if (access == WINHTTP_ACCESS_TYPE_NAMED_PROXY)
//     {
//         session->access = access;
//         if (proxy && !(session->proxy_server = strdupW( proxy ))) goto end;
//         if (bypass && !(session->proxy_bypass = strdupW( bypass ))) goto end;
//     }
//
//     if (!(handle = alloc_handle( &session->hdr ))) goto end;
//     session->hdr.handle = handle;
//
//     winsock_init();
//
// end:
//     release_object( &session->hdr );
//     TRACE("returning %p\n", handle);
//     if (handle) SetLastError( ERROR_SUCCESS );
//     return handle;
// }
//
// /***********************************************************************
//  *          connect_destroy (internal)
//  */
// static void connect_destroy( struct object_header *hdr )
// {
//     struct connect *connect = (struct connect *)hdr;
//
//     TRACE("%p\n", connect);
//
//     release_object( &connect->session->hdr );
//
//     heap_free( connect->hostname );
//     heap_free( connect->servername );
//     heap_free( connect->username );
//     heap_free( connect->password );
//     heap_free( connect );
// }
//
// static BOOL connect_query_option( struct object_header *hdr, DWORD option, void *buffer, DWORD *buflen )
// {
//     struct connect *connect = (struct connect *)hdr;
//
//     switch (option)
//     {
//     case WINHTTP_OPTION_PARENT_HANDLE:
//     {
//         if (!buffer || *buflen < sizeof(HINTERNET))
//         {
//             *buflen = sizeof(HINTERNET);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         *(HINTERNET *)buffer = ((struct object_header *)connect->session)->handle;
//         *buflen = sizeof(HINTERNET);
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_RESOLVE_TIMEOUT:
//         *(DWORD *)buffer = connect->session->resolve_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_CONNECT_TIMEOUT:
//         *(DWORD *)buffer = connect->session->connect_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_SEND_TIMEOUT:
//         *(DWORD *)buffer = connect->session->send_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_TIMEOUT:
//         *(DWORD *)buffer = connect->session->receive_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT:
//         *(DWORD *)buffer = connect->session->receive_response_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     default:
//         FIXME("unimplemented option %u\n", option);
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
// }
//
// static const struct object_vtbl connect_vtbl =
// {
//     connect_destroy,
//     connect_query_option,
//     NULL
// };
//
// static BOOL domain_matches(LPCWSTR server, LPCWSTR domain)
// {
//     static const WCHAR localW[] = { '<','l','o','c','a','l','>',0 };
//     BOOL ret = FALSE;
//
//     if (!strcmpiW( domain, localW ) && !strchrW( server, '.' ))
//         ret = TRUE;
//     else if (*domain == '*')
//     {
//         if (domain[1] == '.')
//         {
//             LPCWSTR dot;
//
//             /* For a hostname to match a wildcard, the last domain must match
//              * the wildcard exactly.  E.g. if the wildcard is *.a.b, and the
//              * hostname is www.foo.a.b, it matches, but a.b does not.
//              */
//             dot = strchrW( server, '.' );
//             if (dot)
//             {
//                 int len = strlenW( dot + 1 );
//
//                 if (len > strlenW( domain + 2 ))
//                 {
//                     LPCWSTR ptr;
//
//                     /* The server's domain is longer than the wildcard, so it
//                      * could be a subdomain.  Compare the last portion of the
//                      * server's domain.
//                      */
//                     ptr = dot + len + 1 - strlenW( domain + 2 );
//                     if (!strcmpiW( ptr, domain + 2 ))
//                     {
//                         /* This is only a match if the preceding character is
//                          * a '.', i.e. that it is a matching domain.  E.g.
//                          * if domain is '*.b.c' and server is 'www.ab.c' they
//                          * do not match.
//                          */
//                         ret = *(ptr - 1) == '.';
//                     }
//                 }
//                 else
//                     ret = !strcmpiW( dot + 1, domain + 2 );
//             }
//         }
//     }
//     else
//         ret = !strcmpiW( server, domain );
//     return ret;
// }
//
// /* Matches INTERNET_MAX_HOST_NAME_LENGTH in wininet.h, also RFC 1035 */
// #define MAX_HOST_NAME_LENGTH 256
//
// static BOOL should_bypass_proxy(struct session *session, LPCWSTR server)
// {
//     LPCWSTR ptr;
//     BOOL ret = FALSE;
//
//     if (!session->proxy_bypass) return FALSE as BOOL;
//     ptr = session->proxy_bypass;
//     do {
//         LPCWSTR tmp = ptr;
//
//         ptr = strchrW( ptr, ';' );
//         if (!ptr)
//             ptr = strchrW( tmp, ' ' );
//         if (ptr)
//         {
//             if (ptr - tmp < MAX_HOST_NAME_LENGTH)
//             {
//                 WCHAR domain[MAX_HOST_NAME_LENGTH];
//
//                 memcpy( domain, tmp, (ptr - tmp) * sizeof(WCHAR) );
//                 domain[ptr - tmp] = 0;
//                 ret = domain_matches( server, domain );
//             }
//             ptr += 1;
//         }
//         else if (*tmp)
//             ret = domain_matches( server, tmp );
//     } while (ptr && !ret);
//     return ret;
// }
//
// BOOL set_server_for_hostname( struct connect *connect, const WCHAR *server, INTERNET_PORT port )
// {
//     struct session *session = connect->session;
//     BOOL ret = TRUE;
//
//     if (session->proxy_server && !should_bypass_proxy(session, server))
//     {
//         LPCWSTR colon;
//
//         if ((colon = strchrW( session->proxy_server, ':' )))
//         {
//             if (!connect->servername || strncmpiW( connect->servername,
//                 session->proxy_server, colon - session->proxy_server - 1 ))
//             {
//                 heap_free( connect->servername );
//                 connect->resolved = FALSE;
//                 if (!(connect->servername = heap_alloc(
//                     (colon - session->proxy_server + 1) * sizeof(WCHAR) )))
//                 {
//                     ret = FALSE;
//                     goto end;
//                 }
//                 memcpy( connect->servername, session->proxy_server,
//                     (colon - session->proxy_server) * sizeof(WCHAR) );
//                 connect->servername[colon - session->proxy_server] = 0;
//                 if (*(colon + 1))
//                     connect->serverport = atoiW( colon + 1 );
//                 else
//                     connect->serverport = INTERNET_DEFAULT_PORT;
//             }
//         }
//         else
//         {
//             if (!connect->servername || strcmpiW( connect->servername,
//                 session->proxy_server ))
//             {
//                 heap_free( connect->servername );
//                 connect->resolved = FALSE;
//                 if (!(connect->servername = strdupW( session->proxy_server )))
//                 {
//                     ret = FALSE;
//                     goto end;
//                 }
//                 connect->serverport = INTERNET_DEFAULT_PORT;
//             }
//         }
//     }
//     else if (server)
//     {
//         heap_free( connect->servername );
//         connect->resolved = FALSE;
//         if (!(connect->servername = strdupW( server )))
//         {
//             ret = FALSE;
//             goto end;
//         }
//         connect->serverport = port;
//     }
// end:
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpConnect (winhttp.@)
//  */
// HINTERNET WINAPI WinHttpConnect( HINTERNET hsession, LPCWSTR server, INTERNET_PORT port, DWORD reserved )
// {
//     struct connect *connect;
//     struct session *session;
//     HINTERNET hconnect = NULL;
//
//     TRACE("%p, %s, %u, %x\n", hsession, debugstr_w(server), port, reserved);
//
//     if (!server)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return NULL;
//     }
//     if (!(session = (struct session *)grab_object( hsession )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return NULL;
//     }
//     if (session->hdr.type != WINHTTP_HANDLE_TYPE_SESSION)
//     {
//         release_object( &session->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return NULL;
//     }
//     if (!(connect = heap_alloc_zero( sizeof(struct connect) )))
//     {
//         release_object( &session->hdr );
//         return NULL;
//     }
//     connect->hdr.type = WINHTTP_HANDLE_TYPE_CONNECT;
//     connect->hdr.vtbl = &connect_vtbl;
//     connect->hdr.refs = 1;
//     connect->hdr.flags = session->hdr.flags;
//     connect->hdr.callback = session->hdr.callback;
//     connect->hdr.notify_mask = session->hdr.notify_mask;
//     connect->hdr.context = session->hdr.context;
//     connect->hdr.redirect_policy = session->hdr.redirect_policy;
//     list_init( &connect->hdr.children );
//
//     addref_object( &session->hdr );
//     connect->session = session;
//     list_add_head( &session->hdr.children, &connect->hdr.entry );
//
//     if (!(connect->hostname = strdupW( server ))) goto end;
//     connect->hostport = port;
//     if (!set_server_for_hostname( connect, server, port )) goto end;
//
//     if (!(hconnect = alloc_handle( &connect->hdr ))) goto end;
//     connect->hdr.handle = hconnect;
//
//     send_callback( &session->hdr, WINHTTP_CALLBACK_STATUS_HANDLE_CREATED, &hconnect, sizeof(hconnect) );
//
// end:
//     release_object( &connect->hdr );
//     release_object( &session->hdr );
//     TRACE("returning %p\n", hconnect);
//     if (hconnect) SetLastError( ERROR_SUCCESS );
//     return hconnect;
// }
//
// /***********************************************************************
//  *          request_destroy (internal)
//  */
// static void request_destroy( struct object_header *hdr )
// {
//     struct request *request = (struct request *)hdr;
//     unsigned int i, j;
//
//     TRACE("%p\n", request);
//
//     if (request->task_thread)
//     {
//         /* Signal to the task proc to quit. It will call this again when it does. */
//         HANDLE thread = request->task_thread;
//         request->task_thread = 0;
//         SetEvent( request->task_cancel );
//         CloseHandle( thread );
//         return;
//     }
//     release_object( &request->connect->hdr );
//
//     if (request->cred_handle_initialized) FreeCredentialsHandle( &request->cred_handle );
//     CertFreeCertificateContext( request->server_cert );
//     CertFreeCertificateContext( request->client_cert );
//
//     destroy_authinfo( request->authinfo );
//     destroy_authinfo( request->proxy_authinfo );
//
//     heap_free( request->verb );
//     heap_free( request->path );
//     heap_free( request->version );
//     heap_free( request->raw_headers );
//     heap_free( request->status_text );
//     for (i = 0; i < request->num_headers; i++)
//     {
//         heap_free( request->headers[i].field );
//         heap_free( request->headers[i].value );
//     }
//     heap_free( request->headers );
//     for (i = 0; i < TARGET_MAX; i++)
//     {
//         for (j = 0; j < SCHEME_MAX; j++)
//         {
//             heap_free( request->creds[i][j].username );
//             heap_free( request->creds[i][j].password );
//         }
//     }
//     heap_free( request );
// }
//
// static void str_to_buffer( WCHAR *buffer, const WCHAR *str, LPDWORD buflen )
// {
//     int len = 0;
//     if (str) len = strlenW( str );
//     if (buffer && *buflen > len)
//     {
//         if (str) memcpy( buffer, str, len * sizeof(WCHAR) );
//         buffer[len] = 0;
//     }
//     *buflen = len * sizeof(WCHAR);
// }
//
// static WCHAR *blob_to_str( DWORD encoding, CERT_NAME_BLOB *blob )
// {
//     WCHAR *ret;
//     DWORD size, format = CERT_SIMPLE_NAME_STR | CERT_NAME_STR_CRLF_FLAG;
//
//     size = CertNameToStrW( encoding, blob, format, NULL, 0 );
//     if ((ret = LocalAlloc( 0, size * sizeof(WCHAR) )))
//         CertNameToStrW( encoding, blob, format, ret, size );
//
//     return ret;
// }
//
// static BOOL copy_sockaddr( const struct sockaddr *addr, SOCKADDR_STORAGE *addr_storage )
// {
//     switch (addr->sa_family)
//     {
//     case AF_INET:
//     {
//         struct sockaddr_in *addr_in = (struct sockaddr_in *)addr_storage;
//
//         memcpy( addr_in, addr, sizeof(*addr_in) );
//         memset( addr_in + 1, 0, sizeof(*addr_storage) - sizeof(*addr_in) );
//         return TRUE as BOOL;
//     }
//     case AF_INET6:
//     {
//         struct sockaddr_in6 *addr_in6 = (struct sockaddr_in6 *)addr_storage;
//
//         memcpy( addr_in6, addr, sizeof(*addr_in6) );
//         memset( addr_in6 + 1, 0, sizeof(*addr_storage) - sizeof(*addr_in6) );
//         return TRUE as BOOL;
//     }
//     default:
//         ERR("unhandled family %u\n", addr->sa_family);
//         return FALSE as BOOL;
//     }
// }
//
// static BOOL request_query_option( struct object_header *hdr, DWORD option, void *buffer, DWORD *buflen )
// {
//     struct request *request = (struct request *)hdr;
//
//     switch (option)
//     {
//     case WINHTTP_OPTION_SECURITY_FLAGS:
//     {
//         DWORD flags;
//         int bits;
//
//         if (!buffer || *buflen < sizeof(flags))
//         {
//             *buflen = sizeof(flags);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         flags = request->security_flags;
//         if (request->netconn)
//         {
//             bits = netconn_get_cipher_strength( request->netconn );
//             if (bits >= 128)
//                 flags |= SECURITY_FLAG_STRENGTH_STRONG;
//             else if (bits >= 56)
//                 flags |= SECURITY_FLAG_STRENGTH_MEDIUM;
//             else
//                 flags |= SECURITY_FLAG_STRENGTH_WEAK;
//         }
//         *(DWORD *)buffer = flags;
//         *buflen = sizeof(flags);
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_SERVER_CERT_CONTEXT:
//     {
//         const CERT_CONTEXT *cert;
//
//         if (!buffer || *buflen < sizeof(cert))
//         {
//             *buflen = sizeof(cert);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         if (!(cert = CertDuplicateCertificateContext( request->server_cert ))) return FALSE as BOOL;
//         *(CERT_CONTEXT **)buffer = (CERT_CONTEXT *)cert;
//         *buflen = sizeof(cert);
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_SECURITY_CERTIFICATE_STRUCT:
//     {
//         const CERT_CONTEXT *cert = request->server_cert;
//         const CRYPT_OID_INFO *oidInfo;
//         WINHTTP_CERTIFICATE_INFO *ci = buffer;
//
//         FIXME("partial stub\n");
//
//         if (!buffer || *buflen < sizeof(*ci))
//         {
//             *buflen = sizeof(*ci);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//         if (!cert) return FALSE as BOOL;
//
//         ci->ftExpiry = cert->pCertInfo->NotAfter;
//         ci->ftStart  = cert->pCertInfo->NotBefore;
//         ci->lpszSubjectInfo = blob_to_str( cert->dwCertEncodingType, &cert->pCertInfo->Subject );
//         ci->lpszIssuerInfo  = blob_to_str( cert->dwCertEncodingType, &cert->pCertInfo->Issuer );
//         ci->lpszProtocolName      = NULL;
//         oidInfo = CryptFindOIDInfo( CRYPT_OID_INFO_OID_KEY, cert->pCertInfo->SignatureAlgorithm.pszObjId, 0 );
//         if (oidInfo)
//             ci->lpszSignatureAlgName = (LPWSTR)oidInfo->pwszName;
//         else
//             ci->lpszSignatureAlgName  = NULL;
//         ci->lpszEncryptionAlgName = NULL;
//         ci->dwKeySize = request->netconn ? netconn_get_cipher_strength( request->netconn ) : 0;
//
//         *buflen = sizeof(*ci);
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_SECURITY_KEY_BITNESS:
//     {
//         if (!buffer || *buflen < sizeof(DWORD))
//         {
//             *buflen = sizeof(DWORD);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         *(DWORD *)buffer = request->netconn ? netconn_get_cipher_strength( request->netconn ) : 0;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_CONNECTION_INFO:
//     {
//         WINHTTP_CONNECTION_INFO *info = buffer;
//         struct sockaddr local;
//         socklen_t len = sizeof(local);
//         const struct sockaddr *remote = (const struct sockaddr *)&request->connect->sockaddr;
//
//         if (!buffer || *buflen < sizeof(*info))
//         {
//             *buflen = sizeof(*info);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//         if (!request->netconn)
//         {
//             SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_STATE );
//             return FALSE as BOOL;
//         }
//         if (getsockname( request->netconn->socket, &local, &len )) return FALSE as BOOL;
//         if (!copy_sockaddr( &local, &info->LocalAddress )) return FALSE as BOOL;
//         if (!copy_sockaddr( remote, &info->RemoteAddress )) return FALSE as BOOL;
//         info->cbSize = sizeof(*info);
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_RESOLVE_TIMEOUT:
//         *(DWORD *)buffer = request->resolve_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_CONNECT_TIMEOUT:
//         *(DWORD *)buffer = request->connect_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_SEND_TIMEOUT:
//         *(DWORD *)buffer = request->send_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_TIMEOUT:
//         *(DWORD *)buffer = request->receive_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT:
//         *(DWORD *)buffer = request->receive_response_timeout;
//         *buflen = sizeof(DWORD);
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_USERNAME:
//         str_to_buffer( buffer, request->connect->username, buflen );
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_PASSWORD:
//         str_to_buffer( buffer, request->connect->password, buflen );
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_PROXY_USERNAME:
//         str_to_buffer( buffer, request->connect->session->proxy_username, buflen );
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_PROXY_PASSWORD:
//         str_to_buffer( buffer, request->connect->session->proxy_password, buflen );
//         return TRUE as BOOL;
//
//     default:
//         FIXME("unimplemented option %u\n", option);
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
// }
//
// static WCHAR *buffer_to_str( WCHAR *buffer, DWORD buflen )
// {
//     WCHAR *ret;
//     if ((ret = heap_alloc( (buflen + 1) * sizeof(WCHAR))))
//     {
//         memcpy( ret, buffer, buflen * sizeof(WCHAR) );
//         ret[buflen] = 0;
//         return ret;
//     }
//     SetLastError( ERROR_OUTOFMEMORY );
//     return NULL;
// }
//
// static BOOL request_set_option( struct object_header *hdr, DWORD option, void *buffer, DWORD buflen )
// {
//     struct request *request = (struct request *)hdr;
//
//     switch (option)
//     {
//     case WINHTTP_OPTION_PROXY:
//     {
//         WINHTTP_PROXY_INFO *pi = buffer;
//
//         FIXME("%u %s %s\n", pi->dwAccessType, debugstr_w(pi->lpszProxy), debugstr_w(pi->lpszProxyBypass));
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_DISABLE_FEATURE:
//     {
//         DWORD disable;
//
//         if (buflen != sizeof(DWORD))
//         {
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         disable = *(DWORD *)buffer;
//         TRACE("0x%x\n", disable);
//         hdr->disable_flags |= disable;
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_AUTOLOGON_POLICY:
//     {
//         DWORD policy;
//
//         if (buflen != sizeof(DWORD))
//         {
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         policy = *(DWORD *)buffer;
//         TRACE("0x%x\n", policy);
//         hdr->logon_policy = policy;
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_REDIRECT_POLICY:
//     {
//         DWORD policy;
//
//         if (buflen != sizeof(DWORD))
//         {
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         policy = *(DWORD *)buffer;
//         TRACE("0x%x\n", policy);
//         hdr->redirect_policy = policy;
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_SECURITY_FLAGS:
//     {
//         DWORD flags;
//         static const DWORD accepted = SECURITY_FLAG_IGNORE_CERT_CN_INVALID   |
//                                       SECURITY_FLAG_IGNORE_CERT_DATE_INVALID |
//                                       SECURITY_FLAG_IGNORE_UNKNOWN_CA        |
//                                       SECURITY_FLAG_IGNORE_CERT_WRONG_USAGE;
//
//         if (buflen < sizeof(DWORD))
//         {
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//         flags = *(DWORD *)buffer;
//         TRACE("0x%x\n", flags);
//         if (flags && (flags & ~accepted))
//         {
//             SetLastError( ERROR_INVALID_PARAMETER );
//             return FALSE as BOOL;
//         }
//         request->security_flags = flags;
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_RESOLVE_TIMEOUT:
//         request->resolve_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_CONNECT_TIMEOUT:
//         request->connect_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_SEND_TIMEOUT:
//         request->send_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_TIMEOUT:
//         request->receive_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT:
//         request->receive_response_timeout = *(DWORD *)buffer;
//         return TRUE as BOOL;
//
//     case WINHTTP_OPTION_USERNAME:
//     {
//         struct connect *connect = request->connect;
//
//         heap_free( connect->username );
//         if (!(connect->username = buffer_to_str( buffer, buflen ))) return FALSE as BOOL;
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_PASSWORD:
//     {
//         struct connect *connect = request->connect;
//
//         heap_free( connect->password );
//         if (!(connect->password = buffer_to_str( buffer, buflen ))) return FALSE as BOOL;
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_PROXY_USERNAME:
//     {
//         struct session *session = request->connect->session;
//
//         heap_free( session->proxy_username );
//         if (!(session->proxy_username = buffer_to_str( buffer, buflen ))) return FALSE as BOOL;
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_PROXY_PASSWORD:
//     {
//         struct session *session = request->connect->session;
//
//         heap_free( session->proxy_password );
//         if (!(session->proxy_password = buffer_to_str( buffer, buflen ))) return FALSE as BOOL;
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_CLIENT_CERT_CONTEXT:
//     {
//         const CERT_CONTEXT *cert;
//
//         if (!(hdr->flags & WINHTTP_FLAG_SECURE))
//         {
//             SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_STATE );
//             return FALSE as BOOL;
//         }
//         if (!buffer)
//         {
//             CertFreeCertificateContext( request->client_cert );
//             request->client_cert = NULL;
//         }
//         else if (buflen >= sizeof(cert))
//         {
//             if (!(cert = CertDuplicateCertificateContext( buffer ))) return FALSE as BOOL;
//             CertFreeCertificateContext( request->client_cert );
//             request->client_cert = cert;
//         }
//         else
//         {
//             SetLastError( ERROR_INVALID_PARAMETER );
//             return FALSE as BOOL;
//         }
//
//         if (request->cred_handle_initialized)
//         {
//             FreeCredentialsHandle( &request->cred_handle );
//             request->cred_handle_initialized = FALSE;
//         }
//
//         return TRUE as BOOL;
//     }
//     case WINHTTP_OPTION_ENABLE_FEATURE:
//         if(buflen == sizeof( DWORD ) && *(DWORD *)buffer == WINHTTP_ENABLE_SSL_REVOCATION)
//         {
//             request->check_revocation = TRUE;
//             SetLastError( NO_ERROR );
//             return TRUE as BOOL;
//         }
//         else
//         {
//             SetLastError( ERROR_INVALID_PARAMETER );
//             return FALSE as BOOL;
//         }
//
//     case WINHTTP_OPTION_CONNECT_RETRIES:
//         FIXME("WINHTTP_OPTION_CONNECT_RETRIES\n");
//         return TRUE as BOOL;
//
//     default:
//         FIXME("unimplemented option %u\n", option);
//         SetLastError( ERROR_WINHTTP_INVALID_OPTION );
//         return FALSE as BOOL;
//     }
// }
//
// static const struct object_vtbl request_vtbl =
// {
//     request_destroy,
//     request_query_option,
//     request_set_option
// };
//
// static BOOL add_accept_types_header( struct request *request, const WCHAR **types )
// {
//     static const WCHAR acceptW[] = {'A','c','c','e','p','t',0};
//     static const DWORD flags = WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_COALESCE_WITH_COMMA;
//
//     if (!types) return TRUE as BOOL;
//     while (*types)
//     {
//         if (!process_header( request, acceptW, *types, flags, TRUE )) return FALSE as BOOL;
//         types++;
//     }
//     return TRUE as BOOL;
// }
//
// static WCHAR *get_request_path( const WCHAR *object )
// {
//     int len = object ? strlenW(object) : 0;
//     WCHAR *p, *ret;
//
//     if (!object || object[0] != '/') len++;
//     if (!(p = ret = heap_alloc( (len + 1) * sizeof(WCHAR) ))) return NULL;
//     if (!object || object[0] != '/') *p++ = '/';
//     if (object) strcpyW( p, object );
//     ret[len] = 0;
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpOpenRequest (winhttp.@)
//  */
// HINTERNET WINAPI WinHttpOpenRequest( HINTERNET hconnect, LPCWSTR verb, LPCWSTR object, LPCWSTR version,
//                                      LPCWSTR referrer, LPCWSTR *types, DWORD flags )
// {
//     struct request *request;
//     struct connect *connect;
//     HINTERNET hrequest = NULL;
//
//     TRACE("%p, %s, %s, %s, %s, %p, 0x%08x\n", hconnect, debugstr_w(verb), debugstr_w(object),
//           debugstr_w(version), debugstr_w(referrer), types, flags);
//
//     if (types && TRACE_ON!(__wine_dbch_winhttp))
//     {
//         const WCHAR **iter;
//         TRACE("accept types:\n");
//         for (iter = types; *iter; iter++) TRACE("    %s\n", debugstr_w(*iter));
//     }
//
//     if (!(connect = (struct connect *)grab_object( hconnect )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return NULL;
//     }
//     if (connect->hdr.type != WINHTTP_HANDLE_TYPE_CONNECT)
//     {
//         release_object( &connect->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return NULL;
//     }
//     if (!(request = heap_alloc_zero( sizeof(struct request) )))
//     {
//         release_object( &connect->hdr );
//         return NULL;
//     }
//     request->hdr.type = WINHTTP_HANDLE_TYPE_REQUEST;
//     request->hdr.vtbl = &request_vtbl;
//     request->hdr.refs = 1;
//     request->hdr.flags = flags;
//     request->hdr.callback = connect->hdr.callback;
//     request->hdr.notify_mask = connect->hdr.notify_mask;
//     request->hdr.context = connect->hdr.context;
//     request->hdr.redirect_policy = connect->hdr.redirect_policy;
//     list_init( &request->hdr.children );
//     list_init( &request->task_queue );
//
//     addref_object( &connect->hdr );
//     request->connect = connect;
//     list_add_head( &connect->hdr.children, &request->hdr.entry );
//
//     request->resolve_timeout = connect->session->resolve_timeout;
//     request->connect_timeout = connect->session->connect_timeout;
//     request->send_timeout = connect->session->send_timeout;
//     request->receive_timeout = connect->session->receive_timeout;
//     request->receive_response_timeout = connect->session->receive_response_timeout;
//
//     if (!verb || !verb[0]) verb = getW;
//     if (!(request->verb = strdupW( verb ))) goto end;
//     if (!(request->path = get_request_path( object ))) goto end;
//
//     if (!version || !version[0]) version = http1_1;
//     if (!(request->version = strdupW( version ))) goto end;
//     if (!(add_accept_types_header( request, types ))) goto end;
//
//     if (!(hrequest = alloc_handle( &request->hdr ))) goto end;
//     request->hdr.handle = hrequest;
//
//     send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_HANDLE_CREATED, &hrequest, sizeof(hrequest) );
//
// end:
//     release_object( &request->hdr );
//     release_object( &connect->hdr );
//     TRACE("returning %p\n", hrequest);
//     if (hrequest) SetLastError( ERROR_SUCCESS );
//     return hrequest;
// }
//
// /***********************************************************************
//  *          WinHttpCloseHandle (winhttp.@)
//  */
// BOOL WINAPI WinHttpCloseHandle( HINTERNET handle )
// {
//     struct object_header *hdr;
//
//     TRACE("%p\n", handle);
//
//     if (!(hdr = grab_object( handle )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE as BOOL;
//     }
//     release_object( hdr );
//     free_handle( handle );
//     SetLastError( ERROR_SUCCESS );
//     return TRUE as BOOL;
// }
//
// static BOOL query_option( struct object_header *hdr, DWORD option, void *buffer, DWORD *buflen )
// {
//     BOOL ret = FALSE;
//
//     if (!buflen)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//
//     switch (option)
//     {
//     case WINHTTP_OPTION_CONTEXT_VALUE:
//     {
//         if (!buffer || *buflen < sizeof(DWORD_PTR))
//         {
//             *buflen = sizeof(DWORD_PTR);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         *(DWORD_PTR *)buffer = hdr->context;
//         *buflen = sizeof(DWORD_PTR);
//         return TRUE as BOOL;
//     }
//     default:
//         if (hdr->vtbl->query_option) ret = hdr->vtbl->query_option( hdr, option, buffer, buflen );
//         else
//         {
//             FIXME("unimplemented option %u\n", option);
//             SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//             return FALSE as BOOL;
//         }
//         break;
//     }
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpQueryOption (winhttp.@)
//  */
// BOOL WINAPI WinHttpQueryOption( HINTERNET handle, DWORD option, LPVOID buffer, LPDWORD buflen )
// {
//     BOOL ret = FALSE;
//     struct object_header *hdr;
//
//     TRACE("%p, %u, %p, %p\n", handle, option, buffer, buflen);
//
//     if (!(hdr = grab_object( handle )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE as BOOL;
//     }
//
//     ret = query_option( hdr, option, buffer, buflen );
//
//     release_object( hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static BOOL set_option( struct object_header *hdr, DWORD option, void *buffer, DWORD buflen )
// {
//     BOOL ret = TRUE;
//
//     if (!buffer && buflen)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//
//     switch (option)
//     {
//     case WINHTTP_OPTION_CONTEXT_VALUE:
//     {
//         if (buflen != sizeof(DWORD_PTR))
//         {
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//             return FALSE as BOOL;
//         }
//
//         hdr->context = *(DWORD_PTR *)buffer;
//         return TRUE as BOOL;
//     }
//     default:
//         if (hdr->vtbl->set_option) ret = hdr->vtbl->set_option( hdr, option, buffer, buflen );
//         else
//         {
//             FIXME("unimplemented option %u\n", option);
//             SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//             return FALSE as BOOL;
//         }
//         break;
//     }
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpSetOption (winhttp.@)
//  */
// BOOL WINAPI WinHttpSetOption( HINTERNET handle, DWORD option, LPVOID buffer, DWORD buflen )
// {
//     BOOL ret = FALSE;
//     struct object_header *hdr;
//
//     TRACE("%p, %u, %p, %u\n", handle, option, buffer, buflen);
//
//     if (!(hdr = grab_object( handle )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE as BOOL;
//     }
//
//     ret = set_option( hdr, option, buffer, buflen );
//
//     release_object( hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static char *get_computer_name( COMPUTER_NAME_FORMAT format )
// {
//     char *ret;
//     DWORD size = 0;
//
//     GetComputerNameExA( format, NULL, &size );
//     if (GetLastError() != ERROR_MORE_DATA) return NULL;
//     if (!(ret = heap_alloc( size ))) return NULL;
//     if (!GetComputerNameExA( format, ret, &size ))
//     {
//         heap_free( ret );
//         return NULL;
//     }
//     return ret;
// }
//
// static BOOL is_domain_suffix( const char *domain, const char *suffix )
// {
//     int len_domain = strlen( domain ), len_suffix = strlen( suffix );
//
//     if (len_suffix > len_domain) return FALSE as BOOL;
//     if (!_strnicmp( domain + len_domain - len_suffix, suffix, -1 )) return TRUE as BOOL;
//     return FALSE as BOOL;
// }
//
// static int reverse_lookup( const struct addrinfo *ai, char *hostname, size_t len )
// {
//     return getnameinfo( ai->ai_addr, ai->ai_addrlen, hostname, len, NULL, 0, 0 );
// }
//
// static WCHAR *build_wpad_url( const char *hostname, const struct addrinfo *ai )
// {
//     static const WCHAR httpW[] = {'h','t','t','p',':','/','/',0};
//     static const WCHAR wpadW[] = {'/','w','p','a','d','.','d','a','t',0};
//     char name[NI_MAXHOST];
//     WCHAR *ret, *p;
//     int len;
//
//     while (ai && ai->ai_family != AF_INET && ai->ai_family != AF_INET6) ai = ai->ai_next;
//     if (!ai) return NULL;
//
//     if (!reverse_lookup( ai, name, sizeof(name) )) hostname = name;
//
//     len = strlenW( httpW ) + strlen( hostname ) + strlenW( wpadW );
//     if (!(ret = p = GlobalAlloc( 0, (len + 1) * sizeof(WCHAR) ))) return NULL;
//     strcpyW( p, httpW );
//     p += strlenW( httpW );
//     while (*hostname) { *p++ = *hostname++; }
//     strcpyW( p, wpadW );
//     return ret;
// }
//
// static BOOL get_system_proxy_autoconfig_url( char *buf, DWORD buflen )
// {
// #if defined(MAC_OS_X_VERSION_10_6) && MAC_OS_X_VERSION_MAX_ALLOWED >= MAC_OS_X_VERSION_10_6
//     CFDictionaryRef settings = CFNetworkCopySystemProxySettings();
//     const void *ref;
//     BOOL ret = FALSE;
//
//     if (!settings) return FALSE as BOOL;
//
//     if (!(ref = CFDictionaryGetValue( settings, kCFNetworkProxiesProxyAutoConfigURLString )))
//     {
//         CFRelease( settings );
//         return FALSE as BOOL;
//     }
//     if (CFStringGetCString( ref, buf, buflen, kCFStringEncodingASCII ))
//     {
//         TRACE( "returning %s\n", debugstr_a(buf) );
//         ret = TRUE;
//     }
//     CFRelease( settings );
//     return ret;
// #else
//     static BOOL first = TRUE;
//     if (first)
//     {
//         FIXME( "no support on this platform\n" );
//         first = FALSE;
//     }
//     else
//         TRACE( "no support on this platform\n" );
//     return FALSE as BOOL;
// #endif
// }
//
// #define INTERNET_MAX_URL_LENGTH 2084
//
// /***********************************************************************
//  *          WinHttpDetectAutoProxyConfigUrl (winhttp.@)
//  */
// BOOL WINAPI WinHttpDetectAutoProxyConfigUrl( DWORD flags, LPWSTR *url )
// {
//     BOOL ret = FALSE;
//     char system_url[INTERNET_MAX_URL_LENGTH + 1];
//
//     TRACE("0x%08x, %p\n", flags, url);
//
//     if (!flags || !url)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//     if (get_system_proxy_autoconfig_url( system_url, sizeof(system_url) ))
//     {
//         WCHAR *urlW;
//
//         if (!(urlW = strdupAW( system_url ))) return FALSE as BOOL;
//         *url = urlW;
//         SetLastError( ERROR_SUCCESS );
//         return TRUE as BOOL;
//     }
//     if (flags & WINHTTP_AUTO_DETECT_TYPE_DHCP)
//     {
//         static int fixme_shown;
//         if (!fixme_shown++) FIXME("discovery via DHCP not supported\n");
//     }
//     if (flags & WINHTTP_AUTO_DETECT_TYPE_DNS_A)
//     {
//         char *fqdn, *domain, *p;
//
//         if (!(fqdn = get_computer_name( ComputerNamePhysicalDnsFullyQualified ))) return FALSE as BOOL;
//         if (!(domain = get_computer_name( ComputerNamePhysicalDnsDomain )))
//         {
//             heap_free( fqdn );
//             return FALSE as BOOL;
//         }
//         p = fqdn;
//         while ((p = strchr( p, '.' )) && is_domain_suffix( p + 1, domain ))
//         {
//             struct addrinfo *ai;
//             char *name;
//             int res;
//
//             if (!(name = heap_alloc( sizeof("wpad") + strlen(p) )))
//             {
//                 heap_free( fqdn );
//                 heap_free( domain );
//                 return FALSE as BOOL;
//             }
//             strcpy( name, "wpad" );
//             strcat( name, p );
//             res = getaddrinfo( name, NULL, NULL, &ai );
//             if (!res)
//             {
//                 *url = build_wpad_url( name, ai );
//                 freeaddrinfo( ai );
//                 if (*url)
//                 {
//                     TRACE("returning %s\n", debugstr_w(*url));
//                     heap_free( name );
//                     ret = TRUE;
//                     break;
//                 }
//             }
//             heap_free( name );
//             p++;
//         }
//         heap_free( domain );
//         heap_free( fqdn );
//     }
//     if (!ret)
//     {
//         SetLastError( ERROR_WINHTTP_AUTODETECTION_FAILED );
//         *url = NULL;
//     }
//     else SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static const WCHAR Connections[] = {
//     'S','o','f','t','w','a','r','e','\\',
//     'M','i','c','r','o','s','o','f','t','\\',
//     'W','i','n','d','o','w','s','\\',
//     'C','u','r','r','e','n','t','V','e','r','s','i','o','n','\\',
//     'I','n','t','e','r','n','e','t',' ','S','e','t','t','i','n','g','s','\\',
//     'C','o','n','n','e','c','t','i','o','n','s',0 };
// static const WCHAR WinHttpSettings[] = {
//     'W','i','n','H','t','t','p','S','e','t','t','i','n','g','s',0 };
// static const DWORD WINHTTP_SETTINGS_MAGIC = 0x18;
// static const DWORD WININET_SETTINGS_MAGIC = 0x46;
// static const DWORD PROXY_TYPE_DIRECT         = 1;
// static const DWORD PROXY_TYPE_PROXY          = 2;
// static const DWORD PROXY_USE_PAC_SCRIPT      = 4;
// static const DWORD PROXY_AUTODETECT_SETTINGS = 8;
//
// struct connection_settings_header
// {
//     DWORD magic;
//     DWORD unknown; /* always zero? */
//     DWORD flags;   /* one or more of PROXY_* */
// };
//
// static inline void copy_char_to_wchar_sz(const BYTE *src, DWORD len, WCHAR *dst)
// {
//     const BYTE *begin;
//
//     for (begin = src; src - begin < len; src++, dst++)
//         *dst = *src;
//     *dst = 0;
// }
//
// /***********************************************************************
//  *          WinHttpGetDefaultProxyConfiguration (winhttp.@)
//  */
// BOOL WINAPI WinHttpGetDefaultProxyConfiguration( WINHTTP_PROXY_INFO *info )
// {
//     LONG l;
//     HKEY key;
//     BOOL got_from_reg = FALSE, direct = TRUE;
//     char *envproxy;
//
//     TRACE("%p\n", info);
//
//     l = RegOpenKeyExW( HKEY_LOCAL_MACHINE, Connections, 0, KEY_READ, &key );
//     if (!l)
//     {
//         DWORD type, size = 0;
//
//         l = RegQueryValueExW( key, WinHttpSettings, NULL, &type, NULL, &size );
//         if (!l && type == REG_BINARY &&
//             size >= sizeof(struct connection_settings_header) + 2 * sizeof(DWORD))
//         {
//             BYTE *buf = heap_alloc( size );
//
//             if (buf)
//             {
//                 struct connection_settings_header *hdr =
//                     (struct connection_settings_header *)buf;
//                 DWORD *len = (DWORD *)(hdr + 1);
//
//                 l = RegQueryValueExW( key, WinHttpSettings, NULL, NULL, buf,
//                     &size );
//                 if (!l && hdr->magic == WINHTTP_SETTINGS_MAGIC &&
//                     hdr->unknown == 0)
//                 {
//                     if (hdr->flags & PROXY_TYPE_PROXY)
//                     {
//                        BOOL sane = FALSE;
//                        LPWSTR proxy = NULL;
//                        LPWSTR proxy_bypass = NULL;
//
//                         /* Sanity-check length of proxy string */
//                         if ((BYTE *)len - buf + *len <= size)
//                         {
//                             sane = TRUE;
//                             proxy = GlobalAlloc( 0, (*len + 1) * sizeof(WCHAR) );
//                             if (proxy)
//                                 copy_char_to_wchar_sz( (BYTE *)(len + 1), *len, proxy );
//                             len = (DWORD *)((BYTE *)(len + 1) + *len);
//                         }
//                         if (sane)
//                         {
//                             /* Sanity-check length of proxy bypass string */
//                             if ((BYTE *)len - buf + *len <= size)
//                             {
//                                 proxy_bypass = GlobalAlloc( 0, (*len + 1) * sizeof(WCHAR) );
//                                 if (proxy_bypass)
//                                     copy_char_to_wchar_sz( (BYTE *)(len + 1), *len, proxy_bypass );
//                             }
//                             else
//                             {
//                                 sane = FALSE;
//                                 GlobalFree( proxy );
//                                 proxy = NULL;
//                             }
//                         }
//                         info->lpszProxy = proxy;
//                         info->lpszProxyBypass = proxy_bypass;
//                         if (sane)
//                         {
//                             got_from_reg = TRUE;
//                             direct = FALSE;
//                             info->dwAccessType =
//                                 WINHTTP_ACCESS_TYPE_NAMED_PROXY;
//                             TRACE("http proxy (from registry) = %s, bypass = %s\n",
//                                 debugstr_w(info->lpszProxy),
//                                 debugstr_w(info->lpszProxyBypass));
//                         }
//                     }
//                 }
//                 heap_free( buf );
//             }
//         }
//         RegCloseKey( key );
//     }
//     if (!got_from_reg && (envproxy = getenv( "http_proxy" )))
//     {
//         char *colon, *http_proxy = NULL;
//
//         if (!(colon = strchr( envproxy, ':' ))) http_proxy = envproxy;
//         else
//         {
//             if (*(colon + 1) == '/' && *(colon + 2) == '/')
//             {
//                 /* It's a scheme, check that it's http */
//                 if (!strncmp( envproxy, "http://", 7 )) http_proxy = envproxy + 7;
//                 else WARN("unsupported scheme in $http_proxy: %s\n", envproxy);
//             }
//             else http_proxy = envproxy;
//         }
//
//         if (http_proxy && http_proxy[0])
//         {
//             WCHAR *http_proxyW;
//             int len;
//
//             len = MultiByteToWideChar( CP_UNIXCP, 0, http_proxy, -1, NULL, 0 );
//             if ((http_proxyW = GlobalAlloc( 0, len * sizeof(WCHAR))))
//             {
//                 MultiByteToWideChar( CP_UNIXCP, 0, http_proxy, -1, http_proxyW, len );
//                 direct = FALSE;
//                 info->dwAccessType = WINHTTP_ACCESS_TYPE_NAMED_PROXY;
//                 info->lpszProxy = http_proxyW;
//                 info->lpszProxyBypass = NULL;
//                 TRACE("http proxy (from environment) = %s\n", debugstr_w(info->lpszProxy));
//             }
//         }
//     }
//     if (direct)
//     {
//         info->dwAccessType    = WINHTTP_ACCESS_TYPE_NO_PROXY;
//         info->lpszProxy       = NULL;
//         info->lpszProxyBypass = NULL;
//     }
//     SetLastError( ERROR_SUCCESS );
//     return TRUE as BOOL;
// }
//
// /***********************************************************************
//  *          WinHttpGetIEProxyConfigForCurrentUser (winhttp.@)
//  */
// BOOL WINAPI WinHttpGetIEProxyConfigForCurrentUser( WINHTTP_CURRENT_USER_IE_PROXY_CONFIG *config )
// {
//     static const WCHAR settingsW[] =
//         {'D','e','f','a','u','l','t','C','o','n','n','e','c','t','i','o','n','S','e','t','t','i','n','g','s',0};
//     HKEY hkey = NULL;
//     struct connection_settings_header *hdr = NULL;
//     DWORD type, offset, len, size = 0;
//     BOOL ret = FALSE;
//
//     TRACE("%p\n", config);
//
//     if (!config)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//     memset( config, 0, sizeof(*config) );
//     config->fAutoDetect = TRUE;
//
//     if (RegOpenKeyExW( HKEY_CURRENT_USER, Connections, 0, KEY_READ, &hkey ) ||
//         RegQueryValueExW( hkey, settingsW, NULL, &type, NULL, &size ) ||
//         type != REG_BINARY || size < sizeof(struct connection_settings_header))
//     {
//         ret = TRUE;
//         goto done;
//     }
//     if (!(hdr = heap_alloc( size ))) goto done;
//     if (RegQueryValueExW( hkey, settingsW, NULL, &type, (BYTE *)hdr, &size ) ||
//         hdr->magic != WININET_SETTINGS_MAGIC)
//     {
//         ret = TRUE;
//         goto done;
//     }
//
//     config->fAutoDetect = (hdr->flags & PROXY_AUTODETECT_SETTINGS) != 0;
//     offset = sizeof(*hdr);
//     if (offset + sizeof(DWORD) > size) goto done;
//     len = *(DWORD *)((char *)hdr + offset);
//     offset += sizeof(DWORD);
//     if (len && hdr->flags & PROXY_TYPE_PROXY)
//     {
//         if (!(config->lpszProxy = GlobalAlloc( 0, (len + 1) * sizeof(WCHAR) ))) goto done;
//         copy_char_to_wchar_sz( (const BYTE *)hdr + offset , len, config->lpszProxy );
//     }
//     offset += len;
//     if (offset + sizeof(DWORD) > size) goto done;
//     len = *(DWORD *)((char *)hdr + offset);
//     offset += sizeof(DWORD);
//     if (len && (hdr->flags & PROXY_TYPE_PROXY))
//     {
//         if (!(config->lpszProxyBypass = GlobalAlloc( 0, (len + 1) * sizeof(WCHAR) ))) goto done;
//         copy_char_to_wchar_sz( (const BYTE *)hdr + offset , len, config->lpszProxyBypass );
//     }
//     offset += len;
//     if (offset + sizeof(DWORD) > size) goto done;
//     len = *(DWORD *)((char *)hdr + offset);
//     offset += sizeof(DWORD);
//     if (len && (hdr->flags & PROXY_USE_PAC_SCRIPT))
//     {
//         if (!(config->lpszAutoConfigUrl = GlobalAlloc( 0, (len + 1) * sizeof(WCHAR) ))) goto done;
//         copy_char_to_wchar_sz( (const BYTE *)hdr + offset , len, config->lpszAutoConfigUrl );
//     }
//     ret = TRUE;
//
// done:
//     RegCloseKey( hkey );
//     heap_free( hdr );
//     if (!ret)
//     {
//         GlobalFree( config->lpszAutoConfigUrl );
//         config->lpszAutoConfigUrl = NULL;
//         GlobalFree( config->lpszProxy );
//         config->lpszProxy = NULL;
//         GlobalFree( config->lpszProxyBypass );
//         config->lpszProxyBypass = NULL;
//     }
//     else SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static BOOL parse_script_result( const char *result, WINHTTP_PROXY_INFO *info )
// {
//     const char *p;
//     WCHAR *q;
//     int len;
//
//     info->dwAccessType    = WINHTTP_ACCESS_TYPE_NO_PROXY;
//     info->lpszProxy       = NULL;
//     info->lpszProxyBypass = NULL;
//
//     TRACE("%s\n", debugstr_a( result ));
//
//     p = result;
//     while (*p == ' ') p++;
//     len = strlen( p );
//     if (len >= 5 && !_strnicmp( p, "PROXY", sizeof("PROXY") - 1 ))
//     {
//         p += 5;
//         while (*p == ' ') p++;
//         if (!*p || *p == ';') return TRUE as BOOL;
//         if (!(info->lpszProxy = q = strdupAW( p ))) return FALSE as BOOL;
//         info->dwAccessType = WINHTTP_ACCESS_TYPE_NAMED_PROXY;
//         for (; *q; q++)
//         {
//             if (*q == ' ' || *q == ';')
//             {
//                 *q = 0;
//                 break;
//             }
//         }
//     }
//     return TRUE as BOOL;
// }
//
// static char *download_script( const WCHAR *url, DWORD *out_size )
// {
//     static const WCHAR typeW[] = {'*','/','*',0};
//     static const WCHAR *acceptW[] = {typeW, NULL};
//     HINTERNET ses, con = NULL, req = NULL;
//     WCHAR *hostname;
//     URL_COMPONENTSW uc;
//     DWORD status, size = sizeof(status), offset, to_read, bytes_read, flags = 0;
//     char *tmp, *buffer = NULL;
//
//     *out_size = 0;
//
//     memset( &uc, 0, sizeof(uc) );
//     uc.dwStructSize = sizeof(uc);
//     uc.dwHostNameLength = -1;
//     uc.dwUrlPathLength = -1;
//     if (!WinHttpCrackUrl( url, 0, 0, &uc )) return NULL;
//     if (!(hostname = heap_alloc( (uc.dwHostNameLength + 1) * sizeof(WCHAR) ))) return NULL;
//     memcpy( hostname, uc.lpszHostName, uc.dwHostNameLength * sizeof(WCHAR) );
//     hostname[uc.dwHostNameLength] = 0;
//
//     if (!(ses = WinHttpOpen( NULL, WINHTTP_ACCESS_TYPE_NO_PROXY, NULL, NULL, 0 ))) goto done;
//     if (!(con = WinHttpConnect( ses, hostname, uc.nPort, 0 ))) goto done;
//     if (uc.nScheme == INTERNET_SCHEME_HTTPS) flags |= WINHTTP_FLAG_SECURE;
//     if (!(req = WinHttpOpenRequest( con, NULL, uc.lpszUrlPath, NULL, NULL, acceptW, flags ))) goto done;
//     if (!WinHttpSendRequest( req, NULL, 0, NULL, 0, 0, 0 )) goto done;
//
//     if (!(WinHttpReceiveResponse( req, 0 ))) goto done;
//     if (!WinHttpQueryHeaders( req, WINHTTP_QUERY_STATUS_CODE|WINHTTP_QUERY_FLAG_NUMBER, NULL, &status,
//         &size, NULL ) || status != HTTP_STATUS_OK) goto done;
//
//     size = 4096;
//     if (!(buffer = heap_alloc( size ))) goto done;
//     to_read = size;
//     offset = 0;
//     for (;;)
//     {
//         if (!WinHttpReadData( req, buffer + offset, to_read, &bytes_read )) goto done;
//         if (!bytes_read) break;
//         to_read -= bytes_read;
//         offset += bytes_read;
//         *out_size += bytes_read;
//         if (!to_read)
//         {
//             to_read = size;
//             size *= 2;
//             if (!(tmp = heap_realloc( buffer, size ))) goto done;
//             buffer = tmp;
//         }
//     }
//
// done:
//     WinHttpCloseHandle( req );
//     WinHttpCloseHandle( con );
//     WinHttpCloseHandle( ses );
//     heap_free( hostname );
//     if (!buffer) SetLastError( ERROR_WINHTTP_UNABLE_TO_DOWNLOAD_SCRIPT );
//     return buffer;
// }
//
// struct AUTO_PROXY_SCRIPT_BUFFER
// {
//     DWORD dwStructSize;
//     LPSTR lpszScriptBuffer;
//     DWORD dwScriptBufferSize;
// };
//
// BOOL WINAPI InternetDeInitializeAutoProxyDll(LPSTR, DWORD);
// BOOL WINAPI InternetGetProxyInfo(LPCSTR, DWORD, LPSTR, DWORD, LPSTR *, LPDWORD);
// BOOL WINAPI InternetInitializeAutoProxyDll(DWORD, LPSTR, LPSTR, void *, struct AUTO_PROXY_SCRIPT_BUFFER *);
//
// static BOOL run_script( char *script, DWORD size, const WCHAR *url, WINHTTP_PROXY_INFO *info )
// {
//     BOOL ret;
//     char *result, *urlA;
//     DWORD len_result;
//     struct AUTO_PROXY_SCRIPT_BUFFER buffer;
//     URL_COMPONENTSW uc;
//
//     buffer.dwStructSize = sizeof(buffer);
//     buffer.lpszScriptBuffer = script;
//     buffer.dwScriptBufferSize = size;
//
//     if (!(urlA = strdupWA( url ))) return FALSE as BOOL;
//     if (!(ret = InternetInitializeAutoProxyDll( 0, NULL, NULL, NULL, &buffer )))
//     {
//         heap_free( urlA );
//         return FALSE as BOOL;
//     }
//
//     memset( &uc, 0, sizeof(uc) );
//     uc.dwStructSize = sizeof(uc);
//     uc.dwHostNameLength = -1;
//
//     if (WinHttpCrackUrl( url, 0, 0, &uc ))
//     {
//         char *hostnameA = strdupWA_sized( uc.lpszHostName, uc.dwHostNameLength );
//
//         if ((ret = InternetGetProxyInfo( urlA, strlen(urlA),
//                         hostnameA, strlen(hostnameA), &result, &len_result )))
//         {
//             ret = parse_script_result( result, info );
//             heap_free( result );
//         }
//
//         heap_free( hostnameA );
//     }
//     heap_free( urlA );
//     return InternetDeInitializeAutoProxyDll( NULL, 0 );
// }
//
// /* PAC lookup shared by WinHttpGetProxyForUrl and the proxy resolver. */
// static BOOL get_proxy_for_url( const WCHAR *url, WINHTTP_AUTOPROXY_OPTIONS *options, WINHTTP_PROXY_INFO *info )
// {
//     WCHAR *detected_pac_url = NULL;
//     const WCHAR *pac_url;
//     char *script;
//     DWORD size;
//     BOOL ret = FALSE;
//
//     if (!url || !options || !info ||
//         !(options->dwFlags & (WINHTTP_AUTOPROXY_AUTO_DETECT|WINHTTP_AUTOPROXY_CONFIG_URL)) ||
//         ((options->dwFlags & WINHTTP_AUTOPROXY_AUTO_DETECT) && !options->dwAutoDetectFlags) ||
//         ((options->dwFlags & WINHTTP_AUTOPROXY_AUTO_DETECT) &&
//          (options->dwFlags & WINHTTP_AUTOPROXY_CONFIG_URL)))
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//     if (options->dwFlags & WINHTTP_AUTOPROXY_AUTO_DETECT &&
//         !WinHttpDetectAutoProxyConfigUrl( options->dwAutoDetectFlags, &detected_pac_url ))
//         goto done;
//
//     if (options->dwFlags & WINHTTP_AUTOPROXY_CONFIG_URL) pac_url = options->lpszAutoConfigUrl;
//     else pac_url = detected_pac_url;
//
//     if ((script = download_script( pac_url, &size )))
//     {
//         ret = run_script( script, size, url, info );
//         heap_free( script );
//     }
//
// done:
//     GlobalFree( detected_pac_url );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpGetProxyForUrl (winhttp.@)
//  */
// BOOL WINAPI WinHttpGetProxyForUrl( HINTERNET hsession, LPCWSTR url, WINHTTP_AUTOPROXY_OPTIONS *options,
//                                    WINHTTP_PROXY_INFO *info )
// {
//     struct session *session;
//     BOOL ret;
//
//     TRACE("%p, %s, %p, %p\n", hsession, debugstr_w(url), options, info);
//
//     if (!(session = (struct session *)grab_object( hsession )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE as BOOL;
//     }
//     if (session->hdr.type != WINHTTP_HANDLE_TYPE_SESSION)
//     {
//         release_object( &session->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE as BOOL;
//     }
//     ret = get_proxy_for_url( url, options, info );
//     release_object( &session->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// /* ---- proxy resolver (WinHttpCreateProxyResolver & friends, Vista+) ----------------------
//  *
//  * Wine's own versions of these four APIs are stubs that fail with
//  * ERROR_WINHTTP_AUTO_PROXY_SERVICE_ERROR, so this is a real implementation on top of the
//  * module's PAC machinery (get_proxy_for_url).  The Windows contract:
//  *   WinHttpCreateProxyResolver  - child handle of a session
//  *   WinHttpGetProxyForUrlEx     - starts an ASYNCHRONOUS lookup (needs a WINHTTP_FLAG_ASYNC
//  *                                 session), returns ERROR_IO_PENDING, and signals
//  *                                 WINHTTP_CALLBACK_STATUS_GETPROXYFORURL_COMPLETE on the
//  *                                 handle's status callback (inherited from the session)
//  *   WinHttpGetProxyResult       - after completion: the ordered proxy entry list, or the error
//  *   WinHttpFreeProxyResult      - releases that list
//  * Divergences: the lookup runs on one short-lived thread per request; the options flags that
//  * only tune Windows' autoproxy service (RUN_*PROCESS, NO_CACHE_*, SORT_RESULTS, ALLOW_CM,
//  * fAutoLogonIfChallenged) are accepted and ignored; PAC results are limited to what
//  * parse_script_result reports (the first PROXY entry, or DIRECT).
//  */
//
// #ifndef WINHTTP_HANDLE_TYPE_PROXY_RESOLVER
// #define WINHTTP_HANDLE_TYPE_PROXY_RESOLVER 4
// #endif
//
// enum resolver_state { RESOLVER_IDLE, RESOLVER_PENDING, RESOLVER_DONE };
//
// struct proxy_resolver
// {
//     struct object_header hdr;
//     struct session *session;
//     CRITICAL_SECTION cs;
//     enum resolver_state state;
//     DWORD error;                    /* outcome of the finished lookup */
//     WINHTTP_PROXY_RESULT result;    /* entries of the finished lookup (GlobalAlloc'd) */
// };
//
// struct resolve_work
// {
//     struct proxy_resolver *resolver;
//     WCHAR *url;
//     WINHTTP_AUTOPROXY_OPTIONS options;
//     WCHAR *config_url;
// };
//
// static void free_proxy_result( WINHTTP_PROXY_RESULT *result )
// {
//     DWORD i;
//
//     if (!result) return;
//     for (i = 0; i < result->cEntries; i++) GlobalFree( result->pEntries[i].pwszProxy );
//     GlobalFree( result->pEntries );
//     result->cEntries = 0;
//     result->pEntries = NULL;
// }
//
// /***********************************************************************
//  *          WinHttpFreeProxyResult (winhttp.@)
//  */
// void WINAPI WinHttpFreeProxyResult( WINHTTP_PROXY_RESULT *result )
// {
//     TRACE("%p\n", result);
//     free_proxy_result( result );
// }
//
// static WCHAR *globaldup_sized( const WCHAR *src, DWORD len )
// {
//     WCHAR *dst = GlobalAlloc( 0, (len + 1) * sizeof(WCHAR) );
//     if (dst)
//     {
//         memcpy( dst, src, len * sizeof(WCHAR) );
//         dst[len] = 0;
//     }
//     return dst;
// }
//
// static DWORD copy_proxy_result( const WINHTTP_PROXY_RESULT *src, WINHTTP_PROXY_RESULT *dst )
// {
//     DWORD i;
//
//     dst->cEntries = 0;
//     dst->pEntries = NULL;
//     if (!src->cEntries) return ERROR_SUCCESS;
//     if (!(dst->pEntries = GlobalAlloc( GMEM_ZEROINIT, src->cEntries * sizeof(*dst->pEntries) )))
//         return ERROR_OUTOFMEMORY;
//     dst->cEntries = src->cEntries;
//     for (i = 0; i < src->cEntries; i++)
//     {
//         dst->pEntries[i] = src->pEntries[i];
//         dst->pEntries[i].pwszProxy = NULL;
//         if (src->pEntries[i].pwszProxy &&
//             !(dst->pEntries[i].pwszProxy = globaldup_sized( src->pEntries[i].pwszProxy,
//                                                             strlenW( src->pEntries[i].pwszProxy ) )))
//         {
//             free_proxy_result( dst );
//             return ERROR_OUTOFMEMORY;
//         }
//     }
//     return ERROR_SUCCESS;
// }
//
// /* Turns a WinHTTP proxy list ("host:port", "http://host:port", "http=h1:p1;https=h2:p2",
//  * separated by ';' or white space) into result entries for a URL of scheme `scheme`.  A list
//  * that yields nothing for this URL scheme means "go direct". */
// static DWORD proxy_list_to_result( INTERNET_SCHEME scheme, const WCHAR *list, WINHTTP_PROXY_RESULT *result )
// {
//     static const WCHAR httpW[] = {'h','t','t','p',0};
//     static const WCHAR httpsW[] = {'h','t','t','p','s',0};
//     static const WCHAR http_prefixW[] = {'h','t','t','p',':','/','/',0};
//     static const WCHAR https_prefixW[] = {'h','t','t','p','s',':','/','/',0};
//     const WCHAR *p, *end;
//     DWORD max_entries = 1, n = 0;
//
//     for (p = list; *p; p++) if (*p == ';' || *p == ' ' || *p == '\t') max_entries++;
//     if (!(result->pEntries = GlobalAlloc( GMEM_ZEROINIT, max_entries * sizeof(*result->pEntries) )))
//         return ERROR_OUTOFMEMORY;
//
//     p = list;
//     while (*p)
//     {
//         const WCHAR *tok, *host, *colon, *eq, *slash;
//         INTERNET_SCHEME proxy_scheme = INTERNET_SCHEME_HTTP;
//         DWORD port, host_len;
//         BOOL specific = FALSE;
//
//         while (*p == ';' || *p == ' ' || *p == '\t') p++;
//         if (!*p) break;
//         tok = p;
//         for (end = p; *end && *end != ';' && *end != ' ' && *end != '\t'; end++) ;
//         p = end;
//
//         /* "scheme=proxy": only the entry for the URL's own scheme applies */
//         eq = tok;
//         while (eq < end && *eq != '=' && *eq != ':' && *eq != '/') eq++;
//         if (eq < end && *eq == '=')
//         {
//             DWORD plen = eq - tok;
//             if (plen == 4 && !strncmpiW( tok, httpW, 4 )) specific = (scheme == INTERNET_SCHEME_HTTP);
//             else if (plen == 5 && !strncmpiW( tok, httpsW, 5 )) specific = (scheme == INTERNET_SCHEME_HTTPS);
//             if (!specific) continue;          /* ftp=, socks=, or another scheme's proxy */
//             tok = eq + 1;
//         }
//         if (end - tok >= 8 && !strncmpiW( tok, https_prefixW, 8 ))
//         {
//             proxy_scheme = INTERNET_SCHEME_HTTPS;
//             tok += 8;
//         }
//         else if (end - tok >= 7 && !strncmpiW( tok, http_prefixW, 7 )) tok += 7;
//
//         host = tok;
//         slash = host;
//         while (slash < end && *slash != '/') slash++;       /* drop any trailing path */
//         colon = NULL;
//         if (*host == '[')                                   /* [IPv6]:port */
//         {
//             const WCHAR *rb = host;
//             while (rb < slash && *rb != ']') rb++;
//             if (rb < slash && rb + 1 < slash && rb[1] == ':') colon = rb + 1;
//         }
//         else
//         {
//             const WCHAR *c;
//             for (c = host; c < slash; c++) if (*c == ':') colon = c;
//         }
//         host_len = (colon ? colon : slash) - host;
//         if (!host_len) continue;
//
//         port = (proxy_scheme == INTERNET_SCHEME_HTTPS) ? 443 : 80;
//         if (colon && colon + 1 < slash)
//         {
//             const WCHAR *c;
//             DWORD v = 0;
//             for (c = colon + 1; c < slash && *c >= '0' && *c <= '9' && v < 65536; c++) v = v * 10 + (*c - '0');
//             if (c != slash || v == 0 || v > 65535) continue;    /* malformed port */
//             port = v;
//         }
//         if (!(result->pEntries[n].pwszProxy = globaldup_sized( host, host_len )))
//         {
//             result->cEntries = n;
//             free_proxy_result( result );
//             return ERROR_OUTOFMEMORY;
//         }
//         result->pEntries[n].fProxy = TRUE;
//         result->pEntries[n].fBypass = FALSE;
//         result->pEntries[n].ProxyScheme = proxy_scheme;
//         result->pEntries[n].ProxyPort = port;
//         n++;
//     }
//     result->cEntries = n;
//     if (!n)
//     {
//         /* nothing applies to this URL: direct */
//         result->cEntries = 1;
//         result->pEntries[0].fProxy = FALSE;
//     }
//     return ERROR_SUCCESS;
// }
//
// static DWORD direct_result( BOOL bypassed, WINHTTP_PROXY_RESULT *result )
// {
//     if (!(result->pEntries = GlobalAlloc( GMEM_ZEROINIT, sizeof(*result->pEntries) ))) return ERROR_OUTOFMEMORY;
//     result->cEntries = 1;
//     result->pEntries[0].fProxy = FALSE;
//     result->pEntries[0].fBypass = bypassed;
//     return ERROR_SUCCESS;
// }
//
// /* Runs one lookup.  On ERROR_SUCCESS `result` holds the entries. */
// static DWORD resolve_proxy_for_url( struct session *session, const WCHAR *url,
//                                     WINHTTP_AUTOPROXY_OPTIONS *options, WINHTTP_PROXY_RESULT *result )
// {
//     WINHTTP_PROXY_INFO info;
//     URL_COMPONENTSW uc;
//     INTERNET_SCHEME scheme = INTERNET_SCHEME_HTTP;
//     WCHAR *host = NULL;
//     DWORD err = ERROR_SUCCESS;
//
//     memset( result, 0, sizeof(*result) );
//     memset( &uc, 0, sizeof(uc) );
//     uc.dwStructSize = sizeof(uc);
//     uc.dwHostNameLength = -1;
//     if (!WinHttpCrackUrl( url, 0, 0, &uc )) return GetLastError();
//     scheme = uc.nScheme;
//     if (!(host = globaldup_sized( uc.lpszHostName, uc.dwHostNameLength ))) return ERROR_OUTOFMEMORY;
//
//     if (options->dwFlags & (WINHTTP_AUTOPROXY_AUTO_DETECT|WINHTTP_AUTOPROXY_CONFIG_URL))
//     {
//         memset( &info, 0, sizeof(info) );
//         if (get_proxy_for_url( url, options, &info ))
//         {
//             if (info.dwAccessType == WINHTTP_ACCESS_TYPE_NAMED_PROXY && info.lpszProxy)
//                 err = proxy_list_to_result( scheme, info.lpszProxy, result );
//             else
//                 err = direct_result( FALSE, result );
//             heap_free( (WCHAR *)info.lpszProxy );
//             heap_free( (WCHAR *)info.lpszProxyBypass );
//             GlobalFree( host );
//             return err;
//         }
//         err = GetLastError();
//         if (!err) err = ERROR_WINHTTP_AUTO_PROXY_SERVICE_ERROR;
//         if (!(options->dwFlags & WINHTTP_AUTOPROXY_ALLOW_STATIC)) goto done;
//         err = ERROR_SUCCESS;
//     }
//
//     /* static settings of the session (explicit proxy or the WinHTTP default) */
//     if (session->access == WINHTTP_ACCESS_TYPE_NAMED_PROXY && session->proxy_server)
//     {
//         if (should_bypass_proxy( session, host )) err = direct_result( TRUE, result );
//         else err = proxy_list_to_result( scheme, session->proxy_server, result );
//     }
//     else err = direct_result( FALSE, result );
//
// done:
//     GlobalFree( host );
//     return err;
// }
//
// static void proxy_resolver_destroy( struct object_header *hdr )
// {
//     struct proxy_resolver *resolver = (struct proxy_resolver *)hdr;
//
//     TRACE("%p\n", resolver);
//
//     free_proxy_result( &resolver->result );
//     release_object( &resolver->session->hdr );
//     resolver->cs.DebugInfo->Spare[0] = 0;
//     DeleteCriticalSection( &resolver->cs );
//     heap_free( resolver );
// }
//
// static BOOL proxy_resolver_query_option( struct object_header *hdr, DWORD option, void *buffer, DWORD *buflen )
// {
//     FIXME("unimplemented option %u\n", option);
//     SetLastError( ERROR_WINHTTP_INVALID_OPTION );
//     return FALSE as BOOL;
// }
//
// static BOOL proxy_resolver_set_option( struct object_header *hdr, DWORD option, void *buffer, DWORD buflen )
// {
//     FIXME("unimplemented option %u\n", option);
//     SetLastError( ERROR_WINHTTP_INVALID_OPTION );
//     return FALSE as BOOL;
// }
//
// static const struct object_vtbl proxy_resolver_vtbl =
// {
//     proxy_resolver_destroy,
//     proxy_resolver_query_option,
//     proxy_resolver_set_option
// };
//
// /***********************************************************************
//  *          WinHttpCreateProxyResolver (winhttp.@)
//  */
// DWORD WINAPI WinHttpCreateProxyResolver( HINTERNET hsession, HINTERNET *hresolver )
// {
//     struct proxy_resolver *resolver;
//     struct session *session;
//     HINTERNET handle = NULL;
//     DWORD ret = ERROR_SUCCESS;
//
//     TRACE("%p, %p\n", hsession, hresolver);
//
//     if (!hresolver) return ERROR_INVALID_PARAMETER;
//     *hresolver = NULL;
//
//     if (!(session = (struct session *)grab_object( hsession ))) return ERROR_INVALID_HANDLE;
//     if (session->hdr.type != WINHTTP_HANDLE_TYPE_SESSION)
//     {
//         release_object( &session->hdr );
//         return ERROR_WINHTTP_INCORRECT_HANDLE_TYPE;
//     }
//     if (!(resolver = heap_alloc_zero( sizeof(*resolver) )))
//     {
//         release_object( &session->hdr );
//         return ERROR_OUTOFMEMORY;
//     }
//     resolver->hdr.type = WINHTTP_HANDLE_TYPE_PROXY_RESOLVER;
//     resolver->hdr.vtbl = &proxy_resolver_vtbl;
//     resolver->hdr.refs = 1;
//     resolver->hdr.flags = session->hdr.flags;
//     resolver->hdr.callback = session->hdr.callback;
//     resolver->hdr.notify_mask = session->hdr.notify_mask;
//     resolver->hdr.context = session->hdr.context;
//     resolver->hdr.redirect_policy = session->hdr.redirect_policy;
//     list_init( &resolver->hdr.children );
//     InitializeCriticalSection( &resolver->cs );
//     resolver->cs.DebugInfo->Spare[0] = (DWORD_PTR)(__FILE__ ": proxy_resolver.cs");
//     resolver->state = RESOLVER_IDLE;
//
//     addref_object( &session->hdr );
//     resolver->session = session;
//     list_add_head( &session->hdr.children, &resolver->hdr.entry );
//
//     if (!(handle = alloc_handle( &resolver->hdr ))) ret = ERROR_OUTOFMEMORY;
//     else
//     {
//         resolver->hdr.handle = handle;
//         send_callback( &session->hdr, WINHTTP_CALLBACK_STATUS_HANDLE_CREATED, &handle, sizeof(handle) );
//         *hresolver = handle;
//     }
//
//     release_object( &resolver->hdr );
//     release_object( &session->hdr );
//     TRACE("returning %p (%u)\n", handle, ret);
//     return ret;
// }
//
// static DWORD __stdcall resolve_proc( void *arg )
// {
//     struct resolve_work *work = arg;
//     struct proxy_resolver *resolver = work->resolver;
//     WINHTTP_PROXY_RESULT result;
//     DWORD err;
//
//     err = resolve_proxy_for_url( resolver->session, work->url, &work->options, &result );
//
//     EnterCriticalSection( &resolver->cs );
//     free_proxy_result( &resolver->result );
//     resolver->result = result;
//     resolver->error = err;
//     resolver->state = RESOLVER_DONE;
//     LeaveCriticalSection( &resolver->cs );
//
//     /* the outcome (or the error) is fetched with WinHttpGetProxyResult */
//     send_callback( &resolver->hdr, WINHTTP_CALLBACK_STATUS_GETPROXYFORURL_COMPLETE, NULL, 0 );
//
//     release_object( &resolver->hdr );
//     heap_free( work->url );
//     heap_free( work->config_url );
//     heap_free( work );
//     return 0;
// }
//
// /***********************************************************************
//  *          WinHttpGetProxyForUrlEx (winhttp.@)
//  */
// DWORD WINAPI WinHttpGetProxyForUrlEx( HINTERNET hresolver, const WCHAR *url, WINHTTP_AUTOPROXY_OPTIONS *options,
//                                       DWORD_PTR ctx )
// {
//     struct proxy_resolver *resolver;
//     struct resolve_work *work;
//     HANDLE thread;
//     DWORD flags, ret;
//
//     TRACE("%p, %s, %p, %lx\n", hresolver, debugstr_w(url), options, ctx);
//
//     if (!(resolver = (struct proxy_resolver *)grab_object( hresolver ))) return ERROR_INVALID_HANDLE;
//     if (resolver->hdr.type != WINHTTP_HANDLE_TYPE_PROXY_RESOLVER)
//     {
//         release_object( &resolver->hdr );
//         return ERROR_WINHTTP_INCORRECT_HANDLE_TYPE;
//     }
//     if (!url || !options) goto invalid;
//     flags = options->dwFlags;
//     if (!(flags & (WINHTTP_AUTOPROXY_AUTO_DETECT|WINHTTP_AUTOPROXY_CONFIG_URL|WINHTTP_AUTOPROXY_ALLOW_STATIC)) ||
//         ((flags & WINHTTP_AUTOPROXY_AUTO_DETECT) && !options->dwAutoDetectFlags) ||
//         ((flags & WINHTTP_AUTOPROXY_AUTO_DETECT) && (flags & WINHTTP_AUTOPROXY_CONFIG_URL)) ||
//         ((flags & WINHTTP_AUTOPROXY_CONFIG_URL) && !options->lpszAutoConfigUrl))
//         goto invalid;
//     if (!(resolver->hdr.flags & WINHTTP_FLAG_ASYNC))
//     {
//         /* the resolver reports through the status callback, which only async sessions have */
//         release_object( &resolver->hdr );
//         return ERROR_WINHTTP_INCORRECT_HANDLE_TYPE;
//     }
//
//     if (!(work = heap_alloc_zero( sizeof(*work) )))
//     {
//         release_object( &resolver->hdr );
//         return ERROR_OUTOFMEMORY;
//     }
//     work->options = *options;
//     if (!(work->url = strdupW( url )) ||
//         (options->lpszAutoConfigUrl && !(work->config_url = strdupW( options->lpszAutoConfigUrl ))))
//     {
//         heap_free( work->url );
//         heap_free( work );
//         release_object( &resolver->hdr );
//         return ERROR_OUTOFMEMORY;
//     }
//     work->options.lpszAutoConfigUrl = work->config_url;
//     work->resolver = resolver;     /* keeps the reference grab_object took */
//
//     EnterCriticalSection( &resolver->cs );
//     if (resolver->state == RESOLVER_PENDING)
//     {
//         LeaveCriticalSection( &resolver->cs );
//         ret = ERROR_WINHTTP_INCORRECT_HANDLE_STATE;   /* one lookup at a time */
//         goto fail;
//     }
//     free_proxy_result( &resolver->result );
//     resolver->error = ERROR_SUCCESS;
//     resolver->state = RESOLVER_PENDING;
//     resolver->hdr.context = ctx;
//     LeaveCriticalSection( &resolver->cs );
//
//     if (!(thread = CreateThread( NULL, 0, resolve_proc, work, 0, NULL )))
//     {
//         ret = GetLastError();
//         EnterCriticalSection( &resolver->cs );
//         resolver->state = RESOLVER_IDLE;
//         LeaveCriticalSection( &resolver->cs );
//         goto fail;
//     }
//     CloseHandle( thread );
//     return ERROR_IO_PENDING;
//
// fail:
//     heap_free( work->url );
//     heap_free( work->config_url );
//     heap_free( work );
//     release_object( &resolver->hdr );
//     return ret;
//
// invalid:
//     release_object( &resolver->hdr );
//     return ERROR_INVALID_PARAMETER;
// }
//
// /***********************************************************************
//  *          WinHttpGetProxyResult (winhttp.@)
//  */
// DWORD WINAPI WinHttpGetProxyResult( HINTERNET hresolver, WINHTTP_PROXY_RESULT *result )
// {
//     struct proxy_resolver *resolver;
//     DWORD ret;
//
//     TRACE("%p, %p\n", hresolver, result);
//
//     if (!(resolver = (struct proxy_resolver *)grab_object( hresolver ))) return ERROR_INVALID_HANDLE;
//     if (resolver->hdr.type != WINHTTP_HANDLE_TYPE_PROXY_RESOLVER)
//     {
//         release_object( &resolver->hdr );
//         return ERROR_WINHTTP_INCORRECT_HANDLE_TYPE;
//     }
//     if (!result)
//     {
//         release_object( &resolver->hdr );
//         return ERROR_INVALID_PARAMETER;
//     }
//
//     EnterCriticalSection( &resolver->cs );
//     switch (resolver->state)
//     {
//     case RESOLVER_DONE:
//         if (resolver->error) ret = resolver->error;
//         else ret = copy_proxy_result( &resolver->result, result );
//         break;
//     case RESOLVER_PENDING:
//         ret = ERROR_IO_PENDING;
//         break;
//     default:    /* no GetProxyForUrlEx was issued on this handle */
//         ret = ERROR_WINHTTP_INCORRECT_HANDLE_STATE;
//         break;
//     }
//     LeaveCriticalSection( &resolver->cs );
//     release_object( &resolver->hdr );
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpSetDefaultProxyConfiguration (winhttp.@)
//  */
// BOOL WINAPI WinHttpSetDefaultProxyConfiguration( WINHTTP_PROXY_INFO *info )
// {
//     LONG l;
//     HKEY key;
//     BOOL ret = FALSE;
//     const WCHAR *src;
//
//     TRACE("%p\n", info);
//
//     if (!info)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//     switch (info->dwAccessType)
//     {
//     case WINHTTP_ACCESS_TYPE_NO_PROXY:
//         break;
//     case WINHTTP_ACCESS_TYPE_NAMED_PROXY:
//         if (!info->lpszProxy)
//         {
//             SetLastError( ERROR_INVALID_PARAMETER );
//             return FALSE as BOOL;
//         }
//         /* Only ASCII characters are allowed */
//         for (src = info->lpszProxy; *src; src++)
//             if (*src > 0x7f)
//             {
//                 SetLastError( ERROR_INVALID_PARAMETER );
//                 return FALSE as BOOL;
//             }
//         if (info->lpszProxyBypass)
//         {
//             for (src = info->lpszProxyBypass; *src; src++)
//                 if (*src > 0x7f)
//                 {
//                     SetLastError( ERROR_INVALID_PARAMETER );
//                     return FALSE as BOOL;
//                 }
//         }
//         break;
//     default:
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//
//     l = RegCreateKeyExW( HKEY_LOCAL_MACHINE, Connections, 0, NULL, 0,
//         KEY_WRITE, NULL, &key, NULL );
//     if (!l)
//     {
//         DWORD size = sizeof(struct connection_settings_header) + 2 * sizeof(DWORD);
//         BYTE *buf;
//
//         if (info->dwAccessType == WINHTTP_ACCESS_TYPE_NAMED_PROXY)
//         {
//             size += strlenW( info->lpszProxy );
//             if (info->lpszProxyBypass)
//                 size += strlenW( info->lpszProxyBypass );
//         }
//         buf = heap_alloc( size );
//         if (buf)
//         {
//             struct connection_settings_header *hdr =
//                 (struct connection_settings_header *)buf;
//             DWORD *len = (DWORD *)(hdr + 1);
//
//             hdr->magic = WINHTTP_SETTINGS_MAGIC;
//             hdr->unknown = 0;
//             if (info->dwAccessType == WINHTTP_ACCESS_TYPE_NAMED_PROXY)
//             {
//                 BYTE *dst;
//
//                 hdr->flags = PROXY_TYPE_PROXY;
//                 *len++ = strlenW( info->lpszProxy );
//                 for (dst = (BYTE *)len, src = info->lpszProxy; *src;
//                     src++, dst++)
//                     *dst = *src;
//                 len = (DWORD *)dst;
//                 if (info->lpszProxyBypass)
//                 {
//                     *len++ = strlenW( info->lpszProxyBypass );
//                     for (dst = (BYTE *)len, src = info->lpszProxyBypass; *src;
//                         src++, dst++)
//                         *dst = *src;
//                 }
//                 else
//                     *len++ = 0;
//             }
//             else
//             {
//                 hdr->flags = PROXY_TYPE_DIRECT;
//                 *len++ = 0;
//                 *len++ = 0;
//             }
//             l = RegSetValueExW( key, WinHttpSettings, 0, REG_BINARY, buf, size );
//             if (!l)
//                 ret = TRUE;
//             heap_free( buf );
//         }
//         RegCloseKey( key );
//     }
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpSetStatusCallback (winhttp.@)
//  */
// WINHTTP_STATUS_CALLBACK WINAPI WinHttpSetStatusCallback( HINTERNET handle, WINHTTP_STATUS_CALLBACK callback,
//                                                          DWORD flags, DWORD_PTR reserved )
// {
//     struct object_header *hdr;
//     WINHTTP_STATUS_CALLBACK ret;
//
//     TRACE("%p, %p, 0x%08x, 0x%lx\n", handle, callback, flags, reserved);
//
//     if (!(hdr = grab_object( handle )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return WINHTTP_INVALID_STATUS_CALLBACK;
//     }
//     ret = hdr->callback;
//     hdr->callback = callback;
//     hdr->notify_mask = flags;
//
//     release_object( hdr );
//     SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpSetTimeouts (winhttp.@)
//  */
// BOOL WINAPI WinHttpSetTimeouts( HINTERNET handle, int resolve, int connect, int send, int receive )
// {
//     BOOL ret = TRUE;
//     struct object_header *hdr;
//
//     TRACE("%p, %d, %d, %d, %d\n", handle, resolve, connect, send, receive);
//
//     if (resolve < -1 || connect < -1 || send < -1 || receive < -1)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//
//     if (!(hdr = grab_object( handle )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE as BOOL;
//     }
//
//     switch(hdr->type)
//     {
//     case WINHTTP_HANDLE_TYPE_REQUEST:
//     {
//         struct request *request = (struct request *)hdr;
//         request->connect_timeout = connect;
//
//         if (resolve < 0) resolve = 0;
//         request->resolve_timeout = resolve;
//
//         if (send < 0) send = 0;
//         request->send_timeout = send;
//
//         if (receive < 0) receive = 0;
//         request->receive_timeout = receive;
//
//         if (request->netconn)
//         {
//             if (netconn_set_timeout( request->netconn, TRUE, send )) ret = FALSE;
//             if (netconn_set_timeout( request->netconn, FALSE, receive )) ret = FALSE;
//         }
//         break;
//     }
//     case WINHTTP_HANDLE_TYPE_SESSION:
//     {
//         struct session *session = (struct session *)hdr;
//         session->connect_timeout = connect;
//
//         if (resolve < 0) resolve = 0;
//         session->resolve_timeout = resolve;
//
//         if (send < 0) send = 0;
//         session->send_timeout = send;
//
//         if (receive < 0) receive = 0;
//         session->receive_timeout = receive;
//         break;
//     }
//     default:
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         ret = FALSE;
//     }
//     release_object( hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static const WCHAR wkday[7][4] =
//     {{'S','u','n', 0}, {'M','o','n', 0}, {'T','u','e', 0}, {'W','e','d', 0},
//      {'T','h','u', 0}, {'F','r','i', 0}, {'S','a','t', 0}};
// static const WCHAR month[12][4] =
//     {{'J','a','n', 0}, {'F','e','b', 0}, {'M','a','r', 0}, {'A','p','r', 0},
//      {'M','a','y', 0}, {'J','u','n', 0}, {'J','u','l', 0}, {'A','u','g', 0},
//      {'S','e','p', 0}, {'O','c','t', 0}, {'N','o','v', 0}, {'D','e','c', 0}};
//
// /***********************************************************************
//  *           WinHttpTimeFromSystemTime (WININET.@)
//  */
// BOOL WINAPI WinHttpTimeFromSystemTime( const SYSTEMTIME *time, LPWSTR string )
// {
//     static const WCHAR format[] =
//         {'%','s',',',' ','%','0','2','d',' ','%','s',' ','%','4','d',' ','%','0',
//          '2','d',':','%','0','2','d',':','%','0','2','d',' ','G','M','T', 0};
//
//     TRACE("%p, %p\n", time, string);
//
//     if (!time || !string)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//
//     sprintfW( string, format,
//               wkday[time->wDayOfWeek],
//               time->wDay,
//               month[time->wMonth - 1],
//               time->wYear,
//               time->wHour,
//               time->wMinute,
//               time->wSecond );
//
//     SetLastError( ERROR_SUCCESS );
//     return TRUE as BOOL;
// }
//
// /***********************************************************************
//  *           WinHttpTimeToSystemTime (WININET.@)
//  */
// BOOL WINAPI WinHttpTimeToSystemTime( LPCWSTR string, SYSTEMTIME *time )
// {
//     unsigned int i;
//     const WCHAR *s = string;
//     WCHAR *end;
//
//     TRACE("%s, %p\n", debugstr_w(string), time);
//
//     if (!string || !time)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE as BOOL;
//     }
//
//     /* Windows does this too */
//     GetSystemTime( time );
//
//     /*  Convert an RFC1123 time such as 'Fri, 07 Jan 2005 12:06:35 GMT' into
//      *  a SYSTEMTIME structure.
//      */
//
//     SetLastError( ERROR_SUCCESS );
//
//     while (*s && !isalphaW( *s )) s++;
//     if (s[0] == '\0' || s[1] == '\0' || s[2] == '\0') return TRUE as BOOL;
//     time->wDayOfWeek = 7;
//
//     for (i = 0; i < 7; i++)
//     {
//         if (toupperW( wkday[i][0] ) == toupperW( s[0] ) &&
//             toupperW( wkday[i][1] ) == toupperW( s[1] ) &&
//             toupperW( wkday[i][2] ) == toupperW( s[2] ) )
//         {
//             time->wDayOfWeek = i;
//             break;
//         }
//     }
//
//     if (time->wDayOfWeek > 6) return TRUE as BOOL;
//     while (*s && !isdigitW( *s )) s++;
//     time->wDay = strtolW( s, &end, 10 );
//     s = end;
//
//     while (*s && !isalphaW( *s )) s++;
//     if (s[0] == '\0' || s[1] == '\0' || s[2] == '\0') return TRUE as BOOL;
//     time->wMonth = 0;
//
//     for (i = 0; i < 12; i++)
//     {
//         if (toupperW( month[i][0]) == toupperW( s[0] ) &&
//             toupperW( month[i][1]) == toupperW( s[1] ) &&
//             toupperW( month[i][2]) == toupperW( s[2] ) )
//         {
//             time->wMonth = i + 1;
//             break;
//         }
//     }
//     if (time->wMonth == 0) return TRUE as BOOL;
//
//     while (*s && !isdigitW( *s )) s++;
//     if (*s == '\0') return TRUE as BOOL;
//     time->wYear = strtolW( s, &end, 10 );
//     s = end;
//
//     while (*s && !isdigitW( *s )) s++;
//     if (*s == '\0') return TRUE as BOOL;
//     time->wHour = strtolW( s, &end, 10 );
//     s = end;
//
//     while (*s && !isdigitW( *s )) s++;
//     if (*s == '\0') return TRUE as BOOL;
//     time->wMinute = strtolW( s, &end, 10 );
//     s = end;
//
//     while (*s && !isdigitW( *s )) s++;
//     if (*s == '\0') return TRUE as BOOL;
//     time->wSecond = strtolW( s, &end, 10 );
//
//     time->wMilliseconds = 0;
//     return TRUE as BOOL;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
