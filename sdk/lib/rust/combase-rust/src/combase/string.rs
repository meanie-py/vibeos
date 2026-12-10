use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut empty: [WCHAR; 1] = [0; 1];

#[repr(C)]
#[derive(Copy, Clone)]
pub struct hstring_header {
    pub flags: UINT32,
    pub length: UINT32,
    pub padding1: UINT32,
    pub padding2: UINT32,
    pub str_: *const WCHAR,
}
pub type Phstring_header = *mut hstring_header;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct hstring_private {
    pub header: hstring_header,
    pub refcount: LONG,
    pub buffer: [WCHAR; 1],
}
pub type Phstring_private = *mut hstring_private;

pub const HSTRING_REFERENCE_FLAG: i32 = 1;

unsafe extern "C" fn impl_from_HSTRING(string: HSTRING) -> *mut hstring_private {
    return string as *mut hstring_private;
}

unsafe extern "C" fn impl_from_HSTRING_HEADER(header: *mut HSTRING_HEADER) -> *mut hstring_private {
    return CONTAINING_RECORD!(header, hstring_private, header);
}

unsafe extern "C" fn impl_from_HSTRING_BUFFER(buffer: HSTRING_BUFFER) -> *mut hstring_private {
    CONTAINING_RECORD!(buffer, hstring_private, buffer)
}

