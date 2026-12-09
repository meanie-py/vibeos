// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_44C8518BCAAF: [u16; 6] = [0x0066u16, 0x0061, 0x006C, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_8D7342BAD429: [u16; 8] = [0x0042u16, 0x006F, 0x006F, 0x006C, 0x0065, 0x0061, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_CD28B1A69262: [u16; 5] = [0x0074u16, 0x0072, 0x0075, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_8DC34E6D02C8: [u16; 8] = [0x0076u16, 0x0061, 0x006C, 0x0075, 0x0065, 0x004F, 0x0066, 0x0000];
pub static RUSTCONV_C2R_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];

static mut Bool_props: [builtin_prop_t; 2] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_BA604A4F9B54.as_ptr() as *const WCHAR,
            invoke: Some(
                Bool_toString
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
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_8DC34E6D02C8.as_ptr() as *const WCHAR,
            invoke: Some(
                Bool_valueOf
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
        },
    ]
};

static mut Bool_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_BOOLEAN,
        call: Some(
            Bool_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 2]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Bool_props as *const builtin_prop_t,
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

static mut BoolInst_info: builtin_info_t = unsafe {
    builtin_info_t {
        class: JSCLASS_BOOLEAN,
        call: Some(
            Bool_value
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

#[repr(C)]
pub struct BoolInstance {
    pub dispex: jsdisp_t,
    pub val: BOOL,
}

pub type PBoolInstance = *mut BoolInstance;
unsafe extern "C" fn bool_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut BoolInstance {
    (jsdisp as *mut u8).sub(core::mem::offset_of!(BoolInstance, dispex)) as *mut BoolInstance
}
unsafe extern "C" fn boolval_this(vthis: jsval_t, ret: *mut BOOL) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    if is_bool(vthis) != 0 {
        *ret = get_bool(vthis);
    } else if is_object_instance(vthis) != 0
        && {
            jsdisp = to_jsdisp(get_object(vthis));
            !jsdisp.is_null()
        }
        && is_class(jsdisp, JSCLASS_BOOLEAN) != 0
    {
        *ret = (*bool_from_jsdisp(jsdisp)).val;
    } else {
        return JS_E_BOOLEAN_EXPECTED;
    }
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn bool_obj_value(obj: *mut jsdisp_t) -> BOOL {
    assert!(is_class(obj, JSCLASS_BOOLEAN) != 0);
    return (*bool_from_jsdisp(obj)).val;
}
unsafe extern "C" fn Bool_toString(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut boolval: BOOL = 0;
    let mut hres: HRESULT = 0;

    hres = boolval_this(vthis, &mut boolval);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        let mut val: *mut jsstr_t = core::ptr::null_mut();

        val = jsstr_alloc(if boolval != 0 {
            RUSTCONV_WSTR_CD28B1A69262.as_ptr()
        } else {
            RUSTCONV_WSTR_44C8518BCAAF.as_ptr()
        });
        if val.is_null() {
            return E_OUTOFMEMORY;
        }

        *r = jsval_string(val);
    }

    return S_OK;
}
unsafe extern "C" fn Bool_valueOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut boolval: BOOL = 0;
    let mut hres: HRESULT;

    hres = boolval_this(vthis, &mut boolval);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_bool(boolval);
    }
    return S_OK;
}

