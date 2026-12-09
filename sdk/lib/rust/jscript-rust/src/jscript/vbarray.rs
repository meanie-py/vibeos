// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::array::create_array;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_C3697B61BD76: [u16; 8] = [0x0056u16, 0x0042, 0x0041, 0x0072, 0x0072, 0x0061, 0x0079, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_4132CB22666B: [u16; 7] = [0x0075u16, 0x0062, 0x006F, 0x0075, 0x006E, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_6B9788ABFEB4: [u16; 11] = [
    0x0064u16, 0x0069, 0x006D, 0x0065, 0x006E, 0x0073, 0x0069, 0x006F, 0x006E, 0x0073,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_89C7831A841D: [u16; 7] = [0x006Cu16, 0x0062, 0x006F, 0x0075, 0x006E, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_93E639A5FFB3: [u16; 8] = [0x0074u16, 0x006F, 0x0041, 0x0072, 0x0072, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_C2R_WSTR_F11F53454A1D: [u16; 8] = [0x0067u16, 0x0065, 0x0074, 0x0049, 0x0074, 0x0065, 0x006D, 0x0000];

static mut VBArray_props: [builtin_prop_t; 5] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_6B9788ABFEB4.as_ptr() as *const WCHAR,
            invoke: Some(
                VBArray_dimensions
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
            name: RUSTCONV_C2R_WSTR_F11F53454A1D.as_ptr() as *const WCHAR,
            invoke: Some(
                VBArray_getItem
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_89C7831A841D.as_ptr() as *const WCHAR,
            invoke: Some(
                VBArray_lbound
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
            name: RUSTCONV_C2R_WSTR_93E639A5FFB3.as_ptr() as *const WCHAR,
            invoke: Some(
                VBArray_toArray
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
            name: RUSTCONV_C2R_WSTR_4132CB22666B.as_ptr() as *const WCHAR,
            invoke: Some(
                VBArray_ubound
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

static mut VBArray_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_VBARRAY,
        call: Some(
            VBArray_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 5]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const VBArray_props as *const builtin_prop_t,
        destructor: Some(VBArray_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
pub struct VBArrayInstance {
    pub dispex: jsdisp_t,
    pub safearray: *mut SAFEARRAY,
}

pub type PVBArrayInstance = *mut VBArrayInstance;
unsafe extern "C" fn vbarray_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut VBArrayInstance {
    (jsdisp as *mut u8).wrapping_sub(core::mem::offset_of!(VBArrayInstance, dispex)) as *mut VBArrayInstance
}
unsafe extern "C" fn vbarray_this(vthis: jsval_t) -> *mut VBArrayInstance {
    let jsdisp: *mut jsdisp_t = if is_object_instance(vthis) != 0 {
        to_jsdisp(get_object(vthis))
    } else {
        core::ptr::null_mut()
    };
    return if !jsdisp.is_null() && is_class(jsdisp, JSCLASS_VBARRAY) != 0 {
        vbarray_from_jsdisp(jsdisp)
    } else {
        core::ptr::null_mut()
    };
}
unsafe extern "C" fn VBArray_dimensions(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut vbarray: *mut VBArrayInstance = core::ptr::null_mut();

    vbarray = vbarray_this(vthis);
    if vbarray.is_null() {
        return JS_E_VBARRAY_EXPECTED;
    }

    if !r.is_null() {
        *r = jsval_number(SafeArrayGetDim((*vbarray).safearray) as f64);
    }
    return S_OK;
}
unsafe extern "C" fn VBArray_getItem(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let _ = flags;
    let mut vbarray: *mut VBArrayInstance;
    let mut i: ::core::ffi::c_uint;
    let mut indexes: *mut LONG;
    let mut out: VARIANT = core::mem::zeroed::<VARIANT>();
    let mut hres: HRESULT;

    vbarray = vbarray_this(vthis);
    if vbarray.is_null() {
        return JS_E_VBARRAY_EXPECTED;
    }

    if argc < SafeArrayGetDim((*vbarray).safearray) {
        return JS_E_SUBSCRIPT_OUT_OF_RANGE;
    }

    let _idx: usize = 0 as usize;
    indexes = malloc(
        (::core::mem::size_of::<LONG>() as usize).wrapping_mul(argc as usize),
    ) as *mut LONG;
    if indexes.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < argc {
        hres = to_long(ctx, *argv.add(i as usize), indexes.add(i as usize));
        if hres < 0 as HRESULT {
            free(indexes as *mut ::core::ffi::c_void);
            return hres;
        }
        i = i.wrapping_add(1);
    }

    hres = SafeArrayGetElement(
        (*vbarray).safearray,
        indexes,
        &raw mut out as *mut ::core::ffi::c_void,
    );
    free(indexes as *mut ::core::ffi::c_void);
    if hres == DISP_E_BADINDEX {
        return JS_E_SUBSCRIPT_OUT_OF_RANGE;
    } else if hres < 0 as HRESULT {
        return hres;
    }

    if !r.is_null() {
        hres = variant_to_jsval(ctx, &raw mut out, r);
        VariantClear(&raw mut out);
    }
    return hres;
}
unsafe extern "C" fn VBArray_lbound(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut vbarray: *mut VBArrayInstance;
    let mut dim: LONG = core::mem::zeroed();
    let mut hres: HRESULT;

    vbarray = vbarray_this(vthis);
    if vbarray.is_null() {
        return JS_E_VBARRAY_EXPECTED;
    }

    if argc != 0 {
        hres = to_long(ctx, *argv.offset(0 as isize), &raw mut dim);
        if hres < 0 {
            return hres;
        }
    } else {
        dim = 1;
    }

    hres = SafeArrayGetLBound((*vbarray).safearray, dim as UINT, &raw mut dim);
    if hres == DISP_E_BADINDEX {
        return JS_E_SUBSCRIPT_OUT_OF_RANGE;
    } else if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(dim as ::core::ffi::c_double);
    }
    return S_OK;
}
unsafe extern "C" fn VBArray_toArray(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut vbarray: *mut VBArrayInstance;
    let mut array: *mut jsdisp_t = core::ptr::null_mut();
    let mut val: jsval_t = core::mem::zeroed();
    let mut v: *mut VARIANT = core::ptr::null_mut();
    let mut i: LONG;
    let mut size: LONG = 1;
    let mut ubound: LONG = 0;
    let mut lbound: LONG = 0;
    let mut hres: HRESULT;

    vbarray = vbarray_this(vthis);
    if vbarray.is_null() {
        return JS_E_VBARRAY_EXPECTED;
    }

    i = 1;
    while i <= SafeArrayGetDim((*vbarray).safearray) as LONG {
        SafeArrayGetLBound((*vbarray).safearray, i as UINT, &raw mut lbound);
        SafeArrayGetUBound((*vbarray).safearray, i as UINT, &raw mut ubound);
        size *= ubound - lbound + 1;
        i += 1;
    }

    hres = SafeArrayAccessData(
        (*vbarray).safearray,
        &raw mut v as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    hres = create_array(ctx, 0 as DWORD, &raw mut array);
    if hres < 0 {
        SafeArrayUnaccessData((*vbarray).safearray);
        return hres;
    }

    i = 0;
    while i < size {
        hres = variant_to_jsval(ctx, v, &raw mut val);
        if hres >= 0 {
            hres = jsdisp_propput_idx(array, i as DWORD, val);
            jsval_release(val);
        }
        if hres < 0 {
            SafeArrayUnaccessData((*vbarray).safearray);
            jsdisp_release(array);
            return hres;
        }
        v = v.add(1);
        i += 1;
    }

    SafeArrayUnaccessData((*vbarray).safearray);

    if !r.is_null() {
        *r = jsval_obj(array);
    } else {
        jsdisp_release(array);
    }
    S_OK
}
unsafe extern "C" fn VBArray_ubound(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut vbarray: *mut VBArrayInstance;
    let mut dim: LONG = core::mem::zeroed();
    let mut hres: HRESULT;

    vbarray = vbarray_this(vthis);
    if vbarray.is_null() {
        return JS_E_VBARRAY_EXPECTED;
    }

    if argc != 0 {
        hres = to_long(ctx, *argv.offset(0 as isize), &raw mut dim);
        if hres < 0 {
            return hres;
        }
    } else {
        dim = 1;
    }

    hres = SafeArrayGetUBound((*vbarray).safearray, dim as UINT, &raw mut dim);
    if hres == DISP_E_BADINDEX {
        return JS_E_SUBSCRIPT_OUT_OF_RANGE;
    } else if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(dim as f64);
    }
    return S_OK;
}
unsafe extern "C" fn VBArray_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    WINE_FIXME!("\n");
    match flags as ::core::ffi::c_int {
        _ => {
            WINE_FIXME!("unimplemented flags %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}
unsafe extern "C" fn VBArray_destructor(dispex: *mut jsdisp_t) {
    let vbarray: *mut VBArrayInstance = vbarray_from_jsdisp(dispex);

    SafeArrayDestroy((*vbarray).safearray);
}
unsafe extern "C" fn alloc_vbarray(
    ctx: *mut script_ctx_t,
    object_prototype: *mut jsdisp_t,
    ret: *mut *mut VBArrayInstance,
) -> HRESULT {
    let mut vbarray: *mut VBArrayInstance = core::ptr::null_mut::<VBArrayInstance>();
    let mut hres: HRESULT;
    vbarray = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<VBArrayInstance>() as size_t) as _,
    ) as *mut VBArrayInstance;
    if vbarray.is_null() {
        return E_OUTOFMEMORY;
    }
    if !object_prototype.is_null() {
        hres = init_dispex(
            core::ptr::addr_of_mut!((*vbarray).dispex),
            ctx,
            core::ptr::addr_of!(VBArray_info),
            object_prototype,
        );
    } else {
        hres = init_dispex_from_constr(
            core::ptr::addr_of_mut!((*vbarray).dispex),
            ctx,
            core::ptr::addr_of!(VBArray_info),
            (*ctx).__bindgen_anon_1.__bindgen_anon_1.vbarray_constr,
        );
    }
    if hres < 0 {
        free(vbarray as *mut core::ffi::c_void);
        return hres;
    }
    *ret = vbarray;
    return S_OK;
}
unsafe extern "C" fn VBArrayConstr_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut vbarray: *mut VBArrayInstance = ::core::ptr::null_mut::<VBArrayInstance>();
    let mut hres: HRESULT = 0;

    match (flags as ::core::ffi::c_int) as u32 {
        DISPATCH_METHOD => {
            if argc < 1
                || is_variant(*argv.offset(0 as isize)) == 0
                || V_VT!(get_variant(*argv.offset(0 as isize)))
                    != (VT_ARRAY | VT_VARIANT)
            {
                return JS_E_VBARRAY_EXPECTED;
            }
            return if !r.is_null() {
                jsval_copy(*argv.offset(0 as isize), r)
            } else {
                S_OK
            };
        }
        DISPATCH_CONSTRUCT => {
            if argc < 1
                || is_variant(*argv.offset(0 as isize)) == 0
                || V_VT!(get_variant(*argv.offset(0 as isize)))
                    != (VT_ARRAY | VT_VARIANT)
            {
                return JS_E_VBARRAY_EXPECTED;
            }
            if r.is_null() {
                return S_OK;
            }
            hres = alloc_vbarray(ctx, ::core::ptr::null_mut::<jsdisp_t>(), &raw mut vbarray);
            if hres < 0 {
                return hres;
            }
            hres = SafeArrayCopy(
                V_ARRAY!(get_variant(*argv.offset(0 as isize))),
                &raw mut (*vbarray).safearray,
            );
            if hres < 0 {
                jsdisp_release(&raw mut (*vbarray).dispex);
                return hres;
            }
            *r = jsval_obj(&raw mut (*vbarray).dispex);
        }
        _ => {
            WINE_FIXME!("unimplemented flags: %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_vbarray_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut vbarray: *mut VBArrayInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_vbarray(ctx, object_prototype, &raw mut vbarray);
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_constructor(
        ctx,
        Some(VBArrayConstr_value),
        RUSTCONV_WSTR_C3697B61BD76.as_ptr(),
        core::ptr::null(),
        (PROPF_CONSTR | 1) as DWORD,
        &raw mut (*vbarray).dispex,
        ret,
    );

    jsdisp_release(&raw mut (*vbarray).dispex);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn create_vbarray(ctx: *mut script_ctx_t, sa: *mut SAFEARRAY, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut vbarray: *mut VBArrayInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_vbarray(ctx, core::ptr::null_mut(), &mut vbarray);
    if (hres) < 0 {
        return hres;
    }

    hres = SafeArrayCopy(sa, core::ptr::addr_of_mut!((*vbarray).safearray));
    if (hres) < 0 {
        jsdisp_release(core::ptr::addr_of_mut!((*vbarray).dispex));
        return hres;
    }

    *ret = core::ptr::addr_of_mut!((*vbarray).dispex);
    return S_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2010 Piotr Caban for CodeWeavers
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
// #include "jscript.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// typedef struct {
//     jsdisp_t dispex;
//
//     SAFEARRAY *safearray;
// } VBArrayInstance;
//
// static inline VBArrayInstance *vbarray_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, VBArrayInstance, dispex);
// }
//
// static inline VBArrayInstance *vbarray_this(jsval_t vthis)
// {
//     jsdisp_t *jsdisp = is_object_instance(vthis) ? to_jsdisp(get_object(vthis)) : NULL;
//     return (jsdisp && is_class(jsdisp, JSCLASS_VBARRAY)) ? vbarray_from_jsdisp(jsdisp) : NULL;
// }
//
// static HRESULT VBArray_dimensions(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     VBArrayInstance *vbarray;
//
//     TRACE("\n");
//
//     vbarray = vbarray_this(vthis);
//     if(!vbarray)
//         return JS_E_VBARRAY_EXPECTED;
//
//     if(r)
//         *r = jsval_number(SafeArrayGetDim(vbarray->safearray));
//     return S_OK;
// }
//
// static HRESULT VBArray_getItem(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     VBArrayInstance *vbarray;
//     unsigned i;
//     LONG *indexes;
//     VARIANT out;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     vbarray = vbarray_this(vthis);
//     if(!vbarray)
//         return JS_E_VBARRAY_EXPECTED;
//
//     if(argc < SafeArrayGetDim(vbarray->safearray))
//         return JS_E_SUBSCRIPT_OUT_OF_RANGE;
//
//     indexes = malloc(sizeof(indexes[0])*argc);
//     if(!indexes)
//         return E_OUTOFMEMORY;
//
//     for(i=0; i<argc; i++) {
//         hres = to_long(ctx, argv[i], indexes + i);
//         if(FAILED(hres)) {
//             free(indexes);
//             return hres;
//         }
//     }
//
//     hres = SafeArrayGetElement(vbarray->safearray, indexes, (void*)&out);
//     free(indexes);
//     if(hres == DISP_E_BADINDEX)
//         return JS_E_SUBSCRIPT_OUT_OF_RANGE;
//     else if(FAILED(hres))
//         return hres;
//
//     if(r) {
//         hres = variant_to_jsval(ctx, &out, r);
//         VariantClear(&out);
//     }
//     return hres;
// }
//
// static HRESULT VBArray_lbound(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     VBArrayInstance *vbarray;
//     LONG dim;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     vbarray = vbarray_this(vthis);
//     if(!vbarray)
//         return JS_E_VBARRAY_EXPECTED;
//
//     if(argc) {
//         hres = to_long(ctx, argv[0], &dim);
//         if(FAILED(hres))
//             return hres;
//     } else
//         dim = 1;
//
//     hres = SafeArrayGetLBound(vbarray->safearray, dim, &dim);
//     if(hres == DISP_E_BADINDEX)
//         return JS_E_SUBSCRIPT_OUT_OF_RANGE;
//     else if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(dim);
//     return S_OK;
// }
//
// static HRESULT VBArray_toArray(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     VBArrayInstance *vbarray;
//     jsdisp_t *array;
//     jsval_t val;
//     VARIANT *v;
//     LONG i, size = 1, ubound, lbound;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     vbarray = vbarray_this(vthis);
//     if(!vbarray)
//         return JS_E_VBARRAY_EXPECTED;
//
//     for(i=1; i<=SafeArrayGetDim(vbarray->safearray); i++) {
//         SafeArrayGetLBound(vbarray->safearray, i, &lbound);
//         SafeArrayGetUBound(vbarray->safearray, i, &ubound);
//         size *= ubound-lbound+1;
//     }
//
//     hres = SafeArrayAccessData(vbarray->safearray, (void**)&v);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_array(ctx, 0, &array);
//     if(FAILED(hres)) {
//         SafeArrayUnaccessData(vbarray->safearray);
//         return hres;
//     }
//
//     for(i=0; i<size; i++) {
//         hres = variant_to_jsval(ctx, v, &val);
//         if(SUCCEEDED(hres)) {
//             hres = jsdisp_propput_idx(array, i, val);
//             jsval_release(val);
//         }
//         if(FAILED(hres)) {
//             SafeArrayUnaccessData(vbarray->safearray);
//             jsdisp_release(array);
//             return hres;
//         }
//         v++;
//     }
//
//     SafeArrayUnaccessData(vbarray->safearray);
//
//     if(r)
//         *r = jsval_obj(array);
//     else
//         jsdisp_release(array);
//     return S_OK;
// }
//
// static HRESULT VBArray_ubound(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     VBArrayInstance *vbarray;
//     LONG dim;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     vbarray = vbarray_this(vthis);
//     if(!vbarray)
//         return JS_E_VBARRAY_EXPECTED;
//
//     if(argc) {
//         hres = to_long(ctx, argv[0], &dim);
//         if(FAILED(hres))
//             return hres;
//     } else
//         dim = 1;
//
//     hres = SafeArrayGetUBound(vbarray->safearray, dim, &dim);
//     if(hres == DISP_E_BADINDEX)
//         return JS_E_SUBSCRIPT_OUT_OF_RANGE;
//     else if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(dim);
//     return S_OK;
// }
//
// static HRESULT VBArray_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FIXME("\n");
//
//     switch(flags) {
//         default:
//             FIXME("unimplemented flags %x\n", flags);
//             return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static void VBArray_destructor(jsdisp_t *dispex)
// {
//     VBArrayInstance *vbarray = vbarray_from_jsdisp(dispex);
//
//     SafeArrayDestroy(vbarray->safearray);
// }
//
// static const builtin_prop_t VBArray_props[] = {
//     {L"dimensions",         VBArray_dimensions,         PROPF_METHOD},
//     {L"getItem",            VBArray_getItem,            PROPF_METHOD|1},
//     {L"lbound",             VBArray_lbound,             PROPF_METHOD},
//     {L"toArray",            VBArray_toArray,            PROPF_METHOD},
//     {L"ubound",             VBArray_ubound,             PROPF_METHOD}
// };
//
// static const builtin_info_t VBArray_info = {
//     .class      = JSCLASS_VBARRAY,
//     .call       = VBArray_value,
//     .props_cnt  = ARRAY_SIZE(VBArray_props),
//     .props      = VBArray_props,
//     .destructor = VBArray_destructor,
// };
//
// static HRESULT alloc_vbarray(script_ctx_t *ctx, jsdisp_t *object_prototype, VBArrayInstance **ret)
// {
//     VBArrayInstance *vbarray;
//     HRESULT hres;
//
//     vbarray = calloc(1, sizeof(VBArrayInstance));
//     if(!vbarray)
//         return E_OUTOFMEMORY;
//
//     if(object_prototype)
//         hres = init_dispex(&vbarray->dispex, ctx, &VBArray_info, object_prototype);
//     else
//         hres = init_dispex_from_constr(&vbarray->dispex, ctx, &VBArray_info, ctx->vbarray_constr);
//
//     if(FAILED(hres)) {
//         free(vbarray);
//         return hres;
//     }
//
//     *ret = vbarray;
//     return S_OK;
// }
//
// static HRESULT VBArrayConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     VBArrayInstance *vbarray;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     switch(flags) {
//     case DISPATCH_METHOD:
//         if(argc<1 || !is_variant(argv[0]) || V_VT(get_variant(argv[0])) != (VT_ARRAY|VT_VARIANT))
//             return JS_E_VBARRAY_EXPECTED;
//
//         return r ? jsval_copy(argv[0], r) : S_OK;
//
//     case DISPATCH_CONSTRUCT:
//         if(argc<1 || !is_variant(argv[0]) || V_VT(get_variant(argv[0])) != (VT_ARRAY|VT_VARIANT))
//             return JS_E_VBARRAY_EXPECTED;
//         if(!r)
//             return S_OK;
//
//         hres = alloc_vbarray(ctx, NULL, &vbarray);
//         if(FAILED(hres))
//             return hres;
//
//         hres = SafeArrayCopy(V_ARRAY(get_variant(argv[0])), &vbarray->safearray);
//         if(FAILED(hres)) {
//             jsdisp_release(&vbarray->dispex);
//             return hres;
//         }
//
//         *r = jsval_obj(&vbarray->dispex);
//         break;
//
//     default:
//         FIXME("unimplemented flags: %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// HRESULT create_vbarray_constr(script_ctx_t *ctx, jsdisp_t *object_prototype, jsdisp_t **ret)
// {
//     VBArrayInstance *vbarray;
//     HRESULT hres;
//
//     hres = alloc_vbarray(ctx, object_prototype, &vbarray);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_constructor(ctx, VBArrayConstr_value, L"VBArray", NULL, PROPF_CONSTR|1, &vbarray->dispex, ret);
//
//     jsdisp_release(&vbarray->dispex);
//     return hres;
// }
//
// HRESULT create_vbarray(script_ctx_t *ctx, SAFEARRAY *sa, jsdisp_t **ret)
// {
//     VBArrayInstance *vbarray;
//     HRESULT hres;
//
//     hres = alloc_vbarray(ctx, NULL, &vbarray);
//     if(FAILED(hres))
//         return hres;
//
//     hres = SafeArrayCopy(sa, &vbarray->safearray);
//     if(FAILED(hres)) {
//         jsdisp_release(&vbarray->dispex);
//         return hres;
//     }
//
//     *ret = &vbarray->dispex;
//     return S_OK;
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
