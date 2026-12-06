// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::object::Object_get_proto_;
use crate::jscript::object::Object_set_proto_;
use crate::jscript::compile::compile_script;
use crate::jscript::activex::create_activex_constr;
use crate::jscript::array::create_array_constr;
use crate::jscript::bool::create_bool_constr;
use crate::jscript::date::create_date_constr;
use crate::jscript::enumerator::create_enumerator_constr;
use crate::jscript::json::create_json;
use crate::jscript::math::create_math;
use crate::jscript::number::create_number_constr;
use crate::jscript::object::create_object_constr;
use crate::jscript::object::create_object_prototype;
use crate::jscript::jsregexp::create_regexp_constr;
use crate::jscript::string::create_string_constr;
use crate::jscript::vbarray::create_vbarray_constr;
use crate::jscript::engine::exec_source;
use crate::jscript::arraybuf::init_arraybuf_constructors;
use crate::jscript::error::init_error_constr;
use crate::jscript::function::init_function_constr;
use crate::jscript::set::init_set_constructor;
use crate::jscript::compile::release_bytecode;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_03E29246A957: [u16; 9] = [0x0055u16, 0x0052, 0x0049, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_0ECF85F15477: [u16; 9] = [0x0049u16, 0x006E, 0x0066, 0x0069, 0x006E, 0x0069, 0x0074, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_184DD41BF05B: [u16; 10] = [0x0054u16, 0x0079, 0x0070, 0x0065, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_19B09F673A79: [u16; 4] = [0x004Eu16, 0x0061, 0x004E, 0x0000];
pub static RUSTCONV_WSTR_1F4D35AC271A: [u16; 11] = [
    0x0052u16, 0x0061, 0x006E, 0x0067, 0x0065, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_25A9CEC47406: [u16; 5] = [0x004Au16, 0x0053, 0x004F, 0x004E, 0x0000];
pub static RUSTCONV_WSTR_2EC0561DCE5B: [u16; 7] = [0x004Eu16, 0x0075, 0x006D, 0x0062, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_49A34BB080EB: [u16; 5] = [0x0044u16, 0x0061, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_6AB5F3323B99: [u16; 15] = [
    0x0052u16, 0x0065, 0x0066, 0x0065, 0x0072, 0x0065, 0x006E, 0x0063, 0x0065, 0x0045,
    0x0072, 0x0072, 0x006F, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_6C49BEACD7CB: [u16; 6] = [0x0045u16, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_7501AC020E9E: [u16; 10] = [0x0045u16, 0x0076, 0x0061, 0x006C, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_8D7342BAD429: [u16; 8] = [0x0042u16, 0x006F, 0x006F, 0x006C, 0x0065, 0x0061, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_8DBABC31EFBF: [u16; 8] = [0x004Au16, 0x0053, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_9035AA70D939: [u16; 12] = [
    0x0052u16, 0x0065, 0x0067, 0x0045, 0x0078, 0x0070, 0x0045, 0x0072, 0x0072, 0x006F,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_973E795ED753: [u16; 6] = [0x0041u16, 0x0072, 0x0072, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_9FF502938D7D: [u16; 7] = [0x0053u16, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_BC6EF60A9D6F: [u16; 5] = [0x004Du16, 0x0061, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_C3697B61BD76: [u16; 8] = [0x0056u16, 0x0042, 0x0041, 0x0072, 0x0072, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_D4AE8D285ED9: [u16; 9] = [0x0046u16, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_D7F7B1C3D883: [u16; 10] = [0x0075u16, 0x006E, 0x0064, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_E75407672A08: [u16; 7] = [0x004Fu16, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_E8FFE4A3F5B6: [u16; 12] = [
    0x0053u16, 0x0079, 0x006E, 0x0074, 0x0061, 0x0078, 0x0045, 0x0072, 0x0072, 0x006F,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_EB9C5A9FBA04: [u16; 14] = [
    0x0041u16, 0x0063, 0x0074, 0x0069, 0x0076, 0x0065, 0x0058, 0x004F, 0x0062, 0x006A,
    0x0065, 0x0063, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_F3B1D6E1FA32: [u16; 7] = [0x0052u16, 0x0065, 0x0067, 0x0045, 0x0078, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_F64D80F1FF75: [u16; 11] = [
    0x0045u16, 0x006E, 0x0075, 0x006D, 0x0065, 0x0072, 0x0061, 0x0074, 0x006F, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_F6E37C738E60: [u16; 10] = [0x005Fu16, 0x005F, 0x0070, 0x0072, 0x006F, 0x0074, 0x006F, 0x005F, 0x005F, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_0CA41BCDA2C9: [u16; 9] = [0x0069u16, 0x0073, 0x0046, 0x0069, 0x006E, 0x0069, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_193CE087A66F: [u16; 5] = [0x0065u16, 0x0076, 0x0061, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_19F79A6B8AFE: [u16; 10] = [0x0064u16, 0x0065, 0x0063, 0x006F, 0x0064, 0x0065, 0x0055, 0x0052, 0x0049, 0x0000];
pub static RUSTCONV_C2R_WSTR_24448DE35799: [u16; 6] = [0x0069u16, 0x0073, 0x004E, 0x0061, 0x004E, 0x0000];
pub static RUSTCONV_C2R_WSTR_2E1ECBE1F0A8: [u16; 10] = [0x0065u16, 0x006E, 0x0063, 0x006F, 0x0064, 0x0065, 0x0055, 0x0052, 0x0049, 0x0000];
pub static RUSTCONV_C2R_WSTR_55F78FF85358: [u16; 7] = [0x0065u16, 0x0073, 0x0063, 0x0061, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_68D68166BDFF: [u16; 10] = [0x0047u16, 0x0065, 0x0074, 0x004F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_749432FF8100: [u16; 19] = [
    0x0065u16, 0x006E, 0x0063, 0x006F, 0x0064, 0x0065, 0x0055, 0x0052, 0x0049, 0x0043,
    0x006F, 0x006D, 0x0070, 0x006F, 0x006E, 0x0065, 0x006E, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_77390723A17C: [u16; 15] = [
    0x0043u16, 0x006F, 0x006C, 0x006C, 0x0065, 0x0063, 0x0074, 0x0047, 0x0061, 0x0072,
    0x0062, 0x0061, 0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_8293E2F0B375: [u16; 13] = [
    0x0053u16, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0045, 0x006E, 0x0067, 0x0069,
    0x006E, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A88334CB4DA1: [u16; 25] = [
    0x0053u16, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0045, 0x006E, 0x0067, 0x0069,
    0x006E, 0x0065, 0x004D, 0x0061, 0x006A, 0x006F, 0x0072, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E9A3A5BB4F06: [u16; 11] = [
    0x0070u16, 0x0061, 0x0072, 0x0073, 0x0065, 0x0046, 0x006C, 0x006F, 0x0061, 0x0074,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_EE142F110FDC: [u16; 25] = [
    0x0053u16, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0045, 0x006E, 0x0067, 0x0069,
    0x006E, 0x0065, 0x0042, 0x0075, 0x0069, 0x006C, 0x0064, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F39C283186A4: [u16; 9] = [0x0070u16, 0x0061, 0x0072, 0x0073, 0x0065, 0x0049, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_F4D3D63B1AE6: [u16; 9] = [0x0075u16, 0x006E, 0x0065, 0x0073, 0x0063, 0x0061, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_F503B34962A1: [u16; 19] = [
    0x0064u16, 0x0065, 0x0063, 0x006F, 0x0064, 0x0065, 0x0055, 0x0052, 0x0049, 0x0043,
    0x006F, 0x006D, 0x0070, 0x006F, 0x006E, 0x0065, 0x006E, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_FC4F56778BDF: [u16; 25] = [
    0x0053u16, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0045, 0x006E, 0x0067, 0x0069,
    0x006E, 0x0065, 0x004D, 0x0069, 0x006E, 0x006F, 0x0072, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];

static mut uri_char_table: [::core::ffi::c_int; 128] = [
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
];

static mut JSGlobal_props: [builtin_prop_t; 17] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_77390723A17C.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_CollectGarbage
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
            name: RUSTCONV_C2R_WSTR_68D68166BDFF.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_GetObject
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
            name: RUSTCONV_C2R_WSTR_8293E2F0B375.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_ScriptEngine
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
            name: RUSTCONV_C2R_WSTR_EE142F110FDC.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_ScriptEngineBuildVersion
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
            name: RUSTCONV_C2R_WSTR_A88334CB4DA1.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_ScriptEngineMajorVersion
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
            name: RUSTCONV_C2R_WSTR_FC4F56778BDF.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_ScriptEngineMinorVersion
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
            name: RUSTCONV_C2R_WSTR_19F79A6B8AFE.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_decodeURI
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
            name: RUSTCONV_C2R_WSTR_F503B34962A1.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_decodeURIComponent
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
            name: RUSTCONV_C2R_WSTR_2E1ECBE1F0A8.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_encodeURI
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
            name: RUSTCONV_C2R_WSTR_749432FF8100.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_encodeURIComponent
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
            name: RUSTCONV_C2R_WSTR_55F78FF85358.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_escape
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
            name: RUSTCONV_C2R_WSTR_193CE087A66F.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_eval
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
            name: RUSTCONV_C2R_WSTR_0CA41BCDA2C9.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_isFinite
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
            name: RUSTCONV_C2R_WSTR_24448DE35799.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_isNaN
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
            name: RUSTCONV_C2R_WSTR_E9A3A5BB4F06.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_parseFloat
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
            name: RUSTCONV_C2R_WSTR_F39C283186A4.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_parseInt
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
            name: RUSTCONV_C2R_WSTR_F4D3D63B1AE6.as_ptr() as *const WCHAR,
            invoke: Some(
                JSGlobal_unescape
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

static mut JSGlobal_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_GLOBAL,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 17]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const JSGlobal_props as *const builtin_prop_t,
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
unsafe extern "C" fn is_uri_reserved(c: WCHAR) -> BOOL {
    (c < 128 && uri_char_table[c as usize] == 1) as BOOL
}
unsafe extern "C" fn is_uri_unescaped(c: WCHAR) -> BOOL {
    (c < 128 && uri_char_table[c as usize] == 2) as BOOL
}
unsafe extern "C" fn is_ecma_nonblank(c: WCHAR) -> BOOL {
    ((c >= 'A' as WCHAR && c <= 'Z' as WCHAR) || (c >= 'a' as WCHAR && c <= 'z' as WCHAR) || (c >= '0' as WCHAR && c <= '9' as WCHAR) ||
        c == '@' as WCHAR || c == '*' as WCHAR || c == '_' as WCHAR || c == '+' as WCHAR || c == '-' as WCHAR || c == '.' as WCHAR || c == '/' as WCHAR) as BOOL
}
unsafe extern "C" fn int_to_char(i: core::ffi::c_int) -> WCHAR {
    if i < 10 {
        return ('0' as core::ffi::c_int + i) as WCHAR;
    }
    return ('A' as core::ffi::c_int + i - 10) as WCHAR;
}
unsafe extern "C" fn JSGlobal_escape(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut ret_str: *mut jsstr_t;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut ptr: *const WCHAR;
    let mut buf: *const WCHAR = core::ptr::null();
    let mut len: DWORD = 0;
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_string(jsstr_undefined());
        }
        return S_OK;
    }

    hres = to_flat_string(ctx, *argv.offset(0 as isize), &raw mut str, &raw mut buf);
    if hres < 0 {
        return hres;
    }

    ptr = buf;
    while *ptr != 0 {
        if (*ptr as core::ffi::c_int) > 0xff {
            len = len.wrapping_add(6);
        } else if is_ecma_nonblank(*ptr) != 0 {
            len = len.wrapping_add(1);
        } else {
            len = len.wrapping_add(3);
        }
        ptr = ptr.offset(1);
    }

    ret_str = jsstr_alloc_buf(len as core::ffi::c_uint, &raw mut ret);
    if ret_str.is_null() {
        jsstr_release(str);
        return E_OUTOFMEMORY;
    }

    len = 0;
    ptr = buf;
    while *ptr != 0 {
        if (*ptr as core::ffi::c_int) > 0xff {
            *ret.add(len as usize) = '%' as WCHAR;
            len = len.wrapping_add(1);
            *ret.add(len as usize) = 'u' as WCHAR;
            len = len.wrapping_add(1);
            *ret.add(len as usize) = int_to_char((*ptr as core::ffi::c_int) >> 12);
            len = len.wrapping_add(1);
            *ret.add(len as usize) = int_to_char(((*ptr as core::ffi::c_int) >> 8) & 0xf);
            len = len.wrapping_add(1);
            *ret.add(len as usize) = int_to_char(((*ptr as core::ffi::c_int) >> 4) & 0xf);
            len = len.wrapping_add(1);
            *ret.add(len as usize) = int_to_char((*ptr as core::ffi::c_int) & 0xf);
            len = len.wrapping_add(1);
        } else if is_ecma_nonblank(*ptr) != 0 {
            *ret.add(len as usize) = *ptr;
            len = len.wrapping_add(1);
        } else {
            *ret.add(len as usize) = '%' as WCHAR;
            len = len.wrapping_add(1);
            *ret.add(len as usize) = int_to_char((*ptr as core::ffi::c_int) >> 4);
            len = len.wrapping_add(1);
            *ret.add(len as usize) = int_to_char((*ptr as core::ffi::c_int) & 0xf);
            len = len.wrapping_add(1);
        }
        ptr = ptr.offset(1);
    }

    jsstr_release(str);

    if !r.is_null() {
        *r = jsval_string(ret_str);
    } else {
        jsstr_release(ret_str);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn builtin_eval(ctx: *mut script_ctx_t, frame: *mut call_frame_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut exec_flags: DWORD = EXEC_EVAL;
    let mut code: *mut bytecode_t = core::ptr::null_mut();
    let mut src: *const WCHAR = core::ptr::null();
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_undefined();
        }
        return S_OK;
    }

    if is_string(*argv.offset(0 as isize)) == 0 {
        if !r.is_null() {
            return jsval_copy(*argv.offset(0 as isize), r);
        }
        return S_OK;
    }

    src = jsstr_flatten(get_string(*argv.offset(0 as isize)));
    if src.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = compile_script(
        ctx,
        src,
        0,
        0,
        core::ptr::null(),
        core::ptr::null(),
        (TRUE) as BOOL,
        (FALSE) as BOOL,
        if !frame.is_null() {
            (*(*frame).bytecode).named_item
        } else {
            core::ptr::null_mut()
        },
        &mut code,
    );
    if hres < 0 {
        WARN!(
            "parse (%s) failed: %08lx\n",
            debugstr_jsval(*argv.offset(0 as isize)),
            hres,
        );
        return hres;
    }

    if frame.is_null() || ((*frame).flags & EXEC_GLOBAL) != 0 {
        exec_flags |= EXEC_GLOBAL;
    }
    if (flags as ::core::ffi::c_int & (DISPATCH_JSCRIPT_CALLEREXECSSOURCE as i32)) != 0 {
        exec_flags |= EXEC_RETURN_TO_INTERP;
    }

    hres = exec_source(
        ctx,
        exec_flags,
        code,
        core::ptr::addr_of_mut!((*code).global_code),
        if !frame.is_null() {
            (*frame).scope
        } else {
            core::ptr::null_mut()
        },
        if !frame.is_null() {
            (*frame).this_obj
        } else {
            core::ptr::null_mut()
        },
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        r,
    );
    release_bytecode(code);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn JSGlobal_eval(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return builtin_eval(ctx, if (*ctx).version < SCRIPTLANGUAGEVERSION_ES5 as DWORD { (*ctx).call_ctx as *mut call_frame_t } else { core::ptr::null_mut::<call_frame_t>() }, flags, argc, argv, r);
}
unsafe extern "C" fn JSGlobal_isNaN(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: u32,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut ret: BOOL = (TRUE) as BOOL;
    let mut n: f64 = 0.0;
    let mut hres: HRESULT;

    if argc != 0 {
        hres = to_number(ctx, *argv.add(0 as usize), &raw mut n);
        if hres < 0 {
            return hres;
        }

        if isnan!(n) == 0 {
            ret = (FALSE) as BOOL;
        }
    }

    if !r.is_null() {
        *r = jsval_bool(ret);
    }
    S_OK
}
unsafe extern "C" fn JSGlobal_isFinite(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut hres: HRESULT;

    if argc != 0 {
        let mut n: f64 = 0.0;

        hres = to_number(ctx, *argv.offset(0 as isize), &mut n);
        if hres < 0 {
            return hres;
        }

        ret = (isfinite!(n) != 0) as BOOL;
    }

    if !r.is_null() {
        *r = jsval_bool(ret);
    }
    return S_OK;
}
unsafe extern "C" fn char_to_int(c: WCHAR) -> INT {
    if '0' as INT <= c as INT && c as INT <= '9' as INT {
        return c as INT - '0' as INT;
    }
    if 'a' as INT <= c as INT && c as INT <= 'z' as INT {
        return c as INT - 'a' as INT + 10;
    }
    if 'A' as INT <= c as INT && c as INT <= 'Z' as INT {
        return c as INT - 'A' as INT + 10;
    }
    100
}
unsafe extern "C" fn JSGlobal_parseInt(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut neg: BOOL = (FALSE) as BOOL;
    let mut empty: BOOL = (TRUE) as BOOL;
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut ret: DOUBLE = 0.0;
    let mut radix: INT = 0;
    let mut i: INT = 0;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    if argc >= 2 {
        hres = to_int32(ctx, *argv.offset(1 as isize), &mut radix);
        if hres < 0 {
            return hres;
        }

        if radix != 0 && (radix < 2 || radix > 36) {
            WARN!(b"radix %d out of range\n\0".as_ptr() as *const ::core::ffi::c_char, radix);
            if !r.is_null() {
                *r = jsval_number(NAN);
            }
            return S_OK;
        }
    }

    hres = to_flat_string(ctx, *argv.offset(0 as isize), &mut str, &mut ptr);
    if hres < 0 {
        return hres;
    }

    while iswspace(*ptr) != 0 {
        ptr = ptr.add(1);
    }

    let c = *ptr;
    if c == '+' as WCHAR {
        ptr = ptr.add(1);
    } else if c == '-' as WCHAR {
        neg = (TRUE) as BOOL;
        ptr = ptr.add(1);
    }

    if radix == 0 {
        if *ptr == '0' as WCHAR {
            if *ptr.offset(1) == 'x' as WCHAR || *ptr.offset(1) == 'X' as WCHAR {
                radix = 16;
                ptr = ptr.offset(2);
            } else {
                radix = 8;
                ptr = ptr.add(1);
                empty = (FALSE) as BOOL;
            }
        } else {
            radix = 10;
        }
    } else if radix == 16 && *ptr == '0' as WCHAR && (*ptr.offset(1) == 'x' as WCHAR || *ptr.offset(1) == 'X' as WCHAR) {
        ptr = ptr.offset(2);
    }

    i = char_to_int(*ptr);
    ptr = ptr.add(1);
    if i < radix {
        loop {
            ret = ret * radix as DOUBLE + i as DOUBLE;
            i = char_to_int(*ptr);
            ptr = ptr.add(1);
            if !(i < radix) {
                break;
            }
        }
    } else if empty != 0 {
        ret = NAN;
    }

    jsstr_release(str);

    if neg != 0 {
        ret = -ret;
    }

    if !r.is_null() {
        *r = jsval_number(ret);
    }
    return S_OK;
}
unsafe extern "C" fn JSGlobal_parseFloat(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut d: LONGLONG = 0;
    let mut hlp: LONGLONG;
    let mut val_str: *mut jsstr_t = ::core::ptr::null_mut();
    let mut exp: ::core::ffi::c_int = 0;
    let mut str: *const WCHAR = ::core::ptr::null();
    let mut ret_nan: BOOL = (TRUE) as BOOL;
    let mut positive: BOOL = (TRUE) as BOOL;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    hres = to_flat_string(ctx, *argv.add(0 as usize), &mut val_str, &mut str);
    if hres < 0 {
        return hres;
    }

    while iswspace(*str) != 0 {
        str = str.add(1);
    }

    if *str == '+' as WCHAR {
        str = str.add(1);
    } else if *str == '-' as WCHAR {
        positive = (FALSE) as BOOL;
        str = str.add(1);
    }

    if is_digit(*str) != 0 {
        ret_nan = (FALSE) as BOOL;
    }

    while is_digit(*str) != 0 {
        let fresh17 = str;
        str = str.add(1);
        hlp = d * 10 + *fresh17 as LONGLONG - '0' as LONGLONG;
        if d > (MAXLONGLONG as LONGLONG) / 10 || hlp < 0 {
            exp += 1;
            break;
        } else {
            d = hlp;
        }
    }
    while is_digit(*str) != 0 {
        exp += 1;
        str = str.add(1);
    }

    if *str == '.' as WCHAR {
        str = str.add(1);
    }

    if is_digit(*str) != 0 {
        ret_nan = (FALSE) as BOOL;
    }

    while is_digit(*str) != 0 {
        let fresh18 = str;
        str = str.add(1);
        hlp = d * 10 + *fresh18 as LONGLONG - '0' as LONGLONG;
        if d > (MAXLONGLONG as LONGLONG) / 10 || hlp < 0 {
            break;
        }
        d = hlp;
        exp -= 1;
    }
    while is_digit(*str) != 0 {
        str = str.add(1);
    }

    if *str != 0 && ret_nan == 0 && (*str == 'e' as WCHAR || *str == 'E' as WCHAR) {
        let mut sign: ::core::ffi::c_int = 1;
        let mut e: ::core::ffi::c_int = 0;

        str = str.add(1);
        if *str == '+' as WCHAR {
            str = str.add(1);
        } else if *str == '-' as WCHAR {
            sign = -1;
            str = str.add(1);
        }

        while is_digit(*str) != 0 {
            if (e) as u32 > INT_MAX / 10 || {
                let c = *str;
                str = str.add(1);
                e = e * 10 + c as ::core::ffi::c_int - '0' as ::core::ffi::c_int;
                e < 0
            } {
                e = (INT_MAX as i32);
            }
        }
        e *= sign;

        if exp < 0 && e < 0 && exp + e > 0 {
            exp = INT_MIN;
        } else if exp > 0 && e > 0 && exp + e < 0 {
            exp = (INT_MAX as i32);
        } else {
            exp += e;
        }
    }

    jsstr_release(val_str);

    if ret_nan != 0 {
        if !r.is_null() {
            *r = jsval_number(NAN);
        }
        return S_OK;
    }

    if positive == 0 {
        d = -d;
    }
    if !r.is_null() {
        *r = jsval_number(if exp > 0 {
            d as f64 * pow(10.0, exp as f64)
        } else {
            d as f64 / pow(10.0, -exp as f64)
        });
    }
    return S_OK;
}
unsafe extern "C" fn hex_to_int(wch: WCHAR) -> core::ffi::c_int {
    if towupper(wch) as core::ffi::c_int >= 'A' as core::ffi::c_int
        && towupper(wch) as core::ffi::c_int <= 'F' as core::ffi::c_int
    {
        return towupper(wch) as core::ffi::c_int - 'A' as core::ffi::c_int
            + 10;
    }
    if is_digit(wch) != 0 {
        return wch as core::ffi::c_int - '0' as core::ffi::c_int;
    }
    return -1;
}
unsafe extern "C" fn JSGlobal_unescape(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut ret_str: *mut jsstr_t = core::ptr::null_mut();
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut buf: *const WCHAR = core::ptr::null();
    let mut len: DWORD = 0;
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_string(jsstr_undefined());
        }
        return S_OK;
    }

    hres = to_flat_string(
        ctx,
        *argv.offset(0 as isize),
        core::ptr::addr_of_mut!(str),
        core::ptr::addr_of_mut!(buf),
    );
    if hres < 0 {
        return hres;
    }

    ptr = buf;
    while *ptr != 0 {
        if *ptr == '%' as WCHAR {
            if hex_to_int(*ptr.offset(1 as isize)) != -1
                && hex_to_int(*ptr.offset(2 as isize)) != -1
            {
                ptr = ptr.offset(2 as isize);
            } else if *ptr.offset(1 as isize) == 'u' as WCHAR
                && hex_to_int(*ptr.offset(2 as isize)) != -1
                && hex_to_int(*ptr.offset(3 as isize)) != -1
                && hex_to_int(*ptr.offset(4 as isize)) != -1
                && hex_to_int(*ptr.offset(5 as isize)) != -1
            {
                ptr = ptr.offset(5 as isize);
            }
        }

        len = len.wrapping_add(1);
        ptr = ptr.offset(1);
    }

    ret_str = jsstr_alloc_buf(len as ::core::ffi::c_uint, core::ptr::addr_of_mut!(ret));
    if ret_str.is_null() {
        jsstr_release(str);
        return E_OUTOFMEMORY;
    }

    len = 0;
    ptr = buf;
    while *ptr != 0 {
        if *ptr == '%' as WCHAR {
            if hex_to_int(*ptr.offset(1 as isize)) != -1
                && hex_to_int(*ptr.offset(2 as isize)) != -1
            {
                *ret.offset(len as isize) = ((hex_to_int(*ptr.offset(1 as isize))
                    << 4)
                    + hex_to_int(*ptr.offset(2 as isize)))
                    as WCHAR;
                ptr = ptr.offset(2 as isize);
            } else if *ptr.offset(1 as isize) == 'u' as WCHAR
                && hex_to_int(*ptr.offset(2 as isize)) != -1
                && hex_to_int(*ptr.offset(3 as isize)) != -1
                && hex_to_int(*ptr.offset(4 as isize)) != -1
                && hex_to_int(*ptr.offset(5 as isize)) != -1
            {
                *ret.offset(len as isize) = ((hex_to_int(*ptr.offset(2 as isize))
                    << 12)
                    + (hex_to_int(*ptr.offset(3 as isize))
                        << 8)
                    + (hex_to_int(*ptr.offset(4 as isize))
                        << 4)
                    + hex_to_int(*ptr.offset(5 as isize)))
                    as WCHAR;
                ptr = ptr.offset(5 as isize);
            } else {
                *ret.offset(len as isize) = *ptr;
            }
        } else {
            *ret.offset(len as isize) = *ptr;
        }

        len = len.wrapping_add(1);
        ptr = ptr.offset(1);
    }

    jsstr_release(str);

    if !r.is_null() {
        *r = jsval_string(ret_str);
    } else {
        jsstr_release(ret_str);
    }
    return S_OK;
}

unsafe extern "C" fn JSGlobal_GetObject(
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
unsafe extern "C" fn JSGlobal_ScriptEngine(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    if !r.is_null() {
        let mut ret: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
        ret = jsstr_alloc(RUSTCONV_WSTR_8DBABC31EFBF.as_ptr());
        if ret.is_null() {
            return E_OUTOFMEMORY;
        }
        *r = jsval_string(ret);
    }
    S_OK
}
unsafe extern "C" fn JSGlobal_ScriptEngineMajorVersion(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    if !r.is_null() {
        *r = jsval_number(JSCRIPT_MAJOR_VERSION as f64);
    }
    return S_OK;
}
unsafe extern "C" fn JSGlobal_ScriptEngineMinorVersion(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    if !r.is_null() {
        *r = jsval_number(JSCRIPT_MINOR_VERSION as f64);
    }
    return S_OK;
}
unsafe extern "C" fn JSGlobal_ScriptEngineBuildVersion(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    if !r.is_null() {
        *r = jsval_number(JSCRIPT_BUILD_VERSION as f64);
    }
    return S_OK;
}
unsafe extern "C" fn JSGlobal_CollectGarbage(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    gc_run(ctx)
}
unsafe extern "C" fn JSGlobal_encodeURI(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut ptr: *const WCHAR = ::core::ptr::null();
    let mut uri: *const WCHAR = ::core::ptr::null();
    let mut str: *mut jsstr_t = ::core::ptr::null_mut();
    let mut ret: *mut jsstr_t = ::core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut i: DWORD = 0;
    let mut buf: [::core::ffi::c_char; 4] = [0; 4];
    let mut rptr: *mut WCHAR = ::core::ptr::null_mut();
    let mut hres: HRESULT;

    WINE_TRACE!("\n");

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_string(jsstr_undefined());
        }
        return S_OK;
    }

    hres = to_flat_string(
        ctx,
        *argv.offset(0 as isize),
        &raw mut str,
        &raw mut uri,
    );
    if hres < 0 {
        return hres;
    }

    ptr = uri;
    while *ptr != 0 {
        if is_uri_unescaped(*ptr) != 0
            || is_uri_reserved(*ptr) != 0
            || *ptr as ::core::ffi::c_int == '#' as i32
        {
            len = len.wrapping_add(1);
        } else {
            i = (WideCharToMultiByte(
                CP_UTF8 as UINT,
                WC_ERR_INVALID_CHARS as DWORD,
                ptr as LPCWSTR,
                1 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<CHAR>(),
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) * 3 as ::core::ffi::c_int) as DWORD;
            if i == 0 {
                jsstr_release(str);
                return JS_E_INVALID_URI_CHAR;
            }
            len = len.wrapping_add(i);
        }
        ptr = ptr.offset(1);
    }

    ret = jsstr_alloc_buf(len as ::core::ffi::c_uint, &raw mut rptr);
    if ret.is_null() {
        jsstr_release(str);
        return E_OUTOFMEMORY;
    }

    ptr = uri;
    while *ptr != 0 {
        if is_uri_unescaped(*ptr) != 0
            || is_uri_reserved(*ptr) != 0
            || *ptr as ::core::ffi::c_int == '#' as i32
        {
            *rptr = *ptr;
            rptr = rptr.offset(1);
        } else {
            len = WideCharToMultiByte(
                CP_UTF8 as UINT,
                WC_ERR_INVALID_CHARS as DWORD,
                ptr as LPCWSTR,
                1 as ::core::ffi::c_int,
                &raw mut buf as LPSTR,
                ::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                    as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) as DWORD;
            i = 0 as DWORD;
            while i < len {
                *rptr = '%' as i32 as WCHAR;
                rptr = rptr.offset(1);
                *rptr = int_to_char(
                    buf[i as usize] as BYTE as ::core::ffi::c_int >> 4,
                );
                rptr = rptr.offset(1);
                *rptr = int_to_char(
                    buf[i as usize] as ::core::ffi::c_int & 0x0f,
                );
                rptr = rptr.offset(1);
                i = i.wrapping_add(1);
            }
        }
        ptr = ptr.offset(1);
    }

    WINE_TRACE!("%s -> %s\n", debugstr_jsstr(str), debugstr_jsstr(ret));

    jsstr_release(str);

    if !r.is_null() {
        *r = jsval_string(ret);
    } else {
        jsstr_release(ret);
    }
    return S_OK;
}
unsafe extern "C" fn JSGlobal_decodeURI(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut uri: *const WCHAR = core::ptr::null();
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut ret_str: *mut jsstr_t = core::ptr::null_mut();
    let mut len: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut val: ::core::ffi::c_int = 0;
    let mut res: ::core::ffi::c_int = 0;
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut buf: [::core::ffi::c_char; 4] = [0; 4];
    let mut out: WCHAR = 0;
    let mut hres: HRESULT = 0;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_string(jsstr_undefined());
        }
        return S_OK;
    }

    hres = to_flat_string(ctx, *argv.offset(0 as isize), core::ptr::addr_of_mut!(str), core::ptr::addr_of_mut!(uri));
    if hres < 0 {
        return hres;
    }

    ptr = uri;
    while *ptr != 0 {
        if *ptr != '%' as WCHAR {
            len = len.wrapping_add(1);
        } else {
            res = 0;
            i = 0;
            while i < 4 {
                if *ptr.offset((i * 3) as isize) != '%' as WCHAR
                    || hex_to_int(*ptr.offset((i * 3 + 1) as isize)) == -1
                    || {
                        val = hex_to_int(*ptr.offset((i * 3 + 2) as isize));
                        val == -1
                    }
                {
                    break;
                }
                val += hex_to_int(*ptr.offset((i * 3 + 1) as isize)) << 4;
                buf[i as usize] = val as ::core::ffi::c_char;

                res = MultiByteToWideChar(
                    CP_UTF8 as UINT,
                    MB_ERR_INVALID_CHARS as DWORD,
                    buf.as_mut_ptr() as LPCSTR,
                    i + 1,
                    core::ptr::addr_of_mut!(out),
                    1,
                );
                if res != 0 {
                    break;
                }
                i += 1;
            }

            if res == 0 {
                jsstr_release(str);
                return JS_E_INVALID_URI_CODING;
            }

            ptr = ptr.offset((i * 3 + 2) as isize);
            len = len.wrapping_add(1);
        }
        ptr = ptr.offset(1);
    }

    ret_str = jsstr_alloc_buf(len, core::ptr::addr_of_mut!(ret));
    if ret_str.is_null() {
        jsstr_release(str);
        return E_OUTOFMEMORY;
    }

    ptr = uri;
    while *ptr != 0 {
        if *ptr != '%' as WCHAR {
            *ret = *ptr;
            ret = ret.offset(1);
        } else {
            res = 0;
            i = 0;
            while i < 4 {
                if *ptr.offset((i * 3) as isize) != '%' as WCHAR
                    || hex_to_int(*ptr.offset((i * 3 + 1) as isize)) == -1
                    || {
                        val = hex_to_int(*ptr.offset((i * 3 + 2) as isize));
                        val == -1
                    }
                {
                    break;
                }
                val += hex_to_int(*ptr.offset((i * 3 + 1) as isize)) << 4;
                buf[i as usize] = val as ::core::ffi::c_char;

                res = MultiByteToWideChar(
                    CP_UTF8 as UINT,
                    MB_ERR_INVALID_CHARS as DWORD,
                    buf.as_mut_ptr() as LPCSTR,
                    i + 1,
                    ret as LPWSTR,
                    1,
                );
                if res != 0 {
                    break;
                }
                i += 1;
            }

            ptr = ptr.offset((i * 3 + 2) as isize);
            ret = ret.offset(1);
        }
        ptr = ptr.offset(1);
    }

    jsstr_release(str);

    if !r.is_null() {
        *r = jsval_string(ret_str);
    } else {
        jsstr_release(ret_str);
    }
    return S_OK;
}
unsafe extern "C" fn JSGlobal_encodeURIComponent(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut ret_str: *mut jsstr_t = core::ptr::null_mut();
    let mut buf: [::core::ffi::c_char; 4] = [0; 4];
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut uri: *const WCHAR = core::ptr::null();
    let mut len: DWORD = 0 as DWORD;
    let mut size: DWORD;
    let mut i: DWORD;
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_string(jsstr_undefined());
        }
        return S_OK;
    }

    hres = to_flat_string(ctx, *argv.offset(0 as isize), core::ptr::addr_of_mut!(str), core::ptr::addr_of_mut!(uri));
    if hres < 0 {
        return hres;
    }

    ptr = uri;
    while *ptr != 0 {
        if is_uri_unescaped(*ptr) != 0 {
            len = len.wrapping_add(1);
        } else {
            size = WideCharToMultiByte(
                CP_UTF8 as ::core::ffi::c_uint,
                WC_ERR_INVALID_CHARS as DWORD,
                ptr,
                1 as ::core::ffi::c_int,
                core::ptr::null_mut(),
                0 as ::core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as DWORD;
            if size == 0 {
                jsstr_release(str);
                return JS_E_INVALID_URI_CHAR;
            }
            len = len.wrapping_add(size.wrapping_mul(3 as DWORD));
        }
        ptr = ptr.offset(1);
    }

    ret_str = jsstr_alloc_buf(len as ::core::ffi::c_uint, core::ptr::addr_of_mut!(ret));
    if ret_str.is_null() {
        jsstr_release(str);
        return E_OUTOFMEMORY;
    }

    ptr = uri;
    while *ptr != 0 {
        if is_uri_unescaped(*ptr) != 0 {
            let fresh = ret;
            ret = ret.offset(1);
            *fresh = *ptr;
        } else {
            size = WideCharToMultiByte(
                CP_UTF8 as ::core::ffi::c_uint,
                WC_ERR_INVALID_CHARS as DWORD,
                ptr,
                1 as ::core::ffi::c_int,
                buf.as_mut_ptr(),
                core::mem::size_of_val(&buf) as ::core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as DWORD;
            i = 0 as DWORD;
            while i < size {
                let fresh1 = ret;
                ret = ret.offset(1);
                *fresh1 = '%' as WCHAR;
                let fresh2 = ret;
                ret = ret.offset(1);
                *fresh2 = int_to_char(((buf[i as usize] as u8) as ::core::ffi::c_int) >> 4);
                let fresh3 = ret;
                ret = ret.offset(1);
                *fresh3 = int_to_char((buf[i as usize] as ::core::ffi::c_int) & 0x0f);
                i = i.wrapping_add(1);
            }
        }
        ptr = ptr.offset(1);
    }

    jsstr_release(str);

    if !r.is_null() {
        *r = jsval_string(ret_str);
    } else {
        jsstr_release(ret_str);
    }
    return S_OK;
}
unsafe extern "C" fn JSGlobal_decodeURIComponent(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut uri: *const WCHAR = core::ptr::null();
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut ret: *mut jsstr_t = core::ptr::null_mut();
    let mut out_ptr: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0 as DWORD;
    let mut hres: HRESULT;

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_string(jsstr_undefined());
        }
        return S_OK;
    }

    hres = to_flat_string(ctx, *argv.offset(0 as isize), &mut str, &mut uri);
    if hres < 0 {
        return hres;
    }

    ptr = uri;
    while *ptr != 0 {
        if *ptr == '%' as WCHAR {
            let mut octets: [::core::ffi::c_char; 4 as usize] = [0; 4 as usize];
            let mut mask: ::core::ffi::c_uchar = 0x80 as ::core::ffi::c_uchar;
            let mut i: ::core::ffi::c_int = 0;
            let mut size: ::core::ffi::c_int = 0;
            let mut num_bytes: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            if hex_to_int(*ptr.offset(1 as isize)) < 0
                || hex_to_int(*ptr.offset(2 as isize)) < 0
            {
                WINE_FIXME!("Throw URIError: Invalid hex sequence\n");
                jsstr_release(str);
                return E_FAIL;
            }
            octets[0 as usize] = ((hex_to_int(*ptr.offset(1 as isize))
                << 4 as ::core::ffi::c_int)
                + hex_to_int(*ptr.offset(2 as isize)))
                as ::core::ffi::c_char;
            ptr = ptr.offset(3 as isize);
            while (octets[0 as usize] as ::core::ffi::c_int & mask as ::core::ffi::c_int) != 0 {
                mask = (mask as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                num_bytes += 1;
            }
            if num_bytes == 1 as ::core::ffi::c_int || num_bytes > 4 as ::core::ffi::c_int {
                WINE_FIXME!("Throw URIError: Invalid initial UTF character\n");
                jsstr_release(str);
                return E_FAIL;
            }
            i = 1 as ::core::ffi::c_int;
            while i < num_bytes {
                if *ptr != '%' as WCHAR {
                    WINE_FIXME!("Throw URIError: Incomplete UTF sequence\n");
                    jsstr_release(str);
                    return E_FAIL;
                }
                if hex_to_int(*ptr.offset(1 as isize)) < 0
                    || hex_to_int(*ptr.offset(2 as isize)) < 0
                {
                    WINE_FIXME!("Throw URIError: Invalid hex sequence\n");
                    jsstr_release(str);
                    return E_FAIL;
                }
                octets[i as usize] = ((hex_to_int(*ptr.offset(1 as isize))
                    << 4 as ::core::ffi::c_int)
                    + hex_to_int(*ptr.offset(2 as isize)))
                    as ::core::ffi::c_char;
                ptr = ptr.offset(3 as isize);
                i += 1;
            }
            size = MultiByteToWideChar(
                CP_UTF8 as UINT,
                MB_ERR_INVALID_CHARS as DWORD,
                octets.as_ptr() as LPCSTR,
                if num_bytes != 0 { num_bytes } else { 1 as ::core::ffi::c_int },
                core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            );
            if size == 0 as ::core::ffi::c_int {
                WINE_FIXME!("Throw URIError: Invalid UTF sequence\n");
                jsstr_release(str);
                return E_FAIL;
            }
            len = len.wrapping_add(size as DWORD);
        } else {
            ptr = ptr.offset(1);
            len = len.wrapping_add(1);
        }
    }

    ret = jsstr_alloc_buf(len as ::core::ffi::c_uint, &mut out_ptr);
    if ret.is_null() {
        jsstr_release(str);
        return E_OUTOFMEMORY;
    }

    ptr = uri;
    while *ptr != 0 {
        if *ptr == '%' as WCHAR {
            let mut octets: [::core::ffi::c_char; 4 as usize] = [0; 4 as usize];
            let mut mask: ::core::ffi::c_uchar = 0x80 as ::core::ffi::c_uchar;
            let mut i: ::core::ffi::c_int = 0;
            let mut size: ::core::ffi::c_int = 0;
            let mut num_bytes: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            octets[0 as usize] = ((hex_to_int(*ptr.offset(1 as isize))
                << 4 as ::core::ffi::c_int)
                + hex_to_int(*ptr.offset(2 as isize)))
                as ::core::ffi::c_char;
            ptr = ptr.offset(3 as isize);
            while (octets[0 as usize] as ::core::ffi::c_int & mask as ::core::ffi::c_int) != 0 {
                mask = (mask as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                num_bytes += 1;
            }
            i = 1 as ::core::ffi::c_int;
            while i < num_bytes {
                octets[i as usize] = ((hex_to_int(*ptr.offset(1 as isize))
                    << 4 as ::core::ffi::c_int)
                    + hex_to_int(*ptr.offset(2 as isize)))
                    as ::core::ffi::c_char;
                ptr = ptr.offset(3 as isize);
                i += 1;
            }
            size = MultiByteToWideChar(
                CP_UTF8 as UINT,
                MB_ERR_INVALID_CHARS as DWORD,
                octets.as_ptr() as LPCSTR,
                if num_bytes != 0 { num_bytes } else { 1 as ::core::ffi::c_int },
                out_ptr as LPWSTR,
                len as ::core::ffi::c_int,
            );
            len = len.wrapping_sub(size as DWORD);
            out_ptr = out_ptr.offset(size as isize);
        } else {
            *out_ptr = *ptr;
            ptr = ptr.offset(1);
            out_ptr = out_ptr.offset(1);
            len = len.wrapping_sub(1);
        }
    }

    jsstr_release(str);

    if !r.is_null() {
        *r = jsval_string(ret);
    } else {
        jsstr_release(ret);
    }
    return S_OK;
}
unsafe extern "C" fn init_object_prototype_accessors(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t) -> HRESULT {
    let mut desc: property_desc_t = core::mem::zeroed();
    let mut hres: HRESULT = S_OK;

    if (*ctx).version >= SCRIPTLANGUAGEVERSION_ES6 {
        desc.flags = PROPF_CONFIGURABLE;
        desc.mask = PROPF_CONFIGURABLE | PROPF_ENUMERABLE;
        desc.explicit_setter = (TRUE as i32);
        desc.explicit_getter = desc.explicit_setter;
        desc.explicit_value = (FALSE as i32);

        hres = create_builtin_function(
            ctx,
            Some(Object_get_proto_),
            core::ptr::null::<WCHAR>(),
            core::ptr::null::<builtin_info_t>(),
            PROPF_METHOD,
            core::ptr::null_mut::<jsdisp_t>(),
            &raw mut desc.getter,
        );
        if (hres) >= 0 {
            hres = create_builtin_function(
                ctx,
                Some(Object_set_proto_),
                core::ptr::null::<WCHAR>(),
                core::ptr::null::<builtin_info_t>(),
                PROPF_METHOD | 1,
                core::ptr::null_mut::<jsdisp_t>(),
                &raw mut desc.setter,
            );
            if (hres) >= 0 {
                hres = jsdisp_define_property(object_prototype, RUSTCONV_WSTR_F6E37C738E60.as_ptr(), &raw mut desc);
                jsdisp_release(desc.setter);
            }
            jsdisp_release(desc.getter);
        }
    }
    return hres;
}
unsafe extern "C" fn init_constructors(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t) -> HRESULT {
    let mut hres: HRESULT;

    hres = init_function_constr(ctx, object_prototype);
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_D4AE8D285ED9.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.function_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_object_constr(ctx, object_prototype, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.object_constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_E75407672A08.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.object_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_array_constr(ctx, object_prototype, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.array_constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_973E795ED753.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.array_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_bool_constr(ctx, object_prototype, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.bool_constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_8D7342BAD429.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.bool_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_date_constr(ctx, object_prototype, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.date_constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_49A34BB080EB.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.date_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_enumerator_constr(ctx, object_prototype, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.enumerator_constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_F64D80F1FF75.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.enumerator_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = init_error_constr(ctx, object_prototype);
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_6C49BEACD7CB.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.error_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_7501AC020E9E.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.eval_error_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_1F4D35AC271A.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.range_error_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_6AB5F3323B99.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.reference_error_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_9035AA70D939.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.regexp_error_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_E8FFE4A3F5B6.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.syntax_error_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_184DD41BF05B.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.type_error_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_03E29246A957.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.uri_error_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_number_constr(ctx, object_prototype, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.number_constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_2EC0561DCE5B.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.number_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_regexp_constr(ctx, object_prototype, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.regexp_constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_F3B1D6E1FA32.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.regexp_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_string_constr(ctx, object_prototype, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.string_constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_9FF502938D7D.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.string_constr),
    );
    if hres < 0 {
        return hres;
    }

    hres = create_vbarray_constr(ctx, object_prototype, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.vbarray_constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property(
        (*ctx).__bindgen_anon_1.__bindgen_anon_1.global,
        RUSTCONV_WSTR_C3697B61BD76.as_ptr(),
        (PROPF_CONFIGURABLE | PROPF_WRITABLE) as ::core::ffi::c_uint,
        jsval_obj((*ctx).__bindgen_anon_1.__bindgen_anon_1.vbarray_constr),
    );
    if hres < 0 {
        return hres;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn init_global(ctx: *mut script_ctx_t) -> HRESULT {
    let const_flags = if (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 { 0 } else { PROPF_WRITABLE };
    let mut math: *mut jsdisp_t = core::ptr::null_mut();
    let mut constr: *mut jsdisp_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !(*ctx).__bindgen_anon_1.__bindgen_anon_1.global.is_null() {
        return S_OK;
    }

    hres = create_dispex(ctx, core::ptr::addr_of!(JSGlobal_info), core::ptr::null_mut(), core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.global));
    if hres < 0 {
        return hres;
    }

    hres = create_object_prototype(ctx, core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype));
    if hres < 0 {
        return hres;
    }

    hres = init_constructors(ctx, (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype);
    if hres < 0 {
        return hres;
    }

    hres = init_object_prototype_accessors(ctx, (*ctx).__bindgen_anon_1.__bindgen_anon_1.object_prototype);
    if hres < 0 {
        return hres;
    }

    hres = create_math(ctx, core::ptr::addr_of_mut!(math));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property((*ctx).__bindgen_anon_1.__bindgen_anon_1.global, RUSTCONV_WSTR_BC6EF60A9D6F.as_ptr(), PROPF_CONFIGURABLE | PROPF_WRITABLE, jsval_obj(math));
    jsdisp_release(math);
    if hres < 0 {
        return hres;
    }

    if (*ctx).version >= 2 {
        let mut json: *mut jsdisp_t = core::ptr::null_mut();

        hres = create_json(ctx, core::ptr::addr_of_mut!(json));
        if hres < 0 {
            return hres;
        }

        hres = jsdisp_define_data_property((*ctx).__bindgen_anon_1.__bindgen_anon_1.global, RUSTCONV_WSTR_25A9CEC47406.as_ptr(), PROPF_CONFIGURABLE | PROPF_WRITABLE, jsval_obj(json));
        jsdisp_release(json);
        if hres < 0 {
            return hres;
        }
    }

    hres = create_activex_constr(ctx, core::ptr::addr_of_mut!(constr));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property((*ctx).__bindgen_anon_1.__bindgen_anon_1.global, RUSTCONV_WSTR_EB9C5A9FBA04.as_ptr(), PROPF_CONFIGURABLE | PROPF_WRITABLE, jsval_obj(constr));
    jsdisp_release(constr);
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property((*ctx).__bindgen_anon_1.__bindgen_anon_1.global, RUSTCONV_WSTR_D7F7B1C3D883.as_ptr(), const_flags, jsval_undefined());
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property((*ctx).__bindgen_anon_1.__bindgen_anon_1.global, RUSTCONV_WSTR_19B09F673A79.as_ptr(), const_flags, jsval_number(NAN));
    if hres < 0 {
        return hres;
    }

    hres = jsdisp_define_data_property((*ctx).__bindgen_anon_1.__bindgen_anon_1.global, RUSTCONV_WSTR_0ECF85F15477.as_ptr(), const_flags, jsval_number(INFINITY));
    if hres < 0 {
        return hres;
    }

    hres = init_arraybuf_constructors(ctx);
    if hres < 0 {
        return hres;
    }

    return init_set_constructor(ctx);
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
//
// #include <wine/config.h>
// #include <wine/port.h>
//
//
// #include <math.h>
// #include <limits.h>
//
// #include "jscript.h"
// #include "engine.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// static int uri_char_table[] = {
//     0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, /* 00-0f */
//     0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, /* 10-1f */
//     0,2,0,0,1,0,1,2,2,2,2,1,1,2,2,1, /* 20-2f */
//     2,2,2,2,2,2,2,2,2,2,1,1,0,1,0,1, /* 30-3f */
//     1,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2, /* 40-4f */
//     2,2,2,2,2,2,2,2,2,2,2,0,0,0,0,2, /* 50-5f */
//     0,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2, /* 60-6f */
//     2,2,2,2,2,2,2,2,2,2,2,0,0,0,2,0, /* 70-7f */
// };
//
// /* 1 - reserved */
// /* 2 - unescaped */
//
// static inline BOOL is_uri_reserved(WCHAR c)
// {
//     return c < 128 && uri_char_table[c] == 1;
// }
//
// static inline BOOL is_uri_unescaped(WCHAR c)
// {
//     return c < 128 && uri_char_table[c] == 2;
// }
//
// /* Check that the character is one of the 69 non-blank characters as defined by ECMA-262 B.2.1 */
// static inline BOOL is_ecma_nonblank(const WCHAR c)
// {
//     return ((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') ||
//         c == '@' || c == '*' || c == '_' || c == '+' || c == '-' || c == '.' || c == '/');
// }
//
// static WCHAR int_to_char(int i)
// {
//     if(i < 10)
//         return '0'+i;
//     return 'A'+i-10;
// }
//
// static HRESULT JSGlobal_escape(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsstr_t *ret_str, *str;
//     const WCHAR *ptr, *buf;
//     DWORD len = 0;
//     WCHAR *ret;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_string(jsstr_undefined());
//         return S_OK;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &str, &buf);
//     if(FAILED(hres))
//         return hres;
//
//     for(ptr = buf; *ptr; ptr++) {
//         if(*ptr > 0xff)
//             len += 6;
//         else if(is_ecma_nonblank(*ptr))
//             len++;
//         else
//             len += 3;
//     }
//
//     ret_str = jsstr_alloc_buf(len, &ret);
//     if(!ret_str) {
//         jsstr_release(str);
//         return E_OUTOFMEMORY;
//     }
//
//     len = 0;
//     for(ptr = buf; *ptr; ptr++) {
//         if(*ptr > 0xff) {
//             ret[len++] = '%';
//             ret[len++] = 'u';
//             ret[len++] = int_to_char(*ptr >> 12);
//             ret[len++] = int_to_char((*ptr >> 8) & 0xf);
//             ret[len++] = int_to_char((*ptr >> 4) & 0xf);
//             ret[len++] = int_to_char(*ptr & 0xf);
//         }
//         else if(is_ecma_nonblank(*ptr))
//             ret[len++] = *ptr;
//         else {
//             ret[len++] = '%';
//             ret[len++] = int_to_char(*ptr >> 4);
//             ret[len++] = int_to_char(*ptr & 0xf);
//         }
//     }
//
//     jsstr_release(str);
//
//     if(r)
//         *r = jsval_string(ret_str);
//     else
//         jsstr_release(ret_str);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.1.2.1 */
// HRESULT builtin_eval(script_ctx_t *ctx, call_frame_t *frame, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     DWORD exec_flags = EXEC_EVAL;
//     bytecode_t *code;
//     const WCHAR *src;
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
//     if(!is_string(argv[0])) {
//         if(r)
//             return jsval_copy(argv[0], r);
//         return S_OK;
//     }
//
//     src = jsstr_flatten(get_string(argv[0]));
//     if(!src)
//         return E_OUTOFMEMORY;
//
//     TRACE("parsing %s\n", debugstr_jsval(argv[0]));
//     hres = compile_script(ctx, src, 0, 0, NULL, NULL, TRUE, FALSE, frame ? frame->bytecode->named_item : NULL, &code);
//     if(FAILED(hres)) {
//         WARN("parse (%s) failed: %08lx\n", debugstr_jsval(argv[0]), hres);
//         return hres;
//     }
//
//     if(!frame || (frame->flags & EXEC_GLOBAL))
//         exec_flags |= EXEC_GLOBAL;
//     if(flags & DISPATCH_JSCRIPT_CALLEREXECSSOURCE)
//         exec_flags |= EXEC_RETURN_TO_INTERP;
//     hres = exec_source(ctx, exec_flags, code, &code->global_code, frame ? frame->scope : NULL,
//             frame ? frame->this_obj : NULL, NULL, 0, NULL, r);
//     release_bytecode(code);
//     return hres;
// }
//
// HRESULT JSGlobal_eval(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return builtin_eval(ctx, ctx->version < SCRIPTLANGUAGEVERSION_ES5 ? ctx->call_ctx : NULL, flags, argc, argv, r);
// }
//
// static HRESULT JSGlobal_isNaN(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     BOOL ret = TRUE;
//     double n;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(argc) {
//         hres = to_number(ctx, argv[0], &n);
//         if(FAILED(hres))
//             return hres;
//
//         if(!isnan(n))
//             ret = FALSE;
//     }
//
//     if(r)
//         *r = jsval_bool(ret);
//     return S_OK;
// }
//
// static HRESULT JSGlobal_isFinite(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     BOOL ret = FALSE;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(argc) {
//         double n;
//
//         hres = to_number(ctx, argv[0], &n);
//         if(FAILED(hres))
//             return hres;
//
//         ret = isfinite(n);
//     }
//
//     if(r)
//         *r = jsval_bool(ret);
//     return S_OK;
// }
//
// static INT char_to_int(WCHAR c)
// {
//     if('0' <= c && c <= '9')
//         return c - '0';
//     if('a' <= c && c <= 'z')
//         return c - 'a' + 10;
//     if('A' <= c && c <= 'Z')
//         return c - 'A' + 10;
//     return 100;
// }
//
// static HRESULT JSGlobal_parseInt(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     BOOL neg = FALSE, empty = TRUE;
//     const WCHAR *ptr;
//     DOUBLE ret = 0.0;
//     INT radix=0, i;
//     jsstr_t *str;
//     HRESULT hres;
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     if(argc >= 2) {
//         hres = to_int32(ctx, argv[1], &radix);
//         if(FAILED(hres))
//             return hres;
//
//         if(radix && (radix < 2 || radix > 36)) {
//             WARN("radix %d out of range\n", radix);
//             if(r)
//                 *r = jsval_number(NAN);
//             return S_OK;
//         }
//     }
//
//     hres = to_flat_string(ctx, argv[0], &str, &ptr);
//     if(FAILED(hres))
//         return hres;
//
//     while(iswspace(*ptr))
//         ptr++;
//
//     switch(*ptr) {
//     case '+':
//         ptr++;
//         break;
//     case '-':
//         neg = TRUE;
//         ptr++;
//         break;
//     }
//
//     if(!radix) {
//         if(*ptr == '0') {
//             if(ptr[1] == 'x' || ptr[1] == 'X') {
//                 radix = 16;
//                 ptr += 2;
//             }else {
//                 radix = 8;
//                 ptr++;
//                 empty = FALSE;
//             }
//         }else {
//             radix = 10;
//         }
//     }else if(radix == 16 && *ptr == '0' && (ptr[1] == 'x' || ptr[1] == 'X')) {
//         ptr += 2;
//     }
//
//     i = char_to_int(*ptr++);
//     if(i < radix) {
//         do {
//             ret = ret*radix + i;
//             i = char_to_int(*ptr++);
//         }while(i < radix);
//     }else if(empty) {
//         ret = NAN;
//     }
//
//     jsstr_release(str);
//
//     if(neg)
//         ret = -ret;
//
//     if(r)
//         *r = jsval_number(ret);
//     return S_OK;
// }
//
// static HRESULT JSGlobal_parseFloat(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     LONGLONG d = 0, hlp;
//     jsstr_t *val_str;
//     int exp = 0;
//     const WCHAR *str;
//     BOOL ret_nan = TRUE, positive = TRUE;
//     HRESULT hres;
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     TRACE("%s\n", debugstr_jsval(argv[0]));
//
//     hres = to_flat_string(ctx, argv[0], &val_str, &str);
//     if(FAILED(hres))
//         return hres;
//
//     while(iswspace(*str)) str++;
//
//     if(*str == '+')
//         str++;
//     else if(*str == '-') {
//         positive = FALSE;
//         str++;
//     }
//
//     if(is_digit(*str))
//         ret_nan = FALSE;
//
//     while(is_digit(*str)) {
//         hlp = d*10 + *(str++) - '0';
//         if(d>MAXLONGLONG/10 || hlp<0) {
//             exp++;
//             break;
//         }
//         else
//             d = hlp;
//     }
//     while(is_digit(*str)) {
//         exp++;
//         str++;
//     }
//
//     if(*str == '.') str++;
//
//     if(is_digit(*str))
//         ret_nan = FALSE;
//
//     while(is_digit(*str)) {
//         hlp = d*10 + *(str++) - '0';
//         if(d>MAXLONGLONG/10 || hlp<0)
//             break;
//
//         d = hlp;
//         exp--;
//     }
//     while(is_digit(*str))
//         str++;
//
//     if(*str && !ret_nan && (*str=='e' || *str=='E')) {
//         int sign = 1, e = 0;
//
//         str++;
//         if(*str == '+')
//             str++;
//         else if(*str == '-') {
//             sign = -1;
//             str++;
//         }
//
//         while(is_digit(*str)) {
//             if(e>INT_MAX/10 || (e = e*10 + *str++ - '0')<0)
//                 e = INT_MAX;
//         }
//         e *= sign;
//
//         if(exp<0 && e<0 && exp+e>0) exp = INT_MIN;
//         else if(exp>0 && e>0 && exp+e<0) exp = INT_MAX;
//         else exp += e;
//     }
//
//     jsstr_release(val_str);
//
//     if(ret_nan) {
//         if(r)
//             *r = jsval_number(NAN);
//         return S_OK;
//     }
//
//     if(!positive)
//         d = -d;
//     if(r)
//         *r = jsval_number(exp>0 ? d*pow(10, exp) : d/pow(10, -exp));
//     return S_OK;
// }
//
//
//
// static inline __attribute__((always_inline)) int hex_to_int(WCHAR wch) {
//
//
//
//
//
//
//     if(towupper(wch)>='A' && towupper(wch)<='F') return towupper(wch)-'A'+10;
//     if(is_digit(wch)) return wch-'0';
//     return -1;
// }
//
// static HRESULT JSGlobal_unescape(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsstr_t *ret_str, *str;
//     const WCHAR *ptr, *buf;
//     DWORD len = 0;
//     WCHAR *ret;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_string(jsstr_undefined());
//         return S_OK;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &str, &buf);
//     if(FAILED(hres))
//         return hres;
//
//     for(ptr = buf; *ptr; ptr++) {
//         if(*ptr == '%') {
//             if(hex_to_int(*(ptr+1))!=-1 && hex_to_int(*(ptr+2))!=-1)
//                 ptr += 2;
//             else if(*(ptr+1)=='u' && hex_to_int(*(ptr+2))!=-1 && hex_to_int(*(ptr+3))!=-1
//                     && hex_to_int(*(ptr+4))!=-1 && hex_to_int(*(ptr+5))!=-1)
//                 ptr += 5;
//         }
//
//         len++;
//     }
//
//     ret_str = jsstr_alloc_buf(len, &ret);
//     if(!ret_str) {
//         jsstr_release(str);
//         return E_OUTOFMEMORY;
//     }
//
//     len = 0;
//     for(ptr = buf; *ptr; ptr++) {
//         if(*ptr == '%') {
//             if(hex_to_int(*(ptr+1))!=-1 && hex_to_int(*(ptr+2))!=-1) {
//                 ret[len] = (hex_to_int(*(ptr+1))<<4) + hex_to_int(*(ptr+2));
//                 ptr += 2;
//             }
//             else if(*(ptr+1)=='u' && hex_to_int(*(ptr+2))!=-1 && hex_to_int(*(ptr+3))!=-1
//                     && hex_to_int(*(ptr+4))!=-1 && hex_to_int(*(ptr+5))!=-1) {
//                 ret[len] = (hex_to_int(*(ptr+2))<<12) + (hex_to_int(*(ptr+3))<<8)
//                     + (hex_to_int(*(ptr+4))<<4) + hex_to_int(*(ptr+5));
//                 ptr += 5;
//             }
//             else
//                 ret[len] = *ptr;
//         }
//         else
//             ret[len] = *ptr;
//
//         len++;
//     }
//
//     jsstr_release(str);
//
//     if(r)
//         *r = jsval_string(ret_str);
//     else
//         jsstr_release(ret_str);
//     return S_OK;
// }
//
// static HRESULT JSGlobal_GetObject(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT JSGlobal_ScriptEngine(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//
//     if(r) {
//         jsstr_t *ret;
//
//         ret = jsstr_alloc(L"JScript");
//         if(!ret)
//             return E_OUTOFMEMORY;
//
//         *r = jsval_string(ret);
//     }
//
//     return S_OK;
// }
//
// static HRESULT JSGlobal_ScriptEngineMajorVersion(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//
//     if(r)
//         *r = jsval_number(JSCRIPT_MAJOR_VERSION as f64);
//     return S_OK;
// }
//
// static HRESULT JSGlobal_ScriptEngineMinorVersion(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//
//     if(r)
//         *r = jsval_number(JSCRIPT_MINOR_VERSION as f64);
//     return S_OK;
// }
//
// static HRESULT JSGlobal_ScriptEngineBuildVersion(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//
//     if(r)
//         *r = jsval_number(JSCRIPT_BUILD_VERSION as f64);
//     return S_OK;
// }
//
// static HRESULT JSGlobal_CollectGarbage(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return gc_run(ctx);
// }
//
// static HRESULT JSGlobal_encodeURI(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     const WCHAR *ptr, *uri;
//     jsstr_t *str, *ret;
//     DWORD len = 0, i;
//     char buf[4];
//     WCHAR *rptr;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_string(jsstr_undefined());
//         return S_OK;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &str, &uri);
//     if(FAILED(hres))
//         return hres;
//
//     for(ptr = uri; *ptr; ptr++) {
//         if(is_uri_unescaped(*ptr) || is_uri_reserved(*ptr) || *ptr == '#') {
//             len++;
//         }else {
//             i = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, ptr, 1, NULL, 0, NULL, NULL)*3;
//             if(!i) {
//                 jsstr_release(str);
//                 return JS_E_INVALID_URI_CHAR;
//             }
//
//             len += i;
//         }
//     }
//
//     ret = jsstr_alloc_buf(len, &rptr);
//     if(!ret) {
//         jsstr_release(str);
//         return E_OUTOFMEMORY;
//     }
//
//     for(ptr = uri; *ptr; ptr++) {
//         if(is_uri_unescaped(*ptr) || is_uri_reserved(*ptr) || *ptr == '#') {
//             *rptr++ = *ptr;
//         }else {
//             len = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, ptr, 1, buf, sizeof(buf), NULL, NULL);
//             for(i=0; i<len; i++) {
//                 *rptr++ = '%';
//                 *rptr++ = int_to_char((BYTE)buf[i] >> 4);
//                 *rptr++ = int_to_char(buf[i] & 0x0f);
//             }
//         }
//     }
//
//     TRACE("%s -> %s\n", debugstr_jsstr(str), debugstr_jsstr(ret));
//     jsstr_release(str);
//
//     if(r)
//         *r = jsval_string(ret);
//     else
//         jsstr_release(ret);
//     return S_OK;
// }
//
// static HRESULT JSGlobal_decodeURI(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     const WCHAR *ptr, *uri;
//     jsstr_t *str, *ret_str;
//     unsigned len = 0;
//     int i, val, res;
//     WCHAR *ret;
//     char buf[4];
//     WCHAR out;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_string(jsstr_undefined());
//         return S_OK;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &str, &uri);
//     if(FAILED(hres))
//         return hres;
//
//     for(ptr = uri; *ptr; ptr++) {
//         if(*ptr != '%') {
//             len++;
//         }else {
//             res = 0;
//             for(i=0; i<4; i++) {
//                 if(ptr[i*3]!='%' || hex_to_int(ptr[i*3+1])==-1 || (val=hex_to_int(ptr[i*3+2]))==-1)
//                     break;
//                 val += hex_to_int(ptr[i*3+1])<<4;
//                 buf[i] = val;
//
//                 res = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, buf, i+1, &out, 1);
//                 if(res)
//                     break;
//             }
//
//             if(!res) {
//                 jsstr_release(str);
//                 return JS_E_INVALID_URI_CODING;
//             }
//
//             ptr += i*3+2;
//             len++;
//         }
//     }
//
//     ret_str = jsstr_alloc_buf(len, &ret);
//     if(!ret_str) {
//         jsstr_release(str);
//         return E_OUTOFMEMORY;
//     }
//
//     for(ptr = uri; *ptr; ptr++) {
//         if(*ptr != '%') {
//             *ret++ = *ptr;
//         }else {
//             for(i=0; i<4; i++) {
//                 if(ptr[i*3]!='%' || hex_to_int(ptr[i*3+1])==-1 || (val=hex_to_int(ptr[i*3+2]))==-1)
//                     break;
//                 val += hex_to_int(ptr[i*3+1])<<4;
//                 buf[i] = val;
//
//                 res = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, buf, i+1, ret, 1);
//                 if(res)
//                     break;
//             }
//
//             ptr += i*3+2;
//             ret++;
//         }
//     }
//
//     TRACE("%s -> %s\n", debugstr_jsstr(str), debugstr_jsstr(ret_str));
//     jsstr_release(str);
//
//     if(r)
//         *r = jsval_string(ret_str);
//     else
//         jsstr_release(ret_str);
//     return S_OK;
// }
//
// static HRESULT JSGlobal_encodeURIComponent(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsstr_t *str, *ret_str;
//     char buf[4];
//     const WCHAR *ptr, *uri;
//     DWORD len = 0, size, i;
//     WCHAR *ret;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_string(jsstr_undefined());
//         return S_OK;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &str, &uri);
//     if(FAILED(hres))
//         return hres;
//
//     for(ptr = uri; *ptr; ptr++) {
//         if(is_uri_unescaped(*ptr))
//             len++;
//         else {
//             size = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, ptr, 1, NULL, 0, NULL, NULL);
//             if(!size) {
//                 jsstr_release(str);
//                 return JS_E_INVALID_URI_CHAR;
//             }
//             len += size*3;
//         }
//     }
//
//     ret_str = jsstr_alloc_buf(len, &ret);
//     if(!ret_str) {
//         jsstr_release(str);
//         return E_OUTOFMEMORY;
//     }
//
//     for(ptr = uri; *ptr; ptr++) {
//         if(is_uri_unescaped(*ptr)) {
//             *ret++ = *ptr;
//         }else {
//             size = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, ptr, 1, buf, sizeof(buf), NULL, NULL);
//             for(i=0; i<size; i++) {
//                 *ret++ = '%';
//                 *ret++ = int_to_char((BYTE)buf[i] >> 4);
//                 *ret++ = int_to_char(buf[i] & 0x0f);
//             }
//         }
//     }
//
//     jsstr_release(str);
//
//     if(r)
//         *r = jsval_string(ret_str);
//     else
//         jsstr_release(ret_str);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.1.3.2 */
// static HRESULT JSGlobal_decodeURIComponent(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     const WCHAR *ptr, *uri;
//     jsstr_t *str, *ret;
//     WCHAR *out_ptr;
//     DWORD len = 0;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_string(jsstr_undefined());
//         return S_OK;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &str, &uri);
//     if(FAILED(hres))
//         return hres;
//
//     ptr = uri;
//     while(*ptr) {
//         if(*ptr == '%') {
//             char octets[4];
//             unsigned char mask = 0x80;
//             int i, size, num_bytes = 0;
//             if(hex_to_int(*(ptr+1)) < 0 || hex_to_int(*(ptr+2)) < 0) {
//                 FIXME("Throw URIError: Invalid hex sequence\n");
//                 jsstr_release(str);
//                 return E_FAIL;
//             }
//             octets[0] = (hex_to_int(*(ptr+1)) << 4) + hex_to_int(*(ptr+2));
//             ptr += 3;
//             while(octets[0] & mask) {
//                 mask = mask >> 1;
//                 ++num_bytes;
//             }
//             if(num_bytes == 1 || num_bytes > 4) {
//                 FIXME("Throw URIError: Invalid initial UTF character\n");
//                 jsstr_release(str);
//                 return E_FAIL;
//             }
//             for(i = 1; i < num_bytes; ++i) {
//                 if(*ptr != '%'){
//                     FIXME("Throw URIError: Incomplete UTF sequence\n");
//                     jsstr_release(str);
//                     return E_FAIL;
//                 }
//                 if(hex_to_int(*(ptr+1)) < 0 || hex_to_int(*(ptr+2)) < 0) {
//                     FIXME("Throw URIError: Invalid hex sequence\n");
//                     jsstr_release(str);
//                     return E_FAIL;
//                 }
//                 octets[i] = (hex_to_int(*(ptr+1)) << 4) + hex_to_int(*(ptr+2));
//                 ptr += 3;
//             }
//             size = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, octets,
//                     num_bytes ? num_bytes : 1, NULL, 0);
//             if(size == 0) {
//                 FIXME("Throw URIError: Invalid UTF sequence\n");
//                 jsstr_release(str);
//                 return E_FAIL;
//             }
//             len += size;
//         }else {
//             ++ptr;
//             ++len;
//         }
//     }
//
//     ret = jsstr_alloc_buf(len, &out_ptr);
//     if(!ret) {
//         jsstr_release(str);
//         return E_OUTOFMEMORY;
//     }
//
//     ptr = uri;
//     while(*ptr) {
//         if(*ptr == '%') {
//             char octets[4];
//             unsigned char mask = 0x80;
//             int i, size, num_bytes = 0;
//             octets[0] = (hex_to_int(*(ptr+1)) << 4) + hex_to_int(*(ptr+2));
//             ptr += 3;
//             while(octets[0] & mask) {
//                 mask = mask >> 1;
//                 ++num_bytes;
//             }
//             for(i = 1; i < num_bytes; ++i) {
//                 octets[i] = (hex_to_int(*(ptr+1)) << 4) + hex_to_int(*(ptr+2));
//                 ptr += 3;
//             }
//             size = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, octets,
//                     num_bytes ? num_bytes : 1, out_ptr, len);
//             len -= size;
//             out_ptr += size;
//         }else {
//             *out_ptr++ = *ptr++;
//             --len;
//         }
//     }
//
//     jsstr_release(str);
//
//     if(r)
//         *r = jsval_string(ret);
//     else
//         jsstr_release(ret);
//     return S_OK;
// }
//
// static const builtin_prop_t JSGlobal_props[] = {
//     {L"CollectGarbage",            JSGlobal_CollectGarbage,            PROPF_METHOD},
//     {L"GetObject",                 JSGlobal_GetObject,                 PROPF_METHOD|2},
//     {L"ScriptEngine",              JSGlobal_ScriptEngine,              PROPF_METHOD},
//     {L"ScriptEngineBuildVersion",  JSGlobal_ScriptEngineBuildVersion,  PROPF_METHOD},
//     {L"ScriptEngineMajorVersion",  JSGlobal_ScriptEngineMajorVersion,  PROPF_METHOD},
//     {L"ScriptEngineMinorVersion",  JSGlobal_ScriptEngineMinorVersion,  PROPF_METHOD},
//     {L"decodeURI",                 JSGlobal_decodeURI,                 PROPF_METHOD|1},
//     {L"decodeURIComponent",        JSGlobal_decodeURIComponent,        PROPF_METHOD|1},
//     {L"encodeURI",                 JSGlobal_encodeURI,                 PROPF_METHOD|1},
//     {L"encodeURIComponent",        JSGlobal_encodeURIComponent,        PROPF_METHOD|1},
//     {L"escape",                    JSGlobal_escape,                    PROPF_METHOD|1},
//     {L"eval",                      JSGlobal_eval,                      PROPF_METHOD|1},
//     {L"isFinite",                  JSGlobal_isFinite,                  PROPF_METHOD|1},
//     {L"isNaN",                     JSGlobal_isNaN,                     PROPF_METHOD|1},
//     {L"parseFloat",                JSGlobal_parseFloat,                PROPF_METHOD|1},
//     {L"parseInt",                  JSGlobal_parseInt,                  PROPF_METHOD|2},
//     {L"unescape",                  JSGlobal_unescape,                  PROPF_METHOD|1}
// };
//
// static const builtin_info_t JSGlobal_info = {
//     .class     = JSCLASS_GLOBAL,
//     .props_cnt = ARRAY_SIZE(JSGlobal_props),
//     .props     = JSGlobal_props,
// };
//
// static HRESULT init_object_prototype_accessors(script_ctx_t *ctx, jsdisp_t *object_prototype)
// {
//     property_desc_t desc;
//     HRESULT hres = S_OK;
//
//     /* __proto__ is an actual accessor on native, despite being a builtin */
//     if(ctx->version >= SCRIPTLANGUAGEVERSION_ES6) {
//         desc.flags = PROPF_CONFIGURABLE;
//         desc.mask  = PROPF_CONFIGURABLE | PROPF_ENUMERABLE;
//         desc.explicit_getter = desc.explicit_setter = TRUE;
//         desc.explicit_value = FALSE;
//
//         hres = create_builtin_function(ctx, Object_get_proto_, NULL, NULL, PROPF_METHOD, NULL, &desc.getter);
//         if(SUCCEEDED(hres)) {
//             hres = create_builtin_function(ctx, Object_set_proto_, NULL, NULL, PROPF_METHOD|1, NULL, &desc.setter);
//             if(SUCCEEDED(hres)) {
//                 hres = jsdisp_define_property(object_prototype, L"__proto__", &desc);
//                 jsdisp_release(desc.setter);
//             }
//             jsdisp_release(desc.getter);
//         }
//     }
//     return hres;
// }
//
// static HRESULT init_constructors(script_ctx_t *ctx, jsdisp_t *object_prototype)
// {
//     HRESULT hres;
//
//     hres = init_function_constr(ctx, object_prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Function", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->function_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_object_constr(ctx, object_prototype, &ctx->object_constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Object", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->object_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_array_constr(ctx, object_prototype, &ctx->array_constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Array", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->array_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_bool_constr(ctx, object_prototype, &ctx->bool_constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Boolean", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->bool_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_date_constr(ctx, object_prototype, &ctx->date_constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Date", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->date_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_enumerator_constr(ctx, object_prototype, &ctx->enumerator_constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Enumerator", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->enumerator_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = init_error_constr(ctx, object_prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Error", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->error_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"EvalError", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->eval_error_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"RangeError", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->range_error_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"ReferenceError", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->reference_error_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"RegExpError", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->regexp_error_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"SyntaxError", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->syntax_error_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"TypeError", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->type_error_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"URIError", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->uri_error_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_number_constr(ctx, object_prototype, &ctx->number_constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Number", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->number_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_regexp_constr(ctx, object_prototype, &ctx->regexp_constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"RegExp", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->regexp_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_string_constr(ctx, object_prototype, &ctx->string_constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"String", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->string_constr));
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_vbarray_constr(ctx, object_prototype, &ctx->vbarray_constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"VBArray", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(ctx->vbarray_constr));
//     if(FAILED(hres))
//         return hres;
//
//     return S_OK;
// }
//
// HRESULT init_global(script_ctx_t *ctx)
// {
//     unsigned const_flags = ctx->version >= SCRIPTLANGUAGEVERSION_ES5 ? 0 : PROPF_WRITABLE;
//     jsdisp_t *math, *constr;
//     HRESULT hres;
//
//     if(ctx->global)
//         return S_OK;
//
//     hres = create_dispex(ctx, &JSGlobal_info, NULL, &ctx->global);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_object_prototype(ctx, &ctx->object_prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = init_constructors(ctx, ctx->object_prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = init_object_prototype_accessors(ctx, ctx->object_prototype);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_math(ctx, &math);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Math", PROPF_CONFIGURABLE | PROPF_WRITABLE, jsval_obj(math));
//     jsdisp_release(math);
//     if(FAILED(hres))
//         return hres;
//
//     if(ctx->version >= 2) {
//         jsdisp_t *json;
//
//         hres = create_json(ctx, &json);
//         if(FAILED(hres))
//             return hres;
//
//         hres = jsdisp_define_data_property(ctx->global, L"JSON", PROPF_CONFIGURABLE | PROPF_WRITABLE, jsval_obj(json));
//         jsdisp_release(json);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     hres = create_activex_constr(ctx, &constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"ActiveXObject", PROPF_CONFIGURABLE | PROPF_WRITABLE,
//                                        jsval_obj(constr));
//     jsdisp_release(constr);
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"undefined", const_flags, jsval_undefined());
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"NaN", const_flags, jsval_number(NAN));
//     if(FAILED(hres))
//         return hres;
//
//     hres = jsdisp_define_data_property(ctx->global, L"Infinity", const_flags, jsval_number(INFINITY));
//     if(FAILED(hres))
//         return hres;
//
//     hres = init_arraybuf_constructors(ctx);
//     if(FAILED(hres))
//         return hres;
//
//     return init_set_constructor(ctx);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
