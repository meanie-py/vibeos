use crate::jscript::jsstr::jsstr_extract;
use crate::jscript::jsstr::jsstr_free;
use crate::jscript::jsstr::jsstr_rope_flatten;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

pub unsafe extern "C" fn jsstr_length(str: *mut jsstr_t) -> ::core::ffi::c_uint {
    return (*str).length_flags >> JSSTR_LENGTH_SHIFT;
}

pub unsafe extern "C" fn jsstr_tag(str: *mut jsstr_t) -> jsstr_tag_t {
    return ((*str).length_flags & JSSTR_FLAG_TAG_MASK as ::core::ffi::c_uint) as jsstr_tag_t;
}

pub unsafe extern "C" fn jsstr_is_inline(mut str: *mut jsstr_t) -> BOOL {
    return (jsstr_tag(str) as ::core::ffi::c_uint
        == JSSTR_INLINE as ::core::ffi::c_int as ::core::ffi::c_uint) as BOOL;
}

pub unsafe extern "C" fn jsstr_is_heap(str: *mut jsstr_t) -> BOOL {
    return (jsstr_tag(str) as ::core::ffi::c_uint
        == JSSTR_HEAP as ::core::ffi::c_uint) as i32;
}

pub unsafe extern "C" fn jsstr_is_rope(str: *mut jsstr_t) -> BOOL {
    return (jsstr_tag(str) as ::core::ffi::c_uint
        == JSSTR_ROPE as ::core::ffi::c_uint) as ::core::ffi::c_int;
}

pub unsafe extern "C" fn jsstr_alloc(str: *const WCHAR) -> *mut jsstr_t {
    return jsstr_alloc_len(str, lstrlenW(str as LPCWSTR) as ::core::ffi::c_uint);
}

pub unsafe extern "C" fn jsstr_release(str: *mut jsstr_t) {
    (*str).ref_ = (*str).ref_.wrapping_sub(1);
    if (*str).ref_ == 0 {
        jsstr_free(str);
    }
}

pub unsafe extern "C" fn jsstr_addref(str: *mut jsstr_t) -> *mut jsstr_t {
    (*str).ref_ = (*str).ref_.wrapping_add(1);
    return str;
}

pub unsafe extern "C" fn jsstr_as_inline(str: *mut jsstr_t) -> *mut jsstr_inline_t {
    return (str as *mut u8).wrapping_sub(core::mem::offset_of!(jsstr_inline_t, str_)) as *mut jsstr_inline_t;
}

pub unsafe extern "C" fn jsstr_as_heap(str: *mut jsstr_t) -> *mut jsstr_heap_t {
    return CONTAINING_RECORD!(str, jsstr_heap_t, str_);
}

pub unsafe extern "C" fn jsstr_as_rope(str: *mut jsstr_t) -> *mut jsstr_rope_t {
    return (str as usize).wrapping_sub(core::mem::offset_of!(jsstr_rope_t, str_)) as *mut jsstr_rope_t;
}

pub unsafe extern "C" fn jsstr_flatten(str: *mut jsstr_t) -> *const WCHAR {
    if jsstr_is_inline(str) != 0 {
        return core::ptr::addr_of_mut!((*jsstr_as_inline(str)).buf) as *const WCHAR;
    } else if jsstr_is_heap(str) != 0 {
        return (*jsstr_as_heap(str)).buf as *const WCHAR;
    } else {
        return jsstr_rope_flatten(jsstr_as_rope(str));
    }
}

pub unsafe extern "C" fn jsstr_flush(mut str: *mut jsstr_t, mut buf: *mut WCHAR) -> u32 {
    let mut len: u32 = jsstr_length(str);
    if jsstr_is_inline(str) != 0 {
        memcpy(
            buf as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*jsstr_as_inline(str)).buf) as *const core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
    } else if jsstr_is_heap(str) != 0 {
        memcpy(
            buf as *mut core::ffi::c_void,
            (*jsstr_as_heap(str)).buf as *const core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
    } else {
        let mut rope: *mut jsstr_rope_t = jsstr_as_rope(str);
        jsstr_flush((*rope).left, buf);
        jsstr_flush(
            (*rope).right,
            buf.add(jsstr_length((*rope).left) as usize),
        );
    }
    return len;
}

pub unsafe extern "C" fn jsstr_substr(str: *mut jsstr_t, off: u32, len: u32) -> *mut jsstr_t {
    let mut ret: *mut jsstr_t = core::ptr::null_mut();
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    ret = jsstr_alloc_buf(len, core::ptr::addr_of_mut!(ptr));
    if !ret.is_null() {
        jsstr_extract(str, off, len, ptr);
    }
    return ret;
}

pub unsafe extern "C" fn jsstr_eq(left: *mut jsstr_t, right: *mut jsstr_t) -> BOOL {
    return (jsstr_length(left) == jsstr_length(right) && jsstr_cmp(left, right) == 0) as BOOL;
}
