// rustconv-assembly: whole-tu
use crate::prelude::*;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub name: *const WCHAR,
    pub get: builtin_invoke_t,
}

pub static RUSTCONV_WSTR_375CF6D9346C: [u16; 7] = [0x0062u16, 0x0075, 0x0066, 0x0066, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_3D1747914845: [u16; 12] = [
    0x0041u16, 0x0072, 0x0072, 0x0061, 0x0079, 0x0042, 0x0075, 0x0066, 0x0066, 0x0065,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_99C3DEBEEB83: [u16; 11] = [
    0x0062u16, 0x0079, 0x0074, 0x0065, 0x004C, 0x0065, 0x006E, 0x0067, 0x0074, 0x0068,
    0x0000,
];
pub static RUSTCONV_WSTR_B2BCBF392E43: [u16; 11] = [
    0x0062u16, 0x0079, 0x0074, 0x0065, 0x004F, 0x0066, 0x0066, 0x0073, 0x0065, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_DC8CD344DBC5: [u16; 9] = [0x0044u16, 0x0061, 0x0074, 0x0061, 0x0056, 0x0069, 0x0065, 0x0077, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_0A7D240C65EC: [u16; 9] = [0x0067u16, 0x0065, 0x0074, 0x0049, 0x006E, 0x0074, 0x0031, 0x0036, 0x0000];
pub static RUSTCONV_C2R_WSTR_0C3F7728AF34: [u16; 11] = [
    0x0073u16, 0x0065, 0x0074, 0x0046, 0x006C, 0x006F, 0x0061, 0x0074, 0x0033, 0x0032,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_0F2955BE40A5: [u16; 9] = [0x0073u16, 0x0065, 0x0074, 0x0055, 0x0069, 0x006E, 0x0074, 0x0038, 0x0000];
pub static RUSTCONV_C2R_WSTR_26F64B15BB15: [u16; 11] = [
    0x0067u16, 0x0065, 0x0074, 0x0046, 0x006C, 0x006F, 0x0061, 0x0074, 0x0033, 0x0032,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_33332E7088B8: [u16; 9] = [0x0073u16, 0x0065, 0x0074, 0x0049, 0x006E, 0x0074, 0x0031, 0x0036, 0x0000];
pub static RUSTCONV_C2R_WSTR_54765F31CA5C: [u16; 9] = [0x0067u16, 0x0065, 0x0074, 0x0055, 0x0069, 0x006E, 0x0074, 0x0038, 0x0000];
pub static RUSTCONV_C2R_WSTR_6DBD6CCF7018: [u16; 6] = [0x0073u16, 0x006C, 0x0069, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_7B5A066DF865: [u16; 7] = [0x0069u16, 0x0073, 0x0056, 0x0069, 0x0065, 0x0077, 0x0000];
pub static RUSTCONV_C2R_WSTR_7C34A5CB1ED9: [u16; 9] = [0x0073u16, 0x0065, 0x0074, 0x0049, 0x006E, 0x0074, 0x0033, 0x0032, 0x0000];
pub static RUSTCONV_C2R_WSTR_7FCF7B58AA70: [u16; 11] = [
    0x0073u16, 0x0065, 0x0074, 0x0046, 0x006C, 0x006F, 0x0061, 0x0074, 0x0036, 0x0034,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_99C3DEBEEB83: [u16; 11] = [
    0x0062u16, 0x0079, 0x0074, 0x0065, 0x004C, 0x0065, 0x006E, 0x0067, 0x0074, 0x0068,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_AF3649C9F989: [u16; 10] = [0x0067u16, 0x0065, 0x0074, 0x0055, 0x0069, 0x006E, 0x0074, 0x0033, 0x0032, 0x0000];
pub static RUSTCONV_C2R_WSTR_B49443E072E2: [u16; 10] = [0x0073u16, 0x0065, 0x0074, 0x0055, 0x0069, 0x006E, 0x0074, 0x0033, 0x0032, 0x0000];
pub static RUSTCONV_C2R_WSTR_C978A41CD0F0: [u16; 8] = [0x0073u16, 0x0065, 0x0074, 0x0049, 0x006E, 0x0074, 0x0038, 0x0000];
pub static RUSTCONV_C2R_WSTR_CFDC19CC4538: [u16; 10] = [0x0073u16, 0x0065, 0x0074, 0x0055, 0x0069, 0x006E, 0x0074, 0x0031, 0x0036, 0x0000];
pub static RUSTCONV_C2R_WSTR_D628C2B01E22: [u16; 9] = [0x0067u16, 0x0065, 0x0074, 0x0049, 0x006E, 0x0074, 0x0033, 0x0032, 0x0000];
pub static RUSTCONV_C2R_WSTR_E49CC1E7671C: [u16; 11] = [
    0x0067u16, 0x0065, 0x0074, 0x0046, 0x006C, 0x006F, 0x0061, 0x0074, 0x0036, 0x0034,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_F5136CE7952B: [u16; 10] = [0x0067u16, 0x0065, 0x0074, 0x0055, 0x0069, 0x006E, 0x0074, 0x0031, 0x0036, 0x0000];
pub static RUSTCONV_C2R_WSTR_FDE802A4726B: [u16; 8] = [0x0067u16, 0x0065, 0x0074, 0x0049, 0x006E, 0x0074, 0x0038, 0x0000];

static mut ArrayBuffer_props: [builtin_prop_t; 2] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_99C3DEBEEB83.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                ArrayBuffer_get_byteLength
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_6DBD6CCF7018.as_ptr() as *const WCHAR,
            invoke: Some(
                ArrayBuffer_slice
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
    ]
};

static mut ArrayBuffer_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_ARRAYBUFFER,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 2]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const ArrayBuffer_props as *const builtin_prop_t,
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

static mut ArrayBufferInst_props: [builtin_prop_t; 1] = unsafe {
    [builtin_prop_t {
        name: RUSTCONV_C2R_WSTR_99C3DEBEEB83.as_ptr() as *const WCHAR,
        invoke: None,
        flags: 0 as DWORD,
        getter: Some(
            ArrayBuffer_get_byteLength
                as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, *mut jsval_t) -> HRESULT,
        ),
        setter: None,
    }]
};

static mut ArrayBufferInst_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_ARRAYBUFFER,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 1]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const ArrayBufferInst_props as *const builtin_prop_t,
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

static mut ArrayBufferConstr_props: [builtin_prop_t; 1] = unsafe {
    [builtin_prop_t {
        name: RUSTCONV_C2R_WSTR_7B5A066DF865.as_ptr() as *const WCHAR,
        invoke: Some(
            ArrayBufferConstr_isView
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
    }]
};

static mut ArrayBufferConstr_info: builtin_info_t = builtin_info_t {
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
        props: &raw const ArrayBufferConstr_props as *const builtin_prop_t,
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

static mut DataView_props: [builtin_prop_t; 16] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_26F64B15BB15.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_getFloat32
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
            name: RUSTCONV_C2R_WSTR_E49CC1E7671C.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_getFloat64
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
            name: RUSTCONV_C2R_WSTR_0A7D240C65EC.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_getInt16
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
            name: RUSTCONV_C2R_WSTR_D628C2B01E22.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_getInt32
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
            name: RUSTCONV_C2R_WSTR_FDE802A4726B.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_getInt8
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
            name: RUSTCONV_C2R_WSTR_F5136CE7952B.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_getUint16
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
            name: RUSTCONV_C2R_WSTR_AF3649C9F989.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_getUint32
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
            name: RUSTCONV_C2R_WSTR_54765F31CA5C.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_getUint8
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
            name: RUSTCONV_C2R_WSTR_0C3F7728AF34.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_setFloat32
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
            name: RUSTCONV_C2R_WSTR_7FCF7B58AA70.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_setFloat64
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
            name: RUSTCONV_C2R_WSTR_33332E7088B8.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_setInt16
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
            name: RUSTCONV_C2R_WSTR_7C34A5CB1ED9.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_setInt32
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
            name: RUSTCONV_C2R_WSTR_C978A41CD0F0.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_setInt8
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
            name: RUSTCONV_C2R_WSTR_CFDC19CC4538.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_setInt16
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
            name: RUSTCONV_C2R_WSTR_B49443E072E2.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_setInt32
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
            name: RUSTCONV_C2R_WSTR_0F2955BE40A5.as_ptr() as *const WCHAR,
            invoke: Some(
                DataView_setInt8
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

static mut DataView_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_DATAVIEW,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 16]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const DataView_props as *const builtin_prop_t,
        destructor: Some(DataView_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
            DataView_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    };

static mut DataViewInst_info: builtin_info_t = unsafe {
    builtin_info_t {
        class: JSCLASS_DATAVIEW,
        call: None,
        props_cnt: 0,
        props: ::core::ptr::null::<builtin_prop_t>(),
        destructor: Some(DataView_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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
            DataView_gc_traverse
                as unsafe extern "C" fn(*mut gc_ctx, gc_traverse_op, *mut jsdisp_t) -> HRESULT,
        ),
    }
};

static mut DataViewConstr_info: builtin_info_t = unsafe {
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


#[repr(C, align(8))]
pub struct ArrayBufferInstance {
    pub dispex: jsdisp_t,
    pub size: DWORD,
    // arraybuf.c: `DECLSPEC_ALIGN(sizeof(double)) BYTE buf[];`. A zero-sized f64 array puts
    // `buf` on the same 8-byte boundary (offset 80 on amd64/arm64, not 76) and, like the C's
    // DECLSPEC_ALIGN, raises the whole struct's alignment to 8.
    pub _buf_align: [f64; 0],
    pub buf: [BYTE; 0],
}

pub type PArrayBufferInstance = *mut ArrayBufferInstance;

#[repr(C)]
pub struct DataViewInstance {
    pub dispex: jsdisp_t,
    pub buffer: *mut ArrayBufferInstance,
    pub offset: DWORD,
    pub size: DWORD,
}

pub type PDataViewInstance = *mut DataViewInstance;
unsafe extern "C" fn arraybuf_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut ArrayBufferInstance {
    CONTAINING_RECORD!(jsdisp, ArrayBufferInstance, dispex)
}
unsafe extern "C" fn dataview_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut DataViewInstance {
    (jsdisp as *mut u8).sub(core::mem::offset_of!(DataViewInstance, dispex)) as *mut DataViewInstance
}
unsafe extern "C" fn arraybuf_this(vthis: jsval_t) -> *mut ArrayBufferInstance {
    let jsdisp: *mut jsdisp_t = if is_object_instance(vthis) != 0 {
        to_jsdisp(get_object(vthis))
    } else {
        core::ptr::null_mut()
    };
    if !jsdisp.is_null() && is_class(jsdisp, JSCLASS_ARRAYBUFFER) != 0 {
        arraybuf_from_jsdisp(jsdisp)
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn ArrayBuffer_get_byteLength(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    *r = jsval_number((*arraybuf_from_jsdisp(jsthis)).size as f64);
    return S_OK;
}
unsafe extern "C" fn ArrayBuffer_slice(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut arraybuf: *mut ArrayBufferInstance = core::ptr::null_mut();
    let mut ret: *mut ArrayBufferInstance = core::ptr::null_mut();
    let mut begin: DWORD = 0;
    let mut end: DWORD;
    let mut size: DWORD;
    let mut hres: HRESULT;
    let mut n: f64 = 0.0;

    arraybuf = arraybuf_this(vthis);
    if arraybuf.is_null() {
        return JS_E_ARRAYBUFFER_EXPECTED;
    }
    end = (*arraybuf).size;
    if r.is_null() {
        return S_OK;
    }

    if argc != 0 {
        hres = to_integer(ctx, *argv.offset(0 as isize), &mut n);
        if hres < 0 {
            return hres;
        }
        if n < 0.0 {
            n += (*arraybuf).size as f64;
        }
        if n >= 0.0 && n < (*arraybuf).size as f64 {
            begin = n as DWORD;
            if argc > 1
                && is_undefined(*argv.offset(1 as isize)) == 0
            {
                hres = to_integer(ctx, *argv.offset(1 as isize), &mut n);
                if hres < 0 {
                    return hres;
                }
                if n < 0.0 {
                    n += (*arraybuf).size as f64;
                }
                if n >= 0.0 {
                    let limit: f64 = if n < (*arraybuf).size as f64 {
                        n
                    } else {
                        (*arraybuf).size as f64
                    };
                    end = limit as DWORD;
                    end = if end < begin { begin } else { end };
                } else {
                    end = begin;
                }
            }
        } else {
            end = 0;
        }
    }

    size = end.wrapping_sub(begin);
    hres = create_arraybuf(ctx, size, &mut ret);
    if hres < 0 {
        return hres;
    }
    memcpy(
        core::ptr::addr_of_mut!((*ret).buf) as *mut BYTE as *mut core::ffi::c_void,
        (core::ptr::addr_of_mut!((*arraybuf).buf) as *mut BYTE).offset(begin as isize)
            as *const core::ffi::c_void,
        size as usize,
    );

    *r = jsval_obj(core::ptr::addr_of_mut!((*ret).dispex));
    return S_OK;
}
unsafe extern "C" fn create_arraybuf(
    ctx: *mut script_ctx_t,
    size: DWORD,
    ret: *mut *mut ArrayBufferInstance,
) -> HRESULT {
    let mut arraybuf: *mut ArrayBufferInstance = core::ptr::null_mut::<ArrayBufferInstance>();
    let mut hres: HRESULT = 0;
    arraybuf = calloc(
        (1 as size_t) as _,
        ((FIELD_OFFSET!(ArrayBufferInstance, buf[size as usize]) as usize) as core::ffi::c_ulonglong as LONG
            as size_t) as _,
    ) as *mut ArrayBufferInstance;
    if arraybuf.is_null() {
        return E_OUTOFMEMORY;
    }
    hres = init_dispex_from_constr(
        core::ptr::addr_of_mut!((*arraybuf).dispex),
        ctx,
        core::ptr::addr_of!(ArrayBufferInst_info),
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.arraybuf_constr,
    );
    if hres < 0 as HRESULT {
        free(arraybuf as *mut core::ffi::c_void);
        return hres;
    }
    (*arraybuf).size = size;
    *ret = arraybuf;
    return S_OK;
}

unsafe extern "C" fn ArrayBufferConstr_isView(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: unsigned,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    // FIXME("not implemented\n");
    WINE_FIXME!("not implemented\n");
    E_NOTIMPL
}
unsafe extern "C" fn ArrayBufferConstr_value(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut arraybuf: *mut ArrayBufferInstance = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hres: HRESULT = 0;

    match (flags as core::ffi::c_int) as u32 {
        DISPATCH_METHOD | DISPATCH_CONSTRUCT => {
            if argc != 0 {
                let mut n: f64 = 0.0;
                hres = to_integer(
                    ctx,
                    *argv.add(0 as usize),
                    &mut n,
                );
                if hres < 0 {
                    return hres;
                }
                if n < 0.0 {
                    return JS_E_INVALID_LENGTH;
                }
                if n > (UINT_MAX as f64
                    - FIELD_OFFSET!(ArrayBufferInstance, buf[0]) as f64)
                {
                    return E_OUTOFMEMORY;
                }
                size = n as DWORD;
            }

            if !r.is_null() {
                hres = create_arraybuf(ctx, size, &mut arraybuf);
                if hres < 0 {
                    return hres;
                }
                *r = jsval_obj(core::ptr::addr_of_mut!((*arraybuf).dispex));
            }
        }
        _ => {
            FIXME!(
                b"unimplemented flags: %x\n\0".as_ptr() as PCHAR,
                flags as core::ffi::c_int,
            );
            return E_NOTIMPL;
        }
    }

    return S_OK;
}
unsafe extern "C" fn dataview_this(vthis: jsval_t) -> *mut DataViewInstance {
    let jsdisp: *mut jsdisp_t = if is_object_instance(vthis) != 0 {
        to_jsdisp(get_object(vthis))
    } else {
        core::ptr::null_mut()
    };
    if !jsdisp.is_null() && is_class(jsdisp, JSCLASS_DATAVIEW) != 0 {
        dataview_from_jsdisp(jsdisp)
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn DataView_get_buffer(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut view: *mut DataViewInstance;
    view = dataview_this(vthis);
    if view.is_null() {
        return JS_E_NOT_DATAVIEW;
    }
    if !r.is_null() {
        *r = jsval_obj(jsdisp_addref(core::ptr::addr_of_mut!((*(*view).buffer).dispex)));
    }
    return S_OK;
}
unsafe extern "C" fn DataView_get_byteLength(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut view: *mut DataViewInstance = core::ptr::null_mut();
    view = dataview_this(vthis);
    if view.is_null() {
        return JS_E_NOT_DATAVIEW;
    }
    if !r.is_null() {
        *r = jsval_number((*view).size as f64);
    }
    return S_OK;
}
unsafe extern "C" fn DataView_get_byteOffset(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut view: *mut DataViewInstance = core::ptr::null_mut();
    view = dataview_this(vthis);
    if view.is_null() {
        return JS_E_NOT_DATAVIEW;
    }
    if !r.is_null() {
        *r = jsval_number((*view).offset as f64);
    }
    return S_OK;
}
unsafe extern "C" fn copy_type_data(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, type_size: core::ffi::c_uint, little_endian: BOOL) {
    let in_: *const BYTE = src as *const BYTE;
    let out: *mut BYTE = dst as *mut BYTE;
    let mut i: core::ffi::c_uint = 0;
    if little_endian != 0 {
        memcpy(out as *mut core::ffi::c_void, in_ as *const core::ffi::c_void, type_size as usize);
    } else {
        while i < type_size {
            *out.add(i as usize) = *in_.add((type_size - i - 1) as usize);
            i += 1;
        }
    }
}
unsafe extern "C" fn get_data(ctx: *mut script_ctx_t, vthis: jsval_t, argc: ::core::ffi::c_uint, argv: *mut jsval_t, type_size: ::core::ffi::c_uint, ret: *mut ::core::ffi::c_void) -> HRESULT {
    let mut little_endian: BOOL = (FALSE) as BOOL;
    let mut view: *mut DataViewInstance = core::ptr::null_mut::<DataViewInstance>();
    let mut hres: HRESULT = 0;
    let mut offset: DWORD = 0;
    let mut data: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut n: ::core::ffi::c_double = 0.0;
    view = dataview_this(vthis);
    if view.is_null() {
        return JS_E_NOT_DATAVIEW;
    }
    if argc == 0 || is_undefined(*argv.offset(0 as isize)) != 0 {
        return JS_E_DATAVIEW_NO_ARGUMENT;
    }
    hres = to_integer(ctx, *argv.offset(0 as isize), &raw mut n);
    if hres < 0 {
        return hres;
    }
    if n < 0.0 || n + type_size as ::core::ffi::c_double > (*view).size as ::core::ffi::c_double {
        return JS_E_DATAVIEW_INVALID_ACCESS;
    }
    offset = n as DWORD;
    data = (&raw mut (*(*view).buffer).buf as *mut BYTE)
        .offset((*view).offset.wrapping_add(offset) as isize) as *mut BYTE;
    if type_size == 1 as ::core::ffi::c_uint {
        *(ret as *mut BYTE) = *data.offset(0 as isize);
        return S_OK;
    }
    if argc > 1 as ::core::ffi::c_uint {
        hres = to_boolean(*argv.offset(1 as isize), &raw mut little_endian);
        if hres < 0 {
            return hres;
        }
    }
    copy_type_data(ret, data as *const ::core::ffi::c_void, type_size, little_endian);
    return S_OK;
}
unsafe extern "C" fn set_data(ctx: *mut script_ctx_t, vthis: jsval_t, argc: core::ffi::c_uint, argv: *mut jsval_t, type_size: core::ffi::c_uint, val: *const core::ffi::c_void) -> HRESULT {
    let mut little_endian: BOOL = FALSE as BOOL;
    let mut view: *mut DataViewInstance;
    let mut hres: HRESULT;
    let mut offset: DWORD;
    let mut data: *mut BYTE;
    let mut n: core::ffi::c_double = 0.0;

    view = dataview_this(vthis);
    if view.is_null() {
        return JS_E_NOT_DATAVIEW;
    }
    if is_undefined(*argv.offset(0 as isize)) != 0
        || is_undefined(*argv.offset(1 as isize)) != 0
    {
        return JS_E_DATAVIEW_NO_ARGUMENT;
    }

    hres = to_integer(ctx, *argv.offset(0 as isize), core::ptr::addr_of_mut!(n));
    if hres < 0 {
        return hres;
    }

    if n < 0.0 || n + type_size as core::ffi::c_double > (*view).size as core::ffi::c_double {
        return JS_E_DATAVIEW_INVALID_ACCESS;
    }

    offset = n as DWORD;
    data = (core::ptr::addr_of_mut!((*(*view).buffer).buf) as *mut BYTE)
        .offset((*view).offset.wrapping_add(offset) as isize) as *mut BYTE;

    if type_size == 1 as core::ffi::c_uint {
        *data.offset(0 as isize) = *(val as *const BYTE);
        return S_OK;
    }

    if argc > 2 as core::ffi::c_uint {
        hres = to_boolean(*argv.offset(2 as isize), core::ptr::addr_of_mut!(little_endian));
        if hres < 0 {
            return hres;
        }
    }

    copy_type_data(data as *mut core::ffi::c_void, val, type_size, little_endian);
    return S_OK;
}
unsafe extern "C" fn DataView_getFloat32(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut v: ::core::ffi::c_float = 0.;
    hres = get_data(
        ctx,
        vthis,
        argc,
        argv,
        ::core::mem::size_of::<::core::ffi::c_float>() as ::core::ffi::c_uint,
        &raw mut v as *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(v as ::core::ffi::c_double);
    }
    return S_OK;
}
unsafe extern "C" fn DataView_getFloat64(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT;
    let mut v: f64 = 0.0;

    hres = get_data(ctx, vthis, argc, argv, ::core::mem::size_of::<f64>() as ::core::ffi::c_uint, &raw mut v as *mut ::core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(v);
    }
    return S_OK;
}
unsafe extern "C" fn DataView_getInt8(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut v: INT8 = 0;
    hres = get_data(ctx, vthis, argc, argv, ::core::mem::size_of::<INT8>() as ::core::ffi::c_uint, &raw mut v as *mut ::core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(v as ::core::ffi::c_double);
    }
    return S_OK;
}
unsafe extern "C" fn DataView_getInt16(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT;
    let mut v: INT16 = 0;
    hres = get_data(ctx, vthis, argc, argv, ::core::mem::size_of::<INT16>() as ::core::ffi::c_uint, &raw mut v as *mut ::core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(v as ::core::ffi::c_double);
    }
    return S_OK;
}
unsafe extern "C" fn DataView_getInt32(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT;
    let mut v: INT32 = 0;

    hres = get_data(ctx, vthis, argc, argv, ::core::mem::size_of::<INT32>() as ::core::ffi::c_uint, core::ptr::addr_of_mut!(v) as *mut ::core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(v as ::core::ffi::c_double);
    }
    return S_OK;
}
unsafe extern "C" fn DataView_getUint8(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let hres: HRESULT;
    let mut v: UINT8 = 0;
    hres = get_data(ctx, vthis, argc, argv, ::core::mem::size_of::<UINT8>() as ::core::ffi::c_uint, &raw mut v as *mut ::core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(v as f64);
    }
    return S_OK;
}
unsafe extern "C" fn DataView_getUint16(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT;
    let mut v: UINT16 = 0;

    hres = get_data(ctx, vthis, argc, argv, ::core::mem::size_of::<UINT16>() as ::core::ffi::c_uint, &raw mut v as *mut ::core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(v as ::core::ffi::c_double);
    }
    return S_OK;
}
unsafe extern "C" fn DataView_getUint32(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT;
    let mut v: UINT32 = 0;

    hres = get_data(ctx, vthis, argc, argv, ::core::mem::size_of::<UINT32>() as ::core::ffi::c_uint, &raw mut v as *mut ::core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_number(v as ::core::ffi::c_double);
    }
    return S_OK;
}
unsafe extern "C" fn DataView_setFloat32(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut n: f64 = 0.0;
    let mut v: f32 = 0.0;
    if argc < 2 {
        return JS_E_DATAVIEW_NO_ARGUMENT;
    }
    hres = to_number(ctx, *argv.offset(1 as isize), &mut n as *mut f64);
    if hres < 0 {
        return hres;
    }
    v = n as f32;
    hres = set_data(
        ctx,
        vthis,
        argc,
        argv,
        core::mem::size_of::<f32>() as core::ffi::c_uint,
        &mut v as *mut f32 as *const core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn DataView_setFloat64(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT;
    let mut v: f64 = 0.0;

    if argc < 2 {
        return JS_E_DATAVIEW_NO_ARGUMENT;
    }
    hres = to_number(ctx, *argv.offset(1 as isize), core::ptr::addr_of_mut!(v));
    if hres < 0 {
        return hres;
    }

    hres = set_data(ctx, vthis, argc, argv, core::mem::size_of::<f64>() as core::ffi::c_uint, core::ptr::addr_of_mut!(v) as *const core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn DataView_setInt8(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT;
    let mut n: INT32 = 0;
    let mut v: INT8;

    if argc < 2 as core::ffi::c_uint {
        return JS_E_DATAVIEW_NO_ARGUMENT;
    }
    hres = to_int32(ctx, *argv.offset(1 as isize), &mut n);
    if hres < 0 {
        return hres;
    }
    v = n as INT8;

    hres = set_data(ctx, vthis, argc, argv, core::mem::size_of::<INT8>() as core::ffi::c_uint, &mut v as *mut INT8 as *const core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn DataView_setInt16(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT;
    let mut n: INT32 = 0;
    let mut v: INT16;

    if argc < 2 as core::ffi::c_uint {
        return JS_E_DATAVIEW_NO_ARGUMENT;
    }
    hres = to_int32(ctx, *argv.offset(1 as isize), &raw mut n);
    if hres < 0 {
        return hres;
    }
    v = n as INT16;

    hres = set_data(ctx, vthis, argc, argv, core::mem::size_of::<INT16>() as core::ffi::c_uint, &raw mut v as *const core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_undefined();
    }
    return S_OK;
}
unsafe extern "C" fn DataView_setInt32(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut v: INT32 = 0;
    if argc < 2 {
        return JS_E_DATAVIEW_NO_ARGUMENT;
    }
    hres = to_int32(ctx, *argv.offset(1 as isize), &raw mut v);
    if hres < 0 {
        return hres;
    }
    hres = set_data(
        ctx,
        vthis,
        argc,
        argv,
        core::mem::size_of::<INT32>() as core::ffi::c_uint,
        &raw mut v as *const core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        *r = jsval_undefined();
    }
    S_OK
}
unsafe extern "C" fn DataView_destructor(dispex: *mut jsdisp_t) {
    let view: *mut DataViewInstance = dataview_from_jsdisp(dispex);
    if !(*view).buffer.is_null() {
        jsdisp_release(core::ptr::addr_of_mut!((*(*view).buffer).dispex));
    }
}
unsafe extern "C" fn DataView_gc_traverse(gc_ctx: *mut gc_ctx, op: gc_traverse_op, dispex: *mut jsdisp_t) -> HRESULT {
    let view: *mut DataViewInstance = dataview_from_jsdisp(dispex);
    return gc_process_linked_obj(gc_ctx, op, dispex, core::ptr::addr_of_mut!((*(*view).buffer).dispex), core::ptr::addr_of_mut!((*view).buffer) as *mut *mut core::ffi::c_void);
}
unsafe extern "C" fn DataViewConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut arraybuf: *mut ArrayBufferInstance = core::ptr::null_mut();
    let mut view: *mut DataViewInstance = core::ptr::null_mut();
    let mut offset: DWORD = 0;
    let mut size: DWORD = 0;
    let mut hres: HRESULT = 0;

    match (flags as ::core::ffi::c_int) as u32 {
        DISPATCH_METHOD | DISPATCH_CONSTRUCT => {
            if argc == 0 || {
                arraybuf = arraybuf_this(*argv.offset(0 as isize));
                arraybuf.is_null()
            } {
                return JS_E_DATAVIEW_NO_ARGUMENT;
            }
            size = (*arraybuf).size;

            if argc > 1 {
                let mut offs: ::core::ffi::c_double = 0.0;
                let mut len: ::core::ffi::c_double = 0.0;
                let maxsize: ::core::ffi::c_double = size as ::core::ffi::c_double;
                hres = to_integer(ctx, *argv.offset(1 as isize), &raw mut offs);
                if hres < 0 {
                    return hres;
                }
                if offs < 0.0 || offs > maxsize {
                    return JS_E_DATAVIEW_INVALID_OFFSET;
                }
                offset = offs as DWORD;

                if argc > 2
                    && is_undefined(*argv.offset(2 as isize)) == 0
                {
                    hres = to_integer(ctx, *argv.offset(2 as isize), &raw mut len);
                    if hres < 0 {
                        return hres;
                    }
                    if len < 0.0 || offs + len > maxsize {
                        return JS_E_DATAVIEW_INVALID_OFFSET;
                    }
                    size = len as DWORD;
                } else {
                    size = size.wrapping_sub(offset);
                }
            }

            if r.is_null() {
                return S_OK;
            }

            view = calloc(
                (1 as size_t) as _,
                (::core::mem::size_of::<DataViewInstance>() as size_t) as _,
            ) as *mut DataViewInstance;
            if view.is_null() {
                return E_OUTOFMEMORY;
            }

            hres = init_dispex_from_constr(
                &raw mut (*view).dispex,
                ctx,
                &raw const DataViewInst_info,
                (*ctx).__bindgen_anon_1.__bindgen_anon_1.dataview_constr,
            );
            if hres < 0 {
                free(view as *mut ::core::ffi::c_void);
                return hres;
            }

            jsdisp_addref(&raw mut (*arraybuf).dispex);
            (*view).buffer = arraybuf;
            (*view).offset = offset;
            (*view).size = size;

            *r = jsval_obj(&raw mut (*view).dispex);
        }
        _ => {
            WINE_FIXME!("unimplemented flags: %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn init_arraybuf_constructors(ctx: *mut script_ctx_t) -> HRESULT {
    static mut DataView_getters: [C2RustUnnamed_19; 3] = [
        C2RustUnnamed_19 {
            name: RUSTCONV_WSTR_375CF6D9346C.as_ptr(),
            get: Some(DataView_get_buffer),
        },
        C2RustUnnamed_19 {
            name: RUSTCONV_WSTR_99C3DEBEEB83.as_ptr(),
            get: Some(DataView_get_byteLength),
        },
        C2RustUnnamed_19 {
            name: RUSTCONV_WSTR_B2BCBF392E43.as_ptr(),
            get: Some(DataView_get_byteOffset),
        },
    ];
    let mut arraybuf: *mut ArrayBufferInstance = core::ptr::null_mut::<ArrayBufferInstance>();
    let mut view: *mut DataViewInstance = core::ptr::null_mut::<DataViewInstance>();
    let mut desc: property_desc_t = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    let mut i: core::ffi::c_uint = 0;

    if (*ctx).version < SCRIPTLANGUAGEVERSION_ES5 {
        return S_OK;
    }

    arraybuf = calloc(
        1,
        (FIELD_OFFSET!(ArrayBufferInstance, buf[0])) as u32,
    ) as *mut ArrayBufferInstance;
    if arraybuf.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = init_dispex(
        &raw mut (*arraybuf).dispex,
        ctx,
        &raw const ArrayBuffer_info,
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype,
    );
    if hres < 0 {
        free(arraybuf as *mut core::ffi::c_void);
        return hres;
    }

    hres = create_builtin_constructor(
        ctx,
        Some(ArrayBufferConstr_value),
        RUSTCONV_WSTR_3D1747914845.as_ptr(),
        &raw const ArrayBufferConstr_info,
        (PROPF_CONSTR | 1) as DWORD,
        &raw mut (*arraybuf).dispex,
        &raw mut (*ctx).__bindgen_anon_1.__bindgen_anon_1.arraybuf_constr,
    );
    jsdisp_release(&raw mut (*arraybuf).dispex);
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_3D1747914845.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as DWORD,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.arraybuf_constr),
    );
    if hres < 0 {
        return hres;
    }

    view = calloc(
        1,
        (core::mem::size_of::<DataViewInstance>()) as _,
    ) as *mut DataViewInstance;
    if view.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = create_arraybuf(
        ctx,
        0,
        &raw mut (*view).buffer,
    );
    if hres < 0 {
        free(view as *mut core::ffi::c_void);
        return hres;
    }

    hres = init_dispex(
        &raw mut (*view).dispex,
        ctx,
        &raw const DataView_info,
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype,
    );
    if hres < 0 {
        jsdisp_release(&raw mut (*(*view).buffer).dispex);
        free(view as *mut core::ffi::c_void);
        return hres;
    }

    desc.flags = PROPF_CONFIGURABLE;
    desc.mask = PROPF_CONFIGURABLE | PROPF_ENUMERABLE;
    desc.explicit_getter = (TRUE as i32);
    desc.explicit_setter = (TRUE as i32);
    desc.explicit_value = (FALSE as i32);
    desc.setter = core::ptr::null_mut::<jsdisp_t>();

    i = 0;
    while i < ARRAY_SIZE!(DataView_getters) as core::ffi::c_uint {
        hres = create_builtin_function(
            ctx,
            DataView_getters[i as usize].get,
            core::ptr::null::<WCHAR>(),
            core::ptr::null::<builtin_info_t>(),
            PROPF_METHOD as DWORD,
            core::ptr::null_mut::<jsdisp_t>(),
            &raw mut desc.getter,
        );
        if hres >= 0 {
            hres = jsdisp_define_property(
                &raw mut (*view).dispex,
                DataView_getters[i as usize].name,
                &raw mut desc,
            );
            jsdisp_release(desc.getter);
        }
        if hres < 0 {
            jsdisp_release(&raw mut (*view).dispex);
            return hres;
        }
        i = i.wrapping_add(1);
    }

    hres = create_builtin_constructor(
        ctx,
        Some(DataViewConstr_value),
        RUSTCONV_WSTR_DC8CD344DBC5.as_ptr(),
        &raw const DataViewConstr_info,
        (PROPF_CONSTR | 1) as DWORD,
        &raw mut (*view).dispex,
        &raw mut (*ctx).__bindgen_anon_1.__bindgen_anon_1.dataview_constr,
    );
    jsdisp_release(&raw mut (*view).dispex);
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_DC8CD344DBC5.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as DWORD,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.dataview_constr),
    );

    return hres;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2024 Gabriel Ivăncescu for CodeWeavers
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
//
// #include <limits.h>
//
// #include "jscript.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// typedef struct {
//     jsdisp_t dispex;
//     DWORD size;
// /* FIXME: Inspect */
// #if defined(__REACTOS__) && defined(_MSC_VER)
//     DECLSPEC_ALIGN(8) BYTE buf[];
// #else
//     DECLSPEC_ALIGN(sizeof(double)) BYTE buf[];
// #endif
// } ArrayBufferInstance;
//
// typedef struct {
//     jsdisp_t dispex;
//
//     ArrayBufferInstance *buffer;
//     DWORD offset;
//     DWORD size;
// } DataViewInstance;
//
// static inline ArrayBufferInstance *arraybuf_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, ArrayBufferInstance, dispex);
// }
//
// static inline DataViewInstance *dataview_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, DataViewInstance, dispex);
// }
//
// static inline ArrayBufferInstance *arraybuf_this(jsval_t vthis)
// {
//     jsdisp_t *jsdisp = is_object_instance(vthis) ? to_jsdisp(get_object(vthis)) : NULL;
//     return (jsdisp && is_class(jsdisp, JSCLASS_ARRAYBUFFER)) ? arraybuf_from_jsdisp(jsdisp) : NULL;
// }
//
// static HRESULT create_arraybuf(script_ctx_t*,DWORD,ArrayBufferInstance**);
//
// static HRESULT ArrayBuffer_get_byteLength(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     TRACE("%p\n", jsthis);
//
//     *r = jsval_number(arraybuf_from_jsdisp(jsthis)->size);
//     return S_OK;
// }
//
// static HRESULT ArrayBuffer_slice(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     ArrayBufferInstance *arraybuf, *ret;
//     DWORD begin = 0, end, size;
//     HRESULT hres;
//     double n;
//
//     TRACE("\n");
//
//     if(!(arraybuf = arraybuf_this(vthis)))
//         return JS_E_ARRAYBUFFER_EXPECTED;
//     end = arraybuf->size;
//     if(!r)
//         return S_OK;
//
//     if(argc) {
//         hres = to_integer(ctx, argv[0], &n);
//         if(FAILED(hres))
//             return hres;
//         if(n < 0.0)
//             n += arraybuf->size;
//         if(n >= 0.0 && n < arraybuf->size) {
//             begin = n;
//             if(argc > 1 && !is_undefined(argv[1])) {
//                 hres = to_integer(ctx, argv[1], &n);
//                 if(FAILED(hres))
//                     return hres;
//                 if(n < 0.0)
//                     n += arraybuf->size;
//                 if(n >= 0.0) {
//                     end = n < arraybuf->size ? n : arraybuf->size;
//                     end = end < begin ? begin : end;
//                 }else
//                     end = begin;
//             }
//         }else
//             end = 0;
//     }
//
//     size = end - begin;
//     hres = create_arraybuf(ctx, size, &ret);
//     if(FAILED(hres))
//         return hres;
//     memcpy(ret->buf, arraybuf->buf + begin, size);
//
//     *r = jsval_obj(&ret->dispex);
//     return S_OK;
// }
//
// static const builtin_prop_t ArrayBuffer_props[] = {
//     {L"byteLength",            NULL, 0,                    ArrayBuffer_get_byteLength},
//     {L"slice",                 ArrayBuffer_slice,          PROPF_METHOD|2},
// };
//
// static const builtin_info_t ArrayBuffer_info = {
//     .class     = JSCLASS_ARRAYBUFFER,
//     .props_cnt = ARRAY_SIZE(ArrayBuffer_props),
//     .props     = ArrayBuffer_props,
// };
//
// static const builtin_prop_t ArrayBufferInst_props[] = {
//     {L"byteLength",            NULL, 0,                    ArrayBuffer_get_byteLength},
// };
//
// static const builtin_info_t ArrayBufferInst_info = {
//     .class     = JSCLASS_ARRAYBUFFER,
//     .props_cnt = ARRAY_SIZE(ArrayBufferInst_props),
//     .props     = ArrayBufferInst_props,
// };
//
// static HRESULT create_arraybuf(script_ctx_t *ctx, DWORD size, ArrayBufferInstance **ret)
// {
//     ArrayBufferInstance *arraybuf;
//     HRESULT hres;
//
//     if(!(arraybuf = calloc(1, FIELD_OFFSET(ArrayBufferInstance, buf[size]))))
//         return E_OUTOFMEMORY;
//
//     hres = init_dispex_from_constr(&arraybuf->dispex, ctx, &ArrayBufferInst_info, ctx->arraybuf_constr);
//     if(FAILED(hres)) {
//         free(arraybuf);
//         return hres;
//     }
//     arraybuf->size = size;
//
//     *ret = arraybuf;
//     return S_OK;
// }
//
// static HRESULT ArrayBufferConstr_isView(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FIXME("not implemented\n");
//
//     return E_NOTIMPL;
// }
//
// static HRESULT ArrayBufferConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     ArrayBufferInstance *arraybuf;
//     DWORD size = 0;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     switch(flags) {
//     case DISPATCH_METHOD:
//     case DISPATCH_CONSTRUCT: {
//         if(argc) {
//             double n;
//             hres = to_integer(ctx, argv[0], &n);
//             if(FAILED(hres))
//                 return hres;
//             if(n < 0.0)
//                 return JS_E_INVALID_LENGTH;
//             if(n > (UINT_MAX - FIELD_OFFSET(ArrayBufferInstance, buf[0])))
//                 return E_OUTOFMEMORY;
//             size = n;
//         }
//
//         if(r) {
//             hres = create_arraybuf(ctx, size, &arraybuf);
//             if(FAILED(hres))
//                 return hres;
//             *r = jsval_obj(&arraybuf->dispex);
//         }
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
// static const builtin_prop_t ArrayBufferConstr_props[] = {
//     {L"isView",                ArrayBufferConstr_isView,   PROPF_METHOD|1},
// };
//
// static const builtin_info_t ArrayBufferConstr_info = {
//     .class     = JSCLASS_FUNCTION,
//     .call      = Function_value,
//     .props_cnt = ARRAY_SIZE(ArrayBufferConstr_props),
//     .props     = ArrayBufferConstr_props,
// };
//
// static inline DataViewInstance *dataview_this(jsval_t vthis)
// {
//     jsdisp_t *jsdisp = is_object_instance(vthis) ? to_jsdisp(get_object(vthis)) : NULL;
//     return (jsdisp && is_class(jsdisp, JSCLASS_DATAVIEW)) ? dataview_from_jsdisp(jsdisp) : NULL;
// }
//
// static HRESULT DataView_get_buffer(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     DataViewInstance *view;
//
//     TRACE("\n");
//
//     if(!(view = dataview_this(vthis)))
//         return JS_E_NOT_DATAVIEW;
//     if(r) *r = jsval_obj(jsdisp_addref(&view->buffer->dispex));
//     return S_OK;
// }
//
// static HRESULT DataView_get_byteLength(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     DataViewInstance *view;
//
//     TRACE("\n");
//
//     if(!(view = dataview_this(vthis)))
//         return JS_E_NOT_DATAVIEW;
//     if(r) *r = jsval_number(view->size);
//     return S_OK;
// }
//
// static HRESULT DataView_get_byteOffset(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     DataViewInstance *view;
//
//     TRACE("\n");
//
//     if(!(view = dataview_this(vthis)))
//         return JS_E_NOT_DATAVIEW;
//     if(r) *r = jsval_number(view->offset);
//     return S_OK;
// }
//
// static inline void copy_type_data(void *dst, const void *src, unsigned type_size, BOOL little_endian)
// {
//     const BYTE *in = src;
//     BYTE *out = dst;
//     unsigned i;
//
//     if(little_endian)
//         memcpy(out, in, type_size);
//     else
//         for(i = 0; i < type_size; i++)
//             out[i] = in[type_size - i - 1];
// }
//
// static HRESULT get_data(script_ctx_t *ctx, jsval_t vthis, unsigned argc, jsval_t *argv, unsigned type_size, void *ret)
// {
//     BOOL little_endian = FALSE;
//     DataViewInstance *view;
//     HRESULT hres;
//     DWORD offset;
//     BYTE *data;
//     double n;
//
//     if(!(view = dataview_this(vthis)))
//         return JS_E_NOT_DATAVIEW;
//     if(!argc || is_undefined(argv[0]))
//         return JS_E_DATAVIEW_NO_ARGUMENT;
//
//     hres = to_integer(ctx, argv[0], &n);
//     if(FAILED(hres))
//         return hres;
//
//     if(n < 0.0 || n + type_size > view->size)
//         return JS_E_DATAVIEW_INVALID_ACCESS;
//
//     offset = n;
//     data = &view->buffer->buf[view->offset + offset];
//
//     if(type_size == 1) {
//         *(BYTE*)ret = data[0];
//         return S_OK;
//     }
//
//     if(argc > 1) {
//         hres = to_boolean(argv[1], &little_endian);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     copy_type_data(ret, data, type_size, little_endian);
//     return S_OK;
// }
//
// static HRESULT set_data(script_ctx_t *ctx, jsval_t vthis, unsigned argc, jsval_t *argv, unsigned type_size, const void *val)
// {
//     BOOL little_endian = FALSE;
//     DataViewInstance *view;
//     HRESULT hres;
//     DWORD offset;
//     BYTE *data;
//     double n;
//
//     if(!(view = dataview_this(vthis)))
//         return JS_E_NOT_DATAVIEW;
//     if(is_undefined(argv[0]) || is_undefined(argv[1]))
//         return JS_E_DATAVIEW_NO_ARGUMENT;
//
//     hres = to_integer(ctx, argv[0], &n);
//     if(FAILED(hres))
//         return hres;
//
//     if(n < 0.0 || n + type_size > view->size)
//         return JS_E_DATAVIEW_INVALID_ACCESS;
//
//     offset = n;
//     data = &view->buffer->buf[view->offset + offset];
//
//     if(type_size == 1) {
//         data[0] = *(const BYTE*)val;
//         return S_OK;
//     }
//
//     if(argc > 2) {
//         hres = to_boolean(argv[2], &little_endian);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     copy_type_data(data, val, type_size, little_endian);
//     return S_OK;
// }
//
// static HRESULT DataView_getFloat32(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     float v;
//
//     TRACE("\n");
//
//     hres = get_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_number(v);
//     return S_OK;
// }
//
// static HRESULT DataView_getFloat64(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     double v;
//
//     TRACE("\n");
//
//     hres = get_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_number(v);
//     return S_OK;
// }
//
// static HRESULT DataView_getInt8(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     INT8 v;
//
//     TRACE("\n");
//
//     hres = get_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_number(v);
//     return S_OK;
// }
//
// static HRESULT DataView_getInt16(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     INT16 v;
//
//     TRACE("\n");
//
//     hres = get_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_number(v);
//     return S_OK;
// }
//
// static HRESULT DataView_getInt32(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     INT32 v;
//
//     TRACE("\n");
//
//     hres = get_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_number(v);
//     return S_OK;
// }
//
// static HRESULT DataView_getUint8(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     UINT8 v;
//
//     TRACE("\n");
//
//     hres = get_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_number(v);
//     return S_OK;
// }
//
// static HRESULT DataView_getUint16(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     UINT16 v;
//
//     TRACE("\n");
//
//     hres = get_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_number(v);
//     return S_OK;
// }
//
// static HRESULT DataView_getUint32(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     UINT32 v;
//
//     TRACE("\n");
//
//     hres = get_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_number(v);
//     return S_OK;
// }
//
// static HRESULT DataView_setFloat32(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     double n;
//     float v;
//
//     TRACE("\n");
//
//     if(argc < 2)
//         return JS_E_DATAVIEW_NO_ARGUMENT;
//     hres = to_number(ctx, argv[1], &n);
//     if(FAILED(hres))
//         return hres;
//     v = n;  /* FIXME: don't assume rounding mode is round-to-nearest ties-to-even */
//
//     hres = set_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT DataView_setFloat64(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     double v;
//
//     TRACE("\n");
//
//     if(argc < 2)
//         return JS_E_DATAVIEW_NO_ARGUMENT;
//     hres = to_number(ctx, argv[1], &v);
//     if(FAILED(hres))
//         return hres;
//
//     hres = set_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT DataView_setInt8(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     INT32 n;
//     INT8 v;
//
//     TRACE("\n");
//
//     if(argc < 2)
//         return JS_E_DATAVIEW_NO_ARGUMENT;
//     hres = to_int32(ctx, argv[1], &n);
//     if(FAILED(hres))
//         return hres;
//     v = n;
//
//     hres = set_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT DataView_setInt16(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     INT32 n;
//     INT16 v;
//
//     TRACE("\n");
//
//     if(argc < 2)
//         return JS_E_DATAVIEW_NO_ARGUMENT;
//     hres = to_int32(ctx, argv[1], &n);
//     if(FAILED(hres))
//         return hres;
//     v = n;
//
//     hres = set_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static HRESULT DataView_setInt32(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     HRESULT hres;
//     INT32 v;
//
//     TRACE("\n");
//
//     if(argc < 2)
//         return JS_E_DATAVIEW_NO_ARGUMENT;
//     hres = to_int32(ctx, argv[1], &v);
//     if(FAILED(hres))
//         return hres;
//
//     hres = set_data(ctx, vthis, argc, argv, sizeof(v), &v);
//     if(FAILED(hres))
//         return hres;
//     if(r) *r = jsval_undefined();
//     return S_OK;
// }
//
// static const builtin_prop_t DataView_props[] = {
//     {L"getFloat32",            DataView_getFloat32,        PROPF_METHOD|1},
//     {L"getFloat64",            DataView_getFloat64,        PROPF_METHOD|1},
//     {L"getInt16",              DataView_getInt16,          PROPF_METHOD|1},
//     {L"getInt32",              DataView_getInt32,          PROPF_METHOD|1},
//     {L"getInt8",               DataView_getInt8,           PROPF_METHOD|1},
//     {L"getUint16",             DataView_getUint16,         PROPF_METHOD|1},
//     {L"getUint32",             DataView_getUint32,         PROPF_METHOD|1},
//     {L"getUint8",              DataView_getUint8,          PROPF_METHOD|1},
//     {L"setFloat32",            DataView_setFloat32,        PROPF_METHOD|1},
//     {L"setFloat64",            DataView_setFloat64,        PROPF_METHOD|1},
//     {L"setInt16",              DataView_setInt16,          PROPF_METHOD|1},
//     {L"setInt32",              DataView_setInt32,          PROPF_METHOD|1},
//     {L"setInt8",               DataView_setInt8,           PROPF_METHOD|1},
//     {L"setUint16",             DataView_setInt16,          PROPF_METHOD|1},
//     {L"setUint32",             DataView_setInt32,          PROPF_METHOD|1},
//     {L"setUint8",              DataView_setInt8,           PROPF_METHOD|1},
// };
//
// static void DataView_destructor(jsdisp_t *dispex)
// {
//     DataViewInstance *view = dataview_from_jsdisp(dispex);
//     if(view->buffer)
//         jsdisp_release(&view->buffer->dispex);
// }
//
// static HRESULT DataView_gc_traverse(struct gc_ctx *gc_ctx, enum gc_traverse_op op, jsdisp_t *dispex)
// {
//     DataViewInstance *view = dataview_from_jsdisp(dispex);
//     return gc_process_linked_obj(gc_ctx, op, dispex, &view->buffer->dispex, (void**)&view->buffer);
// }
//
// static const builtin_info_t DataView_info = {
//     .class       = JSCLASS_DATAVIEW,
//     .props_cnt   = ARRAY_SIZE(DataView_props),
//     .props       = DataView_props,
//     .destructor  = DataView_destructor,
//     .gc_traverse = DataView_gc_traverse
// };
//
// static const builtin_info_t DataViewInst_info = {
//     .class       = JSCLASS_DATAVIEW,
//     .destructor  = DataView_destructor,
//     .gc_traverse = DataView_gc_traverse
// };
//
// static HRESULT DataViewConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     ArrayBufferInstance *arraybuf;
//     DataViewInstance *view;
//     DWORD offset = 0, size;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     switch(flags) {
//     case DISPATCH_METHOD:
//     case DISPATCH_CONSTRUCT: {
//         if(!argc || !(arraybuf = arraybuf_this(argv[0])))
//             return JS_E_DATAVIEW_NO_ARGUMENT;
//         size = arraybuf->size;
//
//         if(argc > 1) {
//             double offs, len, maxsize = size;
//             hres = to_integer(ctx, argv[1], &offs);
//             if(FAILED(hres))
//                 return hres;
//             if(offs < 0.0 || offs > maxsize)
//                 return JS_E_DATAVIEW_INVALID_OFFSET;
//             offset = offs;
//
//             if(argc > 2 && !is_undefined(argv[2])) {
//                 hres = to_integer(ctx, argv[2], &len);
//                 if(FAILED(hres))
//                     return hres;
//                 if(len < 0.0 || offs+len > maxsize)
//                     return JS_E_DATAVIEW_INVALID_OFFSET;
//                 size = len;
//             }else
//                 size -= offset;
//         }
//
//         if(!r)
//             return S_OK;
//
//         if(!(view = calloc(1, sizeof(DataViewInstance))))
//             return E_OUTOFMEMORY;
//
//         hres = init_dispex_from_constr(&view->dispex, ctx, &DataViewInst_info, ctx->dataview_constr);
//         if(FAILED(hres)) {
//             free(view);
//             return hres;
//         }
//
//         jsdisp_addref(&arraybuf->dispex);
//         view->buffer = arraybuf;
//         view->offset = offset;
//         view->size = size;
//
//         *r = jsval_obj(&view->dispex);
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
// static const builtin_info_t DataViewConstr_info = {
//     .class = JSCLASS_FUNCTION,
//     .call  = Function_value,
// };
//
// HRESULT init_arraybuf_constructors(script_ctx_t *ctx)
// {
//     static const struct {
//         const WCHAR *name;
//         builtin_invoke_t get;
//     } DataView_getters[] = {
//         { L"buffer",        DataView_get_buffer },
//         { L"byteLength",    DataView_get_byteLength },
//         { L"byteOffset",    DataView_get_byteOffset },
//     };
//     ArrayBufferInstance *arraybuf;
//     DataViewInstance *view;
//     property_desc_t desc;
//     HRESULT hres;
//     unsigned i;
//
//     if(ctx->version < SCRIPTLANGUAGEVERSION_ES5)
//         return S_OK;
//
//     if(!(arraybuf = calloc(1, FIELD_OFFSET(ArrayBufferInstance, buf[0]))))
//         return E_OUTOFMEMORY;
//
//     hres = init_dispex(&arraybuf->dispex, ctx, &ArrayBuffer_info, ctx->object_prototype);
//     if(FAILED(hres)) {
//         free(arraybuf);
//         return hres;
//     }
//
//     hres = create_builtin_constructor(ctx, ArrayBufferConstr_value, L"ArrayBuffer", &ArrayBufferConstr_info,
//                                       PROPF_CONSTR|1, &arraybuf->dispex, &ctx->arraybuf_constr);
//     jsdisp_release(&arraybuf->dispex);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"ArrayBuffer", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->arraybuf_constr));
//     if(FAILED(hres))
//         return hres;
//
//     if(!(view = calloc(1, sizeof(DataViewInstance))))
//         return E_OUTOFMEMORY;
//
//     hres = create_arraybuf(ctx, 0, &view->buffer);
//     if(FAILED(hres)) {
//         free(view);
//         return hres;
//     }
//
//     hres = init_dispex(&view->dispex, ctx, &DataView_info, ctx->object_prototype);
//     if(FAILED(hres)) {
//         jsdisp_release(&view->buffer->dispex);
//         free(view);
//         return hres;
//     }
//
//     desc.flags = PROPF_CONFIGURABLE;
//     desc.mask  = PROPF_CONFIGURABLE | PROPF_ENUMERABLE;
//     desc.explicit_getter = desc.explicit_setter = TRUE;
//     desc.explicit_value = FALSE;
//     desc.setter = NULL;
//
//     /* FIXME: If we find we need builtin accessors in other places, we should consider a more generic solution */
//     for(i = 0; i < ARRAY_SIZE(DataView_getters); i++) {
//         hres = create_builtin_function(ctx, DataView_getters[i].get, NULL, NULL, PROPF_METHOD, NULL, &desc.getter);
//         if(SUCCEEDED(hres)) {
//             hres = jsdisp_define_property(&view->dispex, DataView_getters[i].name, &desc);
//             jsdisp_release(desc.getter);
//         }
//         if(FAILED(hres)) {
//             jsdisp_release(&view->dispex);
//             return hres;
//         }
//     }
//
//     hres = create_builtin_constructor(ctx, DataViewConstr_value, L"DataView", &DataViewConstr_info,
//                                       PROPF_CONSTR|1, &view->dispex, &ctx->dataview_constr);
//     jsdisp_release(&view->dispex);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"DataView", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->dataview_constr));
//
//     return hres;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
