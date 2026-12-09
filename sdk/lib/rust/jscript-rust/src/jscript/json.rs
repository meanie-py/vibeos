// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::array::array_get_length;
use crate::jscript::bool::bool_obj_value;
use crate::jscript::array::create_array;
use crate::jscript::lex::hex_to_int;
use crate::jscript::array::idx_to_str;
use crate::jscript::lex::is_identifier_char;
use crate::jscript::jsstr::jsstr_extract;
use crate::jscript::lex::parse_decimal;
use crate::jscript::lex::unescape;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_4203E657A97F: [u16; 7] = [0x0074u16, 0x006F, 0x004A, 0x0053, 0x004F, 0x004E, 0x0000];
pub static RUSTCONV_WSTR_44C8518BCAAF: [u16; 6] = [0x0066u16, 0x0061, 0x006C, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_9757C79F3B9F: [u16; 7] = [0x005Cu16, 0x0075, 0x0025, 0x0030, 0x0034, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_CD28B1A69262: [u16; 5] = [0x0074u16, 0x0072, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_F078EF1160A2: [u16; 5] = [0x006Eu16, 0x0075, 0x006C, 0x006C, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_3A3C66DB9745: [u16; 10] = [0x0073u16, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0069, 0x0066, 0x0079, 0x0000];
pub static RUSTCONV_C2R_WSTR_CCEF9BB368F1: [u16; 6] = [0x0070u16, 0x0061, 0x0072, 0x0073, 0x0065, 0x0000];

static mut JSON_props: [builtin_prop_t; 2] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_CCEF9BB368F1.as_ptr() as *const WCHAR,
            invoke: Some(
                JSON_parse
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_3A3C66DB9745.as_ptr() as *const WCHAR,
            invoke: Some(
                JSON_stringify
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (3 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
    ]
};

static mut JSON_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_JSON,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 2]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const JSON_props as *const builtin_prop_t,
        destructor: None,
        addref: None,
        release: None,
        on_put: None,
        lookup_prop: None,
        next_prop: None,
        prop_get: None,
        prop_put: None,
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: None,
    };


#[repr(C)]
pub struct json_parse_ctx_t {
    pub ptr: *const u16,
    pub end: *const u16,
    pub ctx: *mut script_ctx_t,
}
pub type PJSON_PARSE_CTX_T = *mut json_parse_ctx_t;

#[repr(C)]
pub struct transform_json_object_ctx {
    pub ctx: *mut script_ctx_t,
    pub reviver: *mut IDispatch,
    pub hres: HRESULT,
}

#[repr(C)]
pub struct stringify_ctx_t {
    pub ctx: *mut script_ctx_t,
    pub buf: *mut u16,
    pub buf_size: usize,
    pub buf_len: usize,
    pub stack: *mut *mut jsdisp_t,
    pub stack_top: usize,
    pub stack_size: usize,
    pub gap: [u16; 11],
    pub replacer: *mut jsdisp_t,
}
pub type PSTRINGIFY_CTX_T = *mut stringify_ctx_t;
unsafe extern "C" fn is_json_space(c: WCHAR) -> BOOL {
    (c == ' ' as WCHAR || c == '\t' as WCHAR || c == '\n' as WCHAR || c == '\r' as WCHAR) as BOOL
}
unsafe extern "C" fn skip_spaces(ctx: *mut json_parse_ctx_t) -> WCHAR {
    while is_json_space(*(*ctx).ptr) != 0 {
        (*ctx).ptr = (*ctx).ptr.add(1);
    }
    *(*ctx).ptr
}
unsafe extern "C" fn is_keyword(ctx: *mut json_parse_ctx_t, keyword: *const WCHAR) -> BOOL {
    let mut i: core::ffi::c_uint = 0;
    while *keyword.add(i as usize) != 0 {
        if *(*ctx).ptr.add(i as usize) == 0 || *keyword.add(i as usize) != *(*ctx).ptr.add(i as usize) {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    if is_identifier_char(*(*ctx).ptr.add(i as usize)) != 0 {
        return (FALSE) as BOOL;
    }
    (*ctx).ptr = (*ctx).ptr.add(i as usize);
    return (TRUE) as BOOL;
}
unsafe extern "C" fn unescape_json_string(str: *mut WCHAR, len: *mut size_t) -> BOOL {
    let mut pd: *mut WCHAR;
    let mut p: *mut WCHAR;
    let mut c: WCHAR = 0;
    let end: *mut WCHAR = str.add(*len);
    let mut i: core::ffi::c_int;

    p = str;
    pd = p;
    while p < end {
        if *p != 0x5C {
            *pd = *p;
            pd = pd.add(1);
            p = p.add(1);
            continue;
        }

        p = p.add(1);
        if p == end {
            return (FALSE) as BOOL;
        }

        match *p {
            0x22 | 0x5C | 0x2F => {
                c = *p;
            }
            0x62 => {
                c = 0x08 as WCHAR;
            }
            0x74 => {
                c = 0x09 as WCHAR;
            }
            0x6E => {
                c = 0x0A as WCHAR;
            }
            0x66 => {
                c = 0x0C as WCHAR;
            }
            0x72 => {
                c = 0x0D as WCHAR;
            }
            0x75 => {
                if p.add(4) >= end {
                    return (FALSE) as BOOL;
                }
                p = p.add(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (i << 12) as WCHAR;

                p = p.add(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (c as core::ffi::c_int + (i << 8)) as WCHAR;

                p = p.add(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (c as core::ffi::c_int + (i << 4)) as WCHAR;

                p = p.add(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (c as core::ffi::c_int + i) as WCHAR;
            }
            _ => {
                return (FALSE) as BOOL;
            }
        }

        *pd = c;
        pd = pd.add(1);
        p = p.add(1);
    }

    *len = pd.offset_from(str) as size_t;
    (TRUE as i32)
}
unsafe extern "C" fn parse_json_string(ctx: *mut json_parse_ctx_t, r: *mut *mut WCHAR) -> HRESULT {
    (*ctx).ptr = (*ctx).ptr.add(1);
    let ptr: *const WCHAR = (*ctx).ptr;
    let mut len: size_t = 0;
    let mut buf: *mut WCHAR = core::ptr::null_mut();
    while *(*ctx).ptr != 0 && *(*ctx).ptr != '"' as WCHAR {
        let fresh = (*ctx).ptr;
        (*ctx).ptr = (*ctx).ptr.add(1);
        if *fresh == '\\' as WCHAR {
            (*ctx).ptr = (*ctx).ptr.add(1);
        }
    }
    if *(*ctx).ptr == 0 {
        return E_FAIL;
    }
    len = (*ctx).ptr.offset_from(ptr) as size_t;
    buf = malloc(
        (len + 1) * core::mem::size_of::<WCHAR>() as size_t,
    ) as *mut WCHAR;
    if buf.is_null() {
        return E_OUTOFMEMORY;
    }
    if len != 0 {
        memcpy(
            buf as *mut core::ffi::c_void,
            ptr as *const core::ffi::c_void,
            len * core::mem::size_of::<WCHAR>() as size_t,
        );
    }

    let ok = if (*(*ctx).ctx).html_mode != 0 {
        unescape_json_string(buf, &mut len)
    } else {
        unescape(buf, &mut len)
    };
    if ok == 0 {
        WARN!(b"unescape failed\n\0".as_ptr() as PCHAR);
        free(buf as *mut core::ffi::c_void);
        return JS_E_INVALID_CHAR;
    }

    *buf.add(len) = 0;
    (*ctx).ptr = (*ctx).ptr.add(1);
    *r = buf;
    return S_OK;
}
unsafe extern "C" fn parse_json_value(ctx: *mut json_parse_ctx_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    'sw: {
        match skip_spaces(ctx) {
            110 => {
                if is_keyword(ctx, RUSTCONV_WSTR_F078EF1160A2.as_ptr()) == 0 {
                    break 'sw;
                }
                *r = jsval_null();
                return S_OK;
            }
            116 => {
                if is_keyword(ctx, RUSTCONV_WSTR_CD28B1A69262.as_ptr()) == 0 {
                    break 'sw;
                }
                *r = jsval_bool(TRUE);
                return S_OK;
            }
            102 => {
                if is_keyword(ctx, RUSTCONV_WSTR_44C8518BCAAF.as_ptr()) == 0 {
                    break 'sw;
                }
                *r = jsval_bool(FALSE);
                return S_OK;
            }
            123 => {
                let mut prop_name: *mut WCHAR = core::ptr::null_mut();
                let mut obj: *mut jsdisp_t = core::ptr::null_mut();
                let mut val: jsval_t = core::mem::zeroed();
                hres = create_object(
                    (*ctx).ctx,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(obj),
                );
                if hres < 0 {
                    return hres;
                }
                (*ctx).ptr = (*ctx).ptr.add(1);
                if skip_spaces(ctx) == '}' as WCHAR {
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    *r = jsval_obj(obj);
                    return S_OK;
                }
                while 1 != 0 {
                    if *(*ctx).ptr != '"' as WCHAR {
                        break;
                    }
                    hres = parse_json_string(ctx, core::ptr::addr_of_mut!(prop_name));
                    if hres < 0 {
                        break;
                    }
                    if skip_spaces(ctx) != ':' as WCHAR {
                        WINE_FIXME!("missing ':'\n");
                        free(prop_name as *mut core::ffi::c_void);
                        break;
                    }
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    hres = parse_json_value(ctx, core::ptr::addr_of_mut!(val));
                    if hres >= 0 {
                        hres = jsdisp_propput_name(obj, prop_name, val);
                        jsval_release(val);
                    }
                    free(prop_name as *mut core::ffi::c_void);
                    if hres < 0 {
                        break;
                    }
                    if skip_spaces(ctx) == '}' as WCHAR {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        *r = jsval_obj(obj);
                        return S_OK;
                    }
                    let fresh = (*ctx).ptr;
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    if *fresh != ',' as WCHAR {
                        WINE_FIXME!("expected ','\n");
                        break;
                    }
                    skip_spaces(ctx);
                }
                jsdisp_release(obj);
            }
            34 => {
                let mut string: *mut WCHAR = core::ptr::null_mut();
                let str: *mut jsstr_t;
                hres = parse_json_string(ctx, core::ptr::addr_of_mut!(string));
                if hres < 0 {
                    return hres;
                }
                str = jsstr_alloc(string);
                free(string as *mut core::ffi::c_void);
                if str.is_null() {
                    return E_OUTOFMEMORY;
                }
                *r = jsval_string(str);
                return S_OK;
            }
            91 => {
                let mut array: *mut jsdisp_t = core::ptr::null_mut();
                let mut i: core::ffi::c_uint = 0;
                let mut val: jsval_t = core::mem::zeroed();
                hres = create_array(
                    (*ctx).ctx,
                    0,
                    core::ptr::addr_of_mut!(array),
                );
                if hres < 0 {
                    return hres;
                }
                (*ctx).ptr = (*ctx).ptr.add(1);
                if skip_spaces(ctx) == ']' as WCHAR {
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    *r = jsval_obj(array);
                    return S_OK;
                }
                while 1 != 0 {
                    hres = parse_json_value(ctx, core::ptr::addr_of_mut!(val));
                    if hres < 0 {
                        break;
                    }
                    hres = jsdisp_propput_idx(array, i, val);
                    jsval_release(val);
                    if hres < 0 {
                        break;
                    }
                    if skip_spaces(ctx) == ']' as WCHAR {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        *r = jsval_obj(array);
                        return S_OK;
                    }
                    if *(*ctx).ptr != ',' as WCHAR {
                        WINE_FIXME!("expected ','\n");
                        break;
                    }
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    i = i.wrapping_add(1);
                }
                jsdisp_release(array);
            }
            _ => {
                let mut sign: core::ffi::c_int = 1;
                let mut n: f64 = 0.0;
                if *(*ctx).ptr == '-' as WCHAR {
                    sign = -1;
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    skip_spaces(ctx);
                }
                if *(*ctx).ptr == '0' as WCHAR
                    && (*ctx).ptr.add(1) < (*ctx).end
                    && is_digit(*(*ctx).ptr.add(1)) != 0
                {
                    break 'sw;
                }
                hres = parse_decimal(
                    core::ptr::addr_of_mut!((*ctx).ptr),
                    (*ctx).end,
                    core::ptr::addr_of_mut!(n),
                );
                if hres < 0 {
                    break 'sw;
                }
                *r = jsval_number(sign as f64 * n);
                return S_OK;
            }
        }
    }
    WINE_FIXME!("Syntax error at %s\n", debugstr_w((*ctx).ptr));
    return E_FAIL;
}
unsafe extern "C" fn transform_json_object(
    proc_ctx: *mut transform_json_object_ctx,
    holder: *mut jsdisp_t,
    name: *mut jsstr_t,
) -> jsval_t {
    let mut res: jsval_t = core::mem::zeroed();
    let mut args: [jsval_t; 2] = core::mem::zeroed();
    let mut str: *const WCHAR = core::ptr::null();
    'body: {
        str = jsstr_flatten(name);
        if str.is_null() {
            (*proc_ctx).hres = E_OUTOFMEMORY;
        } else {
            (*proc_ctx).hres = jsdisp_propget_name(holder, str, &raw mut args[1]);
        }
        if (*proc_ctx).hres < 0 {
            return jsval_undefined();
        }

        if is_object_instance(args[1]) != 0 {
            let obj: *mut jsdisp_t = to_jsdisp(get_object(args[1]));
            let mut jsstr: *mut jsstr_t = core::ptr::null_mut();
            let mut id: DISPID = 0;
            let mut b: BOOL = 0;

            if obj.is_null() {
                WINE_FIXME!("non-JS obj in JSON object: %p\n", get_object(args[1]));
                (*proc_ctx).hres = E_NOTIMPL;
                break 'body;
            } else if is_class(obj, JSCLASS_ARRAY) != 0 {
                let mut i: c_uint = 0;
                let length: c_uint = array_get_length(obj);
                let mut buf: [WCHAR; 14] = core::mem::zeroed();
                let mut buf_end: *mut WCHAR;

                buf_end = buf.as_mut_ptr().add((ARRAY_SIZE!(buf) - 1) as _);
                *buf_end = 0;
                buf_end = buf_end.sub(1);

                while i < length {
                    str = idx_to_str(i, buf_end);
                    jsstr = jsstr_alloc(str);
                    if jsstr.is_null() {
                        (*proc_ctx).hres = E_OUTOFMEMORY;
                        break 'body;
                    }
                    res = transform_json_object(proc_ctx, obj, jsstr);
                    jsstr_release(jsstr);
                    if is_undefined(res) != 0 {
                        if (*proc_ctx).hres < 0 {
                            break 'body;
                        }
                        if jsdisp_get_id(obj, str, 0, &raw mut id) < 0 {
                            i = i.wrapping_add(1);
                            continue;
                        }
                        (*proc_ctx).hres = disp_delete(to_disp(obj), id, &raw mut b);
                    } else {
                        (*proc_ctx).hres = jsdisp_define_data_property(
                            obj,
                            str,
                            PROPF_WRITABLE | PROPF_ENUMERABLE | PROPF_CONFIGURABLE,
                            res,
                        );
                        jsval_release(res);
                    }
                    if (*proc_ctx).hres < 0 {
                        break 'body;
                    }
                    i = i.wrapping_add(1);
                }
            } else {
                id = DISPID_STARTENUM;
                loop {
                    (*proc_ctx).hres = jsdisp_next_prop(obj, id, JSDISP_ENUM_OWN_ENUMERABLE, &raw mut id);
                    if (*proc_ctx).hres == S_FALSE {
                        break;
                    }
                    if (*proc_ctx).hres < 0 {
                        break 'body;
                    }
                    (*proc_ctx).hres = jsdisp_get_prop_name(obj, id, &raw mut jsstr);
                    if (*proc_ctx).hres < 0 {
                        break 'body;
                    }
                    res = transform_json_object(proc_ctx, obj, jsstr);
                    if is_undefined(res) != 0 {
                        if (*proc_ctx).hres >= 0 {
                            (*proc_ctx).hres = disp_delete(to_disp(obj), id, &raw mut b);
                        }
                    } else {
                        str = jsstr_flatten(jsstr);
                        if str.is_null() {
                            (*proc_ctx).hres = E_OUTOFMEMORY;
                        } else {
                            (*proc_ctx).hres = jsdisp_define_data_property(
                                obj,
                                str,
                                PROPF_WRITABLE | PROPF_ENUMERABLE | PROPF_CONFIGURABLE,
                                res,
                            );
                        }
                        jsval_release(res);
                    }
                    jsstr_release(jsstr);
                    if (*proc_ctx).hres < 0 {
                        break 'body;
                    }
                }
            }
        }

        args[0] = jsval_string(name);
        (*proc_ctx).hres = disp_call_value(
            (*proc_ctx).ctx,
            (*proc_ctx).reviver,
            jsval_obj(holder),
            (DISPATCH_METHOD as WORD),
            ARRAY_SIZE!(args) as _,
            args.as_mut_ptr(),
            &raw mut res,
        );
    }
    jsval_release(args[1]);
    return if (*proc_ctx).hres < 0 {
        jsval_undefined()
    } else {
        res
    };
}
unsafe extern "C" fn JSON_parse(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut parse_ctx: json_parse_ctx_t = core::mem::zeroed();
    let mut buf: *const WCHAR = core::ptr::null();
    let mut root: *mut jsdisp_t = core::ptr::null_mut();
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut ret: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = to_flat_string(ctx, *argv.offset(0 as isize), &raw mut str, &raw mut buf);
    if hres < 0 {
        return hres;
    }

    parse_ctx.ptr = buf;
    parse_ctx.end = buf.offset(jsstr_length(str) as isize);
    parse_ctx.ctx = ctx;
    hres = parse_json_value(&raw mut parse_ctx, &raw mut ret);
    if hres >= 0 && skip_spaces(&raw mut parse_ctx) != 0 {
        WINE_FIXME!("syntax error\n");
        jsval_release(ret);
        hres = E_FAIL;
    }
    jsstr_release(str);
    if hres < 0 {
        return hres;
    }

    /* FIXME: check IsCallable */
    if argc > 1 && is_object_instance(*argv.offset(1 as isize)) != 0 {
        hres = create_object(ctx, core::ptr::null_mut(), &raw mut root);
        if hres < 0 {
            jsval_release(ret);
            return hres;
        }
        hres = jsdisp_define_data_property(
            root,
            RUSTCONV_WSTR_96A296D224F2.as_ptr(),
            PROPF_WRITABLE | PROPF_ENUMERABLE | PROPF_CONFIGURABLE,
            ret,
        );
        jsval_release(ret);

        if hres >= 0 {
            let mut proc_ctx: transform_json_object_ctx = transform_json_object_ctx {
                ctx: ctx,
                reviver: get_object(*argv.offset(1 as isize)),
                hres: S_OK,
            };

            str = jsstr_empty();
            ret = transform_json_object(&raw mut proc_ctx, root, str);
            jsstr_release(str);
            hres = proc_ctx.hres;
        }
        jsdisp_release(root);
        if hres < 0 {
            return hres;
        }
    }

    if !r.is_null() {
        *r = ret;
    } else {
        jsval_release(ret);
    }
    return S_OK;
}
unsafe extern "C" fn stringify_push_obj(ctx: *mut stringify_ctx_t, obj: *mut jsdisp_t) -> BOOL {
    if (*ctx).stack_size == 0 {
        (*ctx).stack = malloc(
            (4 as size_t) * core::mem::size_of::<*mut jsdisp_t>() as size_t,
        ) as *mut *mut jsdisp_t;
        if (*ctx).stack.is_null() {
            return (FALSE) as BOOL;
        }
        (*ctx).stack_size = 4 as size_t;
    } else if (*ctx).stack_top == (*ctx).stack_size {
        let mut new_stack: *mut *mut jsdisp_t = core::ptr::null_mut::<*mut jsdisp_t>();

        new_stack = realloc(
            (*ctx).stack as *mut core::ffi::c_void,
            (*ctx).stack_size
                * (2 as size_t)
                * core::mem::size_of::<*mut jsdisp_t>() as size_t,
        ) as *mut *mut jsdisp_t;
        if new_stack.is_null() {
            return (FALSE) as BOOL;
        }
        (*ctx).stack = new_stack;
        (*ctx).stack_size *= 2 as size_t;
    }

    let top = (*ctx).stack_top;
    (*ctx).stack_top = top + 1;
    *(*ctx).stack.add(top) = obj;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn stringify_pop_obj(ctx: *mut stringify_ctx_t) {
    (*ctx).stack_top = (*ctx).stack_top.wrapping_sub(1);
}
unsafe extern "C" fn is_on_stack(ctx: *mut stringify_ctx_t, obj: *mut jsdisp_t) -> BOOL {
    let mut i: size_t = (*ctx).stack_top;
    while i != 0 {
        i -= 1;
        if *(*ctx).stack.add(i) == obj {
            return (TRUE) as BOOL;
        }
    }
    (FALSE as i32)
}
unsafe extern "C" fn append_string_len(ctx: *mut stringify_ctx_t, str: *const WCHAR, len: size_t) -> BOOL {
    if (*ctx).buf_size == 0 {
        (*ctx).buf = malloc(len * 2 * core::mem::size_of::<WCHAR>() as size_t) as *mut WCHAR;
        if (*ctx).buf.is_null() {
            return (FALSE) as BOOL;
        }
        (*ctx).buf_size = len * 2;
    } else if (*ctx).buf_len + len > (*ctx).buf_size {
        let mut new_buf: *mut WCHAR = core::ptr::null_mut();
        let mut new_size: size_t;

        new_size = (*ctx).buf_size * 2 + len;
        new_buf = realloc(
            (*ctx).buf as *mut core::ffi::c_void,
            new_size * core::mem::size_of::<WCHAR>() as size_t,
        ) as *mut WCHAR;
        if new_buf.is_null() {
            return (FALSE) as BOOL;
        }
        (*ctx).buf = new_buf;
        (*ctx).buf_size = new_size;
    }

    if len != 0 {
        memcpy(
            (*ctx).buf.add((*ctx).buf_len) as *mut core::ffi::c_void,
            str as *const core::ffi::c_void,
            len * core::mem::size_of::<WCHAR>() as size_t,
        );
    }
    (*ctx).buf_len += len;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn append_string(ctx: *mut stringify_ctx_t, str: *const WCHAR) -> BOOL {
    return append_string_len(ctx, str, lstrlenW(str as LPCWSTR) as size_t);
}
unsafe extern "C" fn append_char(ctx: *mut stringify_ctx_t, mut c: WCHAR) -> BOOL {
    append_string_len(ctx, &raw const c, 1 as size_t)
}
unsafe extern "C" fn append_simple_quote(ctx: *mut stringify_ctx_t, c: WCHAR) -> BOOL {
    let mut str: [WCHAR; 2] = ['\\' as WCHAR, c];
    return append_string_len(ctx, str.as_mut_ptr(), 2);
}
unsafe extern "C" fn maybe_to_primitive(ctx: *mut script_ctx_t, val: jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    if is_object_instance(val) == 0 || {
        obj = iface_to_jsdisp(get_object(val));
        obj.is_null()
    } {
        return jsval_copy(val, r);
    }

    if is_class(obj, JSCLASS_NUMBER) != 0 {
        let mut n: f64 = 0.0;
        hres = to_number(ctx, val, &raw mut n);
        jsdisp_release(obj);
        if hres >= 0 {
            *r = jsval_number(n);
        }
        return hres;
    }

    if is_class(obj, JSCLASS_STRING) != 0 {
        let mut str: *mut jsstr_t = core::ptr::null_mut();
        hres = to_string(ctx, val, &raw mut str);
        jsdisp_release(obj);
        if hres >= 0 {
            *r = jsval_string(str);
        }
        return hres;
    }

    if is_class(obj, JSCLASS_BOOLEAN) != 0 {
        *r = jsval_bool(bool_obj_value(obj));
        jsdisp_release(obj);
        return S_OK;
    }

    *r = jsval_obj(obj);
    return S_OK;
}
unsafe extern "C" fn json_quote(mut ctx: *mut stringify_ctx_t, mut ptr: *const WCHAR, mut len: size_t) -> HRESULT {
    if ptr.is_null() || append_char(ctx, '"' as WCHAR) == 0 {
        return E_OUTOFMEMORY;
    }

    while len != 0 {
        len -= 1;
        match *ptr {
            34 | 92 => {
                if append_simple_quote(ctx, *ptr) == 0 {
                    return E_OUTOFMEMORY;
                }
            }
            8 => {
                if append_simple_quote(ctx, 'b' as WCHAR) == 0 {
                    return E_OUTOFMEMORY;
                }
            }
            12 => {
                if append_simple_quote(ctx, 'f' as WCHAR) == 0 {
                    return E_OUTOFMEMORY;
                }
            }
            10 => {
                if append_simple_quote(ctx, 'n' as WCHAR) == 0 {
                    return E_OUTOFMEMORY;
                }
            }
            13 => {
                if append_simple_quote(ctx, 'r' as WCHAR) == 0 {
                    return E_OUTOFMEMORY;
                }
            }
            9 => {
                if append_simple_quote(ctx, 't' as WCHAR) == 0 {
                    return E_OUTOFMEMORY;
                }
            }
            _ => {
                if *ptr < ' ' as WCHAR {
                    let mut buf: [WCHAR; 7] = [0; 7];
                    swprintf(
                        buf.as_mut_ptr(),
                        (ARRAY_SIZE!(buf)) as _,
                        RUSTCONV_WSTR_9757C79F3B9F.as_ptr(),
                        *ptr as i32,
                    );
                    if append_string(ctx, buf.as_mut_ptr()) == 0 {
                        return E_OUTOFMEMORY;
                    }
                } else {
                    if append_char(ctx, *ptr) == 0 {
                        return E_OUTOFMEMORY;
                    }
                }
            }
        }
        ptr = ptr.add(1);
    }

    if append_char(ctx, '"' as WCHAR) != 0 {
        S_OK
    } else {
        E_OUTOFMEMORY
    }
}
unsafe extern "C" fn is_callable(obj: *mut jsdisp_t) -> BOOL {
    return is_class(obj, JSCLASS_FUNCTION);
}
unsafe extern "C" fn stringify_array(ctx: *mut stringify_ctx_t, obj: *mut jsdisp_t) -> HRESULT {
    let mut length: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    let mut name: [WCHAR; 16] = [0; 16];
    let mut hres: HRESULT;

    if is_on_stack(ctx, obj) != 0 {
        WINE_FIXME!("Found a cycle\n");
        return E_FAIL;
    }

    if stringify_push_obj(ctx, obj) == 0 {
        return E_OUTOFMEMORY;
    }

    if append_char(ctx, '[' as WCHAR) == 0 {
        return E_OUTOFMEMORY;
    }

    length = array_get_length(obj);

    i = 0;
    while i < length {
        if i != 0 && append_char(ctx, ',' as WCHAR) == 0 {
            return E_OUTOFMEMORY;
        }

        if (*ctx).gap[0] != 0 {
            if append_char(ctx, '\n' as WCHAR) == 0 {
                return E_OUTOFMEMORY;
            }

            j = 0;
            while (j as usize) < (*ctx).stack_top {
                if append_string(ctx, (*ctx).gap.as_ptr()) == 0 {
                    return E_OUTOFMEMORY;
                }
                j = j.wrapping_add(1);
            }
        }

        _itow(
            i as ::core::ffi::c_int,
            name.as_mut_ptr(),
            ARRAY_SIZE!(name) as ::core::ffi::c_int,
        );
        hres = stringify(ctx, obj, name.as_mut_ptr());
        if hres < 0 {
            return hres;
        }
        if hres == S_FALSE
            && append_string(ctx, RUSTCONV_WSTR_F078EF1160A2.as_ptr()) == 0
        {
            return E_OUTOFMEMORY;
        }

        i = i.wrapping_add(1);
    }

    if (length != 0 && (*ctx).gap[0] != 0 && append_char(ctx, '\n' as WCHAR) == 0)
        || append_char(ctx, ']' as WCHAR) == 0
    {
        return E_OUTOFMEMORY;
    }

    stringify_pop_obj(ctx);
    return S_OK;
}
unsafe extern "C" fn stringify_object(ctx: *mut stringify_ctx_t, obj: *mut jsdisp_t) -> HRESULT {
    let mut dispid: DISPID = DISPID_STARTENUM;
    let mut prop_cnt: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint;
    let mut stepback: size_t;
    let mut prop_name: BSTR = core::mem::zeroed();
    let mut hres: HRESULT;

    if is_on_stack(ctx, obj) != 0 {
        WINE_FIXME!("Found a cycle\n");
        return E_FAIL;
    }

    if stringify_push_obj(ctx, obj) == 0 {
        return E_OUTOFMEMORY;
    }

    if append_char(ctx, '{' as WCHAR) == 0 {
        return E_OUTOFMEMORY;
    }

    loop {
        hres = IDispatchEx_GetNextDispID(
            to_dispex(obj),
            fdexEnumDefault as DWORD,
            dispid,
            &raw mut dispid,
        );
        if hres != S_OK {
            break;
        }

        stepback = (*ctx).buf_len;

        if prop_cnt != 0 && append_char(ctx, ',' as WCHAR) == 0 {
            hres = E_OUTOFMEMORY;
            break;
        }

        if *(core::ptr::addr_of_mut!((*ctx).gap) as *mut WCHAR) != 0 {
            if append_char(ctx, '\n' as WCHAR) == 0 {
                hres = E_OUTOFMEMORY;
                break;
            }

            i = 0;
            while (i as size_t) < (*ctx).stack_top {
                if append_string(ctx, core::ptr::addr_of_mut!((*ctx).gap) as *mut WCHAR) == 0 {
                    hres = E_OUTOFMEMORY;
                    break;
                }
                i = i.wrapping_add(1);
            }
        }

        hres = IDispatchEx_GetMemberName(to_dispex(obj), dispid, &raw mut prop_name);
        if hres < 0 {
            return hres;
        }

        hres = json_quote(
            ctx,
            prop_name as *const WCHAR,
            SysStringLen(prop_name) as size_t,
        );
        if hres < 0 {
            SysFreeString(prop_name);
            return hres;
        }

        if append_char(ctx, ':' as WCHAR) == 0
            || (*(core::ptr::addr_of_mut!((*ctx).gap) as *mut WCHAR) != 0
                && append_char(ctx, ' ' as WCHAR) == 0)
        {
            SysFreeString(prop_name);
            return E_OUTOFMEMORY;
        }

        hres = stringify(ctx, obj, prop_name as *const WCHAR);
        SysFreeString(prop_name);
        if hres < 0 {
            return hres;
        }

        if hres == S_FALSE {
            (*ctx).buf_len = stepback;
            continue;
        }

        prop_cnt = prop_cnt.wrapping_add(1);
    }

    if prop_cnt != 0 && *(core::ptr::addr_of_mut!((*ctx).gap) as *mut WCHAR) != 0 {
        if append_char(ctx, '\n' as WCHAR) == 0 {
            return E_OUTOFMEMORY;
        }

        i = 1;
        while (i as size_t) < (*ctx).stack_top {
            if append_string(ctx, core::ptr::addr_of_mut!((*ctx).gap) as *mut WCHAR) == 0 {
                hres = E_OUTOFMEMORY;
                break;
            }
            i = i.wrapping_add(1);
        }
    }

    if append_char(ctx, '}' as WCHAR) == 0 {
        return E_OUTOFMEMORY;
    }

    stringify_pop_obj(ctx);
    return S_OK;
}
unsafe extern "C" fn stringify(ctx: *mut stringify_ctx_t, object: *mut jsdisp_t, name: *const WCHAR) -> HRESULT {
    let mut value: jsval_t = core::mem::zeroed();
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = jsdisp_propget_name(object, name, &mut value);
    if hres < 0 {
        return if hres == DISP_E_UNKNOWNNAME { S_FALSE } else { hres };
    }

    if is_object_instance(value) != 0 {
        let mut obj: *mut jsdisp_t;
        let mut id: DISPID = core::mem::zeroed();

        obj = to_jsdisp(get_object(value));
        if obj.is_null() {
            jsval_release(value);
            return S_FALSE;
        }

        hres = jsdisp_get_id(obj, RUSTCONV_WSTR_4203E657A97F.as_ptr(), 0, &mut id);
        if hres == S_OK {
            FIXME!(b"Use toJSON.\n\0".as_ptr() as PCHAR);
        }
    }

    if !(*ctx).replacer.is_null() {
        let name_str: *mut jsstr_t;
        let mut args: [jsval_t; 2] = core::mem::zeroed();
        name_str = jsstr_alloc(name);
        if name_str.is_null() {
            jsval_release(value);
            return E_OUTOFMEMORY;
        }
        args[0] = jsval_string(name_str);
        args[1] = value;
        hres = jsdisp_call_value(
            (*ctx).replacer,
            jsval_obj(object),
            ((DISPATCH_METHOD as WORD)) as WORD,
            ARRAY_SIZE!(args),
            args.as_mut_ptr(),
            &mut v,
        );
        jsstr_release(name_str);
        jsval_release(value);
        if hres < 0 {
            return hres;
        }
        value = v;
    }

    v = value;
    hres = maybe_to_primitive((*ctx).ctx, v, &mut value);
    jsval_release(v);
    if hres < 0 {
        return hres;
    }

    'sw: {
        match jsval_type(value) {
            JSV_NULL => {
                if is_null_disp(value) != 0 {
                    hres = S_FALSE;
                } else if append_string(ctx, RUSTCONV_WSTR_F078EF1160A2.as_ptr()) == 0 {
                    hres = E_OUTOFMEMORY;
                }
                break 'sw;
            }
            JSV_BOOL => {
                if append_string(
                    ctx,
                    if get_bool(value) != 0 {
                        RUSTCONV_WSTR_CD28B1A69262.as_ptr()
                    } else {
                        RUSTCONV_WSTR_44C8518BCAAF.as_ptr()
                    },
                ) == 0
                {
                    hres = E_OUTOFMEMORY;
                }
                break 'sw;
            }
            JSV_STRING => {
                let str: *mut jsstr_t = get_string(value);
                let ptr: *const WCHAR = jsstr_flatten(str);
                if !ptr.is_null() {
                    hres = json_quote(ctx, ptr, jsstr_length(str) as size_t);
                } else {
                    hres = E_OUTOFMEMORY;
                }
                break 'sw;
            }
            JSV_NUMBER => {
                let n: f64 = get_number(value);
                if isfinite!(n) != 0 {
                    let mut ptr: *const WCHAR;
                    let mut str: *mut jsstr_t = core::mem::zeroed();

                    hres = double_to_string(n, &mut str);
                    if hres < 0 {
                        break 'sw;
                    }

                    ptr = jsstr_flatten(str);
                    assert!(!ptr.is_null());
                    hres = if !ptr.is_null()
                        && append_string_len(ctx, ptr, jsstr_length(str) as size_t) == 0
                    {
                        E_OUTOFMEMORY
                    } else {
                        S_OK
                    };
                    jsstr_release(str);
                } else {
                    if append_string(ctx, RUSTCONV_WSTR_F078EF1160A2.as_ptr()) == 0 {
                        hres = E_OUTOFMEMORY;
                    }
                }
                break 'sw;
            }
            JSV_OBJECT => {
                let obj: *mut jsdisp_t;

                obj = iface_to_jsdisp(get_object(value));
                if obj.is_null() {
                    hres = S_FALSE;
                    break 'sw;
                }

                if is_callable(obj) == 0 {
                    hres = if is_class(obj, JSCLASS_ARRAY) != 0 {
                        stringify_array(ctx, obj)
                    } else {
                        stringify_object(ctx, obj)
                    };
                } else {
                    hres = S_FALSE;
                }

                jsdisp_release(obj);
                break 'sw;
            }
            JSV_UNDEFINED => {
                hres = S_FALSE;
                break 'sw;
            }
            JSV_VARIANT => {
                FIXME!(b"VARIANT\n\0".as_ptr() as PCHAR);
                hres = E_NOTIMPL;
                break 'sw;
            }
            _ => {}
        }
    }

    jsval_release(value);
    return hres;
}
unsafe extern "C" fn JSON_stringify(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut stringify_ctx: stringify_ctx_t = stringify_ctx_t {
        ctx: ctx,
        buf: core::ptr::null_mut(),
        buf_size: 0,
        buf_len: 0,
        stack: core::ptr::null_mut(),
        stack_top: 0,
        stack_size: 0,
        gap: [0; 11],
        replacer: core::ptr::null_mut(),
    };
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut replacer: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_undefined();
        }
        return S_OK;
    }

    if argc >= 2 && is_object_instance(*argv.offset(1 as isize)) != 0 && {
        replacer = to_jsdisp(get_object(*argv.offset(1 as isize)));
        !replacer.is_null()
    } {
        if is_callable(replacer) != 0 {
            stringify_ctx.replacer = jsdisp_addref(replacer);
        } else if is_class(replacer, JSCLASS_ARRAY) != 0 {
            WINE_FIXME!("Array replacer not yet supported\n");
            return E_NOTIMPL;
        }
    }

    'fail: {
        if argc >= 3 {
            let mut space_val: jsval_t = core::mem::zeroed();

            hres = maybe_to_primitive(ctx, *argv.offset(2 as isize), &mut space_val);
            if hres < 0 {
                break 'fail;
            }

            if is_number(space_val) != 0 {
                let mut n: f64 = get_number(space_val);
                if n >= 1 as f64 {
                    let mut i: ::core::ffi::c_int;
                    let mut len: ::core::ffi::c_int;
                    if n > 10 as f64 {
                        n = 10 as f64;
                    }
                    len = floor(n) as ::core::ffi::c_int;
                    i = 0 as ::core::ffi::c_int;
                    while i < len {
                        stringify_ctx.gap[i as usize] = ' ' as WCHAR;
                        i += 1;
                    }
                    stringify_ctx.gap[len as usize] = 0 as WCHAR;
                }
            } else if is_string(space_val) != 0 {
                let space_str: *mut jsstr_t = get_string(space_val);
                let mut len: usize = jsstr_length(space_str) as usize;
                if len > 10 as usize {
                    len = 10 as usize;
                }
                jsstr_extract(space_str, 0 as ::core::ffi::c_uint, len as ::core::ffi::c_uint, stringify_ctx.gap.as_mut_ptr());
            }

            jsval_release(space_val);
        }

        hres = create_object(ctx, core::ptr::null_mut(), &mut obj);
        if hres < 0 {
            break 'fail;
        }
        hres = jsdisp_propput_name(obj, RUSTCONV_WSTR_96A296D224F2.as_ptr(), *argv.offset(0 as isize));
        if hres < 0 {
            break 'fail;
        }

        hres = stringify(&mut stringify_ctx, obj, RUSTCONV_WSTR_96A296D224F2.as_ptr());
        if hres >= 0 && !r.is_null() {
            assert!(stringify_ctx.stack_top == 0);

            if hres == S_OK {
                let ret: *mut jsstr_t = jsstr_alloc_len(stringify_ctx.buf, stringify_ctx.buf_len as ::core::ffi::c_uint);
                if !ret.is_null() {
                    *r = jsval_string(ret);
                } else {
                    hres = E_OUTOFMEMORY;
                }
            } else {
                *r = jsval_undefined();
            }
        }
    }

    if !obj.is_null() {
        jsdisp_release(obj);
    }
    if !stringify_ctx.replacer.is_null() {
        jsdisp_release(stringify_ctx.replacer);
    }
    free(stringify_ctx.buf as *mut ::core::ffi::c_void);
    free(stringify_ctx.stack as *mut ::core::ffi::c_void);
    hres
}
#[no_mangle]
pub unsafe extern "C" fn create_json(ctx: *mut script_ctx_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let json: *mut jsdisp_t = calloc((1 as size_t) as _, (core::mem::size_of::<jsdisp_t>() as size_t) as _) as *mut jsdisp_t;
    if json.is_null() {
        return E_OUTOFMEMORY;
    }

    let hres: HRESULT = init_dispex_from_constr(json, ctx, core::ptr::addr_of!(JSON_info), (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_constr);
    if hres < 0 {
        free(json as *mut core::ffi::c_void);
        return hres;
    }

    *ret = json;
    return S_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2016 Jacek Caban for CodeWeavers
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
// #ifdef __REACTOS__
// #include <wine/config.h>
// #include <wine/port.h>
// #endif
//
// #include <math.h>
// #include <assert.h>
//
// #include "jscript.h"
// #include "parser.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// typedef struct {
//     const WCHAR *ptr;
//     const WCHAR *end;
//     script_ctx_t *ctx;
// } json_parse_ctx_t;
//
// static BOOL is_json_space(WCHAR c)
// {
//     return c == ' ' || c == '\t' || c == '\n' || c == '\r';
// }
//
// static WCHAR skip_spaces(json_parse_ctx_t *ctx)
// {
//     while(is_json_space(*ctx->ptr))
//         ctx->ptr++;
//     return *ctx->ptr;
// }
//
// static BOOL is_keyword(json_parse_ctx_t *ctx, const WCHAR *keyword)
// {
//     unsigned i;
//     for(i=0; keyword[i]; i++) {
//         if(!ctx->ptr[i] || keyword[i] != ctx->ptr[i])
//             return FALSE;
//     }
//     if(is_identifier_char(ctx->ptr[i]))
//         return FALSE;
//     ctx->ptr += i;
//     return TRUE;
// }
//
// static BOOL unescape_json_string(WCHAR *str, size_t *len)
// {
//     WCHAR *pd, *p, c, *end = str + *len;
//     int i;
//
//     pd = p = str;
//     while(p < end) {
//         if(*p != '\\') {
//             *pd++ = *p++;
//             continue;
//         }
//
//         if(++p == end)
//             return FALSE;
//
//         switch(*p) {
//         case '\"':
//         case '\\':
//         case '/':
//             c = *p;
//             break;
//         case 'b':
//             c = '\b';
//             break;
//         case 't':
//             c = '\t';
//             break;
//         case 'n':
//             c = '\n';
//             break;
//         case 'f':
//             c = '\f';
//             break;
//         case 'r':
//             c = '\r';
//             break;
//         case 'u':
//             if(p + 4 >= end)
//                 return FALSE;
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c = i << 12;
//
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c += i << 8;
//
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c += i << 4;
//
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c += i;
//             break;
//         default:
//             return FALSE;
//         }
//
//         *pd++ = c;
//         p++;
//     }
//
//     *len = pd - str;
//     return TRUE;
// }
//
// /* ECMA-262 5.1 Edition    15.12.1.1 */
// static HRESULT parse_json_string(json_parse_ctx_t *ctx, WCHAR **r)
// {
//     const WCHAR *ptr = ++ctx->ptr;
//     size_t len;
//     WCHAR *buf;
//
//     while(*ctx->ptr && *ctx->ptr != '"') {
//         if(*ctx->ptr++ == '\\')
//             ctx->ptr++;
//     }
//     if(!*ctx->ptr) {
//         FIXME("unterminated string\n");
//         return E_FAIL;
//     }
//
//     len = ctx->ptr-ptr;
//     buf = malloc((len+1)*sizeof(WCHAR));
//     if(!buf)
//         return E_OUTOFMEMORY;
//     if(len)
//         memcpy(buf, ptr, len*sizeof(WCHAR));
//
//     if(!(ctx->ctx->html_mode ? unescape_json_string(buf, &len) : unescape(buf, &len))) {
//         WARN("unescape failed\n");
//         free(buf);
//         return JS_E_INVALID_CHAR;
//     }
//
//     buf[len] = 0;
//     ctx->ptr++;
//     *r = buf;
//     return S_OK;
// }
//
// /* ECMA-262 5.1 Edition    15.12.1.2 */
// static HRESULT parse_json_value(json_parse_ctx_t *ctx, jsval_t *r)
// {
//     HRESULT hres;
//
//     switch(skip_spaces(ctx)) {
//
//     /* JSONNullLiteral */
//     case 'n':
//         if(!is_keyword(ctx, L"null"))
//             break;
//         *r = jsval_null();
//         return S_OK;
//
//     /* JSONBooleanLiteral */
//     case 't':
//         if(!is_keyword(ctx, L"true"))
//             break;
//         *r = jsval_bool(TRUE);
//         return S_OK;
//     case 'f':
//         if(!is_keyword(ctx, L"false"))
//             break;
//         *r = jsval_bool(FALSE);
//         return S_OK;
//
//     /* JSONObject */
//     case '{': {
//         WCHAR *prop_name;
//         jsdisp_t *obj;
//         jsval_t val;
//
//         hres = create_object(ctx->ctx, NULL, &obj);
//         if(FAILED(hres))
//             return hres;
//
//         ctx->ptr++;
//         if(skip_spaces(ctx) == '}') {
//             ctx->ptr++;
//             *r = jsval_obj(obj);
//             return S_OK;
//         }
//
//         while(1) {
//             if(*ctx->ptr != '"')
//                 break;
//             hres = parse_json_string(ctx, &prop_name);
//             if(FAILED(hres))
//                 break;
//
//             if(skip_spaces(ctx) != ':') {
//                 FIXME("missing ':'\n");
//                 free(prop_name);
//                 break;
//             }
//
//             ctx->ptr++;
//             hres = parse_json_value(ctx, &val);
//             if(SUCCEEDED(hres)) {
//                 hres = jsdisp_propput_name(obj, prop_name, val);
//                 jsval_release(val);
//             }
//             free(prop_name);
//             if(FAILED(hres))
//                 break;
//
//             if(skip_spaces(ctx) == '}') {
//                 ctx->ptr++;
//                 *r = jsval_obj(obj);
//                 return S_OK;
//             }
//
//             if(*ctx->ptr++ != ',') {
//                 FIXME("expected ','\n");
//                 break;
//             }
//             skip_spaces(ctx);
//         }
//
//         jsdisp_release(obj);
//         break;
//     }
//
//     /* JSONString */
//     case '"': {
//         WCHAR *string;
//         jsstr_t *str;
//
//         hres = parse_json_string(ctx, &string);
//         if(FAILED(hres))
//             return hres;
//
//         /* FIXME: avoid reallocation */
//         str = jsstr_alloc(string);
//         free(string);
//         if(!str)
//             return E_OUTOFMEMORY;
//
//         *r = jsval_string(str);
//         return S_OK;
//     }
//
//     /* JSONArray */
//     case '[': {
//         jsdisp_t *array;
//         unsigned i = 0;
//         jsval_t val;
//
//         hres = create_array(ctx->ctx, 0, &array);
//         if(FAILED(hres))
//             return hres;
//
//         ctx->ptr++;
//         if(skip_spaces(ctx) == ']') {
//             ctx->ptr++;
//             *r = jsval_obj(array);
//             return S_OK;
//         }
//
//         while(1) {
//             hres = parse_json_value(ctx, &val);
//             if(FAILED(hres))
//                 break;
//
//             hres = jsdisp_propput_idx(array, i, val);
//             jsval_release(val);
//             if(FAILED(hres))
//                 break;
//
//             if(skip_spaces(ctx) == ']') {
//                 ctx->ptr++;
//                 *r = jsval_obj(array);
//                 return S_OK;
//             }
//
//             if(*ctx->ptr != ',') {
//                 FIXME("expected ','\n");
//                 break;
//             }
//
//             ctx->ptr++;
//             i++;
//         }
//
//         jsdisp_release(array);
//         break;
//     }
//
//     /* JSONNumber */
//     default: {
//         int sign = 1;
//         double n;
//
//         if(*ctx->ptr == '-') {
//             sign = -1;
//             ctx->ptr++;
//             skip_spaces(ctx);
//         }
//
//         if(*ctx->ptr == '0' && ctx->ptr + 1 < ctx->end && is_digit(ctx->ptr[1]))
//             break;
//
//         hres = parse_decimal(&ctx->ptr, ctx->end, &n);
//         if(FAILED(hres))
//             break;
//
//         *r = jsval_number(sign*n);
//         return S_OK;
//     }
//     }
//
//     FIXME("Syntax error at %s\n", debugstr_w(ctx->ptr));
//     return E_FAIL;
// }
//
// struct transform_json_object_ctx
// {
//     script_ctx_t *ctx;
//     IDispatch *reviver;
//     HRESULT hres;
// };
//
// static jsval_t transform_json_object(struct transform_json_object_ctx *proc_ctx, jsdisp_t *holder, jsstr_t *name)
// {
//     jsval_t res, args[2];
//     const WCHAR *str;
//
//     if(!(str = jsstr_flatten(name)))
//         proc_ctx->hres = E_OUTOFMEMORY;
//     else
//         proc_ctx->hres = jsdisp_propget_name(holder, str, &args[1]);
//     if(FAILED(proc_ctx->hres))
//         return jsval_undefined();
//
//     if(is_object_instance(args[1])) {
//         jsdisp_t *obj = to_jsdisp(get_object(args[1]));
//         jsstr_t *jsstr;
//         DISPID id;
//         BOOL b;
//
//         if(!obj) {
//             FIXME("non-JS obj in JSON object: %p\n", get_object(args[1]));
//             proc_ctx->hres = E_NOTIMPL;
//             goto ret;
//         }else if(is_class(obj, JSCLASS_ARRAY)) {
//             unsigned i, length = array_get_length(obj);
//             WCHAR buf[14], *buf_end;
//
//             buf_end = buf + ARRAY_SIZE(buf) - 1;
//             *buf_end-- = 0;
//             for(i = 0; i < length; i++) {
//                 str = idx_to_str(i, buf_end);
//                 if(!(jsstr = jsstr_alloc(str))) {
//                     proc_ctx->hres = E_OUTOFMEMORY;
//                     goto ret;
//                 }
//                 res = transform_json_object(proc_ctx, obj, jsstr);
//                 jsstr_release(jsstr);
//                 if(is_undefined(res)) {
//                     if(FAILED(proc_ctx->hres))
//                         goto ret;
//                     if(FAILED(jsdisp_get_id(obj, str, 0, &id)))
//                         continue;
//                     proc_ctx->hres = disp_delete(to_disp(obj), id, &b);
//                 }else {
//                     proc_ctx->hres = jsdisp_define_data_property(obj, str, PROPF_WRITABLE | PROPF_ENUMERABLE | PROPF_CONFIGURABLE, res);
//                     jsval_release(res);
//                 }
//                 if(FAILED(proc_ctx->hres))
//                     goto ret;
//             }
//         }else {
//             id = DISPID_STARTENUM;
//             for(;;) {
//                 proc_ctx->hres = jsdisp_next_prop(obj, id, JSDISP_ENUM_OWN_ENUMERABLE, &id);
//                 if(proc_ctx->hres == S_FALSE)
//                     break;
//                 if(FAILED(proc_ctx->hres) || FAILED(proc_ctx->hres = jsdisp_get_prop_name(obj, id, &jsstr)))
//                     goto ret;
//                 res = transform_json_object(proc_ctx, obj, jsstr);
//                 if(is_undefined(res)) {
//                     if(SUCCEEDED(proc_ctx->hres))
//                         proc_ctx->hres = disp_delete(to_disp(obj), id, &b);
//                 }else {
//                     if(!(str = jsstr_flatten(jsstr)))
//                         proc_ctx->hres = E_OUTOFMEMORY;
//                     else
//                         proc_ctx->hres = jsdisp_define_data_property(obj, str, PROPF_WRITABLE | PROPF_ENUMERABLE | PROPF_CONFIGURABLE, res);
//                     jsval_release(res);
//                 }
//                 jsstr_release(jsstr);
//                 if(FAILED(proc_ctx->hres))
//                     goto ret;
//             }
//         }
//     }
//
//     args[0] = jsval_string(name);
//     proc_ctx->hres = disp_call_value(proc_ctx->ctx, proc_ctx->reviver, jsval_obj(holder),
//                                      (DISPATCH_METHOD as WORD), ARRAY_SIZE(args), args, &res);
// ret:
//     jsval_release(args[1]);
//     return FAILED(proc_ctx->hres) ? jsval_undefined() : res;
// }
//
// /* ECMA-262 5.1 Edition    15.12.2 */
// static HRESULT JSON_parse(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     json_parse_ctx_t parse_ctx;
//     const WCHAR *buf;
//     jsdisp_t *root;
//     jsstr_t *str;
//     jsval_t ret;
//     HRESULT hres;
//
//     hres = to_flat_string(ctx, argv[0], &str, &buf);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("%s\n", debugstr_w(buf));
//
//     parse_ctx.ptr = buf;
//     parse_ctx.end = buf + jsstr_length(str);
//     parse_ctx.ctx = ctx;
//     hres = parse_json_value(&parse_ctx, &ret);
//     if(SUCCEEDED(hres) && skip_spaces(&parse_ctx)) {
//         FIXME("syntax error\n");
//         jsval_release(ret);
//         hres = E_FAIL;
//     }
//     jsstr_release(str);
//     if(FAILED(hres))
//         return hres;
//
//     /* FIXME: check IsCallable */
//     if(argc > 1 && is_object_instance(argv[1])) {
//         hres = create_object(ctx, NULL, &root);
//         if(FAILED(hres)) {
//             jsval_release(ret);
//             return hres;
//         }
//         hres = jsdisp_define_data_property(root, L"", PROPF_WRITABLE | PROPF_ENUMERABLE | PROPF_CONFIGURABLE, ret);
//         jsval_release(ret);
//
//         if(SUCCEEDED(hres)) {
//             struct transform_json_object_ctx proc_ctx = { ctx, get_object(argv[1]), S_OK };
//
//             str = jsstr_empty();
//             ret = transform_json_object(&proc_ctx, root, str);
//             jsstr_release(str);
//             hres = proc_ctx.hres;
//         }
//         jsdisp_release(root);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     if(r)
//         *r = ret;
//     else
//         jsval_release(ret);
//     return S_OK;
// }
//
// typedef struct {
//     script_ctx_t *ctx;
//
//     WCHAR *buf;
//     size_t buf_size;
//     size_t buf_len;
//
//     jsdisp_t **stack;
//     size_t stack_top;
//     size_t stack_size;
//
//     WCHAR gap[11]; /* according to the spec, it's no longer than 10 chars */
//
//     jsdisp_t *replacer;
// } stringify_ctx_t;
//
// static BOOL stringify_push_obj(stringify_ctx_t *ctx, jsdisp_t *obj)
// {
//     if(!ctx->stack_size) {
//         ctx->stack = malloc(4*sizeof(*ctx->stack));
//         if(!ctx->stack)
//             return FALSE;
//         ctx->stack_size = 4;
//     }else if(ctx->stack_top == ctx->stack_size) {
//         jsdisp_t **new_stack;
//
//         new_stack = realloc(ctx->stack, ctx->stack_size*2*sizeof(*ctx->stack));
//         if(!new_stack)
//             return FALSE;
//         ctx->stack = new_stack;
//         ctx->stack_size *= 2;
//     }
//
//     ctx->stack[ctx->stack_top++] = obj;
//     return TRUE;
// }
//
// static void stringify_pop_obj(stringify_ctx_t *ctx)
// {
//     ctx->stack_top--;
// }
//
// static BOOL is_on_stack(stringify_ctx_t *ctx, jsdisp_t *obj)
// {
//     size_t i = ctx->stack_top;
//     while(i--) {
//         if(ctx->stack[i] == obj)
//             return TRUE;
//     }
//     return FALSE;
// }
//
// static BOOL append_string_len(stringify_ctx_t *ctx, const WCHAR *str, size_t len)
// {
//     if(!ctx->buf_size) {
//         ctx->buf = malloc(len*2*sizeof(WCHAR));
//         if(!ctx->buf)
//             return FALSE;
//         ctx->buf_size = len*2;
//     }else if(ctx->buf_len + len > ctx->buf_size) {
//         WCHAR *new_buf;
//         size_t new_size;
//
//         new_size = ctx->buf_size * 2 + len;
//         new_buf = realloc(ctx->buf, new_size*sizeof(WCHAR));
//         if(!new_buf)
//             return FALSE;
//         ctx->buf = new_buf;
//         ctx->buf_size = new_size;
//     }
//
//     if(len)
//         memcpy(ctx->buf + ctx->buf_len, str, len*sizeof(WCHAR));
//     ctx->buf_len += len;
//     return TRUE;
// }
//
// static inline BOOL append_string(stringify_ctx_t *ctx, const WCHAR *str)
// {
//     return append_string_len(ctx, str, lstrlenW(str));
// }
//
// static inline BOOL append_char(stringify_ctx_t *ctx, WCHAR c)
// {
//     return append_string_len(ctx, &c, 1);
// }
//
// static inline BOOL append_simple_quote(stringify_ctx_t *ctx, WCHAR c)
// {
//     WCHAR str[] = {'\\',c};
//     return append_string_len(ctx, str, 2);
// }
//
// static HRESULT maybe_to_primitive(script_ctx_t *ctx, jsval_t val, jsval_t *r)
// {
//     jsdisp_t *obj;
//     HRESULT hres;
//
//     if(!is_object_instance(val) || !(obj = iface_to_jsdisp(get_object(val))))
//         return jsval_copy(val, r);
//
//     if(is_class(obj, JSCLASS_NUMBER)) {
//         double n;
//         hres = to_number(ctx, val, &n);
//         jsdisp_release(obj);
//         if(SUCCEEDED(hres))
//             *r = jsval_number(n);
//         return hres;
//     }
//
//     if(is_class(obj, JSCLASS_STRING)) {
//         jsstr_t *str;
//         hres = to_string(ctx, val, &str);
//         jsdisp_release(obj);
//         if(SUCCEEDED(hres))
//             *r = jsval_string(str);
//         return hres;
//     }
//
//     if(is_class(obj, JSCLASS_BOOLEAN)) {
//         *r = jsval_bool(bool_obj_value(obj));
//         jsdisp_release(obj);
//         return S_OK;
//     }
//
//     *r = jsval_obj(obj);
//     return S_OK;
// }
//
// /* ECMA-262 5.1 Edition    15.12.3 (abstract operation Quote) */
// static HRESULT json_quote(stringify_ctx_t *ctx, const WCHAR *ptr, size_t len)
// {
//     if(!ptr || !append_char(ctx, '"'))
//         return E_OUTOFMEMORY;
//
//     while(len--) {
//         switch(*ptr) {
//         case '"':
//         case '\\':
//             if(!append_simple_quote(ctx, *ptr))
//                 return E_OUTOFMEMORY;
//             break;
//         case '\b':
//             if(!append_simple_quote(ctx, 'b'))
//                 return E_OUTOFMEMORY;
//             break;
//         case '\f':
//             if(!append_simple_quote(ctx, 'f'))
//                 return E_OUTOFMEMORY;
//             break;
//         case '\n':
//             if(!append_simple_quote(ctx, 'n'))
//                 return E_OUTOFMEMORY;
//             break;
//         case '\r':
//             if(!append_simple_quote(ctx, 'r'))
//                 return E_OUTOFMEMORY;
//             break;
//         case '\t':
//             if(!append_simple_quote(ctx, 't'))
//                 return E_OUTOFMEMORY;
//             break;
//         default:
//             if(*ptr < ' ') {
//                 WCHAR buf[7];
//                 swprintf(buf, ARRAY_SIZE(buf), L"\\u%04x", *ptr);
//                 if(!append_string(ctx, buf))
//                     return E_OUTOFMEMORY;
//             }else {
//                 if(!append_char(ctx, *ptr))
//                     return E_OUTOFMEMORY;
//             }
//         }
//         ptr++;
//     }
//
//     return append_char(ctx, '"') ? S_OK : E_OUTOFMEMORY;
// }
//
// static inline BOOL is_callable(jsdisp_t *obj)
// {
//     return is_class(obj, JSCLASS_FUNCTION);
// }
//
// static HRESULT stringify(stringify_ctx_t *ctx, jsdisp_t *object, const WCHAR *name);
//
// /* ECMA-262 5.1 Edition    15.12.3 (abstract operation JA) */
// static HRESULT stringify_array(stringify_ctx_t *ctx, jsdisp_t *obj)
// {
//     unsigned length, i, j;
//     WCHAR name[16];
//     HRESULT hres;
//
//     if(is_on_stack(ctx, obj)) {
//         FIXME("Found a cycle\n");
//         return E_FAIL;
//     }
//
//     if(!stringify_push_obj(ctx, obj))
//         return E_OUTOFMEMORY;
//
//     if(!append_char(ctx, '['))
//         return E_OUTOFMEMORY;
//
//     length = array_get_length(obj);
//
//     for(i=0; i < length; i++) {
//         if(i && !append_char(ctx, ','))
//             return E_OUTOFMEMORY;
//
//         if(*ctx->gap) {
//             if(!append_char(ctx, '\n'))
//                 return E_OUTOFMEMORY;
//
//             for(j=0; j < ctx->stack_top; j++) {
//                 if(!append_string(ctx, ctx->gap))
//                     return E_OUTOFMEMORY;
//             }
//         }
//
//         _itow(i, name, ARRAY_SIZE(name));
//         hres = stringify(ctx, obj, name);
//         if(FAILED(hres))
//             return hres;
//         if(hres == S_FALSE && !append_string(ctx, L"null"))
//             return E_OUTOFMEMORY;
//     }
//
//     if((length && *ctx->gap && !append_char(ctx, '\n')) || !append_char(ctx, ']'))
//         return E_OUTOFMEMORY;
//
//     stringify_pop_obj(ctx);
//     return S_OK;
// }
//
// /* ECMA-262 5.1 Edition    15.12.3 (abstract operation JO) */
// static HRESULT stringify_object(stringify_ctx_t *ctx, jsdisp_t *obj)
// {
//     DISPID dispid = DISPID_STARTENUM;
//     unsigned prop_cnt = 0, i;
//     size_t stepback;
//     BSTR prop_name;
//     HRESULT hres;
//
//     if(is_on_stack(ctx, obj)) {
//         FIXME("Found a cycle\n");
//         return E_FAIL;
//     }
//
//     if(!stringify_push_obj(ctx, obj))
//         return E_OUTOFMEMORY;
//
//     if(!append_char(ctx, '{'))
//         return E_OUTOFMEMORY;
//
//     while((hres = IDispatchEx_GetNextDispID(to_dispex(obj), fdexEnumDefault, dispid, &dispid)) == S_OK) {
//         stepback = ctx->buf_len;
//
//         if(prop_cnt && !append_char(ctx, ',')) {
//             hres = E_OUTOFMEMORY;
//             break;
//         }
//
//         if(*ctx->gap) {
//             if(!append_char(ctx, '\n')) {
//                 hres = E_OUTOFMEMORY;
//                 break;
//             }
//
//             for(i=0; i < ctx->stack_top; i++) {
//                 if(!append_string(ctx, ctx->gap)) {
//                     hres = E_OUTOFMEMORY;
//                     break;
//                 }
//             }
//         }
//
//         hres = IDispatchEx_GetMemberName(to_dispex(obj), dispid, &prop_name);
//         if(FAILED(hres))
//             return hres;
//
//         hres = json_quote(ctx, prop_name, SysStringLen(prop_name));
//         if(FAILED(hres)) {
//             SysFreeString(prop_name);
//             return hres;
//         }
//
//         if(!append_char(ctx, ':') || (*ctx->gap && !append_char(ctx, ' '))) {
//             SysFreeString(prop_name);
//             return E_OUTOFMEMORY;
//         }
//
//         hres = stringify(ctx, obj, prop_name);
//         SysFreeString(prop_name);
//         if(FAILED(hres))
//             return hres;
//
//         if(hres == S_FALSE) {
//             ctx->buf_len = stepback;
//             continue;
//         }
//
//         prop_cnt++;
//     }
//
//     if(prop_cnt && *ctx->gap) {
//         if(!append_char(ctx, '\n'))
//             return E_OUTOFMEMORY;
//
//         for(i=1; i < ctx->stack_top; i++) {
//             if(!append_string(ctx, ctx->gap)) {
//                 hres = E_OUTOFMEMORY;
//                 break;
//             }
//         }
//     }
//
//     if(!append_char(ctx, '}'))
//         return E_OUTOFMEMORY;
//
//     stringify_pop_obj(ctx);
//     return S_OK;
// }
//
// /* ECMA-262 5.1 Edition    15.12.3 (abstract operation Str) */
// static HRESULT stringify(stringify_ctx_t *ctx, jsdisp_t *object, const WCHAR *name)
// {
//     jsval_t value, v;
//     HRESULT hres;
//
//     hres = jsdisp_propget_name(object, name, &value);
//     if(FAILED(hres))
//         return hres == DISP_E_UNKNOWNNAME ? S_FALSE : hres;
//
//     if(is_object_instance(value)) {
//         jsdisp_t *obj;
//         DISPID id;
//
//         obj = to_jsdisp(get_object(value));
//         if(!obj) {
//             jsval_release(value);
//             return S_FALSE;
//         }
//
//         hres = jsdisp_get_id(obj, L"toJSON", 0, &id);
//         if(hres == S_OK)
//             FIXME("Use toJSON.\n");
//     }
//
//     if(ctx->replacer) {
//         jsstr_t *name_str;
//         jsval_t args[2];
//         if(!(name_str = jsstr_alloc(name))) {
//             jsval_release(value);
//             return E_OUTOFMEMORY;
//         }
//         args[0] = jsval_string(name_str);
//         args[1] = value;
//         hres = jsdisp_call_value(ctx->replacer, jsval_obj(object), (DISPATCH_METHOD as WORD), ARRAY_SIZE(args), args, &v);
//         jsstr_release(name_str);
//         jsval_release(value);
//         if(FAILED(hres))
//             return hres;
//         value = v;
//     }
//
//     v = value;
//     hres = maybe_to_primitive(ctx->ctx, v, &value);
//     jsval_release(v);
//     if(FAILED(hres))
//         return hres;
//
//     switch(jsval_type(value)) {
//     case JSV_NULL:
//         if(is_null_disp(value))
//             hres = S_FALSE;
//         else if(!append_string(ctx, L"null"))
//             hres = E_OUTOFMEMORY;
//         break;
//     case JSV_BOOL:
//         if(!append_string(ctx, get_bool(value) ? L"true" : L"false"))
//             hres = E_OUTOFMEMORY;
//         break;
//     case JSV_STRING: {
//         jsstr_t *str = get_string(value);
//         const WCHAR *ptr = jsstr_flatten(str);
//         if(ptr)
//             hres = json_quote(ctx, ptr, jsstr_length(str));
//         else
//             hres = E_OUTOFMEMORY;
//         break;
//     }
//     case JSV_NUMBER: {
//         double n = get_number(value);
//         if(isfinite(n)) {
//             const WCHAR *ptr;
//             jsstr_t *str;
//
//             /* FIXME: Optimize. There is no need for jsstr_t here. */
//             hres = double_to_string(n, &str);
//             if(FAILED(hres))
//                 break;
//
//             ptr = jsstr_flatten(str);
//             assert(ptr != NULL);
//             hres = ptr && !append_string_len(ctx, ptr, jsstr_length(str)) ? E_OUTOFMEMORY : S_OK;
//             jsstr_release(str);
//         }else {
//             if(!append_string(ctx, L"null"))
//                 hres = E_OUTOFMEMORY;
//         }
//         break;
//     }
//     case JSV_OBJECT: {
//         jsdisp_t *obj;
//
//         obj = iface_to_jsdisp(get_object(value));
//         if(!obj) {
//             hres = S_FALSE;
//             break;
//         }
//
//         if(!is_callable(obj))
//             hres = is_class(obj, JSCLASS_ARRAY) ? stringify_array(ctx, obj) : stringify_object(ctx, obj);
//         else
//             hres = S_FALSE;
//
//         jsdisp_release(obj);
//         break;
//     }
//     case JSV_UNDEFINED:
//         hres = S_FALSE;
//         break;
//     case JSV_VARIANT:
//         FIXME("VARIANT\n");
//         hres = E_NOTIMPL;
//         break;
//     }
//
//     jsval_release(value);
//     return hres;
// }
//
// /* ECMA-262 5.1 Edition    15.12.3 */
// static HRESULT JSON_stringify(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     stringify_ctx_t stringify_ctx = { ctx };
//     jsdisp_t *obj = NULL, *replacer;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_undefined();
//         return S_OK;
//     }
//
//     if(argc >= 2 && is_object_instance(argv[1]) && (replacer = to_jsdisp(get_object(argv[1])))) {
//         if(is_callable(replacer)) {
//             stringify_ctx.replacer = jsdisp_addref(replacer);
//         }else if(is_class(replacer, JSCLASS_ARRAY)) {
//             FIXME("Array replacer not yet supported\n");
//             return E_NOTIMPL;
//         }
//     }
//
//     if(argc >= 3) {
//         jsval_t space_val;
//
//         hres = maybe_to_primitive(ctx, argv[2], &space_val);
//         if(FAILED(hres))
//             goto fail;
//
//         if(is_number(space_val)) {
//             double n = get_number(space_val);
//             if(n >= 1) {
//                 int i, len;
//                 if(n > 10)
//                     n = 10;
//                 len = floor(n);
//                 for(i=0; i < len; i++)
//                     stringify_ctx.gap[i] = ' ';
//                 stringify_ctx.gap[len] = 0;
//             }
//         }else if(is_string(space_val)) {
//             jsstr_t *space_str = get_string(space_val);
//             size_t len = jsstr_length(space_str);
//             if(len > 10)
//                 len = 10;
//             jsstr_extract(space_str, 0, len, stringify_ctx.gap);
//         }
//
//         jsval_release(space_val);
//     }
//
//     if(FAILED(hres = create_object(ctx, NULL, &obj)))
//         goto fail;
//     if(FAILED(hres = jsdisp_propput_name(obj, L"", argv[0])))
//         goto fail;
//
//     hres = stringify(&stringify_ctx, obj, L"");
//     if(SUCCEEDED(hres) && r) {
//         assert(!stringify_ctx.stack_top);
//
//         if(hres == S_OK) {
//             jsstr_t *ret = jsstr_alloc_len(stringify_ctx.buf, stringify_ctx.buf_len);
//             if(ret)
//                 *r = jsval_string(ret);
//             else
//                 hres = E_OUTOFMEMORY;
//         }else {
//             *r = jsval_undefined();
//         }
//     }
//
// fail:
//     if(obj)
//         jsdisp_release(obj);
//     if(stringify_ctx.replacer)
//         jsdisp_release(stringify_ctx.replacer);
//     free(stringify_ctx.buf);
//     free(stringify_ctx.stack);
//     return hres;
// }
//
// static const builtin_prop_t JSON_props[] = {
//     {L"parse",     JSON_parse,     PROPF_METHOD|2},
//     {L"stringify", JSON_stringify, PROPF_METHOD|3}
// };
//
// static const builtin_info_t JSON_info = {
//     .class     = JSCLASS_JSON,
//     .props_cnt = ARRAY_SIZE(JSON_props),
//     .props     = JSON_props,
// };
//
// HRESULT create_json(script_ctx_t *ctx, jsdisp_t **ret)
// {
//     jsdisp_t *json;
//     HRESULT hres;
//
//     json = calloc(1, sizeof(*json));
//     if(!json)
//         return E_OUTOFMEMORY;
//
//     hres = init_dispex_from_constr(json, ctx, &JSON_info, ctx->object_constr);
//     if(FAILED(hres)) {
//         free(json);
//         return hres;
//     }
//
//     *ret = json;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
