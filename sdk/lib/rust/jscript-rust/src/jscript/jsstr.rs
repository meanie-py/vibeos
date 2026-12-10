// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_19B09F673A79: [u16; 4] = [0x004Eu16, 0x0061, 0x004E, 0x0000];
pub static RUSTCONV_WSTR_D7F7B1C3D883: [u16; 10] = [0x0075u16, 0x006E, 0x0064, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0064, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut nan_str: *mut jsstr_t = ::core::ptr::null::<jsstr_t>() as *mut jsstr_t;

static mut empty_str: *mut jsstr_t = ::core::ptr::null::<jsstr_t>() as *mut jsstr_t;

static mut undefined_str: *mut jsstr_t = ::core::ptr::null::<jsstr_t>() as *mut jsstr_t;

static mut null_bstr_str: *mut jsstr_t = ::core::ptr::null::<jsstr_t>() as *mut jsstr_t;

pub const JSSTR_SHORT_STRING_LENGTH: usize = 8;

pub const JSSTR_MAX_ROPE_DEPTH: usize = 100;

pub const TMP_BUF_SIZE: usize = 256;

const _: () = assert!(core::mem::size_of::<jsstr_heap_t>() <= core::mem::size_of::<jsstr_rope_t>());
#[no_mangle]
pub unsafe extern "C" fn debugstr_jsstr(str: *mut jsstr_t) -> *const ::core::ffi::c_char {
    if jsstr_is_inline(str) != 0 {
        debugstr_wn(
            core::ptr::addr_of_mut!((*jsstr_as_inline(str)).buf) as *mut WCHAR,
            jsstr_length(str) as core::ffi::c_int,
        )
    } else if jsstr_is_heap(str) != 0 {
        debugstr_wn(
            (*jsstr_as_heap(str)).buf,
            jsstr_length(str) as core::ffi::c_int,
        )
    } else {
        wine_dbg_sprintf(
            b"%s...\0".as_ptr() as *const core::ffi::c_char,
            debugstr_jsstr((*jsstr_as_rope(str)).left),
        )
    }
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_free(str: *mut jsstr_t) {
    match jsstr_tag(str) {
        JSSTR_HEAP => {
            free((*jsstr_as_heap(str)).buf as *mut core::ffi::c_void);
        }
        JSSTR_ROPE => {
            let rope: *mut jsstr_rope_t = jsstr_as_rope(str);
            jsstr_release((*rope).left);
            jsstr_release((*rope).right);
        }
        JSSTR_INLINE => {}
        _ => {}
    }

    free(str as *mut core::ffi::c_void);
}
unsafe extern "C" fn jsstr_init(str: *mut jsstr_t, len: ::core::ffi::c_uint, tag: jsstr_tag_t) {
    (*str).length_flags = len << JSSTR_LENGTH_SHIFT | tag as ::core::ffi::c_uint;
    (*str).ref_ = 1 as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_alloc_buf(len: ::core::ffi::c_uint, buf: *mut *mut WCHAR) -> *mut jsstr_t {
    let mut ret: *mut jsstr_inline_t;
    if len > JSSTR_MAX_LENGTH as ::core::ffi::c_uint {
        return core::ptr::null_mut();
    }
    ret = malloc(
        (core::mem::offset_of!(jsstr_inline_t, buf)
            + (len as usize + 1) * core::mem::size_of::<WCHAR>())
            as size_t,
    ) as *mut jsstr_inline_t;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    jsstr_init(
        core::ptr::addr_of_mut!((*ret).str_),
        len,
        JSSTR_INLINE,
    );
    let data = core::ptr::addr_of_mut!((*ret).buf) as *mut WCHAR;
    *data.add(len as usize) = 0 as WCHAR;
    *buf = data;
    core::ptr::addr_of_mut!((*ret).str_)
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_alloc_len(buf: *const WCHAR, len: ::core::ffi::c_uint) -> *mut jsstr_t {
    let mut ret: *mut jsstr_t;
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    ret = jsstr_alloc_buf(len, &mut ptr);
    if !ret.is_null() {
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            buf as *const ::core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
    }
    ret
}
unsafe extern "C" fn jsstr_rope_extract(str: *mut jsstr_rope_t, off: ::core::ffi::c_uint, len: ::core::ffi::c_uint, buf: *mut WCHAR) {
    let mut left_len: ::core::ffi::c_uint = jsstr_length((*str).left);

    if left_len <= off {
        jsstr_extract((*str).right, off.wrapping_sub(left_len), len, buf);
    } else if left_len >= len.wrapping_add(off) {
        jsstr_extract((*str).left, off, len, buf);
    } else {
        left_len = left_len.wrapping_sub(off);
        jsstr_extract((*str).left, off, left_len, buf);
        jsstr_extract(
            (*str).right,
            0,
            len.wrapping_sub(left_len),
            buf.offset(left_len as isize),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_extract(str: *mut jsstr_t, off: ::core::ffi::c_uint, len: ::core::ffi::c_uint, buf: *mut WCHAR) {
    match jsstr_tag(str) {
        JSSTR_INLINE => {
            memcpy(
                buf as *mut ::core::ffi::c_void,
                (core::ptr::addr_of_mut!((*jsstr_as_inline(str)).buf) as *mut WCHAR).add(off as usize) as *const ::core::ffi::c_void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            return;
        }
        JSSTR_HEAP => {
            memcpy(
                buf as *mut ::core::ffi::c_void,
                (*jsstr_as_heap(str)).buf.add(off as usize) as *const ::core::ffi::c_void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            return;
        }
        JSSTR_ROPE => {
            {
                jsstr_rope_extract(jsstr_as_rope(str), off, len, buf);
            }
        }
        _ => {}
    }
}
unsafe extern "C" fn jsstr_cmp_str(jsstr: *mut jsstr_t, str: *const WCHAR, len: core::ffi::c_uint) -> core::ffi::c_int {
    let mut ret: core::ffi::c_int = 0;
    match jsstr_tag(jsstr) {
        JSSTR_INLINE => {
            ret = memcmp(
                core::ptr::addr_of_mut!((*jsstr_as_inline(jsstr)).buf) as *const core::ffi::c_void,
                str as *const core::ffi::c_void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            return if ret != 0 || jsstr_length(jsstr) == len {
                ret
            } else {
                1
            };
        }
        JSSTR_HEAP => {
            ret = memcmp(
                core::ptr::addr_of_mut!((*jsstr_as_heap(jsstr)).buf) as *const core::ffi::c_void,
                str as *const core::ffi::c_void,
                (len as usize) * core::mem::size_of::<WCHAR>(),
            );
            return if ret != 0 || jsstr_length(jsstr) == len {
                ret
            } else {
                1
            };
        }
        JSSTR_ROPE => {
            let rope: *mut jsstr_rope_t = jsstr_as_rope(jsstr);
            let left_len: core::ffi::c_uint = jsstr_length((*rope).left);

            ret = jsstr_cmp_str((*rope).left, str, min!(len, left_len));
            if ret != 0 || len <= left_len {
                return ret;
            }
            return jsstr_cmp_str((*rope).right, str.add(left_len as usize), len - left_len);
        }
        _ => {}
    }

    assert!(false);
    return 0;
}
unsafe extern "C" fn ropes_cmp(left: *mut jsstr_rope_t, right: *mut jsstr_rope_t) -> ::core::ffi::c_int {
    let mut left_buf: [WCHAR; TMP_BUF_SIZE] = [0; TMP_BUF_SIZE];
    let mut right_buf: [WCHAR; TMP_BUF_SIZE] = [0; TMP_BUF_SIZE];
    let mut left_len: ::core::ffi::c_uint = jsstr_length(core::ptr::addr_of_mut!((*left).str_));
    let mut right_len: ::core::ffi::c_uint = jsstr_length(core::ptr::addr_of_mut!((*right).str_));
    let mut cmp_off: ::core::ffi::c_uint = 0;
    let mut cmp_size: ::core::ffi::c_uint;
    let mut ret: ::core::ffi::c_int;

    while cmp_off < min!(left_len, right_len) {
        cmp_size = min!(left_len, right_len).wrapping_sub(cmp_off);
        if cmp_size > (TMP_BUF_SIZE as u32) {
            cmp_size = (TMP_BUF_SIZE as u32);
        }

        jsstr_rope_extract(left, cmp_off, cmp_size, left_buf.as_mut_ptr());
        jsstr_rope_extract(right, cmp_off, cmp_size, right_buf.as_mut_ptr());
        ret = memcmp(
            left_buf.as_ptr() as *const ::core::ffi::c_void,
            right_buf.as_ptr() as *const ::core::ffi::c_void,
            cmp_size as usize,
        );
        if ret != 0 {
            return ret;
        }

        cmp_off = cmp_off.wrapping_add(cmp_size);
    }

    left_len.wrapping_sub(right_len) as ::core::ffi::c_int
}
unsafe extern "C" fn jsstr_try_flat(str: *mut jsstr_t) -> *const WCHAR {
    if (jsstr_is_inline(str) != 0) {
        (*jsstr_as_inline(str)).buf.as_ptr()
    } else if (jsstr_is_heap(str) != 0) {
        (*jsstr_as_heap(str)).buf
    } else {
        core::ptr::null()
    }
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_cmp(str1: *mut jsstr_t, str2: *mut jsstr_t) -> ::core::ffi::c_int {
    let len1: core::ffi::c_uint = jsstr_length(str1);
    let len2: core::ffi::c_uint = jsstr_length(str2);
    let mut str: *const WCHAR;
    let mut ret: core::ffi::c_int;

    str = jsstr_try_flat(str2);
    if !str.is_null() {
        ret = jsstr_cmp_str(str1, str, min!(len1, len2));
        return if ret != 0 || len1 == len2 {
            ret
        } else {
            -1
        };
    }

    str = jsstr_try_flat(str1);
    if !str.is_null() {
        ret = jsstr_cmp_str(str2, str, min!(len1, len2));
        return if ret != 0 || len1 == len2 {
            -ret
        } else {
            1
        };
    }

    ropes_cmp(jsstr_as_rope(str1), jsstr_as_rope(str2))
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_concat(str1: *mut jsstr_t, str2: *mut jsstr_t) -> *mut jsstr_t {
    let mut len1: ::core::ffi::c_uint = 0;
    let mut len2: ::core::ffi::c_uint = 0;
    let mut ret: *mut jsstr_t = core::ptr::null_mut();
    let mut ptr: *mut WCHAR = core::ptr::null_mut();

    len1 = jsstr_length(str1);
    if len1 == 0 {
        return jsstr_addref(str2);
    }

    len2 = jsstr_length(str2);
    if len2 == 0 {
        return jsstr_addref(str1);
    }

    if len1.wrapping_add(len2) >= JSSTR_SHORT_STRING_LENGTH as ::core::ffi::c_uint {
        let mut depth: ::core::ffi::c_uint = 0;
        let mut depth2: ::core::ffi::c_uint = 0;
        let mut rope: *mut jsstr_rope_t = core::ptr::null_mut();

        depth = if jsstr_is_rope(str1) != 0 {
            (*jsstr_as_rope(str1)).depth
        } else {
            0 as ::core::ffi::c_uint
        };
        depth2 = if jsstr_is_rope(str2) != 0 {
            (*jsstr_as_rope(str2)).depth
        } else {
            0 as ::core::ffi::c_uint
        };
        if depth2 > depth {
            depth = depth2;
        }

        let fresh = depth;
        depth = depth.wrapping_add(1);
        if fresh < JSSTR_MAX_ROPE_DEPTH as ::core::ffi::c_uint {
            if len1.wrapping_add(len2) > JSSTR_MAX_LENGTH as ::core::ffi::c_uint {
                return core::ptr::null_mut();
            }

            rope = malloc(core::mem::size_of::<jsstr_rope_t>() as size_t) as *mut jsstr_rope_t;
            if rope.is_null() {
                return core::ptr::null_mut();
            }

            jsstr_init(
                core::ptr::addr_of_mut!((*rope).str_),
                len1.wrapping_add(len2),
                JSSTR_ROPE,
            );
            (*rope).left = jsstr_addref(str1);
            (*rope).right = jsstr_addref(str2);
            (*rope).depth = depth;
            return core::ptr::addr_of_mut!((*rope).str_);
        }
    }

    ret = jsstr_alloc_buf(len1.wrapping_add(len2), core::ptr::addr_of_mut!(ptr));
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    jsstr_flush(str1, ptr);
    jsstr_flush(str2, ptr.offset(len1 as isize));
    ret
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_rope_flatten(str: *mut jsstr_rope_t) -> *const WCHAR {
    let mut buf: *mut WCHAR = core::ptr::null_mut();
    buf = malloc(
        ((jsstr_length(core::ptr::addr_of_mut!((*str).str_)) + 1) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if buf.is_null() {
        return core::ptr::null();
    }

    jsstr_flush((*str).left, buf);
    jsstr_flush((*str).right, buf.offset(jsstr_length((*str).left) as isize));
    *buf.offset(jsstr_length(core::ptr::addr_of_mut!((*str).str_)) as isize) = 0;

    jsstr_release((*str).left);
    jsstr_release((*str).right);
    (*str).str_.length_flags |= JSSTR_FLAG_FLAT;
    let heap = jsstr_as_heap(core::ptr::addr_of_mut!((*str).str_));
    (*heap).buf = buf;
    buf as *const WCHAR
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_nan() -> *mut jsstr_t {
    jsstr_addref(nan_str)
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_empty() -> *mut jsstr_t {
    jsstr_addref(empty_str)
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_undefined() -> *mut jsstr_t {
    jsstr_addref(undefined_str)
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_null_bstr() -> *mut jsstr_t {
    return jsstr_addref(null_bstr_str);
}
#[no_mangle]
pub unsafe extern "C" fn jsstr_to_bstr(str: *mut jsstr_t, r: *mut BSTR) -> HRESULT {
    if str == null_bstr_str {
        *r = core::ptr::null_mut();
        return S_OK;
    }

    *r = SysAllocStringLen(core::ptr::null_mut(), jsstr_length(str) as UINT);
    if (*r).is_null() {
        return E_OUTOFMEMORY;
    }

    jsstr_flush(str, *r);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn init_strings() -> BOOL {
    let mut ptr: *mut WCHAR = core::ptr::null_mut();

    empty_str = jsstr_alloc_buf(0, &mut ptr);
    if empty_str.is_null() {
        return (FALSE) as BOOL;
    }
    nan_str = jsstr_alloc(RUSTCONV_WSTR_19B09F673A79.as_ptr());
    if nan_str.is_null() {
        return (FALSE) as BOOL;
    }
    undefined_str = jsstr_alloc(RUSTCONV_WSTR_D7F7B1C3D883.as_ptr());
    if undefined_str.is_null() {
        return (FALSE) as BOOL;
    }
    null_bstr_str = jsstr_alloc_buf(0, &mut ptr);
    if null_bstr_str.is_null() {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn free_strings() {
    if !empty_str.is_null() {
        jsstr_release(empty_str);
    }
    if !nan_str.is_null() {
        jsstr_release(nan_str);
    }
    if !undefined_str.is_null() {
        jsstr_release(undefined_str);
    }
    if !null_bstr_str.is_null() {
        jsstr_release(null_bstr_str);
    }
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2012 Jacek Caban for CodeWeavers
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
// #include <assert.h>
//
// #include "jscript.h"
//
// #include "wine/debug.h"
//
// /*
//  * This is the length of a string that is considered to be long enough to be
//  * worth the rope to avoid copy.
//  * This probably could be tuned, but keep it low for a while to better test rope's code.
//  */
// #define JSSTR_SHORT_STRING_LENGTH 8
//
// /*
//  * This is the max rope depth. While faster to allocate, ropes may become slow at access.
//  */
// #define JSSTR_MAX_ROPE_DEPTH 100
//
// const char *debugstr_jsstr(jsstr_t *str)
// {
//     return jsstr_is_inline(str) ? debugstr_wn(jsstr_as_inline(str)->buf, jsstr_length(str))
//         : jsstr_is_heap(str) ? debugstr_wn(jsstr_as_heap(str)->buf, jsstr_length(str))
//         : wine_dbg_sprintf("%s...", debugstr_jsstr(jsstr_as_rope(str)->left));
// }
//
// void jsstr_free(jsstr_t *str)
// {
//     switch(jsstr_tag(str)) {
//     case JSSTR_HEAP:
//         free(jsstr_as_heap(str)->buf);
//         break;
//     case JSSTR_ROPE: {
//         jsstr_rope_t *rope = jsstr_as_rope(str);
//         jsstr_release(rope->left);
//         jsstr_release(rope->right);
//         break;
//     }
//     case JSSTR_INLINE:
//         break;
//     }
//
//     free(str);
// }
//
// static inline void jsstr_init(jsstr_t *str, unsigned len, jsstr_tag_t tag)
// {
//     str->length_flags = len << JSSTR_LENGTH_SHIFT | tag;
//     str->ref = 1;
// }
//
// jsstr_t *jsstr_alloc_buf(unsigned len, WCHAR **buf)
// {
//     jsstr_inline_t *ret;
//
//     if(len > JSSTR_MAX_LENGTH)
//         return NULL;
//
//     ret = malloc(FIELD_OFFSET(jsstr_inline_t, buf[len+1]));
//     if(!ret)
//         return NULL;
//
//     jsstr_init(&ret->str, len, JSSTR_INLINE);
//     ret->buf[len] = 0;
//     *buf = ret->buf;
//     return &ret->str;
// }
//
// jsstr_t *jsstr_alloc_len(const WCHAR *buf, unsigned len)
// {
//     jsstr_t *ret;
//     WCHAR *ptr;
//
//     ret = jsstr_alloc_buf(len, &ptr);
//     if(ret)
//         memcpy(ptr, buf, len*sizeof(WCHAR));
//
//     return ret;
// }
//
// static void jsstr_rope_extract(jsstr_rope_t *str, unsigned off, unsigned len, WCHAR *buf)
// {
//     unsigned left_len = jsstr_length(str->left);
//
//     if(left_len <= off) {
//         jsstr_extract(str->right, off-left_len, len, buf);
//     }else if(left_len >= len+off) {
//         jsstr_extract(str->left, off, len, buf);
//     }else {
//         left_len -= off;
//         jsstr_extract(str->left, off, left_len, buf);
//         jsstr_extract(str->right, 0, len-left_len, buf+left_len);
//     }
// }
//
// void jsstr_extract(jsstr_t *str, unsigned off, unsigned len, WCHAR *buf)
// {
//     switch(jsstr_tag(str)) {
//     case JSSTR_INLINE:
//         memcpy(buf, jsstr_as_inline(str)->buf+off, len*sizeof(WCHAR));
//         return;
//     case JSSTR_HEAP:
//         memcpy(buf, jsstr_as_heap(str)->buf+off, len*sizeof(WCHAR));
//         return;
//     case JSSTR_ROPE:
// #ifdef __REACTOS__
//         jsstr_rope_extract(jsstr_as_rope(str), off, len, buf);
// #else
//         return jsstr_rope_extract(jsstr_as_rope(str), off, len, buf);
// #endif
//     }
// }
//
// static int jsstr_cmp_str(jsstr_t *jsstr, const WCHAR *str, unsigned len)
// {
//     int ret;
//
//     switch(jsstr_tag(jsstr)) {
//     case JSSTR_INLINE:
//         ret = memcmp(jsstr_as_inline(jsstr)->buf, str, len*sizeof(WCHAR));
//         return ret || jsstr_length(jsstr) == len ? ret : 1;
//     case JSSTR_HEAP:
//         ret = memcmp(jsstr_as_heap(jsstr)->buf, str, len*sizeof(WCHAR));
//         return ret || jsstr_length(jsstr) == len ? ret : 1;
//     case JSSTR_ROPE: {
//         jsstr_rope_t *rope = jsstr_as_rope(jsstr);
//         unsigned left_len = jsstr_length(rope->left);
//
//         ret = jsstr_cmp_str(rope->left, str, min(len, left_len));
//         if(ret || len <= left_len)
//             return ret;
//         return jsstr_cmp_str(rope->right, str+left_len, len-left_len);
//     }
//     }
//
//     assert(0);
//     return 0;
// }
//
// #define TMP_BUF_SIZE 256
//
// static int ropes_cmp(jsstr_rope_t *left, jsstr_rope_t *right)
// {
//     WCHAR left_buf[TMP_BUF_SIZE], right_buf[TMP_BUF_SIZE];
//     unsigned left_len = jsstr_length(&left->str);
//     unsigned right_len = jsstr_length(&right->str);
//     unsigned cmp_off = 0, cmp_size;
//     int ret;
//
//     /* FIXME: We can avoid temporary buffers here. */
//     while(cmp_off < min(left_len, right_len)) {
//         cmp_size = min(left_len, right_len) - cmp_off;
//         if(cmp_size > TMP_BUF_SIZE)
//             cmp_size = TMP_BUF_SIZE;
//
//         jsstr_rope_extract(left, cmp_off, cmp_size, left_buf);
//         jsstr_rope_extract(right, cmp_off, cmp_size, right_buf);
//         ret = memcmp(left_buf, right_buf, cmp_size);
//         if(ret)
//             return ret;
//
//         cmp_off += cmp_size;
//     }
//
//     return left_len - right_len;
// }
//
// static inline const WCHAR *jsstr_try_flat(jsstr_t *str)
// {
//     return jsstr_is_inline(str) ? jsstr_as_inline(str)->buf
//         : jsstr_is_heap(str) ? jsstr_as_heap(str)->buf
//         : NULL;
// }
//
// int jsstr_cmp(jsstr_t *str1, jsstr_t *str2)
// {
//     unsigned len1 = jsstr_length(str1);
//     unsigned len2 = jsstr_length(str2);
//     const WCHAR *str;
//     int ret;
//
//     str = jsstr_try_flat(str2);
//     if(str) {
//         ret = jsstr_cmp_str(str1, str, min(len1, len2));
//         return ret || len1 == len2 ? ret : -1;
//     }
//
//     str = jsstr_try_flat(str1);
//     if(str) {
//         ret = jsstr_cmp_str(str2, str, min(len1, len2));
//         return ret || len1 == len2 ? -ret : 1;
//     }
//
//     return ropes_cmp(jsstr_as_rope(str1), jsstr_as_rope(str2));
// }
//
// jsstr_t *jsstr_concat(jsstr_t *str1, jsstr_t *str2)
// {
//     unsigned len1, len2;
//     jsstr_t *ret;
//     WCHAR *ptr;
//
//     len1 = jsstr_length(str1);
//     if(!len1)
//         return jsstr_addref(str2);
//
//     len2 = jsstr_length(str2);
//     if(!len2)
//         return jsstr_addref(str1);
//
//     if(len1 + len2 >= JSSTR_SHORT_STRING_LENGTH) {
//         unsigned depth, depth2;
//         jsstr_rope_t *rope;
//
//         depth = jsstr_is_rope(str1) ? jsstr_as_rope(str1)->depth : 0;
//         depth2 = jsstr_is_rope(str2) ? jsstr_as_rope(str2)->depth : 0;
//         if(depth2 > depth)
//             depth = depth2;
//
//         if(depth++ < JSSTR_MAX_ROPE_DEPTH) {
//             if(len1+len2 > JSSTR_MAX_LENGTH)
//                 return NULL;
//
//             rope = malloc(sizeof(*rope));
//             if(!rope)
//                 return NULL;
//
//             jsstr_init(&rope->str, len1+len2, JSSTR_ROPE);
//             rope->left = jsstr_addref(str1);
//             rope->right = jsstr_addref(str2);
//             rope->depth = depth;
//             return &rope->str;
//         }
//     }
//
//     ret = jsstr_alloc_buf(len1+len2, &ptr);
//     if(!ret)
//         return NULL;
//
//     jsstr_flush(str1, ptr);
//     jsstr_flush(str2, ptr+len1);
//     return ret;
//
// }
//
// C_ASSERT(sizeof(jsstr_heap_t) <= sizeof(jsstr_rope_t));
//
// const WCHAR *jsstr_rope_flatten(jsstr_rope_t *str)
// {
//     WCHAR *buf;
//
//     buf = malloc((jsstr_length(&str->str)+1) * sizeof(WCHAR));
//     if(!buf)
//         return NULL;
//
//     jsstr_flush(str->left, buf);
//     jsstr_flush(str->right, buf+jsstr_length(str->left));
//     buf[jsstr_length(&str->str)] = 0;
//
//     /* Trasform to heap string */
//     jsstr_release(str->left);
//     jsstr_release(str->right);
//     str->str.length_flags |= JSSTR_FLAG_FLAT;
//     return jsstr_as_heap(&str->str)->buf = buf;
// }
//
// static jsstr_t *empty_str, *nan_str, *undefined_str, *null_bstr_str;
//
// jsstr_t *jsstr_nan(void)
// {
//     return jsstr_addref(nan_str);
// }
//
// jsstr_t *jsstr_empty(void)
// {
//     return jsstr_addref(empty_str);
// }
//
// jsstr_t *jsstr_undefined(void)
// {
//     return jsstr_addref(undefined_str);
// }
//
// jsstr_t *jsstr_null_bstr(void)
// {
//     return jsstr_addref(null_bstr_str);
// }
//
// HRESULT jsstr_to_bstr(jsstr_t *str, BSTR *r)
// {
//     if(str == null_bstr_str) {
//         *r = NULL;
//         return S_OK;
//     }
//
//     if(!(*r = SysAllocStringLen(NULL, jsstr_length(str))))
//         return E_OUTOFMEMORY;
//
//     jsstr_flush(str, *r);
//     return S_OK;
// }
//
// BOOL init_strings(void)
// {
//     WCHAR *ptr;
//
//     if(!(empty_str = jsstr_alloc_buf(0, &ptr)))
//         return FALSE;
//     if(!(nan_str = jsstr_alloc(L"NaN")))
//         return FALSE;
//     if(!(undefined_str = jsstr_alloc(L"undefined")))
//         return FALSE;
//     if(!(null_bstr_str = jsstr_alloc_buf(0, &ptr)))
//         return FALSE;
//      return TRUE;
// }
//
// void free_strings(void)
// {
//     if(empty_str)
//         jsstr_release(empty_str);
//     if(nan_str)
//         jsstr_release(nan_str);
//     if(undefined_str)
//         jsstr_release(undefined_str);
//     if(null_bstr_str)
//         jsstr_release(null_bstr_str);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
