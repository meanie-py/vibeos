// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut scheme_http: [WCHAR; 5] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut scheme_https: [WCHAR; 6] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

#[repr(C)]
pub struct url_component {
    pub str_: *mut *mut WCHAR,
    pub len: *mut DWORD,
}
unsafe extern "C" fn set_component(
    comp: *mut url_component,
    value: *mut WCHAR,
    len: DWORD,
    flags: DWORD,
    overflow: *mut BOOL,
) -> DWORD {
    if !(*(*comp).str_).is_null() && *(*comp).len == 0 {
        return ERROR_INVALID_PARAMETER as DWORD;
    }
    if *(*comp).len == 0 {
        return ERROR_SUCCESS as DWORD;
    }
    if (*(*comp).str_).is_null() {
        if len != 0
            && *(*comp).len != 0
            && (flags & ((ICU_DECODE | ICU_ESCAPE) as DWORD)) != 0
        {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        *(*comp).str_ = value;
        *(*comp).len = len;
    } else {
        if len >= *(*comp).len {
            *(*comp).len = len.wrapping_add(1 as DWORD);
            *overflow = TRUE as BOOL;
            return ERROR_SUCCESS as DWORD;
        }
        memcpy(
            *(*comp).str_ as *mut ::core::ffi::c_void,
            value as *const ::core::ffi::c_void,
            (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        *(*(*comp).str_).offset(len as isize) = 0 as WCHAR;
        *(*comp).len = len;
    }
    return ERROR_SUCCESS as DWORD;
}
unsafe extern "C" fn decode_url(url: LPCWSTR, len: *mut DWORD) -> *mut WCHAR {
    let mut p: *const WCHAR = url;
    let mut hex: [WCHAR; 3] = [0; 3];
    let mut q: *mut WCHAR;
    let mut ret: *mut WCHAR;

    ret = heap_alloc(((*len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as *mut WCHAR;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    q = ret;
    while *len > 0 as DWORD {
        if *p.offset(0 as isize) == '%' as WCHAR
            && isxdigitW(*p.offset(1 as isize)) != 0
            && isxdigitW(*p.offset(2 as isize)) != 0
        {
            hex[0 as usize] = *p.offset(1 as isize);
            hex[1 as usize] = *p.offset(2 as isize);
            hex[2 as usize] = 0 as WCHAR;
            *q = strtolW(hex.as_mut_ptr(), core::ptr::null_mut(), 16 as core::ffi::c_int) as WCHAR;
            q = q.offset(1);
            p = p.offset(3 as isize);
            *len = (*len).wrapping_sub(3 as DWORD);
        } else {
            *q = *p;
            q = q.offset(1);
            p = p.offset(1);
            *len = (*len).wrapping_sub(1 as DWORD);
        }
    }
    *len = q.offset_from(ret) as DWORD;
    ret
}
unsafe extern "C" fn need_escape(ch: WCHAR) -> BOOL {
    static escapes: [u16; 16] = [
    0x0020u16, 0x0022, 0x0023, 0x0025, 0x003C, 0x003E, 0x005B, 0x005C, 0x005D, 0x005E,
    0x0060, 0x007B, 0x007C, 0x007D, 0x007E, 0x0000,
];
    let mut p: *const WCHAR = escapes.as_ptr();

    if ch <= 31 || ch >= 127 {
        return (TRUE) as BOOL;
    }
    while *p != 0 {
        let cur = *p;
        p = p.add(1);
        if ch == cur {
            return (TRUE) as BOOL;
        }
    }
    (FALSE as i32)
}
unsafe extern "C" fn escape_string(src: *const WCHAR, src_len: DWORD, dst: *mut WCHAR, dst_len: *mut DWORD) -> BOOL {
    static hex: [WCHAR; 16] = [
    0x0030u16, 0x0031, 0x0032, 0x0033, 0x0034, 0x0035, 0x0036, 0x0037, 0x0038, 0x0039,
    0x0041, 0x0042, 0x0043, 0x0044, 0x0045, 0x0046,
];
    let mut p: *mut WCHAR = dst;
    let mut i: DWORD;

    *dst_len = src_len;
    i = 0;
    while i < src_len {
        if *src.add(i as usize) as u32 > 0xff {
            return (FALSE) as BOOL;
        }
        if need_escape(*src.add(i as usize)) != 0 {
            if !dst.is_null() {
                *p.add(0) = '%' as WCHAR;
                *p.add(1) =
                    hex[((*src.add(i as usize) >> 4) & 0xf) as usize];
                *p.add(2) =
                    hex[(*src.add(i as usize) & 0xf) as usize];
                p = p.add(3);
            }
            *dst_len = (*dst_len).wrapping_add(2);
        } else if !dst.is_null() {
            *p = *src.add(i as usize);
            p = p.add(1);
        }
        i = i.wrapping_add(1);
    }

    if !dst.is_null() {
        *dst.add(*dst_len as usize) = 0;
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn escape_url(url: *const WCHAR, len: *mut DWORD, ret: *mut *mut WCHAR) -> DWORD {
    let mut p: *const WCHAR = core::ptr::null();
    let mut len_base: DWORD = 0;
    let mut len_path: DWORD = 0;

    p = strrchrW(url, '/' as WCHAR);
    if !p.is_null() {
        len_base = p.offset_from(url) as DWORD;
        if escape_string(p, *len - len_base, core::ptr::null_mut(), &mut len_path) == 0 {
            return ERROR_INVALID_PARAMETER;
        }
    } else {
        len_base = *len;
        len_path = 0;
    }

    *ret = heap_alloc(
        (((len_base + len_path + 1) as SIZE_T)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as *mut WCHAR;
    if (*ret).is_null() {
        return ERROR_OUTOFMEMORY;
    }
    memcpy(
        *ret as *mut core::ffi::c_void,
        url as *const core::ffi::c_void,
        (len_base as usize) * core::mem::size_of::<WCHAR>(),
    );

    if !p.is_null() {
        escape_string(
            p,
            *len - p.offset_from(url) as DWORD,
            (*ret).add(len_base as usize),
            &mut len_path,
        );
    }
    *(*ret).add((len_base + len_path) as usize) = 0;

    *len = len_base + len_path;
    return ERROR_SUCCESS;
}
unsafe extern "C" fn parse_port(str: *const WCHAR, mut len: DWORD, ret: *mut INTERNET_PORT) -> DWORD {
    let mut p: *const WCHAR = str;
    let mut port: DWORD = 0 as DWORD;
    while len != 0 && isdigitW(*p) != 0 {
        port = port
            .wrapping_mul(10 as DWORD)
            .wrapping_add(*p as DWORD)
            .wrapping_sub('0' as DWORD);
        if port > 65535 as DWORD {
            return ERROR_WINHTTP_INVALID_URL as DWORD;
        }
        p = p.offset(1);
        len = len.wrapping_sub(1);
    }
    *ret = port as INTERNET_PORT;
    return ERROR_SUCCESS as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpCrackUrl(
    mut url: LPCWSTR,
    mut len: DWORD,
    flags: DWORD,
    uc: LPURL_COMPONENTSW,
) -> BOOL {
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut q: *mut WCHAR = core::ptr::null_mut();
    let mut r: *mut WCHAR = core::ptr::null_mut();
    let mut url_decoded: *mut WCHAR = core::ptr::null_mut();
    let mut url_escaped: *mut WCHAR = core::ptr::null_mut();
    let mut scheme_number: INTERNET_SCHEME = 0 as INTERNET_SCHEME;
    let mut scheme = url_component {
        str_: core::ptr::null_mut(),
        len: core::ptr::null_mut(),
    };
    let mut username = url_component {
        str_: core::ptr::null_mut(),
        len: core::ptr::null_mut(),
    };
    let mut password = url_component {
        str_: core::ptr::null_mut(),
        len: core::ptr::null_mut(),
    };
    let mut hostname = url_component {
        str_: core::ptr::null_mut(),
        len: core::ptr::null_mut(),
    };
    let mut path = url_component {
        str_: core::ptr::null_mut(),
        len: core::ptr::null_mut(),
    };
    let mut extra = url_component {
        str_: core::ptr::null_mut(),
        len: core::ptr::null_mut(),
    };
    let mut overflow: BOOL = FALSE as BOOL;
    let mut err: DWORD = 0;

    if url.is_null() || uc.is_null() || (*uc).dwStructSize as usize != core::mem::size_of::<URL_COMPONENTS>() as usize {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    if len == 0 {
        len = strlenW(url) as DWORD;
    }

    'exit: {
        if (flags & (ICU_ESCAPE as DWORD)) != 0 {
            err = escape_url(url as *const WCHAR, &raw mut len, &raw mut url_escaped);
            if err != 0 {
                SetLastError(err);
                return (FALSE) as BOOL;
            }
            url = url_escaped as LPCWSTR;
        } else if (flags & (ICU_DECODE as DWORD)) != 0 {
            url_decoded = decode_url(url, &raw mut len);
            if url_decoded.is_null() {
                SetLastError(ERROR_OUTOFMEMORY);
                return (FALSE) as BOOL;
            }
            url = url_decoded as LPCWSTR;
        }

        p = strchrW(url, ':' as WCHAR);
        if p.is_null() {
            SetLastError(ERROR_WINHTTP_UNRECOGNIZED_SCHEME);
            return (FALSE) as BOOL;
        }

        if p.offset_from(url) == 4 as isize
            && strncmpiW(url, scheme_http.as_ptr(), 4 as usize) == 0
        {
            scheme_number = INTERNET_SCHEME_HTTP as INTERNET_SCHEME;
        } else if p.offset_from(url) == 5 as isize
            && strncmpiW(url, scheme_https.as_ptr(), 5 as usize) == 0
        {
            scheme_number = INTERNET_SCHEME_HTTPS as INTERNET_SCHEME;
        } else {
            err = ERROR_WINHTTP_UNRECOGNIZED_SCHEME;
            break 'exit;
        }

        scheme.str_ = &raw mut (*uc).lpszScheme as *mut *mut WCHAR;
        scheme.len = &raw mut (*uc).dwSchemeLength;

        err = set_component(
            &raw mut scheme,
            url as *mut WCHAR,
            p.offset_from(url) as DWORD,
            flags,
            &raw mut overflow,
        );
        if err != 0 {
            break 'exit;
        }

        p = p.offset(1);
        if *p.offset(0 as isize) == 0
            || *p.offset(0 as isize) != ('/' as WCHAR)
            || *p.offset(1 as isize) != ('/' as WCHAR)
        {
            err = ERROR_WINHTTP_INVALID_URL;
            break 'exit;
        }
        p = p.offset(2 as isize);
        if *p.offset(0 as isize) == 0 {
            err = ERROR_WINHTTP_INVALID_URL;
            break 'exit;
        }

        username.str_ = &raw mut (*uc).lpszUserName as *mut *mut WCHAR;
        username.len = &raw mut (*uc).dwUserNameLength;

        password.str_ = &raw mut (*uc).lpszPassword as *mut *mut WCHAR;
        password.len = &raw mut (*uc).dwPasswordLength;

        q = memchrW(p, '@' as WCHAR, (len as isize - p.offset_from(url)) as usize);
        if !q.is_null() && memchrW(p, '/' as WCHAR, q.offset_from(p) as usize).is_null() {
            r = memchrW(p, ':' as WCHAR, q.offset_from(p) as usize);
            if !r.is_null() {
                err = set_component(
                    &raw mut username,
                    p,
                    r.offset_from(p) as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
                r = r.offset(1);
                err = set_component(
                    &raw mut password,
                    r,
                    q.offset_from(r) as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
            } else {
                err = set_component(
                    &raw mut username,
                    p,
                    q.offset_from(p) as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
                err = set_component(
                    &raw mut password,
                    core::ptr::null_mut(),
                    0 as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
            }
            p = q.offset(1 as isize);
        } else {
            err = set_component(
                &raw mut username,
                core::ptr::null_mut(),
                0 as DWORD,
                flags,
                &raw mut overflow,
            );
            if err != 0 {
                break 'exit;
            }
            err = set_component(
                &raw mut password,
                core::ptr::null_mut(),
                0 as DWORD,
                flags,
                &raw mut overflow,
            );
            if err != 0 {
                break 'exit;
            }
        }

        hostname.str_ = &raw mut (*uc).lpszHostName as *mut *mut WCHAR;
        hostname.len = &raw mut (*uc).dwHostNameLength;

        path.str_ = &raw mut (*uc).lpszUrlPath as *mut *mut WCHAR;
        path.len = &raw mut (*uc).dwUrlPathLength;

        extra.str_ = &raw mut (*uc).lpszExtraInfo as *mut *mut WCHAR;
        extra.len = &raw mut (*uc).dwExtraInfoLength;

        q = memchrW(p, '/' as WCHAR, (len as isize - p.offset_from(url)) as usize);
        if !q.is_null() {
            r = memchrW(p, ':' as WCHAR, q.offset_from(p) as usize);
            if !r.is_null() {
                err = set_component(
                    &raw mut hostname,
                    p,
                    r.offset_from(p) as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
                r = r.offset(1);
                err = parse_port(r, q.offset_from(r) as DWORD, &raw mut (*uc).nPort);
                if err != 0 {
                    break 'exit;
                }
            } else {
                err = set_component(
                    &raw mut hostname,
                    p,
                    q.offset_from(p) as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
                if scheme_number == (INTERNET_SCHEME_HTTP as INTERNET_SCHEME) {
                    (*uc).nPort = INTERNET_DEFAULT_HTTP_PORT as INTERNET_PORT;
                }
                if scheme_number == (INTERNET_SCHEME_HTTPS as INTERNET_SCHEME) {
                    (*uc).nPort = INTERNET_DEFAULT_HTTPS_PORT as INTERNET_PORT;
                }
            }

            r = memchrW(q, '?' as WCHAR, (len as isize - q.offset_from(url)) as usize);
            if !r.is_null() {
                if *extra.len != 0 {
                    err = set_component(
                        &raw mut path,
                        q,
                        r.offset_from(q) as DWORD,
                        flags,
                        &raw mut overflow,
                    );
                    if err != 0 {
                        break 'exit;
                    }
                    err = set_component(
                        &raw mut extra,
                        r,
                        (len as isize - r.offset_from(url)) as DWORD,
                        flags,
                        &raw mut overflow,
                    );
                    if err != 0 {
                        break 'exit;
                    }
                } else {
                    err = set_component(
                        &raw mut path,
                        q,
                        (len as isize - q.offset_from(url)) as DWORD,
                        flags,
                        &raw mut overflow,
                    );
                    if err != 0 {
                        break 'exit;
                    }
                }
            } else {
                err = set_component(
                    &raw mut path,
                    q,
                    (len as isize - q.offset_from(url)) as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
                err = set_component(
                    &raw mut extra,
                    (url as *mut WCHAR).offset(len as isize),
                    0 as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
            }
        } else {
            r = memchrW(p, ':' as WCHAR, (len as isize - p.offset_from(url)) as usize);
            if !r.is_null() {
                err = set_component(
                    &raw mut hostname,
                    p,
                    r.offset_from(p) as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
                r = r.offset(1);
                err = parse_port(
                    r,
                    (len as isize - r.offset_from(url)) as DWORD,
                    &raw mut (*uc).nPort,
                );
                if err != 0 {
                    break 'exit;
                }
            } else {
                err = set_component(
                    &raw mut hostname,
                    p,
                    (len as isize - p.offset_from(url)) as DWORD,
                    flags,
                    &raw mut overflow,
                );
                if err != 0 {
                    break 'exit;
                }
                if scheme_number == (INTERNET_SCHEME_HTTP as INTERNET_SCHEME) {
                    (*uc).nPort = INTERNET_DEFAULT_HTTP_PORT as INTERNET_PORT;
                }
                if scheme_number == (INTERNET_SCHEME_HTTPS as INTERNET_SCHEME) {
                    (*uc).nPort = INTERNET_DEFAULT_HTTPS_PORT as INTERNET_PORT;
                }
            }
            err = set_component(
                &raw mut path,
                (url as *mut WCHAR).offset(len as isize),
                0 as DWORD,
                flags,
                &raw mut overflow,
            );
            if err != 0 {
                break 'exit;
            }
            err = set_component(
                &raw mut extra,
                (url as *mut WCHAR).offset(len as isize),
                0 as DWORD,
                flags,
                &raw mut overflow,
            );
            if err != 0 {
                break 'exit;
            }
        }
    }

    if err == 0 {
        if overflow != 0 {
            err = ERROR_INSUFFICIENT_BUFFER;
        }
        (*uc).nScheme = scheme_number;
    }
    heap_free(url_decoded as *mut core::ffi::c_void);
    heap_free(url_escaped as *mut core::ffi::c_void);
    SetLastError(err);
    (err == 0) as BOOL
}
unsafe extern "C" fn get_scheme(scheme: *const WCHAR, len: DWORD) -> INTERNET_SCHEME {
    if strncmpW(scheme, scheme_http.as_ptr(), len as usize) == 0 {
        return (INTERNET_SCHEME_HTTP) as INTERNET_SCHEME;
    }
    if strncmpW(scheme, scheme_https.as_ptr(), len as usize) == 0 {
        return (INTERNET_SCHEME_HTTPS) as INTERNET_SCHEME;
    }
    return 0;
}
unsafe extern "C" fn get_scheme_string(scheme: INTERNET_SCHEME) -> *const WCHAR {
    if scheme == (INTERNET_SCHEME_HTTP as INTERNET_SCHEME) {
        return scheme_http.as_ptr();
    }
    if scheme == (INTERNET_SCHEME_HTTPS as INTERNET_SCHEME) {
        return scheme_https.as_ptr();
    }
    core::ptr::null()
}
unsafe extern "C" fn uses_default_port(scheme: INTERNET_SCHEME, port: INTERNET_PORT) -> BOOL {
    if (scheme == (INTERNET_SCHEME_HTTP as INTERNET_SCHEME)) && (port == (INTERNET_DEFAULT_HTTP_PORT as INTERNET_PORT)) {
        return (TRUE) as BOOL;
    }
    if (scheme == (INTERNET_SCHEME_HTTPS as INTERNET_SCHEME)) && (port == (INTERNET_DEFAULT_HTTPS_PORT as INTERNET_PORT)) {
        return (TRUE) as BOOL;
    }
    (FALSE as i32)
}
unsafe extern "C" fn get_comp_length(len: DWORD, flags: DWORD, comp: *mut WCHAR) -> DWORD {
    let mut ret: DWORD;
    let mut i: DWORD;
    ret = if len != 0 { len } else { (strlenW(comp)) as _ };
    if (flags & ICU_ESCAPE) == 0 {
        return ret;
    }
    i = 0;
    while i < len {
        if need_escape(*comp.add(i as usize)) != 0 {
            ret = ret.wrapping_add(2);
        }
        i = i.wrapping_add(1);
    }
    ret
}
unsafe extern "C" fn get_url_length(uc: *mut URL_COMPONENTS, flags: DWORD, len: *mut DWORD) -> BOOL {
    static formatW: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
    let mut scheme: INTERNET_SCHEME;

    *len = 0;
    if !(*uc).lpszScheme.is_null() {
        let scheme_len: DWORD = get_comp_length(
            (*uc).dwSchemeLength,
            0,
            (*uc).lpszScheme,
        );
        *len = (*len).wrapping_add(scheme_len);
        scheme = get_scheme((*uc).lpszScheme, scheme_len);
    } else {
        scheme = (*uc).nScheme;
        if scheme == 0 {
            scheme = (INTERNET_SCHEME_HTTP) as INTERNET_SCHEME;
        }
        *len = (*len).wrapping_add((strlenW(get_scheme_string(scheme))) as _);
    }
    *len = (*len).wrapping_add(3);

    if !(*uc).lpszUserName.is_null() {
        *len = (*len).wrapping_add(get_comp_length(
            (*uc).dwUserNameLength,
            0,
            (*uc).lpszUserName,
        ));
        *len = (*len).wrapping_add(1);
    } else {
        if !(*uc).lpszPassword.is_null() {
            SetLastError(ERROR_INVALID_PARAMETER);
            return (FALSE) as BOOL;
        }
    }
    if !(*uc).lpszPassword.is_null() {
        *len = (*len).wrapping_add(1);
        *len = (*len).wrapping_add(get_comp_length(
            (*uc).dwPasswordLength,
            0,
            (*uc).lpszPassword,
        ));
    }
    if !(*uc).lpszHostName.is_null() {
        *len = (*len).wrapping_add(get_comp_length(
            (*uc).dwHostNameLength,
            0,
            (*uc).lpszHostName,
        ));

        if uses_default_port(scheme, (*uc).nPort) == 0 {
            let mut port: [WCHAR; 6] = [0; 6];

            *len = (*len).wrapping_add((sprintfW(
                port.as_mut_ptr(),
                formatW.as_ptr(),
                (*uc).nPort as core::ffi::c_int,
            )) as u32);
            *len = (*len).wrapping_add(1);
        }
        if !(*uc).lpszUrlPath.is_null() && *(*uc).lpszUrlPath != '/' as WCHAR {
            *len = (*len).wrapping_add(1);
        }
    }
    if !(*uc).lpszUrlPath.is_null() {
        *len = (*len).wrapping_add(get_comp_length(
            (*uc).dwUrlPathLength,
            flags,
            (*uc).lpszUrlPath,
        ));
    }
    if !(*uc).lpszExtraInfo.is_null() {
        *len = (*len).wrapping_add(get_comp_length(
            (*uc).dwExtraInfoLength,
            flags,
            (*uc).lpszExtraInfo,
        ));
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpCreateUrl(uc: LPURL_COMPONENTS, flags: DWORD, mut url: LPWSTR, required: LPDWORD) -> BOOL {
    static formatW: [WCHAR; 3] = [0x0025u16, 0x0075, 0x0000];
    let mut len: DWORD = 0;
    let mut len_escaped: DWORD = 0;
    let mut scheme: INTERNET_SCHEME = 0;

    if uc.is_null() || (*uc).dwStructSize as usize != core::mem::size_of::<URL_COMPONENTS>() || required.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    if get_url_length(uc, flags, &mut len) == 0 {
        return (FALSE) as BOOL;
    }

    if *required < len {
        *required = len.wrapping_add(1);
        SetLastError(ERROR_INSUFFICIENT_BUFFER);
        return (FALSE) as BOOL;
    }
    if url.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    *url.offset(0 as isize) = 0;
    *required = len;
    if !(*uc).lpszScheme.is_null() {
        len = get_comp_length((*uc).dwSchemeLength, 0, (*uc).lpszScheme as *mut WCHAR);
        memcpy(
            url as *mut core::ffi::c_void,
            (*uc).lpszScheme as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
        url = url.offset(len as isize);

        scheme = get_scheme((*uc).lpszScheme as *const WCHAR, len);
    } else {
        let schemeW: *const WCHAR;
        scheme = (*uc).nScheme;

        if scheme == 0 {
            scheme = (INTERNET_SCHEME_HTTP) as INTERNET_SCHEME;
        }

        schemeW = get_scheme_string(scheme);
        len = (strlenW(schemeW)) as DWORD;
        memcpy(
            url as *mut core::ffi::c_void,
            schemeW as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
        url = url.offset(len as isize);
    }

    *url = ':' as WCHAR;
    url = url.offset(1);
    *url = '/' as WCHAR;
    url = url.offset(1);
    *url = '/' as WCHAR;
    url = url.offset(1);

    if !(*uc).lpszUserName.is_null() {
        len = get_comp_length((*uc).dwUserNameLength, 0, (*uc).lpszUserName as *mut WCHAR);
        memcpy(
            url as *mut core::ffi::c_void,
            (*uc).lpszUserName as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
        url = url.offset(len as isize);

        if !(*uc).lpszPassword.is_null() {
            *url = ':' as WCHAR;
            url = url.offset(1);
            len = get_comp_length((*uc).dwPasswordLength, 0, (*uc).lpszPassword as *mut WCHAR);
            memcpy(
                url as *mut core::ffi::c_void,
                (*uc).lpszPassword as *const core::ffi::c_void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            url = url.offset(len as isize);
        }
        *url = '@' as WCHAR;
        url = url.offset(1);
    }
    if !(*uc).lpszHostName.is_null() {
        len = get_comp_length((*uc).dwHostNameLength, 0, (*uc).lpszHostName as *mut WCHAR);
        memcpy(
            url as *mut core::ffi::c_void,
            (*uc).lpszHostName as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
        url = url.offset(len as isize);

        if uses_default_port(scheme, (*uc).nPort) == 0 {
            *url = ':' as WCHAR;
            url = url.offset(1);
            url = url.offset(sprintfW(url, formatW.as_ptr(), (*uc).nPort as core::ffi::c_int) as isize);
        }

        /* add slash between hostname and path if necessary */
        if !(*uc).lpszUrlPath.is_null() && *(*uc).lpszUrlPath != '/' as WCHAR {
            *url = '/' as WCHAR;
            url = url.offset(1);
        }
    }
    if !(*uc).lpszUrlPath.is_null() {
        len = get_comp_length((*uc).dwUrlPathLength, 0, (*uc).lpszUrlPath as *mut WCHAR);
        if flags & ICU_ESCAPE != 0 {
            if escape_string((*uc).lpszUrlPath as *const WCHAR, len, url as *mut WCHAR, &mut len_escaped) == 0 {
                SetLastError(ERROR_INVALID_PARAMETER);
                return (FALSE) as BOOL;
            }
            url = url.offset(len_escaped as isize);
        } else {
            memcpy(
                url as *mut core::ffi::c_void,
                (*uc).lpszUrlPath as *const core::ffi::c_void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            url = url.offset(len as isize);
        }
    }
    if !(*uc).lpszExtraInfo.is_null() {
        len = get_comp_length((*uc).dwExtraInfoLength, 0, (*uc).lpszExtraInfo as *mut WCHAR);
        if flags & ICU_ESCAPE != 0 {
            if escape_string((*uc).lpszExtraInfo as *const WCHAR, len, url as *mut WCHAR, &mut len_escaped) == 0 {
                SetLastError(ERROR_INVALID_PARAMETER);
                return (FALSE) as BOOL;
            }
            url = url.offset(len_escaped as isize);
        } else {
            memcpy(
                url as *mut core::ffi::c_void,
                (*uc).lpszExtraInfo as *const core::ffi::c_void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            url = url.offset(len as isize);
        }
    }
    *url = 0;
    SetLastError(ERROR_SUCCESS);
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
// #include "ws2tcpip.h"
// #include <stdarg.h>
//
// #include "windef.h"
// #include "winbase.h"
// #include "winreg.h"
// #include "winhttp.h"
// #include "shlwapi.h"
//
// #include "wine/debug.h"
// #include "winhttp_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(winhttp);
//
// static const WCHAR scheme_http[] = {'h','t','t','p',0};
// static const WCHAR scheme_https[] = {'h','t','t','p','s',0};
//
// struct url_component
// {
//     WCHAR **str;
//     DWORD  *len;
// };
//
// static DWORD set_component( struct url_component *comp, WCHAR *value, DWORD len, DWORD flags, BOOL *overflow )
// {
//     if (*comp->str && !*comp->len) return ERROR_INVALID_PARAMETER;
//     if (!*comp->len) return ERROR_SUCCESS;
//     if (!*comp->str)
//     {
//         if (len && *comp->len && (flags & (ICU_DECODE|ICU_ESCAPE))) return ERROR_INVALID_PARAMETER;
//         *comp->str = value;
//         *comp->len = len;
//     }
//     else
//     {
//         if (len >= *comp->len)
//         {
//             *comp->len = len + 1;
//             *overflow = TRUE;
//             return ERROR_SUCCESS;
//         }
//         memcpy( *comp->str, value, len * sizeof(WCHAR) );
//         (*comp->str)[len] = 0;
//         *comp->len = len;
//     }
//     return ERROR_SUCCESS;
// }
//
// static WCHAR *decode_url( LPCWSTR url, DWORD *len )
// {
//     const WCHAR *p = url;
//     WCHAR hex[3], *q, *ret;
//
//     if (!(ret = heap_alloc( *len * sizeof(WCHAR) ))) return NULL;
//     q = ret;
//     while (*len > 0)
//     {
//         if (p[0] == '%' && isxdigitW( p[1] ) && isxdigitW( p[2] ))
//         {
//             hex[0] = p[1];
//             hex[1] = p[2];
//             hex[2] = 0;
//             *q++ = strtolW( hex, NULL, 16 );
//             p += 3;
//             *len -= 3;
//         }
//         else
//         {
//             *q++ = *p++;
//             *len -= 1;
//         }
//     }
//     *len = q - ret;
//     return ret;
// }
//
// static inline BOOL need_escape( WCHAR ch )
// {
//     static const WCHAR escapes[] = {' ','"','#','%','<','>','[','\\',']','^','`','{','|','}','~',0};
//     const WCHAR *p = escapes;
//
//     if (ch <= 31 || ch >= 127) return TRUE;
//     while (*p)
//     {
//         if (ch == *p++) return TRUE;
//     }
//     return FALSE;
// }
//
// static BOOL escape_string( const WCHAR *src, DWORD src_len, WCHAR *dst, DWORD *dst_len )
// {
//     static const WCHAR hex[] = {'0','1','2','3','4','5','6','7','8','9','A','B','C','D','E','F'};
//     WCHAR *p = dst;
//     DWORD i;
//
//     *dst_len = src_len;
//     for (i = 0; i < src_len; i++)
//     {
//         if (src[i] > 0xff) return FALSE;
//         if (need_escape( src[i] ))
//         {
//             if (dst)
//             {
//                 p[0] = '%';
//                 p[1] = hex[(src[i] >> 4) & 0xf];
//                 p[2] = hex[src[i] & 0xf];
//                 p += 3;
//             }
//             *dst_len += 2;
//         }
//         else if (dst) *p++ = src[i];
//     }
//
//     if (dst) dst[*dst_len] = 0;
//     return TRUE;
// }
//
// static DWORD escape_url( const WCHAR *url, DWORD *len, WCHAR **ret )
// {
//     const WCHAR *p;
//     DWORD len_base, len_path;
//
//     if ((p = strrchrW( url, '/' )))
//     {
//         len_base = p - url;
//         if (!escape_string( p, *len - len_base, NULL, &len_path )) return ERROR_INVALID_PARAMETER;
//     }
//     else
//     {
//         len_base = *len;
//         len_path = 0;
//     }
//
//     if (!(*ret = heap_alloc( (len_base + len_path + 1) * sizeof(WCHAR) ))) return ERROR_OUTOFMEMORY;
//     memcpy( *ret, url, len_base * sizeof(WCHAR) );
//
//     if (p) escape_string( p, *len - (p - url), *ret + len_base, &len_path );
//     (*ret)[len_base + len_path] = 0;
//
//     *len = len_base + len_path;
//     return ERROR_SUCCESS;
// }
//
// static DWORD parse_port( const WCHAR *str, DWORD len, INTERNET_PORT *ret )
// {
//     const WCHAR *p = str;
//     DWORD port = 0;
//     while (len && isdigitW( *p ))
//     {
//         if ((port = port * 10 + *p - '0') > 65535) return ERROR_WINHTTP_INVALID_URL;
//         p++; len--;
//     }
//     *ret = port;
//     return ERROR_SUCCESS;
// }
//
// /***********************************************************************
//  *          WinHttpCrackUrl (winhttp.@)
//  */
// BOOL WINAPI WinHttpCrackUrl( LPCWSTR url, DWORD len, DWORD flags, LPURL_COMPONENTSW uc )
// {
//     WCHAR *p, *q, *r, *url_decoded = NULL, *url_escaped = NULL;
//     INTERNET_SCHEME scheme_number = 0;
//     struct url_component scheme, username, password, hostname, path, extra;
//     BOOL overflow = FALSE;
//     DWORD err;
//
//     TRACE("%s, %d, %x, %p\n", debugstr_wn(url, len), len, flags, uc);
//
//     if (!url || !uc || uc->dwStructSize != sizeof(*uc))
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE;
//     }
//     if (!len) len = strlenW( url );
//
//     if (flags & ICU_ESCAPE)
//     {
//         if ((err = escape_url( url, &len, &url_escaped )))
//         {
//             SetLastError( err );
//             return FALSE;
//         }
//         url = url_escaped;
//     }
//     else if (flags & ICU_DECODE)
//     {
//         if (!(url_decoded = decode_url( url, &len )))
//         {
//             SetLastError( ERROR_OUTOFMEMORY );
//             return FALSE;
//         }
//         url = url_decoded;
//     }
//     if (!(p = strchrW( url, ':' )))
//     {
//         SetLastError( ERROR_WINHTTP_UNRECOGNIZED_SCHEME );
//         return FALSE;
//     }
//     if (p - url == 4 && !strncmpiW( url, scheme_http, 4 )) scheme_number = INTERNET_SCHEME_HTTP;
//     else if (p - url == 5 && !strncmpiW( url, scheme_https, 5 )) scheme_number = INTERNET_SCHEME_HTTPS;
//     else
//     {
//         err = ERROR_WINHTTP_UNRECOGNIZED_SCHEME;
//         goto exit;
//     }
//
//     scheme.str = &uc->lpszScheme;
//     scheme.len = &uc->dwSchemeLength;
//
//     if ((err = set_component( &scheme, (WCHAR *)url, p - url, flags, &overflow ))) goto exit;
//
//     p++; /* skip ':' */
//     if (!p[0] || p[0] != '/' || p[1] != '/')
//     {
//         err = ERROR_WINHTTP_INVALID_URL;
//         goto exit;
//     }
//     p += 2;
//     if (!p[0])
//     {
//         err = ERROR_WINHTTP_INVALID_URL;
//         goto exit;
//     }
//
//     username.str = &uc->lpszUserName;
//     username.len = &uc->dwUserNameLength;
//
//     password.str = &uc->lpszPassword;
//     password.len = &uc->dwPasswordLength;
//
//     if ((q = memchrW( p, '@', len - (p - url) )) && !(memchrW( p, '/', q - p )))
//     {
//
//         if ((r = memchrW( p, ':', q - p )))
//         {
//             if ((err = set_component( &username, p, r - p, flags, &overflow ))) goto exit;
//             r++;
//             if ((err = set_component( &password, r, q - r, flags, &overflow ))) goto exit;
//         }
//         else
//         {
//             if ((err = set_component( &username, p, q - p, flags, &overflow ))) goto exit;
//             if ((err = set_component( &password, NULL, 0, flags, &overflow ))) goto exit;
//         }
//         p = q + 1;
//     }
//     else
//     {
//         if ((err = set_component( &username, NULL, 0, flags, &overflow ))) goto exit;
//         if ((err = set_component( &password, NULL, 0, flags, &overflow ))) goto exit;
//     }
//
//     hostname.str = &uc->lpszHostName;
//     hostname.len = &uc->dwHostNameLength;
//
//     path.str = &uc->lpszUrlPath;
//     path.len = &uc->dwUrlPathLength;
//
//     extra.str = &uc->lpszExtraInfo;
//     extra.len = &uc->dwExtraInfoLength;
//
//     if ((q = memchrW( p, '/', len - (p - url) )))
//     {
//         if ((r = memchrW( p, ':', q - p )))
//         {
//             if ((err = set_component( &hostname, p, r - p, flags, &overflow ))) goto exit;
//             r++;
//             if ((err = parse_port( r, q - r, &uc->nPort ))) goto exit;
//         }
//         else
//         {
//             if ((err = set_component( &hostname, p, q - p, flags, &overflow ))) goto exit;
//             if (scheme_number == INTERNET_SCHEME_HTTP) uc->nPort = INTERNET_DEFAULT_HTTP_PORT;
//             if (scheme_number == INTERNET_SCHEME_HTTPS) uc->nPort = INTERNET_DEFAULT_HTTPS_PORT;
//         }
//
//         if ((r = memchrW( q, '?', len - (q - url) )))
//         {
//             if (*extra.len)
//             {
//                 if ((err = set_component( &path, q, r - q, flags, &overflow ))) goto exit;
//                 if ((err = set_component( &extra, r, len - (r - url), flags, &overflow ))) goto exit;
//             }
//             else if ((err = set_component( &path, q, len - (q - url), flags, &overflow ))) goto exit;
//         }
//         else
//         {
//             if ((err = set_component( &path, q, len - (q - url), flags, &overflow ))) goto exit;
//             if ((err = set_component( &extra, (WCHAR *)url + len, 0, flags, &overflow ))) goto exit;
//         }
//     }
//     else
//     {
//         if ((r = memchrW( p, ':', len - (p - url) )))
//         {
//             if ((err = set_component( &hostname, p, r - p, flags, &overflow ))) goto exit;
//             r++;
//             if ((err = parse_port( r, len - (r - url), &uc->nPort ))) goto exit;
//         }
//         else
//         {
//             if ((err = set_component( &hostname, p, len - (p - url), flags, &overflow ))) goto exit;
//             if (scheme_number == INTERNET_SCHEME_HTTP) uc->nPort = INTERNET_DEFAULT_HTTP_PORT;
//             if (scheme_number == INTERNET_SCHEME_HTTPS) uc->nPort = INTERNET_DEFAULT_HTTPS_PORT;
//         }
//         if ((err = set_component( &path, (WCHAR *)url + len, 0, flags, &overflow ))) goto exit;
//         if ((err = set_component( &extra, (WCHAR *)url + len, 0, flags, &overflow ))) goto exit;
//     }
//
//     TRACE("scheme(%s) host(%s) port(%d) path(%s) extra(%s)\n", debugstr_wn(*scheme.str, *scheme.len),
//           debugstr_wn(*hostname.str, *hostname.len ), uc->nPort, debugstr_wn(*path.str, *path.len),
//           debugstr_wn(*extra.str, *extra.len));
//
// exit:
//     if (!err)
//     {
//         if (overflow) err = ERROR_INSUFFICIENT_BUFFER;
//         uc->nScheme = scheme_number;
//     }
//     heap_free( url_decoded );
//     heap_free( url_escaped );
//     SetLastError( err );
//     return !err;
// }
//
// static INTERNET_SCHEME get_scheme( const WCHAR *scheme, DWORD len )
// {
//     if (!strncmpW( scheme, scheme_http, len )) return INTERNET_SCHEME_HTTP;
//     if (!strncmpW( scheme, scheme_https, len )) return INTERNET_SCHEME_HTTPS;
//     return 0;
// }
//
// static const WCHAR *get_scheme_string( INTERNET_SCHEME scheme )
// {
//     if (scheme == INTERNET_SCHEME_HTTP) return scheme_http;
//     if (scheme == INTERNET_SCHEME_HTTPS) return scheme_https;
//     return NULL;
// }
//
// static BOOL uses_default_port( INTERNET_SCHEME scheme, INTERNET_PORT port )
// {
//     if ((scheme == INTERNET_SCHEME_HTTP) && (port == INTERNET_DEFAULT_HTTP_PORT)) return TRUE;
//     if ((scheme == INTERNET_SCHEME_HTTPS) && (port == INTERNET_DEFAULT_HTTPS_PORT)) return TRUE;
//     return FALSE;
// }
//
// static DWORD get_comp_length( DWORD len, DWORD flags, WCHAR *comp )
// {
//     DWORD ret;
//     unsigned int i;
//
//     ret = len ? len : strlenW( comp );
//     if (!(flags & ICU_ESCAPE)) return ret;
//     for (i = 0; i < len; i++) if (need_escape( comp[i] )) ret += 2;
//     return ret;
// }
//
// static BOOL get_url_length( URL_COMPONENTS *uc, DWORD flags, DWORD *len )
// {
//     static const WCHAR formatW[] = {'%','u',0};
//     INTERNET_SCHEME scheme;
//
//     *len = 0;
//     if (uc->lpszScheme)
//     {
//         DWORD scheme_len = get_comp_length( uc->dwSchemeLength, 0, uc->lpszScheme );
//         *len += scheme_len;
//         scheme = get_scheme( uc->lpszScheme, scheme_len );
//     }
//     else
//     {
//         scheme = uc->nScheme;
//         if (!scheme) scheme = INTERNET_SCHEME_HTTP;
//         *len += strlenW( get_scheme_string( scheme ) );
//     }
//     *len += 3; /* "://" */
//
//     if (uc->lpszUserName)
//     {
//         *len += get_comp_length( uc->dwUserNameLength, 0, uc->lpszUserName );
//         *len += 1; /* "@" */
//     }
//     else
//     {
//         if (uc->lpszPassword)
//         {
//             SetLastError( ERROR_INVALID_PARAMETER );
//             return FALSE;
//         }
//     }
//     if (uc->lpszPassword)
//     {
//         *len += 1; /* ":" */
//         *len += get_comp_length( uc->dwPasswordLength, 0, uc->lpszPassword );
//     }
//     if (uc->lpszHostName)
//     {
//         *len += get_comp_length( uc->dwHostNameLength, 0, uc->lpszHostName );
//
//         if (!uses_default_port( scheme, uc->nPort ))
//         {
//             WCHAR port[sizeof("65535")];
//
//             *len += sprintfW( port, formatW, uc->nPort );
//             *len += 1; /* ":" */
//         }
//         if (uc->lpszUrlPath && *uc->lpszUrlPath != '/') *len += 1; /* '/' */
//     }
//     if (uc->lpszUrlPath) *len += get_comp_length( uc->dwUrlPathLength, flags, uc->lpszUrlPath );
//     if (uc->lpszExtraInfo) *len += get_comp_length( uc->dwExtraInfoLength, flags, uc->lpszExtraInfo );
//     return TRUE;
// }
//
// /***********************************************************************
//  *          WinHttpCreateUrl (winhttp.@)
//  */
// BOOL WINAPI WinHttpCreateUrl( LPURL_COMPONENTS uc, DWORD flags, LPWSTR url, LPDWORD required )
// {
//     static const WCHAR formatW[] = {'%','u',0};
//     DWORD len, len_escaped;
//     INTERNET_SCHEME scheme;
//
//     TRACE("%p, 0x%08x, %p, %p\n", uc, flags, url, required);
//
//     if (!uc || uc->dwStructSize != sizeof(URL_COMPONENTS) || !required)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE;
//     }
//
//     if (!get_url_length( uc, flags, &len )) return FALSE;
//
//     if (*required < len)
//     {
//         *required = len + 1;
//         SetLastError( ERROR_INSUFFICIENT_BUFFER );
//         return FALSE;
//     }
//     if (!url)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE;
//     }
//
//     url[0] = 0;
//     *required = len;
//     if (uc->lpszScheme)
//     {
//         len = get_comp_length( uc->dwSchemeLength, 0, uc->lpszScheme );
//         memcpy( url, uc->lpszScheme, len * sizeof(WCHAR) );
//         url += len;
//
//         scheme = get_scheme( uc->lpszScheme, len );
//     }
//     else
//     {
//         const WCHAR *schemeW;
//         scheme = uc->nScheme;
//
//         if (!scheme) scheme = INTERNET_SCHEME_HTTP;
//
//         schemeW = get_scheme_string( scheme );
//         len = strlenW( schemeW );
//         memcpy( url, schemeW, len * sizeof(WCHAR) );
//         url += len;
//     }
//
//     *url++ = ':';
//     *url++ = '/';
//     *url++ = '/';
//
//     if (uc->lpszUserName)
//     {
//         len = get_comp_length( uc->dwUserNameLength, 0, uc->lpszUserName );
//         memcpy( url, uc->lpszUserName, len * sizeof(WCHAR) );
//         url += len;
//
//         if (uc->lpszPassword)
//         {
//             *url++ = ':';
//             len = get_comp_length( uc->dwPasswordLength, 0, uc->lpszPassword );
//             memcpy( url, uc->lpszPassword, len * sizeof(WCHAR) );
//             url += len;
//         }
//         *url++ = '@';
//     }
//     if (uc->lpszHostName)
//     {
//         len = get_comp_length( uc->dwHostNameLength, 0, uc->lpszHostName );
//         memcpy( url, uc->lpszHostName, len * sizeof(WCHAR) );
//         url += len;
//
//         if (!uses_default_port( scheme, uc->nPort ))
//         {
//             *url++ = ':';
//             url += sprintfW( url, formatW, uc->nPort );
//         }
//
//         /* add slash between hostname and path if necessary */
//         if (uc->lpszUrlPath && *uc->lpszUrlPath != '/')
//         {
//             *url++ = '/';
//         }
//     }
//     if (uc->lpszUrlPath)
//     {
//         len = get_comp_length( uc->dwUrlPathLength, 0, uc->lpszUrlPath );
//         if (flags & ICU_ESCAPE)
//         {
//             if (!escape_string( uc->lpszUrlPath, len, url, &len_escaped ))
//             {
//                 SetLastError( ERROR_INVALID_PARAMETER );
//                 return FALSE;
//             }
//             url += len_escaped;
//         }
//         else
//         {
//             memcpy( url, uc->lpszUrlPath, len * sizeof(WCHAR) );
//             url += len;
//         }
//     }
//     if (uc->lpszExtraInfo)
//     {
//         len = get_comp_length( uc->dwExtraInfoLength, 0, uc->lpszExtraInfo );
//         if (flags & ICU_ESCAPE)
//         {
//             if (!escape_string( uc->lpszExtraInfo, len, url, &len_escaped ))
//             {
//                 SetLastError( ERROR_INVALID_PARAMETER );
//                 return FALSE;
//             }
//             url += len_escaped;
//         }
//         else
//         {
//             memcpy( url, uc->lpszExtraInfo, len * sizeof(WCHAR) );
//             url += len;
//         }
//     }
//     *url = 0;
//     SetLastError( ERROR_SUCCESS );
//     return TRUE;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
