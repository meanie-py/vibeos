use crate::usp10::indic::Indic_ParseSyllables;
use crate::usp10::indic::Indic_ReorderCharacters;
use crate::usp10::opentype::OpenType_GDEF_UpdateGlyphProps;
use crate::usp10::opentype::OpenType_GetFontFeatureTags;
use crate::usp10::opentype::OpenType_GetFontLanguageTags;
use crate::usp10::opentype::OpenType_GetFontScriptTags;
use crate::usp10::opentype::OpenType_apply_GPOS_lookup;
use crate::usp10::opentype::OpenType_apply_GSUB_lookup;
use crate::usp10::indicsyllable::indic_syllabic_table;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut contextual_features: [*const ::core::ffi::c_char; 7] = [
    b"isol\0" as *const u8 as *const ::core::ffi::c_char,
    b"fina\0" as *const u8 as *const ::core::ffi::c_char,
    b"init\0" as *const u8 as *const ::core::ffi::c_char,
    b"medi\0" as *const u8 as *const ::core::ffi::c_char,
    b"med2\0" as *const u8 as *const ::core::ffi::c_char,
    b"fin2\0" as *const u8 as *const ::core::ffi::c_char,
    b"fin3\0" as *const u8 as *const ::core::ffi::c_char,
];

static mut standard_features: [OPENTYPE_FEATURE_RECORD; 2] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('p' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('c' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('l' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('c' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('o' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'l' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut latin_features: [OPENTYPE_FEATURE_RECORD; 4] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('l' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('c' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('o' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'l' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('p' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('c' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('a' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('g' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'l' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('g' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut latin_gpos_features: [OPENTYPE_FEATURE_RECORD; 3] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('n' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'k' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('k' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut arabic_features: [OPENTYPE_FEATURE_RECORD; 6] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('g' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'r' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('t' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('a' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('g' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'l' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('g' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'd' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('h' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('w' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('s' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('t' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('e' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('s' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut required_arabic_features: [*const ::core::ffi::c_char; 5] = [
    b"fina\0" as *const u8 as *const ::core::ffi::c_char,
    b"init\0" as *const u8 as *const ::core::ffi::c_char,
    b"medi\0" as *const u8 as *const ::core::ffi::c_char,
    b"rlig\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut arabic_gpos_features: [OPENTYPE_FEATURE_RECORD; 4] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('u' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('n' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'k' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('k' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut hebrew_features: [OPENTYPE_FEATURE_RECORD; 2] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('p' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('c' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('g' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'd' as i32 as OPENTYPE_TAG,
        lParameter: 0 as LONG,
    },
];

static mut hebrew_gpos_features: [OPENTYPE_FEATURE_RECORD; 2] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('n' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'k' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut syriac_features: [OPENTYPE_FEATURE_RECORD; 4] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('g' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'r' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('t' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('a' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('g' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'l' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('g' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'd' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut required_syriac_features: [*const ::core::ffi::c_char; 8] = [
    b"fina\0" as *const u8 as *const ::core::ffi::c_char,
    b"fin2\0" as *const u8 as *const ::core::ffi::c_char,
    b"fin3\0" as *const u8 as *const ::core::ffi::c_char,
    b"init\0" as *const u8 as *const ::core::ffi::c_char,
    b"medi\0" as *const u8 as *const ::core::ffi::c_char,
    b"med2\0" as *const u8 as *const ::core::ffi::c_char,
    b"rlig\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut syriac_gpos_features: [OPENTYPE_FEATURE_RECORD; 3] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('n' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'k' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('k' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut sinhala_features: [OPENTYPE_FEATURE_RECORD; 3] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('w' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'b' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('b' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'a' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('t' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('s' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'p' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut tibetan_features: [OPENTYPE_FEATURE_RECORD; 2] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('b' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'a' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('w' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'b' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut tibetan_gpos_features: [OPENTYPE_FEATURE_RECORD; 2] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('m' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('b' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'a' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('m' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('w' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'b' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut phags_features: [OPENTYPE_FEATURE_RECORD; 3] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('b' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'a' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('w' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'b' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('t' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut thai_features: [OPENTYPE_FEATURE_RECORD; 1] = [tagOPENTYPE_FEATURE_RECORD {
    tagFeature: ('p' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
        | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
        | ('c' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
        | 'c' as i32 as OPENTYPE_TAG,
    lParameter: 1 as LONG,
}];

static mut thai_gpos_features: [OPENTYPE_FEATURE_RECORD; 3] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('n' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'k' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('k' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut required_lao_features: [*const ::core::ffi::c_char; 2] = [
    b"ccmp\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut required_devanagari_features: [*const ::core::ffi::c_char; 12] = [
    b"nukt\0" as *const u8 as *const ::core::ffi::c_char,
    b"akhn\0" as *const u8 as *const ::core::ffi::c_char,
    b"rphf\0" as *const u8 as *const ::core::ffi::c_char,
    b"blwf\0" as *const u8 as *const ::core::ffi::c_char,
    b"half\0" as *const u8 as *const ::core::ffi::c_char,
    b"vatu\0" as *const u8 as *const ::core::ffi::c_char,
    b"pres\0" as *const u8 as *const ::core::ffi::c_char,
    b"abvs\0" as *const u8 as *const ::core::ffi::c_char,
    b"blws\0" as *const u8 as *const ::core::ffi::c_char,
    b"psts\0" as *const u8 as *const ::core::ffi::c_char,
    b"haln\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut devanagari_features: [OPENTYPE_FEATURE_RECORD; 6] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('e' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'p' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('b' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'a' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('w' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'b' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('t' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('s' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'p' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('n' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'h' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('t' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut devanagari_gpos_features: [OPENTYPE_FEATURE_RECORD; 4] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('n' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'k' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('t' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('s' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'd' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('m' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('b' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'a' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('m' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('w' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'b' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut myanmar_features: [OPENTYPE_FEATURE_RECORD; 2] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('a' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('g' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'l' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('g' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut required_bengali_features: [*const ::core::ffi::c_char; 13] = [
    b"nukt\0" as *const u8 as *const ::core::ffi::c_char,
    b"akhn\0" as *const u8 as *const ::core::ffi::c_char,
    b"rphf\0" as *const u8 as *const ::core::ffi::c_char,
    b"blwf\0" as *const u8 as *const ::core::ffi::c_char,
    b"half\0" as *const u8 as *const ::core::ffi::c_char,
    b"vatu\0" as *const u8 as *const ::core::ffi::c_char,
    b"pstf\0" as *const u8 as *const ::core::ffi::c_char,
    b"init\0" as *const u8 as *const ::core::ffi::c_char,
    b"abvs\0" as *const u8 as *const ::core::ffi::c_char,
    b"blws\0" as *const u8 as *const ::core::ffi::c_char,
    b"psts\0" as *const u8 as *const ::core::ffi::c_char,
    b"haln\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut required_gurmukhi_features: [*const ::core::ffi::c_char; 15] = [
    b"nukt\0" as *const u8 as *const ::core::ffi::c_char,
    b"akhn\0" as *const u8 as *const ::core::ffi::c_char,
    b"rphf\0" as *const u8 as *const ::core::ffi::c_char,
    b"blwf\0" as *const u8 as *const ::core::ffi::c_char,
    b"half\0" as *const u8 as *const ::core::ffi::c_char,
    b"pstf\0" as *const u8 as *const ::core::ffi::c_char,
    b"vatu\0" as *const u8 as *const ::core::ffi::c_char,
    b"cjct\0" as *const u8 as *const ::core::ffi::c_char,
    b"pres\0" as *const u8 as *const ::core::ffi::c_char,
    b"abvs\0" as *const u8 as *const ::core::ffi::c_char,
    b"blws\0" as *const u8 as *const ::core::ffi::c_char,
    b"psts\0" as *const u8 as *const ::core::ffi::c_char,
    b"haln\0" as *const u8 as *const ::core::ffi::c_char,
    b"calt\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut required_oriya_features: [*const ::core::ffi::c_char; 13] = [
    b"nukt\0" as *const u8 as *const ::core::ffi::c_char,
    b"akhn\0" as *const u8 as *const ::core::ffi::c_char,
    b"rphf\0" as *const u8 as *const ::core::ffi::c_char,
    b"blwf\0" as *const u8 as *const ::core::ffi::c_char,
    b"pstf\0" as *const u8 as *const ::core::ffi::c_char,
    b"cjct\0" as *const u8 as *const ::core::ffi::c_char,
    b"pres\0" as *const u8 as *const ::core::ffi::c_char,
    b"abvs\0" as *const u8 as *const ::core::ffi::c_char,
    b"blws\0" as *const u8 as *const ::core::ffi::c_char,
    b"psts\0" as *const u8 as *const ::core::ffi::c_char,
    b"haln\0" as *const u8 as *const ::core::ffi::c_char,
    b"calt\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut required_tamil_features: [*const ::core::ffi::c_char; 12] = [
    b"nukt\0" as *const u8 as *const ::core::ffi::c_char,
    b"akhn\0" as *const u8 as *const ::core::ffi::c_char,
    b"rphf\0" as *const u8 as *const ::core::ffi::c_char,
    b"pref\0" as *const u8 as *const ::core::ffi::c_char,
    b"half\0" as *const u8 as *const ::core::ffi::c_char,
    b"pres\0" as *const u8 as *const ::core::ffi::c_char,
    b"abvs\0" as *const u8 as *const ::core::ffi::c_char,
    b"blws\0" as *const u8 as *const ::core::ffi::c_char,
    b"psts\0" as *const u8 as *const ::core::ffi::c_char,
    b"haln\0" as *const u8 as *const ::core::ffi::c_char,
    b"calt\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut required_telugu_features: [*const ::core::ffi::c_char; 14] = [
    b"nukt\0" as *const u8 as *const ::core::ffi::c_char,
    b"akhn\0" as *const u8 as *const ::core::ffi::c_char,
    b"rphf\0" as *const u8 as *const ::core::ffi::c_char,
    b"pref\0" as *const u8 as *const ::core::ffi::c_char,
    b"half\0" as *const u8 as *const ::core::ffi::c_char,
    b"pstf\0" as *const u8 as *const ::core::ffi::c_char,
    b"cjct\0" as *const u8 as *const ::core::ffi::c_char,
    b"pres\0" as *const u8 as *const ::core::ffi::c_char,
    b"abvs\0" as *const u8 as *const ::core::ffi::c_char,
    b"blws\0" as *const u8 as *const ::core::ffi::c_char,
    b"psts\0" as *const u8 as *const ::core::ffi::c_char,
    b"haln\0" as *const u8 as *const ::core::ffi::c_char,
    b"calt\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut khmer_features: [OPENTYPE_FEATURE_RECORD; 5] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('e' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('r' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'p' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('w' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'b' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('b' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'a' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('s' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('t' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('s' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'p' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('g' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut required_khmer_features: [*const ::core::ffi::c_char; 10] = [
    b"pref\0" as *const u8 as *const ::core::ffi::c_char,
    b"blwf\0" as *const u8 as *const ::core::ffi::c_char,
    b"abvf\0" as *const u8 as *const ::core::ffi::c_char,
    b"pstf\0" as *const u8 as *const ::core::ffi::c_char,
    b"pres\0" as *const u8 as *const ::core::ffi::c_char,
    b"blws\0" as *const u8 as *const ::core::ffi::c_char,
    b"abvs\0" as *const u8 as *const ::core::ffi::c_char,
    b"psts\0" as *const u8 as *const ::core::ffi::c_char,
    b"clig\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

static mut khmer_gpos_features: [OPENTYPE_FEATURE_RECORD; 4] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('t' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('s' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'd' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('m' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('w' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'b' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('m' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('b' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'a' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('k' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('k' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'm' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut ethiopic_features: [OPENTYPE_FEATURE_RECORD; 4] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('p' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('c' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('l' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('c' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('o' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'l' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('t' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('a' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('g' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'l' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut mongolian_features: [OPENTYPE_FEATURE_RECORD; 4] = [
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('p' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('c' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('l' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('c' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('o' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'l' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('t' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'c' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
    tagOPENTYPE_FEATURE_RECORD {
        tagFeature: ('g' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
            | ('i' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
            | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
            | 'r' as i32 as OPENTYPE_TAG,
        lParameter: 1 as LONG,
    },
];

static mut ShapingData: [ScriptShapeData; 82] = unsafe {
    [
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Latin
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Latin
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Latin
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Control
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Control
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Latin
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const arabic_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const arabic_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_arabic_features
                as *const *const ::core::ffi::c_char,
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Arabic
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Arabic
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const arabic_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const arabic_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_arabic_features
                as *const *const ::core::ffi::c_char,
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Arabic
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Arabic
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const hebrew_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const hebrew_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Hebrew
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Hebrew
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const syriac_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const syriac_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: &raw const required_syriac_features
                as *const *const ::core::ffi::c_char,
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Syriac
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_None
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const arabic_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const arabic_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_arabic_features
                as *const *const ::core::ffi::c_char,
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Arabic
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Arabic
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Thaana
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_None
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const sinhala_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Sinhala
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Sinhala
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const tibetan_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const tibetan_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Tibet
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const tibetan_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const tibetan_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Tibet
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const phags_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Phags_pa
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Thai
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 1 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Thai
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Thai
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 1 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Thai
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 1 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: &raw const required_lao_features as *const *const ::core::ffi::c_char,
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Lao
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Thai
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 1 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: &raw const required_lao_features as *const *const ::core::ffi::c_char,
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Lao
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Thai
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_devanagari_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'd' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Devanagari
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Devanagari
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_devanagari_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('v' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'd' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Devanagari
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_bengali_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('g' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('n' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'b' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Bengali
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Bengali
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_bengali_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('g' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('n' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'b' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Bengali
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_bengali_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('g' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('n' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'b' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Bengali
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Bengali
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_gurmukhi_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('u' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'g' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Gurmukhi
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Gurmukhi
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_gurmukhi_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('u' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'g' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Gurmukhi
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_devanagari_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('j' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'g' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Gujarati
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Gujarati
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_devanagari_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('j' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'g' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Gujarati
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_devanagari_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('r' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('j' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'g' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Gujarati
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Gujarati
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_oriya_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('y' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('r' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'o' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Oriya
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Oriya
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_oriya_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('y' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('r' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'o' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Oriya
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_tamil_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('m' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 't' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Tamil
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Tamil
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_tamil_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('m' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 't' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Tamil
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_telugu_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 't' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Telugu
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Telugu
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_telugu_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('l' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('e' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 't' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Telugu
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_telugu_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('d' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('n' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'k' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Kannada
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Kannada
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_telugu_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('d' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('n' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'k' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Kannada
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_telugu_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'm' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Malayalam
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Malayalam
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 6 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const devanagari_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_telugu_features
                as *const *const ::core::ffi::c_char,
            newOtTag: ('2' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('m' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('l' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'm' as i32 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Malayalam
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Latin
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const myanmar_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const myanmar_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const standard_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const khmer_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 5 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const khmer_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_khmer_features
                as *const *const ::core::ffi::c_char,
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Khmer
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Khmer
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const khmer_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 5 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const khmer_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            requiredFeatures: &raw const required_khmer_features
                as *const *const ::core::ffi::c_char,
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Khmer
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Khmer
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const ethiopic_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const ethiopic_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const mongolian_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Mongolian
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const mongolian_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Mongolian
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: ::core::ptr::null::<OPENTYPE_FEATURE_RECORD>()
                    as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 0 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const hebrew_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const hebrew_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 2 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Hebrew
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: None,
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 4 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const latin_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: None,
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Latin
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
        ScriptShapeDataTag {
            defaultTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 1 as INT,
            },
            defaultGPOSTextRange: tagTEXTRANGE_PROPERTIES {
                potfRecords: &raw const thai_gpos_features as *mut OPENTYPE_FEATURE_RECORD,
                cotfRecords: 3 as INT,
            },
            requiredFeatures: ::core::ptr::null::<*const ::core::ffi::c_char>(),
            newOtTag: 0 as OPENTYPE_TAG,
            contextProc: Some(
                ContextualShape_Thai
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *mut WCHAR,
                        INT,
                        *mut WORD,
                        *mut INT,
                        INT,
                        *mut WORD,
                    ) -> HRESULT,
            ),
            charGlyphPropProc: Some(
                ShapeCharGlyphProp_Thai
                    as unsafe extern "C" fn(
                        HDC,
                        *mut ScriptCache,
                        *mut SCRIPT_ANALYSIS,
                        *const WCHAR,
                        INT,
                        *const WORD,
                        INT,
                        *mut WORD,
                        *mut SCRIPT_CHARPROP,
                        *mut SCRIPT_GLYPHPROP,
                    ) -> (),
            ),
        },
    ]
};

static mut Sinhala_vowels: [VowelComponents; 5] = [
    tagVowelComponents {
        base: 0xdda as WCHAR,
        parts: [
            0xdd9 as ::core::ffi::c_int as WCHAR,
            0xdda as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xddc as WCHAR,
        parts: [
            0xdd9 as ::core::ffi::c_int as WCHAR,
            0xddc as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xddd as WCHAR,
        parts: [
            0xdd9 as ::core::ffi::c_int as WCHAR,
            0xddd as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xdde as WCHAR,
        parts: [
            0xdd9 as ::core::ffi::c_int as WCHAR,
            0xdde as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0 as WCHAR,
        parts: unsafe { ::core::mem::zeroed() },
    },
];

static mut Devanagari_consonants: [ConsonantComponents; 12] = [
    tagConsonantComponents {
        parts: [
            0x928 as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x929 as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x930 as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x931 as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x933 as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x934 as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x915 as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x958 as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x916 as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x959 as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x917 as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x95a as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x91c as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x95b as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x921 as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x95c as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x922 as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x95d as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x92b as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x95e as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x92f as ::core::ffi::c_int as WCHAR,
            0x93c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x95f as WCHAR,
    },
    tagConsonantComponents {
        parts: unsafe { ::core::mem::zeroed() },
        output: 0 as WCHAR,
    },
];

static mut Bengali_vowels: [VowelComponents; 3] = [
    tagVowelComponents {
        base: 0x9cb as WCHAR,
        parts: [
            0x9c7 as ::core::ffi::c_int as WCHAR,
            0x9be as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0x9cc as WCHAR,
        parts: [
            0x9c7 as ::core::ffi::c_int as WCHAR,
            0x9d7 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0 as WCHAR,
        parts: unsafe { ::core::mem::zeroed() },
    },
];

static mut Bengali_consonants: [ConsonantComponents; 5] = [
    tagConsonantComponents {
        parts: [
            0x9a4 as ::core::ffi::c_int as WCHAR,
            0x9cd as ::core::ffi::c_int as WCHAR,
            0x200d as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x9ce as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x9a1 as ::core::ffi::c_int as WCHAR,
            0x9bc as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x9dc as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x9a2 as ::core::ffi::c_int as WCHAR,
            0x9bc as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x9dd as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0x9af as ::core::ffi::c_int as WCHAR,
            0x9bc as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0x9df as WCHAR,
    },
    tagConsonantComponents {
        parts: unsafe { ::core::mem::zeroed() },
        output: 0 as WCHAR,
    },
];

static mut Gurmukhi_consonants: [ConsonantComponents; 6] = [
    tagConsonantComponents {
        parts: [
            0xa32 as ::core::ffi::c_int as WCHAR,
            0xa3c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0xa33 as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0xa16 as ::core::ffi::c_int as WCHAR,
            0xa3c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0xa59 as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0xa17 as ::core::ffi::c_int as WCHAR,
            0xa3c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0xa5a as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0xa1c as ::core::ffi::c_int as WCHAR,
            0xa3c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0xa5b as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0xa2b as ::core::ffi::c_int as WCHAR,
            0xa3c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0xa5e as WCHAR,
    },
    tagConsonantComponents {
        parts: unsafe { ::core::mem::zeroed() },
        output: 0 as WCHAR,
    },
];

static mut Oriya_vowels: [VowelComponents; 4] = [
    tagVowelComponents {
        base: 0xb48 as WCHAR,
        parts: [
            0xb47 as ::core::ffi::c_int as WCHAR,
            0xb56 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xb4b as WCHAR,
        parts: [
            0xb47 as ::core::ffi::c_int as WCHAR,
            0xb3e as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xb4c as WCHAR,
        parts: [
            0xb47 as ::core::ffi::c_int as WCHAR,
            0xb57 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0 as WCHAR,
        parts: unsafe { ::core::mem::zeroed() },
    },
];

static mut Oriya_consonants: [ConsonantComponents; 3] = [
    tagConsonantComponents {
        parts: [
            0xb21 as ::core::ffi::c_int as WCHAR,
            0xb3c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0xb5c as WCHAR,
    },
    tagConsonantComponents {
        parts: [
            0xb22 as ::core::ffi::c_int as WCHAR,
            0xb3c as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0xb5d as WCHAR,
    },
    tagConsonantComponents {
        parts: unsafe { ::core::mem::zeroed() },
        output: 0 as WCHAR,
    },
];

static mut Tamil_vowels: [VowelComponents; 4] = [
    tagVowelComponents {
        base: 0xbca as WCHAR,
        parts: [
            0xbc6 as ::core::ffi::c_int as WCHAR,
            0xbbe as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xbcb as WCHAR,
        parts: [
            0xbc7 as ::core::ffi::c_int as WCHAR,
            0xbbe as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xbcb as WCHAR,
        parts: [
            0xbc6 as ::core::ffi::c_int as WCHAR,
            0xbd7 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0 as WCHAR,
        parts: unsafe { ::core::mem::zeroed() },
    },
];

static mut Tamil_consonants: [ConsonantComponents; 2] = [
    tagConsonantComponents {
        parts: [
            0xb92 as ::core::ffi::c_int as WCHAR,
            0xbd7 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
        output: 0xb94 as WCHAR,
    },
    tagConsonantComponents {
        parts: unsafe { ::core::mem::zeroed() },
        output: 0 as WCHAR,
    },
];

static mut Telugu_vowels: [VowelComponents; 2] = [
    tagVowelComponents {
        base: 0xc48 as WCHAR,
        parts: [
            0xc46 as ::core::ffi::c_int as WCHAR,
            0xc56 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0 as WCHAR,
        parts: unsafe { ::core::mem::zeroed() },
    },
];

static mut Kannada_vowels: [VowelComponents; 6] = [
    tagVowelComponents {
        base: 0xcc0 as WCHAR,
        parts: [
            0xcbf as ::core::ffi::c_int as WCHAR,
            0xcd5 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xcc7 as WCHAR,
        parts: [
            0xcc6 as ::core::ffi::c_int as WCHAR,
            0xcd5 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xcc8 as WCHAR,
        parts: [
            0xcc6 as ::core::ffi::c_int as WCHAR,
            0xcd6 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xcca as WCHAR,
        parts: [
            0xcc6 as ::core::ffi::c_int as WCHAR,
            0xcc2 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xccb as WCHAR,
        parts: [
            0xcc6 as ::core::ffi::c_int as WCHAR,
            0xcc2 as ::core::ffi::c_int as WCHAR,
            0xcd5 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0 as WCHAR,
        parts: unsafe { ::core::mem::zeroed() },
    },
];

static mut Malayalam_vowels: [VowelComponents; 4] = [
    tagVowelComponents {
        base: 0xd4a as WCHAR,
        parts: [
            0xd46 as ::core::ffi::c_int as WCHAR,
            0xd3e as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xd4b as WCHAR,
        parts: [
            0xd47 as ::core::ffi::c_int as WCHAR,
            0xd3e as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0xd4c as WCHAR,
        parts: [
            0xd46 as ::core::ffi::c_int as WCHAR,
            0xd57 as ::core::ffi::c_int as WCHAR,
            0 as ::core::ffi::c_int as WCHAR,
        ],
    },
    tagVowelComponents {
        base: 0 as WCHAR,
        parts: unsafe { ::core::mem::zeroed() },
    },
];

pub const FIRST_ARABIC_CHAR: i32 = 0x0600;
pub const LAST_ARABIC_CHAR: i32 = 0x06ff;

pub type ContextualShapingProc = Option<
    unsafe extern "C" fn(
        HDC,
        *mut ScriptCache,
        *mut SCRIPT_ANALYSIS,
        *mut WCHAR,
        INT,
        *mut WORD,
        *mut INT,
        INT,
        *mut WORD,
    ) -> HRESULT,
>;

pub type ShapeCharGlyphPropProc = Option<
    unsafe extern "C" fn(
        HDC,
        *mut ScriptCache,
        *mut SCRIPT_ANALYSIS,
        *const WCHAR,
        INT,
        *const WORD,
        INT,
        *mut WORD,
        *mut SCRIPT_CHARPROP,
        *mut SCRIPT_GLYPHPROP,
    ),
>;

// extern const unsigned short indic_syllabic_table[];   (defined elsewhere)
// extern const unsigned short wine_shaping_table[];     (defined elsewhere)
// extern const unsigned short wine_shaping_forms[LAST_ARABIC_CHAR - FIRST_ARABIC_CHAR + 1][4]; (defined elsewhere)

pub const jtU: i32 = 0;
pub const jtL: i32 = 1;
pub const jtR: i32 = 2;
pub const jtD: i32 = 3;
pub const jtC: i32 = jtD;
pub const jgALAPH: i32 = 4;
pub const jgDALATH_RISH: i32 = 5;
pub const jtT: i32 = 6;

pub const Xn: i32 = 0;
pub const Xr: i32 = 1;
pub const Xl: i32 = 2;
pub const Xm: i32 = 3;
/* Syriac Alaph */
pub const Afj: i32 = 4;
pub const Afn: i32 = 5;
pub const Afx: i32 = 6;

// shape.c's typedef of the c2rust-laid-out `tagVowelComponents` (prelude), not a second struct.
pub type VowelComponents = tagVowelComponents;

// shape.c's typedef of the c2rust-laid-out `tagConsonantComponents` (prelude), not a second struct.
pub type ConsonantComponents = tagConsonantComponents;

pub type second_reorder_function = Option<
    unsafe extern "C" fn(
        *const WCHAR,
        *const IndicSyllable,
        *mut WORD,
        *const IndicSyllable,
        lexical_function,
    ),
>;

pub type combining_lexical_function = Option<unsafe extern "C" fn(WCHAR) -> INT>;

/* contextual_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* standard_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* latin_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* latin_gpos_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* arabic_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_arabic_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* arabic_gpos_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* hebrew_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* hebrew_gpos_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* syriac_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_syriac_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* syriac_gpos_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* sinhala_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* tibetan_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* tibetan_gpos_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* phags_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* thai_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* thai_gpos_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_lao_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_devanagari_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* devanagari_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* devanagari_gpos_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* myanmar_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_bengali_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_gurmukhi_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_oriya_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_tamil_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_telugu_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* khmer_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* required_khmer_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* khmer_gpos_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* ethiopic_features: defined exactly by c2rust's file-scope data -- do not emit it */
/* mongolian_features: defined exactly by c2rust's file-scope data -- do not emit it */

// shape.c's typedef of the c2rust-laid-out `ScriptShapeDataTag` (prelude), not a second struct.
pub type ScriptShapeData = ScriptShapeDataTag;

/* ShapingData: defined exactly by c2rust's file-scope data -- do not emit it */

// extern scriptData scriptInformation[];   (defined elsewhere)

pub const ALAPH: i32 = 0x710;

pub const DALATH: i32 = 0x715;

pub const RISH: i32 = 0x72A;

pub const phags_pa_CANDRABINDU: i32 = 0xA873;

pub const phags_pa_START: i32 = 0xA840;

pub const phags_pa_END: i32 = 0xA87F;

/* Sinhala_vowels: defined exactly by c2rust's file-scope data -- do not emit it */
/* Devanagari_consonants: defined exactly by c2rust's file-scope data -- do not emit it */
/* Bengali_vowels: defined exactly by c2rust's file-scope data -- do not emit it */
/* Bengali_consonants: defined exactly by c2rust's file-scope data -- do not emit it */
/* Gurmukhi_consonants: defined exactly by c2rust's file-scope data -- do not emit it */
/* Oriya_vowels: defined exactly by c2rust's file-scope data -- do not emit it */
/* Oriya_consonants: defined exactly by c2rust's file-scope data -- do not emit it */
/* Tamil_vowels: defined exactly by c2rust's file-scope data -- do not emit it */
/* Tamil_consonants: defined exactly by c2rust's file-scope data -- do not emit it */
/* Telugu_vowels: defined exactly by c2rust's file-scope data -- do not emit it */
/* Kannada_vowels: defined exactly by c2rust's file-scope data -- do not emit it */
/* Malayalam_vowels: defined exactly by c2rust's file-scope data -- do not emit it */
unsafe extern "C" fn GSUB_apply_feature_all_lookups(
    mut header: *const ::core::ffi::c_void,
    mut feature: *mut LoadedFeature,
    mut glyphs: *mut WORD,
    mut glyph_index: ::core::ffi::c_uint,
    mut write_dir: ::core::ffi::c_int,
    mut glyph_count: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut out_index: ::core::ffi::c_int = GSUB_E_NOGLYPH;
    WINE_TRACE!("%i lookups\n", (*feature).lookup_count);
    i = 0;
    while i < (*feature).lookup_count {
        out_index = OpenType_apply_GSUB_lookup(
            header,
            *(*feature).lookups.offset(i as isize) as ::core::ffi::c_uint,
            glyphs,
            glyph_index,
            write_dir,
            glyph_count,
        );
        if out_index != GSUB_E_NOGLYPH {
            break;
        }
        i += 1;
    }
    if out_index == GSUB_E_NOGLYPH {
        WINE_TRACE!("lookups found no glyphs\n");
    } else {
        let mut out2: ::core::ffi::c_int = 0;
        out2 = GSUB_apply_feature_all_lookups(
            header,
            feature,
            glyphs,
            glyph_index,
            write_dir,
            glyph_count,
        );
        if out2 != GSUB_E_NOGLYPH {
            out_index = out2;
        }
    }
    return out_index;
}

unsafe extern "C" fn get_opentype_script(
    mut hdc: HDC,
    mut psa: *const SCRIPT_ANALYSIS,
    mut script_cache: *const ScriptCache,
    mut try_new: BOOL,
) -> OPENTYPE_TAG {
    let mut charset: UINT = 0;
    if (*script_cache).userScript != 0 {
        if try_new != 0
            && ShapingData[(*psa).eScript() as usize].newOtTag != 0
            && (*script_cache).userScript == scriptInformation[(*psa).eScript() as usize].scriptTag
        {
            return ShapingData[(*psa).eScript() as usize].newOtTag;
        }

        return (*script_cache).userScript;
    }

    if try_new != 0 && ShapingData[(*psa).eScript() as usize].newOtTag != 0 {
        return ShapingData[(*psa).eScript() as usize].newOtTag;
    }

    if scriptInformation[(*psa).eScript() as usize].scriptTag != 0 {
        return scriptInformation[(*psa).eScript() as usize].scriptTag;
    }

    /*
     * fall back to the font charset
     */
    charset = NtGdiGetTextCharsetInfo!(hdc, core::ptr::null_mut(), 0x0) as UINT;
    match charset {
        ANSI_CHARSET | BALTIC_CHARSET => return MS_MAKE_TAG!('l', 'a', 't', 'n'),
        CHINESEBIG5_CHARSET => return MS_MAKE_TAG!('h', 'a', 'n', 'i'),
        EASTEUROPE_CHARSET => return MS_MAKE_TAG!('l', 'a', 't', 'n'), /* ?? */
        GB2312_CHARSET => return MS_MAKE_TAG!('h', 'a', 'n', 'i'),
        GREEK_CHARSET => return MS_MAKE_TAG!('g', 'r', 'e', 'k'),
        HANGUL_CHARSET => return MS_MAKE_TAG!('h', 'a', 'n', 'g'),
        RUSSIAN_CHARSET => return MS_MAKE_TAG!('c', 'y', 'r', 'l'),
        SHIFTJIS_CHARSET => return MS_MAKE_TAG!('k', 'a', 'n', 'a'),
        TURKISH_CHARSET => return MS_MAKE_TAG!('l', 'a', 't', 'n'), /* ?? */
        VIETNAMESE_CHARSET => return MS_MAKE_TAG!('l', 'a', 't', 'n'),
        JOHAB_CHARSET => return MS_MAKE_TAG!('l', 'a', 't', 'n'), /* ?? */
        ARABIC_CHARSET => return MS_MAKE_TAG!('a', 'r', 'a', 'b'),
        HEBREW_CHARSET => return MS_MAKE_TAG!('h', 'e', 'b', 'r'),
        THAI_CHARSET => return MS_MAKE_TAG!('t', 'h', 'a', 'i'),
        _ => return MS_MAKE_TAG!('l', 'a', 't', 'n'),
    }
}

unsafe extern "C" fn load_OT_feature(
    mut hdc: HDC,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut psc: *mut ScriptCache,
    mut tableType: ::core::ffi::c_char,
    mut feat: *const ::core::ffi::c_char,
) -> *mut LoadedFeature {
    let mut feature: *mut LoadedFeature = core::ptr::null_mut::<LoadedFeature>();

    if !(*psc).GSUB_Table.is_null() || !(*psc).GPOS_Table.is_null() {
        let mut attempt: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
        let mut tags: OPENTYPE_TAG = 0;
        let mut language: OPENTYPE_TAG = 0;
        let mut script: OPENTYPE_TAG = 0x00000000 as OPENTYPE_TAG;
        let mut cTags: ::core::ffi::c_int = 0;

        loop {
            script = get_opentype_script(
                hdc,
                psa,
                psc,
                (attempt == 2 as ::core::ffi::c_int) as ::core::ffi::c_int,
            );
            if (*psc).userLang != 0 as OPENTYPE_TAG {
                language = (*psc).userLang;
            } else {
                language = MS_MAKE_TAG!(
                    'd' as ::core::ffi::c_char,
                    'f' as ::core::ffi::c_char,
                    'l' as ::core::ffi::c_char,
                    't' as ::core::ffi::c_char,
                );
            }
            attempt -= 1;

            OpenType_GetFontFeatureTags(
                psc,
                script,
                language,
                FALSE as ::core::ffi::c_int,
                MS_MAKE_TAG!(
                    *feat.offset(0 as isize),
                    *feat.offset(1 as isize),
                    *feat.offset(2 as isize),
                    *feat.offset(3 as isize),
                ),
                tableType,
                1 as ::core::ffi::c_int,
                core::ptr::addr_of_mut!(tags),
                core::ptr::addr_of_mut!(cTags),
                core::ptr::addr_of_mut!(feature),
            );
            // do { ... } while (attempt && !feature);
            if !(attempt != 0 && feature.is_null()) {
                break;
            }
        }

        /* try in the default (latin) table */
        if feature.is_null() {
            if script == 0 {
                script = MS_MAKE_TAG!(
                    'l' as ::core::ffi::c_char,
                    'a' as ::core::ffi::c_char,
                    't' as ::core::ffi::c_char,
                    'n' as ::core::ffi::c_char,
                );
            }
            OpenType_GetFontFeatureTags(
                psc,
                script,
                MS_MAKE_TAG!(
                    'd' as ::core::ffi::c_char,
                    'f' as ::core::ffi::c_char,
                    'l' as ::core::ffi::c_char,
                    't' as ::core::ffi::c_char,
                ),
                FALSE as ::core::ffi::c_int,
                MS_MAKE_TAG!(
                    *feat.offset(0 as isize),
                    *feat.offset(1 as isize),
                    *feat.offset(2 as isize),
                    *feat.offset(3 as isize),
                ),
                tableType,
                1 as ::core::ffi::c_int,
                core::ptr::addr_of_mut!(tags),
                core::ptr::addr_of_mut!(cTags),
                core::ptr::addr_of_mut!(feature),
            );
        }
    }

    TRACE!(
        "Feature %s located at %p\n",
        debugstr_an(feat, 4 as ::core::ffi::c_int),
        feature
    );
    return feature;
}

unsafe extern "C" fn apply_GSUB_feature_to_glyph(hdc: HDC, psa: *mut SCRIPT_ANALYSIS, psc: *mut ScriptCache, glyphs: *mut WORD, index: INT, write_dir: INT, glyph_count: *mut INT, feat: *const ::core::ffi::c_char) -> INT {
    let mut feature: *mut LoadedFeature = ::core::ptr::null_mut::<LoadedFeature>();
    feature = load_OT_feature(hdc, psa, psc, (FEATURE_GSUB_TABLE as i8), feat);
    if feature.is_null() {
        return GSUB_E_NOFEATURE;
    }
    return GSUB_apply_feature_all_lookups(
        (*psc).GSUB_Table,
        feature,
        glyphs,
        index as ::core::ffi::c_uint,
        write_dir as ::core::ffi::c_int,
        glyph_count as *mut ::core::ffi::c_int,
    ) as INT;
}

unsafe extern "C" fn load_gsub_table(mut hdc: HDC) -> *mut VOID {
    let mut GSUB_Table: *mut VOID = core::ptr::null_mut();
    let mut length: ::core::ffi::c_int = NtGdiGetFontData!(
        hdc,
        MS_MAKE_TAG!('G' as DWORD, 'S' as DWORD, 'U' as DWORD, 'B' as DWORD),
        0,
        core::ptr::null_mut(),
        0,
    ) as ::core::ffi::c_int;
    if length != GDI_ERROR as ::core::ffi::c_int {
        GSUB_Table = malloc(length as usize) as *mut VOID;
        NtGdiGetFontData!(
            hdc,
            MS_MAKE_TAG!('G' as DWORD, 'S' as DWORD, 'U' as DWORD, 'B' as DWORD),
            0,
            GSUB_Table as PVOID,
            length as DWORD,
        );
        WINE_TRACE!("Loaded GSUB table of %i bytes\n", length);
    }
    return GSUB_Table;
}

unsafe extern "C" fn load_gpos_table(mut hdc: HDC) -> *mut ::core::ffi::c_void {
    let mut GPOS_Table: *mut VOID = core::ptr::null_mut();
    let mut length: ::core::ffi::c_int = NtGdiGetFontData!(
        hdc,
        MS_MAKE_TAG!('G' as u8, 'P' as u8, 'O' as u8, 'S' as u8),
        0,
        core::ptr::null_mut::<::core::ffi::c_void>(),
        0,
    ) as ::core::ffi::c_int;
    if length != GDI_ERROR as ::core::ffi::c_int {
        GPOS_Table = malloc(length as usize) as *mut VOID;
        NtGdiGetFontData!(
            hdc,
            MS_MAKE_TAG!('G' as u8, 'P' as u8, 'O' as u8, 'S' as u8),
            0,
            GPOS_Table as *mut ::core::ffi::c_void,
            length as DWORD,
        );
        WINE_TRACE!("Loaded GPOS table of %i bytes\n", length);
    }
    return GPOS_Table as *mut ::core::ffi::c_void;
}

unsafe extern "C" fn load_gdef_table(hdc: HDC) -> *mut core::ffi::c_void {
    let mut GDEF_Table: *mut VOID = core::ptr::null_mut();
    let mut length: i32 = NtGdiGetFontData!(hdc, MS_MAKE_TAG!('G', 'D', 'E', 'F'), 0, core::ptr::null_mut(), 0) as i32;
    if length != GDI_ERROR as ::core::ffi::c_int {
        GDEF_Table = malloc(length as usize) as *mut VOID;
        NtGdiGetFontData!(hdc, MS_MAKE_TAG!('G', 'D', 'E', 'F'), 0, GDEF_Table as *mut core::ffi::c_void, length as u32);
    }
    return GDEF_Table as *mut core::ffi::c_void;
}

unsafe extern "C" fn load_ot_tables(hdc: HDC, psc: *mut ScriptCache) {
    if (*psc).GSUB_Table.is_null() {
        (*psc).GSUB_Table = load_gsub_table(hdc);
    }
    if (*psc).GPOS_Table.is_null() {
        (*psc).GPOS_Table = load_gpos_table(hdc);
    }
    if (*psc).GDEF_Table.is_null() {
        (*psc).GDEF_Table = load_gdef_table(hdc);
    }
}

#[no_mangle]
pub unsafe extern "C" fn SHAPE_does_GSUB_feature_apply_to_chars(hdc: HDC, psa: *mut SCRIPT_ANALYSIS, psc: *mut ScriptCache, chars: *const WCHAR, write_dir: i32, count: i32, feature: *const i8) -> INT {
    let mut glyphs: *mut WORD = core::ptr::null_mut();
    let mut glyph_count: INT = count;
    let mut rc: INT;
    glyphs = calloc((count as usize) as _, ((2 as usize).wrapping_mul(core::mem::size_of::<WORD>())) as _) as *mut WORD;
    NtGdiGetGlyphIndicesW!(hdc, chars, count, glyphs, 0);
    rc = apply_GSUB_feature_to_glyph(hdc, psa, psc, glyphs, 0, write_dir, core::ptr::addr_of_mut!(glyph_count), feature);
    if rc > GSUB_E_NOGLYPH {
        rc = count - glyph_count;
    } else {
        rc = 0;
    }

    free(glyphs as *mut core::ffi::c_void);
    return rc;
}

unsafe extern "C" fn UpdateClustersFromGlyphProp(
    cGlyphs: ::core::ffi::c_int,
    cChars: ::core::ffi::c_int,
    mut pwLogClust: *mut WORD,
    mut pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < cGlyphs {
        if (*pGlyphProp.offset(i as isize)).sva.fClusterStart() == 0 {
            let mut j: ::core::ffi::c_int = 0;
            j = 0 as ::core::ffi::c_int;
            while j < cChars {
                if *pwLogClust.offset(j as isize) as ::core::ffi::c_int == i {
                    let mut k: ::core::ffi::c_int = j;
                    while k >= 0 as ::core::ffi::c_int
                        && k < cChars
                        && (*pGlyphProp.offset(*pwLogClust.offset(k as isize) as isize))
                            .sva
                            .fClusterStart()
                            == 0
                    {
                        k -= 1 as ::core::ffi::c_int;
                    }
                    if k >= 0 as ::core::ffi::c_int
                        && k < cChars
                        && (*pGlyphProp.offset(*pwLogClust.offset(k as isize) as isize))
                            .sva
                            .fClusterStart() as ::core::ffi::c_int
                            != 0
                    {
                        *pwLogClust.offset(j as isize) = *pwLogClust.offset(k as isize);
                    }
                }
                j += 1;
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn UpdateClusters(
    mut nextIndex: i32,
    mut changeCount: i32,
    mut write_dir: i32,
    mut chars: i32,
    mut pwLogClust: *mut WORD,
) {
    if changeCount == 0 {
        return;
    } else {
        let mut cluster_dir: i32 = if (*pwLogClust.offset(0 as isize) as i32)
            < (*pwLogClust.offset((chars - 1) as isize) as i32)
        {
            1
        } else {
            -1
        };
        let mut i: i32;
        let mut target_glyph: i32 = nextIndex - write_dir;
        let mut target_index: i32 = -1;
        let mut replacing_glyph: i32 = -1;
        let mut changed: i32 = 0;

        if changeCount > 0 {
            if write_dir > 0 {
                target_glyph = nextIndex - changeCount;
            } else {
                target_glyph = nextIndex + (changeCount + 1);
            }
        }

        target_index = USP10_FindGlyphInLogClust(pwLogClust, chars, target_glyph as WORD);
        if target_index == -1 {
            ERR!("Unable to find target glyph\n");
            return;
        }

        if changeCount < 0 {
            /* merge glyphs */
            i = target_index;
            while i < chars && i >= 0 {
                if !(*pwLogClust.offset(i as isize) as i32 == target_glyph) {
                    if *pwLogClust.offset(i as isize) as i32 == replacing_glyph {
                        *pwLogClust.offset(i as isize) = target_glyph as WORD;
                    } else {
                        changed -= 1;
                        if !(changed >= changeCount) {
                            break;
                        }
                        replacing_glyph = *pwLogClust.offset(i as isize) as i32;
                        *pwLogClust.offset(i as isize) = target_glyph as WORD;
                    }
                }
                i += cluster_dir;
            }

            /* renumber trailing indices */
            i = target_index;
            while i < chars && i >= 0 {
                if *pwLogClust.offset(i as isize) as i32 != target_glyph {
                    let fresh33 = &mut *pwLogClust.offset(i as isize);
                    *fresh33 = (*fresh33 as i32 + changeCount) as WORD;
                }
                i += cluster_dir;
            }
        } else {
            i = target_index;
            while i < chars && i >= 0 {
                let fresh34 = &mut *pwLogClust.offset(i as isize);
                *fresh34 = (*fresh34 as i32 + changeCount) as WORD;
                i += cluster_dir;
            }
        }
    }
}

unsafe extern "C" fn apply_GSUB_feature(
    mut hdc: HDC,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut psc: *mut ScriptCache,
    mut pwOutGlyphs: *mut WORD,
    mut write_dir: INT,
    mut pcGlyphs: *mut INT,
    mut cChars: INT,
    mut feat: *const core::ffi::c_char,
    mut pwLogClust: *mut WORD,
) -> INT {
    if !(*psc).GSUB_Table.is_null() {
        let mut feature: *mut LoadedFeature = core::ptr::null_mut::<LoadedFeature>();
        let mut lookup_index: INT = 0;
        feature = load_OT_feature(
            hdc,
            psa,
            psc,
            FEATURE_GSUB_TABLE as core::ffi::c_char,
            feat,
        );
        if feature.is_null() {
            return GSUB_E_NOFEATURE;
        }
        TRACE!(
            "applying feature %s: %i lookups\n",
            debugstr_an(feat, 4),
            (*feature).lookup_count
        );
        lookup_index = 0;
        while lookup_index < (*feature).lookup_count {
            let mut i: INT = 0;
            if write_dir > 0 {
                i = 0;
            } else {
                i = *pcGlyphs - 1;
            }
            TRACE!("applying lookup (%i/%i)\n", lookup_index, (*feature).lookup_count);
            while i < *pcGlyphs && i >= 0 {
                let mut nextIndex: INT = 0;
                let mut prevCount: INT = *pcGlyphs;
                nextIndex = OpenType_apply_GSUB_lookup(
                    (*psc).GSUB_Table,
                    *(*feature).lookups.offset(lookup_index as isize) as core::ffi::c_uint,
                    pwOutGlyphs,
                    i as core::ffi::c_uint,
                    write_dir,
                    pcGlyphs as *mut core::ffi::c_int,
                ) as INT;
                if *pcGlyphs != prevCount {
                    UpdateClusters(
                        nextIndex as core::ffi::c_int,
                        *pcGlyphs - prevCount,
                        write_dir,
                        cChars,
                        pwLogClust,
                    );
                    i = nextIndex;
                } else {
                    i += write_dir;
                }
            }
            lookup_index += 1;
        }
        return *pcGlyphs;
    }
    return GSUB_E_NOFEATURE;
}

unsafe extern "C" fn GPOS_apply_feature(
    mut psc: *const ScriptCache,
    mut otm: *const OUTLINETEXTMETRICW,
    mut logfont: *const LOGFONTW,
    mut analysis: *const SCRIPT_ANALYSIS,
    mut advance: *mut ::core::ffi::c_int,
    mut feature: *const LoadedFeature,
    mut glyphs: *const WORD,
    mut glyph_count: ::core::ffi::c_int,
    mut goffset: *mut GOFFSET,
) {
    let mut dir: ::core::ffi::c_int = if (*analysis).fLogicalOrder() as ::core::ffi::c_int != 0
        && (*analysis).fRTL() as ::core::ffi::c_int != 0
    {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
    let mut start_idx: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    WINE_TRACE!("%i lookups\n", (*feature).lookup_count);
    start_idx = (if dir < 0 as ::core::ffi::c_int {
        glyph_count - 1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < (*feature).lookup_count as ::core::ffi::c_uint {
        j = 0 as ::core::ffi::c_uint;
        while j < glyph_count as ::core::ffi::c_uint {
            j = j.wrapping_add(OpenType_apply_GPOS_lookup(
                psc,
                otm,
                logfont,
                analysis,
                advance,
                *(*feature).lookups.offset(i as isize) as ::core::ffi::c_uint,
                glyphs,
                start_idx.wrapping_add((dir as ::core::ffi::c_uint).wrapping_mul(j)),
                glyph_count as ::core::ffi::c_uint,
                goffset,
            ));
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn get_GSUB_Indic2(psa: *mut SCRIPT_ANALYSIS, psc: *mut ScriptCache) -> BOOL {
    let mut tag: OPENTYPE_TAG = 0;
    let mut hr: HRESULT = 0;
    let mut count: core::ffi::c_int = 0;

    hr = OpenType_GetFontScriptTags(
        psc,
        ShapingData[(*psa).eScript() as usize].newOtTag,
        1,
        core::ptr::addr_of_mut!(tag),
        core::ptr::addr_of_mut!(count),
    );

    return (hr >= 0) as BOOL;
}

unsafe extern "C" fn insert_glyph(pwGlyphs: *mut WORD, pcGlyphs: *mut INT, cChars: INT, write_dir: INT, glyph: WORD, index: INT, pwLogClust: *mut WORD, maxGlyphs: INT) -> HRESULT {
    let mut i: INT;
    if *pcGlyphs >= maxGlyphs {
        return E_OUTOFMEMORY;
    }
    i = *pcGlyphs - 1;
    while i >= index {
        *pwGlyphs.offset((i + 1) as isize) = *pwGlyphs.offset(i as isize);
        i -= 1;
    }
    *pwGlyphs.offset(index as isize) = glyph;
    *pcGlyphs = *pcGlyphs + 1;
    if write_dir < 0 {
        UpdateClusters(index - 3, 1, write_dir, cChars, pwLogClust);
    } else {
        UpdateClusters(index, 1, write_dir, cChars, pwLogClust);
    }
    return S_OK;
}

unsafe extern "C" fn mark_invalid_combinations(hdc: HDC, pwcChars: *const WCHAR, cChars: INT, pwGlyphs: *mut WORD, pcGlyphs: *mut INT, write_dir: INT, pwLogClust: *mut WORD, maxGlyphs: INT, lex: combining_lexical_function) -> HRESULT {
    let mut context_type: *mut CHAR = core::ptr::null_mut();
    let mut i: INT;
    let mut g: INT;
    let mut invalid: WCHAR = 0x25cc;
    let mut invalid_glyph: WORD = 0;
    let mut hr: HRESULT = S_OK;

    context_type = malloc(cChars as usize) as *mut CHAR;

    /* Mark invalid combinations */
    i = 0;
    while i < cChars {
        *context_type.offset(i as isize) = (lex.unwrap_unchecked())(*pwcChars.offset(i as isize)) as CHAR;
        i += 1;
    }

    NtGdiGetGlyphIndicesW!(hdc, core::ptr::addr_of_mut!(invalid), 1, core::ptr::addr_of_mut!(invalid_glyph), 0);
    i = 1;
    g = 1;
    while i < cChars - 1 {
        if (*context_type.offset(i as isize) as INT) != 0
            && (*context_type.offset((i + write_dir) as isize) as INT) == (*context_type.offset(i as isize) as INT)
        {
            hr = insert_glyph(pwGlyphs, pcGlyphs, cChars, write_dir, invalid_glyph, g, pwLogClust, maxGlyphs);
            if hr < 0 {
                break;
            }
            g += 1;
        }
        i += 1;
        g += 1;
    }

    free(context_type as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn ContextualShape_Control(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut i: INT;
    i = 0;
    while i < cChars {
        let c: INT = *pwcChars.offset(i as isize) as INT;
        match c {
            x if x == 0x000A || x == 0x000D => {
                *pwOutGlyphs.offset(i as isize) = (*psc).sfp.wgBlank;
            }
            _ => {
                if c < 0x1C {
                    *pwOutGlyphs.offset(i as isize) = (*psc).sfp.wgDefault;
                } else {
                    *pwOutGlyphs.offset(i as isize) = (*psc).sfp.wgBlank;
                }
            }
        }
        i += 1;
    }
    return S_OK;
}

unsafe extern "C" fn neighbour_char(mut i: ::core::ffi::c_int, mut delta: ::core::ffi::c_int, mut chars: *const WCHAR, mut cchLen: INT) -> WCHAR {
    if i + delta < 0 {
        return 0;
    }
    if i + delta >= cchLen {
        return 0;
    }
    i += delta;
    return *chars.offset(i as isize);
}

unsafe extern "C" fn neighbour_joining_type(
    mut i: ::core::ffi::c_int,
    mut delta: ::core::ffi::c_int,
    mut context_type: *const CHAR,
    mut cchLen: INT,
    mut psa: *mut SCRIPT_ANALYSIS,
) -> CHAR {
    if i + delta < 0 as ::core::ffi::c_int {
        if (*psa).fLinkBefore() != 0 {
            return jtR as ::core::ffi::c_int as CHAR;
        } else {
            return jtU as ::core::ffi::c_int as CHAR;
        }
    }
    if i + delta >= cchLen {
        if (*psa).fLinkAfter() != 0 {
            return jtL as ::core::ffi::c_int as CHAR;
        } else {
            return jtU as ::core::ffi::c_int as CHAR;
        }
    }
    i += delta;
    if *context_type.offset(i as isize) as ::core::ffi::c_int == jtT as ::core::ffi::c_int {
        return neighbour_joining_type(i, delta, context_type, cchLen, psa);
    } else {
        return *context_type.offset(i as isize);
    };
}

unsafe extern "C" fn right_join_causing(joining_type: CHAR) -> BOOL {
    return (joining_type as i32 == jtL as i32 || joining_type as i32 == jtD as i32) as i32;
}

unsafe extern "C" fn left_join_causing(joining_type: CHAR) -> BOOL {
    return (joining_type as ::core::ffi::c_int == jtR as ::core::ffi::c_int
        || joining_type as ::core::ffi::c_int == jtD as ::core::ffi::c_int) as BOOL;
}

unsafe extern "C" fn word_break_causing(chr: WCHAR) -> BOOL {
    return (chr == 0 || chr == 0x20) as BOOL;
}

unsafe extern "C" fn combining_lexical_Arabic(mut c: WCHAR) -> ::core::ffi::c_int {
    #[allow(non_upper_case_globals)]
    const Arab_Norm: ::core::ffi::c_int = 0;
    #[allow(non_upper_case_globals)]
    const Arab_DIAC1: ::core::ffi::c_int = Arab_Norm + 1;
    #[allow(non_upper_case_globals)]
    const Arab_DIAC2: ::core::ffi::c_int = Arab_Norm + 2;
    #[allow(non_upper_case_globals)]
    const Arab_DIAC3: ::core::ffi::c_int = Arab_Norm + 3;
    #[allow(non_upper_case_globals)]
    const Arab_DIAC4: ::core::ffi::c_int = Arab_Norm + 4;
    #[allow(non_upper_case_globals)]
    const Arab_DIAC5: ::core::ffi::c_int = Arab_Norm + 5;
    #[allow(non_upper_case_globals)]
    const Arab_DIAC6: ::core::ffi::c_int = Arab_Norm + 6;
    #[allow(non_upper_case_globals)]
    const Arab_DIAC7: ::core::ffi::c_int = Arab_Norm + 7;
    #[allow(non_upper_case_globals)]
    const Arab_DIAC8: ::core::ffi::c_int = Arab_Norm + 8;

    let cv: ::core::ffi::c_int = c as ::core::ffi::c_int;

    if cv == 0x064B
        || cv == 0x064C
        || cv == 0x064E
        || cv == 0x064F
        || cv == 0x0652
        || cv == 0x0657
        || cv == 0x0658
        || cv == 0x06E1
    {
        return Arab_DIAC1;
    }
    if cv == 0x064D
        || cv == 0x0650
        || cv == 0x0656
    {
        return Arab_DIAC2;
    }
    if cv == 0x0651 {
        return Arab_DIAC3;
    }
    if cv == 0x0610
        || cv == 0x0611
        || cv == 0x0612
        || cv == 0x0613
        || cv == 0x0614
        || cv == 0x0659
        || cv == 0x06D6
        || cv == 0x06DC
        || cv == 0x06DF
        || cv == 0x06E0
        || cv == 0x06E2
        || cv == 0x06E4
        || cv == 0x06E7
        || cv == 0x06E8
        || cv == 0x06EB
        || cv == 0x06EC
    {
        return Arab_DIAC4;
    }
    if cv == 0x06E3
        || cv == 0x06EA
        || cv == 0x06ED
    {
        return Arab_DIAC5;
    }
    if cv == 0x0670 {
        return Arab_DIAC6;
    }
    if cv == 0x0653 {
        return Arab_DIAC7;
    }
    if cv == 0x0655 || cv == 0x0654 {
        return Arab_DIAC8;
    }
    return Arab_Norm;
}

unsafe extern "C" fn ContextualShape_Arabic(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut context_type: *mut CHAR = core::ptr::null_mut();
    let mut context_shape: *mut INT = core::ptr::null_mut();
    let mut dirR: INT = 0;
    let mut dirL: INT = 0;
    let mut i: INT = 0;
    let mut char_index: INT = 0;
    let mut glyph_index: INT = 0;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    if (*psa).fLogicalOrder() as INT != 0 && (*psa).fRTL() as INT != 0 {
        dirR = -1;
        dirL = 1;
    } else {
        dirR = 1;
        dirL = -1;
    }

    load_ot_tables(hdc, psc);

    context_type = malloc(cChars as usize) as *mut CHAR;
    context_shape = malloc((cChars as usize).wrapping_mul(core::mem::size_of::<INT>())) as *mut INT;

    i = 0;
    while i < cChars {
        *context_type.offset(i as isize) = get_table_entry_16(
            core::ptr::addr_of!(wine_shaping_table) as *const u16,
            *pwcChars.offset(i as isize),
        ) as CHAR;
        i += 1;
    }

    i = 0;
    while i < cChars {
        if *context_type.offset(i as isize) as INT == jtR as INT
            && right_join_causing(neighbour_joining_type(i, dirR, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xr as INT;
        } else if *context_type.offset(i as isize) as INT == jtL as INT
            && left_join_causing(neighbour_joining_type(i, dirL, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xl as INT;
        } else if *context_type.offset(i as isize) as INT == jtD as INT
            && left_join_causing(neighbour_joining_type(i, dirL, context_type, cChars, psa)) != 0
            && right_join_causing(neighbour_joining_type(i, dirR, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xm as INT;
        } else if *context_type.offset(i as isize) as INT == jtD as INT
            && right_join_causing(neighbour_joining_type(i, dirR, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xr as INT;
        } else if *context_type.offset(i as isize) as INT == jtD as INT
            && left_join_causing(neighbour_joining_type(i, dirL, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xl as INT;
        } else {
            *context_shape.offset(i as isize) = Xn as INT;
        }
        i += 1;
    }

    /* Contextual Shaping */
    if dirL > 0 {
        glyph_index = 0;
        char_index = glyph_index;
    } else {
        glyph_index = cChars - 1;
        char_index = glyph_index;
    }

    while char_index < cChars && char_index >= 0 {
        let mut shaped: BOOL = (FALSE as i32);

        if !(*psc).GSUB_Table.is_null() {
            let mut nextIndex: INT = 0;
            let mut offset: INT = 0;
            let mut prevCount: INT = *pcGlyphs;

            /* Apply CCMP first */
            apply_GSUB_feature_to_glyph(hdc, psa, psc, pwOutGlyphs, glyph_index, dirL, pcGlyphs, b"ccmp\0".as_ptr() as *const core::ffi::c_char);

            if prevCount != *pcGlyphs {
                offset = *pcGlyphs - prevCount;
                if dirL < 0 {
                    glyph_index -= offset * dirL;
                }
            }

            /* Apply the contextual feature */
            nextIndex = apply_GSUB_feature_to_glyph(hdc, psa, psc, pwOutGlyphs, glyph_index, dirL, pcGlyphs, contextual_features[*context_shape.offset(char_index as isize) as usize]);

            if nextIndex > GSUB_E_NOGLYPH {
                UpdateClusters(glyph_index, *pcGlyphs - prevCount, dirL, cChars, pwLogClust);
                char_index += dirL;
                if offset == 0 {
                    glyph_index = nextIndex;
                } else {
                    offset = *pcGlyphs - prevCount;
                    glyph_index += dirL * (offset + 1);
                }
                shaped = (TRUE as i32);
            } else if nextIndex == GSUB_E_NOGLYPH {
                char_index += dirL;
                glyph_index += dirL;
                shaped = (TRUE as i32);
            }
        }

        if shaped == 0 {
            if *context_shape.offset(char_index as isize) == Xn as INT {
                let mut newGlyph: WORD = *pwOutGlyphs.offset(glyph_index as isize);
                if (*pwcChars.offset(char_index as isize) as INT) >= FIRST_ARABIC_CHAR
                    && (*pwcChars.offset(char_index as isize) as INT) <= LAST_ARABIC_CHAR
                {
                    /* fall back to presentation form B */
                    let mut context_char: WCHAR = wine_shaping_forms
                        [((*pwcChars.offset(char_index as isize) as INT) - FIRST_ARABIC_CHAR) as usize]
                        [*context_shape.offset(char_index as isize) as usize];
                    if (context_char as INT) != (*pwcChars.offset(char_index as isize) as INT)
                        && NtGdiGetGlyphIndicesW!(
                            hdc,
                            core::ptr::addr_of_mut!(context_char) as LPCWSTR,
                            1,
                            core::ptr::addr_of_mut!(newGlyph),
                            0,
                        ) != GDI_ERROR
                        && (newGlyph as INT) != 0x0000
                    {
                        *pwOutGlyphs.offset(glyph_index as isize) = newGlyph;
                    }
                }
            }
            char_index += dirL;
            glyph_index += dirL;
        }
    }

    free(context_shape as *mut core::ffi::c_void);
    free(context_type as *mut core::ffi::c_void);

    return mark_invalid_combinations(
        hdc,
        pwcChars,
        cChars,
        pwOutGlyphs,
        pcGlyphs,
        dirL,
        pwLogClust,
        cMaxGlyphs,
        Some(combining_lexical_Arabic as unsafe extern "C" fn(WCHAR) -> INT),
    );
}

unsafe extern "C" fn combining_lexical_Hebrew(c: WCHAR) -> ::core::ffi::c_int {
    const Hebr_Norm: ::core::ffi::c_int = 0;
    const Hebr_DIAC: ::core::ffi::c_int = 0 + 1;
    const Hebr_CANT1: ::core::ffi::c_int = 0 + 2;
    const Hebr_CANT2: ::core::ffi::c_int = 0 + 3;
    const Hebr_CANT3: ::core::ffi::c_int = 0 + 4;
    const Hebr_CANT4: ::core::ffi::c_int = 0 + 5;
    const Hebr_CANT5: ::core::ffi::c_int = 0 + 6;
    const Hebr_CANT6: ::core::ffi::c_int = 0 + 7;
    const Hebr_CANT7: ::core::ffi::c_int = 0 + 8;
    const Hebr_CANT8: ::core::ffi::c_int = 0 + 9;
    const Hebr_CANT9: ::core::ffi::c_int = 0 + 10;
    const Hebr_CANT10: ::core::ffi::c_int = 0 + 11;
    const Hebr_DAGESH: ::core::ffi::c_int = 0 + 12;
    const Hebr_DOTABV: ::core::ffi::c_int = 0 + 13;
    const Hebr_HOLAM: ::core::ffi::c_int = 0 + 14;
    const Hebr_METEG: ::core::ffi::c_int = 0 + 15;
    const Hebr_PATAH: ::core::ffi::c_int = 0 + 16;
    const Hebr_QAMATS: ::core::ffi::c_int = 0 + 17;
    const Hebr_RAFE: ::core::ffi::c_int = 0 + 18;
    const Hebr_SHINSIN: ::core::ffi::c_int = 0 + 19;

    match c as ::core::ffi::c_int {
        0x05B0
        | 0x05B1
        | 0x05B2
        | 0x05B3
        | 0x05B4
        | 0x05B5
        | 0x05B6
        | 0x05BB => {
            return Hebr_DIAC;
        }
        0x0599
        | 0x05A1
        | 0x05A9
        | 0x05AE => return Hebr_CANT1,
        0x0597
        | 0x05A8
        | 0x05AC => return Hebr_CANT2,
        0x0592
        | 0x0593
        | 0x0594
        | 0x0595
        | 0x05A7
        | 0x05AB => {
            return Hebr_CANT3;
        }
        0x0598
        | 0x059C
        | 0x059E
        | 0x059F => return Hebr_CANT4,
        0x059D
        | 0x05A0 => return Hebr_CANT5,
        0x059B
        | 0x05A5 => return Hebr_CANT6,
        0x0591
        | 0x05A3
        | 0x05A6 => return Hebr_CANT7,
        0x0596
        | 0x05A4
        | 0x05AA => return Hebr_CANT8,
        0x059A
        | 0x05AD => return Hebr_CANT9,
        0x05AF => return Hebr_CANT10,
        0x05BC => return Hebr_DAGESH,
        0x05C4 => return Hebr_DOTABV,
        0x05B9 => return Hebr_HOLAM,
        0x05BD => return Hebr_METEG,
        0x05B7 => return Hebr_PATAH,
        0x05B8 => return Hebr_QAMATS,
        0x05BF => return Hebr_RAFE,
        0x05C1
        | 0x05C2 => return Hebr_SHINSIN,
        _ => return Hebr_Norm,
    }
}

unsafe extern "C" fn ContextualShape_Hebrew(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwcChars: *mut WCHAR,
    mut cChars: INT,
    mut pwOutGlyphs: *mut WORD,
    mut pcGlyphs: *mut INT,
    mut cMaxGlyphs: INT,
    mut pwLogClust: *mut WORD,
) -> HRESULT {
    let mut dirL: INT = 0;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    if (*psa).fLogicalOrder() == 0 && (*psa).fRTL() as i32 != 0 {
        dirL = -1;
    } else {
        dirL = 1;
    }

    return mark_invalid_combinations(
        hdc,
        pwcChars,
        cChars,
        pwOutGlyphs,
        pcGlyphs,
        dirL,
        pwLogClust,
        cMaxGlyphs,
        Some(combining_lexical_Hebrew as unsafe extern "C" fn(WCHAR) -> i32),
    );
}

unsafe extern "C" fn combining_lexical_Syriac(c: WCHAR) -> ::core::ffi::c_int {
    const Syriac_Norm: ::core::ffi::c_int = 0;
    const Syriac_DIAC1: ::core::ffi::c_int = Syriac_Norm + 1;
    const Syriac_DIAC2: ::core::ffi::c_int = Syriac_Norm + 2;
    const Syriac_DIAC3: ::core::ffi::c_int = Syriac_Norm + 3;
    const Syriac_DIAC4: ::core::ffi::c_int = Syriac_Norm + 4;
    const Syriac_DIAC5: ::core::ffi::c_int = Syriac_Norm + 5;
    const Syriac_DIAC6: ::core::ffi::c_int = Syriac_Norm + 6;
    const Syriac_DIAC7: ::core::ffi::c_int = Syriac_Norm + 7;
    const Syriac_DIAC8: ::core::ffi::c_int = Syriac_Norm + 8;
    const Syriac_DIAC9: ::core::ffi::c_int = Syriac_Norm + 9;
    const Syriac_DIAC10: ::core::ffi::c_int = Syriac_Norm + 10;
    const Syriac_DIAC11: ::core::ffi::c_int = Syriac_Norm + 11;
    const Syriac_DIAC12: ::core::ffi::c_int = Syriac_Norm + 12;
    const Syriac_DIAC13: ::core::ffi::c_int = Syriac_Norm + 13;
    const Syriac_DIAC14: ::core::ffi::c_int = Syriac_Norm + 14;
    const Syriac_DIAC15: ::core::ffi::c_int = Syriac_Norm + 15;
    const Syriac_DIAC16: ::core::ffi::c_int = Syriac_Norm + 16;
    const Syriac_DIAC17: ::core::ffi::c_int = Syriac_Norm + 17;

    match c as ::core::ffi::c_int {
        0x730 | 0x733 | 0x736 | 0x73A | 0x73D => return Syriac_DIAC1,
        0x731 | 0x734 | 0x737 | 0x73B | 0x73E => return Syriac_DIAC2,
        0x740 | 0x749 | 0x74A => return Syriac_DIAC3,
        0x732 | 0x735 | 0x73F => return Syriac_DIAC4,
        0x738 | 0x739 | 0x73C => return Syriac_DIAC5,
        0x741 | 0x30A => return Syriac_DIAC6,
        0x742 | 0x325 => return Syriac_DIAC7,
        0x747 | 0x303 => return Syriac_DIAC8,
        0x748 | 0x32D | 0x32E | 0x330 | 0x331 => return Syriac_DIAC9,
        0x308 => return Syriac_DIAC10,
        0x304 => return Syriac_DIAC11,
        0x307 => return Syriac_DIAC12,
        0x323 => return Syriac_DIAC13,
        0x743 => return Syriac_DIAC14,
        0x744 => return Syriac_DIAC15,
        0x745 => return Syriac_DIAC16,
        0x746 => return Syriac_DIAC17,
        _ => return Syriac_Norm,
    }
}

unsafe extern "C" fn ContextualShape_Syriac(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut context_type: *mut CHAR = core::ptr::null_mut::<CHAR>();
    let mut context_shape: *mut INT = core::ptr::null_mut::<INT>();
    let mut dirR: INT = 0;
    let mut dirL: INT = 0;
    let mut i: INT;
    let mut char_index: INT;
    let mut glyph_index: INT;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    if (*psa).fLogicalOrder() == 0 && (*psa).fRTL() as INT != 0 {
        dirR = 1;
        dirL = -1;
    } else {
        dirR = -1;
        dirL = 1;
    }

    load_ot_tables(hdc, psc);

    if (*psc).GSUB_Table.is_null() {
        return E_INVALIDARG;
    }

    context_type = malloc(cChars as usize) as *mut CHAR;
    context_shape = malloc((cChars as usize).wrapping_mul(core::mem::size_of::<INT>())) as *mut INT;

    i = 0;
    while i < cChars {
        *context_type.offset(i as isize) = get_table_entry_16(
            core::ptr::addr_of!(wine_shaping_table) as *const u16,
            *pwcChars.offset(i as isize),
        ) as CHAR;
        i += 1;
    }

    i = 0;
    while i < cChars {
        if *pwcChars.offset(i as isize) == (ALAPH as u16) {
            let mut rchar: WCHAR = neighbour_char(i, dirR, pwcChars, cChars);

            if left_join_causing(neighbour_joining_type(i, dirR, context_type, cChars, psa)) != 0
                && word_break_causing(neighbour_char(i, dirL, pwcChars, cChars)) != 0
            {
                *context_shape.offset(i as isize) = Afj as INT;
            } else if rchar != (DALATH as WCHAR)
                && rchar != (RISH as WCHAR)
                && left_join_causing(neighbour_joining_type(i, dirR, context_type, cChars, psa)) == 0
                && word_break_causing(neighbour_char(i, dirL, pwcChars, cChars)) != 0
            {
                *context_shape.offset(i as isize) = Afn as INT;
            } else if (rchar == (DALATH as WCHAR) || rchar == (RISH as WCHAR))
                && word_break_causing(neighbour_char(i, dirL, pwcChars, cChars)) != 0
            {
                *context_shape.offset(i as isize) = Afx as INT;
            } else {
                *context_shape.offset(i as isize) = Xn as INT;
            }
        } else if *context_type.offset(i as isize) as INT == jtR as INT
            && right_join_causing(neighbour_joining_type(i, dirR, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xr as INT;
        } else if *context_type.offset(i as isize) as INT == jtL as INT
            && left_join_causing(neighbour_joining_type(i, dirL, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xl as INT;
        } else if *context_type.offset(i as isize) as INT == jtD as INT
            && left_join_causing(neighbour_joining_type(i, dirL, context_type, cChars, psa)) != 0
            && right_join_causing(neighbour_joining_type(i, dirR, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xm as INT;
        } else if *context_type.offset(i as isize) as INT == jtD as INT
            && right_join_causing(neighbour_joining_type(i, dirR, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xr as INT;
        } else if *context_type.offset(i as isize) as INT == jtD as INT
            && left_join_causing(neighbour_joining_type(i, dirL, context_type, cChars, psa)) != 0
        {
            *context_shape.offset(i as isize) = Xl as INT;
        } else {
            *context_shape.offset(i as isize) = Xn as INT;
        }
        i += 1;
    }

    /* Contextual Shaping */
    if dirL > 0 {
        glyph_index = 0;
        char_index = glyph_index;
    } else {
        glyph_index = cChars - 1;
        char_index = glyph_index;
    }

    while char_index < cChars && char_index >= 0 {
        let mut nextIndex: INT;
        let mut offset: INT = 0;
        let prevCount: INT = *pcGlyphs;

        /* Apply CCMP first */
        apply_GSUB_feature_to_glyph(hdc, psa, psc, pwOutGlyphs, glyph_index, dirL, pcGlyphs, b"ccmp\0".as_ptr() as *const core::ffi::c_char);

        if prevCount != *pcGlyphs {
            offset = *pcGlyphs - prevCount;
            if dirL < 0 {
                glyph_index -= offset * dirL;
            }
        }

        /* Apply the contextual feature */
        nextIndex = apply_GSUB_feature_to_glyph(hdc, psa, psc, pwOutGlyphs, glyph_index, dirL, pcGlyphs, contextual_features[*context_shape.offset(char_index as isize) as usize]);
        if nextIndex > GSUB_E_NOGLYPH {
            UpdateClusters(nextIndex, *pcGlyphs - prevCount, dirL, cChars, pwLogClust);
            char_index += dirL;
            if offset == 0 {
                glyph_index = nextIndex;
            } else {
                offset = *pcGlyphs - prevCount;
                glyph_index += dirL * (offset + 1);
            }
        } else {
            char_index += dirL;
            glyph_index += dirL;
        }
    }

    free(context_shape as *mut core::ffi::c_void);
    free(context_type as *mut core::ffi::c_void);

    return mark_invalid_combinations(hdc, pwcChars, cChars, pwOutGlyphs, pcGlyphs, dirL, pwLogClust, cMaxGlyphs, Some(combining_lexical_Syriac as unsafe extern "C" fn(WCHAR) -> INT));
}

unsafe extern "C" fn combining_lexical_Thaana(mut c: WCHAR) -> ::core::ffi::c_int {
    const Thaana_Norm: ::core::ffi::c_int = 0;
    const Thaana_FILI: ::core::ffi::c_int = Thaana_Norm + 1;

    match c as ::core::ffi::c_int {
        0x7A6
        | 0x7A7
        | 0x7A8
        | 0x7A9
        | 0x7AA
        | 0x7AB
        | 0x7AC
        | 0x7AD
        | 0x7AE
        | 0x7AF => {
            return Thaana_FILI;
        }
        _ => return Thaana_Norm,
    }
}

unsafe extern "C" fn ContextualShape_Thaana(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut dirL: INT;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    if (*psa).fLogicalOrder() == 0 && (*psa).fRTL() != 0 {
        dirL = -1;
    } else {
        dirL = 1;
    }

    return mark_invalid_combinations(hdc, pwcChars, cChars, pwOutGlyphs, pcGlyphs, dirL, pwLogClust, cMaxGlyphs, Some(combining_lexical_Thaana as unsafe extern "C" fn(WCHAR) -> INT));
}

unsafe extern "C" fn ContextualShape_Phags_pa(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut context_shape: *mut INT = core::ptr::null_mut();
    let mut dirR: INT = 0;
    let mut dirL: INT = 0;
    let mut i: i32;
    let mut char_index: i32;
    let mut glyph_index: i32;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    if (*psa).fLogicalOrder() == 0 && (*psa).fRTL() as i32 != 0 {
        dirR = 1 as INT;
        dirL = -(1 as INT);
    } else {
        dirR = -(1 as INT);
        dirL = 1 as INT;
    }

    load_ot_tables(hdc, psc);

    if (*psc).GSUB_Table.is_null() {
        return E_INVALIDARG;
    }

    context_shape = malloc((cChars as usize).wrapping_mul(core::mem::size_of::<INT>())) as *mut INT;

    i = 0 as i32;
    while i < cChars {
        if *pwcChars.offset(i as isize) as INT >= phags_pa_START as INT
            && *pwcChars.offset(i as isize) as INT <= phags_pa_END as INT
        {
            let rchar: WCHAR = neighbour_char(i, dirR, pwcChars, cChars);
            let lchar: WCHAR = neighbour_char(i, dirL, pwcChars, cChars);
            let jrchar: BOOL = ((rchar as INT) != phags_pa_CANDRABINDU as INT
                && rchar as INT >= phags_pa_START as INT
                && rchar as INT <= phags_pa_END as INT) as BOOL;
            let jlchar: BOOL = ((lchar as INT) != phags_pa_CANDRABINDU as INT
                && lchar as INT >= phags_pa_START as INT
                && lchar as INT <= phags_pa_END as INT) as BOOL;

            if jrchar != 0 && jlchar != 0 {
                *context_shape.offset(i as isize) = Xm as INT;
            } else if jrchar != 0 {
                *context_shape.offset(i as isize) = Xr as INT;
            } else if jlchar != 0 {
                *context_shape.offset(i as isize) = Xl as INT;
            } else {
                *context_shape.offset(i as isize) = Xn as INT;
            }
        } else {
            *context_shape.offset(i as isize) = -(1 as INT);
        }
        i += 1;
    }

    /* Contextual Shaping */
    if dirL > 0 as INT {
        char_index = 0 as i32;
        glyph_index = char_index;
    } else {
        char_index = cChars - 1 as i32;
        glyph_index = char_index;
    }

    while char_index < cChars && char_index >= 0 as i32 {
        if *context_shape.offset(char_index as isize) >= 0 as INT {
            let mut nextIndex: INT = 0;
            let prevCount: INT = *pcGlyphs;
            nextIndex = apply_GSUB_feature_to_glyph(
                hdc,
                psa,
                psc,
                pwOutGlyphs,
                glyph_index as INT,
                dirL,
                pcGlyphs,
                contextual_features[*context_shape.offset(char_index as isize) as usize],
            );

            if nextIndex > GSUB_E_NOGLYPH as INT {
                UpdateClusters(
                    nextIndex as i32,
                    *pcGlyphs - prevCount,
                    dirL as i32,
                    cChars as i32,
                    pwLogClust,
                );
                glyph_index = nextIndex as i32;
                char_index += dirL as i32;
            } else {
                char_index += dirL as i32;
                glyph_index += dirL as i32;
            }
        } else {
            char_index += dirL as i32;
            glyph_index += dirL as i32;
        }
    }

    free(context_shape as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn combining_lexical_Thai(c: WCHAR) -> ::core::ffi::c_int {
    const Thai_Norm: ::core::ffi::c_int = 0;
    const Thai_ABOVE1: ::core::ffi::c_int = Thai_Norm + 1;
    const Thai_ABOVE2: ::core::ffi::c_int = Thai_Norm + 2;
    const Thai_ABOVE3: ::core::ffi::c_int = Thai_Norm + 3;
    const Thai_ABOVE4: ::core::ffi::c_int = Thai_Norm + 4;
    const Thai_BELOW1: ::core::ffi::c_int = Thai_Norm + 5;
    const Thai_BELOW2: ::core::ffi::c_int = Thai_Norm + 6;
    const Thai_AM: ::core::ffi::c_int = Thai_Norm + 7;

    match c as ::core::ffi::c_int {
        0xE31
        | 0xE34
        | 0xE35
        | 0xE36
        | 0xE37 => return Thai_ABOVE1,
        0xE47
        | 0xE4D => return Thai_ABOVE2,
        0xE48
        | 0xE49
        | 0xE4A
        | 0xE4B => return Thai_ABOVE3,
        0xE4C
        | 0xE4E => return Thai_ABOVE4,
        0xE38
        | 0xE39 => return Thai_BELOW1,
        0xE3A => return Thai_BELOW2,
        0xE33 => return Thai_AM,
        _ => return Thai_Norm,
    }
}

unsafe extern "C" fn ContextualShape_Thai(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut dirL: INT;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    if (*psa).fLogicalOrder() == 0 && (*psa).fRTL() != 0 {
        dirL = -1;
    } else {
        dirL = 1;
    }

    return mark_invalid_combinations(hdc, pwcChars, cChars, pwOutGlyphs, pcGlyphs, dirL, pwLogClust, cMaxGlyphs, Some(combining_lexical_Thai));
}

unsafe extern "C" fn combining_lexical_Lao(c: WCHAR) -> ::core::ffi::c_int {
    #[allow(non_upper_case_globals)]
    const Lao_Norm: ::core::ffi::c_int = 0;
    #[allow(non_upper_case_globals)]
    const Lao_ABOVE1: ::core::ffi::c_int = Lao_Norm + 1;
    #[allow(non_upper_case_globals)]
    const Lao_ABOVE2: ::core::ffi::c_int = Lao_Norm + 2;
    #[allow(non_upper_case_globals)]
    const Lao_BELOW1: ::core::ffi::c_int = Lao_Norm + 3;
    #[allow(non_upper_case_globals)]
    const Lao_BELOW2: ::core::ffi::c_int = Lao_Norm + 4;
    #[allow(non_upper_case_globals)]
    const Lao_AM: ::core::ffi::c_int = Lao_Norm + 5;

    match c as ::core::ffi::c_int {
        0xEB1
        | 0xEB4
        | 0xEB5
        | 0xEB6
        | 0xEB7
        | 0xEBB
        | 0xECD => {
            return Lao_ABOVE1;
        }
        0xEC8
        | 0xEC9
        | 0xECA
        | 0xECB
        | 0xECC => return Lao_ABOVE2,
        0xEBC => return Lao_BELOW1,
        0xEB8 | 0xEB9 => return Lao_BELOW2,
        0xEB3 => return Lao_AM,
        _ => return Lao_Norm,
    }
}

unsafe extern "C" fn ContextualShape_Lao(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut dirL: INT;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    if (*psa).fLogicalOrder() == 0 && (*psa).fRTL() != 0 {
        dirL = -(1) as INT;
    } else {
        dirL = (1) as INT;
    }

    return mark_invalid_combinations(hdc, pwcChars, cChars, pwOutGlyphs, pcGlyphs, dirL, pwLogClust, cMaxGlyphs, Some(combining_lexical_Lao));
}

unsafe extern "C" fn ReplaceInsertChars(
    hdc: HDC,
    mut cWalk: INT,
    pcChars: *mut INT,
    pwOutChars: *mut WCHAR,
    replacements: *const WCHAR,
) {
    let mut i: ::core::ffi::c_int = 0;

    /* Replace */
    *pwOutChars.offset(cWalk as isize) = *replacements.offset(0 as isize);
    cWalk = (cWalk as ::core::ffi::c_int + 1) as INT;

    /* Insert */
    i = 1;
    while i < 3
        && *replacements.offset(i as isize) as ::core::ffi::c_int != 0x0000
    {
        let mut j: ::core::ffi::c_int = 0;
        j = *pcChars as ::core::ffi::c_int;
        while j > cWalk as ::core::ffi::c_int {
            *pwOutChars.offset(j as isize) =
                *pwOutChars.offset((j - 1) as isize);
            j -= 1;
        }
        *pcChars = (*pcChars + 1) as INT;
        *pwOutChars.offset(cWalk as isize) = *replacements.offset(i as isize);
        cWalk = (cWalk as ::core::ffi::c_int + 1) as INT;
        i += 1;
    }
}

unsafe extern "C" fn DecomposeVowels(
    mut hdc: HDC,
    mut pwOutChars: *mut WCHAR,
    mut pcChars: *mut INT,
    mut vowels: *const VowelComponents,
    mut pwLogClust: *mut WORD,
    mut cChars: INT,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut cWalk: ::core::ffi::c_int = 0;
    cWalk = 0 as ::core::ffi::c_int;
    while cWalk < *pcChars {
        i = 0 as ::core::ffi::c_int;
        while (*vowels.offset(i as isize)).base as ::core::ffi::c_int
            != 0x0 as ::core::ffi::c_int
        {
            if *pwOutChars.offset(cWalk as isize) as ::core::ffi::c_int
                == (*vowels.offset(i as isize)).base as ::core::ffi::c_int
            {
                let mut o: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                ReplaceInsertChars(
                    hdc,
                    cWalk as INT,
                    pcChars,
                    pwOutChars,
                    core::ptr::addr_of!((*vowels.offset(i as isize)).parts) as *const WCHAR,
                );
                if (*vowels.offset(i as isize)).parts[1 as usize] != 0 {
                    cWalk += 1;
                    o += 1;
                }
                if (*vowels.offset(i as isize)).parts[2 as usize] != 0 {
                    cWalk += 1;
                    o += 1;
                }
                UpdateClusters(
                    cWalk,
                    o,
                    1 as ::core::ffi::c_int,
                    cChars as ::core::ffi::c_int,
                    pwLogClust,
                );
                break;
            } else {
                i += 1;
            }
        }
        cWalk += 1;
    }
}

unsafe extern "C" fn ComposeConsonants(hdc: HDC, pwOutChars: *mut WCHAR, pcChars: *mut INT, consonants: *const ConsonantComponents, pwLogClust: *mut WORD) {
    let _ = hdc;
    let mut i: INT;
    let mut offset: INT = 0;
    let mut cWalk: INT;

    cWalk = 0;
    while cWalk < *pcChars {
        i = 0;
        while (*consonants.offset(i as isize)).output as INT != 0x0 {
            let mut j: INT;
            j = 0;
            while j + cWalk < *pcChars
                && (*consonants.offset(i as isize)).parts[j as usize] as INT != 0x0
            {
                if *pwOutChars.offset((cWalk + j) as isize) as INT
                    != (*consonants.offset(i as isize)).parts[j as usize] as INT
                {
                    break;
                }
                j += 1;
            }

            if (*consonants.offset(i as isize)).parts[j as usize] as INT == 0x0 {
                let mut k: INT;
                j -= 1;
                *pwOutChars.offset(cWalk as isize) = (*consonants.offset(i as isize)).output;
                k = cWalk + 1;
                while k < *pcChars - j {
                    *pwOutChars.offset(k as isize) = *pwOutChars.offset((k + j) as isize);
                    k += 1;
                }
                *pcChars = *pcChars - j;
                k = j;
                while k > 0 {
                    *pwLogClust.offset((cWalk + k + offset) as isize) =
                        *pwLogClust.offset((cWalk + offset) as isize);
                    k -= 1;
                }
                offset += j;
                k = cWalk + j + offset;
                while k < *pcChars + offset {
                    *pwLogClust.offset(k as isize) = (*pwLogClust.offset(k as isize)).wrapping_sub(1);
                    k += 1;
                }
                break;
            }
            i += 1;
        }
        cWalk += 2;
    }
}

unsafe extern "C" fn Reorder_Ra_follows_base(pwChar: *mut WCHAR, s: *mut IndicSyllable, lexical: lexical_function) {
    if (*s).ralf >= 0 {
        let mut j: ::core::ffi::c_int;
        let Ra: WORD = *pwChar.offset((*s).start as isize) as WORD;
        let H: WORD = *pwChar.offset(((*s).start as ::core::ffi::c_int + 1) as isize) as WORD;
        TRACE!("Doing reorder of Ra to %i\n", (*s).base);
        j = (*s).start as ::core::ffi::c_int;
        while j < (*s).base as ::core::ffi::c_int - 1 {
            *pwChar.offset(j as isize) = *pwChar.offset((j + 2) as isize);
            j += 1;
        }
        *pwChar.offset(((*s).base as ::core::ffi::c_int - 1) as isize) = Ra as WCHAR;
        *pwChar.offset((*s).base as isize) = H as WCHAR;
        (*s).ralf = ((*s).base as ::core::ffi::c_int - 1) as INT;
        (*s).base -= 2;
    }
}

unsafe extern "C" fn Reorder_Ra_follows_matra(pwChar: *mut WCHAR, s: *mut IndicSyllable, lexical: lexical_function) {
    if (*s).ralf >= 0 {
        let mut j: INT;
        let mut loc: INT;
        let stop: INT = if (*s).blwf >= 0 {
            (*s).blwf as INT + 1
        } else {
            (*s).base as INT
        };
        let Ra: WORD = *pwChar.offset((*s).start as isize) as WORD;
        let H: WORD = *pwChar.offset(((*s).start as INT + 1) as isize) as WORD;
        loc = (*s).end as INT;
        while loc > stop {
            if (lexical.unwrap_unchecked())(*pwChar.offset(loc as isize)) == (lex_Matra_post as i32)
                || (lexical.unwrap_unchecked())(*pwChar.offset(loc as isize)) == (lex_Matra_below as i32)
            {
                break;
            }
            loc -= 1;
        }
        j = (*s).start as INT;
        while j < loc - 1 {
            *pwChar.offset(j as isize) = *pwChar.offset((j + 2) as isize);
            j += 1;
        }
        *pwChar.offset((loc - 1) as isize) = Ra as WCHAR;
        *pwChar.offset(loc as isize) = H as WCHAR;

        (*s).ralf = (loc - 1) as INT;
        (*s).base -= 2;
        if (*s).blwf >= 0 {
            (*s).blwf -= 2;
        }
        if (*s).pref >= 0 {
            (*s).pref -= 2;
        }
    }
}

unsafe extern "C" fn Reorder_Ra_follows_syllable(
    pwChar: *mut WCHAR,
    s: *mut IndicSyllable,
    lexical: lexical_function,
) {
    if (*s).ralf >= 0 {
        let mut j: i32;
        let Ra: WORD = *pwChar.offset((*s).start as isize);
        let H: WORD = *pwChar.offset(((*s).start + 1) as isize);
        j = (*s).start;
        while j < (*s).end - 1 {
            *pwChar.offset(j as isize) = *pwChar.offset((j + 2) as isize);
            j += 1;
        }
        *pwChar.offset(((*s).end - 1) as isize) = Ra as WCHAR;
        *pwChar.offset((*s).end as isize) = H as WCHAR;
        (*s).ralf = (*s).end - 1;
        (*s).base -= 2;
        if (*s).blwf >= 0 {
            (*s).blwf -= 2;
        }
        if (*s).pref >= 0 {
            (*s).pref -= 2;
        }
    }
}

unsafe extern "C" fn Reorder_Matra_precede_base(pwChar: *mut WCHAR, s: *mut IndicSyllable, lexical: lexical_function) {
    let mut i: ::core::ffi::c_int = 0;

    /* reorder Matras */
    if (*s).end > (*s).base {
        i = 1;
        while i <= (*s).end - (*s).base {
            if (lexical.unwrap_unchecked())(*pwChar.offset(((*s).base + i) as isize)) == lex_Matra_pre as ::core::ffi::c_int {
                let mut j: ::core::ffi::c_int = 0;
                let c: WCHAR = *pwChar.offset(((*s).base + i) as isize);

                j = (*s).base + i;
                while j > (*s).base {
                    *pwChar.offset(j as isize) = *pwChar.offset((j - 1) as isize);
                    j -= 1;
                }
                *pwChar.offset((*s).base as isize) = c;

                if (*s).ralf >= (*s).base {
                    (*s).ralf += 1;
                }
                if (*s).blwf >= (*s).base {
                    (*s).blwf += 1;
                }
                if (*s).pref >= (*s).base {
                    (*s).pref += 1;
                }
                (*s).base += 1;
            }
            i += 1;
        }
    }
}

unsafe extern "C" fn Reorder_Matra_precede_syllable(
    pwChar: *mut WCHAR,
    s: *mut IndicSyllable,
    lexical: lexical_function,
) {
    let mut i: ::core::ffi::c_int = 0;

    /* reorder Matras */
    if (*s).end > (*s).base {
        i = 1;
        while i <= (*s).end - (*s).base {
            if (lexical.unwrap_unchecked())(*pwChar.offset(((*s).base as ::core::ffi::c_int + i) as isize))
                == lex_Matra_pre as ::core::ffi::c_int
            {
                let mut j: ::core::ffi::c_int = 0;
                let c: WCHAR = *pwChar.offset(((*s).base as ::core::ffi::c_int + i) as isize);

                WINE_TRACE!("Doing reorder of %x to %i\n", c as ::core::ffi::c_int, (*s).start);

                j = (*s).base as ::core::ffi::c_int + i;
                while j > (*s).start {
                    *pwChar.offset(j as isize) =
                        *pwChar.offset((j - 1) as isize);
                    j -= 1;
                }
                *pwChar.offset((*s).start as isize) = c;

                if (*s).ralf >= 0 {
                    (*s).ralf += 1;
                }
                if (*s).blwf >= 0 {
                    (*s).blwf += 1;
                }
                if (*s).pref >= 0 {
                    (*s).pref += 1;
                }
                (*s).base += 1;
            }
            i += 1;
        }
    }
}

unsafe extern "C" fn SecondReorder_Blwf_follows_matra(
    chars: *const WCHAR,
    s: *const IndicSyllable,
    glyphs: *mut WORD,
    g: *const IndicSyllable,
    lexical: lexical_function,
) {
    if ((*s).blwf as i32) >= 0 && ((*g).blwf as i32) > ((*g).base as i32) {
        let mut j: i32;
        let mut loc: i32;
        let mut g_offset: i32;
        loc = (*s).end as i32;
        while loc > ((*s).blwf as i32) {
            if (lexical.unwrap_unchecked())(*chars.offset(loc as isize)) == lex_Matra_below as i32
                || (lexical.unwrap_unchecked())(*chars.offset(loc as isize)) == lex_Matra_above as i32
                || (lexical.unwrap_unchecked())(*chars.offset(loc as isize)) == lex_Matra_post as i32
            {
                break;
            }
            loc -= 1;
        }
        g_offset = (loc - ((*s).blwf as i32)) - 1;
        if loc != ((*s).blwf as i32) {
            let blwf: WORD = *glyphs.offset((*g).blwf as isize);
            j = 0;
            while j < g_offset {
                *glyphs.offset(((*g).blwf as i32 + j) as isize) =
                    *glyphs.offset(((*g).blwf as i32 + j + 1) as isize);
                j += 1;
            }
            *glyphs.offset(((*g).blwf as i32 + g_offset) as isize) = blwf;
        }
    }
}

unsafe extern "C" fn SecondReorder_Matra_precede_base(chars: *const WCHAR, s: *const IndicSyllable, glyphs: *mut WORD, g: *const IndicSyllable, lexical: lexical_function) {
    let mut i: i32 = 0;

    /* reorder previously moved Matras to correct position*/
    i = (*s).start as i32;
    while i < (*s).base as i32 {
        if (lexical.unwrap_unchecked())(*chars.offset(i as isize)) == lex_Matra_pre as i32 {
            let mut j: i32 = 0;
            let mut g_start: i32 = (*g).start as i32 + i - (*s).start as i32;
            if g_start < (*g).base as i32 - 1 {
                let mut og: WCHAR = *glyphs.offset(g_start as isize) as WCHAR;
                WINE_TRACE!("Doing reorder of matra from %i to %i\n", g_start, (*g).base);
                j = g_start;
                while j < (*g).base as i32 - 1 {
                    *glyphs.offset(j as isize) =
                        *glyphs.offset((j + 1) as isize);
                    j += 1;
                }
                *glyphs.offset(((*g).base as i32 - 1) as isize) = og as WORD;
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn SecondReorder_Pref_precede_base(s: *const IndicSyllable, glyphs: *mut WORD, g: *const IndicSyllable, lexical: lexical_function) {
    if (*s).pref >= 0 && (*g).pref > (*g).base {
        let mut j: i32;
        let mut og: WCHAR = *glyphs.offset((*g).pref as isize) as WCHAR;
        TRACE!("Doing reorder of pref from %i to %i\n", (*g).pref, (*g).base);
        j = (*g).pref as i32;
        while j > (*g).base as i32 {
            *glyphs.offset(j as isize) = *glyphs.offset((j - 1) as isize);
            j -= 1;
        }
        *glyphs.offset((*g).base as isize) = og as WORD;
    }
}

unsafe extern "C" fn Reorder_Like_Sinhala(pwChar: *mut WCHAR, s: *mut IndicSyllable, lexical: lexical_function) {
    TRACE!("Syllable (%i..%i..%i)\n", (*s).start, (*s).base, (*s).end);
    if (*s).start == (*s).base && (*s).base == (*s).end {
        return;
    }
    if (lexical.unwrap_unchecked())(*pwChar.offset((*s).base as isize)) == lex_Vowel as i32 {
        return;
    }

    Reorder_Ra_follows_base(pwChar, s, lexical);
    Reorder_Matra_precede_base(pwChar, s, lexical);
}

unsafe extern "C" fn Reorder_Like_Devanagari(pwChar: *mut WCHAR, s: *mut IndicSyllable, lexical: lexical_function) {
    if (*s).start == (*s).base && (*s).base == (*s).end {
        return;
    }
    if (lexical.unwrap_unchecked())(*pwChar.offset((*s).base as isize)) == lex_Vowel as i32 {
        return;
    }
    Reorder_Ra_follows_matra(pwChar, s, lexical);
    Reorder_Matra_precede_syllable(pwChar, s, lexical);
}

unsafe extern "C" fn Reorder_Like_Bengali(pwChar: *mut WCHAR, s: *mut IndicSyllable, lexical: lexical_function) {
    if (*s).start == (*s).base && (*s).base == (*s).end {
        return;
    }
    if (lexical.unwrap_unchecked())(*pwChar.offset((*s).base as isize)) == lex_Vowel as ::core::ffi::c_int {
        return;
    }
    Reorder_Matra_precede_syllable(pwChar, s, lexical);
    Reorder_Ra_follows_base(pwChar, s, lexical);
}

unsafe extern "C" fn Reorder_Like_Kannada(pwChar: *mut WCHAR, s: *mut IndicSyllable, lexical: lexical_function) {
    if (*s).start == (*s).base && (*s).base == (*s).end {
        return;
    }
    if (lexical.unwrap_unchecked())(*pwChar.offset((*s).base as isize)) == lex_Vowel as i32 {
        return;
    }

    Reorder_Ra_follows_syllable(pwChar, s, lexical);
    Reorder_Matra_precede_syllable(pwChar, s, lexical);
}

unsafe extern "C" fn SecondReorder_Like_Telugu(chars: *const WCHAR, s: *const IndicSyllable, glyphs: *mut WORD, g: *const IndicSyllable, lexical: lexical_function) {
    if (*s).start == (*s).base && (*s).base == (*s).end {
        return;
    }
    if (lexical.unwrap_unchecked())(*chars.offset((*s).base as isize)) == lex_Vowel as ::core::ffi::c_int {
        return;
    }
    SecondReorder_Blwf_follows_matra(chars, s, glyphs, g, lexical);
}

unsafe extern "C" fn SecondReorder_Like_Tamil(
    mut chars: *const WCHAR,
    mut s: *const IndicSyllable,
    mut glyphs: *mut WORD,
    mut g: *const IndicSyllable,
    mut lexical: lexical_function,
) {
    WINE_TRACE!("Syllable (%i..%i..%i)\n", (*s).start, (*s).base, (*s).end);
    WINE_TRACE!("Glyphs (%i..%i..%i)\n", (*g).start, (*g).base, (*g).end);
    if (*s).start == (*s).base && (*s).base == (*s).end {
        return;
    }
    if (lexical.unwrap_unchecked())(*chars.offset((*s).base as isize))
        == lex_Vowel as ::core::ffi::c_int
    {
        return;
    }
    SecondReorder_Matra_precede_base(chars, s, glyphs, g, lexical);
    SecondReorder_Pref_precede_base(s, glyphs, g, lexical);
}

unsafe extern "C" fn shift_syllable_glyph_indices(glyph_index: *mut IndicSyllable, index: INT, shift: INT) {
    if shift == 0 {
        return;
    }

    if (*glyph_index).start > index {
        (*glyph_index).start += shift;
    }
    if (*glyph_index).base > index {
        (*glyph_index).base += shift;
    }
    if (*glyph_index).end > index {
        (*glyph_index).end += shift;
    }
    if (*glyph_index).ralf > index {
        (*glyph_index).ralf += shift;
    }
    if (*glyph_index).blwf > index {
        (*glyph_index).blwf += shift;
    }
    if (*glyph_index).pref > index {
        (*glyph_index).pref += shift;
    }
}

unsafe extern "C" fn Apply_Indic_BasicForm(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwChars: *mut WCHAR, cChars: INT, syllable: *mut IndicSyllable, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, pwLogClust: *mut WORD, lexical: lexical_function, glyph_index: *mut IndicSyllable, feature: *mut LoadedFeature) {
    let mut index: INT = (*glyph_index).start;

    if feature.is_null() {
        return;
    }

    while index <= (*glyph_index).end {
        let mut nextIndex: INT;
        let prevCount: INT = *pcGlyphs;
        nextIndex = GSUB_apply_feature_all_lookups(
            (*psc).GSUB_Table,
            feature,
            pwOutGlyphs,
            index as ::core::ffi::c_uint,
            1 as ::core::ffi::c_int,
            pcGlyphs as *mut ::core::ffi::c_int,
        ) as INT;
        if nextIndex > GSUB_E_NOGLYPH {
            UpdateClusters(
                nextIndex as ::core::ffi::c_int,
                *pcGlyphs - prevCount,
                1 as ::core::ffi::c_int,
                cChars as ::core::ffi::c_int,
                pwLogClust,
            );
            shift_syllable_glyph_indices(glyph_index, index, *pcGlyphs - prevCount);
            index = nextIndex;
        } else {
            index += 1;
        }
    }
}

unsafe extern "C" fn find_consonant_halant(pwChars: *mut WCHAR, index: INT, end: INT, lexical: lexical_function) -> INT {
    let mut i: INT = 0;
    while i + index < end - 1
        && !(is_consonant((lexical.unwrap_unchecked())(*pwChars.offset((index + i) as isize))) != 0
            && ((lexical.unwrap_unchecked())(*pwChars.offset((index + i + 1) as isize)) == (lex_Halant as i32)
                || (index + i < end - 2
                    && (lexical.unwrap_unchecked())(*pwChars.offset((index + i + 1) as isize)) == (lex_Nukta as i32)
                    && (lexical.unwrap_unchecked())(
                        (*pwChars.offset((index + i + 2) as isize) == (lex_Halant as u16)) as INT as WCHAR
                    ) != 0)))
    {
        i += 1;
    }
    if index + i <= end - 1 {
        return index + i;
    } else {
        return -1;
    }
}

unsafe extern "C" fn Apply_Indic_PreBase(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwChars: *mut WCHAR, cChars: INT, syllable: *mut IndicSyllable, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, pwLogClust: *mut WORD, lexical: lexical_function, glyph_index: *mut IndicSyllable, feature: *const i8) {
    let mut index: INT = 0;
    let mut nextIndex: INT = 0;
    let mut count: INT = 0;
    let mut g_offset: INT = 0;
    count = (*syllable).base - (*syllable).start;
    g_offset = 0;
    index = find_consonant_halant(pwChars.offset((*syllable).start as isize), 0, count, lexical);
    while index >= 0 && index + g_offset < (*glyph_index).base - (*glyph_index).start {
        let mut prevCount: INT = *pcGlyphs;
        nextIndex = apply_GSUB_feature_to_glyph(hdc, psa, psc, pwOutGlyphs, index + (*glyph_index).start + g_offset, 1, pcGlyphs, feature);
        if nextIndex > GSUB_E_NOGLYPH {
            UpdateClusters(nextIndex, *pcGlyphs - prevCount, 1, cChars, pwLogClust);
            shift_syllable_glyph_indices(glyph_index, index + (*glyph_index).start + g_offset, *pcGlyphs - prevCount);
            g_offset += *pcGlyphs - prevCount;
        }
        index += 2;
        index = find_consonant_halant(pwChars.offset((*syllable).start as isize), index, count, lexical);
    }
}

unsafe extern "C" fn Apply_Indic_Rphf(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwChars: *mut WCHAR, cChars: INT, syllable: *mut IndicSyllable, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, pwLogClust: *mut WORD, lexical: lexical_function, glyph_index: *mut IndicSyllable) {
    let mut nextIndex: INT;
    let mut prevCount: INT = *pcGlyphs;

    if (*syllable).ralf >= 0 {
        nextIndex = apply_GSUB_feature_to_glyph(hdc, psa, psc, pwOutGlyphs, (*glyph_index).ralf, 1, pcGlyphs, b"rphf\0".as_ptr() as *const i8);
        if nextIndex > GSUB_E_NOGLYPH {
            UpdateClusters(nextIndex, *pcGlyphs - prevCount, 1, cChars, pwLogClust);
            shift_syllable_glyph_indices(glyph_index, (*glyph_index).ralf, *pcGlyphs - prevCount);
        }
    }
}

unsafe extern "C" fn find_halant_consonant(pwChars: *mut WCHAR, index: INT, end: INT, lexical: lexical_function) -> INT {
    let mut i: INT = 0;
    while index + i < end - 1
        && !((lexical.unwrap_unchecked())(*pwChars.offset((index + i) as isize)) == lex_Halant as INT
            && ((index + i < end - 2
                && (lexical.unwrap_unchecked())(*pwChars.offset((index + i) as isize)) == lex_Nukta as INT
                && is_consonant((lexical.unwrap_unchecked())(
                    *pwChars.offset((index + i + 1) as isize),
                )) != 0)
                || is_consonant((lexical.unwrap_unchecked())(
                    *pwChars.offset((index + i + 1) as isize),
                )) != 0))
    {
        i += 1;
    }
    if index + i <= end - 1 {
        return index + i;
    } else {
        return -1;
    }
}

unsafe extern "C" fn Apply_Indic_PostBase(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwChars: *mut WCHAR, cChars: INT, syllable: *mut IndicSyllable, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, pwLogClust: *mut WORD, lexical: lexical_function, glyph_index: *mut IndicSyllable, modern: BOOL, feat: *const core::ffi::c_char) {
    let mut index: INT;
    let mut nextIndex: INT;
    let mut count: INT;
    let mut g_offset: INT = 0;
    let mut ralf: INT = (*syllable).ralf;

    count = (*syllable).end - (*syllable).base;

    index = find_halant_consonant(pwChars.offset((*syllable).base as isize), 0, count, lexical);

    while index >= 0 {
        let mut prevCount: INT = *pcGlyphs;
        if ralf >= 0 && ralf < index {
            g_offset -= 1;
            ralf = -1;
        }

        if modern == 0 {
            let g: WORD = *pwOutGlyphs.offset((index + (*glyph_index).base + g_offset) as isize);
            *pwOutGlyphs.offset((index + (*glyph_index).base + g_offset) as isize) =
                *pwOutGlyphs.offset((index + (*glyph_index).base + g_offset + 1) as isize);
            *pwOutGlyphs.offset((index + (*glyph_index).base + g_offset + 1) as isize) = g;
        }

        nextIndex = apply_GSUB_feature_to_glyph(hdc, psa, psc, pwOutGlyphs, index + (*glyph_index).base + g_offset, 1, pcGlyphs, feat);
        if nextIndex > GSUB_E_NOGLYPH {
            UpdateClusters(nextIndex, *pcGlyphs - prevCount, 1, cChars, pwLogClust);
            shift_syllable_glyph_indices(glyph_index, index + (*glyph_index).start + g_offset, *pcGlyphs - prevCount);
            g_offset += *pcGlyphs - prevCount;
        } else if modern == 0 {
            let g_0: WORD = *pwOutGlyphs.offset((index + (*glyph_index).base + g_offset) as isize);
            *pwOutGlyphs.offset((index + (*glyph_index).base + g_offset) as isize) =
                *pwOutGlyphs.offset((index + (*glyph_index).base + g_offset + 1) as isize);
            *pwOutGlyphs.offset((index + (*glyph_index).base + g_offset + 1) as isize) = g_0;
        }

        index += 2;
        index = find_halant_consonant(pwChars.offset((*syllable).base as isize), index, count, lexical);
    }
}

unsafe extern "C" fn ShapeIndicSyllables(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwChars: *mut WCHAR, cChars: INT, syllables: *mut IndicSyllable, syllable_count: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, pwLogClust: *mut WORD, lexical: lexical_function, second_reorder: second_reorder_function, modern: BOOL) {
    let mut c: INT = 0;
    let mut overall_shift: INT = 0;
    let locl: *mut LoadedFeature = if modern != 0 {
        load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"locl\0".as_ptr() as *const core::ffi::c_char)
    } else {
        core::ptr::null_mut::<LoadedFeature>()
    };
    let nukt: *mut LoadedFeature = load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"nukt\0".as_ptr() as *const core::ffi::c_char);
    let akhn: *mut LoadedFeature = load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"akhn\0".as_ptr() as *const core::ffi::c_char);
    let rkrf: *mut LoadedFeature = if modern != 0 {
        load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"rkrf\0".as_ptr() as *const core::ffi::c_char)
    } else {
        core::ptr::null_mut::<LoadedFeature>()
    };
    let pstf: *mut LoadedFeature = load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"pstf\0".as_ptr() as *const core::ffi::c_char);
    let vatu: *mut LoadedFeature = if rkrf.is_null() {
        load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"vatu\0".as_ptr() as *const core::ffi::c_char)
    } else {
        core::ptr::null_mut::<LoadedFeature>()
    };
    let cjct: *mut LoadedFeature = if modern != 0 {
        load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"cjct\0".as_ptr() as *const core::ffi::c_char)
    } else {
        core::ptr::null_mut::<LoadedFeature>()
    };
    let rphf: BOOL = (load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"rphf\0".as_ptr() as *const core::ffi::c_char) != core::ptr::null_mut::<LoadedFeature>()) as INT;
    let pref: BOOL = (load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"pref\0".as_ptr() as *const core::ffi::c_char) != core::ptr::null_mut::<LoadedFeature>()) as INT;
    let blwf: BOOL = (load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"blwf\0".as_ptr() as *const core::ffi::c_char) != core::ptr::null_mut::<LoadedFeature>()) as INT;
    let half: BOOL = (load_OT_feature(hdc, psa, psc, FEATURE_GSUB_TABLE as core::ffi::c_char, b"half\0".as_ptr() as *const core::ffi::c_char) != core::ptr::null_mut::<LoadedFeature>()) as INT;
    let mut glyph_indices: IndicSyllable = IndicSyllable {
        start: 0,
        base: 0,
        ralf: 0,
        blwf: 0,
        pref: 0,
        end: 0,
    };

    c = 0;
    while c < syllable_count {
        let mut old_end: INT = 0;
        memcpy(
            core::ptr::addr_of_mut!(glyph_indices) as *mut core::ffi::c_void,
            syllables.offset(c as isize) as *mut IndicSyllable as *const core::ffi::c_void,
            core::mem::size_of::<IndicSyllable>() as size_t,
        );
        shift_syllable_glyph_indices(core::ptr::addr_of_mut!(glyph_indices), -1, overall_shift);
        old_end = glyph_indices.end;

        if !locl.is_null() {
            TRACE!("applying feature locl\n");
            Apply_Indic_BasicForm(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), locl);
        }
        if !nukt.is_null() {
            TRACE!("applying feature nukt\n");
            Apply_Indic_BasicForm(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), nukt);
        }
        if !akhn.is_null() {
            TRACE!("applying feature akhn\n");
            Apply_Indic_BasicForm(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), akhn);
        }

        if rphf != 0 {
            Apply_Indic_Rphf(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices));
        }
        if !rkrf.is_null() {
            TRACE!("applying feature rkrf\n");
            Apply_Indic_BasicForm(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), rkrf);
        }
        if pref != 0 {
            Apply_Indic_PostBase(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), modern, b"pref\0".as_ptr() as *const core::ffi::c_char);
        }
        if blwf != 0 {
            if modern == 0 {
                Apply_Indic_PreBase(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), b"blwf\0".as_ptr() as *const core::ffi::c_char);
            }
            Apply_Indic_PostBase(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), modern, b"blwf\0".as_ptr() as *const core::ffi::c_char);
        }
        if half != 0 {
            Apply_Indic_PreBase(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), b"half\0".as_ptr() as *const core::ffi::c_char);
        }
        if !pstf.is_null() {
            TRACE!("applying feature pstf\n");
            Apply_Indic_BasicForm(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), pstf);
        }
        if !vatu.is_null() {
            TRACE!("applying feature vatu\n");
            Apply_Indic_BasicForm(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), vatu);
        }
        if !cjct.is_null() {
            TRACE!("applying feature cjct\n");
            Apply_Indic_BasicForm(hdc, psc, psa, pwChars, cChars, syllables.offset(c as isize), pwOutGlyphs, pcGlyphs, pwLogClust, lexical, core::ptr::addr_of_mut!(glyph_indices), cjct);
        }

        if let Some(second_reorder) = second_reorder {
            second_reorder(pwChars, syllables.offset(c as isize), pwOutGlyphs, core::ptr::addr_of_mut!(glyph_indices), lexical);
        }

        overall_shift += glyph_indices.end - old_end;
        c += 1;
    }
}

unsafe extern "C" fn unicode_lex(c: WCHAR) -> ::core::ffi::c_int {
    let mut type_0: ::core::ffi::c_int = 0;
    if c == 0 {
        return lex_Generic as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == 0x200D as ::core::ffi::c_int {
        return lex_ZWJ as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == 0x200C as ::core::ffi::c_int {
        return lex_ZWNJ as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == 0x00A0 as ::core::ffi::c_int {
        return lex_NBSP as ::core::ffi::c_int;
    }
    type_0 = get_table_entry_16(
        &raw const indic_syllabic_table as *const ::core::ffi::c_ushort,
        c,
    ) as ::core::ffi::c_int;
    if (type_0 & 0x00ff as ::core::ffi::c_int) != 0x0007 as ::core::ffi::c_int {
        type_0 = type_0 & 0x00ff as ::core::ffi::c_int;
    }
    match type_0 {
        0x0001 | 0x0002 | 0x0011 | 0x0012 | 0x0013 | 0x0014 => {
            return lex_Modifier as ::core::ffi::c_int;
        }
        0x0003 | 0x0009 | 0x000a | 0x000b | 0x000d | 0x000e | 0x000f | 0x0010 => {
            return lex_Consonant as ::core::ffi::c_int;
        }
        0x0004 => return lex_Nukta as ::core::ffi::c_int,
        0x0005 => return lex_Halant as ::core::ffi::c_int,
        0x0006 | 0x0008 => return lex_Vowel as ::core::ffi::c_int,
        0x0007 | 0x0107 => return lex_Matra_post as ::core::ffi::c_int,
        0x0207 | 0x0307 => return lex_Matra_pre as ::core::ffi::c_int,
        0x0807 | 0x0907 | 0x0a07 | 0x0b07 | 0x0c07 | 0x0f07 | 0x1007 | 0x0407 => {
            return lex_Composed_Vowel as ::core::ffi::c_int;
        }
        0x0507 => return lex_Matra_above as ::core::ffi::c_int,
        0x0607 => return lex_Matra_below as ::core::ffi::c_int,
        0x000c | 0x0015 => return lex_Ra as ::core::ffi::c_int,
        0x0d07 | 0x0e07 | _ => return lex_Generic as ::core::ffi::c_int,
    };
}

unsafe extern "C" fn sinhala_lex(c: WCHAR) -> ::core::ffi::c_int {
    match c as ::core::ffi::c_int {
        0x0DDA | 0x0DDD | 0x0DDC | 0x0DDE => return lex_Matra_post as ::core::ffi::c_int,
        _ => return unicode_lex(c),
    }
}

unsafe extern "C" fn ContextualShape_Sinhala(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut i: INT;
    let mut input: *mut WCHAR;
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc((3 * cChars) as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;

    memcpy(input as *mut core::ffi::c_void, pwcChars as *const core::ffi::c_void, (cChars as usize) * core::mem::size_of::<WCHAR>());

    /* Step 1:  Decompose multi part vowels */
    DecomposeVowels(hdc, input, core::ptr::addr_of_mut!(cCount), core::ptr::addr_of!(Sinhala_vowels) as *const VowelComponents, pwLogClust, cChars);

    /* Step 2:  Reorder within Syllables */
    Indic_ReorderCharacters(hdc, psa, psc, input, (cCount) as u32, core::ptr::addr_of_mut!(syllables), core::ptr::addr_of_mut!(syllable_count), Some(sinhala_lex as unsafe extern "C" fn(WCHAR) -> core::ffi::c_int), Some(Reorder_Like_Sinhala as unsafe extern "C" fn(*mut WCHAR, *mut IndicSyllable, lexical_function) -> ()), (TRUE) as BOOL);

    /* Step 3:  Strip dangling joiners */
    i = 0;
    while i < cCount {
        if (*input.offset(i as isize) == 0x200D || *input.offset(i as isize) == 0x200C)
            && (i == 0 || *input.offset((i - 1) as isize) == 0x0020 || i == cCount - 1 || *input.offset((i + 1) as isize) == 0x0020)
        {
            *input.offset(i as isize) = 0x0020 as WCHAR;
        }
        i += 1;
    }

    /* Step 4: Base Form application to syllables */
    NtGdiGetGlyphIndicesW!(hdc, input as LPCWSTR, cCount, pwOutGlyphs as LPWORD, 0 as DWORD);
    *pcGlyphs = cCount;
    ShapeIndicSyllables(hdc, psc, psa, input, cChars, syllables, syllable_count, pwOutGlyphs, pcGlyphs, pwLogClust, Some(sinhala_lex as unsafe extern "C" fn(WCHAR) -> core::ffi::c_int), None, (TRUE) as BOOL);

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn devanagari_lex(c: WCHAR) -> i32 {
    match c as i32 {
        0x0930 => return lex_Ra as i32,
        _ => return unicode_lex(c),
    }
}

unsafe extern "C" fn ContextualShape_Devanagari(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: ::core::ffi::c_int = cChars as ::core::ffi::c_int;
    let mut input: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut syllables: *mut IndicSyllable = ::core::ptr::null_mut::<IndicSyllable>();
    let mut syllable_count: ::core::ffi::c_int = 0;
    let modern: BOOL = get_GSUB_Indic2(psa, psc);

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc((cChars as usize).wrapping_mul(::core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    memcpy(
        input as *mut ::core::ffi::c_void,
        pwcChars as *const ::core::ffi::c_void,
        (cChars as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );

    /* Step 1: Compose Consonant and Nukta */
    ComposeConsonants(
        hdc,
        input,
        core::ptr::addr_of_mut!(cCount),
        core::ptr::addr_of!(Devanagari_consonants) as *const ConsonantComponents,
        pwLogClust,
    );

    /* Step 2: Reorder within Syllables */
    Indic_ReorderCharacters(
        hdc,
        psa,
        psc,
        input,
        cCount as ::core::ffi::c_uint,
        core::ptr::addr_of_mut!(syllables),
        core::ptr::addr_of_mut!(syllable_count),
        Some(devanagari_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        Some(
            Reorder_Like_Devanagari
                as unsafe extern "C" fn(*mut WCHAR, *mut IndicSyllable, lexical_function) -> (),
        ),
        modern,
    );

    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount as INT;

    /* Step 3: Base Form application to syllables */
    ShapeIndicSyllables(
        hdc,
        psc,
        psa,
        input,
        cChars,
        syllables,
        syllable_count as INT,
        pwOutGlyphs,
        pcGlyphs,
        pwLogClust,
        Some(devanagari_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        None,
        modern,
    );

    free(input as *mut ::core::ffi::c_void);
    free(syllables as *mut ::core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn bengali_lex(c: WCHAR) -> ::core::ffi::c_int {
    match c as ::core::ffi::c_int {
        0x09B0 => return lex_Ra as ::core::ffi::c_int,
        _ => return unicode_lex(c),
    }
}

unsafe extern "C" fn ContextualShape_Bengali(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut input: *mut WCHAR = core::ptr::null_mut();
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;
    let modern: BOOL = get_GSUB_Indic2(psa, psc);

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc(
        ((2 * cChars) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    memcpy(
        input as *mut core::ffi::c_void,
        pwcChars as *const core::ffi::c_void,
        (cChars as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );

    /* Step 1: Decompose Vowels and Compose Consonants */
    DecomposeVowels(
        hdc,
        input,
        core::ptr::addr_of_mut!(cCount),
        core::ptr::addr_of!(Bengali_vowels) as *const VowelComponents,
        pwLogClust,
        cChars,
    );
    ComposeConsonants(
        hdc,
        input,
        core::ptr::addr_of_mut!(cCount),
        core::ptr::addr_of!(Bengali_consonants) as *const ConsonantComponents,
        pwLogClust,
    );

    /* Step 2: Reorder within Syllables */
    Indic_ReorderCharacters(
        hdc,
        psa,
        psc,
        input,
        (cCount) as u32,
        core::ptr::addr_of_mut!(syllables),
        core::ptr::addr_of_mut!(syllable_count),
        Some(bengali_lex),
        Some(Reorder_Like_Bengali),
        modern,
    );

    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount;

    /* Step 3: Initial form is only applied to the beginning of words */
    cCount = cCount - 1;
    while cCount >= 0 {
        if cCount == 0 || *input.offset(cCount as isize) == 0x0020 as WCHAR {
            let mut index: INT = cCount;
            let mut gCount: INT = 1;
            if index > 0 {
                index += 1;
            }

            apply_GSUB_feature_to_glyph(
                hdc,
                psa,
                psc,
                pwOutGlyphs.offset(index as isize),
                0,
                1,
                core::ptr::addr_of_mut!(gCount),
                b"init\0".as_ptr() as *const core::ffi::c_char,
            );
        }
        cCount -= 1;
    }

    /* Step 4: Base Form application to syllables */
    ShapeIndicSyllables(
        hdc,
        psc,
        psa,
        input,
        cChars,
        syllables,
        syllable_count,
        pwOutGlyphs,
        pcGlyphs,
        pwLogClust,
        Some(bengali_lex),
        None,
        modern,
    );

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn gurmukhi_lex(c: WCHAR) -> ::core::ffi::c_int {
    if c as ::core::ffi::c_int == 0x0A71 {
        return lex_Modifier as ::core::ffi::c_int;
    } else {
        return unicode_lex(c);
    }
}

unsafe extern "C" fn ContextualShape_Gurmukhi(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut input: *mut WCHAR = core::ptr::null_mut();
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;
    let mut modern: BOOL = get_GSUB_Indic2(psa, psc);

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc(cChars as usize * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    memcpy(input as *mut core::ffi::c_void, pwcChars as *const core::ffi::c_void, cChars as usize * core::mem::size_of::<WCHAR>());

    /* Step 1: Compose Consonants */
    ComposeConsonants(hdc, input, &mut cCount, core::ptr::addr_of!(Gurmukhi_consonants) as *const ConsonantComponents, pwLogClust);

    /* Step 2: Reorder within Syllables */
    Indic_ReorderCharacters(hdc, psa, psc, input, cCount as core::ffi::c_uint, &mut syllables, &mut syllable_count, Some(gurmukhi_lex), Some(Reorder_Like_Bengali), modern);

    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount;

    /* Step 3: Base Form application to syllables */
    ShapeIndicSyllables(hdc, psc, psa, input, cChars, syllables, syllable_count, pwOutGlyphs, pcGlyphs, pwLogClust, Some(gurmukhi_lex), None, modern);

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn gujarati_lex(c: WCHAR) -> ::core::ffi::c_int {
    match c as ::core::ffi::c_int {
        0x0AB0 => return lex_Ra as ::core::ffi::c_int,
        _ => return unicode_lex(c),
    };
}

unsafe extern "C" fn ContextualShape_Gujarati(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut input: *mut WCHAR;
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;
    let modern: BOOL = get_GSUB_Indic2(psa, psc);

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc((cChars as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    memcpy(input as *mut core::ffi::c_void, pwcChars as *const core::ffi::c_void, (cChars as usize) * core::mem::size_of::<WCHAR>());

    /* Step 1: Reorder within Syllables */
    Indic_ReorderCharacters(hdc, psa, psc, input, cCount as UINT, core::ptr::addr_of_mut!(syllables), core::ptr::addr_of_mut!(syllable_count), Some(gujarati_lex), Some(Reorder_Like_Devanagari), modern);

    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount;

    /* Step 2: Base Form application to syllables */
    ShapeIndicSyllables(hdc, psc, psa, input, cChars, syllables, syllable_count, pwOutGlyphs, pcGlyphs, pwLogClust, Some(gujarati_lex), None, modern);

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn oriya_lex(c: WCHAR) -> ::core::ffi::c_int {
    match c as ::core::ffi::c_int {
        0x0B30 => return lex_Ra as ::core::ffi::c_int,
        _ => return unicode_lex(c),
    }
}

unsafe extern "C" fn ContextualShape_Oriya(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut input: *mut WCHAR = core::ptr::null_mut();
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;
    let modern: BOOL = get_GSUB_Indic2(psa, psc);

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc((2 as usize * cChars as usize * core::mem::size_of::<WCHAR>()) as usize) as *mut WCHAR;
    memcpy(input as *mut core::ffi::c_void, pwcChars as *const core::ffi::c_void, cChars as usize * core::mem::size_of::<WCHAR>());

    /* Step 1: Decompose Vowels and Compose Consonants */
    DecomposeVowels(hdc, input, &mut cCount as *mut INT, core::ptr::addr_of!(Oriya_vowels) as *const VowelComponents, pwLogClust, cChars);
    ComposeConsonants(hdc, input, &mut cCount as *mut INT, core::ptr::addr_of!(Oriya_consonants) as *const ConsonantComponents, pwLogClust);

    /* Step 2: Reorder within Syllables */
    Indic_ReorderCharacters(hdc, psa, psc, input, cCount as core::ffi::c_uint, &mut syllables as *mut *mut IndicSyllable, &mut syllable_count as *mut INT, Some(oriya_lex as unsafe extern "C" fn(WCHAR) -> core::ffi::c_int), Some(Reorder_Like_Bengali as unsafe extern "C" fn(*mut WCHAR, *mut IndicSyllable, lexical_function) -> ()), modern);

    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount;

    /* Step 3: Base Form application to syllables */
    ShapeIndicSyllables(hdc, psc, psa, input, cChars, syllables, syllable_count, pwOutGlyphs, pcGlyphs, pwLogClust, Some(oriya_lex as unsafe extern "C" fn(WCHAR) -> core::ffi::c_int), None, modern);

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn tamil_lex(c: WCHAR) -> i32 {
    unicode_lex(c)
}

unsafe extern "C" fn ContextualShape_Tamil(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut input: *mut WCHAR = core::ptr::null_mut();
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;
    let mut modern: BOOL = get_GSUB_Indic2(psa, psc);

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc(((2 as INT * cChars) as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    memcpy(input as *mut core::ffi::c_void, pwcChars as *const core::ffi::c_void, (cChars as usize) * core::mem::size_of::<WCHAR>());

    /* Step 1: Decompose Vowels and Compose Consonants */
    DecomposeVowels(hdc, input, core::ptr::addr_of_mut!(cCount), core::ptr::addr_of!(Tamil_vowels) as *const VowelComponents, pwLogClust, cChars);
    ComposeConsonants(hdc, input, core::ptr::addr_of_mut!(cCount), core::ptr::addr_of!(Tamil_consonants) as *const ConsonantComponents, pwLogClust);

    /* Step 2: Reorder within Syllables */
    Indic_ReorderCharacters(hdc, psa, psc, input, (cCount) as u32, core::ptr::addr_of_mut!(syllables), core::ptr::addr_of_mut!(syllable_count), Some(tamil_lex), Some(Reorder_Like_Bengali), modern);

    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount;

    /* Step 3: Base Form application to syllables */
    ShapeIndicSyllables(hdc, psc, psa, input, cChars, syllables, syllable_count, pwOutGlyphs, pcGlyphs, pwLogClust, Some(tamil_lex), Some(SecondReorder_Like_Tamil), modern);

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn telugu_lex(c: WCHAR) -> i32 {
    match c as i32 {
        0x0C43 | 0x0C44 => return lex_Modifier as i32,
        _ => return unicode_lex(c),
    };
}

unsafe extern "C" fn ContextualShape_Telugu(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut input: *mut WCHAR = core::ptr::null_mut();
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;
    let mut modern: BOOL = get_GSUB_Indic2(psa, psc);

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc(
        (2 as usize) * (cChars as usize) * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;
    memcpy(
        input as *mut core::ffi::c_void,
        pwcChars as *const core::ffi::c_void,
        (cChars as usize) * core::mem::size_of::<WCHAR>(),
    );

    /* Step 1: Decompose Vowels */
    DecomposeVowels(
        hdc,
        input,
        core::ptr::addr_of_mut!(cCount),
        core::ptr::addr_of!(Telugu_vowels) as *const VowelComponents,
        pwLogClust,
        cChars,
    );

    /* Step 2: Reorder within Syllables */
    Indic_ReorderCharacters(
        hdc,
        psa,
        psc,
        input,
        cCount as core::ffi::c_uint,
        core::ptr::addr_of_mut!(syllables),
        core::ptr::addr_of_mut!(syllable_count),
        Some(telugu_lex as unsafe extern "C" fn(WCHAR) -> core::ffi::c_int),
        Some(
            Reorder_Like_Bengali
                as unsafe extern "C" fn(*mut WCHAR, *mut IndicSyllable, lexical_function) -> (),
        ),
        modern,
    );

    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount;

    /* Step 3: Base Form application to syllables */
    ShapeIndicSyllables(
        hdc,
        psc,
        psa,
        input,
        cChars,
        syllables,
        syllable_count,
        pwOutGlyphs,
        pcGlyphs,
        pwLogClust,
        Some(telugu_lex as unsafe extern "C" fn(WCHAR) -> core::ffi::c_int),
        Some(
            SecondReorder_Like_Telugu
                as unsafe extern "C" fn(
                    *const WCHAR,
                    *const IndicSyllable,
                    *mut WORD,
                    *const IndicSyllable,
                    lexical_function,
                ) -> (),
        ),
        modern,
    );

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn kannada_lex(c: WCHAR) -> ::core::ffi::c_int {
    match c {
        x if x == 0x0CB0 => return lex_Ra as ::core::ffi::c_int,
        _ => return unicode_lex(c),
    }
}

unsafe extern "C" fn ContextualShape_Kannada(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut input: *mut WCHAR = core::ptr::null_mut();
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;
    let mut modern: BOOL = get_GSUB_Indic2(psa, psc);

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc(((3 * cChars) as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    memcpy(input as *mut core::ffi::c_void, pwcChars as *const core::ffi::c_void, (cChars as usize) * core::mem::size_of::<WCHAR>());

    /* Step 1: Decompose Vowels */
    DecomposeVowels(hdc, input, core::ptr::addr_of_mut!(cCount), core::ptr::addr_of!(Kannada_vowels) as *const VowelComponents, pwLogClust, cChars);

    /* Step 2: Reorder within Syllables */
    Indic_ReorderCharacters(
        hdc,
        psa,
        psc,
        input,
        cCount as core::ffi::c_uint,
        core::ptr::addr_of_mut!(syllables),
        core::ptr::addr_of_mut!(syllable_count),
        Some(kannada_lex as unsafe extern "C" fn(WCHAR) -> core::ffi::c_int),
        Some(Reorder_Like_Kannada as unsafe extern "C" fn(*mut WCHAR, *mut IndicSyllable, lexical_function) -> ()),
        modern,
    );
    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount;

    /* Step 3: Base Form application to syllables */
    ShapeIndicSyllables(
        hdc,
        psc,
        psa,
        input,
        cChars,
        syllables,
        syllable_count,
        pwOutGlyphs,
        pcGlyphs,
        pwLogClust,
        Some(kannada_lex as unsafe extern "C" fn(WCHAR) -> core::ffi::c_int),
        Some(SecondReorder_Like_Telugu as unsafe extern "C" fn(*const WCHAR, *const IndicSyllable, *mut WORD, *const IndicSyllable, lexical_function) -> ()),
        modern,
    );

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn malayalam_lex(c: WCHAR) -> i32 {
    unicode_lex(c)
}

unsafe extern "C" fn ContextualShape_Malayalam(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut input: *mut WCHAR = core::ptr::null_mut();
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;
    let modern: BOOL = get_GSUB_Indic2(psa, psc);

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc(((2 as usize) * (cChars as usize) * core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    memcpy(input as *mut core::ffi::c_void, pwcChars as *const core::ffi::c_void, (cChars as usize) * core::mem::size_of::<WCHAR>());

    /* Step 1: Decompose Vowels */
    DecomposeVowels(hdc, input, core::ptr::addr_of_mut!(cCount), core::ptr::addr_of!(Malayalam_vowels) as *const VowelComponents, pwLogClust, cChars);

    /* Step 2: Reorder within Syllables */
    Indic_ReorderCharacters(hdc, psa, psc, input, (cCount) as u32, core::ptr::addr_of_mut!(syllables), core::ptr::addr_of_mut!(syllable_count), Some(malayalam_lex), Some(Reorder_Like_Devanagari), modern);

    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount;

    /* Step 3: Base Form application to syllables */
    ShapeIndicSyllables(hdc, psc, psa, input, cChars, syllables, syllable_count, pwOutGlyphs, pcGlyphs, pwLogClust, Some(malayalam_lex), Some(SecondReorder_Like_Tamil), modern);

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn khmer_lex(c: WCHAR) -> i32 {
    unicode_lex(c)
}

unsafe extern "C" fn ContextualShape_Khmer(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut cCount: INT = cChars;
    let mut input: *mut WCHAR;
    let mut syllables: *mut IndicSyllable = core::ptr::null_mut();
    let mut syllable_count: INT = 0;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    input = malloc((cChars as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    memcpy(input as *mut core::ffi::c_void, pwcChars as *const core::ffi::c_void, (cChars as usize).wrapping_mul(core::mem::size_of::<WCHAR>()));

    /* Step 1: Reorder within Syllables */
    Indic_ReorderCharacters(hdc, psa, psc, input, (cCount) as u32, &mut syllables, &mut syllable_count, Some(khmer_lex), Some(Reorder_Like_Devanagari), (FALSE) as BOOL);

    NtGdiGetGlyphIndicesW!(hdc, input, cCount, pwOutGlyphs, 0);
    *pcGlyphs = cCount;

    /* Step 2: Base Form application to syllables */
    ShapeIndicSyllables(hdc, psc, psa, input, cChars, syllables, syllable_count, pwOutGlyphs, pcGlyphs, pwLogClust, Some(khmer_lex), None, (FALSE) as BOOL);

    free(input as *mut core::ffi::c_void);
    free(syllables as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn mongolian_wordbreak(chr: WCHAR) -> BOOL {
    return ((chr == 0x0020) || (chr == 0x200C) || (chr == 0x202F) || (chr == 0x180E) || (chr == 0x1800) || (chr == 0x1802) || (chr == 0x1803) || (chr == 0x1805) || (chr == 0x1808) || (chr == 0x1809) || (chr == 0x1807)) as BOOL;
}

unsafe extern "C" fn ContextualShape_Mongolian(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    let mut context_shape: *mut INT = core::ptr::null_mut::<INT>();
    let mut dirL: INT = 0;
    let mut i: INT;
    let mut char_index: INT;
    let mut glyph_index: INT;

    if *pcGlyphs != cChars {
        ERR!("Number of Glyphs and Chars need to match at the beginning\n");
        return E_INVALIDARG;
    }

    if (*psa).fLogicalOrder() == 0 && (*psa).fRTL() != 0 {
        dirL = -1 as INT;
    } else {
        dirL = 1 as INT;
    }

    if (*psc).GSUB_Table.is_null() {
        return E_INVALIDARG;
    }

    context_shape = malloc((cChars as usize).wrapping_mul(core::mem::size_of::<INT>())) as *mut INT;

    i = 0;
    while i < cChars {
        if i == 0
            || mongolian_wordbreak(*pwcChars.offset((i - 1) as isize)) != 0
        {
            if i == cChars - 1
                || mongolian_wordbreak(*pwcChars.offset((i + 1) as isize)) != 0
            {
                *context_shape.offset(i as isize) = Xn as INT;
            } else {
                *context_shape.offset(i as isize) = Xl as INT;
            }
        } else {
            if i == cChars - 1
                || mongolian_wordbreak(*pwcChars.offset((i + 1) as isize)) != 0
            {
                *context_shape.offset(i as isize) = Xr as INT;
            } else {
                *context_shape.offset(i as isize) = Xm as INT;
            }
        }
        i += 1;
    }

    /* Contextual Shaping */
    if dirL > 0 {
        glyph_index = 0;
        char_index = glyph_index;
    } else {
        glyph_index = cChars - 1;
        char_index = glyph_index;
    }

    while char_index < cChars && char_index >= 0 {
        let mut nextIndex: INT;
        let prevCount: INT = *pcGlyphs;
        nextIndex = apply_GSUB_feature_to_glyph(
            hdc,
            psa,
            psc,
            pwOutGlyphs,
            glyph_index,
            dirL,
            pcGlyphs,
            contextual_features[*context_shape.offset(char_index as isize) as usize],
        );

        if nextIndex > GSUB_E_NOGLYPH {
            UpdateClusters(
                nextIndex,
                *pcGlyphs - prevCount,
                dirL,
                cChars,
                pwLogClust,
            );
            glyph_index = nextIndex;
            char_index += dirL;
        } else {
            char_index += dirL;
            glyph_index += dirL;
        }
    }

    free(context_shape as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn ShapeCharGlyphProp_Default(
    psc: *mut ScriptCache,
    psa: *mut SCRIPT_ANALYSIS,
    pwcChars: *const WCHAR,
    cChars: INT,
    pwGlyphs: *const WORD,
    cGlyphs: INT,
    pwLogClust: *mut WORD,
    pCharProp: *mut SCRIPT_CHARPROP,
    pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    let mut i: ::core::ffi::c_int;
    let mut k: ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < cGlyphs {
        let mut char_index: [::core::ffi::c_int; 20] = [0; 20];
        let mut char_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

        k = USP10_FindGlyphInLogClust(pwLogClust, cChars as ::core::ffi::c_int, i as WORD);
        if k >= 0 as ::core::ffi::c_int {
            while k < cChars && *pwLogClust.offset(k as isize) as ::core::ffi::c_int == i {
                let fresh0 = char_count;
                char_count = char_count + 1;
                char_index[fresh0 as usize] = k;
                k += 1;
            }
        }

        if !(char_count == 0 as ::core::ffi::c_int) {
            if char_count == 1 as ::core::ffi::c_int
                && *pwcChars.offset(char_index[0 as usize] as isize)
                    as ::core::ffi::c_int
                    == 0x0020 as ::core::ffi::c_int
            {
                let ref mut fresh1 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh1).set_uJustification(SCRIPT_JUSTIFY_BLANK as WORD as WORD);
                let ref mut fresh2 =
                    *pCharProp.offset(char_index[0 as usize] as isize);
                (*fresh2).set_fCanGlyphAlone(1 as WORD as WORD);
            } else {
                let ref mut fresh3 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh3).set_uJustification(SCRIPT_JUSTIFY_CHARACTER as WORD as WORD);
            }
        }
        i += 1;
    }
    OpenType_GDEF_UpdateGlyphProps(
        psc,
        pwGlyphs,
        cGlyphs as WORD,
        pwLogClust,
        cChars as WORD,
        pGlyphProp,
    );
    UpdateClustersFromGlyphProp(
        cGlyphs as ::core::ffi::c_int,
        cChars as ::core::ffi::c_int,
        pwLogClust,
        pGlyphProp,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Latin(
    hdc: HDC,
    psc: *mut ScriptCache,
    psa: *mut SCRIPT_ANALYSIS,
    pwcChars: *const WCHAR,
    cChars: INT,
    pwGlyphs: *const WORD,
    cGlyphs: INT,
    pwLogClust: *mut WORD,
    pCharProp: *mut SCRIPT_CHARPROP,
    pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    let mut i: INT;

    ShapeCharGlyphProp_Default(
        psc, psa, pwcChars, cChars, pwGlyphs, cGlyphs, pwLogClust, pCharProp, pGlyphProp,
    );

    i = 0 as INT;
    while i < cGlyphs {
        if (*pGlyphProp.offset(i as isize)).sva.fZeroWidth() != 0 {
            let ref mut fresh35 = (*pGlyphProp.offset(i as isize)).sva;
            (*fresh35).set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
        }
        i += 1;
    }
}

unsafe extern "C" fn ShapeCharGlyphProp_Control(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwcChars: *const WCHAR,
    cChars: INT,
    mut pwGlyphs: *const WORD,
    cGlyphs: INT,
    mut pwLogClust: *mut WORD,
    mut pCharProp: *mut SCRIPT_CHARPROP,
    mut pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    let mut i: INT = 0;
    while i < cGlyphs {
        let ref mut fresh85 = (*pGlyphProp.offset(i as isize)).sva;
        (*fresh85).set_fClusterStart(1);
        let ref mut fresh86 = (*pGlyphProp.offset(i as isize)).sva;
        (*fresh86).set_fDiacritic(0);
        let ref mut fresh87 = (*pGlyphProp.offset(i as isize)).sva;
        (*fresh87).set_uJustification((SCRIPT_JUSTIFY_BLANK) as WORD);
        if *pwGlyphs.offset(i as isize) == (*psc).sfp.wgDefault {
            let ref mut fresh88 = (*pGlyphProp.offset(i as isize)).sva;
            (*fresh88).set_fZeroWidth(0);
        } else {
            let ref mut fresh89 = (*pGlyphProp.offset(i as isize)).sva;
            (*fresh89).set_fZeroWidth(1);
        }
        i += 1;
    }
}

unsafe extern "C" fn ShapeCharGlyphProp_Arabic(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *const WCHAR, cChars: INT, pwGlyphs: *const WORD, cGlyphs: INT, pwLogClust: *mut WORD, pCharProp: *mut SCRIPT_CHARPROP, pGlyphProp: *mut SCRIPT_GLYPHPROP) {
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut initGlyph: ::core::ffi::c_int = 0;
    let mut finaGlyph: ::core::ffi::c_int = 0;
    let mut dirR: INT = 0;
    let mut dirL: INT = 0;
    let mut spaces: *mut BYTE = ::core::ptr::null_mut::<BYTE>();

    spaces = calloc((cGlyphs as usize) as _, (::core::mem::size_of::<BYTE>()) as _) as *mut BYTE;

    if (*psa).fLogicalOrder() as ::core::ffi::c_int != 0 && (*psa).fRTL() as ::core::ffi::c_int != 0
    {
        initGlyph = 0 as ::core::ffi::c_int;
        finaGlyph = cGlyphs as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        dirR = -(1 as INT);
        dirL = 1 as INT;
    } else {
        initGlyph = cGlyphs as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        finaGlyph = 0 as ::core::ffi::c_int;
        dirR = 1 as INT;
        dirL = -(1 as INT);
    }

    i = 0 as ::core::ffi::c_int;
    while i < cGlyphs {
        k = 0 as ::core::ffi::c_int;
        while k < cChars {
            if *pwLogClust.offset(k as isize) as ::core::ffi::c_int == i {
                if *pwcChars.offset(k as isize) as ::core::ffi::c_int == 0x0020 as ::core::ffi::c_int {
                    *spaces.offset(i as isize) = 1 as BYTE;
                }
            }
            k += 1;
        }
        i += 1;
    }

    i = 0 as ::core::ffi::c_int;
    while i < cGlyphs {
        let mut char_index: [::core::ffi::c_int; 20 as usize] = [0; 20 as usize];
        let mut char_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut isInit: BOOL = 0;
        let mut isFinal: BOOL = 0;

        k = USP10_FindGlyphInLogClust(pwLogClust, cChars as ::core::ffi::c_int, i as WORD);
        if k >= 0 as ::core::ffi::c_int {
            while k < cChars && *pwLogClust.offset(k as isize) as ::core::ffi::c_int == i {
                let fresh62 = char_count;
                char_count = char_count + 1;
                char_index[fresh62 as usize] = k;
                k += 1;
            }
        }

        isInit = (i == initGlyph
            || i as INT + dirR > 0 as INT
                && i as INT + dirR < cGlyphs
                && *spaces.offset((i as INT + dirR) as isize) as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as BOOL;
        isFinal = (i == finaGlyph
            || i as INT + dirL > 0 as INT
                && i as INT + dirL < cGlyphs
                && *spaces.offset((i as INT + dirL) as isize) as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as BOOL;

        if char_count == 0 as ::core::ffi::c_int {
            // continue
        } else if char_count == 1 as ::core::ffi::c_int {
            if *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0020 as ::core::ffi::c_int {
                (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_BLANK as WORD);
                (*pCharProp.offset(char_index[0 as usize] as isize)).set_fCanGlyphAlone(1 as WORD);
            } else if *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0640 as ::core::ffi::c_int {
                (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_KASHIDA as WORD);
            } else if *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0633 as ::core::ffi::c_int {
                if isInit == 0 && isFinal == 0 {
                    (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_SEEN_M as WORD);
                } else if isInit != 0 {
                    (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_SEEN as WORD);
                } else {
                    (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
                }
            } else if isInit == 0 {
                if *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0628 as ::core::ffi::c_int {
                    (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_BA as WORD);
                } else if *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0631 as ::core::ffi::c_int {
                    (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_RA as WORD);
                } else if *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0647 as ::core::ffi::c_int {
                    (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_HA as WORD);
                } else if (*pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0627 as ::core::ffi::c_int
                    || *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0625 as ::core::ffi::c_int
                    || *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0623 as ::core::ffi::c_int
                    || *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0622 as ::core::ffi::c_int) {
                    (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_ALEF as WORD);
                } else {
                    (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
                }
            } else if isInit == 0 && isFinal == 0 {
                (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_NORMAL as WORD);
            } else {
                (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
            }
        } else if char_count == 2 as ::core::ffi::c_int {
            if (*pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0628 as ::core::ffi::c_int
                && *pwcChars.offset(char_index[1 as usize] as isize) as ::core::ffi::c_int == 0x0631 as ::core::ffi::c_int)
                || (*pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int == 0x0631 as ::core::ffi::c_int
                    && *pwcChars.offset(char_index[1 as usize] as isize) as ::core::ffi::c_int == 0x0628 as ::core::ffi::c_int)
            {
                (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_BARA as WORD);
            } else if isInit == 0 {
                (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_NORMAL as WORD);
            } else {
                (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
            }
        } else if isInit == 0 && isFinal == 0 {
            (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_ARABIC_NORMAL as WORD);
        } else {
            (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
        }
        i += 1;
    }

    OpenType_GDEF_UpdateGlyphProps(psc, pwGlyphs, cGlyphs as WORD, pwLogClust, cChars as WORD, pGlyphProp);
    UpdateClustersFromGlyphProp(cGlyphs as ::core::ffi::c_int, cChars as ::core::ffi::c_int, pwLogClust, pGlyphProp);
    free(spaces as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn ShapeCharGlyphProp_Hebrew(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwcChars: *const WCHAR,
    cChars: INT,
    mut pwGlyphs: *const WORD,
    cGlyphs: INT,
    mut pwLogClust: *mut WORD,
    mut pCharProp: *mut SCRIPT_CHARPROP,
    mut pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    let mut i: INT;
    let mut k: INT;
    i = 0 as INT;
    while i < cGlyphs {
        let mut char_index: [INT; 20 as usize] =
            [0 as INT; 20 as usize];
        let mut char_count: INT = 0 as INT;

        k = USP10_FindGlyphInLogClust(pwLogClust, cChars as INT, i as WORD);
        if k >= 0 as INT {
            while k < cChars && (*pwLogClust.offset(k as isize)) as INT == i {
                char_index[char_count as usize] = k;
                char_count += 1;
                k += 1;
            }
        }

        if char_count == 0 as INT {
            (*pGlyphProp.offset(i as isize))
                .sva
                .set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
        } else {
            (*pGlyphProp.offset(i as isize))
                .sva
                .set_uJustification(SCRIPT_JUSTIFY_CHARACTER as WORD);
            if char_count == 1 as INT
                && (*pwcChars.offset(char_index[0 as usize] as isize))
                    as INT
                    == 0x0020 as INT
            {
                (*pCharProp.offset(char_index[0 as usize] as isize))
                    .set_fCanGlyphAlone(1 as WORD);
            }
        }
        i += 1;
    }

    OpenType_GDEF_UpdateGlyphProps(
        psc,
        pwGlyphs,
        cGlyphs as WORD,
        pwLogClust,
        cChars as WORD,
        pGlyphProp,
    );
    UpdateClustersFromGlyphProp(
        cGlyphs as INT,
        cChars as INT,
        pwLogClust,
        pGlyphProp,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Thai(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwcChars: *const WCHAR,
    cChars: INT,
    mut pwGlyphs: *const WORD,
    cGlyphs: INT,
    mut pwLogClust: *mut WORD,
    mut pCharProp: *mut SCRIPT_CHARPROP,
    mut pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut finaGlyph: ::core::ffi::c_int = 0;
    let mut dirL: INT = 0;
    if (*psa).fLogicalOrder() == 0 && (*psa).fRTL() as ::core::ffi::c_int != 0 {
        finaGlyph = 0 as ::core::ffi::c_int;
        dirL = -(1 as ::core::ffi::c_int) as INT;
    } else {
        finaGlyph = cGlyphs as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        dirL = 1 as INT;
    }
    OpenType_GDEF_UpdateGlyphProps(
        psc,
        pwGlyphs,
        cGlyphs as WORD,
        pwLogClust,
        cChars as WORD,
        pGlyphProp,
    );
    i = 0 as ::core::ffi::c_int;
    while i < cGlyphs {
        let mut k: ::core::ffi::c_int = 0;
        let mut char_index: [::core::ffi::c_int; 20] =
            [0; 20];
        let mut char_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        k = USP10_FindGlyphInLogClust(pwLogClust, cChars as ::core::ffi::c_int, i as WORD);
        if k >= 0 as ::core::ffi::c_int {
            while k < cChars && *pwLogClust.offset(k as isize) as ::core::ffi::c_int == i {
                char_index[char_count as usize] = k;
                char_count = char_count + 1;
                k += 1;
            }
        }
        if i == finaGlyph {
            let ref mut fresh28 = (*pGlyphProp.offset(i as isize)).sva;
            (*fresh28).set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
        } else {
            let ref mut fresh29 = (*pGlyphProp.offset(i as isize)).sva;
            (*fresh29).set_uJustification(SCRIPT_JUSTIFY_CHARACTER as WORD);
        }
        if !(char_count == 0 as ::core::ffi::c_int) {
            if char_count == 1 as ::core::ffi::c_int
                && *pwcChars.offset(char_index[0 as usize] as isize)
                    as ::core::ffi::c_int
                    == 0x0020 as ::core::ffi::c_int
            {
                let ref mut fresh30 =
                    *pCharProp.offset(char_index[0 as usize] as isize);
                (*fresh30).set_fCanGlyphAlone(1 as WORD);
            }
            if char_count == 1 as ::core::ffi::c_int
                && *pwcChars.offset(char_index[0 as usize] as isize)
                    as ::core::ffi::c_int
                    == 0x0e33 as ::core::ffi::c_int
            {
                let ref mut fresh31 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh31).set_fClusterStart(0 as WORD);
            }
        }
        i += 1;
    }
    UpdateClustersFromGlyphProp(cGlyphs, cChars, pwLogClust, pGlyphProp);
    i = 0 as ::core::ffi::c_int;
    while i < cGlyphs {
        if (*pGlyphProp.offset(i as isize)).sva.fClusterStart() == 0 {
            let ref mut fresh32 = (*pGlyphProp.offset((i as INT - dirL) as isize)).sva;
            (*fresh32).set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
        }
        i += 1;
    }
}

unsafe extern "C" fn ShapeCharGlyphProp_None(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *const WCHAR, cChars: INT, pwGlyphs: *const WORD, cGlyphs: INT, pwLogClust: *mut WORD, pCharProp: *mut SCRIPT_CHARPROP, pGlyphProp: *mut SCRIPT_GLYPHPROP) {
    let mut i: ::core::ffi::c_int;
    let mut k: ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < cGlyphs {
        let mut char_index: [::core::ffi::c_int; 20] = [0; 20];
        let mut char_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

        k = USP10_FindGlyphInLogClust(pwLogClust, cChars as ::core::ffi::c_int, i as WORD);
        if k >= 0 as ::core::ffi::c_int {
            while k < cChars && *pwLogClust.offset(k as isize) as ::core::ffi::c_int == i {
                char_index[char_count as usize] = k;
                char_count = char_count + 1;
                k += 1;
            }
        }

        if !(char_count == 0 as ::core::ffi::c_int) {
            if char_count == 1 as ::core::ffi::c_int
                && *pwcChars.offset(char_index[0 as usize] as isize) as ::core::ffi::c_int
                    == 0x0020 as ::core::ffi::c_int
            {
                (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_CHARACTER as WORD);
                (*pCharProp.offset(char_index[0 as usize] as isize)).set_fCanGlyphAlone(1 as WORD);
            } else {
                (*pGlyphProp.offset(i as isize)).sva.set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
            }
        }
        i += 1;
    }
    OpenType_GDEF_UpdateGlyphProps(psc, pwGlyphs, cGlyphs as WORD, pwLogClust, cChars as WORD, pGlyphProp);
    UpdateClustersFromGlyphProp(cGlyphs as ::core::ffi::c_int, cChars as ::core::ffi::c_int, pwLogClust, pGlyphProp);
}

unsafe extern "C" fn ShapeCharGlyphProp_Tibet(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *const WCHAR, cChars: INT, pwGlyphs: *const WORD, cGlyphs: INT, pwLogClust: *mut WORD, pCharProp: *mut SCRIPT_CHARPROP, pGlyphProp: *mut SCRIPT_GLYPHPROP) {
    let mut i: INT;
    let mut k: INT;

    i = 0;
    while i < cGlyphs {
        let mut char_index: [INT; 20] = [0; 20];
        let mut char_count: INT = 0;

        k = USP10_FindGlyphInLogClust(pwLogClust, cChars, i as WORD);
        if k >= 0 {
            while k < cChars && *pwLogClust.offset(k as isize) as INT == i {
                char_index[char_count as usize] = k;
                char_count += 1;
                k += 1;
            }
        }

        if char_count != 0 {
            if char_count == 1 && *pwcChars.offset(char_index[0 as usize] as isize) as INT == 0x0020 {
                let ref mut fresh0 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh0).set_uJustification(SCRIPT_JUSTIFY_BLANK as WORD);
                let ref mut fresh1 = *pCharProp.offset(char_index[0 as usize] as isize);
                (*fresh1).set_fCanGlyphAlone(1 as WORD);
            } else {
                let ref mut fresh2 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh2).set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
            }
        }
        i += 1;
    }
    OpenType_GDEF_UpdateGlyphProps(psc, pwGlyphs, cGlyphs as WORD, pwLogClust, cChars as WORD, pGlyphProp);
    UpdateClustersFromGlyphProp(cGlyphs, cChars, pwLogClust, pGlyphProp);

    /* Tibeten script does not set sva.fDiacritic or sva.fZeroWidth */
    i = 0;
    while i < cGlyphs {
        if (*pGlyphProp.offset(i as isize)).sva.fClusterStart() == 0 {
            let ref mut fresh3 = (*pGlyphProp.offset(i as isize)).sva;
            (*fresh3).set_fDiacritic(0 as WORD);
            let ref mut fresh4 = (*pGlyphProp.offset(i as isize)).sva;
            (*fresh4).set_fZeroWidth(0 as WORD);
        }
        i += 1;
    }
}

unsafe extern "C" fn ShapeCharGlyphProp_BaseIndic(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwcChars: *const WCHAR,
    cChars: INT,
    mut pwGlyphs: *const WORD,
    cGlyphs: INT,
    mut pwLogClust: *mut WORD,
    mut pCharProp: *mut SCRIPT_CHARPROP,
    mut pGlyphProp: *mut SCRIPT_GLYPHPROP,
    mut lexical: lexical_function,
    mut use_syllables: BOOL,
    mut override_gsub: BOOL,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    OpenType_GDEF_UpdateGlyphProps(
        psc,
        pwGlyphs,
        cGlyphs as WORD,
        pwLogClust,
        cChars as WORD,
        pGlyphProp,
    );
    i = 0 as ::core::ffi::c_int;
    while i < cGlyphs {
        let mut char_index: [::core::ffi::c_int; 20] =
            [0; 20];
        let mut char_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        k = USP10_FindGlyphInLogClust(pwLogClust, cChars as ::core::ffi::c_int, i as WORD);
        if k >= 0 as ::core::ffi::c_int {
            while k < cChars && *pwLogClust.offset(k as isize) as ::core::ffi::c_int == i {
                let fresh40 = char_count;
                char_count = char_count + 1;
                char_index[fresh40 as usize] = k;
                k += 1;
            }
        }
        if override_gsub != 0 {
            (*pGlyphProp.offset(i as isize)).sva.set_fDiacritic(FALSE as WORD);
            (*pGlyphProp.offset(i as isize)).sva.set_fZeroWidth(FALSE as WORD);
        }
        if char_count == 0 as ::core::ffi::c_int {
            (*pGlyphProp.offset(i as isize))
                .sva
                .set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
            i += 1;
            continue;
        }
        if char_count == 1 as ::core::ffi::c_int
            && *pwcChars.offset(char_index[0 as usize] as isize)
                as ::core::ffi::c_int
                == 0x0020 as ::core::ffi::c_int
        {
            (*pGlyphProp.offset(i as isize))
                .sva
                .set_uJustification(SCRIPT_JUSTIFY_BLANK as WORD);
            (*pCharProp.offset(char_index[0 as usize] as isize))
                .set_fCanGlyphAlone(1 as WORD);
        } else {
            (*pGlyphProp.offset(i as isize))
                .sva
                .set_uJustification(SCRIPT_JUSTIFY_NONE as WORD);
        }
        (*pGlyphProp.offset(i as isize))
            .sva
            .set_fClusterStart(0 as WORD);
        k = 0 as ::core::ffi::c_int;
        while k < char_count && (*pGlyphProp.offset(i as isize)).sva.fClusterStart() == 0 {
            match (lexical.unwrap_unchecked())(*pwcChars.offset(char_index[k as usize] as isize)) {
                3 | 2 | 4 | 5 | 9 | 0 => {}
                6 | 7 => {
                    if *pwcChars
                        .offset((char_index[k as usize] - 1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int
                        == 0x0020 as ::core::ffi::c_int
                        || *pwcChars
                            .offset((char_index[k as usize] + 1 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_int
                            == 0x0020 as ::core::ffi::c_int
                    {
                        (*pGlyphProp.offset(i as isize))
                            .sva
                            .set_fClusterStart(1 as WORD);
                    } else {
                        k = char_count;
                    }
                }
                _ => {
                    (*pGlyphProp.offset(i as isize))
                        .sva
                        .set_fClusterStart(1 as WORD);
                }
            }
            k += 1;
        }
        i += 1;
    }
    if use_syllables != 0 {
        let mut syllables: *mut IndicSyllable = ::core::ptr::null_mut::<IndicSyllable>();
        let mut syllable_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut modern: BOOL = get_GSUB_Indic2(psa, psc);
        Indic_ParseSyllables(
            hdc,
            psa,
            psc,
            pwcChars,
            cChars as ::core::ffi::c_uint,
            core::ptr::addr_of_mut!(syllables),
            core::ptr::addr_of_mut!(syllable_count),
            lexical,
            modern,
        );
        i = 0 as ::core::ffi::c_int;
        while i < syllable_count {
            let mut j: ::core::ffi::c_int = 0;
            let mut g: WORD = *pwLogClust.offset((*syllables.offset(i as isize)).start as isize);
            j = (*syllables.offset(i as isize)).start as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            while j <= (*syllables.offset(i as isize)).end {
                if *pwLogClust.offset(j as isize) as ::core::ffi::c_int != g as ::core::ffi::c_int {
                    (*pGlyphProp.offset(*pwLogClust.offset(j as isize) as isize))
                        .sva
                        .set_fClusterStart(0 as WORD);
                    *pwLogClust.offset(j as isize) = g;
                }
                j += 1;
            }
            i += 1;
        }
        free(syllables as *mut ::core::ffi::c_void);
    }
    UpdateClustersFromGlyphProp(
        cGlyphs as ::core::ffi::c_int,
        cChars as ::core::ffi::c_int,
        pwLogClust,
        pGlyphProp,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Sinhala(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwcChars: *const WCHAR,
    cChars: INT,
    mut pwGlyphs: *const WORD,
    cGlyphs: INT,
    mut pwLogClust: *mut WORD,
    mut pCharProp: *mut SCRIPT_CHARPROP,
    mut pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    ShapeCharGlyphProp_BaseIndic(
        hdc,
        psc,
        psa,
        pwcChars,
        cChars,
        pwGlyphs,
        cGlyphs,
        pwLogClust,
        pCharProp,
        pGlyphProp,
        Some(sinhala_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Devanagari(
    hdc: HDC,
    psc: *mut ScriptCache,
    psa: *mut SCRIPT_ANALYSIS,
    pwcChars: *const WCHAR,
    cChars: INT,
    pwGlyphs: *const WORD,
    cGlyphs: INT,
    pwLogClust: *mut WORD,
    pCharProp: *mut SCRIPT_CHARPROP,
    pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    ShapeCharGlyphProp_BaseIndic(
        hdc,
        psc,
        psa,
        pwcChars,
        cChars,
        pwGlyphs,
        cGlyphs,
        pwLogClust,
        pCharProp,
        pGlyphProp,
        Some(devanagari_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        (TRUE) as BOOL,
        (TRUE) as BOOL,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Bengali(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwcChars: *const WCHAR,
    cChars: INT,
    mut pwGlyphs: *const WORD,
    cGlyphs: INT,
    mut pwLogClust: *mut WORD,
    mut pCharProp: *mut SCRIPT_CHARPROP,
    mut pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    ShapeCharGlyphProp_BaseIndic(
        hdc,
        psc,
        psa,
        pwcChars,
        cChars,
        pwGlyphs,
        cGlyphs,
        pwLogClust,
        pCharProp,
        pGlyphProp,
        Some(bengali_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        (TRUE) as BOOL,
        (TRUE) as BOOL,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Gurmukhi(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *const WCHAR, cChars: INT, pwGlyphs: *const WORD, cGlyphs: INT, pwLogClust: *mut WORD, pCharProp: *mut SCRIPT_CHARPROP, pGlyphProp: *mut SCRIPT_GLYPHPROP) {
    ShapeCharGlyphProp_BaseIndic(hdc, psc, psa, pwcChars, cChars, pwGlyphs, cGlyphs, pwLogClust, pCharProp, pGlyphProp, Some(gurmukhi_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int), (TRUE) as BOOL, (TRUE) as BOOL);
}

unsafe extern "C" fn ShapeCharGlyphProp_Gujarati(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *const WCHAR, cChars: INT, pwGlyphs: *const WORD, cGlyphs: INT, pwLogClust: *mut WORD, pCharProp: *mut SCRIPT_CHARPROP, pGlyphProp: *mut SCRIPT_GLYPHPROP) {
    ShapeCharGlyphProp_BaseIndic(
        hdc,
        psc,
        psa,
        pwcChars,
        cChars,
        pwGlyphs,
        cGlyphs,
        pwLogClust,
        pCharProp,
        pGlyphProp,
        Some(gujarati_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        (TRUE) as BOOL,
        (TRUE) as BOOL,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Oriya(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *const WCHAR, cChars: INT, pwGlyphs: *const WORD, cGlyphs: INT, pwLogClust: *mut WORD, pCharProp: *mut SCRIPT_CHARPROP, pGlyphProp: *mut SCRIPT_GLYPHPROP) {
    ShapeCharGlyphProp_BaseIndic(hdc, psc, psa, pwcChars, cChars, pwGlyphs, cGlyphs, pwLogClust, pCharProp, pGlyphProp, Some(oriya_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int), (TRUE) as BOOL, (TRUE) as BOOL);
}

unsafe extern "C" fn ShapeCharGlyphProp_Tamil(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwcChars: *const WCHAR,
    cChars: INT,
    mut pwGlyphs: *const WORD,
    cGlyphs: INT,
    mut pwLogClust: *mut WORD,
    mut pCharProp: *mut SCRIPT_CHARPROP,
    mut pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    ShapeCharGlyphProp_BaseIndic(
        hdc,
        psc,
        psa,
        pwcChars,
        cChars,
        pwGlyphs,
        cGlyphs,
        pwLogClust,
        pCharProp,
        pGlyphProp,
        Some(tamil_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        (TRUE) as BOOL,
        (TRUE) as BOOL,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Telugu(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwcChars: *const WCHAR,
    cChars: INT,
    mut pwGlyphs: *const WORD,
    cGlyphs: INT,
    mut pwLogClust: *mut WORD,
    mut pCharProp: *mut SCRIPT_CHARPROP,
    mut pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    ShapeCharGlyphProp_BaseIndic(
        hdc,
        psc,
        psa,
        pwcChars,
        cChars,
        pwGlyphs,
        cGlyphs,
        pwLogClust,
        pCharProp,
        pGlyphProp,
        Some(telugu_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        (TRUE) as BOOL,
        (TRUE) as BOOL,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Kannada(
    hdc: HDC,
    psc: *mut ScriptCache,
    psa: *mut SCRIPT_ANALYSIS,
    pwcChars: *const WCHAR,
    cChars: INT,
    pwGlyphs: *const WORD,
    cGlyphs: INT,
    pwLogClust: *mut WORD,
    pCharProp: *mut SCRIPT_CHARPROP,
    pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    ShapeCharGlyphProp_BaseIndic(
        hdc,
        psc,
        psa,
        pwcChars,
        cChars,
        pwGlyphs,
        cGlyphs,
        pwLogClust,
        pCharProp,
        pGlyphProp,
        Some(kannada_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        (TRUE) as BOOL,
        (TRUE) as BOOL,
    );
}

unsafe extern "C" fn ShapeCharGlyphProp_Malayalam(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *const WCHAR, cChars: INT, pwGlyphs: *const WORD, cGlyphs: INT, pwLogClust: *mut WORD, pCharProp: *mut SCRIPT_CHARPROP, pGlyphProp: *mut SCRIPT_GLYPHPROP) {
    ShapeCharGlyphProp_BaseIndic(hdc, psc, psa, pwcChars, cChars, pwGlyphs, cGlyphs, pwLogClust, pCharProp, pGlyphProp, Some(malayalam_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int), (TRUE) as BOOL, (TRUE) as BOOL);
}

unsafe extern "C" fn ShapeCharGlyphProp_Khmer(
    hdc: HDC,
    psc: *mut ScriptCache,
    psa: *mut SCRIPT_ANALYSIS,
    pwcChars: *const WCHAR,
    cChars: INT,
    pwGlyphs: *const WORD,
    cGlyphs: INT,
    pwLogClust: *mut WORD,
    pCharProp: *mut SCRIPT_CHARPROP,
    pGlyphProp: *mut SCRIPT_GLYPHPROP,
) {
    ShapeCharGlyphProp_BaseIndic(
        hdc,
        psc,
        psa,
        pwcChars,
        cChars,
        pwGlyphs,
        cGlyphs,
        pwLogClust,
        pCharProp,
        pGlyphProp,
        Some(khmer_lex as unsafe extern "C" fn(WCHAR) -> ::core::ffi::c_int),
        (TRUE) as BOOL,
        (TRUE) as BOOL,
    );
}
#[no_mangle]
pub unsafe extern "C" fn SHAPE_CharGlyphProp(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *const WCHAR, cChars: INT, pwGlyphs: *const WORD, cGlyphs: INT, pwLogClust: *mut WORD, pCharProp: *mut SCRIPT_CHARPROP, pGlyphProp: *mut SCRIPT_GLYPHPROP) {
    load_ot_tables(hdc, psc);

    if ShapingData[(*psa).eScript() as usize].charGlyphPropProc.is_some() {
        (ShapingData[(*psa).eScript() as usize].charGlyphPropProc.unwrap_unchecked())(hdc, psc, psa, pwcChars, cChars, pwGlyphs, cGlyphs, pwLogClust, pCharProp, pGlyphProp);
    } else {
        ShapeCharGlyphProp_Default(psc, psa, pwcChars, cChars, pwGlyphs, cGlyphs, pwLogClust, pCharProp, pGlyphProp);
    }
}
#[no_mangle]
pub unsafe extern "C" fn SHAPE_ContextualShaping(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwcChars: *mut WCHAR, cChars: INT, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, pwLogClust: *mut WORD) -> HRESULT {
    load_ot_tables(hdc, psc);

    if let Some(contextProc) = ShapingData[(*psa).eScript() as usize].contextProc {
        return contextProc(hdc, psc, psa, pwcChars, cChars, pwOutGlyphs, pcGlyphs, cMaxGlyphs, pwLogClust);
    }
    return S_OK;
}

unsafe extern "C" fn SHAPE_ApplyOpenTypeFeatures(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
    mut psa: *mut SCRIPT_ANALYSIS,
    mut pwOutGlyphs: *mut WORD,
    mut pcGlyphs: *mut INT,
    mut cMaxGlyphs: INT,
    mut cChars: INT,
    mut rpRangeProperties: *const TEXTRANGE_PROPERTIES,
    mut pwLogClust: *mut WORD,
) {
    let mut i: ::core::ffi::c_int;
    let mut dirL: INT;

    if rpRangeProperties.is_null() {
        return;
    }

    load_ot_tables(hdc, psc);

    if (*psc).GSUB_Table.is_null() {
        return;
    }

    if (*(&raw mut scriptInformation as *mut scriptData).offset((*psa).eScript() as isize))
        .a
        .fRTL() as ::core::ffi::c_int
        != 0
        && ((*psa).fLogicalOrder() == 0 || (*psa).fRTL() == 0)
    {
        dirL = (-(1)) as INT;
    } else {
        dirL = (1) as INT;
    }

    i = (0) as ::core::ffi::c_int;
    while i < (*rpRangeProperties).cotfRecords {
        if (*(*rpRangeProperties).potfRecords.offset(i as isize)).lParameter
            > (0) as LONG
        {
            apply_GSUB_feature(
                hdc,
                psa,
                psc,
                pwOutGlyphs,
                dirL as ::core::ffi::c_int,
                pcGlyphs,
                cChars,
                &raw mut (*(*rpRangeProperties).potfRecords.offset(i as isize)).tagFeature
                    as *const ::core::ffi::c_char,
                pwLogClust,
            );
        }
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn SHAPE_ApplyDefaultOpentypeFeatures(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwOutGlyphs: *mut WORD, pcGlyphs: *mut INT, cMaxGlyphs: INT, cChars: INT, pwLogClust: *mut WORD) {
    let mut rpRangeProperties: *const TEXTRANGE_PROPERTIES;
    rpRangeProperties = &raw const (*(&raw const ShapingData as *const ScriptShapeData).offset((*psa).eScript() as isize)).defaultTextRange;

    SHAPE_ApplyOpenTypeFeatures(hdc, psc, psa, pwOutGlyphs, pcGlyphs, cMaxGlyphs, cChars, rpRangeProperties, pwLogClust);
}
#[no_mangle]
pub unsafe extern "C" fn SHAPE_ApplyOpenTypePositions(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, pwGlyphs: *const WORD, cGlyphs: INT, piAdvance: *mut ::core::ffi::c_int, pGoffset: *mut GOFFSET) {
    let rpRangeProperties: *const TEXTRANGE_PROPERTIES = &raw const (*(&raw const ShapingData as *const ScriptShapeData).offset((*psa).eScript() as isize)).defaultGPOSTextRange;
    let mut i: ::core::ffi::c_int;

    load_ot_tables(hdc, psc);

    if (*psc).GPOS_Table.is_null() || (*psc).otm.is_null() {
        return;
    }

    i = 0;
    while i < (*rpRangeProperties).cotfRecords {
        if (*(*rpRangeProperties).potfRecords.offset(i as isize)).lParameter > 0 {
            let mut feature: *mut LoadedFeature = ::core::ptr::null_mut::<LoadedFeature>();

            feature = load_OT_feature(
                hdc,
                psa,
                psc,
                FEATURE_GPOS_TABLE as ::core::ffi::c_char,
                &raw const (*(*rpRangeProperties).potfRecords.offset(i as isize)).tagFeature as *const ::core::ffi::c_char,
            );
            if !feature.is_null() {
                GPOS_apply_feature(
                    psc,
                    (*psc).otm,
                    &raw mut (*psc).lf,
                    psa,
                    piAdvance,
                    feature,
                    pwGlyphs,
                    cGlyphs,
                    pGoffset,
                );
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn SHAPE_CheckFontForRequiredFeatures(mut hdc: HDC, mut psc: *mut ScriptCache, mut psa: *mut SCRIPT_ANALYSIS) -> HRESULT {
    let mut feature: *mut LoadedFeature;
    let mut i: ::core::ffi::c_int;

    if ShapingData[(*psa).eScript() as usize].requiredFeatures.is_null() {
        return S_OK;
    }

    load_ot_tables(hdc, psc);

    /* we need to have at least one of the required features */
    i = 0;
    while !(*ShapingData[(*psa).eScript() as usize]
        .requiredFeatures
        .offset(i as isize))
    .is_null()
    {
        feature = load_OT_feature(
            hdc,
            psa,
            psc,
            FEATURE_ALL_TABLES as ::core::ffi::c_char,
            *ShapingData[(*psa).eScript() as usize]
                .requiredFeatures
                .offset(i as isize),
        );
        if !feature.is_null() {
            return S_OK;
        }
        i += 1;
    }

    return USP_E_SCRIPT_NOT_IN_FONT;
}

#[no_mangle]
pub unsafe extern "C" fn SHAPE_GetFontScriptTags(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, cMaxTags: ::core::ffi::c_int, pScriptTags: *mut OPENTYPE_TAG, pcTags: *mut ::core::ffi::c_int) -> HRESULT {
    let mut hr: HRESULT;
    let mut searching: OPENTYPE_TAG = 0x00000000;

    load_ot_tables(hdc, psc);

    if !psa.is_null()
        && (*(core::ptr::addr_of_mut!(scriptInformation) as *mut scriptData).offset((*psa).eScript() as isize))
            .scriptTag
            != 0
    {
        searching = (*(core::ptr::addr_of_mut!(scriptInformation) as *mut scriptData)
            .offset((*psa).eScript() as isize))
        .scriptTag;
    }

    hr = OpenType_GetFontScriptTags(psc, searching, cMaxTags, pScriptTags, pcTags);
    if hr < 0 {
        *pcTags = 0;
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn SHAPE_GetFontLanguageTags(mut hdc: HDC, mut psc: *mut ScriptCache, mut psa: *mut SCRIPT_ANALYSIS, mut tagScript: OPENTYPE_TAG, mut cMaxTags: ::core::ffi::c_int, mut pLangSysTags: *mut OPENTYPE_TAG, mut pcTags: *mut ::core::ffi::c_int) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut searching: OPENTYPE_TAG = 0x00000000;
    let mut fellback: BOOL = (FALSE as i32);

    load_ot_tables(hdc, psc);

    if !psa.is_null() && (*psc).userLang != 0 {
        searching = (*psc).userLang;
    }

    hr = OpenType_GetFontLanguageTags(psc, tagScript, searching, cMaxTags, pLangSysTags, pcTags);
    if hr < 0 {
        fellback = (TRUE as i32);
        hr = OpenType_GetFontLanguageTags(
            psc,
            ('n' as i32 as OPENTYPE_TAG) << 24 as ::core::ffi::c_int
                | ('t' as i32 as OPENTYPE_TAG) << 16 as ::core::ffi::c_int
                | ('a' as i32 as OPENTYPE_TAG) << 8 as ::core::ffi::c_int
                | 'l' as i32 as OPENTYPE_TAG,
            searching,
            cMaxTags,
            pLangSysTags,
            pcTags,
        );
    }

    if hr < 0 || fellback != 0 {
        *pcTags = 0;
    }
    if hr >= 0 && fellback != 0 && !psa.is_null() {
        hr = E_INVALIDARG;
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn SHAPE_GetFontFeatureTags(hdc: HDC, psc: *mut ScriptCache, psa: *mut SCRIPT_ANALYSIS, tagScript: OPENTYPE_TAG, tagLangSys: OPENTYPE_TAG, cMaxTags: ::core::ffi::c_int, pFeatureTags: *mut OPENTYPE_TAG, pcTags: *mut ::core::ffi::c_int) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut filter: BOOL = (FALSE as i32);

    load_ot_tables(hdc, psc);

    if !psa.is_null()
        && (*(core::ptr::addr_of_mut!(scriptInformation) as *mut scriptData)
            .offset((*psa).eScript() as isize))
            .scriptTag
            != 0
    {
        FIXME!("Filtering not implemented\n");
        filter = (TRUE as i32);
    }

    hr = OpenType_GetFontFeatureTags(
        psc,
        tagScript,
        tagLangSys,
        filter,
        0x00000000,
        (FEATURE_ALL_TABLES as i8),
        cMaxTags,
        pFeatureTags,
        pcTags,
        core::ptr::null_mut(),
    );

    if hr < 0 {
        *pcTags = 0;
    }
    return hr;
}
