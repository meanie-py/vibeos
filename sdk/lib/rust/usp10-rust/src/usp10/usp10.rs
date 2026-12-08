use crate::usp10::bidi::BIDI_DetermineLevels;
use crate::usp10::bidi::BIDI_GetStrengths;
use crate::usp10::bidi::BIDI_ReorderL2vLevel;
use crate::usp10::bidi::BIDI_ReorderV2lLevel;
use crate::usp10::breaking::BREAK_line;
use crate::usp10::opentype::OpenType_CMAP_GetGlyphIndex;
use crate::usp10::shape::SHAPE_ApplyDefaultOpentypeFeatures;
use crate::usp10::shape::SHAPE_ApplyOpenTypePositions;
use crate::usp10::shape::SHAPE_CharGlyphProp;
use crate::usp10::shape::SHAPE_CheckFontForRequiredFeatures;
use crate::usp10::shape::SHAPE_ContextualShaping;
use crate::usp10::shape::SHAPE_GetFontFeatureTags;
use crate::usp10::shape::SHAPE_GetFontLanguageTags;
use crate::usp10::shape::SHAPE_GetFontScriptTags;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1A1DAE0EED51: [u16; 3] = [0x0025u16, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_292D07C93E60: [u16; 9] = [0x0023u16, 0x0024, 0x0025, 0x002B, 0x002D, 0x002F, 0x2212, 0x2044, 0x0000];
pub static RUSTCONV_WSTR_AAC290C92B39: [u16; 20] = [
    0x0023u16, 0x0024, 0x0026, 0x0027, 0x002C, 0x003B, 0x003C, 0x003E, 0x003F, 0x0040,
    0x005C, 0x005E, 0x005F, 0x0060, 0x007B, 0x007C, 0x007D, 0x007E, 0x00A0, 0x0000,
];
pub static RUSTCONV_WSTR_E4C82CA7FC14: [u16; 13] = [
    0x0023u16, 0x0024, 0x0025, 0x002B, 0x002C, 0x002D, 0x002E, 0x002F, 0x003A, 0x2212,
    0x2044, 0x00A0, 0x0000,
];

use core::ffi::c_void;

extern "C" {
    static wine_mirror_map: [WCHAR; 0];
}
// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_0,
}

static mut script_ranges: [usp10_script_range; 118] = [
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0 as DWORD,
        rangeLast: 0x7a as DWORD,
        numericScript: Script_Numeric,
        punctScript: Script_Punctuation,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x80 as DWORD,
        rangeLast: 0x2ff as DWORD,
        numericScript: Script_Numeric2,
        punctScript: Script_Punctuation,
    },
    usp10_script_range {
        script: Script_Diacritical,
        rangeFirst: 0x300 as DWORD,
        rangeLast: 0x36f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Greek,
        rangeFirst: 0x370 as DWORD,
        rangeLast: 0x3ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Cyrillic,
        rangeFirst: 0x400 as DWORD,
        rangeLast: 0x52f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Armenian,
        rangeFirst: 0x530 as DWORD,
        rangeLast: 0x58f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hebrew,
        rangeFirst: 0x590 as DWORD,
        rangeLast: 0x5ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Arabic,
        rangeFirst: 0x600 as DWORD,
        rangeLast: 0x6ef as DWORD,
        numericScript: Script_Arabic_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Persian,
        rangeFirst: 0x6f0 as DWORD,
        rangeLast: 0x6f9 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Arabic,
        rangeFirst: 0x6fa as DWORD,
        rangeLast: 0x6ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Syriac,
        rangeFirst: 0x700 as DWORD,
        rangeLast: 0x74f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Arabic,
        rangeFirst: 0x750 as DWORD,
        rangeLast: 0x77f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Thaana,
        rangeFirst: 0x780 as DWORD,
        rangeLast: 0x7bf as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_NKo,
        rangeFirst: 0x7c0 as DWORD,
        rangeLast: 0x7ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Devanagari,
        rangeFirst: 0x900 as DWORD,
        rangeLast: 0x97f as DWORD,
        numericScript: Script_Devanagari_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Bengali,
        rangeFirst: 0x980 as DWORD,
        rangeLast: 0x9ff as DWORD,
        numericScript: Script_Bengali_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Gurmukhi,
        rangeFirst: 0xa00 as DWORD,
        rangeLast: 0xa7f as DWORD,
        numericScript: Script_Gurmukhi_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Gujarati,
        rangeFirst: 0xa80 as DWORD,
        rangeLast: 0xaff as DWORD,
        numericScript: Script_Gujarati_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Oriya,
        rangeFirst: 0xb00 as DWORD,
        rangeLast: 0xb7f as DWORD,
        numericScript: Script_Oriya_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Tamil,
        rangeFirst: 0xb80 as DWORD,
        rangeLast: 0xbff as DWORD,
        numericScript: Script_Tamil_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Telugu,
        rangeFirst: 0xc00 as DWORD,
        rangeLast: 0xc7f as DWORD,
        numericScript: Script_Telugu_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Kannada,
        rangeFirst: 0xc80 as DWORD,
        rangeLast: 0xcff as DWORD,
        numericScript: Script_Kannada_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Malayalam,
        rangeFirst: 0xd00 as DWORD,
        rangeLast: 0xd7f as DWORD,
        numericScript: Script_Malayalam_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Sinhala,
        rangeFirst: 0xd80 as DWORD,
        rangeLast: 0xdff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Thai,
        rangeFirst: 0xe00 as DWORD,
        rangeLast: 0xe7f as DWORD,
        numericScript: Script_Thai_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Lao,
        rangeFirst: 0xe80 as DWORD,
        rangeLast: 0xeff as DWORD,
        numericScript: Script_Lao_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Tibetan,
        rangeFirst: 0xf00 as DWORD,
        rangeLast: 0xfff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Myanmar,
        rangeFirst: 0x1000 as DWORD,
        rangeLast: 0x109f as DWORD,
        numericScript: Script_Myanmar_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Georgian,
        rangeFirst: 0x10a0 as DWORD,
        rangeLast: 0x10ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hangul,
        rangeFirst: 0x1100 as DWORD,
        rangeLast: 0x11ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ethiopic,
        rangeFirst: 0x1200 as DWORD,
        rangeLast: 0x139f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Cherokee,
        rangeFirst: 0x13a0 as DWORD,
        rangeLast: 0x13ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Canadian,
        rangeFirst: 0x1400 as DWORD,
        rangeLast: 0x167f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ogham,
        rangeFirst: 0x1680 as DWORD,
        rangeLast: 0x169f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Runic,
        rangeFirst: 0x16a0 as DWORD,
        rangeLast: 0x16f0 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Khmer,
        rangeFirst: 0x1780 as DWORD,
        rangeLast: 0x17ff as DWORD,
        numericScript: Script_Khmer_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Mongolian,
        rangeFirst: 0x1800 as DWORD,
        rangeLast: 0x18af as DWORD,
        numericScript: Script_Mongolian_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Canadian,
        rangeFirst: 0x18b0 as DWORD,
        rangeLast: 0x18ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Tai_Le,
        rangeFirst: 0x1950 as DWORD,
        rangeLast: 0x197f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_New_Tai_Lue,
        rangeFirst: 0x1980 as DWORD,
        rangeLast: 0x19df as DWORD,
        numericScript: Script_New_Tai_Lue_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Khmer,
        rangeFirst: 0x19e0 as DWORD,
        rangeLast: 0x19ff as DWORD,
        numericScript: Script_Khmer_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Devanagari,
        rangeFirst: 0x1cd0 as DWORD,
        rangeLast: 0x1cff as DWORD,
        numericScript: Script_Devanagari_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x1d00 as DWORD,
        rangeLast: 0x1dbf as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Diacritical,
        rangeFirst: 0x1dc0 as DWORD,
        rangeLast: 0x1dff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x1e00 as DWORD,
        rangeLast: 0x1eff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Greek,
        rangeFirst: 0x1f00 as DWORD,
        rangeLast: 0x1fff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x2000 as DWORD,
        rangeLast: 0x206f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Numeric2,
        rangeFirst: 0x2070 as DWORD,
        rangeLast: 0x2070 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x2071 as DWORD,
        rangeLast: 0x2073 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Numeric2,
        rangeFirst: 0x2074 as DWORD,
        rangeLast: 0x2079 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x207a as DWORD,
        rangeLast: 0x207f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Numeric2,
        rangeFirst: 0x2080 as DWORD,
        rangeLast: 0x2089 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x208a as DWORD,
        rangeLast: 0x20cf as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x2100 as DWORD,
        rangeLast: 0x27ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Braille,
        rangeFirst: 0x2800 as DWORD,
        rangeLast: 0x28ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x2900 as DWORD,
        rangeLast: 0x2bff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0x2c60 as DWORD,
        rangeLast: 0x2c7f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Georgian,
        rangeFirst: 0x2d00 as DWORD,
        rangeLast: 0x2d2f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Tifinagh,
        rangeFirst: 0x2d30 as DWORD,
        rangeLast: 0x2d7f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ethiopic,
        rangeFirst: 0x2d80 as DWORD,
        rangeLast: 0x2ddf as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Cyrillic,
        rangeFirst: 0x2de0 as DWORD,
        rangeLast: 0x2dff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_CJK_Han,
        rangeFirst: 0x2e80 as DWORD,
        rangeLast: 0x2fdf as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x2ff0 as DWORD,
        rangeLast: 0x2fff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x3000 as DWORD,
        rangeLast: 0x3004 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_CJK_Han,
        rangeFirst: 0x3005 as DWORD,
        rangeLast: 0x3005 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x3006 as DWORD,
        rangeLast: 0x3006 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_CJK_Han,
        rangeFirst: 0x3007 as DWORD,
        rangeLast: 0x3007 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x3008 as DWORD,
        rangeLast: 0x3020 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_CJK_Han,
        rangeFirst: 0x3021 as DWORD,
        rangeLast: 0x3029 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x302a as DWORD,
        rangeLast: 0x3030 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Kana,
        rangeFirst: 0x3031 as DWORD,
        rangeLast: 0x3035 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x3036 as DWORD,
        rangeLast: 0x3037 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_CJK_Han,
        rangeFirst: 0x3038 as DWORD,
        rangeLast: 0x303b as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x303c as DWORD,
        rangeLast: 0x303f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Kana,
        rangeFirst: 0x3040 as DWORD,
        rangeLast: 0x30ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Bopomofo,
        rangeFirst: 0x3100 as DWORD,
        rangeLast: 0x312f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hangul,
        rangeFirst: 0x3130 as DWORD,
        rangeLast: 0x318f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x3190 as DWORD,
        rangeLast: 0x319f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Bopomofo,
        rangeFirst: 0x31a0 as DWORD,
        rangeLast: 0x31bf as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x31c0 as DWORD,
        rangeLast: 0x31ef as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Kana,
        rangeFirst: 0x31f0 as DWORD,
        rangeLast: 0x31ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hangul,
        rangeFirst: 0x3200 as DWORD,
        rangeLast: 0x321f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x3220 as DWORD,
        rangeLast: 0x325f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hangul,
        rangeFirst: 0x3260 as DWORD,
        rangeLast: 0x327f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x3280 as DWORD,
        rangeLast: 0x32ef as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Kana,
        rangeFirst: 0x32d0 as DWORD,
        rangeLast: 0x31ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Kana,
        rangeFirst: 0x3300 as DWORD,
        rangeLast: 0x3357 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0x3358 as DWORD,
        rangeLast: 0x33ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_CJK_Han,
        rangeFirst: 0x3400 as DWORD,
        rangeLast: 0x4dbf as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_CJK_Han,
        rangeFirst: 0x4e00 as DWORD,
        rangeLast: 0x9fff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Yi,
        rangeFirst: 0xa000 as DWORD,
        rangeLast: 0xa4cf as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Vai,
        rangeFirst: 0xa500 as DWORD,
        rangeLast: 0xa63f as DWORD,
        numericScript: Script_Vai_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Cyrillic,
        rangeFirst: 0xa640 as DWORD,
        rangeLast: 0xa69f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0xa700 as DWORD,
        rangeLast: 0xa7ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Phags_pa,
        rangeFirst: 0xa840 as DWORD,
        rangeLast: 0xa87f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Devanagari,
        rangeFirst: 0xa8e0 as DWORD,
        rangeLast: 0xa8ff as DWORD,
        numericScript: Script_Devanagari_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Myanmar,
        rangeFirst: 0xaa60 as DWORD,
        rangeLast: 0xaa7f as DWORD,
        numericScript: Script_Myanmar_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hangul,
        rangeFirst: 0xa960 as DWORD,
        rangeLast: 0xa97f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hangul,
        rangeFirst: 0xac00 as DWORD,
        rangeLast: 0xd7a3 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hangul,
        rangeFirst: 0xd7b0 as DWORD,
        rangeLast: 0xd7ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Surrogates,
        rangeFirst: 0xd800 as DWORD,
        rangeLast: 0xdbfe as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Private,
        rangeFirst: 0xdbff as DWORD,
        rangeLast: 0xdc00 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Surrogates,
        rangeFirst: 0xdc01 as DWORD,
        rangeLast: 0xdfff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Private,
        rangeFirst: 0xe000 as DWORD,
        rangeLast: 0xf8ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_CJK_Han,
        rangeFirst: 0xf900 as DWORD,
        rangeLast: 0xfaff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Latin,
        rangeFirst: 0xfb00 as DWORD,
        rangeLast: 0xfb06 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Armenian,
        rangeFirst: 0xfb13 as DWORD,
        rangeLast: 0xfb17 as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hebrew,
        rangeFirst: 0xfb1d as DWORD,
        rangeLast: 0xfb4f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Arabic,
        rangeFirst: 0xfb50 as DWORD,
        rangeLast: 0xfdff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0xfe10 as DWORD,
        rangeLast: 0xfe6f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Arabic,
        rangeFirst: 0xfe70 as DWORD,
        rangeLast: 0xfeff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0xff00 as DWORD,
        rangeLast: 0xff64 as DWORD,
        numericScript: Script_Numeric2,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Kana,
        rangeFirst: 0xff65 as DWORD,
        rangeLast: 0xff9f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Hangul,
        rangeFirst: 0xffa0 as DWORD,
        rangeLast: 0xffdf as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Ideograph,
        rangeFirst: 0xffe0 as DWORD,
        rangeLast: 0xffef as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Deseret,
        rangeFirst: 0x10400 as DWORD,
        rangeLast: 0x1044f as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_Osmanya,
        rangeFirst: 0x10480 as DWORD,
        rangeLast: 0x104af as DWORD,
        numericScript: Script_Osmanya_Numeric,
        punctScript: Script_Undefined,
    },
    usp10_script_range {
        script: Script_MathAlpha,
        rangeFirst: 0x1d400 as DWORD,
        rangeLast: 0x1d7ff as DWORD,
        numericScript: Script_Undefined,
        punctScript: Script_Undefined,
    },
];

#[no_mangle]
// Deterministic port (rustconv.c_data_port --only): bit-fields packed from the island's bindgen
// accessors (c2rust's combined bit-field names do not exist there); offsets instead of derefs.
pub static mut scriptInformation: [scriptData; 82] = [
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* eScript=0, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 0, 0, 0]) /* langid=0, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 0x00000000 as OPENTYPE_TAG, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([1, 0]) /* eScript=1, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 0, 0, 4]) /* langid=9, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1853120876 as OPENTYPE_TAG /* MS_MAKE_TAG('l','a','t','n') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([2, 0]) /* eScript=2, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 0, 0, 0]) /* langid=0, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 0x00000000 as OPENTYPE_TAG, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([3, 0]) /* eScript=3, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 1, 0, 0]) /* langid=9, fNumeric=1, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 0x00000000 as OPENTYPE_TAG, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([4, 0]) /* eScript=4, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 2, 16, 4]) /* langid=9, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=1, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 0x00000000 as OPENTYPE_TAG, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([5, 0]) /* eScript=5, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 0, 0, 0]) /* langid=0, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 0x00000000 as OPENTYPE_TAG, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([6, 12]) /* eScript=6, fRTL=1, fLayoutRTL=1, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([1, 0]) /* uBidiLevel=1, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([1, 0, 34, 11, 12]) /* langid=1, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=178, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=1, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1650553441 as OPENTYPE_TAG /* MS_MAKE_TAG('a','r','a','b') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([7, 8]) /* eScript=7, fRTL=0, fLayoutRTL=1, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([2, 0]) /* uBidiLevel=2, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([1, 0, 35, 11, 4]) /* langid=1, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=178, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1650553441 as OPENTYPE_TAG /* MS_MAKE_TAG('a','r','a','b') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([8, 12]) /* eScript=8, fRTL=1, fLayoutRTL=1, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([1, 0]) /* uBidiLevel=1, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([13, 0, 26, 11, 0]) /* langid=13, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=177, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919051112 as OPENTYPE_TAG /* MS_MAKE_TAG('h','e','b','r') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([9, 12]) /* eScript=9, fRTL=1, fLayoutRTL=1, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([1, 0]) /* uBidiLevel=1, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([90, 0, 18, 0, 9]) /* langid=90, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=1, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1668446579 as OPENTYPE_TAG /* MS_MAKE_TAG('s','y','r','c') */, fallbackFont: data_port::wstr_units::<32>("Estrangelo Edessa") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([10, 8]) /* eScript=10, fRTL=0, fLayoutRTL=1, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([2, 0]) /* uBidiLevel=2, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([41, 0, 35, 11, 0]) /* langid=41, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=178, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1650553441 as OPENTYPE_TAG /* MS_MAKE_TAG('a','r','a','b') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([11, 12]) /* eScript=11, fRTL=1, fLayoutRTL=1, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([1, 0]) /* uBidiLevel=1, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([101, 0, 26, 0, 0]) /* langid=101, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1633773684 as OPENTYPE_TAG /* MS_MAKE_TAG('t','h','a','a') */, fallbackFont: data_port::wstr_units::<32>("MV Boli") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([12, 0]) /* eScript=12, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([8, 0, 16, 10, 0]) /* langid=8, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=161, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1801810535 as OPENTYPE_TAG /* MS_MAKE_TAG('g','r','e','k') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([13, 0]) /* eScript=13, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([25, 0, 192, 12, 0]) /* langid=25, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=204, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1819441507 as OPENTYPE_TAG /* MS_MAKE_TAG('c','y','r','l') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([14, 0]) /* eScript=14, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([43, 0, 0, 0, 4]) /* langid=43, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1852666465 as OPENTYPE_TAG /* MS_MAKE_TAG('a','r','m','n') */, fallbackFont: data_port::wstr_units::<32>("Sylfaen") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([15, 0]) /* eScript=15, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([55, 0, 0, 0, 4]) /* langid=55, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919903079 as OPENTYPE_TAG /* MS_MAKE_TAG('g','e','o','r') */, fallbackFont: data_port::wstr_units::<32>("Sylfaen") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([16, 0]) /* eScript=16, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([91, 0, 26, 0, 0]) /* langid=91, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1752066419 as OPENTYPE_TAG /* MS_MAKE_TAG('s','i','n','h') */, fallbackFont: data_port::wstr_units::<32>("Iskoola Pota") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([17, 0]) /* eScript=17, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([81, 0, 30, 64, 1]) /* langid=81, fNumeric=0, fComplex=1, fNeedsWordBreaking=1, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=1, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1952606580 as OPENTYPE_TAG /* MS_MAKE_TAG('t','i','b','t') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Himalaya") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([18, 0]) /* eScript=18, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([81, 0, 19, 0, 0]) /* langid=81, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1952606580 as OPENTYPE_TAG /* MS_MAKE_TAG('t','i','b','t') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Himalaya") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([19, 0]) /* eScript=19, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([80, 0, 18, 0, 0]) /* langid=80, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1734436976 as OPENTYPE_TAG /* MS_MAKE_TAG('p','h','a','g') */, fallbackFont: data_port::wstr_units::<32>("Microsoft PhagsPa") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([20, 0]) /* eScript=20, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([30, 0, 238, 77, 17]) /* langid=30, fNumeric=0, fComplex=1, fNeedsWordBreaking=1, fNeedsCaretInfo=1, bCharSet=222, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=1, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=1 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1767991412 as OPENTYPE_TAG /* MS_MAKE_TAG('t','h','a','i') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([21, 0]) /* eScript=21, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([30, 0, 227, 13, 0]) /* langid=30, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=222, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1767991412 as OPENTYPE_TAG /* MS_MAKE_TAG('t','h','a','i') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([22, 0]) /* eScript=22, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([84, 0, 30, 64, 1]) /* langid=84, fNumeric=0, fComplex=1, fNeedsWordBreaking=1, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=1, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 544170348 as OPENTYPE_TAG /* MS_MAKE_TAG('l','a','o',' ') */, fallbackFont: data_port::wstr_units::<32>("DokChampa") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([23, 0]) /* eScript=23, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([84, 0, 19, 0, 0]) /* langid=84, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 544170348 as OPENTYPE_TAG /* MS_MAKE_TAG('l','a','o',' ') */, fallbackFont: data_port::wstr_units::<32>("DokChampa") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([24, 0]) /* eScript=24, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([57, 0, 26, 0, 1]) /* langid=57, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1635149156 as OPENTYPE_TAG /* MS_MAKE_TAG('d','e','v','a') */, fallbackFont: data_port::wstr_units::<32>("Mangal") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([25, 0]) /* eScript=25, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([57, 0, 19, 0, 0]) /* langid=57, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1635149156 as OPENTYPE_TAG /* MS_MAKE_TAG('d','e','v','a') */, fallbackFont: data_port::wstr_units::<32>("Mangal") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([26, 0]) /* eScript=26, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([69, 0, 26, 0, 1]) /* langid=69, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1735288162 as OPENTYPE_TAG /* MS_MAKE_TAG('b','e','n','g') */, fallbackFont: data_port::wstr_units::<32>("Vrinda") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([27, 0]) /* eScript=27, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([69, 0, 19, 0, 0]) /* langid=69, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1735288162 as OPENTYPE_TAG /* MS_MAKE_TAG('b','e','n','g') */, fallbackFont: data_port::wstr_units::<32>("Vrinda") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([28, 0]) /* eScript=28, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([69, 0, 18, 0, 0]) /* langid=69, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1735288162 as OPENTYPE_TAG /* MS_MAKE_TAG('b','e','n','g') */, fallbackFont: data_port::wstr_units::<32>("Vrinda") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([29, 0]) /* eScript=29, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([70, 0, 26, 0, 1]) /* langid=70, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1970435431 as OPENTYPE_TAG /* MS_MAKE_TAG('g','u','r','u') */, fallbackFont: data_port::wstr_units::<32>("Raavi") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([30, 0]) /* eScript=30, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([70, 0, 19, 0, 0]) /* langid=70, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1970435431 as OPENTYPE_TAG /* MS_MAKE_TAG('g','u','r','u') */, fallbackFont: data_port::wstr_units::<32>("Raavi") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([31, 0]) /* eScript=31, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([71, 0, 26, 0, 1]) /* langid=71, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919579495 as OPENTYPE_TAG /* MS_MAKE_TAG('g','u','j','r') */, fallbackFont: data_port::wstr_units::<32>("Shruti") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([32, 0]) /* eScript=32, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([71, 0, 19, 0, 0]) /* langid=71, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919579495 as OPENTYPE_TAG /* MS_MAKE_TAG('g','u','j','r') */, fallbackFont: data_port::wstr_units::<32>("Shruti") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([33, 0]) /* eScript=33, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([71, 0, 18, 0, 0]) /* langid=71, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919579495 as OPENTYPE_TAG /* MS_MAKE_TAG('g','u','j','r') */, fallbackFont: data_port::wstr_units::<32>("Shruti") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([34, 0]) /* eScript=34, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([72, 0, 26, 0, 1]) /* langid=72, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1635349103 as OPENTYPE_TAG /* MS_MAKE_TAG('o','r','y','a') */, fallbackFont: data_port::wstr_units::<32>("Kalinga") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([35, 0]) /* eScript=35, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([72, 0, 19, 0, 0]) /* langid=72, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1635349103 as OPENTYPE_TAG /* MS_MAKE_TAG('o','r','y','a') */, fallbackFont: data_port::wstr_units::<32>("Kalinga") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([36, 0]) /* eScript=36, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([73, 0, 26, 0, 1]) /* langid=73, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1819107700 as OPENTYPE_TAG /* MS_MAKE_TAG('t','a','m','l') */, fallbackFont: data_port::wstr_units::<32>("Latha") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([37, 0]) /* eScript=37, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([73, 0, 19, 0, 0]) /* langid=73, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1819107700 as OPENTYPE_TAG /* MS_MAKE_TAG('t','a','m','l') */, fallbackFont: data_port::wstr_units::<32>("Latha") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([38, 0]) /* eScript=38, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([74, 0, 26, 0, 1]) /* langid=74, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1970038132 as OPENTYPE_TAG /* MS_MAKE_TAG('t','e','l','u') */, fallbackFont: data_port::wstr_units::<32>("Gautami") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([39, 0]) /* eScript=39, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([74, 0, 19, 0, 0]) /* langid=74, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1970038132 as OPENTYPE_TAG /* MS_MAKE_TAG('t','e','l','u') */, fallbackFont: data_port::wstr_units::<32>("Gautami") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([40, 0]) /* eScript=40, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([75, 0, 26, 0, 1]) /* langid=75, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1633971819 as OPENTYPE_TAG /* MS_MAKE_TAG('k','n','d','a') */, fallbackFont: data_port::wstr_units::<32>("Tunga") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([41, 0]) /* eScript=41, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([75, 0, 19, 0, 0]) /* langid=75, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1633971819 as OPENTYPE_TAG /* MS_MAKE_TAG('k','n','d','a') */, fallbackFont: data_port::wstr_units::<32>("Tunga") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([42, 0]) /* eScript=42, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([76, 0, 26, 0, 1]) /* langid=76, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1836674157 as OPENTYPE_TAG /* MS_MAKE_TAG('m','l','y','m') */, fallbackFont: data_port::wstr_units::<32>("Kartika") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([43, 0]) /* eScript=43, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([76, 0, 19, 0, 0]) /* langid=76, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1836674157 as OPENTYPE_TAG /* MS_MAKE_TAG('m','l','y','m') */, fallbackFont: data_port::wstr_units::<32>("Kartika") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([44, 0]) /* eScript=44, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 10, 0, 6]) /* langid=9, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=1, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 0x00000000 as OPENTYPE_TAG, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([45, 0]) /* eScript=45, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 0, 0, 0]) /* langid=9, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1853120876 as OPENTYPE_TAG /* MS_MAKE_TAG('l','a','t','n') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([46, 0]) /* eScript=46, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 1, 0, 4]) /* langid=9, fNumeric=1, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 0x00000000 as OPENTYPE_TAG, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([47, 0]) /* eScript=47, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([85, 0, 30, 0, 1]) /* langid=85, fNumeric=0, fComplex=1, fNeedsWordBreaking=1, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919777133 as OPENTYPE_TAG /* MS_MAKE_TAG('m','y','m','r') */, fallbackFont: data_port::wstr_units::<32>("Myanmar Text") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([48, 0]) /* eScript=48, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([85, 0, 19, 0, 0]) /* langid=85, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919777133 as OPENTYPE_TAG /* MS_MAKE_TAG('m','y','m','r') */, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([49, 0]) /* eScript=49, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 26, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1701601652 as OPENTYPE_TAG /* MS_MAKE_TAG('t','a','l','e') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Tai Le") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([50, 0]) /* eScript=50, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 26, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1970037108 as OPENTYPE_TAG /* MS_MAKE_TAG('t','a','l','u') */, fallbackFont: data_port::wstr_units::<32>("Microsoft New Tai Lue") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([51, 0]) /* eScript=51, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 26, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1970037108 as OPENTYPE_TAG /* MS_MAKE_TAG('t','a','l','u') */, fallbackFont: data_port::wstr_units::<32>("Microsoft New Tai Lue") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([52, 0]) /* eScript=52, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([83, 0, 30, 0, 1]) /* langid=83, fNumeric=0, fComplex=1, fNeedsWordBreaking=1, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=1, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919772779 as OPENTYPE_TAG /* MS_MAKE_TAG('k','h','m','r') */, fallbackFont: data_port::wstr_units::<32>("DaunPenh") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([53, 0]) /* eScript=53, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([83, 0, 19, 0, 0]) /* langid=83, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919772779 as OPENTYPE_TAG /* MS_MAKE_TAG('k','h','m','r') */, fallbackFont: data_port::wstr_units::<32>("DaunPenh") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([54, 0]) /* eScript=54, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 0, 0, 4]) /* langid=9, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1768841576 as OPENTYPE_TAG /* MS_MAKE_TAG('h','a','n','i') */, fallbackFont: data_port::wstr_units::<32>("SimSun") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([55, 0]) /* eScript=55, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 0, 0, 4]) /* langid=9, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1768841576 as OPENTYPE_TAG /* MS_MAKE_TAG('h','a','n','i') */, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([56, 0]) /* eScript=56, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 0, 0, 4]) /* langid=9, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1869639522 as OPENTYPE_TAG /* MS_MAKE_TAG('b','o','p','o') */, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([57, 0]) /* eScript=57, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 0, 0, 4]) /* langid=9, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=0, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1634623851 as OPENTYPE_TAG /* MS_MAKE_TAG('k','a','n','a') */, fallbackFont: data_port::wstr_units::<32>("SimSun") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([58, 0]) /* eScript=58, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([18, 0, 26, 0, 4]) /* langid=18, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1735287144 as OPENTYPE_TAG /* MS_MAKE_TAG('h','a','n','g') */, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([59, 0]) /* eScript=59, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 16, 0, 4]) /* langid=9, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 538995065 as OPENTYPE_TAG /* MS_MAKE_TAG('y','i',' ',' ') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Yi Baiti") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([60, 0]) /* eScript=60, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([94, 0, 18, 0, 0]) /* langid=94, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1768453221 as OPENTYPE_TAG /* MS_MAKE_TAG('e','t','h','i') */, fallbackFont: data_port::wstr_units::<32>("Nyala") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([61, 0]) /* eScript=61, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([94, 0, 19, 0, 0]) /* langid=94, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1768453221 as OPENTYPE_TAG /* MS_MAKE_TAG('e','t','h','i') */, fallbackFont: data_port::wstr_units::<32>("Nyala") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([62, 0]) /* eScript=62, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([80, 0, 18, 0, 0]) /* langid=80, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1735290733 as OPENTYPE_TAG /* MS_MAKE_TAG('m','o','n','g') */, fallbackFont: data_port::wstr_units::<32>("Mongolian Baiti") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([63, 0]) /* eScript=63, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([80, 0, 19, 0, 0]) /* langid=80, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1735290733 as OPENTYPE_TAG /* MS_MAKE_TAG('m','o','n','g') */, fallbackFont: data_port::wstr_units::<32>("Mongolian Baiti") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([64, 0]) /* eScript=64, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 18, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1735288436 as OPENTYPE_TAG /* MS_MAKE_TAG('t','f','n','g') */, fallbackFont: data_port::wstr_units::<32>("Ebrima") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([65, 12]) /* eScript=65, fRTL=1, fLayoutRTL=1, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([1, 0]) /* uBidiLevel=1, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 18, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 544172910 as OPENTYPE_TAG /* MS_MAKE_TAG('n','k','o',' ') */, fallbackFont: data_port::wstr_units::<32>("Ebrima") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([66, 0]) /* eScript=66, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 18, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 543777142 as OPENTYPE_TAG /* MS_MAKE_TAG('v','a','i',' ') */, fallbackFont: data_port::wstr_units::<32>("Ebrima") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([67, 0]) /* eScript=67, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 19, 0, 0]) /* langid=0, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 543777142 as OPENTYPE_TAG /* MS_MAKE_TAG('v','a','i',' ') */, fallbackFont: data_port::wstr_units::<32>("Ebrima") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([68, 0]) /* eScript=68, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([92, 0, 18, 0, 0]) /* langid=92, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919248483 as OPENTYPE_TAG /* MS_MAKE_TAG('c','h','e','r') */, fallbackFont: data_port::wstr_units::<32>("Plantagenet Cherokee") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([69, 0]) /* eScript=69, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([93, 0, 18, 0, 0]) /* langid=93, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1936613731 as OPENTYPE_TAG /* MS_MAKE_TAG('c','a','n','s') */, fallbackFont: data_port::wstr_units::<32>("Euphemia") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([70, 0]) /* eScript=70, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 18, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1835100015 as OPENTYPE_TAG /* MS_MAKE_TAG('o','g','a','m') */, fallbackFont: data_port::wstr_units::<32>("Segoe UI Symbol") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([71, 0]) /* eScript=71, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 18, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919841650 as OPENTYPE_TAG /* MS_MAKE_TAG('r','u','n','r') */, fallbackFont: data_port::wstr_units::<32>("Segoe UI Symbol") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([72, 0]) /* eScript=72, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 18, 0, 0]) /* langid=9, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1767993954 as OPENTYPE_TAG /* MS_MAKE_TAG('b','r','a','i') */, fallbackFont: data_port::wstr_units::<32>("Segoe UI Symbol") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([73, 0]) /* eScript=73, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([9, 0, 26, 0, 4]) /* langid=9, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=1, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 0x00000000 as OPENTYPE_TAG, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([74, 0]) /* eScript=74, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 16, 32, 4]) /* langid=0, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=1, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=1, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 0x00000000 as OPENTYPE_TAG, fallbackFont: data_port::wstr_units::<32>("") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([75, 0]) /* eScript=75, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 18, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1953657700 as OPENTYPE_TAG /* MS_MAKE_TAG('d','s','r','t') */, fallbackFont: data_port::wstr_units::<32>("Segoe UI Symbol") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([76, 0]) /* eScript=76, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 18, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1634562927 as OPENTYPE_TAG /* MS_MAKE_TAG('o','s','m','a') */, fallbackFont: data_port::wstr_units::<32>("Ebrima") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([77, 0]) /* eScript=77, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 19, 0, 0]) /* langid=0, fNumeric=1, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1634562927 as OPENTYPE_TAG /* MS_MAKE_TAG('o','s','m','a') */, fallbackFont: data_port::wstr_units::<32>("Ebrima") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([78, 0]) /* eScript=78, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0, 18, 0, 0]) /* langid=0, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=1, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1752457581 as OPENTYPE_TAG /* MS_MAKE_TAG('m','a','t','h') */, fallbackFont: data_port::wstr_units::<32>("Cambria Math") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([79, 0]) /* eScript=79, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([13, 0, 18, 11, 0]) /* langid=13, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=177, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1919051112 as OPENTYPE_TAG /* MS_MAKE_TAG('h','e','b','r') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([80, 0]) /* eScript=80, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([42, 0, 48, 10, 0]) /* langid=42, fNumeric=0, fComplex=0, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=163, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1853120876 as OPENTYPE_TAG /* MS_MAKE_TAG('l','a','t','n') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
    scriptData { a: SCRIPT_ANALYSIS { _bitfield_1: __BindgenBitfieldUnit::new([81, 0]) /* eScript=81, fRTL=0, fLayoutRTL=0, fLinkBefore=0, fLinkAfter=0, fLogicalOrder=0, fNoGlyphIndex=0 */, s: SCRIPT_STATE { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([0, 0]) /* uBidiLevel=0, fOverrideDirection=0, fInhibitSymSwap=0, fCharShape=0, fDigitSubstitute=0, fInhibitLigate=0, fDisplayZWG=0, fArabicNumContext=0, fGcpClusters=0, fReserved=0, fEngineReserved=0 */ } }, props: SCRIPT_PROPERTIES { _bindgen_align: [], _bitfield_1: __BindgenBitfieldUnit::new([30, 0, 226, 13, 0]) /* langid=30, fNumeric=0, fComplex=1, fNeedsWordBreaking=0, fNeedsCaretInfo=0, bCharSet=222, fControl=0, fPrivateUseArea=0, fNeedsCharacterJustify=0, fInvalidGlyph=0, fInvalidLogAttr=0, fCDM=0, fAmbiguousCharSet=0, fClusterSizeVaries=0, fRejectInvalid=0 */, __bindgen_padding_0: unsafe { core::mem::zeroed() } }, scriptTag: 1767991412 as OPENTYPE_TAG /* MS_MAKE_TAG('t','h','a','i') */, fallbackFont: data_port::wstr_units::<32>("Microsoft Sans Serif") },
];

