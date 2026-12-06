// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::array::create_array;
use crate::jscript::jsregexp::create_regexp_var;
use crate::jscript::jsstr::jsstr_extract;
use crate::jscript::jsregexp::regexp_match_next;
use crate::jscript::jsregexp::regexp_string_match;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_3466E04CC3F8: [u16; 7] = [0x0053u16, 0x0054, 0x0052, 0x0049, 0x004B, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_3C7BAA1013CC: [u16; 6] = [0x0043u16, 0x004F, 0x004C, 0x004F, 0x0052, 0x0000];
pub static RUSTCONV_WSTR_46F83E3A0DCC: [u16; 2] = [0x0042u16, 0x0000];
pub static RUSTCONV_WSTR_55F60711A360: [u16; 4] = [0x0042u16, 0x0049, 0x0047, 0x0000];
pub static RUSTCONV_WSTR_5B0F7F262758: [u16; 5] = [0x0053u16, 0x0049, 0x005A, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_6CB5A8EC7215: [u16; 2] = [0x0049u16, 0x0000];
pub static RUSTCONV_WSTR_7516115D2E53: [u16; 5] = [0x0048u16, 0x0052, 0x0045, 0x0046, 0x0000];
pub static RUSTCONV_WSTR_8E3B6534467E: [u16; 3] = [0x0054u16, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_931AF68AF7C9: [u16; 6] = [0x0053u16, 0x004D, 0x0041, 0x004C, 0x004C, 0x0000];
pub static RUSTCONV_WSTR_93C8910194A5: [u16; 5] = [0x004Eu16, 0x0041, 0x004D, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_95A0E80D618E: [u16; 4] = [0x0053u16, 0x0055, 0x0042, 0x0000];
pub static RUSTCONV_WSTR_9FF502938D7D: [u16; 7] = [0x0053u16, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_A9825D8FC647: [u16; 5] = [0x0046u16, 0x004F, 0x004E, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_BCEE45D69D7B: [u16; 4] = [0x0053u16, 0x0055, 0x0050, 0x0000];
pub static RUSTCONV_WSTR_D7F7B1C3D883: [u16; 10] = [0x0075u16, 0x006E, 0x0064, 0x0065, 0x0066, 0x0069, 0x006E, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_DAAF62DE76F0: [u16; 2] = [0x0041u16, 0x0000];
pub static RUSTCONV_WSTR_DBEA652063D8: [u16; 6] = [0x0042u16, 0x004C, 0x0049, 0x004E, 0x004B, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_006F0A3D4EDE: [u16; 7] = [0x0073u16, 0x0065, 0x0061, 0x0072, 0x0063, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_13FB3B98961E: [u16; 7] = [0x0073u16, 0x0074, 0x0072, 0x0069, 0x006B, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_15677F562649: [u16; 10] = [0x0066u16, 0x006F, 0x006E, 0x0074, 0x0063, 0x006F, 0x006C, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_2059927DEC4D: [u16; 10] = [0x0073u16, 0x0075, 0x0062, 0x0073, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_2FB367DE6E4E: [u16; 5] = [0x0062u16, 0x006F, 0x006C, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_3E83CDE405B3: [u16; 14] = [
    0x006Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0065, 0x0043, 0x006F, 0x006D, 0x0070,
    0x0061, 0x0072, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_40885F568309: [u16; 12] = [
    0x0074u16, 0x006F, 0x004C, 0x006F, 0x0077, 0x0065, 0x0072, 0x0043, 0x0061, 0x0073,
    0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_420859C3812C: [u16; 7] = [0x0063u16, 0x0068, 0x0061, 0x0072, 0x0041, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_44EB30BDA1AD: [u16; 7] = [0x006Cu16, 0x0065, 0x006E, 0x0067, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_57702487950C: [u16; 11] = [
    0x0063u16, 0x0068, 0x0061, 0x0072, 0x0043, 0x006F, 0x0064, 0x0065, 0x0041, 0x0074,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_6721E2ADD346: [u16; 4] = [0x0073u16, 0x0075, 0x0062, 0x0000];
pub static RUSTCONV_C2R_WSTR_6CFB5992ADCC: [u16; 12] = [
    0x0074u16, 0x006F, 0x0055, 0x0070, 0x0070, 0x0065, 0x0072, 0x0043, 0x0061, 0x0073,
    0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_6DBD6CCF7018: [u16; 6] = [0x0073u16, 0x006C, 0x0069, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_71EF69F7B868: [u16; 18] = [
    0x0074u16, 0x006F, 0x004C, 0x006F, 0x0063, 0x0061, 0x006C, 0x0065, 0x0055, 0x0070,
    0x0070, 0x0065, 0x0072, 0x0043, 0x0061, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_743CF15147FD: [u16; 9] = [0x0066u16, 0x006F, 0x006E, 0x0074, 0x0073, 0x0069, 0x007A, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_7D189C20DD26: [u16; 7] = [0x0063u16, 0x006F, 0x006E, 0x0063, 0x0061, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_7EC0A0DB76DF: [u16; 6] = [0x006Du16, 0x0061, 0x0074, 0x0063, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_7F57A7B1B771: [u16; 6] = [0x0073u16, 0x0070, 0x006C, 0x0069, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_8AC03139DFE9: [u16; 6] = [0x0073u16, 0x006D, 0x0061, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_8DC34E6D02C8: [u16; 8] = [0x0076u16, 0x0061, 0x006C, 0x0075, 0x0065, 0x004F, 0x0066, 0x0000];
pub static RUSTCONV_C2R_WSTR_9126DF05ECED: [u16; 8] = [0x0072u16, 0x0065, 0x0070, 0x006C, 0x0061, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_9219CE8CC6E6: [u16; 4] = [0x0073u16, 0x0075, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_94BD87309DCA: [u16; 6] = [0x0066u16, 0x0069, 0x0078, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_967610027211: [u16; 12] = [
    0x006Cu16, 0x0061, 0x0073, 0x0074, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078, 0x004F,
    0x0066, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A9F2F2CBC4F4: [u16; 8] = [0x0069u16, 0x006E, 0x0064, 0x0065, 0x0078, 0x004F, 0x0066, 0x0000];
pub static RUSTCONV_C2R_WSTR_AE9F3535BA22: [u16; 7] = [0x0073u16, 0x0075, 0x0062, 0x0073, 0x0074, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_AF0DA409AE40: [u16; 5] = [0x006Cu16, 0x0069, 0x006E, 0x006B, 0x0000];
pub static RUSTCONV_C2R_WSTR_BA604A4F9B54: [u16; 9] = [0x0074u16, 0x006F, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_CA49BD7EADD6: [u16; 4] = [0x0062u16, 0x0069, 0x0067, 0x0000];
pub static RUSTCONV_C2R_WSTR_D059B52EE8D5: [u16; 5] = [0x0074u16, 0x0072, 0x0069, 0x006D, 0x0000];
pub static RUSTCONV_C2R_WSTR_D33A368666D3: [u16; 18] = [
    0x0074u16, 0x006F, 0x004C, 0x006F, 0x0063, 0x0061, 0x006C, 0x0065, 0x004C, 0x006F,
    0x0077, 0x0065, 0x0072, 0x0043, 0x0061, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E9D61E87E2C3: [u16; 7] = [0x0061u16, 0x006E, 0x0063, 0x0068, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_F3779F7E83F1: [u16; 13] = [
    0x0066u16, 0x0072, 0x006F, 0x006D, 0x0043, 0x0068, 0x0061, 0x0072, 0x0043, 0x006F,
    0x0064, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F666D476A3AE: [u16; 6] = [0x0062u16, 0x006C, 0x0069, 0x006E, 0x006B, 0x0000];
pub static RUSTCONV_C2R_WSTR_FD902BAC1E15: [u16; 8] = [0x0069u16, 0x0074, 0x0061, 0x006C, 0x0069, 0x0063, 0x0073, 0x0000];

static mut String_props: [builtin_prop_t; 34] = unsafe {
    [
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_E9D61E87E2C3.as_ptr() as *const WCHAR,
            invoke: Some(
                String_anchor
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
            name: RUSTCONV_C2R_WSTR_CA49BD7EADD6.as_ptr() as *const WCHAR,
            invoke: Some(
                String_big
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
            name: RUSTCONV_C2R_WSTR_F666D476A3AE.as_ptr() as *const WCHAR,
            invoke: Some(
                String_blink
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
            name: RUSTCONV_C2R_WSTR_2FB367DE6E4E.as_ptr() as *const WCHAR,
            invoke: Some(
                String_bold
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
            name: RUSTCONV_C2R_WSTR_420859C3812C.as_ptr() as *const WCHAR,
            invoke: Some(
                String_charAt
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
            name: RUSTCONV_C2R_WSTR_57702487950C.as_ptr() as *const WCHAR,
            invoke: Some(
                String_charCodeAt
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
            name: RUSTCONV_C2R_WSTR_7D189C20DD26.as_ptr() as *const WCHAR,
            invoke: Some(
                String_concat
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
            name: RUSTCONV_C2R_WSTR_94BD87309DCA.as_ptr() as *const WCHAR,
            invoke: Some(
                String_fixed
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
            name: RUSTCONV_C2R_WSTR_15677F562649.as_ptr() as *const WCHAR,
            invoke: Some(
                String_fontcolor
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
            name: RUSTCONV_C2R_WSTR_743CF15147FD.as_ptr() as *const WCHAR,
            invoke: Some(
                String_fontsize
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
            name: RUSTCONV_C2R_WSTR_A9F2F2CBC4F4.as_ptr() as *const WCHAR,
            invoke: Some(
                String_indexOf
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
            name: RUSTCONV_C2R_WSTR_FD902BAC1E15.as_ptr() as *const WCHAR,
            invoke: Some(
                String_italics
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
            name: RUSTCONV_C2R_WSTR_967610027211.as_ptr() as *const WCHAR,
            invoke: Some(
                String_lastIndexOf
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
            name: RUSTCONV_C2R_WSTR_44EB30BDA1AD.as_ptr() as *const WCHAR,
            invoke: None,
            flags: 0 as DWORD,
            getter: Some(
                String_get_length
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        *mut jsdisp_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_AF0DA409AE40.as_ptr() as *const WCHAR,
            invoke: Some(
                String_link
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
            name: RUSTCONV_C2R_WSTR_3E83CDE405B3.as_ptr() as *const WCHAR,
            invoke: Some(
                String_localeCompare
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
            name: RUSTCONV_C2R_WSTR_7EC0A0DB76DF.as_ptr() as *const WCHAR,
            invoke: Some(
                String_match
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
            name: RUSTCONV_C2R_WSTR_9126DF05ECED.as_ptr() as *const WCHAR,
            invoke: Some(
                String_replace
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
            name: RUSTCONV_C2R_WSTR_006F0A3D4EDE.as_ptr() as *const WCHAR,
            invoke: Some(
                String_search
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
                String_slice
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
            name: RUSTCONV_C2R_WSTR_8AC03139DFE9.as_ptr() as *const WCHAR,
            invoke: Some(
                String_small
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
            name: RUSTCONV_C2R_WSTR_7F57A7B1B771.as_ptr() as *const WCHAR,
            invoke: Some(
                String_split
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
            name: RUSTCONV_C2R_WSTR_13FB3B98961E.as_ptr() as *const WCHAR,
            invoke: Some(
                String_strike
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
            name: RUSTCONV_C2R_WSTR_6721E2ADD346.as_ptr() as *const WCHAR,
            invoke: Some(
                String_sub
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
            name: RUSTCONV_C2R_WSTR_AE9F3535BA22.as_ptr() as *const WCHAR,
            invoke: Some(
                String_substr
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
            name: RUSTCONV_C2R_WSTR_2059927DEC4D.as_ptr() as *const WCHAR,
            invoke: Some(
                String_substring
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
            name: RUSTCONV_C2R_WSTR_9219CE8CC6E6.as_ptr() as *const WCHAR,
            invoke: Some(
                String_sup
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
            name: RUSTCONV_C2R_WSTR_D33A368666D3.as_ptr() as *const WCHAR,
            invoke: Some(
                String_toLocaleLowerCase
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
            name: RUSTCONV_C2R_WSTR_71EF69F7B868.as_ptr() as *const WCHAR,
            invoke: Some(
                String_toLocaleUpperCase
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
            name: RUSTCONV_C2R_WSTR_40885F568309.as_ptr() as *const WCHAR,
            invoke: Some(
                String_toLowerCase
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
                String_toString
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
            name: RUSTCONV_C2R_WSTR_6CFB5992ADCC.as_ptr() as *const WCHAR,
            invoke: Some(
                String_toUpperCase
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
            name: RUSTCONV_C2R_WSTR_D059B52EE8D5.as_ptr() as *const WCHAR,
            invoke: Some(
                String_trim
                    as unsafe extern "C" fn(
                        *mut script_ctx_t,
                        jsval_t,
                        WORD,
                        ::core::ffi::c_uint,
                        *mut jsval_t,
                        *mut jsval_t,
                    ) -> HRESULT,
            ),
            flags: (PROPF_ES5 | PROPF_METHOD) as DWORD,
            getter: None,
            setter: None,
        },
        builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_8DC34E6D02C8.as_ptr() as *const WCHAR,
            invoke: Some(
                String_valueOf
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

static mut String_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_STRING,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 34]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const String_props as *const builtin_prop_t,
        destructor: Some(String_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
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

static mut StringInst_props: [builtin_prop_t; 1] = unsafe {
    [builtin_prop_t {
        name: RUSTCONV_C2R_WSTR_44EB30BDA1AD.as_ptr() as *const WCHAR,
        invoke: None,
        flags: 0 as DWORD,
        getter: Some(
            String_get_length
                as unsafe extern "C" fn(*mut script_ctx_t, *mut jsdisp_t, *mut jsval_t) -> HRESULT,
        ),
        setter: None,
    }]
};

static mut StringInst_info: builtin_info_t = builtin_info_t {
        class: JSCLASS_STRING,
        call: None,
        props_cnt: (::core::mem::size_of::<[builtin_prop_t; 1]>() as usize)
            .wrapping_div(::core::mem::size_of::<builtin_prop_t>() as usize)
            as DWORD,
        props: &raw const StringInst_props as *const builtin_prop_t,
        destructor: Some(String_destructor as unsafe extern "C" fn(*mut jsdisp_t) -> ()),
        addref: None,
        release: None,
        on_put: None,
        lookup_prop: Some(
            String_lookup_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    *const WCHAR,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        next_prop: Some(
            String_next_prop
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    *mut property_info,
                ) -> HRESULT,
        ),
        prop_get: Some(
            String_prop_get
                as unsafe extern "C" fn(
                    *mut jsdisp_t,
                    ::core::ffi::c_uint,
                    *mut jsval_t,
                ) -> HRESULT,
        ),
        prop_put: None,
        prop_delete: None,
        prop_config: None,
        to_string: None,
        gc_traverse: None,
    };

static mut StringConstr_props: [builtin_prop_t; 1] = unsafe {
    [builtin_prop_t {
        name: RUSTCONV_C2R_WSTR_F3779F7E83F1.as_ptr() as *const WCHAR,
        invoke: Some(
            StringConstr_fromCharCode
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

static mut StringConstr_info: builtin_info_t = builtin_info_t {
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
        props: &raw const StringConstr_props as *const builtin_prop_t,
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
pub struct StringInstance {
    pub dispex: jsdisp_t,
    pub str_: *mut jsstr_t,
}

pub type PStringInstance = *mut StringInstance;

#[repr(C)]
pub struct strbuf_t {
    pub buf: *mut WCHAR,
    pub size: DWORD,
    pub len: DWORD,
}

pub type Pstrbuf_t = *mut strbuf_t;
unsafe extern "C" fn string_from_jsdisp(jsdisp: *mut jsdisp_t) -> *mut StringInstance {
    CONTAINING_RECORD!(jsdisp, StringInstance, dispex)
}
unsafe extern "C" fn string_this(vthis: jsval_t) -> *mut StringInstance {
    let jsdisp: *mut jsdisp_t = if is_object_instance(vthis) != 0 {
        to_jsdisp(get_object(vthis))
    } else {
        core::ptr::null_mut()
    };
    if !jsdisp.is_null() && is_class(jsdisp, JSCLASS_STRING) != 0 {
        string_from_jsdisp(jsdisp)
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn get_string_val(ctx: *mut script_ctx_t, vthis: jsval_t, val: *mut *mut jsstr_t) -> HRESULT {
    let mut string: *mut StringInstance = core::ptr::null_mut::<StringInstance>();
    if (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD
        && (is_undefined(vthis) != 0 || is_null(vthis) != 0)
    {
        return JS_E_OBJECT_EXPECTED;
    }
    string = string_this(vthis);
    if !string.is_null() {
        *val = jsstr_addref((*string).str_);
        return S_OK;
    }
    return to_string(ctx, vthis, val);
}
unsafe extern "C" fn get_string_flat_val(ctx: *mut script_ctx_t, vthis: jsval_t, jsval: *mut *mut jsstr_t, val: *mut *const WCHAR) -> HRESULT {
    let mut hres: HRESULT;

    hres = get_string_val(ctx, vthis, jsval);
    if hres < 0 {
        return hres;
    }

    *val = jsstr_flatten(*jsval);
    if !(*val).is_null() {
        return S_OK;
    }

    jsstr_release(*jsval);
    return E_OUTOFMEMORY;
}
unsafe extern "C" fn String_get_length(ctx: *mut script_ctx_t, jsthis: *mut jsdisp_t, r: *mut jsval_t) -> HRESULT {
    let string: *mut StringInstance = string_from_jsdisp(jsthis);
    *r = jsval_number(jsstr_length((*string).str_) as f64);
    return S_OK;
}
unsafe extern "C" fn stringobj_to_string(vthis: jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut string: *mut StringInstance;

    string = string_this(vthis);
    if string.is_null() {
        WARN!("this is not a string object\n");
        return E_FAIL;
    }

    if !r.is_null() {
        *r = jsval_string(jsstr_addref((*string).str_));
    }
    S_OK
}
unsafe extern "C" fn String_toString(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return stringobj_to_string(vthis, r);
}
unsafe extern "C" fn String_valueOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    stringobj_to_string(vthis, r)
}
unsafe extern "C" fn do_attributeless_tag_format(ctx: *mut script_ctx_t, vthis: jsval_t, r: *mut jsval_t, tagname: *const WCHAR) -> HRESULT {
    let mut tagname_len: ::core::ffi::c_uint = 0;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut ret: *mut jsstr_t = core::ptr::null_mut();
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_string_val(ctx, vthis, &raw mut str);
    if hres < 0 {
        return hres;
    }

    if r.is_null() {
        jsstr_release(str);
        return S_OK;
    }

    tagname_len = lstrlenW(tagname) as ::core::ffi::c_uint;

    ret = jsstr_alloc_buf(
        (jsstr_length(str) as ::core::ffi::c_uint)
            .wrapping_add(2u32.wrapping_mul(tagname_len))
            .wrapping_add(5),
        &raw mut ptr,
    );
    if ret.is_null() {
        jsstr_release(str);
        return E_OUTOFMEMORY;
    }

    *ptr = '<' as WCHAR;
    ptr = ptr.offset(1);
    memcpy(
        ptr as *mut ::core::ffi::c_void,
        tagname as *const ::core::ffi::c_void,
        (tagname_len as usize) * core::mem::size_of::<WCHAR>(),
    );
    ptr = ptr.offset(tagname_len as isize);
    *ptr = '>' as WCHAR;
    ptr = ptr.offset(1);

    ptr = ptr.offset(jsstr_flush(str, ptr) as isize);
    jsstr_release(str);

    *ptr = '<' as WCHAR;
    ptr = ptr.offset(1);
    *ptr = '/' as WCHAR;
    ptr = ptr.offset(1);
    memcpy(
        ptr as *mut ::core::ffi::c_void,
        tagname as *const ::core::ffi::c_void,
        (tagname_len as usize) * core::mem::size_of::<WCHAR>(),
    );
    ptr = ptr.offset(tagname_len as isize);
    *ptr = '>' as WCHAR;

    *r = jsval_string(ret);
    return S_OK;
}
unsafe extern "C" fn do_attribute_tag_format(ctx: *mut script_ctx_t, vthis: jsval_t, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t, tagname: *const WCHAR, attrname: *const WCHAR) -> HRESULT {
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut attr_value: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_string_val(ctx, vthis, &raw mut str);
    if (hres) < 0 {
        return hres;
    }

    if argc != 0 {
        hres = to_string(ctx, *argv.add(0 as usize), &raw mut attr_value);
        if (hres) < 0 {
            jsstr_release(str);
            return hres;
        }
    } else {
        attr_value = jsstr_undefined();
    }

    if !r.is_null() {
        let attrname_len: ::core::ffi::c_uint = lstrlenW(attrname) as ::core::ffi::c_uint;
        let tagname_len: ::core::ffi::c_uint = lstrlenW(tagname) as ::core::ffi::c_uint;
        let mut ret: *mut jsstr_t;
        let mut ptr: *mut WCHAR = core::ptr::null_mut();

        ret = jsstr_alloc_buf(
            (2 as ::core::ffi::c_uint)
                .wrapping_mul(tagname_len)
                .wrapping_add(attrname_len)
                .wrapping_add(jsstr_length(attr_value) as ::core::ffi::c_uint)
                .wrapping_add(jsstr_length(str) as ::core::ffi::c_uint)
                .wrapping_add(9 as ::core::ffi::c_uint),
            &raw mut ptr,
        );
        if !ret.is_null() {
            *ptr = '<' as u16;
            ptr = ptr.add(1);
            memcpy(
                ptr as *mut ::core::ffi::c_void,
                tagname as *const ::core::ffi::c_void,
                (tagname_len as usize) * core::mem::size_of::<WCHAR>(),
            );
            ptr = ptr.add(tagname_len as usize);
            *ptr = ' ' as u16;
            ptr = ptr.add(1);
            memcpy(
                ptr as *mut ::core::ffi::c_void,
                attrname as *const ::core::ffi::c_void,
                (attrname_len as usize) * core::mem::size_of::<WCHAR>(),
            );
            ptr = ptr.add(attrname_len as usize);
            *ptr = '=' as u16;
            ptr = ptr.add(1);
            *ptr = '"' as u16;
            ptr = ptr.add(1);
            ptr = ptr.add(jsstr_flush(attr_value, ptr) as usize);
            *ptr = '"' as u16;
            ptr = ptr.add(1);
            *ptr = '>' as u16;
            ptr = ptr.add(1);
            ptr = ptr.add(jsstr_flush(str, ptr) as usize);

            *ptr = '<' as u16;
            ptr = ptr.add(1);
            *ptr = '/' as u16;
            ptr = ptr.add(1);
            memcpy(
                ptr as *mut ::core::ffi::c_void,
                tagname as *const ::core::ffi::c_void,
                (tagname_len as usize) * core::mem::size_of::<WCHAR>(),
            );
            ptr = ptr.add(tagname_len as usize);
            *ptr = '>' as u16;

            *r = jsval_string(ret);
        } else {
            hres = E_OUTOFMEMORY;
        }
    }

    jsstr_release(attr_value);
    jsstr_release(str);
    hres
}
unsafe extern "C" fn String_anchor(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attribute_tag_format(ctx, vthis, argc, argv, r, RUSTCONV_WSTR_DAAF62DE76F0.as_ptr(), RUSTCONV_WSTR_93C8910194A5.as_ptr());
}
unsafe extern "C" fn String_big(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attributeless_tag_format(ctx, vthis, r, RUSTCONV_WSTR_55F60711A360.as_ptr());
}
unsafe extern "C" fn String_blink(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attributeless_tag_format(ctx, vthis, r, RUSTCONV_WSTR_DBEA652063D8.as_ptr());
}
unsafe extern "C" fn String_bold(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attributeless_tag_format(ctx, vthis, r, RUSTCONV_WSTR_46F83E3A0DCC.as_ptr());
}
unsafe extern "C" fn String_charAt(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut ret: *mut jsstr_t;
    let mut pos: INT = 0 as INT;
    let mut hres: HRESULT;

    hres = get_string_val(ctx, vthis, &raw mut str);
    if hres < 0 as HRESULT {
        return hres;
    }

    if argc != 0 {
        let mut d: f64 = 0.0;

        hres = to_integer(ctx, *argv.offset(0 as isize), &raw mut d);
        if hres < 0 as HRESULT {
            jsstr_release(str);
            return hres;
        }
        pos = if is_int32(d) != 0 {
            d as INT
        } else {
            -(1 as INT)
        };
    }

    if r.is_null() {
        jsstr_release(str);
        return S_OK;
    }

    if (0 as INT) <= pos && (pos as core::ffi::c_uint) < jsstr_length(str) {
        ret = jsstr_substr(str, pos as core::ffi::c_uint, 1 as core::ffi::c_uint);
        if ret.is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        ret = jsstr_empty();
    }

    *r = jsval_string(ret);
    return S_OK;
}
unsafe extern "C" fn String_charCodeAt(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut idx: DWORD = 0;
    let mut hres: HRESULT;

    hres = get_string_val(ctx, vthis, &mut str);
    if hres < 0 {
        return hres;
    }

    if argc > 0 {
        let mut d: f64 = 0.0;

        hres = to_integer(ctx, *argv.add(0 as usize), &mut d);
        if hres < 0 {
            jsstr_release(str);
            return hres;
        }

        if is_int32(d) == 0 || d < 0.0 || d >= jsstr_length(str) as f64 {
            jsstr_release(str);
            if !r.is_null() {
                *r = jsval_number(NAN);
            }
            return S_OK;
        }

        idx = d as DWORD;
    }

    if !r.is_null() {
        let mut c: WCHAR = 0;
        jsstr_extract(str, idx as ::core::ffi::c_uint, 1, &mut c);
        *r = jsval_number(c as f64);
    }

    jsstr_release(str);
    return S_OK;
}
unsafe extern "C" fn String_concat(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut ret: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut hres: HRESULT = 0;

    hres = get_string_val(ctx, vthis, &raw mut str);
    if hres < 0 {
        return hres;
    }

    match argc {
        0 => {
            ret = str;
        }
        1 => {
            let mut arg_str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();

            hres = to_string(ctx, *argv.offset(0 as isize), &raw mut arg_str);
            if hres < 0 {
                jsstr_release(str);
                return hres;
            }

            ret = jsstr_concat(str, arg_str);
            jsstr_release(str);
            if ret.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        _ => {
            let str_cnt: ::core::ffi::c_uint = argc.wrapping_add(1);
            let mut len: ::core::ffi::c_uint = 0;
            let mut i: ::core::ffi::c_uint = 0;
            let mut strs: *mut *mut jsstr_t = core::ptr::null_mut::<*mut jsstr_t>();
            let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

            strs = calloc((str_cnt as size_t) as _, (::core::mem::size_of::<*mut jsstr_t>() as size_t) as _) as *mut *mut jsstr_t;
            if strs.is_null() {
                jsstr_release(str);
                return E_OUTOFMEMORY;
            }

            *strs.offset(0 as isize) = str;
            i = 0;
            while i < argc {
                hres = to_string(ctx, *argv.offset(i as isize), strs.offset(i as isize).offset(1 as isize));
                if hres < 0 {
                    break;
                }
                i = i.wrapping_add(1);
            }

            if hres >= 0 {
                i = 0;
                while i < str_cnt {
                    len = len.wrapping_add(jsstr_length(*strs.offset(i as isize)));
                    if len > JSSTR_MAX_LENGTH {
                        hres = E_OUTOFMEMORY;
                        break;
                    } else {
                        i = i.wrapping_add(1);
                    }
                }

                if hres >= 0 {
                    ret = jsstr_alloc_buf(len, &raw mut ptr);
                    if !ret.is_null() {
                        i = 0;
                        while i < str_cnt {
                            ptr = ptr.offset(jsstr_flush(*strs.offset(i as isize), ptr) as isize);
                            i = i.wrapping_add(1);
                        }
                    } else {
                        hres = E_OUTOFMEMORY;
                    }
                }
            }

            loop {
                let fresh = i;
                i = i.wrapping_sub(1);
                if fresh == 0 {
                    break;
                }
                jsstr_release(*strs.offset(i as isize));
            }
            free(strs as *mut ::core::ffi::c_void);
            if hres < 0 {
                return hres;
            }
        }
    }

    if !r.is_null() {
        *r = jsval_string(ret);
    } else {
        jsstr_release(ret);
    }
    return S_OK;
}
unsafe extern "C" fn String_fixed(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attributeless_tag_format(ctx, vthis, r, RUSTCONV_WSTR_8E3B6534467E.as_ptr());
}
unsafe extern "C" fn String_fontcolor(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attribute_tag_format(ctx, vthis, argc, argv, r, RUSTCONV_WSTR_A9825D8FC647.as_ptr(), RUSTCONV_WSTR_3C7BAA1013CC.as_ptr());
}
unsafe extern "C" fn String_fontsize(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attribute_tag_format(ctx, vthis, argc, argv, r, RUSTCONV_WSTR_A9825D8FC647.as_ptr(), RUSTCONV_WSTR_5B0F7F262758.as_ptr());
}
unsafe extern "C" fn String_indexOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let _ = flags;
    let mut pos: core::ffi::c_uint = 0;
    let mut search_len: core::ffi::c_uint = 0;
    let mut length: core::ffi::c_uint = 0;
    let mut search_jsstr: *mut jsstr_t = core::ptr::null_mut();
    let mut jsstr: *mut jsstr_t = core::ptr::null_mut();
    let mut search_str: *const WCHAR = core::ptr::null();
    let mut str: *const WCHAR = core::ptr::null();
    let mut ret: INT = -1;
    let mut hres: HRESULT;

    hres = get_string_flat_val(ctx, vthis, &mut jsstr, &mut str);
    if hres < 0 {
        return hres;
    }

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(-1.0);
        }
        jsstr_release(jsstr);
        return S_OK;
    }

    hres = to_flat_string(ctx, *argv.offset(0 as isize), &mut search_jsstr, &mut search_str);
    if hres < 0 {
        jsstr_release(jsstr);
        return hres;
    }

    search_len = jsstr_length(search_jsstr);
    length = jsstr_length(jsstr);

    if argc >= 2 {
        let mut d: f64 = 0.0;

        hres = to_integer(ctx, *argv.offset(1 as isize), &mut d);
        if hres >= 0 && d > 0.0 {
            pos = (if is_int32(d) != 0 {
                min!(length as f64, d)
            } else {
                length as f64
            }) as core::ffi::c_uint;
        }
    }

    if hres >= 0 && length >= search_len {
        let end: *const WCHAR = str.offset(length as isize).offset(-(search_len as isize));
        let mut ptr: *const WCHAR;

        ptr = str.offset(pos as isize);
        while ptr <= end {
            if memcmp(
                ptr as *const core::ffi::c_void,
                search_str as *const core::ffi::c_void,
                (search_len as usize) * core::mem::size_of::<WCHAR>(),
            ) == 0
            {
                ret = ptr.offset_from(str) as INT;
                break;
            }
            ptr = ptr.offset(1);
        }
    }

    jsstr_release(search_jsstr);
    jsstr_release(jsstr);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(ret as f64);
    }
    return S_OK;
}
unsafe extern "C" fn String_italics(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attributeless_tag_format(ctx, vthis, r, RUSTCONV_WSTR_6CB5A8EC7215.as_ptr());
}
unsafe extern "C" fn String_lastIndexOf(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut pos: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut search_len: ::core::ffi::c_uint = 0;
    let mut length: ::core::ffi::c_uint = 0;
    let mut search_jsstr: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut jsstr: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut search_str: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut str: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut ret: INT = -(1 as INT);
    let mut hres: HRESULT;

    hres = get_string_flat_val(ctx, vthis, &raw mut jsstr, &raw mut str);
    if hres < 0 as HRESULT {
        return hres;
    }

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_number(-(1 as ::core::ffi::c_int) as ::core::ffi::c_double);
        }
        jsstr_release(jsstr);
        return S_OK as HRESULT;
    }

    hres = to_flat_string(
        ctx,
        *argv.offset(0 as isize),
        &raw mut search_jsstr,
        &raw mut search_str,
    );
    if hres < 0 as HRESULT {
        jsstr_release(jsstr);
        return hres;
    }

    search_len = jsstr_length(search_jsstr);
    length = jsstr_length(jsstr);

    if argc >= 2 as ::core::ffi::c_uint {
        let mut d: ::core::ffi::c_double = 0.;

        hres = to_integer(ctx, *argv.offset(1 as isize), &raw mut d);
        if hres >= 0 as HRESULT && d > 0 as ::core::ffi::c_double {
            pos = (if is_int32(d) != 0 {
                min!(length as ::core::ffi::c_double, d)
            } else {
                length as ::core::ffi::c_double
            }) as ::core::ffi::c_uint;
        }
    } else {
        pos = length;
    }

    if hres >= 0 as HRESULT && length >= search_len {
        let mut ptr: *const WCHAR;

        ptr = str.offset(min!(pos, length.wrapping_sub(search_len)) as isize);
        while ptr >= str {
            if memcmp(
                ptr as *const ::core::ffi::c_void,
                search_str as *const ::core::ffi::c_void,
                (search_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) == 0
            {
                ret = ptr.offset_from(str) as ::core::ffi::c_longlong as INT;
                break;
            } else {
                ptr = ptr.wrapping_sub(1);
            }
        }
    }

    jsstr_release(search_jsstr);
    jsstr_release(jsstr);
    if hres < 0 as HRESULT {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number(ret as ::core::ffi::c_double);
    }
    return S_OK as HRESULT;
}
unsafe extern "C" fn String_link(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let _ = flags;
    return do_attribute_tag_format(ctx, vthis, argc, argv, r, RUSTCONV_WSTR_DAAF62DE76F0.as_ptr(), RUSTCONV_WSTR_7516115D2E53.as_ptr());
}
unsafe extern "C" fn String_match(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut regexp: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("\n");
    if argc == 0 {
        if !r.is_null() {
            *r = jsval_null();
        }
        return S_OK;
    }
    if is_object_instance(*argv.offset(0 as isize)) != 0 {
        regexp = iface_to_jsdisp(get_object(
            *argv.offset(0 as isize),
        ));
        if !regexp.is_null() && is_class(regexp, JSCLASS_REGEXP) == 0 {
            jsdisp_release(regexp);
            regexp = core::ptr::null_mut::<jsdisp_t>();
        }
    }
    if regexp.is_null() {
        let mut match_str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
        hres = to_string(
            ctx,
            *argv.offset(0 as isize),
            &raw mut match_str,
        );
        if hres < 0 {
            return hres;
        }
        hres = create_regexp(
            ctx,
            match_str,
            0 as DWORD,
            &raw mut regexp,
        );
        jsstr_release(match_str);
        if hres < 0 {
            return hres;
        }
    }
    hres = get_string_val(ctx, vthis, &raw mut str);
    if hres >= 0 {
        hres = regexp_string_match(ctx, regexp, str, r);
    }
    jsdisp_release(regexp);
    jsstr_release(str);
    return hres;
}
unsafe extern "C" fn strbuf_ensure_size(buf: *mut strbuf_t, len: ::core::ffi::c_uint) -> BOOL {
    let mut new_buf: *mut WCHAR;
    let mut new_size: DWORD;
    if len as DWORD <= (*buf).size {
        return (TRUE) as BOOL;
    }
    new_size = if (*buf).size != 0 {
        (*buf).size << 1
    } else {
        16
    };
    if new_size < len as DWORD {
        new_size = len as DWORD;
    }
    new_buf = realloc(
        (*buf).buf as *mut ::core::ffi::c_void,
        (new_size as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if new_buf.is_null() {
        return (FALSE) as BOOL;
    }
    (*buf).buf = new_buf;
    (*buf).size = new_size;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn strbuf_append(buf: *mut strbuf_t, str: *const WCHAR, len: DWORD) -> HRESULT {
    if len == 0 {
        return S_OK;
    }

    if strbuf_ensure_size(buf, (*buf).len.wrapping_add(len) as ::core::ffi::c_uint) == 0 {
        return E_OUTOFMEMORY;
    }

    memcpy(
        (*buf).buf.offset((*buf).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    (*buf).len = (*buf).len.wrapping_add(len);
    return S_OK;
}
unsafe extern "C" fn strbuf_append_jsstr(buf: *mut strbuf_t, str: *mut jsstr_t) -> HRESULT {
    if strbuf_ensure_size(buf, (*buf).len.wrapping_add(jsstr_length(str) as DWORD) as ::core::ffi::c_uint) == 0 {
        return E_OUTOFMEMORY;
    }

    jsstr_flush(str, (*buf).buf.offset((*buf).len as isize));
    (*buf).len = (*buf).len.wrapping_add(jsstr_length(str) as DWORD);
    return S_OK;
}
unsafe extern "C" fn rep_call(ctx: *mut script_ctx_t, func: *mut jsdisp_t, jsstr: *mut jsstr_t, str: *const WCHAR, match_0: *mut match_state_t, ret: *mut *mut jsstr_t) -> HRESULT {
    let mut argv: *mut jsval_t = core::ptr::null_mut();
    let mut argc: core::ffi::c_uint;
    let mut val: jsval_t = core::mem::zeroed();
    let mut tmp_str: *mut jsstr_t = core::ptr::null_mut();
    let mut i: DWORD = 0;
    let mut hres: HRESULT = S_OK;

    argc = (*match_0).paren_count.wrapping_add(3) as core::ffi::c_uint;
    argv = calloc((argc as size_t) as _, (core::mem::size_of::<jsval_t>() as size_t) as _) as *mut jsval_t;
    if argv.is_null() {
        return E_OUTOFMEMORY;
    }

    tmp_str = jsstr_alloc_len(
        (*match_0).cp.offset(-((*match_0).match_len as isize)),
        (*match_0).match_len as core::ffi::c_uint,
    );
    if tmp_str.is_null() {
        hres = E_OUTOFMEMORY;
    }
    *argv.offset(0 as isize) = jsval_string(tmp_str);

    if hres >= 0 {
        i = 0;
        while i < (*match_0).paren_count {
            if (*(*match_0).parens.as_ptr().add(i as usize)).index != -(1 as ptrdiff_t) {
                tmp_str = jsstr_substr(
                    jsstr,
                    (*(*match_0).parens.as_ptr().add(i as usize)).index as core::ffi::c_uint,
                    (*(*match_0).parens.as_ptr().add(i as usize)).length as core::ffi::c_uint,
                );
            } else {
                tmp_str = jsstr_empty();
            }
            if tmp_str.is_null() {
                hres = E_OUTOFMEMORY;
                break;
            }
            *argv.offset(i.wrapping_add(1) as isize) = jsval_string(tmp_str);
            i = i.wrapping_add(1);
        }
    }

    if hres >= 0 {
        *argv.offset((*match_0).paren_count.wrapping_add(1) as isize) = jsval_number(
            (((*match_0).cp.offset_from(str) as core::ffi::c_longlong)
                - ((*match_0).match_len as core::ffi::c_longlong)) as core::ffi::c_double,
        );
        *argv.offset((*match_0).paren_count.wrapping_add(2) as isize) = jsval_string(jsstr);
    }

    if hres >= 0 {
        hres = jsdisp_call_value(
            func,
            jsval_undefined(),
            DISPATCH_METHOD as WORD,
            argc,
            argv,
            &mut val,
        );
    }

    i = 0;
    while i <= (*match_0).paren_count {
        jsstr_release(get_string(*argv.offset(i as isize)));
        i = i.wrapping_add(1);
    }
    free(argv as *mut core::ffi::c_void);

    if hres < 0 {
        return hres;
    }

    hres = to_string(ctx, val, ret);
    jsval_release(val);
    return hres;
}
unsafe extern "C" fn String_replace(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut str: *const WCHAR = core::ptr::null();
    let mut match_str: *const WCHAR = core::ptr::null();
    let mut rep_str: *const WCHAR = core::ptr::null();
    let mut rep_jsstr: *mut jsstr_t = core::ptr::null_mut();
    let mut match_jsstr: *mut jsstr_t = core::ptr::null_mut();
    let mut jsstr: *mut jsstr_t = core::ptr::null_mut();
    let mut rep_func: *mut jsdisp_t = core::ptr::null_mut();
    let mut regexp: *mut jsdisp_t = core::ptr::null_mut();
    let mut match_0: *mut match_state_t = core::ptr::null_mut();
    let mut last_match: match_state_t = core::mem::zeroed();
    let mut ret: strbuf_t = strbuf_t {
        buf: core::ptr::null_mut(),
        size: 0,
        len: 0,
    };
    let mut re_flags: DWORD = REM_NO_CTX_UPDATE | REM_ALLOC_RESULT;
    let mut rep_len: DWORD = 0;
    let mut hres: HRESULT = S_OK;

    hres = get_string_flat_val(ctx, vthis, &raw mut jsstr, &raw mut str);
    if hres < 0 {
        return hres;
    }

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_string(jsstr);
        } else {
            jsstr_release(jsstr);
        }
        return S_OK;
    }

    if is_object_instance(*argv.offset(0 as isize)) != 0 {
        regexp = iface_to_jsdisp(get_object(*argv.offset(0 as isize)));
        if !regexp.is_null() && is_class(regexp, JSCLASS_REGEXP) == 0 {
            jsdisp_release(regexp);
            regexp = core::ptr::null_mut();
        }
    }

    if regexp.is_null() {
        hres = to_flat_string(ctx, *argv.offset(0 as isize), &raw mut match_jsstr, &raw mut match_str);
        if hres < 0 {
            jsstr_release(jsstr);
            return hres;
        }
    }

    if argc >= 2 {
        if is_object_instance(*argv.offset(1 as isize)) != 0 {
            rep_func = iface_to_jsdisp(get_object(*argv.offset(1 as isize)));
            if !rep_func.is_null() && is_class(rep_func, JSCLASS_FUNCTION) == 0 {
                jsdisp_release(rep_func);
                rep_func = core::ptr::null_mut();
            }
        }

        if rep_func.is_null() {
            hres = to_flat_string(ctx, *argv.offset(1 as isize), &raw mut rep_jsstr, &raw mut rep_str);
            if hres >= 0 {
                rep_len = jsstr_length(rep_jsstr);
            }
        }
    }

    if hres >= 0 {
        let mut ecp: *const WCHAR = str;

        while 1 != 0 {
            if !regexp.is_null() {
                hres = regexp_match_next(ctx, regexp, re_flags, jsstr, &raw mut match_0);
                re_flags = (re_flags | REM_CHECK_GLOBAL) & (!REM_ALLOC_RESULT);

                if hres == S_FALSE {
                    hres = S_OK;
                    break;
                }
                if hres < 0 {
                    break;
                }

                last_match.cp = (*match_0).cp;
                last_match.match_len = (*match_0).match_len;
            } else {
                if (re_flags & REM_ALLOC_RESULT) != 0 {
                    re_flags &= !REM_ALLOC_RESULT;
                    match_0 = &raw mut last_match;
                    (*match_0).cp = str;
                }

                (*match_0).cp = wcsstr((*match_0).cp, match_str);
                if (*match_0).cp.is_null() {
                    break;
                }
                (*match_0).match_len = jsstr_length(match_jsstr);
                (*match_0).cp = (*match_0).cp.offset((*match_0).match_len as isize);
            }

            hres = strbuf_append(
                &raw mut ret,
                ecp,
                ((*match_0).cp.offset_from(ecp) as ::core::ffi::c_longlong
                    - (*match_0).match_len as ::core::ffi::c_longlong) as DWORD,
            );
            ecp = (*match_0).cp;
            if hres < 0 {
                break;
            }

            if !rep_func.is_null() {
                let mut cstr: *mut jsstr_t = core::ptr::null_mut();

                hres = rep_call(ctx, rep_func, jsstr, str, match_0, &raw mut cstr);
                if hres < 0 {
                    break;
                }

                hres = strbuf_append_jsstr(&raw mut ret, cstr);
                jsstr_release(cstr);
                if hres < 0 {
                    break;
                }
            } else if !rep_str.is_null() && !regexp.is_null() {
                let mut ptr: *const WCHAR = rep_str;
                let mut ptr2: *const WCHAR;

                loop {
                    ptr2 = wcschr(ptr, '$' as WCHAR);
                    if ptr2.is_null() {
                        break;
                    }

                    hres = strbuf_append(&raw mut ret, ptr, ptr2.offset_from(ptr) as ::core::ffi::c_longlong as DWORD);
                    if hres < 0 {
                        break;
                    }

                    match *ptr2.offset(1 as isize) as ::core::ffi::c_int {
                        36 => {
                            hres = strbuf_append(&raw mut ret, ptr2, 1);
                            ptr = ptr2.offset(2 as isize);
                        }
                        38 => {
                            hres = strbuf_append(
                                &raw mut ret,
                                (*match_0).cp.offset(-((*match_0).match_len as isize)),
                                (*match_0).match_len,
                            );
                            ptr = ptr2.offset(2 as isize);
                        }
                        96 => {
                            hres = strbuf_append(
                                &raw mut ret,
                                str,
                                ((*match_0).cp.offset_from(str) as ::core::ffi::c_longlong
                                    - (*match_0).match_len as ::core::ffi::c_longlong) as DWORD,
                            );
                            ptr = ptr2.offset(2 as isize);
                        }
                        39 => {
                            hres = strbuf_append(
                                &raw mut ret,
                                ecp,
                                (str.offset(jsstr_length(jsstr) as isize)).offset_from(ecp) as ::core::ffi::c_longlong as DWORD,
                            );
                            ptr = ptr2.offset(2 as isize);
                        }
                        _ => 'dflt: {
                            let mut idx: DWORD = 0;

                            if is_digit(*ptr2.offset(1 as isize)) == 0 {
                                hres = strbuf_append(&raw mut ret, ptr2, 1);
                                ptr = ptr2.offset(1 as isize);
                                break 'dflt;
                            }

                            idx = (*ptr2.offset(1 as isize) as ::core::ffi::c_int - '0' as ::core::ffi::c_int) as DWORD;
                            if is_digit(*ptr2.offset(2 as isize)) != 0
                                && idx.wrapping_mul(10).wrapping_add(
                                    (*ptr2.offset(2 as isize) as ::core::ffi::c_int - '0' as ::core::ffi::c_int) as DWORD,
                                ) <= (*match_0).paren_count
                            {
                                idx = idx.wrapping_mul(10).wrapping_add(
                                    (*ptr.offset(2 as isize) as ::core::ffi::c_int - '0' as ::core::ffi::c_int) as DWORD,
                                );
                                ptr = ptr2.offset(3 as isize);
                            } else if idx != 0 && idx <= (*match_0).paren_count {
                                ptr = ptr2.offset(2 as isize);
                            } else {
                                hres = strbuf_append(&raw mut ret, ptr2, 1);
                                ptr = ptr2.offset(1 as isize);
                                break 'dflt;
                            }

                            if (*(*match_0).parens.as_ptr().add(idx.wrapping_sub(1) as usize)).index != -1 {
                                hres = strbuf_append(
                                    &raw mut ret,
                                    str.offset((*(*match_0).parens.as_ptr().add(idx.wrapping_sub(1) as usize)).index as isize),
                                    (*(*match_0).parens.as_ptr().add(idx.wrapping_sub(1) as usize)).length as DWORD,
                                );
                            }
                        }
                    }

                    if hres < 0 {
                        break;
                    }
                }

                if hres >= 0 {
                    hres = strbuf_append(
                        &raw mut ret,
                        ptr,
                        rep_str.offset(rep_len as isize).offset_from(ptr) as ::core::ffi::c_longlong as DWORD,
                    );
                }
                if hres < 0 {
                    break;
                }
            } else if !rep_str.is_null() {
                hres = strbuf_append(&raw mut ret, rep_str, rep_len);
                if hres < 0 {
                    break;
                }
            } else {
                hres = strbuf_append(
                    &raw mut ret,
                    RUSTCONV_WSTR_D7F7B1C3D883.as_ptr(),
                    (ARRAY_SIZE!(RUSTCONV_WSTR_D7F7B1C3D883) - 1) as DWORD,
                );
                if hres < 0 {
                    break;
                }
            }

            if regexp.is_null() {
                break;
            } else if (*match_0).match_len == 0 {
                (*match_0).cp = (*match_0).cp.offset(1);
            }
        }

        if hres >= 0 {
            hres = strbuf_append(
                &raw mut ret,
                ecp,
                (str.offset(jsstr_length(jsstr) as isize)).offset_from(ecp) as ::core::ffi::c_longlong as DWORD,
            );
        }
    }

    if !rep_func.is_null() {
        jsdisp_release(rep_func);
    }
    if !rep_str.is_null() {
        jsstr_release(rep_jsstr);
    }
    if !match_str.is_null() {
        jsstr_release(match_jsstr);
    }
    if !regexp.is_null() {
        free(match_0 as *mut ::core::ffi::c_void);
    }

    if hres >= 0 && !last_match.cp.is_null() && !regexp.is_null() {
        jsstr_release((*ctx).last_match);
        (*ctx).last_match = jsstr_addref(jsstr);
        (*ctx).last_match_index = (last_match.cp.offset_from(str) as ::core::ffi::c_longlong
            - last_match.match_len as ::core::ffi::c_longlong) as DWORD;
        (*ctx).last_match_length = last_match.match_len;
    }

    if !regexp.is_null() {
        jsdisp_release(regexp);
    }
    jsstr_release(jsstr);

    if hres >= 0 && !r.is_null() {
        let mut ret_str: *mut jsstr_t;

        ret_str = jsstr_alloc_len(ret.buf, ret.len);
        if ret_str.is_null() {
            free(ret.buf as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY;
        }

        *r = jsval_string(ret_str);
    }

    free(ret.buf as *mut ::core::ffi::c_void);
    return hres;
}
unsafe extern "C" fn String_search(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: u32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let _ = flags;
    let mut regexp: *mut jsdisp_t = core::ptr::null_mut();
    let mut str: *const WCHAR = core::ptr::null();
    let mut jsstr: *mut jsstr_t = core::ptr::null_mut();
    let mut match_: match_state_t = core::mem::zeroed();
    let mut match_ptr: *mut match_state_t = &raw mut match_;
    let mut hres: HRESULT;

    hres = get_string_flat_val(ctx, vthis, &raw mut jsstr, &raw mut str);
    if hres < 0 {
        return hres;
    }

    if argc == 0 {
        if !r.is_null() {
            *r = jsval_null();
        }
        jsstr_release(jsstr);
        return S_OK;
    }

    if is_object_instance(*argv.offset(0 as isize)) != 0 {
        regexp = iface_to_jsdisp(get_object(*argv.offset(0 as isize)));
        if !regexp.is_null() && is_class(regexp, JSCLASS_REGEXP) == 0 {
            jsdisp_release(regexp);
            regexp = core::ptr::null_mut();
        }
    }

    if regexp.is_null() {
        hres = create_regexp_var(ctx, *argv.offset(0 as isize), core::ptr::null_mut(), &raw mut regexp);
        if hres < 0 {
            jsstr_release(jsstr);
            return hres;
        }
    }

    match_.cp = str;
    hres = regexp_match_next(ctx, regexp, (REM_RESET_INDEX | REM_NO_PARENS) as DWORD, jsstr, &raw mut match_ptr);
    jsstr_release(jsstr);
    jsdisp_release(regexp);
    if hres < 0 {
        return hres;
    }

    if !r.is_null() {
        *r = jsval_number((if hres == S_OK {
            match_.cp.offset(-(match_.match_len as isize)).offset_from(str) as ::core::ffi::c_longlong
        } else {
            -(1) as ::core::ffi::c_longlong
        }) as f64);
    }
    return S_OK;
}
unsafe extern "C" fn String_slice(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut start: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut str: *mut jsstr_t = ::core::ptr::null_mut::<jsstr_t>();
    let mut d: ::core::ffi::c_double = 0.0;
    let mut hres: HRESULT = 0;

    hres = get_string_val(ctx, vthis, &mut str);
    if hres < 0 {
        return hres;
    }

    length = jsstr_length(str) as ::core::ffi::c_int;
    if argc != 0 {
        hres = to_integer(ctx, *argv.offset(0 as isize), &mut d);
        if hres < 0 {
            jsstr_release(str);
            return hres;
        }

        if is_int32(d) != 0 {
            start = d as ::core::ffi::c_int;
            if start < 0 {
                start = length + start;
                if start < 0 {
                    start = 0;
                }
            } else if start > length {
                start = length;
            }
        } else if d > 0 as f64 {
            start = length;
        }
    }

    if argc >= 2 {
        hres = to_integer(ctx, *argv.offset(1 as isize), &mut d);
        if hres < 0 {
            jsstr_release(str);
            return hres;
        }

        if is_int32(d) != 0 {
            end = d as ::core::ffi::c_int;
            if end < 0 {
                end = length + end;
                if end < 0 {
                    end = 0;
                }
            } else if end > length {
                end = length;
            }
        } else {
            end = if d < 0.0 { 0 } else { length };
        }
    } else {
        end = length;
    }

    if end < start {
        end = start;
    }

    if !r.is_null() {
        let retstr: *mut jsstr_t = jsstr_substr(str, start as ::core::ffi::c_uint, (end - start) as ::core::ffi::c_uint);
        if retstr.is_null() {
            jsstr_release(str);
            return E_OUTOFMEMORY;
        }

        *r = jsval_string(retstr);
    }

    jsstr_release(str);
    return S_OK;
}
unsafe extern "C" fn String_small(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attributeless_tag_format(ctx, vthis, r, RUSTCONV_WSTR_931AF68AF7C9.as_ptr());
}
unsafe extern "C" fn String_split(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut match_result: match_state_t = match_state_t {
        cp: core::ptr::null::<WCHAR>(),
        match_len: 0,
        paren_count: 0,
        parens: [RECapture {
            index: 0,
            length: 0,
        }; 1],
    };
    let mut match_ptr: *mut match_state_t = core::ptr::addr_of_mut!(match_result);
    let mut length: size_t = 0;
    let mut i: size_t = 0 as size_t;
    let mut match_len: size_t = 0 as size_t;
    let mut ptr: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut ptr2: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut str: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut match_str: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut limit: ::core::ffi::c_uint = !(0 as ::core::ffi::c_uint);
    let mut array: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut regexp: *mut jsdisp_t = core::ptr::null_mut::<jsdisp_t>();
    let mut jsstr: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut match_jsstr: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut tmp_str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut hres: HRESULT = 0;

    hres = get_string_flat_val(ctx, vthis, &raw mut jsstr, &raw mut str);
    if hres < 0 {
        return hres;
    }
    length = jsstr_length(jsstr) as size_t;

    WINE_TRACE!("%s\n", debugstr_wn(str, length as ::core::ffi::c_int));

    if argc == 1 as ::core::ffi::c_uint - 1 as ::core::ffi::c_uint
        || is_undefined(*argv.offset(0 as isize)) != 0
            && (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD
    {
        if r.is_null() {
            return S_OK;
        }
        hres = create_array(ctx, 0 as DWORD, &raw mut array);
        if hres < 0 {
            return hres;
        }
        hres = jsdisp_propput_idx(
            array,
            0 as DWORD,
            jsval_string(jsstr),
        );
        if hres < 0 {
            jsdisp_release(array);
            return hres;
        }
        *r = jsval_obj(array);
        return S_OK;
    }

    if argc > 1 as ::core::ffi::c_uint
        && is_undefined(*argv.offset(1 as isize)) == 0
    {
        hres = to_uint32(
            ctx,
            *argv.offset(1 as isize),
            &raw mut limit,
        );
        if hres < 0 {
            jsstr_release(jsstr);
            return hres;
        }
    }

    if is_object_instance(*argv.offset(0 as isize)) != 0 {
        regexp = iface_to_jsdisp(get_object(
            *argv.offset(0 as isize),
        ));
        if !regexp.is_null() {
            if is_class(regexp, JSCLASS_REGEXP as DWORD) == 0 {
                jsdisp_release(regexp);
                regexp = core::ptr::null_mut::<jsdisp_t>();
            }
        }
    }

    if regexp.is_null() {
        hres = to_flat_string(
            ctx,
            *argv.offset(0 as isize),
            &raw mut match_jsstr,
            &raw mut match_str,
        );
        if hres < 0 {
            jsstr_release(jsstr);
            return hres;
        }

        match_len = jsstr_length(match_jsstr) as size_t;
        if match_len == 0 {
            jsstr_release(match_jsstr);
            match_str = core::ptr::null::<WCHAR>();
        }
    }

    hres = create_array(ctx, 0 as DWORD, &raw mut array);

    if hres >= 0 {
        ptr = str;
        match_result.cp = str;
        while i < limit as size_t {
            if !regexp.is_null() {
                hres = regexp_match_next(
                    ctx,
                    regexp,
                    REM_NO_PARENS as DWORD,
                    jsstr,
                    &raw mut match_ptr,
                );
                if hres != S_OK {
                    break;
                }
                WINE_TRACE!("got match %d %ld\n", match_result .cp .offset(-(match_result.match_len as isize)) .offset_from(str) as ::core::ffi::c_longlong as ::core::ffi::c_int, match_result.match_len);
                if match_result.match_len == 0 {
                    if length == 0 {
                        limit = 0 as ::core::ffi::c_uint;
                        break;
                    }
                    if match_result.cp == ptr {
                        match_result.cp = match_result.cp.offset(1);
                        hres = regexp_match_next(
                            ctx,
                            regexp,
                            REM_NO_PARENS as DWORD,
                            jsstr,
                            &raw mut match_ptr,
                        );
                        if hres != S_OK {
                            break;
                        }
                        WINE_TRACE!("retried, got match %d %ld\n", match_result .cp .offset(-(match_result.match_len as isize)) .offset_from(str) as ::core::ffi::c_longlong as ::core::ffi::c_int, match_result.match_len);
                    }
                    if match_result.match_len == 0
                        && match_result.cp == str.offset(length as isize)
                    {
                        break;
                    }
                }
                ptr2 = match_result.cp.offset(-(match_result.match_len as isize));
            } else if !match_str.is_null() {
                ptr2 = wcsstr(ptr as *const wchar_t, match_str as *const wchar_t)
                    as *const WCHAR;
                if ptr2.is_null() {
                    break;
                }
            } else {
                if *ptr == 0 {
                    break;
                }
                ptr2 = ptr.offset(1 as isize);
            }

            if regexp.is_null()
                || ptr2 > ptr
                || (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD
            {
                tmp_str = jsstr_alloc_len(
                    ptr,
                    ptr2.offset_from(ptr) as ::core::ffi::c_longlong as ::core::ffi::c_uint,
                );
                if tmp_str.is_null() {
                    hres = E_OUTOFMEMORY;
                    break;
                } else {
                    let fresh21 = i;
                    i = i.wrapping_add(1);
                    hres = jsdisp_propput_idx(
                        array,
                        fresh21 as DWORD,
                        jsval_string(tmp_str),
                    );
                    jsstr_release(tmp_str);
                    if hres < 0 {
                        break;
                    }
                }
            }

            if !regexp.is_null() {
                ptr = match_result.cp;
            } else if !match_str.is_null() {
                ptr = ptr2.offset(match_len as isize);
            } else {
                ptr = ptr.offset(1);
            }
        }
    }

    if hres >= 0
        && (!match_str.is_null() || !regexp.is_null())
        && i < limit as size_t
    {
        let mut len: DWORD =
            str.offset(length as isize).offset_from(ptr) as ::core::ffi::c_longlong as DWORD;
        if len != 0
            || !match_str.is_null()
            || length == 0
            || (*ctx).version >= SCRIPTLANGUAGEVERSION_ES5 as DWORD
        {
            tmp_str = jsstr_alloc_len(ptr, len as ::core::ffi::c_uint);

            if !tmp_str.is_null() {
                hres = jsdisp_propput_idx(
                    array,
                    i as DWORD,
                    jsval_string(tmp_str),
                );
                jsstr_release(tmp_str);
            } else {
                hres = E_OUTOFMEMORY;
            }
        }
    }

    if !regexp.is_null() {
        jsdisp_release(regexp);
    }
    if !match_str.is_null() {
        jsstr_release(match_jsstr);
    }
    jsstr_release(jsstr);

    if hres >= 0 && !r.is_null() {
        *r = jsval_obj(array);
    } else {
        jsdisp_release(array);
    }

    return hres;
}
unsafe extern "C" fn String_strike(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attributeless_tag_format(ctx, vthis, r, RUSTCONV_WSTR_3466E04CC3F8.as_ptr());
}
unsafe extern "C" fn String_sub(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attributeless_tag_format(ctx, vthis, r, RUSTCONV_WSTR_95A0E80D618E.as_ptr());
}
unsafe extern "C" fn String_substring(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut start: INT = 0 as INT;
    let mut end: INT = 0;
    let mut length: INT = 0;
    let mut str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut d: ::core::ffi::c_double = 0.;
    let mut hres: HRESULT = 0;

    hres = get_string_val(ctx, vthis, &raw mut str);
    if hres < 0 as HRESULT {
        return hres;
    }

    length = jsstr_length(str) as INT;
    if argc >= 1 as ::core::ffi::c_uint {
        hres = to_integer(ctx, *argv.offset(0 as isize), &raw mut d);
        if hres < 0 as HRESULT {
            jsstr_release(str);
            return hres;
        }

        if d >= 0 as ::core::ffi::c_double {
            start = (if is_int32(d) != 0 {
                min!(length as ::core::ffi::c_double, d)
            } else {
                length as ::core::ffi::c_double
            }) as INT;
        }
    }

    if argc >= 2 as ::core::ffi::c_uint {
        hres = to_integer(ctx, *argv.offset(1 as isize), &raw mut d);
        if hres < 0 as HRESULT {
            jsstr_release(str);
            return hres;
        }

        if d >= 0 as ::core::ffi::c_double {
            end = (if is_int32(d) != 0 {
                min!(length as ::core::ffi::c_double, d)
            } else {
                length as ::core::ffi::c_double
            }) as INT;
        } else {
            end = 0 as INT;
        }
    } else {
        end = length;
    }

    if start > end {
        let mut tmp: INT = start;
        start = end;
        end = tmp;
    }

    if !r.is_null() {
        let ret: *mut jsstr_t = jsstr_substr(
            str,
            start as ::core::ffi::c_uint,
            (end - start) as ::core::ffi::c_uint,
        );
        if !ret.is_null() {
            *r = jsval_string(ret);
        } else {
            hres = E_OUTOFMEMORY as HRESULT;
        }
    }
    jsstr_release(str);
    return hres;
}
unsafe extern "C" fn String_substr(
    ctx: *mut script_ctx_t,
    vthis: jsval_t,
    flags: WORD,
    argc: ::core::ffi::c_uint,
    argv: *mut jsval_t,
    r: *mut jsval_t,
) -> HRESULT {
    let mut start: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut d: ::core::ffi::c_double = 0.0;
    let mut hres: HRESULT;

    hres = get_string_val(ctx, vthis, &mut str);
    if hres < 0 {
        return hres;
    }

    length = jsstr_length(str) as ::core::ffi::c_int;
    if argc >= 1 {
        hres = to_integer(
            ctx,
            *argv.offset(0 as isize),
            &mut d,
        );
        if hres < 0 {
            jsstr_release(str);
            return hres;
        }

        if d >= 0.0 {
            start = if is_int32(d) != 0 {
                min!(length as ::core::ffi::c_double, d) as ::core::ffi::c_int
            } else {
                length
            };
        }
    }

    if argc >= 2 {
        hres = to_integer(
            ctx,
            *argv.offset(1 as isize),
            &mut d,
        );
        if hres < 0 {
            jsstr_release(str);
            return hres;
        }

        if d >= 0.0 {
            len = if is_int32(d) != 0 {
                min!((length - start) as ::core::ffi::c_double, d) as ::core::ffi::c_int
            } else {
                length - start
            };
        } else {
            len = 0;
        }
    } else {
        len = length - start;
    }

    hres = S_OK;
    if !r.is_null() {
        let ret: *mut jsstr_t = jsstr_substr(
            str,
            start as ::core::ffi::c_uint,
            len as ::core::ffi::c_uint,
        );
        if !ret.is_null() {
            *r = jsval_string(ret);
        } else {
            hres = E_OUTOFMEMORY;
        }
    }

    jsstr_release(str);
    return hres;
}
unsafe extern "C" fn String_sup(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return do_attributeless_tag_format(ctx, vthis, r, RUSTCONV_WSTR_BCEE45D69D7B.as_ptr());
}
unsafe extern "C" fn to_upper_case(ctx: *mut script_ctx_t, vthis: jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut str: *mut jsstr_t = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = get_string_val(ctx, vthis, &raw mut str);
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        let mut len: u32 = jsstr_length(str);
        let mut ret: *mut jsstr_t;
        let mut buf: *mut WCHAR = core::ptr::null_mut();
        ret = jsstr_alloc_buf(len, &raw mut buf);
        if ret.is_null() {
            jsstr_release(str);
            return E_OUTOFMEMORY;
        }
        jsstr_flush(str, buf);
        loop {
            let fresh = len;
            len = len.wrapping_sub(1);
            if fresh == 0 {
                break;
            }
            *buf = towupper(*buf) as WCHAR;
            buf = buf.offset(1);
        }
        *r = jsval_string(ret);
    }
    jsstr_release(str);
    return S_OK;
}
unsafe extern "C" fn to_lower_case(ctx: *mut script_ctx_t, vthis: jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut str: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut hres: HRESULT = 0;
    hres = get_string_val(ctx, vthis, core::ptr::addr_of_mut!(str));
    if hres < 0 {
        return hres;
    }
    if !r.is_null() {
        let mut len: core::ffi::c_uint = jsstr_length(str);
        let mut ret: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
        let mut buf: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        ret = jsstr_alloc_buf(len, core::ptr::addr_of_mut!(buf));
        if ret.is_null() {
            jsstr_release(str);
            return E_OUTOFMEMORY;
        }
        jsstr_flush(str, buf);
        loop {
            let fresh16 = len;
            len = len.wrapping_sub(1);
            if fresh16 == 0 {
                break;
            }
            *buf = towlower(*buf) as WCHAR;
            buf = buf.add(1);
        }
        *r = jsval_string(ret);
    }
    jsstr_release(str);
    return S_OK;
}
unsafe extern "C" fn String_toLowerCase(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return to_lower_case(ctx, vthis, r);
}
unsafe extern "C" fn String_toUpperCase(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    to_upper_case(ctx, vthis, r)
}
unsafe extern "C" fn String_toLocaleLowerCase(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    to_lower_case(ctx, vthis, r)
}
unsafe extern "C" fn String_toLocaleUpperCase(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    return to_upper_case(ctx, vthis, r);
}
unsafe extern "C" fn String_trim(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut str: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut begin: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut end: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut jsstr: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();
    let mut len: ::core::ffi::c_uint = 0;
    let mut hres: HRESULT = 0;

    if is_undefined(vthis) != 0 || is_null(vthis) != 0 {
        return JS_E_OBJECT_EXPECTED;
    }

    hres = to_flat_string(ctx, vthis, core::ptr::addr_of_mut!(jsstr), core::ptr::addr_of_mut!(str) as *mut _);
    if hres < 0 {
        WARN!(b"to_flat_string failed: %08lx\n\0".as_ptr() as PCHAR, hres);
        return hres;
    }
    len = jsstr_length(jsstr);

    begin = str;
    end = str.add(len as usize);
    while begin < end && iswspace(*begin) != 0 {
        begin = begin.add(1);
    }
    while end > begin.add(1) && iswspace(*end.sub(1)) != 0 {
        end = end.sub(1);
    }

    if !r.is_null() {
        let mut ret: *mut jsstr_t = core::ptr::null_mut::<jsstr_t>();

        if begin == str && end == str.add(len as usize) {
            ret = jsstr_addref(jsstr);
        } else {
            ret = jsstr_alloc_len(begin, end.offset_from(begin) as ::core::ffi::c_uint);
        }
        if !ret.is_null() {
            *r = jsval_string(ret);
        } else {
            hres = E_OUTOFMEMORY;
        }
    }
    jsstr_release(jsstr);
    return hres;
}

unsafe extern "C" fn String_localeCompare(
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
unsafe extern "C" fn String_destructor(dispex: *mut jsdisp_t) {
    let This: *mut StringInstance = string_from_jsdisp(dispex);

    jsstr_release((*This).str_);
}
unsafe extern "C" fn String_lookup_prop(jsdisp: *mut jsdisp_t, name: *const WCHAR, flags: core::ffi::c_uint, desc: *mut property_info) -> HRESULT {
    let string: *mut StringInstance = string_from_jsdisp(jsdisp);
    if (*(*string).dispex.ctx).version < 2 {
        return DISP_E_UNKNOWNNAME;
    }
    return jsdisp_index_lookup(core::ptr::addr_of_mut!((*string).dispex), name, jsstr_length((*string).str_), desc);
}
unsafe extern "C" fn String_next_prop(jsdisp: *mut jsdisp_t, id: u32, desc: *mut property_info) -> HRESULT {
    let string: *mut StringInstance = string_from_jsdisp(jsdisp);

    if (*(*string).dispex.ctx).version < 2 {
        return S_FALSE;
    }

    return jsdisp_next_index(&raw mut (*string).dispex, jsstr_length((*string).str_), id, desc);
}
unsafe extern "C" fn String_prop_get(jsdisp: *mut jsdisp_t, idx: core::ffi::c_uint, r: *mut jsval_t) -> HRESULT {
    let string: *mut StringInstance = string_from_jsdisp(jsdisp);
    let mut ret: *mut jsstr_t;

    ret = jsstr_substr((*string).str_, idx, 1);
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    *r = jsval_string(ret);
    return S_OK;
}
unsafe extern "C" fn StringConstr_fromCharCode(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: UINT32, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut ret_str: *mut WCHAR = core::ptr::null_mut();
    let mut i: UINT32 = 0;
    let mut code: UINT32 = 0;
    let mut hres: HRESULT;
    let ret: *mut jsstr_t = jsstr_alloc_buf(argc, core::ptr::addr_of_mut!(ret_str));
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    while i < argc {
        hres = to_uint32(ctx, *argv.offset(i as isize), core::ptr::addr_of_mut!(code));
        if hres < 0 {
            jsstr_release(ret);
            return hres;
        }
        *ret_str.offset(i as isize) = code as WCHAR;
        i = i.wrapping_add(1);
    }
    if !r.is_null() {
        *r = jsval_string(ret);
    } else {
        jsstr_release(ret);
    }
    S_OK
}
unsafe extern "C" fn StringConstr_value(ctx: *mut script_ctx_t, vthis: jsval_t, flags: WORD, argc: ::core::ffi::c_uint, argv: *mut jsval_t, r: *mut jsval_t) -> HRESULT {
    let mut hres: HRESULT = S_OK;

    match (flags as ::core::ffi::c_int) as u32 {
        INVOKE_FUNC => {
            let mut str: *mut jsstr_t = ::core::ptr::null_mut::<jsstr_t>();
            if argc != 0 {
                hres = to_string(ctx, *argv.offset(0 as isize), &raw mut str);
                if hres < 0 {
                    return hres;
                }
            } else {
                str = jsstr_empty();
            }
            if !r.is_null() {
                *r = jsval_string(str);
            } else {
                jsstr_release(str);
            }
        }
        DISPATCH_CONSTRUCT => {
            let mut str: *mut jsstr_t = ::core::ptr::null_mut::<jsstr_t>();
            let mut ret: *mut jsdisp_t = ::core::ptr::null_mut::<jsdisp_t>();
            if argc != 0 {
                hres = to_string(ctx, *argv.offset(0 as isize), &raw mut str);
                if hres < 0 {
                    return hres;
                }
            } else {
                str = jsstr_empty();
            }
            if !r.is_null() {
                hres = create_string(ctx, str, &raw mut ret);
                if hres >= 0 {
                    *r = jsval_obj(ret);
                }
            }
            jsstr_release(str);
            return hres;
        }
        _ => {
            WINE_FIXME!("unimplemented flags: %x\n", flags as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}
unsafe extern "C" fn string_alloc(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t, str: *mut jsstr_t, ret: *mut *mut StringInstance) -> HRESULT {
    let mut string: *mut StringInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    string = calloc(1, (core::mem::size_of::<StringInstance>() as usize) as _) as *mut StringInstance;
    if string.is_null() {
        return E_OUTOFMEMORY;
    }

    if !object_prototype.is_null() {
        hres = init_dispex(core::ptr::addr_of_mut!((*string).dispex), ctx, core::ptr::addr_of!(String_info), object_prototype);
    } else {
        hres = init_dispex_from_constr(core::ptr::addr_of_mut!((*string).dispex), ctx, core::ptr::addr_of!(StringInst_info), (*ctx).__bindgen_anon_1.__bindgen_anon_1.string_constr);
    }
    if hres < 0 {
        free(string as *mut core::ffi::c_void);
        return hres;
    }

    (*string).str_ = jsstr_addref(str);
    *ret = string;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_string_constr(ctx: *mut script_ctx_t, object_prototype: *mut jsdisp_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut string: *mut StringInstance = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = string_alloc(ctx, object_prototype, jsstr_empty(), &raw mut string);
    if hres < 0 {
        return hres;
    }

    hres = create_builtin_constructor(ctx, Some(StringConstr_value), RUSTCONV_WSTR_9FF502938D7D.as_ptr(), &raw const StringConstr_info,
            (PROPF_CONSTR | 1) as DWORD, core::ptr::addr_of_mut!((*string).dispex), ret);

    jsdisp_release(core::ptr::addr_of_mut!((*string).dispex));
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn create_string(ctx: *mut script_ctx_t, str: *mut jsstr_t, ret: *mut *mut jsdisp_t) -> HRESULT {
    let mut string: *mut StringInstance = core::ptr::null_mut();
    let mut hres: HRESULT;
    hres = string_alloc(ctx, core::ptr::null_mut(), str, &mut string);
    if hres < 0 {
        return hres;
    }
    *ret = core::ptr::addr_of_mut!((*string).dispex);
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
//     jsstr_t *str;
// } StringInstance;
//
// static inline StringInstance *string_from_jsdisp(jsdisp_t *jsdisp)
// {
//     return CONTAINING_RECORD(jsdisp, StringInstance, dispex);
// }
//
// static inline StringInstance *string_this(jsval_t vthis)
// {
//     jsdisp_t *jsdisp = is_object_instance(vthis) ? to_jsdisp(get_object(vthis)) : NULL;
//     return (jsdisp && is_class(jsdisp, JSCLASS_STRING)) ? string_from_jsdisp(jsdisp) : NULL;
// }
//
// static HRESULT get_string_val(script_ctx_t *ctx, jsval_t vthis, jsstr_t **val)
// {
//     StringInstance *string;
//
//     if(ctx->version >= SCRIPTLANGUAGEVERSION_ES5 && (is_undefined(vthis) || is_null(vthis)))
//         return JS_E_OBJECT_EXPECTED;
//
//     if((string = string_this(vthis))) {
//         *val = jsstr_addref(string->str);
//         return S_OK;
//     }
//
//     return to_string(ctx, vthis, val);
// }
//
// static HRESULT get_string_flat_val(script_ctx_t *ctx, jsval_t vthis, jsstr_t **jsval, const WCHAR **val)
// {
//     HRESULT hres;
//
//     hres = get_string_val(ctx, vthis, jsval);
//     if(FAILED(hres))
//         return hres;
//
//     *val = jsstr_flatten(*jsval);
//     if(*val)
//         return S_OK;
//
//     jsstr_release(*jsval);
//     return E_OUTOFMEMORY;
// }
//
// static HRESULT String_get_length(script_ctx_t *ctx, jsdisp_t *jsthis, jsval_t *r)
// {
//     StringInstance *string = string_from_jsdisp(jsthis);
//
//     TRACE("%p\n", jsthis);
//
//     *r = jsval_number(jsstr_length(string->str));
//     return S_OK;
// }
//
// static HRESULT stringobj_to_string(jsval_t vthis, jsval_t *r)
// {
//     StringInstance *string;
//
//     if(!(string = string_this(vthis))) {
//         WARN("this is not a string object\n");
//         return E_FAIL;
//     }
//
//     if(r)
//         *r = jsval_string(jsstr_addref(string->str));
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.5.4.2 */
// static HRESULT String_toString(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//
//     return stringobj_to_string(vthis, r);
// }
//
// /* ECMA-262 3rd Edition    15.5.4.2 */
// static HRESULT String_valueOf(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//
//     return stringobj_to_string(vthis, r);
// }
//
// static HRESULT do_attributeless_tag_format(script_ctx_t *ctx, jsval_t vthis, jsval_t *r, const WCHAR *tagname)
// {
//     unsigned tagname_len;
//     jsstr_t *str, *ret;
//     WCHAR *ptr;
//     HRESULT hres;
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(!r) {
//         jsstr_release(str);
//         return S_OK;
//     }
//
//     tagname_len = lstrlenW(tagname);
//
//     ret = jsstr_alloc_buf(jsstr_length(str) + 2*tagname_len + 5, &ptr);
//     if(!ret) {
//         jsstr_release(str);
//         return E_OUTOFMEMORY;
//     }
//
//     *ptr++ = '<';
//     memcpy(ptr, tagname, tagname_len*sizeof(WCHAR));
//     ptr += tagname_len;
//     *ptr++ = '>';
//
//     ptr += jsstr_flush(str, ptr);
//     jsstr_release(str);
//
//     *ptr++ = '<';
//     *ptr++ = '/';
//     memcpy(ptr, tagname, tagname_len*sizeof(WCHAR));
//     ptr += tagname_len;
//     *ptr = '>';
//
//     *r = jsval_string(ret);
//     return S_OK;
// }
//
// static HRESULT do_attribute_tag_format(script_ctx_t *ctx, jsval_t vthis, unsigned argc, jsval_t *argv, jsval_t *r,
//         const WCHAR *tagname, const WCHAR *attrname)
// {
//     jsstr_t *str, *attr_value = NULL;
//     HRESULT hres;
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc) {
//         hres = to_string(ctx, argv[0], &attr_value);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//     }else {
//         attr_value = jsstr_undefined();
//     }
//
//     if(r) {
//         unsigned attrname_len = lstrlenW(attrname);
//         unsigned tagname_len = lstrlenW(tagname);
//         jsstr_t *ret;
//         WCHAR *ptr;
//
//         ret = jsstr_alloc_buf(2*tagname_len + attrname_len + jsstr_length(attr_value) + jsstr_length(str) + 9, &ptr);
//         if(ret) {
//             *ptr++ = '<';
//             memcpy(ptr, tagname, tagname_len*sizeof(WCHAR));
//             ptr += tagname_len;
//             *ptr++ = ' ';
//             memcpy(ptr, attrname, attrname_len*sizeof(WCHAR));
//             ptr += attrname_len;
//             *ptr++ = '=';
//             *ptr++ = '"';
//             ptr += jsstr_flush(attr_value, ptr);
//             *ptr++ = '"';
//             *ptr++ = '>';
//             ptr += jsstr_flush(str, ptr);
//
//             *ptr++ = '<';
//             *ptr++ = '/';
//             memcpy(ptr, tagname, tagname_len*sizeof(WCHAR));
//             ptr += tagname_len;
//             *ptr = '>';
//
//             *r = jsval_string(ret);
//         }else {
//             hres = E_OUTOFMEMORY;
//         }
//     }
//
//     jsstr_release(attr_value);
//     jsstr_release(str);
//     return hres;
// }
//
// static HRESULT String_anchor(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attribute_tag_format(ctx, vthis, argc, argv, r, L"A", L"NAME");
// }
//
// static HRESULT String_big(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attributeless_tag_format(ctx, vthis, r, L"BIG");
// }
//
// static HRESULT String_blink(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attributeless_tag_format(ctx, vthis, r, L"BLINK");
// }
//
// static HRESULT String_bold(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attributeless_tag_format(ctx, vthis, r, L"B");
// }
//
// /* ECMA-262 3rd Edition    15.5.4.5 */
// static HRESULT String_charAt(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsstr_t *str, *ret;
//     INT pos = 0;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc) {
//         double d;
//
//         hres = to_integer(ctx, argv[0], &d);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//         pos = is_int32(d) ? d : -1;
//     }
//
//     if(!r) {
//         jsstr_release(str);
//         return S_OK;
//     }
//
//     if(0 <= pos && pos < jsstr_length(str)) {
//         ret = jsstr_substr(str, pos, 1);
//         if(!ret)
//             return E_OUTOFMEMORY;
//     }else {
//         ret = jsstr_empty();
//     }
//
//     *r = jsval_string(ret);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.5.4.5 */
// static HRESULT String_charCodeAt(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsstr_t *str;
//     DWORD idx = 0;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(argc > 0) {
//         double d;
//
//         hres = to_integer(ctx, argv[0], &d);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//
//         if(!is_int32(d) || d < 0 || d >= jsstr_length(str)) {
//             jsstr_release(str);
//             if(r)
//                 *r = jsval_number(NAN);
//             return S_OK;
//         }
//
//         idx = d;
//     }
//
//     if(r) {
//         WCHAR c;
//         jsstr_extract(str, idx, 1, &c);
//         *r = jsval_number(c);
//     }
//
//     jsstr_release(str);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.5.4.6 */
// static HRESULT String_concat(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsstr_t *ret = NULL, *str;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     switch(argc) {
//     case 0:
//         ret = str;
//         break;
//     case 1: {
//         jsstr_t *arg_str;
//
//         hres = to_string(ctx, argv[0], &arg_str);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//
//         ret = jsstr_concat(str, arg_str);
//         jsstr_release(str);
//         if(!ret)
//             return E_OUTOFMEMORY;
//         break;
//     }
//     default: {
//         const unsigned str_cnt = argc+1;
//         unsigned len = 0, i;
//         jsstr_t **strs;
//         WCHAR *ptr;
//
//         strs = calloc(str_cnt, sizeof(*strs));
//         if(!strs) {
//             jsstr_release(str);
//             return E_OUTOFMEMORY;
//         }
//
//         strs[0] = str;
//         for(i=0; i < argc; i++) {
//             hres = to_string(ctx, argv[i], strs+i+1);
//             if(FAILED(hres))
//                 break;
//         }
//
//         if(SUCCEEDED(hres)) {
//             for(i=0; i < str_cnt; i++) {
//                 len += jsstr_length(strs[i]);
//                 if(len > JSSTR_MAX_LENGTH) {
//                     hres = E_OUTOFMEMORY;
//                     break;
//                 }
//             }
//
//             if(SUCCEEDED(hres)) {
//                 ret = jsstr_alloc_buf(len, &ptr);
//                 if(ret) {
//                     for(i=0; i < str_cnt; i++)
//                         ptr += jsstr_flush(strs[i], ptr);
//                 }else {
//                     hres = E_OUTOFMEMORY;
//                 }
//             }
//         }
//
//         while(i--)
//             jsstr_release(strs[i]);
//         free(strs);
//         if(FAILED(hres))
//             return hres;
//     }
//     }
//
//     if(r)
//         *r = jsval_string(ret);
//     else
//         jsstr_release(ret);
//     return S_OK;
// }
//
// static HRESULT String_fixed(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attributeless_tag_format(ctx, vthis, r, L"TT");
// }
//
// static HRESULT String_fontcolor(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attribute_tag_format(ctx, vthis, argc, argv, r, L"FONT", L"COLOR");
// }
//
// static HRESULT String_fontsize(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attribute_tag_format(ctx, vthis, argc, argv, r, L"FONT", L"SIZE");
// }
//
// static HRESULT String_indexOf(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     unsigned pos = 0, search_len, length;
//     jsstr_t *search_jsstr, *jsstr;
//     const WCHAR *search_str, *str;
//     INT ret = -1;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_string_flat_val(ctx, vthis, &jsstr, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(-1);
//         jsstr_release(jsstr);
//         return S_OK;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &search_jsstr, &search_str);
//     if(FAILED(hres)) {
//         jsstr_release(jsstr);
//         return hres;
//     }
//
//     search_len = jsstr_length(search_jsstr);
//     length = jsstr_length(jsstr);
//
//     if(argc >= 2) {
//         double d;
//
//         hres = to_integer(ctx, argv[1], &d);
//         if(SUCCEEDED(hres) && d > 0.0)
//             pos = is_int32(d) ? min(length, d) : length;
//     }
//
//     if(SUCCEEDED(hres) && length >= search_len) {
//         const WCHAR *end = str+length-search_len;
//         const WCHAR *ptr;
//
//         for(ptr = str+pos; ptr <= end; ptr++) {
//             if(!memcmp(ptr, search_str, search_len*sizeof(WCHAR))) {
//                 ret = ptr-str;
//                 break;
//             }
//         }
//     }
//
//     jsstr_release(search_jsstr);
//     jsstr_release(jsstr);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(ret);
//     return S_OK;
// }
//
// static HRESULT String_italics(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attributeless_tag_format(ctx, vthis, r, L"I");
// }
//
// /* ECMA-262 3rd Edition    15.5.4.8 */
// static HRESULT String_lastIndexOf(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     unsigned pos = 0, search_len, length;
//     jsstr_t *search_jsstr, *jsstr;
//     const WCHAR *search_str, *str;
//     INT ret = -1;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_string_flat_val(ctx, vthis, &jsstr, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(!argc) {
//         if(r)
//             *r = jsval_number(-1);
//         jsstr_release(jsstr);
//         return S_OK;
//     }
//
//     hres = to_flat_string(ctx, argv[0], &search_jsstr, &search_str);
//     if(FAILED(hres)) {
//         jsstr_release(jsstr);
//         return hres;
//     }
//
//     search_len = jsstr_length(search_jsstr);
//     length = jsstr_length(jsstr);
//
//     if(argc >= 2) {
//         double d;
//
//         hres = to_integer(ctx, argv[1], &d);
//         if(SUCCEEDED(hres) && d > 0)
//             pos = is_int32(d) ? min(length, d) : length;
//     }else {
//         pos = length;
//     }
//
//     if(SUCCEEDED(hres) && length >= search_len) {
//         const WCHAR *ptr;
//
//         for(ptr = str+min(pos, length-search_len); ptr >= str; ptr--) {
//             if(!memcmp(ptr, search_str, search_len*sizeof(WCHAR))) {
//                 ret = ptr-str;
//                 break;
//             }
//         }
//     }
//
//     jsstr_release(search_jsstr);
//     jsstr_release(jsstr);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(ret);
//     return S_OK;
// }
//
// static HRESULT String_link(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attribute_tag_format(ctx, vthis, argc, argv, r, L"A", L"HREF");
// }
//
// /* ECMA-262 3rd Edition    15.5.4.10 */
// static HRESULT String_match(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *regexp = NULL;
//     jsstr_t *str;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     if(!argc) {
//         if(r)
//             *r = jsval_null();
//         return S_OK;
//     }
//
//     if(is_object_instance(argv[0])) {
//         regexp = iface_to_jsdisp(get_object(argv[0]));
//         if(regexp && !is_class(regexp, JSCLASS_REGEXP)) {
//             jsdisp_release(regexp);
//             regexp = NULL;
//         }
//     }
//
//     if(!regexp) {
//         jsstr_t *match_str;
//
//         hres = to_string(ctx, argv[0], &match_str);
//         if(FAILED(hres))
//             return hres;
//
//         hres = create_regexp(ctx, match_str, 0, &regexp);
//         jsstr_release(match_str);
//         if(FAILED(hres))
//             return hres;
//     }
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(SUCCEEDED(hres))
//         hres = regexp_string_match(ctx, regexp, str, r);
//
//     jsdisp_release(regexp);
//     jsstr_release(str);
//     return hres;
// }
//
// typedef struct {
//     WCHAR *buf;
//     DWORD size;
//     DWORD len;
// } strbuf_t;
//
// static BOOL strbuf_ensure_size(strbuf_t *buf, unsigned len)
// {
//     WCHAR *new_buf;
//     DWORD new_size;
//
//     if(len <= buf->size)
//         return TRUE;
//
//     new_size = buf->size ? buf->size<<1 : 16;
//     if(new_size < len)
//         new_size = len;
//     new_buf = realloc(buf->buf, new_size * sizeof(WCHAR));
//     if(!new_buf)
//         return FALSE;
//
//     buf->buf = new_buf;
//     buf->size = new_size;
//     return TRUE;
// }
//
// static HRESULT strbuf_append(strbuf_t *buf, const WCHAR *str, DWORD len)
// {
//     if(!len)
//         return S_OK;
//
//     if(!strbuf_ensure_size(buf, buf->len+len))
//         return E_OUTOFMEMORY;
//
//     memcpy(buf->buf+buf->len, str, len*sizeof(WCHAR));
//     buf->len += len;
//     return S_OK;
// }
//
// static HRESULT strbuf_append_jsstr(strbuf_t *buf, jsstr_t *str)
// {
//     if(!strbuf_ensure_size(buf, buf->len+jsstr_length(str)))
//         return E_OUTOFMEMORY;
//
//     jsstr_flush(str, buf->buf+buf->len);
//     buf->len += jsstr_length(str);
//     return S_OK;
// }
//
// static HRESULT rep_call(script_ctx_t *ctx, jsdisp_t *func,
//         jsstr_t *jsstr, const WCHAR *str, match_state_t *match, jsstr_t **ret)
// {
//     jsval_t *argv;
//     unsigned argc;
//     jsval_t val;
//     jsstr_t *tmp_str;
//     DWORD i;
//     HRESULT hres = S_OK;
//
//     argc = match->paren_count+3;
//     argv = calloc(argc, sizeof(*argv));
//     if(!argv)
//         return E_OUTOFMEMORY;
//
//     tmp_str = jsstr_alloc_len(match->cp-match->match_len, match->match_len);
//     if(!tmp_str)
//         hres = E_OUTOFMEMORY;
//     argv[0] = jsval_string(tmp_str);
//
//     if(SUCCEEDED(hres)) {
//         for(i=0; i < match->paren_count; i++) {
//             if(match->parens[i].index != -1)
//                 tmp_str = jsstr_substr(jsstr, match->parens[i].index, match->parens[i].length);
//             else
//                 tmp_str = jsstr_empty();
//             if(!tmp_str) {
//                hres = E_OUTOFMEMORY;
//                break;
//             }
//             argv[i+1] = jsval_string(tmp_str);
//         }
//     }
//
//     if(SUCCEEDED(hres)) {
//         argv[match->paren_count+1] = jsval_number(match->cp-str - match->match_len);
//         argv[match->paren_count+2] = jsval_string(jsstr);
//     }
//
//     if(SUCCEEDED(hres))
//         hres = jsdisp_call_value(func, jsval_undefined(), DISPATCH_METHOD, argc, argv, &val);
//
//     for(i=0; i <= match->paren_count; i++)
//         jsstr_release(get_string(argv[i]));
//     free(argv);
//
//     if(FAILED(hres))
//         return hres;
//
//     hres = to_string(ctx, val, ret);
//     jsval_release(val);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    15.5.4.11 */
// static HRESULT String_replace(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     const WCHAR *str, *match_str = NULL, *rep_str = NULL;
//     jsstr_t *rep_jsstr, *match_jsstr, *jsstr;
//     jsdisp_t *rep_func = NULL, *regexp = NULL;
//     match_state_t *match = NULL, last_match = {0};
//     strbuf_t ret = {NULL,0,0};
//     DWORD re_flags = REM_NO_CTX_UPDATE|REM_ALLOC_RESULT;
//     DWORD rep_len=0;
//     HRESULT hres = S_OK;
//
//     TRACE("\n");
//
//     hres = get_string_flat_val(ctx, vthis, &jsstr, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(!argc) {
//         if(r)
//             *r = jsval_string(jsstr);
//         else
//             jsstr_release(jsstr);
//         return S_OK;
//     }
//
//     if(is_object_instance(argv[0])) {
//         regexp = iface_to_jsdisp(get_object(argv[0]));
//         if(regexp && !is_class(regexp, JSCLASS_REGEXP)) {
//             jsdisp_release(regexp);
//             regexp = NULL;
//         }
//     }
//
//     if(!regexp) {
//         hres = to_flat_string(ctx, argv[0], &match_jsstr, &match_str);
//         if(FAILED(hres)) {
//             jsstr_release(jsstr);
//             return hres;
//         }
//     }
//
//     if(argc >= 2) {
//         if(is_object_instance(argv[1])) {
//             rep_func = iface_to_jsdisp(get_object(argv[1]));
//             if(rep_func && !is_class(rep_func, JSCLASS_FUNCTION)) {
//                 jsdisp_release(rep_func);
//                 rep_func = NULL;
//             }
//         }
//
//         if(!rep_func) {
//             hres = to_flat_string(ctx, argv[1], &rep_jsstr, &rep_str);
//             if(SUCCEEDED(hres))
//                 rep_len = jsstr_length(rep_jsstr);
//         }
//     }
//
//     if(SUCCEEDED(hres)) {
//         const WCHAR *ecp = str;
//
//         while(1) {
//             if(regexp) {
//                 hres = regexp_match_next(ctx, regexp, re_flags, jsstr, &match);
//                 re_flags = (re_flags | REM_CHECK_GLOBAL) & (~REM_ALLOC_RESULT);
//
//                 if(hres == S_FALSE) {
//                     hres = S_OK;
//                     break;
//                 }
//                 if(FAILED(hres))
//                     break;
//
//                 last_match.cp = match->cp;
//                 last_match.match_len = match->match_len;
//             }else {
//                 if(re_flags & REM_ALLOC_RESULT) {
//                     re_flags &= ~REM_ALLOC_RESULT;
//                     match = &last_match;
//                     match->cp = str;
//                 }
//
//                 match->cp = wcsstr(match->cp, match_str);
//                 if(!match->cp)
//                     break;
//                 match->match_len = jsstr_length(match_jsstr);
//                 match->cp += match->match_len;
//             }
//
//             hres = strbuf_append(&ret, ecp, match->cp-ecp-match->match_len);
//             ecp = match->cp;
//             if(FAILED(hres))
//                 break;
//
//             if(rep_func) {
//                 jsstr_t *cstr;
//
//                 hres = rep_call(ctx, rep_func, jsstr, str, match, &cstr);
//                 if(FAILED(hres))
//                     break;
//
//                 hres = strbuf_append_jsstr(&ret, cstr);
//                 jsstr_release(cstr);
//                 if(FAILED(hres))
//                     break;
//             }else if(rep_str && regexp) {
//                 const WCHAR *ptr = rep_str, *ptr2;
//
//                 while((ptr2 = wcschr(ptr, '$'))) {
//                     hres = strbuf_append(&ret, ptr, ptr2-ptr);
//                     if(FAILED(hres))
//                         break;
//
//                     switch(ptr2[1]) {
//                     case '$':
//                         hres = strbuf_append(&ret, ptr2, 1);
//                         ptr = ptr2+2;
//                         break;
//                     case '&':
//                         hres = strbuf_append(&ret, match->cp-match->match_len, match->match_len);
//                         ptr = ptr2+2;
//                         break;
//                     case '`':
//                         hres = strbuf_append(&ret, str, match->cp-str-match->match_len);
//                         ptr = ptr2+2;
//                         break;
//                     case '\'':
//                         hres = strbuf_append(&ret, ecp, (str+jsstr_length(jsstr))-ecp);
//                         ptr = ptr2+2;
//                         break;
//                     default: {
//                         DWORD idx;
//
//                         if(!is_digit(ptr2[1])) {
//                             hres = strbuf_append(&ret, ptr2, 1);
//                             ptr = ptr2+1;
//                             break;
//                         }
//
//                         idx = ptr2[1] - '0';
//                         if(is_digit(ptr2[2]) && idx*10 + (ptr2[2]-'0') <= match->paren_count) {
//                             idx = idx*10 + (ptr[2]-'0');
//                             ptr = ptr2+3;
//                         }else if(idx && idx <= match->paren_count) {
//                             ptr = ptr2+2;
//                         }else {
//                             hres = strbuf_append(&ret, ptr2, 1);
//                             ptr = ptr2+1;
//                             break;
//                         }
//
//                         if(match->parens[idx-1].index != -1)
//                             hres = strbuf_append(&ret, str+match->parens[idx-1].index,
//                                     match->parens[idx-1].length);
//                     }
//                     }
//
//                     if(FAILED(hres))
//                         break;
//                 }
//
//                 if(SUCCEEDED(hres))
//                     hres = strbuf_append(&ret, ptr, (rep_str+rep_len)-ptr);
//                 if(FAILED(hres))
//                     break;
//             }else if(rep_str) {
//                 hres = strbuf_append(&ret, rep_str, rep_len);
//                 if(FAILED(hres))
//                     break;
//             }else {
//                 hres = strbuf_append(&ret, L"undefined", ARRAY_SIZE(L"undefined")-1);
//                 if(FAILED(hres))
//                     break;
//             }
//
//             if(!regexp)
//                 break;
//             else if(!match->match_len)
//                 match->cp++;
//         }
//
//         if(SUCCEEDED(hres))
//             hres = strbuf_append(&ret, ecp, str+jsstr_length(jsstr)-ecp);
//     }
//
//     if(rep_func)
//         jsdisp_release(rep_func);
//     if(rep_str)
//         jsstr_release(rep_jsstr);
//     if(match_str)
//         jsstr_release(match_jsstr);
//     if(regexp)
//         free(match);
//
//     if(SUCCEEDED(hres) && last_match.cp && regexp) {
//         jsstr_release(ctx->last_match);
//         ctx->last_match = jsstr_addref(jsstr);
//         ctx->last_match_index = last_match.cp-str-last_match.match_len;
//         ctx->last_match_length = last_match.match_len;
//     }
//
//     if(regexp)
//         jsdisp_release(regexp);
//     jsstr_release(jsstr);
//
//     if(SUCCEEDED(hres) && r) {
//         jsstr_t *ret_str;
//
//         ret_str = jsstr_alloc_len(ret.buf, ret.len);
//         if(!ret_str) {
//             free(ret.buf);
//             return E_OUTOFMEMORY;
//         }
//
//         TRACE("= %s\n", debugstr_jsstr(ret_str));
//         *r = jsval_string(ret_str);
//     }
//
//     free(ret.buf);
//     return hres;
// }
//
// static HRESULT String_search(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     jsdisp_t *regexp = NULL;
//     const WCHAR *str;
//     jsstr_t *jsstr;
//     match_state_t match, *match_ptr = &match;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_string_flat_val(ctx, vthis, &jsstr, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(!argc) {
//         if(r)
//             *r = jsval_null();
//         jsstr_release(jsstr);
//         return S_OK;
//     }
//
//     if(is_object_instance(argv[0])) {
//         regexp = iface_to_jsdisp(get_object(argv[0]));
//         if(regexp && !is_class(regexp, JSCLASS_REGEXP)) {
//             jsdisp_release(regexp);
//             regexp = NULL;
//         }
//     }
//
//     if(!regexp) {
//         hres = create_regexp_var(ctx, argv[0], NULL, &regexp);
//         if(FAILED(hres)) {
//             jsstr_release(jsstr);
//             return hres;
//         }
//     }
//
//     match.cp = str;
//     hres = regexp_match_next(ctx, regexp, REM_RESET_INDEX|REM_NO_PARENS, jsstr, &match_ptr);
//     jsstr_release(jsstr);
//     jsdisp_release(regexp);
//     if(FAILED(hres))
//         return hres;
//
//     if(r)
//         *r = jsval_number(hres == S_OK ? match.cp-match.match_len-str : -1);
//     return S_OK;
// }
//
// /* ECMA-262 3rd Edition    15.5.4.13 */
// static HRESULT String_slice(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     int start=0, end, length;
//     jsstr_t *str;
//     double d;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     length = jsstr_length(str);
//     if(argc) {
//         hres = to_integer(ctx, argv[0], &d);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//
//         if(is_int32(d)) {
//             start = d;
//             if(start < 0) {
//                 start = length + start;
//                 if(start < 0)
//                     start = 0;
//             }else if(start > length) {
//                 start = length;
//             }
//         }else if(d > 0) {
//             start = length;
//         }
//     }
//
//     if(argc >= 2) {
//         hres = to_integer(ctx, argv[1], &d);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//
//         if(is_int32(d)) {
//             end = d;
//             if(end < 0) {
//                 end = length + end;
//                 if(end < 0)
//                     end = 0;
//             }else if(end > length) {
//                 end = length;
//             }
//         }else {
//             end = d < 0.0 ? 0 : length;
//         }
//     }else {
//         end = length;
//     }
//
//     if(end < start)
//         end = start;
//
//     if(r) {
//         jsstr_t *retstr = jsstr_substr(str, start, end-start);
//         if(!retstr) {
//             jsstr_release(str);
//             return E_OUTOFMEMORY;
//         }
//
//         *r = jsval_string(retstr);
//     }
//
//     jsstr_release(str);
//     return S_OK;
// }
//
// static HRESULT String_small(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attributeless_tag_format(ctx, vthis, r, L"SMALL");
// }
//
// static HRESULT String_split(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     match_state_t match_result, *match_ptr = &match_result;
//     size_t length, i = 0, match_len = 0;
//     const WCHAR *ptr, *ptr2, *str, *match_str = NULL;
//     unsigned limit = ~0u;
//     jsdisp_t *array, *regexp = NULL;
//     jsstr_t *jsstr, *match_jsstr, *tmp_str;
//     HRESULT hres;
//
//     hres = get_string_flat_val(ctx, vthis, &jsstr, &str);
//     if(FAILED(hres))
//         return hres;
//     length = jsstr_length(jsstr);
//
//     TRACE("%s\n", debugstr_wn(str, length));
//
//     if(!argc || (is_undefined(argv[0]) && ctx->version >= SCRIPTLANGUAGEVERSION_ES5)) {
//         if(!r)
//             return S_OK;
//
//         hres = create_array(ctx, 0, &array);
//         if(FAILED(hres))
//             return hres;
//
//         /* NOTE: according to spec, we should respect limit argument here (if provided).
//          * We have a test showing that it's broken in native IE. */
//         hres = jsdisp_propput_idx(array, 0, jsval_string(jsstr));
//         if(FAILED(hres)) {
//             jsdisp_release(array);
//             return hres;
//         }
//
//         *r = jsval_obj(array);
//         return S_OK;
//     }
//
//     if(argc > 1 && !is_undefined(argv[1])) {
//         hres = to_uint32(ctx, argv[1], &limit);
//         if(FAILED(hres)) {
//             jsstr_release(jsstr);
//             return hres;
//         }
//     }
//
//     if(is_object_instance(argv[0])) {
//         regexp = iface_to_jsdisp(get_object(argv[0]));
//         if(regexp) {
//             if(!is_class(regexp, JSCLASS_REGEXP)) {
//                 jsdisp_release(regexp);
//                 regexp = NULL;
//             }
//         }
//     }
//
//     if(!regexp) {
//         hres = to_flat_string(ctx, argv[0], &match_jsstr, &match_str);
//         if(FAILED(hres)) {
//             jsstr_release(jsstr);
//             return hres;
//         }
//
//         match_len = jsstr_length(match_jsstr);
//         if(!match_len) {
//             jsstr_release(match_jsstr);
//             match_str = NULL;
//         }
//     }
//
//     hres = create_array(ctx, 0, &array);
//
//     if(SUCCEEDED(hres)) {
//         ptr = str;
//         match_result.cp = str;
//         while(i < limit) {
//             if(regexp) {
//                 hres = regexp_match_next(ctx, regexp, REM_NO_PARENS, jsstr, &match_ptr);
//                 if(hres != S_OK)
//                     break;
//                 TRACE("got match %d %ld\n", (int)(match_result.cp - match_result.match_len - str), match_result.match_len);
//                 if(!match_result.match_len) {
//                     /* If an empty string is matched, prevent including any match in the result */
//                     if(!length) {
//                         limit = 0;
//                         break;
//                     }
//                     if(match_result.cp == ptr) {
//                         match_result.cp++;
//                         hres = regexp_match_next(ctx, regexp, REM_NO_PARENS, jsstr, &match_ptr);
//                         if(hres != S_OK)
//                             break;
//                         TRACE("retried, got match %d %ld\n", (int)(match_result.cp - match_result.match_len - str),
//                               match_result.match_len);
//                     }
//                     if(!match_result.match_len && match_result.cp == str + length)
//                         break;
//                 }
//                 ptr2 = match_result.cp - match_result.match_len;
//             }else if(match_str) {
//                 ptr2 = wcsstr(ptr, match_str);
//                 if(!ptr2)
//                     break;
//             }else {
//                 if(!*ptr)
//                     break;
//                 ptr2 = ptr+1;
//             }
//
//             if(!regexp || ptr2 > ptr || ctx->version >= SCRIPTLANGUAGEVERSION_ES5) {
//                 tmp_str = jsstr_alloc_len(ptr, ptr2-ptr);
//                 if(!tmp_str) {
//                     hres = E_OUTOFMEMORY;
//                     break;
//                 }
//
//                 hres = jsdisp_propput_idx(array, i++, jsval_string(tmp_str));
//                 jsstr_release(tmp_str);
//                 if(FAILED(hres))
//                     break;
//             }
//
//             if(regexp)
//                 ptr = match_result.cp;
//             else if(match_str)
//                 ptr = ptr2 + match_len;
//             else
//                 ptr++;
//         }
//     }
//
//     if(SUCCEEDED(hres) && (match_str || regexp) && i<limit) {
//         DWORD len = (str+length) - ptr;
//
//         if(len || match_str || !length || ctx->version >= SCRIPTLANGUAGEVERSION_ES5) {
//             tmp_str = jsstr_alloc_len(ptr, len);
//
//             if(tmp_str) {
//                 hres = jsdisp_propput_idx(array, i, jsval_string(tmp_str));
//                 jsstr_release(tmp_str);
//             }else {
//                 hres = E_OUTOFMEMORY;
//             }
//         }
//     }
//
//     if(regexp)
//         jsdisp_release(regexp);
//     if(match_str)
//         jsstr_release(match_jsstr);
//     jsstr_release(jsstr);
//
//     if(SUCCEEDED(hres) && r)
//         *r = jsval_obj(array);
//     else
//         jsdisp_release(array);
//
//     return hres;
// }
//
// static HRESULT String_strike(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attributeless_tag_format(ctx, vthis, r, L"STRIKE");
// }
//
// static HRESULT String_sub(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attributeless_tag_format(ctx, vthis, r, L"SUB");
// }
//
// /* ECMA-262 3rd Edition    15.5.4.15 */
// static HRESULT String_substring(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     INT start=0, end, length;
//     jsstr_t *str;
//     double d;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     length = jsstr_length(str);
//     if(argc >= 1) {
//         hres = to_integer(ctx, argv[0], &d);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//
//         if(d >= 0)
//             start = is_int32(d) ? min(length, d) : length;
//     }
//
//     if(argc >= 2) {
//         hres = to_integer(ctx, argv[1], &d);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//
//         if(d >= 0)
//             end = is_int32(d) ? min(length, d) : length;
//         else
//             end = 0;
//     }else {
//         end = length;
//     }
//
//     if(start > end) {
//         INT tmp = start;
//         start = end;
//         end = tmp;
//     }
//
//     if(r) {
//         jsstr_t *ret = jsstr_substr(str, start, end-start);
//         if(ret)
//             *r = jsval_string(ret);
//         else
//             hres = E_OUTOFMEMORY;
//     }
//     jsstr_release(str);
//     return hres;
// }
//
// /* ECMA-262 3rd Edition    B.2.3 */
// static HRESULT String_substr(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     int start=0, len, length;
//     jsstr_t *str;
//     double d;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     length = jsstr_length(str);
//     if(argc >= 1) {
//         hres = to_integer(ctx, argv[0], &d);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//
//         if(d >= 0)
//             start = is_int32(d) ? min(length, d) : length;
//     }
//
//     if(argc >= 2) {
//         hres = to_integer(ctx, argv[1], &d);
//         if(FAILED(hres)) {
//             jsstr_release(str);
//             return hres;
//         }
//
//         if(d >= 0.0)
//             len = is_int32(d) ? min(length-start, d) : length-start;
//         else
//             len = 0;
//     }else {
//         len = length-start;
//     }
//
//     hres = S_OK;
//     if(r) {
//         jsstr_t *ret = jsstr_substr(str, start, len);
//         if(ret)
//             *r = jsval_string(ret);
//         else
//             hres = E_OUTOFMEMORY;
//     }
//
//     jsstr_release(str);
//     return hres;
// }
//
// static HRESULT String_sup(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     return do_attributeless_tag_format(ctx, vthis, r, L"SUP");
// }
//
// static HRESULT to_upper_case(script_ctx_t *ctx, jsval_t vthis, jsval_t *r)
// {
//     jsstr_t *str;
//     HRESULT hres;
//
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(r) {
//         unsigned len = jsstr_length(str);
//         jsstr_t *ret;
//         WCHAR *buf;
//
//         ret = jsstr_alloc_buf(len, &buf);
//         if(!ret) {
//             jsstr_release(str);
//             return E_OUTOFMEMORY;
//         }
//
//         jsstr_flush(str, buf);
//         for (; len--; buf++) *buf = towupper(*buf);
//
//         *r = jsval_string(ret);
//     }
//     jsstr_release(str);
//     return S_OK;
// }
//
// static HRESULT to_lower_case(script_ctx_t *ctx, jsval_t vthis, jsval_t *r)
// {
//     jsstr_t *str;
//     HRESULT hres;
//
//
//     hres = get_string_val(ctx, vthis, &str);
//     if(FAILED(hres))
//         return hres;
//
//     if(r) {
//         unsigned len = jsstr_length(str);
//         jsstr_t *ret;
//         WCHAR *buf;
//
//         ret = jsstr_alloc_buf(len, &buf);
//         if(!ret) {
//             jsstr_release(str);
//             return E_OUTOFMEMORY;
//         }
//
//         jsstr_flush(str, buf);
//         for (; len--; buf++) *buf = towlower(*buf);
//
//         *r = jsval_string(ret);
//     }
//     jsstr_release(str);
//     return S_OK;
// }
//
// static HRESULT String_toLowerCase(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//     return to_lower_case(ctx, vthis, r);
// }
//
// static HRESULT String_toUpperCase(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//     return to_upper_case(ctx, vthis, r);
// }
//
// static HRESULT String_toLocaleLowerCase(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//     return to_lower_case(ctx, vthis, r);
// }
//
// static HRESULT String_toLocaleUpperCase(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     TRACE("\n");
//     return to_upper_case(ctx, vthis, r);
// }
//
// static HRESULT String_trim(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc,
//         jsval_t *argv, jsval_t *r)
// {
//     const WCHAR *str, *begin, *end;
//     jsstr_t *jsstr;
//     unsigned len;
//     HRESULT hres;
//
//     if(is_undefined(vthis) || is_null(vthis))
//         return JS_E_OBJECT_EXPECTED;
//
//     hres = to_flat_string(ctx, vthis, &jsstr, &str);
//     if(FAILED(hres)) {
//         WARN("to_flat_string failed: %08lx\n", hres);
//         return hres;
//     }
//     len = jsstr_length(jsstr);
//     TRACE("%s\n", debugstr_wn(str, len));
//
//     for(begin = str, end = str + len; begin < end && iswspace(*begin); begin++);
//     while(end > begin + 1 && iswspace(*(end-1))) end--;
//
//     if(r) {
//         jsstr_t *ret;
//
//         if(begin == str && end == str + len)
//             ret = jsstr_addref(jsstr);
//         else
//             ret = jsstr_alloc_len(begin, end - begin);
//         if(ret)
//             *r = jsval_string(ret);
//         else
//             hres = E_OUTOFMEMORY;
//     }
//     jsstr_release(jsstr);
//     return hres;
// }
//
// static HRESULT String_localeCompare(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static void String_destructor(jsdisp_t *dispex)
// {
//     StringInstance *This = string_from_jsdisp(dispex);
//
//     jsstr_release(This->str);
// }
//
// static HRESULT String_lookup_prop(jsdisp_t *jsdisp, const WCHAR *name, unsigned flags, struct property_info *desc)
// {
//     StringInstance *string = string_from_jsdisp(jsdisp);
//
//     /*
//      * NOTE: For invoke version < 2, indexed array is not implemented at all.
//      * Newer jscript.dll versions implement it on string type, not class,
//      * which is not how it should work according to spec. IE9+ implements it
//      * properly.
//      */
//     if(string->dispex.ctx->version < 2)
//         return DISP_E_UNKNOWNNAME;
//
//     return jsdisp_index_lookup(&string->dispex, name, jsstr_length(string->str), desc);
// }
//
// static HRESULT String_next_prop(jsdisp_t *jsdisp, unsigned id, struct property_info *desc)
// {
//     StringInstance *string = string_from_jsdisp(jsdisp);
//
//     if(string->dispex.ctx->version < 2)
//         return S_FALSE;
//
//     return jsdisp_next_index(&string->dispex, jsstr_length(string->str), id, desc);
// }
//
// static HRESULT String_prop_get(jsdisp_t *jsdisp, unsigned idx, jsval_t *r)
// {
//     StringInstance *string = string_from_jsdisp(jsdisp);
//     jsstr_t *ret;
//
//     ret = jsstr_substr(string->str, idx, 1);
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     TRACE("%p[%u] = %s\n", string, idx, debugstr_jsstr(ret));
//
//     *r = jsval_string(ret);
//     return S_OK;
// }
//
// static const builtin_prop_t String_props[] = {
//     {L"anchor",                String_anchor,                PROPF_METHOD|1},
//     {L"big",                   String_big,                   PROPF_METHOD},
//     {L"blink",                 String_blink,                 PROPF_METHOD},
//     {L"bold",                  String_bold,                  PROPF_METHOD},
//     {L"charAt",                String_charAt,                PROPF_METHOD|1},
//     {L"charCodeAt",            String_charCodeAt,            PROPF_METHOD|1},
//     {L"concat",                String_concat,                PROPF_METHOD|1},
//     {L"fixed",                 String_fixed,                 PROPF_METHOD},
//     {L"fontcolor",             String_fontcolor,             PROPF_METHOD|1},
//     {L"fontsize",              String_fontsize,              PROPF_METHOD|1},
//     {L"indexOf",               String_indexOf,               PROPF_METHOD|2},
//     {L"italics",               String_italics,               PROPF_METHOD},
//     {L"lastIndexOf",           String_lastIndexOf,           PROPF_METHOD|2},
//     {L"length",                NULL,0,                       String_get_length},
//     {L"link",                  String_link,                  PROPF_METHOD|1},
//     {L"localeCompare",         String_localeCompare,         PROPF_METHOD|1},
//     {L"match",                 String_match,                 PROPF_METHOD|1},
//     {L"replace",               String_replace,               PROPF_METHOD|1},
//     {L"search",                String_search,                PROPF_METHOD},
//     {L"slice",                 String_slice,                 PROPF_METHOD},
//     {L"small",                 String_small,                 PROPF_METHOD},
//     {L"split",                 String_split,                 PROPF_METHOD|2},
//     {L"strike",                String_strike,                PROPF_METHOD},
//     {L"sub",                   String_sub,                   PROPF_METHOD},
//     {L"substr",                String_substr,                PROPF_METHOD|2},
//     {L"substring",             String_substring,             PROPF_METHOD|2},
//     {L"sup",                   String_sup,                   PROPF_METHOD},
//     {L"toLocaleLowerCase",     String_toLocaleLowerCase,     PROPF_METHOD},
//     {L"toLocaleUpperCase",     String_toLocaleUpperCase,     PROPF_METHOD},
//     {L"toLowerCase",           String_toLowerCase,           PROPF_METHOD},
//     {L"toString",              String_toString,              PROPF_METHOD},
//     {L"toUpperCase",           String_toUpperCase,           PROPF_METHOD},
//     {L"trim",                  String_trim,                  PROPF_ES5|PROPF_METHOD},
//     {L"valueOf",               String_valueOf,               PROPF_METHOD}
// };
//
// static const builtin_info_t String_info = {
//     .class      = JSCLASS_STRING,
//     .props_cnt  = ARRAY_SIZE(String_props),
//     .props      = String_props,
//     .destructor = String_destructor,
// };
//
// static const builtin_prop_t StringInst_props[] = {
//     {L"length",                NULL,0,                       String_get_length}
// };
//
// static const builtin_info_t StringInst_info = {
//     .class       = JSCLASS_STRING,
//     .props_cnt   = ARRAY_SIZE(StringInst_props),
//     .props       = StringInst_props,
//     .destructor  = String_destructor,
//     .lookup_prop = String_lookup_prop,
//     .next_prop   = String_next_prop,
//     .prop_get    = String_prop_get,
// };
//
// /* ECMA-262 3rd Edition    15.5.3.2 */
// static HRESULT StringConstr_fromCharCode(script_ctx_t *ctx, jsval_t vthis, WORD flags,
//         unsigned argc, jsval_t *argv, jsval_t *r)
// {
//     WCHAR *ret_str;
//     UINT32 i, code;
//     jsstr_t *ret;
//     HRESULT hres;
//
//     TRACE("\n");
//
//     ret = jsstr_alloc_buf(argc, &ret_str);
//     if(!ret)
//         return E_OUTOFMEMORY;
//
//     for(i=0; i<argc; i++) {
//         hres = to_uint32(ctx, argv[i], &code);
//         if(FAILED(hres)) {
//             jsstr_release(ret);
//             return hres;
//         }
//
//         ret_str[i] = code;
//     }
//
//     if(r)
//         *r = jsval_string(ret);
//     else
//         jsstr_release(ret);
//     return S_OK;
// }
//
// static HRESULT StringConstr_value(script_ctx_t *ctx, jsval_t vthis, WORD flags, unsigned argc, jsval_t *argv,
//         jsval_t *r)
// {
//     HRESULT hres = S_OK;
//
//     TRACE("\n");
//
//     switch(flags) {
//     case INVOKE_FUNC: {
//         jsstr_t *str;
//
//         if(argc) {
//             hres = to_string(ctx, argv[0], &str);
//             if(FAILED(hres))
//                 return hres;
//         }else {
//             str = jsstr_empty();
//         }
//
//         if(r) *r = jsval_string(str);
//         else  jsstr_release(str);
//         break;
//     }
//     case DISPATCH_CONSTRUCT: {
//         jsstr_t *str;
//         jsdisp_t *ret;
//
//         if(argc) {
//             hres = to_string(ctx, argv[0], &str);
//             if(FAILED(hres))
//                 return hres;
//         }else {
//             str = jsstr_empty();
//         }
//
//         if(r) {
//             hres = create_string(ctx, str, &ret);
//             if(SUCCEEDED(hres)) *r = jsval_obj(ret);
//         }
//         jsstr_release(str);
//         return hres;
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
// static HRESULT string_alloc(script_ctx_t *ctx, jsdisp_t *object_prototype, jsstr_t *str, StringInstance **ret)
// {
//     StringInstance *string;
//     HRESULT hres;
//
//     string = calloc(1, sizeof(StringInstance));
//     if(!string)
//         return E_OUTOFMEMORY;
//
//     if(object_prototype)
//         hres = init_dispex(&string->dispex, ctx, &String_info, object_prototype);
//     else
//         hres = init_dispex_from_constr(&string->dispex, ctx, &StringInst_info, ctx->string_constr);
//     if(FAILED(hres)) {
//         free(string);
//         return hres;
//     }
//
//     string->str = jsstr_addref(str);
//     *ret = string;
//     return S_OK;
// }
//
// static const builtin_prop_t StringConstr_props[] = {
//     {L"fromCharCode",    StringConstr_fromCharCode,    PROPF_METHOD},
// };
//
// static const builtin_info_t StringConstr_info = {
//     .class     = JSCLASS_FUNCTION,
//     .call      = Function_value,
//     .props_cnt = ARRAY_SIZE(StringConstr_props),
//     .props     = StringConstr_props,
// };
//
// HRESULT create_string_constr(script_ctx_t *ctx, jsdisp_t *object_prototype, jsdisp_t **ret)
// {
//     StringInstance *string;
//     HRESULT hres;
//
//     hres = string_alloc(ctx, object_prototype, jsstr_empty(), &string);
//     if(FAILED(hres))
//         return hres;
//
//     hres = create_builtin_constructor(ctx, StringConstr_value, L"String", &StringConstr_info,
//             PROPF_CONSTR|1, &string->dispex, ret);
//
//     jsdisp_release(&string->dispex);
//     return hres;
// }
//
// HRESULT create_string(script_ctx_t *ctx, jsstr_t *str, jsdisp_t **ret)
// {
//     StringInstance *string;
//     HRESULT hres;
//
//     hres = string_alloc(ctx, NULL, str, &string);
//     if(FAILED(hres))
//         return hres;
//
//     *ret = &string->dispex;
//     return S_OK;
//
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
