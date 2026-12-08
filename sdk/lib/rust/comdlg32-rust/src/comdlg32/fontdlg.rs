use crate::comdlg32::cdlg32::COMDLG32_SetCommDlgExtendedError;

// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_54B1C523DFD3: [u16; 13] = [
    0x005Bu16, 0x0063, 0x006F, 0x006C, 0x006F, 0x0072, 0x0020, 0x006E, 0x0061, 0x006D,
    0x0065, 0x005D, 0x0000,
];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_DF3A775542F3: [u16; 12] = [
    0x0043u16, 0x0048, 0x004F, 0x004F, 0x0053, 0x0045, 0x005F, 0x0046, 0x004F, 0x004E,
    0x0054, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_03B9B450FC81: [u16; 13] = [
    0x0041u16, 0x0061, 0x0042, 0x0062, 0x0E2D, 0x0E31, 0x0E01, 0x0E29, 0x0E23, 0x0E44,
    0x0E17, 0x0E22, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0B7EC92DAFB3: [u16; 7] = [0x0053u16, 0x0079, 0x006D, 0x0062, 0x006F, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_0CDB9AEBC0B3: [u16; 7] = [0x5FAEu16, 0x8F6F, 0x4E2D, 0x6587, 0x8F6F, 0x4EF6, 0x0000];
pub static RUSTCONV_C2R_WSTR_0F4A87607A2C: [u16; 9] = [0x0041u16, 0x0061, 0x0042, 0x0062, 0x0391, 0x03B1, 0x0392, 0x03B2, 0x0000];
pub static RUSTCONV_C2R_WSTR_265A5F3FE7E1: [u16; 9] = [0x0041u16, 0x0061, 0x0042, 0x0062, 0x0059, 0x0079, 0x005A, 0x007A, 0x0000];
pub static RUSTCONV_C2R_WSTR_3A64F2E54F07: [u16; 9] = [0x0041u16, 0x0061, 0x0042, 0x0062, 0x0411, 0x0431, 0x0424, 0x0444, 0x0000];
pub static RUSTCONV_C2R_WSTR_3C4088D396C9: [u16; 9] = [0x0041u16, 0x0061, 0x0042, 0x0062, 0x01A0, 0x01A1, 0x01AF, 0x01B0, 0x0000];
pub static RUSTCONV_C2R_WSTR_5F04FE0FBEDE: [u16; 9] = [0x0041u16, 0x0061, 0x0042, 0x0062, 0x00C1, 0x00E1, 0x00D4, 0x00F4, 0x0000];
pub static RUSTCONV_C2R_WSTR_60807482A7DB: [u16; 8] = [0x0041u16, 0x0061, 0x0042, 0x0062, 0x00F8, 0x00F1, 0x00FD, 0x0000];
pub static RUSTCONV_C2R_WSTR_708EAE238707: [u16; 9] = [0x0041u16, 0x0061, 0x0042, 0x0062, 0x011E, 0x011F, 0x015E, 0x015F, 0x0000];
pub static RUSTCONV_C2R_WSTR_82A2CD5C184D: [u16; 5] = [0x0041u16, 0x0061, 0x0042, 0x0062, 0x0000];
pub static RUSTCONV_C2R_WSTR_BCFFF9B86FEF: [u16; 7] = [0x4E2Du16, 0x6587, 0x5B57, 0x578B, 0x7BC4, 0x4F8B, 0x0000];
pub static RUSTCONV_C2R_WSTR_C3192D0AC874: [u16; 12] = [
    0x0041u16, 0x0061, 0x0042, 0x0062, 0x0627, 0x0628, 0x062C, 0x062F, 0x0647, 0x0648,
    0x0632, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C961B216029F: [u16; 9] = [0x0041u16, 0x0061, 0x3042, 0x3041, 0x30A2, 0x30A1, 0x4E9C, 0x5B87, 0x0000];
pub static RUSTCONV_C2R_WSTR_D6243076F7D7: [u16; 9] = [0x0041u16, 0x0061, 0x0042, 0x0062, 0x05E0, 0x05E1, 0x05E9, 0x05EA, 0x0000];
pub static RUSTCONV_C2R_WSTR_F833904D5407: [u16; 11] = [
    0xAC00u16, 0xB098, 0xB2E4, 0x0041, 0x0061, 0x0042, 0x0059, 0x0079, 0x005A, 0x007A,
    0x0000,
];

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
    pub mask: DWORD,
    pub name: *const ::core::ffi::c_char,
}

pub static HELPMSGSTRINGW: [::core::ffi::c_ushort; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_ushort; 13]>(
        *b"c\0o\0m\0m\0d\0l\0g\0_\0h\0e\0l\0p\0\0\0",
    )
};

static mut strWineFontData: [WCHAR; 19] = unsafe {
    ::core::mem::transmute::<[u8; 38], [WCHAR; 19]>(
        *b"_\0_\0W\0I\0N\0E\0_\0F\0O\0N\0T\0D\0L\0G\0D\0A\0T\0A\0\0\0",
    )
};

static mut strWineFontData_a: [WCHAR; 21] = unsafe {
    ::core::mem::transmute::<[u8; 42], [WCHAR; 21]>(
        *b"_\0_\0W\0I\0N\0E\0_\0F\0O\0N\0T\0D\0L\0G\0D\0A\0T\0A\0_\0A\0\0\0",
    )
};

static mut himlTT: HIMAGELIST = ::core::ptr::null::<_IMAGELIST>() as *mut _IMAGELIST;

static mut sample_lang_text: [*const WCHAR; 25] = unsafe {
    [
        RUSTCONV_C2R_WSTR_265A5F3FE7E1.as_ptr(),
        RUSTCONV_C2R_WSTR_0B7EC92DAFB3.as_ptr(),
        RUSTCONV_C2R_WSTR_C961B216029F.as_ptr(),
        RUSTCONV_C2R_WSTR_F833904D5407.as_ptr(),
        RUSTCONV_C2R_WSTR_0CDB9AEBC0B3.as_ptr(),
        RUSTCONV_C2R_WSTR_BCFFF9B86FEF.as_ptr(),
        RUSTCONV_C2R_WSTR_0F4A87607A2C.as_ptr(),
        RUSTCONV_C2R_WSTR_708EAE238707.as_ptr(),
        RUSTCONV_C2R_WSTR_D6243076F7D7.as_ptr(),
        RUSTCONV_C2R_WSTR_C3192D0AC874.as_ptr(),
        RUSTCONV_C2R_WSTR_265A5F3FE7E1.as_ptr(),
        RUSTCONV_C2R_WSTR_3C4088D396C9.as_ptr(),
        RUSTCONV_C2R_WSTR_3A64F2E54F07.as_ptr(),
        RUSTCONV_C2R_WSTR_5F04FE0FBEDE.as_ptr(),
        RUSTCONV_C2R_WSTR_03B9B450FC81.as_ptr(),
        RUSTCONV_C2R_WSTR_F833904D5407.as_ptr(),
        RUSTCONV_C2R_WSTR_265A5F3FE7E1.as_ptr(),
        RUSTCONV_C2R_WSTR_60807482A7DB.as_ptr(),
        RUSTCONV_C2R_WSTR_82A2CD5C184D.as_ptr(),
        RUSTCONV_C2R_WSTR_82A2CD5C184D.as_ptr(),
        RUSTCONV_C2R_WSTR_82A2CD5C184D.as_ptr(),
        RUSTCONV_C2R_WSTR_82A2CD5C184D.as_ptr(),
        RUSTCONV_C2R_WSTR_82A2CD5C184D.as_ptr(),
        RUSTCONV_C2R_WSTR_82A2CD5C184D.as_ptr(),
        RUSTCONV_C2R_WSTR_82A2CD5C184D.as_ptr(),
    ]
};
static mut CHARSET_ORDER: [BYTE; 256] = [
    (200 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (201 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (216 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (202 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (203 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (215 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (204 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (205 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (206 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (207 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (211 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (208 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (209 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (210 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (212 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (214 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (213 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (218 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (219 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (220 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (221 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (222 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (223 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    (224 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    (217 as ::core::ffi::c_int - (IDS_CHARSET_ANSI as i32)) as BYTE,
];
static mut cfflags: [C2RustUnnamed; 25] = [
    C2RustUnnamed {
        mask: 1 as DWORD,
        name: b"CF_SCREENFONTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 2 as DWORD,
        name: b"CF_PRINTERFONTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 4 as DWORD,
        name: b"CF_SHOWHELP\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 8 as DWORD,
        name: b"CF_ENABLEHOOK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 16 as DWORD,
        name: b"CF_ENABLETEMPLATE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 32 as DWORD,
        name: b"CF_ENABLETEMPLATEHANDLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 64 as DWORD,
        name: b"CF_INITTOLOGFONTSTRUCT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 128 as DWORD,
        name: b"CF_USESTYLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 256 as DWORD,
        name: b"CF_EFFECTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 512 as DWORD,
        name: b"CF_APPLY\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 1024 as DWORD,
        name: b"CF_ANSIONLY\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 2048 as DWORD,
        name: b"CF_NOVECTORFONTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 4096 as DWORD,
        name: b"CF_NOSIMULATIONS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 8192 as DWORD,
        name: b"CF_LIMITSIZE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 16384 as DWORD,
        name: b"CF_FIXEDPITCHONLY\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 32768 as DWORD,
        name: b"CF_WYSIWYG\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 65536 as DWORD,
        name: b"CF_FORCEFONTEXIST\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 131072 as DWORD,
        name: b"CF_SCALABLEONLY\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 262144 as DWORD,
        name: b"CF_TTONLY\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 524288 as DWORD,
        name: b"CF_NOFACESEL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 1048576 as DWORD,
        name: b"CF_NOSTYLESEL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 2097152 as DWORD,
        name: b"CF_NOSIZESEL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 4194304 as DWORD,
        name: b"CF_SELECTSCRIPT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 8388608 as DWORD,
        name: b"CF_NOSCRIPTSEL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed {
        mask: 0x1000000 as DWORD,
        name: b"CF_NOVERTFONTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
];
unsafe extern "C" fn _dump_cf_flags(mut cflags: DWORD) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed; 25]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed>() as usize)
    {
        if cfflags[i as usize].mask & cflags != 0 {
            WINE_TRACE!("%s|", cfflags[i as usize].name);
        }
        i = i.wrapping_add(1);
    }
    WINE_TRACE!("\n");
}
#[no_mangle]
pub unsafe extern "system" fn ChooseFontW(mut lpChFont: LPCHOOSEFONTW) -> BOOL {
    let mut template: LPCVOID = ::core::ptr::null::<::core::ffi::c_void>();
    let mut hResInfo: HRSRC = ::core::ptr::null_mut::<HRSRC__>();
    let mut hDlginst: HINSTANCE = ::core::ptr::null_mut::<HINSTANCE__>();
    let mut hDlgTmpl: HGLOBAL = ::core::ptr::null_mut::<::core::ffi::c_void>();
    WINE_TRACE!("(%p)\n", lpChFont);
    if (*lpChFont).Flags & CF_ENABLETEMPLATEHANDLE as DWORD != 0 as DWORD {
        template = (*lpChFont).hInstance as LPCVOID;
    } else {
        if (*lpChFont).Flags & CF_ENABLETEMPLATE as DWORD != 0 as DWORD {
            hDlginst = (*lpChFont).hInstance;
            hResInfo = FindResourceW(
                hDlginst as HMODULE,
                (*lpChFont).lpTemplateName,
                RT_DIALOG as LPWSTR as LPCWSTR,
            );
            if hResInfo.is_null() {
                COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE as DWORD);
                return (FALSE) as BOOL;
            }
        } else {
            hDlginst = COMDLG32_hInstance;
            hResInfo = FindResourceW(
                hDlginst as HMODULE,
                &raw const RUSTCONV_WSTR_DF3A775542F3 as LPCWSTR,
                RT_DIALOG as LPWSTR as LPCWSTR,
            );
            if hResInfo.is_null() {
                COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE as DWORD);
                return (FALSE) as BOOL;
            }
        }
        hDlgTmpl = LoadResource(hDlginst, hResInfo);
        if hDlgTmpl.is_null() || {
            template = LockResource(hDlgTmpl) as LPCVOID;
            template.is_null()
        } {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE as DWORD);
            return (FALSE) as BOOL;
        }
    }
    if __wine_dbch_commdlg.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
        && __wine_dbg_get_channel_flags(&raw mut __wine_dbch_commdlg) as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
    {
        _dump_cf_flags((*lpChFont).Flags);
    }
    if (*lpChFont).Flags & CF_SELECTSCRIPT as DWORD != 0 {
        WINE_FIXME!(": unimplemented flag (ignored)\n");
    }
    return DialogBoxIndirectParamW(
        COMDLG32_hInstance,
        template as LPCDLGTEMPLATE,
        (*lpChFont).hwndOwner,
        Some(FormatCharDlgProcW),
        lpChFont as LPARAM,
    ) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn ChooseFontA(mut lpChFont: LPCHOOSEFONTA) -> BOOL {
    let mut template: LPCVOID = ::core::ptr::null::<::core::ffi::c_void>();
    let mut hResInfo: HRSRC = ::core::ptr::null_mut::<HRSRC__>();
    let mut hDlginst: HINSTANCE = ::core::ptr::null_mut::<HINSTANCE__>();
    let mut hDlgTmpl: HGLOBAL = ::core::ptr::null_mut::<::core::ffi::c_void>();
    WINE_TRACE!("(%p)\n", lpChFont);
    if (*lpChFont).Flags & CF_ENABLETEMPLATEHANDLE as DWORD != 0 as DWORD {
        template = (*lpChFont).hInstance as LPCVOID;
    } else {
        if (*lpChFont).Flags & CF_ENABLETEMPLATE as DWORD != 0 as DWORD {
            hDlginst = (*lpChFont).hInstance;
            hResInfo = FindResourceA(
                hDlginst as HMODULE,
                (*lpChFont).lpTemplateName,
                RT_DIALOG as LPSTR as LPCSTR,
            );
            if hResInfo.is_null() {
                COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE as DWORD);
                return (FALSE) as BOOL;
            }
        } else {
            hDlginst = COMDLG32_hInstance;
            hResInfo = FindResourceW(
                hDlginst as HMODULE,
                &raw const RUSTCONV_WSTR_DF3A775542F3 as LPCWSTR,
                RT_DIALOG as LPWSTR as LPCWSTR,
            );
            if hResInfo.is_null() {
                COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE as DWORD);
                return (FALSE) as BOOL;
            }
        }
        hDlgTmpl = LoadResource(hDlginst, hResInfo);
        if hDlgTmpl.is_null() || {
            template = LockResource(hDlgTmpl) as LPCVOID;
            template.is_null()
        } {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE as DWORD);
            return (FALSE) as BOOL;
        }
    }
    if __wine_dbch_commdlg.flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
        && __wine_dbg_get_channel_flags(&raw mut __wine_dbch_commdlg) as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
    {
        _dump_cf_flags((*lpChFont).Flags);
    }
    if (*lpChFont).Flags & CF_SELECTSCRIPT as DWORD != 0 {
        WINE_FIXME!(": unimplemented flag (ignored)\n");
    }
    return DialogBoxIndirectParamA(
        COMDLG32_hInstance,
        template as LPCDLGTEMPLATE,
        (*lpChFont).hwndOwner,
        Some(FormatCharDlgProcA),
        lpChFont as LPARAM,
    ) as BOOL;
}
pub const TEXT_EXTRAS: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const TEXT_COLORS: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
static mut textcolors: [COLORREF; 16] = [
    0 as ::core::ffi::c_long as COLORREF,
    0x80 as ::core::ffi::c_long as COLORREF,
    0x8000 as ::core::ffi::c_long as COLORREF,
    0x8080 as ::core::ffi::c_long as COLORREF,
    0x800000 as ::core::ffi::c_long as COLORREF,
    0x800080 as ::core::ffi::c_long as COLORREF,
    0x808000 as ::core::ffi::c_long as COLORREF,
    0x808080 as ::core::ffi::c_long as COLORREF,
    0xc0c0c0 as ::core::ffi::c_long as COLORREF,
    0xff as ::core::ffi::c_long as COLORREF,
    0xff00 as ::core::ffi::c_long as COLORREF,
    0xffff as ::core::ffi::c_long as COLORREF,
    0xff0000 as ::core::ffi::c_long as COLORREF,
    0xff00ff as ::core::ffi::c_long as COLORREF,
    0xffff00 as ::core::ffi::c_long as COLORREF,
    0xffffff as ::core::ffi::c_long as COLORREF,
];
unsafe extern "C" fn CFn_HookCallChk32(mut lpcf: *const CHOOSEFONTW) -> BOOL {
    if !lpcf.is_null() {
        if (*lpcf).Flags & CF_ENABLEHOOK as DWORD != 0 {
            if core::ptr::addr_of!((*lpcf).lpfnHook).read_unaligned().is_some() {
                return (TRUE) as BOOL;
            }
        }
    }
    return (FALSE) as BOOL;
}
unsafe extern "C" fn AddFontFamily(
    mut lpElfex: *const ENUMLOGFONTEXW,
    mut lpNTM: *const NEWTEXTMETRICEXW,
    mut nFontType: UINT,
    mut lpcf: *const CHOOSEFONTW,
    mut hwnd: HWND,
    mut e: LPCFn_ENUMSTRUCT,
) -> INT {
    let mut i: ::core::ffi::c_int = 0;
    let mut w: WORD = 0;
    let mut lplf: *const LOGFONTW = &raw const (*lpElfex).elfLogFont;
    WINE_TRACE!("font=%s (nFontType=%d)\n", debugstr_w(&raw const (*lplf).lfFaceName as *const WCHAR), nFontType);
    if (*lpcf).Flags & CF_FIXEDPITCHONLY as DWORD != 0 {
        if (*lplf).lfPitchAndFamily as ::core::ffi::c_int & (FIXED_PITCH as i32) == 0 {
            return 1 as INT;
        }
    }
    if (*lpcf).Flags & CF_ANSIONLY as DWORD != 0 {
        if (*lplf).lfCharSet as ::core::ffi::c_int != (ANSI_CHARSET as i32) {
            return 1 as INT;
        }
    }
    if (*lpcf).Flags & CF_TTONLY as DWORD != 0 {
        if nFontType & TRUETYPE_FONTTYPE as UINT == 0 {
            return 1 as INT;
        }
    }
    if (*lpcf).Flags & CF_NOVERTFONTS as DWORD != 0 {
        if (*lplf).lfFaceName[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '@' as i32
        {
            return 1 as INT;
        }
    }
    if !e.is_null() {
        (*e).added += 1;
    }
    i = SendMessageW(
        hwnd,
        CB_FINDSTRINGEXACT as UINT,
        0 as WPARAM,
        &raw const (*lplf).lfFaceName as *const WCHAR as LPARAM,
    ) as ::core::ffi::c_int;
    if i == CB_ERR {
        i = SendMessageW(
            hwnd,
            CB_ADDSTRING as UINT,
            0 as WPARAM,
            &raw const (*lplf).lfFaceName as *const WCHAR as LPARAM,
        ) as ::core::ffi::c_int;
        if i != CB_ERR {
            w = (((*lplf).lfPitchAndFamily as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | ((*lpNTM).ntmTm.ntmFlags as DWORD_PTR >> 16 as ::core::ffi::c_int
                    & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int) as WORD;
            SendMessageW(
                hwnd,
                CB_SETITEMDATA as UINT,
                i as WPARAM,
                ((nFontType as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as DWORD
                    | ((w as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as DWORD)
                        << 16 as ::core::ffi::c_int) as LONG as LPARAM,
            );
        }
    }
    return 1 as INT;
}
unsafe extern "system" fn FontFamilyEnumProc(
    mut lpElfex: *const ENUMLOGFONTEXW,
    mut metrics: *const TEXTMETRICW,
    mut dwFontType: DWORD,
    mut lParam: LPARAM,
) -> INT {
    let mut e: LPCFn_ENUMSTRUCT = ::core::ptr::null_mut::<CFn_ENUMSTRUCT>();
    e = lParam as LPCFn_ENUMSTRUCT;
    return AddFontFamily(
        lpElfex,
        metrics as *const NEWTEXTMETRICEXW,
        dwFontType as UINT,
        (*e).lpcf32w as *const CHOOSEFONTW,
        (*e).hWnd1,
        e,
    );
}
unsafe extern "C" fn SetFontStylesToCombo2(
    mut hwnd: HWND,
    mut hdc: HDC,
    mut lplf: *const LOGFONTW,
) -> BOOL {
    static mut fontstyles: [FONTSTYLE; 4] = [
        FONTSTYLE {
            italic: 0 as ::core::ffi::c_int,
            weight: (FW_NORMAL as i32),
            resId: IDS_FONT_REGULAR as UINT,
        },
        FONTSTYLE {
            italic: 1 as ::core::ffi::c_int,
            weight: (FW_NORMAL as i32),
            resId: IDS_FONT_ITALIC as UINT,
        },
        FONTSTYLE {
            italic: 0 as ::core::ffi::c_int,
            weight: (FW_BOLD as i32),
            resId: IDS_FONT_BOLD as UINT,
        },
        FONTSTYLE {
            italic: 1 as ::core::ffi::c_int,
            weight: (FW_BOLD as i32),
            resId: IDS_FONT_BOLD_ITALIC as UINT,
        },
    ];
    let mut hf: HFONT = ::core::ptr::null_mut::<HFONT__>();
    let mut tm: TEXTMETRICW = tagTEXTMETRICW {
        tmHeight: 0,
        tmAscent: 0,
        tmDescent: 0,
        tmInternalLeading: 0,
        tmExternalLeading: 0,
        tmAveCharWidth: 0,
        tmMaxCharWidth: 0,
        tmWeight: 0,
        tmOverhang: 0,
        tmDigitizedAspectX: 0,
        tmDigitizedAspectY: 0,
        tmFirstChar: 0,
        tmLastChar: 0,
        tmDefaultChar: 0,
        tmBreakChar: 0,
        tmItalic: 0,
        tmUnderlined: 0,
        tmStruckOut: 0,
        tmPitchAndFamily: 0,
        tmCharSet: 0,
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut lf: LOGFONTW = tagLOGFONTW {
        lfHeight: 0,
        lfWidth: 0,
        lfEscapement: 0,
        lfOrientation: 0,
        lfWeight: 0,
        lfItalic: 0,
        lfUnderline: 0,
        lfStrikeOut: 0,
        lfCharSet: 0,
        lfOutPrecision: 0,
        lfClipPrecision: 0,
        lfQuality: 0,
        lfPitchAndFamily: 0,
        lfFaceName: [0; 32],
    };
    lf = *lplf;
    i = 0 as ::core::ffi::c_int;
    while i < FSTYLES {
        lf.lfItalic = fontstyles[i as usize].italic as BYTE;
        lf.lfWeight = fontstyles[i as usize].weight as LONG;
        hf = CreateFontIndirectW(&raw mut lf);
        hf = SelectObject(hdc, hf as HGDIOBJ) as HFONT;
        GetTextMetricsW(hdc, &raw mut tm);
        hf = SelectObject(hdc, hf as HGDIOBJ) as HFONT;
        DeleteObject(hf as HGDIOBJ);
        if (fontstyles[i as usize].weight == (FW_NORMAL as ::core::ffi::c_int) && tm.tmWeight <= FW_MEDIUM as LONG
            || fontstyles[i as usize].weight == (FW_BOLD as ::core::ffi::c_int) && tm.tmWeight > FW_MEDIUM as LONG)
            && (tm.tmItalic as ::core::ffi::c_int != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                == fontstyles[i as usize].italic
        {
            let mut name: [WCHAR; 64] = [0; 64];
            LoadStringW(
                COMDLG32_hInstance,
                fontstyles[i as usize].resId,
                &raw mut name as LPWSTR,
                64 as ::core::ffi::c_int,
            );
            j = SendMessageW(
                hwnd,
                CB_ADDSTRING as UINT,
                0 as WPARAM,
                &raw mut name as *mut WCHAR as LPARAM,
            ) as ::core::ffi::c_int;
            if j == CB_ERR {
                return (TRUE) as BOOL;
            }
            j = SendMessageW(
                hwnd,
                CB_SETITEMDATA as UINT,
                j as WPARAM,
                ((tm.tmWeight as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as DWORD
                    | ((fontstyles[i as usize].italic as DWORD_PTR & 0xffff as DWORD_PTR) as WORD
                        as DWORD)
                        << 16 as ::core::ffi::c_int) as LONG as LPARAM,
            ) as ::core::ffi::c_int;
            if j == CB_ERR {
                return (TRUE) as BOOL;
            }
        }
        i += 1;
    }
    return (FALSE) as BOOL;
}
pub const FSTYLES: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
unsafe extern "C" fn AddFontSizeToCombo3(
    mut hwnd: HWND,
    mut h: UINT,
    mut lpcf: *const CHOOSEFONTW,
) -> BOOL {
    let mut j: ::core::ffi::c_int = 0;
    let mut buffer: [WCHAR; 20] = [0; 20];
    if (*lpcf).Flags & CF_LIMITSIZE as DWORD == 0
        || (*lpcf).Flags & CF_LIMITSIZE as DWORD != 0
            && h >= (*lpcf).nSizeMin as UINT
            && h <= (*lpcf).nSizeMax as UINT
    {
        swprintf(
            &raw mut buffer as *mut wchar_t,
            (::core::mem::size_of::<[WCHAR; 20]>() as size_t)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as size_t),
            &raw const RUSTCONV_WSTR_A9EDBA2FC474
                as *const wchar_t,
            h,
        );
        j = SendMessageW(
            hwnd,
            CB_FINDSTRINGEXACT as UINT,
            -(1 as ::core::ffi::c_int) as WPARAM,
            &raw mut buffer as *mut WCHAR as LPARAM,
        ) as ::core::ffi::c_int;
        if j == CB_ERR {
            j = SendMessageW(
                hwnd,
                CB_INSERTSTRING as UINT,
                -(1 as ::core::ffi::c_int) as WPARAM,
                &raw mut buffer as *mut WCHAR as LPARAM,
            ) as ::core::ffi::c_int;
            if j != CB_ERR {
                j = SendMessageW(hwnd, CB_SETITEMDATA as UINT, j as WPARAM, h as LPARAM)
                    as ::core::ffi::c_int;
            }
            if j == CB_ERR {
                return (TRUE) as BOOL;
            }
        }
    }
    return (FALSE) as BOOL;
}
unsafe extern "C" fn SetFontSizesToCombo3(mut hwnd: HWND, mut lpcf: *const CHOOSEFONTW) -> BOOL {
    static mut sizes: [BYTE; 18] = [
        6 as ::core::ffi::c_int as BYTE,
        7 as ::core::ffi::c_int as BYTE,
        8 as ::core::ffi::c_int as BYTE,
        9 as ::core::ffi::c_int as BYTE,
        10 as ::core::ffi::c_int as BYTE,
        11 as ::core::ffi::c_int as BYTE,
        12 as ::core::ffi::c_int as BYTE,
        14 as ::core::ffi::c_int as BYTE,
        16 as ::core::ffi::c_int as BYTE,
        18 as ::core::ffi::c_int as BYTE,
        20 as ::core::ffi::c_int as BYTE,
        22 as ::core::ffi::c_int as BYTE,
        24 as ::core::ffi::c_int as BYTE,
        26 as ::core::ffi::c_int as BYTE,
        28 as ::core::ffi::c_int as BYTE,
        36 as ::core::ffi::c_int as BYTE,
        48 as ::core::ffi::c_int as BYTE,
        72 as ::core::ffi::c_int as BYTE,
    ];
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < (::core::mem::size_of::<[BYTE; 18]>() as usize)
            .wrapping_div(::core::mem::size_of::<BYTE>() as usize)
    {
        if AddFontSizeToCombo3(hwnd, sizes[i as usize] as UINT, lpcf) != 0 {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}
unsafe extern "C" fn CFn_GetDC(mut lpcf: *const CHOOSEFONTW) -> HDC {
    let mut ret: HDC = if (*lpcf).Flags & CF_PRINTERFONTS as DWORD != 0 && !(*lpcf).hDC.is_null() {
        (*lpcf).hDC
    } else {
        GetDC(::core::ptr::null_mut::<HWND__>())
    };
    if ret.is_null() {
        WINE_ERR!("HDC failure!!!\n");
    }
    return ret;
}
unsafe extern "C" fn GetScreenDPI() -> ::core::ffi::c_int {
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    let mut result: ::core::ffi::c_int = 0;
    hdc = GetDC(::core::ptr::null_mut::<HWND__>());
    result = GetDeviceCaps(hdc, (LOGPIXELSY as i32));
    ReleaseDC(::core::ptr::null_mut::<HWND__>(), hdc);
    return result;
}
unsafe extern "C" fn CFn_ReleaseDC(mut lpcf: *const CHOOSEFONTW, mut hdc: HDC) {
    if !((*lpcf).Flags & CF_PRINTERFONTS as DWORD != 0 && !(*lpcf).hDC.is_null()) {
        ReleaseDC(::core::ptr::null_mut::<HWND__>(), hdc);
    }
}
unsafe extern "C" fn select_combo_item(
    mut dialog: HWND,
    mut id: ::core::ffi::c_int,
    mut sel: ::core::ffi::c_int,
) {
    let mut combo: HWND = GetDlgItem(dialog, id);
    SendMessageW(combo, CB_SETCURSEL as UINT, sel as WPARAM, 0 as LPARAM);
    SendMessageW(
        dialog,
        WM_COMMAND as UINT,
        ((id as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as DWORD
            | ((1 as ::core::ffi::c_int as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as DWORD)
                << 16 as ::core::ffi::c_int) as LONG as DWORD as WPARAM,
        combo as LPARAM,
    );
}
unsafe extern "C" fn AddFontStyle(
    mut lpElfex: *const ENUMLOGFONTEXW,
    mut lpNTM: *const NEWTEXTMETRICEXW,
    mut nFontType: UINT,
    mut lpcf: *const CHOOSEFONTW,
    mut hcmb2: HWND,
    mut hcmb3: HWND,
    mut hDlg: HWND,
) -> INT {
    let mut i: ::core::ffi::c_int = 0;
    let mut lplf: *const LOGFONTW = &raw const (*lpElfex).elfLogFont;
    let mut hcmb5: HWND = ::core::ptr::null_mut::<HWND__>();
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    WINE_TRACE!("(nFontType=%d)\n", nFontType);
    WINE_TRACE!("  %s h=%ld w=%ld e=%ld o=%ld wg=%ld i=%d u=%d s=%d ch=%d op=%d cp=%d q=%d pf=%xh\n", debugstr_w(&raw const (*lplf).lfFaceName as *const WCHAR), (*lplf).lfHeight, (*lplf).lfWidth, (*lplf).lfEscapement, (*lplf).lfOrientation, (*lplf).lfWeight, (*lplf).lfItalic as ::core::ffi::c_int, (*lplf).lfUnderline as ::core::ffi::c_int, (*lplf).lfStrikeOut as ::core::ffi::c_int, (*lplf).lfCharSet as ::core::ffi::c_int, (*lplf).lfOutPrecision as ::core::ffi::c_int, (*lplf).lfClipPrecision as ::core::ffi::c_int, (*lplf).lfQuality as ::core::ffi::c_int, (*lplf).lfPitchAndFamily as ::core::ffi::c_int);
    if nFontType & RASTER_FONTTYPE as UINT != 0 {
        let mut points: INT = 0;
        points = MulDiv(
            ((*lpNTM).ntmTm.tmHeight - (*lpNTM).ntmTm.tmInternalLeading) as ::core::ffi::c_int,
            72 as ::core::ffi::c_int,
            GetScreenDPI(),
        ) as INT;
        if AddFontSizeToCombo3(hcmb3, points as UINT, lpcf) != 0 {
            return 0 as INT;
        }
    } else if SetFontSizesToCombo3(hcmb3, lpcf) != 0 {
        return 0 as INT;
    }
    if SendMessageW(hcmb2, CB_GETCOUNT as UINT, 0 as WPARAM, 0 as LPARAM) == 0 {
        let mut res: BOOL = 0;
        hdc = CFn_GetDC(lpcf);
        if hdc.is_null() {
            return 0 as INT;
        }
        res = SetFontStylesToCombo2(hcmb2, hdc, lplf);
        CFn_ReleaseDC(lpcf, hdc);
        if res != 0 {
            return 0 as INT;
        }
    }
    hcmb5 = GetDlgItem(hDlg, (cmb5 as i32));
    if hcmb5.is_null() {
        return 1 as INT;
    }
    i = SendMessageW(
        hcmb5,
        CB_FINDSTRINGEXACT as UINT,
        0 as WPARAM,
        &raw const (*lpElfex).elfScript as *const WCHAR as LPARAM,
    ) as ::core::ffi::c_int;
    if i == CB_ERR {
        i = SendMessageW(
            hcmb5,
            CB_ADDSTRING as UINT,
            0 as WPARAM,
            &raw const (*lpElfex).elfScript as *const WCHAR as LPARAM,
        ) as ::core::ffi::c_int;
        if i != CB_ERR {
            SendMessageW(
                hcmb5,
                CB_SETITEMDATA as UINT,
                i as WPARAM,
                (*lplf).lfCharSet as LPARAM,
            );
        }
    }
    return 1 as INT;
}
unsafe extern "C" fn CFn_FitFontSize(mut hDlg: HWND, mut points: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    n = SendDlgItemMessageW(hDlg, (cmb3 as i32), CB_GETCOUNT as UINT, 0 as WPARAM, 0 as LPARAM)
        as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < n {
        if points
            == SendDlgItemMessageW(hDlg, (cmb3 as i32), CB_GETITEMDATA as UINT, i as WPARAM, 0 as LPARAM)
                as ::core::ffi::c_int
        {
            select_combo_item(hDlg, (cmb3 as i32), i);
            return;
        }
        i += 1;
    }
    SetDlgItemInt(hDlg, (cmb3 as i32), points as UINT, (TRUE) as BOOL);
}
unsafe extern "C" fn CFn_FitFontStyle(mut hDlg: HWND, mut packedstyle: LONG) -> BOOL {
    let mut id: LONG = 0;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < TEXT_EXTRAS {
        id = SendDlgItemMessageW(hDlg, (cmb2 as i32), CB_GETITEMDATA as UINT, i as WPARAM, 0 as LPARAM)
            as LONG;
        if packedstyle == id {
            select_combo_item(hDlg, (cmb2 as i32), i);
            return (TRUE) as BOOL;
        }
        i += 1;
    }
    return (FALSE) as BOOL;
}
unsafe extern "C" fn CFn_FitCharSet(mut hDlg: HWND, mut charset: ::core::ffi::c_int) -> BOOL {
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut cs: ::core::ffi::c_int = 0;
    n = SendDlgItemMessageW(hDlg, (cmb5 as i32), CB_GETCOUNT as UINT, 0 as WPARAM, 0 as LPARAM)
        as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < n {
        cs = SendDlgItemMessageW(hDlg, (cmb5 as i32), CB_GETITEMDATA as UINT, i as WPARAM, 0 as LPARAM)
            as ::core::ffi::c_int;
        if charset == cs {
            select_combo_item(hDlg, (cmb5 as i32), i);
            return (TRUE) as BOOL;
        }
        i += 1;
    }
    select_combo_item(hDlg, (cmb5 as i32), 0 as ::core::ffi::c_int);
    return (FALSE) as BOOL;
}
unsafe extern "system" fn FontStyleEnumProc(
    mut lpElfex: *const ENUMLOGFONTEXW,
    mut metrics: *const TEXTMETRICW,
    mut dwFontType: DWORD,
    mut lParam: LPARAM,
) -> INT {
    let mut s: LPCFn_ENUMSTRUCT = lParam as LPCFn_ENUMSTRUCT;
    let mut hcmb2: HWND = (*s).hWnd1;
    let mut hcmb3: HWND = (*s).hWnd2;
    let mut hDlg: HWND = GetParent(hcmb3);
    return AddFontStyle(
        lpElfex,
        metrics as *const NEWTEXTMETRICEXW,
        dwFontType as UINT,
        (*s).lpcf32w as *const CHOOSEFONTW,
        hcmb2,
        hcmb3,
        hDlg,
    );
}
unsafe extern "C" fn CFn_WMInitDialog(
    mut hDlg: HWND,
    mut lParam: LPARAM,
    mut lpcf: LPCHOOSEFONTW,
) -> LRESULT {
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut init: BOOL = (FALSE as i32);
    let mut pstyle: ::core::ffi::c_long = 0;
    let mut s: CFn_ENUMSTRUCT = CFn_ENUMSTRUCT {
        hWnd1: ::core::ptr::null_mut::<HWND__>(),
        hWnd2: ::core::ptr::null_mut::<HWND__>(),
        lpcf32w: ::core::ptr::null_mut::<tagCHOOSEFONTW>(),
        added: 0,
    };
    let mut lpxx: LPLOGFONTW = ::core::ptr::null_mut::<tagLOGFONTW>();
    let mut hcursor: HCURSOR = SetCursor(LoadCursorW(
        ::core::ptr::null_mut::<HINSTANCE__>(),
        IDC_WAIT as LPWSTR as LPCWSTR,
    ));
    SetPropW(hDlg, &raw const strWineFontData as LPCWSTR, lpcf as HANDLE);
    lpxx = (*lpcf).lpLogFont;
    WINE_TRACE!("WM_INITDIALOG lParam=%08IX\n", lParam);
    if (*lpcf).lStructSize as usize != ::core::mem::size_of::<CHOOSEFONTW>() as usize {
        WINE_ERR!("structure size failure!!!\n");
        EndDialog(hDlg, 0 as INT_PTR);
        return FALSE as LRESULT;
    }
    if himlTT.is_null() {
        himlTT = ImageList_LoadImageW(
            COMDLG32_hInstance,
            (38 as ::core::ffi::c_int as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ULONG_PTR
                as LPWSTR as LPCWSTR,
            TTBITMAP_XSIZE,
            0 as ::core::ffi::c_int,
            CLR_DEFAULT,
            IMAGE_BITMAP as UINT,
            0 as UINT,
        );
    }
    if (*lpcf).Flags & CF_EFFECTS as DWORD != 0
        && (*lpcf).Flags & CF_INITTOLOGFONTSTRUCT as DWORD != 0
    {
        if (*lpxx).lfUnderline != 0 {
            CheckDlgButton(hDlg, (chx2 as i32), TRUE as UINT);
        }
        if (*lpxx).lfStrikeOut != 0 {
            CheckDlgButton(hDlg, (chx1 as i32), TRUE as UINT);
        }
    }
    if (*lpcf).Flags & CF_SHOWHELP as DWORD == 0 || IsWindow((*lpcf).hwndOwner) == 0 {
        ShowWindow(GetDlgItem(hDlg, (pshHelp as i32)), (SW_HIDE as i32));
    }
    if (*lpcf).Flags & CF_APPLY as DWORD == 0 {
        ShowWindow(GetDlgItem(hDlg, (psh3 as i32)), (SW_HIDE as i32));
    }
    if (*lpcf).Flags & CF_NOSCRIPTSEL as DWORD != 0 {
        EnableWindow(GetDlgItem(hDlg, (cmb5 as i32)), (FALSE) as BOOL);
    }
    if (*lpcf).Flags & CF_EFFECTS as DWORD != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < TEXT_COLORS {
            let mut name: [WCHAR; 30] = [0; 30];
            if LoadStringW(
                COMDLG32_hInstance,
                (IDS_COLOR_BLACK + (i) as u32) as UINT,
                &raw mut name as LPWSTR,
                (::core::mem::size_of::<[WCHAR; 30]>() as usize)
                    .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                    as ::core::ffi::c_int,
            ) == 0 as ::core::ffi::c_int
            {
                lstrcpyW(
                    &raw mut name as LPWSTR,
                    &raw const RUSTCONV_WSTR_54B1C523DFD3 as LPCWSTR,
                );
            }
            j = SendDlgItemMessageW(
                hDlg,
                (cmb4 as i32),
                CB_ADDSTRING as UINT,
                0 as WPARAM,
                &raw mut name as *mut WCHAR as LPARAM,
            ) as ::core::ffi::c_int;
            SendDlgItemMessageW(
                hDlg,
                (cmb4 as i32),
                CB_SETITEMDATA as UINT,
                j as WPARAM,
                textcolors[i as usize] as LPARAM,
            );
            if textcolors[i as usize] == (*lpcf).rgbColors {
                SendDlgItemMessageW(hDlg, (cmb4 as i32), CB_SETCURSEL as UINT, j as WPARAM, 0 as LPARAM);
            }
            i += 1;
        }
    } else {
        ShowWindow(GetDlgItem(hDlg, (cmb4 as i32)), (SW_HIDE as i32));
        ShowWindow(GetDlgItem(hDlg, (chx1 as i32)), (SW_HIDE as i32));
        ShowWindow(GetDlgItem(hDlg, (chx2 as i32)), (SW_HIDE as i32));
        ShowWindow(GetDlgItem(hDlg, (grp1 as i32)), (SW_HIDE as i32));
        ShowWindow(GetDlgItem(hDlg, (stc4 as i32)), (SW_HIDE as i32));
    }
    hdc = CFn_GetDC(lpcf as *const CHOOSEFONTW);
    if hdc.is_null() {
        EndDialog(hDlg, 0 as INT_PTR);
        return FALSE as LRESULT;
    }
    s.hWnd1 = GetDlgItem(hDlg, (cmb1 as i32));
    s.lpcf32w = lpcf;
    loop {
        let mut elf: LOGFONTW = tagLOGFONTW {
            lfHeight: 0,
            lfWidth: 0,
            lfEscapement: 0,
            lfOrientation: 0,
            lfWeight: 0,
            lfItalic: 0,
            lfUnderline: 0,
            lfStrikeOut: 0,
            lfCharSet: 0,
            lfOutPrecision: 0,
            lfClipPrecision: 0,
            lfQuality: 0,
            lfPitchAndFamily: 0,
            lfFaceName: [0; 32],
        };
        s.added = 0 as ::core::ffi::c_int;
        elf.lfCharSet = DEFAULT_CHARSET as BYTE;
        elf.lfPitchAndFamily = 0 as BYTE;
        elf.lfFaceName[0 as ::core::ffi::c_int as usize] = '\0' as i32 as WCHAR;
        if EnumFontFamiliesExW(
            hdc,
            &raw mut elf,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "system" fn(
                        *const ENUMLOGFONTEXW,
                        *const TEXTMETRICW,
                        DWORD,
                        LPARAM,
                    ) -> INT,
                >,
                FONTENUMPROCW,
            >(Some(
                FontFamilyEnumProc,
            )),
            &raw mut s as LPARAM,
            0 as DWORD,
        ) == 0
        {
            WINE_TRACE!("EnumFontFamiliesEx returns 0\n");
            break;
        } else {
            if s.added != 0 {
                break;
            }
            if (*lpcf).Flags & CF_FIXEDPITCHONLY as DWORD != 0 {
                WINE_FIXME!("No font found with fixed pitch only, dropping flag.\n");
                (*lpcf).Flags &= !CF_FIXEDPITCHONLY as DWORD;
            } else {
                if !((*lpcf).Flags & CF_TTONLY as DWORD != 0) {
                    break;
                }
                WINE_FIXME!("No font found with truetype only, dropping flag.\n");
                (*lpcf).Flags &= !CF_TTONLY as DWORD;
            }
        }
    }
    if (*lpcf).Flags & CF_INITTOLOGFONTSTRUCT as DWORD != 0 {
        j = SendDlgItemMessageW(
            hDlg,
            (cmb1 as i32),
            CB_FINDSTRING as UINT,
            -(1 as ::core::ffi::c_int) as WPARAM,
            &raw mut (*lpxx).lfFaceName as *mut WCHAR as LPARAM,
        ) as ::core::ffi::c_int;
        if j != CB_ERR {
            let mut height: INT = (if (*lpxx).lfHeight < 0 as LONG {
                -(*lpxx).lfHeight
            } else {
                (*lpxx).lfHeight
            }) as INT;
            let mut points: INT = 0;
            let mut charset: ::core::ffi::c_int = (*lpxx).lfCharSet as ::core::ffi::c_int;
            points = MulDiv(
                height as ::core::ffi::c_int,
                72 as ::core::ffi::c_int,
                GetScreenDPI(),
            ) as INT;
            pstyle = (((if (*lpxx).lfWeight > 500 as LONG {
                700 as ::core::ffi::c_int
            } else {
                400 as ::core::ffi::c_int
            }) as DWORD_PTR
                & 0xffff as DWORD_PTR) as WORD as DWORD
                | ((((*lpxx).lfItalic as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as DWORD_PTR
                    & 0xffff as DWORD_PTR) as WORD as DWORD)
                    << 16 as ::core::ffi::c_int) as LONG
                as ::core::ffi::c_long;
            select_combo_item(hDlg, (cmb1 as i32), j);
            init = TRUE as BOOL;
            CFn_FitFontStyle(hDlg, pstyle as LONG);
            CFn_FitFontSize(hDlg, points as ::core::ffi::c_int);
            CFn_FitCharSet(hDlg, charset);
        }
    }
    if init == 0 {
        select_combo_item(hDlg, (cmb1 as i32), 0 as ::core::ffi::c_int);
        select_combo_item(hDlg, (cmb2 as i32), 0 as ::core::ffi::c_int);
        select_combo_item(hDlg, (cmb3 as i32), 0 as ::core::ffi::c_int);
        select_combo_item(hDlg, (cmb5 as i32), 0 as ::core::ffi::c_int);
    }
    SendDlgItemMessageW(hDlg, (cmb3 as i32), CB_LIMITTEXT as UINT, 5 as WPARAM, 0 as LPARAM);
    if (*lpcf).Flags & CF_USESTYLE as DWORD != 0 && !(*lpcf).lpszStyle.is_null() {
        j = SendDlgItemMessageW(
            hDlg,
            (cmb2 as i32),
            CB_FINDSTRING as UINT,
            -(1 as ::core::ffi::c_int) as WPARAM,
            (*lpcf).lpszStyle as LPARAM,
        ) as ::core::ffi::c_int;
        if j != CB_ERR {
            select_combo_item(hDlg, (cmb2 as i32), j);
        }
    }
    CFn_ReleaseDC(lpcf as *const CHOOSEFONTW, hdc);
    SetCursor(hcursor);
    return TRUE as LRESULT;
}
unsafe extern "C" fn CFn_WMMeasureItem(mut hDlg: HWND, mut lParam: LPARAM) -> LRESULT {
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    let mut hfontprev: HFONT = ::core::ptr::null_mut::<HFONT__>();
    let mut tm: TEXTMETRICW = tagTEXTMETRICW {
        tmHeight: 0,
        tmAscent: 0,
        tmDescent: 0,
        tmInternalLeading: 0,
        tmExternalLeading: 0,
        tmAveCharWidth: 0,
        tmMaxCharWidth: 0,
        tmWeight: 0,
        tmOverhang: 0,
        tmDigitizedAspectX: 0,
        tmDigitizedAspectY: 0,
        tmFirstChar: 0,
        tmLastChar: 0,
        tmDefaultChar: 0,
        tmBreakChar: 0,
        tmItalic: 0,
        tmUnderlined: 0,
        tmStruckOut: 0,
        tmPitchAndFamily: 0,
        tmCharSet: 0,
    };
    let mut lpmi: LPMEASUREITEMSTRUCT = lParam as LPMEASUREITEMSTRUCT;
    let mut height: INT = 0 as INT;
    let mut cx: INT = 0;
    if himlTT.is_null() {
        himlTT = ImageList_LoadImageW(
            COMDLG32_hInstance,
            (38 as ::core::ffi::c_int as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ULONG_PTR
                as LPWSTR as LPCWSTR,
            TTBITMAP_XSIZE,
            0 as ::core::ffi::c_int,
            CLR_DEFAULT,
            IMAGE_BITMAP as UINT,
            0 as UINT,
        );
    }
    ImageList_GetIconSize(himlTT, &raw mut cx, &raw mut height);
    (*lpmi).itemHeight = (height as ::core::ffi::c_int + 2 as ::core::ffi::c_int) as UINT;
    hdc = GetDC(hDlg);
    if hdc.is_null() {
        return 0 as LRESULT;
    }
    hfontprev = SelectObject(
        hdc,
        SendMessageW(hDlg, WM_GETFONT as UINT, 0 as WPARAM, 0 as LPARAM) as HFONT as HGDIOBJ,
    ) as HFONT;
    GetTextMetricsW(hdc, &raw mut tm);
    if tm.tmHeight as ::core::ffi::c_ulong > (*lpmi).itemHeight as ::core::ffi::c_ulong {
        (*lpmi).itemHeight = tm.tmHeight as UINT;
    }
    SelectObject(hdc, hfontprev as HGDIOBJ);
    ReleaseDC(hDlg, hdc);
    return 0 as LRESULT;
}
unsafe extern "C" fn CFn_WMDrawItem(mut lParam: LPARAM) -> LRESULT {
    let mut hBrush: HBRUSH = ::core::ptr::null_mut::<HBRUSH__>();
    let mut buffer: [WCHAR; 40] = [0; 40];
    let mut cr: COLORREF = 0;
    let mut oldText: COLORREF = 0 as COLORREF;
    let mut oldBk: COLORREF = 0 as COLORREF;
    let mut rect: RECT = tagRECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut nFontType: ::core::ffi::c_int = 0;
    let mut cx: ::core::ffi::c_int = 0;
    let mut cy: ::core::ffi::c_int = 0;
    let mut idx: ::core::ffi::c_int = 0;
    let mut lpdi: LPDRAWITEMSTRUCT = lParam as LPDRAWITEMSTRUCT;
    if (*lpdi).itemID == -(1 as ::core::ffi::c_int) as UINT {
        DrawFocusRect((*lpdi).hDC, &raw mut (*lpdi).rcItem as LPCRECT);
    } else {
        if (*lpdi).CtlType == ODT_COMBOBOX as UINT {
            if (*lpdi).itemState & ODS_SELECTED as UINT != 0 {
                hBrush = GetSysColorBrush((COLOR_HIGHLIGHT as i32));
                oldText = SetTextColor((*lpdi).hDC, GetSysColor((COLOR_HIGHLIGHTTEXT as i32)) as COLORREF);
                oldBk = SetBkColor((*lpdi).hDC, GetSysColor((COLOR_HIGHLIGHT as i32)) as COLORREF);
            } else {
                hBrush = SelectObject((*lpdi).hDC, GetStockObject((LTGRAY_BRUSH as i32))) as HBRUSH;
                SelectObject((*lpdi).hDC, hBrush as HGDIOBJ);
            }
            FillRect((*lpdi).hDC, &raw mut (*lpdi).rcItem as LPCRECT, hBrush);
        } else {
            return TRUE as LRESULT;
        }
        rect = (*lpdi).rcItem;
        match (*lpdi).CtlID {
            1136 => {
                ImageList_GetIconSize(himlTT, &raw mut cx, &raw mut cy);
                SendMessageW(
                    (*lpdi).hwndItem,
                    CB_GETLBTEXT as UINT,
                    (*lpdi).itemID as WPARAM,
                    &raw mut buffer as *mut WCHAR as LPARAM,
                );
                TextOutW(
                    (*lpdi).hDC,
                    ((*lpdi).rcItem.left + cx as LONG + 4 as LONG) as ::core::ffi::c_int,
                    (*lpdi).rcItem.top as ::core::ffi::c_int,
                    &raw mut buffer as *mut WCHAR as LPCWSTR,
                    lstrlenW(&raw mut buffer as *mut WCHAR as LPCWSTR),
                );
                nFontType = SendMessageW(
                    (*lpdi).hwndItem,
                    CB_GETITEMDATA as UINT,
                    (*lpdi).itemID as WPARAM,
                    0 as LPARAM,
                ) as ::core::ffi::c_int;
                idx = -(1 as ::core::ffi::c_int);
                if nFontType & (TRUETYPE_FONTTYPE as ::core::ffi::c_int) != 0 {
                    idx = 0 as ::core::ffi::c_int;
                    if nFontType & (NTM_TT_OPENTYPE as ::core::ffi::c_int) != 0 {
                        idx = 2 as ::core::ffi::c_int;
                    }
                } else if nFontType & (NTM_PS_OPENTYPE as ::core::ffi::c_int) != 0 {
                    idx = 3 as ::core::ffi::c_int;
                } else if nFontType & (NTM_TYPE1 as ::core::ffi::c_int) != 0 {
                    idx = 4 as ::core::ffi::c_int;
                } else if nFontType & (DEVICE_FONTTYPE as ::core::ffi::c_int) != 0 {
                    idx = 1 as ::core::ffi::c_int;
                }
                if idx >= 0 as ::core::ffi::c_int {
                    ImageList_Draw(
                        himlTT,
                        idx,
                        (*lpdi).hDC,
                        (*lpdi).rcItem.left as ::core::ffi::c_int,
                        (((*lpdi).rcItem.top + (*lpdi).rcItem.bottom - cy as LONG) / 2 as LONG)
                            as ::core::ffi::c_int,
                        ILD_TRANSPARENT as UINT,
                    );
                }
            }
            1137 | 1138 | 1140 => {
                SendMessageW(
                    (*lpdi).hwndItem,
                    CB_GETLBTEXT as UINT,
                    (*lpdi).itemID as WPARAM,
                    &raw mut buffer as *mut WCHAR as LPARAM,
                );
                TextOutW(
                    (*lpdi).hDC,
                    (*lpdi).rcItem.left as ::core::ffi::c_int,
                    (*lpdi).rcItem.top as ::core::ffi::c_int,
                    &raw mut buffer as *mut WCHAR as LPCWSTR,
                    lstrlenW(&raw mut buffer as *mut WCHAR as LPCWSTR),
                );
            }
            1139 => {
                SendMessageW(
                    (*lpdi).hwndItem,
                    CB_GETLBTEXT as UINT,
                    (*lpdi).itemID as WPARAM,
                    &raw mut buffer as *mut WCHAR as LPARAM,
                );
                TextOutW(
                    (*lpdi).hDC,
                    ((*lpdi).rcItem.left + 25 as LONG + 5 as LONG) as ::core::ffi::c_int,
                    (*lpdi).rcItem.top as ::core::ffi::c_int,
                    &raw mut buffer as *mut WCHAR as LPCWSTR,
                    lstrlenW(&raw mut buffer as *mut WCHAR as LPCWSTR),
                );
                cr = SendMessageW(
                    (*lpdi).hwndItem,
                    CB_GETITEMDATA as UINT,
                    (*lpdi).itemID as WPARAM,
                    0 as LPARAM,
                ) as COLORREF;
                hBrush = CreateSolidBrush(cr);
                if !hBrush.is_null() {
                    hBrush = SelectObject((*lpdi).hDC, hBrush as HGDIOBJ) as HBRUSH;
                    rect.right = rect.left + 25 as LONG;
                    rect.top += 1;
                    rect.left += 5 as LONG;
                    rect.bottom -= 1;
                    Rectangle(
                        (*lpdi).hDC,
                        rect.left as ::core::ffi::c_int,
                        rect.top as ::core::ffi::c_int,
                        rect.right as ::core::ffi::c_int,
                        rect.bottom as ::core::ffi::c_int,
                    );
                    DeleteObject(SelectObject((*lpdi).hDC, hBrush as HGDIOBJ));
                }
                rect = (*lpdi).rcItem;
                rect.left += (25 as ::core::ffi::c_int + 5 as ::core::ffi::c_int) as LONG;
            }
            _ => return TRUE as LRESULT,
        }
        if (*lpdi).itemState & ODS_SELECTED as UINT != 0 {
            SetTextColor((*lpdi).hDC, oldText);
            SetBkColor((*lpdi).hDC, oldBk);
        }
    }
    return TRUE as LRESULT;
}
unsafe extern "C" fn get_dialog_font_point_size(mut hDlg: HWND, mut cf: *mut CHOOSEFONTW) -> INT {
    let mut invalid_size: BOOL = (FALSE as i32);
    let mut i: INT = 0;
    let mut size: INT = 0;
    i = SendDlgItemMessageW(hDlg, (cmb3 as i32), CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM) as INT;
    if i != CB_ERR {
        size = (SendDlgItemMessageW(
            hDlg,
            0x472 as ::core::ffi::c_int,
            336 as UINT,
            i as WPARAM,
            0 as LPARAM,
        ) as DWORD_PTR
            & 0xffff as DWORD_PTR) as WORD as INT;
    } else {
        let mut buffW: [WCHAR; 8] = [0; 8];
        let mut endptrW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        GetDlgItemTextW(
            hDlg,
            (cmb3 as i32),
            &raw mut buffW as LPWSTR,
            (::core::mem::size_of::<[WCHAR; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                as ::core::ffi::c_int,
        );
        size = wcstol(
            &raw mut buffW as *mut WCHAR,
            &raw mut endptrW,
            10 as ::core::ffi::c_int,
        ) as INT;
        invalid_size = (size == 0 as ::core::ffi::c_int && *endptrW as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as BOOL;
        if size == 0 as ::core::ffi::c_int {
            size = 10 as ::core::ffi::c_int as INT;
        }
    }
    (*cf).iPointSize = 10 as INT * size;
    (*(*cf).lpLogFont).lfHeight = -MulDiv(
        (*cf).iPointSize as ::core::ffi::c_int,
        GetScreenDPI(),
        720 as ::core::ffi::c_int,
    ) as LONG;
    return if invalid_size != 0 { -(1 as INT) } else { size };
}
unsafe extern "C" fn CFn_WMCommand(
    mut hDlg: HWND,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
    mut lpcf: LPCHOOSEFONTW,
) -> LRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_long = 0;
    let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
    let mut cmb_selected_by_edit: BOOL = (FALSE as i32);
    if lpcf.is_null() {
        return FALSE as LRESULT;
    }
    if (wParam >> 16 as ::core::ffi::c_int & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_int
        == (CBN_EDITCHANGE as i32)
    {
        let mut idx: ::core::ffi::c_int = 0;
        let mut str_edit: [WCHAR; 256] = [0; 256];
        let mut str_cmb: [WCHAR; 256] = [0; 256];
        let mut cmb: ::core::ffi::c_int =
            (wParam & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_int;
        GetDlgItemTextW(
            hDlg,
            cmb,
            &raw mut str_edit as LPWSTR,
            (::core::mem::size_of::<[WCHAR; 256]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                as ::core::ffi::c_int,
        );
        idx = SendDlgItemMessageW(
            hDlg,
            cmb,
            CB_FINDSTRING as UINT,
            -(1 as ::core::ffi::c_int) as WPARAM,
            &raw mut str_edit as *mut WCHAR as LPARAM,
        ) as ::core::ffi::c_int;
        if idx != -(1 as ::core::ffi::c_int) {
            SendDlgItemMessageW(
                hDlg,
                cmb,
                CB_GETLBTEXT as UINT,
                idx as WPARAM,
                &raw mut str_cmb as *mut WCHAR as LPARAM,
            );
            if lstrcmpiW(
                &raw mut str_edit as *mut WCHAR as LPCWSTR,
                &raw mut str_cmb as *mut WCHAR as LPCWSTR,
            ) == 0 as ::core::ffi::c_int
            {
                SendDlgItemMessageW(hDlg, cmb, CB_SETCURSEL as UINT, idx as WPARAM, 0 as LPARAM);
                SendDlgItemMessageW(
                    hDlg,
                    cmb,
                    CB_SETEDITSEL as UINT,
                    0 as WPARAM,
                    -(1 as ::core::ffi::c_int) as LPARAM,
                );
                cmb_selected_by_edit = TRUE as BOOL;
            }
        }
    }
    WINE_TRACE!("WM_COMMAND wParam=%08IX lParam=%08IX\n", wParam, lParam);
    match ((wParam & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_int) as u32 {
        cmb1 => {
            if (wParam >> 16 as ::core::ffi::c_int & 0xffff as DWORD_PTR) as WORD
                as ::core::ffi::c_int
                == (CBN_SELCHANGE as i32)
                || cmb_selected_by_edit != 0
            {
                let mut pointsize: INT = 0;
                let mut pstyle: LONG = 0;
                let mut charset: ::core::ffi::c_int = 0;
                let mut idx_0: ::core::ffi::c_int = 0;
                hdc = CFn_GetDC(lpcf as *const CHOOSEFONTW);
                if hdc.is_null() {
                    EndDialog(hDlg, 0 as INT_PTR);
                    return TRUE as LRESULT;
                }
                idx_0 =
                    SendDlgItemMessageW(hDlg, (cmb3 as i32), CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM)
                        as ::core::ffi::c_int;
                pointsize = SendDlgItemMessageW(
                    hDlg,
                    (cmb3 as i32),
                    CB_GETITEMDATA as UINT,
                    idx_0 as WPARAM,
                    0 as LPARAM,
                ) as ::core::ffi::c_int as INT;
                idx_0 =
                    SendDlgItemMessageW(hDlg, (cmb2 as i32), CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM)
                        as ::core::ffi::c_int;
                pstyle = SendDlgItemMessageW(
                    hDlg,
                    (cmb2 as i32),
                    CB_GETITEMDATA as UINT,
                    idx_0 as WPARAM,
                    0 as LPARAM,
                ) as LONG;
                idx_0 =
                    SendDlgItemMessageW(hDlg, (cmb5 as i32), CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM)
                        as ::core::ffi::c_int;
                charset = SendDlgItemMessageW(
                    hDlg,
                    (cmb5 as i32),
                    CB_GETITEMDATA as UINT,
                    idx_0 as WPARAM,
                    0 as LPARAM,
                ) as ::core::ffi::c_int;
                SendDlgItemMessageW(
                    hDlg,
                    (cmb2 as i32),
                    CB_RESETCONTENT as UINT,
                    0 as WPARAM,
                    0 as LPARAM,
                );
                SendDlgItemMessageW(
                    hDlg,
                    (cmb3 as i32),
                    CB_RESETCONTENT as UINT,
                    0 as WPARAM,
                    0 as LPARAM,
                );
                SendDlgItemMessageW(
                    hDlg,
                    (cmb5 as i32),
                    CB_RESETCONTENT as UINT,
                    0 as WPARAM,
                    0 as LPARAM,
                );
                i = SendDlgItemMessageW(hDlg, (cmb1 as i32), CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM)
                    as ::core::ffi::c_int;
                if i != CB_ERR {
                    let mut hcursor: HCURSOR = SetCursor(LoadCursorW(
                        ::core::ptr::null_mut::<HINSTANCE__>(),
                        IDC_WAIT as LPWSTR as LPCWSTR,
                    ));
                    let mut s: CFn_ENUMSTRUCT = CFn_ENUMSTRUCT {
                        hWnd1: ::core::ptr::null_mut::<HWND__>(),
                        hWnd2: ::core::ptr::null_mut::<HWND__>(),
                        lpcf32w: ::core::ptr::null_mut::<tagCHOOSEFONTW>(),
                        added: 0,
                    };
                    let mut enumlf: LOGFONTW = tagLOGFONTW {
                        lfHeight: 0,
                        lfWidth: 0,
                        lfEscapement: 0,
                        lfOrientation: 0,
                        lfWeight: 0,
                        lfItalic: 0,
                        lfUnderline: 0,
                        lfStrikeOut: 0,
                        lfCharSet: 0,
                        lfOutPrecision: 0,
                        lfClipPrecision: 0,
                        lfQuality: 0,
                        lfPitchAndFamily: 0,
                        lfFaceName: [0; 32],
                    };
                    SendDlgItemMessageW(
                        hDlg,
                        (cmb1 as i32),
                        CB_GETLBTEXT as UINT,
                        i as WPARAM,
                        &raw mut enumlf.lfFaceName as *mut WCHAR as LPARAM,
                    );
                    WINE_TRACE!("WM_COMMAND/cmb1 =>%s\n", debugstr_w(&raw mut enumlf.lfFaceName as *mut WCHAR));
                    s.hWnd1 = GetDlgItem(hDlg, (cmb2 as i32));
                    s.hWnd2 = GetDlgItem(hDlg, (cmb3 as i32));
                    s.lpcf32w = lpcf;
                    enumlf.lfCharSet = DEFAULT_CHARSET as BYTE;
                    enumlf.lfPitchAndFamily = 0 as BYTE;
                    EnumFontFamiliesExW(
                        hdc,
                        &raw mut enumlf,
                        ::core::mem::transmute::<
                            Option<
                                unsafe extern "system" fn(
                                    *const ENUMLOGFONTEXW,
                                    *const TEXTMETRICW,
                                    DWORD,
                                    LPARAM,
                                ) -> INT,
                            >,
                            FONTENUMPROCW,
                        >(Some(
                            FontStyleEnumProc,
                        )),
                        &raw mut s as LPARAM,
                        0 as DWORD,
                    );
                    CFn_FitFontStyle(hDlg, pstyle);
                    if pointsize != CB_ERR {
                        CFn_FitFontSize(hDlg, pointsize as ::core::ffi::c_int);
                    }
                    if charset != CB_ERR {
                        CFn_FitCharSet(hDlg, charset);
                    }
                    SetCursor(hcursor);
                }
                CFn_ReleaseDC(lpcf as *const CHOOSEFONTW, hdc);
            }
        }
        chx1 | chx2 | cmb2 | cmb3 | cmb5 => {
            if (wParam >> 16 as ::core::ffi::c_int & 0xffff as DWORD_PTR) as WORD
                as ::core::ffi::c_int
                == (CBN_SELCHANGE as i32)
                || (wParam >> 16 as ::core::ffi::c_int & 0xffff as DWORD_PTR) as WORD
                    as ::core::ffi::c_int
                    == (BN_CLICKED as i32)
                || cmb_selected_by_edit != 0
            {
                let mut str: [WCHAR; 256] = [0; 256];
                let mut wininfo: WINDOWINFO = tagWINDOWINFO {
                    cbSize: 0,
                    rcWindow: tagRECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    },
                    rcClient: tagRECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    },
                    dwStyle: 0,
                    dwExStyle: 0,
                    dwWindowStatus: 0,
                    cxWindowBorders: 0,
                    cyWindowBorders: 0,
                    atomWindowType: 0,
                    wCreatorVersion: 0,
                };
                let mut lpxx: LPLOGFONTW = (*lpcf).lpLogFont;
                WINE_TRACE!("WM_COMMAND/cmb2,3 =%08IX\n", lParam);
                i = SendDlgItemMessageW(hDlg, (cmb1 as i32), CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM)
                    as ::core::ffi::c_int;
                if i == CB_ERR {
                    GetDlgItemTextW(
                        hDlg,
                        (cmb1 as i32),
                        &raw mut str as LPWSTR,
                        (::core::mem::size_of::<[WCHAR; 256]>() as usize)
                            .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                            as ::core::ffi::c_int,
                    );
                } else {
                    SendDlgItemMessageW(
                        hDlg,
                        (cmb1 as i32),
                        CB_GETLBTEXT as UINT,
                        i as WPARAM,
                        &raw mut str as *mut WCHAR as LPARAM,
                    );
                    l = SendDlgItemMessageW(
                        hDlg,
                        (cmb1 as i32),
                        CB_GETITEMDATA as UINT,
                        i as WPARAM,
                        0 as LPARAM,
                    ) as ::core::ffi::c_long;
                    (*lpcf).nFontType = (l as DWORD_PTR & 0xffff as DWORD_PTR) as WORD;
                    (*lpxx).lfPitchAndFamily =
                        ((l as DWORD_PTR >> 16 as ::core::ffi::c_int & 0xffff as DWORD_PTR) as WORD
                            as ::core::ffi::c_int
                            >> 8 as ::core::ffi::c_int) as BYTE;
                }
                lstrcpynW(
                    &raw mut (*lpxx).lfFaceName as LPWSTR,
                    &raw mut str as *mut WCHAR as LPCWSTR,
                    (::core::mem::size_of::<[WCHAR; 32]>() as usize)
                        .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                        as ::core::ffi::c_int,
                );
                i = SendDlgItemMessageW(hDlg, (cmb2 as i32), CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM)
                    as ::core::ffi::c_int;
                if i != CB_ERR {
                    l = SendDlgItemMessageW(
                        hDlg,
                        (cmb2 as i32),
                        CB_GETITEMDATA as UINT,
                        i as WPARAM,
                        0 as LPARAM,
                    ) as ::core::ffi::c_long;
                    (*lpxx).lfItalic = (l as DWORD_PTR >> 16 as ::core::ffi::c_int
                        & 0xffff as DWORD_PTR) as WORD
                        as BYTE;
                    if 0 as ::core::ffi::c_int != (*lpxx).lfItalic as ::core::ffi::c_int {
                        (*lpcf).nFontType =
                            ((*lpcf).nFontType as ::core::ffi::c_int | (ITALIC_FONTTYPE as i32)) as WORD;
                    }
                    (*lpxx).lfWeight = (l as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as LONG;
                    if (*lpxx).lfWeight > FW_MEDIUM as LONG {
                        (*lpcf).nFontType =
                            ((*lpcf).nFontType as ::core::ffi::c_int | (BOLD_FONTTYPE as i32)) as WORD;
                    }
                }
                get_dialog_font_point_size(hDlg, lpcf as *mut CHOOSEFONTW);
                if (*lpcf).Flags & CF_NOSCRIPTSEL as DWORD != 0 {
                    (*lpxx).lfCharSet = DEFAULT_CHARSET as BYTE;
                } else {
                    i = SendDlgItemMessageW(
                        hDlg,
                        (cmb5 as i32),
                        CB_GETCURSEL as UINT,
                        0 as WPARAM,
                        0 as LPARAM,
                    ) as ::core::ffi::c_int;
                    if i != CB_ERR {
                        (*lpxx).lfCharSet = SendDlgItemMessageW(
                            hDlg,
                            (cmb5 as i32),
                            CB_GETITEMDATA as UINT,
                            i as WPARAM,
                            0 as LPARAM,
                        ) as BYTE;
                    } else {
                        (*lpxx).lfCharSet = DEFAULT_CHARSET as BYTE;
                    }
                }
                (*lpxx).lfStrikeOut = IsDlgButtonChecked(hDlg, (chx1 as i32)) as BYTE;
                (*lpxx).lfUnderline = IsDlgButtonChecked(hDlg, (chx2 as i32)) as BYTE;
                (*lpxx).lfEscapement = 0 as LONG;
                (*lpxx).lfOrientation = (*lpxx).lfEscapement;
                (*lpxx).lfWidth = (*lpxx).lfOrientation;
                (*lpxx).lfOutPrecision = OUT_DEFAULT_PRECIS as BYTE;
                (*lpxx).lfClipPrecision = CLIP_DEFAULT_PRECIS as BYTE;
                (*lpxx).lfQuality = DEFAULT_QUALITY as BYTE;
                wininfo.cbSize = ::core::mem::size_of::<WINDOWINFO>() as DWORD;
                if GetWindowInfo(GetDlgItem(hDlg, (stc5 as i32)), &raw mut wininfo) != 0 {
                    MapWindowPoints(
                        ::core::ptr::null_mut::<HWND__>(),
                        hDlg,
                        &raw mut wininfo.rcWindow as LPPOINT,
                        2 as UINT,
                    );
                    InvalidateRect(hDlg, &raw mut wininfo.rcWindow as LPCRECT, (TRUE) as BOOL);
                }
            }
        }
        cmb4 => {
            i = SendDlgItemMessageW(hDlg, (cmb4 as i32), CB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM)
                as ::core::ffi::c_int;
            if i != CB_ERR {
                let mut wininfo_0: WINDOWINFO = tagWINDOWINFO {
                    cbSize: 0,
                    rcWindow: tagRECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    },
                    rcClient: tagRECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    },
                    dwStyle: 0,
                    dwExStyle: 0,
                    dwWindowStatus: 0,
                    cxWindowBorders: 0,
                    cyWindowBorders: 0,
                    atomWindowType: 0,
                    wCreatorVersion: 0,
                };
                (*lpcf).rgbColors = SendDlgItemMessageW(
                    hDlg,
                    (cmb4 as i32),
                    CB_GETITEMDATA as UINT,
                    i as WPARAM,
                    0 as LPARAM,
                ) as DWORD;
                wininfo_0.cbSize = ::core::mem::size_of::<WINDOWINFO>() as DWORD;
                if GetWindowInfo(GetDlgItem(hDlg, (stc5 as i32)), &raw mut wininfo_0) != 0 {
                    MapWindowPoints(
                        ::core::ptr::null_mut::<HWND__>(),
                        hDlg,
                        &raw mut wininfo_0.rcWindow as LPPOINT,
                        2 as UINT,
                    );
                    InvalidateRect(hDlg, &raw mut wininfo_0.rcWindow as LPCRECT, (TRUE) as BOOL);
                }
            }
        }
        psh15 => {
            i = RegisterWindowMessageW(HELPMSGSTRINGW.as_ptr() as LPCWSTR) as ::core::ffi::c_int;
            if !(*lpcf).hwndOwner.is_null() {
                SendMessageW(
                    (*lpcf).hwndOwner,
                    i as UINT,
                    0 as WPARAM,
                    GetPropW(hDlg, &raw const strWineFontData as LPCWSTR) as LPARAM,
                );
            }
        }
        IDOK => {
            let mut msgW: [WCHAR; 80] = [0; 80];
            let mut pointsize_0: INT = 0;
            pointsize_0 = get_dialog_font_point_size(hDlg, lpcf as *mut CHOOSEFONTW);
            if pointsize_0 == -(1 as ::core::ffi::c_int) {
                LoadStringW(
                    COMDLG32_hInstance,
                    IDS_FONT_SIZE_INPUT as UINT,
                    &raw mut msgW as LPWSTR,
                    (::core::mem::size_of::<[WCHAR; 80]>() as usize)
                        .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                        as ::core::ffi::c_int,
                );
                MessageBoxW(
                    hDlg,
                    &raw mut msgW as *mut WCHAR as LPCWSTR,
                    ::core::ptr::null::<WCHAR>(),
                    (MB_OK | MB_ICONINFORMATION) as UINT,
                );
                return TRUE as LRESULT;
            }
            if (*lpcf).Flags & CF_LIMITSIZE as DWORD == 0
                || (*lpcf).Flags & CF_LIMITSIZE as DWORD != 0
                    && (*lpcf).iPointSize >= 10 as INT * (*lpcf).nSizeMin
                    && (*lpcf).iPointSize <= 10 as INT * (*lpcf).nSizeMax
            {
                EndDialog(hDlg, TRUE as INT_PTR);
            } else {
                let mut format: [WCHAR; 80] = [0; 80];
                let mut args: [DWORD_PTR; 2] = [0; 2];
                LoadStringW(
                    COMDLG32_hInstance,
                    IDS_FONT_SIZE as UINT,
                    &raw mut format as LPWSTR,
                    (::core::mem::size_of::<[WCHAR; 80]>() as usize)
                        .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                        as ::core::ffi::c_int,
                );
                args[0 as ::core::ffi::c_int as usize] = (*lpcf).nSizeMin as DWORD_PTR;
                args[1 as ::core::ffi::c_int as usize] = (*lpcf).nSizeMax as DWORD_PTR;
                FormatMessageW(
                    (FORMAT_MESSAGE_FROM_STRING | FORMAT_MESSAGE_ARGUMENT_ARRAY) as DWORD,
                    &raw mut format as *mut WCHAR as LPCVOID,
                    0 as DWORD,
                    0 as DWORD,
                    &raw mut msgW as LPWSTR,
                    (::core::mem::size_of::<[WCHAR; 80]>() as usize)
                        .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                        as DWORD,
                    &raw mut args as *mut DWORD_PTR as *mut va_list,
                );
                MessageBoxW(
                    hDlg,
                    &raw mut msgW as *mut WCHAR as LPCWSTR,
                    ::core::ptr::null::<WCHAR>(),
                    MB_OK as UINT,
                );
            }
            return 1 as LRESULT;
        }
        IDCANCEL => {
            EndDialog(hDlg, FALSE as INT_PTR);
            return 1 as LRESULT;
        }
        _ => {}
    }
    return 0 as LRESULT;
}
unsafe extern "C" fn CFn_WMDestroy(mut hwnd: HWND, mut lpcfw: LPCHOOSEFONTW) -> LRESULT {
    let mut lpcfa: LPCHOOSEFONTA = ::core::ptr::null_mut::<tagCHOOSEFONTA>();
    let mut lpszStyle: LPSTR = ::core::ptr::null_mut::<CHAR>();
    let mut lpLogFonta: LPLOGFONTA = ::core::ptr::null_mut::<tagLOGFONTA>();
    let mut len: ::core::ffi::c_int = 0;
    if lpcfw.is_null() {
        return FALSE as LRESULT;
    }
    lpcfa = GetPropW(hwnd, &raw const strWineFontData_a as LPCWSTR) as LPCHOOSEFONTA;
    lpLogFonta = (*lpcfa).lpLogFont;
    lpszStyle = (*lpcfa).lpszStyle;
    memcpy(
        lpcfa as *mut ::core::ffi::c_void,
        lpcfw as *const ::core::ffi::c_void,
        ::core::mem::size_of::<CHOOSEFONTA>() as size_t,
    );
    (*lpcfa).lpLogFont = lpLogFonta;
    (*lpcfa).lpszStyle = lpszStyle;
    memcpy(
        (*lpcfa).lpLogFont as *mut ::core::ffi::c_void,
        (*lpcfw).lpLogFont as *const ::core::ffi::c_void,
        ::core::mem::size_of::<LOGFONTA>() as size_t,
    );
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        &raw mut (*(*lpcfw).lpLogFont).lfFaceName as *mut WCHAR as LPCWSTR,
        (LF_FACESIZE as i32),
        &raw mut (*(*lpcfa).lpLogFont).lfFaceName as LPSTR,
        (LF_FACESIZE as i32),
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    if (*lpcfw).Flags & CF_USESTYLE as DWORD != 0 && !(*lpcfw).lpszStyle.is_null() {
        len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            (*lpcfw).lpszStyle as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            (*lpcfw).lpszStyle as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            (*lpcfa).lpszStyle,
            len,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        heap_free((*lpcfw).lpszStyle as *mut ::core::ffi::c_void);
    }
    heap_free((*lpcfw).lpLogFont as *mut ::core::ffi::c_void);
    heap_free(lpcfw as *mut ::core::ffi::c_void);
    SetPropW(
        hwnd,
        &raw const strWineFontData as LPCWSTR,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    );
    return TRUE as LRESULT;
}
unsafe extern "C" fn CFn_WMPaint(
    mut hDlg: HWND,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
    mut lpcf: *const CHOOSEFONTW,
) -> LRESULT {
    let mut info: WINDOWINFO = tagWINDOWINFO {
        cbSize: 0,
        rcWindow: tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        rcClient: tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        dwStyle: 0,
        dwExStyle: 0,
        dwWindowStatus: 0,
        cxWindowBorders: 0,
        cyWindowBorders: 0,
        atomWindowType: 0,
        wCreatorVersion: 0,
    };
    if lpcf.is_null() {
        return FALSE as LRESULT;
    }
    info.cbSize = ::core::mem::size_of::<WINDOWINFO>() as DWORD;
    if GetWindowInfo(GetDlgItem(hDlg, (stc5 as i32)), &raw mut info) != 0 {
        let mut ps: PAINTSTRUCT = tagPAINTSTRUCT {
            hdc: ::core::ptr::null_mut::<HDC__>(),
            fErase: 0,
            rcPaint: tagRECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            fRestore: 0,
            fIncUpdate: 0,
            rgbReserved: [0; 32],
        };
        let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
        let mut hOrigFont: HFONT = ::core::ptr::null_mut::<HFONT__>();
        let mut lf: LOGFONTW = *(*lpcf).lpLogFont;
        MapWindowPoints(
            ::core::ptr::null_mut::<HWND__>(),
            hDlg,
            &raw mut info.rcWindow as LPPOINT,
            2 as UINT,
        );
        hdc = BeginPaint(hDlg, &raw mut ps);
        WINE_TRACE!("erase %d, rect=%s\n", ps.fErase, wine_dbgstr_rect(&raw mut ps.rcPaint));
        DrawEdge(
            hdc,
            &raw mut info.rcWindow,
            EDGE_SUNKEN as UINT,
            (BF_RECT | BF_ADJUST) as UINT,
        );
        hOrigFont = SelectObject(hdc, CreateFontIndirectW(&raw mut lf) as HGDIOBJ) as HFONT;
        SetTextColor(hdc, (*lpcf).rgbColors as COLORREF);
        SetBkMode(hdc, (TRANSPARENT as i32));
        DrawTextW(
            hdc,
            sample_lang_text[CHARSET_ORDER[(*(*lpcf).lpLogFont).lfCharSet as usize] as usize],
            -(1 as ::core::ffi::c_int),
            &raw mut info.rcWindow,
            (DT_CENTER | DT_VCENTER | DT_SINGLELINE) as UINT,
        );
        DeleteObject(SelectObject(hdc, hOrigFont as HGDIOBJ));
        EndPaint(hDlg, &raw mut ps);
    }
    return FALSE as LRESULT;
}
unsafe extern "system" fn FormatCharDlgProcA(
    mut hDlg: HWND,
    mut uMsg: UINT,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
) -> INT_PTR {
    let mut lpcfw: LPCHOOSEFONTW = ::core::ptr::null_mut::<tagCHOOSEFONTW>();
    let mut lpcfa: LPCHOOSEFONTA = ::core::ptr::null_mut::<tagCHOOSEFONTA>();
    let mut res: INT_PTR = FALSE as INT_PTR;
    let mut len: ::core::ffi::c_int = 0;
    if uMsg != WM_INITDIALOG as UINT {
        lpcfw = GetPropW(hDlg, &raw const strWineFontData as LPCWSTR) as LPCHOOSEFONTW;
        if !lpcfw.is_null() && CFn_HookCallChk32(lpcfw as *const CHOOSEFONTW) != 0 {
            res = CallWindowProcA(
                ::core::mem::transmute::<LPCFHOOKPROC, WNDPROC>((*lpcfw).lpfnHook),
                hDlg,
                uMsg,
                wParam,
                lParam,
            ) as INT_PTR;
        }
        if res != 0 {
            return res;
        }
    } else {
        lpcfa = lParam as LPCHOOSEFONTA;
        SetPropW(
            hDlg,
            &raw const strWineFontData_a as LPCWSTR,
            lParam as HANDLE,
        );
        lpcfw = heap_alloc((::core::mem::size_of::<tagCHOOSEFONTW>() as SIZE_T) as _) as LPCHOOSEFONTW;
        memcpy(
            lpcfw as *mut ::core::ffi::c_void,
            lpcfa as *const ::core::ffi::c_void,
            ::core::mem::size_of::<CHOOSEFONTA>() as size_t,
        );
        (*lpcfw).lpLogFont =
            heap_alloc((::core::mem::size_of::<tagLOGFONTW>() as SIZE_T) as _) as LPLOGFONTW;
        memcpy(
            (*lpcfw).lpLogFont as *mut ::core::ffi::c_void,
            (*lpcfa).lpLogFont as *const ::core::ffi::c_void,
            ::core::mem::size_of::<LOGFONTA>() as size_t,
        );
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            &raw mut (*(*lpcfa).lpLogFont).lfFaceName as *mut CHAR as LPCSTR,
            (LF_FACESIZE as i32),
            &raw mut (*(*lpcfw).lpLogFont).lfFaceName as LPWSTR,
            (LF_FACESIZE as i32),
        );
        if (*lpcfa).Flags & CF_USESTYLE as DWORD != 0 && !(*lpcfa).lpszStyle.is_null() {
            len = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*lpcfa).lpszStyle as LPCSTR,
                -(1 as ::core::ffi::c_int),
                ::core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            );
            (*lpcfw).lpszStyle =
                heap_alloc(((len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _)
                    as LPWSTR;
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*lpcfa).lpszStyle as LPCSTR,
                -(1 as ::core::ffi::c_int),
                (*lpcfw).lpszStyle,
                len,
            );
        }
        if CFn_WMInitDialog(hDlg, lParam, lpcfw) == 0 {
            WINE_TRACE!("CFn_WMInitDialog returned FALSE\n");
            return FALSE as INT_PTR;
        }
        if CFn_HookCallChk32(lpcfw as *const CHOOSEFONTW) != 0 {
            return CallWindowProcA(
                ::core::mem::transmute::<LPCFHOOKPROC, WNDPROC>((*lpcfa).lpfnHook),
                hDlg,
                WM_INITDIALOG as UINT,
                wParam,
                lParam,
            ) as INT_PTR;
        }
    }
    match uMsg {
        44 => return CFn_WMMeasureItem(hDlg, lParam) as INT_PTR,
        43 => return CFn_WMDrawItem(lParam) as INT_PTR,
        273 => return CFn_WMCommand(hDlg, wParam, lParam, lpcfw) as INT_PTR,
        2 => return CFn_WMDestroy(hDlg, lpcfw) as INT_PTR,
        1025 => {
            let mut logfont: *mut LOGFONTA = lParam as *mut LOGFONTA;
            WINE_TRACE!("WM_CHOOSEFONT_GETLOGFONT lParam=%08IX\n", lParam);
            memcpy(
                logfont as *mut ::core::ffi::c_void,
                (*lpcfw).lpLogFont as *const ::core::ffi::c_void,
                28 as ::core::ffi::c_ulonglong as LONG as size_t,
            );
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                &raw mut (*(*lpcfw).lpLogFont).lfFaceName as *mut WCHAR as LPCWSTR,
                (LF_FACESIZE as i32),
                &raw mut (*logfont).lfFaceName as LPSTR,
                (LF_FACESIZE as i32),
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
        15 => {
            return CFn_WMPaint(hDlg, wParam, lParam, lpcfw as *const CHOOSEFONTW) as INT_PTR;
        }
        _ => {}
    }
    return res;
}
unsafe extern "system" fn FormatCharDlgProcW(
    mut hDlg: HWND,
    mut uMsg: UINT,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
) -> INT_PTR {
    let mut lpcf: LPCHOOSEFONTW = ::core::ptr::null_mut::<tagCHOOSEFONTW>();
    let mut res: INT_PTR = FALSE as INT_PTR;
    if uMsg != WM_INITDIALOG as UINT {
        lpcf = GetPropW(hDlg, &raw const strWineFontData as LPCWSTR) as LPCHOOSEFONTW;
        if !lpcf.is_null() && CFn_HookCallChk32(lpcf as *const CHOOSEFONTW) != 0 {
            res = CallWindowProcW(
                ::core::mem::transmute::<LPCFHOOKPROC, WNDPROC>((*lpcf).lpfnHook),
                hDlg,
                uMsg,
                wParam,
                lParam,
            ) as INT_PTR;
        }
        if res != 0 {
            return res;
        }
    } else {
        lpcf = lParam as LPCHOOSEFONTW;
        if CFn_WMInitDialog(hDlg, lParam, lpcf) == 0 {
            WINE_TRACE!("CFn_WMInitDialog returned FALSE\n");
            return FALSE as INT_PTR;
        }
        if CFn_HookCallChk32(lpcf as *const CHOOSEFONTW) != 0 {
            return CallWindowProcW(
                ::core::mem::transmute::<LPCFHOOKPROC, WNDPROC>((*lpcf).lpfnHook),
                hDlg,
                WM_INITDIALOG as UINT,
                wParam,
                lParam,
            ) as INT_PTR;
        }
    }
    match uMsg {
        44 => return CFn_WMMeasureItem(hDlg, lParam) as INT_PTR,
        43 => return CFn_WMDrawItem(lParam) as INT_PTR,
        273 => return CFn_WMCommand(hDlg, wParam, lParam, lpcf) as INT_PTR,
        2 => return TRUE as INT_PTR,
        1025 => {
            WINE_TRACE!("WM_CHOOSEFONT_GETLOGFONT lParam=%08IX\n", lParam);
            memcpy(
                lParam as *mut LOGFONTW as *mut ::core::ffi::c_void,
                (*lpcf).lpLogFont as *const ::core::ffi::c_void,
                ::core::mem::size_of::<LOGFONTW>() as size_t,
            );
        }
        15 => {
            return CFn_WMPaint(hDlg, wParam, lParam, lpcf as *const CHOOSEFONTW) as INT_PTR;
        }
        _ => {}
    }
    return res;
}

#[repr(C)]
pub struct CFn_ENUMSTRUCT {
    pub hWnd1: HWND,
    pub hWnd2: HWND,
    pub lpcf32w: LPCHOOSEFONTW,
    pub added: i32,
}
pub type LPCFn_ENUMSTRUCT = *mut CFn_ENUMSTRUCT;

pub const TTBITMAP_XSIZE: i32 = 20;

#[repr(C)]
pub struct cfflags_entry {
    pub mask: DWORD,
    pub name: *const i8,
}
unsafe impl Sync for cfflags_entry {}
