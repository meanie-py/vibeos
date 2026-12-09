// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::array::create_array;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_0C72794B26BB: [u16; 14] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x004E, 0x0075,
    0x006C, 0x006C, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_11EC4A355A0E: [u16; 16] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0053, 0x0074,
    0x0072, 0x0069, 0x006E, 0x0067, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_184B81459618: [u16; 18] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0046, 0x0075,
    0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_25E5293FE345: [u16; 13] = [
    0x0063u16, 0x006F, 0x006E, 0x0066, 0x0069, 0x0067, 0x0075, 0x0072, 0x0061, 0x0062,
    0x006C, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_483EB2729A2B: [u16; 16] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x004F, 0x0062,
    0x006A, 0x0065, 0x0063, 0x0074, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_60DB3F182367: [u16; 17] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0042, 0x006F,
    0x006F, 0x006C, 0x0065, 0x0061, 0x006E, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_750C502EF657: [u16; 15] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0045, 0x0072,
    0x0072, 0x006F, 0x0072, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_7CDF86152DAF: [u16; 14] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x004D, 0x0061,
    0x0074, 0x0068, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_92AD66404C7D: [u16; 14] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0044, 0x0061,
    0x0074, 0x0065, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_A29C10C3A731: [u16; 16] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0052, 0x0065,
    0x0067, 0x0045, 0x0078, 0x0070, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_A48B07A92F54: [u16; 21] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0041, 0x0072,
    0x0072, 0x0061, 0x0079, 0x0042, 0x0075, 0x0066, 0x0066, 0x0065, 0x0072, 0x005D,
    0x0000,
];
pub static RUSTCONV_WSTR_ABAFDB67F6F7: [u16; 6] = [0x0076u16, 0x0061, 0x006C, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_B1EB000C51BD: [u16; 15] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0041, 0x0072,
    0x0072, 0x0061, 0x0079, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_C0C188FE774D: [u16; 19] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0055, 0x006E,
    0x0064, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0064, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_D73F636A3054: [u16; 9] = [0x0077u16, 0x0072, 0x0069, 0x0074, 0x0061, 0x0062, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_E5B08F7FCFCF: [u16; 11] = [
    0x0065u16, 0x006E, 0x0075, 0x006D, 0x0065, 0x0072, 0x0061, 0x0062, 0x006C, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_E75407672A08: [u16; 7] = [0x004Fu16, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_ECCE2E89923E: [u16; 4] = [0x0067u16, 0x0065, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_EDFE6A86B9F3: [u16; 16] = [
    0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x004E, 0x0075,
    0x006D, 0x0062, 0x0065, 0x0072, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_FCABAF3CA758: [u16; 4] = [0x0073u16, 0x0065, 0x0074, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_03CEE110C8CE: [u16; 5] = [0x0073u16, 0x0065, 0x0061, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_05BA185DEC4A: [u16; 15] = [
    0x0064u16, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0050, 0x0072, 0x006F, 0x0070,
    0x0065, 0x0072, 0x0074, 0x0079, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_05D35ACF44B4: [u16; 17] = [
    0x005Fu16, 0x005F, 0x0064, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0047, 0x0065,
    0x0074, 0x0074, 0x0065, 0x0072, 0x005F, 0x005F, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0E9A1C89235F: [u16; 5] = [0x006Bu16, 0x0065, 0x0079, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_13733AD10EA1: [u16; 9] = [0x0069u16, 0x0073, 0x0053, 0x0065, 0x0061, 0x006C, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_1D03D6568156: [u16; 15] = [
    0x0068u16, 0x0061, 0x0073, 0x004F, 0x0077, 0x006E, 0x0050, 0x0072, 0x006F, 0x0070,
    0x0065, 0x0072, 0x0074, 0x0079, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_21774F84B3E2: [u16; 25] = [
    0x0067u16, 0x0065, 0x0074, 0x004F, 0x0077, 0x006E, 0x0050, 0x0072, 0x006F, 0x0070,
    0x0065, 0x0072, 0x0074, 0x0079, 0x0044, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069,
    0x0070, 0x0074, 0x006F, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_22E4065A259F: [u16; 7] = [0x0066u16, 0x0072, 0x0065, 0x0065, 0x007A, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_2A79A62D8945: [u16; 20] = [
    0x0067u16, 0x0065, 0x0074, 0x004F, 0x0077, 0x006E, 0x0050, 0x0072, 0x006F, 0x0070,
    0x0065, 0x0072, 0x0074, 0x0079, 0x004E, 0x0061, 0x006D, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2F8916E0AF2A: [u16; 15] = [
    0x0074u16, 0x006F, 0x004C, 0x006F, 0x0063, 0x0061, 0x006C, 0x0065, 0x0053, 0x0074,
    0x0072, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_34A119323D4D: [u16; 13] = [
    0x0069u16, 0x0073, 0x0045, 0x0078, 0x0074, 0x0065, 0x006E, 0x0073, 0x0069, 0x0062,
    0x006C, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5B19F5A61797: [u16; 9] = [0x0069u16, 0x0073, 0x0046, 0x0072, 0x006F, 0x007A, 0x0065, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_5CB61E821FD6: [u16; 17] = [
    0x0064u16, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0050, 0x0072, 0x006F, 0x0070,
    0x0065, 0x0072, 0x0074, 0x0069, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_661706251797: [u16; 14] = [
    0x0069u16, 0x0073, 0x0050, 0x0072, 0x006F, 0x0074, 0x006F, 0x0074, 0x0079, 0x0070,
    0x0065, 0x004F, 0x0066, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_675522AA76ED: [u16; 7] = [0x0063u16, 0x0072, 0x0065, 0x0061, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_8DC34E6D02C8: [u16; 8] = [0x0076u16, 0x0061, 0x006C, 0x0075, 0x0065, 0x004F, 0x0066, 0x0000];
pub static RUSTCONV_C2R_WSTR_9A550EE51DBB: [u16; 18] = [
    0x0070u16, 0x0072, 0x0065, 0x0076, 0x0065, 0x006E, 0x0074, 0x0045, 0x0078, 0x0074,
    0x0065, 0x006E, 0x0073, 0x0069, 0x006F, 0x006E, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_EC6F92FDF03B: [u16; 15] = [
    0x0067u16, 0x0065, 0x0074, 0x0050, 0x0072, 0x006F, 0x0074, 0x006F, 0x0074, 0x0079,
    0x0070, 0x0065, 0x004F, 0x0066, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F1313B1D509C: [u16; 17] = [
    0x005Fu16, 0x005F, 0x0064, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0053, 0x0065,
    0x0074, 0x0074, 0x0065, 0x0072, 0x005F, 0x005F, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F3258B3CC879: [u16; 21] = [
    0x0070u16, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0049, 0x0073,
    0x0045, 0x006E, 0x0075, 0x006D, 0x0065, 0x0072, 0x0061, 0x0062, 0x006C, 0x0065,
    0x0000,
];

static mut Object_props: [builtin_prop_t; 8] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_05D35ACF44B4.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_defineGetter
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES6 | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_F1313B1D509C.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_defineSetter
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_METHOD | PROPF_ES6 | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_1D03D6568156.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_hasOwnProperty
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
            name: RUSTCONV_C2R_WSTR_661706251797.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_isPrototypeOf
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
            name: RUSTCONV_C2R_WSTR_F3258B3CC879.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_propertyIsEnumerable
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
            name: RUSTCONV_C2R_WSTR_2F8916E0AF2A.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_toLocaleString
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
                Object_toString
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
                Object_valueOf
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

static mut Object_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_OBJECT,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 8]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Object_props as *const builtin_prop_t,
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

static mut ObjectInst_info: builtin_info_t = builtin_info_t {
    class: JSCLASS_OBJECT,
    call: None,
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
};

static mut ObjectConstr_props: [builtin_prop_t; 13] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_675522AA76ED.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_create
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_ES5 | PROPF_METHOD | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_5CB61E821FD6.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_defineProperties
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_ES5 | PROPF_METHOD | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_05BA185DEC4A.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_defineProperty
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_ES5 | PROPF_METHOD | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_22E4065A259F.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_freeze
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
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_21774F84B3E2.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_getOwnPropertyDescriptor
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_ES5 | PROPF_METHOD | (2 as ::core::ffi::c_int) as u32) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_2A79A62D8945.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_getOwnPropertyNames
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
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_EC6F92FDF03B.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_getPrototypeOf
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
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_34A119323D4D.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_isExtensible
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
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_5B19F5A61797.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_isFrozen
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
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_13733AD10EA1.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_isSealed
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
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_0E9A1C89235F.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_keys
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
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_9A550EE51DBB.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_preventExtensions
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
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_03CEE110C8CE.as_ptr() as *const WCHAR,
            invoke: Some(
                Object_seal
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
        },
    ]
};

static mut ObjectConstr_info: builtin_info_t = builtin_info_t {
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
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 13]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const ObjectConstr_props as *const builtin_prop_t,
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
unsafe extern "C" fn Object_toString(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut str: *const u16 = core::ptr::null();
    let mut ret: *mut jsstr_t = core::ptr::null_mut();
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    static mut names: [*const u16; 22] = [
        core::ptr::null(),
        RUSTCONV_WSTR_B1EB000C51BD.as_ptr(),
        RUSTCONV_WSTR_60DB3F182367.as_ptr(),
        RUSTCONV_WSTR_92AD66404C7D.as_ptr(),
        RUSTCONV_WSTR_483EB2729A2B.as_ptr(),
        RUSTCONV_WSTR_750C502EF657.as_ptr(),
        RUSTCONV_WSTR_184B81459618.as_ptr(),
        core::ptr::null(),
        RUSTCONV_WSTR_7CDF86152DAF.as_ptr(),
        RUSTCONV_WSTR_EDFE6A86B9F3.as_ptr(),
        RUSTCONV_WSTR_483EB2729A2B.as_ptr(),
        RUSTCONV_WSTR_A29C10C3A731.as_ptr(),
        RUSTCONV_WSTR_11EC4A355A0E.as_ptr(),
        RUSTCONV_WSTR_483EB2729A2B.as_ptr(),
        RUSTCONV_WSTR_483EB2729A2B.as_ptr(),
        RUSTCONV_WSTR_483EB2729A2B.as_ptr(),
        RUSTCONV_WSTR_A48B07A92F54.as_ptr(),
        RUSTCONV_WSTR_483EB2729A2B.as_ptr(),
        RUSTCONV_WSTR_483EB2729A2B.as_ptr(),
        RUSTCONV_WSTR_483EB2729A2B.as_ptr(),
        RUSTCONV_WSTR_483EB2729A2B.as_ptr(),
        core::ptr::null(),
    ];

    'body: {
        if is_undefined(vthis) != 0 || is_null(vthis) != 0 {
            if (*ctx).version < SCRIPTLANGUAGEVERSION_ES5 {
                str = RUSTCONV_WSTR_483EB2729A2B.as_ptr();
            } else {
                str = if is_null(vthis) != 0 {
                    RUSTCONV_WSTR_0C72794B26BB.as_ptr()
                } else {
                    RUSTCONV_WSTR_C0C188FE774D.as_ptr()
                };
            }
            break 'body;
        }

        hres = to_object(ctx, vthis, &raw mut disp);
        if hres < 0 {
            return hres;
        }

        jsdisp = to_jsdisp(disp);
        if jsdisp.is_null() {
            str = RUSTCONV_WSTR_483EB2729A2B.as_ptr();
        } else if (*(*jsdisp).builtin_info).to_string.is_some() {
            hres = (*(*jsdisp).builtin_info)
                .to_string
                .unwrap_unchecked()(jsdisp, &raw mut ret);
        } else if !names[(*(*jsdisp).builtin_info).class as usize].is_null() {
            str = names[(*(*jsdisp).builtin_info).class as usize];
        } else {
            assert!((*(*jsdisp).builtin_info).class != JSCLASS_NONE);
            WINE_FIXME!("jsdisp->builtin_info->class = %d\n", (*(*jsdisp).builtin_info).class as ::core::ffi::c_int);
            hres = E_FAIL;
        }
        IDispatch_Release(disp);
        if hres < 0 {
            return hres;
        }
    }

    if !r.is_null() {
        if ret.is_null() {
            ret = jsstr_alloc(str);
            if ret.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        *r = jsval_string(ret);
    } else if !ret.is_null() {
        jsstr_release(ret);
    }

    return S_OK;
}
unsafe extern "C" fn Object_toLocaleString(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = to_object(ctx, vthis, &mut disp);
    if hres < 0 {
        return hres;
    }

    jsdisp = to_jsdisp(disp);
    if jsdisp.is_null() {
        WINE_FIXME!("Host object this\n");
        hres = E_FAIL;
    } else {
        hres = jsdisp_call_name(
            jsdisp,
            RUSTCONV_WSTR_BA604A4F9B54.as_ptr(),
            (DISPATCH_METHOD) as WORD,
            0,
            core::ptr::null_mut(),
            r,
        );
    }

    IDispatch_Release(disp);
    return hres;
}
unsafe extern "C" fn Object_valueOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT;
    if is_null_disp(vthis) != 0 {
        if !r.is_null() {
            *r = jsval_null_disp();
        }
        return S_OK;
    }
    hres = to_object(ctx, vthis, &raw mut disp);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_disp(disp);
    } else {
        IDispatch_Release(disp);
    }
    S_OK
}
unsafe extern "C" fn Object_hasOwnProperty(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut();
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut name: *mut jsstr_t = core::ptr::null_mut();
    let mut id: DISPID = 0;
    let mut bstr: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = to_object(ctx, vthis, &raw mut disp);
    if hres < 0 {
        return hres;
    }

    'done: {
        if argc == 0 {
            if !r.is_null() {
                *r = jsval_bool(FALSE);
            }
            break 'done;
        }

        hres = to_string(
            ctx,
            *argv.offset(0 as isize),
            &raw mut name,
        );
        if hres < 0 {
            break 'done;
        }

        jsdisp = to_jsdisp(disp);
        if !jsdisp.is_null() {
            let mut prop_desc: property_desc_t = core::mem::zeroed();
            let mut name_str: *const WCHAR = core::ptr::null();

            name_str = jsstr_flatten(name);
            if name_str.is_null() {
                jsstr_release(name);
                hres = E_OUTOFMEMORY;
                break 'done;
            }

            hres = jsdisp_get_own_property(jsdisp, name_str, (TRUE) as BOOL, &raw mut prop_desc);
            jsstr_release(name);
            if hres < 0 && hres != DISP_E_UNKNOWNNAME {
                break 'done;
            }

            if !r.is_null() {
                *r = jsval_bool((hres == S_OK) as ::core::ffi::c_int);
            }
            hres = S_OK;
            break 'done;
        }

        bstr = SysAllocStringLen(
            core::ptr::null(),
            jsstr_length(name) as UINT,
        );
        if !bstr.is_null() {
            jsstr_flush(name, bstr as *mut WCHAR);
        }
        jsstr_release(name);
        if bstr.is_null() {
            hres = E_OUTOFMEMORY;
            break 'done;
        }

        hres = IDispatch_QueryInterface(
            disp,
            &raw const IID_IDispatchEx,
            &raw mut dispex as *mut *mut ::core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IDispatchEx_GetDispID(
                dispex,
                bstr,
                make_grfdex(ctx, fdexNameCaseSensitive as DWORD),
                &raw mut id,
            );
            IDispatchEx_Release(dispex);
        } else {
            hres = IDispatch_GetIDsOfNames(
                disp,
                &raw const IID_NULL,
                &raw mut bstr,
                1 as UINT,
                (*ctx).lcid,
                &raw mut id,
            );
        }
        SysFreeString(bstr);
        if !r.is_null() {
            *r = jsval_bool((hres >= 0) as ::core::ffi::c_int);
        }
        hres = S_OK;
    }

    IDispatch_Release(disp);
    return hres;
}
unsafe extern "C" fn Object_propertyIsEnumerable(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut prop_desc: property_desc_t = core::mem::zeroed();
    let mut name: *const WCHAR = core::ptr::null();
    let mut name_str: *mut jsstr_t = core::ptr::null_mut();
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = to_object(ctx, vthis, &mut disp);
    if hres < 0 {
        return hres;
    }

    'done: {
        if argc != 1 {
            WINE_FIXME!("argc %d not supported\n", argc as ::core::ffi::c_int);
            hres = E_NOTIMPL;
            break 'done;
        }

        jsdisp = to_jsdisp(disp);
        if jsdisp.is_null() {
            WINE_FIXME!("Host object this\n");
            hres = E_FAIL;
            break 'done;
        }

        hres = to_flat_string(ctx, *argv.add(0 as usize), &mut name_str, &mut name);
        if hres < 0 {
            break 'done;
        }

        hres = jsdisp_get_own_property(jsdisp, name, (TRUE) as BOOL, &mut prop_desc);
        jsstr_release(name_str);
        if hres < 0 && hres != DISP_E_UNKNOWNNAME {
            break 'done;
        }

        if !r.is_null() {
            *r = jsval_bool(
                (hres == S_OK && (prop_desc.flags & PROPF_ENUMERABLE) != 0)
                    as ::core::ffi::c_int,
            );
        }
        hres = S_OK;
    }

    IDispatch_Release(disp);
    return hres;
}
unsafe extern "C" fn Object_isPrototypeOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut jsdisp: *mut jsdisp_t = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hres: HRESULT;

    hres = to_object(ctx, vthis, core::ptr::addr_of_mut!(disp));
    if hres < 0 {
        return hres;
    }

    'body: {
        if r.is_null() {
            break 'body;
        }

        if argc != 0
            && {
                jsthis = to_jsdisp(disp);
                !jsthis.is_null()
            }
            && is_object_instance(*argv.add(0 as usize)) != 0
            && {
                jsdisp = to_jsdisp(get_object(*argv.add(0 as usize)));
                !jsdisp.is_null()
            }
        {
            while !(*jsdisp).prototype.is_null() {
                if (*jsdisp).prototype == jsthis {
                    ret = (TRUE) as BOOL;
                    break;
                }
                jsdisp = (*jsdisp).prototype;
            }
        }

        *r = jsval_bool(ret);
    }

    IDispatch_Release(disp);
    hres
}
unsafe extern "C" fn Object_defineGetter(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut desc: property_desc_t = core::mem::zeroed();
    let mut name: *const WCHAR = core::ptr::null();
    let mut name_str: *mut jsstr_t = core::ptr::null_mut();
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    'done: {
        if is_object_instance(vthis) == 0 {
            break 'done;
        }
        jsthis = to_jsdisp(get_object(vthis));
        if jsthis.is_null() {
            break 'done;
        }

        if argc < 2 as ::core::ffi::c_uint
            || is_object_instance(*argv.offset(1 as isize)) == 0
        {
            return JS_E_FUNCTION_EXPECTED;
        }

        desc.getter = to_jsdisp(get_object(*argv.offset(1 as isize)));
        if desc.getter.is_null() {
            WINE_FIXME!("getter is not JS object\n");
            return E_NOTIMPL;
        }

        hres = to_flat_string(ctx, *argv.offset(0 as isize), &raw mut name_str, &raw mut name);
        if hres < 0 {
            return hres;
        }

        desc.mask = (PROPF_CONFIGURABLE | PROPF_ENUMERABLE) as ::core::ffi::c_uint;
        desc.flags = desc.mask;
        desc.explicit_getter = TRUE as BOOL;
        desc.explicit_setter = FALSE as BOOL;
        desc.explicit_value = FALSE as BOOL;
        desc.setter = core::ptr::null_mut();
        hres = jsdisp_define_property(jsthis, name, &raw mut desc);

        jsstr_release(name_str);
        if hres < 0 {
            return hres;
        }
    }

    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn Object_defineSetter(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut desc: property_desc_t = core::mem::zeroed();
    let mut name: *const WCHAR = core::ptr::null();
    let mut name_str: *mut jsstr_t = core::ptr::null_mut();
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    'done: {
        if is_object_instance(vthis) == 0 || {
            jsthis = to_jsdisp(get_object(vthis));
            jsthis.is_null()
        } {
            break 'done;
        }
        if argc < 2 || is_object_instance(*argv.add(1)) == 0 {
            return JS_E_FUNCTION_EXPECTED;
        }
        desc.setter = to_jsdisp(get_object(*argv.add(1)));
        if desc.setter.is_null() {
            WINE_FIXME!("setter is not JS object\n");
            return E_NOTIMPL;
        }
        hres = to_flat_string(ctx, *argv.add(0), &mut name_str, &mut name);
        if hres < 0 {
            return hres;
        }
        desc.mask = PROPF_CONFIGURABLE | PROPF_ENUMERABLE;
        desc.flags = desc.mask;
        desc.explicit_getter = (FALSE as i32);
        desc.explicit_setter = (TRUE as i32);
        desc.explicit_value = (FALSE as i32);
        desc.getter = core::ptr::null_mut();
        hres = jsdisp_define_property(jsthis, name, &mut desc);

        jsstr_release(name_str);
        if hres < 0 {
            return hres;
        }
    }
    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn Object_get_proto_(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = to_object(ctx, vthis, &raw mut disp);
    if hres < 0 {
        return hres;
    }

    'done: {
        if r.is_null() {
            break 'done;
        }

        jsthis = to_jsdisp(disp);
        if jsthis.is_null() {
            WINE_FIXME!("Host object this\n");
            hres = E_FAIL;
            break 'done;
        }

        *r = if !(*jsthis).prototype.is_null() {
            jsval_obj(jsdisp_addref((*jsthis).prototype))
        } else {
            jsval_null()
        };
    }

    IDispatch_Release(disp);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn Object_set_proto_(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut jsthis: *mut jsdisp_t = core::ptr::null_mut();
    let mut proto: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if is_undefined(vthis) != 0 || is_null(vthis) != 0 {
        return JS_E_OBJECT_EXPECTED;
    }
    if argc == 0 {
        if !r.is_null() {
            *r = jsval_undefined();
        }
        return S_OK;
    }
    'done: {
        if is_object_instance(vthis) == 0 {
            break 'done;
        }
        jsthis = to_jsdisp(get_object(vthis));
        if jsthis.is_null() {
            break 'done;
        }

        if is_null(*argv.offset(0 as isize)) != 0 {
            proto = core::ptr::null_mut();
        } else if is_object_instance(*argv.offset(0 as isize)) != 0 {
            proto = to_jsdisp(get_object(*argv.offset(0 as isize)));
            if proto.is_null() {
                WINE_FIXME!("Host object value\n");
                return E_FAIL;
            }
        } else {
            break 'done;
        }

        hres = jsdisp_change_prototype(jsthis, proto);
        if hres < 0 {
            return hres;
        }
    }
    return if !r.is_null() {
        jsval_copy(*argv.offset(0 as isize), r)
    } else {
        S_OK
    };
}
unsafe extern "C" fn release_property_descriptor(desc: *mut property_desc_t) {
    if (*desc).explicit_value != 0 {
        jsval_release((*desc).value);
    }
    if !(*desc).getter.is_null() {
        jsdisp_release((*desc).getter);
    }
    if !(*desc).setter.is_null() {
        jsdisp_release((*desc).setter);
    }
}
unsafe extern "C" fn to_property_descriptor(ctx: *mut script_ctx_t, attr_obj: *mut jsdisp_t, desc: *mut property_desc_t) -> HRESULT {
    let mut id: DISPID = 0;
    let mut v: jsval_t = core::mem::zeroed();
    let mut b: BOOL = 0;
    let mut hres: HRESULT;

    memset(desc as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, ::core::mem::size_of::<property_desc_t>() as size_t);
    (*desc).value = jsval_undefined();

    hres = jsdisp_get_id(attr_obj, RUSTCONV_WSTR_E5B08F7FCFCF.as_ptr(), 0, &raw mut id);
    if hres >= 0 {
        (*desc).mask |= PROPF_ENUMERABLE;
        hres = jsdisp_propget(attr_obj, id, &raw mut v);
        if hres < 0 {
            return hres;
        }
        hres = to_boolean(v, &raw mut b);
        jsval_release(v);
        if hres < 0 {
            return hres;
        }
        if b != 0 {
            (*desc).flags |= PROPF_ENUMERABLE;
        }
    } else if hres != DISP_E_UNKNOWNNAME {
        return hres;
    }

    hres = jsdisp_get_id(attr_obj, RUSTCONV_WSTR_25E5293FE345.as_ptr(), 0, &raw mut id);
    if hres >= 0 {
        (*desc).mask |= PROPF_CONFIGURABLE;
        hres = jsdisp_propget(attr_obj, id, &raw mut v);
        if hres < 0 {
            return hres;
        }
        hres = to_boolean(v, &raw mut b);
        jsval_release(v);
        if hres < 0 {
            return hres;
        }
        if b != 0 {
            (*desc).flags |= PROPF_CONFIGURABLE;
        }
    } else if hres != DISP_E_UNKNOWNNAME {
        return hres;
    }

    hres = jsdisp_get_id(attr_obj, RUSTCONV_WSTR_ABAFDB67F6F7.as_ptr(), 0, &raw mut id);
    if hres >= 0 {
        hres = jsdisp_propget(attr_obj, id, &raw mut (*desc).value);
        if hres < 0 {
            return hres;
        }
        (*desc).explicit_value = (TRUE as i32);
    } else if hres != DISP_E_UNKNOWNNAME {
        return hres;
    }

    hres = jsdisp_get_id(attr_obj, RUSTCONV_WSTR_D73F636A3054.as_ptr(), 0, &raw mut id);
    if hres >= 0 {
        (*desc).mask |= PROPF_WRITABLE;
        hres = jsdisp_propget(attr_obj, id, &raw mut v);
        if hres >= 0 {
            hres = to_boolean(v, &raw mut b);
            jsval_release(v);
            if hres >= 0 && b != 0 {
                (*desc).flags |= PROPF_WRITABLE;
            }
        }
    } else if hres == DISP_E_UNKNOWNNAME {
        hres = S_OK;
    }
    if hres < 0 {
        release_property_descriptor(desc);
        return hres;
    }

    hres = jsdisp_get_id(attr_obj, RUSTCONV_WSTR_ECCE2E89923E.as_ptr(), 0, &raw mut id);
    if hres >= 0 {
        (*desc).explicit_getter = (TRUE as i32);
        hres = jsdisp_propget(attr_obj, id, &raw mut v);
        if hres >= 0 && is_undefined(v) == 0 {
            if is_object_instance(v) == 0 {
                WINE_FIXME!("getter is not an object\n");
                jsval_release(v);
                hres = E_FAIL;
            } else {
                (*desc).getter = to_jsdisp(get_object(v));
                if (*desc).getter.is_null() {
                    WINE_FIXME!("getter is not JS object\n");
                }
            }
        }
    } else if hres == DISP_E_UNKNOWNNAME {
        hres = S_OK;
    }
    if hres < 0 {
        release_property_descriptor(desc);
        return hres;
    }

    hres = jsdisp_get_id(attr_obj, RUSTCONV_WSTR_FCABAF3CA758.as_ptr(), 0, &raw mut id);
    if hres >= 0 {
        (*desc).explicit_setter = (TRUE as i32);
        hres = jsdisp_propget(attr_obj, id, &raw mut v);
        if hres >= 0 && is_undefined(v) == 0 {
            if is_object_instance(v) == 0 {
                WINE_FIXME!("setter is not an object\n");
                jsval_release(v);
                hres = E_FAIL;
            } else {
                (*desc).setter = to_jsdisp(get_object(v));
                if (*desc).setter.is_null() {
                    WINE_FIXME!("setter is not JS object\n");
                }
            }
        }
    } else if hres == DISP_E_UNKNOWNNAME {
        hres = S_OK;
    }
    if hres < 0 {
        release_property_descriptor(desc);
        return hres;
    }

    if (*desc).explicit_getter != 0 || (*desc).explicit_setter != 0 {
        if (*desc).explicit_value != 0 {
            hres = JS_E_PROP_DESC_MISMATCH;
        } else if (*desc).mask & PROPF_WRITABLE != 0 {
            hres = JS_E_INVALID_WRITABLE_PROP_DESC;
        }
    }

    if hres < 0 {
        release_property_descriptor(desc);
    }
    return hres;
}
unsafe extern "C" fn jsdisp_define_properties(ctx: *mut script_ctx_t, obj: *mut jsdisp_t, list_val: jsval_t) -> HRESULT {
    let mut id: DISPID = DISPID_STARTENUM as DISPID;
    let mut prop_desc: property_desc_t = core::mem::zeroed();
    let mut list_disp: *mut IDispatch = core::ptr::null_mut();
    let mut list_obj: *mut jsdisp_t;
    let mut desc_obj: *mut jsdisp_t;
    let mut desc_val: jsval_t = core::mem::zeroed();
    let mut name: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = to_object(ctx, list_val, core::ptr::addr_of_mut!(list_disp));
    if hres < 0 as HRESULT {
        return hres;
    }

    list_obj = to_jsdisp(list_disp);
    if list_obj.is_null() {
        WINE_FIXME!("non-JS list obj\n");
        IDispatch_Release(list_disp);
        return E_NOTIMPL as HRESULT;
    }

    while 1 != 0 {
        hres = jsdisp_next_prop(list_obj, id, JSDISP_ENUM_OWN_ENUMERABLE, core::ptr::addr_of_mut!(id));
        if hres != S_OK as HRESULT {
            break;
        }

        hres = jsdisp_propget(list_obj, id, core::ptr::addr_of_mut!(desc_val));
        if hres < 0 as HRESULT {
            break;
        }

        if is_object_instance(desc_val) == 0 || {
            desc_obj = to_jsdisp(get_object(desc_val));
            desc_obj.is_null()
        } {
            jsval_release(desc_val);
            break;
        }

        hres = to_property_descriptor(ctx, desc_obj, core::ptr::addr_of_mut!(prop_desc));
        jsdisp_release(desc_obj);
        if hres < 0 as HRESULT {
            break;
        }

        hres = IDispatchEx_GetMemberName(to_dispex(list_obj), id, core::ptr::addr_of_mut!(name));
        if hres >= 0 as HRESULT {
            hres = jsdisp_define_property(obj, name as *const WCHAR, core::ptr::addr_of_mut!(prop_desc));
        }
        release_property_descriptor(core::ptr::addr_of_mut!(prop_desc));
        if hres < 0 as HRESULT {
            break;
        }
    }

    jsdisp_release(list_obj);
    if hres < 0 as HRESULT { hres } else { S_OK as HRESULT }
}
unsafe extern "C" fn Object_defineProperty(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut prop_desc: property_desc_t = core::mem::zeroed();
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut attr_obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut name: *const WCHAR = core::ptr::null();
    let mut name_str: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if argc < 1 || is_object_instance(*argv.offset(0 as isize)) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }
    obj = to_jsdisp(get_object(*argv.offset(0 as isize)));
    if obj.is_null() {
        WINE_FIXME!("not implemented non-JS object\n");
        return E_NOTIMPL;
    }

    hres = to_flat_string(
        ctx,
        if argc >= 2 {
            *argv.offset(1 as isize)
        } else {
            jsval_undefined()
        },
        &raw mut name_str,
        &raw mut name,
    );
    if hres < 0 {
        return hres;
    }

    if argc >= 3 && is_object_instance(*argv.offset(2 as isize)) != 0 {
        attr_obj = to_jsdisp(get_object(*argv.offset(2 as isize)));
        if !attr_obj.is_null() {
            hres = to_property_descriptor(ctx, attr_obj, &raw mut prop_desc);
        } else {
            WINE_FIXME!("not implemented non-JS object\n");
            hres = E_NOTIMPL;
        }
    } else {
        hres = JS_E_OBJECT_EXPECTED;
    }

    if hres < 0 {
        jsstr_release(name_str);
        return hres;
    }

    hres = jsdisp_define_property(obj, name, &raw mut prop_desc);
    jsstr_release(name_str);
    release_property_descriptor(&raw mut prop_desc);
    if hres >= 0 && !r.is_null() {
        *r = jsval_obj(jsdisp_addref(obj));
    }
    return hres;
}
unsafe extern "C" fn Object_defineProperties(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    if argc < 1 || is_object_instance(*argv.offset(0 as isize)) == 0 || {
        obj = to_jsdisp(get_object(*argv.offset(0 as isize)));
        obj.is_null()
    } {
        WINE_FIXME!("not an object\n");
        return E_NOTIMPL;
    }

    hres = jsdisp_define_properties(
        ctx,
        obj,
        if argc >= 2 {
            *argv.offset(1 as isize)
        } else {
            jsval_undefined()
        },
    );
    if hres >= 0 && !r.is_null() {
        *r = jsval_obj(jsdisp_addref(obj));
    }
    return hres;
}
unsafe extern "C" fn Object_getOwnPropertyDescriptor(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut prop_desc: property_desc_t = core::mem::zeroed::<property_desc_t>();
    let mut obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut desc_obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut name: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut name_str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut hres: HRESULT = 0;

    if argc < 1 || is_object_instance(*argv.offset(0 as isize)) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }
    obj = to_jsdisp(get_object(*argv.offset(0 as isize)));
    if obj.is_null() {
        WINE_FIXME!("not implemented non-JS object\n");
        return E_NOTIMPL;
    }

    hres = to_flat_string(
        ctx,
        if argc >= 2 {
            *argv.offset(1 as isize)
        } else {
            jsval_undefined()
        },
        &raw mut name_str,
        &raw mut name,
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_get_own_property(obj, name, (FALSE) as BOOL, &raw mut prop_desc);
    jsstr_release(name_str);
    if hres == DISP_E_UNKNOWNNAME {
        if !r.is_null() {
            *r = jsval_undefined();
        }
        return S_OK;
    }
    if hres < 0 {
        return hres;
    }

    hres = create_object(ctx, core::ptr::null_mut::<jsdisp_t>(), &raw mut desc_obj);
    if hres < 0 {
        return hres;
    }

    if prop_desc.explicit_getter != 0 || prop_desc.explicit_setter != 0 {
        hres = jsdisp_define_data_property(
            desc_obj,
            RUSTCONV_WSTR_ECCE2E89923E.as_ptr(),
            PROPF_ALL,
            if !prop_desc.getter.is_null() {
                jsval_obj(prop_desc.getter)
            } else {
                jsval_undefined()
            },
        );
        if hres >= 0 {
            hres = jsdisp_define_data_property(
                desc_obj,
                RUSTCONV_WSTR_FCABAF3CA758.as_ptr(),
                PROPF_ALL,
                if !prop_desc.setter.is_null() {
                    jsval_obj(prop_desc.setter)
                } else {
                    jsval_undefined()
                },
            );
        }
    } else {
        hres = jsdisp_propput_name(desc_obj, RUSTCONV_WSTR_ABAFDB67F6F7.as_ptr(), prop_desc.value);
        if hres >= 0 {
            hres = jsdisp_define_data_property(
                desc_obj,
                RUSTCONV_WSTR_D73F636A3054.as_ptr(),
                PROPF_ALL,
                jsval_bool(((prop_desc.flags & PROPF_WRITABLE) != 0) as ::core::ffi::c_int),
            );
        }
    }
    if hres >= 0 {
        hres = jsdisp_define_data_property(
            desc_obj,
            RUSTCONV_WSTR_E5B08F7FCFCF.as_ptr(),
            PROPF_ALL,
            jsval_bool(((prop_desc.flags & PROPF_ENUMERABLE) != 0) as ::core::ffi::c_int),
        );
    }
    if hres >= 0 {
        hres = jsdisp_define_data_property(
            desc_obj,
            RUSTCONV_WSTR_25E5293FE345.as_ptr(),
            PROPF_ALL,
            jsval_bool(((prop_desc.flags & PROPF_CONFIGURABLE) != 0) as ::core::ffi::c_int),
        );
    }

    release_property_descriptor(&raw mut prop_desc);
    if hres >= 0 && !r.is_null() {
        *r = jsval_obj(desc_obj);
    } else {
        jsdisp_release(desc_obj);
    }
    return hres;
}
unsafe extern "C" fn Object_create(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut proto: *mut jsdisp_t = core::ptr::null_mut();
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if argc == 0
        || (is_object_instance(*argv.add(0 as usize)) == 0
            && is_null(*argv.add(0 as usize)) == 0)
    {
        WINE_FIXME!("Invalid arg\n");
        return E_INVALIDARG;
    }

    if argc != 0 && is_object_instance(*argv.add(0 as usize)) != 0 {
        if !get_object(*argv.add(0 as usize)).is_null() {
            proto = to_jsdisp(
                get_object(*argv.add(0 as usize)),
            );
        }
        if proto.is_null() {
            WINE_FIXME!("Non-JS prototype\n");
            return E_NOTIMPL;
        }
    } else if is_null(*argv.add(0 as usize)) == 0 {
        WINE_FIXME!("Invalid arg %s\n", debugstr_jsval(if argc != 0 { *argv.add(0 as usize) } else { jsval_undefined() }));
        return E_INVALIDARG;
    }

    hres = create_dispex(ctx, &raw const ObjectInst_info, proto, &raw mut obj);
    if hres < 0 {
        return hres;
    }

    if argc >= 2
        && is_undefined(*argv.add(1 as usize)) == 0
    {
        hres = jsdisp_define_properties(ctx, obj, *argv.add(1 as usize));
    }

    if hres >= 0 && !r.is_null() {
        *r = jsval_obj(obj);
    } else {
        jsdisp_release(obj);
    }
    hres
}
unsafe extern "C" fn Object_getPrototypeOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    if argc == 0 || is_object_instance(*argv.add(0 as usize)) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }
    obj = to_jsdisp(get_object(*argv.add(0 as usize)));
    if !r.is_null() {
        *r = if !obj.is_null() && !(*obj).prototype.is_null() {
            jsval_obj(jsdisp_addref((*obj).prototype))
        } else {
            jsval_null()
        };
    }
    return S_OK;
}
unsafe extern "C" fn object_keys(
    ctx: *mut script_ctx_t,
    arg: jsval_t,
    enum_type: jsdisp_enum_type,
    r: *mut jsval_t,
) -> HRESULT {
    let mut id: DISPID = DISPID_STARTENUM;
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    let mut array: *mut jsdisp_t = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut key: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if is_object_instance(arg) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }

    obj = to_jsdisp(get_object(arg));
    if obj.is_null() {
        WINE_FIXME!("Non-JS object\n");
        return E_NOTIMPL;
    }

    hres = create_array(ctx, 0, &raw mut array);
    if hres < 0 {
        return hres;
    }

    loop {
        hres = jsdisp_next_prop(obj, id, enum_type, &raw mut id);
        if hres != S_OK {
            break;
        }

        hres = jsdisp_get_prop_name(obj, id, &raw mut key);
        if hres < 0 {
            break;
        }

        let idx = i;
        i = i.wrapping_add(1);
        hres = jsdisp_propput_idx(array, idx as DWORD, jsval_string(key));
        jsstr_release(key);

        if !(hres == S_OK) {
            break;
        }
    }

    if hres >= 0 && !r.is_null() {
        *r = jsval_obj(array);
    } else {
        jsdisp_release(array);
    }
    return hres;
}
unsafe extern "C" fn Object_keys(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let arg: jsval_t = if argc != 0 { *argv.add(0 as usize) } else { jsval_undefined() };
    return object_keys(ctx, arg, JSDISP_ENUM_OWN_ENUMERABLE, r);
}
unsafe extern "C" fn Object_getOwnPropertyNames(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let arg: jsval_t = if argc != 0 {
        *argv.offset(0 as isize)
    } else {
        jsval_undefined()
    };

    return object_keys(ctx, arg, JSDISP_ENUM_OWN, r);
}
unsafe extern "C" fn Object_preventExtensions(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
        return JS_E_OBJECT_EXPECTED;
    }
    obj = to_jsdisp(get_object(*argv.offset(0 as isize)));
    if obj.is_null() {
        WINE_FIXME!("Non-JS object\n");
        return E_NOTIMPL;
    }
    (*obj).extensible = (FALSE as u8);
    if !r.is_null() {
        *r = jsval_obj(jsdisp_addref(obj));
    }
    return S_OK;
}
unsafe extern "C" fn Object_freeze(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();
    if argc == 0 || is_object_instance(*argv.add(0 as usize)) == 0 {
        WARN!("argument is not an object\n");
        return JS_E_OBJECT_EXPECTED;
    }
    TRACE!("(%s)\n", debugstr_jsval(*argv.add(0)));
    obj = to_jsdisp(get_object(*argv.add(0 as usize)));
    if obj.is_null() {
        FIXME!("Non-JS object\n");
        return E_NOTIMPL;
    }
    jsdisp_freeze(obj, (FALSE) as BOOL);
    if !r.is_null() {
        *r = jsval_obj(jsdisp_addref(obj));
    }
    return S_OK;
}
unsafe extern "C" fn Object_seal(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: u32,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut obj: *mut jsdisp_t;

    if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
        WARN!(b"argument is not an object\n\0".as_ptr() as PCHAR);
        return JS_E_OBJECT_EXPECTED;
    }

    obj = to_jsdisp(get_object(*argv.offset(0 as isize)));
    if obj.is_null() {
        return E_NOTIMPL;
    }

    jsdisp_freeze(obj, (TRUE) as BOOL);
    if !r.is_null() {
        *r = jsval_obj(jsdisp_addref(obj));
    }
    return S_OK;
}
unsafe extern "C" fn Object_isExtensible(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();

    if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
        WARN!("argument is not an object\n");
        return JS_E_OBJECT_EXPECTED;
    }

    obj = to_jsdisp(get_object(*argv.offset(0 as isize)));
    if obj.is_null() {
        return E_NOTIMPL;
    }

    if !r.is_null() {
        *r = jsval_bool((*obj).extensible as BOOL);
    }
    return S_OK;
}
unsafe extern "C" fn Object_isFrozen(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t;

    if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
        WARN!(b"argument is not an object\n\0".as_ptr() as PCHAR);
        return JS_E_OBJECT_EXPECTED;
    }

    obj = to_jsdisp(get_object(*argv.offset(0 as isize)));
    if obj.is_null() {
        return E_NOTIMPL;
    }

    if !r.is_null() {
        *r = jsval_bool(jsdisp_is_frozen(obj, (FALSE) as BOOL));
    }
    return S_OK;
}
unsafe extern "C" fn Object_isSealed(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut obj: *mut jsdisp_t = core::ptr::null_mut();

    if argc == 0 || is_object_instance(*argv.offset(0 as isize)) == 0 {
        WARN!(b"argument is not an object\n\0".as_ptr() as PCHAR);
        return JS_E_OBJECT_EXPECTED;
    }

    obj = to_jsdisp(get_object(*argv.offset(0 as isize)));
    if obj.is_null() {
        return E_NOTIMPL;
    }

    if !r.is_null() {
        *r = jsval_bool(jsdisp_is_frozen(obj, (TRUE) as BOOL));
    }
    return S_OK;
}
unsafe extern "C" fn ObjectConstr_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut hres: HRESULT = 0;
    WINE_TRACE!("\n");
    match (flags as core::ffi::c_int) as u32 {
        DISPATCH_METHOD | DISPATCH_CONSTRUCT => {
            let mut obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
            if argc != 0 {
                if is_undefined(*argv.offset(0 as isize)) == 0
                    && is_null(*argv.offset(0 as isize)) == 0
                {
                    let mut disp: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
                    hres = to_object(
                        ctx,
                        *argv.offset(0 as isize),
                        core::ptr::addr_of_mut!(disp),
                    );
                    if hres < 0 as HRESULT {
                        return hres;
                    }
                    if !r.is_null() {
                        *r = jsval_disp(disp);
                    } else {
                        IDispatch_Release(disp);
                    }
                    return S_OK;
                }
            }
            hres = create_object(
                ctx,
                core::ptr::null_mut::<jsdisp_t>(),
                core::ptr::addr_of_mut!(obj),
            );
            if hres < 0 as HRESULT {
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
pub unsafe extern "C" fn create_object_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    return create_builtin_constructor(ctx, Some(ObjectConstr_value), RUSTCONV_WSTR_E75407672A08.as_ptr() as *const u16, &ObjectConstr_info, PROPF_CONSTR as _, object_prototype, ret);
}
#[no_mangle]
pub unsafe extern "C" fn create_object_prototype(ctx: *mut script_ctx_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    return create_dispex(ctx, &raw const Object_info, core::ptr::null_mut::<jsdisp_t>(), ret);
}
#[no_mangle]
pub unsafe extern "C" fn create_object(ctx: *mut script_ctx_t, constr: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut object: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    object = calloc((1 as size_t) as _, (core::mem::size_of::<jsdisp_t>() as size_t) as _) as *mut jsdisp_t;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    hres = init_dispex_from_constr(
        object,
        ctx,
        core::ptr::addr_of!(ObjectInst_info),
        if !constr.is_null() { constr } else { (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_constr },
    );
    if hres < 0 {
        free(object as *mut core::ffi::c_void);
        return hres;
    }
    *ret = object;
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
// #include <assert.h>
//
// #include "jscript.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// static HRESULT Object_toString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     const WCHAR *str = NULL;
//     jsstr_t *ret = NULL;
//     jsdisp_t *jsdisp;
//     IDispatch *disp;
//     HRESULT hres;
//
//     /* Keep in sync with jsclass_t enum */
//     static const WCHAR *names[] = {
//         NULL,
//         L"[object Array]",
//         L"[object Boolean]",
//         L"[object Date]",
//         L"[object Object]",
//         L"[object Error]",
//         L"[object Function]",
//         NULL,
//         L"[object Math]",
//         L"[object Number]",
//         L"[object Object]",
//         L"[object RegExp]",
//         L"[object String]",
//         L"[object Object]",
//         L"[object Object]",
//         L"[object Object]",
//         L"[object ArrayBuffer]",
//         L"[object Object]",
//         L"[object Object]",
//         L"[object Object]",
//         L"[object Object]",
//         NULL
//     };
//
//     TRACE("\n");
//
//     if(is_undefined(vthis) || is_null(vthis)) {
//         if(ctx->version < SCRIPTLANGUAGEVERSION_ES5)
//             str = L"[object Object]";
//         else
//             str = is_null(vthis) ? L"[object Null]" : L"[object Undefined]";
//         goto set_output;
//     }
//
//     hres = to_object(ctx, vthis, &disp);
//     if(FAILED(hres))
//         return hres;
//
//     jsdisp = to_jsdisp(disp);
//     if(!jsdisp) {
//         str = L"[object Object]";
//     }else if(jsdisp->builtin_info->to_string) {
//         hres = jsdisp->builtin_info->to_string(jsdisp, &ret);
//     }else if(names[jsdisp->builtin_info->class]) {
//         str = names[jsdisp->builtin_info->class];
//     }else {
//         assert(jsdisp->builtin_info->class != JSCLASS_NONE);
//         FIXME("jsdisp->builtin_info->class = %d\n", jsdisp->builtin_info->class);
//         hres = E_FAIL;
//     }
//     IDispatch_Release(disp);
//     if(FAILED(hres))
//         return hres;
//
// set_output:
//     if(r) {
//         if(!ret) {
//             ret = jsstr_alloc(str);
//             if(!ret)
//                 return E_OUTOFMEMORY;
//         }
//         *r = jsval_string(ret);
//     }else if(ret) {
//         jsstr_release(ret);
//     }
//
//     return S_OK;
// }
//
// static HRESULT Object_toLocaleString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsdisp;
//     IDispatch *disp;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = to_object(ctx, vthis, &disp);
//     if(FAILED(hres))
//         return hres;
//
//     if(!(jsdisp = to_jsdisp(disp))) {
//         FIXME("Host object this\n");
//         hres = E_FAIL;
//         goto done;
//     }
//
//     hres = jsdisp_call_name(jsdisp, L"toString", DISPATCH_METHOD, 0, NULL, r);
// done:
//     IDispatch_Release(disp);
//     return hres;
// }
//
// static HRESULT Object_valueOf(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     IDispatch *disp;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(is_null_disp(vthis)) {
//         if(r) *r = jsval_null_disp();
//         return S_OK;
//     }
//
//     hres = to_object(ctx, vthis, &disp);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_disp(disp);
//     else
//         IDispatch_Release(disp);
//     return S_OK;
// }
//
// static HRESULT Object_hasOwnProperty(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     IDispatchEx *dispex;
//     jsdisp_t *jsdisp;
//     IDispatch *disp;
//     jsstr_t *name;
//     DISPID id;
//     BSTR bstr;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = to_object(ctx, vthis, &disp);
//     if(FAILED(hres))
//         return hres;
//
//     if(!argc) {
//         if(r)
//             *r = jsval_bool(FALSE);
//         goto done;
//     }
//
//     hres = to_string(ctx, argv[0], &name);
//     if(FAILED(hres))
//         goto done;
//
//     if((jsdisp = to_jsdisp(disp))) {
//         property_desc_t prop_desc;
//         const WCHAR *name_str;
//
//         name_str = jsstr_flatten(name);
//         if(!name_str) {
//             jsstr_release(name);
//             hres = E_OUTOFMEMORY;
//             goto done;
//         }
//
//         hres = jsdisp_get_own_property(jsdisp, name_str, TRUE, &prop_desc);
//         jsstr_release(name);
//         if(FAILED(hres) && hres != DISP_E_UNKNOWNNAME)
//             goto done;
//
//         if(r) *r = jsval_bool(hres == S_OK);
//         hres = S_OK;
//         goto done;
//     }
//
//
//     bstr = SysAllocStringLen(NULL, jsstr_length(name));
//     if(bstr)
//         jsstr_flush(name, bstr);
//     jsstr_release(name);
//     if(!bstr) {
//         hres = E_OUTOFMEMORY;
//         goto done;
//     }
//
//     hres = IDispatch_QueryInterface(disp, &IID_IDispatchEx, (void**)&dispex);
//     if(SUCCEEDED(hres)) {
//         hres = IDispatchEx_GetDispID(dispex, bstr, make_grfdex(ctx, fdexNameCaseSensitive), &id);
//         IDispatchEx_Release(dispex);
//     }else {
//         hres = IDispatch_GetIDsOfNames(disp, &IID_NULL, &bstr, 1, ctx->lcid, &id);
//     }
//     SysFreeString(bstr);
//     if(r)
//         *r = jsval_bool(SUCCEEDED(hres));
//     hres = S_OK;
// done:
//     IDispatch_Release(disp);
//     return hres;
// }
//
// static HRESULT Object_propertyIsEnumerable(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     property_desc_t prop_desc;
//     const WCHAR *name;
//     jsstr_t *name_str;
//     jsdisp_t *jsdisp;
//     IDispatch *disp;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = to_object(ctx, vthis, &disp);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc != 1) {
//         FIXME("argc %d not supported\n", argc);
//         hres = E_NOTIMPL;
//         goto done;
//     }
//
//     if(!(jsdisp = to_jsdisp(disp))) {
//         FIXME("Host object this\n");
//         hres = E_FAIL;
//         goto done;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &name_str, &name);
//     if(FAILED(hres))
//         goto done;
//
//     hres = jsdisp_get_own_property(jsdisp, name, TRUE, &prop_desc);
//     jsstr_release(name_str);
//     if(FAILED(hres) && hres != DISP_E_UNKNOWNNAME)
//         goto done;
//
//     if(r)
//         *r = jsval_bool(hres == S_OK && (prop_desc.flags & PROPF_ENUMERABLE) != 0);
//     hres = S_OK;
// done:
//     IDispatch_Release(disp);
//     return hres;
// }
//
// static HRESULT Object_isPrototypeOf(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *jsthis, *jsdisp;
//     IDispatch *disp;
//     BOOL ret = FALSE;
//     HRESULT hres;
//
//     hres = to_object(ctx, vthis, &disp);
//     if(FAILED(hres))
//         return hres;
//
//     if(!r)
//         goto done;
//
//     if(argc && (jsthis = to_jsdisp(disp)) && is_object_instance(argv[0]) &&
//        (jsdisp = to_jsdisp(get_object(argv[0])))) {
//         while(jsdisp->prototype) {
//             if(jsdisp->prototype == jsthis) {
//                 ret = TRUE;
//                 break;
//             }
//             jsdisp = jsdisp->prototype;
//         }
//     }
//
//     *r = jsval_bool(ret);
// done:
//     IDispatch_Release(disp);
//     return hres;
// }
//
// static HRESULT Object_defineGetter(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     property_desc_t desc;
//     const WCHAR *name;
//     jsstr_t *name_str;
//     jsdisp_t *jsthis;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!is_object_instance(vthis) || !(jsthis = to_jsdisp(get_object(vthis))))
//         goto done;
//
//     if(argc < 2 || !is_object_instance(argv[1]))
//         return JS_E_FUNCTION_EXPECTED;
//
//     desc.getter = to_jsdisp(get_object(argv[1]));
//     if(!desc.getter) {
//         FIXME("getter is not JS object\n");
//         return E_NOTIMPL;
//     }
//     /* FIXME: Check IsCallable */
//
//     hres = to_flat_string(ctx, argv[0], &name_str, &name);
//     if(FAILED(hres))
//         return hres;
//
//     desc.flags = desc.mask = PROPF_CONFIGURABLE | PROPF_ENUMERABLE;
//     desc.explicit_getter = TRUE;
//     desc.explicit_setter = FALSE;
//     desc.explicit_value  = FALSE;
//     desc.setter = NULL;
//     hres = jsdisp_define_property(jsthis, name, &desc);
//
//     jsstr_release(name_str);
//     if(FAILED(hres))
//         return hres;
// done:
//     if(r)
//         *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT Object_defineSetter(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     property_desc_t desc;
//     const WCHAR *name;
//     jsstr_t *name_str;
//     jsdisp_t *jsthis;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!is_object_instance(vthis) || !(jsthis = to_jsdisp(get_object(vthis))))
//         goto done;
//
//     if(argc < 2 || !is_object_instance(argv[1]))
//         return JS_E_FUNCTION_EXPECTED;
//
//     desc.setter = to_jsdisp(get_object(argv[1]));
//     if(!desc.setter) {
//         FIXME("setter is not JS object\n");
//         return E_NOTIMPL;
//     }
//     /* FIXME: Check IsCallable */
//
//     hres = to_flat_string(ctx, argv[0], &name_str, &name);
//     if(FAILED(hres))
//         return hres;
//
//     desc.flags = desc.mask = PROPF_CONFIGURABLE | PROPF_ENUMERABLE;
//     desc.explicit_getter = FALSE;
//     desc.explicit_setter = TRUE;
//     desc.explicit_value  = FALSE;
//     desc.getter = NULL;
//     hres = jsdisp_define_property(jsthis, name, &desc);
//
//     jsstr_release(name_str);
//     if(FAILED(hres))
//         return hres;
// done:
//     if(r)
//         *r = jsval_undefined();
//     return S_OK;
// }
//
// HRESULT Object_get_proto_(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *jsthis;
//     IDispatch *disp;
//     HRESULT hres;
//
//     TRACE("%s\n", debugstr_jsval(vthis));
//
//     hres = to_object(ctx, vthis, &disp);
//     if(FAILED(hres))
//         return hres;
//
//     if(!r)
//         goto done;
//
//     if(!(jsthis = to_jsdisp(disp))) {
//         FIXME("Host object this\n");
//         hres = E_FAIL;
//         goto done;
//     }
//
//     *r = jsthis->prototype
//         ? jsval_obj(jsdisp_addref(jsthis->prototype))
//         : jsval_null();
// done:
//     IDispatch_Release(disp);
//     return hres;
// }
//
// HRESULT Object_set_proto_(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *jsthis, *proto;
//     HRESULT hres;
//
//     TRACE("%s\n", debugstr_jsval(vthis));
//
//     if(is_undefined(vthis) || is_null(vthis))
//         return JS_E_OBJECT_EXPECTED;
//     if(!argc) {
//         if(r)
//             *r = jsval_undefined();
//         return S_OK;
//     }
//     if(!is_object_instance(vthis) || !(jsthis = to_jsdisp(get_object(vthis))))
//         goto done;
//
//     if(is_null(argv[0])) {
//         proto = NULL;
//     }else if(is_object_instance(argv[0])) {
//         proto = to_jsdisp(get_object(argv[0]));
//         if(!proto) {
//             FIXME("Host object value\n");
//             return E_FAIL;
//         }
//     }else
//         goto done;
//
//     hres = jsdisp_change_prototype(jsthis, proto);
//     if(FAILED(hres))
//         return hres;
//
// done:
//     return r ? jsval_copy(argv[0], r) : S_OK;
// }
//
// static const builtin_prop_t Object_props[] = {
//     {L"__defineGetter__",      Object_defineGetter,          PROPF_METHOD|PROPF_ES6|2},
//     {L"__defineSetter__",      Object_defineSetter,          PROPF_METHOD|PROPF_ES6|2},
//     {L"hasOwnProperty",        Object_hasOwnProperty,        PROPF_METHOD|1},
//     {L"isPrototypeOf",         Object_isPrototypeOf,         PROPF_METHOD|1},
//     {L"propertyIsEnumerable",  Object_propertyIsEnumerable,  PROPF_METHOD|1},
//     {L"toLocaleString",        Object_toLocaleString,        PROPF_METHOD},
//     {L"toString",              Object_toString,              PROPF_METHOD},
//     {L"valueOf",               Object_valueOf,               PROPF_METHOD}
// };
//
// static const builtin_info_t Object_info = {
//     .class      = JSCLASS_OBJECT,
//     .props_cnt  = ARRAY_SIZE(Object_props),
//     .props      = Object_props,
// };
//
// static const builtin_info_t ObjectInst_info = {
//     .class = JSCLASS_OBJECT,
// };
//
// static void release_property_descriptor(property_desc_t *desc)
// {
//     if(desc->explicit_value)
//         jsval_release(desc->value);
//     if(desc->getter)
//         jsdisp_release(desc->getter);
//     if(desc->setter)
//         jsdisp_release(desc->setter);
// }
//
// static HRESULT to_property_descriptor(script_ctx_t *ctx, jsdisp_t *attr_obj, property_desc_t *desc)
// {
//     DISPID id;
//     jsval_t v;
//     BOOL b;
//     HRESULT hres;
//
//     memset(desc, 0, sizeof(*desc));
//     desc->value = jsval_undefined();
//
//     hres = jsdisp_get_id(attr_obj, L"enumerable", 0, &id);
//     if(SUCCEEDED(hres)) {
//         desc->mask |= PROPF_ENUMERABLE;
//         hres = jsdisp_propget(attr_obj, id, &v);
//         if(FAILED(hres))
//             return hres;
//         hres = to_boolean(v, &b);
//         jsval_release(v);
//         if(FAILED(hres))
//             return hres;
//         if(b)
//             desc->flags |= PROPF_ENUMERABLE;
//     }else if(hres != DISP_E_UNKNOWNNAME) {
//         return hres;
//     }
//
//     hres = jsdisp_get_id(attr_obj, L"configurable", 0, &id);
//     if(SUCCEEDED(hres)) {
//         desc->mask |= PROPF_CONFIGURABLE;
//         hres = jsdisp_propget(attr_obj, id, &v);
//         if(FAILED(hres))
//             return hres;
//         hres = to_boolean(v, &b);
//         jsval_release(v);
//         if(FAILED(hres))
//             return hres;
//         if(b)
//             desc->flags |= PROPF_CONFIGURABLE;
//     }else if(hres != DISP_E_UNKNOWNNAME) {
//         return hres;
//     }
//
//     hres = jsdisp_get_id(attr_obj, L"value", 0, &id);
//     if(SUCCEEDED(hres)) {
//         hres = jsdisp_propget(attr_obj, id, &desc->value);
//         if(FAILED(hres))
//             return hres;
//         desc->explicit_value = TRUE;
//     }else if(hres != DISP_E_UNKNOWNNAME) {
//         return hres;
//     }
//
//     hres = jsdisp_get_id(attr_obj, L"writable", 0, &id);
//     if(SUCCEEDED(hres)) {
//         desc->mask |= PROPF_WRITABLE;
//         hres = jsdisp_propget(attr_obj, id, &v);
//         if(SUCCEEDED(hres)) {
//             hres = to_boolean(v, &b);
//             jsval_release(v);
//             if(SUCCEEDED(hres) && b)
//                 desc->flags |= PROPF_WRITABLE;
//         }
//     }else if(hres == DISP_E_UNKNOWNNAME) {
//         hres = S_OK;
//     }
//     if(FAILED(hres)) {
//         release_property_descriptor(desc);
//         return hres;
//     }
//
//     hres = jsdisp_get_id(attr_obj, L"get", 0, &id);
//     if(SUCCEEDED(hres)) {
//         desc->explicit_getter = TRUE;
//         hres = jsdisp_propget(attr_obj, id, &v);
//         if(SUCCEEDED(hres) && !is_undefined(v)) {
//             if(!is_object_instance(v)) {
//                 FIXME("getter is not an object\n");
//                 jsval_release(v);
//                 hres = E_FAIL;
//             }else {
//                 /* FIXME: Check IsCallable */
//                 desc->getter = to_jsdisp(get_object(v));
//                 if(!desc->getter)
//                     FIXME("getter is not JS object\n");
//             }
//         }
//     }else if(hres == DISP_E_UNKNOWNNAME) {
//         hres = S_OK;
//     }
//     if(FAILED(hres)) {
//         release_property_descriptor(desc);
//         return hres;
//     }
//
//     hres = jsdisp_get_id(attr_obj, L"set", 0, &id);
//     if(SUCCEEDED(hres)) {
//         desc->explicit_setter = TRUE;
//         hres = jsdisp_propget(attr_obj, id, &v);
//         if(SUCCEEDED(hres) && !is_undefined(v)) {
//             if(!is_object_instance(v)) {
//                 FIXME("setter is not an object\n");
//                 jsval_release(v);
//                 hres = E_FAIL;
//             }else {
//                 /* FIXME: Check IsCallable */
//                 desc->setter = to_jsdisp(get_object(v));
//                 if(!desc->setter)
//                     FIXME("setter is not JS object\n");
//             }
//         }
//     }else if(hres == DISP_E_UNKNOWNNAME) {
//         hres = S_OK;
//     }
//     if(FAILED(hres)) {
//         release_property_descriptor(desc);
//         return hres;
//     }
//
//     if(desc->explicit_getter || desc->explicit_setter) {
//         if(desc->explicit_value)
//             hres = JS_E_PROP_DESC_MISMATCH;
//         else if(desc->mask & PROPF_WRITABLE)
//             hres = JS_E_INVALID_WRITABLE_PROP_DESC;
//     }
//
//     if(FAILED(hres))
//         release_property_descriptor(desc);
//     return hres;
// }
//
// static HRESULT jsdisp_define_properties(script_ctx_t *ctx, jsdisp_t *obj, jsval_t list_val)
// {
//     DISPID id = DISPID_STARTENUM;
//     property_desc_t prop_desc;
//     IDispatch *list_disp;
//     jsdisp_t *list_obj, *desc_obj;
//     jsval_t desc_val;
//     BSTR name;
//     HRESULT hres;
//
//     hres = to_object(ctx, list_val, &list_disp);
//     if(FAILED(hres))
//         return hres;
//
//     if(!(list_obj = to_jsdisp(list_disp))) {
//         FIXME("non-JS list obj\n");
//         IDispatch_Release(list_disp);
//         return E_NOTIMPL;
//     }
//
//     while(1) {
//         hres = jsdisp_next_prop(list_obj, id, JSDISP_ENUM_OWN_ENUMERABLE, &id);
//         if(hres != S_OK)
//             break;
//
//         hres = jsdisp_propget(list_obj, id, &desc_val);
//         if(FAILED(hres))
//             break;
//
//         if(!is_object_instance(desc_val) || !(desc_obj = to_jsdisp(get_object(desc_val)))) {
//             jsval_release(desc_val);
//             break;
//         }
//
//         hres = to_property_descriptor(ctx, desc_obj, &prop_desc);
//         jsdisp_release(desc_obj);
//         if(FAILED(hres))
//             break;
//
//         hres = IDispatchEx_GetMemberName(to_dispex(list_obj), id, &name);
//         if(SUCCEEDED(hres))
//             hres = jsdisp_define_property(obj, name, &prop_desc);
//         release_property_descriptor(&prop_desc);
//         if(FAILED(hres))
//             break;
//     }
//
//     jsdisp_release(list_obj);
//     return FAILED(hres) ? hres : S_OK;
// }
//
// static HRESULT Object_defineProperty(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//                                      unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     property_desc_t prop_desc;
//     jsdisp_t *obj, *attr_obj;
//     const WCHAR *name;
//     jsstr_t *name_str;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(argc < 1 || !is_object_instance(argv[0]))
//         return JS_E_OBJECT_EXPECTED;
//     obj = to_jsdisp(get_object(argv[0]));
//     if(!obj) {
//         FIXME("not implemented non-JS object\n");
//         return E_NOTIMPL;
//     }
//
//     hres = to_flat_string(ctx, argc >= 2 ? argv[1] : jsval_undefined(), &name_str, &name);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc >= 3 && is_object_instance(argv[2])) {
//         attr_obj = to_jsdisp(get_object(argv[2]));
//         if(attr_obj) {
//             hres = to_property_descriptor(ctx, attr_obj, &prop_desc);
//         }else {
//             FIXME("not implemented non-JS object\n");
//             hres = E_NOTIMPL;
//         }
//     }else {
//         hres = JS_E_OBJECT_EXPECTED;
//     }
//
//     if(FAILED(hres))
//     {
//         jsstr_release(name_str);
//         return hres;
//     }
//
//     hres = jsdisp_define_property(obj, name, &prop_desc);
//     jsstr_release(name_str);
//     release_property_descriptor(&prop_desc);
//     if(SUCCEEDED(hres) && r)
//         *r = jsval_obj(jsdisp_addref(obj));
//     return hres;
// }
//
// static HRESULT Object_defineProperties(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//                                      unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *obj;
//     HRESULT hres;
//
//     if(argc < 1 || !is_object_instance(argv[0]) || !(obj = to_jsdisp(get_object(argv[0])))) {
//         FIXME("not an object\n");
//         return E_NOTIMPL;
//     }
//
//     TRACE("%p\n", obj);
//
//     hres = jsdisp_define_properties(ctx, obj, argc >= 2 ? argv[1] : jsval_undefined());
//     if(SUCCEEDED(hres) && r)
//         *r = jsval_obj(jsdisp_addref(obj));
//     return hres;
// }
//
// static HRESULT Object_getOwnPropertyDescriptor(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//                                                unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     property_desc_t prop_desc;
//     jsdisp_t *obj, *desc_obj;
//     const WCHAR *name;
//     jsstr_t *name_str;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(argc < 1 || !is_object_instance(argv[0]))
//         return JS_E_OBJECT_EXPECTED;
//     obj = to_jsdisp(get_object(argv[0]));
//     if(!obj) {
//         FIXME("not implemented non-JS object\n");
//         return E_NOTIMPL;
//     }
//
//     hres = to_flat_string(ctx, argc >= 2 ? argv[1] : jsval_undefined(), &name_str, &name);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_get_own_property(obj, name, FALSE, &prop_desc);
//     jsstr_release(name_str);
//     if(hres == DISP_E_UNKNOWNNAME) {
//         if(r) *r = jsval_undefined();
//         return S_OK;
//     }
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_object(ctx, NULL, &desc_obj);
//     if(FAILED(hres))
//         return hres;
//
//     if(prop_desc.explicit_getter || prop_desc.explicit_setter) {
//         hres = jsdisp_define_data_property(desc_obj, L"get", PROPF_ALL,
//                 prop_desc.getter ? jsval_obj(prop_desc.getter) : jsval_undefined());
//         if(SUCCEEDED(hres))
//             hres = jsdisp_define_data_property(desc_obj, L"set", PROPF_ALL,
//                     prop_desc.setter ? jsval_obj(prop_desc.setter) : jsval_undefined());
//     }else {
//         hres = jsdisp_propput_name(desc_obj, L"value", prop_desc.value);
//         if(SUCCEEDED(hres))
//             hres = jsdisp_define_data_property(desc_obj, L"writable", PROPF_ALL,
//                     jsval_bool(!!(prop_desc.flags & PROPF_WRITABLE)));
//     }
//     if(SUCCEEDED(hres))
//         hres = jsdisp_define_data_property(desc_obj, L"enumerable", PROPF_ALL,
//                 jsval_bool(!!(prop_desc.flags & PROPF_ENUMERABLE)));
//     if(SUCCEEDED(hres))
//         hres = jsdisp_define_data_property(desc_obj, L"configurable", PROPF_ALL,
//                 jsval_bool(!!(prop_desc.flags & PROPF_CONFIGURABLE)));
//
//     release_property_descriptor(&prop_desc);
//     if(SUCCEEDED(hres) && r)
//         *r = jsval_obj(desc_obj);
//     else
//         jsdisp_release(desc_obj);
//     return hres;
// }
//
// static HRESULT Object_create(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//                              unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *proto = NULL, *obj;
//     HRESULT hres;
//
//     if(!argc || (!is_object_instance(argv[0]) && !is_null(argv[0]))) {
//         FIXME("Invalid arg\n");
//         return E_INVALIDARG;
//     }
//
//     TRACE("(%s)\n", debugstr_jsval(argv[0]));
//
//     if(argc && is_object_instance(argv[0])) {
//         if(get_object(argv[0]))
//             proto = to_jsdisp(get_object(argv[0]));
//         if(!proto) {
//             FIXME("Non-JS prototype\n");
//             return E_NOTIMPL;
//         }
//     }else if(!is_null(argv[0])) {
//         FIXME("Invalid arg %s\n", debugstr_jsval(argc ? argv[0] : jsval_undefined()));
//         return E_INVALIDARG;
//     }
//
//     hres = create_dispex(ctx, &ObjectInst_info, proto, &obj);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc >= 2 && !is_undefined(argv[1]))
//         hres = jsdisp_define_properties(ctx, obj, argv[1]);
//
//     if(SUCCEEDED(hres) && r)
//         *r = jsval_obj(obj);
//     else
//         jsdisp_release(obj);
//     return hres;
// }
//
// static HRESULT Object_getPrototypeOf(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//                                      unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *obj;
//
//     if(!argc || !is_object_instance(argv[0]))
//         return JS_E_OBJECT_EXPECTED;
//
//     TRACE("(%s)\n", debugstr_jsval(argv[0]));
//
//     obj = to_jsdisp(get_object(argv[0]));
//     if(r)
//         *r = obj && obj->prototype
//             ? jsval_obj(jsdisp_addref(obj->prototype))
//             : jsval_null();
//     return S_OK;
// }
//
// static HRESULT object_keys(script_ctx_t *ctx, jsval_t arg, enum jsdisp_enum_type enum_type, jsval_t *r)
// {
//     DISPID id = DISPID_STARTENUM;
//     jsdisp_t *obj, *array;
//     unsigned i = 0;
//     jsstr_t *key;
//     HRESULT hres;
//
//     if(!is_object_instance(arg))
//         return JS_E_OBJECT_EXPECTED;
//
//     obj = to_jsdisp(get_object(arg));
//     if(!obj) {
//         FIXME("Non-JS object\n");
//         return E_NOTIMPL;
//     }
//
//     hres = create_array(ctx, 0, &array);
//     if(FAILED(hres))
//         return hres;
//
//     do {
//         hres = jsdisp_next_prop(obj, id, enum_type, &id);
//         if(hres != S_OK)
//             break;
//
//         hres = jsdisp_get_prop_name(obj, id, &key);
//         if(FAILED(hres))
//             break;
//
//         hres = jsdisp_propput_idx(array, i++, jsval_string(key));
//         jsstr_release(key);
//     } while(hres == S_OK);
//
//     if(SUCCEEDED(hres) && r)
//         *r = jsval_obj(array);
//     else
//         jsdisp_release(array);
//     return hres;
// }
//
// static HRESULT Object_keys(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//                            unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsval_t arg = argc ? argv[0] : jsval_undefined();
//
//     TRACE("(%s)\n", debugstr_jsval(arg));
//
//     return object_keys(ctx, arg, JSDISP_ENUM_OWN_ENUMERABLE, r);
// }
//
// static HRESULT Object_getOwnPropertyNames(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//                                           unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsval_t arg = argc ? argv[0] : jsval_undefined();
//
//     TRACE("(%s)\n", debugstr_jsval(arg));
//
//     return object_keys(ctx, arg, JSDISP_ENUM_OWN, r);
// }
//
// static HRESULT Object_preventExtensions(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *obj;
//
//     if(!argc || !is_object_instance(argv[0]))
//         return JS_E_OBJECT_EXPECTED;
//
//     TRACE("(%s)\n", debugstr_jsval(argv[0]));
//
//     obj = to_jsdisp(get_object(argv[0]));
//     if(!obj) {
//         FIXME("Non-JS object\n");
//         return E_NOTIMPL;
//     }
//
//     obj->extensible = FALSE;
//     if(r) *r = jsval_obj(jsdisp_addref(obj));
//     return S_OK;
// }
//
// static HRESULT Object_freeze(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc,
//                              jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *obj;
//
//     if(!argc || !is_object_instance(argv[0])) {
//         WARN("argument is not an object\n");
//         return JS_E_OBJECT_EXPECTED;
//     }
//
//     TRACE("(%s)\n", debugstr_jsval(argv[0]));
//
//     obj = to_jsdisp(get_object(argv[0]));
//     if(!obj) {
//         FIXME("Non-JS object\n");
//         return E_NOTIMPL;
//     }
//
//     jsdisp_freeze(obj, FALSE);
//     if(r) *r = jsval_obj(jsdisp_addref(obj));
//     return S_OK;
// }
//
// static HRESULT Object_seal(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc,
//                            jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *obj;
//
//     if(!argc || !is_object_instance(argv[0])) {
//         WARN("argument is not an object\n");
//         return JS_E_OBJECT_EXPECTED;
//     }
//
//     TRACE("(%s)\n", debugstr_jsval(argv[0]));
//
//     obj = to_jsdisp(get_object(argv[0]));
//     if(!obj) {
//         FIXME("Non-JS object\n");
//         return E_NOTIMPL;
//     }
//
//     jsdisp_freeze(obj, TRUE);
//     if(r) *r = jsval_obj(jsdisp_addref(obj));
//     return S_OK;
// }
//
// static HRESULT Object_isExtensible(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *obj;
//
//     if(!argc || !is_object_instance(argv[0])) {
//         WARN("argument is not an object\n");
//         return JS_E_OBJECT_EXPECTED;
//     }
//
//     TRACE("(%s)\n", debugstr_jsval(argv[0]));
//
//     obj = to_jsdisp(get_object(argv[0]));
//     if(!obj) {
//         FIXME("Non-JS object\n");
//         return E_NOTIMPL;
//     }
//
//     if(r) *r = jsval_bool(obj->extensible);
//     return S_OK;
// }
//
// static HRESULT Object_isFrozen(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc,
//                                jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *obj;
//
//     if(!argc || !is_object_instance(argv[0])) {
//         WARN("argument is not an object\n");
//         return JS_E_OBJECT_EXPECTED;
//     }
//
//     TRACE("(%s)\n", debugstr_jsval(argv[0]));
//
//     obj = to_jsdisp(get_object(argv[0]));
//     if(!obj) {
//         FIXME("Non-JS object\n");
//         return E_NOTIMPL;
//     }
//
//     if(r) *r = jsval_bool(jsdisp_is_frozen(obj, FALSE));
//     return S_OK;
// }
//
// static HRESULT Object_isSealed(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc,
//                                jsval_t *argv, jsval_t *r)
// {
//     jsdisp_t *obj;
//
//     if(!argc || !is_object_instance(argv[0])) {
//         WARN("argument is not an object\n");
//         return JS_E_OBJECT_EXPECTED;
//     }
//
//     TRACE("(%s)\n", debugstr_jsval(argv[0]));
//
//     obj = to_jsdisp(get_object(argv[0]));
//     if(!obj) {
//         FIXME("Non-JS object\n");
//         return E_NOTIMPL;
//     }
//
//     if(r) *r = jsval_bool(jsdisp_is_frozen(obj, TRUE));
//     return S_OK;
// }
//
// static const builtin_prop_t ObjectConstr_props[] = {
//     {L"create",                   Object_create,                      PROPF_ES5|PROPF_METHOD|2},
//     {L"defineProperties",         Object_defineProperties,            PROPF_ES5|PROPF_METHOD|2},
//     {L"defineProperty",           Object_defineProperty,              PROPF_ES5|PROPF_METHOD|2},
//     {L"freeze",                   Object_freeze,                      PROPF_ES5|PROPF_METHOD|1},
//     {L"getOwnPropertyDescriptor", Object_getOwnPropertyDescriptor,    PROPF_ES5|PROPF_METHOD|2},
//     {L"getOwnPropertyNames",      Object_getOwnPropertyNames,         PROPF_ES5|PROPF_METHOD|1},
//     {L"getPrototypeOf",           Object_getPrototypeOf,              PROPF_ES5|PROPF_METHOD|1},
//     {L"isExtensible",             Object_isExtensible,                PROPF_ES5|PROPF_METHOD|1},
//     {L"isFrozen",                 Object_isFrozen,                    PROPF_ES5|PROPF_METHOD|1},
//     {L"isSealed",                 Object_isSealed,                    PROPF_ES5|PROPF_METHOD|1},
//     {L"keys",                     Object_keys,                        PROPF_ES5|PROPF_METHOD|1},
//     {L"preventExtensions",        Object_preventExtensions,           PROPF_ES5|PROPF_METHOD|1},
//     {L"seal",                     Object_seal,                        PROPF_ES5|PROPF_METHOD|1},
// };
//
// static const builtin_info_t ObjectConstr_info = {
//     .class     = JSCLASS_FUNCTION,
//     .call      = Function_value,
//     .props_cnt = ARRAY_SIZE(ObjectConstr_props),
//     .props     = ObjectConstr_props,
// };
//
// static HRESULT ObjectConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     HRESULT hres;
//
//     TRACE("\n");
//
//     switch(flags) {
//     case DISPATCH_METHOD:
//     case DISPATCH_CONSTRUCT: {
//         jsdisp_t *obj;
//
//         if(argc) {
//             if(!is_undefined(argv[0]) && !is_null(argv[0])) {
//                 IDispatch *disp;
//
//                 hres = to_object(ctx, argv[0], &disp);
//                 if(FAILED(hres))
//                     return hres;
//
//                 if(r)
//                     *r = jsval_disp(disp);
//                 else
//                     IDispatch_Release(disp);
//                 return S_OK;
//             }
//         }
//
//         hres = create_object(ctx, NULL, &obj);
//         if(FAILED(hres))
//             return hres;
//
//         if(r)
//             *r = jsval_obj(obj);
//         else
//             jsdisp_release(obj);
//         break;
//     }
//
//     default:
//         FIXME("unimplemented flags: %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// HRESULT create_object_constr(script_ctx_t *ctx, jsdisp_t *object_prototype, jsdisp_t **ret)
// {
//     return create_builtin_constructor(ctx, ObjectConstr_value, L"Object", &ObjectConstr_info, PROPF_CONSTR,
//             object_prototype, ret);
// }
//
// HRESULT create_object_prototype(script_ctx_t *ctx, jsdisp_t **ret)
// {
//     return create_dispex(ctx, &Object_info, NULL, ret);
// }
//
// HRESULT create_object(script_ctx_t *ctx, jsdisp_t *constr, jsdisp_t **ret)
// {
//     jsdisp_t *object;
//     HRESULT hres;
//
//     object = calloc(1, sizeof(jsdisp_t));
//     if(!object)
//         return E_OUTOFMEMORY;
//
//     hres = init_dispex_from_constr(object, ctx, &ObjectInst_info, constr ? constr : ctx->object_constr);
//     if(FAILED(hres)) {
//         free(object);
//         return hres;
//     }
//
//     *ret = object;
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
