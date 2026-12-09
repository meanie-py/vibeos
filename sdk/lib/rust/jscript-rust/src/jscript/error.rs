// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_03E29246A957: [u16; 9] = [0x0055u16, 0x0052, 0x0049, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_184DD41BF05B: [u16; 10] = [0x0054u16, 0x0079, 0x0070, 0x0065, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_1F4D35AC271A: [u16; 11] = [
    0x0052u16, 0x0061, 0x006E, 0x0067, 0x0065, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_26DA3317A710: [u16; 8] = [0x006Du16, 0x0065, 0x0073, 0x0073, 0x0061, 0x0067, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_6AB5F3323B99: [u16; 15] = [
    0x0052u16, 0x0065, 0x0066, 0x0065, 0x0072, 0x0065, 0x006E, 0x0063, 0x0065, 0x0045,
    0x0072, 0x0072, 0x006F, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_6C49BEACD7CB: [u16; 6] = [0x0045u16, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_7501AC020E9E: [u16; 10] = [0x0045u16, 0x0076, 0x0061, 0x006C, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_750C502EF657: [u16; 15] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0045, 0x0072,
    0x0072, 0x006F, 0x0072, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_8DBCCC6AC7CC: [u16; 12] = [
    0x0064u16, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_9035AA70D939: [u16; 12] = [
    0x0052u16, 0x0065, 0x0067, 0x0045, 0x0078, 0x0070, 0x0045, 0x0072, 0x0072, 0x006F,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_9773654AA6CF: [u16; 5] = [0x006Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_E8FFE4A3F5B6: [u16; 12] = [
    0x0053u16, 0x0079, 0x006E, 0x0074, 0x0061, 0x0078, 0x0045, 0x0072, 0x0072, 0x006F,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_FFEB1A284CBA: [u16; 7] = [0x006Eu16, 0x0075, 0x006D, 0x0062, 0x0065, 0x0072, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];

static mut Error_props: [builtin_prop_t; 1] = unsafe {
    [builtin_prop_t {
        name: RUSTCONV_C2R_WSTR_BA604A4F9B54.as_ptr() as *const WCHAR,
        invoke: Some(
            Error_toString
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        flags: PROPF_METHOD as DWORD,
        getter: None,
        setter: None,
    }]
};

static mut Error_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_ERROR,
        call: Some(
            Error_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 1]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Error_props as *const builtin_prop_t,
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

static mut ErrorInst_info: builtin_info_t = unsafe {
    builtin_info_t {
        class: JSCLASS_ERROR,
        call: Some(
            Error_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: 0,
        props: ::core::ptr::null::<builtin_prop_t>(),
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
    }
};
unsafe extern "C" fn Error_toString(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut name: *mut jsstr_t = core::ptr::null_mut();
    let mut msg: *mut jsstr_t = core::ptr::null_mut();
    let mut ret: *mut jsstr_t = core::ptr::null_mut();
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut v: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT;

    if is_object_instance(vthis) != 0 {
        jsthis = to_jsdisp(get_object(vthis));
    } else if (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 {
        return JS_E_OBJECT_EXPECTED;
    }

    if jsthis.is_null() || (*ctx).version < 2 {
        if !r.is_null() {
            let str_: *mut jsstr_t = jsstr_alloc(RUSTCONV_WSTR_750C502EF657.as_ptr());
            if str_.is_null() {
                return E_OUTOFMEMORY;
            }
            *r = jsval_string(str_);
        }
        return S_OK;
    }

    hres = jsdisp_propget_name(jsthis, RUSTCONV_WSTR_9773654AA6CF.as_ptr(), &mut v);
    if hres < 0 {
        return hres;
    }

    if is_undefined(v) == 0 {
        hres = to_string(ctx, v, &mut name);
        jsval_release(v);
        if hres < 0 {
            return hres;
        }
    }

    hres = jsdisp_propget_name(jsthis, RUSTCONV_WSTR_26DA3317A710.as_ptr(), &mut v);
    if hres >= 0 {
        if is_undefined(v) == 0 {
            hres = to_string(ctx, v, &mut msg);
            jsval_release(v);
        }
    }

    if hres >= 0 {
        let name_len: ::core::ffi::c_uint = if !name.is_null() {
            jsstr_length(name)
        } else {
            0
        };
        let msg_len: ::core::ffi::c_uint = if !msg.is_null() {
            jsstr_length(msg)
        } else {
            0
        };

        if name_len != 0 && msg_len != 0 {
            let mut ptr: *mut WCHAR = core::ptr::null_mut();
            ret = jsstr_alloc_buf(
                name_len
                    .wrapping_add(msg_len)
                    .wrapping_add(2),
                &mut ptr,
            );
            if !ret.is_null() {
                jsstr_flush(name, ptr);
                *ptr.offset(name_len as isize) = ':' as WCHAR;
                *ptr.offset((name_len + 1) as isize) = ' ' as WCHAR;
                jsstr_flush(
                    msg,
                    ptr.offset((name_len + 2) as isize),
                );
            } else {
                hres = E_OUTOFMEMORY;
            }
        } else if name_len != 0 {
            ret = name;
            name = core::ptr::null_mut();
        } else if msg_len != 0 {
            ret = msg;
            msg = core::ptr::null_mut();
        } else {
            ret = jsstr_alloc(RUSTCONV_WSTR_750C502EF657.as_ptr());
        }
    }

    if !msg.is_null() {
        jsstr_release(msg);
    }
    if !name.is_null() {
        jsstr_release(name);
    }
    if hres < 0 {
        return hres;
    }
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    if !r.is_null() {
        *r = jsval_string(ret);
    } else {
        jsstr_release(ret);
    }
    S_OK
}
unsafe extern "C" fn Error_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    match (flags) as u32 {
        INVOKE_FUNC => return JS_E_FUNCTION_EXPECTED,
        _ => {
            WINE_FIXME!("unimplemented flags %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }
    return S_OK;
}
unsafe extern "C" fn alloc_error(
    ctx: *mut script_ctx_t,
    prototype: *mut jsdisp_t,
    constr: *mut jsdisp_t,
    ret: *mut *mut jsdisp_t,
) -> HRESULT {
    let mut err: *mut jsdisp_t;
    let mut hres: HRESULT;

    err = calloc((1 as size_t) as _, (core::mem::size_of::<jsdisp_t>() as size_t) as _) as *mut jsdisp_t;
    if err.is_null() {
        return E_OUTOFMEMORY;
    }

    if !prototype.is_null() {
        hres = init_dispex(err, ctx, &raw const Error_info, prototype);
    } else {
        hres = init_dispex_from_constr(
            err,
            ctx,
            &raw const ErrorInst_info,
            if !constr.is_null() { constr } else { (*ctx).__bindgen_anon_1.__bindgen_anon_1.error_constr },
        );
    }
    if hres < 0 {
        free(err as *mut core::ffi::c_void);
        return hres;
    }

    *ret = err;
    S_OK
}
unsafe extern "C" fn create_error(
    ctx: *mut script_ctx_t,
    constr: *mut jsdisp_t,
    number: UINT,
    msg: *mut jsstr_t,
    ret: *mut *mut jsdisp_t,
) -> HRESULT {
    let mut err: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_error(ctx, core::ptr::null_mut(), constr, &raw mut err);
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        err,
        RUSTCONV_WSTR_FFEB1A284CBA.as_ptr(),
        (PROPF_WRITABLE | PROPF_CONFIGURABLE) as ::core::ffi::c_uint,
        jsval_number(number as INT as ::core::ffi::c_double),
    );
    if hres < 0 {
        jsdisp_release(err);
        return hres;
    }

    hres = jsdisp_define_data_property(
        err,
        RUSTCONV_WSTR_26DA3317A710.as_ptr(),
        (PROPF_WRITABLE | PROPF_ENUMERABLE | PROPF_CONFIGURABLE) as ::core::ffi::c_uint,
        jsval_string(msg),
    );
    if hres >= 0 {
        hres = jsdisp_define_data_property(
            err,
            RUSTCONV_WSTR_8DBCCC6AC7CC.as_ptr(),
            (PROPF_WRITABLE | PROPF_CONFIGURABLE) as ::core::ffi::c_uint,
            jsval_string(msg),
        );
    }
    if hres < 0 {
        jsdisp_release(err);
        return hres;
    }

    *ret = err;
    return S_OK;
}
unsafe extern "C" fn error_constr(
    ctx: *mut script_ctx_t,
    flags: WORD,
    argc: UINT,
    argv: *mut jsval_t,
    r: *mut jsval_t,
    constr: *mut jsdisp_t,
) -> HRESULT {
    let mut err: *mut jsdisp_t = core::ptr::null_mut();
    let mut num: UINT = 0;
    let mut msg: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if argc != 0 {
        let mut n: f64;
        n = 0.0;

        hres = to_number(ctx, *argv.offset((0) as isize), &mut n);
        if hres < 0 {
            n = NAN as f64;
        }
        if isnan!(n) != 0 {
            hres = to_string(ctx, *argv.offset((0) as isize), &mut msg);
        }
        if hres < 0 {
            return hres;
        }
        num = n as UINT;
    }

    if msg.is_null() {
        if argc > 1 {
            hres = to_string(ctx, *argv.offset((1) as isize), &mut msg);
            if hres < 0 {
                return hres;
            }
        } else {
            msg = jsstr_empty();
        }
    }

    match (flags) as u32 {
        INVOKE_FUNC | DISPATCH_CONSTRUCT => {
            hres = create_error(ctx, constr, num, msg, &mut err);
            jsstr_release(msg);
            if hres < 0 {
                return hres;
            }

            if !r.is_null() {
                *r = jsval_obj(err);
            } else {
                jsdisp_release(err);
            }
            return S_OK;
        }
        _ => {
            if !msg.is_null() {
                jsstr_release(msg);
            }
            WINE_FIXME!("unimplemented flags %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }
}
unsafe extern "C" fn ErrorConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return error_constr(ctx, flags, argc, argv, r, (*ctx).__bindgen_anon_1.__bindgen_anon_1.error_constr);
}
unsafe extern "C" fn EvalErrorConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    error_constr(ctx, flags, argc, argv, r, (*ctx).__bindgen_anon_1.__bindgen_anon_1.eval_error_constr)
}
unsafe extern "C" fn RangeErrorConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    error_constr(ctx, flags, argc, argv, r, (*ctx).__bindgen_anon_1.__bindgen_anon_1.range_error_constr)
}
unsafe extern "C" fn ReferenceErrorConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    error_constr(ctx, flags, argc, argv, r, (*ctx).__bindgen_anon_1.__bindgen_anon_1.reference_error_constr)
}
unsafe extern "C" fn RegExpErrorConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let _ = vthis;
    error_constr(ctx, flags, argc, argv, r, (*ctx).__bindgen_anon_1.__bindgen_anon_1.regexp_error_constr)
}
unsafe extern "C" fn SyntaxErrorConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    error_constr(ctx, flags, argc, argv, r, (*ctx).__bindgen_anon_1.__bindgen_anon_1.syntax_error_constr)
}
unsafe extern "C" fn TypeErrorConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    error_constr(ctx, flags, argc, argv, r, (*ctx).__bindgen_anon_1.__bindgen_anon_1.type_error_constr)
}
unsafe extern "C" fn URIErrorConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    error_constr(ctx, flags, argc, argv, r, (*ctx).__bindgen_anon_1.__bindgen_anon_1.uri_error_constr)
}
#[no_mangle]
pub unsafe extern "C" fn init_error_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t) -> HRESULT {
    let names: [*const u16; 8] = [
        RUSTCONV_WSTR_6C49BEACD7CB.as_ptr(),
        RUSTCONV_WSTR_7501AC020E9E.as_ptr(),
        RUSTCONV_WSTR_1F4D35AC271A.as_ptr(),
        RUSTCONV_WSTR_6AB5F3323B99.as_ptr(),
        RUSTCONV_WSTR_9035AA70D939.as_ptr(),
        RUSTCONV_WSTR_E8FFE4A3F5B6.as_ptr(),
        RUSTCONV_WSTR_184DD41BF05B.as_ptr(),
        RUSTCONV_WSTR_03E29246A957.as_ptr(),
    ];
    let constr_addr: [*mut *mut jsdisp_t; 8] = [
        core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.error_constr),
        core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.eval_error_constr),
        core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.range_error_constr),
        core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.reference_error_constr),
        core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.regexp_error_constr),
        core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.syntax_error_constr),
        core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.type_error_constr),
        core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.uri_error_constr),
    ];
    let constr_val: [builtin_invoke_t; 8] = [
        Some(ErrorConstr_value),
        Some(EvalErrorConstr_value),
        Some(RangeErrorConstr_value),
        Some(ReferenceErrorConstr_value),
        Some(RegExpErrorConstr_value),
        Some(SyntaxErrorConstr_value),
        Some(TypeErrorConstr_value),
        Some(URIErrorConstr_value),
    ];

    let mut err: *mut jsdisp_t = core::ptr::null_mut();
    let mut i: u32;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    i = 0;
    while (i as usize) < ARRAY_SIZE!(names) as usize {
        hres = alloc_error(
            ctx,
            if i == 0 {
                object_prototype
            } else {
                core::ptr::null_mut()
            },
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(err),
        );
        if hres < 0 {
            return hres;
        }

        str = jsstr_alloc(names[i as usize]);
        if str.is_null() {
            jsdisp_release(err);
            return E_OUTOFMEMORY;
        }

        hres = jsdisp_define_data_property(
            err,
            RUSTCONV_WSTR_9773654AA6CF.as_ptr(),
            (PROPF_WRITABLE | PROPF_CONFIGURABLE) as u32,
            jsval_string(str),
        );
        jsstr_release(str);
        if hres >= 0 {
            hres = create_builtin_constructor(
                ctx,
                constr_val[i as usize],
                names[i as usize],
                core::ptr::null(),
                (PROPF_CONSTR | 1) as u32,
                err,
                constr_addr[i as usize],
            );
        }

        jsdisp_release(err);
        if hres < 0 {
            return hres;
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}
unsafe extern "C" fn format_error_message(error: HRESULT, arg: *const WCHAR) -> *mut jsstr_t {
    let mut len: size_t = 0;
    let mut arg_len: size_t = 0;
    let mut res: *const WCHAR = core::ptr::null();
    let mut pos: *const WCHAR = core::ptr::null();
    let mut buf: *mut WCHAR = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut r: *mut jsstr_t = core::ptr::null_mut();

    if is_jscript_error(error) == 0 {
        return jsstr_empty();
    }

    len = LoadStringW(
        jscript_hinstance,
        HRESULT_CODE!(error) as UINT,
        &raw mut res as LPWSTR,
        0,
    ) as size_t;

    pos = wmemchr(res as *const wchar_t, '|' as wchar_t, len) as *const WCHAR;
    if !pos.is_null() && !arg.is_null() {
        arg_len = lstrlenW(arg as LPCWSTR) as size_t;
    }
    r = jsstr_alloc_buf(
        len.wrapping_add(arg_len).wrapping_sub(
            (if !pos.is_null() { 1 } else { 0 }) as size_t,
        ) as UINT,
        &raw mut buf,
    );
    if r.is_null() {
        return jsstr_empty();
    }

    p = buf;
    if pos > res {
        memcpy(
            p as *mut core::ffi::c_void,
            res as *const core::ffi::c_void,
            (pos.offset_from(res) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        p = p.offset(pos.offset_from(res) as isize);
    }
    pos = if !pos.is_null() {
        pos.add(1 as usize)
    } else {
        res
    };
    if arg_len != 0 {
        memcpy(
            p as *mut core::ffi::c_void,
            arg as *const core::ffi::c_void,
            arg_len.wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        p = p.add(arg_len as usize);
    }
    if pos != res.add(len as usize) {
        memcpy(
            p as *mut core::ffi::c_void,
            pos as *const core::ffi::c_void,
            (res.add(len as usize).offset_from(pos) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
    }
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn throw_error(ctx: *mut script_ctx_t, error: HRESULT, str: *const WCHAR) -> HRESULT {
    let ei: *mut jsexcept_t = (*ctx).ei;
    reset_ei(ei);
    (*ei).error = error;
    if !str.is_null() {
        (*ei).message = format_error_message(error, str);
    }
    DISP_E_EXCEPTION
}
#[no_mangle]
pub unsafe extern "C" fn handle_dispatch_exception(ctx: *mut script_ctx_t, ei: *mut EXCEPINFO) {
    reset_ei((*ctx).ei);
    if let Some(f) = (*ei).pfnDeferredFillIn {
        f(ei);
    }
    (*(*ctx).ei).error = (if (*ei).scode >= (0 as HRESULT) || (*ei).scode == (DISP_E_EXCEPTION as HRESULT) {
        (E_FAIL as HRESULT)
    } else {
        (*ei).scode as LONG as HRESULT
    }) as HRESULT;
    if !(*ei).bstrSource.is_null() {
        (*(*ctx).ei).source = jsstr_alloc_len(
            (*ei).bstrSource as *const WCHAR,
            SysStringLen((*ei).bstrSource) as ::core::ffi::c_uint,
        );
    }
    if !(*ei).bstrDescription.is_null() {
        (*(*ctx).ei).message = jsstr_alloc_len(
            (*ei).bstrDescription as *const WCHAR,
            SysStringLen((*ei).bstrDescription) as ::core::ffi::c_uint,
        );
    }
    SysFreeString((*ei).bstrSource);
    SysFreeString((*ei).bstrDescription);
    SysFreeString((*ei).bstrHelpFile);
}
#[no_mangle]
pub unsafe extern "C" fn set_error_location(ei: *mut jsexcept_t, code: *mut bytecode_t, loc: u32, source_id: u32, line: *mut jsstr_t) {
    if is_jscript_error((*ei).error) != 0 {
        if (*ei).source.is_null() {
            let mut res: *const WCHAR = core::ptr::null::<WCHAR>();
            let mut len: usize = 0;
            len = LoadStringW(jscript_hinstance, source_id as UINT, &raw mut res as LPWSTR, 0) as usize;
            (*ei).source = jsstr_alloc_len(res, len as u32);
        }
        if (*ei).message.is_null() {
            (*ei).message = format_error_message((*ei).error, core::ptr::null::<WCHAR>());
        }
    }

    (*ei).code = bytecode_addref(code);
    (*ei).loc = loc;
    if !line.is_null() {
        (*ei).line = jsstr_addref(line);
    }
}
#[no_mangle]
pub unsafe extern "C" fn create_builtin_error(ctx: *mut script_ctx_t) -> *mut jsdisp_t {
    let mut constr: *mut jsdisp_t = (*ctx).__bindgen_anon_1.__bindgen_anon_1.error_constr;
    let mut r: *mut jsdisp_t = core::ptr::null_mut();
    let ei: *mut jsexcept_t = (*ctx).ei;
    let mut hres: HRESULT;

    assert!(((*ei).error < 0) && (*ei).error != DISP_E_EXCEPTION);

    if is_jscript_error((*ei).error) != 0 {
        match (*ei).error {
            JS_E_SYNTAX
            | JS_E_MISSING_SEMICOLON
            | JS_E_MISSING_LBRACKET
            | JS_E_MISSING_RBRACKET
            | JS_E_EXPECTED_IDENTIFIER
            | JS_E_EXPECTED_ASSIGN
            | JS_E_INVALID_CHAR
            | JS_E_UNTERMINATED_STRING
            | JS_E_MISPLACED_RETURN
            | JS_E_INVALID_BREAK
            | JS_E_INVALID_CONTINUE
            | JS_E_LABEL_REDEFINED
            | JS_E_LABEL_NOT_FOUND
            | JS_E_EXPECTED_CCEND
            | JS_E_DISABLED_CC
            | JS_E_EXPECTED_AT
            | JS_E_UNEXPECTED_QUANTIFIER => {
                constr = (*ctx).__bindgen_anon_1.__bindgen_anon_1.syntax_error_constr;
            }
            JS_E_TO_PRIMITIVE
            | JS_E_INVALIDARG
            | JS_E_OBJECT_REQUIRED
            | JS_E_INVALID_PROPERTY
            | JS_E_INVALID_ACTION
            | JS_E_MISSING_ARG
            | JS_E_OBJECT_NOT_COLLECTION
            | JS_E_FUNCTION_EXPECTED
            | JS_E_DATE_EXPECTED
            | JS_E_NUMBER_EXPECTED
            | JS_E_OBJECT_EXPECTED
            | JS_E_UNDEFINED_VARIABLE
            | JS_E_BOOLEAN_EXPECTED
            | JS_E_VBARRAY_EXPECTED
            | JS_E_INVALID_DELETE
            | JS_E_JSCRIPT_EXPECTED
            | JS_E_ENUMERATOR_EXPECTED
            | JS_E_REGEXP_EXPECTED
            | JS_E_ARRAY_EXPECTED
            | JS_E_CYCLIC_PROTO_VALUE
            | JS_E_CANNOT_CREATE_FOR_NONEXTENSIBLE
            | JS_E_OBJECT_NONEXTENSIBLE
            | JS_E_NONCONFIGURABLE_REDEFINED
            | JS_E_NONWRITABLE_MODIFIED
            | JS_E_NOT_DATAVIEW
            | JS_E_DATAVIEW_NO_ARGUMENT
            | JS_E_WRONG_THIS
            | JS_E_KEY_NOT_OBJECT
            | JS_E_ARRAYBUFFER_EXPECTED
            | JS_E_PROP_DESC_MISMATCH
            | JS_E_INVALID_WRITABLE_PROP_DESC => {
                constr = (*ctx).__bindgen_anon_1.__bindgen_anon_1.type_error_constr;
            }
            JS_E_SUBSCRIPT_OUT_OF_RANGE
            | JS_E_FRACTION_DIGITS_OUT_OF_RANGE
            | JS_E_PRECISION_OUT_OF_RANGE
            | JS_E_INVALID_LENGTH
            | JS_E_DATAVIEW_INVALID_ACCESS
            | JS_E_DATAVIEW_INVALID_OFFSET => {
                constr = (*ctx).__bindgen_anon_1.__bindgen_anon_1.range_error_constr;
            }
            JS_E_ILLEGAL_ASSIGN => {
                constr = (*ctx).__bindgen_anon_1.__bindgen_anon_1.reference_error_constr;
            }
            JS_E_REGEXP_SYNTAX => {
                constr = (*ctx).__bindgen_anon_1.__bindgen_anon_1.regexp_error_constr;
            }
            JS_E_INVALID_URI_CODING | JS_E_INVALID_URI_CHAR => {
                constr = (*ctx).__bindgen_anon_1.__bindgen_anon_1.uri_error_constr;
            }
            _ => {}
        }
    }

    hres = create_error(
        ctx,
        constr,
        (*ei).error as UINT,
        if !(*ei).message.is_null() {
            (*ei).message
        } else {
            jsstr_empty()
        },
        &raw mut r,
    );

    return if hres >= 0 {
        r
    } else {
        core::ptr::null_mut()
    };
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2009 Piotr Caban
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
// #include <wchar.h>
//
// #include "jscript.h"
// #include "engine.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// /* ECMA-262 3rd Edition    15.11.4.4 */
// static HRESULT Error_toString(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsstr_t *name = NULL, *msg = NULL, *ret = NULL;
//     jsdisp_t *jsthis = NULL;
//     jsval_t v;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(is_object_instance(vthis))
//         jsthis = to_jsdisp(get_object(vthis));
//     else if(ctx->version >= SCRIPTLANGUAGEVERSION_ES5)
//         return JS_E_OBJECT_EXPECTED;
//
//     if(!jsthis || ctx->version < 2) {
//         if(r) {
//             jsstr_t *str;
//
//             str = jsstr_alloc(L"[object Error]");
//             if(!str)
//                 return E_OUTOFMEMORY;
//             *r = jsval_string(str);
//         }
//         return S_OK;
//     }
//
//     hres = jsdisp_propget_name(jsthis, L"name", &v);
//     if(FAILED(hres))
//         return hres;
//
//     if(!is_undefined(v)) {
//         hres = to_string(ctx, v, &name);
//         jsval_release(v);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     hres = jsdisp_propget_name(jsthis, L"message", &v);
//     if(SUCCEEDED(hres)) {
//         if(!is_undefined(v)) {
//             hres = to_string(ctx, v, &msg);
//             jsval_release(v);
//         }
//     }
//
//     if(SUCCEEDED(hres)) {
//         unsigned name_len = name ? jsstr_length(name) : 0;
//         unsigned msg_len = msg ? jsstr_length(msg) : 0;
//
//         if(name_len && msg_len) {
//             WCHAR *ptr;
//
//             ret = jsstr_alloc_buf(name_len + msg_len + 2, &ptr);
//             if(ret) {
//                 jsstr_flush(name, ptr);
//                 ptr[name_len] = ':';
//                 ptr[name_len+1] = ' ';
//                 jsstr_flush(msg, ptr+name_len+2);
//             }else {
//                 hres = E_OUTOFMEMORY;
//             }
//         }else if(name_len) {
//             ret = name;
//             name = NULL;
//         }else if(msg_len) {
//             ret = msg;
//             msg = NULL;
//         }else {
//             ret = jsstr_alloc(L"[object Error]");
//         }
//     }
//
//     if(msg)
//         jsstr_release(msg);
//     if(name)
//         jsstr_release(name);
//     if(FAILED(hres))
//         return hres;
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     if(r)
//         *r = jsval_string(ret);
//     else
//         jsstr_release(ret);
//     return S_OK;
// }
//
// static HRESULT Error_value(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     TRACE("\n");
//
//     switch(flags) {
//     case INVOKE_FUNC:
//         return JS_E_FUNCTION_EXPECTED;
//     default:
//         FIXME("unimplemented flags %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static const builtin_prop_t Error_props[] = {
//     {L"toString",               Error_toString,                     PROPF_METHOD}
// };
//
// static const builtin_info_t Error_info = {
//     .class     = JSCLASS_ERROR,
//     .call      = Error_value,
//     .props_cnt = ARRAY_SIZE(Error_props),
//     .props     = Error_props,
// };
//
// static const builtin_info_t ErrorInst_info = {
//     .class = JSCLASS_ERROR,
//     .call  = Error_value,
// };
//
// static HRESULT alloc_error(script_ctx_t *ctx, jsdisp_t *prototype,
//         jsdisp_t *constr, jsdisp_t **ret)
// {
//     jsdisp_t *err;
//     HRESULT hres;
//
//     err = calloc(1, sizeof(*err));
//     if(!err)
//         return E_OUTOFMEMORY;
//
//     if(prototype)
//         hres = init_dispex(err, ctx, &Error_info, prototype);
//     else
//         hres = init_dispex_from_constr(err, ctx, &ErrorInst_info,
//             constr ? constr : ctx->error_constr);
//     if(FAILED(hres)) {
//         free(err);
//         return hres;
//     }
//
//     *ret = err;
//     return S_OK;
// }
//
// static HRESULT create_error(script_ctx_t *ctx, jsdisp_t *constr,
//         UINT number, jsstr_t *msg, jsdisp_t **ret)
// {
//     jsdisp_t *err;
//     HRESULT hres;
//
//     hres = alloc_error(ctx, NULL, constr, &err);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(err, L"number", PROPF_WRITABLE | PROPF_CONFIGURABLE,
//                                        jsval_number((INT)number));
//     if(FAILED(hres)) {
//         jsdisp_release(err);
//         return hres;
//     }
//
//     hres = jsdisp_define_data_property(err, L"message",
//                                        PROPF_WRITABLE | PROPF_ENUMERABLE | PROPF_CONFIGURABLE,
//                                        jsval_string(msg));
//     if(SUCCEEDED(hres))
//         hres = jsdisp_define_data_property(err, L"description", PROPF_WRITABLE | PROPF_CONFIGURABLE,
//                                            jsval_string(msg));
//     if(FAILED(hres)) {
//         jsdisp_release(err);
//         return hres;
//     }
//
//     *ret = err;
//     return S_OK;
// }
//
// static HRESULT error_constr(script_ctx_t *ctx, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r, jsdisp_t *constr) {
//     jsdisp_t *err;
//     UINT num = 0;
//     jsstr_t *msg = NULL;
//     HRESULT hres;
//
//     if(argc) {
//         double n;
//
//         hres = to_number(ctx, argv[0], &n);
//         if(FAILED(hres)) /* FIXME: really? */
//             n = NAN;
//         if(isnan(n))
//             hres = to_string(ctx, argv[0], &msg);
//         if(FAILED(hres))
//             return hres;
//         num = n;
//     }
//
//     if(!msg) {
//         if(argc > 1) {
//             hres = to_string(ctx, argv[1], &msg);
//             if(FAILED(hres))
//                 return hres;
//         }else {
//             msg = jsstr_empty();
//         }
//     }
//
//     switch(flags) {
//     case INVOKE_FUNC:
//     case DISPATCH_CONSTRUCT:
//         hres = create_error(ctx, constr, num, msg, &err);
//         jsstr_release(msg);
//         if(FAILED(hres))
//             return hres;
//
//         if(r)
//             *r = jsval_obj(err);
//         else
//             jsdisp_release(err);
//         return S_OK;
//
//     default:
//         if(msg)
//             jsstr_release(msg);
//         FIXME("unimplemented flags %x\n", flags);
//         return E_NOTIMPL;
//     }
// }
//
// static HRESULT ErrorConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     TRACE("\n");
//     return error_constr(ctx, flags, argc, argv, r, ctx->error_constr);
// }
//
// static HRESULT EvalErrorConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     TRACE("\n");
//     return error_constr(ctx, flags, argc, argv, r, ctx->eval_error_constr);
// }
//
// static HRESULT RangeErrorConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     TRACE("\n");
//     return error_constr(ctx, flags, argc, argv, r, ctx->range_error_constr);
// }
//
// static HRESULT ReferenceErrorConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     TRACE("\n");
//     return error_constr(ctx, flags, argc, argv, r, ctx->reference_error_constr);
// }
//
// static HRESULT RegExpErrorConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     TRACE("\n");
//     return error_constr(ctx, flags, argc, argv, r, ctx->regexp_error_constr);
// }
//
// static HRESULT SyntaxErrorConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     TRACE("\n");
//     return error_constr(ctx, flags, argc, argv, r, ctx->syntax_error_constr);
// }
//
// static HRESULT TypeErrorConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     TRACE("\n");
//     return error_constr(ctx, flags, argc, argv, r, ctx->type_error_constr);
// }
//
// static HRESULT URIErrorConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     TRACE("\n");
//     return error_constr(ctx, flags, argc, argv, r, ctx->uri_error_constr);
// }
//
// HRESULT init_error_constr(script_ctx_t *ctx, jsdisp_t *object_prototype)
// {
//     static const WCHAR *names[] = {L"Error", L"EvalError", L"RangeError",
//         L"ReferenceError", L"RegExpError", L"SyntaxError", L"TypeError", L"URIError"};
//     jsdisp_t **constr_addr[] = {&ctx->error_constr, &ctx->eval_error_constr,
//         &ctx->range_error_constr, &ctx->reference_error_constr, &ctx->regexp_error_constr,
//         &ctx->syntax_error_constr, &ctx->type_error_constr,
//         &ctx->uri_error_constr};
//     static builtin_invoke_t constr_val[] = {ErrorConstr_value, EvalErrorConstr_value,
//         RangeErrorConstr_value, ReferenceErrorConstr_value, RegExpErrorConstr_value,
//         SyntaxErrorConstr_value, TypeErrorConstr_value, URIErrorConstr_value};
//
//     jsdisp_t *err;
//     unsigned int i;
//     jsstr_t *str;
//     HRESULT hres;
//
//     for(i=0; i < ARRAY_SIZE(names); i++) {
//         hres = alloc_error(ctx, i==0 ? object_prototype : NULL, NULL, &err);
//         if(FAILED(hres))
//             return hres;
//
//         str = jsstr_alloc(names[i]);
//         if(!str) {
//             jsdisp_release(err);
//             return E_OUTOFMEMORY;
//         }
//
//         hres = jsdisp_define_data_property(err, L"name", PROPF_WRITABLE | PROPF_CONFIGURABLE,
//                                            jsval_string(str));
//         jsstr_release(str);
//         if(SUCCEEDED(hres))
//             hres = create_builtin_constructor(ctx, constr_val[i], names[i], NULL,
//                     PROPF_CONSTR|1, err, constr_addr[i]);
//
//         jsdisp_release(err);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     return S_OK;
// }
//
// static jsstr_t *format_error_message(HRESULT error, const WCHAR *arg)
// {
//     size_t len, arg_len = 0;
//     const WCHAR *res, *pos;
//     WCHAR *buf, *p;
//     jsstr_t *r;
//
//     if(!is_jscript_error(error))
//         return jsstr_empty();
//
//     len = LoadStringW(jscript_hinstance, HRESULT_CODE(error), (WCHAR*)&res, 0);
//
//     pos = wmemchr(res, '|', len);
//     if(pos && arg)
//         arg_len = lstrlenW(arg);
//     r = jsstr_alloc_buf(len + arg_len - (pos ? 1 : 0), &buf);
//     if(!r)
//         return jsstr_empty();
//
//     p = buf;
//     if(pos > res) {
//         memcpy(p, res, (pos - res) * sizeof(WCHAR));
//         p += pos - res;
//     }
//     pos = pos ? pos + 1 : res;
//     if(arg_len) {
//         memcpy(p, arg, arg_len * sizeof(WCHAR));
//         p += arg_len;
//     }
//     if(pos != res + len)
//         memcpy(p, pos, (res + len - pos) * sizeof(WCHAR));
//     return r;
// }
//
// HRESULT throw_error(script_ctx_t *ctx, HRESULT error, const WCHAR *str)
// {
//     jsexcept_t *ei = ctx->ei;
//     TRACE("%08lx\n", error);
//     reset_ei(ei);
//     ei->error = error;
//     if(str)
//         ei->message = format_error_message(error, str);
//     return DISP_E_EXCEPTION;
// }
//
// void handle_dispatch_exception(script_ctx_t *ctx, EXCEPINFO *ei)
// {
//     TRACE("%08lx %s %s\n", ei->scode, debugstr_w(ei->bstrSource), debugstr_w(ei->bstrDescription));
//
//     reset_ei(ctx->ei);
//     if(ei->pfnDeferredFillIn)
//         ei->pfnDeferredFillIn(ei);
//     ctx->ei->error = (SUCCEEDED(ei->scode) || ei->scode == DISP_E_EXCEPTION) ? E_FAIL : ei->scode;
//     if(ei->bstrSource)
//         ctx->ei->source = jsstr_alloc_len(ei->bstrSource, SysStringLen(ei->bstrSource));
//     if(ei->bstrDescription)
//         ctx->ei->message = jsstr_alloc_len(ei->bstrDescription, SysStringLen(ei->bstrDescription));
//     SysFreeString(ei->bstrSource);
//     SysFreeString(ei->bstrDescription);
//     SysFreeString(ei->bstrHelpFile);
// }
//
// void set_error_location(jsexcept_t *ei, bytecode_t *code, unsigned loc, unsigned source_id, jsstr_t *line)
// {
//     if(is_jscript_error(ei->error)) {
//         if(!ei->source) {
//             const WCHAR *res;
//             size_t len;
//
//             len = LoadStringW(jscript_hinstance, source_id, (WCHAR*)&res, 0);
//             ei->source = jsstr_alloc_len(res, len);
//         }
//         if(!ei->message)
//             ei->message = format_error_message(ei->error, NULL);
//     }
//
//     TRACE("source %s in %s\n", debugstr_w(code->source + loc), debugstr_w(code->source));
//
//     ei->code = bytecode_addref(code);
//     ei->loc = loc;
//     if(line)
//         ei->line = jsstr_addref(line);
// }
//
// jsdisp_t *create_builtin_error(script_ctx_t *ctx)
// {
//     jsdisp_t *constr = ctx->error_constr, *r;
//     jsexcept_t *ei = ctx->ei;
//     HRESULT hres;
//
//     assert(FAILED(ei->error) && ei->error != DISP_E_EXCEPTION);
//
//     if(is_jscript_error(ei->error)) {
//         switch(ei->error) {
//         case JS_E_SYNTAX:
//         case JS_E_MISSING_SEMICOLON:
//         case JS_E_MISSING_LBRACKET:
//         case JS_E_MISSING_RBRACKET:
//         case JS_E_EXPECTED_IDENTIFIER:
//         case JS_E_EXPECTED_ASSIGN:
//         case JS_E_INVALID_CHAR:
//         case JS_E_UNTERMINATED_STRING:
//         case JS_E_MISPLACED_RETURN:
//         case JS_E_INVALID_BREAK:
//         case JS_E_INVALID_CONTINUE:
//         case JS_E_LABEL_REDEFINED:
//         case JS_E_LABEL_NOT_FOUND:
//         case JS_E_EXPECTED_CCEND:
//         case JS_E_DISABLED_CC:
//         case JS_E_EXPECTED_AT:
//         case JS_E_UNEXPECTED_QUANTIFIER:
//             constr = ctx->syntax_error_constr;
//             break;
//
//         case JS_E_TO_PRIMITIVE:
//         case JS_E_INVALIDARG:
//         case JS_E_OBJECT_REQUIRED:
//         case JS_E_INVALID_PROPERTY:
//         case JS_E_INVALID_ACTION:
//         case JS_E_MISSING_ARG:
//         case JS_E_OBJECT_NOT_COLLECTION:
//         case JS_E_FUNCTION_EXPECTED:
//         case JS_E_DATE_EXPECTED:
//         case JS_E_NUMBER_EXPECTED:
//         case JS_E_OBJECT_EXPECTED:
//         case JS_E_UNDEFINED_VARIABLE:
//         case JS_E_BOOLEAN_EXPECTED:
//         case JS_E_VBARRAY_EXPECTED:
//         case JS_E_INVALID_DELETE:
//         case JS_E_JSCRIPT_EXPECTED:
//         case JS_E_ENUMERATOR_EXPECTED:
//         case JS_E_REGEXP_EXPECTED:
//         case JS_E_ARRAY_EXPECTED:
//         case JS_E_CYCLIC_PROTO_VALUE:
//         case JS_E_CANNOT_CREATE_FOR_NONEXTENSIBLE:
//         case JS_E_OBJECT_NONEXTENSIBLE:
//         case JS_E_NONCONFIGURABLE_REDEFINED:
//         case JS_E_NONWRITABLE_MODIFIED:
//         case JS_E_NOT_DATAVIEW:
//         case JS_E_DATAVIEW_NO_ARGUMENT:
//         case JS_E_WRONG_THIS:
//         case JS_E_KEY_NOT_OBJECT:
//         case JS_E_ARRAYBUFFER_EXPECTED:
//         case JS_E_PROP_DESC_MISMATCH:
//         case JS_E_INVALID_WRITABLE_PROP_DESC:
//             constr = ctx->type_error_constr;
//             break;
//
//         case JS_E_SUBSCRIPT_OUT_OF_RANGE:
//         case JS_E_FRACTION_DIGITS_OUT_OF_RANGE:
//         case JS_E_PRECISION_OUT_OF_RANGE:
//         case JS_E_INVALID_LENGTH:
//         case JS_E_DATAVIEW_INVALID_ACCESS:
//         case JS_E_DATAVIEW_INVALID_OFFSET:
//             constr = ctx->range_error_constr;
//             break;
//
//         case JS_E_ILLEGAL_ASSIGN:
//             constr = ctx->reference_error_constr;
//             break;
//
//         case JS_E_REGEXP_SYNTAX:
//             constr = ctx->regexp_error_constr;
//             break;
//
//         case JS_E_INVALID_URI_CODING:
//         case JS_E_INVALID_URI_CHAR:
//             constr = ctx->uri_error_constr;
//             break;
//         }
//     }
//
//     hres = create_error(ctx, constr, ei->error, ei->message ? ei->message : jsstr_empty(), &r);
//     return SUCCEEDED(hres) ? r : NULL;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