unsafe extern "C" fn Bool_value(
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
    #[allow(unreachable_code)]
    {
        return S_OK;
    }
}
unsafe extern "C" fn BoolConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut value: BOOL = (FALSE) as BOOL;
    let mut hres: HRESULT = 0;
    if argc != 0 {
        hres = to_boolean(*argv.offset(0 as isize), &raw mut value);
        if hres < 0 {
            return hres;
        }
    }
    match (flags as ::core::ffi::c_int) as u32 {
        v if (v) as u32 == DISPATCH_CONSTRUCT => {
            let mut b: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
            if r.is_null() {
                return S_OK;
            }
            hres = create_bool(ctx, value, &raw mut b);
            if hres < 0 {
                return hres;
            }
            *r = jsval_obj(b);
            return S_OK;
        }
        v if (v) as u32 == INVOKE_FUNC => {
            if !r.is_null() {
                *r = jsval_bool(value);
            }
            return S_OK;
        }
        _ => {
            WINE_FIXME!("unimplemented flags %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }
    return S_OK;
}
unsafe extern "C" fn alloc_bool(
    ctx: *mut script_ctx_t,
    object_prototype: *mut jsdisp_t,
    ret: *mut *mut BoolInstance,
) -> HRESULT {
    let mut b: *mut BoolInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    b = calloc((1 as size_t) as _, (core::mem::size_of::<BoolInstance>() as size_t) as _) as *mut BoolInstance;
    if b.is_null() {
        return E_OUTOFMEMORY;
    }

    if !object_prototype.is_null() {
        hres = init_dispex(core::ptr::addr_of_mut!((*b).dispex), ctx, core::ptr::addr_of!(Bool_info), object_prototype);
    } else {
        hres = init_dispex_from_constr(core::ptr::addr_of_mut!((*b).dispex), ctx, core::ptr::addr_of!(BoolInst_info), (*ctx).__bindgen_anon_1.__bindgen_anon_1.bool_constr);
    }

    if hres < 0 {
        free(b as *mut core::ffi::c_void);
        return hres;
    }

    *ret = b;
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_bool_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut b: *mut BoolInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_bool(ctx, object_prototype, core::ptr::addr_of_mut!(b));
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_constructor(
        ctx,
        Some(BoolConstr_value),
        RUSTCONV_WSTR_8D7342BAD429.as_ptr(),
        core::ptr::null(),
        PROPF_CONSTR | 1,
        core::ptr::addr_of_mut!((*b).dispex),
        ret,
    );

    jsdisp_release(core::ptr::addr_of_mut!((*b).dispex));
    hres
}
#[no_mangle]
pub unsafe extern "C" fn create_bool(ctx: *mut script_ctx_t, bval: BOOL, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut b: *mut BoolInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_bool(ctx, core::ptr::null_mut(), &mut b);
    if hres < 0 {
        return hres;
    }

    (*b).val = bval;

    *ret = core::ptr::addr_of_mut!((*b).dispex);
    return S_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Jacek Caban for CodeWeavers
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
// #include <assert.h>
//
// #include "jscript.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// typedef struct {
//     jsdisp_t dispex;
//
//     BOOL val;
// } BoolInstance;
//
// static inline BoolInstance *bool_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, BoolInstance, dispex);
// }
//
// static inline HRESULT boolval_this(jsval_t vthis, BOOL *ret)
// {
//     jsdisp_t *jsdisp;
//     if(is_bool(vthis))
//         *ret = get_bool(vthis);
//     else if(is_object_instance(vthis) && (jsdisp = to_jsdisp(get_object(vthis))) && is_class(jsdisp, JSCLASS_BOOLEAN))
//         *ret = bool_from_jsdisp(jsdisp)->val;
//     else
//         return JS_E_BOOLEAN_EXPECTED;
//     return S_OK;
// }
//
// BOOL bool_obj_value(jsdisp_t *obj)
// {
//     assert(is_class(obj, JSCLASS_BOOLEAN));
//     return bool_from_jsdisp(obj)->val;
// }
//
// /* ECMA-262 3rd Edition    15.6.4.2 */
// static HRESULT Bool_toString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     BOOL boolval;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = boolval_this(vthis, &boolval);
//     if(FAILED(hres))
//         return hres;
//
//     if(r) {
//         jsstr_t *val;
//
//         val = jsstr_alloc(boolval ? L"true" : L"false");
//         if(!val)
//             return E_OUTOFMEMORY;
//
//         *r = jsval_string(val);
//     }
//
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.6.4.3 */
// static HRESULT Bool_valueOf(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     BOOL boolval;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = boolval_this(vthis, &boolval);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_bool(boolval);
//     return S_OK;
// }
//
// static HRESULT Bool_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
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
//
// }
//
// static const builtin_prop_t Bool_props[] = {
//     {L"toString",            Bool_toString,             PROPF_METHOD},
//     {L"valueOf",             Bool_valueOf,              PROPF_METHOD}
// };
//
// static const builtin_info_t Bool_info = {
//     .class     = JSCLASS_BOOLEAN,
//     .call      = Bool_value,
//     .props_cnt = ARRAY_SIZE(Bool_props),
//     .props     = Bool_props,
// };
//
// static const builtin_info_t BoolInst_info = {
//     .class = JSCLASS_BOOLEAN,
//     .call  = Bool_value,
// };
//
// static HRESULT BoolConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     BOOL value = FALSE;
//     HRESULT hres;
//
//     if(argc) {
//         hres = to_boolean(argv[0], &value);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     switch(flags) {
//     case DISPATCH_CONSTRUCT: {
//         jsdisp_t *b;
//
//         if(!r)
//             return S_OK;
//
//         hres = create_bool(ctx, value, &b);
//         if(FAILED(hres))
//             return hres;
//
//         *r = jsval_obj(b);
//         return S_OK;
//     }
//
//     case INVOKE_FUNC:
//         if(r)
//             *r = jsval_bool(value);
//         return S_OK;
//
//     default:
//         FIXME("unimplemented flags %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static HRESULT alloc_bool(script_ctx_t *ctx, jsdisp_t *object_prototype, BoolInstance **ret)
// {
//     BoolInstance *b;
//     HRESULT hres;
//
//     b = calloc(1, sizeof(BoolInstance));
//     if(!b)
//         return E_OUTOFMEMORY;
//
//     if(object_prototype)
//         hres = init_dispex(&b->dispex, ctx, &Bool_info, object_prototype);
//     else
//         hres = init_dispex_from_constr(&b->dispex, ctx, &BoolInst_info, ctx->bool_constr);
//
//     if(FAILED(hres)) {
//         free(b);
//         return hres;
//     }
//
//     *ret = b;
//     return S_OK;
// }
//
// HRESULT create_bool_constr(script_ctx_t *ctx, jsdisp_t *object_prototype, jsdisp_t **ret)
// {
//     BoolInstance *b;
//     HRESULT hres;
//
//     hres = alloc_bool(ctx, object_prototype, &b);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_constructor(ctx, BoolConstr_value, L"Boolean", NULL,
//             PROPF_CONSTR|1, &b->dispex, ret);
//
//     jsdisp_release(&b->dispex);
//     return hres;
// }
//
// HRESULT create_bool(script_ctx_t *ctx, BOOL bval, jsdisp_t **ret)
// {
//     BoolInstance *b;
//     HRESULT hres;
//
//     hres = alloc_bool(ctx, NULL, &b);
//     if(FAILED(hres))
//         return hres;
//
//     b->val = bval;
//
//     *ret = &b->dispex;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
