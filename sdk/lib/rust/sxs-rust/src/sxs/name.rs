use crate::sxs::cache::IID_IUnknown;
use crate::sxs::cache::assembly;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0033B53065C4: [u16; 15] = [
    0x0070u16, 0x0075, 0x0062, 0x006C, 0x0069, 0x0063, 0x004B, 0x0065, 0x0079, 0x0054,
    0x006F, 0x006B, 0x0065, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_3B8BF4000A7A: [u16; 5] = [0x0074u16, 0x0079, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_6778843CDE2A: [u16; 22] = [
    0x0070u16, 0x0072, 0x006F, 0x0063, 0x0065, 0x0073, 0x0073, 0x006F, 0x0072, 0x0041,
    0x0072, 0x0063, 0x0068, 0x0069, 0x0074, 0x0065, 0x0063, 0x0074, 0x0075, 0x0072,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_LANGUAGE: [u16; 9] = [0x6C, 0x61, 0x6E, 0x67, 0x75, 0x61, 0x67, 0x65, 0]; // "language"
pub static RUSTCONV_WSTR_7C60158E705C: [u16; 8] = [0x0076u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(sxs): debug channel declaration for this file.
// Kept as a comment; debug output is emitted through the DPRINT macros.

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct name {
    pub IAssemblyName_iface: IAssemblyName,
    pub refs: LONG,
    pub name: *mut WCHAR,
    pub arch: *mut WCHAR,
    pub token: *mut WCHAR,
    pub type_: *mut WCHAR,
    pub version: *mut WCHAR,
    pub language: *mut WCHAR, // Wine d3456332
}

/// Characters a display-name value carries unescaped (Wine 88119343).
const ESCAPE_VALID: &[u8] = b"-._ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// The XML escape of `c` into `out`, returning its length (at most 8: `&#xffff;`).
fn escape_char(c: u16, out: &mut [u16; 8]) -> usize {
    let put = |out: &mut [u16; 8], s: &[u8]| {
        for (o, b) in out.iter_mut().zip(s) {
            *o = *b as u16;
        }
        s.len()
    };
    if c < 0x80 && ESCAPE_VALID.contains(&(c as u8)) {
        out[0] = c;
        return 1;
    }
    match c {
        0x3C => put(out, b"&lt;"),
        0x3E => put(out, b"&gt;"),
        0x26 => put(out, b"&amp;"),
        0x22 => put(out, b"&quot;"),
        0x27 => put(out, b"&apos;"),
        _ => {
            let mut n = put(out, b"&#x");
            let digits = if c == 0 { 1 } else { (16 - c.leading_zeros() as usize + 3) / 4 };
            for d in (0..digits).rev() {
                let v = (c >> (4 * d)) & 0xF;
                out[n] = if v < 10 { 0x30 + v } else { 0x61 + v - 10 };
                n += 1;
            }
            out[n] = b';' as u16;
            n + 1
        }
    }
}

/// Length of `src` once escaped (no terminator).
fn escaped_len(src: &[u16]) -> usize {
    let mut tmp = [0u16; 8];
    src.iter().map(|&c| escape_char(c, &mut tmp)).sum()
}

/// Escape `src` into `dst`, which must hold `escaped_len(src)`; returns the length written.
fn escape_into(src: &[u16], dst: &mut [u16]) -> usize {
    let mut tmp = [0u16; 8];
    let mut n = 0;
    for &c in src {
        let k = escape_char(c, &mut tmp);
        dst[n..n + k].copy_from_slice(&tmp[..k]);
        n += k;
    }
    n
}

/// Decode the XML escapes in `src` into `dst` (at least `src.len()` long), returning the
/// decoded length, or None for a malformed escape (Wine 88119343's unescape). Numeric
/// escapes are parsed within `src`: Wine's wcstoul read past the value, but the next
/// character there is always the delimiter, so the results agree.
fn unescape_into(src: &[u16], dst: &mut [u16]) -> Option<usize> {
    let starts = |i: usize, lit: &[u8]| {
        src.len() >= i + lit.len() && src[i..i + lit.len()].iter().zip(lit).all(|(a, b)| *a == *b as u16)
    };
    let (mut i, mut n) = (0usize, 0usize);
    while i < src.len() {
        if src[i] != b'&' as u16 {
            dst[n] = src[i];
            n += 1;
            i += 1;
            continue;
        }
        let named: &[(&[u8], u8)] = &[(b"&lt;", b'<'), (b"&gt;", b'>'), (b"&amp;", b'&'), (b"&quot;", b'"'), (b"&apos;", b'\'')];
        if let Some((lit, ch)) = named.iter().find(|(lit, _)| starts(i, lit)) {
            dst[n] = *ch as u16;
            n += 1;
            i += lit.len();
        } else if i + 1 < src.len() && src[i + 1] == b'#' as u16 {
            i += 2;
            let mut base = 10u32;
            if i < src.len() && (src[i] == b'x' as u16 || src[i] == b'X' as u16) {
                i += 1;
                base = 16;
            }
            let mut value: u32 = 0;
            while i < src.len() {
                match (src[i] as u8 as char).to_digit(base) {
                    Some(d) if src[i] < 0x80 => {
                        value = value.saturating_mul(base).saturating_add(d);
                        i += 1;
                    }
                    _ => break,
                }
            }
            if i >= src.len() || src[i] != b';' as u16 {
                return None;
            }
            dst[n] = value as u16; // wcstoul saturates at ULONG_MAX, truncated to a WCHAR
            n += 1;
            i += 1;
        } else {
            // an unknown entity of at most one character is dropped, a longer one refused
            let mut j = i + 1;
            while j < src.len() && src[j] != b';' as u16 {
                j += 1;
            }
            if j - i > 2 {
                return None;
            }
            i = j + 1;
        }
    }
    Some(n)
}

/// malloc'd, NUL-terminated unescape of `len` WCHARs at `str`, or NULL.
macro_rules! unescape {
    ($str:expr, $len:expr) => {{
        let len = $len as usize;
        let ret = malloc((len + 1) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if ret.is_null() {
            ret
        } else {
            let src = core::slice::from_raw_parts($str as *const WCHAR, len);
            let dst = core::slice::from_raw_parts_mut(ret, len + 1);
            match unescape_into(src, dst) {
                Some(n) => {
                    dst[n] = 0;
                    ret
                }
                None => {
                    free(ret as *mut core::ffi::c_void);
                    core::ptr::null_mut()
                }
            }
        }
    }};
}

#[allow(non_camel_case_types)]
pub type Pname = *mut name;

unsafe extern "C" fn impl_from_IAssemblyName(iface: *mut IAssemblyName) -> *mut name {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(name, IAssemblyName_iface)) as *mut name;
}
unsafe extern "system" fn name_QueryInterface(
    iface: *mut IAssemblyName,
    riid: REFIID,
    ret_iface: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IAssemblyName)) != 0
    {
        IAssemblyName_AddRef(iface);
        *ret_iface = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn name_AddRef(iface: *mut IAssemblyName) -> ULONG {
    let name: *mut name = impl_from_IAssemblyName(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*name).refs)) as ULONG;
}

unsafe extern "system" fn name_Release(iface: *mut IAssemblyName) -> ULONG {
    let mut name: *mut name = impl_from_IAssemblyName(iface);
    let mut refs: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*name).refs) as *mut ::core::ffi::c_long) as ULONG;

    if refs == 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/sxs/name.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"name_Release\0" as *const u8 as *const ::core::ffi::c_char,
                88 as ::core::ffi::c_int,
                b"destroying %p\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
            );
        }
        free((*name).name as *mut ::core::ffi::c_void);
        free((*name).arch as *mut ::core::ffi::c_void);
        free((*name).token as *mut ::core::ffi::c_void);
        free((*name).type_ as *mut ::core::ffi::c_void);
        free((*name).version as *mut ::core::ffi::c_void);
        free((*name).language as *mut ::core::ffi::c_void);
        free(name as *mut ::core::ffi::c_void);
    }
    return refs;
}
unsafe extern "system" fn name_SetProperty(
    iface: *mut IAssemblyName,
    id: DWORD,
    property: LPVOID,
    size: DWORD,
) -> HRESULT {
    // FIXME("%p, %ld, %p, %ld\n", iface, id, property, size);
    E_NOTIMPL
}
unsafe extern "system" fn name_GetProperty(
    iface: *mut IAssemblyName,
    id: DWORD,
    buffer: LPVOID,
    buflen: LPDWORD,
) -> HRESULT {
    // FIXME("%p, %ld, %p, %p\n", iface, id, buffer, buflen);
    E_NOTIMPL
}
unsafe extern "system" fn name_Finalize(iface: *mut IAssemblyName) -> HRESULT {
    // FIXME("%p\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn name_GetDisplayName(
    iface: *mut IAssemblyName,
    buffer: LPOLESTR,
    buflen: LPDWORD,
    flags: DWORD,
) -> HRESULT {
    let name: *mut name = impl_from_IAssemblyName(iface);

    if buflen.is_null() || flags != 0 {
        return E_INVALIDARG;
    }

    // Values are written XML-escaped (Wine 88119343), language first (d3456332). Wine
    // escaped into six heap copies; this measures, then escapes straight into the
    // caller's buffer, with the same output and no allocation to fail.
    let wstr = |p: *const WCHAR| -> &[u16] {
        if p.is_null() { &[] } else { core::slice::from_raw_parts(p, lstrlenW(p) as usize) }
    };
    let attrs: [(&[u8], *const WCHAR); 5] = [
        (b"language", (*name).language),
        (b"processorArchitecture", (*name).arch),
        (b"publicKeyToken", (*name).token),
        (b"type", (*name).type_),
        (b"version", (*name).version),
    ];
    let mut len = escaped_len(wstr((*name).name)) + 1;
    for (key, value) in attrs.iter() {
        if !value.is_null() {
            len += key.len() + escaped_len(wstr(*value)) + 4; // ,key="value"
        }
    }
    if len > *buflen as usize {
        *buflen = len as DWORD;
        return HRESULT_FROM_WIN32!(ERROR_INSUFFICIENT_BUFFER);
    }
    if buffer.is_null() {
        return E_INVALIDARG; // the C wrote through it
    }
    let out = core::slice::from_raw_parts_mut(buffer, len);
    let mut n = escape_into(wstr((*name).name), out);
    for (key, value) in attrs.iter() {
        if value.is_null() {
            continue;
        }
        out[n] = b',' as u16;
        n += 1;
        for b in key.iter() {
            out[n] = *b as u16;
            n += 1;
        }
        out[n] = b'=' as u16;
        out[n + 1] = b'"' as u16;
        n += 2;
        n += escape_into(wstr(*value), &mut out[n..]);
        out[n] = b'"' as u16;
        n += 1;
    }
    out[n] = 0;
    return S_OK;
}
unsafe extern "system" fn name_Reserved(
    iface: *mut IAssemblyName,
    riid: REFIID,
    pUnkReserved1: *mut IUnknown,
    pUnkReserved2: *mut IUnknown,
    szReserved: LPCOLESTR,
    llReserved: LONGLONG,
    pvReserved: LPVOID,
    cbReserved: DWORD,
    ppReserved: *mut LPVOID,
) -> HRESULT {
    // FIXME("%p, %s, %p, %p, %s, %s, %p, %ld, %p\n", iface, debugstr_guid(riid), pUnkReserved1, pUnkReserved2, debugstr_w(szReserved), wine_dbgstr_longlong(llReserved), pvReserved, cbReserved, ppReserved);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn get_name_attribute(iface: *mut IAssemblyName, id: name_attr_id) -> *const WCHAR {
    let name: *mut name = impl_from_IAssemblyName(iface);

    match id as ::core::ffi::c_uint {
        NAME_ATTR_ID_NAME => return (*name).name,
        NAME_ATTR_ID_ARCH => return (*name).arch,
        NAME_ATTR_ID_TOKEN => return (*name).token,
        NAME_ATTR_ID_TYPE => return (*name).type_,
        NAME_ATTR_ID_VERSION => return (*name).version,
        NAME_ATTR_ID_LANGUAGE => return (*name).language,
        _ => {
            ERR!("unhandled name attribute %u\n", id as ::core::ffi::c_uint);
        }
    }
    return core::ptr::null::<WCHAR>();
}

