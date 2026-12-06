// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::compile::compiler_alloc_string_len;
use crate::jscript::jsregexp::parse_regexp_flags;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_168736FB7B51: [u16; 15] = [
    0x005Fu16, 0x006A, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x005F, 0x0062,
    0x0075, 0x0069, 0x006C, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_29BCD9CC0DF1: [u16; 7] = [0x005Fu16, 0x0077, 0x0069, 0x006E, 0x0036, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_44C8518BCAAF: [u16; 6] = [0x0066u16, 0x0061, 0x006C, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_4AC749315A07: [u16; 4] = [0x0065u16, 0x006E, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_4B3598164B2E: [u16; 7] = [0x005Fu16, 0x0077, 0x0069, 0x006E, 0x0033, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_64F1CCC39BD7: [u16; 17] = [
    0x005Fu16, 0x006A, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x005F, 0x0076,
    0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_6CC287BD3F9B: [u16; 5] = [0x0065u16, 0x006C, 0x0069, 0x0066, 0x0000];
pub static RUSTCONV_WSTR_77E06161B906: [u16; 5] = [0x0065u16, 0x006C, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_A550C7FCAEF4: [u16; 9] = [0x005Fu16, 0x006A, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_B33584180CB3: [u16; 3] = [0x0069u16, 0x0066, 0x0000];
pub static RUSTCONV_WSTR_CD28B1A69262: [u16; 5] = [0x0074u16, 0x0072, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_EEA078F18CE7: [u16; 5] = [0x003Cu16, 0x0021, 0x002D, 0x002D, 0x0000];
pub static RUSTCONV_WSTR_F12387426622: [u16; 6] = [0x0063u16, 0x0063, 0x005F, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_F34BEDA28F50: [u16; 5] = [0x005Fu16, 0x0078, 0x0038, 0x0036, 0x0000];
pub static RUSTCONV_WSTR_FCABAF3CA758: [u16; 4] = [0x0073u16, 0x0065, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_FCF7EB4640F9: [u16; 7] = [0x005Fu16, 0x0061, 0x006D, 0x0064, 0x0036, 0x0034, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_08F79C40983C: [u16; 7] = [0x0064u16, 0x0065, 0x006C, 0x0065, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_17754B0C67BE: [u16; 9] = [0x0063u16, 0x006F, 0x006E, 0x0074, 0x0069, 0x006E, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_181997B11A82: [u16; 6] = [0x0062u16, 0x0072, 0x0065, 0x0061, 0x006B, 0x0000];
pub static RUSTCONV_C2R_WSTR_2E3983D41EA1: [u16; 5] = [0x0077u16, 0x0069, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_2F458E01A72D: [u16; 4] = [0x0066u16, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_31112C8358A7: [u16; 6] = [0x0077u16, 0x0068, 0x0069, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_3241CBAC990D: [u16; 9] = [0x0066u16, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_3356E7EFE3F9: [u16; 7] = [0x0072u16, 0x0065, 0x0074, 0x0075, 0x0072, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_36A12C48A559: [u16; 6] = [0x0063u16, 0x006F, 0x006E, 0x0073, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_3AD33953A668: [u16; 4] = [0x006Eu16, 0x0065, 0x0077, 0x0000];
pub static RUSTCONV_C2R_WSTR_40B5E3D59BF0: [u16; 3] = [0x0064u16, 0x006F, 0x0000];
pub static RUSTCONV_C2R_WSTR_44C8518BCAAF: [u16; 6] = [0x0066u16, 0x0061, 0x006C, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_481F0B5768E1: [u16; 6] = [0x0074u16, 0x0068, 0x0072, 0x006F, 0x0077, 0x0000];
pub static RUSTCONV_C2R_WSTR_5CED93AFB0F2: [u16; 4] = [0x0074u16, 0x0072, 0x0079, 0x0000];
pub static RUSTCONV_C2R_WSTR_5DFE35D0124A: [u16; 8] = [0x0066u16, 0x0069, 0x006E, 0x0061, 0x006C, 0x006C, 0x0079, 0x0000];
pub static RUSTCONV_C2R_WSTR_609FA3BB9989: [u16; 4] = [0x006Cu16, 0x0065, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_6151CCAF661B: [u16; 7] = [0x0073u16, 0x0077, 0x0069, 0x0074, 0x0063, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_701CCD062221: [u16; 4] = [0x0076u16, 0x0061, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_72BDF4B795E9: [u16; 8] = [0x0064u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_77E06161B906: [u16; 5] = [0x0065u16, 0x006C, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_83CB15EF64A9: [u16; 11] = [
    0x0069u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006E, 0x0063, 0x0065, 0x006F, 0x0066,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_A61F6DB6A85B: [u16; 7] = [0x0074u16, 0x0079, 0x0070, 0x0065, 0x006F, 0x0066, 0x0000];
pub static RUSTCONV_C2R_WSTR_B33584180CB3: [u16; 3] = [0x0069u16, 0x0066, 0x0000];
pub static RUSTCONV_C2R_WSTR_C0E481B09013: [u16; 5] = [0x0076u16, 0x006F, 0x0069, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_C1B4F45F8DF4: [u16; 5] = [0x0074u16, 0x0068, 0x0069, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_CC77F0D5781C: [u16; 6] = [0x0063u16, 0x0061, 0x0074, 0x0063, 0x0068, 0x0000];
pub static RUSTCONV_C2R_WSTR_CD28B1A69262: [u16; 5] = [0x0074u16, 0x0072, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_E3EC0E47FB43: [u16; 5] = [0x0063u16, 0x0061, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_ECCE2E89923E: [u16; 4] = [0x0067u16, 0x0065, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_F078EF1160A2: [u16; 5] = [0x006Eu16, 0x0075, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_F48FD6E21C72: [u16; 3] = [0x0069u16, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_FCABAF3CA758: [u16; 4] = [0x0073u16, 0x0065, 0x0074, 0x0000];

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub word: *const WCHAR,
    pub token: ::core::ffi::c_int,
    pub no_nl: BOOL,
    pub min_version: ::core::ffi::c_uint,
}

static mut keywords: [C2RustUnnamed_25; 32] = unsafe {
    [
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_181997B11A82.as_ptr() as *const WCHAR,
            token: kBREAK as ::core::ffi::c_int,
            no_nl: (TRUE as i32),
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_E3EC0E47FB43.as_ptr() as *const WCHAR,
            token: kCASE as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_CC77F0D5781C.as_ptr() as *const WCHAR,
            token: kCATCH as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_36A12C48A559.as_ptr() as *const WCHAR,
            token: kCONST as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_17754B0C67BE.as_ptr() as *const WCHAR,
            token: kCONTINUE as ::core::ffi::c_int,
            no_nl: (TRUE as i32),
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_72BDF4B795E9.as_ptr() as *const WCHAR,
            token: kDEFAULT as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_08F79C40983C.as_ptr() as *const WCHAR,
            token: kDELETE as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_40B5E3D59BF0.as_ptr() as *const WCHAR,
            token: kDO as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_77E06161B906.as_ptr() as *const WCHAR,
            token: kELSE as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_44C8518BCAAF.as_ptr() as *const WCHAR,
            token: kFALSE as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_5DFE35D0124A.as_ptr() as *const WCHAR,
            token: kFINALLY as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_2F458E01A72D.as_ptr() as *const WCHAR,
            token: kFOR as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_3241CBAC990D.as_ptr() as *const WCHAR,
            token: kFUNCTION as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_ECCE2E89923E.as_ptr() as *const WCHAR,
            token: kGET as ::core::ffi::c_int,
            no_nl: (FALSE as i32),
            min_version: SCRIPTLANGUAGEVERSION_ES5 as ::core::ffi::c_uint,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_B33584180CB3.as_ptr() as *const WCHAR,
            token: kIF as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_F48FD6E21C72.as_ptr() as *const WCHAR,
            token: kIN as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_83CB15EF64A9.as_ptr() as *const WCHAR,
            token: kINSTANCEOF as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_609FA3BB9989.as_ptr() as *const WCHAR,
            token: kLET as ::core::ffi::c_int,
            no_nl: (FALSE as i32),
            min_version: SCRIPTLANGUAGEVERSION_ES5 as ::core::ffi::c_uint,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_3AD33953A668.as_ptr() as *const WCHAR,
            token: kNEW as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_F078EF1160A2.as_ptr() as *const WCHAR,
            token: kNULL as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_3356E7EFE3F9.as_ptr() as *const WCHAR,
            token: kRETURN as ::core::ffi::c_int,
            no_nl: (TRUE as i32),
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_FCABAF3CA758.as_ptr() as *const WCHAR,
            token: kSET as ::core::ffi::c_int,
            no_nl: (FALSE as i32),
            min_version: SCRIPTLANGUAGEVERSION_ES5 as ::core::ffi::c_uint,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_6151CCAF661B.as_ptr() as *const WCHAR,
            token: kSWITCH as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_C1B4F45F8DF4.as_ptr() as *const WCHAR,
            token: kTHIS as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_481F0B5768E1.as_ptr() as *const WCHAR,
            token: kTHROW as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_CD28B1A69262.as_ptr() as *const WCHAR,
            token: kTRUE as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_5CED93AFB0F2.as_ptr() as *const WCHAR,
            token: kTRY as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_A61F6DB6A85B.as_ptr() as *const WCHAR,
            token: kTYPEOF as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_701CCD062221.as_ptr() as *const WCHAR,
            token: kVAR as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_C0E481B09013.as_ptr() as *const WCHAR,
            token: kVOID as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_31112C8358A7.as_ptr() as *const WCHAR,
            token: kWHILE as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
        C2RustUnnamed_25 {
            word: RUSTCONV_C2R_WSTR_2E3983D41EA1.as_ptr() as *const WCHAR,
            token: kWITH as ::core::ffi::c_int,
            no_nl: 0,
            min_version: 0,
        },
    ]
};

#[repr(C)]
pub struct keyword_t {
    pub word: *const u16,
    pub token: i32,
    pub no_nl: BOOL,
    pub min_version: u32,
}

unsafe impl Sync for keyword_t {}

unsafe extern "C" fn lex_error(ctx: *mut parser_ctx_t, hres: HRESULT) -> ::core::ffi::c_int {
    (*ctx).hres = hres;
    (*ctx).lexer_error = TRUE as BOOL;
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn is_identifier_char(c: WCHAR) -> BOOL {
    (iswalnum(c as _) != 0 || c == '$' as WCHAR || c == '_' as WCHAR || c == '\\' as WCHAR) as BOOL
}
unsafe extern "C" fn is_identifier_first_char(c: WCHAR) -> BOOL {
    (iswalpha(c as wint_t) != 0 || c == '$' as WCHAR || c == '_' as WCHAR || c == '\\' as WCHAR) as BOOL
}
unsafe extern "C" fn check_keyword(ctx: *mut parser_ctx_t, word: *const WCHAR, lval: *mut *const WCHAR) -> core::ffi::c_int {
    let mut p1: *const WCHAR = (*ctx).ptr;
    let mut p2: *const WCHAR = word;

    while p1 < (*ctx).end && *p2 != 0 {
        if *p1 != *p2 {
            return *p1 as core::ffi::c_int - *p2 as core::ffi::c_int;
        }
        p1 = p1.offset(1);
        p2 = p2.offset(1);
    }

    if *p2 != 0 || (p1 < (*ctx).end && is_identifier_char(*p1) != 0) {
        return 1;
    }

    if !lval.is_null() {
        *lval = word;
    }
    (*ctx).ptr = p1;
    return 0;
}
unsafe extern "C" fn is_endline(c: WCHAR) -> BOOL {
    if c == '\n' as WCHAR || c == '\r' as WCHAR || c == 0x2028 || c == 0x2029 {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn hex_to_int(c: WCHAR) -> ::core::ffi::c_int {
    let c = c as core::ffi::c_int;
    if '0' as core::ffi::c_int <= c && c <= '9' as core::ffi::c_int {
        return c - '0' as core::ffi::c_int;
    }

    if 'a' as core::ffi::c_int <= c && c <= 'f' as core::ffi::c_int {
        return c - 'a' as core::ffi::c_int + 10;
    }

    if 'A' as core::ffi::c_int <= c && c <= 'F' as core::ffi::c_int {
        return c - 'A' as core::ffi::c_int + 10;
    }

    return -1;
}
unsafe extern "C" fn check_keywords(ctx: *mut parser_ctx_t, lval: *mut *const WCHAR) -> core::ffi::c_int {
    let mut min: core::ffi::c_int = 0;
    let mut max: core::ffi::c_int = (ARRAY_SIZE!(keywords) as core::ffi::c_int) - 1;
    let mut r: core::ffi::c_int;
    let mut i: core::ffi::c_int;

    while min <= max {
        i = (min + max) / 2;

        r = check_keyword(ctx, keywords[i as usize].word, lval);
        if r == 0 {
            if (*(*ctx).script).version < keywords[i as usize].min_version as DWORD {
                (*ctx).ptr = (*ctx)
                    .ptr
                    .offset(-(lstrlenW(keywords[i as usize].word as LPCWSTR) as isize));
                return 0;
            }
            (*ctx).implicit_nl_semicolon = keywords[i as usize].no_nl;
            return keywords[i as usize].token;
        }

        if r > 0 {
            min = i + 1;
        } else {
            max = i - 1;
        }
    }

    0
}
unsafe extern "C" fn skip_html_comment(ctx: *mut parser_ctx_t) -> BOOL {
    if (*ctx).is_html == 0
        || (*ctx).ptr.offset(3 as isize) >= (*ctx).end
        || memcmp(
            (*ctx).ptr as *const core::ffi::c_void,
            RUSTCONV_WSTR_EEA078F18CE7.as_ptr() as *const core::ffi::c_void,
            (core::mem::size_of::<WCHAR>() as size_t).wrapping_mul(4 as size_t),
        ) != 0
    {
        return (FALSE) as BOOL;
    }

    (*ctx).nl = (TRUE as i32);
    while (*ctx).ptr < (*ctx).end && {
        let fresh = (*ctx).ptr;
        (*ctx).ptr = (*ctx).ptr.offset(1);
        is_endline(*fresh) == 0
    } {}

    return (TRUE) as BOOL;
}
unsafe extern "C" fn skip_comment(ctx: *mut parser_ctx_t) -> BOOL {
    if (*ctx).ptr.offset(1 as isize) >= (*ctx).end {
        return (FALSE) as BOOL;
    }
    if *(*ctx).ptr != '/' as WCHAR {
        if *(*ctx).ptr == '@' as WCHAR
            && (*ctx).ptr.offset(2 as isize) < (*ctx).end
            && *(*ctx).ptr.offset(1 as isize) == '*' as WCHAR
            && *(*ctx).ptr.offset(2 as isize) == '/' as WCHAR
        {
            (*ctx).ptr = (*ctx).ptr.offset(3 as isize);
            return (TRUE) as BOOL;
        }
        return (FALSE) as BOOL;
    }
    match *(*ctx).ptr.offset(1 as isize) as i32 {
        42 => {
            (*ctx).ptr = (*ctx).ptr.offset(2 as isize);
            if (*ctx).ptr.offset(2 as isize) < (*ctx).end
                && *(*ctx).ptr == '@' as WCHAR
                && is_identifier_char(*(*ctx).ptr.offset(1 as isize)) != 0
            {
                return (FALSE) as BOOL;
            }
            while (*ctx).ptr.offset(1 as isize) < (*ctx).end
                && (*(*ctx).ptr.offset(0 as isize) != '*' as WCHAR
                    || *(*ctx).ptr.offset(1 as isize) != '/' as WCHAR)
            {
                (*ctx).ptr = (*ctx).ptr.offset(1);
            }
            if *(*ctx).ptr.offset(0 as isize) == '*' as WCHAR
                && *(*ctx).ptr.offset(1 as isize) == '/' as WCHAR
            {
                (*ctx).ptr = (*ctx).ptr.offset(2 as isize);
            } else {
                WARN!(b"unexpected end of file (missing end of comment)\n\0".as_ptr() as PCHAR);
                (*ctx).ptr = (*ctx).end;
            }
        }
        47 => {
            (*ctx).ptr = (*ctx).ptr.offset(2 as isize);
            if (*ctx).ptr.offset(2 as isize) < (*ctx).end
                && *(*ctx).ptr == '@' as WCHAR
                && is_identifier_char(*(*ctx).ptr.offset(1 as isize)) != 0
            {
                return (FALSE) as BOOL;
            }
            while (*ctx).ptr < (*ctx).end && is_endline(*(*ctx).ptr) == 0 {
                (*ctx).ptr = (*ctx).ptr.offset(1);
            }
        }
        _ => return (FALSE as i32),
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn skip_spaces(ctx: *mut parser_ctx_t) -> BOOL {
    while (*ctx).ptr < (*ctx).end
        && (iswspace(*(*ctx).ptr) != 0 || *(*ctx).ptr == 0xFEFF)
    {
        let c = *(*ctx).ptr;
        (*ctx).ptr = (*ctx).ptr.add(1);
        if is_endline(c) != 0 {
            (*ctx).nl = (TRUE as i32);
        }
    }

    ((*ctx).ptr != (*ctx).end) as BOOL
}
#[no_mangle]
pub unsafe extern "C" fn unescape(str: *mut WCHAR, len: *mut size_t) -> BOOL {
    let mut pd: *mut WCHAR;
    let mut p: *mut WCHAR;
    let mut c: WCHAR;
    let end: *mut WCHAR = str.offset(*len as isize);
    let mut i: core::ffi::c_int;

    pd = str;
    p = str;
    while p < end {
        if *p as core::ffi::c_int != '\\' as core::ffi::c_int {
            *pd = *p;
            pd = pd.offset(1);
            p = p.offset(1);
            continue;
        }

        p = p.offset(1);
        if p == end {
            return (FALSE) as BOOL;
        }

        match *p as core::ffi::c_int {
            39 | 34 | 92 => {
                c = *p;
            }
            98 => {
                c = '\u{8}' as core::ffi::c_int as WCHAR;
            }
            116 => {
                c = '\t' as core::ffi::c_int as WCHAR;
            }
            110 => {
                c = '\n' as core::ffi::c_int as WCHAR;
            }
            102 => {
                c = '\u{c}' as core::ffi::c_int as WCHAR;
            }
            114 => {
                c = '\r' as core::ffi::c_int as WCHAR;
            }
            120 => {
                if p.offset(2 as isize) >= end {
                    return (FALSE) as BOOL;
                }
                p = p.offset(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (i << 4) as WCHAR;

                p = p.offset(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (c as core::ffi::c_int + i) as WCHAR;
            }
            117 => {
                if p.offset(4 as isize) >= end {
                    return (FALSE) as BOOL;
                }
                p = p.offset(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (i << 12) as WCHAR;

                p = p.offset(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (c as core::ffi::c_int + (i << 8)) as WCHAR;

                p = p.offset(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (c as core::ffi::c_int + (i << 4)) as WCHAR;

                p = p.offset(1);
                i = hex_to_int(*p);
                if i == -(1) {
                    return (FALSE) as BOOL;
                }
                c = (c as core::ffi::c_int + i) as WCHAR;
            }
            _ => {
                if is_digit(*p) != 0 {
                    let fresh0 = p;
                    p = p.offset(1);
                    c = (*fresh0 as core::ffi::c_int - '0' as core::ffi::c_int) as WCHAR;
                    if p < end && is_digit(*p) != 0 {
                        let fresh1 = p;
                        p = p.offset(1);
                        c = (c as core::ffi::c_int * 8
                            + (*fresh1 as core::ffi::c_int - '0' as core::ffi::c_int))
                            as WCHAR;
                        if p < end && is_digit(*p) != 0 {
                            let fresh2 = p;
                            p = p.offset(1);
                            c = (c as core::ffi::c_int * 8
                                + (*fresh2 as core::ffi::c_int - '0' as core::ffi::c_int))
                                as WCHAR;
                        }
                    }
                    p = p.offset(-1);
                } else {
                    c = *p;
                }
            }
        }

        *pd = c;
        pd = pd.offset(1);
        p = p.offset(1);
    }

    *len = pd.offset_from(str) as size_t;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn parse_identifier(ctx: *mut parser_ctx_t, ret: *mut *const WCHAR) -> ::core::ffi::c_int {
    let ptr: *const WCHAR = (*ctx).ptr;
    (*ctx).ptr = (*ctx).ptr.offset(1);
    let mut wstr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: ::core::ffi::c_int = 0;
    while (*ctx).ptr < (*ctx).end && is_identifier_char(*(*ctx).ptr) != 0 {
        (*ctx).ptr = (*ctx).ptr.offset(1);
    }
    len = (*ctx).ptr.offset_from(ptr) as ::core::ffi::c_int;
    wstr = parser_alloc(
        ctx,
        (((len + 1) as usize).wrapping_mul(::core::mem::size_of::<WCHAR>())) as DWORD,
    ) as *mut WCHAR;
    *ret = wstr;
    memcpy(
        wstr as *mut ::core::ffi::c_void,
        ptr as *const ::core::ffi::c_void,
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    );
    *wstr.offset(len as isize) = 0 as WCHAR;
    return tIdentifier as ::core::ffi::c_int;
}
unsafe extern "C" fn parse_string_literal(ctx: *mut parser_ctx_t, ret: *mut *mut jsstr_t, endch: WCHAR) -> ::core::ffi::c_int {
    (*ctx).ptr = (*ctx).ptr.add(1);
    let ptr: *const WCHAR = (*ctx).ptr;
    let mut ret_str: *const WCHAR = ptr;
    let mut needs_unescape: BOOL = (FALSE) as BOOL;
    let mut unescape_str: *mut WCHAR = core::ptr::null_mut();
    let mut len: size_t = 0;

    while (*ctx).ptr < (*ctx).end && *(*ctx).ptr != endch {
        let cur = (*ctx).ptr;
        (*ctx).ptr = (*ctx).ptr.add(1);
        if *cur == '\\' as WCHAR {
            (*ctx).ptr = (*ctx).ptr.add(1);
            needs_unescape = (TRUE) as BOOL;
        }
    }

    if (*ctx).ptr == (*ctx).end {
        return lex_error(ctx, JS_E_UNTERMINATED_STRING);
    }

    len = (*ctx).ptr.offset_from(ptr) as size_t;
    (*ctx).ptr = (*ctx).ptr.add(1);

    if needs_unescape != 0 {
        unescape_str = parser_alloc(
            ctx,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
        ) as *mut WCHAR;
        ret_str = unescape_str;
        if unescape_str.is_null() {
            return lex_error(ctx, E_OUTOFMEMORY);
        }
        memcpy(
            unescape_str as *mut core::ffi::c_void,
            ptr as *const core::ffi::c_void,
            len.wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        if unescape(unescape_str, &mut len) == 0 {
            WARN!(b"unescape failed\n\0".as_ptr() as PCHAR);
            return lex_error(ctx, E_FAIL);
        }
    }

    *ret = compiler_alloc_string_len((*ctx).compiler as *mut _compiler_ctx_t, ret_str, len as ::core::ffi::c_uint);
    if (*ret).is_null() {
        return lex_error(ctx, E_OUTOFMEMORY);
    }
    tStringLiteral as ::core::ffi::c_int
}
unsafe extern "C" fn new_double_literal(ctx: *mut parser_ctx_t, d: DOUBLE) -> *mut literal_t {
    let ret: *mut literal_t =
        parser_alloc(ctx, core::mem::size_of::<literal_t>() as _) as *mut literal_t;

    (*ret).type_ = LT_DOUBLE;
    (*ret).u.dval = d;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn new_boolean_literal(ctx: *mut parser_ctx_t, bval: BOOL) -> *mut literal_t {
    let mut ret: *mut literal_t =
        parser_alloc(ctx, ::core::mem::size_of::<literal_t>() as DWORD) as *mut literal_t;

    (*ret).type_ = LT_BOOL;
    (*ret).u.bval = bval;

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn parse_decimal(iter: *mut *const WCHAR, end: *const WCHAR, ret: *mut ::core::ffi::c_double) -> HRESULT {
    let mut ptr: *const WCHAR = *iter;
    let mut d: LONGLONG = 0;
    let mut hlp: LONGLONG = 0;
    let mut exp: i32 = 0;

    while ptr < end && is_digit(*ptr) != 0 {
        let fresh = ptr;
        ptr = ptr.add(1);
        hlp = d * 10 + *fresh as LONGLONG - '0' as LONGLONG;
        if d > (MAXLONGLONG as LONGLONG) / 10 || hlp < 0 {
            exp += 1;
            break;
        } else {
            d = hlp;
        }
    }
    while ptr < end && is_digit(*ptr) != 0 {
        exp += 1;
        ptr = ptr.add(1);
    }

    if *ptr == '.' as WCHAR {
        ptr = ptr.add(1);

        while ptr < end && is_digit(*ptr) != 0 {
            let fresh = ptr;
            ptr = ptr.add(1);
            hlp = d * 10 + *fresh as LONGLONG - '0' as LONGLONG;
            if d > (MAXLONGLONG as LONGLONG) / 10 || hlp < 0 {
                break;
            }
            d = hlp;
            exp -= 1;
        }
        while ptr < end && is_digit(*ptr) != 0 {
            ptr = ptr.add(1);
        }
    }

    if ptr < end && (*ptr == 'e' as WCHAR || *ptr == 'E' as WCHAR) {
        let mut sign: i32 = 1;
        let mut e: i32 = 0;

        ptr = ptr.add(1);
        if ptr < end {
            if *ptr == '+' as WCHAR {
                ptr = ptr.add(1);
            } else if *ptr == '-' as WCHAR {
                sign = -1;
                ptr = ptr.add(1);
            } else if is_digit(*ptr) == 0 {
                WARN!("Expected exponent part\n");
                return E_FAIL;
            }
        }

        if ptr == end {
            WARN!("unexpected end of file\n");
            return E_FAIL;
        }

        while ptr < end && is_digit(*ptr) != 0 {
            let overflow = (e) as u32 > INT_MAX / 10 || {
                let fresh = ptr;
                ptr = ptr.add(1);
                e = e * 10 + *fresh as i32 - '0' as i32;
                e < 0
            };
            if overflow {
                e = (INT_MAX as i32);
            }
        }
        e *= sign;

        if exp < 0 && e < 0 && e + exp > 0 {
            exp = INT_MIN;
        } else if exp > 0 && e > 0 && e + exp < 0 {
            exp = (INT_MAX as i32);
        } else {
            exp += e;
        }
    }

    if is_identifier_char(*ptr) != 0 {
        WARN!("wrong char after zero\n");
        return JS_E_MISSING_SEMICOLON;
    }

    *ret = if exp >= 0 {
        d as DOUBLE * pow(10 as DOUBLE, exp as DOUBLE)
    } else {
        d as DOUBLE / pow(10 as DOUBLE, (-exp) as DOUBLE)
    };
    *iter = ptr;
    return S_OK;
}
unsafe extern "C" fn parse_numeric_literal(ctx: *mut parser_ctx_t, ret: *mut DOUBLE) -> BOOL {
    let hres: HRESULT;
    if *(*ctx).ptr == '0' as WCHAR {
        (*ctx).ptr = (*ctx).ptr.add(1);

        if *(*ctx).ptr == 'x' as WCHAR || *(*ctx).ptr == 'X' as WCHAR {
            let mut r: DOUBLE = 0.0;
            let mut d: core::ffi::c_int = 0;
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr == (*ctx).end {
                ERR!(b"unexpected end of file\n\0".as_ptr() as PCHAR);
                return (FALSE) as BOOL;
            }

            while (*ctx).ptr < (*ctx).end && {
                d = hex_to_int(*(*ctx).ptr);
                d != -1
            } {
                r = r * 16 as DOUBLE + d as DOUBLE;
                (*ctx).ptr = (*ctx).ptr.add(1);
            }

            if (*ctx).ptr < (*ctx).end && is_identifier_char(*(*ctx).ptr) != 0 {
                WARN!(b"unexpected identifier char\n\0".as_ptr() as PCHAR);
                lex_error(ctx, JS_E_MISSING_SEMICOLON);
                return (FALSE) as BOOL;
            }

            *ret = r;
            return (TRUE) as BOOL;
        }

        if is_digit(*(*ctx).ptr) != 0 {
            let mut base: core::ffi::c_uint = 8;
            let mut ptr: *const WCHAR;
            let mut val: DOUBLE = 0.0;

            ptr = (*ctx).ptr;
            while ptr < (*ctx).end && is_digit(*ptr) != 0 {
                if *ptr > '7' as WCHAR {
                    base = 10;
                    break;
                }
                ptr = ptr.add(1);
            }

            loop {
                val = val * base as DOUBLE + (*(*ctx).ptr as core::ffi::c_int) as DOUBLE
                    - ('0' as core::ffi::c_int) as DOUBLE;
                (*ctx).ptr = (*ctx).ptr.add(1);
                if !((*ctx).ptr < (*ctx).end && is_digit(*(*ctx).ptr) != 0) {
                    break;
                }
            }

            if (*ctx).ptr < (*ctx).end
                && (is_identifier_char(*(*ctx).ptr) != 0 || *(*ctx).ptr == '.' as WCHAR)
            {
                WARN!(
                    b"wrong char after octal literal: '%c'\n\0".as_ptr() as PCHAR,
                    *(*ctx).ptr as core::ffi::c_int,
                );
                lex_error(ctx, JS_E_MISSING_SEMICOLON);
                return (FALSE) as BOOL;
            }

            *ret = val;
            return (TRUE) as BOOL;
        }

        if is_identifier_char(*(*ctx).ptr) != 0 {
            WARN!(b"wrong char after zero\n\0".as_ptr() as PCHAR);
            lex_error(ctx, JS_E_MISSING_SEMICOLON);
            return (FALSE) as BOOL;
        }
    }

    hres = parse_decimal(&mut (*ctx).ptr, (*ctx).end, ret);
    if hres < 0 {
        lex_error(ctx, hres);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
unsafe extern "C" fn next_token(ctx: *mut parser_ctx_t, loc: *mut ::core::ffi::c_uint, lval: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    loop {
        if skip_spaces(ctx) == 0 {
            *loc = (*ctx).ptr.offset_from((*ctx).begin) as ::core::ffi::c_uint;
            return 0;
        }
        if !(skip_comment(ctx) != 0 || skip_html_comment(ctx) != 0) {
            break;
        }
    }
    *loc = (*ctx).ptr.offset_from((*ctx).begin) as ::core::ffi::c_uint;

    if (*ctx).implicit_nl_semicolon != 0 {
        if (*ctx).nl != 0 {
            return ';' as ::core::ffi::c_int;
        }
        (*ctx).implicit_nl_semicolon = (FALSE as i32);
    }

    if iswalpha((*(*ctx).ptr as ::core::ffi::c_int) as u16) != 0 {
        let ret: ::core::ffi::c_int = check_keywords(ctx, lval as *mut *const WCHAR);
        if ret != 0 {
            return ret;
        }
        return parse_identifier(ctx, lval as *mut *const WCHAR);
    }

    if is_digit(*(*ctx).ptr) != 0 {
        let mut n: DOUBLE = 0.0;

        if parse_numeric_literal(ctx, &raw mut n) == 0 {
            return -1;
        }

        *(lval as *mut *mut literal_t) = new_double_literal(ctx, n);
        return tNumericLiteral as ::core::ffi::c_int;
    }

    match *(*ctx).ptr as ::core::ffi::c_int {
        123 | 125 | 40 | 41 | 91 | 93 | 59 | 44 | 126 | 63 => {
            let p = (*ctx).ptr;
            (*ctx).ptr = (*ctx).ptr.add(1);
            return *p as ::core::ffi::c_int;
        }
        46 => {
            if (*ctx).ptr.add(1) < (*ctx).end
                && is_digit(*(*ctx).ptr.add(1)) != 0
            {
                let mut n: DOUBLE = 0.0;
                let mut hres: HRESULT = 0;
                hres = parse_decimal(&raw mut (*ctx).ptr, (*ctx).end, &raw mut n);
                if hres < 0 {
                    lex_error(ctx, hres);
                    return -1;
                }
                *(lval as *mut *mut literal_t) = new_double_literal(ctx, n);
                return tNumericLiteral as ::core::ffi::c_int;
            }
            (*ctx).ptr = (*ctx).ptr.add(1);
            return '.' as ::core::ffi::c_int;
        }
        60 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr == (*ctx).end {
                *(lval as *mut ::core::ffi::c_int) = (EXPR_LESS) as i32;
                return tRelOper as ::core::ffi::c_int;
            }
            match *(*ctx).ptr as ::core::ffi::c_int {
                61 => {
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    *(lval as *mut ::core::ffi::c_int) = (EXPR_LESSEQ) as i32;
                    return tRelOper as ::core::ffi::c_int;
                }
                60 => {
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == '=' as WCHAR {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNLSHIFT) as i32;
                        return tAssignOper as ::core::ffi::c_int;
                    }
                    *(lval as *mut ::core::ffi::c_int) = (EXPR_LSHIFT) as i32;
                    return tShiftOper as ::core::ffi::c_int;
                }
                _ => {
                    *(lval as *mut ::core::ffi::c_int) = (EXPR_LESS) as i32;
                    return tRelOper as ::core::ffi::c_int;
                }
            }
        }
        62 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr == (*ctx).end {
                *(lval as *mut ::core::ffi::c_int) = (EXPR_GREATER) as i32;
                return tRelOper as ::core::ffi::c_int;
            }
            match *(*ctx).ptr as ::core::ffi::c_int {
                61 => {
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    *(lval as *mut ::core::ffi::c_int) = (EXPR_GREATEREQ) as i32;
                    return tRelOper as ::core::ffi::c_int;
                }
                62 => {
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    if (*ctx).ptr < (*ctx).end {
                        if *(*ctx).ptr == '=' as WCHAR {
                            (*ctx).ptr = (*ctx).ptr.add(1);
                            *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNRSHIFT) as i32;
                            return tAssignOper as ::core::ffi::c_int;
                        }
                        if *(*ctx).ptr == '>' as WCHAR {
                            (*ctx).ptr = (*ctx).ptr.add(1);
                            if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == '=' as WCHAR {
                                (*ctx).ptr = (*ctx).ptr.add(1);
                                *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNRRSHIFT) as i32;
                                return tAssignOper as ::core::ffi::c_int;
                            }
                            *(lval as *mut ::core::ffi::c_int) = (EXPR_RRSHIFT) as i32;
                            return tRelOper as ::core::ffi::c_int;
                        }
                    }
                    *(lval as *mut ::core::ffi::c_int) = (EXPR_RSHIFT) as i32;
                    return tShiftOper as ::core::ffi::c_int;
                }
                _ => {
                    *(lval as *mut ::core::ffi::c_int) = (EXPR_GREATER) as i32;
                    return tRelOper as ::core::ffi::c_int;
                }
            }
        }
        43 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end {
                match *(*ctx).ptr as ::core::ffi::c_int {
                    43 => {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        return tINC as ::core::ffi::c_int;
                    }
                    61 => {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNADD) as i32;
                        return tAssignOper as ::core::ffi::c_int;
                    }
                    _ => {}
                }
            }
            return '+' as ::core::ffi::c_int;
        }
        45 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end {
                match *(*ctx).ptr as ::core::ffi::c_int {
                    45 => {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        if (*ctx).is_html != 0
                            && (*ctx).nl != 0
                            && (*ctx).ptr < (*ctx).end
                            && *(*ctx).ptr == '>' as WCHAR
                        {
                            (*ctx).ptr = (*ctx).ptr.add(1);
                            return tHTMLCOMMENT as ::core::ffi::c_int;
                        }
                        return tDEC as ::core::ffi::c_int;
                    }
                    61 => {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNSUB) as i32;
                        return tAssignOper as ::core::ffi::c_int;
                    }
                    _ => {}
                }
            }
            return '-' as ::core::ffi::c_int;
        }
        42 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == '=' as WCHAR {
                (*ctx).ptr = (*ctx).ptr.add(1);
                *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNMUL) as i32;
                return tAssignOper as ::core::ffi::c_int;
            }
            return '*' as ::core::ffi::c_int;
        }
        37 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == '=' as WCHAR {
                (*ctx).ptr = (*ctx).ptr.add(1);
                *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNMOD) as i32;
                return tAssignOper as ::core::ffi::c_int;
            }
            return '%' as ::core::ffi::c_int;
        }
        38 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end {
                match *(*ctx).ptr as ::core::ffi::c_int {
                    61 => {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNAND) as i32;
                        return tAssignOper as ::core::ffi::c_int;
                    }
                    38 => {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        return tANDAND as ::core::ffi::c_int;
                    }
                    _ => {}
                }
            }
            return '&' as ::core::ffi::c_int;
        }
        124 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end {
                match *(*ctx).ptr as ::core::ffi::c_int {
                    61 => {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNOR) as i32;
                        return tAssignOper as ::core::ffi::c_int;
                    }
                    124 => {
                        (*ctx).ptr = (*ctx).ptr.add(1);
                        return tOROR as ::core::ffi::c_int;
                    }
                    _ => {}
                }
            }
            return '|' as ::core::ffi::c_int;
        }
        94 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == '=' as WCHAR {
                (*ctx).ptr = (*ctx).ptr.add(1);
                *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNXOR) as i32;
                return tAssignOper as ::core::ffi::c_int;
            }
            return '^' as ::core::ffi::c_int;
        }
        33 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == '=' as WCHAR {
                (*ctx).ptr = (*ctx).ptr.add(1);
                if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == '=' as WCHAR {
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    *(lval as *mut ::core::ffi::c_int) = (EXPR_NOTEQEQ) as i32;
                    return tEqOper as ::core::ffi::c_int;
                }
                *(lval as *mut ::core::ffi::c_int) = (EXPR_NOTEQ) as i32;
                return tEqOper as ::core::ffi::c_int;
            }
            return '!' as ::core::ffi::c_int;
        }
        61 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == '=' as WCHAR {
                (*ctx).ptr = (*ctx).ptr.add(1);
                if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == '=' as WCHAR {
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    *(lval as *mut ::core::ffi::c_int) = (EXPR_EQEQ) as i32;
                    return tEqOper as ::core::ffi::c_int;
                }
                *(lval as *mut ::core::ffi::c_int) = (EXPR_EQ) as i32;
                return tEqOper as ::core::ffi::c_int;
            }
            return '=' as ::core::ffi::c_int;
        }
        47 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end {
                if *(*ctx).ptr == '=' as WCHAR {
                    (*ctx).ptr = (*ctx).ptr.add(1);
                    *(lval as *mut ::core::ffi::c_int) = (EXPR_ASSIGNDIV) as i32;
                    return kDIVEQ as ::core::ffi::c_int;
                }
            }
            return '/' as ::core::ffi::c_int;
        }
        58 => {
            (*ctx).ptr = (*ctx).ptr.add(1);
            if (*ctx).ptr < (*ctx).end && *(*ctx).ptr == ':' as WCHAR {
                (*ctx).ptr = (*ctx).ptr.add(1);
                return kDCOL as ::core::ffi::c_int;
            }
            return ':' as ::core::ffi::c_int;
        }
        34 | 39 => {
            return parse_string_literal(ctx, lval as *mut *mut jsstr_t, *(*ctx).ptr);
        }
        95 | 36 => {
            return parse_identifier(ctx, lval as *mut *const WCHAR);
        }
        64 => return '@' as ::core::ffi::c_int,
        _ => {}
    }

    WARN!(
        b"unexpected char '%c' %d\n\0".as_ptr() as PCHAR,
        *(*ctx).ptr as ::core::ffi::c_int,
        *(*ctx).ptr as ::core::ffi::c_int,
    );
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn release_cc(cc: *mut cc_ctx_t) {
    let mut iter: *mut cc_var_t;
    let mut next: *mut cc_var_t;
    iter = (*cc).vars;
    while !iter.is_null() {
        next = (*iter).next;
        free(iter as *mut core::ffi::c_void);
        iter = next;
    }
    free(cc as *mut core::ffi::c_void);
}
unsafe extern "C" fn new_cc_var(cc: *mut cc_ctx_t, name: *const WCHAR, mut len: i32, v: ccval_t) -> BOOL {
    let mut new_v: *mut cc_var_t = core::ptr::null_mut();

    if len == -1 {
        len = lstrlenW(name as LPCWSTR);
    }

    new_v = malloc(
        core::mem::size_of::<cc_var_t>()
            + ((len + 1) as usize) * core::mem::size_of::<WCHAR>(),
    ) as *mut cc_var_t;
    if new_v.is_null() {
        return (FALSE) as BOOL;
    }

    (*new_v).val = v;
    memcpy(
        core::ptr::addr_of_mut!((*new_v).name) as *mut core::ffi::c_void,
        name as *const core::ffi::c_void,
        ((len + 1) as usize) * core::mem::size_of::<WCHAR>(),
    );
    (*new_v).name_len = len as core::ffi::c_uint;
    (*new_v).next = (*cc).vars;
    (*cc).vars = new_v;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn find_cc_var(cc: *mut cc_ctx_t, name: *const WCHAR, name_len: ::core::ffi::c_uint) -> *mut cc_var_t {
    let mut iter: *mut cc_var_t = (*cc).vars;
    while !iter.is_null() {
        if (*iter).name_len == name_len
            && memcmp(
                core::ptr::addr_of_mut!((*iter).name) as *const ::core::ffi::c_void,
                name as *const ::core::ffi::c_void,
                (name_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) == 0
        {
            return iter;
        }
        iter = (*iter).next;
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn init_cc(ctx: *mut parser_ctx_t) -> BOOL {
    let mut cc: *mut cc_ctx_t = core::ptr::null_mut::<cc_ctx_t>();

    if !(*(*ctx).script).cc.is_null() {
        return (TRUE) as BOOL;
    }

    cc = malloc(core::mem::size_of::<cc_ctx_t>() as size_t) as *mut cc_ctx_t;
    if cc.is_null() {
        lex_error(ctx, E_OUTOFMEMORY);
        return (FALSE) as BOOL;
    }

    (*cc).vars = core::ptr::null_mut::<cc_var_t>();

    if new_cc_var(cc, RUSTCONV_WSTR_A550C7FCAEF4.as_ptr(), -1, ccval_bool(TRUE)) == 0
        || new_cc_var(
            cc,
            if core::mem::size_of::<*mut core::ffi::c_void>() == 8 as usize {
                RUSTCONV_WSTR_29BCD9CC0DF1.as_ptr()
            } else {
                RUSTCONV_WSTR_4B3598164B2E.as_ptr()
            },
            -1,
            ccval_bool(TRUE),
        ) == 0
        || new_cc_var(
            cc,
            if core::mem::size_of::<*mut core::ffi::c_void>() == 8 as usize {
                RUSTCONV_WSTR_FCF7EB4640F9.as_ptr()
            } else {
                RUSTCONV_WSTR_F34BEDA28F50.as_ptr()
            },
            -1,
            ccval_bool(TRUE),
        ) == 0
        || new_cc_var(
            cc,
            RUSTCONV_WSTR_64F1CCC39BD7.as_ptr(),
            -1,
            ccval_num((JSCRIPT_MAJOR_VERSION as DOUBLE) + (JSCRIPT_MINOR_VERSION as DOUBLE) / 10.0),
        ) == 0
        || new_cc_var(
            cc,
            RUSTCONV_WSTR_168736FB7B51.as_ptr(),
            -1,
            ccval_num(JSCRIPT_BUILD_VERSION as DOUBLE),
        ) == 0
    {
        release_cc(cc);
        lex_error(ctx, E_OUTOFMEMORY);
        return (FALSE) as BOOL;
    }

    (*(*ctx).script).cc = cc;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn parse_cc_identifier(ctx: *mut parser_ctx_t, ret: *mut *const WCHAR, ret_len: *mut ::core::ffi::c_uint) -> BOOL {
    if *(*ctx).ptr != '@' as WCHAR {
        lex_error(ctx, JS_E_EXPECTED_AT);
        return (FALSE) as BOOL;
    }

    (*ctx).ptr = (*ctx).ptr.add(1);
    if is_identifier_first_char(*(*ctx).ptr) == 0 {
        lex_error(ctx, JS_E_EXPECTED_IDENTIFIER);
        return (FALSE) as BOOL;
    }

    *ret = (*ctx).ptr;
    loop {
        (*ctx).ptr = (*ctx).ptr.add(1);
        if !((*ctx).ptr < (*ctx).end && is_identifier_char(*(*ctx).ptr) != 0) {
            break;
        }
    }
    *ret_len = (*ctx).ptr.offset_from(*ret) as ::core::ffi::c_uint;
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn try_parse_ccval(ctx: *mut parser_ctx_t, r: *mut ccval_t) -> core::ffi::c_int {
    if skip_spaces(ctx) == 0 {
        return -1;
    }

    if is_digit(*(*ctx).ptr) != 0 {
        let mut n: DOUBLE = 0.0;

        if parse_numeric_literal(ctx, &mut n) == 0 {
            return -1;
        }

        *r = ccval_num(n);
        return 1;
    }

    if *(*ctx).ptr == '@' as WCHAR {
        let mut ident: *const WCHAR = core::ptr::null();
        let mut ident_len: ::core::ffi::c_uint = 0;
        let mut cc_var: *mut cc_var_t = core::ptr::null_mut();

        if parse_cc_identifier(ctx, &mut ident, &mut ident_len) == 0 {
            return -1;
        }

        cc_var = find_cc_var((*(*ctx).script).cc, ident, ident_len);
        *r = if !cc_var.is_null() {
            (*cc_var).val
        } else {
            ccval_num(NAN)
        };
        return 1;
    }

    if check_keyword(ctx, RUSTCONV_WSTR_CD28B1A69262.as_ptr(), core::ptr::null_mut()) == 0 {
        *r = ccval_bool(TRUE);
        return 1;
    }

    if check_keyword(ctx, RUSTCONV_WSTR_44C8518BCAAF.as_ptr(), core::ptr::null_mut()) == 0 {
        *r = ccval_bool(FALSE);
        return 1;
    }

    0
}
unsafe extern "C" fn skip_code(ctx: *mut parser_ctx_t, exec_else: BOOL) -> core::ffi::c_int {
    let mut if_depth: core::ffi::c_int = 1;
    let mut ptr: *const WCHAR;

    while 1 != 0 {
        ptr = wcschr((*ctx).ptr, '@' as WCHAR) as *const WCHAR;
        if ptr.is_null() {
            WARN!(b"No @end\n\0".as_ptr() as PCHAR);
            return lex_error(ctx, JS_E_EXPECTED_CCEND);
        }
        (*ctx).ptr = ptr.offset(1 as isize);

        if check_keyword(ctx, RUSTCONV_WSTR_4AC749315A07.as_ptr(), core::ptr::null_mut()) == 0 {
            if_depth -= 1;
            if if_depth != 0 {
                continue;
            }
            return 0;
        }

        if exec_else != 0
            && check_keyword(ctx, RUSTCONV_WSTR_6CC287BD3F9B.as_ptr(), core::ptr::null_mut()) == 0
        {
            if if_depth > 1 {
                continue;
            }

            if skip_spaces(ctx) == 0 || *(*ctx).ptr as core::ffi::c_int != '(' as core::ffi::c_int {
                return lex_error(ctx, JS_E_MISSING_LBRACKET);
            }

            if parse_cc_expr(ctx) == 0 {
                return -1;
            }

            if get_ccbool((*ctx).ccval) == 0 {
                continue;
            }

            (*ctx).cc_if_depth = (*ctx).cc_if_depth.wrapping_add(1);
            return 0;
        }

        if exec_else != 0
            && check_keyword(ctx, RUSTCONV_WSTR_77E06161B906.as_ptr(), core::ptr::null_mut()) == 0
        {
            if if_depth > 1 {
                continue;
            }

            (*ctx).cc_if_depth = (*ctx).cc_if_depth.wrapping_add(1);
            return 0;
        }

        if check_keyword(ctx, RUSTCONV_WSTR_B33584180CB3.as_ptr(), core::ptr::null_mut()) == 0 {
            if_depth += 1;
            continue;
        }

        (*ctx).ptr = (*ctx).ptr.offset(1);
    }

    0
}
unsafe extern "C" fn cc_token(ctx: *mut parser_ctx_t, lval: *mut core::ffi::c_void) -> core::ffi::c_int {
    let mut id_len: core::ffi::c_uint = 0;
    let mut var: *mut cc_var_t = core::ptr::null_mut();

    (*ctx).ptr = (*ctx).ptr.add(1);

    if check_keyword(ctx, RUSTCONV_WSTR_F12387426622.as_ptr(), core::ptr::null_mut()) == 0 {
        return if init_cc(ctx) != 0 {
            0
        } else {
            -1
        };
    }

    if check_keyword(ctx, RUSTCONV_WSTR_FCABAF3CA758.as_ptr(), core::ptr::null_mut()) == 0 {
        let mut ident: *const WCHAR = core::ptr::null();
        let mut ident_len: core::ffi::c_uint = 0;

        if init_cc(ctx) == 0 {
            return -1;
        }

        if skip_spaces(ctx) == 0 {
            return lex_error(ctx, JS_E_EXPECTED_AT);
        }

        if parse_cc_identifier(ctx, &mut ident as *mut *const WCHAR, &mut ident_len as *mut core::ffi::c_uint) == 0 {
            return -1;
        }

        if skip_spaces(ctx) == 0 || *(*ctx).ptr as core::ffi::c_int != '=' as core::ffi::c_int {
            return lex_error(ctx, JS_E_EXPECTED_ASSIGN);
        }
        (*ctx).ptr = (*ctx).ptr.add(1);

        if parse_cc_expr(ctx) == 0 {
            WARN!(b"parsing CC expression failed\n\0".as_ptr() as *const core::ffi::c_char);
            return -1;
        }

        var = find_cc_var((*(*ctx).script).cc, ident, ident_len);
        if !var.is_null() {
            (*var).val = (*ctx).ccval;
        } else if new_cc_var((*(*ctx).script).cc, ident, ident_len as core::ffi::c_int, (*ctx).ccval) == 0 {
            return lex_error(ctx, E_OUTOFMEMORY);
        }

        return 0;
    }

    if check_keyword(ctx, RUSTCONV_WSTR_B33584180CB3.as_ptr(), core::ptr::null_mut()) == 0 {
        if init_cc(ctx) == 0 {
            return -1;
        }

        if skip_spaces(ctx) == 0 || *(*ctx).ptr as core::ffi::c_int != '(' as core::ffi::c_int {
            return lex_error(ctx, JS_E_MISSING_LBRACKET);
        }

        if parse_cc_expr(ctx) == 0 {
            return -1;
        }

        if get_ccbool((*ctx).ccval) != 0 {
            (*ctx).cc_if_depth = (*ctx).cc_if_depth.wrapping_add(1);
            return 0;
        }

        return skip_code(ctx, (TRUE) as BOOL);
    }

    if check_keyword(ctx, RUSTCONV_WSTR_6CC287BD3F9B.as_ptr(), core::ptr::null_mut()) == 0
        || check_keyword(ctx, RUSTCONV_WSTR_77E06161B906.as_ptr(), core::ptr::null_mut()) == 0
    {
        if (*ctx).cc_if_depth == 0 {
            return lex_error(ctx, JS_E_SYNTAX);
        }

        return skip_code(ctx, (FALSE) as BOOL);
    }

    if check_keyword(ctx, RUSTCONV_WSTR_4AC749315A07.as_ptr(), core::ptr::null_mut()) == 0 {
        if (*ctx).cc_if_depth == 0 {
            return lex_error(ctx, JS_E_SYNTAX);
        }

        (*ctx).cc_if_depth = (*ctx).cc_if_depth.wrapping_sub(1);
        return 0;
    }

    if (*(*ctx).script).cc.is_null() {
        return lex_error(ctx, JS_E_DISABLED_CC);
    }

    while (*ctx).ptr.add(id_len as usize) < (*ctx).end
        && is_identifier_char(*(*ctx).ptr.add(id_len as usize)) != 0
    {
        id_len = id_len.wrapping_add(1);
    }
    if id_len == 0 {
        return '@' as core::ffi::c_int;
    }

    var = find_cc_var((*(*ctx).script).cc, (*ctx).ptr, id_len);
    (*ctx).ptr = (*ctx).ptr.add(id_len as usize);
    if var.is_null() || (*var).val.is_num != 0 {
        *(lval as *mut *mut literal_t) = new_double_literal(
            ctx,
            if !var.is_null() {
                (*var).val.u.n
            } else {
                NAN
            },
        );
        return tNumericLiteral as core::ffi::c_int;
    }

    *(lval as *mut *mut literal_t) = new_boolean_literal(ctx, (*var).val.u.b);
    return tBooleanLiteral as core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn parser_lex(lval: *mut core::ffi::c_void, loc: *mut core::ffi::c_uint, ctx: *mut parser_ctx_t) -> core::ffi::c_int {
    let mut ret: core::ffi::c_int = 0;
    (*ctx).nl = (((*ctx).ptr == (*ctx).begin) as core::ffi::c_int) as BOOL;
    loop {
        ret = next_token(ctx, loc, lval);
        if !(ret == '@' as core::ffi::c_int && {
            ret = cc_token(ctx, lval);
            ret == 0
        }) {
            break;
        }
    }
    ret
}
#[no_mangle]
pub unsafe extern "C" fn parse_regexp(ctx: *mut parser_ctx_t) -> *mut literal_t {
    let mut re: *const WCHAR = core::ptr::null();
    let mut flags_ptr: *const WCHAR = core::ptr::null();
    let mut in_class: BOOL = (FALSE) as BOOL;
    let mut re_len: DWORD = 0;
    let mut flags: DWORD = 0;
    let mut ret: *mut literal_t = core::ptr::null_mut();

    loop {
        (*ctx).ptr = (*ctx).ptr.offset(-1);
        if *(*ctx).ptr == '/' as WCHAR {
            break;
        }
    }

    (*ctx).ptr = (*ctx).ptr.offset(1);
    re = (*ctx).ptr;
    while (*ctx).ptr < (*ctx).end {
        if *(*ctx).ptr == '\\' as WCHAR {
            (*ctx).ptr = (*ctx).ptr.offset(1);
            if (*ctx).ptr == (*ctx).end {
                break;
            }
        } else if in_class != 0 {
            if *(*ctx).ptr == '\n' as WCHAR {
                break;
            }
            if *(*ctx).ptr == ']' as WCHAR {
                in_class = (FALSE) as BOOL;
            }
        } else {
            if *(*ctx).ptr == '/' as WCHAR {
                break;
            }
            if *(*ctx).ptr == '[' as WCHAR {
                in_class = (TRUE) as BOOL;
            }
        }
        (*ctx).ptr = (*ctx).ptr.offset(1);
    }

    if (*ctx).ptr == (*ctx).end || *(*ctx).ptr != '/' as WCHAR {
        WARN!(b"pre-parsing failed\n\0".as_ptr() as *const ::core::ffi::c_char);
        (*ctx).hres = JS_E_SYNTAX;
        return core::ptr::null_mut();
    }

    re_len = (*ctx).ptr.offset_from(re) as DWORD;

    (*ctx).ptr = (*ctx).ptr.offset(1);
    flags_ptr = (*ctx).ptr;
    while (*ctx).ptr < (*ctx).end && iswalnum(*(*ctx).ptr as _) != 0 {
        (*ctx).ptr = (*ctx).ptr.offset(1);
    }

    (*ctx).hres = parse_regexp_flags(
        flags_ptr,
        (*ctx).ptr.offset_from(flags_ptr) as DWORD,
        &mut flags,
    );
    if (*ctx).hres < 0 {
        return core::ptr::null_mut();
    }

    ret = parser_alloc(ctx, core::mem::size_of::<literal_t>() as DWORD) as *mut literal_t;
    (*ret).type_ = LT_REGEXP;
    (*ret).u.regexp.str_ = compiler_alloc_string_len((*ctx).compiler as *mut _compiler_ctx_t, re, re_len as _);
    (*ret).u.regexp.flags = flags;
    ret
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
// #include <limits.h>
// #include <math.h>
//
// #include "jscript.h"
// #include "activscp.h"
// #include "objsafe.h"
// #include "engine.h"
// #include "parser.h"
//
// #include "parser.tab.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// static const struct {
//     const WCHAR *word;
//     int token;
//     BOOL no_nl;
//     unsigned min_version;
// } keywords[] = {
//     {L"break",       kBREAK,       TRUE},
//     {L"case",        kCASE},
//     {L"catch",       kCATCH},
//     {L"const",       kCONST},
//     {L"continue",    kCONTINUE,    TRUE},
//     {L"default",     kDEFAULT},
//     {L"delete",      kDELETE},
//     {L"do",          kDO},
//     {L"else",        kELSE},
//     {L"false",       kFALSE},
//     {L"finally",     kFINALLY},
//     {L"for",         kFOR},
//     {L"function",    kFUNCTION},
//     {L"get",         kGET,         FALSE, SCRIPTLANGUAGEVERSION_ES5},
//     {L"if",          kIF},
//     {L"in",          kIN},
//     {L"instanceof",  kINSTANCEOF},
//     {L"let",         kLET,         FALSE, SCRIPTLANGUAGEVERSION_ES5},
//     {L"new",         kNEW},
//     {L"null",        kNULL},
//     {L"return",      kRETURN,      TRUE},
//     {L"set",         kSET,         FALSE, SCRIPTLANGUAGEVERSION_ES5},
//     {L"switch",      kSWITCH},
//     {L"this",        kTHIS},
//     {L"throw",       kTHROW},
//     {L"true",        kTRUE},
//     {L"try",         kTRY},
//     {L"typeof",      kTYPEOF},
//     {L"var",         kVAR},
//     {L"void",        kVOID},
//     {L"while",       kWHILE},
//     {L"with",        kWITH}
// };
//
// static int lex_error(parser_ctx_t *ctx, HRESULT hres)
// {
//     ctx->hres = hres;
//     ctx->lexer_error = TRUE;
//     return -1;
// }
//
// /* ECMA-262 3rd Edition    7.6 */
// BOOL is_identifier_char(WCHAR c)
// {
//     return iswalnum(c) || c == '$' || c == '_' || c == '\\';
// }
//
// static BOOL is_identifier_first_char(WCHAR c)
// {
//     return iswalpha(c) || c == '$' || c == '_' || c == '\\';
// }
//
// static int check_keyword(parser_ctx_t *ctx, const WCHAR *word, const WCHAR **lval)
// {
//     const WCHAR *p1 = ctx->ptr;
//     const WCHAR *p2 = word;
//
//     while(p1 < ctx->end && *p2) {
//         if(*p1 != *p2)
//             return *p1 - *p2;
//         p1++;
//         p2++;
//     }
//
//     if(*p2 || (p1 < ctx->end && is_identifier_char(*p1)))
//         return 1;
//
//     if(lval)
//         *lval = word;
//     ctx->ptr = p1;
//     return 0;
// }
//
// /* ECMA-262 3rd Edition    7.3 */
// static BOOL is_endline(WCHAR c)
// {
//     return c == '\n' || c == '\r' || c == 0x2028 || c == 0x2029;
// }
//
// int hex_to_int(WCHAR c)
// {
//     if('0' <= c && c <= '9')
//         return c-'0';
//
//     if('a' <= c && c <= 'f')
//         return c-'a'+10;
//
//     if('A' <= c && c <= 'F')
//         return c-'A'+10;
//
//     return -1;
// }
//
// static int check_keywords(parser_ctx_t *ctx, const WCHAR **lval)
// {
//     int min = 0, max = ARRAY_SIZE(keywords)-1, r, i;
//
//     while(min <= max) {
//         i = (min+max)/2;
//
//         r = check_keyword(ctx, keywords[i].word, lval);
//         if(!r) {
//             if(ctx->script->version < keywords[i].min_version) {
//                 TRACE("ignoring keyword %s in incompatible mode\n",
//                       debugstr_w(keywords[i].word));
//                 ctx->ptr -= lstrlenW(keywords[i].word);
//                 return 0;
//             }
//             ctx->implicit_nl_semicolon = keywords[i].no_nl;
//             return keywords[i].token;
//         }
//
//         if(r > 0)
//             min = i+1;
//         else
//             max = i-1;
//     }
//
//     return 0;
// }
//
// static BOOL skip_html_comment(parser_ctx_t *ctx)
// {
//     if(!ctx->is_html || ctx->ptr+3 >= ctx->end ||
//         memcmp(ctx->ptr, L"<!--", sizeof(WCHAR)*4))
//         return FALSE;
//
//     ctx->nl = TRUE;
//     while(ctx->ptr < ctx->end && !is_endline(*ctx->ptr++));
//
//     return TRUE;
// }
//
// static BOOL skip_comment(parser_ctx_t *ctx)
// {
//     if(ctx->ptr+1 >= ctx->end)
//         return FALSE;
//
//     if(*ctx->ptr != '/') {
//         if(*ctx->ptr == '@' && ctx->ptr+2 < ctx->end && ctx->ptr[1] == '*' && ctx->ptr[2] == '/') {
//             ctx->ptr += 3;
//             return TRUE;
//         }
//
//         return FALSE;
//     }
//
//     switch(ctx->ptr[1]) {
//     case '*':
//         ctx->ptr += 2;
//         if(ctx->ptr+2 < ctx->end && *ctx->ptr == '@' && is_identifier_char(ctx->ptr[1]))
//             return FALSE;
//         while(ctx->ptr+1 < ctx->end && (ctx->ptr[0] != '*' || ctx->ptr[1] != '/'))
//             ctx->ptr++;
//
//         if(ctx->ptr[0] == '*' && ctx->ptr[1] == '/') {
//             ctx->ptr += 2;
//         }else {
//             WARN("unexpected end of file (missing end of comment)\n");
//             ctx->ptr = ctx->end;
//         }
//         break;
//     case '/':
//         ctx->ptr += 2;
//         if(ctx->ptr+2 < ctx->end && *ctx->ptr == '@' && is_identifier_char(ctx->ptr[1]))
//             return FALSE;
//         while(ctx->ptr < ctx->end && !is_endline(*ctx->ptr))
//             ctx->ptr++;
//         break;
//     default:
//         return FALSE;
//     }
//
//     return TRUE;
// }
//
// static BOOL skip_spaces(parser_ctx_t *ctx)
// {
//     while(ctx->ptr < ctx->end && (iswspace(*ctx->ptr) || *ctx->ptr == 0xFEFF /* UTF16 BOM */)) {
//         if(is_endline(*ctx->ptr++))
//             ctx->nl = TRUE;
//     }
//
//     return ctx->ptr != ctx->end;
// }
//
// BOOL unescape(WCHAR *str, size_t *len)
// {
//     WCHAR *pd, *p, c, *end = str + *len;
//     int i;
//
//     pd = p = str;
//     while(p < end) {
//         if(*p != '\\') {
//             *pd++ = *p++;
//             continue;
//         }
//
//         if(++p == end)
//             return FALSE;
//
//         switch(*p) {
//         case '\'':
//         case '\"':
//         case '\\':
//             c = *p;
//             break;
//         case 'b':
//             c = '\b';
//             break;
//         case 't':
//             c = '\t';
//             break;
//         case 'n':
//             c = '\n';
//             break;
//         case 'f':
//             c = '\f';
//             break;
//         case 'r':
//             c = '\r';
//             break;
//         case 'x':
//             if(p + 2 >= end)
//                 return FALSE;
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c = i << 4;
//
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c += i;
//             break;
//         case 'u':
//             if(p + 4 >= end)
//                 return FALSE;
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c = i << 12;
//
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c += i << 8;
//
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c += i << 4;
//
//             i = hex_to_int(*++p);
//             if(i == -1)
//                 return FALSE;
//             c += i;
//             break;
//         default:
//             if(is_digit(*p)) {
//                 c = *p++ - '0';
//                 if(p < end && is_digit(*p)) {
//                     c = c*8 + (*p++ - '0');
//                     if(p < end && is_digit(*p))
//                         c = c*8 + (*p++ - '0');
//                 }
//                 p--;
//             }
//             else
//                 c = *p;
//         }
//
//         *pd++ = c;
//         p++;
//     }
//
//     *len = pd - str;
//     return TRUE;
// }
//
// static int parse_identifier(parser_ctx_t *ctx, const WCHAR **ret)
// {
//     const WCHAR *ptr = ctx->ptr++;
//     WCHAR *wstr;
//     int len;
//
//     while(ctx->ptr < ctx->end && is_identifier_char(*ctx->ptr))
//         ctx->ptr++;
//
//     len = ctx->ptr-ptr;
//
//     *ret = wstr = parser_alloc(ctx, (len+1)*sizeof(WCHAR));
//     memcpy(wstr, ptr, len*sizeof(WCHAR));
//     wstr[len] = 0;
//
//     /* FIXME: unescape */
//     return tIdentifier;
// }
//
// static int parse_string_literal(parser_ctx_t *ctx, jsstr_t **ret, WCHAR endch)
// {
//     const WCHAR *ptr = ++ctx->ptr, *ret_str = ptr;
//     BOOL needs_unescape = FALSE;
//     WCHAR *unescape_str;
//     size_t len;
//
//     while(ctx->ptr < ctx->end && *ctx->ptr != endch) {
//         if(*ctx->ptr++ == '\\') {
//             ctx->ptr++;
//             needs_unescape = TRUE;
//         }
//     }
//
//     if(ctx->ptr == ctx->end)
//         return lex_error(ctx, JS_E_UNTERMINATED_STRING);
//
//     len = ctx->ptr - ptr;
//     ctx->ptr++;
//
//     if(needs_unescape) {
//         ret_str = unescape_str = parser_alloc(ctx, len * sizeof(WCHAR));
//         if(!unescape_str)
//             return lex_error(ctx, E_OUTOFMEMORY);
//         memcpy(unescape_str, ptr, len * sizeof(WCHAR));
//         if(!unescape(unescape_str, &len)) {
//             WARN("unescape failed\n");
//             return lex_error(ctx, E_FAIL);
//         }
//     }
//
//     if(!(*ret = compiler_alloc_string_len(ctx->compiler, ret_str, len)))
//         return lex_error(ctx, E_OUTOFMEMORY);
//
//     /* FIXME: leaking string */
//     return tStringLiteral;
// }
//
// static literal_t *new_double_literal(parser_ctx_t *ctx, DOUBLE d)
// {
//     literal_t *ret = parser_alloc(ctx, sizeof(literal_t));
//
//     ret->type = LT_DOUBLE;
//     ret->u.dval = d;
//     return ret;
// }
//
// literal_t *new_boolean_literal(parser_ctx_t *ctx, BOOL bval)
// {
//     literal_t *ret = parser_alloc(ctx, sizeof(literal_t));
//
//     ret->type = LT_BOOL;
//     ret->u.bval = bval;
//
//     return ret;
// }
//
// HRESULT parse_decimal(const WCHAR **iter, const WCHAR *end, double *ret)
// {
//     const WCHAR *ptr = *iter;
//     LONGLONG d = 0, hlp;
//     int exp = 0;
//
//     while(ptr < end && is_digit(*ptr)) {
//         hlp = d*10 + *(ptr++) - '0';
//         if(d>MAXLONGLONG/10 || hlp<0) {
//             exp++;
//             break;
//         }
//         else
//             d = hlp;
//     }
//     while(ptr < end && is_digit(*ptr)) {
//         exp++;
//         ptr++;
//     }
//
//     if(*ptr == '.') {
//         ptr++;
//
//         while(ptr < end && is_digit(*ptr)) {
//             hlp = d*10 + *(ptr++) - '0';
//             if(d>MAXLONGLONG/10 || hlp<0)
//                 break;
//
//             d = hlp;
//             exp--;
//         }
//         while(ptr < end && is_digit(*ptr))
//             ptr++;
//     }
//
//     if(ptr < end && (*ptr == 'e' || *ptr == 'E')) {
//         int sign = 1, e = 0;
//
//         if(++ptr < end) {
//             if(*ptr == '+') {
//                 ptr++;
//             }else if(*ptr == '-') {
//                 sign = -1;
//                 ptr++;
//             }else if(!is_digit(*ptr)) {
//                 WARN("Expected exponent part\n");
//                 return E_FAIL;
//             }
//         }
//
//         if(ptr == end) {
//             WARN("unexpected end of file\n");
//             return E_FAIL;
//         }
//
//         while(ptr < end && is_digit(*ptr)) {
//             if(e > INT_MAX/10 || (e = e*10 + *ptr++ - '0')<0)
//                 e = INT_MAX;
//         }
//         e *= sign;
//
//         if(exp<0 && e<0 && e+exp>0) exp = INT_MIN;
//         else if(exp>0 && e>0 && e+exp<0) exp = INT_MAX;
//         else exp += e;
//     }
//
//     if(is_identifier_char(*ptr)) {
//         WARN("wrong char after zero\n");
//         return JS_E_MISSING_SEMICOLON;
//     }
//
//     *ret = exp>=0 ? d*pow(10, exp) : d/pow(10, -exp);
//     *iter = ptr;
//     return S_OK;
// }
//
// static BOOL parse_numeric_literal(parser_ctx_t *ctx, double *ret)
// {
//     HRESULT hres;
//
//     if(*ctx->ptr == '0') {
//         ctx->ptr++;
//
//         if(*ctx->ptr == 'x' || *ctx->ptr == 'X') {
//             double r = 0;
//             int d;
//             if(++ctx->ptr == ctx->end) {
//                 ERR("unexpected end of file\n");
//                 return FALSE;
//             }
//
//             while(ctx->ptr < ctx->end && (d = hex_to_int(*ctx->ptr)) != -1) {
//                 r = r*16 + d;
//                 ctx->ptr++;
//             }
//
//             if(ctx->ptr < ctx->end && is_identifier_char(*ctx->ptr)) {
//                 WARN("unexpected identifier char\n");
//                 lex_error(ctx, JS_E_MISSING_SEMICOLON);
//                 return FALSE;
//             }
//
//             *ret = r;
//             return TRUE;
//         }
//
//         if(is_digit(*ctx->ptr)) {
//             unsigned base = 8;
//             const WCHAR *ptr;
//             double val = 0;
//
//             for(ptr = ctx->ptr; ptr < ctx->end && is_digit(*ptr); ptr++) {
//                 if(*ptr > '7') {
//                     base = 10;
//                     break;
//                 }
//             }
//
//             do {
//                 val = val*base + *ctx->ptr-'0';
//             }while(++ctx->ptr < ctx->end && is_digit(*ctx->ptr));
//
//             /* FIXME: Do we need it here? */
//             if(ctx->ptr < ctx->end && (is_identifier_char(*ctx->ptr) || *ctx->ptr == '.')) {
//                 WARN("wrong char after octal literal: '%c'\n", *ctx->ptr);
//                 lex_error(ctx, JS_E_MISSING_SEMICOLON);
//                 return FALSE;
//             }
//
//             *ret = val;
//             return TRUE;
//         }
//
//         if(is_identifier_char(*ctx->ptr)) {
//             WARN("wrong char after zero\n");
//             lex_error(ctx, JS_E_MISSING_SEMICOLON);
//             return FALSE;
//         }
//     }
//
//     hres = parse_decimal(&ctx->ptr, ctx->end, ret);
//     if(FAILED(hres)) {
//         lex_error(ctx, hres);
//         return FALSE;
//     }
//
//     return TRUE;
// }
//
// static int next_token(parser_ctx_t *ctx, unsigned *loc, void *lval)
// {
//     do {
//         if(!skip_spaces(ctx)) {
//             *loc  = ctx->ptr - ctx->begin;
//             return 0;
//         }
//     }while(skip_comment(ctx) || skip_html_comment(ctx));
//     *loc  = ctx->ptr - ctx->begin;
//
//     if(ctx->implicit_nl_semicolon) {
//         if(ctx->nl)
//             return ';';
//         ctx->implicit_nl_semicolon = FALSE;
//     }
//
//     if(iswalpha(*ctx->ptr)) {
//         int ret = check_keywords(ctx, lval);
//         if(ret)
//             return ret;
//
//         return parse_identifier(ctx, lval);
//     }
//
//     if(is_digit(*ctx->ptr)) {
//         double n;
//
//         if(!parse_numeric_literal(ctx, &n))
//             return -1;
//
//         *(literal_t**)lval = new_double_literal(ctx, n);
//         return tNumericLiteral;
//     }
//
//     switch(*ctx->ptr) {
//     case '{':
//     case '}':
//     case '(':
//     case ')':
//     case '[':
//     case ']':
//     case ';':
//     case ',':
//     case '~':
//     case '?':
//         return *ctx->ptr++;
//
//     case '.':
//         if(ctx->ptr+1 < ctx->end && is_digit(ctx->ptr[1])) {
//             double n;
//             HRESULT hres;
//             hres = parse_decimal(&ctx->ptr, ctx->end, &n);
//             if(FAILED(hres)) {
//                 lex_error(ctx, hres);
//                 return -1;
//             }
//             *(literal_t**)lval = new_double_literal(ctx, n);
//             return tNumericLiteral;
//         }
//         ctx->ptr++;
//         return '.';
//
//     case '<':
//         if(++ctx->ptr == ctx->end) {
//             *(int*)lval = EXPR_LESS;
//             return tRelOper;
//         }
//
//         switch(*ctx->ptr) {
//         case '=':  /* <= */
//             ctx->ptr++;
//             *(int*)lval = EXPR_LESSEQ;
//             return tRelOper;
//         case '<':  /* << */
//             if(++ctx->ptr < ctx->end && *ctx->ptr == '=') { /* <<= */
//                 ctx->ptr++;
//                 *(int*)lval = EXPR_ASSIGNLSHIFT;
//                 return tAssignOper;
//             }
//             *(int*)lval = EXPR_LSHIFT;
//             return tShiftOper;
//         default: /* < */
//             *(int*)lval = EXPR_LESS;
//             return tRelOper;
//         }
//
//     case '>':
//         if(++ctx->ptr == ctx->end) { /* > */
//             *(int*)lval = EXPR_GREATER;
//             return tRelOper;
//         }
//
//         switch(*ctx->ptr) {
//         case '=':  /* >= */
//             ctx->ptr++;
//             *(int*)lval = EXPR_GREATEREQ;
//             return tRelOper;
//         case '>':  /* >> */
//             if(++ctx->ptr < ctx->end) {
//                 if(*ctx->ptr == '=') {  /* >>= */
//                     ctx->ptr++;
//                     *(int*)lval = EXPR_ASSIGNRSHIFT;
//                     return tAssignOper;
//                 }
//                 if(*ctx->ptr == '>') {  /* >>> */
//                     if(++ctx->ptr < ctx->end && *ctx->ptr == '=') {  /* >>>= */
//                         ctx->ptr++;
//                         *(int*)lval = EXPR_ASSIGNRRSHIFT;
//                         return tAssignOper;
//                     }
//                     *(int*)lval = EXPR_RRSHIFT;
//                     return tRelOper;
//                 }
//             }
//             *(int*)lval = EXPR_RSHIFT;
//             return tShiftOper;
//         default:
//             *(int*)lval = EXPR_GREATER;
//             return tRelOper;
//         }
//
//     case '+':
//         ctx->ptr++;
//         if(ctx->ptr < ctx->end) {
//             switch(*ctx->ptr) {
//             case '+':  /* ++ */
//                 ctx->ptr++;
//                 return tINC;
//             case '=':  /* += */
//                 ctx->ptr++;
//                 *(int*)lval = EXPR_ASSIGNADD;
//                 return tAssignOper;
//             }
//         }
//         return '+';
//
//     case '-':
//         ctx->ptr++;
//         if(ctx->ptr < ctx->end) {
//             switch(*ctx->ptr) {
//             case '-':  /* -- or --> */
//                 ctx->ptr++;
//                 if(ctx->is_html && ctx->nl && ctx->ptr < ctx->end && *ctx->ptr == '>') {
//                     ctx->ptr++;
//                     return tHTMLCOMMENT;
//                 }
//                 return tDEC;
//             case '=':  /* -= */
//                 ctx->ptr++;
//                 *(int*)lval = EXPR_ASSIGNSUB;
//                 return tAssignOper;
//             }
//         }
//         return '-';
//
//     case '*':
//         if(++ctx->ptr < ctx->end && *ctx->ptr == '=') { /* *= */
//             ctx->ptr++;
//             *(int*)lval = EXPR_ASSIGNMUL;
//             return tAssignOper;
//         }
//         return '*';
//
//     case '%':
//         if(++ctx->ptr < ctx->end && *ctx->ptr == '=') { /* %= */
//             ctx->ptr++;
//             *(int*)lval = EXPR_ASSIGNMOD;
//             return tAssignOper;
//         }
//         return '%';
//
//     case '&':
//         if(++ctx->ptr < ctx->end) {
//             switch(*ctx->ptr) {
//             case '=':  /* &= */
//                 ctx->ptr++;
//                 *(int*)lval = EXPR_ASSIGNAND;
//                 return tAssignOper;
//             case '&':  /* && */
//                 ctx->ptr++;
//                 return tANDAND;
//             }
//         }
//         return '&';
//
//     case '|':
//         if(++ctx->ptr < ctx->end) {
//             switch(*ctx->ptr) {
//             case '=':  /* |= */
//                 ctx->ptr++;
//                 *(int*)lval = EXPR_ASSIGNOR;
//                 return tAssignOper;
//             case '|':  /* || */
//                 ctx->ptr++;
//                 return tOROR;
//             }
//         }
//         return '|';
//
//     case '^':
//         if(++ctx->ptr < ctx->end && *ctx->ptr == '=') {  /* ^= */
//             ctx->ptr++;
//             *(int*)lval = EXPR_ASSIGNXOR;
//             return tAssignOper;
//         }
//         return '^';
//
//     case '!':
//         if(++ctx->ptr < ctx->end && *ctx->ptr == '=') {  /* != */
//             if(++ctx->ptr < ctx->end && *ctx->ptr == '=') {  /* !== */
//                 ctx->ptr++;
//                 *(int*)lval = EXPR_NOTEQEQ;
//                 return tEqOper;
//             }
//             *(int*)lval = EXPR_NOTEQ;
//             return tEqOper;
//         }
//         return '!';
//
//     case '=':
//         if(++ctx->ptr < ctx->end && *ctx->ptr == '=') {  /* == */
//             if(++ctx->ptr < ctx->end && *ctx->ptr == '=') {  /* === */
//                 ctx->ptr++;
//                 *(int*)lval = EXPR_EQEQ;
//                 return tEqOper;
//             }
//             *(int*)lval = EXPR_EQ;
//             return tEqOper;
//         }
//         return '=';
//
//     case '/':
//         if(++ctx->ptr < ctx->end) {
//             if(*ctx->ptr == '=') {  /* /= */
//                 ctx->ptr++;
//                 *(int*)lval = EXPR_ASSIGNDIV;
//                 return kDIVEQ;
//             }
//         }
//         return '/';
//
//     case ':':
//         if(++ctx->ptr < ctx->end && *ctx->ptr == ':') {
//             ctx->ptr++;
//             return kDCOL;
//         }
//         return ':';
//
//     case '\"':
//     case '\'':
//         return parse_string_literal(ctx, lval, *ctx->ptr);
//
//     case '_':
//     case '$':
//         return parse_identifier(ctx, lval);
//
//     case '@':
//         return '@';
//     }
//
//     WARN("unexpected char '%c' %d\n", *ctx->ptr, *ctx->ptr);
//     return 0;
// }
//
// struct _cc_var_t {
//     ccval_t val;
//     struct _cc_var_t *next;
//     unsigned name_len;
//     WCHAR name[0];
// };
//
// void release_cc(cc_ctx_t *cc)
// {
//     cc_var_t *iter, *next;
//
//     for(iter = cc->vars; iter; iter = next) {
//         next = iter->next;
//         free(iter);
//     }
//
//     free(cc);
// }
//
// static BOOL new_cc_var(cc_ctx_t *cc, const WCHAR *name, int len, ccval_t v)
// {
//     cc_var_t *new_v;
//
//     if(len == -1)
//         len = lstrlenW(name);
//
//     new_v = malloc(sizeof(cc_var_t) + (len+1)*sizeof(WCHAR));
//     if(!new_v)
//         return FALSE;
//
//     new_v->val = v;
//     memcpy(new_v->name, name, (len+1)*sizeof(WCHAR));
//     new_v->name_len = len;
//     new_v->next = cc->vars;
//     cc->vars = new_v;
//     return TRUE;
// }
//
// static cc_var_t *find_cc_var(cc_ctx_t *cc, const WCHAR *name, unsigned name_len)
// {
//     cc_var_t *iter;
//
//     for(iter = cc->vars; iter; iter = iter->next) {
//         if(iter->name_len == name_len && !memcmp(iter->name, name, name_len*sizeof(WCHAR)))
//             return iter;
//     }
//
//     return NULL;
// }
//
// static BOOL init_cc(parser_ctx_t *ctx)
// {
//     cc_ctx_t *cc;
//
//     if(ctx->script->cc)
//         return TRUE;
//
//     cc = malloc(sizeof(cc_ctx_t));
//     if(!cc) {
//         lex_error(ctx, E_OUTOFMEMORY);
//         return FALSE;
//     }
//
//     cc->vars = NULL;
//
//     if(!new_cc_var(cc, L"_jscript", -1, ccval_bool(TRUE))
//        || !new_cc_var(cc, sizeof(void*) == 8 ? L"_win64" : L"_win32", -1, ccval_bool(TRUE))
//        || !new_cc_var(cc, sizeof(void*) == 8 ? L"_amd64" : L"_x86", -1, ccval_bool(TRUE))
//        || !new_cc_var(cc, L"_jscript_version", -1, ccval_num(JSCRIPT_MAJOR_VERSION + (DOUBLE)JSCRIPT_MINOR_VERSION/10.0))
//        || !new_cc_var(cc, L"_jscript_build", -1, ccval_num(JSCRIPT_BUILD_VERSION))) {
//         release_cc(cc);
//         lex_error(ctx, E_OUTOFMEMORY);
//         return FALSE;
//     }
//
//     ctx->script->cc = cc;
//     return TRUE;
// }
//
// static BOOL parse_cc_identifier(parser_ctx_t *ctx, const WCHAR **ret, unsigned *ret_len)
// {
//     if(*ctx->ptr != '@') {
//         lex_error(ctx, JS_E_EXPECTED_AT);
//         return FALSE;
//     }
//
//     if(!is_identifier_first_char(*++ctx->ptr)) {
//         lex_error(ctx, JS_E_EXPECTED_IDENTIFIER);
//         return FALSE;
//     }
//
//     *ret = ctx->ptr;
//     while(++ctx->ptr < ctx->end && is_identifier_char(*ctx->ptr));
//     *ret_len = ctx->ptr - *ret;
//     return TRUE;
// }
//
// int try_parse_ccval(parser_ctx_t *ctx, ccval_t *r)
// {
//     if(!skip_spaces(ctx))
//         return -1;
//
//     if(is_digit(*ctx->ptr)) {
//         double n;
//
//         if(!parse_numeric_literal(ctx, &n))
//             return -1;
//
//         *r = ccval_num(n);
//         return 1;
//     }
//
//     if(*ctx->ptr == '@') {
//         const WCHAR *ident;
//         unsigned ident_len;
//         cc_var_t *cc_var;
//
//         if(!parse_cc_identifier(ctx, &ident, &ident_len))
//             return -1;
//
//         cc_var = find_cc_var(ctx->script->cc, ident, ident_len);
//         *r = cc_var ? cc_var->val : ccval_num(NAN);
//         return 1;
//     }
//
//     if(!check_keyword(ctx, L"true", NULL)) {
//         *r = ccval_bool(TRUE);
//         return 1;
//     }
//
//     if(!check_keyword(ctx, L"false", NULL)) {
//         *r = ccval_bool(FALSE);
//         return 1;
//     }
//
//     return 0;
// }
//
// static int skip_code(parser_ctx_t *ctx, BOOL exec_else)
// {
//     int if_depth = 1;
//     const WCHAR *ptr;
//
//     while(1) {
//         ptr = wcschr(ctx->ptr, '@');
//         if(!ptr) {
//             WARN("No @end\n");
//             return lex_error(ctx, JS_E_EXPECTED_CCEND);
//         }
//         ctx->ptr = ptr+1;
//
//         if(!check_keyword(ctx, L"end", NULL)) {
//             if(--if_depth)
//                 continue;
//             return 0;
//         }
//
//         if(exec_else && !check_keyword(ctx, L"elif", NULL)) {
//             if(if_depth > 1)
//                 continue;
//
//             if(!skip_spaces(ctx) || *ctx->ptr != '(')
//                 return lex_error(ctx, JS_E_MISSING_LBRACKET);
//
//             if(!parse_cc_expr(ctx))
//                 return -1;
//
//             if(!get_ccbool(ctx->ccval))
//                 continue; /* skip block of code */
//
//             /* continue parsing */
//             ctx->cc_if_depth++;
//             return 0;
//         }
//
//         if(exec_else && !check_keyword(ctx, L"else", NULL)) {
//             if(if_depth > 1)
//                 continue;
//
//             /* parse else block */
//             ctx->cc_if_depth++;
//             return 0;
//         }
//
//         if(!check_keyword(ctx, L"if", NULL)) {
//             if_depth++;
//             continue;
//         }
//
//         ctx->ptr++;
//     }
// }
//
// static int cc_token(parser_ctx_t *ctx, void *lval)
// {
//     unsigned id_len = 0;
//     cc_var_t *var;
//
//     ctx->ptr++;
//
//     if(!check_keyword(ctx, L"cc_on", NULL))
//         return init_cc(ctx) ? 0 : -1;
//
//     if(!check_keyword(ctx, L"set", NULL)) {
//         const WCHAR *ident;
//         unsigned ident_len;
//         cc_var_t *var;
//
//         if(!init_cc(ctx))
//             return -1;
//
//         if(!skip_spaces(ctx))
//             return lex_error(ctx, JS_E_EXPECTED_AT);
//
//         if(!parse_cc_identifier(ctx, &ident, &ident_len))
//             return -1;
//
//         if(!skip_spaces(ctx) || *ctx->ptr != '=')
//             return lex_error(ctx, JS_E_EXPECTED_ASSIGN);
//         ctx->ptr++;
//
//         if(!parse_cc_expr(ctx)) {
//             WARN("parsing CC expression failed\n");
//             return -1;
//         }
//
//         var = find_cc_var(ctx->script->cc, ident, ident_len);
//         if(var) {
//             var->val = ctx->ccval;
//         }else {
//             if(!new_cc_var(ctx->script->cc, ident, ident_len, ctx->ccval))
//                 return lex_error(ctx, E_OUTOFMEMORY);
//         }
//
//         return 0;
//     }
//
//     if(!check_keyword(ctx, L"if", NULL)) {
//         if(!init_cc(ctx))
//             return -1;
//
//         if(!skip_spaces(ctx) || *ctx->ptr != '(')
//             return lex_error(ctx, JS_E_MISSING_LBRACKET);
//
//         if(!parse_cc_expr(ctx))
//             return -1;
//
//         if(get_ccbool(ctx->ccval)) {
//             /* continue parsing block inside if */
//             ctx->cc_if_depth++;
//             return 0;
//         }
//
//         return skip_code(ctx, TRUE);
//     }
//
//     if(!check_keyword(ctx, L"elif", NULL) || !check_keyword(ctx, L"else", NULL)) {
//         if(!ctx->cc_if_depth)
//             return lex_error(ctx, JS_E_SYNTAX);
//
//         return skip_code(ctx, FALSE);
//     }
//
//     if(!check_keyword(ctx, L"end", NULL)) {
//         if(!ctx->cc_if_depth)
//             return lex_error(ctx, JS_E_SYNTAX);
//
//         ctx->cc_if_depth--;
//         return 0;
//     }
//
//     if(!ctx->script->cc)
//         return lex_error(ctx, JS_E_DISABLED_CC);
//
//     while(ctx->ptr+id_len < ctx->end && is_identifier_char(ctx->ptr[id_len]))
//         id_len++;
//     if(!id_len)
//         return '@';
//
//     TRACE("var %s\n", debugstr_wn(ctx->ptr, id_len));
//
//     var = find_cc_var(ctx->script->cc, ctx->ptr, id_len);
//     ctx->ptr += id_len;
//     if(!var || var->val.is_num) {
//         *(literal_t**)lval = new_double_literal(ctx, var ? var->val.u.n : NAN);
//         return tNumericLiteral;
//     }
//
//     *(literal_t**)lval = new_boolean_literal(ctx, var->val.u.b);
//     return tBooleanLiteral;
// }
//
// int parser_lex(void *lval, unsigned *loc, parser_ctx_t *ctx)
// {
//     int ret;
//
//     ctx->nl = ctx->ptr == ctx->begin;
//
//     do {
//         ret = next_token(ctx, loc, lval);
//     } while(ret == '@' && !(ret = cc_token(ctx, lval)));
//
//     return ret;
// }
//
// literal_t *parse_regexp(parser_ctx_t *ctx)
// {
//     const WCHAR *re, *flags_ptr;
//     BOOL in_class = FALSE;
//     DWORD re_len, flags;
//     literal_t *ret;
//
//     TRACE("\n");
//
//     while(*--ctx->ptr != '/');
//
//     /* Simple regexp pre-parser; '/' if used in char class does not terminate regexp literal */
//     re = ++ctx->ptr;
//     while(ctx->ptr < ctx->end) {
//         if(*ctx->ptr == '\\') {
//             if(++ctx->ptr == ctx->end)
//                 break;
//         }else if(in_class) {
//             if(*ctx->ptr == '\n')
//                 break;
//             if(*ctx->ptr == ']')
//                 in_class = FALSE;
//         }else {
//             if(*ctx->ptr == '/')
//                 break;
//
//             if(*ctx->ptr == '[')
//                 in_class = TRUE;
//         }
//         ctx->ptr++;
//     }
//
//     if(ctx->ptr == ctx->end || *ctx->ptr != '/') {
//         WARN("pre-parsing failed\n");
//         ctx->hres = JS_E_SYNTAX;
//         return NULL;
//     }
//
//     re_len = ctx->ptr-re;
//
//     flags_ptr = ++ctx->ptr;
//     while(ctx->ptr < ctx->end && iswalnum(*ctx->ptr))
//         ctx->ptr++;
//
//     ctx->hres = parse_regexp_flags(flags_ptr, ctx->ptr-flags_ptr, &flags);
//     if(FAILED(ctx->hres))
//         return NULL;
//
//     ret = parser_alloc(ctx, sizeof(literal_t));
//     ret->type = LT_REGEXP;
//     ret->u.regexp.str = compiler_alloc_string_len(ctx->compiler, re, re_len);
//     ret->u.regexp.flags = flags;
//     return ret;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
