use crate::vbscript::interp::clear_ei;
use crate::vbscript::vbscript::create_ax_site;
use crate::vbscript::vbscript_main::get_vbscript_error_string;
use crate::vbscript::vbscript_main::get_vbscript_string;
use crate::vbscript::vbdisp::map_hres;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_0267D84F5FEB: [u16; 6] = [0x0043u16, 0x006C, 0x0065, 0x0061, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_08E65B2DF2FA: [u16; 7] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_2EC0561DCE5B: [u16; 7] = [0x004Eu16, 0x0075, 0x006D, 0x0062, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_5CD51F29788A: [u16; 9] = [0x0048u16, 0x0065, 0x006C, 0x0070, 0x0046, 0x0069, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_6AC123285056: [u16; 12] = [
    0x0044u16, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_707FBF0323D4: [u16; 12] = [
    0x0048u16, 0x0065, 0x006C, 0x0070, 0x0043, 0x006F, 0x006E, 0x0074, 0x0065, 0x0078,
    0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_BFF38753F868: [u16; 6] = [0x0052u16, 0x0061, 0x0069, 0x0073, 0x0065, 0x0000];

#[no_mangle]
pub static mut GUID_CUSTOM_CONFIRMOBJECTSAFETY: GUID = _GUID {
    Data1: 0x10200490 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xfa38 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut emptyW: [WCHAR; 1] = [0 as ::core::ffi::c_int as WCHAR];

static mut vbscriptW: [WCHAR; 9] = [
    'V' as i32 as WCHAR,
    'B' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut vbCr: string_constant_t = string_constant_t {
    len: 1 as UINT16,
    buf: ['\r' as i32 as WCHAR, 0, 0, 0, 0, 0, 0],
};

static mut vbCrLf: string_constant_t = string_constant_t {
    len: 2 as UINT16,
    buf: ['\r' as i32 as WCHAR, '\n' as i32 as WCHAR, 0, 0, 0, 0, 0],
};

static mut vbNewLine: string_constant_t = string_constant_t {
    len: 2 as UINT16,
    buf: ['\r' as i32 as WCHAR, '\n' as i32 as WCHAR, 0, 0, 0, 0, 0],
};

static mut vbFormFeed: string_constant_t = string_constant_t {
    len: 1 as UINT16,
    buf: [0xc as ::core::ffi::c_int as WCHAR, 0, 0, 0, 0, 0, 0],
};

static mut vbLf: string_constant_t = string_constant_t {
    len: 1 as UINT16,
    buf: ['\n' as i32 as WCHAR, 0, 0, 0, 0, 0, 0],
};

static mut vbNullChar: string_constant_t = string_constant_t {
    len: 1 as UINT16,
    buf: [0; 7],
};

static mut vbNullString: string_constant_t = string_constant_t {
    len: 0 as UINT16,
    buf: [0; 7],
};

static mut vbTab: string_constant_t = string_constant_t {
    len: 1 as UINT16,
    buf: ['\t' as i32 as WCHAR, 0, 0, 0, 0, 0, 0],
};

static mut vbVerticalTab: string_constant_t = string_constant_t {
    len: 1 as UINT16,
    buf: [0xb as ::core::ffi::c_int as WCHAR, 0, 0, 0, 0, 0, 0],
};

static mut global_props: [builtin_prop_t; 194] = [
        _builtin_prop_t {
            name: ::core::ptr::null::<WCHAR>(),
            proc: None,
            flags: 0,
            min_args: 0,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"A\0b\0s\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Abs
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"A\0r\0r\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Array
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: MAXDWORD as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"A\0s\0c\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Asc
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"A\0s\0c\0B\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_AscB
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"A\0s\0c\0W\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_AscW
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"A\0t\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Atn
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"C\0B\0o\0o\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CBool
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"C\0B\0y\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CByte
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"C\0C\0u\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CCur
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"C\0D\0a\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CDate
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"C\0D\0b\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CDbl
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"C\0h\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Chr
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"C\0h\0r\0B\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_ChrB
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"C\0h\0r\0W\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_ChrW
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"C\0I\0n\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CInt
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"C\0L\0n\0g\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CLng
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"C\0o\0s\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Cos
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
                *b"C\0r\0e\0a\0t\0e\0O\0b\0j\0e\0c\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CreateObject
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"C\0S\0n\0g\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CSng
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"C\0S\0t\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_CStr
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"D\0a\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Date
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"D\0a\0t\0e\0A\0d\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_DateAdd
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 3 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"D\0a\0t\0e\0D\0i\0f\0f\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_DateDiff
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 3 as ::core::ffi::c_uint,
            max_args: 5 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"D\0a\0t\0e\0P\0a\0r\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_DatePart
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 4 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"D\0a\0t\0e\0S\0e\0r\0i\0a\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_DateSerial
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 3 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"D\0a\0t\0e\0V\0a\0l\0u\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_DateValue
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"D\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Day
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"E\0r\0a\0s\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Erase
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"E\0r\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Err
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: BP_GETPUT as DWORD,
            min_args: 0,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"E\0s\0c\0a\0p\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Escape
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"E\0v\0a\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Eval
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"E\0x\0e\0c\0u\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Execute
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"E\0x\0e\0c\0u\0t\0e\0G\0l\0o\0b\0a\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_ExecuteGlobal
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"E\0x\0p\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Exp
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"F\0i\0l\0t\0e\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Filter
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 4 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"F\0i\0x\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Fix
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 30], [::core::ffi::c_ushort; 15]>(
                *b"F\0o\0r\0m\0a\0t\0C\0u\0r\0r\0e\0n\0c\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_FormatCurrency
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 5 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 30], [::core::ffi::c_ushort; 15]>(
                *b"F\0o\0r\0m\0a\0t\0D\0a\0t\0e\0T\0i\0m\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_FormatDateTime
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
                *b"F\0o\0r\0m\0a\0t\0N\0u\0m\0b\0e\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_FormatNumber
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 5 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"F\0o\0r\0m\0a\0t\0P\0e\0r\0c\0e\0n\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_FormatPercent
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 5 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"G\0e\0t\0O\0b\0j\0e\0c\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_GetObject
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"G\0e\0t\0R\0e\0f\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_GetRef
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"H\0e\0x\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Hex
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"H\0o\0u\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Hour
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"I\0n\0p\0u\0t\0B\0o\0x\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_InputBox
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 7 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"I\0n\0S\0t\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_InStr
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 4 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"I\0n\0S\0t\0r\0B\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_InStrB
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 3 as ::core::ffi::c_uint,
            max_args: 4 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"I\0n\0S\0t\0r\0R\0e\0v\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_InStrRev
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 4 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"I\0n\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Int
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"I\0s\0A\0r\0r\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_IsArray
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"I\0s\0D\0a\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_IsDate
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"I\0s\0E\0m\0p\0t\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_IsEmpty
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"I\0s\0N\0u\0l\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_IsNull
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"I\0s\0N\0u\0m\0e\0r\0i\0c\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_IsNumeric
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"I\0s\0O\0b\0j\0e\0c\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_IsObject
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"J\0o\0i\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Join
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"L\0B\0o\0u\0n\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_LBound
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"L\0C\0a\0s\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_LCase
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"L\0e\0f\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Left
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"L\0e\0f\0t\0B\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_LeftB
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"L\0e\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Len
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"L\0e\0n\0B\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_LenB
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
                *b"L\0o\0a\0d\0P\0i\0c\0t\0u\0r\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_LoadPicture
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"L\0o\0g\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Log
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"L\0T\0r\0i\0m\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_LTrim
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"M\0i\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Mid
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 3 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"M\0i\0d\0B\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_MidB
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 3 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"M\0i\0n\0u\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Minute
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"M\0o\0n\0t\0h\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Month
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"M\0o\0n\0t\0h\0N\0a\0m\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_MonthName
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"M\0s\0g\0B\0o\0x\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_MsgBox
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 5 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"N\0o\0w\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Now
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"O\0c\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Oct
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"R\0a\0n\0d\0o\0m\0i\0z\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Randomize
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"R\0e\0p\0l\0a\0c\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Replace
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 3 as ::core::ffi::c_uint,
            max_args: 6 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"R\0G\0B\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_RGB
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 3 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"R\0i\0g\0h\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Right
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"R\0i\0g\0h\0t\0B\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_RightB
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"R\0n\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Rnd
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"R\0o\0u\0n\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Round
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"R\0T\0r\0i\0m\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_RTrim
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
                *b"S\0c\0r\0i\0p\0t\0E\0n\0g\0i\0n\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_ScriptEngine
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 50], [::core::ffi::c_ushort; 25]>(
                *b"S\0c\0r\0i\0p\0t\0E\0n\0g\0i\0n\0e\0B\0u\0i\0l\0d\0V\0e\0r\0s\0i\0o\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_ScriptEngineBuildVersion
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 50], [::core::ffi::c_ushort; 25]>(
                *b"S\0c\0r\0i\0p\0t\0E\0n\0g\0i\0n\0e\0M\0a\0j\0o\0r\0V\0e\0r\0s\0i\0o\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_ScriptEngineMajorVersion
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 50], [::core::ffi::c_ushort; 25]>(
                *b"S\0c\0r\0i\0p\0t\0E\0n\0g\0i\0n\0e\0M\0i\0n\0o\0r\0V\0e\0r\0s\0i\0o\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_ScriptEngineMinorVersion
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"S\0e\0c\0o\0n\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Second
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"S\0g\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Sgn
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"S\0i\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Sin
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"S\0p\0a\0c\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Space
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"S\0p\0l\0i\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Split
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 4 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"S\0q\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Sqr
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"S\0t\0r\0C\0o\0m\0p\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_StrComp
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 2 as ::core::ffi::c_uint,
            max_args: 3 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"S\0t\0r\0i\0n\0g\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_String
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"S\0t\0r\0R\0e\0v\0e\0r\0s\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_StrReverse
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_ushort; 4]>(
                *b"T\0a\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Tan
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"T\0i\0m\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Time
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"T\0i\0m\0e\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Timer
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 0 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"T\0i\0m\0e\0S\0e\0r\0i\0a\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_TimeSerial
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 3 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"T\0i\0m\0e\0V\0a\0l\0u\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_TimeValue
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"T\0r\0i\0m\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Trim
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"T\0y\0p\0e\0N\0a\0m\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_TypeName
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"U\0B\0o\0u\0n\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_UBound
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"U\0C\0a\0s\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_UCase
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"U\0n\0e\0s\0c\0a\0p\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Unescape
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"V\0a\0r\0T\0y\0p\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_VarType
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0A\0b\0o\0r\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: IDABORT as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
                *b"v\0b\0A\0b\0o\0r\0t\0R\0e\0t\0r\0y\0I\0g\0n\0o\0r\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_ABORTRETRYIGNORE as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
                *b"v\0b\0A\0p\0p\0l\0i\0c\0a\0t\0i\0o\0n\0M\0o\0d\0a\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_APPLMODAL as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0A\0r\0r\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_ARRAY as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
                *b"v\0b\0B\0i\0n\0a\0r\0y\0C\0o\0m\0p\0a\0r\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0B\0l\0a\0c\0k\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"v\0b\0B\0l\0u\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0xff0000 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"v\0b\0B\0o\0o\0l\0e\0a\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_BOOL as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"v\0b\0B\0y\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_UI1 as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0C\0a\0n\0c\0e\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: IDCANCEL as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"v\0b\0C\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_BSTR as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0, // (UINT_PTR)vbCr: filled by init_global
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0C\0r\0i\0t\0i\0c\0a\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_ICONHAND as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"v\0b\0C\0r\0L\0f\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_BSTR as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0, // (UINT_PTR)vbCrLf: filled by init_global
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0C\0u\0r\0r\0e\0n\0c\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_CY as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"v\0b\0C\0y\0a\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0xffff00 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 36], [::core::ffi::c_ushort; 18]>(
                *b"v\0b\0D\0a\0t\0a\0b\0a\0s\0e\0C\0o\0m\0p\0a\0r\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
                *b"v\0b\0D\0a\0t\0a\0O\0b\0j\0e\0c\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_UNKNOWN as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"v\0b\0D\0a\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_DATE as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"v\0b\0D\0e\0c\0i\0m\0a\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_DECIMAL as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 34], [::core::ffi::c_ushort; 17]>(
                *b"v\0b\0D\0e\0f\0a\0u\0l\0t\0B\0u\0t\0t\0o\0n\x001\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_DEFBUTTON1 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 34], [::core::ffi::c_ushort; 17]>(
                *b"v\0b\0D\0e\0f\0a\0u\0l\0t\0B\0u\0t\0t\0o\0n\x002\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_DEFBUTTON2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 34], [::core::ffi::c_ushort; 17]>(
                *b"v\0b\0D\0e\0f\0a\0u\0l\0t\0B\0u\0t\0t\0o\0n\x003\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_DEFBUTTON3 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 34], [::core::ffi::c_ushort; 17]>(
                *b"v\0b\0D\0e\0f\0a\0u\0l\0t\0B\0u\0t\0t\0o\0n\x004\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_DEFBUTTON4 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0D\0o\0u\0b\0l\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_R8 as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0E\0m\0p\0t\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_EMPTY as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0E\0r\0r\0o\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_ERROR as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0E\0x\0c\0l\0a\0m\0a\0t\0i\0o\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_ICONEXCLAMATION as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0F\0a\0l\0s\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VARIANT_FALSE as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
                *b"v\0b\0F\0i\0r\0s\0t\0F\0o\0u\0r\0D\0a\0y\0s\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
                *b"v\0b\0F\0i\0r\0s\0t\0F\0u\0l\0l\0W\0e\0e\0k\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 3 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
                *b"v\0b\0F\0i\0r\0s\0t\0J\0a\0n\x001\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 1 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0F\0o\0r\0m\0F\0e\0e\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_BSTR as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0, // (UINT_PTR)vbFormFeed: filled by init_global
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0F\0r\0i\0d\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 6 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0G\0e\0n\0e\0r\0a\0l\0D\0a\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0G\0r\0e\0e\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0xff00 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0I\0g\0n\0o\0r\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: IDIGNORE as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0I\0n\0f\0o\0r\0m\0a\0t\0i\0o\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_ICONASTERISK as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"v\0b\0I\0n\0t\0e\0g\0e\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_I2 as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"v\0b\0L\0f\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_BSTR as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0, // (UINT_PTR)vbLf: filled by init_global
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"v\0b\0L\0o\0n\0g\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_I4 as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0L\0o\0n\0g\0D\0a\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 1 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0L\0o\0n\0g\0T\0i\0m\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 3 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"v\0b\0M\0a\0g\0e\0n\0t\0a\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0xff00ff as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0M\0o\0n\0d\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
                *b"v\0b\0M\0s\0g\0B\0o\0x\0H\0e\0l\0p\0B\0u\0t\0t\0o\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_HELP as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0M\0s\0g\0B\0o\0x\0R\0i\0g\0h\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_RIGHT as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
                *b"v\0b\0M\0s\0g\0B\0o\0x\0R\0t\0l\0R\0e\0a\0d\0i\0n\0g\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_RTLREADING as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 44], [::core::ffi::c_ushort; 22]>(
                *b"v\0b\0M\0s\0g\0B\0o\0x\0S\0e\0t\0F\0o\0r\0e\0g\0r\0o\0u\0n\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_SETFOREGROUND as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"v\0b\0N\0e\0w\0L\0i\0n\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_BSTR as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0, // (UINT_PTR)vbNewLine: filled by init_global
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"v\0b\0N\0o\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: IDNO as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"v\0b\0N\0u\0l\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_NULL as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0N\0u\0l\0l\0C\0h\0a\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_BSTR as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0, // (UINT_PTR)vbNullChar: filled by init_global
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
                *b"v\0b\0N\0u\0l\0l\0S\0t\0r\0i\0n\0g\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_BSTR as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0, // (UINT_PTR)vbNullString: filled by init_global
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0O\0b\0j\0e\0c\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_DISPATCH as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0O\0b\0j\0e\0c\0t\0E\0r\0r\0o\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0x80040000 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"v\0b\0O\0K\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: IDOK as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0O\0K\0C\0a\0n\0c\0e\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_OKCANCEL as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0O\0K\0O\0n\0l\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_OK as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0Q\0u\0e\0s\0t\0i\0o\0n\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_ICONQUESTION as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"v\0b\0R\0e\0d\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0xff as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0R\0e\0t\0r\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: IDRETRY as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0R\0e\0t\0r\0y\0C\0a\0n\0c\0e\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_RETRYCANCEL as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0S\0a\0t\0u\0r\0d\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 7 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
                *b"v\0b\0S\0h\0o\0r\0t\0D\0a\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
                *b"v\0b\0S\0h\0o\0r\0t\0T\0i\0m\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 4 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0S\0i\0n\0g\0l\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_R4 as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0S\0t\0r\0i\0n\0g\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_BSTR as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0S\0u\0n\0d\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 1 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0S\0y\0s\0t\0e\0m\0M\0o\0d\0a\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_SYSTEMMODAL as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"v\0b\0T\0a\0b\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_BSTR as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0, // (UINT_PTR)vbTab: filled by init_global
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0T\0e\0x\0t\0C\0o\0m\0p\0a\0r\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 1 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 22], [::core::ffi::c_ushort; 11]>(
                *b"v\0b\0T\0h\0u\0r\0s\0d\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 5 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(
                *b"v\0b\0T\0r\0u\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VARIANT_TRUE as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"v\0b\0T\0u\0e\0s\0d\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 3 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
                *b"v\0b\0U\0s\0e\0D\0e\0f\0a\0u\0l\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: -(2 as ::core::ffi::c_int) as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
                *b"v\0b\0U\0s\0e\0S\0y\0s\0t\0e\0m\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 42], [::core::ffi::c_ushort; 21]>(
                *b"v\0b\0U\0s\0e\0S\0y\0s\0t\0e\0m\0D\0a\0y\0O\0f\0W\0e\0e\0k\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 20], [::core::ffi::c_ushort; 10]>(
                *b"v\0b\0V\0a\0r\0i\0a\0n\0t\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: VT_VARIANT as ::core::ffi::c_int as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0V\0e\0r\0t\0i\0c\0a\0l\0T\0a\0b\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_BSTR as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0, // (UINT_PTR)vbVerticalTab: filled by init_global
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
                *b"v\0b\0W\0e\0d\0n\0e\0s\0d\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 4 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0W\0h\0i\0t\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0xffffff as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 18], [::core::ffi::c_ushort; 9]>(
                *b"v\0b\0Y\0e\0l\0l\0o\0w\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: 0xffff as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_ushort; 6]>(
                *b"v\0b\0Y\0e\0s\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: IDYES as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"v\0b\0Y\0e\0s\0N\0o\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_YESNO as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
                *b"v\0b\0Y\0e\0s\0N\0o\0C\0a\0n\0c\0e\0l\0\0\0",
            ) } } as *const WCHAR,
            proc: None,
            flags: BP_GET as DWORD,
            min_args: VT_I2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            max_args: MB_YESNOCANCEL as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_ushort; 8]>(
                *b"W\0e\0e\0k\0d\0a\0y\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Weekday
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 2 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 24], [::core::ffi::c_ushort; 12]>(
                *b"W\0e\0e\0k\0d\0a\0y\0N\0a\0m\0e\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_WeekdayName
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 3 as UINT_PTR,
        },
        _builtin_prop_t {
            name: const { &unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(
                *b"Y\0e\0a\0r\0\0\0",
            ) } } as *const WCHAR,
            proc: Some(
                Global_Year
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 0,
        },
    ];

static mut err_props: [builtin_prop_t; 8] = unsafe {
    [
        _builtin_prop_t {
            name: ::core::ptr::null::<WCHAR>(),
            proc: Some(
                Err_Number
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: BP_GETPUT as DWORD,
            min_args: 0,
            max_args: 0,
        },
        _builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_0267D84F5FEB.as_ptr() as *const WCHAR,
            proc: Some(
                Err_Clear
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0,
            min_args: 0,
            max_args: 0,
        },
        _builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_6AC123285056.as_ptr() as *const WCHAR,
            proc: Some(
                Err_Description
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: BP_GETPUT as DWORD,
            min_args: 0,
            max_args: 0,
        },
        _builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_707FBF0323D4.as_ptr() as *const WCHAR,
            proc: Some(
                Err_HelpContext
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: BP_GETPUT as DWORD,
            min_args: 0,
            max_args: 0,
        },
        _builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_5CD51F29788A.as_ptr() as *const WCHAR,
            proc: Some(
                Err_HelpFile
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: BP_GETPUT as DWORD,
            min_args: 0,
            max_args: 0,
        },
        _builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_2EC0561DCE5B.as_ptr() as *const WCHAR,
            proc: Some(
                Err_Number
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: BP_GETPUT as DWORD,
            min_args: 0,
            max_args: 0,
        },
        _builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_BFF38753F868.as_ptr() as *const WCHAR,
            proc: Some(
                Err_Raise
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: 0 as DWORD,
            min_args: 1 as ::core::ffi::c_uint,
            max_args: 5 as UINT_PTR,
        },
        _builtin_prop_t {
            name: RUSTCONV_C2R_WSTR_08E65B2DF2FA.as_ptr() as *const WCHAR,
            proc: Some(
                Err_Source
                    as unsafe extern "C" fn(
                        *mut BuiltinDisp,
                        *mut VARIANT,
                        ::core::ffi::c_uint,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
            flags: BP_GETPUT as DWORD,
            min_args: 0,
            max_args: 0,
        },
    ]
};


pub const VB_E_CANNOT_CREATE_OBJ: HRESULT = 0x800a01ad_u32 as i32;

pub const VB_E_MK_PARSE_ERROR: HRESULT = 0x800a01b0_u32 as i32;

pub const BP_GET: i32 = 1;

pub const BP_GETPUT: i32 = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct string_constant_t {
    pub len: UINT16,
    pub buf: [WCHAR; 7],
}

pub type Pstring_constant_t = *mut string_constant_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _builtin_prop_t {
    pub name: *const WCHAR,
    // C: `HRESULT (*proc)(BuiltinDisp*,VARIANT*,unsigned,VARIANT*)` -- no WINAPI, so cdecl; the
    // model wrote extern "system" (stdcall on i386) and every Global_* builtin mismatched.
    pub proc: Option<unsafe extern "C" fn(*mut BuiltinDisp, *mut VARIANT, u32, *mut VARIANT) -> HRESULT>,
    pub flags: DWORD,
    pub min_args: u32,
    pub max_args: UINT_PTR,
}


unsafe extern "C" fn impl_from_IDispatch(iface: *mut IDispatch) -> *mut BuiltinDisp {
    return CONTAINING_RECORD!(iface, BuiltinDisp, IDispatch_iface);
}

unsafe extern "system" fn Builtin_QueryInterface(iface: *mut IDispatch, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut BuiltinDisp = impl_from_IDispatch(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IDispatch_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IDispatch, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IDispatch_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn Builtin_AddRef(iface: *mut IDispatch) -> ULONG {
    let This: *mut BuiltinDisp = impl_from_IDispatch(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    return ref_ as ULONG;
}

unsafe extern "system" fn Builtin_Release(iface: *mut IDispatch) -> ULONG {
    let This: *mut BuiltinDisp = impl_from_IDispatch(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        assert!((*This).ctx.is_null());
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn Builtin_GetTypeInfoCount(iface: *mut IDispatch, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut BuiltinDisp = impl_from_IDispatch(iface);
    *pctinfo = 0;
    return S_OK;
}

unsafe extern "system" fn Builtin_GetTypeInfo(iface: *mut IDispatch, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut BuiltinDisp = impl_from_IDispatch(iface);
    return DISP_E_BADINDEX;
}
#[no_mangle]
pub unsafe extern "C" fn get_builtin_id(disp: *mut BuiltinDisp, name: *const WCHAR, id: *mut DISPID) -> HRESULT {
    let mut min: size_t = 1;
    let mut max: size_t = (*disp).member_cnt.wrapping_sub(1);
    let mut i: size_t = 0;
    let mut r: ::core::ffi::c_int = 0;

    while min <= max {
        i = min.wrapping_add(max).wrapping_div(2);
        r = wcsicmp((*(*disp).members.offset(i as isize)).name, name);
        if r == 0 {
            *id = i as DISPID;
            return S_OK;
        }
        if r < 0 {
            min = i.wrapping_add(1);
        } else {
            max = i.wrapping_sub(1);
        }
    }

    return DISP_E_MEMBERNOTFOUND;
}

unsafe extern "system" fn Builtin_GetIDsOfNames(iface: *mut IDispatch, riid: REFIID, names: *mut LPOLESTR, name_cnt: UINT, lcid: LCID, ids: *mut DISPID) -> HRESULT {
    let mut This: *mut BuiltinDisp = impl_from_IDispatch(iface);
    let mut i: u32;
    let mut hres: HRESULT;

    if (*This).ctx.is_null() {
        return E_UNEXPECTED;
    }

    i = 0;
    while i < name_cnt {
        hres = get_builtin_id(This, *names.offset(i as isize) as *const WCHAR, ids.offset(i as isize) as *mut DISPID);
        if hres < 0 {
            return hres;
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "system" fn Builtin_Invoke(iface: *mut IDispatch, id: DISPID, riid: REFIID, lcid: LCID, flags: WORD, dp: *mut DISPPARAMS, res: *mut VARIANT, ei: *mut EXCEPINFO, err: *mut UINT) -> HRESULT {
    let This: *mut BuiltinDisp = impl_from_IDispatch(iface);
    let mut prop: *const builtin_prop_t;
    let mut args: [VARIANT; 8] = core::mem::zeroed();
    let mut argn: UINT;
    let mut i: UINT;

    if (*This).ctx.is_null() {
        return E_UNEXPECTED;
    }

    if id as usize >= (*This).member_cnt || ((*(*This).members.offset(id as isize)).proc.is_none() && (*(*This).members.offset(id as isize)).flags == 0) {
        return DISP_E_MEMBERNOTFOUND;
    }
    prop = (*This).members.offset(id as isize);

    match (flags) as u32 {
        x if (x) as u32 == DISPATCH_PROPERTYGET => {
            if (*prop).flags & (BP_GET | BP_GETPUT) as DWORD == 0 {
                return E_FAIL;
            }
        }
        x if (x) as u32 == (DISPATCH_PROPERTYGET | DISPATCH_METHOD) => {
            if (*prop).proc.is_none() && (*prop).flags == ((BP_GET as WORD)) as _ {
                let vt: i32 = (*prop).min_args as i32;
                let val: i32 = (*prop).max_args as i32;
                match (vt) as u32 {
                    x if (x) as u32 == VT_I2 => {
                        V_VT!(res) = VT_I2 as VARTYPE;
                        V_I2!(res) = val as SHORT;
                    }
                    x if (x) as u32 == VT_I4 => {
                        V_VT!(res) = VT_I4 as VARTYPE;
                        V_I4!(res) = val as LONG;
                    }
                    x if (x) as u32 == VT_BSTR => {
                        let str: *const string_constant_t = (*prop).max_args as *const string_constant_t;
                        let mut ret: BSTR = core::ptr::null_mut();

                        ret = SysAllocStringLen(core::ptr::addr_of!((*str).buf) as *const u16, (*str).len as UINT);
                        if ret.is_null() {
                            return E_OUTOFMEMORY;
                        }

                        V_VT!(res) = VT_BSTR as VARTYPE;
                        V_BSTR!(res) = ret;
                    }
                    _ => {
                        DEFAULT_UNREACHABLE;
                    }
                }
                return S_OK;
            }
        }
        x if (x) as u32 == DISPATCH_METHOD => {
            if (*prop).flags & (BP_GET | BP_GETPUT) as DWORD != 0 {
                return E_FAIL;
            }
        }
        x if (x) as u32 == DISPATCH_PROPERTYPUT => {
            if (*prop).flags & BP_GETPUT as DWORD == 0 {
                return E_FAIL;
            }

            return E_NOTIMPL;
        }
        _ => {
            FIXME!("unsupported flags %x\n", flags as core::ffi::c_uint);
            return E_NOTIMPL;
        }
    }

    argn = arg_cnt(dp);

    if (argn as usize) < (*prop).min_args as usize
        || (argn as usize) > (if (*prop).max_args != 0 { ((*prop).max_args) as _ } else { (*prop).min_args as usize })
    {
        WARN!("invalid number of arguments\n");
        return MAKE_VBSERROR!(VBSE_FUNC_ARITY_MISMATCH);
    }

    assert!(argn < ARRAY_SIZE!(args));

    i = 0 as UINT;
    while i < argn {
        if V_VT!((*dp).rgvarg.offset((*dp).cArgs as isize - i as isize - 1 as isize)) == (VT_BYREF | VT_VARIANT) as VARTYPE {
            args[i as usize] = *V_VARIANTREF!((*dp).rgvarg.offset((*dp).cArgs as isize - i as isize - 1 as isize));
        } else {
            args[i as usize] = *(*dp).rgvarg.offset((*dp).cArgs as isize - i as isize - 1 as isize);
        }
        i = i.wrapping_add(1);
    }

    return (*prop).proc.unwrap_unchecked()(This, &raw mut args as *mut VARIANT, (*dp).cArgs as UINT, res);
}

unsafe extern "C" fn create_builtin_dispatch(ctx: *mut script_ctx_t, members: *const builtin_prop_t, member_cnt: size_t, ret: *mut *mut BuiltinDisp) -> HRESULT {
    let mut disp: *mut BuiltinDisp;

    disp = heap_alloc((core::mem::size_of::<BuiltinDisp>() as SIZE_T) as _) as *mut BuiltinDisp;
    if disp.is_null() {
        return E_OUTOFMEMORY;
    }
    (*disp).IDispatch_iface.lpVtbl = core::ptr::addr_of!(BuiltinDispVtbl);
    (*disp).ref_ = 1;
    (*disp).members = members;
    (*disp).member_cnt = member_cnt;
    (*disp).ctx = ctx;

    *ret = disp;
    return S_OK;
}

unsafe extern "C" fn get_sec_mgr(ctx: *mut script_ctx_t) -> *mut IInternetHostSecurityManager {
    let mut secmgr: *mut IInternetHostSecurityManager = core::ptr::null_mut();
    let mut sp: *mut IServiceProvider = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*ctx).site.is_null() {
        return core::ptr::null_mut();
    }

    if !(*ctx).secmgr.is_null() {
        return (*ctx).secmgr;
    }

    hres = IActiveScriptSite_QueryInterface(
        (*ctx).site,
        core::ptr::addr_of!(IID_IServiceProvider),
        core::ptr::addr_of_mut!(sp) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return core::ptr::null_mut();
    }

    hres = IServiceProvider_QueryService(
        sp,
        core::ptr::addr_of!(SID_SInternetHostSecurityManager),
        core::ptr::addr_of!(IID_IInternetHostSecurityManager),
        core::ptr::addr_of_mut!(secmgr) as *mut *mut core::ffi::c_void,
    );
    IServiceProvider_Release(sp);
    if hres < 0 {
        return core::ptr::null_mut();
    }

    (*ctx).secmgr = secmgr;
    (*ctx).secmgr
}

unsafe extern "C" fn return_string(res: *mut VARIANT, str: *const WCHAR) -> HRESULT {
    let mut ret: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    if res.is_null() {
        return S_OK;
    }
    ret = SysAllocString(str as *const OLECHAR);
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*res).n1.n2.vt = VT_BSTR as ::core::ffi::c_int as VARTYPE;
    (*res).n1.n2.n3.bstrVal = ret;
    return S_OK;
}

unsafe extern "C" fn return_bstr(res: *mut VARIANT, str: BSTR) -> HRESULT {
    if !res.is_null() {
        V_VT!(res) = VT_BSTR as VARTYPE;
        V_BSTR!(res) = str;
    } else {
        SysFreeString(str);
    }
    return S_OK;
}

unsafe extern "C" fn return_bool(mut res: *mut VARIANT, mut val: BOOL) -> HRESULT {
    if !res.is_null() {
        (*res).n1.n2.vt = VT_BOOL as ::core::ffi::c_int as VARTYPE;
        (*res).n1.n2.n3.boolVal = (if val != 0 {
            VARIANT_TRUE as ::core::ffi::c_int
        } else {
            VARIANT_FALSE as ::core::ffi::c_int
        }) as VARIANT_BOOL;
    }
    return S_OK;
}

unsafe extern "C" fn return_short(res: *mut VARIANT, val: i16) -> HRESULT {
    if !res.is_null() {
        (*res).n1.n2.vt = VT_I2 as VARTYPE;
        (*res).n1.n2.n3.iVal = val as SHORT;
    }

    return S_OK as HRESULT;
}

unsafe extern "C" fn return_int(res: *mut VARIANT, val: i32) -> HRESULT {
    if !res.is_null() {
        V_VT!(res) = (VT_I4) as u16;
        V_I4!(res) = val;
    }

    return S_OK;
}

unsafe extern "C" fn return_double(
    mut res: *mut VARIANT,
    mut val: ::core::ffi::c_double,
) -> HRESULT {
    if !res.is_null() {
        (*res).n1.n2.vt = VT_R8 as VARTYPE;
        (*res).n1.n2.n3.dblVal = val as DOUBLE;
    }
    return S_OK;
}

unsafe extern "C" fn return_float(res: *mut VARIANT, val: f32) -> HRESULT {
    if !res.is_null() {
        (*res).n1.n2.vt = VT_R4 as VARTYPE;
        (*res).n1.n2.n3.fltVal = val as FLOAT;
    }

    return S_OK;
}

unsafe extern "C" fn return_null(res: *mut VARIANT) -> HRESULT {
    if !res.is_null() {
        V_VT!(res) = VT_NULL as VARTYPE;
    }
    return S_OK as HRESULT;
}

unsafe extern "C" fn return_date(mut res: *mut VARIANT, mut date: f64) -> HRESULT {
    if !res.is_null() {
        (*res).n1.n2.vt = VT_DATE as VARTYPE;
        (*res).n1.n2.n3.date = date as DATE;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn to_int(v: *mut VARIANT, ret: *mut ::core::ffi::c_int) -> HRESULT {
    let mut r: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;
    V_VT!(core::ptr::addr_of_mut!(r)) = (VT_EMPTY) as u16;
    hres = VariantChangeType(core::ptr::addr_of_mut!(r), v, 0, (VT_I4) as u16);
    if hres < 0 {
        return hres;
    }
    *ret = V_I4!(core::ptr::addr_of_mut!(r));
    return S_OK;
}

unsafe extern "C" fn to_double(v: *mut VARIANT, ret: *mut f64) -> HRESULT {
    let mut dst: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;
    dst.n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = VariantChangeType(
        core::ptr::addr_of_mut!(dst),
        v,
        0 as USHORT,
        VT_R8 as VARTYPE,
    );
    if hres < 0 {
        return hres;
    }
    *ret = V_R8!(core::ptr::addr_of_mut!(dst));
    return S_OK;
}

unsafe extern "C" fn to_string(v: *mut VARIANT, ret: *mut BSTR) -> HRESULT {
    let mut dst: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;
    (*core::ptr::addr_of_mut!(dst)).n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = VariantChangeType(
        core::ptr::addr_of_mut!(dst),
        v,
        VARIANT_LOCALBOOL as USHORT,
        VT_BSTR as VARTYPE,
    );
    if hres < 0 as HRESULT {
        return hres;
    }
    *ret = V_BSTR!(core::ptr::addr_of_mut!(dst));
    return S_OK as HRESULT;
}

unsafe extern "C" fn to_system_time(v: *mut VARIANT, st: *mut SYSTEMTIME) -> HRESULT {
    let mut date: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;
    date.n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = VariantChangeType(
        core::ptr::addr_of_mut!(date),
        v,
        0 as USHORT,
        VT_DATE as VARTYPE,
    );
    if hres < 0 {
        return hres;
    }

    return VariantTimeToSystemTime(date.n1.n2.n3.date as DOUBLE, st as LPSYSTEMTIME) as HRESULT;
}

unsafe extern "C" fn set_object_site(ctx: *mut script_ctx_t, obj: *mut IUnknown) -> HRESULT {
    let mut obj_site: *mut IObjectWithSite = core::ptr::null_mut();
    let mut ax_site: *mut IUnknown = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(
        obj,
        core::ptr::addr_of!(IID_IObjectWithSite),
        core::ptr::addr_of_mut!(obj_site) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return S_OK;
    }

    ax_site = create_ax_site(ctx);
    if !ax_site.is_null() {
        hres = IObjectWithSite_SetSite(obj_site, ax_site);
        IUnknown_Release(ax_site);
    } else {
        hres = E_OUTOFMEMORY;
    }
    IObjectWithSite_Release(obj_site);
    return hres;
}

unsafe extern "C" fn create_object(ctx: *mut script_ctx_t, progid: *const WCHAR) -> *mut IUnknown {
    let mut secmgr: *mut IInternetHostSecurityManager = core::ptr::null_mut();
    let mut cs: CONFIRMSAFETY = CONFIRMSAFETY {
        clsid: _GUID {
            Data1: 0,
            Data2: 0,
            Data3: 0,
            Data4: [0; 8],
        },
        pUnk: core::ptr::null_mut(),
        dwFlags: 0,
    };
    let mut cfex: *mut IClassFactoryEx = core::ptr::null_mut();
    let mut cf: *mut IClassFactory = core::ptr::null_mut();
    let mut policy_size: DWORD = 0;
    let mut bpolicy: *mut BYTE = core::ptr::null_mut();
    let mut obj: *mut IUnknown = core::ptr::null_mut();
    let mut policy: DWORD = 0;
    let mut guid: GUID = _GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut hres: HRESULT = 0;

    hres = CLSIDFromProgID(progid, &raw mut guid);
    if hres < (0 as HRESULT) {
        return core::ptr::null_mut();
    }

    if (*ctx).safeopt & (INTERFACE_USES_SECURITY_MANAGER as DWORD) != 0 {
        secmgr = get_sec_mgr(ctx);
        if secmgr.is_null() {
            return core::ptr::null_mut();
        }

        policy = 0 as DWORD;
        hres = IInternetHostSecurityManager_ProcessUrlAction(
            secmgr,
            URLACTION_ACTIVEX_RUN as DWORD,
            &raw mut policy as *mut BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
            &raw mut guid as *mut BYTE,
            core::mem::size_of::<GUID>() as DWORD,
            0 as DWORD,
            0 as DWORD,
        );
        if (hres < (0 as HRESULT)) || policy != (URLPOLICY_ALLOW as DWORD) {
            return core::ptr::null_mut();
        }
    }

    hres = CoGetClassObject(
        &raw mut guid,
        (CLSCTX_INPROC_SERVER | CLSCTX_LOCAL_SERVER) as DWORD,
        core::ptr::null_mut(),
        &raw const IID_IClassFactory,
        &raw mut cf as *mut LPVOID,
    );
    if hres < (0 as HRESULT) {
        return core::ptr::null_mut();
    }

    hres = IClassFactory_QueryInterface(
        cf,
        &raw const IID_IClassFactoryEx,
        &raw mut cfex as *mut *mut core::ffi::c_void,
    );
    if hres >= (0 as HRESULT) {
        IClassFactoryEx_Release(cfex);
    }

    hres = IClassFactory_CreateInstance(
        cf,
        core::ptr::null_mut(),
        &raw const IID_IUnknown,
        &raw mut obj as *mut *mut core::ffi::c_void,
    );
    if hres < (0 as HRESULT) {
        return core::ptr::null_mut();
    }

    if !secmgr.is_null() {
        cs.clsid = guid as CLSID;
        cs.pUnk = obj;
        cs.dwFlags = 0 as DWORD;
        hres = IInternetHostSecurityManager_QueryCustomPolicy(
            secmgr,
            core::ptr::addr_of!(GUID_CUSTOM_CONFIRMOBJECTSAFETY),
            &raw mut bpolicy,
            &raw mut policy_size,
            &raw mut cs as *mut BYTE,
            core::mem::size_of::<CONFIRMSAFETY>() as DWORD,
            0 as DWORD,
        );
        if hres >= (0 as HRESULT) {
            policy = if policy_size as usize >= core::mem::size_of::<DWORD>() {
                *(bpolicy as *mut DWORD)
            } else {
                URLPOLICY_DISALLOW as DWORD
            };
            CoTaskMemFree(bpolicy as LPVOID);
        }

        if (hres < (0 as HRESULT)) || policy != (URLPOLICY_ALLOW as DWORD) {
            IUnknown_Release(obj);
            return core::ptr::null_mut();
        }
    }

    hres = set_object_site(ctx, obj);
    if hres < (0 as HRESULT) {
        IUnknown_Release(obj);
        return core::ptr::null_mut();
    }

    return obj;
}

unsafe extern "C" fn show_msgbox(
    ctx: *mut script_ctx_t,
    prompt: BSTR,
    type_: u32,
    orig_title: BSTR,
    res: *mut VARIANT,
) -> HRESULT {
    let mut uic_handling: SCRIPTUICHANDLING = SCRIPTUICHANDLING_ALLOW;
    let mut ui_control: *mut IActiveScriptSiteUIControl = core::ptr::null_mut();
    let mut acts_window: *mut IActiveScriptSiteWindow = core::ptr::null_mut();
    let mut title_buf: *mut WCHAR = core::ptr::null_mut();
    let mut title: *const WCHAR;
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut ret: i32 = 0;
    let mut hres: HRESULT;

    hres = IActiveScriptSite_QueryInterface(
        (*ctx).site,
        core::ptr::addr_of!(IID_IActiveScriptSiteUIControl),
        core::ptr::addr_of_mut!(ui_control) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IActiveScriptSiteUIControl_GetUIBehavior(
            ui_control,
            SCRIPTUICITEM_MSGBOX,
            core::ptr::addr_of_mut!(uic_handling),
        );
        IActiveScriptSiteUIControl_Release(ui_control);
        if hres < 0 {
            uic_handling = SCRIPTUICHANDLING_ALLOW;
        }
    }

    match uic_handling as u32 {
        SCRIPTUICHANDLING_ALLOW => {}
        SCRIPTUICHANDLING_NOUIDEFAULT => {
            return return_short(res, 0);
        }
        _ => {
            FIXME!("blocked\n");
            return E_FAIL;
        }
    }

    hres = IActiveScriptSite_QueryInterface(
        (*ctx).site,
        core::ptr::addr_of!(IID_IActiveScriptSiteWindow),
        core::ptr::addr_of_mut!(acts_window) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        FIXME!("No IActiveScriptSiteWindow\n");
        return hres;
    }

    if ((*ctx).safeopt & INTERFACE_USES_SECURITY_MANAGER) != 0 {
        if !orig_title.is_null() && *orig_title != 0 {
            let mut ptr: *mut WCHAR;

            title_buf = heap_alloc(
                ((core::mem::size_of::<[WCHAR; 9]>() as SIZE_T).wrapping_add(
                    ((lstrlenW(orig_title as LPCWSTR) + 2)
                        as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                )) as _,
            ) as *mut WCHAR;
            title = title_buf;
            if title.is_null() {
                return E_OUTOFMEMORY;
            }

            memcpy(
                title_buf as *mut core::ffi::c_void,
                core::ptr::addr_of!(vbscriptW) as *const WCHAR as *const core::ffi::c_void,
                core::mem::size_of::<[WCHAR; 9]>() as size_t,
            );
            ptr = title_buf.offset(
                (ARRAY_SIZE!(vbscriptW) as isize) - 1,
            );

            *ptr = ':' as WCHAR;
            ptr = ptr.offset(1);
            *ptr = ' ' as WCHAR;
            ptr = ptr.offset(1);
            lstrcpyW(ptr, orig_title as LPCWSTR);
        } else {
            title = core::ptr::addr_of!(vbscriptW) as *const WCHAR;
        }
    } else {
        title = if !orig_title.is_null() {
            orig_title as *const WCHAR
        } else {
            core::ptr::addr_of!(emptyW) as *const WCHAR
        };
    }

    hres = IActiveScriptSiteWindow_GetWindow(acts_window, core::ptr::addr_of_mut!(hwnd));
    if hres >= 0 {
        hres = IActiveScriptSiteWindow_EnableModeless(acts_window, (FALSE) as BOOL);
        if hres >= 0 {
            ret = MessageBoxW(hwnd, prompt as LPCWSTR, title as LPCWSTR, type_ as UINT);
            hres = IActiveScriptSiteWindow_EnableModeless(acts_window, (TRUE) as BOOL);
        }
    }

    heap_free(title_buf as *mut core::ffi::c_void);
    IActiveScriptSiteWindow_Release(acts_window);
    if hres < 0 {
        FIXME!("failed: %08x\n", hres);
        return hres;
    }

    return return_short(res, ret as core::ffi::c_short);
}

unsafe extern "C" fn Global_CCur(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    assert!(args_cnt == 1);

    V_VT!(core::ptr::addr_of_mut!(v)) = VT_EMPTY as VARTYPE;
    hres = VariantChangeType(
        core::ptr::addr_of_mut!(v),
        arg,
        0 as USHORT,
        VT_CY as VARTYPE,
    );
    if hres < 0 {
        return hres;
    }

    if res.is_null() {
        VariantClear(core::ptr::addr_of_mut!(v));
        return DISP_E_BADVARTYPE;
    }

    *res = v;
    return S_OK;
}

unsafe extern "C" fn Global_CInt(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: ::core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    TRACE!("%s\n", debugstr_variant(arg));

    assert!(args_cnt == 1);

    v.n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = VariantChangeType(&raw mut v, arg, 0 as USHORT, VT_I2 as VARTYPE);
    if hres < 0 {
        return hres;
    }

    if res.is_null() {
        return DISP_E_BADVARTYPE;
    } else {
        *res = v;
        return S_OK;
    }
}

unsafe extern "C" fn Global_CLng(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: ::core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut hres: HRESULT = 0;

    assert!(args_cnt == 1);

    hres = to_int(arg, core::ptr::addr_of_mut!(i));
    if hres < 0 {
        return hres;
    }
    if res.is_null() {
        return DISP_E_BADVARTYPE;
    }

    return return_int(res, i);
}

unsafe extern "C" fn Global_CBool(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: ::core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    TRACE!("%s\n", debugstr_variant(arg));

    assert!(args_cnt == 1);

    v.n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = VariantChangeType(&raw mut v, arg, VARIANT_LOCALBOOL as USHORT, VT_BOOL as VARTYPE);
    if hres < 0 {
        return hres;
    }

    if !res.is_null() {
        *res = v;
    } else {
        VariantClear(&raw mut v);
    }
    return S_OK;
}

unsafe extern "C" fn Global_CByte(mut This: *mut BuiltinDisp, mut arg: *mut VARIANT, mut args_cnt: ::core::ffi::c_uint, mut res: *mut VARIANT) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    assert!(args_cnt == 1);

    V_VT!(&raw mut v) = VT_EMPTY as VARTYPE;
    hres = VariantChangeType(&raw mut v, arg, VARIANT_LOCALBOOL as USHORT, VT_UI1 as VARTYPE);
    if hres < 0 {
        return hres;
    }

    if res.is_null() {
        VariantClear(&raw mut v);
        return DISP_E_BADVARTYPE;
    }

    *res = v;
    return S_OK;
}

unsafe extern "C" fn Global_CDate(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_CDbl(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: u32,
    res: *mut VARIANT,
) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    assert!(args_cnt == 1 as u32);

    V_VT!(core::ptr::addr_of_mut!(v)) = VT_EMPTY as VARTYPE;
    hres = VariantChangeType(
        core::ptr::addr_of_mut!(v),
        arg,
        0 as USHORT,
        VT_R8 as VARTYPE,
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    if res.is_null() {
        return DISP_E_BADVARTYPE as HRESULT;
    } else {
        *res = v;
        return S_OK as HRESULT;
    }
}

unsafe extern "C" fn Global_CSng(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: ::core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    assert!(args_cnt == 1);

    v.n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = VariantChangeType(
        core::ptr::addr_of_mut!(v),
        arg,
        0 as USHORT,
        VT_R4 as VARTYPE,
    );
    if hres < 0 {
        return hres;
    }

    if res.is_null() {
        return DISP_E_BADVARTYPE;
    }

    *res = v;
    return S_OK;
}

unsafe extern "C" fn Global_CStr(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut str: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (V_VT!(arg)) as u32 == VT_NULL {
        return MAKE_VBSERROR!(VBSE_ILLEGAL_NULL_USE);
    }

    hres = to_string(arg, core::ptr::addr_of_mut!(str));
    if hres < 0 {
        return hres;
    }

    return return_bstr(res, str);
}

unsafe extern "C" fn hex_char(n: u32) -> WCHAR {
    return (if n < 10 {
        ('0' as u32) + n
    } else {
        ('A' as u32) + n - 10
    }) as WCHAR;
}

unsafe extern "C" fn Global_Hex(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut buf: [WCHAR; 17] = [0; 17];
    let mut ptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut n: DWORD = 0;
    let mut hres: HRESULT = 0;
    let mut ret: ::core::ffi::c_int = 0;
    TRACE!("%s\n", debugstr_variant(arg));
    match (V_VT!(arg) as ::core::ffi::c_int) as u32 {
        VT_I2 => {
            n = V_I2!(arg) as WORD as DWORD;
        }
        VT_NULL => {
            if !res.is_null() {
                (*res).n1.n2.vt = VT_NULL as VARTYPE;
            }
            return S_OK;
        }
        _ => {
            hres = to_int(arg, &raw mut ret);
            if hres < 0 {
                return hres;
            } else {
                n = ret as DWORD;
            }
        }
    }
    buf[16 as usize] = 0 as WCHAR;
    ptr = (&raw mut buf as *mut WCHAR).offset(15 as isize);
    if n != 0 {
        loop {
            let fresh20 = ptr;
            ptr = ptr.offset(-1);
            *fresh20 = hex_char(n & 0xf as DWORD);
            n >>= 4;
            if !(n != 0) {
                break;
            }
        }
        ptr = ptr.offset(1);
    } else {
        *ptr = '0' as WCHAR;
    }
    return return_string(res, ptr);
}

unsafe extern "C" fn Global_Oct(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut hres: HRESULT;
    let mut buf: [WCHAR; 23] = [0; 23];
    let mut ptr: *mut WCHAR;
    let mut n: DWORD = 0;
    let mut ret: ::core::ffi::c_int = 0;
    WINE_TRACE!("%s\n", debugstr_variant(arg));
    match (V_VT!(arg)) as u32 {
        VT_I2 => {
            n = V_I2!(arg) as WORD as DWORD;
        }
        VT_NULL => {
            if !res.is_null() {
                // C: V_VT(res) = COMMENT_TOKEN_ECHO____;  (lvalue written through the field path)
                (*res).n1.n2.vt = VT_NULL as VARTYPE;
            }
            return S_OK;
        }
        _ => {
            hres = to_int(arg, &raw mut ret);
            if hres < 0 {
                return hres;
            } else {
                n = ret as DWORD;
            }
        }
    }
    buf[22 as usize] = 0 as WCHAR;
    ptr = (&raw mut buf as *mut WCHAR).offset(21 as isize);
    if n != 0 {
        loop {
            let fresh17 = ptr;
            ptr = ptr.offset(-1);
            *fresh17 = (('0' as i32 as DWORD).wrapping_add(n & 0x7 as DWORD)) as WCHAR;
            n >>= 3 as DWORD;
            if !(n != 0) {
                break;
            }
        }
        ptr = ptr.offset(1);
    } else {
        *ptr = '0' as i32 as WCHAR;
    }
    return return_string(res, ptr);
}

unsafe extern "C" fn Global_VarType(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut vt: VARTYPE;

    TRACE!("(%s)\n", debugstr_variant(arg));

    assert!(args_cnt == 1);

    vt = V_VT!(arg) & !(VT_BYREF as VARTYPE);
    if (vt & !((VT_TYPEMASK | (VT_ARRAY as u32)) as VARTYPE)) != 0 {
        FIXME!("not supported %s\n", debugstr_variant(arg));
        return E_NOTIMPL;
    }

    return return_short(res, (vt) as i16);
}

unsafe extern "C" fn Global_IsDate(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_IsEmpty(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    assert!(args_cnt == 1);

    if !res.is_null() {
        (*res).n1.n2.vt = VT_BOOL as VARTYPE;
        (*res).n1.n2.n3.boolVal = (if (*arg).n1.n2.vt as ::core::ffi::c_int == VT_EMPTY as ::core::ffi::c_int {
            VARIANT_TRUE as ::core::ffi::c_int
        } else {
            VARIANT_FALSE as ::core::ffi::c_int
        }) as VARIANT_BOOL;
    }
    return S_OK;
}

unsafe extern "C" fn Global_IsNull(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    assert!(args_cnt == 1);

    if !res.is_null() {
        V_VT!(res) = (VT_BOOL) as u16;
        V_BOOL!(res) = if (V_VT!(arg)) as u32 == VT_NULL {
            VARIANT_TRUE
        } else {
            VARIANT_FALSE
        };
    }
    return S_OK;
}

unsafe extern "C" fn Global_IsNumeric(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut hres: HRESULT;
    let mut d: f64 = 0.0;

    TRACE!("(%s)\n", debugstr_variant(arg));

    assert!(args_cnt == 1);

    hres = to_double(arg, core::ptr::addr_of_mut!(d));

    return return_bool(res, (hres >= 0) as i32);
}

unsafe extern "C" fn Global_IsArray(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_IsObject(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    assert!(args_cnt == 1 as ::core::ffi::c_uint);

    if !res.is_null() {
        V_VT!(res) = VT_BOOL as VARTYPE;
        V_BOOL!(res) = if V_VT!(arg) == VT_DISPATCH as VARTYPE {
            VARIANT_TRUE as VARIANT_BOOL
        } else {
            VARIANT_FALSE as VARIANT_BOOL
        };
    }
    return S_OK as HRESULT;
}

unsafe extern "C" fn Global_Atn(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: ::core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    let mut hres: HRESULT;
    let mut d: f64;
    d = 0.0;
    hres = to_double(arg, core::ptr::addr_of_mut!(d));
    if hres < 0 {
        return hres;
    }

    return return_double(res, atan(d));
}

unsafe extern "C" fn Global_Cos(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut hres: HRESULT;
    let mut d: f64 = 0.0;

    hres = to_double(arg, core::ptr::addr_of_mut!(d));
    if hres < 0 {
        return hres;
    }

    return return_double(res, cos(d));
}

unsafe extern "C" fn Global_Sin(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut hres: HRESULT;
    let mut d: f64;
    d = 0.0;
    hres = to_double(arg, core::ptr::addr_of_mut!(d));
    if hres < 0 {
        return hres;
    }

    return return_double(res, sin(d));
}

unsafe extern "C" fn Global_Tan(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: ::core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut d: f64 = 0.0;
    hres = to_double(arg, core::ptr::addr_of_mut!(d));
    if hres < 0 {
        return hres;
    }
    return return_double(res, tan(d));
}

unsafe extern "C" fn Global_Exp(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut hres: HRESULT;
    let mut d: f64 = 0.0;

    hres = to_double(arg, core::ptr::addr_of_mut!(d));
    if hres < 0 {
        return hres;
    }

    return return_double(res, exp(d));
}

unsafe extern "C" fn Global_Log(mut This: *mut BuiltinDisp, mut arg: *mut VARIANT, mut args_cnt: ::core::ffi::c_uint, mut res: *mut VARIANT) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut d: f64 = 0.0;
    hres = to_double(arg, core::ptr::addr_of_mut!(d));
    if hres < 0 {
        return hres;
    }
    if d <= 0.0 {
        return MAKE_VBSERROR!(VBSE_ILLEGAL_FUNC_CALL);
    } else {
        return return_double(res, log(d));
    }
}

unsafe extern "C" fn Global_Sqr(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let hres: HRESULT;
    let mut d: f64 = 0.0;

    hres = to_double(arg, core::ptr::addr_of_mut!(d));
    if hres < 0 {
        return hres;
    }

    if d < 0.0 {
        return MAKE_VBSERROR!(VBSE_ILLEGAL_FUNC_CALL);
    } else {
        return return_double(res, sqrt(d));
    }
}

unsafe extern "C" fn Global_Randomize(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Rnd(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Timer(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut lt: SYSTEMTIME = core::mem::zeroed();
    let mut sec: f64;

    GetLocalTime(core::ptr::addr_of_mut!(lt));
    sec = (lt.wHour as i32 * 3600 + lt.wMinute as i32 * 60 + lt.wSecond as i32) as f64 + lt.wMilliseconds as i32 as f64 / 1000.0;
    return return_float(res, sec as f32);
}

unsafe extern "C" fn Global_LBound(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_UBound(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    let mut ubound: LONG = 0;
    let mut dim: ::core::ffi::c_int = 0;

    assert!(args_cnt == 1 || args_cnt == 2);

    let vt = V_VT!(arg) as ::core::ffi::c_int;
    if vt == (VT_VARIANT | VT_ARRAY) {
        sa = V_ARRAY!(arg);
    } else if vt == (VT_VARIANT | VT_ARRAY | VT_BYREF) {
        sa = *V_ARRAYREF!(arg);
    } else {
        FIXME!("arg %s not supported\n", debugstr_variant(arg));
        return E_NOTIMPL;
    }

    if args_cnt == 2 {
        hres = to_int(arg.offset(1), core::ptr::addr_of_mut!(dim));
        if hres < 0 {
            return hres;
        }
    } else {
        dim = 1;
    }

    hres = SafeArrayGetUBound(sa, dim as ::core::ffi::c_uint, core::ptr::addr_of_mut!(ubound));
    if hres < 0 {
        return hres;
    }

    return return_int(res, ubound);
}

unsafe extern "C" fn Global_RGB(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: ::core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    let mut hres: HRESULT;
    let mut i: ::core::ffi::c_int;
    let mut color: [::core::ffi::c_int; 3] = [0; 3];

    assert!(args_cnt == 3);

    i = 0;
    while i < 3 {
        hres = to_int(arg.offset(i as isize), (&raw mut color as *mut ::core::ffi::c_int).offset(i as isize));
        if hres < 0 {
            return hres;
        }
        if color[i as usize] > 255 {
            color[i as usize] = 255;
        }
        if color[i as usize] < 0 {
            return MAKE_VBSERROR!(VBSE_ILLEGAL_FUNC_CALL);
        }
        i += 1;
    }

    return return_int(res, (RGB!(color[0 as usize], color[1 as usize], color[2 as usize])) as i32);
}

unsafe extern "C" fn Global_Len(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut len: DWORD = 0;
    let mut hres: HRESULT = 0;

    if (V_VT!(arg)) as u32 == VT_NULL {
        return return_null(res);
    }

    if (V_VT!(arg)) as u32 != VT_BSTR {
        let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();

        hres = to_string(arg, core::ptr::addr_of_mut!(str));
        if hres < 0 {
            return hres;
        }

        len = SysStringLen(str) as DWORD;
        SysFreeString(str);
    } else {
        len = SysStringLen(V_BSTR!(arg)) as DWORD;
    }

    return return_int(res, len as ::core::ffi::c_int);
}

unsafe extern "C" fn Global_LenB(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Left(
    This: *mut BuiltinDisp,
    args: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut str: BSTR = core::ptr::null_mut();
    let mut ret: BSTR = core::ptr::null_mut();
    let mut conv_str: BSTR = core::ptr::null_mut();
    let mut len: ::core::ffi::c_int = 0;
    let mut str_len: ::core::ffi::c_int = 0;
    let mut hres: HRESULT;

    if (V_VT!(args)) as u32 == VT_BSTR {
        str = V_BSTR!(args);
    } else {
        hres = to_string(args, core::ptr::addr_of_mut!(conv_str));
        if hres < 0 {
            return hres;
        }
        str = conv_str;
    }

    hres = to_int(
        args.offset(1 as isize),
        core::ptr::addr_of_mut!(len),
    );
    if hres < 0 {
        return hres;
    }

    if len < 0 {
        return E_FAIL;
    }

    str_len = SysStringLen(str) as ::core::ffi::c_int;
    if len > str_len {
        len = str_len;
    }

    ret = SysAllocStringLen(str as *const OLECHAR, len as UINT);
    SysFreeString(conv_str);
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    return return_bstr(res, ret);
}

unsafe extern "C" fn Global_LeftB(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Right(
    mut This: *mut BuiltinDisp,
    mut args: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut str: BSTR = core::ptr::null_mut();
    let mut ret: BSTR = core::ptr::null_mut();
    let mut conv_str: BSTR = core::ptr::null_mut();
    let mut len: i32 = 0;
    let mut str_len: i32 = 0;
    let mut hres: HRESULT = 0;

    if (V_VT!(args.offset(1 as isize))) as u32 == VT_BSTR {
        str = V_BSTR!(args);
    } else {
        hres = to_string(args, core::ptr::addr_of_mut!(conv_str));
        if hres < 0 {
            return hres;
        }
        str = conv_str;
    }

    hres = to_int(args.offset(1 as isize), core::ptr::addr_of_mut!(len));
    if hres < 0 {
        return hres;
    }

    if len < 0 {
        return E_FAIL;
    }

    str_len = SysStringLen(str) as i32;
    if len > str_len {
        len = str_len;
    }

    ret = SysAllocStringLen(
        str.offset(str_len as isize).offset(-(len as isize)) as *const u16,
        len as u32,
    );
    SysFreeString(conv_str);
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    return return_bstr(res, ret);
}

unsafe extern "C" fn Global_RightB(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Mid(
    This: *mut BuiltinDisp,
    args: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut len: ::core::ffi::c_int = -(1);
    let mut start: ::core::ffi::c_int = 0;
    let mut str_len: ::core::ffi::c_int = 0;
    let mut str: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;

    assert!(args_cnt == 2 || args_cnt == 3);

    if ((*args).n1.n2.vt as ::core::ffi::c_int) as u32 != VT_BSTR {
        return E_NOTIMPL;
    }

    str = (*args).n1.n2.n3.bstrVal;

    hres = to_int(
        args.offset(1 as isize),
        ::core::ptr::addr_of_mut!(start),
    );
    if hres < 0 {
        return hres;
    }

    if args_cnt == 3 {
        hres = to_int(
            args.offset(2 as isize),
            ::core::ptr::addr_of_mut!(len),
        );
        if hres < 0 {
            return hres;
        }

        if len < 0 {
            return E_FAIL;
        }
    }

    str_len = SysStringLen(str) as ::core::ffi::c_int;
    start -= 1;
    if start > str_len {
        start = str_len;
    }

    if len == -(1) {
        len = str_len - start;
    } else if len > str_len - start {
        len = str_len - start;
    }

    if !res.is_null() {
        (*res).n1.n2.vt = VT_BSTR as VARTYPE;
        (*res).n1.n2.n3.bstrVal =
            SysAllocStringLen(str.offset(start as isize) as *const OLECHAR, len as UINT);
        if (*res).n1.n2.n3.bstrVal.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    return S_OK;
}

unsafe extern "C" fn Global_MidB(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_StrComp(This: *mut BuiltinDisp, args: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut left: BSTR = core::ptr::null_mut();
    let mut right: BSTR = core::ptr::null_mut();
    let mut mode: i32 = 0;
    let mut ret: i32 = 0;
    let mut hres: HRESULT = 0;
    let mut val: i16;

    assert!(args_cnt == 2 || args_cnt == 3);

    if args_cnt == 3 {
        hres = to_int(args.offset(2 as isize), core::ptr::addr_of_mut!(mode));
        if hres < 0 {
            return hres;
        }

        if mode != 0 && mode != 1 {
            return E_FAIL;
        }
    } else {
        mode = 0;
    }

    hres = to_string(args, core::ptr::addr_of_mut!(left));
    if hres < 0 {
        return hres;
    }

    hres = to_string(args.offset(1 as isize), core::ptr::addr_of_mut!(right));
    if hres < 0 {
        SysFreeString(left);
        return hres;
    }

    ret = if mode != 0 {
        wcsicmp(left as *const u16, right as *const u16)
    } else {
        wcscmp(left as *const u16, right as *const u16)
    };
    val = (if ret < 0 {
        -1
    } else if ret > 0 {
        1
    } else {
        0
    }) as i16;

    SysFreeString(left);
    SysFreeString(right);
    return return_short(res, val);
}

unsafe extern "C" fn Global_LCase(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;
    TRACE!("%s\n", debugstr_variant(arg));
    if ((*arg).n1.n2.vt as ::core::ffi::c_int) as u32 == VT_NULL {
        if !res.is_null() {
            (*res).n1.n2.vt = VT_NULL as VARTYPE;
        }
        return S_OK;
    }
    hres = to_string(arg, core::ptr::addr_of_mut!(str));
    if hres < 0 {
        return hres;
    }
    if !res.is_null() {
        let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        ptr = str as *mut WCHAR;
        while *ptr != 0 {
            *ptr = towlower(*ptr) as WCHAR;
            ptr = ptr.offset(1);
        }
        (*res).n1.n2.vt = VT_BSTR as VARTYPE;
        (*res).n1.n2.n3.bstrVal = str;
    } else {
        SysFreeString(str);
    }
    return S_OK;
}

unsafe extern "C" fn Global_UCase(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut str: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;

    if (V_VT!(arg)) as u32 == VT_NULL {
        if !res.is_null() {
            (*res).n1.n2.vt = VT_NULL as VARTYPE;
        }
        return S_OK;
    }

    hres = to_string(arg, core::ptr::addr_of_mut!(str));
    if hres < 0 {
        return hres;
    }

    if !res.is_null() {
        let mut ptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        ptr = str as *mut WCHAR;
        while *ptr != 0 {
            *ptr = towupper(*ptr) as WCHAR;
            ptr = ptr.offset(1);
        }
        (*res).n1.n2.vt = VT_BSTR as VARTYPE;
        (*res).n1.n2.n3.bstrVal = str;
    } else {
        SysFreeString(str);
    }
    return S_OK;
}

unsafe extern "C" fn Global_LTrim(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut conv_str: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;

    if (V_VT!(arg)) as u32 == VT_BSTR {
        str = V_BSTR!(arg);
    } else {
        hres = to_string(arg, core::ptr::addr_of_mut!(conv_str));
        if hres < 0 {
            return hres;
        }
        str = conv_str;
    }

    ptr = str as *mut WCHAR;
    while *ptr as ::core::ffi::c_int != 0 && iswspace((*ptr as ::core::ffi::c_int) as u16) != 0 {
        ptr = ptr.offset(1);
    }

    str = SysAllocString(ptr);
    SysFreeString(conv_str);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    return return_bstr(res, str);
}

unsafe extern "C" fn Global_RTrim(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut str: BSTR;
    let mut conv_str: BSTR = core::ptr::null_mut();
    let mut ptr: *mut WCHAR;
    let mut hres: HRESULT;

    if (V_VT!(arg)) as u32 == VT_BSTR {
        str = V_BSTR!(arg);
    } else {
        hres = to_string(arg, core::ptr::addr_of_mut!(conv_str));
        if hres < 0 {
            return hres;
        }
        str = conv_str;
    }

    ptr = str.add(SysStringLen(str) as usize);
    while ptr.sub(1 as usize) > str && iswspace((*ptr.sub(1 as usize) as i32) as u16) != 0 {
        ptr = ptr.sub(1);
    }

    str = SysAllocStringLen(str, ptr.offset_from(str) as UINT);
    SysFreeString(conv_str);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    return return_bstr(res, str);
}

unsafe extern "C" fn Global_Trim(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut str: BSTR = core::ptr::null_mut();
    let mut conv_str: BSTR = core::ptr::null_mut();
    let mut begin_ptr: *mut WCHAR = core::ptr::null_mut();
    let mut end_ptr: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (V_VT!(arg)) as u32 == VT_BSTR {
        str = V_BSTR!(arg);
    } else {
        hres = to_string(arg, core::ptr::addr_of_mut!(conv_str));
        if hres < 0 {
            return hres;
        }
        str = conv_str;
    }

    begin_ptr = str;
    while *begin_ptr != 0 && iswspace((*begin_ptr as i32) as u16) != 0 {
        begin_ptr = begin_ptr.offset(1);
    }

    end_ptr = str.offset(SysStringLen(str) as isize);
    while end_ptr.offset(-(1 as isize)) > begin_ptr
        && iswspace((*end_ptr.offset(-(1 as isize)) as i32) as u16) != 0
    {
        end_ptr = end_ptr.offset(-1);
    }

    str = SysAllocStringLen(begin_ptr, end_ptr.offset_from(begin_ptr) as UINT);
    SysFreeString(conv_str);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    return return_bstr(res, str);
}

unsafe extern "C" fn Global_Space(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut str: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut hres: HRESULT = 0;

    hres = to_int(arg, core::ptr::addr_of_mut!(n));
    if hres < 0 {
        return hres;
    }

    if n < 0 {
        return E_NOTIMPL;
    }

    if res.is_null() {
        return S_OK;
    }

    str = SysAllocStringLen(core::ptr::null::<OLECHAR>(), n as UINT);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < n {
        *str.offset(i as isize) = ' ' as OLECHAR;
        i += 1;
    }

    V_VT!(res) = VT_BSTR as VARTYPE;
    V_BSTR!(res) = str;
    return S_OK;
}

unsafe extern "C" fn Global_String(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_InStr(
    This: *mut BuiltinDisp,
    args: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut startv: *mut VARIANT = core::ptr::null_mut();
    let mut str1v: *mut VARIANT = core::ptr::null_mut();
    let mut str2v: *mut VARIANT = core::ptr::null_mut();
    let mut str1: BSTR = core::ptr::null_mut();
    let mut str2: BSTR = core::ptr::null_mut();
    let mut start: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut hres: HRESULT = 0;

    TRACE!("\n");

    assert!(2 <= args_cnt && args_cnt <= 4);

    match args_cnt {
        2 => {
            startv = core::ptr::null_mut();
            str1v = args;
            str2v = args.offset(1 as isize);
        }
        3 => {
            startv = args;
            str1v = args.offset(1 as isize);
            str2v = args.offset(2 as isize);
        }
        4 => {
            FIXME!("unsupported compare argument %s\n", debugstr_variant(args));
            return E_NOTIMPL;
        }
        _ => {
            let _ = DEFAULT_UNREACHABLE;
            unreachable!();
        }
    }

    if !startv.is_null() {
        hres = to_int(startv, &raw mut start);
        if hres < 0 {
            return hres;
        }
        start -= 1;
        if start < 0 {
            FIXME!("start %d\n", start);
            return E_FAIL;
        }
    } else {
        start = 0;
    }

    if (V_VT!(str1v)) as u32 == VT_NULL || (V_VT!(str2v)) as u32 == VT_NULL {
        return return_null(res);
    }

    if (V_VT!(str1v)) as u32 != VT_BSTR {
        FIXME!("Unsupported str1 type %s\n", debugstr_variant(str1v));
        return E_NOTIMPL;
    }
    str1 = V_BSTR!(str1v);

    if (V_VT!(str2v)) as u32 != VT_BSTR {
        FIXME!("Unsupported str2 type %s\n", debugstr_variant(str2v));
        return E_NOTIMPL;
    }
    str2 = V_BSTR!(str2v);

    if (start as UINT) < SysStringLen(str1) {
        let mut ptr: *mut WCHAR = core::ptr::null_mut();

        ptr = wcsstr(
            str1.offset(start as isize) as *const WCHAR,
            str2 as *const WCHAR,
        ) as *mut WCHAR;
        ret = if !ptr.is_null() {
            (ptr.offset_from(str1) as ::core::ffi::c_int) + 1
        } else {
            0
        };
    } else {
        ret = 0;
    }

    return return_int(res, ret);
}

unsafe extern "C" fn Global_InStrB(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_AscB(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_ChrB(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Asc(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut conv_str: BSTR = core::ptr::null_mut();
    let mut str: BSTR;
    let mut hres: HRESULT = S_OK;

    match (V_VT!(arg)) as u32 {
        VT_NULL => {
            return MAKE_VBSERROR!(VBSE_ILLEGAL_NULL_USE);
        }
        VT_EMPTY => {
            return MAKE_VBSERROR!(VBSE_ILLEGAL_FUNC_CALL);
        }
        VT_BSTR => {
            str = V_BSTR!(arg);
        }
        _ => {
            hres = to_string(arg, core::ptr::addr_of_mut!(conv_str));
            if hres < 0 {
                return hres;
            }
            str = conv_str;
        }
    }

    if SysStringLen(str) == 0 || *str >= 0x100 {
        hres = MAKE_VBSERROR!(VBSE_ILLEGAL_FUNC_CALL);
    } else if !res.is_null() {
        hres = return_short(res, *str as i16);
    }
    SysFreeString(conv_str);
    return hres;
}

unsafe extern "C" fn Global_Chr(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut cp: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut cpi: CPINFO = ::core::mem::zeroed();
    let mut ch: WCHAR = 0;
    let mut buf: [::core::ffi::c_char; 2] = [0; 2];
    let mut hres: HRESULT = 0;

    hres = to_int(arg, ::core::ptr::addr_of_mut!(c));
    if hres < 0 {
        return hres;
    }

    cp = GetACP() as ::core::ffi::c_int;
    if GetCPInfo(cp as UINT, ::core::ptr::addr_of_mut!(cpi)) == 0 {
        cpi.MaxCharSize = 1;
    }

    if (c != (c as ::core::ffi::c_short) as ::core::ffi::c_int
        && c != (c as ::core::ffi::c_ushort) as ::core::ffi::c_int)
        || (c as ::core::ffi::c_ushort as ::core::ffi::c_int)
            >= (if cpi.MaxCharSize > 1 {
                0x10000
            } else {
                0x100
            })
    {
        WARN!("invalid arg %d\n", c);
        return MAKE_VBSERROR!(VBSE_ILLEGAL_FUNC_CALL);
    }

    if (c >> 8) != 0 {
        let fresh21 = len;
        len = len + 1;
        buf[fresh21 as usize] = (c >> 8) as ::core::ffi::c_char;
    }
    if len == 0
        || IsDBCSLeadByteEx(cp as UINT, buf[0 as usize] as BYTE) != 0
    {
        let fresh22 = len;
        len = len + 1;
        buf[fresh22 as usize] = c as ::core::ffi::c_char;
    }
    if MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        ::core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char as LPCSTR,
        len,
        ::core::ptr::addr_of_mut!(ch),
        1,
    ) == 0
    {
        WARN!("invalid arg %d, cp %d\n", c, cp);
        return E_FAIL;
    }

    if !res.is_null() {
        (*res).n1.n2.vt = VT_BSTR as VARTYPE;
        (*res).n1.n2.n3.bstrVal = SysAllocStringLen(
            ::core::ptr::addr_of_mut!(ch),
            1 as UINT,
        );
        if (*res).n1.n2.n3.bstrVal.is_null() {
            return E_OUTOFMEMORY;
        }
    }
    return S_OK;
}

unsafe extern "C" fn Global_AscW(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_ChrW(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Abs(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut dst: VARIANT = core::mem::zeroed();

    assert!(args_cnt == 1);

    hres = VarAbs(arg, core::ptr::addr_of_mut!(dst));
    if hres < 0 {
        return hres;
    }

    if !res.is_null() {
        *res = dst;
    } else {
        VariantClear(core::ptr::addr_of_mut!(dst));
    }

    return S_OK;
}

unsafe extern "C" fn Global_Fix(mut This: *mut BuiltinDisp, mut arg: *mut VARIANT, mut args_cnt: ::core::ffi::c_uint, mut res: *mut VARIANT) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut dst: VARIANT = core::mem::zeroed();

    assert!(args_cnt == 1);

    hres = VarFix(arg, core::ptr::addr_of_mut!(dst));
    if hres < 0 {
        return hres;
    }

    if !res.is_null() {
        *res = dst;
    } else {
        VariantClear(core::ptr::addr_of_mut!(dst));
    }

    return S_OK;
}

unsafe extern "C" fn Global_Int(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut hres: HRESULT;
    let mut dst: VARIANT = core::mem::zeroed();

    assert!(args_cnt == 1);

    hres = VarInt(arg, core::ptr::addr_of_mut!(dst));
    if hres < 0 {
        return hres;
    }

    if !res.is_null() {
        *res = dst;
    } else {
        VariantClear(core::ptr::addr_of_mut!(dst));
    }

    return S_OK;
}

unsafe extern "C" fn Global_Sgn(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut v: f64 = core::mem::zeroed();
    let mut val: i16;
    let mut hres: HRESULT;

    assert!(args_cnt == 1);

    if (V_VT!(arg)) as u32 == VT_NULL {
        return MAKE_VBSERROR!(VBSE_ILLEGAL_NULL_USE);
    }

    hres = to_double(arg, core::ptr::addr_of_mut!(v));
    if hres < 0 {
        return hres;
    }

    val = (if v == 0 as f64 {
        0
    } else if v > 0 as f64 {
        1
    } else {
        -1
    }) as i16;
    return return_short(res, val);
}

unsafe extern "C" fn Global_Now(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut lt: SYSTEMTIME = SYSTEMTIME {
        wYear: 0,
        wMonth: 0,
        wDayOfWeek: 0,
        wDay: 0,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    };
    let mut date: f64 = 0.0;

    GetLocalTime(core::ptr::addr_of_mut!(lt));
    SystemTimeToVariantTime(core::ptr::addr_of_mut!(lt), core::ptr::addr_of_mut!(date));
    return return_date(res, date);
}

unsafe extern "C" fn Global_Date(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut lt: SYSTEMTIME = core::mem::zeroed();
    let mut ud: UDATE = core::mem::zeroed();
    let mut date: DATE = 0.0;
    let mut hres: HRESULT;

    GetLocalTime(&raw mut lt);
    ud.st = lt;
    ud.wDayOfYear = 0 as USHORT;
    hres = VarDateFromUdateEx(&raw mut ud, 0 as LCID, VAR_DATEVALUEONLY as ULONG, &raw mut date);
    if hres < 0 {
        return hres;
    }
    return return_date(res, date);
}

unsafe extern "C" fn Global_Time(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut lt: SYSTEMTIME = core::mem::zeroed();
    let mut ud: UDATE = core::mem::zeroed();
    let mut time: DATE = 0.0;
    let mut hres: HRESULT = 0;

    TRACE!("\n");
    GetLocalTime(core::ptr::addr_of_mut!(lt));
    ud.st = lt;
    ud.wDayOfYear = 0 as USHORT;
    hres = VarDateFromUdateEx(
        core::ptr::addr_of_mut!(ud),
        0 as LCID,
        VAR_TIMEVALUEONLY as ULONG,
        core::ptr::addr_of_mut!(time),
    );
    if hres < 0 as HRESULT {
        return hres;
    }
    return return_date(res, time);
}

unsafe extern "C" fn Global_Day(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: ::core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    let mut st: SYSTEMTIME = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = to_system_time(arg, core::ptr::addr_of_mut!(st));
    return if hres < 0 { hres } else { return_short(res, st.wDay as ::core::ffi::c_short) };
}

unsafe extern "C" fn Global_Month(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: u32,
    res: *mut VARIANT,
) -> HRESULT {
    let mut st: SYSTEMTIME = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = to_system_time(arg, core::ptr::addr_of_mut!(st));
    return if (hres) < 0 {
        hres
    } else {
        return_short(res, st.wMonth as i16)
    };
}

unsafe extern "C" fn Global_Weekday(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Year(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut st: SYSTEMTIME = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = to_system_time(arg, core::ptr::addr_of_mut!(st));
    return if (hres) < 0 {
        hres
    } else {
        return_short(res, st.wYear as i16)
    };
}

unsafe extern "C" fn Global_Hour(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut st: SYSTEMTIME = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    hres = to_system_time(arg, &raw mut st);
    return if hres < 0 {
        hres
    } else {
        return_short(res, st.wHour as ::core::ffi::c_short)
    };
}

unsafe extern "C" fn Global_Minute(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut st: SYSTEMTIME = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    hres = to_system_time(arg, core::ptr::addr_of_mut!(st));
    return if (hres) < 0 {
        hres
    } else {
        return_short(res, st.wMinute as i16)
    };
}

unsafe extern "C" fn Global_Second(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut st: SYSTEMTIME = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = to_system_time(arg, core::ptr::addr_of_mut!(st));
    return if hres < 0 {
        hres
    } else {
        return_short(res, st.wSecond as i16)
    };
}

unsafe extern "C" fn Global_DateValue(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_TimeValue(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_DateSerial(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_TimeSerial(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_InputBox(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_MsgBox(This: *mut BuiltinDisp, args: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut prompt: BSTR = core::ptr::null_mut();
    let mut title: BSTR = core::ptr::null_mut();
    let mut type_0: i32 = (MB_OK as i32);
    let mut hres: HRESULT;

    assert!(1 <= args_cnt && args_cnt <= 5);

    hres = to_string(args, core::ptr::addr_of_mut!(prompt));
    if hres < 0 {
        return hres;
    }

    if args_cnt > 1 {
        hres = to_int(args.add(1), core::ptr::addr_of_mut!(type_0));
    }

    if hres >= 0 && args_cnt > 2 {
        hres = to_string(args.add(2), core::ptr::addr_of_mut!(title));
    }

    if hres >= 0 && args_cnt > 3 {
        hres = E_NOTIMPL;
    }

    if hres >= 0 {
        hres = show_msgbox((*This).ctx, prompt, type_0 as u32, title, res);
    }

    SysFreeString(prompt);
    SysFreeString(title);
    return hres;
}

unsafe extern "C" fn Global_CreateObject(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut obj: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hres: HRESULT = 0;

    TRACE!("(%s)\n", debugstr_variant(arg));

    if V_VT!(arg) != VT_BSTR as VARTYPE {
        FIXME!("non-bstr arg\n");
        return E_INVALIDARG as HRESULT;
    }

    obj = create_object((*This).ctx, V_BSTR!(arg) as *const WCHAR);
    if obj.is_null() {
        return VB_E_CANNOT_CREATE_OBJ as HRESULT;
    }

    if !res.is_null() {
        hres = IUnknown_QueryInterface(
            obj,
            core::ptr::addr_of!(IID_IDispatch),
            // C: (void**)&V_DISPATCH(res) -- the field's ADDRESS; its value is still NULL here.
            core::ptr::addr_of_mut!(V_DISPATCH!(res)) as *mut *mut ::core::ffi::c_void,
        );
        if hres < 0 as HRESULT {
            return hres;
        }

        (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
    }

    IUnknown_Release(obj);
    return S_OK as HRESULT;
}

unsafe extern "C" fn Global_GetObject(
    This: *mut BuiltinDisp,
    args: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    let mut bind_ctx: *mut IBindCtx = core::ptr::null_mut();
    let mut obj_unk: *mut IUnknown = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut eaten: ULONG = 0;
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if args_cnt != 1 || (V_VT!(args)) as u32 != VT_BSTR {
        return E_NOTIMPL;
    }

    if ((*(*This).ctx).safeopt & (INTERFACE_USES_SECURITY_MANAGER | INTERFACESAFE_FOR_UNTRUSTED_DATA)) != 0 {
        WARN!("blocked in current safety mode\n");
        return VB_E_CANNOT_CREATE_OBJ;
    }

    hres = CreateBindCtx(0, core::ptr::addr_of_mut!(bind_ctx));
    if hres < 0 {
        return hres;
    }

    hres = MkParseDisplayName(
        bind_ctx,
        V_BSTR!(args),
        core::ptr::addr_of_mut!(eaten),
        core::ptr::addr_of_mut!(mon),
    );
    if hres >= 0 {
        hres = IMoniker_BindToObject(
            mon,
            bind_ctx,
            core::ptr::null_mut(),
            core::ptr::addr_of!(IID_IUnknown),
            core::ptr::addr_of_mut!(obj_unk) as *mut *mut ::core::ffi::c_void,
        );
        IMoniker_Release(mon);
    } else {
        hres = MK_E_SYNTAX;
    }
    IBindCtx_Release(bind_ctx);
    if hres < 0 {
        return hres;
    }

    hres = set_object_site((*This).ctx, obj_unk);
    if hres < 0 {
        IUnknown_Release(obj_unk);
        return hres;
    }

    hres = IUnknown_QueryInterface(
        obj_unk,
        core::ptr::addr_of!(IID_IDispatch),
        core::ptr::addr_of_mut!(disp) as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 {
        if !res.is_null() {
            (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
            (*res).n1.n2.n3.pdispVal = disp;
        } else {
            IDispatch_Release(disp);
        }
    } else {
    }

    return hres;
}

unsafe extern "C" fn Global_DateAdd(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_DateDiff(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_DatePart(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_TypeName(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    static ByteW: [u16; 5] = [0x0042u16, 0x0079, 0x0074, 0x0065, 0x0000];
    static IntegerW: [u16; 8] = [0x0049u16, 0x006E, 0x0074, 0x0065, 0x0067, 0x0065, 0x0072, 0x0000];
    static LongW: [u16; 5] = [0x004Cu16, 0x006F, 0x006E, 0x0067, 0x0000];
    static SingleW: [u16; 7] = [0x0053u16, 0x0069, 0x006E, 0x0067, 0x006C, 0x0065, 0x0000];
    static DoubleW: [u16; 7] = [0x0044u16, 0x006F, 0x0075, 0x0062, 0x006C, 0x0065, 0x0000];
    static CurrencyW: [u16; 9] = [0x0043u16, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0063, 0x0079, 0x0000];
    static DecimalW: [u16; 8] = [0x0044u16, 0x0065, 0x0063, 0x0069, 0x006D, 0x0061, 0x006C, 0x0000];
    static DateW: [u16; 5] = [0x0044u16, 0x0061, 0x0074, 0x0065, 0x0000];
    static StringW: [u16; 7] = [0x0053u16, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
    static BooleanW: [u16; 8] = [0x0042u16, 0x006F, 0x006F, 0x006C, 0x0065, 0x0061, 0x006E, 0x0000];
    static EmptyW: [u16; 6] = [0x0045u16, 0x006D, 0x0070, 0x0074, 0x0079, 0x0000];
    static NullW: [u16; 5] = [0x004Eu16, 0x0075, 0x006C, 0x006C, 0x0000];

    assert!(args_cnt == 1);

    match (V_VT!(arg)) as u32 {
        VT_UI1 => {
            return return_string(res, core::ptr::addr_of!(ByteW) as *const WCHAR);
        }
        VT_I2 => {
            return return_string(res, core::ptr::addr_of!(IntegerW) as *const WCHAR);
        }
        VT_I4 => {
            return return_string(res, core::ptr::addr_of!(LongW) as *const WCHAR);
        }
        VT_R4 => {
            return return_string(res, core::ptr::addr_of!(SingleW) as *const WCHAR);
        }
        VT_R8 => {
            return return_string(res, core::ptr::addr_of!(DoubleW) as *const WCHAR);
        }
        VT_CY => {
            return return_string(res, core::ptr::addr_of!(CurrencyW) as *const WCHAR);
        }
        VT_DECIMAL => {
            return return_string(res, core::ptr::addr_of!(DecimalW) as *const WCHAR);
        }
        VT_DATE => {
            return return_string(res, core::ptr::addr_of!(DateW) as *const WCHAR);
        }
        VT_BSTR => {
            return return_string(res, core::ptr::addr_of!(StringW) as *const WCHAR);
        }
        VT_BOOL => {
            return return_string(res, core::ptr::addr_of!(BooleanW) as *const WCHAR);
        }
        VT_EMPTY => {
            return return_string(res, core::ptr::addr_of!(EmptyW) as *const WCHAR);
        }
        VT_NULL => {
            return return_string(res, core::ptr::addr_of!(NullW) as *const WCHAR);
        }
        _ => {
            FIXME!("arg %s not supported\n", debugstr_variant(arg));
            return E_NOTIMPL;
        }
    }
}

unsafe extern "C" fn Global_Array(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut bounds: SAFEARRAYBOUND = tagSAFEARRAYBOUND {
        cElements: 0,
        lLbound: 0,
    };
    let mut sa: *mut SAFEARRAY = ::core::ptr::null_mut::<SAFEARRAY>();
    let mut data: *mut VARIANT = ::core::ptr::null_mut::<VARIANT>();
    let mut hres: HRESULT = 0;
    let mut i: ::core::ffi::c_uint = 0;

    bounds.lLbound = 0 as LONG;
    bounds.cElements = args_cnt as ULONG;
    sa = SafeArrayCreate(
        VT_VARIANT as VARTYPE,
        1 as UINT,
        &raw mut bounds,
    );
    if sa.is_null() {
        return E_OUTOFMEMORY;
    }

    hres = SafeArrayAccessData(sa, &raw mut data as *mut *mut ::core::ffi::c_void);
    if hres < 0 {
        SafeArrayDestroy(sa);
        return hres;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < args_cnt {
        hres = VariantCopyInd(data.offset(i as isize), arg.offset(i as isize));
        if hres < 0 {
            SafeArrayUnaccessData(sa);
            SafeArrayDestroy(sa);
            return hres;
        }
        i = i.wrapping_add(1);
    }
    SafeArrayUnaccessData(sa);

    if !res.is_null() {
        V_VT!(res) = (VT_ARRAY | VT_VARIANT) as VARTYPE;
        V_ARRAY!(res) = sa;
    } else {
        SafeArrayDestroy(sa);
    }

    return S_OK;
}

unsafe extern "C" fn Global_Erase(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Filter(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Join(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Split(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Replace(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_StrReverse(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut ptr1: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut ptr2: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut ch: WCHAR = 0;
    let mut ret: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("%s\n", debugstr_variant(arg));
    hres = to_string(arg, core::ptr::addr_of_mut!(ret));
    if hres < 0 {
        return hres;
    }
    ptr1 = ret as *mut WCHAR;
    ptr2 = ret.offset(
        SysStringLen(ret) as isize - 1 as isize,
    ) as *mut WCHAR;
    while ptr1 < ptr2 {
        ch = *ptr1;
        let fresh15 = ptr1;
        ptr1 = ptr1.offset(1);
        *fresh15 = *ptr2;
        let fresh16 = ptr2;
        ptr2 = ptr2.offset(-1);
        *fresh16 = ch;
    }
    return return_bstr(res, ret);
}

unsafe extern "C" fn Global_InStrRev(This: *mut BuiltinDisp, args: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut start: i32 = 0;
    let mut ret: i32 = 0;
    let mut str1: BSTR;
    let mut str2: BSTR;
    let mut hres: HRESULT;

    if args_cnt > 3 {
        return E_NOTIMPL;
    }

    assert!((2 <= args_cnt && args_cnt <= 4) as i32);

    if (V_VT!(args)) as u32 == VT_NULL || (V_VT!(args.offset(1))) as u32 == VT_NULL || (args_cnt > 2 && (V_VT!(args.offset(2))) as u32 == VT_NULL) {
        return MAKE_VBSERROR!(VBSE_ILLEGAL_NULL_USE);
    }

    str1 = core::ptr::null_mut();
    str2 = core::ptr::null_mut();

    hres = to_string(args, &raw mut str1);
    if hres < 0 {
        return hres;
    }

    hres = to_string(args.offset(1), &raw mut str2);
    if hres >= 0 {
        if args_cnt > 2 {
            hres = to_int(args.offset(2), &raw mut start);
            if hres >= 0 && start <= 0 {
                hres = E_NOTIMPL;
            }
        } else {
            start = SysStringLen(str1) as i32;
        }
    } else {
        str2 = core::ptr::null_mut();
    }

    if hres >= 0 {
        let mut ptr: *const WCHAR = core::ptr::null();
        let mut len: usize;

        len = SysStringLen(str2) as usize;
        if start as usize >= len && start as u32 <= SysStringLen(str1) {
            ptr = str1.offset(start as isize).offset(-(SysStringLen(str2) as isize)) as *const WCHAR;
            while ptr >= str1 as *const WCHAR {
                if memcmp(ptr as *const core::ffi::c_void, str2 as *const core::ffi::c_void, len * core::mem::size_of::<WCHAR>()) == 0 {
                    ret = (ptr.offset_from(str1 as *const WCHAR) as isize + 1) as i32;
                    break;
                }
                ptr = ptr.offset(-1);
            }
        }
    }

    SysFreeString(str1);
    SysFreeString(str2);
    if hres < 0 {
        return hres;
    }

    return return_int(res, ret);
}

unsafe extern "C" fn Global_LoadPicture(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_ScriptEngine(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    assert!(args_cnt == 0);

    return return_string(res, core::ptr::addr_of!(vbscriptW) as *const WCHAR);
}

unsafe extern "C" fn Global_ScriptEngineMajorVersion(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    assert!(args_cnt == 0);

    return return_int(res, (VBSCRIPT_MAJOR_VERSION as i32));
}

unsafe extern "C" fn Global_ScriptEngineMinorVersion(
    mut This: *mut BuiltinDisp,
    mut arg: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    assert!(args_cnt == 0);

    return return_int(res, (VBSCRIPT_MINOR_VERSION as i32));
}

unsafe extern "C" fn Global_ScriptEngineBuildVersion(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    assert!(args_cnt == 0);

    return return_int(res, (VBSCRIPT_BUILD_VERSION as i32));
}

unsafe extern "C" fn Global_FormatNumber(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_FormatCurrency(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_FormatPercent(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_FormatDateTime(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_WeekdayName(This: *mut BuiltinDisp, args: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut weekday: i32 = 0;
    let mut first_day: i32 = 1;
    let mut abbrev: i32 = 0;
    let mut ret: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    assert!(1 <= args_cnt && args_cnt <= 3);

    hres = to_int(args, core::ptr::addr_of_mut!(weekday));
    if hres < 0 {
        return hres;
    }

    if args_cnt > 1 {
        hres = to_int(args.add(1 as usize), core::ptr::addr_of_mut!(abbrev));
        if hres < 0 {
            return hres;
        }

        if args_cnt == 3 {
            hres = to_int(args.add(2 as usize), core::ptr::addr_of_mut!(first_day));
            if hres < 0 {
                return hres;
            }
        }
    }

    hres = VarWeekdayName(weekday, abbrev, first_day, 0 as ULONG, core::ptr::addr_of_mut!(ret));
    if hres < 0 {
        return hres;
    }

    return return_bstr(res, ret);
}

unsafe extern "C" fn Global_MonthName(
    This: *mut BuiltinDisp,
    args: *mut VARIANT,
    args_cnt: u32,
    res: *mut VARIANT,
) -> HRESULT {
    let mut month: i32 = 0;
    let mut abbrev: i32 = 0;
    let mut ret: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    assert!(args_cnt == 1 || args_cnt == 2);

    hres = to_int(args, core::ptr::addr_of_mut!(month));
    if hres < 0 {
        return hres;
    }

    if args_cnt == 2 {
        hres = to_int(
            args.offset(1 as isize),
            core::ptr::addr_of_mut!(abbrev),
        );
        if hres < 0 {
            return hres;
        }
    }

    hres = VarMonthName(
        month,
        abbrev,
        0 as ULONG,
        core::ptr::addr_of_mut!(ret),
    );
    if hres < 0 {
        return hres;
    }

    return return_bstr(res, ret);
}

unsafe extern "C" fn Global_Round(This: *mut BuiltinDisp, arg: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let mut n: f64 = 0.0;
    let hres: HRESULT;
    if res.is_null() {
        return S_OK;
    }
    match (V_VT!(arg)) as u32 {
        VT_I2 | VT_I4 | VT_BOOL => {
            *res = *arg;
            return S_OK;
        }
        VT_R8 => {
            n = V_R8!(arg);
        }
        _ => {
            hres = to_double(arg, core::ptr::addr_of_mut!(n));
            if hres < 0 {
                return hres;
            }
        }
    }

    return return_double(res, round(n));
}

unsafe extern "C" fn Global_Escape(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Unescape(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Eval(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Execute(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_ExecuteGlobal(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_GetRef(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: unsigned,
    res: *mut VARIANT,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn Global_Err(
    This: *mut BuiltinDisp,
    arg: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    WINE_TRACE!("\n");
    if args_cnt != 0 {
        WINE_FIXME!("Setter not supported\n");
        return E_NOTIMPL;
    }
    (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*res).n1.n2.n3.pdispVal = core::ptr::addr_of_mut!((*(*(*This).ctx).err_obj).IDispatch_iface);
    IDispatch_AddRef((*res).n1.n2.n3.pdispVal);
    return S_OK;
}

unsafe extern "C" fn err_string_prop(prop: *mut BSTR, args: *mut VARIANT, args_cnt: ::core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    let mut str: BSTR = ::core::ptr::null_mut();
    let mut hres: HRESULT;

    if args_cnt == 0 {
        return return_string(res, if !(*prop).is_null() { *prop as *const WCHAR } else { RUSTCONV_WSTR_96A296D224F2.as_ptr() });
    }

    hres = to_string(args, &raw mut str);
    if ((hres) < 0) {
        return hres;
    }

    SysFreeString(*prop);
    *prop = str;
    return S_OK;
}

unsafe extern "C" fn Err_Description(This: *mut BuiltinDisp, args: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    return err_string_prop(core::ptr::addr_of_mut!((*(*This).ctx).ei.bstrDescription), args, args_cnt, res);
}

unsafe extern "C" fn Err_HelpContext(
    This: *mut BuiltinDisp,
    args: *mut VARIANT,
    args_cnt: ::core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    if args_cnt != 0 {
        return E_NOTIMPL;
    }

    return return_int(res, (*(*This).ctx).ei.dwHelpContext as i32);
}

unsafe extern "C" fn Err_HelpFile(This: *mut BuiltinDisp, args: *mut VARIANT, args_cnt: core::ffi::c_uint, res: *mut VARIANT) -> HRESULT {
    return err_string_prop(core::ptr::addr_of_mut!((*(*This).ctx).ei.bstrHelpFile), args, args_cnt, res);
}

unsafe extern "C" fn Err_Number(
    mut This: *mut BuiltinDisp,
    mut args: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut hres: HRESULT = 0;
    TRACE!("\n");
    if args_cnt != 0 {
        FIXME!("setter not implemented\n");
        return E_NOTIMPL;
    }
    hres = (*(*This).ctx).ei.scode as HRESULT;
    return return_int(
        res,
        if HRESULT_FACILITY!(hres) == (FACILITY_VBS as i32) {
            HRESULT_CODE!(hres)
        } else {
            hres
        },
    );
}

unsafe extern "C" fn Err_Source(
    This: *mut BuiltinDisp,
    args: *mut VARIANT,
    args_cnt: core::ffi::c_uint,
    res: *mut VARIANT,
) -> HRESULT {
    return err_string_prop(core::ptr::addr_of_mut!((*(*This).ctx).ei.bstrSource), args, args_cnt, res);
}

unsafe extern "C" fn Err_Clear(This: *mut BuiltinDisp, args: *mut VARIANT, args_cnt: u32, res: *mut VARIANT) -> HRESULT {
    let _ = (args, args_cnt, res);
    clear_ei(core::ptr::addr_of_mut!((*(*This).ctx).ei));
    return S_OK;
}

unsafe extern "C" fn Err_Raise(
    mut This: *mut BuiltinDisp,
    mut args: *mut VARIANT,
    mut args_cnt: ::core::ffi::c_uint,
    mut res: *mut VARIANT,
) -> HRESULT {
    let mut source: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut description: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut helpfile: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut code: ::core::ffi::c_int = 0;
    let mut helpcontext: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut hres: HRESULT = 0;
    let mut error: HRESULT = 0;
    WINE_TRACE!("%s %u...\n", debugstr_variant(args), args_cnt);
    hres = to_int(args, &raw mut code);
    if hres < 0 as HRESULT {
        return hres;
    }
    if code > 0 as ::core::ffi::c_int
        && code > 0xffff as ::core::ffi::c_int
    {
        return E_INVALIDARG as HRESULT;
    }

    if args_cnt >= 2 as ::core::ffi::c_uint {
        hres = to_string(
            args.offset(1 as isize),
            &raw mut source,
        );
    }
    if args_cnt >= 3 as ::core::ffi::c_uint
        && hres >= 0 as HRESULT
    {
        hres = to_string(
            args.offset(2 as isize),
            &raw mut description,
        );
    }
    if args_cnt >= 4 as ::core::ffi::c_uint
        && hres >= 0 as HRESULT
    {
        hres = to_string(
            args.offset(3 as isize),
            &raw mut helpfile,
        );
    }
    if args_cnt >= 5 as ::core::ffi::c_uint
        && hres >= 0 as HRESULT
    {
        hres = to_int(
            args.offset(4 as isize),
            &raw mut helpcontext,
        );
    }

    if hres >= 0 as HRESULT {
        let mut ctx: *mut script_ctx_t = (*This).ctx;

        error = if code & !(0xffff as ::core::ffi::c_int) != 0 {
            map_hres(code as HRESULT)
        } else {
            MAKE_VBSERROR!((code) as u32)
        };

        if !source.is_null() {
            if !(*ctx).ei.bstrSource.is_null() {
                SysFreeString((*ctx).ei.bstrSource);
            }
            (*ctx).ei.bstrSource = source;
        }
        if (*ctx).ei.bstrSource.is_null() {
            (*ctx).ei.bstrSource = get_vbscript_string((VBS_RUNTIME_ERROR as i32));
        }
        if !description.is_null() {
            if !(*ctx).ei.bstrDescription.is_null() {
                SysFreeString((*ctx).ei.bstrDescription);
            }
            (*ctx).ei.bstrDescription = description;
        }
        if (*ctx).ei.bstrDescription.is_null() {
            (*ctx).ei.bstrDescription = get_vbscript_error_string(error);
        }
        if !helpfile.is_null() {
            if !(*ctx).ei.bstrHelpFile.is_null() {
                SysFreeString((*ctx).ei.bstrHelpFile);
            }
            (*ctx).ei.bstrHelpFile = helpfile;
        }
        if args_cnt >= 5 as ::core::ffi::c_uint {
            (*ctx).ei.dwHelpContext = helpcontext as DWORD;
        }

        (*ctx).ei.scode = error as SCODE;
        hres = SCRIPT_E_RECORDED as HRESULT;
    } else {
        SysFreeString(source);
        SysFreeString(description);
        SysFreeString(helpfile);
    }

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn detach_global_objects(ctx: *mut script_ctx_t) {
    if !(*ctx).err_obj.is_null() {
        (*(*ctx).err_obj).ctx = core::ptr::null_mut();
        IDispatch_Release(core::ptr::addr_of_mut!((*(*ctx).err_obj).IDispatch_iface));
        (*ctx).err_obj = core::ptr::null_mut();
    }

    if !(*ctx).global_obj.is_null() {
        (*(*ctx).global_obj).ctx = core::ptr::null_mut();
        IDispatch_Release(core::ptr::addr_of_mut!((*(*ctx).global_obj).IDispatch_iface));
        (*ctx).global_obj = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_global(ctx: *mut script_ctx_t) -> HRESULT {
    let mut hres: HRESULT;

    // global.c stores nine string constants' ADDRESSES in `max_args` (`(UINT_PTR)vbCr`): a
    // builtin with no `proc` keeps its constant's VT in `min_args` and its value in
    // `max_args`. Rust's const eval cannot cast a pointer to an integer, so the table holds 0
    // there and they are filled here, before the table is handed to create_builtin_dispatch
    // (its only consumer). Matched by name, so the table's order is free to change; the
    // writes are idempotent, so a second script engine re-storing them is harmless.
    let consts: [(&core::ffi::CStr, UINT_PTR); 9] = [
        (c"vbCr", (&raw const vbCr) as UINT_PTR),
        (c"vbCrLf", (&raw const vbCrLf) as UINT_PTR),
        (c"vbFormFeed", (&raw const vbFormFeed) as UINT_PTR),
        (c"vbLf", (&raw const vbLf) as UINT_PTR),
        (c"vbNewLine", (&raw const vbNewLine) as UINT_PTR),
        (c"vbNullChar", (&raw const vbNullChar) as UINT_PTR),
        (c"vbNullString", (&raw const vbNullString) as UINT_PTR),
        (c"vbTab", (&raw const vbTab) as UINT_PTR),
        (c"vbVerticalTab", (&raw const vbVerticalTab) as UINT_PTR),
    ];
    for prop in (*(&raw mut global_props)).iter_mut() {
        if prop.name.is_null() {
            continue;
        }
        for (name, addr) in consts.iter() {
            let want = name.to_bytes();
            let mut i = 0;
            while i < want.len() && *prop.name.add(i) == want[i] as u16 {
                i += 1;
            }
            if i == want.len() && *prop.name.add(i) == 0 {
                prop.max_args = *addr;
            }
        }
    }

    hres = create_builtin_dispatch(
        ctx,
        core::ptr::addr_of!(global_props) as *const builtin_prop_t,
        (ARRAY_SIZE!(global_props)) as size_t,
        core::ptr::addr_of_mut!((*ctx).global_obj),
    );
    if (hres < 0) {
        return hres;
    }

    return create_builtin_dispatch(
        ctx,
        core::ptr::addr_of!(err_props) as *const builtin_prop_t,
        (ARRAY_SIZE!(err_props)) as size_t,
        core::ptr::addr_of_mut!((*ctx).err_obj),
    );
}

// COM vtable tables — generated from global.c by vtbl_gen.py
/// global.c:266 `static const IDispatchVtbl BuiltinDispVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static BuiltinDispVtbl: IDispatchVtbl = IDispatchVtbl {
    QueryInterface: Some(Builtin_QueryInterface),
    AddRef: Some(Builtin_AddRef),
    Release: Some(Builtin_Release),
    GetTypeInfoCount: Some(Builtin_GetTypeInfoCount),
    GetTypeInfo: Some(Builtin_GetTypeInfo),
    GetIDsOfNames: Some(Builtin_GetIDsOfNames),
    Invoke: Some(Builtin_Invoke),
};
