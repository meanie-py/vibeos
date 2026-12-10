use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn strbuf_init(buf: *mut strbuf_t) {
    (*buf).size = 8;
    (*buf).len = 0;
    (*buf).buf = malloc((*buf).size as usize) as *mut ::core::ffi::c_char;
}

#[no_mangle]
pub unsafe extern "C" fn strbuf_zero(buf: *mut strbuf_t) {
    (*buf).len = 0;
}
#[no_mangle]
pub unsafe extern "C" fn strbuf_free(buf: *mut strbuf_t) {
    free((*buf).buf as *mut core::ffi::c_void);
}

unsafe extern "C" fn strbuf_append(buf: *mut strbuf_t, data: *const ::core::ffi::c_char, len: ::core::ffi::c_int) {
    if (*buf).len + len > (*buf).size {
        (*buf).size = (*buf).len + len;
        (*buf).buf = realloc(
            (*buf).buf as *mut ::core::ffi::c_void,
            (*buf).size as usize,
        ) as *mut ::core::ffi::c_char;
    }
    memcpy(
        (*buf).buf.offset((*buf).len as isize) as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        len as usize,
    );
    (*buf).len += len;
}
#[no_mangle]
pub unsafe extern "C" fn stream_init(stream: *mut stream_t, str: *mut IStream) {
    memset(
        stream as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<stream_t>() as usize,
    );
    (*stream).str_ = str;
}

unsafe extern "C" fn stream_chr(stream: *mut stream_t, buf: *mut strbuf_t, c: ::core::ffi::c_char) -> BOOL {
    let mut b: BOOL = (TRUE) as BOOL;
    let mut i: ULONG;

    while b != 0 {
        i = (*stream).p;
        while i < (*stream).size {
            if (*stream).buf[i as usize] as ::core::ffi::c_int == c as ::core::ffi::c_int {
                b = (FALSE) as BOOL;
                break;
            }
            i = i.wrapping_add(1);
        }

        if !buf.is_null() && i > (*stream).p {
            strbuf_append(
                buf,
                (core::ptr::addr_of_mut!((*stream).buf) as *mut ::core::ffi::c_char)
                    .add((*stream).p as usize) as *const ::core::ffi::c_char,
                i.wrapping_sub((*stream).p) as ::core::ffi::c_int,
            );
        }
        (*stream).p = i;

        if (*stream).p == (*stream).size {
            (*stream).p = 0;
            IStream_Read(
                (*stream).str_,
                core::ptr::addr_of_mut!((*stream).buf) as *mut ::core::ffi::c_void,
                core::mem::size_of::<[::core::ffi::c_char; 4096]>() as ULONG,
                core::ptr::addr_of_mut!((*stream).size),
            );
            if (*stream).size == 0 {
                break;
            }
        }
    }

    return ((*stream).size != 0) as ::core::ffi::c_int;
}

