use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn GetAddress(name: *const WCHAR, port: INTERNET_PORT, psa: *mut sockaddr, sa_len: *mut c_int, addr_str: *mut c_char) -> BOOL {
    let mut res: *mut ADDRINFOW = core::ptr::null_mut();
    let mut hints: ADDRINFOW = core::mem::zeroed();
    let mut addr: *mut c_void = core::ptr::null_mut();
    let mut ret: c_int = 0;

    memset(core::ptr::addr_of_mut!(hints) as *mut c_void, 0, core::mem::size_of::<ADDRINFOW>() as size_t);
    /* Prefer IPv4 to IPv6 addresses, since some servers do not listen on
     * their IPv6 addresses even though they have IPv6 addresses in the DNS.
     */
    hints.ai_family = (AF_INET as i32);

    ret = GetAddrInfoW(name as PCWSTR, core::ptr::null::<WCHAR>(), core::ptr::addr_of_mut!(hints), core::ptr::addr_of_mut!(res)) as c_int;
    if ret != 0 {
        hints.ai_family = (AF_INET6 as i32);
        ret = GetAddrInfoW(name as PCWSTR, core::ptr::null::<WCHAR>(), core::ptr::addr_of_mut!(hints), core::ptr::addr_of_mut!(res)) as c_int;
    }
    if ret != 0 {
        return (FALSE) as BOOL;
    }
    if (*sa_len as size_t) < (*res).ai_addrlen {
        WARN!("address too small\n");
        FreeAddrInfoW(res as PADDRINFOW);
        return (FALSE) as BOOL;
    }
    *sa_len = (*res).ai_addrlen as c_int;
    memcpy(psa as *mut c_void, (*res).ai_addr as *const c_void, (*res).ai_addrlen);
    /* Copy port */
    match ((*res).ai_family) as u32 {
        AF_INET => {
            addr = core::ptr::addr_of_mut!((*(psa as *mut sockaddr_in)).sin_addr) as *mut c_void;
            (*(psa as *mut sockaddr_in)).sin_port = htons(port as u_short) as USHORT;
        }
        AF_INET6 => {
            addr = core::ptr::addr_of_mut!((*(psa as *mut sockaddr_in6)).sin6_addr) as *mut c_void;
            (*(psa as *mut sockaddr_in6)).sin6_port = htons(port as u_short) as USHORT;
        }
        _ => {}
    }

    if !addr_str.is_null() {
        inet_ntop((*res).ai_family as INT, addr, addr_str as PSTR, INET6_ADDRSTRLEN as size_t);
    }
    FreeAddrInfoW(res as PADDRINFOW);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_callback_name(mut dwInternetStatus: DWORD) -> *const ::core::ffi::c_char {
    static mut internet_status: [wininet_flag_info; 25] = [
        wininet_flag_info {
            val: INTERNET_STATUS_RESOLVING_NAME as DWORD,
            name: b"INTERNET_STATUS_RESOLVING_NAME\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_NAME_RESOLVED as DWORD,
            name: b"INTERNET_STATUS_NAME_RESOLVED\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_CONNECTING_TO_SERVER as DWORD,
            name: b"INTERNET_STATUS_CONNECTING_TO_SERVER\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_CONNECTED_TO_SERVER as DWORD,
            name: b"INTERNET_STATUS_CONNECTED_TO_SERVER\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_SENDING_REQUEST as DWORD,
            name: b"INTERNET_STATUS_SENDING_REQUEST\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_REQUEST_SENT as DWORD,
            name: b"INTERNET_STATUS_REQUEST_SENT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_RECEIVING_RESPONSE as DWORD,
            name: b"INTERNET_STATUS_RECEIVING_RESPONSE\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_RESPONSE_RECEIVED as DWORD,
            name: b"INTERNET_STATUS_RESPONSE_RECEIVED\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_CTL_RESPONSE_RECEIVED as DWORD,
            name: b"INTERNET_STATUS_CTL_RESPONSE_RECEIVED\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_PREFETCH as DWORD,
            name: b"INTERNET_STATUS_PREFETCH\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_CLOSING_CONNECTION as DWORD,
            name: b"INTERNET_STATUS_CLOSING_CONNECTION\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_CONNECTION_CLOSED as DWORD,
            name: b"INTERNET_STATUS_CONNECTION_CLOSED\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_HANDLE_CREATED as DWORD,
            name: b"INTERNET_STATUS_HANDLE_CREATED\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_HANDLE_CLOSING as DWORD,
            name: b"INTERNET_STATUS_HANDLE_CLOSING\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            name: b"INTERNET_STATUS_REQUEST_COMPLETE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_REDIRECT as DWORD,
            name: b"INTERNET_STATUS_REDIRECT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_INTERMEDIATE_RESPONSE as DWORD,
            name: b"INTERNET_STATUS_INTERMEDIATE_RESPONSE\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_USER_INPUT_REQUIRED as DWORD,
            name: b"INTERNET_STATUS_USER_INPUT_REQUIRED\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_STATE_CHANGE as DWORD,
            name: b"INTERNET_STATUS_STATE_CHANGE\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_COOKIE_SENT as DWORD,
            name: b"INTERNET_STATUS_COOKIE_SENT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_COOKIE_RECEIVED as DWORD,
            name: b"INTERNET_STATUS_COOKIE_RECEIVED\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_PRIVACY_IMPACTED as DWORD,
            name: b"INTERNET_STATUS_PRIVACY_IMPACTED\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_P3P_HEADER as DWORD,
            name: b"INTERNET_STATUS_P3P_HEADER\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_STATUS_P3P_POLICYREF as DWORD,
            name: b"INTERNET_STATUS_P3P_POLICYREF\0" as *const u8 as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: 327 as DWORD, // INTERNET_STATUS_COOKIE_HISTORY
            name: b"INTERNET_STATUS_COOKIE_HISTORY\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    let mut i: DWORD = 0;
    i = 0 as DWORD;
    while (i as usize) < ARRAY_SIZE!(internet_status) as usize {
        if internet_status[i as usize].val == dwInternetStatus {
            return internet_status[i as usize].name;
        }
        i = i.wrapping_add(1);
    }
    return b"Unknown\0" as *const u8 as *const ::core::ffi::c_char;
}

unsafe extern "C" fn debugstr_status_info(mut status: DWORD, mut info: *mut ::core::ffi::c_void) -> *const ::core::ffi::c_char {
    if status == INTERNET_STATUS_REQUEST_COMPLETE {
        let mut iar: *mut INTERNET_ASYNC_RESULT = info as *mut INTERNET_ASYNC_RESULT;
        return wine_dbg_sprintf(
            b"{%s, %ld}\0".as_ptr() as *const ::core::ffi::c_char,
            wine_dbgstr_longlong((*iar).dwResult as ULONGLONG),
            (*iar).dwError,
        );
    } else {
        return wine_dbg_sprintf(b"%p\0".as_ptr() as *const ::core::ffi::c_char, info);
    }
}
#[no_mangle]
pub unsafe extern "C" fn INTERNET_SendCallback(
    mut hdr: *mut object_header_t,
    mut context: DWORD_PTR,
    mut status: DWORD,
    mut info: *mut ::core::ffi::c_void,
    mut info_len: DWORD,
) {
    let mut new_info: *mut ::core::ffi::c_void = info;

    if (*hdr).lpfnStatusCB.is_none() {
        return;
    }

    /* the IE5 version of wininet does not
       send callbacks if dwContext is zero */
    if context == 0 {
        return;
    }

    match status {
        INTERNET_STATUS_NAME_RESOLVED | INTERNET_STATUS_CONNECTING_TO_SERVER | INTERNET_STATUS_CONNECTED_TO_SERVER => {
            new_info = malloc(info_len as size_t);
            if !new_info.is_null() {
                memcpy(new_info, info, info_len as size_t);
            }
        }
        INTERNET_STATUS_RESOLVING_NAME | INTERNET_STATUS_REDIRECT => {
            if ((*hdr).dwInternalFlags & INET_CALLBACKW) != 0 {
                new_info = wcsdup(info as *const wchar_t) as *mut ::core::ffi::c_void;
            } else {
                new_info = strdupWtoA(info as *const WCHAR) as *mut ::core::ffi::c_void;
                info_len = (strlen(new_info as *const ::core::ffi::c_char)
                    .wrapping_add(1 as size_t)
                    + 1 as size_t) as DWORD;
            }
        }
        _ => {}
    }

    WINE_TRACE!(" callback(%p) (%p (%p), %08Ix, %ld (%s), %s, %ld)\n", (*hdr).lpfnStatusCB, (*hdr).hInternet, hdr, context, status, get_callback_name(status), debugstr_status_info(status, new_info), info_len);

    (*hdr).lpfnStatusCB.unwrap_unchecked()(
        (*hdr).hInternet,
        context,
        status,
        new_info as LPVOID,
        info_len,
    );

    WINE_TRACE!(" end callback().\n");

    if new_info != info {
        free(new_info);
    }
}