// Deterministic port (rustconv.c_data_port --only): bit-fields packed from the island's bindgen
// accessors (c2rust's combined bit-field names do not exist there); offsets instead of derefs.
pub(super) static mut script_props: [*const SCRIPT_PROPERTIES; 82] = [
    (&raw const scriptInformation as *const u8).wrapping_add(0 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(1 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(2 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(3 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(4 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(5 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(6 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(7 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(8 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(9 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(10 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(11 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(12 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(13 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(14 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(15 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(16 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(17 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(18 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(19 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(20 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(21 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(22 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(23 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(24 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(25 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(26 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(27 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(28 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(29 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(30 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(31 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(32 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(33 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(34 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(35 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(36 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(37 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(38 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(39 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(40 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(41 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(42 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(43 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(44 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(45 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(46 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(47 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(48 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(49 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(50 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(51 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(52 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(53 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(54 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(55 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(56 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(57 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(58 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(59 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(60 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(61 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(62 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(63 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(64 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(65 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(66 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(67 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(68 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(69 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(70 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(71 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(72 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(73 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(74 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(75 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(76 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(77 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(78 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(79 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(80 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
    (&raw const scriptInformation as *const u8).wrapping_add(81 * core::mem::size_of::<scriptData>() + core::mem::offset_of!(scriptData, props)) as *const SCRIPT_PROPERTIES,
];

static mut cs_script_cache_dbg: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut cs_script_cache,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut cs_script_cache_dbg.ProcessLocksList,
            Blink: &raw mut cs_script_cache_dbg.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut cs_script_cache: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const cs_script_cache_dbg as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut script_cache_list: list = unsafe {
    list {
        next: &raw const script_cache_list as *mut list,
        prev: &raw const script_cache_list as *mut list,
    }
};

#[no_mangle]
pub static mut gbLpkPresent: BOOL = (FALSE as i32);

#[repr(C)]
pub struct usp10_script_range {
    pub script: usp10_script,
    pub rangeFirst: DWORD,
    pub rangeLast: DWORD,
    pub numericScript: usp10_script,
    pub punctScript: usp10_script,
}

#[repr(C)]
pub struct StringGlyphs {
    pub sc: *mut ScriptCache,
    pub numGlyphs: i32,
    pub glyphs: *mut WORD,
    pub pwLogClust: *mut WORD,
    pub piAdvance: *mut i32,
    pub psva: *mut SCRIPT_VISATTR,
    pub pGoffset: *mut GOFFSET,
    pub abc: ABC,
    pub iMaxPosX: i32,
    pub fallbackFont: HFONT,
}

pub const SCRIPT_STRING_ANALYSIS_FLAGS_SIZE: i32 = 0x1;
pub const SCRIPT_STRING_ANALYSIS_FLAGS_INVALID: i32 = 0x2;

#[repr(C)]
pub struct StringAnalysis {
    pub hdc: HDC,
    pub ssa_flags: DWORD,
    pub flags: DWORD,
    pub clip_len: i32,
    pub cItems: i32,
    pub cMaxGlyphs: i32,
    pub pItem: *mut SCRIPT_ITEM,
    pub numItems: i32,
    pub glyphs: *mut StringGlyphs,
    pub logattrs: *mut SCRIPT_LOGATTR,
    pub sz: SIZE,
    pub logical2visual: *mut i32,
}

#[repr(C)]
pub struct FindGlyph_struct {
    pub ascending: BOOL,
    pub target: WORD,
}
#[no_mangle]
pub unsafe extern "C" fn usp10_array_reserve(elements: *mut *mut ::core::ffi::c_void, capacity: *mut SIZE_T, count: SIZE_T, size: SIZE_T) -> BOOL {
    let mut max_capacity: SIZE_T;
    let mut new_capacity: SIZE_T;
    let mut new_elements: *mut ::core::ffi::c_void;

    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    max_capacity = (!(0 as SIZE_T)).wrapping_div(size);
    if count > max_capacity {
        return (FALSE) as BOOL;
    }

    new_capacity = max!(1, *capacity);
    while new_capacity < count && new_capacity <= max_capacity.wrapping_div(2) {
        new_capacity = new_capacity.wrapping_mul(2);
    }
    if new_capacity < count {
        new_capacity = count;
    }

    new_elements = realloc(*elements, new_capacity.wrapping_mul(size) as usize);
    if new_elements.is_null() {
        return (FALSE) as BOOL;
    }
    memset(
        (new_elements as *mut ::core::ffi::c_char).offset((*capacity).wrapping_mul(size) as isize) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        new_capacity.wrapping_sub(*capacity).wrapping_mul(size) as usize,
    );

    *elements = new_elements;
    *capacity = new_capacity;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn set_cache_font_properties(hdc: HDC, sc: *mut ScriptCache) -> BOOL {
    (*sc).sfp.cBytes = ::core::mem::size_of::<SCRIPT_FONTPROPERTIES>() as ::core::ffi::c_int;

    if (*sc).sfnt == 0 {
        (*sc).sfp.wgBlank = (*sc).tm.tmBreakChar as WORD;
        (*sc).sfp.wgDefault = (*sc).tm.tmDefaultChar as WORD;
        (*sc).sfp.wgInvalid = (*sc).sfp.wgBlank;
        (*sc).sfp.wgKashida = 0xFFFF as WORD;
        (*sc).sfp.iKashidaWidth = 0 as ::core::ffi::c_int;
    } else {
        static mut chars: [WCHAR; 4] = [0x0020u16, 0x200B, 0xF71B, 0x0640];
        /* U+0020: numeric space
           U+200B: zero width space
           U+F71B: unknown char found by black box testing
           U+0640: kashida */
        let mut gi: [WORD; 4] = [0; 4];

        if NtGdiGetGlyphIndicesW!(
            hdc,
            &raw const chars as LPCWSTR,
            4 as ::core::ffi::c_int,
            &raw mut gi as LPWORD,
            GGI_MARK_NONEXISTING_GLYPHS as DWORD,
        ) != GDI_ERROR as DWORD
        {
            if gi[0 as usize] as ::core::ffi::c_int
                != 0xFFFF as ::core::ffi::c_int
            {
                (*sc).sfp.wgBlank = gi[0 as usize];
            } else {
                (*sc).sfp.wgBlank = 0 as WORD;
            }

            (*sc).sfp.wgDefault = 0 as WORD;

            if gi[2 as usize] as ::core::ffi::c_int
                != 0xFFFF as ::core::ffi::c_int
            {
                (*sc).sfp.wgInvalid = gi[2 as usize];
            } else if gi[1 as usize] as ::core::ffi::c_int
                != 0xFFFF as ::core::ffi::c_int
            {
                (*sc).sfp.wgInvalid = gi[1 as usize];
            } else if gi[0 as usize] as ::core::ffi::c_int
                != 0xFFFF as ::core::ffi::c_int
            {
                (*sc).sfp.wgInvalid = gi[0 as usize];
            } else {
                (*sc).sfp.wgInvalid = 0 as WORD;
            }

            (*sc).sfp.wgKashida = gi[3 as usize];

            (*sc).sfp.iKashidaWidth = 0 as ::core::ffi::c_int; /* TODO */
        } else {
            return FALSE as BOOL;
        }
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn get_cache_font_properties(sfp: *mut SCRIPT_FONTPROPERTIES, sc: *mut ScriptCache) {
    *sfp = (*sc).sfp;
}

unsafe extern "C" fn get_cache_height(psc: *mut SCRIPT_CACHE) -> LONG {
    return (*(*psc as *mut ScriptCache)).tm.tmHeight;
}

unsafe extern "C" fn get_cache_pitch_family(psc: *mut SCRIPT_CACHE) -> BYTE {
    return (*(*psc as *mut ScriptCache)).tm.tmPitchAndFamily;
}

unsafe extern "C" fn get_cache_glyph(psc: *mut SCRIPT_CACHE, c: DWORD) -> WORD {
    let page: *mut CacheGlyphPage =
        (*(*psc as *mut ScriptCache)).page[(c / 0x10000) as usize];
    let mut block: *mut WORD;

    if page.is_null() {
        return 0;
    }
    block = (*page).glyphs[((c % 0x10000) >> GLYPH_BLOCK_SHIFT) as usize];
    if block.is_null() {
        return 0;
    }
    return *block.offset(((c % 0x10000) & GLYPH_BLOCK_MASK) as isize);
}

unsafe extern "C" fn set_cache_glyph(psc: *mut SCRIPT_CACHE, c: WCHAR, glyph: WORD) -> WORD {
    let mut page: *mut *mut CacheGlyphPage = (core::ptr::addr_of_mut!(
        (*(*psc as *mut ScriptCache)).page
    ) as *mut *mut CacheGlyphPage)
        .offset(((c as ::core::ffi::c_int) / (0x10000 as ::core::ffi::c_int)) as isize)
        as *mut *mut CacheGlyphPage;
    let mut block: *mut *mut WORD = ::core::ptr::null_mut::<*mut WORD>();
    if (*page).is_null() {
        *page = calloc(
            (1 as size_t) as _,
            (::core::mem::size_of::<CacheGlyphPage>() as size_t) as _,
        ) as *mut CacheGlyphPage;
        if (*page).is_null() {
            return 0 as WORD;
        }
    }

    block = (core::ptr::addr_of_mut!((**page).glyphs) as *mut *mut WORD).offset(
        (((c as ::core::ffi::c_int) % (0x10000 as ::core::ffi::c_int))
            >> (GLYPH_BLOCK_SHIFT as ::core::ffi::c_int)) as isize,
    ) as *mut *mut WORD;
    if (*block).is_null() {
        *block = calloc(
            (GLYPH_BLOCK_SIZE as size_t) as _,
            (::core::mem::size_of::<WORD>() as size_t) as _,
        ) as *mut WORD;
        if (*block).is_null() {
            return 0 as WORD;
        }
    }

    let fresh49: *mut WORD = (*block).offset(
        (((c as ::core::ffi::c_int) % (0x10000 as ::core::ffi::c_int))
            as ::core::ffi::c_ulong
            & (GLYPH_BLOCK_MASK as ::core::ffi::c_ulong)) as isize,
    );
    *fresh49 = glyph;
    return *fresh49;
}

unsafe extern "C" fn get_cache_glyph_widths(psc: *mut SCRIPT_CACHE, glyph: WORD, abc: *mut ABC) -> BOOL {
    static mut nil: ABC = ABC { abcA: 0, abcB: 0, abcC: 0 };
    let mut block: *mut ABC = (*(*psc as *mut ScriptCache)).widths
        [((glyph as ::core::ffi::c_int) >> (GLYPH_BLOCK_SHIFT as ::core::ffi::c_int)) as usize];
    if block.is_null()
        || memcmp(
            block.add((glyph as usize) & (GLYPH_BLOCK_MASK as usize)) as *const ::core::ffi::c_void,
            core::ptr::addr_of!(nil) as *const ::core::ffi::c_void,
            (core::mem::size_of::<ABC>() as usize) as size_t,
        ) == 0
    {
        return (FALSE) as BOOL;
    }
    memcpy(
        abc as *mut ::core::ffi::c_void,
        block.add((glyph as usize) & (GLYPH_BLOCK_MASK as usize)) as *const ::core::ffi::c_void,
        (core::mem::size_of::<ABC>() as usize) as size_t,
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn set_cache_glyph_widths(
    mut psc: *mut SCRIPT_CACHE,
    mut glyph: WORD,
    mut abc: *mut ABC,
) -> BOOL {
    let mut block: *mut *mut ABC = (core::ptr::addr_of_mut!((*(*psc as *mut ScriptCache)).widths) as *mut *mut ABC)
        .offset(((glyph as ::core::ffi::c_int) >> GLYPH_BLOCK_SHIFT) as isize)
        as *mut *mut ABC;

    if (*block).is_null() && {
        *block = calloc(
            (GLYPH_BLOCK_SIZE as size_t) as _,
            (::core::mem::size_of::<ABC>() as size_t) as _,
        ) as *mut ABC;
        (*block).is_null()
    } {
        return (FALSE) as BOOL;
    }

    memcpy(
        (*block).offset(((glyph as ::core::ffi::c_int) & (GLYPH_BLOCK_MASK as i32)) as isize) as *mut ABC
            as *mut ::core::ffi::c_void,
        abc as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ABC>() as size_t,
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn init_script_cache(hdc: HDC, psc: *mut SCRIPT_CACHE) -> HRESULT {
    let mut sc: *mut ScriptCache = core::ptr::null_mut();
    let mut new_sc: *mut ScriptCache = core::ptr::null_mut();
    let mut size: u32;
    let mut lf: LOGFONTW = core::mem::zeroed();

    if psc.is_null() {
        return E_INVALIDARG;
    }
    if !(*psc).is_null() {
        return S_OK;
    }
    if hdc.is_null() {
        return E_PENDING;
    }

    if GetObjectW(
        GetCurrentObject(hdc, OBJ_FONT as UINT) as HANDLE,
        core::mem::size_of::<LOGFONTW>() as ::core::ffi::c_int,
        &raw mut lf as LPVOID,
    ) == 0
    {
        return E_INVALIDARG;
    }
    /* Ensure canonical result by zeroing extra space in lfFaceName */
    size = lstrlenW(&raw mut lf.lfFaceName as *mut WCHAR as LPCWSTR) as u32;
    memset(
        (&raw mut lf.lfFaceName as *mut WCHAR).add(size as usize) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<[WCHAR; 32]>() - (size as usize) * core::mem::size_of::<WCHAR>(),
    );

    EnterCriticalSection(&raw mut cs_script_cache);
    sc = (script_cache_list.next as *mut ::core::ffi::c_char)
        .offset(-(core::mem::offset_of!(ScriptCache, entry) as isize)) as *mut ScriptCache;
    while &raw mut (*sc).entry != &raw mut script_cache_list {
        if memcmp(
            &raw mut (*sc).lf as *const ::core::ffi::c_void,
            &raw mut lf as *const ::core::ffi::c_void,
            core::mem::size_of::<LOGFONTW>(),
        ) == 0
        {
            (*sc).refcount += 1;
            LeaveCriticalSection(&raw mut cs_script_cache);
            *psc = sc as SCRIPT_CACHE;
            return S_OK;
        }
        sc = ((*sc).entry.next as *mut ::core::ffi::c_char)
            .offset(-(core::mem::offset_of!(ScriptCache, entry) as isize)) as *mut ScriptCache;
    }
    LeaveCriticalSection(&raw mut cs_script_cache);

    new_sc = calloc(
        (1 as usize) as _,
        (core::mem::size_of::<ScriptCache>()) as _,
    ) as *mut ScriptCache;
    if new_sc.is_null() {
        return E_OUTOFMEMORY;
    }
    if GetTextMetricsW(hdc, &raw mut (*new_sc).tm) == 0 {
        free(new_sc as *mut ::core::ffi::c_void);
        return E_INVALIDARG;
    }
    size = GetOutlineTextMetricsW(
        hdc,
        0 as UINT,
        core::ptr::null_mut(),
    ) as u32;
    if size != 0 {
        (*new_sc).otm = malloc(size as usize) as *mut OUTLINETEXTMETRICW;
        (*(*new_sc).otm).otmSize = size as UINT;
        GetOutlineTextMetricsW(hdc, size as UINT, (*new_sc).otm as LPOUTLINETEXTMETRICW);
    }
    (*new_sc).sfnt = (NtGdiGetFontData!(
        hdc,
        MS_MAKE_TAG!('h', 'e', 'a', 'd'),
        0 as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
    ) != GDI_ERROR as DWORD) as ::core::ffi::c_int as BOOL;
    if set_cache_font_properties(hdc, new_sc) == 0 {
        free(new_sc as *mut ::core::ffi::c_void);
        return E_INVALIDARG;
    }
    (*new_sc).lf = lf;
    (*new_sc).refcount = 1 as DWORD;
    *psc = new_sc as SCRIPT_CACHE;

    EnterCriticalSection(&raw mut cs_script_cache);
    list_add_head(&raw mut script_cache_list, &raw mut (*new_sc).entry);
    sc = (script_cache_list.next as *mut ::core::ffi::c_char)
        .offset(-(core::mem::offset_of!(ScriptCache, entry) as isize)) as *mut ScriptCache;
    while &raw mut (*sc).entry != &raw mut script_cache_list {
        if sc != new_sc
            && memcmp(
                &raw mut (*sc).lf as *const ::core::ffi::c_void,
                &raw mut lf as *const ::core::ffi::c_void,
                core::mem::size_of::<LOGFONTW>(),
            ) == 0
        {
            /* Another thread won the race. Use their cache instead of ours */
            list_remove(&raw mut (*new_sc).entry);
            (*sc).refcount += 1;
            LeaveCriticalSection(&raw mut cs_script_cache);
            free(new_sc as *mut ::core::ffi::c_void);
            *psc = sc as SCRIPT_CACHE;
            return S_OK;
        }
        sc = ((*sc).entry.next as *mut ::core::ffi::c_char)
            .offset(-(core::mem::offset_of!(ScriptCache, entry) as isize)) as *mut ScriptCache;
    }
    LeaveCriticalSection(&raw mut cs_script_cache);

    return S_OK;
}

unsafe extern "C" fn mirror_char(ch: WCHAR) -> WCHAR {
    let mirror: WCHAR = get_table_entry_16(
        core::ptr::addr_of!(wine_mirror_map) as *const WCHAR,
        ch,
    ) as WCHAR;
    return if mirror != 0 { mirror } else { ch };
}

unsafe extern "C" fn decode_surrogate_pair(str: *const WCHAR, index: u32, end: u32) -> DWORD {
    if index < end.wrapping_sub(1)
        && IS_SURROGATE_PAIR!(
            *str.offset(index as isize),
            *str.offset(index.wrapping_add(1) as isize),
        ) != 0
    {
        let ch: DWORD = (0x10000
            + ((*str.offset(index as isize) as i32 - 0xd800) << 10)
            + (*str.offset(index.wrapping_add(1) as isize) as i32
                - 0xdc00)) as DWORD;

        return ch;
    }
    return 0;
}

unsafe extern "C" fn usp10_compare_script_range(key: *const core::ffi::c_void, value: *const core::ffi::c_void) -> core::ffi::c_int {
    let range: *const usp10_script_range = value as *const usp10_script_range;
    let ch: *const DWORD = key as *const DWORD;

    if *ch < (*range).rangeFirst {
        return -1;
    }
    if *ch > (*range).rangeLast {
        return 1;
    }
    return 0;
}

unsafe extern "C" fn get_char_script(
    str: *const WCHAR,
    index: ::core::ffi::c_uint,
    end: ::core::ffi::c_uint,
    consumed: *mut ::core::ffi::c_uint,
) -> usp10_script {
    let mut range: *mut usp10_script_range = ::core::ptr::null_mut::<usp10_script_range>();
    let mut type_0: WORD = 0;
    let mut type2: WORD = 0;
    let mut ch: DWORD;

    *consumed = 1;

    if *str.offset(index as isize) == 0xc
        || *str.offset(index as isize) == 0x20
        || *str.offset(index as isize) == 0x202f
    {
        return Script_CR;
    }

    /* These punctuation characters are separated out as Latin punctuation */
    if !wcschr(RUSTCONV_WSTR_AAC290C92B39.as_ptr(), *str.offset(index as isize) as _).is_null() {
        return Script_Punctuation2;
    }

    /* These chars are itemized as Punctuation by Windows */
    if *str.offset(index as isize) == 0x2212
        || *str.offset(index as isize) == 0x2044
    {
        return Script_Punctuation;
    }

    /* Currency Symbols by Unicode point */
    if *str.offset(index as isize) == 0x09f2
        || *str.offset(index as isize) == 0x09f3
    {
        return Script_Bengali_Currency;
    }
    if *str.offset(index as isize) == 0x0af1 {
        return Script_Gujarati_Currency;
    }
    if *str.offset(index as isize) == 0x0e3f {
        return Script_Thai_Currency;
    }
    if *str.offset(index as isize) == 0x20aa {
        return Script_Hebrew_Currency;
    }
    if *str.offset(index as isize) == 0x20ab {
        return Script_Vietnamese_Currency;
    }
    if *str.offset(index as isize) == 0xfb29 {
        return Script_Hebrew_Currency;
    }

    GetStringTypeW(
        CT_CTYPE1,
        str.offset(index as isize) as LPCWSTR,
        1,
        &raw mut type_0,
    );
    GetStringTypeW(
        CT_CTYPE2,
        str.offset(index as isize) as LPCWSTR,
        1,
        &raw mut type2,
    );

    if type_0 == 0 {
        return SCRIPT_UNDEFINED;
    }

    if (type_0 & (C1_CNTRL as WORD)) != 0 {
        return Script_Control;
    }

    ch = decode_surrogate_pair(str, index, end);
    if ch != 0 {
        *consumed = 2;
    } else {
        ch = *str.offset(index as isize) as DWORD;
    }

    range = bsearch(
        &raw mut ch as *const ::core::ffi::c_void,
        &raw const script_ranges as *const usp10_script_range as *const ::core::ffi::c_void,
        (ARRAY_SIZE!(script_ranges)) as _,
        ::core::mem::size_of::<usp10_script_range>() as size_t,
        Some(
            usp10_compare_script_range
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    ) as *mut usp10_script_range;

    if range.is_null() {
        return if *consumed == 2 {
            Script_Surrogates
        } else {
            Script_Undefined
        };
    }

    if (*range).numericScript as ::core::ffi::c_uint != 0
        && ((type_0 as ::core::ffi::c_int & (C1_DIGIT as i32)) != 0
            || type2 == (C2_ARABICNUMBER as WORD))
    {
        return (*range).numericScript;
    }
    if (*range).punctScript as ::core::ffi::c_uint != 0
        && (type_0 as ::core::ffi::c_int & (C1_PUNCT as i32)) != 0
    {
        return (*range).punctScript;
    }
    return (*range).script;
}

unsafe extern "C" fn compare_FindGlyph(
    a: *const ::core::ffi::c_void,
    b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let find: *const FindGlyph_struct = a as *const FindGlyph_struct;
    let idx: *const WORD = b as *const WORD;
    let mut rc: ::core::ffi::c_int = 0;

    if ((*find).target as ::core::ffi::c_int) > (*idx as ::core::ffi::c_int) {
        rc = 1;
    } else if ((*find).target as ::core::ffi::c_int) < (*idx as ::core::ffi::c_int) {
        rc = -1;
    }

    if (*find).ascending == 0 {
        rc *= -1;
    }
    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn USP10_FindGlyphInLogClust(pwLogClust: *const WORD, cChars: INT, target: WORD) -> INT {
    let mut fgs: FindGlyph_struct = FindGlyph_struct {
        ascending: 0,
        target: 0,
    };
    let mut ptr: *mut WORD = core::ptr::null_mut();
    let mut k: INT = 0;

    if (*pwLogClust.offset(0 as isize) as INT)
        < (*pwLogClust.offset((cChars - 1) as isize) as INT)
    {
        fgs.ascending = TRUE as BOOL;
    } else {
        fgs.ascending = FALSE as BOOL;
    }

    fgs.target = target;
    ptr = bsearch(
        core::ptr::addr_of_mut!(fgs) as *const core::ffi::c_void,
        pwLogClust as *const core::ffi::c_void,
        cChars as usize,
        (core::mem::size_of::<WORD>()) as usize,
        Some(
            compare_FindGlyph
                as unsafe extern "C" fn(
                    *const core::ffi::c_void,
                    *const core::ffi::c_void,
                ) -> core::ffi::c_int,
        ),
    ) as *mut WORD;

    if ptr.is_null() {
        return -(1);
    }

    k = (ptr.offset_from(pwLogClust) as INT - 1) as INT;
    while k >= 0 && (*pwLogClust.offset(k as isize) as INT) == (target as INT) {
        k -= 1;
    }
    k += 1;

    return k;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptFreeCache(mut psc: *mut SCRIPT_CACHE) -> HRESULT {
    WINE_TRACE!("%p\n", psc);
    if !psc.is_null() && !(*psc).is_null() {
        let mut sc: *mut ScriptCache = *psc as *mut ScriptCache;
        let mut i: ::core::ffi::c_uint = 0;
        let mut n: INT = 0;
        EnterCriticalSection(core::ptr::addr_of_mut!(cs_script_cache));
        (*sc).refcount = (*sc).refcount.wrapping_sub(1);
        if (*sc).refcount > 0 {
            LeaveCriticalSection(core::ptr::addr_of_mut!(cs_script_cache));
            *psc = core::ptr::null_mut();
            return S_OK;
        }
        list_remove(core::ptr::addr_of_mut!((*sc).entry));
        LeaveCriticalSection(core::ptr::addr_of_mut!(cs_script_cache));

        i = 0 as ::core::ffi::c_uint;
        while (i as ::core::ffi::c_ulong)
            < (GLYPH_MAX as ::core::ffi::c_ulong)
                .wrapping_div(GLYPH_BLOCK_SIZE as ::core::ffi::c_ulong)
        {
            free((*sc).widths[i as usize] as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        i = 0 as ::core::ffi::c_uint;
        while i < NUM_PAGES as ::core::ffi::c_uint {
            let mut j: ::core::ffi::c_uint = 0;
            if !(*sc).page[i as usize].is_null() {
                j = 0 as ::core::ffi::c_uint;
                while (j as ::core::ffi::c_ulong)
                    < (GLYPH_MAX as ::core::ffi::c_ulong)
                        .wrapping_div(GLYPH_BLOCK_SIZE as ::core::ffi::c_ulong)
                {
                    free(
                        (*(*sc).page[i as usize]).glyphs[j as usize] as *mut ::core::ffi::c_void,
                    );
                    j = j.wrapping_add(1);
                }
            }
            free((*sc).page[i as usize] as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free((*sc).GSUB_Table);
        free((*sc).GDEF_Table);
        free((*sc).CMAP_Table);
        free((*sc).GPOS_Table);
        n = 0 as INT;
        while (n as SIZE_T) < (*sc).script_count {
            let mut j: ::core::ffi::c_int = 0;
            j = 0 as ::core::ffi::c_int;
            while (j as SIZE_T) < (*(*sc).scripts.offset(n as isize)).language_count {
                let mut k: ::core::ffi::c_int = 0;
                k = 0 as ::core::ffi::c_int;
                while (k as SIZE_T)
                    < (*(*(*sc).scripts.offset(n as isize))
                        .languages
                        .offset(j as isize))
                    .feature_count
                {
                    free(
                        (*(*(*(*sc).scripts.offset(n as isize))
                            .languages
                            .offset(j as isize))
                        .features
                        .offset(k as isize))
                        .lookups as *mut ::core::ffi::c_void,
                    );
                    k += 1;
                }
                free(
                    (*(*(*sc).scripts.offset(n as isize))
                        .languages
                        .offset(j as isize))
                    .features as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            j = 0 as ::core::ffi::c_int;
            while (j as SIZE_T)
                < (*(*sc).scripts.offset(n as isize))
                    .default_language
                    .feature_count
            {
                free(
                    (*(*(*sc).scripts.offset(n as isize))
                        .default_language
                        .features
                        .offset(j as isize))
                    .lookups as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            free(
                (*(*sc).scripts.offset(n as isize))
                    .default_language
                    .features as *mut ::core::ffi::c_void,
            );
            free(
                (*(*sc).scripts.offset(n as isize)).languages as *mut ::core::ffi::c_void,
            );
            n += 1;
        }
        free((*sc).scripts as *mut ::core::ffi::c_void);
        free((*sc).otm as *mut ::core::ffi::c_void);
        free(sc as *mut ::core::ffi::c_void);
        *psc = core::ptr::null_mut();
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptGetProperties(props: *mut *mut *const SCRIPT_PROPERTIES, num: *mut c_int) -> HRESULT {
    if props.is_null() && num.is_null() {
        return E_INVALIDARG;
    }
    if !num.is_null() {
        *num = ARRAY_SIZE!(script_props) as c_int;
    }
    if !props.is_null() {
        *props = core::ptr::addr_of_mut!(script_props) as *mut *const SCRIPT_PROPERTIES;
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptGetFontProperties(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    sfp: *mut SCRIPT_FONTPROPERTIES,
) -> HRESULT {
    let mut hr: HRESULT;

    if sfp.is_null() {
        return E_INVALIDARG;
    }
    hr = init_script_cache(hdc, psc);
    if hr != S_OK {
        return hr;
    }

    if (*sfp).cBytes as usize != core::mem::size_of::<SCRIPT_FONTPROPERTIES>() {
        return E_INVALIDARG;
    }

    get_cache_font_properties(sfp, *psc as *mut ScriptCache);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptRecordDigitSubstitution(locale: LCID, sds: *mut SCRIPT_DIGITSUBSTITUTE) -> HRESULT {
    let mut locale = locale;
    let mut plgid: DWORD;
    let mut sub: DWORD;

    if sds.is_null() {
        return E_POINTER;
    }

    locale = ConvertDefaultLocale(locale);

    if IsValidLocale(locale, LCID_INSTALLED) == 0 {
        return E_INVALIDARG;
    }

    plgid = (PRIMARYLANGID!(LANGIDFROMLCID!(locale))) as u32;
    (*sds).set_TraditionalDigitLanguage((plgid) as _);

    if plgid == LANG_ARABIC || plgid == LANG_FARSI {
        (*sds).set_NationalDigitLanguage((plgid) as _);
    } else {
        (*sds).set_NationalDigitLanguage((LANG_ENGLISH) as _);
    }

    sub = 0;
    if GetLocaleInfoW(
        locale,
        LOCALE_IDIGITSUBSTITUTION | LOCALE_RETURN_NUMBER,
        core::ptr::addr_of_mut!(sub) as *mut WCHAR,
        (core::mem::size_of::<DWORD>() / core::mem::size_of::<WCHAR>()) as i32,
    ) == 0
    {
        return E_INVALIDARG;
    }

    match sub {
        0 => {
            if plgid == LANG_ARABIC || plgid == LANG_FARSI {
                (*sds).set_DigitSubstitute((SCRIPT_DIGITSUBSTITUTE_CONTEXT) as _);
            } else {
                (*sds).set_DigitSubstitute((SCRIPT_DIGITSUBSTITUTE_NONE) as _);
            }
        }
        1 => {
            (*sds).set_DigitSubstitute((SCRIPT_DIGITSUBSTITUTE_NONE) as _);
        }
        2 => {
            (*sds).set_DigitSubstitute((SCRIPT_DIGITSUBSTITUTE_NATIONAL) as _);
        }
        _ => {
            (*sds).set_DigitSubstitute((SCRIPT_DIGITSUBSTITUTE_TRADITIONAL) as _);
        }
    }

    (*sds).dwReserved = 0;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptApplyDigitSubstitution(
    mut sds: *const SCRIPT_DIGITSUBSTITUTE,
    mut sc: *mut SCRIPT_CONTROL,
    mut ss: *mut SCRIPT_STATE,
) -> HRESULT {
    let mut psds: SCRIPT_DIGITSUBSTITUTE = core::mem::zeroed();

    TRACE!("%p, %p, %p\n", sds, sc, ss);

    if sc.is_null() || ss.is_null() {
        return E_POINTER;
    }
    if sds.is_null() {
        sds = core::ptr::addr_of_mut!(psds);
        if ScriptRecordDigitSubstitution(LOCALE_USER_DEFAULT, core::ptr::addr_of_mut!(psds))
            != S_OK
        {
            return E_INVALIDARG;
        }
    }

    (*sc).set_uDefaultLanguage(LANG_ENGLISH as DWORD);
    (*sc).set_fContextDigits(0 as DWORD);
    (*ss).set_fDigitSubstitute(0 as WORD);

    match ((*sds).DigitSubstitute() as ::core::ffi::c_int) as u32 {
        SCRIPT_DIGITSUBSTITUTE_CONTEXT
        | SCRIPT_DIGITSUBSTITUTE_NATIONAL
        | SCRIPT_DIGITSUBSTITUTE_NONE
        | SCRIPT_DIGITSUBSTITUTE_TRADITIONAL => return S_OK,
        _ => return E_INVALIDARG,
    }
}

unsafe extern "C" fn is_indic(mut script: usp10_script) -> BOOL {
    return (script as ::core::ffi::c_uint >= Script_Devanagari as ::core::ffi::c_uint
        && script as ::core::ffi::c_uint <= Script_Malayalam_Numeric as ::core::ffi::c_uint)
        as BOOL;
}

unsafe extern "C" fn base_indic(script: usp10_script) -> usp10_script {
    match script as ::core::ffi::c_uint {
        24 | 25 => return Script_Devanagari,
        26 | 27 | 28 => return Script_Bengali,
        29 | 30 => return Script_Gurmukhi,
        31 | 32 | 33 => return Script_Gujarati,
        34 | 35 => return Script_Oriya,
        36 | 37 => return Script_Tamil,
        38 | 39 => return Script_Telugu,
        40 | 41 => return Script_Kannada,
        42 | 43 => return Script_Malayalam,
        _ => return Script_Undefined,
    };
}

unsafe extern "C" fn script_is_numeric(script: usp10_script) -> BOOL {
    return scriptInformation[script as usize].props.fNumeric() as BOOL;
}

unsafe extern "C" fn _ItemizeInternal(
    pwcInChars: *const WCHAR,
    cInChars: ::core::ffi::c_int,
    cMaxItems: ::core::ffi::c_int,
    psControl: *const SCRIPT_CONTROL,
    psState: *const SCRIPT_STATE,
    pItems: *mut SCRIPT_ITEM,
    pScriptTags: *mut OPENTYPE_TAG,
    pcItems: *mut ::core::ffi::c_int,
) -> HRESULT {
    const Numeric_space: ::core::ffi::c_int = 0x0020;
    const ZWSP: ::core::ffi::c_int = 0x200B;
    const ZWNJ: ::core::ffi::c_int = 0x200C;
    const ZWJ: ::core::ffi::c_int = 0x200D;

    let mut last_indic: usp10_script = Script_Undefined;
    let mut cnt: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut str: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut New_Script: usp10_script =
        (-(1 as ::core::ffi::c_int)) as usp10_script;
    let mut i: ::core::ffi::c_int = 0;
    let mut levels: *mut WORD = ::core::ptr::null_mut();
    let mut layout_levels: *mut WORD = ::core::ptr::null_mut();
    let mut overrides: *mut WORD = ::core::ptr::null_mut();
    let mut strength: *mut WORD = ::core::ptr::null_mut();
    let mut scripts: *mut usp10_script = ::core::ptr::null_mut();
    let mut baselevel: WORD = 0 as WORD;
    let mut baselayout: WORD = 0 as WORD;
    let mut new_run: BOOL = 0;
    let mut layoutRTL: WORD = 0 as WORD;
    let mut forceLevels: BOOL = FALSE as BOOL;
    let mut consumed: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut res: HRESULT = E_OUTOFMEMORY as HRESULT;

    TRACE!(
        "%s,%d,%d,%p,%p,%p,%p\n",
        debugstr_wn(pwcInChars, cInChars),
        cInChars,
        cMaxItems,
        psControl,
        psState,
        pItems,
        pcItems
    );

    if pwcInChars.is_null()
        || cInChars == 0
        || pItems.is_null()
        || cMaxItems < (2 as ::core::ffi::c_int)
    {
        return E_INVALIDARG as HRESULT;
    }

    scripts = calloc(
        (cInChars as size_t) as _,
        (::core::mem::size_of::<usp10_script>() as size_t) as _,
    ) as *mut usp10_script;
    if scripts.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    i = 0 as ::core::ffi::c_int;
    while i < cInChars {
        if consumed == 0 {
            *scripts.offset(i as isize) = get_char_script(
                pwcInChars,
                i as ::core::ffi::c_uint,
                cInChars as ::core::ffi::c_uint,
                ::core::ptr::addr_of_mut!(consumed),
            );
            consumed = consumed.wrapping_sub(1);
        } else {
            *scripts.offset(i as isize) =
                *scripts.offset((i - (1 as ::core::ffi::c_int)) as isize);
            consumed = consumed.wrapping_sub(1);
        }
        /* Devanagari danda (U+0964) and double danda (U+0965) are used for
           all Indic scripts */
        if (*pwcInChars.offset(i as isize) as ::core::ffi::c_int
            == (0x964 as ::core::ffi::c_int)
            || *pwcInChars.offset(i as isize) as ::core::ffi::c_int
                == (0x965 as ::core::ffi::c_int))
            && last_indic != Script_Undefined
        {
            *scripts.offset(i as isize) = last_indic;
        } else if is_indic(*scripts.offset(i as isize)) != 0 {
            last_indic = base_indic(*scripts.offset(i as isize));
        }

        /* Some unicode points :
           (Zero Width Space U+200B - Right-to-Left Mark U+200F)
           (Left Right Embed U+202A - Left Right Override U+202D)
           (Left Right Isolate U+2066 - Pop Directional Isolate U+2069)
           will force us into bidi mode */
        if forceLevels == 0
            && ((*pwcInChars.offset(i as isize) as ::core::ffi::c_int
                >= (0x200B as ::core::ffi::c_int)
                && *pwcInChars.offset(i as isize) as ::core::ffi::c_int
                    <= (0x200F as ::core::ffi::c_int))
                || (*pwcInChars.offset(i as isize) as ::core::ffi::c_int
                    >= (0x202A as ::core::ffi::c_int)
                    && *pwcInChars.offset(i as isize) as ::core::ffi::c_int
                        <= (0x202E as ::core::ffi::c_int))
                || (*pwcInChars.offset(i as isize) as ::core::ffi::c_int
                    >= (0x2066 as ::core::ffi::c_int)
                    && *pwcInChars.offset(i as isize) as ::core::ffi::c_int
                        <= (0x2069 as ::core::ffi::c_int)))
        {
            forceLevels = TRUE as BOOL;
        }

        /* Diacritical marks merge with other scripts */
        if *scripts.offset(i as isize) == Script_Diacritical {
            if i > (0 as ::core::ffi::c_int) {
                if !pScriptTags.is_null() {
                    *scripts.offset(i as isize) = *scripts
                        .offset((i - (1 as ::core::ffi::c_int)) as isize);
                } else {
                    let mut j: ::core::ffi::c_int = 0;
                    let mut asian: BOOL = FALSE as BOOL;
                    let mut first_script: usp10_script = *scripts
                        .offset((i - (1 as ::core::ffi::c_int)) as isize);
                    j = i - (1 as ::core::ffi::c_int);
                    while j >= (0 as ::core::ffi::c_int)
                        && *scripts.offset(j as isize) == first_script
                        && *pwcInChars.offset(j as isize) as ::core::ffi::c_int != Numeric_space
                    {
                        let mut original: usp10_script = *scripts.offset(j as isize);
                        if original == Script_Ideograph
                            || original == Script_Kana
                            || original == Script_Yi
                            || original == Script_CJK_Han
                            || original == Script_Bopomofo
                        {
                            asian = TRUE as BOOL;
                            break;
                        }
                        if original != Script_MathAlpha
                            && scriptInformation[*scripts.offset(j as isize) as usize]
                                .props
                                .fComplex() as ::core::ffi::c_int
                                != 0
                        {
                            break;
                        }
                        *scripts.offset(j as isize) = *scripts.offset(i as isize);
                        if original == Script_Punctuation2 {
                            break;
                        }
                        j -= 1;
                    }
                    if j >= (0 as ::core::ffi::c_int)
                        && (scriptInformation[*scripts.offset(j as isize) as usize]
                            .props
                            .fComplex() as ::core::ffi::c_int
                            != 0
                            || asian != 0)
                    {
                        *scripts.offset(i as isize) = *scripts.offset(j as isize);
                    }
                }
            }
        }
        i += 1;
    }

    i = 0 as ::core::ffi::c_int;
    while i < cInChars {
        /* Joiners get merged preferencially right */
        if i > (0 as ::core::ffi::c_int)
            && (*pwcInChars.offset(i as isize) as ::core::ffi::c_int
                == (ZWJ as ::core::ffi::c_int)
                || *pwcInChars.offset(i as isize) as ::core::ffi::c_int
                    == (ZWNJ as ::core::ffi::c_int)
                || *pwcInChars.offset(i as isize) as ::core::ffi::c_int
                    == (ZWSP as ::core::ffi::c_int))
        {
            let mut j: ::core::ffi::c_int = 0;
            if i + (1 as ::core::ffi::c_int) == cInChars {
                *scripts.offset(i as isize) = *scripts
                    .offset((i - (1 as ::core::ffi::c_int)) as isize);
            } else {
                j = i + (1 as ::core::ffi::c_int);
                while j < cInChars {
                    if *pwcInChars.offset(j as isize) as ::core::ffi::c_int
                        != (ZWJ as ::core::ffi::c_int)
                        && *pwcInChars.offset(j as isize) as ::core::ffi::c_int
                            != (ZWNJ as ::core::ffi::c_int)
                        && *pwcInChars.offset(j as isize) as ::core::ffi::c_int
                            != (ZWSP as ::core::ffi::c_int)
                        && *pwcInChars.offset(j as isize) as ::core::ffi::c_int != Numeric_space
                    {
                        *scripts.offset(i as isize) = *scripts.offset(j as isize);
                        break;
                    }
                    j += 1;
                }
            }
        }
        i += 1;
    }

    'nomemory: {
        if !psState.is_null() && !psControl.is_null() {
            levels = calloc((cInChars as size_t) as _, (::core::mem::size_of::<WORD>() as size_t) as _)
                as *mut WORD;
            if levels.is_null() {
                break 'nomemory;
            }

            overrides = calloc((cInChars as size_t) as _, (::core::mem::size_of::<WORD>() as size_t) as _)
                as *mut WORD;
            if overrides.is_null() {
                break 'nomemory;
            }

            layout_levels =
                calloc((cInChars as size_t) as _, (::core::mem::size_of::<WORD>() as size_t) as _)
                    as *mut WORD;
            if layout_levels.is_null() {
                break 'nomemory;
            }

            if (*psState).fOverrideDirection() != 0 {
                if forceLevels == 0 {
                    let mut s: SCRIPT_STATE = *psState;
                    s.set_fOverrideDirection(FALSE as WORD);
                    BIDI_DetermineLevels(
                        pwcInChars,
                        cInChars as ::core::ffi::c_uint,
                        ::core::ptr::addr_of_mut!(s),
                        psControl,
                        layout_levels,
                        overrides,
                    );
                    if odd!(
                        *layout_levels.offset((0 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_int,
                    ) != 0
                    {
                        forceLevels = TRUE as BOOL;
                    } else {
                        i = 0 as ::core::ffi::c_int;
                        while i < cInChars {
                            if *layout_levels.offset(i as isize) as ::core::ffi::c_int
                                != *layout_levels
                                    .offset((0 as ::core::ffi::c_int) as isize)
                                    as ::core::ffi::c_int
                            {
                                forceLevels = TRUE as BOOL;
                                break;
                            }
                            i += 1;
                        }
                    }
                }

                BIDI_DetermineLevels(
                    pwcInChars,
                    cInChars as ::core::ffi::c_uint,
                    psState,
                    psControl,
                    levels,
                    overrides,
                );
            } else {
                BIDI_DetermineLevels(
                    pwcInChars,
                    cInChars as ::core::ffi::c_uint,
                    psState,
                    psControl,
                    levels,
                    overrides,
                );
                memcpy(
                    layout_levels as *mut ::core::ffi::c_void,
                    levels as *const ::core::ffi::c_void,
                    (cInChars as size_t).wrapping_mul(
                        ::core::mem::size_of::<WORD>() as size_t,
                    ),
                );
            }
            baselevel = *levels.offset((0 as ::core::ffi::c_int) as isize);
            baselayout =
                *layout_levels.offset((0 as ::core::ffi::c_int) as isize);
            i = 0 as ::core::ffi::c_int;
            while i < cInChars {
                if *levels.offset(i as isize) as ::core::ffi::c_int
                    != *levels.offset((0 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int
                {
                    break;
                }
                i += 1;
            }
            if i >= cInChars
                && odd!(baselevel as ::core::ffi::c_int) == 0
                && odd!((*psState).uBidiLevel() as ::core::ffi::c_int) == 0
                && forceLevels == 0
            {
                free(levels as *mut ::core::ffi::c_void);
                free(overrides as *mut ::core::ffi::c_void);
                free(layout_levels as *mut ::core::ffi::c_void);
                overrides = ::core::ptr::null_mut();
                levels = ::core::ptr::null_mut();
                layout_levels = ::core::ptr::null_mut();
            } else {
                strength =
                    calloc((cInChars as size_t) as _, (::core::mem::size_of::<WORD>() as size_t) as _)
                        as *mut WORD;
                if strength.is_null() {
                    break 'nomemory;
                }
                BIDI_GetStrengths(pwcInChars, cInChars as ::core::ffi::c_uint, psControl, strength);

                /* We currently mis-level leading Diacriticals */
                if *scripts.offset((0 as ::core::ffi::c_int) as isize)
                    == Script_Diacritical
                {
                    i = 0 as ::core::ffi::c_int;
                    while i < cInChars
                        && *scripts.offset((0 as ::core::ffi::c_int) as isize)
                            == Script_Diacritical
                    {
                        *levels.offset(i as isize) = (if odd!(*levels.offset(i as isize) as ::core::ffi::c_int) != 0 {
                            *levels.offset(i as isize) as ::core::ffi::c_int
                                + (1 as ::core::ffi::c_int)
                        } else {
                            *levels.offset(i as isize) as ::core::ffi::c_int
                        }) as WORD;
                        *strength.offset(i as isize) = BIDI_STRONG as WORD;
                        i += 1;
                    }
                }

                /* Math punctuation bordered on both sides by numbers can be
                   merged into the number */
                i = 0 as ::core::ffi::c_int;
                while i < cInChars {
                    if i > (0 as ::core::ffi::c_int)
                        && i < cInChars - (1 as ::core::ffi::c_int)
                        && script_is_numeric(
                            *scripts.offset((i - (1 as ::core::ffi::c_int)) as isize),
                        ) != 0
                        && !wcschr(
                            RUSTCONV_WSTR_E4C82CA7FC14.as_ptr(),
                            *pwcInChars.offset(i as isize) as wchar_t,
                        )
                        .is_null()
                    {
                        if script_is_numeric(
                            *scripts.offset((i + (1 as ::core::ffi::c_int)) as isize),
                        ) != 0
                        {
                            *scripts.offset(i as isize) = *scripts
                                .offset((i + (1 as ::core::ffi::c_int)) as isize);
                            *levels.offset(i as isize) = *levels
                                .offset((i - (1 as ::core::ffi::c_int)) as isize);
                            *strength.offset(i as isize) = *strength
                                .offset((i - (1 as ::core::ffi::c_int)) as isize);
                            i += 1;
                        } else if !wcschr(
                            RUSTCONV_WSTR_292D07C93E60.as_ptr(),
                            *pwcInChars.offset(i as isize) as wchar_t,
                        )
                        .is_null()
                        {
                            let mut j: ::core::ffi::c_int = 0;
                            j = i + (1 as ::core::ffi::c_int);
                            while j < cInChars {
                                if script_is_numeric(*scripts.offset(j as isize)) != 0 {
                                    while i < j {
                                        *scripts.offset(i as isize) = *scripts.offset(j as isize);
                                        *levels.offset(i as isize) = *levels
                                            .offset((i - (1 as ::core::ffi::c_int)) as isize);
                                        *strength.offset(i as isize) = *strength
                                            .offset((i - (1 as ::core::ffi::c_int)) as isize);
                                        i += 1;
                                    }
                                } else if *pwcInChars.offset(i as isize) as ::core::ffi::c_int
                                    != *pwcInChars.offset(j as isize) as ::core::ffi::c_int
                                {
                                    break;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }

                i = 0 as ::core::ffi::c_int;
                while i < cInChars {
                    /* Numerics at level 0 get bumped to level 2 */
                    if *overrides.offset(i as isize) == 0
                        && (*levels.offset(i as isize) as ::core::ffi::c_int
                            == (0 as ::core::ffi::c_int)
                            || (odd!((*psState).uBidiLevel() as ::core::ffi::c_int) != 0
                                && *levels.offset(i as isize) as ::core::ffi::c_int
                                    == (*psState).uBidiLevel() as ::core::ffi::c_int
                                        + (1 as ::core::ffi::c_int)))
                        && script_is_numeric(*scripts.offset(i as isize)) != 0
                    {
                        *levels.offset(i as isize) = 2 as WORD;
                    }

                    /* Joiners get merged preferencially right */
                    if i > (0 as ::core::ffi::c_int)
                        && (*pwcInChars.offset(i as isize) as ::core::ffi::c_int
                            == (ZWJ as ::core::ffi::c_int)
                            || *pwcInChars.offset(i as isize) as ::core::ffi::c_int
                                == (ZWNJ as ::core::ffi::c_int)
                            || *pwcInChars.offset(i as isize) as ::core::ffi::c_int
                                == (ZWSP as ::core::ffi::c_int))
                    {
                        let mut j: ::core::ffi::c_int = 0;
                        if i + (1 as ::core::ffi::c_int) == cInChars
                            && *levels
                                .offset((i - (1 as ::core::ffi::c_int)) as isize)
                                as ::core::ffi::c_int
                                == *levels.offset(i as isize) as ::core::ffi::c_int
                        {
                            *strength.offset(i as isize) = *strength
                                .offset((i - (1 as ::core::ffi::c_int)) as isize);
                        } else {
                            j = i + (1 as ::core::ffi::c_int);
                            while j < cInChars
                                && *levels.offset(i as isize) as ::core::ffi::c_int
                                    == *levels.offset(j as isize) as ::core::ffi::c_int
                            {
                                if *pwcInChars.offset(j as isize) as ::core::ffi::c_int
                                    != (ZWJ as ::core::ffi::c_int)
                                    && *pwcInChars.offset(j as isize) as ::core::ffi::c_int
                                        != (ZWNJ as ::core::ffi::c_int)
                                    && *pwcInChars.offset(j as isize) as ::core::ffi::c_int
                                        != (ZWSP as ::core::ffi::c_int)
                                    && *pwcInChars.offset(j as isize) as ::core::ffi::c_int
                                        != Numeric_space
                                {
                                    *strength.offset(i as isize) = *strength.offset(j as isize);
                                    break;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }

                if (*psControl).fMergeNeutralItems() != 0 {
                    /* Merge the neutrals */
                    i = 0 as ::core::ffi::c_int;
                    while i < cInChars {
                        if *strength.offset(i as isize) as ::core::ffi::c_int
                            == (BIDI_NEUTRAL as ::core::ffi::c_int)
                            || *strength.offset(i as isize) as ::core::ffi::c_int
                                == (BIDI_WEAK as ::core::ffi::c_int)
                        {
                            let mut j: ::core::ffi::c_int = 0;
                            j = i;
                            while j > (0 as ::core::ffi::c_int) {
                                if *levels.offset(i as isize) as ::core::ffi::c_int
                                    != *levels.offset(j as isize) as ::core::ffi::c_int
                                {
                                    break;
                                }
                                if *strength.offset(j as isize) as ::core::ffi::c_int
                                    == (BIDI_STRONG as ::core::ffi::c_int)
                                    || (*strength.offset(i as isize) as ::core::ffi::c_int
                                        == (BIDI_NEUTRAL as ::core::ffi::c_int)
                                        && *strength.offset(j as isize) as ::core::ffi::c_int
                                            == (BIDI_WEAK as ::core::ffi::c_int))
                                {
                                    *scripts.offset(i as isize) = *scripts.offset(j as isize);
                                    *strength.offset(i as isize) = *strength.offset(j as isize);
                                    break;
                                }
                                j -= 1;
                            }
                        }
                        /* Try going the other way */
                        if *strength.offset(i as isize) as ::core::ffi::c_int
                            == (BIDI_NEUTRAL as ::core::ffi::c_int)
                            || *strength.offset(i as isize) as ::core::ffi::c_int
                                == (BIDI_WEAK as ::core::ffi::c_int)
                        {
                            let mut j: ::core::ffi::c_int = 0;
                            j = i;
                            while j < cInChars {
                                if *levels.offset(i as isize) as ::core::ffi::c_int
                                    != *levels.offset(j as isize) as ::core::ffi::c_int
                                {
                                    break;
                                }
                                if *strength.offset(j as isize) as ::core::ffi::c_int
                                    == (BIDI_STRONG as ::core::ffi::c_int)
                                    || (*strength.offset(i as isize) as ::core::ffi::c_int
                                        == (BIDI_NEUTRAL as ::core::ffi::c_int)
                                        && *strength.offset(j as isize) as ::core::ffi::c_int
                                            == (BIDI_WEAK as ::core::ffi::c_int))
                                {
                                    *scripts.offset(i as isize) = *scripts.offset(j as isize);
                                    *strength.offset(i as isize) = *strength.offset(j as isize);
                                    break;
                                }
                                j += 1;
                            }
                        }
                        i += 1;
                    }
                }
            }
        }

        while (levels.is_null()
            || (!levels.is_null()
                && cnt + (1 as ::core::ffi::c_int) < cInChars
                && *levels.offset((cnt + (1 as ::core::ffi::c_int)) as isize)
                    as ::core::ffi::c_int
                    == *levels.offset((0 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int))
            && (cnt < cInChars
                && *pwcInChars.offset(cnt as isize) as ::core::ffi::c_int == Numeric_space)
        {
            cnt += 1;
        }

        if cnt == cInChars {
            /* All Spaces */
            cnt = 0 as ::core::ffi::c_int;
            New_Script = *scripts.offset(cnt as isize);
        }

        (*pItems.offset(index as isize)).iCharPos = 0 as ::core::ffi::c_int;
        (*pItems.offset(index as isize)).a = scriptInformation[*scripts.offset(cnt as isize) as usize].a;
        if !pScriptTags.is_null() {
            *pScriptTags.offset(index as isize) =
                scriptInformation[*scripts.offset(cnt as isize) as usize].scriptTag;
        }

        if !strength.is_null()
            && *strength.offset(cnt as isize) as ::core::ffi::c_int
                == (BIDI_STRONG as ::core::ffi::c_int)
        {
            str = *strength.offset(cnt as isize) as ::core::ffi::c_int;
        } else if !strength.is_null() {
            str = *strength.offset((0 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int;
        }

        cnt = 0 as ::core::ffi::c_int;

        if !levels.is_null() {
            if *strength.offset(cnt as isize) as ::core::ffi::c_int
                == (BIDI_STRONG as ::core::ffi::c_int)
            {
                layoutRTL = odd!(*layout_levels.offset(cnt as isize) as ::core::ffi::c_int) as WORD;
            } else {
                layoutRTL = ((*psState).uBidiLevel() as ::core::ffi::c_int != 0
                    || odd!(*layout_levels.offset(cnt as isize) as ::core::ffi::c_int) != 0)
                    as ::core::ffi::c_int as WORD;
            }
            if !overrides.is_null() {
                (*pItems.offset(index as isize)).a.s.set_fOverrideDirection(
                    (*overrides.offset(cnt as isize) as ::core::ffi::c_int
                        != (0 as ::core::ffi::c_int))
                        as ::core::ffi::c_int as WORD,
                );
            }
            (*pItems.offset(index as isize)).a.set_fRTL(
                (*levels.offset(cnt as isize) as ::core::ffi::c_int & 1) as WORD,
            );
            if script_is_numeric((*pItems.offset(index as isize)).a.eScript() as usp10_script) != 0 {
                (*pItems.offset(index as isize)).a.set_fLayoutRTL(layoutRTL as WORD);
            } else {
                (*pItems.offset(index as isize))
                    .a
                    .set_fLayoutRTL((*pItems.offset(index as isize)).a.fRTL() as WORD);
            }
            (*pItems.offset(index as isize)).a.s.set_uBidiLevel(*levels.offset(cnt as isize) as WORD);
        } else if (*pItems.offset(index as isize)).a.s.uBidiLevel() == 0
            || (!overrides.is_null()
                && *overrides.offset(cnt as isize) as ::core::ffi::c_int != 0)
        {
            if (*pItems.offset(index as isize)).a.s.uBidiLevel() as ::core::ffi::c_int
                != baselevel as ::core::ffi::c_int
            {
                (*pItems.offset(index as isize))
                    .a
                    .s
                    .set_fOverrideDirection(TRUE as WORD);
            }
            layoutRTL = odd!(baselayout as ::core::ffi::c_int) as WORD;
            (*pItems.offset(index as isize)).a.s.set_uBidiLevel(baselevel);
            (*pItems.offset(index as isize))
                .a
                .set_fRTL(odd!(baselevel as ::core::ffi::c_int) as WORD);
            if script_is_numeric((*pItems.offset(index as isize)).a.eScript() as usp10_script) != 0 {
                (*pItems.offset(index as isize))
                    .a
                    .set_fLayoutRTL(odd!(baselayout as ::core::ffi::c_int) as WORD);
            } else {
                (*pItems.offset(index as isize))
                    .a
                    .set_fLayoutRTL((*pItems.offset(index as isize)).a.fRTL() as WORD);
            }
        }

        TRACE!(
            "New_Level=%i New_Strength=%i New_Script=%d, eScript=%d index=%d cnt=%d iCharPos=%d\n",
            if !levels.is_null() {
                *levels.offset(cnt as isize) as ::core::ffi::c_int
            } else {
                -(1 as ::core::ffi::c_int)
            },
            str,
            New_Script as ::core::ffi::c_uint,
            (*pItems.offset(index as isize)).a.eScript() as ::core::ffi::c_int,
            index,
            cnt,
            (*pItems.offset(index as isize)).iCharPos
        );

        cnt = 1 as ::core::ffi::c_int;
        while cnt < cInChars {
            if *pwcInChars.offset(cnt as isize) as ::core::ffi::c_int != Numeric_space {
                New_Script = *scripts.offset(cnt as isize);
            } else if !levels.is_null() {
                let mut j: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                while cnt + j < cInChars - (1 as ::core::ffi::c_int)
                    && *pwcInChars.offset((cnt + j) as isize) as ::core::ffi::c_int == Numeric_space
                    && *levels.offset(cnt as isize) as ::core::ffi::c_int
                        == *levels.offset((cnt + j) as isize) as ::core::ffi::c_int
                {
                    j += 1;
                }
                if cnt + j < cInChars
                    && *levels.offset(cnt as isize) as ::core::ffi::c_int
                        == *levels.offset((cnt + j) as isize) as ::core::ffi::c_int
                {
                    New_Script = *scripts.offset((cnt + j) as isize);
                } else {
                    New_Script = *scripts.offset(cnt as isize);
                }
            }

            new_run = FALSE as BOOL;
            /* merge space strengths*/
            if !strength.is_null()
                && *strength.offset(cnt as isize) as ::core::ffi::c_int
                    == (BIDI_STRONG as ::core::ffi::c_int)
                && str != (BIDI_STRONG as ::core::ffi::c_int)
                && New_Script == (*pItems.offset(index as isize)).a.eScript() as usp10_script
            {
                str = BIDI_STRONG as ::core::ffi::c_int;
            }

            if !strength.is_null()
                && *strength.offset(cnt as isize) as ::core::ffi::c_int
                    == (BIDI_NEUTRAL as ::core::ffi::c_int)
                && str == (BIDI_STRONG as ::core::ffi::c_int)
                && *pwcInChars.offset(cnt as isize) as ::core::ffi::c_int != Numeric_space
                && New_Script == (*pItems.offset(index as isize)).a.eScript() as usp10_script
            {
                str = BIDI_NEUTRAL as ::core::ffi::c_int;
            }

            /* changes in level */
            if !levels.is_null()
                && *levels.offset(cnt as isize) as ::core::ffi::c_int
                    != (*pItems.offset(index as isize)).a.s.uBidiLevel() as ::core::ffi::c_int
            {
                TRACE!(
                    "Level break(%i/%i)\n",
                    (*pItems.offset(index as isize)).a.s.uBidiLevel() as ::core::ffi::c_int,
                    *levels.offset(cnt as isize) as ::core::ffi::c_int
                );
                new_run = TRUE as BOOL;
            }
            /* changes in strength */
            else if !strength.is_null()
                && *pwcInChars.offset(cnt as isize) as ::core::ffi::c_int != Numeric_space
                && str != *strength.offset(cnt as isize) as ::core::ffi::c_int
            {
                TRACE!(
                    "Strength break (%i/%i)\n",
                    str,
                    *strength.offset(cnt as isize) as ::core::ffi::c_int
                );
                new_run = TRUE as BOOL;
            }
            /* changes in script */
            else if (*pwcInChars.offset(cnt as isize) as ::core::ffi::c_int != Numeric_space
                && New_Script != (-(1 as ::core::ffi::c_int)) as usp10_script
                && New_Script != (*pItems.offset(index as isize)).a.eScript() as usp10_script)
                || New_Script == Script_Control
            {
                TRACE!(
                    "Script break(%i/%i)\n",
                    (*pItems.offset(index as isize)).a.eScript() as ::core::ffi::c_int,
                    New_Script as ::core::ffi::c_uint
                );
                new_run = TRUE as BOOL;
            }

            if new_run == 0
                && !strength.is_null()
                && str == (BIDI_STRONG as ::core::ffi::c_int)
            {
                layoutRTL = odd!(*layout_levels.offset(cnt as isize) as ::core::ffi::c_int) as WORD;
                if script_is_numeric((*pItems.offset(index as isize)).a.eScript() as usp10_script) != 0 {
                    (*pItems.offset(index as isize)).a.set_fLayoutRTL(layoutRTL as WORD);
                }
            }

            if new_run != 0 {
                TRACE!(
                    "New_Level = %i, New_Strength = %i, New_Script=%d, eScript=%d\n",
                    if !levels.is_null() {
                        *levels.offset(cnt as isize) as ::core::ffi::c_int
                    } else {
                        -(1 as ::core::ffi::c_int)
                    },
                    if !strength.is_null() {
                        *strength.offset(cnt as isize) as ::core::ffi::c_int
                    } else {
                        str
                    },
                    New_Script as ::core::ffi::c_uint,
                    (*pItems.offset(index as isize)).a.eScript() as ::core::ffi::c_int
                );

                index += 1;
                if index + (1 as ::core::ffi::c_int) > cMaxItems {
                    break 'nomemory;
                }

                if !strength.is_null() {
                    str = *strength.offset(cnt as isize) as ::core::ffi::c_int;
                }

                (*pItems.offset(index as isize)).iCharPos = cnt;
                memset(
                    ::core::ptr::addr_of_mut!((*pItems.offset(index as isize)).a)
                        as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<SCRIPT_ANALYSIS>() as size_t,
                );

                (*pItems.offset(index as isize)).a = scriptInformation[New_Script as usize].a;
                if !pScriptTags.is_null() {
                    *pScriptTags.offset(index as isize) =
                        scriptInformation[New_Script as usize].scriptTag;
                }
                if !levels.is_null() {
                    if !overrides.is_null() {
                        (*pItems.offset(index as isize)).a.s.set_fOverrideDirection(
                            (*overrides.offset(cnt as isize) as ::core::ffi::c_int
                                != (0 as ::core::ffi::c_int))
                                as ::core::ffi::c_int as WORD,
                        );
                    }
                    if *layout_levels.offset(cnt as isize) as ::core::ffi::c_int
                        == (0 as ::core::ffi::c_int)
                    {
                        layoutRTL = 0 as WORD;
                    } else {
                        layoutRTL = (layoutRTL as ::core::ffi::c_int != 0
                            || (*layout_levels.offset(cnt as isize) as ::core::ffi::c_int & 1) != 0)
                            as ::core::ffi::c_int as WORD;
                    }
                    (*pItems.offset(index as isize)).a.set_fRTL(
                        (*levels.offset(cnt as isize) as ::core::ffi::c_int & 1) as WORD,
                    );
                    if script_is_numeric((*pItems.offset(index as isize)).a.eScript() as usp10_script) != 0 {
                        (*pItems.offset(index as isize)).a.set_fLayoutRTL(layoutRTL as WORD);
                    } else {
                        (*pItems.offset(index as isize))
                            .a
                            .set_fLayoutRTL((*pItems.offset(index as isize)).a.fRTL() as WORD);
                    }
                    (*pItems.offset(index as isize))
                        .a
                        .s
                        .set_uBidiLevel(*levels.offset(cnt as isize) as WORD);
                } else if (*pItems.offset(index as isize)).a.s.uBidiLevel() == 0
                    || (!overrides.is_null()
                        && *overrides.offset(cnt as isize) as ::core::ffi::c_int != 0)
                {
                    if (*pItems.offset(index as isize)).a.s.uBidiLevel() as ::core::ffi::c_int
                        != baselevel as ::core::ffi::c_int
                    {
                        (*pItems.offset(index as isize))
                            .a
                            .s
                            .set_fOverrideDirection(TRUE as WORD);
                    }
                    (*pItems.offset(index as isize)).a.s.set_uBidiLevel(baselevel);
                    (*pItems.offset(index as isize))
                        .a
                        .set_fRTL(odd!(baselevel as ::core::ffi::c_int) as WORD);
                    if script_is_numeric((*pItems.offset(index as isize)).a.eScript() as usp10_script) != 0 {
                        (*pItems.offset(index as isize)).a.set_fLayoutRTL(layoutRTL as WORD);
                    } else {
                        (*pItems.offset(index as isize))
                            .a
                            .set_fLayoutRTL((*pItems.offset(index as isize)).a.fRTL() as WORD);
                    }
                }

                TRACE!(
                    "index=%d cnt=%d iCharPos=%d\n",
                    index,
                    cnt,
                    (*pItems.offset(index as isize)).iCharPos
                );
            }
            cnt += 1;
        }

        /* While not strictly necessary according to the spec, make sure the n+1
         * item is set up to prevent random behaviour if the caller erroneously
         * checks the n+1 structure                                              */
        index += 1;
        if index + (1 as ::core::ffi::c_int) > cMaxItems {
            break 'nomemory;
        }
        memset(
            ::core::ptr::addr_of_mut!((*pItems.offset(index as isize)).a) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<SCRIPT_ANALYSIS>() as size_t,
        );

        TRACE!(
            "index=%d cnt=%d iCharPos=%d\n",
            index,
            cnt,
            (*pItems.offset(index as isize)).iCharPos
        );

        /*  Set one SCRIPT_STATE item being returned  */
        if !pcItems.is_null() {
            *pcItems = index;
        }

        /*  Set SCRIPT_ITEM                                     */
        (*pItems.offset(index as isize)).iCharPos = cnt; /* the last item contains the ptr to the lastchar */
        res = S_OK as HRESULT;
    }

    free(levels as *mut ::core::ffi::c_void);
    free(overrides as *mut ::core::ffi::c_void);
    free(layout_levels as *mut ::core::ffi::c_void);
    free(strength as *mut ::core::ffi::c_void);
    free(scripts as *mut ::core::ffi::c_void);
    return res;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptItemizeOpenType(
    pwcInChars: *const WCHAR,
    cInChars: i32,
    cMaxItems: i32,
    psControl: *const SCRIPT_CONTROL,
    psState: *const SCRIPT_STATE,
    pItems: *mut SCRIPT_ITEM,
    pScriptTags: *mut OPENTYPE_TAG,
    pcItems: *mut i32,
) -> HRESULT {
    _ItemizeInternal(pwcInChars, cInChars, cMaxItems, psControl, psState, pItems, pScriptTags, pcItems)
}

#[no_mangle]
pub unsafe extern "system" fn ScriptItemize(
    pwcInChars: *const WCHAR,
    cInChars: i32,
    cMaxItems: i32,
    psControl: *const SCRIPT_CONTROL,
    psState: *const SCRIPT_STATE,
    pItems: *mut SCRIPT_ITEM,
    pcItems: *mut i32,
) -> HRESULT {
    _ItemizeInternal(pwcInChars, cInChars, cMaxItems, psControl, psState, pItems, core::ptr::null_mut(), pcItems)
}

unsafe extern "C" fn getGivenTabWidth(
    mut psc: *mut ScriptCache,
    mut pTabdef: *mut SCRIPT_TABDEF,
    mut charPos: ::core::ffi::c_int,
    mut current_x: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut defWidth: ::core::ffi::c_int = 0;
    let mut cTabStops: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut lpTabPos: *mut INT = ::core::ptr::null_mut::<INT>();
    let mut nTabOrg: INT = 0 as INT;
    let mut x: INT = 0 as INT;
    if !pTabdef.is_null() {
        lpTabPos = (*pTabdef).pTabStops as *mut INT;
    }
    if !pTabdef.is_null() && (*pTabdef).iTabOrigin != 0 {
        if (*pTabdef).iScale != 0 {
            nTabOrg = ((*pTabdef).iTabOrigin * (*pTabdef).iScale / 4 as ::core::ffi::c_int) as INT;
        } else {
            nTabOrg = ((*pTabdef).iTabOrigin as LONG * (*psc).tm.tmAveCharWidth) as INT;
        }
    }
    if !pTabdef.is_null() {
        cTabStops = (*pTabdef).cTabStops;
    }
    if cTabStops == 1 as ::core::ffi::c_int {
        if (*pTabdef).iScale != 0 {
            defWidth = *(*pTabdef)
                .pTabStops
                .offset(0 as ::core::ffi::c_int as isize)
                * (*pTabdef).iScale
                / 4 as ::core::ffi::c_int;
        } else {
            defWidth = (*(*pTabdef)
                .pTabStops
                .offset(0 as ::core::ffi::c_int as isize) as LONG
                * (*psc).tm.tmAveCharWidth) as ::core::ffi::c_int;
        }
        cTabStops = 0 as ::core::ffi::c_int;
    } else if (*pTabdef).iScale != 0 {
        defWidth = 32 as ::core::ffi::c_int * (*pTabdef).iScale / 4 as ::core::ffi::c_int;
    } else {
        defWidth = (8 as LONG * (*psc).tm.tmAveCharWidth) as ::core::ffi::c_int;
    }
    while cTabStops > 0 as ::core::ffi::c_int {
        let mut position: ::core::ffi::c_int = *lpTabPos;
        if position < 0 as ::core::ffi::c_int {
            position = -(1 as ::core::ffi::c_int) * position;
        }
        if (*pTabdef).iScale != 0 {
            position = position * (*pTabdef).iScale / 4 as ::core::ffi::c_int;
        } else {
            position = (position as LONG * (*psc).tm.tmAveCharWidth) as ::core::ffi::c_int;
        }
        if nTabOrg as ::core::ffi::c_int + position > current_x {
            if position >= 0 as ::core::ffi::c_int {
                x = (nTabOrg as ::core::ffi::c_int + position - current_x) as INT;
                break;
            } else {
                WINE_FIXME!("Negative tabstop\n");
                break;
            }
        } else {
            lpTabPos = lpTabPos.offset(1);
            cTabStops -= 1;
        }
    }
    if cTabStops == 0 && defWidth > 0 as ::core::ffi::c_int {
        x = (((current_x - nTabOrg as ::core::ffi::c_int) / defWidth + 1 as ::core::ffi::c_int)
            * defWidth
            - current_x) as INT;
    } else if cTabStops == 0 && defWidth < 0 as ::core::ffi::c_int {
        WINE_FIXME!("TODO: Negative defWidth\n");
    }
    return x as ::core::ffi::c_int;
}

unsafe extern "C" fn requires_fallback(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    psa: *mut SCRIPT_ANALYSIS,
    pwcInChars: *const WCHAR,
    cChars: i32,
) -> BOOL {
    let mut glyphs: *mut WORD;

    if (*psa).fNoGlyphIndex() != 0 {
        return (FALSE) as BOOL;
    }

    if init_script_cache(hdc, psc) != S_OK {
        return (FALSE) as BOOL;
    }

    if SHAPE_CheckFontForRequiredFeatures(hdc, *psc as *mut ScriptCache, psa) != S_OK {
        return (TRUE) as BOOL;
    }

    glyphs = calloc((cChars as usize) as _, (core::mem::size_of::<WORD>()) as _) as *mut WORD;
    if glyphs.is_null() {
        return (FALSE) as BOOL;
    }
    if ScriptGetCMap(hdc, psc, pwcInChars, cChars, 0, glyphs) != S_OK {
        free(glyphs as *mut core::ffi::c_void);
        return (TRUE) as BOOL;
    }
    free(glyphs as *mut core::ffi::c_void);

    return (FALSE) as BOOL;
}

unsafe extern "C" fn find_fallback_font(scriptid: usp10_script, FaceName: *mut WCHAR) {
    let mut hkey: HKEY = core::ptr::null_mut();
    if RegOpenKeyA(
        HKEY_CURRENT_USER,
        b"Software\\Wine\\Uniscribe\\Fallback\0".as_ptr() as LPCSTR,
        &raw mut hkey,
    ) == 0
    {
        let mut value: [WCHAR; 10] = [0; 10];
        let mut count: DWORD = (32usize * core::mem::size_of::<WCHAR>()) as DWORD; // LF_FACESIZE
        let mut type_: DWORD = 0;

        swprintf(
            &raw mut value as *mut WCHAR,
            (ARRAY_SIZE!(value)) as _,
            RUSTCONV_WSTR_1A1DAE0EED51.as_ptr(),
            scriptInformation[scriptid as usize].scriptTag,
        );
        if RegQueryValueExW(
            hkey,
            &raw mut value as *mut WCHAR as LPCWSTR,
            core::ptr::null_mut(),
            &raw mut type_,
            FaceName as LPBYTE,
            &raw mut count,
        ) != 0
        {
            lstrcpyW(
                FaceName as LPWSTR,
                &raw const scriptInformation[scriptid as usize].fallbackFont as LPCWSTR,
            );
        }
        RegCloseKey(hkey);
    } else {
        lstrcpyW(
            FaceName as LPWSTR,
            &raw const scriptInformation[scriptid as usize].fallbackFont as LPCWSTR,
        );
    }
}

#[no_mangle]
pub unsafe extern "system" fn ScriptStringAnalyse(
    hdc: HDC,
    mut pString: *const ::core::ffi::c_void,
    cString: ::core::ffi::c_int,
    cGlyphs: ::core::ffi::c_int,
    iCharset: ::core::ffi::c_int,
    dwFlags: DWORD,
    iReqWidth: ::core::ffi::c_int,
    psControl: *mut SCRIPT_CONTROL,
    psState: *mut SCRIPT_STATE,
    piDx: *const ::core::ffi::c_int,
    pTabdef: *mut SCRIPT_TABDEF,
    pbInClass: *const BYTE,
    pssa: *mut SCRIPT_STRING_ANALYSIS,
) -> HRESULT {
    let mut hr: HRESULT = E_OUTOFMEMORY;
    let mut analysis: *mut StringAnalysis = ::core::ptr::null_mut::<StringAnalysis>();
    let mut sControl: SCRIPT_CONTROL = ::core::mem::zeroed();
    let mut sState: SCRIPT_STATE = ::core::mem::zeroed();
    let mut i: ::core::ffi::c_int = 0;
    let mut num_items: ::core::ffi::c_int = cString + 1;
    let mut BidiLevel: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut iString: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut items: *mut SCRIPT_ITEM = ::core::ptr::null_mut::<SCRIPT_ITEM>();

    // TRACE output (ros_dbg_log) omitted: logging only.

    if iCharset != -1 {
        // FIXME: Only Unicode strings are supported
        return E_INVALIDARG;
    }
    if cString < 1 || pString.is_null() {
        return E_INVALIDARG;
    }
    if (dwFlags & SSA_GLYPHS) != 0 && hdc.is_null() {
        return E_PENDING;
    }

    analysis = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<StringAnalysis>() as size_t) as _,
    ) as *mut StringAnalysis;
    if analysis.is_null() {
        return E_OUTOFMEMORY;
    }
    (*analysis).pItem = calloc(
        (num_items as size_t) as _,
        (::core::mem::size_of::<SCRIPT_ITEM>() as size_t) as _,
    ) as *mut SCRIPT_ITEM;

    'error: {
        if (*analysis).pItem.is_null() {
            break 'error;
        }

        // FIXME: handle clipping
        (*analysis).clip_len = cString;
        (*analysis).hdc = hdc;
        (*analysis).ssa_flags = dwFlags;

        if !psState.is_null() {
            sState = *psState;
        } else {
            memset(
                core::ptr::addr_of_mut!(sState) as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                core::mem::size_of::<SCRIPT_STATE>() as size_t,
            );
        }

        if !psControl.is_null() {
            sControl = *psControl;
        } else {
            memset(
                core::ptr::addr_of_mut!(sControl) as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                core::mem::size_of::<SCRIPT_CONTROL>() as size_t,
            );
        }

        if (dwFlags & SSA_PASSWORD) != 0 {
            iString = calloc(
                (cString as size_t) as _,
                (::core::mem::size_of::<WCHAR>() as size_t) as _,
            ) as *mut WCHAR;
            if iString.is_null() {
                hr = E_OUTOFMEMORY;
                break 'error;
            }
            i = 0;
            while i < cString {
                *iString.offset(i as isize) = *(pString as *const WCHAR);
                i += 1;
            }
            pString = iString as *const ::core::ffi::c_void;
        }

        hr = ScriptItemize(
            pString as *const WCHAR,
            cString,
            num_items,
            core::ptr::addr_of_mut!(sControl),
            core::ptr::addr_of_mut!(sState),
            (*analysis).pItem,
            core::ptr::addr_of_mut!((*analysis).numItems),
        );
        if hr < 0 {
            break 'error;
        }

        /* Having as many items as codepoints is the worst case scenario, try to reclaim some memory. */
        items = realloc(
            (*analysis).pItem as *mut ::core::ffi::c_void,
            (((*analysis).numItems + 1) as size_t)
                * (::core::mem::size_of::<SCRIPT_ITEM>() as size_t),
        ) as *mut SCRIPT_ITEM;
        if !items.is_null() {
            (*analysis).pItem = items;
        }

        /* set back to out of memory for default goto error behaviour */
        hr = E_OUTOFMEMORY;

        if (dwFlags & SSA_BREAK) != 0 {
            (*analysis).logattrs = calloc(
                (cString as size_t) as _,
                (::core::mem::size_of::<SCRIPT_LOGATTR>() as size_t) as _,
            ) as *mut SCRIPT_LOGATTR;
            if (*analysis).logattrs.is_null() {
                break 'error;
            }

            i = 0;
            while i < (*analysis).numItems {
                ScriptBreak(
                    (pString as *const WCHAR).offset(
                        (*(*analysis).pItem.offset(i as isize)).iCharPos as isize,
                    ) as *const WCHAR,
                    (*(*analysis).pItem.offset((i + 1) as isize)).iCharPos
                        - (*(*analysis).pItem.offset(i as isize)).iCharPos,
                    core::ptr::addr_of_mut!((*(*analysis).pItem.offset(i as isize)).a),
                    (*analysis)
                        .logattrs
                        .offset((*(*analysis).pItem.offset(i as isize)).iCharPos as isize)
                        as *mut SCRIPT_LOGATTR,
                );
                i += 1;
            }
        }

        (*analysis).logical2visual = calloc(
            ((*analysis).numItems as size_t) as _,
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t) as _,
        ) as *mut ::core::ffi::c_int;
        if (*analysis).logical2visual.is_null() {
            break 'error;
        }
        BidiLevel = calloc(
            ((*analysis).numItems as size_t) as _,
            (::core::mem::size_of::<BYTE>() as size_t) as _,
        ) as *mut BYTE;
        if BidiLevel.is_null() {
            break 'error;
        }

        if (dwFlags & SSA_GLYPHS) != 0 {
            let mut tab_x: ::core::ffi::c_int = 0;

            (*analysis).glyphs = calloc(
                ((*analysis).numItems as size_t) as _,
                (::core::mem::size_of::<StringGlyphs>() as size_t) as _,
            ) as *mut StringGlyphs;
            if (*analysis).glyphs.is_null() {
                break 'error;
            }

            i = 0;
            while i < (*analysis).numItems {
                let sc: *mut SCRIPT_CACHE = core::ptr::addr_of_mut!(
                    (*(*analysis).glyphs.offset(i as isize)).sc
                ) as *mut SCRIPT_CACHE;
                let cChar: ::core::ffi::c_int = (*(*analysis)
                    .pItem
                    .offset((i + 1) as isize))
                .iCharPos
                    - (*(*analysis).pItem.offset(i as isize)).iCharPos;
                let mut multiplier: ::core::ffi::c_int = 2;
                let mut numGlyphs: ::core::ffi::c_int = 0;
                let mut glyphs: *mut WORD = ::core::ptr::null_mut::<WORD>();
                let mut pwLogClust: *mut WORD = calloc(
                    (cChar as size_t) as _,
                    (::core::mem::size_of::<WORD>() as size_t) as _,
                ) as *mut WORD;
                let mut piAdvance: *mut ::core::ffi::c_int =
                    ::core::ptr::null_mut::<::core::ffi::c_int>();
                let mut psva: *mut SCRIPT_VISATTR = ::core::ptr::null_mut::<SCRIPT_VISATTR>();
                let mut pGoffset: *mut GOFFSET = ::core::ptr::null_mut::<GOFFSET>();
                let mut numGlyphsReturned: ::core::ffi::c_int = 0;
                let mut originalFont: HFONT = 0x0 as HFONT;

                /* FIXME: non unicode strings */
                let pStr: *const WCHAR = pString as *const WCHAR;
                (*(*analysis).glyphs.offset(i as isize)).fallbackFont =
                    ::core::ptr::null_mut::<HFONT__>();

                if pwLogClust.is_null() {
                    hr = E_OUTOFMEMORY;
                    break 'error;
                }

                if (dwFlags & SSA_FALLBACK) != 0
                    && requires_fallback(
                        hdc,
                        sc,
                        core::ptr::addr_of_mut!((*(*analysis).pItem.offset(i as isize)).a),
                        pStr.offset((*(*analysis).pItem.offset(i as isize)).iCharPos as isize)
                            as *const WCHAR,
                        cChar,
                    ) != 0
                {
                    let mut lf: LOGFONTW = ::core::mem::zeroed();
                    GetObjectW(
                        GetCurrentObject(hdc, OBJ_FONT as UINT) as HANDLE,
                        ::core::mem::size_of::<LOGFONTW>() as ::core::ffi::c_int,
                        core::ptr::addr_of_mut!(lf) as LPVOID,
                    );
                    lf.lfCharSet = scriptInformation
                        [(*(*analysis).pItem.offset(i as isize)).a.eScript() as usize]
                        .props
                        .bCharSet() as BYTE;
                    lf.lfFaceName[0 as usize] = 0 as WCHAR;
                    find_fallback_font(
                        (*(*analysis).pItem.offset(i as isize)).a.eScript() as usp10_script,
                        core::ptr::addr_of_mut!(lf.lfFaceName) as *mut WCHAR,
                    );
                    if lf.lfFaceName[0 as usize] != 0 {
                        (*(*analysis).glyphs.offset(i as isize)).fallbackFont =
                            CreateFontIndirectW(core::ptr::addr_of_mut!(lf));
                        if !(*(*analysis).glyphs.offset(i as isize))
                            .fallbackFont
                            .is_null()
                        {
                            ScriptFreeCache(sc);
                            originalFont = SelectObject(
                                hdc,
                                (*(*analysis).glyphs.offset(i as isize)).fallbackFont as HGDIOBJ,
                            ) as HFONT;
                        }
                    }
                }

                /* FIXME: When we properly shape Hangul remove this check */
                if (dwFlags & SSA_LINK) != 0
                    && (*(*analysis).glyphs.offset(i as isize))
                        .fallbackFont
                        .is_null()
                    && (*(*analysis).pItem.offset(i as isize)).a.eScript() as ::core::ffi::c_int
                        == Script_Hangul as ::core::ffi::c_int
                {
                    (*(*analysis).pItem.offset(i as isize))
                        .a
                        .set_fNoGlyphIndex(TRUE as WORD);
                }

                if (dwFlags & SSA_LINK) != 0
                    && (*(*analysis).glyphs.offset(i as isize))
                        .fallbackFont
                        .is_null()
                    && scriptInformation[(*(*analysis).pItem.offset(i as isize)).a.eScript() as usize]
                        .props
                        .fComplex()
                        == 0
                    && (*(*analysis).pItem.offset(i as isize)).a.fRTL() == 0
                {
                    (*(*analysis).pItem.offset(i as isize))
                        .a
                        .set_fNoGlyphIndex(TRUE as WORD);
                }

                loop {
                    if multiplier > 8 {
                        hr = E_OUTOFMEMORY;
                        break;
                    }

                    free(glyphs as *mut ::core::ffi::c_void);
                    free(piAdvance as *mut ::core::ffi::c_void);
                    free(psva as *mut ::core::ffi::c_void);
                    free(pGoffset as *mut ::core::ffi::c_void);

                    numGlyphs = multiplier * cChar + 16;
                    glyphs = calloc(
                        (numGlyphs as size_t) as _,
                        (::core::mem::size_of::<WORD>() as size_t) as _,
                    ) as *mut WORD;
                    piAdvance = calloc(
                        (numGlyphs as size_t) as _,
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t) as _,
                    ) as *mut ::core::ffi::c_int;
                    psva = calloc(
                        (numGlyphs as size_t) as _,
                        (::core::mem::size_of::<SCRIPT_VISATTR>() as size_t) as _,
                    ) as *mut SCRIPT_VISATTR;
                    pGoffset = calloc(
                        (numGlyphs as size_t) as _,
                        (::core::mem::size_of::<GOFFSET>() as size_t) as _,
                    ) as *mut GOFFSET;

                    if glyphs.is_null() || piAdvance.is_null() || psva.is_null() || pGoffset.is_null()
                    {
                        hr = E_OUTOFMEMORY;
                        break;
                    }

                    hr = ScriptShape(
                        hdc,
                        sc,
                        pStr.offset((*(*analysis).pItem.offset(i as isize)).iCharPos as isize)
                            as *const WCHAR,
                        cChar,
                        numGlyphs,
                        core::ptr::addr_of_mut!((*(*analysis).pItem.offset(i as isize)).a),
                        glyphs,
                        pwLogClust,
                        psva,
                        core::ptr::addr_of_mut!(numGlyphsReturned),
                    );
                    if hr == E_OUTOFMEMORY {
                        multiplier *= 2;
                        continue;
                    }

                    hr = ScriptPlace(
                        hdc,
                        sc,
                        glyphs,
                        numGlyphsReturned,
                        psva,
                        core::ptr::addr_of_mut!((*(*analysis).pItem.offset(i as isize)).a),
                        piAdvance,
                        pGoffset,
                        core::ptr::addr_of_mut!((*(*analysis).glyphs.offset(i as isize)).abc),
                    );
                    break;
                }

                if !originalFont.is_null() {
                    SelectObject(hdc, originalFont as HGDIOBJ);
                }

                if hr < 0 {
                    free(glyphs as *mut ::core::ffi::c_void);
                    free(pwLogClust as *mut ::core::ffi::c_void);
                    free(piAdvance as *mut ::core::ffi::c_void);
                    free(psva as *mut ::core::ffi::c_void);
                    free(pGoffset as *mut ::core::ffi::c_void);
                    break 'error;
                }

                if (dwFlags & SSA_TAB) != 0 {
                    let mut tabi: ::core::ffi::c_int = 0;
                    tabi = 0;
                    while tabi < cChar {
                        if *pStr.offset(
                            ((*(*analysis).pItem.offset(i as isize)).iCharPos + tabi) as isize,
                        ) as ::core::ffi::c_int
                            == 0x0009
                        {
                            *piAdvance.offset(tabi as isize) = getGivenTabWidth(
                                (*(*analysis).glyphs.offset(i as isize)).sc,
                                pTabdef,
                                (*(*analysis).pItem.offset(i as isize)).iCharPos + tabi,
                                tab_x,
                            );
                        }
                        tab_x += *piAdvance.offset(tabi as isize);
                        tabi += 1;
                    }
                }

                (*(*analysis).glyphs.offset(i as isize)).numGlyphs = numGlyphsReturned;
                (*(*analysis).glyphs.offset(i as isize)).glyphs = glyphs;
                (*(*analysis).glyphs.offset(i as isize)).pwLogClust = pwLogClust;
                (*(*analysis).glyphs.offset(i as isize)).piAdvance = piAdvance;
                (*(*analysis).glyphs.offset(i as isize)).psva = psva;
                (*(*analysis).glyphs.offset(i as isize)).pGoffset = pGoffset;
                (*(*analysis).glyphs.offset(i as isize)).iMaxPosX = -1;

                *BidiLevel.offset(i as isize) =
                    (*(*analysis).pItem.offset(i as isize)).a.s.uBidiLevel() as BYTE;
                i += 1;
            }
        } else {
            i = 0;
            while i < (*analysis).numItems {
                *BidiLevel.offset(i as isize) =
                    (*(*analysis).pItem.offset(i as isize)).a.s.uBidiLevel() as BYTE;
                i += 1;
            }
        }

        ScriptLayout(
            (*analysis).numItems,
            BidiLevel,
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
            (*analysis).logical2visual,
        );
        free(BidiLevel as *mut ::core::ffi::c_void);

        *pssa = analysis as SCRIPT_STRING_ANALYSIS;
        free(iString as *mut ::core::ffi::c_void);
        return S_OK;
    }

    // error:
    free(iString as *mut ::core::ffi::c_void);
    free(BidiLevel as *mut ::core::ffi::c_void);
    free((*analysis).glyphs as *mut ::core::ffi::c_void);
    free((*analysis).logattrs as *mut ::core::ffi::c_void);
    free((*analysis).pItem as *mut ::core::ffi::c_void);
    free((*analysis).logical2visual as *mut ::core::ffi::c_void);
    free(analysis as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn does_glyph_start_cluster(
    pva: *const SCRIPT_VISATTR,
    pwLogClust: *const WORD,
    cChars: ::core::ffi::c_int,
    glyph: ::core::ffi::c_int,
    direction: ::core::ffi::c_int,
) -> BOOL {
    if (*pva.offset(glyph as isize)).fClusterStart() != 0 {
        return (TRUE) as BOOL;
    }
    if USP10_FindGlyphInLogClust(pwLogClust, cChars, glyph as WORD) >= 0 {
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn SS_ItemOut(
    mut ssa: SCRIPT_STRING_ANALYSIS,
    mut iX: ::core::ffi::c_int,
    mut iY: ::core::ffi::c_int,
    mut iItem: ::core::ffi::c_int,
    mut cStart: ::core::ffi::c_int,
    mut cEnd: ::core::ffi::c_int,
    mut uOptions: UINT,
    mut prc: *const RECT,
    mut fSelected: BOOL,
    mut fDisabled: BOOL,
) -> HRESULT {
    let mut analysis: *mut StringAnalysis = ::core::ptr::null_mut::<StringAnalysis>();
    let mut off_x: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut hr: HRESULT = 0;
    let mut BkColor: COLORREF = 0x0 as COLORREF;
    let mut TextColor: COLORREF = 0x0 as COLORREF;
    let mut BkMode: INT = 0 as INT;
    let mut runStart: INT = 0;
    let mut runEnd: INT = 0;
    let mut iGlyph: INT = 0;
    let mut cGlyphs: INT = 0;
    let mut oldFont: HFONT = 0x0 as HFONT;
    let mut crc: RECT = tagRECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut i: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p,%d,%d,%d,%d,%d, 0x%1x, %d, %d)\n", ssa, iX, iY, iItem, cStart, cEnd, uOptions, fSelected, fDisabled);
    analysis = ssa as *mut StringAnalysis;
    if analysis.is_null() {
        return E_INVALIDARG as HRESULT;
    }
    if (cStart >= 0 as ::core::ffi::c_int
        && (*(*analysis)
            .pItem
            .offset((iItem + 1 as ::core::ffi::c_int) as isize))
        .iCharPos
            <= cStart)
        || (cEnd >= 0 as ::core::ffi::c_int
            && (*(*analysis).pItem.offset(iItem as isize)).iCharPos >= cEnd)
    {
        return S_OK as HRESULT;
    }
    if !prc.is_null() {
        memcpy(
            &raw mut crc as *mut ::core::ffi::c_void,
            prc as *const ::core::ffi::c_void,
            ::core::mem::size_of::<RECT>() as size_t,
        );
    }
    if fSelected != 0 {
        BkMode = GetBkMode((*analysis).hdc) as INT;
        SetBkMode((*analysis).hdc, OPAQUE as ::core::ffi::c_int);
        BkColor = GetBkColor((*analysis).hdc);
        SetBkColor(
            (*analysis).hdc,
            NtUserGetSysColor!(COLOR_HIGHLIGHT as ::core::ffi::c_int) as COLORREF,
        );
        if fDisabled == 0 {
            TextColor = GetTextColor((*analysis).hdc);
            SetTextColor(
                (*analysis).hdc,
                NtUserGetSysColor!(COLOR_HIGHLIGHTTEXT as ::core::ffi::c_int) as COLORREF,
            );
        }
    }
    if !(*(*analysis).glyphs.offset(iItem as isize))
        .fallbackFont
        .is_null()
    {
        oldFont = SelectObject(
            (*analysis).hdc,
            (*(*analysis).glyphs.offset(iItem as isize)).fallbackFont as HGDIOBJ,
        ) as HFONT;
    }
    if cStart >= 0 as ::core::ffi::c_int
        && (*(*analysis)
            .pItem
            .offset((iItem + 1 as ::core::ffi::c_int) as isize))
        .iCharPos
            > cStart
        && (*(*analysis).pItem.offset(iItem as isize)).iCharPos <= cStart
    {
        runStart = (cStart - (*(*analysis).pItem.offset(iItem as isize)).iCharPos) as INT;
    } else {
        runStart = 0 as INT;
    }
    if cEnd >= 0 as ::core::ffi::c_int
        && (*(*analysis)
            .pItem
            .offset((iItem + 1 as ::core::ffi::c_int) as isize))
        .iCharPos
            > cEnd
        && (*(*analysis).pItem.offset(iItem as isize)).iCharPos <= cEnd
    {
        runEnd = (cEnd
            - 1 as ::core::ffi::c_int
            - (*(*analysis).pItem.offset(iItem as isize)).iCharPos) as INT;
    } else {
        runEnd = ((*(*analysis)
            .pItem
            .offset((iItem + 1 as ::core::ffi::c_int) as isize))
        .iCharPos
            - (*(*analysis).pItem.offset(iItem as isize)).iCharPos
            - 1 as ::core::ffi::c_int) as INT;
    }
    if (*(*analysis).pItem.offset(iItem as isize)).a.fRTL() != 0 {
        if cEnd >= 0 as ::core::ffi::c_int
            && cEnd
                < (*(*analysis)
                    .pItem
                    .offset((iItem + 1 as ::core::ffi::c_int) as isize))
                .iCharPos
        {
            ScriptStringCPtoX(ssa, cEnd, FALSE as BOOL, &raw mut off_x);
        } else {
            ScriptStringCPtoX(
                ssa,
                (*(*analysis)
                    .pItem
                    .offset((iItem + 1 as ::core::ffi::c_int) as isize))
                .iCharPos
                    - 1 as ::core::ffi::c_int,
                TRUE as BOOL,
                &raw mut off_x,
            );
        }
        crc.left = (iX + off_x) as LONG;
    } else {
        if cStart >= 0 as ::core::ffi::c_int && runStart != 0 {
            ScriptStringCPtoX(ssa, cStart, FALSE as BOOL, &raw mut off_x);
        } else {
            ScriptStringCPtoX(
                ssa,
                (*(*analysis).pItem.offset(iItem as isize)).iCharPos,
                FALSE as BOOL,
                &raw mut off_x,
            );
        }
        crc.left = (iX + off_x) as LONG;
    }
    if (*(*analysis).pItem.offset(iItem as isize)).a.fRTL() != 0 {
        iGlyph = *(*(*analysis).glyphs.offset(iItem as isize))
            .pwLogClust
            .offset(runEnd as isize) as INT;
    } else {
        iGlyph = *(*(*analysis).glyphs.offset(iItem as isize))
            .pwLogClust
            .offset(runStart as isize) as INT;
    }
    if (*(*analysis).pItem.offset(iItem as isize)).a.fRTL() != 0 {
        cGlyphs = *(*(*analysis).glyphs.offset(iItem as isize))
            .pwLogClust
            .offset(runStart as isize) as INT
            - iGlyph;
    } else {
        cGlyphs = *(*(*analysis).glyphs.offset(iItem as isize))
            .pwLogClust
            .offset(runEnd as isize) as INT
            - iGlyph;
    }
    cGlyphs += 1;
    if (*(*analysis).pItem.offset(iItem as isize)).a.fRTL() != 0 {
        i = (*(*analysis)
            .pItem
            .offset((iItem + 1 as ::core::ffi::c_int) as isize))
        .iCharPos
            - 1 as ::core::ffi::c_int;
    } else {
        i = (*(*analysis).pItem.offset(iItem as isize)).iCharPos;
    }
    while i >= (*(*analysis).pItem.offset(iItem as isize)).iCharPos
        && i < (*(*analysis)
            .pItem
            .offset((iItem + 1 as ::core::ffi::c_int) as isize))
        .iCharPos
    {
        if *(*(*analysis).glyphs.offset(iItem as isize))
            .pwLogClust
            .offset((i - (*(*analysis).pItem.offset(iItem as isize)).iCharPos) as isize)
            as ::core::ffi::c_int
            == iGlyph
        {
            if (*(*analysis).pItem.offset(iItem as isize)).a.fRTL() != 0 {
                ScriptStringCPtoX(ssa, i, TRUE as BOOL, &raw mut off_x);
            } else {
                ScriptStringCPtoX(ssa, i, FALSE as BOOL, &raw mut off_x);
            }
            break;
        } else {
            if (*(*analysis).pItem.offset(iItem as isize)).a.fRTL() as ::core::ffi::c_int != 0 {
                i -= 1;
            } else {
                i += 1;
            };
        }
    }
    if cEnd < 0 as ::core::ffi::c_int
        || scriptInformation[(*(*analysis).pItem.offset(iItem as isize)).a.eScript() as usize]
            .props
            .fNeedsCaretInfo() as ::core::ffi::c_int
            != 0
    {
        let mut direction: INT = 0;
        let mut clust_glyph: INT = 0;
        clust_glyph = iGlyph + cGlyphs;
        if (*(*analysis).pItem.offset(iItem as isize)).a.fRTL() != 0 {
            direction = -(1 as ::core::ffi::c_int) as INT;
        } else {
            direction = 1 as INT;
        }
        while clust_glyph < (*(*analysis).glyphs.offset(iItem as isize)).numGlyphs
            && does_glyph_start_cluster(
                (*(*analysis).glyphs.offset(iItem as isize)).psva,
                (*(*analysis).glyphs.offset(iItem as isize)).pwLogClust,
                (*(*analysis)
                    .pItem
                    .offset((iItem + 1 as ::core::ffi::c_int) as isize))
                .iCharPos
                    - (*(*analysis).pItem.offset(iItem as isize)).iCharPos,
                clust_glyph as ::core::ffi::c_int,
                direction as ::core::ffi::c_int,
            ) == 0
        {
            cGlyphs += 1;
            clust_glyph += 1;
        }
    }
    hr = ScriptTextOut(
        (*analysis).hdc,
        &raw mut (*(*analysis).glyphs.offset(iItem as isize)).sc as *mut SCRIPT_CACHE,
        iX + off_x,
        iY,
        uOptions,
        &raw mut crc,
        &raw mut (*(*analysis).pItem.offset(iItem as isize)).a,
        ::core::ptr::null::<WCHAR>(),
        0 as ::core::ffi::c_int,
        (*(*analysis).glyphs.offset(iItem as isize))
            .glyphs
            .offset(iGlyph as isize) as *mut WORD,
        cGlyphs as ::core::ffi::c_int,
        (*(*analysis).glyphs.offset(iItem as isize))
            .piAdvance
            .offset(iGlyph as isize) as *mut ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_int>(),
        (*(*analysis).glyphs.offset(iItem as isize))
            .pGoffset
            .offset(iGlyph as isize) as *mut GOFFSET,
    );
    WINE_TRACE!("ScriptTextOut hr=%08lx\n", hr);
    if fSelected != 0 {
        SetBkColor((*analysis).hdc, BkColor);
        SetBkMode((*analysis).hdc, BkMode as ::core::ffi::c_int);
        if fDisabled == 0 {
            SetTextColor((*analysis).hdc, TextColor);
        }
    }
    if !(*(*analysis).glyphs.offset(iItem as isize))
        .fallbackFont
        .is_null()
    {
        SelectObject((*analysis).hdc, oldFont as HGDIOBJ);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptStringOut(
    ssa: SCRIPT_STRING_ANALYSIS,
    mut iX: i32,
    mut iY: i32,
    mut uOptions: UINT,
    mut prc: *const RECT,
    mut iMinSel: i32,
    mut iMaxSel: i32,
    mut fDisabled: BOOL,
) -> HRESULT {
    let mut analysis: *mut StringAnalysis = core::ptr::null_mut();
    let mut item: i32 = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p,%d,%d,0x%08x,%s,%d,%d,%d)\n", ssa, iX, iY, uOptions, wine_dbgstr_rect(prc), iMinSel, iMaxSel, fDisabled);
    analysis = ssa as *mut StringAnalysis;
    if analysis.is_null() {
        return E_INVALIDARG;
    }
    if ((*analysis).ssa_flags & (SSA_GLYPHS as DWORD)) == 0 {
        return E_INVALIDARG;
    }
    item = 0;
    while item < (*analysis).numItems {
        hr = SS_ItemOut(
            ssa,
            iX,
            iY,
            *(*analysis).logical2visual.offset(item as isize),
            -1,
            -1,
            uOptions,
            prc,
            (FALSE) as BOOL,
            fDisabled,
        );
        if hr < 0 {
            return hr;
        }
        item += 1;
    }
    if iMinSel < iMaxSel
        && (iMinSel > 0 || iMaxSel > 0)
    {
        if iMaxSel > 0 && iMinSel < 0 {
            iMinSel = 0;
        }
        item = 0;
        while item < (*analysis).numItems {
            hr = SS_ItemOut(
                ssa,
                iX,
                iY,
                *(*analysis).logical2visual.offset(item as isize),
                iMinSel,
                iMaxSel,
                uOptions,
                prc,
                (TRUE) as BOOL,
                fDisabled,
            );
            if hr < 0 {
                return hr;
            }
            item += 1;
        }
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptStringCPtoX(
    mut ssa: SCRIPT_STRING_ANALYSIS,
    mut icp: ::core::ffi::c_int,
    mut fTrailing: BOOL,
    mut pX: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut item: ::core::ffi::c_int = 0;
    let mut runningX: ::core::ffi::c_int = 0;
    let mut analysis: *mut StringAnalysis = ssa as *mut StringAnalysis;
    if ssa.is_null() || pX.is_null() {
        return S_FALSE;
    }
    if ((*analysis).ssa_flags & SSA_GLYPHS) == 0 {
        return S_FALSE;
    }
    /* icp out of range */
    if icp < 0 {
        (*analysis).flags |= SCRIPT_STRING_ANALYSIS_FLAGS_INVALID as DWORD;
        return E_INVALIDARG;
    }
    item = 0;
    while item < (*analysis).numItems {
        let mut CP: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut offset: ::core::ffi::c_int = 0;
        i = *(*analysis).logical2visual.offset(item as isize);
        CP = (*(*analysis).pItem.offset((i + 1) as isize)).iCharPos
            - (*(*analysis).pItem.offset(i as isize)).iCharPos;
        /* initialize max extents for uninitialized runs */
        if (*(*analysis).glyphs.offset(i as isize)).iMaxPosX == -1 {
            if (*(*analysis).pItem.offset(i as isize)).a.fRTL() != 0 {
                ScriptCPtoX(
                    0,
                    (FALSE) as BOOL,
                    CP,
                    (*(*analysis).glyphs.offset(i as isize)).numGlyphs,
                    (*(*analysis).glyphs.offset(i as isize)).pwLogClust,
                    (*(*analysis).glyphs.offset(i as isize)).psva,
                    (*(*analysis).glyphs.offset(i as isize)).piAdvance,
                    &raw mut (*(*analysis).pItem.offset(i as isize)).a,
                    &raw mut (*(*analysis).glyphs.offset(i as isize)).iMaxPosX,
                );
            } else {
                ScriptCPtoX(
                    CP,
                    (TRUE) as BOOL,
                    CP,
                    (*(*analysis).glyphs.offset(i as isize)).numGlyphs,
                    (*(*analysis).glyphs.offset(i as isize)).pwLogClust,
                    (*(*analysis).glyphs.offset(i as isize)).psva,
                    (*(*analysis).glyphs.offset(i as isize)).piAdvance,
                    &raw mut (*(*analysis).pItem.offset(i as isize)).a,
                    &raw mut (*(*analysis).glyphs.offset(i as isize)).iMaxPosX,
                );
            }
        }
        if icp >= (*(*analysis).pItem.offset((i + 1) as isize)).iCharPos
            || icp < (*(*analysis).pItem.offset(i as isize)).iCharPos
        {
            runningX += (*(*analysis).glyphs.offset(i as isize)).iMaxPosX;
            item += 1;
        } else {
            icp -= (*(*analysis).pItem.offset(i as isize)).iCharPos;
            ScriptCPtoX(
                icp,
                fTrailing,
                CP,
                (*(*analysis).glyphs.offset(i as isize)).numGlyphs,
                (*(*analysis).glyphs.offset(i as isize)).pwLogClust,
                (*(*analysis).glyphs.offset(i as isize)).psva,
                (*(*analysis).glyphs.offset(i as isize)).piAdvance,
                &raw mut (*(*analysis).pItem.offset(i as isize)).a,
                &raw mut offset,
            );
            runningX += offset;
            *pX = runningX;
            return S_OK;
        }
    }
    /* icp out of range */
    (*analysis).flags |= SCRIPT_STRING_ANALYSIS_FLAGS_INVALID as DWORD;
    return E_INVALIDARG;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptStringXtoCP(
    ssa: SCRIPT_STRING_ANALYSIS,
    mut iX: ::core::ffi::c_int,
    piCh: *mut ::core::ffi::c_int,
    piTrailing: *mut ::core::ffi::c_int,
) -> HRESULT {
    let analysis: *mut StringAnalysis = ssa as *mut StringAnalysis;
    let mut item: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p), %d, (%p), (%p)\n", ssa, iX, piCh, piTrailing);
    if ssa.is_null() || piCh.is_null() || piTrailing.is_null() {
        return S_FALSE;
    }
    if (*analysis).ssa_flags & SSA_GLYPHS as DWORD == 0 {
        return S_FALSE;
    }

    /* out of range */
    if iX < 0 {
        if (*(*analysis).pItem.offset(0 as isize))
            .a
            .fRTL()
            != 0
        {
            *piCh = 1;
            *piTrailing = (FALSE as i32);
        } else {
            *piCh = -(1);
            *piTrailing = (TRUE as i32);
        }
        return S_OK;
    }

    item = 0;
    while item < (*analysis).numItems {
        let mut i: ::core::ffi::c_int = 0;
        let mut CP: ::core::ffi::c_int = 0;
        i = 0;
        while i < (*analysis).numItems && *(*analysis).logical2visual.offset(i as isize) != item {
            i += 1;
        }
        CP = (*(*analysis)
            .pItem
            .offset((i + 1) as isize))
        .iCharPos
            - (*(*analysis).pItem.offset(i as isize)).iCharPos;
        /* initialize max extents for uninitialized runs */
        if (*(*analysis).glyphs.offset(i as isize)).iMaxPosX == -(1) {
            if (*(*analysis).pItem.offset(i as isize)).a.fRTL() != 0 {
                ScriptCPtoX(
                    0,
                    (FALSE) as BOOL,
                    CP,
                    (*(*analysis).glyphs.offset(i as isize)).numGlyphs,
                    (*(*analysis).glyphs.offset(i as isize)).pwLogClust,
                    (*(*analysis).glyphs.offset(i as isize)).psva,
                    (*(*analysis).glyphs.offset(i as isize)).piAdvance,
                    &raw mut (*(*analysis).pItem.offset(i as isize)).a,
                    &raw mut (*(*analysis).glyphs.offset(i as isize)).iMaxPosX,
                );
            } else {
                ScriptCPtoX(
                    CP,
                    (TRUE) as BOOL,
                    CP,
                    (*(*analysis).glyphs.offset(i as isize)).numGlyphs,
                    (*(*analysis).glyphs.offset(i as isize)).pwLogClust,
                    (*(*analysis).glyphs.offset(i as isize)).psva,
                    (*(*analysis).glyphs.offset(i as isize)).piAdvance,
                    &raw mut (*(*analysis).pItem.offset(i as isize)).a,
                    &raw mut (*(*analysis).glyphs.offset(i as isize)).iMaxPosX,
                );
            }
        }

        if iX > (*(*analysis).glyphs.offset(i as isize)).iMaxPosX {
            iX -= (*(*analysis).glyphs.offset(i as isize)).iMaxPosX;
            item += 1;
            continue;
        }

        ScriptXtoCP(
            iX,
            CP,
            (*(*analysis).glyphs.offset(i as isize)).numGlyphs,
            (*(*analysis).glyphs.offset(i as isize)).pwLogClust,
            (*(*analysis).glyphs.offset(i as isize)).psva,
            (*(*analysis).glyphs.offset(i as isize)).piAdvance,
            &raw mut (*(*analysis).pItem.offset(i as isize)).a,
            piCh,
            piTrailing,
        );
        *piCh += (*(*analysis).pItem.offset(i as isize)).iCharPos;

        return S_OK;
    }

    /* out of range */
    *piCh = (*(*analysis).pItem.offset((*analysis).numItems as isize)).iCharPos;
    *piTrailing = (FALSE as i32);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptStringFree(pssa: *mut SCRIPT_STRING_ANALYSIS) -> HRESULT {
    let mut analysis: *mut StringAnalysis = core::ptr::null_mut();
    let mut invalid: BOOL;
    let mut i: i32;

    if pssa.is_null() || {
        analysis = *pssa as *mut StringAnalysis;
        analysis.is_null()
    } {
        return E_INVALIDARG;
    }

    invalid = ((*analysis).flags & (SCRIPT_STRING_ANALYSIS_FLAGS_INVALID as DWORD)) as BOOL;

    if !(*analysis).glyphs.is_null() {
        i = 0;
        while i < (*analysis).numItems {
            free((*(*analysis).glyphs.offset(i as isize)).glyphs as *mut core::ffi::c_void);
            free((*(*analysis).glyphs.offset(i as isize)).pwLogClust as *mut core::ffi::c_void);
            free((*(*analysis).glyphs.offset(i as isize)).piAdvance as *mut core::ffi::c_void);
            free((*(*analysis).glyphs.offset(i as isize)).psva as *mut core::ffi::c_void);
            free((*(*analysis).glyphs.offset(i as isize)).pGoffset as *mut core::ffi::c_void);
            if !(*(*analysis).glyphs.offset(i as isize)).fallbackFont.is_null() {
                DeleteObject((*(*analysis).glyphs.offset(i as isize)).fallbackFont as HGDIOBJ);
            }
            ScriptFreeCache(
                core::ptr::addr_of_mut!((*(*analysis).glyphs.offset(i as isize)).sc) as *mut SCRIPT_CACHE,
            );
            i += 1;
        }
        free((*analysis).glyphs as *mut core::ffi::c_void);
    }

    free((*analysis).pItem as *mut core::ffi::c_void);
    free((*analysis).logattrs as *mut core::ffi::c_void);
    free((*analysis).logical2visual as *mut core::ffi::c_void);
    free(analysis as *mut core::ffi::c_void);

    if invalid != 0 {
        return E_INVALIDARG;
    }
    return S_OK;
}

unsafe extern "C" fn get_cluster_size(pwLogClust: *const WORD, cChars: i32, item: i32, direction: i32, iCluster: *mut i32, check_out: *mut i32) -> i32 {
    let mut clust_size: i32 = 1;
    let mut check: i32;
    let clust: WORD = *pwLogClust.offset(item as isize);

    check = item + direction;
    while check < cChars && check >= 0 {
        if !(*pwLogClust.offset(check as isize) as i32 == clust as i32) {
            break;
        }
        clust_size += 1;
        if !iCluster.is_null() && *iCluster == -1 {
            *iCluster = item;
        }
        check += direction;
    }

    if !check_out.is_null() {
        *check_out = check;
    }

    return clust_size;
}

unsafe extern "C" fn get_glyph_cluster_advance(mut piAdvance: *const ::core::ffi::c_int, mut pva: *const SCRIPT_VISATTR, mut pwLogClust: *const WORD, mut cGlyphs: ::core::ffi::c_int, mut cChars: ::core::ffi::c_int, mut glyph: ::core::ffi::c_int, mut direction: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut advance: ::core::ffi::c_int;
    let mut log_clust_max: ::core::ffi::c_int;

    advance = *piAdvance.offset(glyph as isize);

    if *pwLogClust.offset(0 as isize) as ::core::ffi::c_int
        > *pwLogClust.offset((cChars - 1) as isize) as ::core::ffi::c_int
    {
        log_clust_max = *pwLogClust.offset(0 as isize) as ::core::ffi::c_int;
    } else {
        log_clust_max = *pwLogClust.offset((cChars - 1) as isize) as ::core::ffi::c_int;
    }

    if glyph > log_clust_max {
        return advance;
    }

    glyph += direction;
    while glyph < cGlyphs && glyph >= (0 as ::core::ffi::c_int) {
        if does_glyph_start_cluster(pva, pwLogClust, cChars, glyph, direction) != 0 {
            break;
        }
        if glyph > log_clust_max {
            break;
        }
        advance += *piAdvance.offset(glyph as isize);
        glyph += direction;
    }

    return advance;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptCPtoX(
    mut iCP: ::core::ffi::c_int,
    mut fTrailing: BOOL,
    mut cChars: ::core::ffi::c_int,
    mut cGlyphs: ::core::ffi::c_int,
    mut pwLogClust: *const WORD,
    mut psva: *const SCRIPT_VISATTR,
    mut piAdvance: *const ::core::ffi::c_int,
    mut psa: *const SCRIPT_ANALYSIS,
    mut piX: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut item: ::core::ffi::c_int;
    let mut iPosX: ::core::ffi::c_float;
    let mut iSpecial: ::core::ffi::c_int = -1;
    let mut iCluster: ::core::ffi::c_int = -1;
    let mut clust_size: ::core::ffi::c_int = 1;
    let mut special_size: ::core::ffi::c_float = 0.0f32;
    let mut iMaxPos: ::core::ffi::c_int = 0;
    let mut advance: ::core::ffi::c_int = 0;
    let mut rtl: BOOL = (FALSE as i32);

    if (*psa).fRTL() as ::core::ffi::c_int != 0 && (*psa).fLogicalOrder() == 0 {
        rtl = (TRUE as i32);
    }

    if fTrailing != 0 {
        iCP += 1;
    }

    if rtl != 0 {
        let mut max_clust: ::core::ffi::c_int =
            *pwLogClust.offset(0 as isize) as ::core::ffi::c_int;

        item = 0;
        while item < cGlyphs {
            if *pwLogClust.offset(item as isize) as ::core::ffi::c_int > max_clust {
                ERR!("We do not handle non reversed clusters properly\n");
                break;
            } else {
                item += 1;
            }
        }

        iMaxPos = 0;
        item = max_clust;
        while item >= 0 {
            iMaxPos += *piAdvance.offset(item as isize);
            item -= 1;
        }
    }

    iPosX = 0.0f32;
    item = 0;
    while item < iCP && item < cChars {
        if iSpecial == -1
            && (iCluster == -1 || iCluster + clust_size <= item)
        {
            let mut check: ::core::ffi::c_int = 0;
            let mut clust: ::core::ffi::c_int =
                *pwLogClust.offset(item as isize) as ::core::ffi::c_int;

            iCluster = -1;
            clust_size = get_cluster_size(
                pwLogClust,
                cChars,
                item,
                1,
                &raw mut iCluster,
                &raw mut check,
            );

            advance = get_glyph_cluster_advance(
                piAdvance,
                psva,
                pwLogClust,
                cGlyphs,
                cChars,
                clust,
                1,
            );

            if check >= cChars && iMaxPos == 0 {
                let mut glyph: ::core::ffi::c_int;
                glyph = clust;
                while glyph < cGlyphs {
                    special_size += get_glyph_cluster_advance(
                        piAdvance,
                        psva,
                        pwLogClust,
                        cGlyphs,
                        cChars,
                        glyph,
                        1,
                    ) as ::core::ffi::c_float;
                    glyph += 1;
                }
                iSpecial = item;
                special_size /= (cChars - item) as ::core::ffi::c_float;
                iPosX += special_size;
            } else {
                if scriptInformation[(*psa).eScript() as usize]
                    .props
                    .fNeedsCaretInfo()
                    != 0
                {
                    clust_size -= 1;
                    if clust_size == 0 {
                        iPosX += advance as ::core::ffi::c_float;
                    }
                } else {
                    iPosX += advance as ::core::ffi::c_float / clust_size as ::core::ffi::c_float;
                }
            }
        } else if iSpecial != -1 {
            iPosX += special_size;
        } else {
            /* (iCluster != -1) */
            let mut adv: ::core::ffi::c_int = get_glyph_cluster_advance(
                piAdvance,
                psva,
                pwLogClust,
                cGlyphs,
                cChars,
                *pwLogClust.offset(iCluster as isize) as ::core::ffi::c_int,
                1,
            );
            if scriptInformation[(*psa).eScript() as usize]
                .props
                .fNeedsCaretInfo()
                != 0
            {
                clust_size -= 1;
                if clust_size == 0 {
                    iPosX += adv as ::core::ffi::c_float;
                }
            } else {
                iPosX += adv as ::core::ffi::c_float / clust_size as ::core::ffi::c_float;
            }
        }
        item += 1;
    }

    if iMaxPos > 0 {
        iPosX = iMaxPos as ::core::ffi::c_float - iPosX;
        if iPosX < 0 as ::core::ffi::c_float {
            iPosX = 0 as ::core::ffi::c_float;
        }
    }

    *piX = iPosX as ::core::ffi::c_int;

    return S_OK;
}

unsafe extern "C" fn get_cluster_data(
    pwLogClust: *const WORD,
    cChars: ::core::ffi::c_int,
    cluster_index: ::core::ffi::c_int,
    cluster_size: *mut ::core::ffi::c_int,
    start_index: *mut ::core::ffi::c_int,
) -> BOOL {
    let mut size: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int;

    i = 0;
    while i < cChars {
        if *pwLogClust.offset(i as isize) as ::core::ffi::c_int == cluster_index {
            if size == 0 && !start_index.is_null() {
                *start_index = i;
                if cluster_size.is_null() {
                    return (TRUE) as BOOL;
                }
            }
            size += 1;
        } else if size != 0 {
            break;
        }
        i += 1;
    }
    if !cluster_size.is_null() {
        *cluster_size = size;
    }

    return (size > 0) as ::core::ffi::c_int;
}

unsafe extern "C" fn get_cluster_advance(
    piAdvance: *const ::core::ffi::c_int,
    psva: *const SCRIPT_VISATTR,
    pwLogClust: *const WORD,
    cGlyphs: ::core::ffi::c_int,
    cChars: ::core::ffi::c_int,
    cluster: ::core::ffi::c_int,
    direction: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut glyph_start: ::core::ffi::c_int = 0;
    let mut glyph_end: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut advance: ::core::ffi::c_int = 0;

    if direction > 0 {
        i = 0;
    } else {
        i = cChars - 1;
    }

    glyph_start = -1;
    glyph_end = -1;
    while i < cChars
        && i >= 0
        && (glyph_start < 0 || glyph_end < 0)
    {
        if !(glyph_start < 0
            && *pwLogClust.offset(i as isize) as ::core::ffi::c_int != cluster)
        {
            if *pwLogClust.offset(i as isize) as ::core::ffi::c_int == cluster
                && glyph_start < 0
            {
                glyph_start = *pwLogClust.offset(i as isize) as ::core::ffi::c_int;
            }
            if glyph_start >= 0
                && glyph_end < 0
                && *pwLogClust.offset(i as isize) as ::core::ffi::c_int != cluster
            {
                glyph_end = *pwLogClust.offset(i as isize) as ::core::ffi::c_int;
            }
        }
        i += direction;
    }

    if glyph_end < 0 {
        if direction > 0 {
            glyph_end = cGlyphs;
        } else {
            /* Don't fully understand multi-glyph reversed clusters yet,
             * do they occur for real or just in our test? */
            WINE_FIXME!("multi-glyph reversed clusters found\n");
            glyph_end = glyph_start + 1;
        }
    }

    /* Check for fClusterStart, finding this generally would mean a malformed set of data */
    i = glyph_start + 1;
    while i < glyph_end {
        if (*psva.offset(i as isize)).fClusterStart() != 0 {
            glyph_end = i;
            break;
        } else {
            i += 1;
        }
    }

    advance = 0;
    i = glyph_start;
    while i < glyph_end {
        advance += *piAdvance.offset(i as isize);
        i += 1;
    }

    return advance;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptXtoCP(
    mut iX: ::core::ffi::c_int,
    mut cChars: ::core::ffi::c_int,
    mut cGlyphs: ::core::ffi::c_int,
    mut pwLogClust: *const WORD,
    mut psva: *const SCRIPT_VISATTR,
    mut piAdvance: *const ::core::ffi::c_int,
    mut psa: *const SCRIPT_ANALYSIS,
    mut piCP: *mut ::core::ffi::c_int,
    mut piTrailing: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut direction: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut iPosX: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut glyph_index: ::core::ffi::c_int = 0;
    let mut cluster_index: ::core::ffi::c_int = 0;
    let mut cluster_size: ::core::ffi::c_int = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        ros_dbg_log(
            __WINE_DBCL_TRACE,
            __wine_dbch___default,
            b"dll/win32/usp10/usp10.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
            2876 as ::core::ffi::c_int,
            b"(%d,%d,%d,%p,%p,%p,%p,%p,%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            iX,
            cChars,
            cGlyphs,
            pwLogClust,
            psva,
            piAdvance,
            psa,
            piCP,
            piTrailing,
        );
    }
    if (*psa).fRTL() as ::core::ffi::c_int != 0 && (*psa).fLogicalOrder() == 0 {
        direction = -(1 as ::core::ffi::c_int);
    }

    /* Handle an iX < 0 */
    if iX < 0 as ::core::ffi::c_int {
        if direction < 0 as ::core::ffi::c_int {
            *piCP = cChars;
            *piTrailing = 0 as ::core::ffi::c_int;
        } else {
            *piCP = -(1 as ::core::ffi::c_int);
            *piTrailing = 1 as ::core::ffi::c_int;
        }
        return S_OK as HRESULT;
    }

    /* Looking for non-reversed clusters in a reversed string */
    if direction < 0 as ::core::ffi::c_int {
        let mut max_clust: ::core::ffi::c_int =
            *pwLogClust.offset(0 as isize) as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < cChars {
            if *pwLogClust.offset(i as isize) as ::core::ffi::c_int > max_clust {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    ros_dbg_log(
                        __WINE_DBCL_FIXME,
                        __wine_dbch___default,
                        b"dll/win32/usp10/usp10.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
                        2904 as ::core::ffi::c_int,
                        b"We do not handle non reversed clusters properly\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                break;
            } else {
                i += 1;
            }
        }
    }

    /* find the glyph_index based in iX */
    if direction > 0 as ::core::ffi::c_int {
        glyph_index = -(1 as ::core::ffi::c_int);
        iPosX = iX;
        while iPosX >= 0 as ::core::ffi::c_int && glyph_index < cGlyphs {
            iPosX -= *piAdvance.offset((glyph_index + 1 as ::core::ffi::c_int) as isize);
            glyph_index += 1;
        }
    } else {
        glyph_index = -(1 as ::core::ffi::c_int);
        iPosX = iX;
        while iPosX > 0 as ::core::ffi::c_int && glyph_index < cGlyphs {
            iPosX -= *piAdvance.offset((glyph_index + 1 as ::core::ffi::c_int) as isize);
            glyph_index += 1;
        }
    }
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        ros_dbg_log(
            __WINE_DBCL_TRACE,
            __wine_dbch___default,
            b"dll/win32/usp10/usp10.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
            2921 as ::core::ffi::c_int,
            b"iPosX %i ->  glyph_index %i (%i)\n\0" as *const u8 as *const ::core::ffi::c_char,
            iPosX,
            glyph_index,
            cGlyphs,
        );
    }

    *piTrailing = 0 as ::core::ffi::c_int;
    if glyph_index >= 0 as ::core::ffi::c_int && glyph_index < cGlyphs {
        /* find the cluster */
        if direction > 0 as ::core::ffi::c_int {
            i = 0 as ::core::ffi::c_int;
            cluster_index = *pwLogClust.offset(0 as isize) as ::core::ffi::c_int;
            while i < cChars && *pwLogClust.offset(i as isize) as ::core::ffi::c_int <= glyph_index {
                let fresh74 = i;
                i = i + 1;
                cluster_index = *pwLogClust.offset(fresh74 as isize) as ::core::ffi::c_int;
            }
        } else {
            i = 0 as ::core::ffi::c_int;
            cluster_index = *pwLogClust.offset(0 as isize) as ::core::ffi::c_int;
            while i < cChars && *pwLogClust.offset(i as isize) as ::core::ffi::c_int >= glyph_index {
                let fresh75 = i;
                i = i + 1;
                cluster_index = *pwLogClust.offset(fresh75 as isize) as ::core::ffi::c_int;
            }
        }
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            ros_dbg_log(
                __WINE_DBCL_TRACE,
                __wine_dbch___default,
                b"dll/win32/usp10/usp10.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
                2934 as ::core::ffi::c_int,
                b"cluster_index %i\n\0" as *const u8 as *const ::core::ffi::c_char,
                cluster_index,
            );
        }
        if direction < 0 as ::core::ffi::c_int
            && iPosX >= 0 as ::core::ffi::c_int
            && glyph_index != cluster_index
        {
            /* We are off the end of the string */
            *piCP = -(1 as ::core::ffi::c_int);
            *piTrailing = 1 as ::core::ffi::c_int;
            return S_OK as HRESULT;
        }

        get_cluster_data(
            pwLogClust,
            cChars,
            cluster_index,
            core::ptr::addr_of_mut!(cluster_size),
            core::ptr::addr_of_mut!(i),
        );

        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            ros_dbg_log(
                __WINE_DBCL_TRACE,
                __wine_dbch___default,
                b"dll/win32/usp10/usp10.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
                2946 as ::core::ffi::c_int,
                b"first char index %i\n\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );
        }

        if scriptInformation[(*psa).eScript() as usize]
            .props
            .fNeedsCaretInfo()
            != 0
        {
            /* Check trailing */
            if glyph_index != cluster_index
                || (direction > 0 as ::core::ffi::c_int
                    && abs(iPosX)
                        <= *piAdvance.offset(glyph_index as isize) / 2 as ::core::ffi::c_int)
                || (direction < 0 as ::core::ffi::c_int
                    && abs(iPosX)
                        >= *piAdvance.offset(glyph_index as isize) / 2 as ::core::ffi::c_int)
            {
                *piTrailing = cluster_size;
            }
        } else {
            if cluster_size > 1 as ::core::ffi::c_int {
                /* Be part way through the glyph cluster based on size and position */
                let mut cluster_advance: ::core::ffi::c_int = get_cluster_advance(
                    piAdvance,
                    psva,
                    pwLogClust,
                    cGlyphs,
                    cChars,
                    cluster_index,
                    direction,
                );
                let mut cluster_part_width: ::core::ffi::c_double =
                    (cluster_advance as ::core::ffi::c_float / cluster_size as ::core::ffi::c_float)
                        as ::core::ffi::c_double;
                let mut adv: ::core::ffi::c_double = 0.;
                let mut part_index: ::core::ffi::c_int = 0;

                /* back up to the beginning of the cluster */
                adv = iPosX as ::core::ffi::c_double;
                part_index = cluster_index;
                while part_index <= glyph_index {
                    adv += *piAdvance.offset(part_index as isize) as ::core::ffi::c_double;
                    part_index += 1;
                }
                if adv > iX as ::core::ffi::c_double {
                    adv = iX as ::core::ffi::c_double;
                }

                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                    != 0
                {
                    ros_dbg_log(
                        __WINE_DBCL_TRACE,
                        __wine_dbch___default,
                        b"dll/win32/usp10/usp10.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
                        2970 as ::core::ffi::c_int,
                        b"Multi-char cluster, no snap\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                    != 0
                {
                    ros_dbg_log(
                        __WINE_DBCL_TRACE,
                        __wine_dbch___default,
                        b"dll/win32/usp10/usp10.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
                        2971 as ::core::ffi::c_int,
                        b"cluster size %i, pre-cluster iPosX %f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        cluster_size,
                        adv,
                    );
                }
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                    != 0
                {
                    ros_dbg_log(
                        __WINE_DBCL_TRACE,
                        __wine_dbch___default,
                        b"dll/win32/usp10/usp10.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
                        2972 as ::core::ffi::c_int,
                        b"advance %i divides into %f per char\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        cluster_advance,
                        cluster_part_width,
                    );
                }

                if direction > 0 as ::core::ffi::c_int {
                    part_index = 0 as ::core::ffi::c_int;
                    while adv >= 0 as ::core::ffi::c_double {
                        adv -= cluster_part_width;
                        part_index += 1;
                    }
                    if part_index != 0 {
                        part_index -= 1;
                    }
                } else {
                    part_index = 0 as ::core::ffi::c_int;
                    while adv > 0 as ::core::ffi::c_double {
                        adv -= cluster_part_width;
                        part_index += 1;
                    }
                    if part_index > cluster_size {
                        adv += cluster_part_width;
                        part_index = cluster_size;
                    }
                }

                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                    != 0
                {
                    ros_dbg_log(
                        __WINE_DBCL_TRACE,
                        __wine_dbch___default,
                        b"dll/win32/usp10/usp10.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
                        2990 as ::core::ffi::c_int,
                        b"base_char %i part_index %i, leftover advance %f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        i,
                        part_index,
                        adv,
                    );
                }

                if direction > 0 as ::core::ffi::c_int {
                    i += part_index;
                } else {
                    i += cluster_size - part_index;
                }

                /* Check trailing */
                if (direction > 0 as ::core::ffi::c_int
                    && fabs(adv) <= (cluster_part_width / 2.0f64))
                    || (direction < 0 as ::core::ffi::c_int
                        && adv != 0.
                        && fabs(adv) >= (cluster_part_width / 2.0f64))
                {
                    *piTrailing = 1 as ::core::ffi::c_int;
                }
            } else {
                /* Check trailing */
                if (direction > 0 as ::core::ffi::c_int
                    && abs(iPosX)
                        <= *piAdvance.offset(glyph_index as isize) / 2 as ::core::ffi::c_int)
                    || (direction < 0 as ::core::ffi::c_int
                        && abs(iPosX)
                            >= *piAdvance.offset(glyph_index as isize) / 2 as ::core::ffi::c_int)
                {
                    *piTrailing = 1 as ::core::ffi::c_int;
                }
            }
        }
    } else {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            ros_dbg_log(
                __WINE_DBCL_TRACE,
                __wine_dbch___default,
                b"dll/win32/usp10/usp10.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
                3013 as ::core::ffi::c_int,
                b"Point falls outside of string\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        /* point falls outside of the string */
        if glyph_index < 0 as ::core::ffi::c_int {
            i = cChars - 1 as ::core::ffi::c_int;
        } else {
            /* (glyph_index >= cGlyphs) */
            i = cChars;
        }

        /* If not snapping in the reverse direction (such as Hebrew) Then 0
           point flow to the next character */
        if direction < 0 as ::core::ffi::c_int {
            if scriptInformation[(*psa).eScript() as usize]
                .props
                .fNeedsCaretInfo()
                == 0
                && abs(iPosX) == *piAdvance.offset(glyph_index as isize)
            {
                i += 1;
            } else {
                *piTrailing = 1 as ::core::ffi::c_int;
            }
        }
    }

    *piCP = i;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        ros_dbg_log(
            __WINE_DBCL_TRACE,
            __wine_dbch___default,
            b"dll/win32/usp10/usp10.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
            3032 as ::core::ffi::c_int,
            b"*piCP=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            *piCP,
        );
    }
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        ros_dbg_log(
            __WINE_DBCL_TRACE,
            __wine_dbch___default,
            b"dll/win32/usp10/usp10.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"ScriptXtoCP\0" as *const u8 as *const ::core::ffi::c_char,
            3033 as ::core::ffi::c_int,
            b"*piTrailing=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            *piTrailing,
        );
    }
    return S_OK as HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptBreak(
    chars: *const WCHAR,
    count: i32,
    sa: *const SCRIPT_ANALYSIS,
    la: *mut SCRIPT_LOGATTR,
) -> HRESULT {
    if count < 0 || la.is_null() {
        return E_INVALIDARG;
    }
    if count == 0 {
        return E_FAIL;
    }

    BREAK_line(chars, count, sa, la);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptIsComplex(chars: *const WCHAR, len: core::ffi::c_int, flag: DWORD) -> HRESULT {
    let mut script: usp10_script = Script_Undefined;
    let mut i: core::ffi::c_uint = 0;
    let mut consumed: core::ffi::c_uint = 0;
    TRACE!("(%s,%d,0x%lx)\n", debugstr_wn(chars, len), len, flag);
    if chars.is_null() || len < 0 {
        return E_INVALIDARG;
    }
    i = 0;
    while i < len as core::ffi::c_uint {
        if flag & SIC_ASCIIDIGIT as DWORD != 0
            && *chars.offset(i as isize) as core::ffi::c_int >= 0x30
            && *chars.offset(i as isize) as core::ffi::c_int <= 0x39
        {
            return S_OK;
        }
        script = get_char_script(chars, i, len as core::ffi::c_uint, &mut consumed);
        if scriptInformation[script as usize].props.fComplex() as core::ffi::c_int != 0
            && flag & SIC_COMPLEX as DWORD != 0
            || scriptInformation[script as usize].props.fComplex() == 0
                && flag & SIC_NEUTRAL as DWORD != 0
        {
            return S_OK;
        }
        i = i.wrapping_add(consumed);
    }
    return S_FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptShapeOpenType(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    psa: *mut SCRIPT_ANALYSIS,
    tagScript: OPENTYPE_TAG,
    tagLangSys: OPENTYPE_TAG,
    rcRangeChars: *mut ::core::ffi::c_int,
    rpRangeProperties: *mut *mut TEXTRANGE_PROPERTIES,
    cRanges: ::core::ffi::c_int,
    pwcChars: *const WCHAR,
    cChars: ::core::ffi::c_int,
    cMaxGlyphs: ::core::ffi::c_int,
    pwLogClust: *mut WORD,
    pCharProps: *mut SCRIPT_CHARPROP,
    pwOutGlyphs: *mut WORD,
    pOutGlyphProps: *mut SCRIPT_GLYPHPROP,
    pcGlyphs: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut g: ::core::ffi::c_uint = 0;
    let mut rtl: BOOL = 0;
    let mut cluster: ::core::ffi::c_int = 0;
    static mut once: ::core::ffi::c_int = 0;

    if !psa.is_null() {
        TRACE!(
            "psa values: %d, %d, %d, %d, %d, %d, %d\n",
            (*psa).eScript() as ::core::ffi::c_int,
            (*psa).fRTL() as ::core::ffi::c_int,
            (*psa).fLayoutRTL() as ::core::ffi::c_int,
            (*psa).fLinkBefore() as ::core::ffi::c_int,
            (*psa).fLinkAfter() as ::core::ffi::c_int,
            (*psa).fLogicalOrder() as ::core::ffi::c_int,
            (*psa).fNoGlyphIndex() as ::core::ffi::c_int
        );
    }
    if pOutGlyphProps.is_null() || pcGlyphs.is_null() || pCharProps.is_null() {
        return E_INVALIDARG;
    }
    if cChars > cMaxGlyphs {
        return E_OUTOFMEMORY;
    }
    if cRanges != 0 {
        let fresh61 = once;
        once = once + 1;
        if fresh61 == 0 {
            FIXME!("Ranges not supported yet\n");
        }
    }
    rtl = (!psa.is_null()
        && (*psa).fLogicalOrder() == 0
        && (*psa).fRTL() as ::core::ffi::c_int != 0) as ::core::ffi::c_int as BOOL;
    *pcGlyphs = cChars;
    hr = init_script_cache(hdc, psc);
    if hr != S_OK {
        return hr;
    }
    if pwLogClust.is_null() {
        return E_FAIL;
    }
    (*(*psc as *mut ScriptCache)).userScript = tagScript;
    (*(*psc as *mut ScriptCache)).userLang = tagLangSys;
    i = 0;
    while i < cChars {
        let mut idx: ::core::ffi::c_int = i;
        if rtl != 0 {
            idx = cChars - 1 - i;
        }
        (*pOutGlyphProps.offset(i as isize)).sva.set_uJustification(
            (if *pwcChars.offset(idx as isize) as ::core::ffi::c_int == ' ' as i32 {
                SCRIPT_JUSTIFY_BLANK
            } else {
                SCRIPT_JUSTIFY_CHARACTER
            }) as WORD,
        );
        (*pOutGlyphProps.offset(i as isize)).sva.set_fClusterStart(1 as WORD);
        (*pOutGlyphProps.offset(i as isize)).sva.set_fDiacritic(0 as WORD);
        (*pOutGlyphProps.offset(i as isize)).sva.set_fZeroWidth(0 as WORD);
        (*pOutGlyphProps.offset(i as isize)).sva.set_fReserved(0 as WORD);
        (*pOutGlyphProps.offset(i as isize)).sva.set_fShapeReserved(0 as WORD);
        (*pCharProps.offset(i as isize)).set_fCanGlyphAlone(0 as WORD);
        *pwLogClust.offset(i as isize) = idx as WORD;
        i += 1;
    }
    if !psa.is_null() && (*psa).fNoGlyphIndex() == 0 && (*(*psc as *mut ScriptCache)).sfnt != 0 {
        let mut rChars: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        hr = SHAPE_CheckFontForRequiredFeatures(hdc, *psc as *mut ScriptCache, psa);
        if hr != S_OK {
            return hr;
        }
        rChars = calloc((cChars as usize) as _, (::core::mem::size_of::<WCHAR>() as usize) as _) as *mut WCHAR;
        if rChars.is_null() {
            return E_OUTOFMEMORY;
        }
        i = 0;
        g = 0;
        cluster = 0;
        while i < cChars {
            let mut idx_0: ::core::ffi::c_int = i;
            let mut chInput: DWORD = 0;
            if rtl != 0 {
                idx_0 = cChars - 1 - i;
            }
            if cluster == 0 {
                chInput = decode_surrogate_pair(
                    pwcChars,
                    idx_0 as ::core::ffi::c_uint,
                    cChars as ::core::ffi::c_uint,
                );
                if chInput == 0 {
                    if (*psa).fRTL() != 0 {
                        chInput = mirror_char(*pwcChars.offset(idx_0 as isize)) as DWORD;
                    } else {
                        chInput = *pwcChars.offset(idx_0 as isize) as DWORD;
                    }
                    *rChars.offset(i as isize) = chInput as WCHAR;
                } else {
                    *rChars.offset(i as isize) = *pwcChars.offset(idx_0 as isize);
                    *rChars.offset((i + 1) as isize) = *pwcChars.offset(
                        (if rtl != 0 {
                            idx_0 - 1
                        } else {
                            idx_0 + 1
                        }) as isize,
                    );
                    cluster = 1;
                }
                *pwOutGlyphs.offset(g as isize) = get_cache_glyph(psc, chInput);
                if *pwOutGlyphs.offset(g as isize) == 0 {
                    let mut glyph: WORD = 0;
                    if hdc.is_null() {
                        free(rChars as *mut ::core::ffi::c_void);
                        return E_PENDING;
                    }
                    if OpenType_CMAP_GetGlyphIndex(
                        hdc,
                        *psc as *mut ScriptCache,
                        chInput,
                        &raw mut glyph,
                        0 as DWORD,
                    ) == GDI_ERROR as DWORD
                    {
                        free(rChars as *mut ::core::ffi::c_void);
                        return S_FALSE;
                    }
                    *pwOutGlyphs.offset(g as isize) = set_cache_glyph(psc, chInput as WCHAR, glyph);
                }
                g = g.wrapping_add(1);
            } else {
                let mut k: ::core::ffi::c_int = 0;
                cluster -= 1;
                *pwLogClust.offset(idx_0 as isize) = (if rtl != 0 {
                    *pwLogClust.offset((idx_0 + 1) as isize) as ::core::ffi::c_int
                } else {
                    *pwLogClust.offset((idx_0 - 1) as isize) as ::core::ffi::c_int
                }) as WORD;
                k = if rtl != 0 {
                    idx_0 - 1
                } else {
                    idx_0 + 1
                };
                while k >= 0 && k < cChars {
                    *pwLogClust.offset(k as isize) = (*pwLogClust.offset(k as isize)).wrapping_sub(1);
                    if rtl != 0 {
                        k -= 1;
                    } else {
                        k += 1;
                    };
                }
            }
            i += 1;
        }
        *pcGlyphs = g as ::core::ffi::c_int;

        hr = SHAPE_ContextualShaping(
            hdc,
            *psc as *mut ScriptCache,
            psa,
            rChars,
            cChars as INT,
            pwOutGlyphs,
            pcGlyphs as *mut INT,
            cMaxGlyphs as INT,
            pwLogClust,
        );
        if hr < 0 {
            free(rChars as *mut ::core::ffi::c_void);
            return hr;
        }
        SHAPE_ApplyDefaultOpentypeFeatures(
            hdc,
            *psc as *mut ScriptCache,
            psa,
            pwOutGlyphs,
            pcGlyphs as *mut INT,
            cMaxGlyphs as INT,
            cChars as INT,
            pwLogClust,
        );
        SHAPE_CharGlyphProp(
            hdc,
            *psc as *mut ScriptCache,
            psa,
            pwcChars,
            cChars as INT,
            pwOutGlyphs,
            *pcGlyphs,
            pwLogClust,
            pCharProps,
            pOutGlyphProps,
        );

        i = 0;
        while i < cChars {
            if *pwcChars.offset(i as isize) as ::core::ffi::c_int == 0x0009
                || *pwcChars.offset(i as isize) as ::core::ffi::c_int == ZWSP
                || *pwcChars.offset(i as isize) as ::core::ffi::c_int == ZWNJ
                || *pwcChars.offset(i as isize) as ::core::ffi::c_int == ZWJ
            {
                *pwOutGlyphs.offset(*pwLogClust.offset(i as isize) as isize) =
                    (*(*psc as *mut ScriptCache)).sfp.wgBlank;
                (*pOutGlyphProps.offset(*pwLogClust.offset(i as isize) as isize))
                    .sva
                    .set_fZeroWidth(1 as WORD);
            }
            i += 1;
        }
        free(rChars as *mut ::core::ffi::c_void);
    } else {
        if !psa.is_null() {
            TRACE!("no glyph translation\n");
        }
        i = 0;
        while i < cChars {
            let mut idx_1: ::core::ffi::c_int = i;
            if rtl != 0 {
                idx_1 = cChars - 1 - i;
            }
            *pwOutGlyphs.offset(i as isize) = *pwcChars.offset(idx_1 as isize) as WORD;
            if !psa.is_null() {
                if (*psa).fNoGlyphIndex() != 0 {
                    if *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int == ZWSP
                        || *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int == ZWNJ
                        || *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int == ZWJ
                    {
                        *pwOutGlyphs.offset(i as isize) = 0x20 as WORD;
                        (*pOutGlyphProps.offset(i as isize))
                            .sva
                            .set_fZeroWidth(1 as WORD);
                    }
                } else if (*psa).eScript() as ::core::ffi::c_int
                    == Script_Control as ::core::ffi::c_int
                    || *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int == ZWSP
                    || *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int == ZWNJ
                    || *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int == ZWJ
                {
                    if *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int == 0x0009
                        || *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int == 0x000A
                        || *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int == 0x000D
                        || *pwcChars.offset(idx_1 as isize) as ::core::ffi::c_int >= 0x001C
                    {
                        *pwOutGlyphs.offset(i as isize) = (*(*psc as *mut ScriptCache)).sfp.wgBlank;
                        (*pOutGlyphProps.offset(i as isize))
                            .sva
                            .set_fZeroWidth(1 as WORD);
                    }
                }
            }
            i += 1;
        }
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptShape(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    pwcChars: *const WCHAR,
    cChars: ::core::ffi::c_int,
    cMaxGlyphs: ::core::ffi::c_int,
    psa: *mut SCRIPT_ANALYSIS,
    pwOutGlyphs: *mut WORD,
    pwLogClust: *mut WORD,
    psva: *mut SCRIPT_VISATTR,
    pcGlyphs: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut charProps: *mut SCRIPT_CHARPROP = core::ptr::null_mut();
    let mut glyphProps: *mut SCRIPT_GLYPHPROP = core::ptr::null_mut();

    if psva.is_null() || pcGlyphs.is_null() {
        return E_INVALIDARG;
    }
    if cChars > cMaxGlyphs {
        return E_OUTOFMEMORY;
    }

    charProps = calloc(
        (cChars as usize) as _,
        (core::mem::size_of::<SCRIPT_CHARPROP>() as usize) as _,
    ) as *mut SCRIPT_CHARPROP;
    if charProps.is_null() {
        return E_OUTOFMEMORY;
    }

    glyphProps = calloc(
        (cMaxGlyphs as usize) as _,
        (core::mem::size_of::<SCRIPT_GLYPHPROP>() as usize) as _,
    ) as *mut SCRIPT_GLYPHPROP;
    if glyphProps.is_null() {
        free(charProps as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    hr = ScriptShapeOpenType(
        hdc,
        psc,
        psa,
        scriptInformation[(*psa).eScript() as usize].scriptTag,
        0 as OPENTYPE_TAG,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0 as ::core::ffi::c_int,
        pwcChars,
        cChars,
        cMaxGlyphs,
        pwLogClust,
        charProps,
        pwOutGlyphs,
        glyphProps,
        pcGlyphs,
    );

    if hr >= 0 {
        i = 0;
        while i < *pcGlyphs {
            *psva.offset(i as isize) = (*glyphProps.offset(i as isize)).sva;
            i += 1;
        }
    }

    free(charProps as *mut ::core::ffi::c_void);
    free(glyphProps as *mut ::core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptPlaceOpenType(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    psa: *mut SCRIPT_ANALYSIS,
    tagScript: OPENTYPE_TAG,
    tagLangSys: OPENTYPE_TAG,
    rcRangeChars: *mut ::core::ffi::c_int,
    rpRangeProperties: *mut *mut TEXTRANGE_PROPERTIES,
    cRanges: ::core::ffi::c_int,
    pwcChars: *const WCHAR,
    pwLogClust: *mut WORD,
    pCharProps: *mut SCRIPT_CHARPROP,
    cChars: ::core::ffi::c_int,
    pwGlyphs: *const WORD,
    pGlyphProps: *const SCRIPT_GLYPHPROP,
    cGlyphs: ::core::ffi::c_int,
    piAdvance: *mut ::core::ffi::c_int,
    pGoffset: *mut GOFFSET,
    pABC: *mut ABC,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut i: ::core::ffi::c_int;
    static mut once: ::core::ffi::c_int = 0;

    if pGlyphProps.is_null() {
        return E_INVALIDARG;
    }
    hr = init_script_cache(hdc, psc);
    if hr != S_OK {
        return hr;
    }
    if pGoffset.is_null() {
        return E_FAIL;
    }

    if cRanges != 0 {
        let fresh59 = once;
        once = once + 1;
        if fresh59 == 0 {
            FIXME!("Ranges not supported yet\n");
        }
    }

    (*(*psc as *mut ScriptCache)).userScript = tagScript;
    (*(*psc as *mut ScriptCache)).userLang = tagLangSys;

    if !pABC.is_null() {
        memset(
            pABC as *mut ::core::ffi::c_void,
            0,
            core::mem::size_of::<ABC>(),
        );
    }
    i = 0;
    while i < cGlyphs {
        let mut glyph: WORD = 0;
        let mut abc: ABC = ABC {
            abcA: 0,
            abcB: 0,
            abcC: 0,
        };

        (*pGoffset.offset(i as isize)).dv = 0;
        (*pGoffset.offset(i as isize)).du = (*pGoffset.offset(i as isize)).dv;

        if (*pGlyphProps.offset(i as isize)).sva.fZeroWidth() != 0 {
            abc.abcC = 0 as ::core::ffi::c_int;
            abc.abcB = abc.abcC as UINT;
            abc.abcA = abc.abcB as ::core::ffi::c_int;
            if !piAdvance.is_null() {
                *piAdvance.offset(i as isize) = 0 as ::core::ffi::c_int;
            }
            i += 1;
            continue;
        }

        if (*psa).fNoGlyphIndex() != 0 {
            hr = ScriptGetCMap(
                hdc,
                psc,
                pwGlyphs.offset(i as isize) as *const WCHAR,
                1,
                0,
                core::ptr::addr_of_mut!(glyph),
            );
            if hr < 0 {
                return hr;
            }
        } else {
            hr = S_OK;
            glyph = *pwGlyphs.offset(i as isize);
        }

        if hr == S_FALSE {
            if hdc.is_null() {
                return E_PENDING;
            }
            if (get_cache_pitch_family(psc) as ::core::ffi::c_int & (TMPF_TRUETYPE as i32)) != 0 {
                if GetCharABCWidthsW(
                    hdc,
                    *pwGlyphs.offset(i as isize) as UINT,
                    *pwGlyphs.offset(i as isize) as UINT,
                    core::ptr::addr_of_mut!(abc),
                ) == 0
                {
                    return S_FALSE;
                }
            } else {
                let mut width: INT = 0;
                if GetCharWidth32W(
                    hdc,
                    *pwGlyphs.offset(i as isize) as UINT,
                    *pwGlyphs.offset(i as isize) as UINT,
                    core::ptr::addr_of_mut!(width),
                ) == 0
                {
                    return S_FALSE;
                }
                abc.abcB = width as UINT;
                abc.abcC = 0 as ::core::ffi::c_int;
                abc.abcA = abc.abcC;
            }
        } else if get_cache_glyph_widths(psc, glyph, core::ptr::addr_of_mut!(abc)) == 0 {
            if hdc.is_null() {
                return E_PENDING;
            }
            if (get_cache_pitch_family(psc) as ::core::ffi::c_int & (TMPF_TRUETYPE as i32)) != 0 {
                if GetCharABCWidthsI(
                    hdc,
                    glyph as UINT,
                    1 as UINT,
                    core::ptr::null_mut::<WORD>(),
                    core::ptr::addr_of_mut!(abc),
                ) == 0
                {
                    return S_FALSE;
                }
            } else {
                let mut width_0: INT = 0;
                if GetCharWidthI(
                    hdc,
                    glyph as UINT,
                    1 as UINT,
                    core::ptr::null_mut::<WORD>(),
                    core::ptr::addr_of_mut!(width_0),
                ) == 0
                {
                    return S_FALSE;
                }
                abc.abcB = width_0 as UINT;
                abc.abcC = 0 as ::core::ffi::c_int;
                abc.abcA = abc.abcC;
            }
            set_cache_glyph_widths(psc, glyph, core::ptr::addr_of_mut!(abc));
        }
        if !pABC.is_null() {
            (*pABC).abcA += abc.abcA;
            (*pABC).abcB = (*pABC).abcB.wrapping_add(abc.abcB);
            (*pABC).abcC += abc.abcC;
        }
        if !piAdvance.is_null() {
            *piAdvance.offset(i as isize) = (abc.abcA as UINT)
                .wrapping_add(abc.abcB)
                .wrapping_add(abc.abcC as UINT)
                as ::core::ffi::c_int;
        }
        i += 1;
    }

    SHAPE_ApplyOpenTypePositions(
        hdc,
        *psc as *mut ScriptCache,
        psa,
        pwGlyphs,
        cGlyphs as INT,
        piAdvance,
        pGoffset,
    );

    if !pABC.is_null() {
        TRACE!(
            "Total for run: abcA=%d, abcB=%d, abcC=%d\n",
            (*pABC).abcA,
            (*pABC).abcB,
            (*pABC).abcC
        );
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptPlace(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    pwGlyphs: *const WORD,
    cGlyphs: ::core::ffi::c_int,
    psva: *const SCRIPT_VISATTR,
    psa: *mut SCRIPT_ANALYSIS,
    piAdvance: *mut ::core::ffi::c_int,
    pGoffset: *mut GOFFSET,
    pABC: *mut ABC,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut glyphProps: *mut SCRIPT_GLYPHPROP = core::ptr::null_mut();
    let mut i: ::core::ffi::c_int;

    if psva.is_null() {
        return E_INVALIDARG;
    }
    if pGoffset.is_null() {
        return E_FAIL;
    }

    glyphProps = calloc(
        (cGlyphs as usize) as _,
        (core::mem::size_of::<SCRIPT_GLYPHPROP>()) as _,
    ) as *mut SCRIPT_GLYPHPROP;
    if glyphProps.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0 as ::core::ffi::c_int;
    while i < cGlyphs {
        (*glyphProps.offset(i as isize)).sva = *psva.offset(i as isize);
        i += 1;
    }

    hr = ScriptPlaceOpenType(
        hdc,
        psc,
        psa,
        scriptInformation[(*psa).eScript() as usize].scriptTag,
        0 as OPENTYPE_TAG,
        core::ptr::null_mut::<::core::ffi::c_int>(),
        core::ptr::null_mut::<*mut TEXTRANGE_PROPERTIES>(),
        0 as ::core::ffi::c_int,
        core::ptr::null::<WCHAR>(),
        core::ptr::null_mut::<WORD>(),
        core::ptr::null_mut::<SCRIPT_CHARPROP>(),
        0 as ::core::ffi::c_int,
        pwGlyphs,
        glyphProps,
        cGlyphs,
        piAdvance,
        pGoffset,
        pABC,
    );

    free(glyphProps as *mut ::core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptGetCMap(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    pwcInChars: *const WCHAR,
    cChars: ::core::ffi::c_int,
    dwFlags: DWORD,
    pwOutGlyphs: *mut WORD,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut i: ::core::ffi::c_int;

    hr = init_script_cache(hdc, psc);
    if hr != S_OK {
        return hr;
    }

    hr = S_OK;

    i = 0;
    while i < cChars {
        let mut inChar: WCHAR;
        if dwFlags == SGCM_RTL {
            inChar = mirror_char(*pwcInChars.offset(i as isize));
        } else {
            inChar = *pwcInChars.offset(i as isize);
        }
        *pwOutGlyphs.offset(i as isize) = get_cache_glyph(psc, inChar as DWORD);
        if *pwOutGlyphs.offset(i as isize) == 0 {
            let mut glyph: WORD = 0;
            if hdc.is_null() {
                return E_PENDING;
            }
            if NtGdiGetGlyphIndicesW!(
                hdc,
                core::ptr::addr_of_mut!(inChar) as LPCWSTR,
                1,
                core::ptr::addr_of_mut!(glyph),
                GGI_MARK_NONEXISTING_GLYPHS,
            ) == GDI_ERROR
            {
                return S_FALSE;
            }
            if glyph as ::core::ffi::c_int == 0xffff {
                hr = S_FALSE;
                glyph = 0x0;
            }
            *pwOutGlyphs.offset(i as isize) = set_cache_glyph(psc, inChar, glyph);
        }
        i += 1;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptTextOut(
    hdc: HDC,
    mut psc: *mut SCRIPT_CACHE,
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut fuOptions: UINT,
    mut lprc: *const RECT,
    mut psa: *const SCRIPT_ANALYSIS,
    mut pwcReserved: *const WCHAR,
    mut iReserved: ::core::ffi::c_int,
    mut pwGlyphs: *const WORD,
    mut cGlyphs: ::core::ffi::c_int,
    mut piAdvance: *const ::core::ffi::c_int,
    mut piJustify: *const ::core::ffi::c_int,
    mut pGoffset: *const GOFFSET,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut i: INT = 0;
    let mut dir: INT = 1;
    let mut lpDx: *mut INT = ::core::ptr::null_mut::<INT>();
    let mut reordered_glyphs: *mut WORD = pwGlyphs as *mut WORD;
    WINE_TRACE!("(%p, %p, %d, %d, %08x, %s, %p, %p, %d, %p, %d, %p, %p, %p)\n", hdc, psc, x, y, fuOptions, wine_dbgstr_rect(lprc), psa, pwcReserved, iReserved, pwGlyphs, cGlyphs, piAdvance, piJustify, pGoffset);
    if hdc.is_null() || psc.is_null() {
        return E_INVALIDARG;
    }
    if piAdvance.is_null() || psa.is_null() || pwGlyphs.is_null() {
        return E_INVALIDARG;
    }
    hr = init_script_cache(hdc, psc);
    if hr != S_OK {
        return hr;
    }
    fuOptions &= (ETO_CLIPPED | ETO_OPAQUE) as UINT;
    fuOptions |= ETO_IGNORELANGUAGE as UINT;
    if (*psa).fNoGlyphIndex() == 0 && !(*psc).is_null() && (*(*psc as *mut ScriptCache)).sfnt != 0 {
        fuOptions |= ETO_GLYPH_INDEX as UINT;
    }
    lpDx = calloc(
        (cGlyphs as usize) as _,
        ((2 as usize).wrapping_mul(::core::mem::size_of::<INT>())) as _,
    ) as *mut INT;
    if lpDx.is_null() {
        return E_OUTOFMEMORY;
    }
    fuOptions |= ETO_PDY as UINT;
    if (*psa).fRTL() as ::core::ffi::c_int != 0 && (*psa).fLogicalOrder() as ::core::ffi::c_int != 0
    {
        reordered_glyphs = calloc(
            (cGlyphs as usize) as _,
            (::core::mem::size_of::<WORD>()) as _,
        ) as *mut WORD;
        if reordered_glyphs.is_null() {
            free(lpDx as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
        i = 0 as INT;
        while i < cGlyphs {
            *reordered_glyphs.offset(i as isize) =
                *pwGlyphs.offset((cGlyphs - 1 - i) as isize);
            i += 1;
        }
        dir = -(1);
    }
    i = 0 as INT;
    while i < cGlyphs {
        let mut orig_index: ::core::ffi::c_int = if dir > 0 {
            i
        } else {
            cGlyphs - 1 - i
        };
        *lpDx.offset((i * 2) as isize) =
            *piAdvance.offset(orig_index as isize) as INT;
        *lpDx.offset((i * 2 + 1) as isize) =
            0 as INT;
        if !pGoffset.is_null() {
            if i == 0 {
                x = (x as LONG + (*pGoffset.offset(orig_index as isize)).du * dir as LONG)
                    as ::core::ffi::c_int;
                y = (y as LONG + (*pGoffset.offset(orig_index as isize)).dv) as ::core::ffi::c_int;
            } else {
                let p76 = lpDx.offset(((i - 1) * 2) as isize);
                *p76 = (*p76 as LONG
                    + (*pGoffset.offset(orig_index as isize)).du * dir as LONG)
                    as INT;
                let p77 = lpDx.offset(
                    ((i - 1) * 2 + 1)
                        as isize,
                );
                *p77 = (*p77 as LONG + (*pGoffset.offset(orig_index as isize)).dv) as INT;
            }
            let p78 = lpDx.offset((i * 2) as isize);
            *p78 = (*p78 as LONG - (*pGoffset.offset(orig_index as isize)).du * dir as LONG)
                as INT;
            let p79 = lpDx.offset((i * 2 + 1) as isize);
            *p79 = (*p79 as LONG - (*pGoffset.offset(orig_index as isize)).dv) as INT;
        }
        i += 1;
    }
    if ExtTextOutW(
        hdc,
        x,
        y,
        fuOptions,
        lprc,
        reordered_glyphs as LPCWSTR,
        cGlyphs as UINT,
        lpDx,
    ) == 0
    {
        hr = S_FALSE;
    }
    if reordered_glyphs != pwGlyphs as *mut WORD {
        free(reordered_glyphs as *mut ::core::ffi::c_void);
    }
    free(lpDx as *mut ::core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptCacheGetHeight(hdc: HDC, psc: *mut SCRIPT_CACHE, height: *mut LONG) -> HRESULT {
    let mut hr: HRESULT;

    if height.is_null() {
        return E_INVALIDARG;
    }
    hr = init_script_cache(hdc, psc);
    if hr != S_OK {
        return hr;
    }

    *height = get_cache_height(psc);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptGetGlyphABCWidth(hdc: HDC, psc: *mut SCRIPT_CACHE, mut glyph: WORD, abc: *mut ABC) -> HRESULT {
    let mut hr: HRESULT;

    if abc.is_null() { return E_INVALIDARG; }
    hr = init_script_cache(hdc, psc);
    if hr != S_OK { return hr; }

    if get_cache_glyph_widths(psc, glyph, abc) == 0 {
        if hdc.is_null() { return E_PENDING; }
        if ((get_cache_pitch_family(psc) as i32) & (TMPF_TRUETYPE as i32)) != 0 {
            if GetCharABCWidthsI(hdc, 0 as UINT, 1 as UINT, core::ptr::addr_of_mut!(glyph), abc as LPABC) == 0 { return S_FALSE; }
        } else {
            let mut width: INT = 0;
            if GetCharWidthI(hdc, glyph as UINT, 1 as UINT, core::ptr::null_mut::<WORD>(), core::ptr::addr_of_mut!(width)) == 0 { return S_FALSE; }
            (*abc).abcB = width as UINT;
            (*abc).abcC = (0 as UINT) as i32;
            (*abc).abcA = (*abc).abcC;
        }
        set_cache_glyph_widths(psc, glyph, abc);
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptLayout(
    runs: ::core::ffi::c_int,
    level: *const BYTE,
    vistolog: *mut ::core::ffi::c_int,
    logtovis: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut indices: *mut ::core::ffi::c_int;
    let mut ich: ::core::ffi::c_int;

    if level.is_null() || (vistolog.is_null() && logtovis.is_null()) {
        return E_INVALIDARG;
    }

    indices = calloc((runs as size_t) as _, (::core::mem::size_of::<::core::ffi::c_int>() as size_t) as _) as *mut ::core::ffi::c_int;
    if indices.is_null() {
        return E_OUTOFMEMORY;
    }

    if !vistolog.is_null() {
        ich = 0;
        while ich < runs {
            *indices.offset(ich as isize) = ich;
            ich += 1;
        }

        ich = 0;
        while ich < runs {
            ich += BIDI_ReorderV2lLevel(
                0,
                indices.offset(ich as isize),
                level.offset(ich as isize),
                runs - ich,
                (FALSE) as BOOL,
            ) as ::core::ffi::c_int;
        }
        memcpy(
            vistolog as *mut ::core::ffi::c_void,
            indices as *const ::core::ffi::c_void,
            (runs as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
        );
    }

    if !logtovis.is_null() {
        ich = 0;
        while ich < runs {
            *indices.offset(ich as isize) = ich;
            ich += 1;
        }

        ich = 0;
        while ich < runs {
            ich += BIDI_ReorderL2vLevel(
                0,
                indices.offset(ich as isize),
                level.offset(ich as isize),
                runs - ich,
                (FALSE) as BOOL,
            ) as ::core::ffi::c_int;
        }
        memcpy(
            logtovis as *mut ::core::ffi::c_void,
            indices as *const ::core::ffi::c_void,
            (runs as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
        );
    }

    free(indices as *mut ::core::ffi::c_void);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptStringGetLogicalWidths(
    mut ssa: SCRIPT_STRING_ANALYSIS,
    mut piDx: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut next: ::core::ffi::c_int = 0;
    let mut analysis: *mut StringAnalysis = ssa as *mut StringAnalysis;
    WINE_TRACE!("%p, %p\n", ssa, piDx);
    if analysis.is_null() {
        return S_FALSE;
    }
    if ((*analysis).ssa_flags & (SSA_GLYPHS as DWORD)) == 0 {
        return S_FALSE;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*analysis).numItems {
        let mut cChar: ::core::ffi::c_int = (*(*analysis)
            .pItem
            .offset((i + 1 as ::core::ffi::c_int) as isize))
        .iCharPos
            - (*(*analysis).pItem.offset(i as isize)).iCharPos;
        let mut direction: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        if (*(*analysis).pItem.offset(i as isize)).a.fRTL() as ::core::ffi::c_int != 0
            && (*(*analysis).pItem.offset(i as isize)).a.fLogicalOrder() == 0
        {
            direction = -(1 as ::core::ffi::c_int);
        }
        j = 0 as ::core::ffi::c_int;
        while j < cChar {
            let mut k: ::core::ffi::c_int = 0;
            let mut glyph: ::core::ffi::c_int = *(*(*analysis).glyphs.offset(i as isize))
                .pwLogClust
                .offset(j as isize)
                as ::core::ffi::c_int;
            let mut clust_size: ::core::ffi::c_int = get_cluster_size(
                (*(*analysis).glyphs.offset(i as isize)).pwLogClust,
                cChar,
                j,
                direction,
                ::core::ptr::null_mut::<::core::ffi::c_int>(),
                ::core::ptr::null_mut::<::core::ffi::c_int>(),
            );
            let mut advance: ::core::ffi::c_int = get_glyph_cluster_advance(
                (*(*analysis).glyphs.offset(i as isize)).piAdvance,
                (*(*analysis).glyphs.offset(i as isize)).psva,
                (*(*analysis).glyphs.offset(i as isize)).pwLogClust,
                (*(*analysis).glyphs.offset(i as isize)).numGlyphs,
                cChar,
                glyph,
                direction,
            );
            k = 0 as ::core::ffi::c_int;
            while k < clust_size {
                *piDx.offset(next as isize) = advance / clust_size;
                next += 1;
                if k != 0 {
                    j += 1;
                }
                k += 1;
            }
            j += 1;
        }
        i += 1;
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptStringValidate(ssa: SCRIPT_STRING_ANALYSIS) -> HRESULT {
    let analysis: *mut StringAnalysis = ssa as *mut StringAnalysis;

    if analysis.is_null() {
        return E_INVALIDARG;
    }
    return if (*analysis).flags & SCRIPT_STRING_ANALYSIS_FLAGS_INVALID as DWORD != 0 {
        S_FALSE
    } else {
        S_OK
    };
}

#[no_mangle]
pub unsafe extern "system" fn ScriptString_pSize(ssa: SCRIPT_STRING_ANALYSIS) -> *const SIZE {
    let mut i: ::core::ffi::c_int;
    let mut j: ::core::ffi::c_int;
    let analysis: *mut StringAnalysis = ssa as *mut StringAnalysis;

    if analysis.is_null() {
        return core::ptr::null_mut();
    }
    if ((*analysis).ssa_flags & (SSA_GLYPHS as DWORD)) == 0 {
        return core::ptr::null_mut();
    }

    if ((*analysis).flags & (SCRIPT_STRING_ANALYSIS_FLAGS_SIZE as DWORD)) == 0 {
        (*analysis).sz.cy = (*(*(*analysis).glyphs.offset(0 as isize)).sc)
            .tm
            .tmHeight;

        (*analysis).sz.cx = 0 as LONG;
        i = 0 as ::core::ffi::c_int;
        while i < (*analysis).numItems {
            if (*(*(*analysis).glyphs.offset(i as isize)).sc).tm.tmHeight > (*analysis).sz.cy {
                (*analysis).sz.cy = (*(*(*analysis).glyphs.offset(i as isize)).sc).tm.tmHeight;
            }
            j = 0 as ::core::ffi::c_int;
            while j < (*(*analysis).glyphs.offset(i as isize)).numGlyphs {
                (*analysis).sz.cx += *(*(*analysis).glyphs.offset(i as isize))
                    .piAdvance
                    .offset(j as isize) as LONG;
                j += 1;
            }
            i += 1;
        }
        (*analysis).flags |= SCRIPT_STRING_ANALYSIS_FLAGS_SIZE as DWORD;
    }
    core::ptr::addr_of_mut!((*analysis).sz) as *const SIZE
}

#[no_mangle]
pub unsafe extern "system" fn ScriptString_pLogAttr(ssa: SCRIPT_STRING_ANALYSIS) -> *const SCRIPT_LOGATTR {
    // TRACE("(%p)\n", ssa) is a blank line in the C source; no trace macro is provided here.
    let mut analysis: *mut StringAnalysis = ssa as *mut StringAnalysis;

    if analysis.is_null() {
        return core::ptr::null::<SCRIPT_LOGATTR>();
    }
    if ((*analysis).ssa_flags & (SSA_BREAK as DWORD)) == 0 {
        return core::ptr::null::<SCRIPT_LOGATTR>();
    }
    return (*analysis).logattrs;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptString_pcOutChars(ssa: SCRIPT_STRING_ANALYSIS) -> *const i32 {
    let analysis: *mut StringAnalysis = ssa as *mut StringAnalysis;

    if analysis.is_null() {
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of_mut!((*analysis).clip_len) as *const i32;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptStringGetOrder(
    mut ssa: SCRIPT_STRING_ANALYSIS,
    mut order: *mut UINT,
) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_uint = 0;
    let mut analysis: *mut StringAnalysis = ssa as *mut StringAnalysis;
    WINE_TRACE!("(%p)\n", ssa);
    if analysis.is_null() {
        return S_FALSE;
    }
    if ((*analysis).ssa_flags & (SSA_GLYPHS as DWORD)) == 0 {
        return S_FALSE;
    }
    i = 0;
    k = 0;
    while i < (*analysis).numItems {
        j = 0;
        while j < (*(*analysis).glyphs.offset(i as isize)).numGlyphs {
            *order.offset(k as isize) = k as UINT;
            j += 1;
            k = k.wrapping_add(1);
        }
        i += 1;
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptGetLogicalWidths(sa: *const SCRIPT_ANALYSIS, nbchars: ::core::ffi::c_int, nbglyphs: ::core::ffi::c_int, advances: *const ::core::ffi::c_int, log_clust: *const WORD, sva: *const SCRIPT_VISATTR, widths: *mut ::core::ffi::c_int) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut next: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut direction: ::core::ffi::c_int;
    // WINE_TRACE(...) entry trace from the C source is not reproduced here.
    if (*sa).fRTL() as ::core::ffi::c_int != 0 && (*sa).fLogicalOrder() == 0 {
        direction = -(1 as ::core::ffi::c_int);
    } else {
        direction = 1 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < nbchars {
        let mut clust_size: ::core::ffi::c_int = get_cluster_size(
            log_clust,
            nbchars,
            i,
            direction,
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        );
        let mut advance: ::core::ffi::c_int = get_glyph_cluster_advance(
            advances,
            sva,
            log_clust,
            nbglyphs,
            nbchars,
            *log_clust.offset(i as isize) as ::core::ffi::c_int,
            direction,
        );
        let mut j: ::core::ffi::c_int = 0;
        j = 0 as ::core::ffi::c_int;
        while j < clust_size {
            *widths.offset(next as isize) = advance / clust_size;
            next += 1;
            if j != 0 {
                i += 1;
            }
            j += 1;
        }
        i += 1;
    }
    return S_OK as HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptApplyLogicalWidth(
    dx: *const ::core::ffi::c_int,
    num_chars: ::core::ffi::c_int,
    num_glyphs: ::core::ffi::c_int,
    log_clust: *const WORD,
    sva: *const SCRIPT_VISATTR,
    advance: *const ::core::ffi::c_int,
    sa: *const SCRIPT_ANALYSIS,
    abc: *mut ABC,
    justify: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;

    while i < num_chars {
        *justify.offset(i as isize) = *advance.offset(i as isize);
        i += 1;
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptJustify(sva: *const SCRIPT_VISATTR, advance: *const i32, num_glyphs: i32, dx: i32, min_kashida: i32, justify: *mut i32) -> HRESULT {
    let mut i: i32 = 0;
    FIXME!("(%p, %p, %d, %d, %d, %p)\n", sva, advance, num_glyphs, dx, min_kashida, justify);
    while i < num_glyphs {
        *justify.offset(i as isize) = *advance.offset(i as isize);
        i += 1;
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ScriptGetFontScriptTags(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    psa: *mut SCRIPT_ANALYSIS,
    cMaxTags: ::core::ffi::c_int,
    pScriptTags: *mut OPENTYPE_TAG,
    pcTags: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut hr: HRESULT;
    if pScriptTags.is_null() || pcTags.is_null() || cMaxTags == 0 {
        return E_INVALIDARG;
    }
    hr = init_script_cache(hdc, psc);
    if hr != S_OK {
        return hr;
    }

    return SHAPE_GetFontScriptTags(
        hdc,
        *psc as *mut ScriptCache,
        psa,
        cMaxTags,
        pScriptTags,
        pcTags,
    );
}

#[no_mangle]
pub unsafe extern "system" fn ScriptGetFontLanguageTags(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    psa: *mut SCRIPT_ANALYSIS,
    tagScript: OPENTYPE_TAG,
    cMaxTags: i32,
    pLangSysTags: *mut OPENTYPE_TAG,
    pcTags: *mut i32,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    if pLangSysTags.is_null() || pcTags.is_null() || cMaxTags == 0 {
        return E_INVALIDARG;
    }
    hr = init_script_cache(hdc, psc);
    if hr != S_OK {
        return hr;
    }

    return SHAPE_GetFontLanguageTags(
        hdc,
        *psc as *mut ScriptCache,
        psa,
        tagScript,
        cMaxTags,
        pLangSysTags,
        pcTags,
    );
}

#[no_mangle]
pub unsafe extern "system" fn ScriptGetFontFeatureTags(
    hdc: HDC,
    psc: *mut SCRIPT_CACHE,
    psa: *mut SCRIPT_ANALYSIS,
    tagScript: OPENTYPE_TAG,
    tagLangSys: OPENTYPE_TAG,
    cMaxTags: ::core::ffi::c_int,
    pFeatureTags: *mut OPENTYPE_TAG,
    pcTags: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut hr: HRESULT;
    if pFeatureTags.is_null() || pcTags.is_null() || cMaxTags == 0 {
        return E_INVALIDARG;
    }
    hr = init_script_cache(hdc, psc);
    if hr != S_OK {
        return hr;
    }

    return SHAPE_GetFontFeatureTags(
        hdc,
        *psc as *mut ScriptCache,
        psa,
        tagScript,
        tagLangSys,
        cMaxTags,
        pFeatureTags,
        pcTags,
    );
}

#[no_mangle]
pub unsafe extern "system" fn ScriptGetFontAlternateGlyphs(
    mut hdc: HDC,
    mut sc: *mut SCRIPT_CACHE,
    mut sa: *mut SCRIPT_ANALYSIS,
    mut tag_script: OPENTYPE_TAG,
    mut tag_langsys: OPENTYPE_TAG,
    mut tag_feature: OPENTYPE_TAG,
    mut id: WORD,
    mut size: core::ffi::c_int,
    mut list: *mut WORD,
    mut count: *mut core::ffi::c_int,
) -> HRESULT {
    WINE_FIXME!("(%p, %p, %p, %s, %s, %s, 0x%04x, %d, %p, %p)\n", hdc, sc, sa, debugstr_an( core::ptr::addr_of_mut!(tag_script) as *mut core::ffi::c_char, 4 as core::ffi::c_int, ), debugstr_an( core::ptr::addr_of_mut!(tag_langsys) as *mut core::ffi::c_char, 4 as core::ffi::c_int, ), debugstr_an( core::ptr::addr_of_mut!(tag_feature) as *mut core::ffi::c_char, 4 as core::ffi::c_int, ), id as core::ffi::c_int, size, list, count);
    if !count.is_null() {
        *count = 0;
    }
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn LpkPresent() {
    gbLpkPresent = (TRUE as i32); /* Turn it on this way! Wine is out of control! */
}

// The data port's const helpers for the tables above (c_data_port output, verbatim).
mod data_port {
    pub(super) const fn wstr_len(s: &str) -> usize {
        let b = s.as_bytes();
        let (mut i, mut n) = (0, 1);
        while i < b.len() {
            let c = b[i];
            let w = if c < 0x80 { 1 } else if c < 0xE0 { 2 } else if c < 0xF0 { 3 } else { 4 };
            n += if w == 4 { 2 } else { 1 };
            i += w;
        }
        n
    }

    pub(super) const fn wstr_units<const N: usize>(s: &str) -> [u16; N] {
        let b = s.as_bytes();
        let mut out = [0u16; N];
        let (mut i, mut o) = (0, 0);
        while i < b.len() {
            let c = b[i] as u32;
            let (cp, w) = if c < 0x80 {
                (c, 1)
            } else if c < 0xE0 {
                (((c & 0x1F) << 6) | (b[i + 1] as u32 & 0x3F), 2)
            } else if c < 0xF0 {
                (((c & 0x0F) << 12) | ((b[i + 1] as u32 & 0x3F) << 6) | (b[i + 2] as u32 & 0x3F), 3)
            } else {
                let v = ((c & 0x07) << 18)
                    | ((b[i + 1] as u32 & 0x3F) << 12)
                    | ((b[i + 2] as u32 & 0x3F) << 6)
                    | (b[i + 3] as u32 & 0x3F);
                (v, 4)
            };
            if cp >= 0x10000 {
                out[o] = (0xD800 | ((cp - 0x10000) >> 10)) as u16;
                out[o + 1] = (0xDC00 | ((cp - 0x10000) & 0x3FF)) as u16;
                o += 2;
            } else {
                out[o] = cp as u16;
                o += 1;
            }
            i += w;
        }
        out
    }
}