unsafe extern "system" fn name_GetName(
    iface: *mut IAssemblyName,
    buflen: LPDWORD,
    buffer: *mut WCHAR,
) -> HRESULT {
    let mut name: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut len: i32 = 0;

    if buflen.is_null() || buffer.is_null() {
        return E_INVALIDARG;
    }

    name = get_name_attribute(iface, NAME_ATTR_ID_NAME) as *const WCHAR;
    len = lstrlenW(name as LPCWSTR) as i32 + 1;
    if (len as DWORD) > *buflen {
        *buflen = len as DWORD;
        return HRESULT_FROM_WIN32!(ERROR_INSUFFICIENT_BUFFER);
    }
    lstrcpyW(buffer as LPWSTR, name as LPCWSTR);
    *buflen = (len + 3) as DWORD;
    return S_OK;
}

unsafe extern "C" fn parse_version(version: *mut WCHAR, high: *mut DWORD, low: *mut DWORD) -> HRESULT {
    let mut ver: [WORD; 4] = [0; 4];
    let mut p: *mut WCHAR;
    let mut q: *mut WCHAR;
    let mut i: core::ffi::c_uint;

    memset(
        core::ptr::addr_of_mut!(ver) as *mut WORD as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<[WORD; 4]>(),
    );
    i = 0;
    p = version;
    while i < 4 {
        if *p == 0 {
            break;
        }
        q = wcschr(p, '.' as WCHAR) as *mut WCHAR;
        if !q.is_null() {
            *q = 0 as WCHAR;
        }
        ver[i as usize] = wcstol(
            p,
            core::ptr::null_mut(),
            10,
        ) as WORD;
        if q.is_null() && i < 3 {
            break;
        }
        p = q.offset(1 as isize);
        i = i.wrapping_add(1);
    }
    *high = (((ver[0 as usize] as i32) << 16)
        + ver[1 as usize] as i32) as DWORD;
    *low = (((ver[2 as usize] as i32) << 16)
        + ver[3 as usize] as i32) as DWORD;
    return S_OK;
}

