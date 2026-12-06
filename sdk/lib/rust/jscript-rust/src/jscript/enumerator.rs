// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_F64D80F1FF75: [u16; 11] = [
    0x0045u16, 0x006E, 0x0075, 0x006D, 0x0065, 0x0072, 0x0061, 0x0074, 0x006F, 0x0072,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_1CF4D583EF8D: [u16; 5] = [0x0069u16, 0x0074, 0x0065, 0x006D, 0x0000];
pub static RUSTCONV_C2R_WSTR_8BCAC53295EC: [u16; 6] = [0x0061u16, 0x0074, 0x0045, 0x006E, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_A53D37A4D573: [u16; 9] = [0x006Du16, 0x006F, 0x0076, 0x0065, 0x004E, 0x0065, 0x0078, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_C1399B903A53: [u16; 10] = [0x006Du16, 0x006F, 0x0076, 0x0065, 0x0046, 0x0069, 0x0072, 0x0073, 0x0074, 0x0000];

static mut Enumerator_props: [builtin_prop_t; 4] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_8BCAC53295EC.as_ptr() as *const WCHAR,
            invoke: Some(
                Enumerator_atEnd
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
            name: RUSTCONV_C2R_WSTR_1CF4D583EF8D.as_ptr() as *const WCHAR,
            invoke: Some(
                Enumerator_item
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
            name: RUSTCONV_C2R_WSTR_C1399B903A53.as_ptr() as *const WCHAR,
            invoke: Some(
                Enumerator_moveFirst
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
            name: RUSTCONV_C2R_WSTR_A53D37A4D573.as_ptr() as *const WCHAR,
            invoke: Some(
                Enumerator_moveNext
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

static mut Enumerator_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_ENUMERATOR,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 4]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Enumerator_props as *const builtin_prop_t,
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

static mut EnumeratorInst_info: builtin_info_t = unsafe {
    builtin_info_t {
        class: JSCLASS_ENUMERATOR,
        call: None,
        props_cnt: 0,
        props: ::core::ptr::null::<builtin_prop_t>(),
        destructor: Some(Enumerator_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
        gc_traverse: Some(
            Enumerator_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    }
};

static mut EnumeratorConstr_info: builtin_info_t = unsafe {
    builtin_info_t {
        class: JSCLASS_FUNCTION,
        call: Some(
            Function_value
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
pub struct EnumeratorInstance {
    pub dispex: jsdisp_t,
    pub enumvar: *mut IEnumVARIANT,
    pub item: jsval_t,
    pub atend: BOOL,
}
unsafe extern "C" fn enumerator_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut EnumeratorInstance {
    (jsdisp as *mut u8).sub(core::mem::offset_of!(EnumeratorInstance, dispex)) as *mut EnumeratorInstance
}
unsafe extern "C" fn enumerator_this(vthis: jsval_t) -> *mut EnumeratorInstance {
    let jsdisp: *mut jsdisp_t = if is_object_instance(vthis) != 0 {
        to_jsdisp(get_object(vthis))
    } else {
        core::ptr::null_mut()
    };
    if !jsdisp.is_null() && is_class(jsdisp, JSCLASS_ENUMERATOR) != 0 {
        enumerator_from_jsdisp(jsdisp)
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn enumvar_get_next_item(This: *mut EnumeratorInstance, ctx: *mut script_ctx_t) -> HRESULT {
    let mut hres: HRESULT;
    let mut nextitem: VARIANT = core::mem::zeroed();

    if (*This).atend != 0 {
        return S_OK;
    }

    /* don't leak previous value */
    jsval_release((*This).item);

    /* not at end ... get next item */
    VariantInit(&raw mut nextitem);
    hres = IEnumVARIANT_Next((*This).enumvar, 1, &raw mut nextitem, core::ptr::null_mut());
    if hres == S_OK {
        hres = variant_to_jsval(ctx, &raw mut nextitem, &raw mut (*This).item);
        VariantClear(&raw mut nextitem);
        if hres < 0 {
            WARN!(b"failed to convert jsval to variant!\n\0".as_ptr() as PCHAR);
            (*This).item = jsval_undefined();
            return hres;
        }
    } else {
        (*This).item = jsval_undefined();
        (*This).atend = (TRUE as i32);
    }

    S_OK
}
unsafe extern "C" fn Enumerator_destructor(dispex: *mut jsdisp_t) {
    let This: *mut EnumeratorInstance = enumerator_from_jsdisp(dispex);

    if !(*This).enumvar.is_null() {
        IEnumVARIANT_Release((*This).enumvar);
    }
    jsval_release((*This).item);
}
unsafe extern "C" fn Enumerator_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, dispex: *mut jsdisp_t) -> HRESULT {
    gc_process_linked_val(gc_ctx, op, dispex, core::ptr::addr_of_mut!((*enumerator_from_jsdisp(dispex)).item))
}
unsafe extern "C" fn Enumerator_atEnd(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let This: *mut EnumeratorInstance = enumerator_this(vthis);
    if This.is_null() {
        return JS_E_ENUMERATOR_EXPECTED;
    }
    if !r.is_null() {
        *r = jsval_bool((*This).atend);
    }
    return S_OK;
}
unsafe extern "C" fn Enumerator_item(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut This: *mut EnumeratorInstance;

    This = enumerator_this(vthis);
    if This.is_null() {
        return JS_E_ENUMERATOR_EXPECTED;
    }

    return if !r.is_null() { jsval_copy((*This).item, r) } else { S_OK };
}
unsafe extern "C" fn Enumerator_moveFirst(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut This: *mut EnumeratorInstance = core::ptr::null_mut();
    let mut hres: HRESULT = S_OK;

    This = enumerator_this(vthis);
    if This.is_null() {
        return JS_E_ENUMERATOR_EXPECTED;
    }

    if !(*This).enumvar.is_null() {
        hres = IEnumVARIANT_Reset((*This).enumvar);
        if hres < 0 {
            return hres;
        }

        (*This).atend = (FALSE as i32);
        hres = enumvar_get_next_item(This, ctx);
        if hres < 0 {
            return hres;
        }
    }

    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn Enumerator_moveNext(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut This: *mut EnumeratorInstance = core::ptr::null_mut();
    let mut hres: HRESULT = S_OK;

    This = enumerator_this(vthis);
    if This.is_null() {
        return JS_E_ENUMERATOR_EXPECTED;
    }

    if !(*This).enumvar.is_null() {
        hres = enumvar_get_next_item(This, ctx);
        if hres < 0 {
            return hres;
        }
    }

    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn alloc_enumerator(
    ctx: *mut script_ctx_t,
    object_prototype: *mut jsdisp_t,
    ret: *mut *mut EnumeratorInstance,
) -> HRESULT {
    let mut enumerator: *mut EnumeratorInstance = core::ptr::null_mut::<EnumeratorInstance>();
    let mut hres: HRESULT;
    enumerator = calloc((1 as size_t) as _, (core::mem::size_of::<EnumeratorInstance>() as size_t) as _) as *mut EnumeratorInstance;
    if enumerator.is_null() {
        return E_OUTOFMEMORY;
    }
    if !object_prototype.is_null() {
        hres = init_dispex(&raw mut (*enumerator).dispex, ctx, &raw const Enumerator_info, object_prototype);
    } else {
        hres = init_dispex_from_constr(&raw mut (*enumerator).dispex, ctx, &raw const EnumeratorInst_info, (*ctx).__bindgen_anon_1.__bindgen_anon_1.enumerator_constr);
    }
    if hres < 0 {
        free(enumerator as *mut ::core::ffi::c_void);
        return hres;
    }
    *ret = enumerator;
    return S_OK;
}
unsafe extern "C" fn create_enumerator(ctx: *mut script_ctx_t, argv: *mut jsval_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut enumerator: *mut EnumeratorInstance = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    let mut obj: *mut IDispatch;
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0,
        cNamedArgs: 0,
    };
    let mut enumvar: *mut IEnumVARIANT = core::ptr::null_mut();

    if !argv.is_null() {
        let mut varresult: VARIANT = core::mem::zeroed();

        if is_object_instance(*argv) == 0 {
            WINE_FIXME!("I don't know how to handle this type!\n");
            return E_NOTIMPL;
        }

        obj = get_object(*argv);

        VariantInit(&mut varresult);
        hres = IDispatch_Invoke(
            obj,
            DISPID_NEWENUM,
            &IID_NULL,
            LOCALE_NEUTRAL,
            (DISPATCH_METHOD as WORD) | (DISPATCH_PROPERTYGET as WORD),
            &mut dispparams,
            &mut varresult,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if hres < 0 {
            WARN!(b"Enumerator: no DISPID_NEWENUM.\n\0".as_ptr() as PCHAR);
            return JS_E_OBJECT_NOT_COLLECTION;
        }

        if (V_VT!(&mut varresult) == VT_DISPATCH) || (V_VT!(&mut varresult) == VT_UNKNOWN) {
            hres = IUnknown_QueryInterface(
                V_UNKNOWN!(&mut varresult),
                &IID_IEnumVARIANT,
                core::ptr::addr_of_mut!(enumvar) as *mut *mut core::ffi::c_void,
            );
        } else {
            WINE_FIXME!("Enumerator: NewEnum unexpected type of varresult (%d).\n", V_VT!(&mut varresult) as ::core::ffi::c_int);
            hres = JS_E_OBJECT_NOT_COLLECTION;
        }
        VariantClear(&mut varresult);
        if hres < 0 {
            return hres;
        }
    }

    hres = alloc_enumerator(ctx, core::ptr::null_mut(), &mut enumerator);
    if hres < 0 {
        if !enumvar.is_null() {
            IEnumVARIANT_Release(enumvar);
        }
        return hres;
    }

    (*enumerator).enumvar = enumvar;
    (*enumerator).atend = (enumvar.is_null()) as BOOL;
    hres = enumvar_get_next_item(enumerator, ctx);
    if hres < 0 {
        jsdisp_release(core::ptr::addr_of_mut!((*enumerator).dispex));
        return hres;
    }

    *ret = core::ptr::addr_of_mut!((*enumerator).dispex);
    return S_OK;
}
unsafe extern "C" fn EnumeratorConstr_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut hres: HRESULT;
    WINE_TRACE!("\n");
    match (flags as core::ffi::c_int) as u32 {
        DISPATCH_CONSTRUCT => {
            if argc > 1 {
                return JS_E_INVALIDARG;
            }
            hres = create_enumerator(
                ctx,
                if argc == 1 {
                    argv.offset(0 as isize) as *mut jsval_t
                } else {
                    core::ptr::null_mut()
                },
                &raw mut obj,
            );
            if hres < 0 {
                return hres;
            }
            if !r.is_null() {
                *r = jsval_obj(obj);
            } else {
                jsdisp_release(obj);
            }
        }
        _ => {
            WINE_FIXME!("unimplemented flags: %x\n", flags as core::ffi::c_int);
            return E_NOTIMPL;
        }
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_enumerator_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut enumerator: *mut EnumeratorInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_enumerator(ctx, object_prototype, &raw mut enumerator);
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_constructor(
        ctx,
        Some(EnumeratorConstr_value as unsafe extern "C" fn(*mut script_ctx_t, jsval_t, WORD, core::ffi::c_uint, *mut jsval_t, *mut jsval_t) -> HRESULT),
        RUSTCONV_WSTR_F64D80F1FF75.as_ptr(),
        &raw const EnumeratorConstr_info,
        (PROPF_CONSTR | 7) as DWORD,
        &raw mut (*enumerator).dispex,
        ret,
    );
    jsdisp_release(&raw mut (*enumerator).dispex);

    hres
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2019 Andreas Maier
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
//     /* IEnumVARIANT returned by _NewEnum */
//     IEnumVARIANT *enumvar;
//     /* current item */
//     jsval_t item;
//     BOOL atend;
// } EnumeratorInstance;
//
// static inline EnumeratorInstance *enumerator_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, EnumeratorInstance, dispex);
// }
//
// static inline EnumeratorInstance *enumerator_this(jsval_t vthis)
// {
//     jsdisp_t *jsdisp = is_object_instance(vthis) ? to_jsdisp(get_object(vthis)) : NULL;
//     return (jsdisp && is_class(jsdisp, JSCLASS_ENUMERATOR)) ? enumerator_from_jsdisp(jsdisp) : NULL;
// }
//
// static inline HRESULT enumvar_get_next_item(EnumeratorInstance *This, script_ctx_t *ctx)
// {
//     HRESULT hres;
//     VARIANT nextitem;
//
//     if (This->atend)
//         return S_OK;
//
//     /* don't leak previous value */
//     jsval_release(This->item);
//
//     /* not at end ... get next item */
//     VariantInit(&nextitem);
//     hres = IEnumVARIANT_Next(This->enumvar, 1, &nextitem, NULL);
//     if (hres == S_OK)
//     {
//         hres = variant_to_jsval(ctx, &nextitem, &This->item);
//         VariantClear(&nextitem);
//         if (FAILED(hres))
//         {
//             WARN("failed to convert jsval to variant!\n");
//             This->item = jsval_undefined();
//             return hres;
//         }
//     }
//     else
//     {
//         This->item = jsval_undefined();
//         This->atend = TRUE;
//     }
//
//     return S_OK;
// }
//
// static void Enumerator_destructor(jsdisp_t *dispex)
// {
//     EnumeratorInstance *This = enumerator_from_jsdisp(dispex);
//
//     TRACE("\n");
//
//     if(This->enumvar)
//         IEnumVARIANT_Release(This->enumvar);
//     jsval_release(This->item);
// }
//
// static HRESULT Enumerator_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *dispex)
// {
//     return gc_process_linked_val(gc_ctx, op, dispex, &enumerator_from_jsdisp(dispex)->item);
// }
//
// static HRESULT Enumerator_atEnd(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     EnumeratorInstance *This;
//
//     if (!(This = enumerator_this(vthis)))
//         return JS_E_ENUMERATOR_EXPECTED;
//
//     TRACE("%d\n", This->atend);
//
//     if (r)
//         *r = jsval_bool(This->atend);
//     return S_OK;
// }
//
// static HRESULT Enumerator_item(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     EnumeratorInstance *This;
//
//     TRACE("\n");
//
//     if (!(This = enumerator_this(vthis)))
//         return JS_E_ENUMERATOR_EXPECTED;
//
//     return r ? jsval_copy(This->item, r) : S_OK;
// }
//
// static HRESULT Enumerator_moveFirst(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     EnumeratorInstance *This;
//     HRESULT hres = S_OK;
//
//     TRACE("\n");
//
//     if (!(This = enumerator_this(vthis)))
//         return JS_E_ENUMERATOR_EXPECTED;
//
//     if (This->enumvar)
//     {
//         hres = IEnumVARIANT_Reset(This->enumvar);
//         if (FAILED(hres))
//             return hres;
//
//         This->atend = FALSE;
//         hres = enumvar_get_next_item(This, ctx);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     if (r)
//         *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT Enumerator_moveNext(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     EnumeratorInstance *This;
//     HRESULT hres = S_OK;
//
//     TRACE("\n");
//
//     if (!(This = enumerator_this(vthis)))
//         return JS_E_ENUMERATOR_EXPECTED;
//
//     if (This->enumvar)
//     {
//         hres = enumvar_get_next_item(This, ctx);
//         if (FAILED(hres))
//             return hres;
//     }
//
//     if (r)
//         *r = jsval_undefined();
//     return S_OK;
// }
//
// static const builtin_prop_t Enumerator_props[] = {
//     {L"atEnd",     Enumerator_atEnd,     PROPF_METHOD},
//     {L"item",      Enumerator_item,      PROPF_METHOD},
//     {L"moveFirst", Enumerator_moveFirst, PROPF_METHOD},
//     {L"moveNext",  Enumerator_moveNext,  PROPF_METHOD},
// };
//
// static const builtin_info_t Enumerator_info = {
//     .class     = JSCLASS_ENUMERATOR,
//     .props_cnt = ARRAY_SIZE(Enumerator_props),
//     .props     = Enumerator_props,
// };
//
// static const builtin_info_t EnumeratorInst_info = {
//     .class       = JSCLASS_ENUMERATOR,
//     .destructor  = Enumerator_destructor,
//     .gc_traverse = Enumerator_gc_traverse
// };
//
// static HRESULT alloc_enumerator(script_ctx_t *ctx, jsdisp_t *object_prototype, EnumeratorInstance **ret)
// {
//     EnumeratorInstance *enumerator;
//     HRESULT hres;
//
//     enumerator = calloc(1, sizeof(EnumeratorInstance));
//     if(!enumerator)
//         return E_OUTOFMEMORY;
//
//     if(object_prototype)
//         hres = init_dispex(&enumerator->dispex, ctx, &Enumerator_info, object_prototype);
//     else
//         hres = init_dispex_from_constr(&enumerator->dispex, ctx, &EnumeratorInst_info,
//                                        ctx->enumerator_constr);
//
//     if(FAILED(hres))
//     {
//         free(enumerator);
//         return hres;
//     }
//
//     *ret = enumerator;
//     return S_OK;
// }
//
// static HRESULT create_enumerator(script_ctx_t *ctx, jsval_t *argv, jsdisp_t **ret)
// {
//     EnumeratorInstance *enumerator;
//     HRESULT hres;
//     IDispatch *obj;
//     DISPPARAMS dispparams = {NULL, NULL, 0, 0};
//     IEnumVARIANT *enumvar = NULL;
//
//     if (argv)
//     {
//         VARIANT varresult;
//
//         if (!is_object_instance(*argv))
//         {
//             FIXME("I don't know how to handle this type!\n");
//             return E_NOTIMPL;
//         }
//
//         obj = get_object(*argv);
//
//         /* Try to get a IEnumVARIANT by _NewEnum */
//         VariantInit(&varresult);
//         hres = IDispatch_Invoke(obj, DISPID_NEWENUM, &IID_NULL, LOCALE_NEUTRAL,
//                 (DISPATCH_METHOD as WORD) | (DISPATCH_PROPERTYGET as WORD), &dispparams, &varresult, NULL, NULL);
//         if (FAILED(hres))
//         {
//             WARN("Enumerator: no DISPID_NEWENUM.\n");
//             return JS_E_OBJECT_NOT_COLLECTION;
//         }
//
//         if ((V_VT(&varresult) == VT_DISPATCH) || (V_VT(&varresult) == VT_UNKNOWN))
//         {
//             hres = IUnknown_QueryInterface(V_UNKNOWN(&varresult),
//                 &IID_IEnumVARIANT, (void**)&enumvar);
//         }
//         else
//         {
//             FIXME("Enumerator: NewEnum unexpected type of varresult (%d).\n", V_VT(&varresult));
//             hres = JS_E_OBJECT_NOT_COLLECTION;
//         }
//         VariantClear(&varresult);
//         if (FAILED(hres))
//             return hres;
//     }
//
//     hres = alloc_enumerator(ctx, NULL, &enumerator);
//     if (FAILED(hres))
//     {
//         if (enumvar)
//             IEnumVARIANT_Release(enumvar);
//         return hres;
//     }
//
//     enumerator->enumvar = enumvar;
//     enumerator->atend = !enumvar;
//     hres = enumvar_get_next_item(enumerator, ctx);
//     if (FAILED(hres))
//     {
//         jsdisp_release(&enumerator->dispex);
//         return hres;
//     }
//
//     *ret = &enumerator->dispex;
//     return S_OK;
// }
//
// static HRESULT EnumeratorConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *obj;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     switch(flags) {
//     case DISPATCH_CONSTRUCT: {
//         if (argc > 1)
//             return JS_E_INVALIDARG;
//
//         hres = create_enumerator(ctx, (argc == 1) ? &argv[0] : 0, &obj);
//         if(FAILED(hres))
//             return hres;
//
//         if(r) *r = jsval_obj(obj);
//         else  jsdisp_release(obj);
//         break;
//     }
//     default:
//         FIXME("unimplemented flags: %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static const builtin_info_t EnumeratorConstr_info = {
//     .class = JSCLASS_FUNCTION,
//     .call  = Function_value,
// };
//
// HRESULT create_enumerator_constr(script_ctx_t *ctx, jsdisp_t *object_prototype, jsdisp_t **ret)
// {
//     EnumeratorInstance *enumerator;
//     HRESULT hres;
//
//     hres = alloc_enumerator(ctx, object_prototype, &enumerator);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_constructor(ctx, EnumeratorConstr_value, L"Enumerator",
//             &EnumeratorConstr_info, PROPF_CONSTR|7, &enumerator->dispex, ret);
//     jsdisp_release(&enumerator->dispex);
//
//     return hres;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

// VARENUM values, typed VARTYPE (u16) as the Variant fields are. sdk/include/psdk/wtypes.idl:729-776.
// These shadow the prelude's `i32` clang-facts VT_* (a `match` on a u16 can only take u16 patterns).
#[allow(dead_code)] pub const VT_EMPTY: u16 = 0;
#[allow(dead_code)] pub const VT_NULL: u16 = 1;
#[allow(dead_code)] pub const VT_I2: u16 = 2;
#[allow(dead_code)] pub const VT_I4: u16 = 3;
#[allow(dead_code)] pub const VT_R4: u16 = 4;
#[allow(dead_code)] pub const VT_R8: u16 = 5;
#[allow(dead_code)] pub const VT_CY: u16 = 6;
#[allow(dead_code)] pub const VT_DATE: u16 = 7;
#[allow(dead_code)] pub const VT_BSTR: u16 = 8;
#[allow(dead_code)] pub const VT_DISPATCH: u16 = 9;
#[allow(dead_code)] pub const VT_BOOL: u16 = 11;
#[allow(dead_code)] pub const VT_VARIANT: u16 = 12;
#[allow(dead_code)] pub const VT_UNKNOWN: u16 = 13;
#[allow(dead_code)] pub const VT_I1: u16 = 16;
#[allow(dead_code)] pub const VT_UI1: u16 = 17;
#[allow(dead_code)] pub const VT_UI2: u16 = 18;
#[allow(dead_code)] pub const VT_UI4: u16 = 19;
#[allow(dead_code)] pub const VT_UI8: u16 = 21;
#[allow(dead_code)] pub const VT_INT: u16 = 22;
#[allow(dead_code)] pub const VT_ARRAY: u16 = 0x2000;
#[allow(dead_code)] pub const VT_BYREF: u16 = 0x4000;