#[no_mangle]
pub unsafe extern "C" fn get_node_name(node: *mut strbuf_t, name: *mut strbuf_t) {
    let mut ptr: *const core::ffi::c_char = (*node).buf.offset(1 as isize);

    strbuf_zero(name);

    while *ptr as i32 != '>' as i32 && isspace(*ptr as i32) == 0 {
        ptr = ptr.offset(1);
    }

    strbuf_append(
        name,
        (*node).buf.offset(1 as isize),
        (ptr.offset_from((*node).buf) as i32) - 1,
    );
    strbuf_append(
        name,
        b"\0".as_ptr() as *const core::ffi::c_char,
        1,
    );
}
#[no_mangle]
pub unsafe extern "C" fn next_content(stream: *mut stream_t, buf: *mut strbuf_t) -> BOOL {
    if stream_chr(stream, buf, '<' as i32 as ::core::ffi::c_char) == 0 {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn find_node_end(mut stream: *mut stream_t, mut buf: *mut strbuf_t) -> BOOL {
    let mut tag_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut b: ::core::ffi::c_int = (*buf).len;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    while 1 != 0 {
        if stream_chr(stream, buf, '>' as i32 as ::core::ffi::c_char) == 0 {
            return (FALSE) as BOOL;
        }
        if (*buf).len == 0 as ::core::ffi::c_int {
            break;
        }
        p = (*buf).buf.offset(b as isize) as *mut ::core::ffi::c_char;
        loop {
            p = memchr(
                p.offset(1 as isize) as *const ::core::ffi::c_void,
                '"' as i32,
                ((*buf).len as ::core::ffi::c_longlong
                    - p.offset(1 as isize)
                        .offset_from((*buf).buf) as ::core::ffi::c_longlong)
                    as size_t,
            ) as *mut ::core::ffi::c_char;
            if p.is_null() {
                break;
            }
            tag_count += 1;
        }
        b = (*buf).len;
        if tag_count % 2 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            if stream_chr(stream, buf, '"' as i32 as ::core::ffi::c_char) == 0 {
                return (FALSE) as BOOL;
            }
            tag_count += 1;
        } else {
            break;
        }
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn next_node(stream: *mut stream_t, buf: *mut strbuf_t) -> BOOL {
    /* find the beginning of the next node */
    if stream_chr(stream, core::ptr::null_mut(), b'<' as i8) == 0 {
        return (FALSE) as BOOL;
    }

    /* read out the data of the next node */
    if find_node_end(stream, buf) == 0 {
        return (FALSE) as BOOL;
    }

    strbuf_append(buf, b">\0".as_ptr() as *const i8, 2);

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn get_attr(
    node: *const ::core::ffi::c_char,
    name: *const ::core::ffi::c_char,
    len: *mut ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null();
    let mut ptr2: *const ::core::ffi::c_char = ::core::ptr::null();
    let mut name_len: ::core::ffi::c_int = 0;
    let mut node_len: ::core::ffi::c_int = 0;
    let mut name_buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut node_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut i: ::core::ffi::c_int = 0;

    /* Create a lower case copy of the node */
    node_len = (strlen(node) as ::core::ffi::c_int) + 1;
    node_buf = malloc(
        (node_len as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>()),
    ) as *mut ::core::ffi::c_char;
    if node_buf.is_null() {
        return ::core::ptr::null();
    }
    memcpy(
        node_buf as *mut ::core::ffi::c_void,
        node as *const ::core::ffi::c_void,
        node_len as usize,
    );
    i = 0;
    while i < node_len {
        *node_buf.offset(i as isize) =
            tolower(*node_buf.offset(i as isize) as ::core::ffi::c_int)
                as ::core::ffi::c_char;
        i += 1;
    }

    /* Create a lower case copy of the attribute name (search string) */
    name_len = strlen(name) as ::core::ffi::c_int;
    memcpy(
        name_buf.as_mut_ptr() as *mut ::core::ffi::c_void,
        name as *const ::core::ffi::c_void,
        name_len as usize,
    );
    i = 0;
    while i < name_len {
        name_buf[i as usize] =
            tolower(name_buf[i as usize] as ::core::ffi::c_int) as ::core::ffi::c_char;
        i += 1;
    }
    let fresh15 = name_len;
    name_len = name_len + 1;
    name_buf[fresh15 as usize] = b'=' as ::core::ffi::c_char;
    let fresh16 = name_len;
    name_len = name_len + 1;
    name_buf[fresh16 as usize] = b'"' as ::core::ffi::c_char;
    name_buf[name_len as usize] = 0 as ::core::ffi::c_char;

    ptr = strstr(node_buf, name_buf.as_mut_ptr()) as *const ::core::ffi::c_char;
    if ptr.is_null() {
        WARN!("name not found\n");
        free(node_buf as *mut ::core::ffi::c_void);
        return ::core::ptr::null();
    }

    ptr = ptr.offset(name_len as isize);
    ptr2 = strchr(ptr, b'"' as ::core::ffi::c_int) as *const ::core::ffi::c_char;
    if ptr2.is_null() {
        free(node_buf as *mut ::core::ffi::c_void);
        return ::core::ptr::null();
    }

    *len = ptr2.offset_from(ptr) as ::core::ffi::c_int;
    /* Return the pointer offset within the original string */
    ptr = node.offset(ptr.offset_from(node_buf as *const ::core::ffi::c_char) as isize);

    free(node_buf as *mut ::core::ffi::c_void);
    return ptr;
}
