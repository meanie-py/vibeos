// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_2F8916E0AF2A: [u16; 15] = [
    0x0074u16, 0x006F, 0x004C, 0x006F, 0x0063, 0x0061, 0x006C, 0x0065, 0x0053, 0x0074,
    0x0072, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_32434DC5B0F7: [u16; 2] = [0x002Cu16, 0x0000];
pub static RUSTCONV_WSTR_44EB30BDA1AD: [u16; 7] = [0x006Cu16, 0x0065, 0x006E, 0x0067, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_973E795ED753: [u16; 6] = [0x0041u16, 0x0072, 0x0072, 0x0061, 0x0079, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_174BB3B4DD88: [u16; 8] = [0x0066u16, 0x006F, 0x0072, 0x0045, 0x0061, 0x0063, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_1DB921A47F60: [u16; 8] = [0x0069u16, 0x0073, 0x0041, 0x0072, 0x0072, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_C2R_WSTR_21CE9626BDD1: [u16; 5] = [0x0073u16, 0x006F, 0x0072, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_2F8916E0AF2A: [u16; 15] = [
    0x0074u16, 0x006F, 0x004C, 0x006F, 0x0063, 0x0061, 0x006C, 0x0065, 0x0053, 0x0074,
    0x0072, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_402BB6A73B83: [u16; 8] = [0x0072u16, 0x0065, 0x0076, 0x0065, 0x0072, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_44EB30BDA1AD: [u16; 7] = [0x006Cu16, 0x0065, 0x006E, 0x0067, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_4F7D76FE6152: [u16; 5] = [0x006Au16, 0x006F, 0x0069, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_6ABAB255E069: [u16; 5] = [0x0073u16, 0x006F, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_6DBD6CCF7018: [u16; 6] = [0x0073u16, 0x006C, 0x0069, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_73BCE7399733: [u16; 6] = [0x0073u16, 0x0068, 0x0069, 0x0066, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_7D189C20DD26: [u16; 7] = [0x0063u16, 0x006F, 0x006E, 0x0063, 0x0061, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_92DEC448D75A: [u16; 5] = [0x0070u16, 0x0075, 0x0073, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_967610027211: [u16; 12] = [
    0x006Cu16, 0x0061, 0x0073, 0x0074, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078, 0x004F,
    0x0066, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_9FE8E903C6F7: [u16; 7] = [0x0073u16, 0x0070, 0x006C, 0x0069, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_A22427978E14: [u16; 4] = [0x006Du16, 0x0061, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_A9F2F2CBC4F4: [u16; 8] = [0x0069u16, 0x006E, 0x0064, 0x0065, 0x0078, 0x004F, 0x0066, 0x0000];
pub static RUSTCONV_C2R_WSTR_B768C46076C9: [u16; 6] = [0x0065u16, 0x0076, 0x0065, 0x0072, 0x0079, 0x0000];
pub static RUSTCONV_C2R_WSTR_B83358909FAB: [u16; 8] = [0x0075u16, 0x006E, 0x0073, 0x0068, 0x0069, 0x0066, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_BA012CFE0219: [u16; 7] = [0x0072u16, 0x0065, 0x0064, 0x0075, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_BCB8EE7D852F: [u16; 4] = [0x0070u16, 0x006F, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_F4CC275C5AB3: [u16; 7] = [0x0066u16, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0000];

static mut Array_props: [builtin_prop_t; 21] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_7D189C20DD26.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_concat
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
            name: RUSTCONV_C2R_WSTR_B768C46076C9.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_every
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES5 | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_F4CC275C5AB3.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_filter
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES5 | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_174BB3B4DD88.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_forEach
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES5 | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_A9F2F2CBC4F4.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_indexOf
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES5 | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_4F7D76FE6152.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_join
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
            name: RUSTCONV_C2R_WSTR_967610027211.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_lastIndexOf
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES5 | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_44EB30BDA1AD.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                Array_get_length
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                Array_set_length
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_A22427978E14.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_map
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES5 | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_BCB8EE7D852F.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_pop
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
            name: RUSTCONV_C2R_WSTR_92DEC448D75A.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_push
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
            name: RUSTCONV_C2R_WSTR_BA012CFE0219.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_reduce
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES5 | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_402BB6A73B83.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_reverse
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
            name: RUSTCONV_C2R_WSTR_73BCE7399733.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_shift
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
            name: RUSTCONV_C2R_WSTR_6DBD6CCF7018.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_slice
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
            name: RUSTCONV_C2R_WSTR_6ABAB255E069.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_some
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES5 | (1 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_21CE9626BDD1.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_sort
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
            name: RUSTCONV_C2R_WSTR_9FE8E903C6F7.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_splice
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
            name: RUSTCONV_C2R_WSTR_2F8916E0AF2A.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_toLocaleString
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
            name: RUSTCONV_C2R_WSTR_BA604A4F9B54.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_toString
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
            name: RUSTCONV_C2R_WSTR_B83358909FAB.as_ptr() as *const WCHAR,
            invoke: Some(
                Array_unshift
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
    ]
};

static mut Array_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_ARRAY,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 21]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Array_props as *const builtin_prop_t,
        destructor: None,
        addref: None,
        release: None,
        on_put: Some(Array_on_put as unsafe extern "C" fn(*mut jsdisp_t, *const WCHAR) -> ()),
        lookup_prop: None,
        next_prop: None,
        prop_get: None,
        prop_put: None,
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: None,
    };

static mut ArrayInst_props: [builtin_prop_t; 1] = unsafe {
    [builtin_prop_t {
        name: RUSTCONV_C2R_WSTR_44EB30BDA1AD.as_ptr() as *const WCHAR,
        invoke: None,
        flags: 0 as DWORD,
        getter: Some(
            Array_get_length
                as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, *mut jsval_t) -> HRESULT,
        ),
        setter: Some(
            Array_set_length
                as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
        ),
    }]
};

static mut ArrayInst_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_ARRAY,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 1]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const ArrayInst_props as *const builtin_prop_t,
        destructor: None,
        addref: None,
        release: None,
        on_put: Some(Array_on_put as unsafe extern "C" fn(*mut jsdisp_t, *const WCHAR) -> ()),
        lookup_prop: None,
        next_prop: None,
        prop_get: None,
        prop_put: None,
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: None,
    };

static mut ArrayConstr_props: [builtin_prop_t; 1] = unsafe {
    [builtin_prop_t {
        name: RUSTCONV_C2R_WSTR_1DB921A47F60.as_ptr() as *const WCHAR,
        invoke: Some(
            ArrayConstr_isArray
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        flags: (PROPF_ES5 | PROPF_METHOD | (1 as ::core::ffi::c_int) as u32) as DWORD,
        getter: None,
        setter: None,
    }]
};

static mut ArrayConstr_info: builtin_info_t = builtin_info_t {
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
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 1]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const ArrayConstr_props as *const builtin_prop_t,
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
pub struct ArrayInstance {
    pub dispex: jsdisp_t,
    pub length: DWORD,
}

pub type PArrayInstance = *mut ArrayInstance;
unsafe extern "C" fn array_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut ArrayInstance {
    CONTAINING_RECORD!(jsdisp, ArrayInstance, dispex)
}
unsafe extern "C" fn array_this(vthis: jsval_t) -> *mut ArrayInstance {
    let jsdisp: *mut jsdisp_t = if is_object_instance(vthis) != 0 {
        to_jsdisp(get_object(vthis))
    } else {
        core::ptr::null_mut::<jsdisp_t>()
    };
    return if !jsdisp.is_null() && is_class(jsdisp, JSCLASS_ARRAY) != 0 {
        array_from_jsdisp(jsdisp)
    } else {
        core::ptr::null_mut::<ArrayInstance>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn array_get_length(array: *mut jsdisp_t) -> ::core::ffi::c_uint {
    assert!(is_class(array, JSCLASS_ARRAY) != 0);
    (*array_from_jsdisp(array)).length
}
unsafe extern "C" fn get_length(ctx: *mut script_ctx_t, vthis: jsval_t, jsthis: *mut *mut jsdisp_t, ret: *mut UINT32) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut val: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = to_object(ctx, vthis, &raw mut disp);
    if hres < 0 {
        return hres;
    }

    jsdisp = iface_to_jsdisp(disp);
    IDispatch_Release(disp);
    if jsdisp.is_null() {
        return JS_E_JSCRIPT_EXPECTED;
    }
    *jsthis = jsdisp;

    if is_class(jsdisp, JSCLASS_ARRAY) != 0 {
        *ret = (*array_from_jsdisp(jsdisp)).length;
        return S_OK;
    }

    hres = jsdisp_propget_name(jsdisp, RUSTCONV_WSTR_44EB30BDA1AD.as_ptr(), &raw mut val);
    if hres >= 0 {
        hres = to_uint32(ctx, val, ret);
        jsval_release(val);
        if hres >= 0 {
            return hres;
        }
    }

    jsdisp_release(jsdisp);
    hres
}
unsafe extern "C" fn set_length(obj: *mut jsdisp_t, length: DWORD) -> HRESULT {
    if is_class(obj, JSCLASS_ARRAY) != 0 {
        (*array_from_jsdisp(obj)).length = length;
        return S_OK;
    }

    jsdisp_propput_name(obj, RUSTCONV_WSTR_44EB30BDA1AD.as_ptr(), jsval_number(length as f64))
}
#[no_mangle]
pub unsafe extern "C" fn idx_to_str(mut idx: DWORD, mut ptr: *mut WCHAR) -> *mut WCHAR {
    if idx == 0 {
        *ptr = '0' as WCHAR;
        return ptr;
    }
    while idx != 0 {
        let fresh = ptr;
        ptr = ptr.offset(-1);
        *fresh = (('0' as DWORD) + (idx % 10)) as WCHAR;
        idx /= 10;
    }
    ptr.offset(1 as isize)
}
unsafe extern "C" fn Array_get_length(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    *r = jsval_number((*array_from_jsdisp(jsthis)).length as core::ffi::c_double);
    return S_OK;
}
unsafe extern "C" fn Array_set_length(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, value: jsval_t) -> HRESULT {
    let This: *mut ArrayInstance = array_from_jsdisp(jsthis);
    let mut len: DOUBLE = -(1 as DOUBLE);
    let mut i: DWORD = 0;
    let mut hres: HRESULT = 0;

    hres = to_number(ctx, value, &mut len);
    if hres < 0 as HRESULT {
        return hres;
    }

    len = floor(len);
    if len != (len as DWORD) as DOUBLE {
        return JS_E_INVALID_LENGTH as HRESULT;
    }

    i = len as DWORD;
    while i < (*This).length {
        hres = jsdisp_delete_idx(core::ptr::addr_of_mut!((*This).dispex), i);
        if hres < 0 as HRESULT {
            return hres;
        }
        i = i.wrapping_add(1);
    }

    (*This).length = len as DWORD;
    return S_OK as HRESULT;
}
unsafe extern "C" fn concat_array(array: *mut jsdisp_t, obj: *mut ArrayInstance, len: *mut DWORD) -> HRESULT {
    let mut val: jsval_t = core::mem::zeroed();
    let mut i: DWORD = 0;
    let mut hres: HRESULT;
    while i < (*obj).length {
        hres = jsdisp_get_idx(core::ptr::addr_of_mut!((*obj).dispex), i, core::ptr::addr_of_mut!(val));
        if hres == DISP_E_UNKNOWNNAME {
            i = i.wrapping_add(1);
            continue;
        }
        if hres < 0 {
            return hres;
        }

        hres = jsdisp_propput_idx(array, (*len).wrapping_add(i), val);
        jsval_release(val);
        if hres < 0 {
            return hres;
        }
        i = i.wrapping_add(1);
    }

    *len = (*len).wrapping_add((*obj).length);
    S_OK
}
unsafe extern "C" fn concat_obj(array: *mut jsdisp_t, obj: *mut IDispatch, len: *mut DWORD) -> HRESULT {
    let mut jsobj: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    jsobj = iface_to_jsdisp(obj);
    if !jsobj.is_null() {
        if is_class(jsobj, JSCLASS_ARRAY) != 0 {
            hres = concat_array(array, array_from_jsdisp(jsobj), len);
            jsdisp_release(jsobj);
            return hres;
        }
        jsdisp_release(jsobj);
    }
    let fresh = *len;
    *len = (*len).wrapping_add(1);
    jsdisp_propput_idx(array, fresh, jsval_disp(obj))
}
unsafe extern "C" fn Array_concat(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut IDispatch = core::ptr::null_mut();
    let mut ret: *mut jsdisp_t = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut hres: HRESULT;

    hres = to_object(ctx, vthis, core::ptr::addr_of_mut!(jsthis));
    if hres < 0 {
        return hres;
    }

    'done: {
        hres = create_array(ctx, 0, core::ptr::addr_of_mut!(ret));
        if hres < 0 {
            break 'done;
        }

        hres = concat_obj(ret, jsthis, core::ptr::addr_of_mut!(len));
        if hres >= 0 {
            let mut i: DWORD;
            i = 0;
            while i < argc as DWORD {
                if is_object_instance(*argv.offset(i as isize)) != 0 {
                    hres = concat_obj(
                        ret,
                        get_object(*argv.offset(i as isize)),
                        core::ptr::addr_of_mut!(len),
                    );
                } else {
                    let fresh26 = len;
                    len = len.wrapping_add(1);
                    hres = jsdisp_propput_idx(ret, fresh26, *argv.offset(i as isize));
                }
                if hres < 0 {
                    break;
                }
                i = i.wrapping_add(1);
            }
        }

        if hres < 0 {
            break 'done;
        }

        if !r.is_null() {
            *r = jsval_obj(ret);
        } else {
            jsdisp_release(ret);
        }
    }

    IDispatch_Release(jsthis);
    return S_OK;
}
unsafe extern "C" fn array_join(
    ctx: *mut script_ctx_t,
    array: *mut jsdisp_t,
    length: DWORD,
    sep: *const WCHAR,
    seplen: core::ffi::c_uint,
    to_string: Option<unsafe extern "C" fn(*mut script_ctx_t, jsval_t, *mut *mut jsstr_t) -> HRESULT>,
    r: *mut jsval_t,
) -> HRESULT {
    let mut str_tab: *mut *mut jsstr_t;
    let mut ret: *mut jsstr_t = core::ptr::null_mut();
    let mut val: jsval_t = core::mem::zeroed();
    let mut i: DWORD;
    let mut hres: HRESULT = E_FAIL;

    if length == 0 {
        if !r.is_null() {
            *r = jsval_string(jsstr_empty());
        }
        return S_OK;
    }

    str_tab = calloc((length as usize) as _, (core::mem::size_of::<*mut jsstr_t>()) as _) as *mut *mut jsstr_t;
    if str_tab.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < length {
        hres = jsdisp_get_idx(array, i, &raw mut val);
        if hres == DISP_E_UNKNOWNNAME {
            hres = S_OK;
        } else {
            if hres < 0 {
                break;
            }
            if is_undefined(val) == 0 && is_null(val) == 0 {
                hres = to_string.unwrap_unchecked()(
                    ctx,
                    val,
                    str_tab.add(i as usize),
                );
                jsval_release(val);
                if hres < 0 {
                    break;
                }
            }
        }
        i = i.wrapping_add(1);
    }

    if hres >= 0 {
        let mut len: DWORD = 0;

        if !(*str_tab.add(0 as usize)).is_null() {
            len = jsstr_length(*str_tab.add(0 as usize)) as DWORD;
        }
        i = 1;
        while i < length {
            len = len.wrapping_add(seplen as DWORD);
            if !(*str_tab.add(i as usize)).is_null() {
                len = len.wrapping_add(jsstr_length(*str_tab.add(i as usize)) as DWORD);
            }
            if len > JSSTR_MAX_LENGTH {
                hres = E_OUTOFMEMORY;
                break;
            }
            i = i.wrapping_add(1);
        }

        if hres >= 0 {
            let mut ptr: *mut WCHAR = core::ptr::null_mut();

            ret = jsstr_alloc_buf(len as core::ffi::c_uint, &raw mut ptr);
            if !ret.is_null() {
                if !(*str_tab.add(0 as usize)).is_null() {
                    ptr = ptr.offset(jsstr_flush(
                        *str_tab.add(0 as usize),
                        ptr,
                    ) as isize);
                }

                i = 1;
                while i < length {
                    if seplen != 0 {
                        memcpy(
                            ptr as *mut core::ffi::c_void,
                            sep as *const core::ffi::c_void,
                            (seplen as usize) * core::mem::size_of::<WCHAR>(),
                        );
                        ptr = ptr.offset(seplen as isize);
                    }

                    if !(*str_tab.add(i as usize)).is_null() {
                        ptr = ptr.offset(jsstr_flush(*str_tab.add(i as usize), ptr) as isize);
                    }
                    i = i.wrapping_add(1);
                }
            } else {
                hres = E_OUTOFMEMORY;
            }
        }
    }

    i = 0;
    while i < length {
        if !(*str_tab.add(i as usize)).is_null() {
            jsstr_release(*str_tab.add(i as usize));
        }
        i = i.wrapping_add(1);
    }
    free(str_tab as *mut core::ffi::c_void);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_string(ret);
    } else {
        jsstr_release(ret);
    }
    return S_OK;
}

unsafe extern "C" fn Array_join(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut length: UINT32 = 0;
    let mut hres: HRESULT;

    hres = get_length(ctx, vthis, &raw mut jsthis, &raw mut length);
    if hres < 0 {
        return hres;
    }

    if argc != 0 {
        let mut sep: *const WCHAR = core::ptr::null::<WCHAR>();
        let mut sep_str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();

        hres = to_flat_string(
            ctx,
            *argv.offset(0 as isize),
            &raw mut sep_str,
            &raw mut sep,
        );
        if !(hres < 0) {
            hres = array_join(
                ctx,
                jsthis,
                length as DWORD,
                sep,
                jsstr_length(sep_str),
                Some(
                    to_string
                        as unsafe extern "C" fn(
                            *mut script_ctx_t,
                            jsval_t,
                            *mut *mut jsstr_t,
                        ) -> HRESULT,
                ),
                r,
            );

            jsstr_release(sep_str);
        }
    } else {
        hres = array_join(
            ctx,
            jsthis,
            length as DWORD,
            RUSTCONV_WSTR_32434DC5B0F7.as_ptr(),
            1,
            Some(
                to_string
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        *mut *mut jsstr_t,
                    ) -> HRESULT,
            ),
            r,
        );
    }

    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_pop(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut val: jsval_t = core::mem::zeroed();
    let mut length: UINT32 = 0;
    let mut hres: HRESULT;

    hres = get_length(ctx, vthis, &raw mut jsthis, &raw mut length);
    if hres < 0 {
        return hres;
    }

    'done: {
        if length == 0 {
            hres = set_length(jsthis, 0);
            if hres < 0 {
                break 'done;
            }

            if !r.is_null() {
                *r = jsval_undefined();
            }
            break 'done;
        }

        length = length.wrapping_sub(1);
        hres = jsdisp_get_idx(jsthis, length, &raw mut val);
        if hres >= 0 {
            hres = jsdisp_delete_idx(jsthis, length);
        } else if hres == DISP_E_UNKNOWNNAME {
            val = jsval_undefined();
            hres = S_OK;
        } else {
            break 'done;
        }

        if hres >= 0 {
            hres = set_length(jsthis, length);
        }

        if hres < 0 {
            jsval_release(val);
            break 'done;
        }

        if !r.is_null() {
            *r = val;
        } else {
            jsval_release(val);
        }
    }
    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_push(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut i: u32;
    let mut hres: HRESULT;

    hres = get_length(ctx, vthis, core::ptr::addr_of_mut!(jsthis), core::ptr::addr_of_mut!(length));
    if hres < 0 {
        return hres;
    }

    'done: {
        i = 0;
        while i < argc {
            hres = jsdisp_propput_idx(jsthis, length.wrapping_add(i) as DWORD, *argv.add(i as usize));
            if hres < 0 {
                break 'done;
            }
            i = i.wrapping_add(1);
        }

        hres = set_length(jsthis, length.wrapping_add(argc) as DWORD);
        if hres < 0 {
            break 'done;
        }

        if !r.is_null() {
            *r = jsval_number(length.wrapping_add(argc) as DOUBLE);
        }
    }

    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_reverse(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut k: UINT32 = 0;
    let mut l: UINT32 = 0;
    let mut v1: jsval_t = core::mem::zeroed::<jsval_t>();
    let mut v2: jsval_t = core::mem::zeroed::<jsval_t>();
    let mut hres1: HRESULT = 0;
    let mut hres2: HRESULT = 0;

    hres1 = get_length(ctx, vthis, &mut jsthis, &mut length);
    if hres1 < 0 as HRESULT {
        return hres1;
    }

    'done: {
        k = 0 as UINT32;
        while k < length.wrapping_div(2 as UINT32) {
            l = length.wrapping_sub(k).wrapping_sub(1 as UINT32);

            hres1 = jsdisp_get_idx(jsthis, k as DWORD, &mut v1);
            if hres1 < 0 as HRESULT && hres1 != DISP_E_UNKNOWNNAME as HRESULT {
                break 'done;
            }

            hres2 = jsdisp_get_idx(jsthis, l as DWORD, &mut v2);
            if hres2 < 0 as HRESULT && hres2 != DISP_E_UNKNOWNNAME as HRESULT {
                jsval_release(v1);
                hres1 = hres2;
                break 'done;
            }

            if hres1 == DISP_E_UNKNOWNNAME as HRESULT {
                hres1 = jsdisp_delete_idx(jsthis, l as DWORD);
            } else {
                hres1 = jsdisp_propput_idx(jsthis, l as DWORD, v1);
            }

            if hres1 < 0 as HRESULT {
                jsval_release(v1);
                jsval_release(v2);
                break 'done;
            }

            if hres2 == DISP_E_UNKNOWNNAME as HRESULT {
                hres2 = jsdisp_delete_idx(jsthis, k as DWORD);
            } else {
                hres2 = jsdisp_propput_idx(jsthis, k as DWORD, v2);
            }

            if hres2 < 0 as HRESULT {
                jsval_release(v2);
                hres1 = hres2;
                break 'done;
            }

            k = k.wrapping_add(1);
        }

        if !r.is_null() {
            *r = jsval_obj(jsdisp_addref(jsthis));
        }
    }

    jsdisp_release(jsthis);
    hres1
}
unsafe extern "C" fn Array_shift(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut i: UINT32 = 0;
    let mut v: jsval_t = core::mem::zeroed();
    let mut ret: jsval_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = get_length(ctx, vthis, &raw mut jsthis, &raw mut length);
    if hres < 0 {
        return hres;
    }

    'done: {
        if length == 0 {
            hres = set_length(jsthis, 0 as DWORD);
            if hres < 0 {
                break 'done;
            }
            if !r.is_null() {
                *r = jsval_undefined();
            }
            break 'done;
        }

        hres = jsdisp_get_idx(jsthis, 0 as DWORD, &raw mut ret);
        if hres == DISP_E_UNKNOWNNAME {
            ret = jsval_undefined();
            hres = S_OK;
        }

        i = 1;
        while hres >= 0 && i < length {
            hres = jsdisp_get_idx(jsthis, i as DWORD, &raw mut v);
            if hres == DISP_E_UNKNOWNNAME {
                hres = jsdisp_delete_idx(jsthis, i.wrapping_sub(1) as DWORD);
            } else if hres >= 0 {
                hres = jsdisp_propput_idx(jsthis, i.wrapping_sub(1) as DWORD, v);
                jsval_release(v);
            }
            i = i.wrapping_add(1);
        }

        if hres >= 0 {
            hres = jsdisp_delete_idx(jsthis, length.wrapping_sub(1) as DWORD);
            if hres >= 0 {
                hres = set_length(jsthis, length.wrapping_sub(1) as DWORD);
            }
        }

        if hres < 0 {
            break 'done;
        }

        if !r.is_null() {
            *r = ret;
        } else {
            jsval_release(ret);
        }
    }

    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_slice(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut arr: *mut jsdisp_t = core::ptr::null_mut();
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut range: DOUBLE = 0.0;
    let mut length: UINT32 = 0;
    let mut start: UINT32 = 0;
    let mut end: UINT32 = 0;
    let mut idx: UINT32 = 0;
    let mut hres: HRESULT = 0;
    let _ = flags;

    'done: {
        hres = get_length(ctx, vthis, &raw mut jsthis, &raw mut length);
        if hres < 0 {
            return hres;
        }

        if argc != 0 {
            hres = to_number(ctx, *argv.offset(0 as isize), &raw mut range);
            if hres < 0 {
                break 'done;
            }

            range = floor(range);
            if -range > length as DOUBLE || isnan!(range) != 0 {
                start = 0;
            } else if range < 0 as DOUBLE {
                start = (range + length as DOUBLE) as UINT32;
            } else if range <= length as DOUBLE {
                start = range as UINT32;
            } else {
                start = length;
            }
        } else {
            start = 0;
        }

        if argc > 1 {
            hres = to_number(ctx, *argv.offset(1 as isize), &raw mut range);
            if hres < 0 {
                break 'done;
            }

            range = floor(range);
            if -range > length as DOUBLE {
                end = 0;
            } else if range < 0 as DOUBLE {
                end = (range + length as DOUBLE) as UINT32;
            } else if range <= length as DOUBLE {
                end = range as UINT32;
            } else {
                end = length;
            }
        } else {
            end = length;
        }

        hres = create_array(
            ctx,
            (if end > start { end.wrapping_sub(start) } else { 0 }) as DWORD,
            &raw mut arr,
        );
        if hres < 0 {
            break 'done;
        }

        idx = start;
        while idx < end {
            let mut v: jsval_t = core::mem::zeroed();
            'body: {
                hres = jsdisp_get_idx(jsthis, idx, &raw mut v);
                if hres == DISP_E_UNKNOWNNAME {
                    break 'body;
                }

                if hres >= 0 {
                    hres = jsdisp_propput_idx(arr, idx.wrapping_sub(start), v);
                    jsval_release(v);
                }

                if hres < 0 {
                    jsdisp_release(arr);
                    break 'done;
                }
            }
            idx = idx.wrapping_add(1);
        }

        if !r.is_null() {
            *r = jsval_obj(arr);
        } else {
            jsdisp_release(arr);
        }
        hres = S_OK;
    }

    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn sort_cmp(ctx: *mut script_ctx_t, cmp_func: *mut jsdisp_t, v1: jsval_t, v2: jsval_t, cmp: *mut INT) -> HRESULT {
    let mut hres: HRESULT;
    if !cmp_func.is_null() {
        let mut args: [jsval_t; 2] = [v1, v2];
        let mut res: jsval_t = core::mem::zeroed();
        let mut n: f64 = core::mem::zeroed();

        hres = jsdisp_call_value(cmp_func, jsval_undefined(), DISPATCH_METHOD as WORD, 2 as ::core::ffi::c_uint, args.as_mut_ptr(), &mut res);
        if hres < 0 {
            return hres;
        }

        hres = to_number(ctx, res, &mut n);
        jsval_release(res);
        if hres < 0 {
            return hres;
        }

        if n == (0 as f64) {
            *cmp = 0 as INT;
        }
        *cmp = (if n > 0.0 { 1 as INT } else { -(1 as INT) }) as INT;
    } else if is_undefined(v1) != 0 {
        *cmp = (if is_undefined(v2) != 0 { 0 as INT } else { 1 as INT }) as INT;
    } else if is_undefined(v2) != 0 {
        *cmp = -(1 as INT);
    } else if is_number(v1) != 0 && is_number(v2) != 0 {
        let mut d: f64 = get_number(v1) - get_number(v2);
        if d > 0.0 {
            *cmp = 1 as INT;
        } else {
            *cmp = (if d < -0.0 { -(1 as INT) } else { 0 as INT }) as INT;
        }
    } else {
        let mut x: *mut jsstr_t = core::ptr::null_mut();
        let mut y: *mut jsstr_t = core::ptr::null_mut();

        hres = to_string(ctx, v1, &mut x);
        if hres < 0 {
            return hres;
        }

        hres = to_string(ctx, v2, &mut y);
        if hres >= 0 {
            *cmp = jsstr_cmp(x, y) as INT;
            jsstr_release(y);
        }
        jsstr_release(x);
        if hres < 0 {
            return hres;
        }
    }

    return S_OK;
}
unsafe extern "C" fn Array_sort(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut cmp_func: *mut jsdisp_t = core::ptr::null_mut();
    let mut vtab: *mut jsval_t = core::ptr::null_mut();
    let mut sorttab: *mut *mut jsval_t = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut i: DWORD = 0;
    let mut hres: HRESULT = S_OK;

    'done: {
        hres = get_length(ctx, vthis, &mut jsthis, &mut length);
        if hres < 0 {
            return hres;
        }

        if argc >= 1 {
            if is_object_instance(*argv.offset(0 as isize)) != 0 {
                if argc > 1 && (*ctx).version < SCRIPTLANGUAGEVERSION_ES5 {
                    WARN!("invalid arg_cnt %d\n", argc);
                    hres = JS_E_JSCRIPT_EXPECTED;
                    break 'done;
                }
                cmp_func = iface_to_jsdisp(get_object(*argv.offset(0 as isize)));
                if cmp_func.is_null() || is_class(cmp_func, JSCLASS_FUNCTION) == 0 {
                    WARN!("cmp_func is not a function\n");
                    if !cmp_func.is_null() {
                        jsdisp_release(cmp_func);
                    }
                    hres = JS_E_JSCRIPT_EXPECTED;
                    break 'done;
                }
            } else if (if (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 {
                is_undefined(*argv.offset(0 as isize)) == 0
            } else {
                is_null(*argv.offset(0 as isize)) == 0
                    || is_null_disp(*argv.offset(0 as isize)) != 0
            }) {
                WARN!("invalid arg %s\n", debugstr_jsval(*argv.offset(0 as isize)));
                hres = JS_E_JSCRIPT_EXPECTED;
                break 'done;
            }
        }

        if length == 0 {
            if !cmp_func.is_null() {
                jsdisp_release(cmp_func);
            }
            if !r.is_null() {
                *r = jsval_obj(jsdisp_addref(jsthis));
            }
            break 'done;
        }

        vtab = calloc((length as size_t) as _, (core::mem::size_of::<jsval_t>() as size_t) as _) as *mut jsval_t;
        if !vtab.is_null() {
            i = 0;
            while i < length {
                hres = jsdisp_get_idx(jsthis, i, vtab.offset(i as isize));
                if hres == DISP_E_UNKNOWNNAME {
                    *vtab.offset(i as isize) = jsval_undefined();
                    hres = S_OK;
                } else if hres < 0 {
                    WARN!("Could not get elem %ld: %08lx\n", i, hres);
                    break;
                }
                i += 1;
            }
        } else {
            hres = E_OUTOFMEMORY;
        }

        if hres >= 0 {
            sorttab = malloc(
                (length as size_t)
                    .wrapping_mul(2 as size_t)
                    .wrapping_mul(core::mem::size_of::<*mut jsval_t>() as size_t),
            ) as *mut *mut jsval_t;
            if sorttab.is_null() {
                hres = E_OUTOFMEMORY;
            }
        }

        /* merge-sort */
        if hres >= 0 {
            let mut tmpv: *mut jsval_t = core::ptr::null_mut();
            let mut tmpbuf: *mut *mut jsval_t = core::ptr::null_mut();
            let mut cmp: INT = 0;

            tmpbuf = sorttab.offset(length as isize);
            i = 0;
            while i < length {
                *sorttab.offset(i as isize) = vtab.offset(i as isize);
                i += 1;
            }

            i = 0;
            while i < length / 2 {
                hres = sort_cmp(
                    ctx,
                    cmp_func,
                    **sorttab.offset((2 * i + 1) as isize),
                    **sorttab.offset((2 * i) as isize),
                    &mut cmp,
                );
                if hres < 0 {
                    break;
                }

                if cmp < 0 {
                    tmpv = *sorttab.offset((2 * i) as isize);
                    *sorttab.offset((2 * i) as isize) =
                        *sorttab.offset((2 * i + 1) as isize);
                    *sorttab.offset((2 * i + 1) as isize) = tmpv;
                }
                i += 1;
            }

            if hres >= 0 {
                let mut k: DWORD = 0;
                let mut a: DWORD = 0;
                let mut b: DWORD = 0;
                let mut bend: DWORD = 0;

                k = 2;
                while k < length {
                    i = 0;
                    while i + k < length {
                        b = 0;
                        a = b;
                        if i + 2 * k <= length {
                            bend = k;
                        } else {
                            bend = length - (i + k);
                        }

                        memcpy(
                            tmpbuf as *mut core::ffi::c_void,
                            sorttab.offset(i as isize) as *const core::ffi::c_void,
                            (k as size_t).wrapping_mul(core::mem::size_of::<*mut jsval_t>() as size_t),
                        );

                        while a < k && b < bend {
                            hres = sort_cmp(
                                ctx,
                                cmp_func,
                                **tmpbuf.offset(a as isize),
                                **sorttab.offset((i + k + b) as isize),
                                &mut cmp,
                            );
                            if hres < 0 {
                                break;
                            }

                            if cmp < 0 {
                                *sorttab.offset((i + a + b) as isize) = *tmpbuf.offset(a as isize);
                                a += 1;
                            } else {
                                *sorttab.offset((i + a + b) as isize) = *sorttab.offset((i + k + b) as isize);
                                b += 1;
                            }
                        }

                        if hres < 0 {
                            break;
                        }

                        if a < k {
                            memcpy(
                                sorttab.offset((i + a + b) as isize) as *mut core::ffi::c_void,
                                tmpbuf.offset(a as isize) as *const core::ffi::c_void,
                                ((k - a) as size_t).wrapping_mul(core::mem::size_of::<*mut jsval_t>() as size_t),
                            );
                        }

                        i += 2 * k;
                    }

                    if hres < 0 {
                        break;
                    }
                    k *= 2;
                }
            }

            i = 0;
            while hres >= 0 && i < length {
                hres = jsdisp_propput_idx(jsthis, i, **sorttab.offset(i as isize));
                i += 1;
            }
        }

        if !vtab.is_null() {
            i = 0;
            while i < length {
                jsval_release(*vtab.offset(i as isize));
                i += 1;
            }
            free((vtab).cast());
        }
        free((sorttab).cast());
        if !cmp_func.is_null() {
            jsdisp_release(cmp_func);
        }

        if hres < 0 {
            break 'done;
        }

        if !r.is_null() {
            *r = jsval_obj(jsdisp_addref(jsthis));
        }
    }

    jsdisp_release(jsthis);
    hres
}
unsafe extern "C" fn Array_splice(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut length: UINT32 = 0;
    let mut start: UINT32 = 0 as UINT32;
    let mut delete_cnt: UINT32 = 0 as UINT32;
    let mut i: UINT32 = 0;
    let mut add_args: UINT32 = 0 as UINT32;
    let mut ret_array: *mut jsdisp_t = core::ptr::null_mut();
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut val: jsval_t = core::mem::zeroed();
    let mut d: f64 = 0.0;
    let mut n: i32 = 0;
    let mut hres: HRESULT = S_OK;

    hres = get_length(ctx, vthis, &mut jsthis, &mut length);
    if hres < 0 {
        return hres;
    }

    'done: {
        if argc != 0 {
            hres = to_integer(ctx, *argv.offset(0 as isize), &mut d);
            if hres < 0 {
                break 'done;
            }

            if is_int32(d) != 0 {
                n = d as i32;
                if n >= 0 {
                    start = min!(n as UINT32, length);
                } else {
                    start = if (-n) as UINT32 > length {
                        0 as UINT32
                    } else {
                        length.wrapping_add(n as UINT32)
                    };
                }
            } else {
                start = if d < 0.0 {
                    0 as UINT32
                } else {
                    length
                };
            }
        }

        if argc >= 2 as ::core::ffi::c_uint {
            hres = to_integer(ctx, *argv.offset(1 as isize), &mut d);
            if hres < 0 {
                break 'done;
            }

            if is_int32(d) != 0 {
                n = d as i32;
                if n > 0 {
                    delete_cnt = min!(n as UINT32, length.wrapping_sub(start));
                }
            } else if d > 0.0 {
                delete_cnt = length.wrapping_sub(start);
            }

            add_args = argc.wrapping_sub(2 as ::core::ffi::c_uint) as UINT32;
        } else if argc != 0 && (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD {
            delete_cnt = length.wrapping_sub(start);
        }

        if !r.is_null() {
            hres = create_array(ctx, 0 as DWORD, &mut ret_array);
            if hres < 0 {
                break 'done;
            }

            i = 0 as UINT32;
            while hres >= 0 && i < delete_cnt {
                hres = jsdisp_get_idx(jsthis, start.wrapping_add(i) as DWORD, &mut val);
                if hres == DISP_E_UNKNOWNNAME {
                    hres = S_OK;
                } else if hres >= 0 {
                    hres = jsdisp_propput_idx(ret_array, i as DWORD, val);
                    jsval_release(val);
                }
                i = i.wrapping_add(1);
            }

            if hres >= 0 {
                hres = jsdisp_propput_name(
                    ret_array,
                    RUSTCONV_WSTR_44EB30BDA1AD.as_ptr(),
                    jsval_number(delete_cnt as f64),
                );
            }
        }

        if add_args < delete_cnt {
            i = start;
            while hres >= 0 && i < length.wrapping_sub(delete_cnt) {
                hres = jsdisp_get_idx(jsthis, i.wrapping_add(delete_cnt) as DWORD, &mut val);
                if hres == DISP_E_UNKNOWNNAME {
                    hres = jsdisp_delete_idx(jsthis, i.wrapping_add(add_args) as DWORD);
                } else if hres >= 0 {
                    hres = jsdisp_propput_idx(jsthis, i.wrapping_add(add_args) as DWORD, val);
                    jsval_release(val);
                }
                i = i.wrapping_add(1);
            }

            i = length;
            while hres >= 0
                && i != length.wrapping_sub(delete_cnt).wrapping_add(add_args)
            {
                hres = jsdisp_delete_idx(jsthis, i.wrapping_sub(1 as UINT32) as DWORD);
                i = i.wrapping_sub(1);
            }
        } else if add_args > delete_cnt {
            i = length.wrapping_sub(delete_cnt);
            while hres >= 0 && i != start {
                hres = jsdisp_get_idx(
                    jsthis,
                    i.wrapping_add(delete_cnt).wrapping_sub(1 as UINT32) as DWORD,
                    &mut val,
                );
                if hres == DISP_E_UNKNOWNNAME {
                    hres = jsdisp_delete_idx(
                        jsthis,
                        i.wrapping_add(add_args).wrapping_sub(1 as UINT32) as DWORD,
                    );
                } else if hres >= 0 {
                    hres = jsdisp_propput_idx(
                        jsthis,
                        i.wrapping_add(add_args).wrapping_sub(1 as UINT32) as DWORD,
                        val,
                    );
                    jsval_release(val);
                }
                i = i.wrapping_sub(1);
            }
        }

        i = 0 as UINT32;
        while hres >= 0 && i < add_args {
            hres = jsdisp_propput_idx(
                jsthis,
                start.wrapping_add(i) as DWORD,
                *argv.offset(i.wrapping_add(2 as UINT32) as isize),
            );
            i = i.wrapping_add(1);
        }

        if hres >= 0 {
            hres = jsdisp_propput_name(
                jsthis,
                RUSTCONV_WSTR_44EB30BDA1AD.as_ptr(),
                jsval_number(length.wrapping_sub(delete_cnt).wrapping_add(add_args) as f64),
            );
        }

        if hres < 0 {
            if !ret_array.is_null() {
                jsdisp_release(ret_array);
            }
            break 'done;
        }

        if !r.is_null() {
            *r = jsval_obj(ret_array);
        }
    }

    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_toString(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let array: *mut ArrayInstance = array_this(vthis);
    if array.is_null() {
        return JS_E_ARRAY_EXPECTED;
    }
    array_join(
        ctx,
        &raw mut (*array).dispex,
        (*array).length,
        RUSTCONV_WSTR_32434DC5B0F7.as_ptr(),
        1,
        Some(
            to_string
                as unsafe extern "C" fn(*mut script_ctx_t, jsval_t, *mut *mut jsstr_t) -> HRESULT,
        ),
        r,
    )
}
unsafe extern "C" fn to_locale_string(ctx: *mut script_ctx_t, mut val: jsval_t, str: *mut *mut jsstr_t) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    let mut obj: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    let fall_through: bool;
    match jsval_type(val) {
        JSV_OBJECT => {
            hres = disp_call_name(
                ctx,
                get_object(val),
                RUSTCONV_WSTR_2F8916E0AF2A.as_ptr(),
                DISPATCH_METHOD as WORD,
                0 as ::core::ffi::c_uint,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(val),
            );
            if hres < 0 as HRESULT {
                if hres == JS_E_INVALID_PROPERTY as HRESULT && (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD {
                    hres = JS_E_FUNCTION_EXPECTED as HRESULT;
                }
                return hres;
            }
            fall_through = false;
        }
        JSV_NUMBER => {
            if (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD {
                return localize_number(ctx, get_number(val), (FALSE) as BOOL, str);
            }
            fall_through = true;
        }
        _ => {
            fall_through = true;
        }
    }
    if fall_through {
        if !((*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD) {
            hres = to_object(ctx, val, core::ptr::addr_of_mut!(obj));
            if hres < 0 as HRESULT {
                return hres;
            }

            jsdisp = as_jsdisp(obj);
            hres = jsdisp_call_name(
                jsdisp,
                RUSTCONV_WSTR_2F8916E0AF2A.as_ptr(),
                DISPATCH_METHOD as WORD,
                0 as ::core::ffi::c_uint,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(val),
            );
            jsdisp_release(jsdisp);
            if hres < 0 as HRESULT {
                return hres;
            }
        }
    }

    to_string(ctx, val, str)
}
unsafe extern "C" fn Array_toLocaleString(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut hres: HRESULT;
    let mut buf: [WCHAR; 5] = [0; 5];
    let mut len: core::ffi::c_int;

    if (*ctx).version < SCRIPTLANGUAGEVERSION_ES5 {
        let array = array_this(vthis);
        if array.is_null() {
            return JS_E_ARRAY_EXPECTED;
        }
        jsthis = jsdisp_addref(core::ptr::addr_of_mut!((*array).dispex));
        length = (*array).length as UINT32;
    } else {
        hres = get_length(ctx, vthis, &mut jsthis, &mut length);
        if hres < 0 {
            return hres;
        }
    }

    len = GetLocaleInfoW(
        (*ctx).lcid,
        LOCALE_SLIST,
        buf.as_mut_ptr(),
        (ARRAY_SIZE!(buf) - 1) as core::ffi::c_int,
    );
    if len == 0 {
        buf[len as usize] = ',' as WCHAR;
        len += 1;
        len += 1;
    }
    buf[(len - 1) as usize] = ' ' as WCHAR;
    buf[len as usize] = 0;

    hres = array_join(
        ctx,
        jsthis,
        length as DWORD,
        buf.as_mut_ptr(),
        len as core::ffi::c_uint,
        Some(to_locale_string as unsafe extern "C" fn(*mut script_ctx_t, jsval_t, *mut *mut jsstr_t) -> HRESULT),
        r,
    );
    jsdisp_release(jsthis);
    hres
}
unsafe extern "C" fn Array_every(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut context_this: jsval_t = jsval_undefined();
    let mut value: jsval_t = core::mem::zeroed();
    let mut args: [jsval_t; 3] = core::mem::zeroed();
    let mut res: jsval_t = core::mem::zeroed();
    let mut boolval: BOOL = 0;
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut callback: *mut IDispatch = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut i: UINT32 = 0;
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = get_length(ctx, vthis, &raw mut jsthis, &raw mut length);
    if hres < 0 {
        return hres;
    }

    'done: {
        if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
            WINE_FIXME!("Invalid arg %s\n", debugstr_jsval(if argc != 0 { *argv.offset(0 as isize) } else { jsval_undefined() }));
            hres = E_INVALIDARG;
            break 'done;
        }
        callback = get_object(*argv.offset(0 as isize));

        if argc > 1 {
            context_this = *argv.offset(1 as isize);
        }

        i = 0;
        while i < length {
            hres = jsdisp_get_idx(jsthis, i as DWORD, &raw mut value);
            if hres < 0 {
                if hres == DISP_E_UNKNOWNNAME {
                    i = i.wrapping_add(1);
                    continue;
                }
                break 'done;
            }
            args[0 as usize] = value;
            args[1 as usize] = jsval_number(i as core::ffi::c_double);
            args[2 as usize] = jsval_obj(jsthis);
            hres = disp_call_value(
                ctx,
                callback,
                context_this,
                DISPATCH_METHOD as WORD,
                ARRAY_SIZE!(args) as UINT32,
                &raw mut args as *mut jsval_t,
                &raw mut res,
            );
            jsval_release(value);
            if hres < 0 {
                break 'done;
            }

            hres = to_boolean(res, &raw mut boolval);
            jsval_release(res);
            if hres < 0 {
                break 'done;
            }
            if boolval == 0 {
                ret = (FALSE) as BOOL;
                break;
            }
            i = i.wrapping_add(1);
        }

        if !r.is_null() {
            *r = jsval_bool(ret);
        }
        hres = S_OK;
    }
    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_filter(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut context_this: jsval_t = jsval_undefined();
    let mut value: jsval_t = core::mem::zeroed();
    let mut args: [jsval_t; 3] = core::mem::zeroed();
    let mut res: jsval_t = core::mem::zeroed();
    let mut length: u32 = 0;
    let mut i: u32 = 0;
    let mut j: u32 = 0;
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut arr: *mut jsdisp_t = core::ptr::null_mut();
    let mut callback: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    let mut boolval: BOOL = 0;

    'done: {
        hres = get_length(ctx, vthis, &mut jsthis, &mut length);
        if hres < 0 {
            return hres;
        }

        if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
            WINE_FIXME!("Invalid arg %s\n", debugstr_jsval(if argc != 0 { *argv.offset(0 as isize) } else { jsval_undefined() }));
            hres = E_INVALIDARG;
            break 'done;
        }
        callback = get_object(*argv.offset(0 as isize));

        if argc > 1 {
            context_this = *argv.offset(1 as isize);
        }

        hres = create_array(ctx, 0, &mut arr);
        if hres < 0 {
            break 'done;
        }

        i = 0;
        while i < length {
            hres = jsdisp_get_idx(jsthis, i, &mut value);
            if hres < 0 {
                if hres == DISP_E_UNKNOWNNAME {
                    hres = S_OK;
                } else {
                    break;
                }
            } else {
                args[0 as usize] = value;
                args[1 as usize] = jsval_number(i as DOUBLE);
                args[2 as usize] = jsval_obj(jsthis);
                hres = disp_call_value(
                    ctx,
                    callback,
                    context_this,
                    (DISPATCH_METHOD as WORD),
                    ARRAY_SIZE!(args) as u32,
                    args.as_mut_ptr(),
                    &mut res,
                );
                if hres >= 0 {
                    hres = to_boolean(res, &mut boolval);
                    jsval_release(res);
                    if hres >= 0 && boolval != 0 {
                        let fresh = j;
                        j = j.wrapping_add(1);
                        hres = jsdisp_propput_idx(arr, fresh, value);
                    }
                }
                jsval_release(value);
                if hres < 0 {
                    break;
                }
            }
            i = i.wrapping_add(1);
        }

        if hres < 0 {
            jsdisp_release(arr);
            break 'done;
        }
        set_length(arr, j);

        if !r.is_null() {
            *r = jsval_obj(arr);
        } else {
            jsdisp_release(arr);
        }
    }
    jsdisp_release(jsthis);
    hres
}
unsafe extern "C" fn Array_forEach(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut context_this: jsval_t = jsval_undefined();
    let mut value: jsval_t = core::mem::zeroed();
    let mut args: [jsval_t; 3] = core::mem::zeroed();
    let mut res: jsval_t = core::mem::zeroed();
    let mut callback: *mut IDispatch = core::ptr::null_mut();
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut length: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut hres: HRESULT = 0;

    hres = get_length(ctx, vthis, &mut jsthis, &mut length);
    if hres < 0 {
        return hres;
    }

    'done: {
        if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
            WINE_FIXME!("Invalid arg %s\n", debugstr_jsval(if argc != 0 { *argv.offset(0 as isize) } else { jsval_undefined() }));
            hres = E_INVALIDARG;
            break 'done;
        }
        callback = get_object(*argv.offset(0 as isize));

        if argc > 1 {
            context_this = *argv.offset(1 as isize);
        }

        i = 0;
        while i < length {
            hres = jsdisp_get_idx(jsthis, i, &mut value);
            if hres == DISP_E_UNKNOWNNAME {
                i = i.wrapping_add(1);
                continue;
            }
            if hres < 0 {
                break 'done;
            }

            args[0 as usize] = value;
            args[1 as usize] = jsval_number(i as f64);
            args[2 as usize] = jsval_obj(jsthis);
            hres = disp_call_value(ctx, callback, context_this, DISPATCH_METHOD as WORD, ARRAY_SIZE!(args) as ::core::ffi::c_uint, args.as_mut_ptr(), &mut res);
            jsval_release(value);
            if hres < 0 {
                break 'done;
            }
            jsval_release(res);
            i = i.wrapping_add(1);
        }

        if !r.is_null() {
            *r = jsval_undefined();
        }
        hres = S_OK;
    }
    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_indexOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut length: c_uint = 0;
    let mut i: c_uint = 0;
    let mut from: c_uint = 0;
    let mut search: jsval_t;
    let mut value: jsval_t = core::mem::zeroed();
    let mut eq: BOOL = 0;
    let mut hres: HRESULT = 0;

    hres = get_length(ctx, vthis, &raw mut jsthis, &raw mut length);
    if hres < 0 {
        return hres;
    }
    'done: {
        if length == 0 {
            if !r.is_null() {
                *r = jsval_number(-(1 as f64));
            }
            break 'done;
        }

        search = if argc != 0 {
            *argv.offset(0 as isize)
        } else {
            jsval_undefined()
        };

        if argc > 1 {
            let mut from_arg: f64 = 0.0;

            hres = to_integer(ctx, *argv.offset(1 as isize), &raw mut from_arg);
            if hres < 0 {
                break 'done;
            }

            if from_arg >= 0 as f64 {
                from = min!(from_arg, length as f64) as c_uint;
            } else {
                from = max!(from_arg + length as f64, 0 as f64) as c_uint;
            }
        }

        i = from;
        while i < length {
            'next: {
                hres = jsdisp_get_idx(jsthis, i as DWORD, &raw mut value);
                if hres == DISP_E_UNKNOWNNAME {
                    break 'next;
                }
                if hres < 0 {
                    break 'done;
                }

                hres = jsval_strict_equal(value, search, &raw mut eq);
                jsval_release(value);
                if hres < 0 {
                    break 'done;
                }
                if eq != 0 {
                    if !r.is_null() {
                        *r = jsval_number(i as f64);
                    }
                    break 'done;
                }
            }
            i = i.wrapping_add(1);
        }

        if !r.is_null() {
            *r = jsval_number(-(1 as f64));
        }
        hres = S_OK;
    }
    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_lastIndexOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let search: jsval_t;
    let mut value: jsval_t = core::mem::zeroed();
    let mut i: core::ffi::c_uint = 0;
    let mut length: core::ffi::c_uint = 0;
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    let mut eq: BOOL = 0;

    hres = get_length(ctx, vthis, &raw mut jsthis, &raw mut length);
    if hres < 0 {
        return hres;
    }
    'done: {
        'notfound: {
            if length == 0 {
                break 'notfound;
            }

            search = if argc != 0 {
                *argv.offset(0 as isize)
            } else {
                jsval_undefined()
            };

            i = length.wrapping_sub(1 as core::ffi::c_uint);
            if argc > 1 as core::ffi::c_uint {
                let mut from_arg: f64 = 0.0;

                hres = to_integer(ctx, *argv.offset(1 as isize), &raw mut from_arg);
                if hres < 0 {
                    break 'done;
                }

                if from_arg >= 0.0 {
                    i = min!(from_arg, i as f64) as core::ffi::c_uint;
                } else {
                    from_arg += length as f64;
                    if from_arg < 0.0 {
                        break 'notfound;
                    }
                    i = from_arg as core::ffi::c_uint;
                }
            }

            loop {
                hres = jsdisp_get_idx(jsthis, i, &raw mut value);
                if hres != DISP_E_UNKNOWNNAME {
                    if hres < 0 {
                        break 'done;
                    }

                    hres = jsval_strict_equal(value, search, &raw mut eq);
                    jsval_release(value);
                    if hres < 0 {
                        break 'done;
                    }
                    if eq != 0 {
                        if !r.is_null() {
                            *r = jsval_number(i as f64);
                        }
                        break 'done;
                    }
                }
                let fresh = i;
                i = i.wrapping_sub(1);
                if fresh == 0 {
                    break;
                }
            }
        }

        if !r.is_null() {
            *r = jsval_number(-(1) as f64);
        }
        hres = S_OK;
    }

    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_map(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut context_this: jsval_t = jsval_undefined();
    let mut callback_args: [jsval_t; 3] = core::mem::zeroed();
    let mut mapped_value: jsval_t = core::mem::zeroed();
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut array: *mut jsdisp_t = core::ptr::null_mut();
    let mut callback: *mut IDispatch = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut k: UINT32 = 0;
    let mut hres: HRESULT;

    hres = get_length(ctx, vthis, core::ptr::addr_of_mut!(jsthis), core::ptr::addr_of_mut!(length));
    if hres < 0 {
        WINE_FIXME!("Could not get length\n");
        return hres;
    }

    'done: {
        if argc == 0 || is_object_instance(*argv.add(0)) == 0 {
            WINE_FIXME!("Invalid arg %s\n", debugstr_jsval(if argc != 0 { *argv.offset(0 as isize) } else { jsval_undefined() }));
            hres = E_INVALIDARG;
            break 'done;
        }
        callback = get_object(*argv.add(0));

        if argc > 1 {
            context_this = *argv.add(1);
        }

        hres = create_array(ctx, 0, core::ptr::addr_of_mut!(array));
        if hres < 0 {
            break 'done;
        }

        k = 0;
        'k_loop: while k < length {
            'iter: {
                hres = jsdisp_get_idx(jsthis, k as DWORD, core::ptr::addr_of_mut!(callback_args[0]));
                if hres == DISP_E_UNKNOWNNAME {
                    hres = S_OK;
                    break 'iter;
                }
                if hres < 0 {
                    break 'k_loop;
                }

                callback_args[1] = jsval_number(k as DOUBLE);
                callback_args[2] = jsval_obj(jsthis);
                hres = disp_call_value(
                    ctx,
                    callback,
                    context_this,
                    DISPATCH_METHOD as WORD,
                    3 as UINT32,
                    callback_args.as_mut_ptr(),
                    core::ptr::addr_of_mut!(mapped_value),
                );
                jsval_release(callback_args[0]);
                if hres < 0 {
                    break 'k_loop;
                }

                hres = jsdisp_propput_idx(array, k as DWORD, mapped_value);
                if hres < 0 {
                    break 'k_loop;
                }
            }
            k = k.wrapping_add(1);
        }

        if hres >= 0 && !r.is_null() {
            *r = jsval_obj(array);
        } else {
            jsdisp_release(array);
        }
    }
    jsdisp_release(jsthis);
    hres
}
unsafe extern "C" fn Array_reduce(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut callback_args: [jsval_t; 4] = core::mem::zeroed();
    let mut acc: jsval_t = core::mem::zeroed();
    let mut new_acc: jsval_t = core::mem::zeroed();
    let mut have_value: BOOL = (FALSE) as BOOL;
    let mut callback: *mut IDispatch = core::ptr::null_mut();
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut length: UINT32 = 0;
    let mut k: UINT32 = 0;
    let mut hres: HRESULT;

    hres = get_length(ctx, vthis, core::ptr::addr_of_mut!(jsthis), core::ptr::addr_of_mut!(length));
    if hres < 0 {
        WINE_FIXME!("Could not get length\n");
        return hres;
    }

    'done: {
        if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
            WINE_FIXME!("Invalid arg %s\n", debugstr_jsval(if argc != 0 { *argv.offset(0 as isize) } else { jsval_undefined() }));
            hres = E_INVALIDARG;
            break 'done;
        }
        callback = get_object(*argv.offset(0 as isize));

        if argc > 1 {
            have_value = (TRUE) as BOOL;
            hres = jsval_copy(*argv.offset(1 as isize), core::ptr::addr_of_mut!(acc));
            if hres < 0 {
                break 'done;
            }
        }

        k = 0;
        'k_loop: while k < length {
            'iter: {
                hres = jsdisp_get_idx(jsthis, k, core::ptr::addr_of_mut!(callback_args[1 as usize]));
                if hres == DISP_E_UNKNOWNNAME {
                    hres = S_OK;
                    break 'iter;
                }
                if hres < 0 {
                    break 'k_loop;
                }

                if have_value == 0 {
                    have_value = (TRUE) as BOOL;
                    acc = callback_args[1 as usize];
                    break 'iter;
                }

                callback_args[0 as usize] = acc;
                callback_args[2 as usize] = jsval_number(k as ::core::ffi::c_double);
                callback_args[3 as usize] = jsval_obj(jsthis);
                hres = disp_call_value(
                    ctx,
                    callback,
                    jsval_undefined(),
                    DISPATCH_METHOD as WORD,
                    ARRAY_SIZE!(callback_args) as ::core::ffi::c_uint,
                    callback_args.as_mut_ptr(),
                    core::ptr::addr_of_mut!(new_acc),
                );
                jsval_release(callback_args[1 as usize]);
                if hres < 0 {
                    break 'k_loop;
                }

                jsval_release(acc);
                acc = new_acc;
            }
            k = k.wrapping_add(1);
        }

        if hres >= 0 && have_value == 0 {
            WARN!("No array element\n");
            hres = JS_E_INVALID_ACTION;
        }

        if hres >= 0 && !r.is_null() {
            *r = acc;
        } else if have_value != 0 {
            jsval_release(acc);
        }
    }

    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_some(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut context_this: jsval_t = jsval_undefined();
    let mut value: jsval_t = core::mem::zeroed();
    let mut args: [jsval_t; 3] = core::mem::zeroed();
    let mut res: jsval_t = core::mem::zeroed();
    let mut boolval: BOOL = 0;
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut callback: *mut IDispatch = core::ptr::null_mut();
    let mut length: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = get_length(ctx, vthis, &raw mut jsthis, &raw mut length);
    if hres < 0 {
        return hres;
    }

    'done: {
        if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
            WINE_FIXME!("Invalid arg %s\n", debugstr_jsval(if argc != 0 { *argv.offset(0 as isize) } else { jsval_undefined() }));
            hres = E_INVALIDARG;
            break 'done;
        }
        callback = get_object(*argv.offset(0 as isize));

        if argc > 1 {
            context_this = *argv.offset(1 as isize);
        }

        i = 0;
        while i < length {
            hres = jsdisp_get_idx(jsthis, i, &raw mut value);
            if hres < 0 {
                if hres == DISP_E_UNKNOWNNAME {
                    i = i.wrapping_add(1);
                    continue;
                }
                break 'done;
            }
            args[0 as usize] = value;
            args[1 as usize] = jsval_number(i as DOUBLE);
            args[2 as usize] = jsval_obj(jsthis);
            hres = disp_call_value(
                ctx,
                callback,
                context_this,
                (DISPATCH_METHOD as WORD),
                ARRAY_SIZE!(args),
                args.as_mut_ptr(),
                &raw mut res,
            );
            jsval_release(value);
            if hres < 0 {
                break 'done;
            }

            hres = to_boolean(res, &raw mut boolval);
            jsval_release(res);
            if hres < 0 {
                break 'done;
            }
            if boolval != 0 {
                ret = (TRUE) as BOOL;
                break;
            }
            i = i.wrapping_add(1);
        }

        if !r.is_null() {
            *r = jsval_bool(ret);
        }
        hres = S_OK;
    }
    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_unshift(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut buf = [0 as WCHAR; 14];
    let mut buf_end: *mut WCHAR = core::ptr::null_mut();
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut i: UINT32 = 0;
    let mut length: UINT32 = 0;
    let mut val: jsval_t = core::mem::zeroed();
    let mut id: DISPID = 0;
    let mut hres: HRESULT;

    hres = get_length(ctx, vthis, &mut jsthis, &mut length);
    if hres < 0 {
        return hres;
    }

    'done: {
        if argc != 0 {
            buf_end = buf.as_mut_ptr().add((ARRAY_SIZE!(buf) - 1) as _);
            *buf_end = 0 as WCHAR;
            buf_end = buf_end.sub(1);
            i = length;

            while i != 0 {
                i -= 1;
                str = idx_to_str(i, buf_end);

                hres = jsdisp_get_id(jsthis, str, 0 as DWORD, &mut id);
                if hres >= 0 {
                    hres = jsdisp_propget(jsthis, id, &mut val);
                    if hres < 0 {
                        break 'done;
                    }

                    hres = jsdisp_propput_idx(jsthis, i.wrapping_add(argc) as DWORD, val);
                    jsval_release(val);
                } else if hres == DISP_E_UNKNOWNNAME {
                    hres = IDispatchEx_DeleteMemberByDispID(to_dispex(jsthis), id);
                }
            }

            if hres < 0 {
                break 'done;
            }
        }

        i = 0 as UINT32;
        while i < argc {
            hres = jsdisp_propput_idx(jsthis, i as DWORD, *argv.add(i as usize));
            if hres < 0 {
                break 'done;
            }
            i += 1;
        }

        if argc != 0 {
            length = length.wrapping_add(argc);
            hres = set_length(jsthis, length as DWORD);
            if hres < 0 {
                break 'done;
            }
        }

        if !r.is_null() {
            *r = if (*ctx).version < 2 {
                jsval_undefined()
            } else {
                jsval_number(length as DOUBLE)
            };
        }
        hres = S_OK;
    }
    jsdisp_release(jsthis);
    return hres;
}
unsafe extern "C" fn Array_on_put(dispex: *mut jsdisp_t, name: *const WCHAR) {
    let array: *mut ArrayInstance = array_from_jsdisp(dispex);
    let mut ptr: *const WCHAR = name;
    let mut id: DWORD = 0 as DWORD;

    if is_digit(*ptr) == 0 {
        return;
    }

    while *ptr != 0 && is_digit(*ptr) != 0 {
        id = id
            .wrapping_mul(10 as DWORD)
            .wrapping_add((*ptr as DWORD).wrapping_sub('0' as DWORD));
        ptr = ptr.offset(1);
    }

    if *ptr != 0 {
        return;
    }

    if id >= (*array).length {
        (*array).length = id.wrapping_add(1 as DWORD);
    }
}
unsafe extern "C" fn ArrayConstr_isArray(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    if argc == 0 || is_object_instance(*argv.add(0 as usize)) == 0 {
        if !r.is_null() {
            *r = jsval_bool(FALSE);
        }
        return S_OK;
    }
    obj = to_jsdisp(get_object(*argv.add(0 as usize)));
    if !r.is_null() {
        *r = jsval_bool((!obj.is_null() && is_class(obj, JSCLASS_ARRAY) != 0) as ::core::ffi::c_int);
    }
    return S_OK;
}
unsafe extern "C" fn ArrayConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut i: DWORD = 0;
    let mut hres: HRESULT = 0;
    match (flags) as u32 {
        DISPATCH_METHOD | DISPATCH_CONSTRUCT => {
            if argc == 1 as ::core::ffi::c_uint && is_number(*argv.add(0 as usize)) != 0 {
                let n: f64 = get_number(*argv.add(0 as usize));

                if n < 0 as f64 || is_int32(n) == 0 {
                    return JS_E_INVALID_LENGTH as HRESULT;
                }
                if r.is_null() {
                    return S_OK as HRESULT;
                }

                hres = create_array(ctx, n as DWORD, core::ptr::addr_of_mut!(obj));
                if hres < 0 as HRESULT {
                    return hres;
                }

                *r = jsval_obj(obj);
                return S_OK as HRESULT;
            }

            if r.is_null() {
                return S_OK as HRESULT;
            }
            hres = create_array(ctx, argc as DWORD, core::ptr::addr_of_mut!(obj));
            if hres < 0 as HRESULT {
                return hres;
            }

            i = 0 as DWORD;
            while i < argc as DWORD {
                hres = jsdisp_propput_idx(obj, i, *argv.add(i as usize));
                if hres < 0 as HRESULT {
                    break;
                }
                i = i.wrapping_add(1);
            }
            if hres < 0 as HRESULT {
                jsdisp_release(obj);
                return hres;
            }

            *r = jsval_obj(obj);
        }
        _ => {
            FIXME!(b"unimplemented flags: %x\n\0".as_ptr() as *const ::core::ffi::c_char, flags as ::core::ffi::c_int);
            return E_NOTIMPL as HRESULT;
        }
    }

    S_OK as HRESULT
}
unsafe extern "C" fn alloc_array(
    ctx: *mut script_ctx_t,
    object_prototype: *mut jsdisp_t,
    ret: *mut *mut ArrayInstance,
) -> HRESULT {
    let mut array: *mut ArrayInstance = core::ptr::null_mut::<ArrayInstance>();
    let mut hres: HRESULT;
    array = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<ArrayInstance>() as size_t) as _,
    ) as *mut ArrayInstance;
    if array.is_null() {
        return E_OUTOFMEMORY;
    }
    if !object_prototype.is_null() {
        hres = init_dispex(
            core::ptr::addr_of_mut!((*array).dispex),
            ctx,
            core::ptr::addr_of!(Array_info),
            object_prototype,
        );
    } else {
        hres = init_dispex_from_constr(
            core::ptr::addr_of_mut!((*array).dispex),
            ctx,
            core::ptr::addr_of!(ArrayInst_info),
            (*ctx).__bindgen_anon_1.__bindgen_anon_1.array_constr,
        );
    }
    if hres < 0 as HRESULT {
        free(array as *mut ::core::ffi::c_void);
        return hres;
    }
    *ret = array;
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_array_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut array: *mut ArrayInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_array(ctx, object_prototype, core::ptr::addr_of_mut!(array));
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_constructor(
        ctx,
        Some(ArrayConstr_value as unsafe extern "C" fn(*mut script_ctx_t, jsval_t, WORD, core::ffi::c_uint, *mut jsval_t, *mut jsval_t) -> HRESULT),
        RUSTCONV_WSTR_973E795ED753.as_ptr(),
        core::ptr::addr_of!(ArrayConstr_info),
        (PROPF_CONSTR | 1) as DWORD,
        core::ptr::addr_of_mut!((*array).dispex),
        ret,
    );

    jsdisp_release(core::ptr::addr_of_mut!((*array).dispex));
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn create_array(ctx: *mut script_ctx_t, length: DWORD, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut array: *mut ArrayInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_array(ctx, core::ptr::null_mut(), core::ptr::addr_of_mut!(array));
    if hres < 0 {
        return hres;
    }

    (*array).length = length;

    *ret = core::ptr::addr_of_mut!((*array).dispex);
    return S_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Jacek Caban for CodeWeavers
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
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// typedef struct {
//     jsdisp_t dispex;
//
//     DWORD length;
// } ArrayInstance;
//
// static inline ArrayInstance *array_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, ArrayInstance, dispex);
// }
//
// static inline ArrayInstance *array_this(jsval_t vthis)
// {
//     jsdisp_t *jsdisp = is_object_instance(vthis) ? to_jsdisp(get_object(vthis)) : NULL;
//     return (jsdisp && is_class(jsdisp, JSCLASS_ARRAY)) ? array_from_jsdisp(jsdisp) : NULL;
// }
//
// unsigned array_get_length(jsdisp_t *array)
// {
//     assert(is_class(array, JSCLASS_ARRAY));
//     return array_from_jsdisp(array)->length;
// }
//
// static HRESULT get_length(script_ctx_t *ctx, jsval_t vthis, jsdisp_t **jsthis, UINT32 *ret)
// {
//     jsdisp_t *jsdisp;
//     IDispatch *disp;
//     jsval_t val;
//     HRESULT hres;
//
//     hres = to_object(ctx, vthis, &disp);
//     if(FAILED(hres))
//         return hres;
//
//     jsdisp = iface_to_jsdisp(disp);
//     IDispatch_Release(disp);
//     if(!jsdisp)
//         return JS_E_JSCRIPT_EXPECTED;
//     *jsthis = jsdisp;
//
//     if(is_class(jsdisp, JSCLASS_ARRAY)) {
//         *ret = array_from_jsdisp(jsdisp)->length;
//         return S_OK;
//     }
//
//     hres = jsdisp_propget_name(jsdisp, L"length", &val);
//     if(SUCCEEDED(hres)) {
//         hres = to_uint32(ctx, val, ret);
//         jsval_release(val);
//         if(SUCCEEDED(hres))
//             return hres;
//     }
//
//     jsdisp_release(jsdisp);
//     return hres;
// }
//
// static HRESULT set_length(jsdisp_t *obj, DWORD length)
// {
//     if(is_class(obj, JSCLASS_ARRAY)) {
//         array_from_jsdisp(obj)->length = length;
//         return S_OK;
//     }
//
//     return jsdisp_propput_name(obj, L"length", jsval_number(length as f64));
// }
//
// WCHAR *idx_to_str(DWORD idx, WCHAR *ptr)
// {
//     if(!idx) {
//         *ptr = '0';
//         return ptr;
//     }
//
//     while(idx) {
//         *ptr-- = '0' + (idx%10);
//         idx /= 10;
//     }
//
//     return ptr+1;
// }
//
// static HRESULT Array_get_length(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("%p\n", jsthis);
//
//     *r = jsval_number(array_from_jsdisp(jsthis)->length);
//     return S_OK;
// }
//
// static HRESULT Array_set_length(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t value)
// {
//     ArrayInstance *This = array_from_jsdisp(jsthis);
//     DOUBLE len = -1;
//     DWORD i;
//     HRESULT hres;
//
//     TRACE("%p %ld\n", This, This->length);
//
//     hres = to_number(ctx, value, &len);
//     if(FAILED(hres))
//         return hres;
//
//     len = floor(len);
//     if(len!=(DWORD)len)
//         return JS_E_INVALID_LENGTH;
//
//     for(i=len; i < This->length; i++) {
//         hres = jsdisp_delete_idx(&This->dispex, i);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     This->length = len;
//     return S_OK;
// }
//
// static HRESULT concat_array(jsdisp_t *array, ArrayInstance *obj, DWORD *len)
// {
//     jsval_t val;
//     DWORD i;
//     HRESULT hres;
//
//     for(i=0; i < obj->length; i++) {
//         hres = jsdisp_get_idx(&obj->dispex, i, &val);
//         if(hres == DISP_E_UNKNOWNNAME)
//             continue;
//         if(FAILED(hres))
//             return hres;
//
//         hres = jsdisp_propput_idx(array, *len+i, val);
//         jsval_release(val);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     *len += obj->length;
//     return S_OK;
// }
//
// static HRESULT concat_obj(jsdisp_t *array, IDispatch *obj, DWORD *len)
// {
//     jsdisp_t *jsobj;
//     HRESULT hres;
//
//     jsobj = iface_to_jsdisp(obj);
//     if(jsobj) {
//         if(is_class(jsobj, JSCLASS_ARRAY)) {
//             hres = concat_array(array, array_from_jsdisp(jsobj), len);
//             jsdisp_release(jsobj);
//             return hres;
//         }
//         jsdisp_release(jsobj);
//     }
//
//     return jsdisp_propput_idx(array, (*len)++, jsval_disp(obj));
// }
//
// static HRESULT Array_concat(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     IDispatch *jsthis;
//     jsdisp_t *ret;
//     DWORD len = 0;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = to_object(ctx, vthis, &jsthis);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_array(ctx, 0, &ret);
//     if(FAILED(hres))
//         goto done;
//
//     hres = concat_obj(ret, jsthis, &len);
//     if(SUCCEEDED(hres)) {
//         DWORD i;
//
//         for(i=0; i < argc; i++) {
//             if(is_object_instance(argv[i]))
//                 hres = concat_obj(ret, get_object(argv[i]), &len);
//             else
//                 hres = jsdisp_propput_idx(ret, len++, argv[i]);
//             if(FAILED(hres))
//                 break;
//         }
//     }
//
//     if(FAILED(hres))
//         goto done;
//
//     if(r)
//         *r = jsval_obj(ret);
//     else
//         jsdisp_release(ret);
// done:
//     IDispatch_Release(jsthis);
//     return S_OK;
// }
//
// static HRESULT array_join(script_ctx_t *ctx, jsdisp_t *array, DWORD length, const WCHAR *sep,
//         unsigned seplen, HRESULT (*to_string)(script_ctx_t*,jsval_t,jsstr_t**), jsval_t *r)
// {
//     jsstr_t **str_tab, *ret = NULL;
//     jsval_t val;
//     DWORD i;
//     HRESULT hres = E_FAIL;
//
//     if(!length) {
//         if(r)
//             *r = jsval_string(jsstr_empty());
//         return S_OK;
//     }
//
//     str_tab = calloc(length, sizeof(*str_tab));
//     if(!str_tab)
//         return E_OUTOFMEMORY;
//
//     for(i=0; i < length; i++) {
//         hres = jsdisp_get_idx(array, i, &val);
//         if(hres == DISP_E_UNKNOWNNAME) {
//             hres = S_OK;
//             continue;
//         } else if(FAILED(hres))
//             break;
//
//         if(!is_undefined(val) && !is_null(val)) {
//             hres = to_string(ctx, val, str_tab+i);
//             jsval_release(val);
//             if(FAILED(hres))
//                 break;
//         }
//     }
//
//     if(SUCCEEDED(hres)) {
//         DWORD len = 0;
//
//         if(str_tab[0])
//             len = jsstr_length(str_tab[0]);
//         for(i=1; i < length; i++) {
//             len += seplen;
//             if(str_tab[i])
//                 len += jsstr_length(str_tab[i]);
//             if(len > JSSTR_MAX_LENGTH) {
//                 hres = E_OUTOFMEMORY;
//                 break;
//             }
//         }
//
//         if(SUCCEEDED(hres)) {
//             WCHAR *ptr = NULL;
//
//             ret = jsstr_alloc_buf(len, &ptr);
//             if(ret) {
//                 if(str_tab[0])
//                     ptr += jsstr_flush(str_tab[0], ptr);
//
//                 for(i=1; i < length; i++) {
//                     if(seplen) {
//                         memcpy(ptr, sep, seplen*sizeof(WCHAR));
//                         ptr += seplen;
//                     }
//
//                     if(str_tab[i])
//                         ptr += jsstr_flush(str_tab[i], ptr);
//                 }
//             }else {
//                 hres = E_OUTOFMEMORY;
//             }
//         }
//     }
//
//     for(i=0; i < length; i++) {
//         if(str_tab[i])
//             jsstr_release(str_tab[i]);
//     }
//     free(str_tab);
//     if(FAILED(hres))
//         return hres;
//
//     TRACE("= %s\n", debugstr_jsstr(ret));
//
//     if(r)
//         *r = jsval_string(ret);
//     else
//         jsstr_release(ret);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.4.4.5 */
// static HRESULT Array_join(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis;
//     UINT32 length;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc) {
//         const WCHAR *sep;
//         jsstr_t *sep_str;
//
//         hres = to_flat_string(ctx, argv[0], &sep_str, &sep);
//         if(FAILED(hres))
//             goto done;
//
//         hres = array_join(ctx, jsthis, length, sep, jsstr_length(sep_str), to_string, r);
//
//         jsstr_release(sep_str);
//     }else {
//         hres = array_join(ctx, jsthis, length, L",", 1, to_string, r);
//     }
//
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_pop(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis;
//     jsval_t val;
//     UINT32 length;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     if(!length) {
//         hres = set_length(jsthis, 0);
//         if(FAILED(hres))
//             goto done;
//
//         if(r)
//             *r = jsval_undefined();
//         goto done;
//     }
//
//     length--;
//     hres = jsdisp_get_idx(jsthis, length, &val);
//     if(SUCCEEDED(hres))
//         hres = jsdisp_delete_idx(jsthis, length);
//     else if(hres == DISP_E_UNKNOWNNAME) {
//         val = jsval_undefined();
//         hres = S_OK;
//     }else
//         goto done;
//
//     if(SUCCEEDED(hres))
//         hres = set_length(jsthis, length);
//
//     if(FAILED(hres)) {
//         jsval_release(val);
//         goto done;
//     }
//
//     if(r)
//         *r = val;
//     else
//         jsval_release(val);
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    15.4.4.7 */
// static HRESULT Array_push(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis;
//     UINT32 length = 0;
//     unsigned i;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     for(i=0; i < argc; i++) {
//         hres = jsdisp_propput_idx(jsthis, length+i, argv[i]);
//         if(FAILED(hres))
//             goto done;
//     }
//
//     hres = set_length(jsthis, length+argc);
//     if(FAILED(hres))
//         goto done;
//
//     if(r)
//         *r = jsval_number(length+argc);
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_reverse(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis;
//     UINT32 length, k, l;
//     jsval_t v1, v2;
//     HRESULT hres1, hres2;
//
//     TRACE("\n");
//
//     hres1 = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres1))
//         return hres1;
//
//     for(k=0; k<length/2; k++) {
//         l = length-k-1;
//
//         hres1 = jsdisp_get_idx(jsthis, k, &v1);
//         if(FAILED(hres1) && hres1!=DISP_E_UNKNOWNNAME)
//             goto done;
//
//         hres2 = jsdisp_get_idx(jsthis, l, &v2);
//         if(FAILED(hres2) && hres2!=DISP_E_UNKNOWNNAME) {
//             jsval_release(v1);
//             hres1 = hres2;
//             goto done;
//         }
//
//         if(hres1 == DISP_E_UNKNOWNNAME)
//             hres1 = jsdisp_delete_idx(jsthis, l);
//         else
//             hres1 = jsdisp_propput_idx(jsthis, l, v1);
//
//         if(FAILED(hres1)) {
//             jsval_release(v1);
//             jsval_release(v2);
//             goto done;
//         }
//
//         if(hres2 == DISP_E_UNKNOWNNAME)
//             hres2 = jsdisp_delete_idx(jsthis, k);
//         else
//             hres2 = jsdisp_propput_idx(jsthis, k, v2);
//
//         if(FAILED(hres2)) {
//             jsval_release(v2);
//             hres1 = hres2;
//             goto done;
//         }
//     }
//
//     if(r)
//         *r = jsval_obj(jsdisp_addref(jsthis));
// done:
//     jsdisp_release(jsthis);
//     return hres1;
// }
//
// /* ECMA-262 3rd Edition    15.4.4.9 */
// static HRESULT Array_shift(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis;
//     UINT32 length = 0, i;
//     jsval_t v, ret;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     if(!length) {
//         hres = set_length(jsthis, 0);
//         if(FAILED(hres))
//             goto done;
//
//         if(r)
//             *r = jsval_undefined();
//         goto done;
//     }
//
//     hres = jsdisp_get_idx(jsthis, 0, &ret);
//     if(hres == DISP_E_UNKNOWNNAME) {
//         ret = jsval_undefined();
//         hres = S_OK;
//     }
//
//     for(i=1; SUCCEEDED(hres) && i<length; i++) {
//         hres = jsdisp_get_idx(jsthis, i, &v);
//         if(hres == DISP_E_UNKNOWNNAME)
//             hres = jsdisp_delete_idx(jsthis, i-1);
//         else if(SUCCEEDED(hres)) {
//             hres = jsdisp_propput_idx(jsthis, i-1, v);
//             jsval_release(v);
//         }
//     }
//
//     if(SUCCEEDED(hres)) {
//         hres = jsdisp_delete_idx(jsthis, length-1);
//         if(SUCCEEDED(hres))
//             hres = set_length(jsthis, length-1);
//     }
//
//     if(FAILED(hres))
//         goto done;
//
//     if(r)
//         *r = ret;
//     else
//         jsval_release(ret);
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    15.4.4.10 */
// static HRESULT Array_slice(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *arr, *jsthis;
//     DOUBLE range;
//     UINT32 length, start, end, idx;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc) {
//         hres = to_number(ctx, argv[0], &range);
//         if(FAILED(hres))
//             goto done;
//
//         range = floor(range);
//         if(-range>length || isnan(range)) start = 0;
//         else if(range < 0) start = range+length;
//         else if(range <= length) start = range;
//         else start = length;
//     }
//     else start = 0;
//
//     if(argc > 1) {
//         hres = to_number(ctx, argv[1], &range);
//         if(FAILED(hres))
//             goto done;
//
//         range = floor(range);
//         if(-range>length) end = 0;
//         else if(range < 0) end = range+length;
//         else if(range <= length) end = range;
//         else end = length;
//     }
//     else end = length;
//
//     hres = create_array(ctx, (end>start)?end-start:0, &arr);
//     if(FAILED(hres))
//         goto done;
//
//     for(idx=start; idx<end; idx++) {
//         jsval_t v;
//
//         hres = jsdisp_get_idx(jsthis, idx, &v);
//         if(hres == DISP_E_UNKNOWNNAME)
//             continue;
//
//         if(SUCCEEDED(hres)) {
//             hres = jsdisp_propput_idx(arr, idx-start, v);
//             jsval_release(v);
//         }
//
//         if(FAILED(hres)) {
//             jsdisp_release(arr);
//             goto done;
//         }
//     }
//
//     if(r)
//         *r = jsval_obj(arr);
//     else
//         jsdisp_release(arr);
//     hres = S_OK;
//
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT sort_cmp(script_ctx_t *ctx, jsdisp_t *cmp_func, jsval_t v1, jsval_t v2, INT *cmp)
// {
//     HRESULT hres;
//
//     if(cmp_func) {
//         jsval_t args[2] = {v1, v2};
//         jsval_t res;
//         double n;
//
//         hres = jsdisp_call_value(cmp_func, jsval_undefined(), (DISPATCH_METHOD as WORD), 2, args, &res);
//         if(FAILED(hres))
//             return hres;
//
//         hres = to_number(ctx, res, &n);
//         jsval_release(res);
//         if(FAILED(hres))
//             return hres;
//
//         if(n == 0)
//             *cmp = 0;
//         *cmp = n > 0.0 ? 1 : -1;
//     }else if(is_undefined(v1)) {
//         *cmp = is_undefined(v2) ? 0 : 1;
//     }else if(is_undefined(v2)) {
//         *cmp = -1;
//     }else if(is_number(v1) && is_number(v2)) {
//         double d = get_number(v1)-get_number(v2);
//         if(d > 0.0)
//             *cmp = 1;
//         else
//             *cmp = d < -0.0 ? -1 : 0;
//     }else {
//         jsstr_t *x, *y;
//
//         hres = to_string(ctx, v1, &x);
//         if(FAILED(hres))
//             return hres;
//
//         hres = to_string(ctx, v2, &y);
//         if(SUCCEEDED(hres)) {
//             *cmp = jsstr_cmp(x, y);
//             jsstr_release(y);
//         }
//         jsstr_release(x);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.4.4.11 */
// static HRESULT Array_sort(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis, *cmp_func = NULL;
//     jsval_t *vtab, **sorttab = NULL;
//     UINT32 length;
//     DWORD i;
//     HRESULT hres = S_OK;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc >= 1) {
//         if(is_object_instance(argv[0])) {
//             if(argc > 1 && ctx->version < SCRIPTLANGUAGEVERSION_ES5) {
//                 WARN("invalid arg_cnt %d\n", argc);
//                 hres = JS_E_JSCRIPT_EXPECTED;
//                 goto done;
//             }
//             cmp_func = iface_to_jsdisp(get_object(argv[0]));
//             if(!cmp_func || !is_class(cmp_func, JSCLASS_FUNCTION)) {
//                 WARN("cmp_func is not a function\n");
//                 if(cmp_func)
//                     jsdisp_release(cmp_func);
//                 hres = JS_E_JSCRIPT_EXPECTED;
//                 goto done;
//             }
//         }else if(ctx->version >= SCRIPTLANGUAGEVERSION_ES5 ? !is_undefined(argv[0]) :
//                  (!is_null(argv[0]) || is_null_disp(argv[0]))) {
//             WARN("invalid arg %s\n", debugstr_jsval(argv[0]));
//             hres = JS_E_JSCRIPT_EXPECTED;
//             goto done;
//         }
//     }
//
//     if(!length) {
//         if(cmp_func)
//             jsdisp_release(cmp_func);
//         if(r)
//             *r = jsval_obj(jsdisp_addref(jsthis));
//         goto done;
//     }
//
//     vtab = calloc(length, sizeof(*vtab));
//     if(vtab) {
//         for(i=0; i<length; i++) {
//             hres = jsdisp_get_idx(jsthis, i, vtab+i);
//             if(hres == DISP_E_UNKNOWNNAME) {
//                 vtab[i] = jsval_undefined();
//                 hres = S_OK;
//             } else if(FAILED(hres)) {
//                 WARN("Could not get elem %ld: %08lx\n", i, hres);
//                 break;
//             }
//         }
//     }else {
//         hres = E_OUTOFMEMORY;
//     }
//
//     if(SUCCEEDED(hres)) {
//         sorttab = malloc(length*2*sizeof(*sorttab));
//         if(!sorttab)
//             hres = E_OUTOFMEMORY;
//     }
//
//     /* merge-sort */
//     if(SUCCEEDED(hres)) {
//         jsval_t *tmpv, **tmpbuf;
//         INT cmp;
//
//         tmpbuf = sorttab + length;
//         for(i=0; i < length; i++)
//             sorttab[i] = vtab+i;
//
//         for(i=0; i < length/2; i++) {
//             hres = sort_cmp(ctx, cmp_func, *sorttab[2*i+1], *sorttab[2*i], &cmp);
//             if(FAILED(hres))
//                 break;
//
//             if(cmp < 0) {
//                 tmpv = sorttab[2*i];
//                 sorttab[2*i] = sorttab[2*i+1];
//                 sorttab[2*i+1] = tmpv;
//             }
//         }
//
//         if(SUCCEEDED(hres)) {
//             DWORD k, a, b, bend;
//
//             for(k=2; k < length; k *= 2) {
//                 for(i=0; i+k < length; i += 2*k) {
//                     a = b = 0;
//                     if(i+2*k <= length)
//                         bend = k;
//                     else
//                         bend = length - (i+k);
//
//                     memcpy(tmpbuf, sorttab+i, k*sizeof(jsval_t*));
//
//                     while(a < k && b < bend) {
//                         hres = sort_cmp(ctx, cmp_func, *tmpbuf[a], *sorttab[i+k+b], &cmp);
//                         if(FAILED(hres))
//                             break;
//
//                         if(cmp < 0) {
//                             sorttab[i+a+b] = tmpbuf[a];
//                             a++;
//                         }else {
//                             sorttab[i+a+b] = sorttab[i+k+b];
//                             b++;
//                         }
//                     }
//
//                     if(FAILED(hres))
//                         break;
//
//                     if(a < k)
//                         memcpy(sorttab+i+a+b, tmpbuf+a, (k-a)*sizeof(jsval_t*));
//                 }
//
//                 if(FAILED(hres))
//                     break;
//             }
//         }
//
//         for(i=0; SUCCEEDED(hres) && i < length; i++)
//             hres = jsdisp_propput_idx(jsthis, i, *sorttab[i]);
//     }
//
//     if(vtab) {
//         for(i=0; i < length; i++)
//             jsval_release(vtab[i]);
//         free(vtab);
//     }
//     free(sorttab);
//     if(cmp_func)
//         jsdisp_release(cmp_func);
//
//     if(FAILED(hres))
//         goto done;
//
//     if(r)
//         *r = jsval_obj(jsdisp_addref(jsthis));
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    15.4.4.12 */
// static HRESULT Array_splice(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     UINT32 length, start=0, delete_cnt=0, i, add_args = 0;
//     jsdisp_t *ret_array = NULL, *jsthis;
//     jsval_t val;
//     double d;
//     int n;
//     HRESULT hres = S_OK;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc) {
//         hres = to_integer(ctx, argv[0], &d);
//         if(FAILED(hres))
//             goto done;
//
//         if(is_int32(d)) {
//             if((n = d) >= 0)
//                 start = min(n, length);
//             else
//                 start = -n > length ? 0 : length + n;
//         }else {
//             start = d < 0.0 ? 0 : length;
//         }
//     }
//
//     if(argc >= 2) {
//         hres = to_integer(ctx, argv[1], &d);
//         if(FAILED(hres))
//             goto done;
//
//         if(is_int32(d)) {
//             if((n = d) > 0)
//                 delete_cnt = min(n, length-start);
//         }else if(d > 0.0) {
//             delete_cnt = length-start;
//         }
//
//         add_args = argc-2;
//     } else if (argc && ctx->version >= SCRIPTLANGUAGEVERSION_ES5) {
//         delete_cnt = length-start;
//     }
//
//     if(r) {
//         hres = create_array(ctx, 0, &ret_array);
//         if(FAILED(hres))
//             goto done;
//
//         for(i=0; SUCCEEDED(hres) && i < delete_cnt; i++) {
//             hres = jsdisp_get_idx(jsthis, start+i, &val);
//             if(hres == DISP_E_UNKNOWNNAME) {
//                 hres = S_OK;
//             }else if(SUCCEEDED(hres)) {
//                 hres = jsdisp_propput_idx(ret_array, i, val);
//                 jsval_release(val);
//             }
//         }
//
//         if(SUCCEEDED(hres))
//             hres = jsdisp_propput_name(ret_array, L"length", jsval_number(delete_cnt));
//     }
//
//     if(add_args < delete_cnt) {
//         for(i = start; SUCCEEDED(hres) && i < length-delete_cnt; i++) {
//             hres = jsdisp_get_idx(jsthis, i+delete_cnt, &val);
//             if(hres == DISP_E_UNKNOWNNAME) {
//                 hres = jsdisp_delete_idx(jsthis, i+add_args);
//             }else if(SUCCEEDED(hres)) {
//                 hres = jsdisp_propput_idx(jsthis, i+add_args, val);
//                 jsval_release(val);
//             }
//         }
//
//         for(i=length; SUCCEEDED(hres) && i != length-delete_cnt+add_args; i--)
//             hres = jsdisp_delete_idx(jsthis, i-1);
//     }else if(add_args > delete_cnt) {
//         for(i=length-delete_cnt; SUCCEEDED(hres) && i != start; i--) {
//             hres = jsdisp_get_idx(jsthis, i+delete_cnt-1, &val);
//             if(hres == DISP_E_UNKNOWNNAME) {
//                 hres = jsdisp_delete_idx(jsthis, i+add_args-1);
//             }else if(SUCCEEDED(hres)) {
//                 hres = jsdisp_propput_idx(jsthis, i+add_args-1, val);
//                 jsval_release(val);
//             }
//         }
//     }
//
//     for(i=0; SUCCEEDED(hres) && i < add_args; i++)
//         hres = jsdisp_propput_idx(jsthis, start+i, argv[i+2]);
//
//     if(SUCCEEDED(hres))
//         hres = jsdisp_propput_name(jsthis, L"length", jsval_number(length-delete_cnt+add_args));
//
//     if(FAILED(hres)) {
//         if(ret_array)
//             jsdisp_release(ret_array);
//         goto done;
//     }
//
//     if(r)
//         *r = jsval_obj(ret_array);
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    15.4.4.2 */
// static HRESULT Array_toString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     ArrayInstance *array;
//
//     TRACE("\n");
//
//     array = array_this(vthis);
//     if(!array)
//         return JS_E_ARRAY_EXPECTED;
//
//     return array_join(ctx, &array->dispex, array->length, L",", 1, to_string, r);
// }
//
// static HRESULT to_locale_string(script_ctx_t *ctx, jsval_t val, jsstr_t **str)
// {
//     jsdisp_t *jsdisp;
//     IDispatch *obj;
//     HRESULT hres;
//
//     switch(jsval_type(val)) {
//     case JSV_OBJECT:
//         hres = disp_call_name(ctx, get_object(val), L"toLocaleString", (DISPATCH_METHOD as WORD), 0, NULL, &val);
//         if(FAILED(hres)) {
//             if(hres == JS_E_INVALID_PROPERTY && ctx->version >= SCRIPTLANGUAGEVERSION_ES5)
//                 hres = JS_E_FUNCTION_EXPECTED;
//             return hres;
//         }
//         break;
//     case JSV_NUMBER:
//         if(ctx->version >= SCRIPTLANGUAGEVERSION_ES5)
//             return localize_number(ctx, get_number(val), FALSE, str);
//         /* fall through */
//     default:
//         if(ctx->version >= SCRIPTLANGUAGEVERSION_ES5)
//             break;
//
//         hres = to_object(ctx, val, &obj);
//         if(FAILED(hres))
//             return hres;
//
//         jsdisp = as_jsdisp(obj);
//         hres = jsdisp_call_name(jsdisp, L"toLocaleString", (DISPATCH_METHOD as WORD), 0, NULL, &val);
//         jsdisp_release(jsdisp);
//         if(FAILED(hres))
//             return hres;
//         break;
//     }
//
//     return to_string(ctx, val, str);
// }
//
// static HRESULT Array_toLocaleString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis;
//     UINT32 length;
//     HRESULT hres;
//     WCHAR buf[5];
//     int len;
//
//     TRACE("\n");
//
//     if(ctx->version < SCRIPTLANGUAGEVERSION_ES5) {
//         ArrayInstance *array = array_this(vthis);
//         if(!array)
//             return JS_E_ARRAY_EXPECTED;
//         jsthis = jsdisp_addref(&array->dispex);
//         length = array->length;
//     }else {
//         hres = get_length(ctx, vthis, &jsthis, &length);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     if(!(len = GetLocaleInfoW(ctx->lcid, LOCALE_SLIST, buf, ARRAY_SIZE(buf) - 1))) {
//         buf[len++] = ',';
//         len++;
//     }
//     buf[len - 1] = ' ';
//     buf[len] = '\0';
//
//     hres = array_join(ctx, jsthis, length, buf, len, to_locale_string, r);
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_every(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t context_this = jsval_undefined();
//     jsval_t value, args[3], res;
//     BOOL boolval, ret = TRUE;
//     IDispatch *callback;
//     unsigned length, i;
//     jsdisp_t *jsthis;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     /* FIXME: check IsCallable */
//     if(!argc || !is_object_instance(argv[0])) {
//         FIXME("Invalid arg %s\n", debugstr_jsval(argc ? argv[0] : jsval_undefined()));
//         hres = E_INVALIDARG;
//         goto done;
//     }
//     callback = get_object(argv[0]);
//
//     if(argc > 1)
//         context_this = argv[1];
//
//     for(i = 0; i < length; i++) {
//         hres = jsdisp_get_idx(jsthis, i, &value);
//         if(FAILED(hres)) {
//             if(hres == DISP_E_UNKNOWNNAME)
//                 continue;
//             goto done;
//         }
//         args[0] = value;
//         args[1] = jsval_number(i);
//         args[2] = jsval_obj(jsthis);
//         hres = disp_call_value(ctx, callback, context_this, (DISPATCH_METHOD as WORD), ARRAY_SIZE(args), args, &res);
//         jsval_release(value);
//         if(FAILED(hres))
//             goto done;
//
//         hres = to_boolean(res, &boolval);
//         jsval_release(res);
//         if(FAILED(hres))
//             goto done;
//         if(!boolval) {
//             ret = FALSE;
//             break;
//         }
//     }
//
//     if(r)
//         *r = jsval_bool(ret);
//     hres = S_OK;
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_filter(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t context_this = jsval_undefined();
//     jsval_t value, args[3], res;
//     unsigned length, i, j = 0;
//     jsdisp_t *jsthis, *arr;
//     IDispatch *callback;
//     HRESULT hres;
//     BOOL boolval;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     /* FIXME: check IsCallable */
//     if(!argc || !is_object_instance(argv[0])) {
//         FIXME("Invalid arg %s\n", debugstr_jsval(argc ? argv[0] : jsval_undefined()));
//         hres = E_INVALIDARG;
//         goto done;
//     }
//     callback = get_object(argv[0]);
//
//     if(argc > 1)
//         context_this = argv[1];
//
//     hres = create_array(ctx, 0, &arr);
//     if(FAILED(hres))
//         goto done;
//
//     for(i = 0; i < length; i++) {
//         hres = jsdisp_get_idx(jsthis, i, &value);
//         if(FAILED(hres)) {
//             if(hres == DISP_E_UNKNOWNNAME) {
//                 hres = S_OK;
//                 continue;
//             }
//             break;
//         }
//         args[0] = value;
//         args[1] = jsval_number(i);
//         args[2] = jsval_obj(jsthis);
//         hres = disp_call_value(ctx, callback, context_this, (DISPATCH_METHOD as WORD), ARRAY_SIZE(args), args, &res);
//         if(SUCCEEDED(hres)) {
//             hres = to_boolean(res, &boolval);
//             jsval_release(res);
//             if(SUCCEEDED(hres) && boolval)
//                 hres = jsdisp_propput_idx(arr, j++, value);
//         }
//         jsval_release(value);
//         if(FAILED(hres))
//             break;
//     }
//
//     if(FAILED(hres)) {
//         jsdisp_release(arr);
//         goto done;
//     }
//     set_length(arr, j);
//
//     if(r)
//         *r = jsval_obj(arr);
//     else
//         jsdisp_release(arr);
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_forEach(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t context_this = jsval_undefined();
//     jsval_t value, args[3], res;
//     IDispatch *callback;
//     jsdisp_t *jsthis;
//     unsigned length, i;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     /* Fixme check IsCallable */
//     if(!argc || !is_object_instance(argv[0])) {
//         FIXME("Invalid arg %s\n", debugstr_jsval(argc ? argv[0] : jsval_undefined()));
//         hres = E_INVALIDARG;
//         goto done;
//     }
//     callback = get_object(argv[0]);
//
//     if(argc > 1)
//         context_this = argv[1];
//
//     for(i = 0; i < length; i++) {
//         hres = jsdisp_get_idx(jsthis, i, &value);
//         if(hres == DISP_E_UNKNOWNNAME)
//             continue;
//         if(FAILED(hres))
//             goto done;
//
//         args[0] = value;
//         args[1] = jsval_number(i);
//         args[2] = jsval_obj(jsthis);
//         hres = disp_call_value(ctx, callback, context_this, (DISPATCH_METHOD as WORD), ARRAY_SIZE(args), args, &res);
//         jsval_release(value);
//         if(FAILED(hres))
//             goto done;
//         jsval_release(res);
//     }
//
//     if(r) *r = jsval_undefined();
//     hres = S_OK;
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_indexOf(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis;
//     unsigned length, i, from = 0;
//     jsval_t search, value;
//     BOOL eq;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//     if(!length) {
//         if(r) *r = jsval_number(-1);
//         goto done;
//     }
//
//     search = argc ? argv[0] : jsval_undefined();
//
//     if(argc > 1) {
//         double from_arg;
//
//         hres = to_integer(ctx, argv[1], &from_arg);
//         if(FAILED(hres))
//             goto done;
//
//         if(from_arg >= 0)
//             from = min(from_arg, length);
//         else
//             from = max(from_arg + length, 0);
//     }
//
//     for(i = from; i < length; i++) {
//         hres = jsdisp_get_idx(jsthis, i, &value);
//         if(hres == DISP_E_UNKNOWNNAME)
//             continue;
//         if(FAILED(hres))
//             goto done;
//
//         hres = jsval_strict_equal(value, search, &eq);
//         jsval_release(value);
//         if(FAILED(hres))
//             goto done;
//         if(eq) {
//             if(r) *r = jsval_number(i);
//             goto done;
//         }
//     }
//
//     if(r) *r = jsval_number(-1);
//     hres = S_OK;
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_lastIndexOf(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t search, value;
//     unsigned i, length;
//     jsdisp_t *jsthis;
//     HRESULT hres;
//     BOOL eq;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//     if(!length)
//         goto notfound;
//
//     search = argc ? argv[0] : jsval_undefined();
//
//     i = length - 1;
//     if(argc > 1) {
//         double from_arg;
//
//         hres = to_integer(ctx, argv[1], &from_arg);
//         if(FAILED(hres))
//             goto done;
//
//         if(from_arg >= 0.0)
//             i = min(from_arg, i);
//         else {
//             from_arg += length;
//             if(from_arg < 0.0)
//                 goto notfound;
//             i = from_arg;
//         }
//     }
//
//     do {
//         hres = jsdisp_get_idx(jsthis, i, &value);
//         if(hres == DISP_E_UNKNOWNNAME)
//             continue;
//         if(FAILED(hres))
//             goto done;
//
//         hres = jsval_strict_equal(value, search, &eq);
//         jsval_release(value);
//         if(FAILED(hres))
//             goto done;
//         if(eq) {
//             if(r) *r = jsval_number(i);
//             goto done;
//         }
//     } while(i--);
//
// notfound:
//     if(r) *r = jsval_number(-1);
//     hres = S_OK;
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_map(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsval_t context_this = jsval_undefined();
//     jsval_t callback_args[3], mapped_value;
//     jsdisp_t *jsthis, *array;
//     IDispatch *callback;
//     UINT32 length, k;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres)) {
//         FIXME("Could not get length\n");
//         return hres;
//     }
//
//     /* FIXME: check IsCallable */
//     if(!argc || !is_object_instance(argv[0])) {
//         FIXME("Invalid arg %s\n", debugstr_jsval(argc ? argv[0] : jsval_undefined()));
//         hres = E_INVALIDARG;
//         goto done;
//     }
//     callback = get_object(argv[0]);
//
//     if(argc > 1)
//         context_this = argv[1];
//
//     hres = create_array(ctx, 0, &array);
//     if(FAILED(hres))
//         goto done;
//
//     for(k = 0; k < length; k++) {
//         hres = jsdisp_get_idx(jsthis, k, &callback_args[0]);
//         if(hres == DISP_E_UNKNOWNNAME) {
//             hres = S_OK;
//             continue;
//         }
//         if(FAILED(hres))
//             break;
//
//         callback_args[1] = jsval_number(k);
//         callback_args[2] = jsval_obj(jsthis);
//         hres = disp_call_value(ctx, callback, context_this, (DISPATCH_METHOD as WORD), 3, callback_args, &mapped_value);
//         jsval_release(callback_args[0]);
//         if(FAILED(hres))
//             break;
//
//         hres = jsdisp_propput_idx(array, k, mapped_value);
//         if(FAILED(hres))
//             break;
//     }
//
//     if(SUCCEEDED(hres) && r)
//         *r = jsval_obj(array);
//     else
//         jsdisp_release(array);
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_reduce(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsval_t callback_args[4], acc, new_acc;
//     BOOL have_value = FALSE;
//     IDispatch *callback;
//     jsdisp_t *jsthis;
//     UINT32 length, k;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres)) {
//         FIXME("Could not get length\n");
//         return hres;
//     }
//
//     /* Fixme check IsCallable */
//     if(!argc || !is_object_instance(argv[0])) {
//         FIXME("Invalid arg %s\n", debugstr_jsval(argc ? argv[0] : jsval_undefined()));
//         hres = E_INVALIDARG;
//         goto done;
//     }
//     callback = get_object(argv[0]);
//
//     if(argc > 1) {
//         have_value = TRUE;
//         hres = jsval_copy(argv[1], &acc);
//         if(FAILED(hres))
//             goto done;
//     }
//
//     for(k = 0; k < length; k++) {
//         hres = jsdisp_get_idx(jsthis, k, &callback_args[1]);
//         if(hres == DISP_E_UNKNOWNNAME) {
//             hres = S_OK;
//             continue;
//         }
//         if(FAILED(hres))
//             break;
//
//         if(!have_value) {
//             have_value = TRUE;
//             acc = callback_args[1];
//             continue;
//         }
//
//         callback_args[0] = acc;
//         callback_args[2] = jsval_number(k);
//         callback_args[3] = jsval_obj(jsthis);
//         hres = disp_call_value(ctx, callback, jsval_undefined(), (DISPATCH_METHOD as WORD), ARRAY_SIZE(callback_args), callback_args, &new_acc);
//         jsval_release(callback_args[1]);
//         if(FAILED(hres))
//             break;
//
//         jsval_release(acc);
//         acc = new_acc;
//     }
//
//     if(SUCCEEDED(hres) && !have_value) {
//         WARN("No array element\n");
//         hres = JS_E_INVALID_ACTION;
//     }
//
//     if(SUCCEEDED(hres) && r)
//         *r = acc;
//     else if(have_value)
//         jsval_release(acc);
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static HRESULT Array_some(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t context_this = jsval_undefined();
//     jsval_t value, args[3], res;
//     BOOL boolval, ret = FALSE;
//     IDispatch *callback;
//     unsigned length, i;
//     jsdisp_t *jsthis;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     /* FIXME: check IsCallable */
//     if(!argc || !is_object_instance(argv[0])) {
//         FIXME("Invalid arg %s\n", debugstr_jsval(argc ? argv[0] : jsval_undefined()));
//         hres = E_INVALIDARG;
//         goto done;
//     }
//     callback = get_object(argv[0]);
//
//     if(argc > 1)
//         context_this = argv[1];
//
//     for(i = 0; i < length; i++) {
//         hres = jsdisp_get_idx(jsthis, i, &value);
//         if(FAILED(hres)) {
//             if(hres == DISP_E_UNKNOWNNAME)
//                 continue;
//             goto done;
//         }
//         args[0] = value;
//         args[1] = jsval_number(i);
//         args[2] = jsval_obj(jsthis);
//         hres = disp_call_value(ctx, callback, context_this, (DISPATCH_METHOD as WORD), ARRAY_SIZE(args), args, &res);
//         jsval_release(value);
//         if(FAILED(hres))
//             goto done;
//
//         hres = to_boolean(res, &boolval);
//         jsval_release(res);
//         if(FAILED(hres))
//             goto done;
//         if(boolval) {
//             ret = TRUE;
//             break;
//         }
//     }
//
//     if(r)
//         *r = jsval_bool(ret);
//     hres = S_OK;
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    15.4.4.13 */
// static HRESULT Array_unshift(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis;
//     WCHAR buf[14], *buf_end, *str;
//     UINT32 i, length;
//     jsval_t val;
//     DISPID id;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_length(ctx, vthis, &jsthis, &length);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc) {
//         buf_end = buf + ARRAY_SIZE(buf)-1;
//         *buf_end-- = 0;
//         i = length;
//
//         while(i--) {
//             str = idx_to_str(i, buf_end);
//
//             hres = jsdisp_get_id(jsthis, str, 0, &id);
//             if(SUCCEEDED(hres)) {
//                 hres = jsdisp_propget(jsthis, id, &val);
//                 if(FAILED(hres))
//                     goto done;
//
//                 hres = jsdisp_propput_idx(jsthis, i+argc, val);
//                 jsval_release(val);
//             }else if(hres == DISP_E_UNKNOWNNAME) {
//                 hres = IDispatchEx_DeleteMemberByDispID(to_dispex(jsthis), id);
//             }
//         }
//
//         if(FAILED(hres))
//             goto done;
//     }
//
//     for(i=0; i<argc; i++) {
//         hres = jsdisp_propput_idx(jsthis, i, argv[i]);
//         if(FAILED(hres))
//             goto done;
//     }
//
//     if(argc) {
//         length += argc;
//         hres = set_length(jsthis, length);
//         if(FAILED(hres))
//             goto done;
//     }
//
//     if(r)
//         *r = ctx->version < 2 ? jsval_undefined() : jsval_number(length as f64);
//     hres = S_OK;
// done:
//     jsdisp_release(jsthis);
//     return hres;
// }
//
// static void Array_on_put(jsdisp_t *dispex, const WCHAR *name)
// {
//     ArrayInstance *array = array_from_jsdisp(dispex);
//     const WCHAR *ptr = name;
//     DWORD id = 0;
//
//     if(!is_digit(*ptr))
//         return;
//
//     while(*ptr && is_digit(*ptr)) {
//         id = id*10 + (*ptr-'0');
//         ptr++;
//     }
//
//     if(*ptr)
//         return;
//
//     if(id >= array->length)
//         array->length = id+1;
// }
//
// static const builtin_prop_t Array_props[] = {
//     {L"concat",                Array_concat,               PROPF_METHOD|1},
//     {L"every",                 Array_every,                PROPF_METHOD|PROPF_ES5|1},
//     {L"filter",                Array_filter,               PROPF_METHOD|PROPF_ES5|1},
//     {L"forEach",               Array_forEach,              PROPF_METHOD|PROPF_ES5|1},
//     {L"indexOf",               Array_indexOf,              PROPF_METHOD|PROPF_ES5|1},
//     {L"join",                  Array_join,                 PROPF_METHOD|1},
//     {L"lastIndexOf",           Array_lastIndexOf,          PROPF_METHOD|PROPF_ES5|1},
//     {L"length",                NULL,0,                     Array_get_length, Array_set_length},
//     {L"map",                   Array_map,                  PROPF_METHOD|PROPF_ES5|1},
//     {L"pop",                   Array_pop,                  PROPF_METHOD},
//     {L"push",                  Array_push,                 PROPF_METHOD|1},
//     {L"reduce",                Array_reduce,               PROPF_METHOD|PROPF_ES5|1},
//     {L"reverse",               Array_reverse,              PROPF_METHOD},
//     {L"shift",                 Array_shift,                PROPF_METHOD},
//     {L"slice",                 Array_slice,                PROPF_METHOD|2},
//     {L"some",                  Array_some,                 PROPF_METHOD|PROPF_ES5|1},
//     {L"sort",                  Array_sort,                 PROPF_METHOD|1},
//     {L"splice",                Array_splice,               PROPF_METHOD|2},
//     {L"toLocaleString",        Array_toLocaleString,       PROPF_METHOD},
//     {L"toString",              Array_toString,             PROPF_METHOD},
//     {L"unshift",               Array_unshift,              PROPF_METHOD|1},
// };
//
// static const builtin_info_t Array_info = {
//     .class      = JSCLASS_ARRAY,
//     .props_cnt  = ARRAY_SIZE(Array_props),
//     .props      = Array_props,
//     .on_put     = Array_on_put,
// };
//
// static const builtin_prop_t ArrayInst_props[] = {
//     {L"length",                NULL,0,                     Array_get_length, Array_set_length}
// };
//
// static const builtin_info_t ArrayInst_info = {
//     .class      = JSCLASS_ARRAY,
//     .props_cnt  = ARRAY_SIZE(ArrayInst_props),
//     .props      = ArrayInst_props,
//     .on_put     = Array_on_put,
// };
//
// /* ECMA-262 5.1 Edition    15.4.3.2 */
// static HRESULT ArrayConstr_isArray(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *obj;
//
//     TRACE("\n");
//
//     if(!argc || !is_object_instance(argv[0])) {
//         if(r) *r = jsval_bool(FALSE);
//         return S_OK;
//     }
//
//     obj = to_jsdisp(get_object(argv[0]));
//     if(r) *r = jsval_bool(obj && is_class(obj, JSCLASS_ARRAY));
//     return S_OK;
// }
//
// static HRESULT ArrayConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *obj;
//     DWORD i;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     switch(flags) {
//     case (DISPATCH_METHOD as WORD):
//     case DISPATCH_CONSTRUCT: {
//         if(argc == 1 && is_number(argv[0])) {
//             double n = get_number(argv[0]);
//
//             if(n < 0 || !is_int32(n))
//                 return JS_E_INVALID_LENGTH;
//             if(!r)
//                 return S_OK;
//
//             hres = create_array(ctx, n, &obj);
//             if(FAILED(hres))
//                 return hres;
//
//             *r = jsval_obj(obj);
//             return S_OK;
//         }
//
//         if(!r)
//             return S_OK;
//         hres = create_array(ctx, argc, &obj);
//         if(FAILED(hres))
//             return hres;
//
//         for(i=0; i < argc; i++) {
//             hres = jsdisp_propput_idx(obj, i, argv[i]);
//             if(FAILED(hres))
//                 break;
//         }
//         if(FAILED(hres)) {
//             jsdisp_release(obj);
//             return hres;
//         }
//
//         *r = jsval_obj(obj);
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
// static HRESULT alloc_array(script_ctx_t *ctx, jsdisp_t *object_prototype, ArrayInstance **ret)
// {
//     ArrayInstance *array;
//     HRESULT hres;
//
//     array = calloc(1, sizeof(ArrayInstance));
//     if(!array)
//         return E_OUTOFMEMORY;
//
//     if(object_prototype)
//         hres = init_dispex(&array->dispex, ctx, &Array_info, object_prototype);
//     else
//         hres = init_dispex_from_constr(&array->dispex, ctx, &ArrayInst_info, ctx->array_constr);
//
//     if(FAILED(hres)) {
//         free(array);
//         return hres;
//     }
//
//     *ret = array;
//     return S_OK;
// }
//
// static const builtin_prop_t ArrayConstr_props[] = {
//     {L"isArray",    ArrayConstr_isArray,    PROPF_ES5|PROPF_METHOD|1}
// };
//
// static const builtin_info_t ArrayConstr_info = {
//     .class     = JSCLASS_FUNCTION,
//     .call      = Function_value,
//     .props_cnt = ARRAY_SIZE(ArrayConstr_props),
//     .props     = ArrayConstr_props,
// };
//
// HRESULT create_array_constr(script_ctx_t *ctx, jsdisp_t *object_prototype, jsdisp_t **ret)
// {
//     ArrayInstance *array;
//     HRESULT hres;
//
//     hres = alloc_array(ctx, object_prototype, &array);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_constructor(ctx, ArrayConstr_value, L"Array", &ArrayConstr_info, PROPF_CONSTR|1, &array->dispex, ret);
//
//     jsdisp_release(&array->dispex);
//     return hres;
// }
//
// HRESULT create_array(script_ctx_t *ctx, DWORD length, jsdisp_t **ret)
// {
//     ArrayInstance *array;
//     HRESULT hres;
//
//     hres = alloc_array(ctx, NULL, &array);
//     if(FAILED(hres))
//         return hres;
//
//     array->length = length;
//
//     *ret = &array->dispex;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
