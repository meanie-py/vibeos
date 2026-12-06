// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::compile::compile_script;
use crate::jscript::engine::exec_source;
use crate::jscript::error::handle_dispatch_exception;
use crate::jscript::engine::lookup_global_host;
use crate::jscript::compile::release_bytecode;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_032457B73691: [u16; 12] = [
    0x0063u16, 0x006F, 0x006E, 0x0073, 0x0074, 0x0072, 0x0075, 0x0063, 0x0074, 0x006F,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_44EB30BDA1AD: [u16; 7] = [0x006Cu16, 0x0065, 0x006E, 0x0067, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_5E5EAD504B3B: [u16; 10] = [0x0070u16, 0x0072, 0x006F, 0x0074, 0x006F, 0x0074, 0x0079, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_75CA8B4A6C16: [u16; 7] = [0x0063u16, 0x0061, 0x006C, 0x006C, 0x0065, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_B3B885455EDD: [u16; 35] = [
    0x000Au16, 0x0066, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0028,
    0x0029, 0x0020, 0x007B, 0x000A, 0x0020, 0x0020, 0x0020, 0x0020, 0x005B, 0x006E,
    0x0061, 0x0074, 0x0069, 0x0076, 0x0065, 0x0020, 0x0063, 0x006F, 0x0064, 0x0065,
    0x005D, 0x000A, 0x007D, 0x000A, 0x0000,
];
pub static RUSTCONV_WSTR_D4AE8D285ED9: [u16; 9] = [0x0046u16, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_FBFC33346A1E: [u16; 10] = [0x0061u16, 0x0072, 0x0067, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_2BFE0A590FD6: [u16; 5] = [0x0063u16, 0x0061, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_44EB30BDA1AD: [u16; 7] = [0x006Cu16, 0x0065, 0x006E, 0x0067, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_5E5EAD504B3B: [u16; 10] = [0x0070u16, 0x0072, 0x006F, 0x0074, 0x006F, 0x0074, 0x0079, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_99D1F7F85996: [u16; 7] = [0x0063u16, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_B7567D14C17C: [u16; 5] = [0x0062u16, 0x0069, 0x006E, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_ED74286C50BB: [u16; 6] = [0x0061u16, 0x0070, 0x0070, 0x006C, 0x0079, 0x0000];
pub static RUSTCONV_C2R_WSTR_FBFC33346A1E: [u16; 10] = [0x0061u16, 0x0072, 0x0067, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0073, 0x0000];

static mut Arguments_props: [builtin_prop_t; 1] = unsafe {
    [builtin_prop_t {
        name: RUSTCONV_C2R_WSTR_99D1F7F85996.as_ptr() as *const WCHAR,
        invoke: None,
        flags: 0 as DWORD,
        getter: Some(
            Arguments_get_caller
                as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, *mut jsval_t) -> HRESULT,
        ),
        setter: None,
    }]
};

static mut Arguments_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_ARGUMENTS,
        call: Some(
            Arguments_value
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
        props: &raw const Arguments_props as *const builtin_prop_t,
        destructor: Some(Arguments_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
        addref: None,
        release: None,
        on_put: None,
        lookup_prop: Some(
            Arguments_lookup_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    *const WCHAR,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        next_prop: Some(
            Arguments_next_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        prop_get: Some(
            Arguments_prop_get
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        prop_put: Some(
            Arguments_prop_put
                as unsafe extern "C" fn(*mut jsdisp_t, ::core::ffi::c_uint, jsval_t) -> HRESULT,
        ),
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: Some(
            Arguments_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut Arguments_ES5_info: builtin_info_t = unsafe {
    builtin_info_t {
        class: JSCLASS_ARGUMENTS,
        call: Some(
            Arguments_value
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
        destructor: Some(Arguments_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
        addref: None,
        release: None,
        on_put: None,
        lookup_prop: Some(
            Arguments_lookup_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    *const WCHAR,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        next_prop: Some(
            Arguments_next_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        prop_get: Some(
            Arguments_prop_get
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        prop_put: Some(
            Arguments_prop_put
                as unsafe extern "C" fn(*mut jsdisp_t, ::core::ffi::c_uint, jsval_t) -> HRESULT,
        ),
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: Some(
            Arguments_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    }
};

static mut Function_props: [builtin_prop_t; 7] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_ED74286C50BB.as_ptr() as *const WCHAR,
            invoke: Some(
                Function_apply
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
            name: RUSTCONV_C2R_WSTR_FBFC33346A1E.as_ptr() as *const WCHAR,
            invoke: None,
            flags: PROPF_HTML as DWORD,
            getter: Some(
                Function_get_arguments
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_B7567D14C17C.as_ptr() as *const WCHAR,
            invoke: Some(
                Function_bind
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
            name: RUSTCONV_C2R_WSTR_2BFE0A590FD6.as_ptr() as *const WCHAR,
            invoke: Some(
                Function_call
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
            name: RUSTCONV_C2R_WSTR_99D1F7F85996.as_ptr() as *const WCHAR,
            invoke: None,
            flags: PROPF_HTML as DWORD,
            getter: Some(
                Function_get_caller
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_44EB30BDA1AD.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                Function_get_length
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_BA604A4F9B54.as_ptr() as *const WCHAR,
            invoke: Some(
                Function_toString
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

static mut Function_info: builtin_info_t = builtin_info_t {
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
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 7]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const Function_props as *const builtin_prop_t,
        destructor: Some(Function_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
            Function_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut FunctionInst_props: [builtin_prop_t; 3] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_FBFC33346A1E.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                Function_get_arguments
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_99D1F7F85996.as_ptr() as *const WCHAR,
            invoke: None,
            flags: PROPF_HTML as DWORD,
            getter: Some(
                Function_get_caller
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_44EB30BDA1AD.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                Function_get_length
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

static mut FunctionInst_info: builtin_info_t = builtin_info_t {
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
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 3]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const FunctionInst_props as *const builtin_prop_t,
        destructor: Some(Function_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
            Function_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut NativeFunctionVtbl: function_vtbl_t = unsafe {
    _function_vtbl_t {
        call: Some(
            NativeFunction_call
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    *mut FunctionInstance,
                    jsval_t,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        toString: Some(
            NativeFunction_toString
                as unsafe extern "C" fn(*mut FunctionInstance, *mut *mut jsstr_t) -> HRESULT,
        ),
        get_code: Some(
            NativeFunction_get_code
                as unsafe extern "C" fn(*mut FunctionInstance) -> *mut function_code_t,
        ),
        destructor: Some(
            NativeFunction_destructor as unsafe extern "C" fn(*mut FunctionInstance) -> (),
        ),
        gc_traverse: Some(
            no_gc_traverse
                as unsafe extern "C" fn(
                    *mut gc_ctx,
                    gc_traverse_op,
                    *mut FunctionInstance,
                ) -> HRESULT,
        ),
    }
};

static mut InterpretedFunction_props: [builtin_prop_t; 4] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_FBFC33346A1E.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                Function_get_arguments
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_99D1F7F85996.as_ptr() as *const WCHAR,
            invoke: None,
            flags: PROPF_HTML as DWORD,
            getter: Some(
                Function_get_caller
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_44EB30BDA1AD.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                Function_get_length
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_5E5EAD504B3B.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                InterpretedFunction_get_prototype
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: Some(
                InterpretedFunction_set_prototype
                    as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, jsval_t) -> HRESULT,
            ),
        },
    ]
};

static mut InterpretedFunction_info: builtin_info_t = builtin_info_t {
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
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 4]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const InterpretedFunction_props as *const builtin_prop_t,
        destructor: Some(Function_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
            Function_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut InterpretedFunctionVtbl: function_vtbl_t = unsafe {
    _function_vtbl_t {
        call: Some(
            InterpretedFunction_call
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    *mut FunctionInstance,
                    jsval_t,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        toString: Some(
            InterpretedFunction_toString
                as unsafe extern "C" fn(*mut FunctionInstance, *mut *mut jsstr_t) -> HRESULT,
        ),
        get_code: Some(
            InterpretedFunction_get_code
                as unsafe extern "C" fn(*mut FunctionInstance) -> *mut function_code_t,
        ),
        destructor: Some(
            InterpretedFunction_destructor as unsafe extern "C" fn(*mut FunctionInstance) -> (),
        ),
        gc_traverse: Some(
            InterpretedFunction_gc_traverse
                as unsafe extern "C" fn(
                    *mut gc_ctx,
                    gc_traverse_op,
                    *mut FunctionInstance,
                ) -> HRESULT,
        ),
    }
};

static mut HostFunction_info: builtin_info_t = unsafe {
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
        destructor: Some(Function_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
            Function_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    }
};

static mut HostFunctionVtbl: function_vtbl_t = unsafe {
    _function_vtbl_t {
        call: Some(
            HostFunction_call
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    *mut FunctionInstance,
                    jsval_t,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        toString: Some(
            HostFunction_toString
                as unsafe extern "C" fn(*mut FunctionInstance, *mut *mut jsstr_t) -> HRESULT,
        ),
        get_code: Some(
            HostFunction_get_code
                as unsafe extern "C" fn(*mut FunctionInstance) -> *mut function_code_t,
        ),
        destructor: Some(
            HostFunction_destructor as unsafe extern "C" fn(*mut FunctionInstance) -> (),
        ),
        gc_traverse: Some(
            HostFunction_gc_traverse
                as unsafe extern "C" fn(
                    *mut gc_ctx,
                    gc_traverse_op,
                    *mut FunctionInstance,
                ) -> HRESULT,
        ),
    }
};

static mut HostConstructor_info: builtin_info_t = unsafe {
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
        destructor: Some(Function_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
        addref: Some(HostConstructor_addref as unsafe extern "C" fn(*mut jsdisp_t) -> ULONG),
        release: Some(HostConstructor_release as unsafe extern "C" fn(*mut jsdisp_t) -> ULONG),
        on_put: None,
        lookup_prop: Some(
            HostConstructor_lookup_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    *const WCHAR,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        next_prop: None,
        prop_get: None,
        prop_put: None,
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: Some(
            Function_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    }
};

static mut HostConstructorVtbl: function_vtbl_t = unsafe {
    _function_vtbl_t {
        call: Some(
            HostConstructor_call
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    *mut FunctionInstance,
                    jsval_t,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        toString: Some(
            HostConstructor_toString
                as unsafe extern "C" fn(*mut FunctionInstance, *mut *mut jsstr_t) -> HRESULT,
        ),
        get_code: Some(
            HostConstructor_get_code
                as unsafe extern "C" fn(*mut FunctionInstance) -> *mut function_code_t,
        ),
        destructor: Some(
            HostConstructor_destructor as unsafe extern "C" fn(*mut FunctionInstance) -> (),
        ),
        gc_traverse: Some(
            HostConstructor_gc_traverse
                as unsafe extern "C" fn(
                    *mut gc_ctx,
                    gc_traverse_op,
                    *mut FunctionInstance,
                ) -> HRESULT,
        ),
    }
};

static mut BindFunction_props: [builtin_prop_t; 3] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_FBFC33346A1E.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                BindFunction_get_arguments
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_99D1F7F85996.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                BindFunction_get_caller
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_44EB30BDA1AD.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                Function_get_length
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

static mut BindFunction_info: builtin_info_t = builtin_info_t {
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
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 3]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const BindFunction_props as *const builtin_prop_t,
        destructor: Some(Function_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
            Function_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut BindFunctionVtbl: function_vtbl_t = unsafe {
    _function_vtbl_t {
        call: Some(
            BindFunction_call
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    *mut FunctionInstance,
                    jsval_t,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        toString: Some(
            BindFunction_toString
                as unsafe extern "C" fn(*mut FunctionInstance, *mut *mut jsstr_t) -> HRESULT,
        ),
        get_code: Some(
            BindFunction_get_code
                as unsafe extern "C" fn(*mut FunctionInstance) -> *mut function_code_t,
        ),
        destructor: Some(
            BindFunction_destructor as unsafe extern "C" fn(*mut FunctionInstance) -> (),
        ),
        gc_traverse: Some(
            BindFunction_gc_traverse
                as unsafe extern "C" fn(
                    *mut gc_ctx,
                    gc_traverse_op,
                    *mut FunctionInstance,
                ) -> HRESULT,
        ),
    }
};

#[repr(C)]
pub struct FunctionInstance {
    pub dispex: jsdisp_t,
    pub vtbl: *const function_vtbl_t,
    pub flags: u32,
    pub length: u32,
}

#[repr(C)]
pub struct _function_vtbl_t {
    pub call: Option<
        unsafe extern "C" fn(
            *mut script_ctx_t,
            *mut FunctionInstance,
            jsval_t,
            u32,
            u32,
            *mut jsval_t,
            *mut jsval_t,
        ) -> HRESULT,
    >,
    pub toString: Option<
        unsafe extern "C" fn(*mut FunctionInstance, *mut *mut jsstr_t) -> HRESULT,
    >,
    pub get_code: Option<unsafe extern "C" fn(*mut FunctionInstance) -> *mut function_code_t>,
    pub destructor: Option<unsafe extern "C" fn(*mut FunctionInstance)>,
    pub gc_traverse: Option<
        unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut FunctionInstance) -> HRESULT,
    >,
}
pub type function_vtbl_t = _function_vtbl_t;

#[repr(C)]
pub struct InterpretedFunction {
    pub function: FunctionInstance,
    pub scope_chain: *mut scope_chain_t,
    pub code: *mut bytecode_t,
    pub func_code: *mut function_code_t,
}

#[repr(C)]
pub struct NativeFunction {
    pub function: FunctionInstance,
    pub proc: builtin_invoke_t,
    pub name: *const u16,
}

#[repr(C)]
pub struct BindFunction {
    pub function: FunctionInstance,
    pub target: *mut FunctionInstance,
    pub this: jsval_t,
    pub argc: u32,
    pub args: [jsval_t; 1],
}

#[repr(C)]
pub struct HostFunction {
    pub function: FunctionInstance,
    pub name: *const u16,
    pub id: u32,
    pub iid: u32,
    pub flags: u32,
}

#[repr(C)]
pub struct HostConstructor {
    pub function: FunctionInstance,
    pub host_iface: *mut IWineJSDispatchHost,
}

#[repr(C)]
pub struct ArgumentsInstance {
    pub jsdisp: jsdisp_t,
    pub buf: *mut jsval_t,
    pub scope: *mut scope_chain_t,
    pub argc: u32,
}

unsafe extern "C" fn no_gc_traverse(
    gc_ctx: *mut gc_ctx,
    op: gc_traverse_op,
    function: *mut FunctionInstance,
) -> HRESULT {
    S_OK
}
unsafe extern "C" fn function_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut FunctionInstance {
    (jsdisp as *mut u8).wrapping_sub(core::mem::offset_of!(FunctionInstance, dispex)) as *mut FunctionInstance
}
unsafe extern "C" fn function_this(vthis: jsval_t) -> *mut FunctionInstance {
    let jsdisp: *mut jsdisp_t = if is_object_instance(vthis) != 0 {
        to_jsdisp(get_object(vthis))
    } else {
        core::ptr::null_mut()
    };
    if !jsdisp.is_null() && is_class(jsdisp, JSCLASS_FUNCTION) != 0 {
        function_from_jsdisp(jsdisp)
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn arguments_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut ArgumentsInstance {
    CONTAINING_RECORD!(jsdisp, ArgumentsInstance, jsdisp)
}

unsafe extern "C" fn Arguments_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: unsigned,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    WINE_FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "C" fn Arguments_destructor(jsdisp: *mut jsdisp_t) {
    let arguments: *mut ArgumentsInstance = arguments_from_jsdisp(jsdisp);
    if !(*arguments).buf.is_null() {
        let mut i: core::ffi::c_uint = 0;
        while i < (*arguments).argc {
            jsval_release(*(*arguments).buf.add(i as usize));
            i = i.wrapping_add(1);
        }
        free((*arguments).buf as *mut core::ffi::c_void);
    }
    if !(*arguments).scope.is_null() {
        scope_release((*arguments).scope);
    }
}
unsafe extern "C" fn Arguments_lookup_prop(jsdisp: *mut jsdisp_t, name: *const WCHAR, flags: u32, desc: *mut property_info) -> HRESULT {
    let arguments: *mut ArgumentsInstance = arguments_from_jsdisp(jsdisp);
    return jsdisp_index_lookup(core::ptr::addr_of_mut!((*arguments).jsdisp), name, (*arguments).argc, desc);
}
unsafe extern "C" fn Arguments_next_prop(jsdisp: *mut jsdisp_t, id: ::core::ffi::c_uint, desc: *mut property_info) -> HRESULT {
    let arguments: *mut ArgumentsInstance = arguments_from_jsdisp(jsdisp);
    return jsdisp_next_index(core::ptr::addr_of_mut!((*arguments).jsdisp), (*arguments).argc, id, desc);
}
unsafe extern "C" fn get_argument_ref(arguments: *mut ArgumentsInstance, idx: core::ffi::c_uint) -> *mut jsval_t {
    if !(*arguments).buf.is_null() {
        return (*arguments).buf.offset(idx as isize);
    }
    if (*(*arguments).scope).detached_vars.is_null() {
        return (*(*arguments).jsdisp.ctx)
            .stack
            .offset((*(*(*arguments).scope).frame).arguments_off as isize)
            .offset(idx as isize);
    }
    (&raw mut (*(*(*arguments).scope).detached_vars).var as *mut jsval_t).offset(idx as isize)
}
unsafe extern "C" fn Arguments_prop_get(jsdisp: *mut jsdisp_t, idx: core::ffi::c_uint, r: *mut jsval_t) -> HRESULT {
    let arguments: *mut ArgumentsInstance = arguments_from_jsdisp(jsdisp);

    jsval_copy(*get_argument_ref(arguments, idx), r)
}
unsafe extern "C" fn Arguments_prop_put(jsdisp: *mut jsdisp_t, idx: core::ffi::c_uint, val: jsval_t) -> HRESULT {
    let arguments: *mut ArgumentsInstance = arguments_from_jsdisp(jsdisp);
    let mut copy: jsval_t = core::mem::zeroed();
    let ref_: *mut jsval_t;
    let mut hres: HRESULT;

    hres = jsval_copy(val, core::ptr::addr_of_mut!(copy));
    if hres < 0 {
        return hres;
    }

    ref_ = get_argument_ref(arguments, idx);
    jsval_release(*ref_);
    *ref_ = copy;
    return S_OK;
}
unsafe extern "C" fn Arguments_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, jsdisp: *mut jsdisp_t) -> HRESULT {
    let arguments: *mut ArgumentsInstance = arguments_from_jsdisp(jsdisp);
    let mut hres: HRESULT;
    let mut i: ::core::ffi::c_uint;

    if !(*arguments).buf.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < (*arguments).argc {
            hres = gc_process_linked_val(
                gc_ctx,
                op,
                jsdisp,
                (*arguments).buf.add(i as usize) as *mut jsval_t,
            );
            if hres < 0 {
                return hres;
            }
            i = i.wrapping_add(1);
        }
    }

    if !(*arguments).scope.is_null() {
        hres = gc_process_linked_obj(
            gc_ctx,
            op,
            jsdisp,
            core::ptr::addr_of_mut!((*(*arguments).scope).dispex),
            core::ptr::addr_of_mut!((*arguments).scope) as *mut *mut ::core::ffi::c_void,
        );
        if hres < 0 {
            return hres;
        }
    }

    return S_OK;
}
unsafe extern "C" fn Arguments_get_caller(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let arguments: *mut ArgumentsInstance = arguments_from_jsdisp(jsthis);
    let mut frame: *mut call_frame_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    frame = (*ctx).call_ctx as *mut call_frame_t;
    while !frame.is_null() {
        if (*frame).arguments_obj == core::ptr::addr_of_mut!((*arguments).jsdisp) {
            frame = (*frame).prev_frame as *mut call_frame_t;
            if frame.is_null() || (*frame).function_instance.is_null() {
                break;
            }
            if (*frame).arguments_obj.is_null() {
                hres = setup_arguments_object(ctx, frame);
                if hres < 0 {
                    return hres;
                }
            }
            *r = jsval_obj(jsdisp_addref((*frame).arguments_obj));
            return S_OK;
        }
        frame = (*frame).prev_frame as *mut call_frame_t;
    }
    *r = jsval_null();
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn setup_arguments_object(ctx: *mut script_ctx_t, frame: *mut call_frame_t) -> HRESULT {
    let mut args: *mut ArgumentsInstance = core::ptr::null_mut::<ArgumentsInstance>();
    let mut hres: HRESULT;

    args = calloc(1, (core::mem::size_of::<ArgumentsInstance>() as usize) as _) as *mut ArgumentsInstance;
    if args.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = init_dispex_from_constr(
        &raw mut (*args).jsdisp,
        ctx,
        if (*ctx).version < SCRIPTLANGUAGEVERSION_ES5 {
            &raw const Arguments_info
        } else {
            &raw const Arguments_ES5_info
        },
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_constr,
    );
    if hres < 0 {
        free(args as *mut core::ffi::c_void);
        return hres;
    }

    (*args).argc = (*frame).argc;
    (*args).scope = scope_addref((*frame).base_scope);

    hres = jsdisp_define_data_property(
        &raw mut (*args).jsdisp,
        RUSTCONV_WSTR_44EB30BDA1AD.as_ptr(),
        PROPF_WRITABLE | PROPF_CONFIGURABLE,
        jsval_number((*args).argc as core::ffi::c_double),
    );
    if hres >= 0 {
        hres = jsdisp_define_data_property(
            &raw mut (*args).jsdisp,
            RUSTCONV_WSTR_75CA8B4A6C16.as_ptr(),
            PROPF_WRITABLE | PROPF_CONFIGURABLE,
            jsval_obj((*frame).function_instance),
        );
    }
    if hres >= 0 {
        hres = jsdisp_propput(
            as_jsdisp((*(*frame).base_scope).obj),
            RUSTCONV_WSTR_FBFC33346A1E.as_ptr(),
            PROPF_WRITABLE,
            (TRUE) as BOOL,
            jsval_obj(&raw mut (*args).jsdisp),
        );
    }
    if hres < 0 {
        jsdisp_release(&raw mut (*args).jsdisp);
        return hres;
    }

    (*frame).arguments_obj = &raw mut (*args).jsdisp;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn detach_arguments_object(frame: *mut call_frame_t) {
    let arguments: *mut ArgumentsInstance = arguments_from_jsdisp((*frame).arguments_obj);
    let scope: *mut scope_chain_t = (*arguments).scope;
    let on_stack = (*scope).frame == frame;
    let jsobj: *mut jsdisp_t = as_jsdisp((*scope).obj);

    jsdisp_propput_name(jsobj, RUSTCONV_WSTR_FBFC33346A1E.as_ptr(), jsval_undefined());

    if (*arguments).jsdisp.ref_ > 1 && (*(*arguments).jsdisp.ctx).html_mode == 0 {
        (*arguments).buf = malloc(
            ((*arguments).argc as usize).wrapping_mul(core::mem::size_of::<jsval_t>()),
        ) as *mut jsval_t;
        if !(*arguments).buf.is_null() {
            let args: *const jsval_t = if on_stack {
                (*(*arguments).jsdisp.ctx).stack.offset((*frame).arguments_off as isize)
            } else {
                core::ptr::addr_of_mut!((*(*scope).detached_vars).var) as *mut jsval_t
            };
            let mut i: core::ffi::c_int = 0;

            while (i as core::ffi::c_uint) < (*arguments).argc {
                if jsval_copy(*args.offset(i as isize), (*arguments).buf.offset(i as isize) as *mut jsval_t)
                    < 0
                {
                    *(*arguments).buf.offset(i as isize) = jsval_undefined();
                }
                i += 1;
            }
        } else {
            ERR!(b"out of memory\n\0".as_ptr() as PCHAR);
            (*arguments).argc = 0;
        }

        (*arguments).scope = core::ptr::null_mut();
        scope_release(scope);
    }

    jsdisp_release(core::ptr::addr_of_mut!((*arguments).jsdisp));
}
#[no_mangle]
pub unsafe extern "C" fn Function_invoke(func_this: *mut jsdisp_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut function: *mut FunctionInstance;

    assert!(is_class(func_this, JSCLASS_FUNCTION) != 0);
    function = function_from_jsdisp(func_this);

    if (*(*function).dispex.ctx).state == SCRIPTSTATE_UNINITIALIZED || (*(*function).dispex.ctx).state == SCRIPTSTATE_CLOSED {
        WARN!(b"Script engine state does not allow running code.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return E_UNEXPECTED;
    }

    return (((*(*function).vtbl).call).unwrap_unchecked())((*function).dispex.ctx, function, vthis, (flags) as _, argc, argv, r);
}
unsafe extern "C" fn Function_get_caller(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let function: *mut FunctionInstance = function_from_jsdisp(jsthis);
    let mut frame: *mut call_frame_t;

    frame = (*ctx).call_ctx as *mut call_frame_t;
    while !frame.is_null() {
        if (*frame).function_instance == core::ptr::addr_of_mut!((*function).dispex) {
            if (*frame).prev_frame.is_null() || (*(*frame).prev_frame).function_instance.is_null() {
                break;
            }
            *r = jsval_obj(jsdisp_addref((*(*frame).prev_frame).function_instance));
            return S_OK;
        }
        frame = (*frame).prev_frame as *mut call_frame_t;
    }

    *r = jsval_null();
    S_OK
}
unsafe extern "C" fn Function_get_length(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    *r = jsval_number(( *function_from_jsdisp(jsthis)).length as f64);
    return S_OK;
}
unsafe extern "C" fn native_function_string(name: *const WCHAR, ret: *mut *mut jsstr_t) -> HRESULT {
    let mut name_len: DWORD;
    let mut str: *mut jsstr_t;
    let mut ptr: *mut WCHAR = core::mem::zeroed();

    static native_prefixW: [WCHAR; 11] = [
    0x000Au16, 0x0066, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0020,
    0x0000,
];
    static native_suffixW: [WCHAR; 26] = [
    0x0028u16, 0x0029, 0x0020, 0x007B, 0x000A, 0x0020, 0x0020, 0x0020, 0x0020, 0x005B,
    0x006E, 0x0061, 0x0074, 0x0069, 0x0076, 0x0065, 0x0020, 0x0063, 0x006F, 0x0064,
    0x0065, 0x005D, 0x000A, 0x007D, 0x000A, 0x0000,
];

    name_len = if !name.is_null() {
        lstrlenW(name as LPCWSTR) as DWORD
    } else {
        0
    };
    str = jsstr_alloc_buf(
        (ARRAY_SIZE!(native_prefixW) as DWORD + ARRAY_SIZE!(native_suffixW) as DWORD + name_len
            - 2) as _,
        &mut ptr,
    );
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    memcpy(
        ptr as *mut core::ffi::c_void,
        native_prefixW.as_ptr() as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 11]>(),
    );
    ptr = ptr.add((ARRAY_SIZE!(native_prefixW) - 1) as _);
    memcpy(
        ptr as *mut core::ffi::c_void,
        name as *const core::ffi::c_void,
        name_len as usize * core::mem::size_of::<WCHAR>(),
    );
    ptr = ptr.add(name_len as usize);
    memcpy(
        ptr as *mut core::ffi::c_void,
        native_suffixW.as_ptr() as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 26]>(),
    );

    *ret = str;
    return S_OK;
}
unsafe extern "C" fn Function_toString(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut function: *mut FunctionInstance = core::ptr::null_mut::<FunctionInstance>();
    let mut str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut hres: HRESULT = 0;

    function = function_this(vthis);
    if function.is_null() {
        return JS_E_FUNCTION_EXPECTED;
    }

    hres = (*(*function).vtbl)
        .toString
        .unwrap_unchecked()(function, &raw mut str);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_string(str);
    } else {
        jsstr_release(str);
    }
    return S_OK;
}
unsafe extern "C" fn array_to_args(ctx: *mut script_ctx_t, arg_array: *mut jsdisp_t, argc: *mut UINT32, ret: *mut *mut jsval_t) -> HRESULT {
    let mut argv: *mut jsval_t;
    let mut val: jsval_t = core::mem::zeroed();
    let mut length: UINT32 = core::mem::zeroed();
    let mut i: UINT32;
    let mut hres: HRESULT;

    hres = jsdisp_propget_name(arg_array, RUSTCONV_WSTR_44EB30BDA1AD.as_ptr(), &mut val);
    if hres < 0 {
        return hres;
    }

    hres = to_uint32(ctx, val, &mut length);
    jsval_release(val);
    if hres < 0 {
        return hres;
    }

    argv = malloc(length as usize * core::mem::size_of::<jsval_t>()) as *mut jsval_t;
    if argv.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < length {
        hres = jsdisp_get_idx(arg_array, i, argv.add(i as usize));
        if hres == DISP_E_UNKNOWNNAME {
            *argv.add(i as usize) = jsval_undefined();
        } else if hres < 0 {
            while i != 0 {
                i = i.wrapping_sub(1);
                jsval_release(*argv.add(i as usize));
            }
            free(argv as *mut core::ffi::c_void);
            return hres;
        }
        i = i.wrapping_add(1);
    }

    *argc = length;
    *ret = argv;
    S_OK
}
unsafe extern "C" fn Function_apply(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut this_val: jsval_t = jsval_undefined();
    let mut function: *mut FunctionInstance = core::ptr::null_mut::<FunctionInstance>();
    let mut args: *mut jsval_t = core::ptr::null_mut::<jsval_t>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut cnt: ::core::ffi::c_uint = 0;
    let mut hres: HRESULT = S_OK;

    if is_null_disp(vthis) != 0 {
        return JS_E_OBJECT_REQUIRED;
    }
    if is_object_instance(vthis) == 0 || {
        function = function_this(vthis);
        function.is_null() && !to_jsdisp(get_object(vthis)).is_null()
    } {
        return JS_E_FUNCTION_EXPECTED;
    }

    if argc != 0 {
        if (*ctx).version < SCRIPTLANGUAGEVERSION_ES5 as DWORD
            && is_undefined(*argv.offset(0 as isize)) == 0
            && is_null(*argv.offset(0 as isize)) == 0
        {
            let mut this_obj: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
            hres = to_object(
                ctx,
                *argv.offset(0 as isize),
                &raw mut this_obj,
            );
            if hres < 0 {
                return hres;
            }
            this_val = jsval_disp(this_obj);
        } else {
            hres = jsval_copy(
                *argv.offset(0 as isize),
                &raw mut this_val,
            );
            if hres < 0 {
                return hres;
            }
        }
    }

    if argc >= 2 {
        let mut arg_array: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();

        if is_object_instance(*argv.offset(1 as isize)) != 0 {
            arg_array = iface_to_jsdisp(
                get_object(*argv.offset(1 as isize)),
            );
            if !arg_array.is_null()
                && (is_class(arg_array, JSCLASS_ARRAY) == 0
                    && is_class(arg_array, JSCLASS_ARGUMENTS) == 0)
            {
                jsdisp_release(arg_array);
                arg_array = core::ptr::null_mut::<jsdisp_t>();
            }
        }

        if !arg_array.is_null() {
            hres = array_to_args(ctx, arg_array, &raw mut cnt, &raw mut args);
            jsdisp_release(arg_array);
        } else {
            WINE_FIXME!("throw TypeError\n");
            hres = E_FAIL;
        }
    }

    if hres >= 0 {
        if !function.is_null() {
            hres = (*(*function).vtbl).call.unwrap_unchecked()(
                ctx,
                function,
                this_val,
                flags as ::core::ffi::c_uint,
                cnt,
                args,
                r,
            );
        } else {
            let mut res: jsval_t = core::mem::zeroed();
            hres = disp_call_value(
                ctx,
                get_object(vthis),
                this_val,
                (DISPATCH_METHOD as WORD),
                cnt,
                args,
                &raw mut res,
            );
            if hres >= 0 {
                if !r.is_null() {
                    *r = res;
                } else {
                    jsval_release(res);
                }
            }
        }
    }

    jsval_release(this_val);
    i = 0;
    while i < cnt {
        jsval_release(*args.offset(i as isize));
        i = i.wrapping_add(1);
    }
    free(args as *mut ::core::ffi::c_void);
    hres
}
unsafe extern "C" fn Function_call(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut this_val: jsval_t = jsval_undefined();
    let mut function: *mut FunctionInstance;
    let mut cnt: core::ffi::c_uint = 0;
    let mut hres: HRESULT;

    if is_null_disp(vthis) != 0 {
        return JS_E_OBJECT_REQUIRED;
    }
    function = function_this(vthis);
    if function.is_null() {
        return JS_E_FUNCTION_EXPECTED;
    }

    if argc != 0 {
        if (*ctx).version < SCRIPTLANGUAGEVERSION_ES5 as DWORD
            && is_undefined(*argv.offset(0 as isize)) == 0
            && is_null(*argv.offset(0 as isize)) == 0
        {
            let mut this_obj: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
            hres = to_object(ctx, *argv.offset(0 as isize), &raw mut this_obj);
            if hres < 0 {
                return hres;
            }
            this_val = jsval_disp(this_obj);
        } else {
            hres = jsval_copy(*argv.offset(0 as isize), &raw mut this_val);
            if hres < 0 {
                return hres;
            }
        }
        cnt = argc.wrapping_sub(1 as core::ffi::c_uint);
    }

    hres = ((*(*function).vtbl).call.unwrap_unchecked())(
        ctx,
        function,
        this_val,
        flags as core::ffi::c_uint,
        cnt,
        argv.offset(1 as isize),
        r,
    );

    jsval_release(this_val);
    hres
}
unsafe extern "C" fn Function_bind(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, mut argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut bound_this: jsval_t = jsval_undefined();
    let mut function: *mut FunctionInstance;
    let mut new_function: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    function = function_this(vthis);
    if function.is_null() {
        return JS_E_FUNCTION_EXPECTED;
    }

    if argc < 1 {
        argc = 1;
    } else if is_null(*argv.offset(0 as isize)) != 0 {
        bound_this = *argv.offset(0 as isize);
    } else if is_undefined(*argv.offset(0 as isize)) == 0 {
        let mut obj: *mut IDispatch = core::ptr::null_mut();
        hres = to_object(ctx, *argv.offset(0 as isize), &raw mut obj);
        if hres < 0 {
            return hres;
        }
        bound_this = jsval_disp(obj);
    }

    hres = create_bind_function(ctx, function, bound_this, argc - 1, argv.offset(1 as isize), &raw mut new_function);
    jsval_release(bound_this);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_obj(new_function);
    } else {
        jsdisp_release(new_function);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn Function_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let function: *mut FunctionInstance = function_this(vthis);
    if function.is_null() {
        ERR!(b"dispex is not a function\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    ((*(*function).vtbl).call).unwrap_unchecked()(
        ctx,
        function,
        vthis,
        flags as core::ffi::c_uint,
        argc,
        argv,
        r,
    )
}
#[no_mangle]
pub unsafe extern "C" fn Function_get_value(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let function: *mut FunctionInstance = function_from_jsdisp(jsthis);
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = (*(*function).vtbl)
        .toString
        .unwrap_unchecked()(function, &raw mut str);
    if hres < 0 {
        return hres;
    }
    *r = jsval_string(str);
    return S_OK;
}
unsafe extern "C" fn Function_get_arguments(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let function: *mut FunctionInstance = function_from_jsdisp(jsthis);
    let mut frame: *mut call_frame_t = core::ptr::null_mut::<call_frame_t>();
    let mut hres: HRESULT = 0;

    frame = (*ctx).call_ctx as *mut call_frame_t;
    while !frame.is_null() {
        if (*frame).function_instance == &raw mut (*function).dispex {
            if (*frame).arguments_obj.is_null() {
                hres = setup_arguments_object(ctx, frame);
                if hres < 0 {
                    return hres;
                }
            }
            *r = jsval_obj(jsdisp_addref((*frame).arguments_obj));
            return S_OK;
        }
        frame = (*frame).prev_frame as *mut call_frame_t;
    }

    *r = jsval_null();
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn Function_get_code(jsthis: *mut jsdisp_t) -> *mut _function_code_t {
    let mut function: *mut FunctionInstance = core::ptr::null_mut();
    assert!((is_class(jsthis, JSCLASS_FUNCTION) != 0));
    function = function_from_jsdisp(jsthis);

    return (*(*function).vtbl).get_code.unwrap_unchecked()(function);
}
unsafe extern "C" fn Function_destructor(dispex: *mut jsdisp_t) {
    let function: *mut FunctionInstance = function_from_jsdisp(dispex);
    (((*(*function).vtbl).destructor).unwrap_unchecked())(function);
}
unsafe extern "C" fn Function_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, dispex: *mut jsdisp_t) -> HRESULT {
    let function: *mut FunctionInstance = function_from_jsdisp(dispex);
    return (*(*function).vtbl).gc_traverse.unwrap_unchecked()(gc_ctx, op, function);
}
unsafe extern "C" fn create_function(
    ctx: *mut script_ctx_t,
    builtin_info: *const builtin_info_t,
    vtbl: *const function_vtbl_t,
    size: size_t,
    flags: DWORD,
    funcprot: BOOL,
    prototype: *mut jsdisp_t,
    ret: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let function: *mut FunctionInstance = calloc((1 as size_t) as _, (size) as _) as *mut FunctionInstance;
    let mut hres: HRESULT;
    if function.is_null() {
        return E_OUTOFMEMORY;
    }
    if funcprot != 0 {
        hres = init_dispex(&raw mut (*function).dispex, ctx, builtin_info, prototype);
    } else if !builtin_info.is_null() {
        hres = init_dispex_from_constr(
            &raw mut (*function).dispex,
            ctx,
            builtin_info,
            (*ctx).__bindgen_anon_1.__bindgen_anon_1.function_constr,
        );
    } else {
        hres = init_dispex_from_constr(
            &raw mut (*function).dispex,
            ctx,
            &raw const FunctionInst_info,
            (*ctx).__bindgen_anon_1.__bindgen_anon_1.function_constr,
        );
    }
    if hres < 0 {
        free(function as *mut ::core::ffi::c_void);
        return hres;
    }
    (*function).vtbl = vtbl;
    (*function).flags = flags;
    (*function).length = flags & PROPF_ARGMASK as DWORD;
    *ret = function as *mut ::core::ffi::c_void;
    return S_OK;
}
unsafe extern "C" fn NativeFunction_call(ctx: *mut script_ctx_t, func: *mut FunctionInstance, vthis: jsval_t, flags: ::core::ffi::c_uint, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let function: *mut NativeFunction = func as *mut NativeFunction;
    if flags & (DISPATCH_CONSTRUCT as ::core::ffi::c_uint) != 0
        && (*function).function.flags & (PROPF_CONSTR as DWORD) == 0
    {
        return JS_E_INVALID_ACTION;
    }
    // The C calls function->proc unconditionally, which faults on NULL. Every builtin is created with a
    // non-NULL proc (create_builtin_function), so the None arm is not reachable in practice; it fails the
    // call instead of dereferencing NULL.
    if let Some(proc_) = (*function).proc {
        proc_(ctx, vthis, (flags & !(DISPATCH_JSCRIPT_INTERNAL_MASK as ::core::ffi::c_uint)) as WORD, argc, argv, r)
    } else {
        E_FAIL
    }
}
unsafe extern "C" fn NativeFunction_toString(func: *mut FunctionInstance, ret: *mut *mut jsstr_t) -> HRESULT {
    let function: *mut NativeFunction = func as *mut NativeFunction;
    return native_function_string((*function).name, ret);
}

unsafe extern "C" fn NativeFunction_get_code(
    function: *mut FunctionInstance,
) -> *mut function_code_t {
    (NULL).cast()
}

unsafe extern "C" fn NativeFunction_destructor(function: *mut FunctionInstance) {}
#[no_mangle]
pub unsafe extern "C" fn create_builtin_function(ctx: *mut script_ctx_t, value_proc: builtin_invoke_t, name: *const WCHAR, builtin_info: *const builtin_info_t, flags: DWORD, prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut function: *mut NativeFunction = core::ptr::null_mut::<NativeFunction>();
    let mut hres: HRESULT = 0;
    if (*ctx).__bindgen_anon_1.__bindgen_anon_1.function_constr.is_null() {
        return E_UNEXPECTED;
    }
    hres = create_function(
        ctx,
        builtin_info,
        &raw const NativeFunctionVtbl,
        core::mem::size_of::<NativeFunction>() as size_t,
        flags,
        (FALSE) as BOOL,
        core::ptr::null_mut::<jsdisp_t>(),
        &raw mut function as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }
    if !builtin_info.is_null() {
        hres = jsdisp_define_data_property(
            &raw mut (*function).function.dispex,
            RUSTCONV_WSTR_44EB30BDA1AD.as_ptr(),
            0,
            jsval_number((*function).function.length as ::core::ffi::c_double),
        );
    }
    if hres >= 0 {
        hres = jsdisp_define_data_property(
            &raw mut (*function).function.dispex,
            RUSTCONV_WSTR_5E5EAD504B3B.as_ptr(),
            0,
            if !prototype.is_null() {
                jsval_obj(prototype)
            } else {
                jsval_null()
            },
        );
    }
    if hres < 0 {
        jsdisp_release(&raw mut (*function).function.dispex);
        return hres;
    }
    (*function).proc = value_proc;
    (*function).name = name;
    *ret = &raw mut (*function).function.dispex;
    S_OK
}
unsafe extern "C" fn set_constructor_prop(ctx: *mut script_ctx_t, constr: *mut jsdisp_t, prot: *mut jsdisp_t) -> HRESULT {
    return jsdisp_define_data_property(prot, RUSTCONV_WSTR_032457B73691.as_ptr(), PROPF_WRITABLE | PROPF_CONFIGURABLE, jsval_obj(constr));
}
#[no_mangle]
pub unsafe extern "C" fn create_builtin_constructor(ctx: *mut script_ctx_t, value_proc: builtin_invoke_t, name: *const WCHAR, builtin_info: *const builtin_info_t, flags: DWORD, prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut constr: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_builtin_function(ctx, value_proc, name, builtin_info, flags, prototype, core::ptr::addr_of_mut!(constr));
    if hres < 0 {
        return hres;
    }

    hres = set_constructor_prop(ctx, constr, prototype);
    if hres < 0 {
        jsdisp_release(constr);
        return hres;
    }

    *ret = constr;
    return S_OK;
}
unsafe extern "C" fn InterpretedFunction_get_prototype(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let mut prototype: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_object(ctx, core::ptr::null_mut(), core::ptr::addr_of_mut!(prototype));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(jsthis, RUSTCONV_WSTR_5E5EAD504B3B.as_ptr(), PROPF_WRITABLE, jsval_obj(prototype));
    if hres >= 0 {
        hres = set_constructor_prop(ctx, jsthis, prototype);
    }
    if hres < 0 {
        jsdisp_release(prototype);
        return hres;
    }

    *r = jsval_obj(prototype);
    return S_OK;
}
unsafe extern "C" fn InterpretedFunction_set_prototype(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, value: jsval_t) -> HRESULT {
    return jsdisp_define_data_property(jsthis, RUSTCONV_WSTR_5E5EAD504B3B.as_ptr(), PROPF_WRITABLE, value);
}
unsafe extern "C" fn InterpretedFunction_call(ctx: *mut script_ctx_t, func: *mut FunctionInstance, vthis: jsval_t, flags: ::core::ffi::c_uint, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let function: *mut InterpretedFunction = func as *mut InterpretedFunction;
    let mut this_obj: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
    let mut exec_flags: DWORD = 0 as DWORD;
    let mut new_obj: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut hres: HRESULT = 0;

    if (flags & (DISPATCH_CONSTRUCT as ::core::ffi::c_uint)) != 0 {
        hres = create_object(ctx, &raw mut (*function).function.dispex, &raw mut new_obj);
        if hres < 0 {
            return hres;
        }
        this_obj = to_disp(new_obj);
    } else if is_object_instance(vthis) != 0 {
        this_obj = get_object(vthis);
        IDispatch_AddRef(this_obj);
    } else if (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD
        && is_undefined(vthis) == 0
        && is_null(vthis) == 0
    {
        hres = to_object(ctx, vthis, &raw mut this_obj);
        if hres < 0 {
            return hres;
        }
    }

    if (flags & (DISPATCH_JSCRIPT_CALLEREXECSSOURCE as ::core::ffi::c_uint)) != 0 {
        exec_flags |= EXEC_RETURN_TO_INTERP as DWORD;
    }
    if (flags & (DISPATCH_CONSTRUCT as ::core::ffi::c_uint)) != 0 {
        exec_flags |= EXEC_CONSTRUCTOR as DWORD;
    }

    hres = exec_source(
        ctx,
        exec_flags,
        (*function).code,
        (*function).func_code,
        (*function).scope_chain,
        this_obj,
        &raw mut (*function).function.dispex,
        argc,
        argv,
        r,
    );
    if !this_obj.is_null() {
        IDispatch_Release(this_obj);
    }
    return hres;
}
unsafe extern "C" fn InterpretedFunction_toString(func: *mut FunctionInstance, ret: *mut *mut jsstr_t) -> HRESULT {
    let function: *mut InterpretedFunction = func as *mut InterpretedFunction;

    *ret = jsstr_alloc_len((*(*function).func_code).source, (*(*function).func_code).source_len);
    return if !(*ret).is_null() { S_OK } else { E_OUTOFMEMORY };
}
unsafe extern "C" fn InterpretedFunction_get_code(func: *mut FunctionInstance) -> *mut function_code_t {
    let function: *mut InterpretedFunction = func as *mut InterpretedFunction;

    (*function).func_code
}
unsafe extern "C" fn InterpretedFunction_destructor(func: *mut FunctionInstance) {
    let function: *mut InterpretedFunction = func as *mut InterpretedFunction;
    release_bytecode((*function).code);
    if !(*function).scope_chain.is_null() {
        scope_release((*function).scope_chain);
    }
}
unsafe extern "C" fn InterpretedFunction_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, func: *mut FunctionInstance) -> HRESULT {
    let function: *mut InterpretedFunction = func as *mut InterpretedFunction;
    if (*function).scope_chain.is_null() {
        return S_OK;
    }
    gc_process_linked_obj(
        gc_ctx,
        op,
        core::ptr::addr_of_mut!((*function).function.dispex),
        core::ptr::addr_of_mut!((*(*function).scope_chain).dispex),
        core::ptr::addr_of_mut!((*function).scope_chain) as *mut *mut core::ffi::c_void,
    )
}
#[no_mangle]
pub unsafe extern "C" fn create_source_function(ctx: *mut script_ctx_t, code: *mut bytecode_t, func_code: *mut function_code_t, scope_chain: *mut scope_chain_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut function: *mut InterpretedFunction = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_function(ctx, core::ptr::addr_of!(InterpretedFunction_info), core::ptr::addr_of!(InterpretedFunctionVtbl), core::mem::size_of::<InterpretedFunction>() as size_t,
        PROPF_CONSTR as DWORD, FALSE as BOOL, core::ptr::null_mut(), core::ptr::addr_of_mut!(function) as *mut *mut ::core::ffi::c_void);
    if hres < 0 as HRESULT {
        return hres;
    }

    if !scope_chain.is_null() {
        scope_addref(scope_chain);
        (*function).scope_chain = scope_chain;
    }

    bytecode_addref(code);
    (*function).code = code;
    (*function).func_code = func_code;
    (*function).function.length = (*(*function).func_code).param_cnt as DWORD;

    *ret = core::ptr::addr_of_mut!((*function).function.dispex);
    return S_OK as HRESULT;
}
unsafe extern "C" fn HostFunction_call(ctx: *mut script_ctx_t, func: *mut FunctionInstance, vthis: jsval_t, flags: ::core::ffi::c_uint, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let function: *mut HostFunction = func as *mut HostFunction;
    let mut buf: [VARIANT; 6] = core::mem::zeroed();
    let mut retv: VARIANT = core::mem::zeroed();
    let mut dp: DISPPARAMS = core::mem::zeroed();
    dp.cArgs = argc as UINT;
    dp.rgvarg = buf.as_mut_ptr();
    let mut obj: *mut IWineJSDispatchHost = core::ptr::null_mut();
    let mut ei: EXCEPINFO = core::mem::zeroed();
    let mut this_obj: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT = S_OK;
    let mut i: ::core::ffi::c_uint;

    if (flags & DISPATCH_CONSTRUCT) != 0 {
        return E_UNEXPECTED;
    }

    if is_object_instance(vthis) != 0 {
        this_obj = get_object(vthis);
    } else if is_undefined(vthis) != 0 || is_null(vthis) != 0 {
        this_obj = lookup_global_host(ctx);
    } else {
        return E_UNEXPECTED;
    }

    obj = get_host_dispatch(this_obj);
    if obj.is_null() {
        WINE_TRACE!("no host dispatch\n");
        return E_UNEXPECTED;
    }

    if (argc as usize) > ARRAYSIZE!(buf) as usize
        && {
            dp.rgvarg = malloc((argc as usize).wrapping_mul(::core::mem::size_of::<VARIANTARG>())) as *mut VARIANTARG;
            dp.rgvarg.is_null()
        }
    {
        IWineJSDispatchHost_Release(obj);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < argc {
        hres = jsval_to_variant(
            *argv.offset(i as isize),
            dp.rgvarg.offset(
                (dp.cArgs as ::core::ffi::c_uint)
                    .wrapping_sub(i)
                    .wrapping_sub(1) as isize,
            ) as *mut VARIANT,
        );
        if hres < 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    if hres >= 0 {
        retv.n1.n2.vt = VT_EMPTY as VARTYPE;
        hres = IWineJSDispatchHost_CallFunction(
            obj,
            (*function).id as DISPID,
            (*function).iid,
            (*function).flags as DWORD,
            &raw mut dp,
            if !r.is_null() {
                &raw mut retv
            } else {
                core::ptr::null_mut::<VARIANT>()
            },
            &raw mut ei,
            &raw mut (*(*ctx).jscaller).IServiceProvider_iface,
        );
        if hres == DISP_E_EXCEPTION {
            handle_dispatch_exception(ctx, &raw mut ei);
        }
        if hres >= 0 && !r.is_null() {
            hres = variant_to_jsval(ctx, &raw mut retv, r);
            VariantClear(&raw mut retv);
        }
    }

    loop {
        let fresh16 = i;
        i = i.wrapping_sub(1);
        if fresh16 == 0 {
            break;
        }
        VariantClear(
            dp.rgvarg.offset(
                (dp.cArgs as ::core::ffi::c_uint)
                    .wrapping_sub(i)
                    .wrapping_sub(1) as isize,
            ) as *mut VARIANT,
        );
    }

    if dp.rgvarg != buf.as_mut_ptr() {
        free(dp.rgvarg as *mut ::core::ffi::c_void);
    }
    IWineJSDispatchHost_Release(obj);
    return hres;
}
unsafe extern "C" fn HostFunction_toString(func: *mut FunctionInstance, ret: *mut *mut jsstr_t) -> HRESULT {
    let function: *mut HostFunction = func as *mut HostFunction;
    native_function_string((*function).name, ret)
}

unsafe extern "C" fn HostFunction_get_code(
    function: *mut FunctionInstance,
) -> *mut function_code_t {
    (NULL).cast()
}

unsafe extern "C" fn HostFunction_destructor(func: *mut FunctionInstance) {}

unsafe extern "C" fn HostFunction_gc_traverse(
    gc_ctx: *mut gc_ctx,
    op: gc_traverse_op,
    func: *mut FunctionInstance,
) -> HRESULT {
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_host_function(ctx: *mut script_ctx_t, desc: *const property_info, flags: DWORD, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut function: *mut HostFunction = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*ctx).__bindgen_anon_1.__bindgen_anon_1.function_constr.is_null() {
        return E_UNEXPECTED;
    }

    hres = create_function(
        ctx,
        core::ptr::addr_of!(HostFunction_info),
        core::ptr::addr_of!(HostFunctionVtbl),
        core::mem::size_of::<HostFunction>() as size_t,
        PROPF_METHOD as DWORD,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
        &raw mut function as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    (*function).name = (*desc).name;
    (*function).id = (*desc).id;
    (*function).iid = (*desc).iid;
    (*function).flags = flags as UINT32;
    *ret = core::ptr::addr_of_mut!((*function).function.dispex);
    return S_OK;
}
unsafe extern "C" fn HostConstructor_addref(jsdisp: *mut jsdisp_t) -> ULONG {
    let constr: *mut HostConstructor = jsdisp as *mut HostConstructor;
    IWineJSDispatchHost_AddRef((*constr).host_iface)
}
unsafe extern "C" fn HostConstructor_release(jsdisp: *mut jsdisp_t) -> ULONG {
    let constr: *mut HostConstructor = jsdisp as *mut HostConstructor;
    return IWineJSDispatchHost_Release((*constr).host_iface);
}
unsafe extern "C" fn HostConstructor_lookup_prop(jsdisp: *mut jsdisp_t, name: *const WCHAR, flags: ::core::ffi::c_uint, desc: *mut property_info) -> HRESULT {
    let constr = jsdisp as *mut HostConstructor;
    let hres = IWineJSDispatchHost_LookupProperty((*constr).host_iface, name, flags as DWORD, desc);
    assert!(hres != S_OK || ((*desc).flags & PROPF_METHOD) != 0);
    hres
}
unsafe extern "C" fn HostConstructor_call(ctx: *mut script_ctx_t, func: *mut FunctionInstance, vthis: jsval_t, mut flags: u32, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let function = func as *mut HostConstructor;
    let mut buf: [VARIANT; 6] = core::mem::zeroed();
    let mut ret: VARIANT = core::mem::zeroed();
    let mut dp: DISPPARAMS = core::mem::zeroed();
    dp.cArgs = argc;
    dp.rgvarg = buf.as_mut_ptr() as *mut VARIANTARG;
    let mut ei: EXCEPINFO = core::mem::zeroed();
    let mut hres: HRESULT = S_OK;
    let mut i: u32;

    flags &= !DISPATCH_JSCRIPT_INTERNAL_MASK;
    if (argc as usize) > ARRAYSIZE!(buf) as usize
        && {
            dp.rgvarg = malloc(argc as usize * core::mem::size_of::<VARIANT>()) as *mut VARIANTARG;
            dp.rgvarg.is_null()
        }
    {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < argc {
        hres = jsval_to_variant(
            *argv.offset(i as isize),
            dp.rgvarg.offset(dp.cArgs.wrapping_sub(i).wrapping_sub(1) as isize) as *mut VARIANT,
        );
        if hres < 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    if hres >= 0 {
        V_VT!(&raw mut ret) = VT_EMPTY as VARTYPE;
        hres = IWineJSDispatchHost_Construct(
            (*function).host_iface,
            (*ctx).lcid,
            flags as DWORD,
            &raw mut dp,
            &raw mut ret,
            &raw mut ei,
            &raw mut (*(*ctx).jscaller).IServiceProvider_iface,
        );
        if hres == DISP_E_EXCEPTION {
            handle_dispatch_exception(ctx, &raw mut ei);
        }
        if hres >= 0 && !r.is_null() {
            hres = variant_to_jsval(ctx, &raw mut ret, r);
            VariantClear(&raw mut ret);
        }
    }

    while i != 0 {
        i -= 1;
        VariantClear(
            dp.rgvarg.offset(dp.cArgs.wrapping_sub(i).wrapping_sub(1) as isize) as *mut VARIANT,
        );
    }
    if dp.rgvarg != buf.as_mut_ptr() as *mut VARIANTARG {
        free(dp.rgvarg as *mut core::ffi::c_void);
    }
    hres
}
unsafe extern "C" fn HostConstructor_toString(function: *mut FunctionInstance, ret: *mut *mut jsstr_t) -> HRESULT {
    *ret = jsstr_alloc(RUSTCONV_WSTR_B3B885455EDD.as_ptr());
    return if !(*ret).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "C" fn HostConstructor_get_code(
    function: *mut FunctionInstance,
) -> *mut function_code_t {
    (NULL).cast()
}

unsafe extern "C" fn HostConstructor_destructor(func: *mut FunctionInstance) {}

unsafe extern "C" fn HostConstructor_gc_traverse(
    gc_ctx: *mut gc_ctx,
    op: gc_traverse_op,
    func: *mut FunctionInstance,
) -> HRESULT {
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn init_host_constructor(ctx: *mut script_ctx_t, host_constr: *mut IWineJSDispatchHost, prototype: *mut IWineJSDispatch, ret: *mut *mut IWineJSDispatch) -> HRESULT {
    let mut function: *mut HostConstructor = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = create_function(
        ctx,
        &raw const HostConstructor_info,
        &raw const HostConstructorVtbl,
        core::mem::size_of::<HostConstructor>() as size_t,
        PROPF_METHOD,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
        &raw mut function as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }
    (*function).host_iface = host_constr;

    hres = jsdisp_define_data_property(
        &raw mut (*function).function.dispex,
        RUSTCONV_WSTR_5E5EAD504B3B.as_ptr(),
        PROPF_WRITABLE | PROPF_CONFIGURABLE,
        jsval_disp(prototype as *mut IDispatch),
    );
    if hres < 0 {
        IWineJSDispatch_Free(&raw mut (*function).function.dispex.IWineJSDispatch_iface);
        return hres;
    }

    *ret = &raw mut (*function).function.dispex.IWineJSDispatch_iface;
    return S_OK;
}

unsafe extern "C" fn BindFunction_get_arguments(
    ctx: *mut script_ctx_t,
    jsthis: *mut jsdisp_t,
    r: *mut jsval_t,
) -> HRESULT {
    JS_E_INVALID_ACTION
}

unsafe extern "C" fn BindFunction_get_caller(
    ctx: *mut script_ctx_t,
    jsthis: *mut jsdisp_t,
    r: *mut jsval_t,
) -> HRESULT {
    JS_E_INVALID_ACTION
}
unsafe extern "C" fn BindFunction_call(ctx: *mut script_ctx_t, func: *mut FunctionInstance, vthis: jsval_t, flags: ::core::ffi::c_uint, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let function: *mut BindFunction = func as *mut BindFunction;
    let mut call_args: *mut jsval_t = core::ptr::null_mut();
    let mut call_argc: ::core::ffi::c_uint;
    let hres: HRESULT;

    call_argc = (*function).argc.wrapping_add(argc);
    if call_argc != 0 {
        call_args = malloc((call_argc as usize).wrapping_mul(core::mem::size_of::<jsval_t>())) as *mut jsval_t;
        if call_args.is_null() {
            return E_OUTOFMEMORY;
        }
        if (*function).argc != 0 {
            memcpy(
                call_args as *mut ::core::ffi::c_void,
                core::ptr::addr_of_mut!((*function).args) as *mut jsval_t as *const ::core::ffi::c_void,
                ((*function).argc as usize).wrapping_mul(core::mem::size_of::<jsval_t>()),
            );
        }
        if argc != 0 {
            memcpy(
                call_args.offset((*function).argc as isize) as *mut ::core::ffi::c_void,
                argv as *const ::core::ffi::c_void,
                (argc as usize).wrapping_mul(core::mem::size_of::<jsval_t>()),
            );
        }
    }

    hres = (*(*(*function).target).vtbl)
        .call
        .unwrap_unchecked()(
        ctx,
        (*function).target,
        (*function).this,
        flags,
        call_argc,
        call_args,
        r,
    );

    free(call_args as *mut ::core::ffi::c_void);
    return hres;
}
unsafe extern "C" fn BindFunction_toString(function: *mut FunctionInstance, ret: *mut *mut jsstr_t) -> HRESULT {
    *ret = jsstr_alloc(RUSTCONV_WSTR_B3B885455EDD.as_ptr());
    if !(*ret).is_null() { S_OK } else { E_OUTOFMEMORY }
}

unsafe extern "C" fn BindFunction_get_code(
    function: *mut FunctionInstance,
) -> *mut function_code_t {
    (NULL).cast()
}
unsafe extern "C" fn BindFunction_destructor(func: *mut FunctionInstance) {
    let function: *mut BindFunction = func as *mut BindFunction;
    let mut i: core::ffi::c_uint = 0;

    while i < (*function).argc {
        let args = core::ptr::addr_of_mut!((*function).args) as *mut jsval_t;
        jsval_release(*args.add(i as usize));
        i = i.wrapping_add(1);
    }
    if !(*function).target.is_null() {
        jsdisp_release(core::ptr::addr_of_mut!((*(*function).target).dispex));
    }
    jsval_release((*function).this);
}
unsafe extern "C" fn BindFunction_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, func: *mut FunctionInstance) -> HRESULT {
    let function: *mut BindFunction = func as *mut BindFunction;
    let mut hres: HRESULT;
    let mut i: ::core::ffi::c_uint = 0;

    while i < (*function).argc {
        hres = gc_process_linked_val(
            gc_ctx,
            op,
            core::ptr::addr_of_mut!((*function).function.dispex),
            (core::ptr::addr_of_mut!((*function).args) as *mut jsval_t).add(i as usize),
        );
        if hres < 0 {
            return hres;
        }
        i = i.wrapping_add(1);
    }

    hres = gc_process_linked_obj(
        gc_ctx,
        op,
        core::ptr::addr_of_mut!((*function).function.dispex),
        core::ptr::addr_of_mut!((*(*function).target).dispex),
        core::ptr::addr_of_mut!((*function).target) as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    return gc_process_linked_val(
        gc_ctx,
        op,
        core::ptr::addr_of_mut!((*function).function.dispex),
        core::ptr::addr_of_mut!((*function).this),
    );
}
unsafe extern "C" fn create_bind_function(ctx: *mut script_ctx_t, target: *mut FunctionInstance, bound_this: jsval_t, argc: ::core::ffi::c_uint, argv: *mut jsval_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut function: *mut BindFunction = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_function(
        ctx,
        &raw const BindFunction_info,
        &raw const BindFunctionVtbl,
        FIELD_OFFSET!(BindFunction, args[argc as usize]) as size_t,
        PROPF_METHOD,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
        &raw mut function as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    jsdisp_addref(&raw mut (*target).dispex);
    (*function).target = target;

    hres = jsval_copy(bound_this, &raw mut (*function).this);
    if hres < 0 {
        jsdisp_release(&raw mut (*function).function.dispex);
        return hres;
    }

    (*function).argc = 0;
    while (*function).argc < argc {
        hres = jsval_copy(
            *argv.offset((*function).argc as isize),
            (&raw mut (*function).args as *mut jsval_t).offset((*function).argc as isize),
        );
        if hres < 0 {
            jsdisp_release(&raw mut (*function).function.dispex);
            return hres;
        }
        (*function).argc = (*function).argc.wrapping_add(1);
    }

    (*function).function.length = if (*target).length > argc as DWORD {
        (*target).length.wrapping_sub(argc as DWORD)
    } else {
        0
    };

    *ret = &raw mut (*function).function.dispex;
    return S_OK;
}
unsafe extern "C" fn construct_function(ctx: *mut script_ctx_t, argc: c_uint, argv: *mut jsval_t, ret: *mut *mut IDispatch) -> HRESULT {
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut len: c_uint = 0;
    let mut i: c_uint = 0;
    let mut code: *mut bytecode_t = core::ptr::null_mut();
    let mut function: *mut jsdisp_t = core::ptr::null_mut();
    let mut params: *mut *mut jsstr_t = core::ptr::null_mut();
    let mut j: c_int = 0;
    let mut hres: HRESULT = S_OK;

    static function_anonymousW: [u16; 20] = [
    0x0066u16, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0020, 0x0061,
    0x006E, 0x006F, 0x006E, 0x0079, 0x006D, 0x006F, 0x0075, 0x0073, 0x0028, 0x0000,
];
    static function_beginW: [u16; 5] = [0x0029u16, 0x0020, 0x007B, 0x000A, 0x0000];
    static function_endW: [u16; 3] = [0x000Au16, 0x007D, 0x0000];

    if argc != 0 {
        params = malloc(argc as usize * core::mem::size_of::<*mut jsstr_t>()) as *mut *mut jsstr_t;
        if params.is_null() {
            return E_OUTOFMEMORY;
        }
        if argc > 2 {
            len = (argc - 2) * 2;
        }
        i = 0;
        while i < argc {
            hres = to_string(ctx, *argv.add(i as usize), params.add(i as usize));
            if hres < 0 {
                break;
            }
            len += jsstr_length(*params.add(i as usize)) as c_uint;
            i += 1;
        }
    }

    if hres >= 0 {
        len += (ARRAY_SIZE!(function_anonymousW) + ARRAY_SIZE!(function_beginW) + ARRAY_SIZE!(function_endW) - 2) as c_uint;
        str = malloc(len as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if !str.is_null() {
            memcpy(
                str as *mut c_void,
                function_anonymousW.as_ptr() as *const c_void,
                core::mem::size_of_val(&function_anonymousW),
            );
            ptr = str.add((ARRAY_SIZE!(function_anonymousW) - 1) as _);
            if argc > 1 {
                while 1 != 0 {
                    ptr = ptr.offset(jsstr_flush(*params.add(j as usize), ptr) as isize);
                    j += 1;
                    if j as c_uint == argc - 1 {
                        break;
                    }
                    *ptr = ',' as u16;
                    ptr = ptr.add(1);
                    *ptr = ' ' as u16;
                    ptr = ptr.add(1);
                }
            }
            memcpy(
                ptr as *mut c_void,
                function_beginW.as_ptr() as *const c_void,
                core::mem::size_of_val(&function_beginW),
            );
            ptr = ptr.add((ARRAY_SIZE!(function_beginW) - 1) as _);
            if argc != 0 {
                ptr = ptr.offset(jsstr_flush(*params.add((argc - 1) as usize), ptr) as isize);
            }
            memcpy(
                ptr as *mut c_void,
                function_endW.as_ptr() as *const c_void,
                core::mem::size_of_val(&function_endW),
            );
            TRACE!("%s\n", debugstr_w(str));
        } else {
            hres = E_OUTOFMEMORY;
        }
    }

    while i != 0 {
        i -= 1;
        jsstr_release(*params.add(i as usize));
    }
    free(params as *mut c_void);
    if hres < 0 {
        return hres;
    }

    hres = compile_script(
        ctx,
        str,
        0,
        0,
        core::ptr::null(),
        core::ptr::null(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        if !(*ctx).call_ctx.is_null() {
            (*(*(*ctx).call_ctx).bytecode).named_item
        } else {
            core::ptr::null_mut()
        },
        &raw mut code,
    );
    free(str as *mut c_void);
    if hres < 0 {
        return hres;
    }

    if (*code).global_code.func_cnt != 1 || (*code).global_code.var_cnt != 1 {
        ERR!(b"Invalid parser result!\n\0".as_ptr() as PCHAR);
        release_bytecode(code);
        return E_UNEXPECTED;
    }

    hres = create_source_function(
        ctx,
        code,
        (*code).global_code.funcs as *mut function_code_t,
        core::ptr::null_mut(),
        &raw mut function,
    );
    release_bytecode(code);
    if hres < 0 {
        return hres;
    }

    *ret = to_disp(function) as *mut IDispatch;
    return S_OK;
}
unsafe extern "C" fn FunctionConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    match (flags as c_int) as u32 {
        DISPATCH_METHOD | DISPATCH_CONSTRUCT => {
            let mut ret: *mut IDispatch = core::ptr::null_mut();
            hres = construct_function(ctx, argc, argv, &mut ret);
            if hres < 0 as HRESULT {
                return hres;
            }
            if !r.is_null() {
                *r = jsval_disp(ret);
            } else {
                IDispatch_Release(ret);
            }
        }
        _ => {
            WINE_FIXME!("unimplemented flags %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }
    return S_OK;
}

unsafe extern "C" fn FunctionProt_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: unsigned,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    WINE_FIXME!("\n");
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn is_builtin_eval_func(jsdisp: *mut jsdisp_t) -> BOOL {
    (is_class(jsdisp, JSCLASS_FUNCTION) != 0
        && (*function_from_jsdisp(jsdisp)).vtbl == &raw const NativeFunctionVtbl
        && (*(function_from_jsdisp(jsdisp) as *mut NativeFunction)).proc == Some(JSGlobal_eval)) as BOOL
}
#[no_mangle]
pub unsafe extern "C" fn init_function_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t) -> HRESULT {
    let mut prot: *mut NativeFunction = core::ptr::null_mut();
    let mut constr: *mut NativeFunction = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    hres = create_function(
        ctx,
        &raw const Function_info,
        &raw const NativeFunctionVtbl,
        core::mem::size_of::<NativeFunction>() as size_t,
        PROPF_CONSTR,
        (TRUE) as BOOL,
        object_prototype,
        &raw mut prot as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    (*prot).proc = Some(
        FunctionProt_value
            as unsafe extern "C" fn(
                *mut script_ctx_t,
                jsval_t,
                WORD,
                ::core::ffi::c_uint,
                *mut jsval_t,
                *mut jsval_t,
            ) -> HRESULT,
    ) as builtin_invoke_t;
    (*prot).name = RUSTCONV_WSTR_5E5EAD504B3B.as_ptr() as *const WCHAR;

    hres = create_function(
        ctx,
        &raw const FunctionInst_info,
        &raw const NativeFunctionVtbl,
        core::mem::size_of::<NativeFunction>() as size_t,
        PROPF_CONSTR | 1,
        (TRUE) as BOOL,
        &raw mut (*prot).function.dispex,
        &raw mut constr as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 {
        (*constr).proc = Some(
            FunctionConstr_value
                as unsafe extern "C" fn(
                    *mut script_ctx_t,
                    jsval_t,
                    WORD,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                    *mut jsval_t,
                ) -> HRESULT,
        ) as builtin_invoke_t;
        (*constr).name = RUSTCONV_WSTR_D4AE8D285ED9.as_ptr() as *const WCHAR;

        hres = jsdisp_define_data_property(
            &raw mut (*constr).function.dispex,
            RUSTCONV_WSTR_5E5EAD504B3B.as_ptr() as *const WCHAR,
            0,
            jsval_obj(&raw mut (*prot).function.dispex),
        );
        if hres >= 0 {
            hres = set_constructor_prop(
                ctx,
                &raw mut (*constr).function.dispex,
                &raw mut (*prot).function.dispex,
            );
        }
        if hres < 0 {
            jsdisp_release(&raw mut (*constr).function.dispex);
        }
    }
    jsdisp_release(&raw mut (*prot).function.dispex);
    if hres < 0 {
        return hres;
    }

    (*ctx).__bindgen_anon_1.__bindgen_anon_1.function_constr = &raw mut (*constr).function.dispex;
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
// #include "engine.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// typedef struct _function_vtbl_t function_vtbl_t;
//
// typedef struct {
//     jsdisp_t dispex;
//     const function_vtbl_t *vtbl;
//     DWORD flags;
//     DWORD length;
// } FunctionInstance;
//
// struct _function_vtbl_t {
//     HRESULT (*call)(script_ctx_t*,FunctionInstance*,jsval_t,unsigned,unsigned,jsval_t*,jsval_t*);
//     HRESULT (*toString)(FunctionInstance*,jsstr_t**);
//     function_code_t* (*get_code)(FunctionInstance*);
//     void (*destructor)(FunctionInstance*);
//     HRESULT (*gc_traverse)(struct gc_ctx*,enum gc_traverse_op,FunctionInstance*);
// };
//
// typedef struct {
//     FunctionInstance function;
//     scope_chain_t *scope_chain;
//     bytecode_t *code;
//     function_code_t *func_code;
// } InterpretedFunction;
//
// typedef struct {
//     FunctionInstance function;
//     builtin_invoke_t proc;
//     const WCHAR *name;
// } NativeFunction;
//
// typedef struct {
//     FunctionInstance function;
//     FunctionInstance *target;
//     jsval_t this;
//     unsigned argc;
//     jsval_t args[1];
// } BindFunction;
//
// typedef struct {
//     FunctionInstance function;
//     const WCHAR *name;
//     UINT32 id;
//     UINT32 iid;
//     UINT32 flags;
// } HostFunction;
//
// typedef struct {
//     FunctionInstance function;
//     IWineJSDispatchHost *host_iface;
// } HostConstructor;
//
// typedef struct {
//     jsdisp_t jsdisp;
//     jsval_t *buf;
//     scope_chain_t *scope;
//     unsigned argc;
// } ArgumentsInstance;
//
// static HRESULT create_bind_function(script_ctx_t*,FunctionInstance*,jsval_t,unsigned,jsval_t*,jsdisp_t**r);
//
// static HRESULT no_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, FunctionInstance *function)
// {
//     return S_OK;
// }
//
// static inline FunctionInstance *function_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, FunctionInstance, dispex);
// }
//
// static inline FunctionInstance *function_this(jsval_t vthis)
// {
//     jsdisp_t *jsdisp = is_object_instance(vthis) ? to_jsdisp(get_object(vthis)) : NULL;
//     return (jsdisp && is_class(jsdisp, JSCLASS_FUNCTION)) ? function_from_jsdisp(jsdisp) : NULL;
// }
//
// static inline ArgumentsInstance *arguments_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, ArgumentsInstance, jsdisp);
// }
//
// static HRESULT Arguments_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static void Arguments_destructor(jsdisp_t *jsdisp)
// {
//     ArgumentsInstance *arguments = arguments_from_jsdisp(jsdisp);
//
//     TRACE("(%p)\n", arguments);
//
//     if(arguments->buf) {
//         unsigned i;
//         for(i = 0; i < arguments->argc; i++)
//             jsval_release(arguments->buf[i]);
//         free(arguments->buf);
//     }
//
//     if(arguments->scope)
//         scope_release(arguments->scope);
// }
//
// static HRESULT Arguments_lookup_prop(jsdisp_t *jsdisp, const WCHAR *name, unsigned flags, struct property_info *desc)
// {
//     ArgumentsInstance *arguments = arguments_from_jsdisp(jsdisp);
//     return jsdisp_index_lookup(&arguments->jsdisp, name, arguments->argc, desc);
// }
//
// static HRESULT Arguments_next_prop(jsdisp_t *jsdisp, unsigned id, struct property_info *desc)
// {
//     ArgumentsInstance *arguments = arguments_from_jsdisp(jsdisp);
//     return jsdisp_next_index(&arguments->jsdisp, arguments->argc, id, desc);
// }
//
// static jsval_t *get_argument_ref(ArgumentsInstance *arguments, unsigned idx)
// {
//     if(arguments->buf)
//         return arguments->buf + idx;
//     if(!arguments->scope->detached_vars)
//         return arguments->jsdisp.ctx->stack + arguments->scope->frame->arguments_off + idx;
//     return arguments->scope->detached_vars->var + idx;
// }
//
// static HRESULT Arguments_prop_get(jsdisp_t *jsdisp, unsigned idx, jsval_t *r)
// {
//     ArgumentsInstance *arguments = arguments_from_jsdisp(jsdisp);
//
//     TRACE("%p[%u]\n", arguments, idx);
//
//     return jsval_copy(*get_argument_ref(arguments, idx), r);
// }
//
// static HRESULT Arguments_prop_put(jsdisp_t *jsdisp, unsigned idx, jsval_t val)
// {
//     ArgumentsInstance *arguments = arguments_from_jsdisp(jsdisp);
//     jsval_t copy, *ref;
//     HRESULT hres;
//
//     TRACE("%p[%u] = %s\n", arguments, idx, debugstr_jsval(val));
//
//     hres = jsval_copy(val, &copy);
//     if(FAILED(hres))
//         return hres;
//
//     ref = get_argument_ref(arguments, idx);
//     jsval_release(*ref);
//     *ref = copy;
//     return S_OK;
// }
//
// static HRESULT Arguments_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *jsdisp)
// {
//     ArgumentsInstance *arguments = arguments_from_jsdisp(jsdisp);
//     HRESULT hres;
//     unsigned i;
//
//     if(arguments->buf) {
//         for(i = 0; i < arguments->argc; i++) {
//             hres = gc_process_linked_val(gc_ctx, op, jsdisp, &arguments->buf[i]);
//             if(FAILED(hres))
//                 return hres;
//         }
//     }
//
//     if(arguments->scope) {
//         hres = gc_process_linked_obj(gc_ctx, op, jsdisp, &arguments->scope->dispex, (void**)&arguments->scope);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     return S_OK;
// }
//
// static HRESULT Arguments_get_caller(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     ArgumentsInstance *arguments = arguments_from_jsdisp(jsthis);
//     call_frame_t *frame;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     for(frame = ctx->call_ctx; frame; frame = frame->prev_frame) {
//         if(frame->arguments_obj == &arguments->jsdisp) {
//             frame = frame->prev_frame;
//             if(!frame || !frame->function_instance)
//                 break;
//             if(!frame->arguments_obj) {
//                 hres = setup_arguments_object(ctx, frame);
//                 if(FAILED(hres))
//                     return hres;
//             }
//             *r = jsval_obj(jsdisp_addref(frame->arguments_obj));
//             return S_OK;
//         }
//     }
//
//     *r = jsval_null();
//     return S_OK;
// }
//
// static const builtin_prop_t Arguments_props[] = {
//     {L"caller",              NULL, 0,                        Arguments_get_caller},
// };
//
// static const builtin_info_t Arguments_info = {
//     .class       = JSCLASS_ARGUMENTS,
//     .call        = Arguments_value,
//     .props_cnt   = ARRAY_SIZE(Arguments_props),
//     .props       = Arguments_props,
//     .destructor  = Arguments_destructor,
//     .lookup_prop = Arguments_lookup_prop,
//     .next_prop   = Arguments_next_prop,
//     .prop_get    = Arguments_prop_get,
//     .prop_put    = Arguments_prop_put,
//     .gc_traverse = Arguments_gc_traverse
// };
//
// static const builtin_info_t Arguments_ES5_info = {
//     .class       = JSCLASS_ARGUMENTS,
//     .call        = Arguments_value,
//     .destructor  = Arguments_destructor,
//     .lookup_prop = Arguments_lookup_prop,
//     .next_prop   = Arguments_next_prop,
//     .prop_get    = Arguments_prop_get,
//     .prop_put    = Arguments_prop_put,
//     .gc_traverse = Arguments_gc_traverse
// };
//
// HRESULT setup_arguments_object(script_ctx_t *ctx, call_frame_t *frame)
// {
//     ArgumentsInstance *args;
//     HRESULT hres;
//
//     args = calloc(1, sizeof(*args));
//     if(!args)
//         return E_OUTOFMEMORY;
//
//     hres = init_dispex_from_constr(&args->jsdisp, ctx, ctx->version < SCRIPTLANGUAGEVERSION_ES5 ? &Arguments_info : &Arguments_ES5_info, ctx->object_constr);
//     if(FAILED(hres)) {
//         free(args);
//         return hres;
//     }
//
//     args->argc = frame->argc;
//     args->scope = scope_addref(frame->base_scope);
//
//     hres = jsdisp_define_data_property(&args->jsdisp, L"length", PROPF_WRITABLE | PROPF_CONFIGURABLE,
//                                        jsval_number(args->argc));
//     if(SUCCEEDED(hres))
//         hres = jsdisp_define_data_property(&args->jsdisp, L"callee", PROPF_WRITABLE | PROPF_CONFIGURABLE,
//                                            jsval_obj(frame->function_instance));
//     if(SUCCEEDED(hres))
//         hres = jsdisp_propput(as_jsdisp(frame->base_scope->obj), L"arguments", PROPF_WRITABLE, TRUE, jsval_obj(&args->jsdisp));
//     if(FAILED(hres)) {
//         jsdisp_release(&args->jsdisp);
//         return hres;
//     }
//
//     frame->arguments_obj = &args->jsdisp;
//     return S_OK;
// }
//
// void detach_arguments_object(call_frame_t *frame)
// {
//     ArgumentsInstance *arguments = arguments_from_jsdisp(frame->arguments_obj);
//     scope_chain_t *scope = arguments->scope;
//     const BOOL on_stack = scope->frame == frame;
//     jsdisp_t *jsobj = as_jsdisp(scope->obj);
//
//     /* Reset arguments value to cut the reference cycle. Note that since all activation contexts have
//      * their own arguments property, it's impossible to use prototype's one during name lookup */
//     jsdisp_propput_name(jsobj, L"arguments", jsval_undefined());
//
//     /* Don't bother coppying arguments if call frame holds the last reference. */
//     if(arguments->jsdisp.ref > 1 && !arguments->jsdisp.ctx->html_mode) {
//         arguments->buf = malloc(arguments->argc * sizeof(*arguments->buf));
//         if(arguments->buf) {
//             const jsval_t *args = on_stack ? arguments->jsdisp.ctx->stack + frame->arguments_off : scope->detached_vars->var;
//             int i;
//
//             for(i = 0; i < arguments->argc ; i++) {
//                 if(FAILED(jsval_copy(args[i], &arguments->buf[i])))
//                     arguments->buf[i] = jsval_undefined();
//             }
//         }else {
//             ERR("out of memory\n");
//             arguments->argc = 0;
//         }
//
//         arguments->scope = NULL;
//         scope_release(scope);
//     }
//
//     jsdisp_release(&arguments->jsdisp);
// }
//
// HRESULT Function_invoke(jsdisp_t *func_this, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     FunctionInstance *function;
//
//     TRACE("func %p this %s\n", func_this, debugstr_jsval(vthis));
//
//     assert(is_class(func_this, JSCLASS_FUNCTION));
//     function = function_from_jsdisp(func_this);
//
//     if(function->dispex.ctx->state == SCRIPTSTATE_UNINITIALIZED || function->dispex.ctx->state == SCRIPTSTATE_CLOSED) {
//         WARN("Script engine state does not allow running code.\n");
//         return E_UNEXPECTED;
//     }
//
//     return function->vtbl->call(function->dispex.ctx, function, vthis, flags, argc, argv, r);
// }
//
// static HRESULT Function_get_caller(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     FunctionInstance *function = function_from_jsdisp(jsthis);
//     call_frame_t *frame;
//
//     TRACE("%p\n", jsthis);
//
//     for(frame = ctx->call_ctx; frame; frame = frame->prev_frame) {
//         if(frame->function_instance == &function->dispex) {
//             if(!frame->prev_frame || !frame->prev_frame->function_instance)
//                 break;
//             *r = jsval_obj(jsdisp_addref(frame->prev_frame->function_instance));
//             return S_OK;
//         }
//     }
//
//     *r = jsval_null();
//     return S_OK;
// }
//
// static HRESULT Function_get_length(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("%p\n", jsthis);
//
//     *r = jsval_number(function_from_jsdisp(jsthis)->length);
//     return S_OK;
// }
//
// static HRESULT native_function_string(const WCHAR *name, jsstr_t **ret)
// {
//     DWORD name_len;
//     jsstr_t *str;
//     WCHAR *ptr;
//
//     static const WCHAR native_prefixW[] = L"\nfunction ";
//     static const WCHAR native_suffixW[] = L"() {\n    [native code]\n}\n";
//
//     name_len = name ? lstrlenW(name) : 0;
//     str = jsstr_alloc_buf(ARRAY_SIZE(native_prefixW) + ARRAY_SIZE(native_suffixW) + name_len - 2, &ptr);
//     if(!str)
//         return E_OUTOFMEMORY;
//
//     memcpy(ptr, native_prefixW, sizeof(native_prefixW));
//     ptr += ARRAY_SIZE(native_prefixW) - 1;
//     memcpy(ptr, name, name_len * sizeof(WCHAR));
//     ptr += name_len;
//     memcpy(ptr, native_suffixW, sizeof(native_suffixW));
//
//     *ret = str;
//     return S_OK;
// }
//
// static HRESULT Function_toString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FunctionInstance *function;
//     jsstr_t *str;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!(function = function_this(vthis)))
//         return JS_E_FUNCTION_EXPECTED;
//
//     hres = function->vtbl->toString(function, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_string(str);
//     else
//         jsstr_release(str);
//     return S_OK;
// }
//
// static HRESULT array_to_args(script_ctx_t *ctx, jsdisp_t *arg_array, unsigned *argc, jsval_t **ret)
// {
//     jsval_t *argv, val;
//     UINT32 length, i;
//     HRESULT hres;
//
//     hres = jsdisp_propget_name(arg_array, L"length", &val);
//     if(FAILED(hres))
//         return hres;
//
//     hres = to_uint32(ctx, val, &length);
//     jsval_release(val);
//     if(FAILED(hres))
//         return hres;
//
//     argv = malloc(length * sizeof(*argv));
//     if(!argv)
//         return E_OUTOFMEMORY;
//
//     for(i=0; i<length; i++) {
//         hres = jsdisp_get_idx(arg_array, i, argv+i);
//         if(hres == DISP_E_UNKNOWNNAME) {
//             argv[i] = jsval_undefined();
//         }else if(FAILED(hres)) {
//             while(i--)
//                 jsval_release(argv[i]);
//             free(argv);
//             return hres;
//         }
//     }
//
//     *argc = length;
//     *ret = argv;
//     return S_OK;
// }
//
// static HRESULT Function_apply(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     jsval_t this_val = jsval_undefined();
//     FunctionInstance *function;
//     jsval_t *args = NULL;
//     unsigned i, cnt = 0;
//     HRESULT hres = S_OK;
//
//     TRACE("\n");
//
//     if(is_null_disp(vthis))
//         return JS_E_OBJECT_REQUIRED;
//     if(!is_object_instance(vthis) || (!(function = function_this(vthis)) && to_jsdisp(get_object(vthis))))
//         return JS_E_FUNCTION_EXPECTED;
//
//     if(argc) {
//         if(ctx->version < SCRIPTLANGUAGEVERSION_ES5 && !is_undefined(argv[0]) && !is_null(argv[0])) {
//             IDispatch *this_obj;
//             hres = to_object(ctx, argv[0], &this_obj);
//             if(FAILED(hres))
//                 return hres;
//             this_val = jsval_disp(this_obj);
//         }else {
//             hres = jsval_copy(argv[0], &this_val);
//             if(FAILED(hres))
//                 return hres;
//         }
//     }
//
//     if(argc >= 2) {
//         jsdisp_t *arg_array = NULL;
//
//         if(is_object_instance(argv[1])) {
//             arg_array = iface_to_jsdisp(get_object(argv[1]));
//             if(arg_array &&
//                (!is_class(arg_array, JSCLASS_ARRAY) && !is_class(arg_array, JSCLASS_ARGUMENTS) )) {
//                 jsdisp_release(arg_array);
//                 arg_array = NULL;
//             }
//         }
//
//         if(arg_array) {
//             hres = array_to_args(ctx, arg_array, &cnt, &args);
//             jsdisp_release(arg_array);
//         }else {
//             FIXME("throw TypeError\n");
//             hres = E_FAIL;
//         }
//     }
//
//     if(SUCCEEDED(hres)) {
//         if(function) {
//             hres = function->vtbl->call(ctx, function, this_val, flags, cnt, args, r);
//         }else {
//             jsval_t res;
//             hres = disp_call_value(ctx, get_object(vthis), this_val, (DISPATCH_METHOD as WORD), cnt, args, &res);
//             if(SUCCEEDED(hres)) {
//                 if(r)
//                     *r = res;
//                 else
//                     jsval_release(res);
//             }
//         }
//     }
//
//     jsval_release(this_val);
//     for(i=0; i < cnt; i++)
//         jsval_release(args[i]);
//     free(args);
//     return hres;
// }
//
// static HRESULT Function_call(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t this_val = jsval_undefined();
//     FunctionInstance *function;
//     unsigned cnt = 0;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(is_null_disp(vthis))
//         return JS_E_OBJECT_REQUIRED;
//     if(!(function = function_this(vthis)))
//         return JS_E_FUNCTION_EXPECTED;
//
//     if(argc) {
//         if(ctx->version < SCRIPTLANGUAGEVERSION_ES5 && !is_undefined(argv[0]) && !is_null(argv[0])) {
//             IDispatch *this_obj;
//             hres = to_object(ctx, argv[0], &this_obj);
//             if(FAILED(hres))
//                 return hres;
//             this_val = jsval_disp(this_obj);
//         }else {
//             hres = jsval_copy(argv[0], &this_val);
//             if(FAILED(hres))
//                 return hres;
//         }
//         cnt = argc-1;
//     }
//
//     hres = function->vtbl->call(ctx, function, this_val, flags, cnt, argv + 1, r);
//
//     jsval_release(this_val);
//     return hres;
// }
//
// static HRESULT Function_bind(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsval_t bound_this = jsval_undefined();
//     FunctionInstance *function;
//     jsdisp_t *new_function;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!(function = function_this(vthis)))
//         return JS_E_FUNCTION_EXPECTED;
//
//     if(argc < 1) {
//         argc = 1;
//     }else if(is_null(argv[0])) {
//         bound_this = argv[0];
//     }else if(!is_undefined(argv[0])) {
//         IDispatch *obj;
//         hres = to_object(ctx, argv[0], &obj);
//         if(FAILED(hres))
//             return hres;
//         bound_this = jsval_disp(obj);
//     }
//
//     hres = create_bind_function(ctx, function, bound_this, argc - 1, argv + 1, &new_function);
//     jsval_release(bound_this);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_obj(new_function);
//     else
//         jsdisp_release(new_function);
//     return S_OK;
// }
//
// HRESULT Function_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FunctionInstance *function;
//
//     TRACE("\n");
//
//     if(!(function = function_this(vthis))) {
//         ERR("dispex is not a function\n");
//         return E_FAIL;
//     }
//
//     return function->vtbl->call(ctx, function, vthis, flags, argc, argv, r);
// }
//
// HRESULT Function_get_value(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     FunctionInstance *function = function_from_jsdisp(jsthis);
//     jsstr_t *str;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = function->vtbl->toString(function, &str);
//     if(FAILED(hres))
//         return hres;
//
//     *r = jsval_string(str);
//     return S_OK;
// }
//
// static HRESULT Function_get_arguments(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     FunctionInstance *function = function_from_jsdisp(jsthis);
//     call_frame_t *frame;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     for(frame = ctx->call_ctx; frame; frame = frame->prev_frame) {
//         if(frame->function_instance == &function->dispex) {
//             if(!frame->arguments_obj) {
//                 hres = setup_arguments_object(ctx, frame);
//                 if(FAILED(hres))
//                     return hres;
//             }
//             *r = jsval_obj(jsdisp_addref(frame->arguments_obj));
//             return S_OK;
//         }
//     }
//
//     *r = jsval_null();
//     return S_OK;
// }
//
// function_code_t *Function_get_code(jsdisp_t *jsthis)
// {
//     FunctionInstance *function;
//
//     assert(is_class(jsthis, JSCLASS_FUNCTION));
//     function = function_from_jsdisp(jsthis);
//
//     return function->vtbl->get_code(function);
// }
//
// static void Function_destructor(jsdisp_t *dispex)
// {
//     FunctionInstance *function = function_from_jsdisp(dispex);
//     function->vtbl->destructor(function);
// }
//
// static HRESULT Function_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *dispex)
// {
//     FunctionInstance *function = function_from_jsdisp(dispex);
//     return function->vtbl->gc_traverse(gc_ctx, op, function);
// }
//
// static const builtin_prop_t Function_props[] = {
//     {L"apply",               Function_apply,                 PROPF_METHOD|2},
//     {L"arguments",           NULL, PROPF_HTML,               Function_get_arguments},
//     {L"bind",                Function_bind,                  PROPF_METHOD|PROPF_ES5|1},
//     {L"call",                Function_call,                  PROPF_METHOD|1},
//     {L"caller",              NULL, PROPF_HTML,               Function_get_caller},
//     {L"length",              NULL, 0,                        Function_get_length},
//     {L"toString",            Function_toString,              PROPF_METHOD}
// };
//
// static const builtin_info_t Function_info = {
//     .class       = JSCLASS_FUNCTION,
//     .call        = Function_value,
//     .props_cnt   = ARRAY_SIZE(Function_props),
//     .props       = Function_props,
//     .destructor  = Function_destructor,
//     .gc_traverse = Function_gc_traverse
// };
//
// static const builtin_prop_t FunctionInst_props[] = {
//     {L"arguments",           NULL, 0,                        Function_get_arguments},
//     {L"caller",              NULL, PROPF_HTML,               Function_get_caller},
//     {L"length",              NULL, 0,                        Function_get_length}
// };
//
// static const builtin_info_t FunctionInst_info = {
//     .class       = JSCLASS_FUNCTION,
//     .call        = Function_value,
//     .props_cnt   = ARRAY_SIZE(FunctionInst_props),
//     .props       = FunctionInst_props,
//     .destructor  = Function_destructor,
//     .gc_traverse = Function_gc_traverse
// };
//
// static HRESULT create_function(script_ctx_t *ctx, const builtin_info_t *builtin_info, const function_vtbl_t *vtbl, size_t size,
//         DWORD flags, BOOL funcprot, jsdisp_t *prototype, void **ret)
// {
//     FunctionInstance *function;
//     HRESULT hres;
//
//     function = calloc(1, size);
//     if(!function)
//         return E_OUTOFMEMORY;
//
//     if(funcprot)
//         hres = init_dispex(&function->dispex, ctx, builtin_info, prototype);
//     else if(builtin_info)
//         hres = init_dispex_from_constr(&function->dispex, ctx, builtin_info, ctx->function_constr);
//     else
//         hres = init_dispex_from_constr(&function->dispex, ctx, &FunctionInst_info, ctx->function_constr);
//     if(FAILED(hres)) {
//         free(function);
//         return hres;
//     }
//
//     function->vtbl = vtbl;
//     function->flags = flags;
//     function->length = flags & PROPF_ARGMASK;
//
//     *ret = function;
//     return S_OK;
// }
//
// static HRESULT NativeFunction_call(script_ctx_t *ctx, FunctionInstance *func, jsval_t vthis, unsigned flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     NativeFunction *function = (NativeFunction*)func;
//
//     if((flags & DISPATCH_CONSTRUCT) && !(function->function.flags & PROPF_CONSTR))
//         return JS_E_INVALID_ACTION;
//     return function->proc(ctx, vthis, flags & ~DISPATCH_JSCRIPT_INTERNAL_MASK, argc, argv, r);
// }
//
// static HRESULT NativeFunction_toString(FunctionInstance *func, jsstr_t **ret)
// {
//     NativeFunction *function = (NativeFunction*)func;
//     return native_function_string(function->name, ret);
// }
//
// static function_code_t *NativeFunction_get_code(FunctionInstance *function)
// {
//     return NULL;
// }
//
// static void NativeFunction_destructor(FunctionInstance *function)
// {
// }
//
// static const function_vtbl_t NativeFunctionVtbl = {
//     NativeFunction_call,
//     NativeFunction_toString,
//     NativeFunction_get_code,
//     NativeFunction_destructor,
//     no_gc_traverse
// };
//
// HRESULT create_builtin_function(script_ctx_t *ctx, builtin_invoke_t value_proc, const WCHAR *name,
//         const builtin_info_t *builtin_info, DWORD flags, jsdisp_t *prototype, jsdisp_t **ret)
// {
//     NativeFunction *function;
//     HRESULT hres;
//
//     if(!ctx->function_constr)
//         return E_UNEXPECTED;
//
//     hres = create_function(ctx, builtin_info, &NativeFunctionVtbl, sizeof(NativeFunction), flags, FALSE, NULL, (void**)&function);
//     if(FAILED(hres))
//         return hres;
//
//     if(builtin_info)
//         hres = jsdisp_define_data_property(&function->function.dispex, L"length", 0,
//                                            jsval_number(function->function.length));
//     if(SUCCEEDED(hres))
//         hres = jsdisp_define_data_property(&function->function.dispex, L"prototype", 0, prototype ? jsval_obj(prototype) : jsval_null());
//     if(FAILED(hres)) {
//         jsdisp_release(&function->function.dispex);
//         return hres;
//     }
//
//     function->proc = value_proc;
//     function->name = name;
//
//     *ret = &function->function.dispex;
//     return S_OK;
// }
//
// static HRESULT set_constructor_prop(script_ctx_t *ctx, jsdisp_t *constr, jsdisp_t *prot)
// {
//     return jsdisp_define_data_property(prot, L"constructor", PROPF_WRITABLE | PROPF_CONFIGURABLE,
//                                        jsval_obj(constr));
// }
//
// HRESULT create_builtin_constructor(script_ctx_t *ctx, builtin_invoke_t value_proc, const WCHAR *name,
//         const builtin_info_t *builtin_info, DWORD flags, jsdisp_t *prototype, jsdisp_t **ret)
// {
//     jsdisp_t *constr;
//     HRESULT hres;
//
//     hres = create_builtin_function(ctx, value_proc, name, builtin_info, flags, prototype, &constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = set_constructor_prop(ctx, constr, prototype);
//     if(FAILED(hres)) {
//         jsdisp_release(constr);
//         return hres;
//     }
//
//     *ret = constr;
//     return S_OK;
// }
//
// /*
//  * Create the actual prototype on demand, since it is a circular ref, which prevents the vast
//  * majority of functions from being released quickly, leading to unnecessary scope detach.
//  */
// static HRESULT InterpretedFunction_get_prototype(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     jsdisp_t *prototype;
//     HRESULT hres;
//
//     hres = create_object(ctx, NULL, &prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(jsthis, L"prototype", PROPF_WRITABLE, jsval_obj(prototype));
//     if(SUCCEEDED(hres))
//         hres = set_constructor_prop(ctx, jsthis, prototype);
//     if(FAILED(hres)) {
//         jsdisp_release(prototype);
//         return hres;
//     }
//
//     *r = jsval_obj(prototype);
//     return S_OK;
// }
//
// static HRESULT InterpretedFunction_set_prototype(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t value)
// {
//     return jsdisp_define_data_property(jsthis, L"prototype", PROPF_WRITABLE, value);
// }
//
// static const builtin_prop_t InterpretedFunction_props[] = {
//     {L"arguments",           NULL, 0,                        Function_get_arguments},
//     {L"caller",              NULL, PROPF_HTML,               Function_get_caller},
//     {L"length",              NULL, 0,                        Function_get_length},
//     {L"prototype",           NULL, 0,                        InterpretedFunction_get_prototype, InterpretedFunction_set_prototype}
// };
//
// static const builtin_info_t InterpretedFunction_info = {
//     .class       = JSCLASS_FUNCTION,
//     .call        = Function_value,
//     .props_cnt   = ARRAY_SIZE(InterpretedFunction_props),
//     .props       = InterpretedFunction_props,
//     .destructor  = Function_destructor,
//     .gc_traverse = Function_gc_traverse
// };
//
// static HRESULT InterpretedFunction_call(script_ctx_t *ctx, FunctionInstance *func, jsval_t vthis, unsigned flags,
//          unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     InterpretedFunction *function = (InterpretedFunction*)func;
//     IDispatch *this_obj = NULL;
//     DWORD exec_flags = 0;
//     jsdisp_t *new_obj;
//     HRESULT hres;
//
//     TRACE("%p\n", function);
//
//     if(flags & DISPATCH_CONSTRUCT) {
//         hres = create_object(ctx, &function->function.dispex, &new_obj);
//         if(FAILED(hres))
//             return hres;
//         this_obj = to_disp(new_obj);
//     }else if(is_object_instance(vthis)) {
//         this_obj = get_object(vthis);
//         IDispatch_AddRef(this_obj);
//     }else if(ctx->version >= SCRIPTLANGUAGEVERSION_ES5 && !is_undefined(vthis) && !is_null(vthis)) {
//         hres = to_object(ctx, vthis, &this_obj);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     if(flags & DISPATCH_JSCRIPT_CALLEREXECSSOURCE)
//         exec_flags |= EXEC_RETURN_TO_INTERP;
//     if(flags & DISPATCH_CONSTRUCT)
//         exec_flags |= EXEC_CONSTRUCTOR;
//     hres = exec_source(ctx, exec_flags, function->code, function->func_code, function->scope_chain, this_obj,
//                        &function->function.dispex, argc, argv, r);
//     if(this_obj)
//         IDispatch_Release(this_obj);
//     return hres;
// }
//
// static HRESULT InterpretedFunction_toString(FunctionInstance *func, jsstr_t **ret)
// {
//     InterpretedFunction *function = (InterpretedFunction*)func;
//
//     *ret = jsstr_alloc_len(function->func_code->source, function->func_code->source_len);
//     return *ret ? S_OK : E_OUTOFMEMORY;
// }
//
// static function_code_t *InterpretedFunction_get_code(FunctionInstance *func)
// {
//     InterpretedFunction *function = (InterpretedFunction*)func;
//
//     return function->func_code;
// }
//
// static void InterpretedFunction_destructor(FunctionInstance *func)
// {
//     InterpretedFunction *function = (InterpretedFunction*)func;
//
//     release_bytecode(function->code);
//     if(function->scope_chain)
//         scope_release(function->scope_chain);
// }
//
// static HRESULT InterpretedFunction_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, FunctionInstance *func)
// {
//     InterpretedFunction *function = (InterpretedFunction*)func;
//
//     if(!function->scope_chain)
//         return S_OK;
//     return gc_process_linked_obj(gc_ctx, op, &function->function.dispex, &function->scope_chain->dispex,
//                                  (void**)&function->scope_chain);
// }
//
// static const function_vtbl_t InterpretedFunctionVtbl = {
//     InterpretedFunction_call,
//     InterpretedFunction_toString,
//     InterpretedFunction_get_code,
//     InterpretedFunction_destructor,
//     InterpretedFunction_gc_traverse
// };
//
// HRESULT create_source_function(script_ctx_t *ctx, bytecode_t *code, function_code_t *func_code,
//         scope_chain_t *scope_chain, jsdisp_t **ret)
// {
//     InterpretedFunction *function;
//     HRESULT hres;
//
//     hres = create_function(ctx, &InterpretedFunction_info, &InterpretedFunctionVtbl, sizeof(InterpretedFunction),
//                            PROPF_CONSTR, FALSE, NULL, (void**)&function);
//     if(FAILED(hres))
//         return hres;
//
//     if(scope_chain) {
//         scope_addref(scope_chain);
//         function->scope_chain = scope_chain;
//     }
//
//     bytecode_addref(code);
//     function->code = code;
//     function->func_code = func_code;
//     function->function.length = function->func_code->param_cnt;
//
//     *ret = &function->function.dispex;
//     return S_OK;
// }
//
// static const builtin_info_t HostFunction_info = {
//     .class       = JSCLASS_FUNCTION,
//     .call        = Function_value,
//     .destructor  = Function_destructor,
//     .gc_traverse = Function_gc_traverse
// };
//
// static HRESULT HostFunction_call(script_ctx_t *ctx, FunctionInstance *func, jsval_t vthis, unsigned flags,
//          unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HostFunction *function = (HostFunction*)func;
//     VARIANT buf[6], retv;
//     DISPPARAMS dp = { .cArgs = argc, .rgvarg = buf };
//     IWineJSDispatchHost *obj;
//     EXCEPINFO ei = { 0 };
//     IDispatch *this_obj;
//     HRESULT hres = S_OK;
//     unsigned i;
//
//     if(flags & DISPATCH_CONSTRUCT)
//         return E_UNEXPECTED;
//
//     if(is_object_instance(vthis))
//         this_obj = get_object(vthis);
//     else if(is_undefined(vthis) || is_null(vthis))
//         this_obj = lookup_global_host(ctx);
//     else
//         return E_UNEXPECTED;
//
//     obj = get_host_dispatch(this_obj);
//     if(!obj) {
//         TRACE("no host dispatch\n");
//         return E_UNEXPECTED;
//     }
//
//     if(argc > ARRAYSIZE(buf) && !(dp.rgvarg = malloc(argc * sizeof(*dp.rgvarg)))) {
//         IWineJSDispatchHost_Release(obj);
//         return E_OUTOFMEMORY;
//     }
//
//     for(i = 0; i < argc; i++) {
//         hres = jsval_to_variant(argv[i], &dp.rgvarg[dp.cArgs - i - 1]);
//         if(FAILED(hres))
//             break;
//     }
//
//     if(SUCCEEDED(hres)) {
//         V_VT(&retv) = VT_EMPTY;
//         hres = IWineJSDispatchHost_CallFunction(obj, function->id, function->iid, function->flags, &dp,
//                                                 r ? &retv : NULL, &ei, &ctx->jscaller->IServiceProvider_iface);
//         if(hres == DISP_E_EXCEPTION)
//             handle_dispatch_exception(ctx, &ei);
//         if(SUCCEEDED(hres) && r) {
//             hres = variant_to_jsval(ctx, &retv, r);
//             VariantClear(&retv);
//         }
//     }
//
//     while(i--)
//         VariantClear(&dp.rgvarg[dp.cArgs - i - 1]);
//     if(dp.rgvarg != buf)
//         free(dp.rgvarg);
//     IWineJSDispatchHost_Release(obj);
//     return hres;
// }
//
// static HRESULT HostFunction_toString(FunctionInstance *func, jsstr_t **ret)
// {
//     HostFunction *function = (HostFunction*)func;
//     return native_function_string(function->name, ret);
// }
//
// static function_code_t *HostFunction_get_code(FunctionInstance *function)
// {
//     return NULL;
// }
//
// static void HostFunction_destructor(FunctionInstance *func)
// {
// }
//
// static HRESULT HostFunction_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, FunctionInstance *func)
// {
//     return S_OK;
// }
//
// static const function_vtbl_t HostFunctionVtbl = {
//     HostFunction_call,
//     HostFunction_toString,
//     HostFunction_get_code,
//     HostFunction_destructor,
//     HostFunction_gc_traverse
// };
//
// HRESULT create_host_function(script_ctx_t *ctx, const struct property_info *desc, DWORD flags, jsdisp_t **ret)
// {
//     HostFunction *function;
//     HRESULT hres;
//
//     if(!ctx->function_constr)
//         return E_UNEXPECTED;
//
//     hres = create_function(ctx, &HostFunction_info, &HostFunctionVtbl, sizeof(HostFunction), PROPF_METHOD,
//                            FALSE, NULL, (void**)&function);
//     if(FAILED(hres))
//         return hres;
//
//     function->name = desc->name;
//     function->id = desc->id;
//     function->iid = desc->iid;
//     function->flags = flags;
//     *ret = &function->function.dispex;
//     return S_OK;
// }
//
// static ULONG HostConstructor_addref(jsdisp_t *jsdisp)
// {
//     HostConstructor *constr = (HostConstructor*)jsdisp;
//     return IWineJSDispatchHost_AddRef(constr->host_iface);
// }
//
// static ULONG HostConstructor_release(jsdisp_t *jsdisp)
// {
//     HostConstructor *constr = (HostConstructor*)jsdisp;
//     return IWineJSDispatchHost_Release(constr->host_iface);
// }
//
// static HRESULT HostConstructor_lookup_prop(jsdisp_t *jsdisp, const WCHAR *name, unsigned flags, struct property_info *desc)
// {
//     HostConstructor *constr = (HostConstructor*)jsdisp;
//     HRESULT hres = IWineJSDispatchHost_LookupProperty(constr->host_iface, name, flags, desc);
//     assert(hres != S_OK || (desc->flags & PROPF_METHOD)); /* external properties are not allowed */
//     return hres;
// }
//
// static const builtin_info_t HostConstructor_info = {
//     .class       = JSCLASS_FUNCTION,
//     .addref      = HostConstructor_addref,
//     .release     = HostConstructor_release,
//     .call        = Function_value,
//     .destructor  = Function_destructor,
//     .gc_traverse = Function_gc_traverse,
//     .lookup_prop = HostConstructor_lookup_prop,
// };
//
// static HRESULT HostConstructor_call(script_ctx_t *ctx, FunctionInstance *func, jsval_t vthis, unsigned flags,
//          unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HostConstructor *function = (HostConstructor*)func;
//     VARIANT buf[6], ret;
//     DISPPARAMS dp = { .cArgs = argc, .rgvarg = buf };
//     EXCEPINFO ei = { 0 };
//     HRESULT hres = S_OK;
//     unsigned i;
//
//     flags &= ~DISPATCH_JSCRIPT_INTERNAL_MASK;
//     if(argc > ARRAYSIZE(buf) && !(dp.rgvarg = malloc(argc * sizeof(*dp.rgvarg))))
//         return E_OUTOFMEMORY;
//
//     for(i = 0; i < argc; i++) {
//         hres = jsval_to_variant(argv[i], &dp.rgvarg[dp.cArgs - i - 1]);
//         if(FAILED(hres))
//             break;
//     }
//
//     if(SUCCEEDED(hres)) {
//         V_VT(&ret) = VT_EMPTY;
//         hres = IWineJSDispatchHost_Construct(function->host_iface, ctx->lcid, flags, &dp, &ret, &ei,
//                                              &ctx->jscaller->IServiceProvider_iface);
//         if(hres == DISP_E_EXCEPTION)
//             handle_dispatch_exception(ctx, &ei);
//         if(SUCCEEDED(hres) && r) {
//             hres = variant_to_jsval(ctx, &ret, r);
//             VariantClear(&ret);
//         }
//     }
//
//     while(i--)
//         VariantClear(&dp.rgvarg[dp.cArgs - i - 1]);
//     if(dp.rgvarg != buf)
//         free(dp.rgvarg);
//     return hres;
// }
//
// static HRESULT HostConstructor_toString(FunctionInstance *function, jsstr_t **ret)
// {
//     *ret = jsstr_alloc(L"\nfunction() {\n    [native code]\n}\n");
//     return *ret ? S_OK : E_OUTOFMEMORY;
// }
//
// static function_code_t *HostConstructor_get_code(FunctionInstance *function)
// {
//     return NULL;
// }
//
// static void HostConstructor_destructor(FunctionInstance *func)
// {
// }
//
// static HRESULT HostConstructor_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, FunctionInstance *func)
// {
//     return S_OK;
// }
//
// static const function_vtbl_t HostConstructorVtbl = {
//     HostConstructor_call,
//     HostConstructor_toString,
//     HostConstructor_get_code,
//     HostConstructor_destructor,
//     HostConstructor_gc_traverse
// };
//
// HRESULT init_host_constructor(script_ctx_t *ctx, IWineJSDispatchHost *host_constr, IWineJSDispatch *prototype,
//                               IWineJSDispatch **ret)
// {
//     HostConstructor *function;
//     HRESULT hres;
//
//     hres = create_function(ctx, &HostConstructor_info, &HostConstructorVtbl, sizeof(*function), PROPF_METHOD,
//                            FALSE, NULL, (void**)&function);
//     if(FAILED(hres))
//         return hres;
//     function->host_iface = host_constr;
//
//     hres = jsdisp_define_data_property(&function->function.dispex, L"prototype", PROPF_WRITABLE | PROPF_CONFIGURABLE,
//                                        jsval_disp((IDispatch *)prototype));
//     if(FAILED(hres)) {
//         IWineJSDispatch_Free(&function->function.dispex.IWineJSDispatch_iface);
//         return hres;
//     }
//
//     *ret = &function->function.dispex.IWineJSDispatch_iface;
//     return S_OK;
// }
//
// static HRESULT BindFunction_get_arguments(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     return JS_E_INVALID_ACTION;
// }
//
// static HRESULT BindFunction_get_caller(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     return JS_E_INVALID_ACTION;
// }
//
// static const builtin_prop_t BindFunction_props[] = {
//     {L"arguments",           NULL, 0,                        BindFunction_get_arguments},
//     {L"caller",              NULL, 0,                        BindFunction_get_caller},
//     {L"length",              NULL, 0,                        Function_get_length}
// };
//
// static const builtin_info_t BindFunction_info = {
//     .class       = JSCLASS_FUNCTION,
//     .call        = Function_value,
//     .props_cnt   = ARRAY_SIZE(BindFunction_props),
//     .props       = BindFunction_props,
//     .destructor  = Function_destructor,
//     .gc_traverse = Function_gc_traverse
// };
//
// static HRESULT BindFunction_call(script_ctx_t *ctx, FunctionInstance *func, jsval_t vthis, unsigned flags,
//          unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     BindFunction *function = (BindFunction*)func;
//     jsval_t *call_args = NULL;
//     unsigned call_argc;
//     HRESULT hres;
//
//     TRACE("%p\n", function);
//
//     call_argc = function->argc + argc;
//     if(call_argc) {
//         call_args = malloc(call_argc * sizeof(*call_args));
//         if(!call_args)
//             return E_OUTOFMEMORY;
//
//         if(function->argc)
//             memcpy(call_args, function->args, function->argc * sizeof(*call_args));
//         if(argc)
//             memcpy(call_args + function->argc, argv, argc * sizeof(*call_args));
//     }
//
//     hres = function->target->vtbl->call(ctx, function->target, function->this, flags, call_argc, call_args, r);
//
//     free(call_args);
//     return hres;
// }
//
// static HRESULT BindFunction_toString(FunctionInstance *function, jsstr_t **ret)
// {
//     *ret = jsstr_alloc(L"\nfunction() {\n    [native code]\n}\n");
//     return *ret ? S_OK : E_OUTOFMEMORY;
// }
//
// static function_code_t *BindFunction_get_code(FunctionInstance *function)
// {
//     return NULL;
// }
//
// static void BindFunction_destructor(FunctionInstance *func)
// {
//     BindFunction *function = (BindFunction*)func;
//     unsigned i;
//
//     TRACE("%p\n", function);
//
//     for(i = 0; i < function->argc; i++)
//         jsval_release(function->args[i]);
//     if(function->target)
//         jsdisp_release(&function->target->dispex);
//     jsval_release(function->this);
// }
//
// static HRESULT BindFunction_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, FunctionInstance *func)
// {
//     BindFunction *function = (BindFunction*)func;
//     HRESULT hres;
//     unsigned i;
//
//     for(i = 0; i < function->argc; i++) {
//         hres = gc_process_linked_val(gc_ctx, op, &function->function.dispex, &function->args[i]);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     hres = gc_process_linked_obj(gc_ctx, op, &function->function.dispex, &function->target->dispex, (void**)&function->target);
//     if(FAILED(hres))
//         return hres;
//
//     return gc_process_linked_val(gc_ctx, op, &function->function.dispex, &function->this);
// }
//
// static const function_vtbl_t BindFunctionVtbl = {
//     BindFunction_call,
//     BindFunction_toString,
//     BindFunction_get_code,
//     BindFunction_destructor,
//     BindFunction_gc_traverse
// };
//
// static HRESULT create_bind_function(script_ctx_t *ctx, FunctionInstance *target, jsval_t bound_this, unsigned argc,
//                                     jsval_t *argv, jsdisp_t **ret)
// {
//     BindFunction *function;
//     HRESULT hres;
//
//     hres = create_function(ctx, &BindFunction_info, &BindFunctionVtbl, FIELD_OFFSET(BindFunction, args[argc]), PROPF_METHOD,
//                            FALSE, NULL, (void**)&function);
//     if(FAILED(hres))
//         return hres;
//
//     jsdisp_addref(&target->dispex);
//     function->target = target;
//
//     hres = jsval_copy(bound_this, &function->this);
//     if(FAILED(hres)) {
//         jsdisp_release(&function->function.dispex);
//         return hres;
//     }
//
//     for(function->argc = 0; function->argc < argc; function->argc++) {
//         hres = jsval_copy(argv[function->argc], function->args + function->argc);
//         if(FAILED(hres)) {
//             jsdisp_release(&function->function.dispex);
//             return hres;
//         }
//     }
//
//     function->function.length = target->length > argc ? target->length - argc : 0;
//
//     *ret = &function->function.dispex;
//     return S_OK;
// }
//
// static HRESULT construct_function(script_ctx_t *ctx, unsigned argc, jsval_t *argv, IDispatch **ret)
// {
//     WCHAR *str = NULL, *ptr;
//     unsigned len = 0, i = 0;
//     bytecode_t *code;
//     jsdisp_t *function;
//     jsstr_t **params = NULL;
//     int j = 0;
//     HRESULT hres = S_OK;
//
//     static const WCHAR function_anonymousW[] = L"function anonymous(";
//     static const WCHAR function_beginW[] = L") {\n";
//     static const WCHAR function_endW[] = L"\n}";
//
//     if(argc) {
//         params = malloc(argc*sizeof(*params));
//         if(!params)
//             return E_OUTOFMEMORY;
//
//         if(argc > 2)
//             len = (argc-2)*2; /* separating commas */
//         for(i=0; i < argc; i++) {
//             hres = to_string(ctx, argv[i], params+i);
//             if(FAILED(hres))
//                 break;
//             len += jsstr_length(params[i]);
//         }
//     }
//
//     if(SUCCEEDED(hres)) {
//         len += ARRAY_SIZE(function_anonymousW) + ARRAY_SIZE(function_beginW) + ARRAY_SIZE(function_endW) - 2;
//         str = malloc(len*sizeof(WCHAR));
//         if(str) {
//             memcpy(str, function_anonymousW, sizeof(function_anonymousW));
//             ptr = str + ARRAY_SIZE(function_anonymousW) - 1;
//             if(argc > 1) {
//                 while(1) {
//                     ptr += jsstr_flush(params[j], ptr);
//                     if(++j == argc-1)
//                         break;
//                     *ptr++ = ',';
//                     *ptr++ = ' ';
//                 }
//             }
//             memcpy(ptr, function_beginW, sizeof(function_beginW));
//             ptr += ARRAY_SIZE(function_beginW) - 1;
//             if(argc)
//                 ptr += jsstr_flush(params[argc-1], ptr);
//             memcpy(ptr, function_endW, sizeof(function_endW));
//
//             TRACE("%s\n", debugstr_w(str));
//         }else {
//             hres = E_OUTOFMEMORY;
//         }
//     }
//
//     while(i)
//         jsstr_release(params[--i]);
//     free(params);
//     if(FAILED(hres))
//         return hres;
//
//     hres = compile_script(ctx, str, 0, 0, NULL, NULL, FALSE, FALSE,
//                           ctx->call_ctx ? ctx->call_ctx->bytecode->named_item : NULL, &code);
//     free(str);
//     if(FAILED(hres))
//         return hres;
//
//     if(code->global_code.func_cnt != 1 || code->global_code.var_cnt != 1) {
//         ERR("Invalid parser result!\n");
//         release_bytecode(code);
//         return E_UNEXPECTED;
//     }
//
//     hres = create_source_function(ctx, code, code->global_code.funcs, NULL, &function);
//     release_bytecode(code);
//     if(FAILED(hres))
//         return hres;
//
//     *ret = to_disp(function);
//     return S_OK;
// }
//
// static HRESULT FunctionConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     HRESULT hres;
//
//     TRACE("\n");
//
//     switch(flags) {
//     case (DISPATCH_METHOD as WORD):
//     case DISPATCH_CONSTRUCT: {
//         IDispatch *ret;
//
//         hres = construct_function(ctx, argc, argv, &ret);
//         if(FAILED(hres))
//             return hres;
//
//         if(r) *r = jsval_disp(ret);
//         else  IDispatch_Release(ret);
//         break;
//     }
//     default:
//         FIXME("unimplemented flags %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static HRESULT FunctionProt_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// BOOL is_builtin_eval_func(jsdisp_t *jsdisp)
// {
//     return is_class(jsdisp, JSCLASS_FUNCTION) && function_from_jsdisp(jsdisp)->vtbl == &NativeFunctionVtbl &&
//            ((NativeFunction*)function_from_jsdisp(jsdisp))->proc == JSGlobal_eval;
// }
//
// HRESULT init_function_constr(script_ctx_t *ctx, jsdisp_t *object_prototype)
// {
//     NativeFunction *prot, *constr;
//     HRESULT hres;
//
//     hres = create_function(ctx, &Function_info, &NativeFunctionVtbl, sizeof(NativeFunction), PROPF_CONSTR,
//                            TRUE, object_prototype, (void**)&prot);
//     if(FAILED(hres))
//         return hres;
//
//     prot->proc = FunctionProt_value;
//     prot->name = L"prototype";
//
//     hres = create_function(ctx, &FunctionInst_info, &NativeFunctionVtbl, sizeof(NativeFunction), PROPF_CONSTR|1,
//                            TRUE, &prot->function.dispex, (void**)&constr);
//     if(SUCCEEDED(hres)) {
//         constr->proc = FunctionConstr_value;
//         constr->name = L"Function";
//         hres = jsdisp_define_data_property(&constr->function.dispex, L"prototype", 0, jsval_obj(&prot->function.dispex));
//         if(SUCCEEDED(hres))
//             hres = set_constructor_prop(ctx, &constr->function.dispex, &prot->function.dispex);
//         if(FAILED(hres))
//             jsdisp_release(&constr->function.dispex);
//     }
//     jsdisp_release(&prot->function.dispex);
//     if(FAILED(hres))
//         return hres;
//
//     ctx->function_constr = &constr->function.dispex;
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
