// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::array::create_array;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_1FE875E3C67A: [u16; 10] = [0x006Cu16, 0x0061, 0x0073, 0x0074, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_4F8320D91E97: [u16; 2] = [0x0030u16, 0x0000];
pub static RUSTCONV_WSTR_89AF3C899F9B: [u16; 6] = [0x0069u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_E915AB65F974: [u16; 6] = [0x0069u16, 0x006E, 0x0064, 0x0065, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_F3B1D6E1FA32: [u16; 7] = [0x0052u16, 0x0065, 0x0067, 0x0045, 0x0078, 0x0070, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_0012EC329FD3: [u16; 3] = [0x0024u16, 0x0033, 0x0000];
pub static RUSTCONV_C2R_WSTR_1FE875E3C67A: [u16; 10] = [0x006Cu16, 0x0061, 0x0073, 0x0074, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078, 0x0000];
pub static RUSTCONV_C2R_WSTR_2A0673AE17F4: [u16; 11] = [
    0x0069u16, 0x0067, 0x006E, 0x006F, 0x0072, 0x0065, 0x0043, 0x0061, 0x0073, 0x0065,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_2E318E2C06B6: [u16; 3] = [0x0024u16, 0x0036, 0x0000];
pub static RUSTCONV_C2R_WSTR_3C16A70CA8BF: [u16; 3] = [0x0024u16, 0x0039, 0x0000];
pub static RUSTCONV_C2R_WSTR_448B4ABA85DB: [u16; 13] = [
    0x0072u16, 0x0069, 0x0067, 0x0068, 0x0074, 0x0043, 0x006F, 0x006E, 0x0074, 0x0065,
    0x0078, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_749ACEB0C257: [u16; 3] = [0x0024u16, 0x0037, 0x0000];
pub static RUSTCONV_C2R_WSTR_755593CE8625: [u16; 3] = [0x0024u16, 0x0038, 0x0000];
pub static RUSTCONV_C2R_WSTR_8E873DBAC041: [u16; 10] = [0x006Du16, 0x0075, 0x006C, 0x0074, 0x0069, 0x006C, 0x0069, 0x006E, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_9FA055600B88: [u16; 3] = [0x0024u16, 0x0035, 0x0000];
pub static RUSTCONV_C2R_WSTR_A4DFD3B0E86E: [u16; 3] = [0x0024u16, 0x0031, 0x0000];
pub static RUSTCONV_C2R_WSTR_AB3681E84239: [u16; 5] = [0x0065u16, 0x0078, 0x0065, 0x0063, 0x0000];
pub static RUSTCONV_C2R_WSTR_ACF934122433: [u16; 5] = [0x0074u16, 0x0065, 0x0073, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_C069FD44C00B: [u16; 7] = [0x0073u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_D598DE887B13: [u16; 3] = [0x0024u16, 0x0032, 0x0000];
pub static RUSTCONV_C2R_WSTR_F1C8FACDEDCC: [u16; 3] = [0x0024u16, 0x0034, 0x0000];
pub static RUSTCONV_C2R_WSTR_F828CDF9FD73: [u16; 12] = [
    0x006Cu16, 0x0065, 0x0066, 0x0074, 0x0043, 0x006F, 0x006E, 0x0074, 0x0065, 0x0078,
    0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_FFF0D5438965: [u16; 7] = [0x0067u16, 0x006C, 0x006F, 0x0062, 0x0061, 0x006C, 0x0000];

static mut RegExp_props: [builtin_prop_t; 8] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_AB3681E84239.as_ptr() as *const WCHAR,
            invoke: Some(
                RegExp_exec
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
            name: RUSTCONV_C2R_WSTR_FFF0D5438965.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_global
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_2A0673AE17F4.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_ignoreCase
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_1FE875E3C67A.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_lastIndex
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                RegExp_set_lastIndex
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_8E873DBAC041.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_multiline
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_C069FD44C00B.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_source
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_ACF934122433.as_ptr() as *const WCHAR,
            invoke: Some(
                RegExp_test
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
            name: RUSTCONV_C2R_WSTR_BA604A4F9B54.as_ptr() as *const WCHAR,
            invoke: Some(
                RegExp_toString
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

static mut RegExp_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_REGEXP,
        call: Some(
            RegExp_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 8]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const RegExp_props as *const builtin_prop_t,
        destructor: Some(RegExp_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
            RegExp_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut RegExpInst_props: [builtin_prop_t; 5] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_FFF0D5438965.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_global
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_2A0673AE17F4.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_ignoreCase
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_1FE875E3C67A.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_lastIndex
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                RegExp_set_lastIndex
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_8E873DBAC041.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_multiline
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_C069FD44C00B.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExp_get_source
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
    ]
};

static mut RegExpInst_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_REGEXP,
        call: Some(
            RegExp_value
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
        props: &raw const RegExpInst_props as *const builtin_prop_t,
        destructor: Some(RegExp_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
            RegExp_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut RegExpConstr_props: [builtin_prop_t; 11] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_A4DFD3B0E86E.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_idx1
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_D598DE887B13.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_idx2
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_0012EC329FD3.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_idx3
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_F1C8FACDEDCC.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_idx4
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_9FA055600B88.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_idx5
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_2E318E2C06B6.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_idx6
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_749ACEB0C257.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_idx7
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_755593CE8625.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_idx8
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_3C16A70CA8BF.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_idx9
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_F828CDF9FD73.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_leftContext
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_448B4ABA85DB.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                RegExpConstr_get_rightContext
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                builtin_set_const
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
    ]
};

static mut RegExpConstr_info: builtin_info_t = builtin_info_t {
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
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 11]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const RegExpConstr_props as *const builtin_prop_t,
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
pub struct RegExpInstance {
    pub dispex: jsdisp_t,
    pub jsregexp: *mut regexp_t,
    pub str: *mut jsstr_t,
    pub last_index: i32,
    pub last_index_val: jsval_t,
}
unsafe extern "C" fn regexp_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut RegExpInstance {
    (jsdisp as *mut u8).sub(core::mem::offset_of!(RegExpInstance, dispex)) as *mut RegExpInstance
}
unsafe extern "C" fn regexp_this(vthis: jsval_t) -> *mut RegExpInstance {
    let jsdisp: *mut jsdisp_t = if is_object_instance(vthis) != 0 {
        to_jsdisp(get_object(vthis))
    } else {
        core::ptr::null_mut()
    };
    if !jsdisp.is_null() && is_class(jsdisp, JSCLASS_REGEXP) != 0 {
        regexp_from_jsdisp(jsdisp)
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn set_last_index(This: *mut RegExpInstance, last_index: DWORD) {
    (*This).last_index = last_index as INT;
    jsval_release((*This).last_index_val);
    (*This).last_index_val = jsval_number(last_index as f64);
}
unsafe extern "C" fn do_regexp_match_next(ctx: *mut script_ctx_t, regexp: *mut RegExpInstance, rem_flags: DWORD, jsstr: *mut jsstr_t, str: *const WCHAR, ret: *mut match_state_t) -> HRESULT {
    let mut hres: HRESULT;
    hres = regexp_execute(
        (*regexp).jsregexp,
        ctx as *mut core::ffi::c_void,
        &raw mut (*ctx).tmp_heap,
        str,
        jsstr_length(jsstr) as DWORD,
        ret,
    );
    if hres < 0 {
        return hres;
    }
    if hres == S_FALSE {
        if (rem_flags & REM_RESET_INDEX) != 0 {
            set_last_index(regexp, 0);
        }
        return S_FALSE;
    }

    if (rem_flags & REM_NO_CTX_UPDATE) == 0 && (*ctx).last_match != jsstr {
        jsstr_release((*ctx).last_match);
        (*ctx).last_match = jsstr_addref(jsstr);
    }

    if (rem_flags & REM_NO_CTX_UPDATE) == 0 {
        let n: DWORD = min!(ARRAY_SIZE!((*ctx).match_parens) as DWORD, (*ret).paren_count as DWORD);
        let mut i: DWORD = 0;

        while i < n {
            if (*(*ret).parens.as_ptr().add(i as usize)).index == -(1) {
                (*ctx).match_parens[i as usize].index = 0;
                (*ctx).match_parens[i as usize].length = 0;
            } else {
                (*ctx).match_parens[i as usize].index = (*(*ret).parens.as_ptr().add(i as usize)).index as _;
                (*ctx).match_parens[i as usize].length = (*(*ret).parens.as_ptr().add(i as usize)).length as _;
            }
            i += 1;
        }

        if (n as usize) < ARRAY_SIZE!((*ctx).match_parens) as usize {
            memset(
                (*ctx).match_parens.as_mut_ptr().add(n as usize) as *mut core::ffi::c_void,
                0,
                core::mem::size_of_val(&(*ctx).match_parens)
                    - (n as usize) * core::mem::size_of::<match_result_t>(),
            );
        }
    }

    set_last_index(regexp, (*ret).cp.offset_from(str) as DWORD);

    if (rem_flags & REM_NO_CTX_UPDATE) == 0 {
        (*ctx).last_match_index = ((*ret).cp.offset_from(str) as i64 - (*ret).match_len as i64) as DWORD;
        (*ctx).last_match_length = (*ret).match_len as _;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn regexp_match_next(ctx: *mut script_ctx_t, dispex: *mut jsdisp_t, rem_flags: DWORD, jsstr: *mut jsstr_t, ret: *mut *mut match_state_t) -> HRESULT {
    let regexp: *mut RegExpInstance = regexp_from_jsdisp(dispex);
    let mut match_: *mut match_state_t = core::ptr::null_mut::<match_state_t>();
    let mut mark: *mut heap_pool_t = core::ptr::null_mut::<heap_pool_t>();
    let mut str: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut hres: HRESULT;

    if (rem_flags & REM_CHECK_GLOBAL) != 0
        && ((*(*regexp).jsregexp).flags as core::ffi::c_int & (REG_GLOB as i32)) == 0
    {
        if (rem_flags & REM_ALLOC_RESULT) != 0 {
            *ret = core::ptr::null_mut::<match_state_t>();
        }
        return S_FALSE;
    }

    str = jsstr_flatten(jsstr);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    if (rem_flags & REM_ALLOC_RESULT) != 0 {
        match_ = alloc_match_state((*regexp).jsregexp, core::ptr::null_mut::<heap_pool_t>(), str);
        if match_.is_null() {
            return E_OUTOFMEMORY;
        }
        *ret = match_;
    }

    mark = heap_pool_mark(core::ptr::addr_of_mut!((*ctx).tmp_heap));

    if (rem_flags & REM_NO_PARENS) != 0 {
        match_ = alloc_match_state((*regexp).jsregexp, core::ptr::addr_of_mut!((*ctx).tmp_heap), core::ptr::null::<WCHAR>());
        if match_.is_null() {
            heap_pool_clear(mark);
            return E_OUTOFMEMORY;
        }
        (*match_).cp = (**ret).cp;
        (*match_).match_len = (**ret).match_len;
    } else {
        match_ = *ret;
    }

    hres = do_regexp_match_next(ctx, regexp, rem_flags, jsstr, str, match_);

    if (rem_flags & REM_NO_PARENS) != 0 {
        (**ret).cp = (*match_).cp;
        (**ret).match_len = (*match_).match_len;
    }

    heap_pool_clear(mark);

    if hres != S_OK && (rem_flags & REM_ALLOC_RESULT) != 0 {
        free(match_ as *mut core::ffi::c_void);
        *ret = core::ptr::null_mut::<match_state_t>();
    }

    hres
}
unsafe extern "C" fn regexp_match(ctx: *mut script_ctx_t, dispex: *mut jsdisp_t, jsstr: *mut jsstr_t, gflag: BOOL, match_result: *mut *mut match_result_t, result_cnt: *mut DWORD) -> HRESULT {
    let This: *mut RegExpInstance = regexp_from_jsdisp(dispex);
    let mut ret: *mut match_result_t = core::ptr::null_mut();
    let mut result: *mut match_state_t;
    let mut i: DWORD = 0;
    let mut ret_size: DWORD = 0;
    let mut mark: *mut heap_pool_t;
    let mut str: *const WCHAR;
    let mut hres: HRESULT = core::mem::zeroed();

    mark = heap_pool_mark(core::ptr::addr_of_mut!((*ctx).tmp_heap));

    str = jsstr_flatten(jsstr);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    result = alloc_match_state((*This).jsregexp, core::ptr::addr_of_mut!((*ctx).tmp_heap), str);
    if result.is_null() {
        heap_pool_clear(mark);
        return E_OUTOFMEMORY;
    }

    while 1 != 0 {
        hres = do_regexp_match_next(ctx, This, 0, jsstr, str, result);
        if hres == S_FALSE {
            hres = S_OK;
            break;
        }

        if hres < 0 {
            break;
        }

        if ret_size == i {
            if !ret.is_null() {
                let old_ret: *mut match_result_t = ret;
                ret_size <<= 1;
                ret = realloc(
                    old_ret as *mut core::ffi::c_void,
                    (ret_size as usize).wrapping_mul(core::mem::size_of::<match_result_t>()),
                ) as *mut match_result_t;
                if ret.is_null() {
                    free(old_ret as *mut core::ffi::c_void);
                }
            } else {
                ret_size = 4;
                ret = malloc(
                    (ret_size as usize).wrapping_mul(core::mem::size_of::<match_result_t>()),
                ) as *mut match_result_t;
            }
            if ret.is_null() {
                hres = E_OUTOFMEMORY;
                break;
            }
        }

        (*ret.offset(i as isize)).index = (((*result).cp.offset_from(str) as i64)
            - ((*result).match_len as i64)) as DWORD;
        let fresh = i;
        i = i.wrapping_add(1);
        (*ret.offset(fresh as isize)).length = (*result).match_len;

        if (*result).match_len == 0 {
            (*result).cp = (*result).cp.offset(1);
        }

        if gflag == 0 && ((((*(*This).jsregexp).flags as DWORD) & (REG_GLOB as DWORD)) == 0) {
            hres = S_OK;
            break;
        }
    }

    heap_pool_clear(mark);
    if hres < 0 {
        free(ret as *mut core::ffi::c_void);
        return hres;
    }

    *match_result = ret;
    *result_cnt = i;
    return S_OK;
}
unsafe extern "C" fn RegExp_get_source(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    *r = jsval_string(jsstr_addref((*regexp_from_jsdisp(jsthis)).str));
    return S_OK;
}
unsafe extern "C" fn RegExp_get_global(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    *r = jsval_bool(((*(*regexp_from_jsdisp(jsthis)).jsregexp).flags as core::ffi::c_int & (REG_GLOB as i32) != 0) as core::ffi::c_int);
    return S_OK;
}
unsafe extern "C" fn RegExp_get_ignoreCase(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    *r = jsval_bool(
        (((*(*regexp_from_jsdisp(jsthis)).jsregexp).flags & (REG_FOLD as u16)) != 0)
            as ::core::ffi::c_int,
    );
    return S_OK;
}
unsafe extern "C" fn RegExp_get_multiline(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    *r = jsval_bool(((*(*regexp_from_jsdisp(jsthis)).jsregexp).flags as core::ffi::c_int & (REG_MULTILINE as i32) != 0) as core::ffi::c_int);
    return S_OK;
}
unsafe extern "C" fn index_from_val(ctx: *mut script_ctx_t, v: jsval_t) -> INT {
    let mut n: f64 = 0.0;
    let mut hres: HRESULT;
    hres = to_number(ctx, v, &raw mut n);
    if hres < 0 {
        return 0;
    }
    n = floor(n);
    return (if is_int32(n) != 0 { n } else { 0 as f64 }) as INT;
}
unsafe extern "C" fn RegExp_get_lastIndex(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let regexp: *mut RegExpInstance = regexp_from_jsdisp(jsthis);

    return jsval_copy((*regexp).last_index_val, r);
}
unsafe extern "C" fn RegExp_set_lastIndex(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, value: jsval_t) -> HRESULT {
    let regexp: *mut RegExpInstance = regexp_from_jsdisp(jsthis);
    let mut hres: HRESULT;

    jsval_release((*regexp).last_index_val);
    hres = jsval_copy(value, core::ptr::addr_of_mut!((*regexp).last_index_val));
    if hres < 0 {
        return hres;
    }

    (*regexp).last_index = index_from_val(ctx, value);
    return S_OK;
}
unsafe extern "C" fn RegExp_toString(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut regexp: *mut RegExpInstance;
    let mut len: core::ffi::c_uint;
    let mut f: core::ffi::c_uint;
    let mut ret: *mut jsstr_t;
    let mut ptr: *mut WCHAR = core::ptr::null_mut();

    regexp = regexp_this(vthis);
    if regexp.is_null() {
        WARN!(b"Not a RegExp\n\0".as_ptr() as PCHAR);
        return JS_E_REGEXP_EXPECTED;
    }

    if r.is_null() {
        return S_OK;
    }

    len = jsstr_length((*regexp).str).wrapping_add(2);

    f = (*(*regexp).jsregexp).flags as core::ffi::c_uint;
    if f & REG_FOLD as core::ffi::c_uint != 0 {
        len = len.wrapping_add(1);
    }
    if f & REG_GLOB as core::ffi::c_uint != 0 {
        len = len.wrapping_add(1);
    }
    if f & REG_MULTILINE as core::ffi::c_uint != 0 {
        len = len.wrapping_add(1);
    }

    ret = jsstr_alloc_buf(len, core::ptr::addr_of_mut!(ptr));
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    *ptr = '/' as WCHAR;
    ptr = ptr.add(1);
    ptr = ptr.add(jsstr_flush((*regexp).str, ptr) as usize);
    *ptr = '/' as WCHAR;
    ptr = ptr.add(1);

    if f & REG_FOLD as core::ffi::c_uint != 0 {
        *ptr = 'i' as WCHAR;
        ptr = ptr.add(1);
    }
    if f & REG_GLOB as core::ffi::c_uint != 0 {
        *ptr = 'g' as WCHAR;
        ptr = ptr.add(1);
    }
    if f & REG_MULTILINE as core::ffi::c_uint != 0 {
        *ptr = 'm' as WCHAR;
        ptr = ptr.add(1);
    }

    *r = jsval_string(ret);
    S_OK
}
unsafe extern "C" fn create_match_array(
    ctx: *mut script_ctx_t,
    input_str: *mut jsstr_t,
    result: *const match_state_t,
    ret: *mut *mut IDispatch,
) -> HRESULT {
    let mut input: *const WCHAR = core::ptr::null();
    let mut array: *mut jsdisp_t = core::ptr::null_mut();
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut i: DWORD;
    let mut hres: HRESULT = S_OK;

    input = jsstr_flatten(input_str);
    if input.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = create_array(ctx, (*result).paren_count + 1, &raw mut array);
    if hres < 0 {
        return hres;
    }

    i = 0;
    while i < (*result).paren_count {
        let val: jsval_t;

        if (*(*result).parens.as_ptr().add(i as usize)).index != -1 {
            str = jsstr_substr(
                input_str,
                (*(*result).parens.as_ptr().add(i as usize)).index as core::ffi::c_uint,
                (*(*result).parens.as_ptr().add(i as usize)).length as core::ffi::c_uint,
            );
            if str.is_null() {
                hres = E_OUTOFMEMORY;
                break;
            }
            val = jsval_string(str);
        } else if (*ctx).version < SCRIPTLANGUAGEVERSION_ES5 {
            val = jsval_string(jsstr_empty());
        } else {
            val = jsval_undefined();
        }

        hres = jsdisp_propput_idx(array, i + 1, val);
        jsval_release(val);
        if hres < 0 {
            break;
        }
        i += 1;
    }

    while hres >= 0 {
        hres = jsdisp_propput_name(
            array,
            RUSTCONV_WSTR_E915AB65F974.as_ptr(),
            jsval_number(
                ((*result).cp.offset_from(input) as core::ffi::c_longlong
                    - (*result).match_len as core::ffi::c_longlong)
                    as core::ffi::c_double,
            ),
        );
        if hres < 0 {
            break;
        }

        hres = jsdisp_propput_name(
            array,
            RUSTCONV_WSTR_1FE875E3C67A.as_ptr(),
            jsval_number(
                (*result).cp.offset_from(input) as core::ffi::c_longlong as core::ffi::c_double,
            ),
        );
        if hres < 0 {
            break;
        }

        hres = jsdisp_propput_name(array, RUSTCONV_WSTR_89AF3C899F9B.as_ptr(), jsval_string(input_str));
        if hres < 0 {
            break;
        }

        str = jsstr_alloc_len(
            (*result).cp.offset(-((*result).match_len as isize)),
            (*result).match_len as core::ffi::c_uint,
        );
        if str.is_null() {
            hres = E_OUTOFMEMORY;
            break;
        }
        hres = jsdisp_propput_name(array, RUSTCONV_WSTR_4F8320D91E97.as_ptr(), jsval_string(str));
        jsstr_release(str);
        break;
    }

    if hres < 0 {
        jsdisp_release(array);
        return hres;
    }

    *ret = to_disp(array);
    S_OK
}
unsafe extern "C" fn run_exec(ctx: *mut script_ctx_t, vthis: jsval_t, arg: jsval_t, input: *mut *mut jsstr_t, result: *mut *mut match_state_t, ret: *mut BOOL) -> HRESULT {
    let mut regexp: *mut RegExpInstance = core::ptr::null_mut();
    let mut match_0: *mut match_state_t = core::ptr::null_mut();
    let mut last_index: DWORD = 0;
    let mut string: *const WCHAR = core::ptr::null();
    let mut jsstr: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    regexp = regexp_this(vthis);
    if regexp.is_null() {
        WARN!(b"Not a RegExp\n\0".as_ptr() as PCHAR);
        return JS_E_REGEXP_EXPECTED;
    }

    hres = to_flat_string(ctx, arg, &raw mut jsstr, &raw mut string);
    if hres < 0 {
        return hres;
    }

    if (*(*regexp).jsregexp).flags as core::ffi::c_int & (REG_GLOB as i32) != 0 {
        if (*regexp).last_index < 0 {
            jsstr_release(jsstr);
            set_last_index(regexp, 0);
            *ret = (FALSE as i32);
            if !input.is_null() {
                *input = jsstr_empty();
            }
            return S_OK;
        }

        last_index = (*regexp).last_index as DWORD;
    }

    match_0 = alloc_match_state(
        (*regexp).jsregexp,
        core::ptr::addr_of_mut!((*ctx).tmp_heap),
        string.offset(last_index as isize),
    );
    if match_0.is_null() {
        jsstr_release(jsstr);
        return E_OUTOFMEMORY;
    }

    hres = regexp_match_next(ctx, core::ptr::addr_of_mut!((*regexp).dispex), REM_RESET_INDEX, jsstr, &raw mut match_0);
    if hres < 0 {
        jsstr_release(jsstr);
        return hres;
    }

    *result = match_0;
    *ret = (hres == S_OK) as core::ffi::c_int as BOOL;
    if !input.is_null() {
        *input = jsstr;
    } else {
        jsstr_release(jsstr);
    }
    return S_OK;
}
unsafe extern "C" fn RegExp_exec(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut match_0: *mut match_state_t = ::core::ptr::null_mut::<match_state_t>();
    let mut mark: *mut heap_pool_t = ::core::ptr::null_mut::<heap_pool_t>();
    let mut b: BOOL = 0;
    let mut string: *mut jsstr_t = ::core::ptr::null_mut::<jsstr_t>();
    let mut hres: HRESULT = 0;
    mark = heap_pool_mark(core::ptr::addr_of_mut!((*ctx).tmp_heap));
    hres = run_exec(
        ctx,
        vthis,
        if argc != 0 {
            *argv.offset(0 as isize)
        } else {
            jsval_string(jsstr_empty())
        },
        &raw mut string,
        &raw mut match_0,
        &raw mut b,
    );
    if hres < 0 {
        heap_pool_clear(mark);
        return hres;
    }
    if !r.is_null() {
        if b != 0 {
            let mut ret: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();
            hres = create_match_array(ctx, string, match_0, &raw mut ret);
            if hres >= 0 {
                *r = jsval_disp(ret);
            }
        } else {
            *r = jsval_null();
        }
    }
    heap_pool_clear(mark);
    jsstr_release(string);
    return hres;
}
unsafe extern "C" fn RegExp_test(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut match_0: *mut match_state_t = core::ptr::null_mut();
    let mut undef_str: *mut jsstr_t = core::ptr::null_mut();
    let mut mark: *mut heap_pool_t = core::ptr::null_mut();
    let mut b: BOOL = 0;
    let mut hres: HRESULT = 0;
    mark = heap_pool_mark(core::ptr::addr_of_mut!((*ctx).tmp_heap));
    hres = run_exec(
        ctx,
        vthis,
        if argc != 0 {
            *argv.offset(0 as isize)
        } else {
            undef_str = jsstr_undefined();
            jsval_string(undef_str)
        },
        core::ptr::null_mut(),
        &mut match_0,
        &mut b,
    );
    heap_pool_clear(mark);
    if argc == 0 {
        jsstr_release(undef_str);
    }
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_bool(b);
    }
    S_OK
}
unsafe extern "C" fn RegExp_value(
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
unsafe extern "C" fn RegExp_destructor(dispex: *mut jsdisp_t) {
    let This: *mut RegExpInstance = regexp_from_jsdisp(dispex);

    if !(*This).jsregexp.is_null() {
        regexp_destroy((*This).jsregexp);
    }
    jsval_release((*This).last_index_val);
    jsstr_release((*This).str);
}
unsafe extern "C" fn RegExp_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, dispex: *mut jsdisp_t) -> HRESULT {
    gc_process_linked_val(gc_ctx, op, dispex, core::ptr::addr_of_mut!((*regexp_from_jsdisp(dispex)).last_index_val))
}
unsafe extern "C" fn alloc_regexp(
    ctx: *mut script_ctx_t,
    str: *mut jsstr_t,
    object_prototype: *mut jsdisp_t,
    ret: *mut *mut RegExpInstance,
) -> HRESULT {
    let mut regexp: *mut RegExpInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    regexp = calloc(1, (core::mem::size_of::<RegExpInstance>() as size_t) as _) as *mut RegExpInstance;
    if regexp.is_null() {
        return E_OUTOFMEMORY;
    }

    if !object_prototype.is_null() {
        hres = init_dispex(&raw mut (*regexp).dispex, ctx, &raw const RegExp_info, object_prototype);
    } else {
        hres = init_dispex_from_constr(&raw mut (*regexp).dispex, ctx, &raw const RegExpInst_info, (*ctx).__bindgen_anon_1.__bindgen_anon_1.regexp_constr);
    }

    if hres < 0 {
        free(regexp as *mut core::ffi::c_void);
        return hres;
    }

    (*regexp).str = jsstr_addref(str);
    (*regexp).last_index_val = jsval_number(0.0);

    *ret = regexp;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_regexp(ctx: *mut script_ctx_t, src: *mut jsstr_t, flags: DWORD, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut regexp: *mut RegExpInstance = core::ptr::null_mut();
    let str: *const WCHAR;
    let mut hres: HRESULT;

    str = jsstr_flatten(src);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = alloc_regexp(ctx, src, core::ptr::null_mut(), &raw mut regexp);
    if hres < 0 {
        return hres;
    }

    (*regexp).jsregexp = regexp_new(
        ctx as *mut core::ffi::c_void,
        &raw mut (*ctx).tmp_heap,
        str,
        jsstr_length((*regexp).str) as DWORD,
        flags as WORD,
        (FALSE) as BOOL,
    );
    if (*regexp).jsregexp.is_null() {
        WARN!(b"regexp_new failed\n\0".as_ptr() as PCHAR);
        jsdisp_release(&raw mut (*regexp).dispex);
        return DISP_E_EXCEPTION;
    }

    *ret = &raw mut (*regexp).dispex;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_regexp_var(ctx: *mut script_ctx_t, src_arg: jsval_t, flags_arg: *mut jsval_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut flags: DWORD = 0;
    let mut opt: *const WCHAR = core::ptr::null();
    let mut src: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT = S_OK;

    if is_object_instance(src_arg) != 0 {
        let mut obj: *mut jsdisp_t;

        obj = to_jsdisp(get_object(src_arg));
        if !obj.is_null() {
            if is_class(obj, JSCLASS_REGEXP) != 0 {
                let regexp: *mut RegExpInstance = regexp_from_jsdisp(obj);

                hres = create_regexp(ctx, (*regexp).str, (*(*regexp).jsregexp).flags as DWORD, ret);
                return hres;
            }
        }
    }

    if is_undefined(src_arg) != 0 {
        src = jsstr_empty();
    } else {
        hres = to_string(ctx, src_arg, core::ptr::addr_of_mut!(src));
    }
    if hres < 0 {
        return hres;
    }

    if !flags_arg.is_null() && is_undefined(*flags_arg) == 0 {
        let mut opt_str: *mut jsstr_t = core::ptr::null_mut();

        hres = to_string(ctx, *flags_arg, core::ptr::addr_of_mut!(opt_str));
        if hres >= 0 {
            opt = jsstr_flatten(opt_str);
            if !opt.is_null() {
                hres = parse_regexp_flags(opt, jsstr_length(opt_str) as DWORD, core::ptr::addr_of_mut!(flags));
            } else {
                hres = E_OUTOFMEMORY;
            }
            jsstr_release(opt_str);
        }
    }

    if hres >= 0 {
        hres = create_regexp(ctx, src, flags, ret);
    }
    jsstr_release(src);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn regexp_string_match(ctx: *mut script_ctx_t, re: *mut jsdisp_t, jsstr: *mut jsstr_t, r: *mut jsval_t) -> HRESULT {
    let regexp: *mut RegExpInstance = regexp_from_jsdisp(re);
    let mut match_result: *mut match_result_t = core::ptr::null_mut();
    let mut match_cnt: DWORD = 0;
    let mut i: DWORD;
    let str: *const WCHAR;
    let mut array: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    str = jsstr_flatten(jsstr);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    if (((*(*regexp).jsregexp).flags as DWORD) & (REG_GLOB as DWORD)) == 0 {
        let mut match_state: *mut match_state_t;
        let mark: *mut heap_pool_t;

        mark = heap_pool_mark(&raw mut (*ctx).tmp_heap);
        match_state = alloc_match_state((*regexp).jsregexp, &raw mut (*ctx).tmp_heap, str);
        if match_state.is_null() {
            heap_pool_clear(mark);
            return E_OUTOFMEMORY;
        }

        hres = regexp_match_next(ctx, &raw mut (*regexp).dispex, 0, jsstr, &raw mut match_state);
        if hres < 0 {
            heap_pool_clear(mark);
            return hres;
        }

        if !r.is_null() {
            if hres == S_OK {
                let mut ret: *mut IDispatch = core::ptr::null_mut();

                hres = create_match_array(ctx, jsstr, match_state, &raw mut ret);
                if hres >= 0 {
                    *r = jsval_disp(ret);
                }
            } else {
                *r = jsval_null();
            }
        }

        heap_pool_clear(mark);
        return S_OK;
    }

    hres = regexp_match(ctx, &raw mut (*regexp).dispex, jsstr, (FALSE) as BOOL, &raw mut match_result, &raw mut match_cnt);
    if hres < 0 {
        return hres;
    }

    if match_cnt == 0 {
        if !r.is_null() {
            *r = jsval_null();
        }
        return S_OK;
    }

    hres = create_array(ctx, match_cnt, &raw mut array);
    if hres < 0 {
        free(match_result as *mut core::ffi::c_void);
        return hres;
    }

    i = 0;
    while i < match_cnt {
        let tmp_str: *mut jsstr_t;

        tmp_str = jsstr_substr(jsstr, (*match_result.offset(i as isize)).index, (*match_result.offset(i as isize)).length);
        if tmp_str.is_null() {
            hres = E_OUTOFMEMORY;
            break;
        }

        hres = jsdisp_propput_idx(array, i, jsval_string(tmp_str));
        jsstr_release(tmp_str);
        if hres < 0 {
            break;
        }
        i += 1;
    }

    while hres >= 0 {
        hres = jsdisp_propput_name(
            array,
            RUSTCONV_WSTR_E915AB65F974.as_ptr(),
            jsval_number((*match_result.offset((match_cnt - 1) as isize)).index as f64),
        );
        if hres < 0 {
            break;
        }

        hres = jsdisp_propput_name(
            array,
            RUSTCONV_WSTR_1FE875E3C67A.as_ptr(),
            jsval_number(
                ((*match_result.offset((match_cnt - 1) as isize)).index
                    + (*match_result.offset((match_cnt - 1) as isize)).length) as f64,
            ),
        );
        if hres < 0 {
            break;
        }

        hres = jsdisp_propput_name(array, RUSTCONV_WSTR_89AF3C899F9B.as_ptr(), jsval_string(jsstr));
        break;
    }

    free(match_result as *mut core::ffi::c_void);

    if hres >= 0 && !r.is_null() {
        *r = jsval_obj(array);
    } else {
        jsdisp_release(array);
    }
    hres
}
unsafe extern "C" fn global_idx(ctx: *mut script_ctx_t, idx: DWORD, r: *mut jsval_t) -> HRESULT {
    let ret: *mut jsstr_t = jsstr_substr(
        (*ctx).last_match,
        (*ctx).match_parens[idx as usize].index,
        (*ctx).match_parens[idx as usize].length,
    );
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    *r = jsval_string(ret);
    return S_OK;
}
unsafe extern "C" fn RegExpConstr_get_idx1(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    global_idx(ctx, 0, r)
}
unsafe extern "C" fn RegExpConstr_get_idx2(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    global_idx(ctx, 1, r)
}
unsafe extern "C" fn RegExpConstr_get_idx3(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    return global_idx(ctx, 2, r);
}
unsafe extern "C" fn RegExpConstr_get_idx4(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    return global_idx(ctx, 3 as DWORD, r);
}
unsafe extern "C" fn RegExpConstr_get_idx5(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    return global_idx(ctx, 4 as DWORD, r);
}
unsafe extern "C" fn RegExpConstr_get_idx6(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    return global_idx(ctx, 5, r);
}
unsafe extern "C" fn RegExpConstr_get_idx7(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let _ = jsthis;
    return global_idx(ctx, 6, r);
}
unsafe extern "C" fn RegExpConstr_get_idx8(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    global_idx(ctx, 7, r)
}
unsafe extern "C" fn RegExpConstr_get_idx9(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    return global_idx(ctx, 8, r);
}
unsafe extern "C" fn RegExpConstr_get_leftContext(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let mut ret: *mut jsstr_t = core::ptr::null_mut();

    ret = jsstr_substr((*ctx).last_match, 0, (*ctx).last_match_index as ::core::ffi::c_uint);
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    *r = jsval_string(ret);
    return S_OK;
}
unsafe extern "C" fn RegExpConstr_get_rightContext(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let mut ret: *mut jsstr_t;
    ret = jsstr_substr(
        (*ctx).last_match,
        (*ctx).last_match_index.wrapping_add((*ctx).last_match_length) as DWORD,
        (jsstr_length((*ctx).last_match) as DWORD)
            .wrapping_sub((*ctx).last_match_index as DWORD)
            .wrapping_sub((*ctx).last_match_length as DWORD),
    );
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    *r = jsval_string(ret);
    return S_OK;
}
unsafe extern "C" fn RegExpConstr_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    match (flags as ::core::ffi::c_int) as u32 {
        DISPATCH_METHOD => {
            if argc != 0 {
                if is_object_instance(*argv.offset(0 as isize)) != 0 {
                    let jsdisp: *mut jsdisp_t = to_jsdisp(
                        get_object(*argv.offset(0 as isize)),
                    );
                    if !jsdisp.is_null() {
                        if is_class(jsdisp, JSCLASS_REGEXP) != 0 {
                            if argc > 1 as ::core::ffi::c_uint
                                && is_undefined(*argv.offset(1 as isize)) == 0
                            {
                                return JS_E_REGEXP_SYNTAX;
                            }

                            if !r.is_null() {
                                *r = jsval_obj(jsdisp_addref(jsdisp));
                            }
                            return S_OK;
                        }
                    }
                }
            }
        }
        DISPATCH_CONSTRUCT => {}
        _ => {
            FIXME!(b"unimplemented flags: %x\n\0".as_ptr() as PCHAR, flags as ::core::ffi::c_uint);
            return E_NOTIMPL;
        }
    }

    let mut ret: *mut jsdisp_t = ::core::ptr::null_mut::<jsdisp_t>();
    let mut hres: HRESULT = 0;
    hres = create_regexp_var(
        ctx,
        if argc != 0 {
            *argv.offset(0 as isize)
        } else {
            jsval_undefined()
        },
        if argc > 1 as ::core::ffi::c_uint {
            argv.offset(1 as isize)
        } else {
            ::core::ptr::null_mut::<jsval_t>()
        },
        &raw mut ret,
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_obj(ret);
    } else {
        jsdisp_release(ret);
    }
    return S_OK;

    #[allow(unreachable_code)]
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_regexp_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let str: *mut jsstr_t = jsstr_empty();
    let mut regexp: *mut RegExpInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = alloc_regexp(ctx, str, object_prototype, &mut regexp);
    jsstr_release(str);
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_constructor(
        ctx,
        Some(RegExpConstr_value as unsafe extern "C" fn(*mut script_ctx_t, jsval_t, WORD, ::core::ffi::c_uint, *mut jsval_t, *mut jsval_t) -> HRESULT),
        RUSTCONV_WSTR_F3B1D6E1FA32.as_ptr(),
        &RegExpConstr_info,
        (PROPF_CONSTR | 2) as DWORD,
        core::ptr::addr_of_mut!((*regexp).dispex),
        ret,
    );

    jsdisp_release(core::ptr::addr_of_mut!((*regexp).dispex));
    hres
}
#[no_mangle]
pub unsafe extern "C" fn parse_regexp_flags(str: *const WCHAR, str_len: DWORD, ret: *mut DWORD) -> HRESULT {
    let mut p: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut flags: DWORD = 0;
    p = str;
    while p < str.offset(str_len as isize) {
        match *p as core::ffi::c_int {
            103 => {
                flags |= REG_GLOB;
            }
            105 => {
                flags |= REG_FOLD;
            }
            109 => {
                flags |= REG_MULTILINE;
            }
            121 => {
                flags |= REG_STICKY;
            }
            _ => {
                WINE_WARN!("wrong flag %c\n", *p as core::ffi::c_int);
                return E_FAIL;
            }
        }
        p = p.offset(1);
    }
    *ret = flags;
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
// #include <math.h>
//
// #include "jscript.h"
// #include "regexp.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// typedef struct {
//     jsdisp_t dispex;
//
//     regexp_t *jsregexp;
//     jsstr_t *str;
//     INT last_index;
//     jsval_t last_index_val;
// } RegExpInstance;
//
// static inline RegExpInstance *regexp_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, RegExpInstance, dispex);
// }
//
// static inline RegExpInstance *regexp_this(jsval_t vthis)
// {
//     jsdisp_t *jsdisp = is_object_instance(vthis) ? to_jsdisp(get_object(vthis)) : NULL;
//     return (jsdisp && is_class(jsdisp, JSCLASS_REGEXP)) ? regexp_from_jsdisp(jsdisp) : NULL;
// }
//
// static void set_last_index(RegExpInstance *This, DWORD last_index)
// {
//     This->last_index = last_index;
//     jsval_release(This->last_index_val);
//     This->last_index_val = jsval_number(last_index);
// }
//
// static HRESULT do_regexp_match_next(script_ctx_t *ctx, RegExpInstance *regexp,
//         DWORD rem_flags, jsstr_t *jsstr, const WCHAR *str, match_state_t *ret)
// {
//     HRESULT hres;
//
//     hres = regexp_execute(regexp->jsregexp, ctx, &ctx->tmp_heap,
//             str, jsstr_length(jsstr), ret);
//     if(FAILED(hres))
//         return hres;
//     if(hres == S_FALSE) {
//         if(rem_flags & REM_RESET_INDEX)
//             set_last_index(regexp, 0);
//         return S_FALSE;
//     }
//
//     if(!(rem_flags & REM_NO_CTX_UPDATE) && ctx->last_match != jsstr) {
//         jsstr_release(ctx->last_match);
//         ctx->last_match = jsstr_addref(jsstr);
//     }
//
//     if(!(rem_flags & REM_NO_CTX_UPDATE)) {
//         DWORD i, n = min(ARRAY_SIZE(ctx->match_parens), ret->paren_count);
//
//         for(i=0; i < n; i++) {
//             if(ret->parens[i].index == -1) {
//                 ctx->match_parens[i].index = 0;
//                 ctx->match_parens[i].length = 0;
//             }else {
//                 ctx->match_parens[i].index = ret->parens[i].index;
//                 ctx->match_parens[i].length = ret->parens[i].length;
//             }
//         }
//
//         if(n < ARRAY_SIZE(ctx->match_parens))
//             memset(ctx->match_parens+n, 0, sizeof(ctx->match_parens) - n*sizeof(ctx->match_parens[0]));
//     }
//
//     set_last_index(regexp, ret->cp-str);
//
//     if(!(rem_flags & REM_NO_CTX_UPDATE)) {
//         ctx->last_match_index = ret->cp-str-ret->match_len;
//         ctx->last_match_length = ret->match_len;
//     }
//
//     return S_OK;
// }
//
// HRESULT regexp_match_next(script_ctx_t *ctx, jsdisp_t *dispex,
//         DWORD rem_flags, jsstr_t *jsstr, match_state_t **ret)
// {
//     RegExpInstance *regexp = regexp_from_jsdisp(dispex);
//     match_state_t *match;
//     heap_pool_t *mark;
//     const WCHAR *str;
//     HRESULT hres;
//
//     if((rem_flags & REM_CHECK_GLOBAL) && !(regexp->jsregexp->flags & REG_GLOB)) {
//         if(rem_flags & REM_ALLOC_RESULT)
//             *ret = NULL;
//         return S_FALSE;
//     }
//
//     str = jsstr_flatten(jsstr);
//     if(!str)
//         return E_OUTOFMEMORY;
//
//     if(rem_flags & REM_ALLOC_RESULT) {
//         match = alloc_match_state(regexp->jsregexp, NULL, str);
//         if(!match)
//             return E_OUTOFMEMORY;
//         *ret = match;
//     }
//
//     mark = heap_pool_mark(&ctx->tmp_heap);
//
//     if(rem_flags & REM_NO_PARENS) {
//         match = alloc_match_state(regexp->jsregexp, &ctx->tmp_heap, NULL);
//         if(!match) {
//             heap_pool_clear(mark);
//             return E_OUTOFMEMORY;
//         }
//         match->cp = (*ret)->cp;
//         match->match_len = (*ret)->match_len;
//     }else {
//         match = *ret;
//     }
//
//     hres = do_regexp_match_next(ctx, regexp, rem_flags, jsstr, str, match);
//
//     if(rem_flags & REM_NO_PARENS) {
//         (*ret)->cp = match->cp;
//         (*ret)->match_len = match->match_len;
//     }
//
//     heap_pool_clear(mark);
//
//     if(hres != S_OK && (rem_flags & REM_ALLOC_RESULT)) {
//         free(match);
//         *ret = NULL;
//     }
//
//     return hres;
// }
//
// static HRESULT regexp_match(script_ctx_t *ctx, jsdisp_t *dispex, jsstr_t *jsstr, BOOL gflag,
//         match_result_t **match_result, DWORD *result_cnt)
// {
//     RegExpInstance *This = regexp_from_jsdisp(dispex);
//     match_result_t *ret = NULL;
//     match_state_t *result;
//     DWORD i=0, ret_size = 0;
//     heap_pool_t *mark;
//     const WCHAR *str;
//     HRESULT hres;
//
//     mark = heap_pool_mark(&ctx->tmp_heap);
//
//     str = jsstr_flatten(jsstr);
//     if(!str)
//         return E_OUTOFMEMORY;
//
//     result = alloc_match_state(This->jsregexp, &ctx->tmp_heap, str);
//     if(!result) {
//         heap_pool_clear(mark);
//         return E_OUTOFMEMORY;
//     }
//
//     while(1) {
//         hres = do_regexp_match_next(ctx, This, 0, jsstr, str, result);
//         if(hres == S_FALSE) {
//             hres = S_OK;
//             break;
//         }
//
//         if(FAILED(hres))
//             break;
//
//         if(ret_size == i) {
//             if(ret) {
//                 match_result_t *old_ret = ret;
//
//                 ret = realloc(old_ret, (ret_size <<= 1) * sizeof(match_result_t));
//                 if(!ret)
//                     free(old_ret);
//             }else {
//                 ret = malloc((ret_size=4) * sizeof(match_result_t));
//             }
//             if(!ret) {
//                 hres = E_OUTOFMEMORY;
//                 break;
//             }
//         }
//
//         ret[i].index = result->cp - str - result->match_len;
//         ret[i++].length = result->match_len;
//
//         if (result->match_len == 0)
// 	    result->cp++;
//
//         if(!gflag && !(This->jsregexp->flags & REG_GLOB)) {
//             hres = S_OK;
//             break;
//         }
//     }
//
//     heap_pool_clear(mark);
//     if(FAILED(hres)) {
//         free(ret);
//         return hres;
//     }
//
//     *match_result = ret;
//     *result_cnt = i;
//     return S_OK;
// }
//
// static HRESULT RegExp_get_source(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//
//     *r = jsval_string(jsstr_addref(regexp_from_jsdisp(jsthis)->str));
//     return S_OK;
// }
//
// static HRESULT RegExp_get_global(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//
//     *r = jsval_bool(!!(regexp_from_jsdisp(jsthis)->jsregexp->flags & REG_GLOB));
//     return S_OK;
// }
//
// static HRESULT RegExp_get_ignoreCase(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//
//     *r = jsval_bool(!!(regexp_from_jsdisp(jsthis)->jsregexp->flags & REG_FOLD));
//     return S_OK;
// }
//
// static HRESULT RegExp_get_multiline(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//
//     *r = jsval_bool(!!(regexp_from_jsdisp(jsthis)->jsregexp->flags & REG_MULTILINE));
//     return S_OK;
// }
//
// static INT index_from_val(script_ctx_t *ctx, jsval_t v)
// {
//     double n;
//     HRESULT hres;
//
//     hres = to_number(ctx, v, &n);
//     if(FAILED(hres))
//         return 0;
//
//     n = floor(n);
//     return is_int32(n) ? n : 0;
// }
//
// static HRESULT RegExp_get_lastIndex(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     RegExpInstance *regexp = regexp_from_jsdisp(jsthis);
//
//     TRACE("\n");
//
//     return jsval_copy(regexp->last_index_val, r);
// }
//
// static HRESULT RegExp_set_lastIndex(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t value)
// {
//     RegExpInstance *regexp = regexp_from_jsdisp(jsthis);
//     HRESULT hres;
//
//     TRACE("\n");
//
//     jsval_release(regexp->last_index_val);
//     hres = jsval_copy(value, &regexp->last_index_val);
//     if(FAILED(hres))
//         return hres;
//
//     regexp->last_index = index_from_val(ctx, value);
//     return S_OK;
// }
//
// static HRESULT RegExp_toString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     RegExpInstance *regexp;
//     unsigned len, f;
//     jsstr_t *ret;
//     WCHAR *ptr;
//
//     TRACE("\n");
//
//     if(!(regexp = regexp_this(vthis))) {
//         WARN("Not a RegExp\n");
//         return JS_E_REGEXP_EXPECTED;
//     }
//
//
//     if(!r)
//         return S_OK;
//
//     len = jsstr_length(regexp->str) + 2;
//
//     f = regexp->jsregexp->flags;
//     if(f & REG_FOLD)
//         len++;
//     if(f & REG_GLOB)
//         len++;
//     if(f & REG_MULTILINE)
//         len++;
//
//     ret = jsstr_alloc_buf(len, &ptr);
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     *ptr++ = '/';
//     ptr += jsstr_flush(regexp->str, ptr);
//     *ptr++ = '/';
//
//     if(f & REG_FOLD)
//         *ptr++ = 'i';
//     if(f & REG_GLOB)
//         *ptr++ = 'g';
//     if(f & REG_MULTILINE)
//         *ptr++ = 'm';
//
//     *r = jsval_string(ret);
//     return S_OK;
// }
//
// static HRESULT create_match_array(script_ctx_t *ctx, jsstr_t *input_str,
//         const match_state_t *result, IDispatch **ret)
// {
//     const WCHAR *input;
//     jsdisp_t *array;
//     jsstr_t *str;
//     DWORD i;
//     HRESULT hres = S_OK;
//
//     input = jsstr_flatten(input_str);
//     if(!input)
//         return E_OUTOFMEMORY;
//
//     hres = create_array(ctx, result->paren_count+1, &array);
//     if(FAILED(hres))
//         return hres;
//
//     for(i=0; i < result->paren_count; i++) {
//         jsval_t val;
//
//         if(result->parens[i].index != -1) {
//             if(!(str = jsstr_substr(input_str, result->parens[i].index, result->parens[i].length))) {
//                 hres = E_OUTOFMEMORY;
//                 break;
//             }
//             val = jsval_string(str);
//         }else if(ctx->version < SCRIPTLANGUAGEVERSION_ES5) {
//             val = jsval_string(jsstr_empty());
//         }else {
//             val = jsval_undefined();
//         }
//
//         hres = jsdisp_propput_idx(array, i+1, val);
//         jsval_release(val);
//         if(FAILED(hres))
//             break;
//     }
//
//     while(SUCCEEDED(hres)) {
//         hres = jsdisp_propput_name(array, L"index", jsval_number(result->cp-input-result->match_len));
//         if(FAILED(hres))
//             break;
//
//         hres = jsdisp_propput_name(array, L"lastIndex", jsval_number(result->cp-input));
//         if(FAILED(hres))
//             break;
//
//         hres = jsdisp_propput_name(array, L"input", jsval_string(input_str));
//         if(FAILED(hres))
//             break;
//
//         str = jsstr_alloc_len(result->cp-result->match_len, result->match_len);
//         if(!str) {
//             hres = E_OUTOFMEMORY;
//             break;
//         }
//         hres = jsdisp_propput_name(array, L"0", jsval_string(str));
//         jsstr_release(str);
//         break;
//     }
//
//     if(FAILED(hres)) {
//         jsdisp_release(array);
//         return hres;
//     }
//
//     *ret = to_disp(array);
//     return S_OK;
// }
//
// static HRESULT run_exec(script_ctx_t *ctx, jsval_t vthis, jsval_t arg,
//         jsstr_t **input, match_state_t **result, BOOL *ret)
// {
//     RegExpInstance *regexp;
//     match_state_t *match;
//     DWORD last_index = 0;
//     const WCHAR *string;
//     jsstr_t *jsstr;
//     HRESULT hres;
//
//     if(!(regexp = regexp_this(vthis))) {
//         WARN("Not a RegExp\n");
//         return JS_E_REGEXP_EXPECTED;
//     }
//
//     hres = to_flat_string(ctx, arg, &jsstr, &string);
//     if(FAILED(hres))
//         return hres;
//
//     if(regexp->jsregexp->flags & REG_GLOB) {
//         if(regexp->last_index < 0) {
//             jsstr_release(jsstr);
//             set_last_index(regexp, 0);
//             *ret = FALSE;
//             if(input)
//                 *input = jsstr_empty();
//             return S_OK;
//         }
//
//         last_index = regexp->last_index;
//     }
//
//     match = alloc_match_state(regexp->jsregexp, &ctx->tmp_heap, string+last_index);
//     if(!match) {
//         jsstr_release(jsstr);
//         return E_OUTOFMEMORY;
//     }
//
//     hres = regexp_match_next(ctx, &regexp->dispex, REM_RESET_INDEX, jsstr, &match);
//     if(FAILED(hres)) {
//         jsstr_release(jsstr);
//         return hres;
//     }
//
//     *result = match;
//     *ret = hres == S_OK;
//     if(input)
//         *input = jsstr;
//     else
//         jsstr_release(jsstr);
//     return S_OK;
// }
//
// static HRESULT RegExp_exec(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     match_state_t *match;
//     heap_pool_t *mark;
//     BOOL b;
//     jsstr_t *string;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     mark = heap_pool_mark(&ctx->tmp_heap);
//
//     hres = run_exec(ctx, vthis, argc ? argv[0] : jsval_string(jsstr_empty()), &string, &match, &b);
//     if(FAILED(hres)) {
//         heap_pool_clear(mark);
//         return hres;
//     }
//
//     if(r) {
//         if(b) {
//             IDispatch *ret;
//
//             hres = create_match_array(ctx, string, match, &ret);
//             if(SUCCEEDED(hres))
//                 *r = jsval_disp(ret);
//         }else {
//             *r = jsval_null();
//         }
//     }
//
//     heap_pool_clear(mark);
//     jsstr_release(string);
//     return hres;
// }
//
// static HRESULT RegExp_test(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     match_state_t *match;
//     jsstr_t *undef_str;
//     heap_pool_t *mark;
//     BOOL b;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     mark = heap_pool_mark(&ctx->tmp_heap);
//     hres = run_exec(ctx, vthis, argc ? argv[0] : jsval_string(undef_str = jsstr_undefined()), NULL, &match, &b);
//     heap_pool_clear(mark);
//     if(!argc)
//         jsstr_release(undef_str);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_bool(b);
//     return S_OK;
// }
//
// static HRESULT RegExp_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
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
// }
//
// static void RegExp_destructor(jsdisp_t *dispex)
// {
//     RegExpInstance *This = regexp_from_jsdisp(dispex);
//
//     if(This->jsregexp)
//         regexp_destroy(This->jsregexp);
//     jsval_release(This->last_index_val);
//     jsstr_release(This->str);
// }
//
// static HRESULT RegExp_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *dispex)
// {
//     return gc_process_linked_val(gc_ctx, op, dispex, &regexp_from_jsdisp(dispex)->last_index_val);
// }
//
// static const builtin_prop_t RegExp_props[] = {
//     {L"exec",                RegExp_exec,                  PROPF_METHOD|1},
//     {L"global",              NULL,0,                       RegExp_get_global},
//     {L"ignoreCase",          NULL,0,                       RegExp_get_ignoreCase},
//     {L"lastIndex",           NULL,0,                       RegExp_get_lastIndex,  RegExp_set_lastIndex},
//     {L"multiline",           NULL,0,                       RegExp_get_multiline},
//     {L"source",              NULL,0,                       RegExp_get_source},
//     {L"test",                RegExp_test,                  PROPF_METHOD|1},
//     {L"toString",            RegExp_toString,              PROPF_METHOD}
// };
//
// static const builtin_info_t RegExp_info = {
//     .class       = JSCLASS_REGEXP,
//     .call        = RegExp_value,
//     .props_cnt   = ARRAY_SIZE(RegExp_props),
//     .props       = RegExp_props,
//     .destructor  = RegExp_destructor,
//     .gc_traverse = RegExp_gc_traverse
// };
//
// static const builtin_prop_t RegExpInst_props[] = {
//     {L"global",              NULL,0,                       RegExp_get_global},
//     {L"ignoreCase",          NULL,0,                       RegExp_get_ignoreCase},
//     {L"lastIndex",           NULL,0,                       RegExp_get_lastIndex,  RegExp_set_lastIndex},
//     {L"multiline",           NULL,0,                       RegExp_get_multiline},
//     {L"source",              NULL,0,                       RegExp_get_source}
// };
//
// static const builtin_info_t RegExpInst_info = {
//     .class       = JSCLASS_REGEXP,
//     .call        = RegExp_value,
//     .props_cnt   = ARRAY_SIZE(RegExpInst_props),
//     .props       = RegExpInst_props,
//     .destructor  = RegExp_destructor,
//     .gc_traverse = RegExp_gc_traverse
// };
//
// static HRESULT alloc_regexp(script_ctx_t *ctx, jsstr_t *str, jsdisp_t *object_prototype, RegExpInstance **ret)
// {
//     RegExpInstance *regexp;
//     HRESULT hres;
//
//     regexp = calloc(1, sizeof(RegExpInstance));
//     if(!regexp)
//         return E_OUTOFMEMORY;
//
//     if(object_prototype)
//         hres = init_dispex(&regexp->dispex, ctx, &RegExp_info, object_prototype);
//     else
//         hres = init_dispex_from_constr(&regexp->dispex, ctx, &RegExpInst_info, ctx->regexp_constr);
//
//     if(FAILED(hres)) {
//         free(regexp);
//         return hres;
//     }
//
//     regexp->str = jsstr_addref(str);
//     regexp->last_index_val = jsval_number(0);
//
//     *ret = regexp;
//     return S_OK;
// }
//
// HRESULT create_regexp(script_ctx_t *ctx, jsstr_t *src, DWORD flags, jsdisp_t **ret)
// {
//     RegExpInstance *regexp;
//     const WCHAR *str;
//     HRESULT hres;
//
//     str = jsstr_flatten(src);
//     if(!str)
//         return E_OUTOFMEMORY;
//
//     TRACE("%s %lx\n", debugstr_wn(str, jsstr_length(src)), flags);
//
//     hres = alloc_regexp(ctx, src, NULL, &regexp);
//     if(FAILED(hres))
//         return hres;
//
//     regexp->jsregexp = regexp_new(ctx, &ctx->tmp_heap, str, jsstr_length(regexp->str), flags, FALSE);
//     if(!regexp->jsregexp) {
//         WARN("regexp_new failed\n");
//         jsdisp_release(&regexp->dispex);
//         return DISP_E_EXCEPTION;
//     }
//
//     *ret = &regexp->dispex;
//     return S_OK;
// }
//
// HRESULT create_regexp_var(script_ctx_t *ctx, jsval_t src_arg, jsval_t *flags_arg, jsdisp_t **ret)
// {
//     DWORD flags = 0;
//     const WCHAR *opt = NULL;
//     jsstr_t *src;
//     HRESULT hres = S_OK;
//
//     if(is_object_instance(src_arg)) {
//         jsdisp_t *obj;
//
//         obj = to_jsdisp(get_object(src_arg));
//         if(obj) {
//             if(is_class(obj, JSCLASS_REGEXP)) {
//                 RegExpInstance *regexp = regexp_from_jsdisp(obj);
//
//                 hres = create_regexp(ctx, regexp->str, regexp->jsregexp->flags, ret);
//                 return hres;
//             }
//         }
//     }
//
//     if(is_undefined(src_arg))
//         src = jsstr_empty();
//     else
//         hres = to_string(ctx, src_arg, &src);
//     if(FAILED(hres))
//         return hres;
//
//     if(flags_arg && !is_undefined(*flags_arg)) {
//         jsstr_t *opt_str;
//
//         hres = to_string(ctx, *flags_arg, &opt_str);
//         if(SUCCEEDED(hres)) {
//             opt = jsstr_flatten(opt_str);
//             if(opt)
//                 hres = parse_regexp_flags(opt, jsstr_length(opt_str), &flags);
//             else
//                 hres = E_OUTOFMEMORY;
//             jsstr_release(opt_str);
//         }
//     }
//
//     if(SUCCEEDED(hres))
//         hres = create_regexp(ctx, src, flags, ret);
//     jsstr_release(src);
//     return hres;
// }
//
// HRESULT regexp_string_match(script_ctx_t *ctx, jsdisp_t *re, jsstr_t *jsstr, jsval_t *r)
// {
//     RegExpInstance *regexp = regexp_from_jsdisp(re);
//     match_result_t *match_result;
//     DWORD match_cnt, i;
//     const WCHAR *str;
//     jsdisp_t *array;
//     HRESULT hres;
//
//     str = jsstr_flatten(jsstr);
//     if(!str)
//         return E_OUTOFMEMORY;
//
//     if(!(regexp->jsregexp->flags & REG_GLOB)) {
//         match_state_t *match;
//         heap_pool_t *mark;
//
//         mark = heap_pool_mark(&ctx->tmp_heap);
//         match = alloc_match_state(regexp->jsregexp, &ctx->tmp_heap, str);
//         if(!match) {
//             heap_pool_clear(mark);
//             return E_OUTOFMEMORY;
//         }
//
//         hres = regexp_match_next(ctx, &regexp->dispex, 0, jsstr, &match);
//         if(FAILED(hres)) {
//             heap_pool_clear(mark);
//             return hres;
//         }
//
//         if(r) {
//             if(hres == S_OK) {
//                 IDispatch *ret;
//
//                 hres = create_match_array(ctx, jsstr, match, &ret);
//                 if(SUCCEEDED(hres))
//                     *r = jsval_disp(ret);
//             }else {
//                 *r = jsval_null();
//             }
//         }
//
//         heap_pool_clear(mark);
//         return S_OK;
//     }
//
//     hres = regexp_match(ctx, &regexp->dispex, jsstr, FALSE, &match_result, &match_cnt);
//     if(FAILED(hres))
//         return hres;
//
//     if(!match_cnt) {
//         TRACE("no match\n");
//
//         if(r)
//             *r = jsval_null();
//         return S_OK;
//     }
//
//     hres = create_array(ctx, match_cnt, &array);
//     if(FAILED(hres)) {
//         free(match_result);
//         return hres;
//     }
//
//     for(i=0; i < match_cnt; i++) {
//         jsstr_t *tmp_str;
//
//         tmp_str = jsstr_substr(jsstr, match_result[i].index, match_result[i].length);
//         if(!tmp_str) {
//             hres = E_OUTOFMEMORY;
//             break;
//         }
//
//         hres = jsdisp_propput_idx(array, i, jsval_string(tmp_str));
//         jsstr_release(tmp_str);
//         if(FAILED(hres))
//             break;
//     }
//
//     while(SUCCEEDED(hres)) {
//         hres = jsdisp_propput_name(array, L"index", jsval_number(match_result[match_cnt-1].index));
//         if(FAILED(hres))
//             break;
//
//         hres = jsdisp_propput_name(array, L"lastIndex",
//                 jsval_number(match_result[match_cnt-1].index + match_result[match_cnt-1].length));
//         if(FAILED(hres))
//             break;
//
//         hres = jsdisp_propput_name(array, L"input", jsval_string(jsstr));
//         break;
//     }
//
//     free(match_result);
//
//     if(SUCCEEDED(hres) && r)
//         *r = jsval_obj(array);
//     else
//         jsdisp_release(array);
//     return hres;
// }
//
// static HRESULT global_idx(script_ctx_t *ctx, DWORD idx, jsval_t *r)
// {
//     jsstr_t *ret;
//
//     ret = jsstr_substr(ctx->last_match, ctx->match_parens[idx].index, ctx->match_parens[idx].length);
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     *r = jsval_string(ret);
//     return S_OK;
// }
//
// static HRESULT RegExpConstr_get_idx1(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//     return global_idx(ctx, 0, r);
// }
//
// static HRESULT RegExpConstr_get_idx2(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//     return global_idx(ctx, 1, r);
// }
//
// static HRESULT RegExpConstr_get_idx3(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//     return global_idx(ctx, 2, r);
// }
//
// static HRESULT RegExpConstr_get_idx4(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//     return global_idx(ctx, 3, r);
// }
//
// static HRESULT RegExpConstr_get_idx5(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//     return global_idx(ctx, 4, r);
// }
//
// static HRESULT RegExpConstr_get_idx6(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//     return global_idx(ctx, 5, r);
// }
//
// static HRESULT RegExpConstr_get_idx7(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//     return global_idx(ctx, 6, r);
// }
//
// static HRESULT RegExpConstr_get_idx8(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//     return global_idx(ctx, 7, r);
// }
//
// static HRESULT RegExpConstr_get_idx9(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("\n");
//     return global_idx(ctx, 8, r);
// }
//
// static HRESULT RegExpConstr_get_leftContext(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     jsstr_t *ret;
//
//     TRACE("\n");
//
//     ret = jsstr_substr(ctx->last_match, 0, ctx->last_match_index);
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     *r = jsval_string(ret);
//     return S_OK;
// }
//
// static HRESULT RegExpConstr_get_rightContext(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     jsstr_t *ret;
//
//     TRACE("\n");
//
//     ret = jsstr_substr(ctx->last_match, ctx->last_match_index+ctx->last_match_length,
//             jsstr_length(ctx->last_match) - ctx->last_match_index - ctx->last_match_length);
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     *r = jsval_string(ret);
//     return S_OK;
// }
//
// static HRESULT RegExpConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//
//     switch(flags) {
//     case (DISPATCH_METHOD as WORD):
//         if(argc) {
//             if(is_object_instance(argv[0])) {
//                 jsdisp_t *jsdisp = to_jsdisp(get_object(argv[0]));
//                 if(jsdisp) {
//                     if(is_class(jsdisp, JSCLASS_REGEXP)) {
//                         if(argc > 1 && !is_undefined(argv[1]))
//                             return JS_E_REGEXP_SYNTAX;
//
//                         if(r)
//                             *r = jsval_obj(jsdisp_addref(jsdisp));
//                         return S_OK;
//                     }
//                 }
//             }
//         }
//         /* fall through */
//     case DISPATCH_CONSTRUCT: {
//         jsdisp_t *ret;
//         HRESULT hres;
//
//         hres = create_regexp_var(ctx, argc ? argv[0] : jsval_undefined(), argc > 1 ? argv+1 : NULL, &ret);
//         if(FAILED(hres))
//             return hres;
//
//         if(r)
//             *r = jsval_obj(ret);
//         else
//             jsdisp_release(ret);
//         return S_OK;
//     }
//     default:
//         FIXME("unimplemented flags: %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static const builtin_prop_t RegExpConstr_props[] = {
//     {L"$1",           NULL,0,  RegExpConstr_get_idx1,         builtin_set_const},
//     {L"$2",           NULL,0,  RegExpConstr_get_idx2,         builtin_set_const},
//     {L"$3",           NULL,0,  RegExpConstr_get_idx3,         builtin_set_const},
//     {L"$4",           NULL,0,  RegExpConstr_get_idx4,         builtin_set_const},
//     {L"$5",           NULL,0,  RegExpConstr_get_idx5,         builtin_set_const},
//     {L"$6",           NULL,0,  RegExpConstr_get_idx6,         builtin_set_const},
//     {L"$7",           NULL,0,  RegExpConstr_get_idx7,         builtin_set_const},
//     {L"$8",           NULL,0,  RegExpConstr_get_idx8,         builtin_set_const},
//     {L"$9",           NULL,0,  RegExpConstr_get_idx9,         builtin_set_const},
//     {L"leftContext",  NULL,0,  RegExpConstr_get_leftContext,  builtin_set_const},
//     {L"rightContext", NULL,0,  RegExpConstr_get_rightContext, builtin_set_const}
// };
//
// static const builtin_info_t RegExpConstr_info = {
//     .class     = JSCLASS_FUNCTION,
//     .call      = Function_value,
//     .props_cnt = ARRAY_SIZE(RegExpConstr_props),
//     .props     = RegExpConstr_props,
// };
//
// HRESULT create_regexp_constr(script_ctx_t *ctx, jsdisp_t *object_prototype, jsdisp_t **ret)
// {
//     jsstr_t *str = jsstr_empty();
//     RegExpInstance *regexp;
//     HRESULT hres;
//
//     hres = alloc_regexp(ctx, str, object_prototype, &regexp);
//     jsstr_release(str);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_constructor(ctx, RegExpConstr_value, L"RegExp", &RegExpConstr_info,
//             PROPF_CONSTR|2, &regexp->dispex, ret);
//
//     jsdisp_release(&regexp->dispex);
//     return hres;
// }
//
// HRESULT parse_regexp_flags(const WCHAR *str, DWORD str_len, DWORD *ret)
// {
//     const WCHAR *p;
//     DWORD flags = 0;
//
//     for (p = str; p < str+str_len; p++) {
//         switch (*p) {
//         case 'g':
//             flags |= REG_GLOB;
//             break;
//         case 'i':
//             flags |= REG_FOLD;
//             break;
//         case 'm':
//             flags |= REG_MULTILINE;
//             break;
//         case 'y':
//             flags |= REG_STICKY;
//             break;
//         default:
//             WARN("wrong flag %c\n", *p);
//             return E_FAIL;
//         }
//     }
//
//     *ret = flags;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
