use crate::prelude::*;
use core::ffi::c_void;

// Pure arithmetic: safe (and private, so no C ABI needed).
fn ME_GetOptimalBuffer(nLen: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return (((::core::mem::size_of::<WCHAR>() as ::core::ffi::c_int).wrapping_mul(nLen))
        .wrapping_add(128)
        & !63);
}

unsafe extern "C" fn make_string( free: Option<unsafe extern "C" fn(*mut ME_String)>, ) -> *mut ME_String { let mut s: *mut ME_String = malloc(core::mem::size_of::<ME_String>()) as *mut ME_String; if !s.is_null() { (*s).free = free; } return s; }
#[no_mangle]
pub unsafe extern "C" fn ME_MakeStringConst(str: *const WCHAR, len: i32) -> *mut ME_String {
    let mut s: *mut ME_String = make_string(None);
    if s.is_null() {
        return core::ptr::null_mut();
    }

    (*s).szData = str as *mut WCHAR;
    (*s).nLen = len;
    (*s).nBuffer = 0;
    return s;
}

unsafe extern "C" fn string_free(s: *mut ME_String) {
    free((*s).szData as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ME_MakeStringEmpty(nMaxChars: ::core::ffi::c_int) -> *mut ME_String {
    let mut s: *mut ME_String = make_string(Some(
        string_free as unsafe extern "C" fn(*mut ME_String) -> (),
    ));

    if s.is_null() {
        return ::core::ptr::null_mut::<ME_String>();
    }
    (*s).nLen = nMaxChars;
    (*s).nBuffer = ME_GetOptimalBuffer((*s).nLen + 1 as ::core::ffi::c_int);
    (*s).szData = malloc(
        ((*s).nBuffer as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if (*s).szData.is_null() {
        free(s as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<ME_String>();
    }
    *(*s).szData.offset((*s).nLen as isize) = 0 as WCHAR;
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn ME_MakeStringN(szText: LPCWSTR, nMaxChars: i32) -> *mut ME_String {
    let mut s: *mut ME_String = ME_MakeStringEmpty(nMaxChars);

    if s.is_null() { return core::ptr::null_mut(); }
    memcpy(
        (*s).szData as *mut core::ffi::c_void,
        szText as *const core::ffi::c_void,
        ((*s).nLen as usize) * core::mem::size_of::<WCHAR>(),
    );
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn ME_MakeStringR(mut cRepeat: WCHAR, mut nMaxChars: ::core::ffi::c_int) -> *mut ME_String {
    let mut i: ::core::ffi::c_int;
    let mut s: *mut ME_String = ME_MakeStringEmpty(nMaxChars);
    if s.is_null() {
        return ::core::ptr::null_mut::<ME_String>();
    }
    i = 0 as ::core::ffi::c_int;
    while i < nMaxChars {
        *(*s).szData.offset(i as isize) = cRepeat;
        i += 1;
    }
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn ME_DestroyString(s: *mut ME_String) {
    if s.is_null() {
        return;
    }
    if (*s).free.is_some() {
        ((*s).free.unwrap_unchecked())(s);
    }
    free(s as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ME_InsertString(s: *mut ME_String, ofs: ::core::ffi::c_int, insert: *const WCHAR, len: ::core::ffi::c_int) -> BOOL {
    let new_len: DWORD = ((*s).nLen + len + 1) as DWORD;
    let mut new: *mut WCHAR;

    assert!((*s).nBuffer != 0);
    assert!(ofs <= (*s).nLen);

    if new_len > (*s).nBuffer as DWORD {
        (*s).nBuffer = ME_GetOptimalBuffer(new_len as ::core::ffi::c_int);
        new = realloc(
            (*s).szData as *mut ::core::ffi::c_void,
            ((*s).nBuffer as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if new.is_null() {
            return (FALSE) as BOOL;
        }
        (*s).szData = new;
    }

    memmove(
        (*s).szData.offset(ofs as isize).offset(len as isize) as *mut ::core::ffi::c_void,
        (*s).szData.offset(ofs as isize) as *const ::core::ffi::c_void,
        (((*s).nLen - ofs + 1) as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    memcpy(
        (*s).szData.offset(ofs as isize) as *mut ::core::ffi::c_void,
        insert as *const ::core::ffi::c_void,
        (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    (*s).nLen += len;

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ME_AppendString(s: *mut ME_String, append: *const WCHAR, len: c_int) -> BOOL {
    return ME_InsertString( s, (*s).nLen, append, len );
}
#[no_mangle]
pub unsafe extern "C" fn ME_VSplitString(orig: *mut ME_String, charidx: i32) -> *mut ME_String {
    let mut s: *mut ME_String = core::ptr::null_mut();

    assert!((*orig).nBuffer != 0); /* Not a const string */
    assert!(charidx >= 0);
    assert!(charidx <= (*orig).nLen);

    s = ME_MakeStringN(
        (*orig).szData.offset(charidx as isize) as LPCWSTR,
        (*orig).nLen - charidx,
    );
    if s.is_null() {
        return core::ptr::null_mut();
    }

    (*orig).nLen = charidx;
    *(*orig).szData.offset(charidx as isize) = '\0' as i32 as WCHAR;
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn ME_StrDeleteV(s: *mut ME_String, nVChar: ::core::ffi::c_int, nChars: ::core::ffi::c_int) {
    let mut end_ofs: ::core::ffi::c_int = nVChar + nChars;

    assert!(((((*s).nBuffer != 0) as ::core::ffi::c_int) != 0)); /* Not a const string */
    assert!((((nChars >= 0) as ::core::ffi::c_int) != 0));
    assert!((((nVChar >= 0) as ::core::ffi::c_int) != 0));
    assert!((((end_ofs <= (*s).nLen) as ::core::ffi::c_int) != 0));

    memmove(
        (*s).szData.offset(nVChar as isize) as *mut ::core::ffi::c_void,
        (*s).szData.offset(end_ofs as isize) as *const ::core::ffi::c_void,
        (((*s).nLen - end_ofs + 1) as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    (*s).nLen -= nChars;
}

unsafe extern "C" fn ME_WordBreakProc(
    mut s: LPWSTR,
    mut start: INT,
    mut len: INT,
    mut code: INT,
) -> core::ffi::c_int {
    let reactos: bool = true;
    TRACE!(
        "s==%s, start==%d, len==%d, code==%d\n",
        debugstr_wn(s, len),
        start,
        len,
        code
    );

    match (code) as u32 {
        WB_ISDELIMITER => {
            return ME_IsWSpace(*s.offset(start as isize));
        }
        WB_LEFT | WB_MOVEWORDLEFT => {
            while start != 0
                && ME_IsWSpace(
                    *s.offset((start - 1) as isize),
                ) != 0
            {
                start -= 1;
            }
            if reactos {
                while start != 0
                    && ME_IsWSpace(
                        *s.offset((start - 1) as isize),
                    ) == 0
                    && iswpunct(*s.offset((start - 1) as isize) as wint_t)
                        == 0
                {
                    start -= 1;
                }
            } else {
                while start != 0
                    && ME_IsWSpace(
                        *s.offset((start - 1) as isize),
                    ) == 0
                {
                    start -= 1;
                }
            }
            return start as core::ffi::c_int;
        }
        WB_RIGHT | WB_MOVEWORDRIGHT => {
            if reactos {
                while start < len
                    && ME_IsWSpace(*s.offset(start as isize)) == 0
                    && iswpunct(*s.offset(start as isize) as wint_t) == 0
                {
                    start += 1;
                }
            } else {
                while start < len
                    && ME_IsWSpace(*s.offset(start as isize)) == 0
                {
                    start += 1;
                }
            }
            while start < len && ME_IsWSpace(*s.offset(start as isize)) != 0 {
                start += 1;
            }
            return start as core::ffi::c_int;
        }
        _ => {}
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn ME_CallWordBreakProc(editor: *mut ME_TextEditor, str: *mut WCHAR, len: INT, start: INT, code: INT) -> ::core::ffi::c_int {
    if (*editor).pfnWordBreak.is_none() {
        return ME_WordBreakProc(str as LPWSTR, start, len, code);
    } else if (*editor).bEmulateVersion10() == 0 {
        /* MSDN lied about the third parameter for EditWordBreakProc being the number
         * of characters, it is actually the number of bytes of the string. */
        return (*editor).pfnWordBreak.unwrap_unchecked()(
            str as LPWSTR,
            start,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as INT,
            code,
        );
    } else {
        let mut result: INT = 0;
        let buffer_size: INT = WideCharToMultiByte(
            CP_ACP,
            0,
            str as LPCWSTR,
            len,
            core::ptr::null_mut(),
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        let buffer: *mut core::ffi::c_char =
            malloc(buffer_size as usize) as *mut core::ffi::c_char;
        if buffer.is_null() {
            return 0;
        }
        WideCharToMultiByte(
            CP_ACP,
            0,
            str as LPCWSTR,
            len,
            buffer as LPSTR,
            buffer_size,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        result = (*editor).pfnWordBreak.unwrap_unchecked()(
            buffer as LPWSTR,
            start,
            buffer_size,
            code,
        );
        free(buffer as *mut core::ffi::c_void);
        return result;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_ToUnicode(mut codepage: LONG, mut psz: LPVOID, mut len: *mut INT) -> LPWSTR {
    *len = 0 as INT;
    if psz.is_null() {
        return core::ptr::null_mut();
    }

    if codepage == CP_UNICODE as LONG {
        *len = lstrlenW(psz as LPCWSTR) as INT;
        return psz as LPWSTR;
    } else {
        let mut tmp: *mut WCHAR = core::ptr::null_mut();
        let mut nChars: core::ffi::c_int = MultiByteToWideChar(
            codepage as UINT,
            0 as DWORD,
            psz as LPCSTR,
            -(1 as core::ffi::c_int),
            core::ptr::null_mut(),
            0 as core::ffi::c_int,
        );

        if nChars == 0 {
            return core::ptr::null_mut();
        }

        tmp = malloc(
            (nChars as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if !tmp.is_null() {
            *len = (MultiByteToWideChar(
                codepage as UINT,
                0 as DWORD,
                psz as LPCSTR,
                -(1 as core::ffi::c_int),
                tmp as LPWSTR,
                nChars,
            ) - 1 as core::ffi::c_int) as INT;
        }
        return tmp as LPWSTR;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_EndToUnicode(mut codepage: LONG, mut psz: LPVOID) {
    if codepage != CP_UNICODE as LONG {
        free(psz as *mut ::core::ffi::c_void);
    }
}