unsafe extern "C" fn alloc_string(len: UINT32, out: *mut HSTRING) -> BOOL {
    let priv_: *mut hstring_private = malloc(
        core::mem::offset_of!(hstring_private, buffer)
            + (len as usize + 1) * core::mem::size_of::<WCHAR>(),
    ) as *mut hstring_private;
    if priv_.is_null() {
        return (FALSE) as BOOL;
    }

    (*priv_).header.flags = 0;
    (*priv_).header.length = len;
    (*priv_).header.str_ = &raw mut (*priv_).buffer as *mut WCHAR;

    (*priv_).refcount = 1;
    *(&raw mut (*priv_).buffer as *mut WCHAR).add(len as usize) = '\0' as WCHAR;

    *out = priv_ as HSTRING;
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsCreateString(ptr: LPCWSTR, len: UINT32, out: *mut HSTRING) -> HRESULT {
    let mut priv_: *mut hstring_private = core::ptr::null_mut();

    WINE_TRACE!("(%s, %u, %p)\n", debugstr_wn(ptr as *const WCHAR, len as i32), len, out);

    if out.is_null() {
        return E_INVALIDARG;
    }
    if len == 0 {
        *out = core::ptr::null_mut();
        return S_OK;
    }
    if ptr.is_null() {
        return E_POINTER;
    }
    if alloc_string(len, out) == 0 {
        return E_OUTOFMEMORY;
    }
    priv_ = impl_from_HSTRING(*out);
    memcpy(
        &raw mut (*priv_).buffer as *mut WCHAR as *mut core::ffi::c_void,
        ptr as *const core::ffi::c_void,
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsCreateStringReference(
    ptr: LPCWSTR,
    len: UINT32,
    header: *mut HSTRING_HEADER,
    out: *mut HSTRING,
) -> HRESULT {
    let priv_0: *mut hstring_private = impl_from_HSTRING_HEADER(header);

    if out.is_null() || header.is_null() {
        return E_INVALIDARG;
    }
    if !ptr.is_null() && *ptr.offset(len as isize) != '\0' as u16 {
        return E_INVALIDARG;
    }
    if len == 0 {
        *out = core::ptr::null_mut();
        return S_OK;
    }
    if ptr.is_null() {
        return E_POINTER;
    }

    (*priv_0).header.str_ = ptr as *const u16;
    (*priv_0).header.length = len;
    (*priv_0).header.flags = HSTRING_REFERENCE_FLAG as UINT32;

    *out = priv_0 as HSTRING;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn WindowsDeleteString(str: HSTRING) -> HRESULT {
    let priv_0: *mut hstring_private = impl_from_HSTRING(str);

    if str.is_null() {
        return S_OK;
    }
    if (*priv_0).header.flags & (HSTRING_REFERENCE_FLAG as UINT32) != 0 {
        return S_OK;
    }
    if InterlockedDecrement(&raw mut (*priv_0).refcount) == 0 {
        free(priv_0 as *mut core::ffi::c_void);
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsDuplicateString(str: HSTRING, out: *mut HSTRING) -> HRESULT {
    let priv_: *mut hstring_private = impl_from_HSTRING(str);

    if out.is_null() {
        return E_INVALIDARG;
    }
    if str.is_null() {
        *out = core::ptr::null_mut();
        return S_OK;
    }
    if (*priv_).header.flags & (HSTRING_REFERENCE_FLAG as UINT32) != 0 {
        return WindowsCreateString((*priv_).header.str_, (*priv_).header.length, out);
    }
    InterlockedIncrement(core::ptr::addr_of_mut!((*priv_).refcount));
    *out = str;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsPreallocateStringBuffer(
    len: UINT32,
    outptr: *mut *mut WCHAR,
    out: *mut HSTRING_BUFFER,
) -> HRESULT {
    let mut priv_0: *mut hstring_private = core::ptr::null_mut::<hstring_private>();
    let mut str: HSTRING = core::ptr::null_mut::<HSTRING__>();
    if outptr.is_null() || out.is_null() {
        return E_POINTER;
    }
    if len == 0 {
        *outptr = core::ptr::addr_of!(empty) as *const WCHAR as LPWSTR as *mut WCHAR;
        *out = core::ptr::null_mut::<HSTRING_BUFFER__>();
        return S_OK;
    }
    if alloc_string(len, &raw mut str) == 0 {
        return E_OUTOFMEMORY;
    }
    priv_0 = impl_from_HSTRING(str);
    *outptr = core::ptr::addr_of_mut!((*priv_0).buffer) as *mut WCHAR;
    *out = core::ptr::addr_of_mut!((*priv_0).buffer) as HSTRING_BUFFER;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsDeleteStringBuffer(buf: HSTRING_BUFFER) -> HRESULT {
    let mut priv_: *mut hstring_private = core::ptr::null_mut();

    if !buf.is_null() {
        priv_ = impl_from_HSTRING_BUFFER(buf);
    }

    WindowsDeleteString(priv_ as HSTRING)
}

#[no_mangle]
pub unsafe extern "system" fn WindowsPromoteStringBuffer(buf: HSTRING_BUFFER, out: *mut HSTRING) -> HRESULT {
    let priv_: *mut hstring_private = impl_from_HSTRING_BUFFER(buf);

    if out.is_null() {
        return E_POINTER;
    }
    if buf.is_null() {
        *out = core::ptr::null_mut();
        return S_OK;
    }
    if *(core::ptr::addr_of_mut!((*priv_).buffer) as *mut WCHAR).offset((*priv_).header.length as isize) as i32 != 0
        || (*priv_).header.flags & (HSTRING_REFERENCE_FLAG as UINT32) != 0
        || (*priv_).refcount != 1
    {
        return E_INVALIDARG;
    }
    *out = priv_ as HSTRING;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsGetStringLen(str: HSTRING) -> UINT32 {
    let priv_: *mut hstring_private = impl_from_HSTRING(str);

    if str.is_null() {
        return 0;
    }
    return (*priv_).header.length;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsGetStringRawBuffer(str: HSTRING, len: *mut UINT32) -> LPCWSTR {
    let priv_: *mut hstring_private = impl_from_HSTRING(str);

    if str.is_null() {
        if !len.is_null() {
            *len = 0;
        }
        return core::ptr::addr_of!(empty) as LPCWSTR;
    }
    if !len.is_null() {
        *len = (*priv_).header.length;
    }
    return (*priv_).header.str_ as LPCWSTR;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsStringHasEmbeddedNull(str: HSTRING, out: *mut BOOL) -> HRESULT {
    let mut i: UINT32;
    let priv_: *mut hstring_private = impl_from_HSTRING(str);

    if out.is_null() {
        return E_INVALIDARG;
    }
    if str.is_null() {
        *out = (FALSE as i32);
        return S_OK;
    }
    i = 0;
    while i < (*priv_).header.length {
        if *(*priv_).header.str_.offset(i as isize) == '\0' as WCHAR {
            *out = (TRUE as i32);
            return S_OK;
        }
        i = i.wrapping_add(1);
    }
    *out = (FALSE as i32);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsSubstring(str: HSTRING, start: UINT32, out: *mut HSTRING) -> HRESULT {
    let priv_: *mut hstring_private = impl_from_HSTRING(str);
    let len: UINT32 = WindowsGetStringLen(str);

    if out.is_null() {
        return E_INVALIDARG;
    }
    if start > len {
        return E_BOUNDS;
    }
    if start == len {
        *out = core::ptr::null_mut();
        return S_OK;
    }
    WindowsCreateString(
        (*priv_).header.str_.offset(start as isize),
        len.wrapping_sub(start),
        out,
    )
}

#[no_mangle]
pub unsafe extern "system" fn WindowsSubstringWithSpecifiedLength(
    str: HSTRING,
    start: UINT32,
    len: UINT32,
    out: *mut HSTRING,
) -> HRESULT {
    let priv_: *mut hstring_private = impl_from_HSTRING(str);

    if out.is_null() {
        return E_INVALIDARG;
    }
    if start.wrapping_add(len) < start
        || start.wrapping_add(len) > WindowsGetStringLen(str)
    {
        return E_BOUNDS;
    }
    if len == 0 {
        *out = core::ptr::null_mut();
        return S_OK;
    }
    WindowsCreateString(
        (*priv_).header.str_.offset(start as isize),
        len,
        out,
    )
}
#[no_mangle]
pub unsafe extern "system" fn WindowsConcatString(str1: HSTRING, str2: HSTRING, out: *mut HSTRING) -> HRESULT {
    let priv1: *mut hstring_private = impl_from_HSTRING(str1);
    let priv2: *mut hstring_private = impl_from_HSTRING(str2);
    let mut priv_: *mut hstring_private;

    if out.is_null() {
        return E_INVALIDARG;
    }
    if str1.is_null() {
        return WindowsDuplicateString(str2, out);
    }
    if str2.is_null() {
        return WindowsDuplicateString(str1, out);
    }
    if (*priv1).header.length == 0 && (*priv2).header.length == 0 {
        *out = core::ptr::null_mut();
        return S_OK;
    }
    if alloc_string((*priv1).header.length + (*priv2).header.length, out) == 0 {
        return E_OUTOFMEMORY;
    }
    priv_ = impl_from_HSTRING(*out);
    memcpy(
        core::ptr::addr_of_mut!((*priv_).buffer) as *mut u16 as *mut core::ffi::c_void,
        (*priv1).header.str_ as *const core::ffi::c_void,
        ((*priv1).header.length as usize) * core::mem::size_of::<u16>(),
    );
    memcpy(
        (core::ptr::addr_of_mut!((*priv_).buffer) as *mut u16).offset((*priv1).header.length as isize)
            as *mut core::ffi::c_void,
        (*priv2).header.str_ as *const core::ffi::c_void,
        ((*priv2).header.length as usize) * core::mem::size_of::<u16>(),
    );
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsIsStringEmpty(str: HSTRING) -> BOOL {
    let priv_: *mut hstring_private = impl_from_HSTRING(str);

    if str.is_null() {
        return (TRUE) as BOOL;
    }
    return ((*priv_).header.length == 0) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsCompareStringOrdinal(str1: HSTRING, str2: HSTRING, res: *mut INT32) -> HRESULT {
    let mut priv1: *mut hstring_private = impl_from_HSTRING(str1);
    let mut priv2: *mut hstring_private = impl_from_HSTRING(str2);
    let mut buf1: *const WCHAR = core::ptr::addr_of!(empty) as *const WCHAR;
    let mut buf2: *const WCHAR = core::ptr::addr_of!(empty) as *const WCHAR;
    let mut len1: UINT32 = 0;
    let mut len2: UINT32 = 0;

    if res.is_null() {
        return E_INVALIDARG;
    }
    if str1 == str2 {
        *res = 0;
        return S_OK;
    }
    if !str1.is_null() {
        buf1 = (*priv1).header.str_;
        len1 = (*priv1).header.length;
    }
    if !str2.is_null() {
        buf2 = (*priv2).header.str_;
        len2 = (*priv2).header.length;
    }
    *res = (CompareStringOrdinal(buf1, len1 as INT, buf2, len2 as INT, (FALSE) as BOOL) as i32
        - (CSTR_EQUAL as i32)) as INT32;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn WindowsTrimStringStart(
    str1: HSTRING,
    str2: HSTRING,
    out: *mut HSTRING,
) -> HRESULT {
    let priv1: *mut hstring_private = impl_from_HSTRING(str1);
    let priv2: *mut hstring_private = impl_from_HSTRING(str2);
    let mut start: UINT32;

    if out.is_null() || str2.is_null() || (*priv2).header.length == 0 {
        return E_INVALIDARG;
    }
    if str1.is_null() {
        *out = core::ptr::null_mut();
        return S_OK;
    }
    start = 0;
    while start < (*priv1).header.length {
        if wmemchr(
            (*priv2).header.str_,
            *(*priv1).header.str_.offset(start as isize),
            ((*priv2).header.length) as _,
        )
        .is_null()
        {
            break;
        }
        start = start.wrapping_add(1);
    }
    return if start != 0 {
        WindowsCreateString(
            (*priv1).header.str_.offset(start as isize) as LPCWSTR,
            (*priv1).header.length.wrapping_sub(start),
            out,
        )
    } else {
        WindowsDuplicateString(str1, out)
    };
}

#[no_mangle]
pub unsafe extern "system" fn WindowsTrimStringEnd(str1: HSTRING, str2: HSTRING, out: *mut HSTRING) -> HRESULT {
    let priv1: *mut hstring_private = impl_from_HSTRING(str1);
    let priv2: *mut hstring_private = impl_from_HSTRING(str2);
    let mut len: UINT32;

    if out.is_null() || str2.is_null() || (*priv2).header.length == E_INVALIDARG as UINT32 {
        return E_INVALIDARG;
    }
    if str1.is_null() {
        *out = core::ptr::null_mut();
        return S_OK;
    }
    len = (*priv1).header.length;
    while len > 0 as UINT32 {
        if wmemchr((*priv2).header.str_, *(*priv1).header.str_.offset((len - 1 as UINT32) as isize), ((*priv2).header.length) as _).is_null() {
            break;
        }
        len -= 1;
    }
    if len < (*priv1).header.length {
        WindowsCreateString((*priv1).header.str_, len, out)
    } else {
        WindowsDuplicateString(str1, out)
    }
}