unsafe extern "system" fn name_GetVersion(
    iface: *mut IAssemblyName,
    high: LPDWORD,
    low: LPDWORD,
) -> HRESULT {
    let name: *mut name = impl_from_IAssemblyName(iface);
    let mut version: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    TRACE!("%p, %p, %p\n", iface, high, low);
    if (*name).version.is_null() {
        return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
    }
    version = wcsdup((*name).version) as *mut WCHAR;
    if version.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = parse_version(version, high as *mut DWORD, low as *mut DWORD);
    free(version as *mut core::ffi::c_void);
    return hr;
}
unsafe extern "system" fn name_IsEqual(
    name1: *mut IAssemblyName,
    name2: *mut IAssemblyName,
    flags: DWORD,
) -> HRESULT {
    // FIXME("%p, %p, 0x%08lx\n", name1, name2, flags);
    E_NOTIMPL
}
unsafe extern "system" fn name_Clone(
    iface: *mut IAssemblyName,
    name: *mut *mut IAssemblyName,
) -> HRESULT {
    // FIXME("%p, %p\n", iface, name);
    E_NOTIMPL
}

unsafe extern "C" fn parse_value(str: *const WCHAR, len: *mut ::core::ffi::c_uint) -> *mut WCHAR {
    let mut p: *const WCHAR = str;
    if *p != b'"' as u16 {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    p = p.add(1);
    while *p != 0 && *p != b'"' as u16 {
        p = p.add(1);
    }
    if *p == 0 {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    *len = p.offset_from(str) as ::core::ffi::c_uint;
    unescape!(str.add(1), *len - 1)
}

unsafe extern "C" fn parse_displayname(mut name: *mut name, mut displayname: *const WCHAR) -> HRESULT {
    let mut p: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut q: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut len: c_uint = 0;

    p = displayname;
    q = displayname;
    while *q != 0 && *q != (',' as u16) {
        q = q.offset(1);
    }
    len = q.offset_from(p) as ::core::ffi::c_longlong as c_uint;
    (*name).name = unescape!(p, len);
    if (*name).name.is_null() {
        return E_INVALIDARG; // Wine 88119343: a malformed escape (or no memory)
    }
    if *q == 0 {
        return S_OK;
    }

    loop {
        q = q.offset(1);
        p = q;
        while *q != 0 && *q != ('=' as u16) {
            q = q.offset(1);
        }
        if *q == 0 {
            return E_INVALIDARG;
        }
        len = q.offset_from(p) as ::core::ffi::c_longlong as c_uint;
        if len == ARRAY_SIZE!(RUSTCONV_WSTR_6778843CDE2A) - 1
            && memcmp(
                p as *const c_void,
                RUSTCONV_WSTR_6778843CDE2A.as_ptr() as *const c_void,
                (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) == 0
        {
            q = q.offset(1);
            p = q;
            (*name).arch = parse_value(p, &mut len as *mut c_uint);
            if (*name).arch.is_null() {
                return E_INVALIDARG;
            }
            q = q.offset(len as isize);
        } else if len == ARRAY_SIZE!(RUSTCONV_WSTR_0033B53065C4) - 1
            && memcmp(
                p as *const c_void,
                RUSTCONV_WSTR_0033B53065C4.as_ptr() as *const c_void,
                (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) == 0
        {
            q = q.offset(1);
            p = q;
            (*name).token = parse_value(p, &mut len as *mut c_uint);
            if (*name).token.is_null() {
                return E_INVALIDARG;
            }
            q = q.offset(len as isize);
        } else if len == ARRAY_SIZE!(RUSTCONV_WSTR_3B8BF4000A7A) - 1
            && memcmp(
                p as *const c_void,
                RUSTCONV_WSTR_3B8BF4000A7A.as_ptr() as *const c_void,
                (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) == 0
        {
            q = q.offset(1);
            p = q;
            (*name).type_ = parse_value(p, &mut len as *mut c_uint);
            if (*name).type_.is_null() {
                return E_INVALIDARG;
            }
            q = q.offset(len as isize);
        } else if len == ARRAY_SIZE!(RUSTCONV_WSTR_7C60158E705C) - 1
            && memcmp(
                p as *const c_void,
                RUSTCONV_WSTR_7C60158E705C.as_ptr() as *const c_void,
                (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) == 0
        {
            q = q.offset(1);
            p = q;
            (*name).version = parse_value(p, &mut len as *mut c_uint);
            if (*name).version.is_null() {
                return E_INVALIDARG;
            }
            q = q.offset(len as isize);
        } else if len == ARRAY_SIZE!(RUSTCONV_WSTR_LANGUAGE) - 1
            && memcmp(
                p as *const c_void,
                RUSTCONV_WSTR_LANGUAGE.as_ptr() as *const c_void,
                (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) == 0
        {
            // Wine d3456332
            q = q.offset(1);
            p = q;
            (*name).language = parse_value(p, &mut len as *mut c_uint);
            if (*name).language.is_null() {
                return E_INVALIDARG;
            }
            q = q.offset(len as isize);
        } else {
            return HRESULT_FROM_WIN32!(ERROR_SXS_INVALID_ASSEMBLY_IDENTITY_ATTRIBUTE_NAME);
        }
        while *q != 0 && *q != (',' as u16) {
            q = q.offset(1);
        }
        if *q == 0 {
            break;
        }
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateAssemblyNameObject(
    obj: *mut LPASSEMBLYNAME,
    assembly: LPCWSTR,
    flags: DWORD,
    reserved: LPVOID,
) -> HRESULT {
    let mut name: *mut name = core::ptr::null_mut::<name>();
    let mut hr: HRESULT = 0;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/sxs/name.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"CreateAssemblyNameObject\0" as *const u8 as *const core::ffi::c_char,
            369 as core::ffi::c_int,
            b"%p, %s, 0x%08lx, %p\n\0" as *const u8 as *const core::ffi::c_char,
            obj,
            debugstr_w(assembly as *const WCHAR),
            flags,
            reserved,
        );
    }

    if obj.is_null() {
        return E_INVALIDARG;
    }

    *obj = core::ptr::null_mut::<IAssemblyName>();
    if assembly.is_null()
        || *assembly.offset(0 as isize) == 0
        || flags != CANOF_PARSE_DISPLAY_NAME as DWORD
    {
        return E_INVALIDARG;
    }

    name = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<name>() as size_t) as _,
    ) as *mut name;
    if name.is_null() {
        return E_OUTOFMEMORY;
    }

    (*name).IAssemblyName_iface.lpVtbl = core::ptr::addr_of!(name_vtbl);
    (*name).refs = 1 as LONG;

    hr = parse_displayname(name, assembly as *const WCHAR);
    if hr != S_OK {
        free((*name).name as *mut core::ffi::c_void);
        free((*name).arch as *mut core::ffi::c_void);
        free((*name).token as *mut core::ffi::c_void);
        free((*name).type_ as *mut core::ffi::c_void);
        free((*name).version as *mut core::ffi::c_void);
        free((*name).language as *mut core::ffi::c_void);
        free(name as *mut core::ffi::c_void);
        return hr;
    }

    *obj = core::ptr::addr_of_mut!((*name).IAssemblyName_iface) as LPASSEMBLYNAME;
    return S_OK;
}

// COM vtable tables — generated from name.c by vtbl_gen.py
/// name.c:275 `static const IAssemblyNameVtbl name_vtbl`  (slot order: rust:types_amd64.rs)
pub static name_vtbl: IAssemblyNameVtbl = IAssemblyNameVtbl {
    QueryInterface: Some(name_QueryInterface),
    AddRef: Some(name_AddRef),
    Release: Some(name_Release),
    SetProperty: Some(name_SetProperty),
    GetProperty: Some(name_GetProperty),
    Finalize: Some(name_Finalize),
    GetDisplayName: Some(name_GetDisplayName),
    Reserved: Some(name_Reserved),
    GetName: Some(name_GetName),
    GetVersion: Some(name_GetVersion),
    IsEqual: Some(name_IsEqual),
    Clone: Some(name_Clone),
};
