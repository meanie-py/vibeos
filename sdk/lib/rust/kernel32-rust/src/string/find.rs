//! FindNLSString(Ex) and FindStringOrdinal (upstream 37986cf6e6a, Wine's kernelbase). The
//! linguistic search itself is nlssort-rust's `Sort::find`.
use crate::string::locale::CompareStringOrdinal;
use crate::string::nls_subst::*;
use ntdll_sys::nt::*;

const FIND_STARTSWITH: DWORD = 0x0010_0000;
const FIND_ENDSWITH: DWORD = 0x0020_0000;
const FIND_FROMSTART: DWORD = 0x0040_0000;
const FIND_FROMEND: DWORD = 0x0080_0000;

extern "system" {
    fn SetLastError(code: DWORD);
    fn LocaleNameToLCID(name: LPCWSTR, flags: DWORD) -> LCID;
    fn ConvertDefaultLocale(locale: LCID) -> LCID;
}

/// A caller's string whose -1 length means NUL-terminated.
unsafe fn string<'a>(s: LPCWSTR, len: INT) -> &'a [u16] {
    let len = if len < 0 { (0..).take_while(|&i| *s.add(i) != 0).count() } else { len as usize };
    core::slice::from_raw_parts(s, len)
}

unsafe fn find(lcid: LCID, flags: DWORD, src: LPCWSTR, srclen: INT, value: LPCWSTR, valuelen: INT, found: *mut INT) -> INT {
    if lcid == 0 || src.is_null() || srclen == 0 || srclen < -1 || value.is_null() || valuelen == 0 || valuelen < -1 {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return -1;
    }
    match crate::string::ntsort::nt_find_string(lcid, flags, string(src, srclen), string(value, valuelen)) {
        Ok(Some((at, len))) => {
            if !found.is_null() {
                *found = len as INT;
            }
            at as INT
        }
        Ok(None) => -1,
        Err(code) => {
            SetLastError(code);
            -1
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn FindNLSString(
    locale: LCID,
    flags: DWORD,
    src: LPCWSTR,
    srclen: INT,
    value: LPCWSTR,
    valuelen: INT,
    found: *mut INT,
) -> INT {
    find(ConvertDefaultLocale(locale), flags, src, srclen, value, valuelen, found)
}

/// The version, reserved and handle arguments must be null, and are ignored, as in Wine.
#[no_mangle]
pub unsafe extern "system" fn FindNLSStringEx(
    locale: LPCWSTR,
    flags: DWORD,
    src: LPCWSTR,
    srclen: INT,
    value: LPCWSTR,
    valuelen: INT,
    found: *mut INT,
    _version: LPNLSVERSIONINFO,
    _reserved: LPVOID,
    _handle: LPARAM,
) -> INT {
    find(LocaleNameToLCID(locale, 0), flags, src, srclen, value, valuelen, found)
}

#[no_mangle]
pub unsafe extern "system" fn FindStringOrdinal(
    flag: DWORD,
    src: LPCWSTR,
    srclen: INT,
    value: LPCWSTR,
    valuelen: INT,
    ignore_case: BOOL,
) -> INT {
    if src.is_null() || value.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return -1;
    }
    if ![FIND_FROMSTART, FIND_FROMEND, FIND_STARTSWITH, FIND_ENDSWITH].contains(&flag) {
        SetLastError(ERROR_INVALID_FLAGS as DWORD);
        return -1;
    }
    let (src, value) = (string(src, srclen), string(value, valuelen));
    SetLastError(0);
    let Some(last) = src.len().checked_sub(value.len()) else { return -1 };
    let equal = |&at: &usize| {
        let len = value.len() as INT;
        CompareStringOrdinal(src[at..].as_ptr(), len, value.as_ptr(), len, (ignore_case != 0).into()) == CSTR_EQUAL as INT
    };
    let at = match flag {
        FIND_FROMSTART => (0..=last).find(equal),
        FIND_FROMEND => (0..=last).rev().find(equal),
        FIND_STARTSWITH => Some(0).filter(equal),
        _ => Some(last).filter(equal),
    };
    at.map_or(-1, |at| at as INT)
}
