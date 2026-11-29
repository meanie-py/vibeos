use crate::msxml3::bsc::bind_url;
use crate::msxml3::bsc::create_moniker_from_url;
use crate::msxml3::bsc::detach_bsc;
use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::get_typeinfo;
use crate::msxml3::dispex::init_dispex;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut FeatureExternalGeneralEntitiesW: [WCHAR; 54] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut FeatureExternalParameterEntitiesW: [WCHAR; 56] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut FeatureLexicalHandlerParEntitiesW: [WCHAR; 63] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut FeatureProhibitDTDW: [WCHAR; 13] = [
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut FeatureNamespacesW: [WCHAR; 39] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut FeatureNamespacePrefixesW: [WCHAR; 47] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut ExhaustiveErrorsW: [WCHAR; 18] = [
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut SchemaValidationW: [WCHAR; 18] = [
    's' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut saxreader_feature_map: [saxreader_feature_pair; 8] = unsafe {
    [
        saxreader_feature_pair {
            feature: ExhaustiveErrors,
            name: &raw const ExhaustiveErrorsW as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: ExternalGeneralEntities,
            name: &raw const FeatureExternalGeneralEntitiesW as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: ExternalParameterEntities,
            name: &raw const FeatureExternalParameterEntitiesW as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: LexicalHandlerParEntities,
            name: &raw const FeatureLexicalHandlerParEntitiesW as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: NamespacePrefixes,
            name: &raw const FeatureNamespacePrefixesW as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: Namespaces,
            name: &raw const FeatureNamespacesW as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: ProhibitDTD,
            name: &raw const FeatureProhibitDTDW as *const WCHAR,
        },
        saxreader_feature_pair {
            feature: SchemaValidation,
            name: &raw const SchemaValidationW as *const WCHAR,
        },
    ]
};

static mut empty_str: WCHAR = 0;

static mut PropertyCharsetW: [WCHAR; 8] = [
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyXmlDeclVersionW: [WCHAR; 16] = [
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyDeclHandlerW: [WCHAR; 50] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyDomNodeW: [WCHAR; 39] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyInputSourceW: [WCHAR; 13] = [
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyLexicalHandlerW: [WCHAR; 46] = [
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyMaxElementDepthW: [WCHAR; 18] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyMaxXMLSizeW: [WCHAR; 13] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertySchemaDeclHandlerW: [WCHAR; 27] = [
    's' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyXMLDeclEncodingW: [WCHAR; 17] = [
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyXMLDeclStandaloneW: [WCHAR; 19] = [
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyXMLDeclVersionW: [WCHAR; 16] = [
    'x' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut saxreader_iface_tids: [tid_t; 2] = [IVBSAXXMLReader_tid, NULL_tid];

static mut saxreader_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IVBSAXXMLReader_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const saxreader_iface_tids as *const tid_t,
    }
};

pub type saxreader_feature = i32;
pub const FeatureUnknown: saxreader_feature = 0;
pub const ExhaustiveErrors: saxreader_feature = 1 << 1;
pub const ExternalGeneralEntities: saxreader_feature = 1 << 2;
pub const ExternalParameterEntities: saxreader_feature = 1 << 3;
pub const ForcedResync: saxreader_feature = 1 << 4;
pub const NamespacePrefixes: saxreader_feature = 1 << 5;
pub const Namespaces: saxreader_feature = 1 << 6;
pub const ParameterEntities: saxreader_feature = 1 << 7;
pub const PreserveSystemIndentifiers: saxreader_feature = 1 << 8;
pub const ProhibitDTD: saxreader_feature = 1 << 9;
pub const SchemaValidation: saxreader_feature = 1 << 10;
pub const ServerHttpRequest: saxreader_feature = 1 << 11;
pub const SuppressValidationfatalError: saxreader_feature = 1 << 12;
pub const UseInlineSchema: saxreader_feature = 1 << 13;
pub const UseSchemaLocation: saxreader_feature = 1 << 14;
pub const LexicalHandlerParEntities: saxreader_feature = 1 << 15;

#[repr(C)]
pub struct saxreader_feature_pair {
    pub feature: saxreader_feature,
    pub name: *const WCHAR,
}

#[repr(C)]
pub struct bstrpool {
    pub pool: *mut BSTR,
    pub index: u32,
    pub len: u32,
}

#[repr(C)]
pub struct ns {
    pub prefix: BSTR,
    pub uri: BSTR,
}

#[repr(C)]
pub struct element_entry {
    pub entry: list,
    pub prefix: BSTR,
    pub local: BSTR,
    pub qname: BSTR,
    pub ns: *mut ns,
    pub ns_count: i32,
}

pub const SAXContentHandler: i32 = 0;
pub const SAXDeclHandler: i32 = 1;
pub const SAXDTDHandler: i32 = 2;
pub const SAXEntityResolver: i32 = 3;
pub const SAXErrorHandler: i32 = 4;
pub const SAXLexicalHandler: i32 = 5;
pub const SAXHandler_Last: i32 = 6;
pub type saxhandler_type = i32;

#[repr(C)]
pub struct saxanyhandler_iface {
    pub handler: *mut IUnknown,
    pub vbhandler: *mut IUnknown,
}

#[repr(C)]
pub struct saxcontenthandler_iface {
    pub handler: *mut ISAXContentHandler,
    pub vbhandler: *mut IVBSAXContentHandler,
}

#[repr(C)]
pub struct saxerrorhandler_iface {
    pub handler: *mut ISAXErrorHandler,
    pub vbhandler: *mut IVBSAXErrorHandler,
}

#[repr(C)]
pub struct saxlexicalhandler_iface {
    pub handler: *mut ISAXLexicalHandler,
    pub vbhandler: *mut IVBSAXLexicalHandler,
}

#[repr(C)]
pub struct saxentityresolver_iface {
    pub handler: *mut ISAXEntityResolver,
    pub vbhandler: *mut IVBSAXEntityResolver,
}

#[repr(C)]
pub union saxhandler_iface_u {
    pub content: core::mem::ManuallyDrop<saxcontenthandler_iface>,
    pub entityresolver: core::mem::ManuallyDrop<saxentityresolver_iface>,
    pub error: core::mem::ManuallyDrop<saxerrorhandler_iface>,
    pub lexical: core::mem::ManuallyDrop<saxlexicalhandler_iface>,
    pub anyhandler: core::mem::ManuallyDrop<saxanyhandler_iface>,
}

#[repr(C)]
pub struct saxhandler_iface {
    pub u: saxhandler_iface_u,
}

#[repr(C)]
pub struct saxreader {
    pub dispex: DispatchEx,
    pub IVBSAXXMLReader_iface: IVBSAXXMLReader,
    pub ISAXXMLReader_iface: ISAXXMLReader,
    pub ref_: i32,
    pub saxhandlers: [saxhandler_iface; SAXHandler_Last as usize],
    pub sax: xmlSAXHandler,
    pub isParsing: BOOL,
    pub pool: bstrpool,
    pub features: saxreader_feature,
    pub xmldecl_version: BSTR,
    pub version: MSXML_VERSION,
}

#[repr(C)]
pub struct _attributes {
    pub szLocalname: BSTR,
    pub szURI: BSTR,
    pub szValue: BSTR,
    pub szQName: BSTR,
}

#[repr(C)]
pub struct saxlocator {
    pub IVBSAXLocator_iface: IVBSAXLocator,
    pub ISAXLocator_iface: ISAXLocator,
    pub IVBSAXAttributes_iface: IVBSAXAttributes,
    pub ISAXAttributes_iface: ISAXAttributes,
    pub ref_: i32,
    pub saxreader: *mut saxreader,
    pub ret: HRESULT,
    pub pParserCtxt: xmlParserCtxtPtr,
    pub publicId: BSTR,
    pub systemId: BSTR,
    pub line: i32,
    pub column: i32,
    pub vbInterface: BOOL,
    pub elements: list,
    pub namespaceUri: BSTR,
    pub attr_alloc_count: i32,
    pub attr_count: i32,
    pub attributes: *mut _attributes,
}

unsafe extern "C" fn get_saxreader_feature(name: *const WCHAR) -> saxreader_feature {
    let mut min: ::core::ffi::c_int;
    let mut max: ::core::ffi::c_int;
    let mut n: ::core::ffi::c_int;
    let mut c: ::core::ffi::c_int;

    min = 0;
    max = ARRAY_SIZE!(saxreader_feature_map) as ::core::ffi::c_int - 1;

    while min <= max {
        n = (min + max) / 2;

        c = wcscmp(saxreader_feature_map[n as usize].name, name);
        if c == 0 {
            return saxreader_feature_map[n as usize].feature;
        }

        if c > 0 {
            max = n - 1;
        } else {
            min = n + 1;
        }
    }

    return FeatureUnknown;
}

unsafe extern "C" fn saxreader_put_handler(reader: *mut saxreader, type_: saxhandler_type, ptr: *mut core::ffi::c_void, vb: BOOL) -> HRESULT {
    let iface: *mut saxanyhandler_iface = core::ptr::addr_of_mut!(
        (*(core::ptr::addr_of_mut!((*reader).saxhandlers) as *mut saxhandler_iface).offset(type_ as isize)).u.anyhandler
    ) as *mut saxanyhandler_iface;
    let unk: *mut IUnknown = ptr as *mut IUnknown;

    if !unk.is_null() {
        IUnknown_AddRef(unk);
    }

    if (vb != 0 && !(*iface).vbhandler.is_null()) || (vb == 0 && !(*iface).handler.is_null()) {
        IUnknown_Release(if vb != 0 { (*iface).vbhandler } else { (*iface).handler });
    }

    if vb != 0 {
        (*iface).vbhandler = unk;
    } else {
        (*iface).handler = unk;
    }

    return S_OK;
}

unsafe extern "C" fn saxreader_get_handler(reader: *const saxreader, type_: saxhandler_type, vb: BOOL, ret: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let iface: *const saxanyhandler_iface = core::ptr::addr_of!((*reader).saxhandlers[type_ as usize].u.anyhandler) as *const saxanyhandler_iface;

    if ret.is_null() { return E_POINTER; }

    if (vb != 0 && !(*iface).vbhandler.is_null()) || (vb == 0 && !(*iface).handler.is_null())
    {
        if vb != 0 {
            IUnknown_AddRef((*iface).vbhandler);
        } else {
            IUnknown_AddRef((*iface).handler);
        }
    }

    *ret = (if vb != 0 { (*iface).vbhandler } else { (*iface).handler }) as *mut ::core::ffi::c_void;

    return S_OK;
}

unsafe extern "C" fn saxreader_get_contenthandler(reader: *mut saxreader) -> *mut saxcontenthandler_iface {
    return core::ptr::addr_of_mut!((*reader).saxhandlers[SAXContentHandler as usize].u.content) as *mut saxcontenthandler_iface;
}

unsafe extern "C" fn saxreader_get_errorhandler(reader: *mut saxreader) -> *mut saxerrorhandler_iface {
    return &raw mut (*reader).saxhandlers[SAXErrorHandler as usize].u.error as *mut saxerrorhandler_iface;
}

unsafe extern "C" fn saxreader_get_lexicalhandler(reader: *mut saxreader) -> *mut saxlexicalhandler_iface {
    return core::ptr::addr_of_mut!((*reader).saxhandlers[SAXLexicalHandler as usize].u.lexical) as *mut _;
}

unsafe extern "C" fn impl_from_IVBSAXXMLReader(mut iface: *mut IVBSAXXMLReader) -> *mut saxreader {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(saxreader, IVBSAXXMLReader_iface),
    ) as *mut saxreader;
}

unsafe extern "C" fn impl_from_ISAXXMLReader(mut iface: *mut ISAXXMLReader) -> *mut saxreader {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(saxreader, ISAXXMLReader_iface)) as *mut saxreader;
}

unsafe extern "C" fn impl_from_IVBSAXLocator(iface: *mut IVBSAXLocator) -> *mut saxlocator {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(saxlocator, IVBSAXLocator_iface)))
        as *mut saxlocator;
}

unsafe extern "C" fn impl_from_ISAXLocator(iface: *mut ISAXLocator) -> *mut saxlocator {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(saxlocator, ISAXLocator_iface)) as *mut saxlocator;
}

unsafe extern "C" fn impl_from_IVBSAXAttributes(iface: *mut IVBSAXAttributes) -> *mut saxlocator {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(saxlocator, IVBSAXAttributes_iface)) as *mut saxlocator;
}

unsafe extern "C" fn impl_from_ISAXAttributes(mut iface: *mut ISAXAttributes) -> *mut saxlocator {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(saxlocator, ISAXAttributes_iface),
    ) as *mut saxlocator;
}

unsafe extern "C" fn saxreader_has_handler(locator: *const saxlocator, type_: saxhandler_type) -> BOOL {
    let mut iface: *mut saxanyhandler_iface =
        core::ptr::addr_of_mut!((*(*locator).saxreader).saxhandlers[type_ as usize].u.anyhandler) as *mut saxanyhandler_iface;
    return ((*locator).vbInterface != 0 && !(*iface).vbhandler.is_null()
        || (*locator).vbInterface == 0 && !(*iface).handler.is_null()) as i32;
}

unsafe extern "C" fn saxreader_saxcharacters(locator: *mut saxlocator, mut chars: BSTR) -> HRESULT {
    let content: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*locator).saxreader);
    let mut hr: HRESULT;

    if saxreader_has_handler(locator, SAXContentHandler) == 0 {
        return S_OK;
    }

    if (*locator).vbInterface != 0 {
        hr = IVBSAXContentHandler_characters((*content).vbhandler, core::ptr::addr_of_mut!(chars));
    } else {
        hr = ISAXContentHandler_characters(
            (*content).handler,
            chars as *const WCHAR,
            SysStringLen(chars) as core::ffi::c_int,
        );
    }

    return hr;
}

unsafe extern "C" fn set_feature_value(
    mut reader: *mut saxreader,
    mut feature: saxreader_feature,
    mut value: VARIANT_BOOL,
) -> HRESULT {
    if ((*reader).version as ::core::ffi::c_uint) < MSXML4 as ::core::ffi::c_uint
        && value as ::core::ffi::c_int != VARIANT_TRUE as ::core::ffi::c_int
    {
        value = VARIANT_FALSE;
    }
    if (*reader).version as ::core::ffi::c_uint >= MSXML4 as ::core::ffi::c_uint
        && value as ::core::ffi::c_int != VARIANT_FALSE as ::core::ffi::c_int
    {
        value = VARIANT_TRUE;
    }
    if value as ::core::ffi::c_int == VARIANT_TRUE as ::core::ffi::c_int {
        (*reader).features = ::core::mem::transmute::<::core::ffi::c_uint, saxreader_feature>(
            (*reader).features as ::core::ffi::c_uint | feature as ::core::ffi::c_uint,
        );
    } else {
        (*reader).features = ::core::mem::transmute::<::core::ffi::c_uint, saxreader_feature>(
            (*reader).features as ::core::ffi::c_uint & !(feature as ::core::ffi::c_uint),
        );
    }
    return S_OK;
}

unsafe extern "C" fn get_feature_value(reader: *const saxreader, feature: saxreader_feature, value: *mut VARIANT_BOOL) -> HRESULT {
    *value = (if ((*reader).features as u32 & feature as u32) != 0 { VARIANT_TRUE } else { VARIANT_FALSE }) as VARIANT_BOOL;
    return S_OK;
}

unsafe extern "C" fn is_namespaces_enabled(reader: *const saxreader) -> BOOL {
    return (((*reader).version as u32) < (MSXML4 as u32)
        || (((*reader).features as u32) & (Namespaces as u32)) != 0) as BOOL;
}

unsafe extern "C" fn build_qname(prefix: BSTR, local: BSTR) -> BSTR {
    if !prefix.is_null() && *prefix as ::core::ffi::c_int != 0 {
        let qname: BSTR = SysAllocStringLen(
            ::core::ptr::null::<OLECHAR>(),
            SysStringLen(prefix)
                .wrapping_add(SysStringLen(local))
                .wrapping_add(1),
        );
        let mut ptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

        ptr = qname as *mut WCHAR;
        lstrcpyW(ptr as LPWSTR, prefix as LPCWSTR);
        ptr = ptr.offset(SysStringLen(prefix) as isize);
        let fresh0 = ptr;
        ptr = ptr.offset(1);
        *fresh0 = ':' as i32 as WCHAR;
        lstrcpyW(ptr as LPWSTR, local as LPCWSTR);
        return qname;
    } else {
        return SysAllocString(local as *const OLECHAR);
    }
}

unsafe extern "C" fn alloc_element_entry(
    local: *const xmlChar,
    prefix: *const xmlChar,
    nb_ns: ::core::ffi::c_int,
    namespaces: *mut *const xmlChar,
) -> *mut element_entry {
    let mut ret: *mut element_entry;
    let mut i: ::core::ffi::c_int;

    ret = malloc(core::mem::size_of::<element_entry>() as usize) as *mut element_entry;
    if ret.is_null() {
        return ret;
    }

    (*ret).local = bstr_from_xmlChar(local);
    (*ret).prefix = bstr_from_xmlChar(prefix);
    (*ret).qname = build_qname((*ret).prefix, (*ret).local);
    (*ret).ns = if nb_ns != 0 {
        malloc(nb_ns as usize * core::mem::size_of::<ns>()) as *mut ns
    } else {
        core::ptr::null_mut()
    };
    (*ret).ns_count = nb_ns;

    i = 0;
    while i < nb_ns {
        (*(*ret).ns.offset(i as isize)).prefix =
            bstr_from_xmlChar(*namespaces.offset((2 * i) as isize));
        (*(*ret).ns.offset(i as isize)).uri =
            bstr_from_xmlChar(*namespaces.offset((2 * i + 1) as isize));
        i += 1;
    }

    return ret;
}

unsafe extern "C" fn free_element_entry(element: *mut element_entry) {
    let mut i: ::core::ffi::c_int = 0;
    while i < (*element).ns_count {
        SysFreeString((*(*element).ns.offset(i as isize)).prefix);
        SysFreeString((*(*element).ns.offset(i as isize)).uri);
        i += 1;
    }

    SysFreeString((*element).prefix);
    SysFreeString((*element).local);
    SysFreeString((*element).qname);

    free((*element).ns as *mut ::core::ffi::c_void);
    free(element as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn push_element_ns(locator: *mut saxlocator, element: *mut element_entry) {
    list_add_head(
        core::ptr::addr_of_mut!((*locator).elements),
        core::ptr::addr_of_mut!((*element).entry),
    );
}

unsafe extern "C" fn pop_element_ns(locator: *mut saxlocator) -> *mut element_entry {
    let mut element: *mut element_entry = (list_head(core::ptr::addr_of_mut!((*locator).elements)) as *mut u8)
        .sub(core::mem::offset_of!(element_entry, entry)) as *mut element_entry;
    if !element.is_null() {
        list_remove(core::ptr::addr_of_mut!((*element).entry));
    }
    return element;
}

unsafe extern "C" fn find_element_uri(locator: *mut saxlocator, uri: *const xmlChar) -> BSTR {
    let mut element: *mut element_entry = core::ptr::null_mut::<element_entry>();
    let mut uriW: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut i: ::core::ffi::c_int = 0;

    if uri.is_null() {
        return core::ptr::null_mut::<OLECHAR>();
    }

    uriW = bstr_from_xmlChar(uri);

    element = ((*locator).elements.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(element_entry, entry) as isize),
    ) as *mut element_entry;
    while core::ptr::addr_of_mut!((*element).entry) != core::ptr::addr_of_mut!((*locator).elements) {
        i = 0;
        while i < (*element).ns_count {
            if wcscmp(uriW as *const u16, (*(*element).ns.offset(i as isize)).uri as *const u16) == 0 {
                SysFreeString(uriW);
                return (*(*element).ns.offset(i as isize)).uri;
            }
            i += 1;
        }
        element = ((*element).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(element_entry, entry) as isize),
        ) as *mut element_entry;
    }

    SysFreeString(uriW);
    ERR!("namespace uri not found, %s\n", debugstr_a(uri as *mut ::core::ffi::c_char));
    return core::ptr::null_mut::<OLECHAR>();
}

unsafe extern "C" fn sax_callback_failed(This: *mut saxlocator, hr: HRESULT) -> BOOL {
    return if (*(*This).saxreader).version >= MSXML4 {
        (hr < 0) as BOOL
    } else {
        (hr != S_OK) as BOOL
    };
}

unsafe extern "C" fn iterate_endprefix_index(
    This: *mut saxlocator,
    element: *const element_entry,
    i: *mut ::core::ffi::c_int,
) -> BOOL {
    if (*(*This).saxreader).version as ::core::ffi::c_uint
        >= MSXML4 as ::core::ffi::c_uint
    {
        if *i == -1 {
            *i = 0;
        } else {
            *i += 1;
        }
        return (*i < (*element).ns_count) as ::core::ffi::c_int;
    } else {
        if *i == -1 {
            *i = (*element).ns_count - 1;
        } else {
            *i -= 1;
        }
        return (*i >= 0) as ::core::ffi::c_int;
    };
}

unsafe extern "C" fn bstr_pool_insert(pool: *mut bstrpool, pool_entry: BSTR) -> BOOL {
    if (*pool).pool.is_null() {
        // C: 16 * sizeof(*pool->pool), and *pool->pool is a BSTR (a pointer), not an OLECHAR.
        // Sized as OLECHAR it was 32 bytes for 16 pointers: the 9th insert overran the heap
        // block (Wine's saxreader suite crashed at parseURL; page heap faulted here).
        (*pool).pool = malloc(
            (16 as usize).wrapping_mul(core::mem::size_of::<BSTR>()),
        ) as *mut BSTR;
        if (*pool).pool.is_null() {
            return (FALSE) as BOOL;
        }
        (*pool).index = 0;
        (*pool).len = 16;
    } else if (*pool).index == (*pool).len {
        let new_pool: *mut BSTR = realloc(
            (*pool).pool as *mut core::ffi::c_void,
            (((*pool).len as usize).wrapping_mul(2 as usize))
                .wrapping_mul(core::mem::size_of::<BSTR>()),
        ) as *mut BSTR;

        if new_pool.is_null() {
            return (FALSE) as BOOL;
        }

        (*pool).pool = new_pool;
        (*pool).len = (*pool).len.wrapping_mul(2 as u32);
    }

    let idx = (*pool).index;
    (*pool).index = (*pool).index.wrapping_add(1);
    *(*pool).pool.add(idx as usize) = pool_entry;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn free_bstr_pool(pool: *mut bstrpool) {
    let mut i: ::core::ffi::c_uint;
    i = 0;
    while i < (*pool).index {
        SysFreeString(*(*pool).pool.offset(i as isize));
        i = i.wrapping_add(1);
    }

    free((*pool).pool as *mut ::core::ffi::c_void);

    (*pool).pool = ::core::ptr::null_mut::<BSTR>();
    (*pool).len = 0;
    (*pool).index = (*pool).len;
}

unsafe extern "C" fn bstr_from_xmlCharN(
    buf: *const xmlChar,
    len: ::core::ffi::c_int,
) -> BSTR {
    let mut dLen: DWORD = 0;
    let mut bstr: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    if buf.is_null() {
        return ::core::ptr::null_mut::<OLECHAR>();
    }
    dLen = MultiByteToWideChar(
        CP_UTF8 as UINT,
        0 as DWORD,
        buf as LPCSTR,
        len,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    if len != -(1 as ::core::ffi::c_int) {
        dLen = dLen.wrapping_add(1);
    }
    bstr = SysAllocStringLen(
        ::core::ptr::null::<OLECHAR>(),
        (dLen as UINT).wrapping_sub(1 as UINT),
    );
    if bstr.is_null() {
        return ::core::ptr::null_mut::<OLECHAR>();
    }
    MultiByteToWideChar(
        CP_UTF8 as UINT,
        0 as DWORD,
        buf as LPCSTR,
        len,
        bstr as LPWSTR,
        dLen as ::core::ffi::c_int,
    );
    if len != -(1 as ::core::ffi::c_int) {
        *bstr.offset(dLen.wrapping_sub(1 as DWORD) as isize) = '\0' as OLECHAR;
    }
    return bstr;
}

unsafe extern "C" fn QName_from_xmlChar(prefix: *const xmlChar, name: *const xmlChar) -> BSTR {
    let mut qname: *mut xmlChar = core::ptr::null_mut();
    let mut bstr: BSTR = core::ptr::null_mut();

    if name.is_null() {
        return core::ptr::null_mut();
    }

    if prefix.is_null() || *prefix == 0 {
        return bstr_from_xmlChar(name);
    }

    qname = xmlBuildQName(name, prefix, core::ptr::null_mut(), 0);
    bstr = bstr_from_xmlChar(qname);
    xmlFree(qname as *mut core::ffi::c_void);

    return bstr;
}

unsafe extern "C" fn pooled_bstr_from_xmlChar(pool: *mut bstrpool, buf: *const xmlChar) -> BSTR {
    let mut pool_entry: BSTR = bstr_from_xmlChar(buf);

    if !pool_entry.is_null() && bstr_pool_insert(pool, pool_entry) == 0 {
        SysFreeString(pool_entry);
        return core::ptr::null_mut();
    }

    return pool_entry;
}

unsafe extern "C" fn pooled_bstr_from_xmlCharN(pool: *mut bstrpool, buf: *const xmlChar, len: i32) -> BSTR {
    let mut pool_entry: BSTR = bstr_from_xmlCharN(buf, len);

    if !pool_entry.is_null() && bstr_pool_insert(pool, pool_entry) == 0 {
        SysFreeString(pool_entry);
        return core::ptr::null_mut();
    }

    return pool_entry;
}

unsafe extern "C" fn format_error_message_from_id(This: *mut saxlocator, hr: HRESULT) {
    let handler: *mut saxerrorhandler_iface = saxreader_get_errorhandler((*This).saxreader);
    xmlStopParser((*This).pParserCtxt);
    (*This).ret = hr;

    if saxreader_has_handler(This, SAXErrorHandler) != 0 {
        let mut msg: [WCHAR; 1024] = [0; 1024];
        if FormatMessageW(
            FORMAT_MESSAGE_FROM_SYSTEM as DWORD,
            core::ptr::null::<core::ffi::c_void>(),
            hr as DWORD,
            0 as DWORD,
            core::ptr::addr_of_mut!(msg) as LPWSTR,
            ARRAY_SIZE!(msg) as DWORD,
            (core::ptr::null_mut::<core::ffi::c_void>()).cast(),
        ) == 0
        {
            WINE_FIXME!("MSXML errors not yet supported.\n");
            msg[0] = '\0' as u16;
        }

        if (*This).vbInterface != 0 {
            let mut bstrMsg: BSTR = SysAllocString(core::ptr::addr_of_mut!(msg) as *mut WCHAR);
            IVBSAXErrorHandler_fatalError(
                (*handler).vbhandler,
                core::ptr::addr_of_mut!((*This).IVBSAXLocator_iface),
                core::ptr::addr_of_mut!(bstrMsg),
                hr as LONG,
            );
            SysFreeString(bstrMsg);
        } else {
            ISAXErrorHandler_fatalError(
                (*handler).handler,
                core::ptr::addr_of_mut!((*This).ISAXLocator_iface),
                core::ptr::addr_of_mut!(msg) as *mut WCHAR,
                hr,
            );
        }
    }
}

unsafe extern "C" fn update_position(mut This: *mut saxlocator, mut fix_column: BOOL) {
    let mut p: *const xmlChar = (*(*(*This).pParserCtxt).input)
        .cur
        .offset(-(1 as isize));
    let mut baseP: *const xmlChar = (*(*(*This).pParserCtxt).input).base;
    (*This).line = xmlSAX2GetLineNumber((*This).pParserCtxt as *mut ::core::ffi::c_void);
    if fix_column != 0 {
        (*This).column = 1 as ::core::ffi::c_int;
        while p >= baseP
            && *p as ::core::ffi::c_int != '\n' as i32
            && *p as ::core::ffi::c_int != '\r' as i32
        {
            (*This).column += 1;
            p = p.offset(-1);
        }
    } else {
        (*This).column = xmlSAX2GetColumnNumber((*This).pParserCtxt as *mut ::core::ffi::c_void);
    };
}

unsafe extern "system" fn ivbsaxattributes_QueryInterface(
    mut iface: *mut IVBSAXAttributes,
    riid: *const IID,
    mut ppvObject: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    WINE_TRACE!("%p %s %p\n", This, debugstr_guid(riid as *const _GUID), ppvObject);
    return IVBSAXLocator_QueryInterface(&raw mut (*This).IVBSAXLocator_iface, riid, ppvObject);
}

unsafe extern "system" fn ivbsaxattributes_AddRef(iface: *mut IVBSAXAttributes) -> ULONG {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    return IVBSAXLocator_AddRef(core::ptr::addr_of_mut!((*This).IVBSAXLocator_iface));
}

unsafe extern "system" fn ivbsaxattributes_Release(iface: *mut IVBSAXAttributes) -> ULONG {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    return IVBSAXLocator_Release(core::ptr::addr_of_mut!((*This).IVBSAXLocator_iface));
}

unsafe extern "system" fn ivbsaxattributes_GetTypeInfoCount(iface: *mut IVBSAXAttributes, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);

    *pctinfo = 1;

    return S_OK;
}
unsafe extern "system" fn ivbsaxattributes_GetTypeInfo(
    iface: *mut IVBSAXAttributes,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    return get_typeinfo(IVBSAXAttributes_tid, ppTInfo);
}
unsafe extern "system" fn ivbsaxattributes_GetIDsOfNames(
    mut iface: *mut IVBSAXAttributes,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %u, %lx %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }
    hr = get_typeinfo(IVBSAXAttributes_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(
            typeinfo,
            rgszNames,
            cNames,
            rgDispId as *mut MEMBERID,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn ivbsaxattributes_Invoke(
    iface: *mut IVBSAXAttributes,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IVBSAXAttributes_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn ivbsaxattributes_get_length(
    iface: *mut IVBSAXAttributes,
    nLength: *mut core::ffi::c_int,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    return ISAXAttributes_getLength(core::ptr::addr_of_mut!((*This).ISAXAttributes_iface), nLength);
}

unsafe extern "system" fn ivbsaxattributes_getURI(
    iface: *mut IVBSAXAttributes,
    nIndex: i32,
    uri: *mut BSTR,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut uriW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT;
    let mut len: i32 = core::mem::zeroed();

    if uri.is_null() {
        return E_POINTER;
    }

    *uri = core::ptr::null_mut();
    hr = ISAXAttributes_getURI(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        nIndex,
        core::ptr::addr_of_mut!(uriW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(uriW, len, uri);
}

unsafe extern "system" fn ivbsaxattributes_getLocalName(
    iface: *mut IVBSAXAttributes,
    nIndex: core::ffi::c_int,
    name: *mut BSTR,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut nameW: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut hr: HRESULT;
    let mut len: core::ffi::c_int = core::mem::zeroed();

    if name.is_null() {
        return E_POINTER;
    }

    *name = core::ptr::null_mut();
    hr = ISAXAttributes_getLocalName(core::ptr::addr_of_mut!((*This).ISAXAttributes_iface), nIndex, core::ptr::addr_of_mut!(nameW), core::ptr::addr_of_mut!(len));
    if hr < 0 {
        return hr;
    }

    return return_bstrn(nameW, len, name);
}
unsafe extern "system" fn ivbsaxattributes_getQName(
    mut iface: *mut IVBSAXAttributes,
    mut nIndex: ::core::ffi::c_int,
    mut QName: *mut BSTR,
) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut nameW: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut len: ::core::ffi::c_int = 0;
    if QName.is_null() {
        return E_POINTER;
    }
    *QName = ::core::ptr::null_mut::<OLECHAR>();
    hr = ISAXAttributes_getQName(
        &raw mut (*This).ISAXAttributes_iface,
        nIndex,
        &raw mut nameW,
        &raw mut len,
    );
    if ((hr) < 0) {
        return hr;
    }
    return return_bstrn(nameW, len, QName);
}

unsafe extern "system" fn ivbsaxattributes_getIndexFromName(
    mut iface: *mut IVBSAXAttributes,
    mut uri: BSTR,
    mut localName: BSTR,
    mut index: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    return ISAXAttributes_getIndexFromName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        uri as *const WCHAR,
        SysStringLen(uri) as ::core::ffi::c_int,
        localName as *const WCHAR,
        SysStringLen(localName) as ::core::ffi::c_int,
        index,
    );
}

unsafe extern "system" fn ivbsaxattributes_getIndexFromQName(
    iface: *mut IVBSAXAttributes,
    QName: BSTR,
    index: *mut i32,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    return ISAXAttributes_getIndexFromQName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        QName as *const WCHAR,
        SysStringLen(QName) as i32,
        index,
    );
}
unsafe extern "system" fn ivbsaxattributes_getType(
    mut iface: *mut IVBSAXAttributes,
    mut nIndex: ::core::ffi::c_int,
    mut type_0: *mut BSTR,
) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut typeW: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut len: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p)->(%d %p)\n", This, nIndex, type_0);
    if type_0.is_null() {
        return E_POINTER;
    }
    *type_0 = ::core::ptr::null_mut::<OLECHAR>();
    hr = ISAXAttributes_getType(
        &raw mut (*This).ISAXAttributes_iface,
        nIndex,
        &raw mut typeW,
        &raw mut len,
    );
    if ((hr) < 0) {
        return hr;
    }
    return return_bstrn(typeW, len, type_0);
}

unsafe extern "system" fn ivbsaxattributes_getTypeFromName(
    iface: *mut IVBSAXAttributes,
    uri: BSTR,
    localName: BSTR,
    type_0: *mut BSTR,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut typeW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT = 0;
    let mut len: i32 = 0;

    if type_0.is_null() {
        return E_POINTER;
    }

    *type_0 = core::ptr::null_mut();
    hr = ISAXAttributes_getTypeFromName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        uri,
        SysStringLen(uri) as i32,
        localName,
        SysStringLen(localName) as i32,
        core::ptr::addr_of_mut!(typeW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(typeW, len, type_0);
}

unsafe extern "system" fn ivbsaxattributes_getTypeFromQName(
    iface: *mut IVBSAXAttributes,
    QName: BSTR,
    type_: *mut BSTR,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut typeW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT;
    let mut len: i32 = core::mem::zeroed();

    if type_.is_null() {
        return E_POINTER;
    }

    *type_ = core::ptr::null_mut();
    hr = ISAXAttributes_getTypeFromQName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        QName,
        SysStringLen(QName) as i32,
        core::ptr::addr_of_mut!(typeW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(typeW, len, type_);
}

unsafe extern "system" fn ivbsaxattributes_getValue(
    iface: *mut IVBSAXAttributes,
    nIndex: i32,
    value: *mut BSTR,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut valueW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT = 0;
    let mut len: i32 = 0;

    if value.is_null() {
        return E_POINTER;
    }

    *value = core::ptr::null_mut();
    hr = ISAXAttributes_getValue(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        nIndex,
        core::ptr::addr_of_mut!(valueW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(valueW, len, value);
}

unsafe extern "system" fn ivbsaxattributes_getValueFromName(
    iface: *mut IVBSAXAttributes,
    uri: BSTR,
    localName: BSTR,
    value: *mut BSTR,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut valueW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT;
    let mut len: i32 = core::mem::zeroed();

    TRACE!(
        "(%p)->(%s %s %p)\n",
        This,
        debugstr_w(uri as *const WCHAR),
        debugstr_w(localName as *const WCHAR),
        value
    );

    if value.is_null() {
        return E_POINTER;
    }

    *value = core::ptr::null_mut();
    hr = ISAXAttributes_getValueFromName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        uri,
        SysStringLen(uri) as i32,
        localName,
        SysStringLen(localName) as i32,
        core::ptr::addr_of_mut!(valueW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(valueW, len, value);
}

unsafe extern "system" fn ivbsaxattributes_getValueFromQName(
    iface: *mut IVBSAXAttributes,
    QName: BSTR,
    value: *mut BSTR,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXAttributes(iface);
    let mut valueW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT = 0;
    let mut len: i32 = 0;

    if value.is_null() {
        return E_POINTER;
    }

    *value = core::ptr::null_mut();
    hr = ISAXAttributes_getValueFromQName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        QName as *const WCHAR,
        SysStringLen(QName) as i32,
        core::ptr::addr_of_mut!(valueW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(valueW, len, value);
}

unsafe extern "system" fn isaxattributes_QueryInterface(
    mut iface: *mut ISAXAttributes,
    riid: *const IID,
    mut ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    WINE_TRACE!("%p %s %p\n", This, debugstr_guid(riid as *const _GUID), ppvObject);
    return ISAXLocator_QueryInterface(core::ptr::addr_of_mut!((*This).ISAXLocator_iface), riid, ppvObject);
}

unsafe extern "system" fn isaxattributes_AddRef(iface: *mut ISAXAttributes) -> ULONG {
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    return ISAXLocator_AddRef(core::ptr::addr_of_mut!((*This).ISAXLocator_iface));
}

unsafe extern "system" fn isaxattributes_Release(iface: *mut ISAXAttributes) -> ULONG {
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);

    return ISAXLocator_Release(core::ptr::addr_of_mut!((*This).ISAXLocator_iface));
}

unsafe extern "system" fn isaxattributes_getLength(
    iface: *mut ISAXAttributes,
    length: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_ISAXAttributes(iface);

    *length = (*This).attr_count;
    WINE_TRACE!("Length set to %d\n", *length);
    return S_OK;
}

unsafe extern "C" fn is_valid_attr_index(locator: *const saxlocator, index: i32) -> BOOL {
    if index < (*locator).attr_count && index >= 0 {
        return 1;
    }
    return 0;
}
unsafe extern "system" fn isaxattributes_getURI(
    mut iface: *mut ISAXAttributes,
    mut index: i32,
    mut url: *mut *const u16,
    mut size: *mut i32,
) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    WINE_TRACE!("(%p)->(%d)\n", This, index);

    if is_valid_attr_index(This, index) == 0 {
        return E_INVALIDARG;
    }
    if url.is_null() || size.is_null() {
        return E_POINTER;
    }

    *size = SysStringLen((*(*This).attributes.offset(index as isize)).szURI) as i32;
    *url = (*(*This).attributes.offset(index as isize)).szURI as *const u16;

    WINE_TRACE!("(%s:%d)\n", debugstr_w((*(*This).attributes.offset(index as isize)).szURI as *const u16), *size);

    return S_OK;
}

unsafe extern "system" fn isaxattributes_getLocalName(
    mut iface: *mut ISAXAttributes,
    mut index: ::core::ffi::c_int,
    mut pLocalName: *mut *const WCHAR,
    mut pLocalNameLength: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    TRACE!("(%p)->(%d)\n", This, index);
    if is_valid_attr_index(This, index) == 0 {
        return E_INVALIDARG;
    }
    if pLocalName.is_null() || pLocalNameLength.is_null() {
        return E_POINTER;
    }
    *pLocalNameLength = SysStringLen((*(*This).attributes.offset(index as isize)).szLocalname)
        as ::core::ffi::c_int;
    *pLocalName = (*(*This).attributes.offset(index as isize)).szLocalname as *const WCHAR;
    return S_OK;
}

unsafe extern "system" fn isaxattributes_getQName(
    iface: *mut ISAXAttributes,
    index: c_int,
    pQName: *mut *const WCHAR,
    pQNameLength: *mut c_int,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    TRACE!("(%p)->(%d)\n", This, index);

    if is_valid_attr_index(This, index) == 0 {
        return E_INVALIDARG;
    }
    if pQName.is_null() || pQNameLength.is_null() {
        return E_POINTER;
    }

    *pQNameLength = SysStringLen((*(*This).attributes.offset(index as isize)).szQName) as c_int;
    *pQName = (*(*This).attributes.offset(index as isize)).szQName as *const WCHAR;

    return S_OK;
}

unsafe extern "system" fn isaxattributes_getName(
    iface: *mut ISAXAttributes,
    index: i32,
    uri: *mut *const WCHAR,
    pUriLength: *mut i32,
    localName: *mut *const WCHAR,
    pLocalNameSize: *mut i32,
    QName: *mut *const WCHAR,
    pQNameLength: *mut i32,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);

    if is_valid_attr_index(This, index) == 0 {
        return E_INVALIDARG;
    }
    if uri.is_null()
        || pUriLength.is_null()
        || localName.is_null()
        || pLocalNameSize.is_null()
        || QName.is_null()
        || pQNameLength.is_null()
    {
        return E_POINTER;
    }

    *pUriLength = SysStringLen((*(*This).attributes.offset(index as isize)).szURI) as i32;
    *uri = (*(*This).attributes.offset(index as isize)).szURI as *const WCHAR;
    *pLocalNameSize = SysStringLen((*(*This).attributes.offset(index as isize)).szLocalname) as i32;
    *localName = (*(*This).attributes.offset(index as isize)).szLocalname as *const WCHAR;
    *pQNameLength = SysStringLen((*(*This).attributes.offset(index as isize)).szQName) as i32;
    *QName = (*(*This).attributes.offset(index as isize)).szQName as *const WCHAR;

    return S_OK;
}

unsafe extern "system" fn isaxattributes_getIndexFromName(
    iface: *mut ISAXAttributes,
    pUri: *const WCHAR,
    cUriLength: c_int,
    pLocalName: *const WCHAR,
    cocalNameLength: c_int,
    index: *mut c_int,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let mut i: c_int = 0;

    if pUri.is_null() || pLocalName.is_null() || index.is_null() {
        return E_POINTER;
    }

    i = 0;
    while i < (*This).attr_count {
        if !(cUriLength as UINT != SysStringLen((*(*This).attributes.offset(i as isize)).szURI)
            || cocalNameLength as UINT
                != SysStringLen((*(*This).attributes.offset(i as isize)).szLocalname))
        {
            if !(cUriLength != 0
                && memcmp(
                    pUri as *const c_void,
                    (*(*This).attributes.offset(i as isize)).szURI as *const c_void,
                    core::mem::size_of::<WCHAR>() * (cUriLength as usize),
                ) != 0)
            {
                if !(cocalNameLength != 0
                    && memcmp(
                        pLocalName as *const c_void,
                        (*(*This).attributes.offset(i as isize)).szLocalname as *const c_void,
                        core::mem::size_of::<WCHAR>() * (cocalNameLength as usize),
                    ) != 0)
                {
                    *index = i;
                    return S_OK;
                }
            }
        }
        i += 1;
    }

    return E_INVALIDARG;
}

unsafe extern "system" fn isaxattributes_getIndexFromQName(
    iface: *mut ISAXAttributes,
    pQName: *const WCHAR,
    nQNameLength: ::core::ffi::c_int,
    index: *mut ::core::ffi::c_int,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    let mut i: ::core::ffi::c_int;

    if pQName.is_null() || index.is_null() {
        return E_POINTER;
    }
    if nQNameLength == 0 {
        return E_INVALIDARG;
    }

    i = 0;
    while i < (*This).attr_count {
        if nQNameLength as UINT == SysStringLen((*(*This).attributes.offset(i as isize)).szQName) {
            if memcmp(
                pQName as *const ::core::ffi::c_void,
                (*(*This).attributes.offset(i as isize)).szQName as *const ::core::ffi::c_void,
                (::core::mem::size_of::<WCHAR>() as usize).wrapping_mul(nQNameLength as usize),
            ) == 0
            {
                *index = i;
                return S_OK;
            }
        }
        i += 1;
    }

    return E_INVALIDARG;
}

unsafe extern "system" fn isaxattributes_getType(
    iface: *mut ISAXAttributes,
    nIndex: i32,
    pType: *mut *const WCHAR,
    pTypeLength: *mut i32,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);

    FIXME!("(%p)->(%d) stub\n", This, nIndex);

    return E_NOTIMPL;
}

unsafe extern "system" fn isaxattributes_getTypeFromName(
    iface: *mut ISAXAttributes,
    pUri: *const WCHAR,
    nUri: i32,
    pLocalName: *const WCHAR,
    nLocalName: i32,
    pType: *mut *const WCHAR,
    nType: *mut i32,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    FIXME!(
        "(%p)->(%s, %d, %s, %d) stub\n",
        This,
        debugstr_w(pUri),
        nUri,
        debugstr_w(pLocalName),
        nLocalName
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn isaxattributes_getTypeFromQName(
    iface: *mut ISAXAttributes,
    pQName: *const WCHAR,
    nQName: i32,
    pType: *mut *const WCHAR,
    nType: *mut i32,
) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    WINE_FIXME!("(%p)->(%s, %d) stub\n", This, debugstr_w(pQName), nQName);
    return E_NOTIMPL;
}

unsafe extern "system" fn isaxattributes_getValue(
    iface: *mut ISAXAttributes,
    index: i32,
    value: *mut *const WCHAR,
    nValue: *mut i32,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);

    if is_valid_attr_index(This, index) == 0 {
        return E_INVALIDARG;
    }
    if value.is_null() || nValue.is_null() {
        return E_POINTER;
    }

    *nValue = SysStringLen((*(*This).attributes.offset(index as isize)).szValue) as i32;
    *value = (*(*This).attributes.offset(index as isize)).szValue as *const WCHAR;

    return S_OK;
}
unsafe extern "system" fn isaxattributes_getValueFromName(
    mut iface: *mut ISAXAttributes,
    mut pUri: *const WCHAR,
    mut nUri: ::core::ffi::c_int,
    mut pLocalName: *const WCHAR,
    mut nLocalName: ::core::ffi::c_int,
    mut pValue: *mut *const WCHAR,
    mut nValue: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    WINE_TRACE!("(%p)->(%s, %d, %s, %d)\n", This, debugstr_w(pUri), nUri, debugstr_w(pLocalName), nLocalName);
    hr = ISAXAttributes_getIndexFromName(
        iface,
        pUri,
        nUri,
        pLocalName,
        nLocalName,
        core::ptr::addr_of_mut!(index),
    );
    if hr == S_OK {
        hr = ISAXAttributes_getValue(iface, index, pValue, nValue);
    }
    return hr;
}

unsafe extern "system" fn isaxattributes_getValueFromQName(
    iface: *mut ISAXAttributes,
    pQName: *const WCHAR,
    nQName: i32,
    pValue: *mut *const WCHAR,
    nValue: *mut i32,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut index: i32 = 0;
    let This: *mut saxlocator = impl_from_ISAXAttributes(iface);
    TRACE!("(%p)->(%s, %d)\n", This, debugstr_w(pQName), nQName);

    hr = ISAXAttributes_getIndexFromQName(iface, pQName, nQName, core::ptr::addr_of_mut!(index));
    if hr == S_OK {
        hr = ISAXAttributes_getValue(iface, index, pValue, nValue);
    }

    return hr;
}

unsafe extern "C" fn saxreader_get_unescaped_value(buf: *const xmlChar, len: c_int) -> BSTR {
    static ampescW: [WCHAR; 6] = [0x0026u16, 0x0023, 0x0033, 0x0038, 0x003B, 0x0000];
    let mut dest: *mut WCHAR = core::ptr::null_mut();
    let mut ptrW: *mut WCHAR = core::ptr::null_mut();
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut str_len: DWORD = 0;
    let mut bstr: BSTR = core::ptr::null_mut();

    if buf.is_null() {
        return core::ptr::null_mut();
    }

    str_len = MultiByteToWideChar(
        CP_UTF8,
        0,
        buf as LPCSTR,
        len,
        core::ptr::null_mut(),
        0,
    ) as DWORD;
    if len != -1 {
        str_len = str_len.wrapping_add(1);
    }

    str = (malloc((str_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())))
        as *mut WCHAR;
    if str.is_null() {
        return core::ptr::null_mut();
    }

    MultiByteToWideChar(
        CP_UTF8,
        0,
        buf as LPCSTR,
        len,
        str as LPWSTR,
        str_len as c_int,
    );
    if len != -1 {
        *str.offset(str_len.wrapping_sub(1) as isize) = 0;
    }

    ptrW = str;
    loop {
        dest = wcsstr(ptrW as *const WCHAR, core::ptr::addr_of!(ampescW) as *const WCHAR)
            as *mut WCHAR;
        if dest.is_null() {
            break;
        }

        let mut src: *mut WCHAR = core::ptr::null_mut();

        /* leave first '&' from a reference as a value */
        src = dest
            .offset(ARRAY_SIZE!(ampescW) as isize)
            .offset(-(1 as isize));
        dest = dest.offset(1);

        /* move together with null terminator */
        memmove(
            dest as *mut c_void,
            src as *const c_void,
            ((lstrlenW(src as LPCWSTR) + 1) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()),
        );

        ptrW = ptrW.offset(1);
    }

    bstr = SysAllocString(str);
    free(str as *mut c_void);

    return bstr;
}

unsafe extern "C" fn free_attribute_values(locator: *mut saxlocator) {
    let mut i: ::core::ffi::c_int = 0;
    while i < (*locator).attr_count {
        SysFreeString((*(*locator).attributes.offset(i as isize)).szLocalname);
        (*(*locator).attributes.offset(i as isize)).szLocalname = core::ptr::null_mut();

        SysFreeString((*(*locator).attributes.offset(i as isize)).szValue);
        (*(*locator).attributes.offset(i as isize)).szValue = core::ptr::null_mut();

        SysFreeString((*(*locator).attributes.offset(i as isize)).szQName);
        (*(*locator).attributes.offset(i as isize)).szQName = core::ptr::null_mut();

        i += 1;
    }
}

unsafe extern "C" fn SAXAttributes_populate(
    mut locator: *mut saxlocator,
    mut nb_namespaces: ::core::ffi::c_int,
    mut xmlNamespaces: *mut *const xmlChar,
    mut nb_attributes: ::core::ffi::c_int,
    mut xmlAttributes: *mut *const xmlChar,
) -> HRESULT {
    static mut xmlns: [xmlChar; 6] =
        unsafe { ::core::mem::transmute::<[u8; 6], [xmlChar; 6]>(*b"xmlns\0") };
    static mut xmlnsW: [WCHAR; 6] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];

    let mut attrs: *mut _attributes = ::core::ptr::null_mut::<_attributes>();
    let mut i: ::core::ffi::c_int = 0;

    /* skip namespace definitions */
    if ((*(*locator).saxreader).features as ::core::ffi::c_uint
        & NamespacePrefixes as ::core::ffi::c_uint)
        == 0 as ::core::ffi::c_uint
    {
        nb_namespaces = 0;
    }

    (*locator).attr_count = nb_namespaces + nb_attributes;
    if (*locator).attr_count > (*locator).attr_alloc_count {
        let mut new_size: ::core::ffi::c_int =
            (*locator).attr_count * 2;
        attrs = realloc(
            (*locator).attributes as *mut ::core::ffi::c_void,
            (new_size as usize).wrapping_mul(::core::mem::size_of::<_attributes>() as usize),
        ) as *mut _attributes;
        if attrs.is_null() {
            free_attribute_values(locator);
            (*locator).attr_count = 0;
            return E_OUTOFMEMORY;
        }
        memset(
            attrs.offset((*locator).attr_alloc_count as isize) as *mut ::core::ffi::c_void,
            0,
            ((new_size - (*locator).attr_alloc_count) as usize)
                .wrapping_mul(::core::mem::size_of::<_attributes>() as usize),
        );
        (*locator).attributes = attrs as *mut _attributes;
        (*locator).attr_alloc_count = new_size;
    } else {
        attrs = (*locator).attributes as *mut _attributes;
    }

    i = 0;
    while i < nb_namespaces {
        SysFreeString((*attrs.offset((nb_attributes + i) as isize)).szLocalname);
        (*attrs.offset((nb_attributes + i) as isize)).szLocalname =
            SysAllocStringLen(::core::ptr::null::<OLECHAR>(), 0 as UINT);

        (*attrs.offset((nb_attributes + i) as isize)).szURI = (*locator).namespaceUri;

        SysFreeString((*attrs.offset((nb_attributes + i) as isize)).szValue);
        (*attrs.offset((nb_attributes + i) as isize)).szValue =
            bstr_from_xmlChar(*xmlNamespaces.offset(
                (2 * i + 1) as isize,
            ));

        SysFreeString((*attrs.offset((nb_attributes + i) as isize)).szQName);
        if (*xmlNamespaces.offset((2 * i) as isize)).is_null() {
            (*attrs.offset((nb_attributes + i) as isize)).szQName =
                SysAllocString(::core::ptr::addr_of!(xmlnsW) as *const OLECHAR);
        } else {
            (*attrs.offset((nb_attributes + i) as isize)).szQName =
                QName_from_xmlChar(
                    ::core::ptr::addr_of!(xmlns) as *const xmlChar,
                    *xmlNamespaces.offset((2 * i) as isize),
                );
        }
        i += 1;
    }

    i = 0;
    while i < nb_attributes {
        static mut xmlA: [xmlChar; 4] =
            unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"xml\0") };

        if xmlStrEqual(
            *xmlAttributes.offset((i * 5 + 1) as isize),
            ::core::ptr::addr_of!(xmlA) as *const xmlChar,
        ) != 0
        {
            (*attrs.offset(i as isize)).szURI = bstr_from_xmlChar(
                *xmlAttributes.offset((i * 5 + 2) as isize),
            );
        } else {
            /* that's an important feature to keep same uri pointer for every reported attribute */
            (*attrs.offset(i as isize)).szURI = find_element_uri(
                locator,
                *xmlAttributes.offset((i * 5 + 2) as isize),
            );
        }

        SysFreeString((*attrs.offset(i as isize)).szLocalname);
        (*attrs.offset(i as isize)).szLocalname =
            bstr_from_xmlChar(*xmlAttributes.offset((i * 5) as isize));

        SysFreeString((*attrs.offset(i as isize)).szValue);
        (*attrs.offset(i as isize)).szValue = saxreader_get_unescaped_value(
            *xmlAttributes.offset((i * 5 + 3) as isize),
            (*xmlAttributes.offset((i * 5 + 4) as isize))
                .offset_from(
                    *xmlAttributes.offset((i * 5 + 3) as isize),
                ) as ::core::ffi::c_longlong as ::core::ffi::c_int,
        );

        SysFreeString((*attrs.offset(i as isize)).szQName);
        (*attrs.offset(i as isize)).szQName = QName_from_xmlChar(
            *xmlAttributes.offset((i * 5 + 1) as isize),
            *xmlAttributes.offset((i * 5) as isize),
        );
        i += 1;
    }

    return S_OK;
}

unsafe extern "C" fn libxmlStartDocument(mut ctx: *mut ::core::ffi::c_void) {
    let mut This: *mut saxlocator = ctx as *mut saxlocator;
    let mut handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*This).saxreader);
    let mut hr: HRESULT = 0;
    if (*(*This).saxreader).version as ::core::ffi::c_uint
        >= MSXML4 as ::core::ffi::c_uint
    {
        let mut p: *const xmlChar = (*(*(*This).pParserCtxt).input)
            .cur
            .offset(-(1 as isize));
        update_position(This, (FALSE) as BOOL);
        while p > (*(*(*This).pParserCtxt).input).base && *p as ::core::ffi::c_int != '>' as i32 {
            if *p as ::core::ffi::c_int == '\n' as i32
                || *p as ::core::ffi::c_int == '\r' as i32
                    && *p.offset(1 as isize) as ::core::ffi::c_int
                        != '\n' as i32
            {
                (*This).line -= 1;
            }
            p = p.offset(-1);
        }
        (*This).column = 0;
        while p >= (*(*(*This).pParserCtxt).input).base
            && *p as ::core::ffi::c_int != '\n' as i32
            && *p as ::core::ffi::c_int != '\r' as i32
        {
            (*This).column += 1;
            p = p.offset(-1);
        }
    }
    if (*(*This).pParserCtxt).standalone != -(1) {
        SysFreeString((*(*This).saxreader).xmldecl_version);
        (*(*This).saxreader).xmldecl_version = bstr_from_xmlChar((*(*This).pParserCtxt).version);
    }
    if saxreader_has_handler(This, SAXContentHandler) != 0 {
        if (*This).vbInterface != 0 {
            hr = IVBSAXContentHandler_startDocument((*handler).vbhandler);
        } else {
            hr = ISAXContentHandler_startDocument((*handler).handler);
        }

        if sax_callback_failed(This, hr) != 0 {
            format_error_message_from_id(This, hr);
        }
    }
}

unsafe extern "C" fn libxmlEndDocument(ctx: *mut ::core::ffi::c_void) {
    let mut This: *mut saxlocator = ctx as *mut saxlocator;
    let mut handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*This).saxreader);
    let mut hr: HRESULT = 0;

    if (*(*This).saxreader).version as ::core::ffi::c_uint >= MSXML4 as ::core::ffi::c_uint {
        update_position(This, (FALSE) as BOOL);
        if (*This).column > 1 {
            (*This).line += 1;
        }
        (*This).column = 0;
    } else {
        (*This).column = 0;
        (*This).line = 0;
    }

    if (*This).ret != S_OK {
        return;
    }

    if saxreader_has_handler(This, SAXContentHandler) != 0 {
        if (*This).vbInterface != 0 {
            hr = IVBSAXContentHandler_endDocument((*handler).vbhandler);
        } else {
            hr = ISAXContentHandler_endDocument((*handler).handler);
        }

        if sax_callback_failed(This, hr) != 0 {
            format_error_message_from_id(This, hr);
        }
    }
}

unsafe extern "C" fn libxmlStartElementNS(
    mut ctx: *mut ::core::ffi::c_void,
    mut localname: *const xmlChar,
    mut prefix: *const xmlChar,
    mut URI: *const xmlChar,
    mut nb_namespaces: ::core::ffi::c_int,
    mut namespaces: *mut *const xmlChar,
    mut nb_attributes: ::core::ffi::c_int,
    mut nb_defaulted: ::core::ffi::c_int,
    mut attributes: *mut *const xmlChar,
) {
    let mut This: *mut saxlocator = ctx as *mut saxlocator;
    let mut handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*This).saxreader);
    let mut element: *mut element_entry = ::core::ptr::null_mut::<element_entry>();
    let mut hr: HRESULT = S_OK;
    let mut uri: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    update_position(This, (TRUE) as BOOL);
    if *(*(*(*This).pParserCtxt).input).cur as ::core::ffi::c_int == '/' as i32 {
        (*This).column += 1;
    }
    if ((*(*This).saxreader).version as ::core::ffi::c_uint)
        < MSXML4 as ::core::ffi::c_uint
    {
        (*This).column += 1;
    }
    element = alloc_element_entry(localname, prefix, nb_namespaces, namespaces);
    push_element_ns(This, element);
    if is_namespaces_enabled((*This).saxreader) != 0 {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < nb_namespaces && saxreader_has_handler(This, SAXContentHandler) != 0 {
            if (*This).vbInterface != 0 {
                hr = IVBSAXContentHandler_startPrefixMapping(
                    (*handler).vbhandler,
                    &raw mut (*(*element).ns.offset(i as isize)).prefix,
                    &raw mut (*(*element).ns.offset(i as isize)).uri,
                );
            } else {
                hr = ISAXContentHandler_startPrefixMapping(
                    (*handler).handler,
                    (*(*element).ns.offset(i as isize)).prefix as *const WCHAR,
                    SysStringLen((*(*element).ns.offset(i as isize)).prefix) as ::core::ffi::c_int,
                    (*(*element).ns.offset(i as isize)).uri as *const WCHAR,
                    SysStringLen((*(*element).ns.offset(i as isize)).uri) as ::core::ffi::c_int,
                );
            }
            if sax_callback_failed(This, hr) != 0 {
                format_error_message_from_id(This, hr);
                return;
            }
            i += 1;
        }
    }
    uri = find_element_uri(This, URI);
    hr = SAXAttributes_populate(This, nb_namespaces, namespaces, nb_attributes, attributes);
    if hr == S_OK && saxreader_has_handler(This, SAXContentHandler) != 0 {
        let mut local: BSTR = ::core::ptr::null_mut::<OLECHAR>();
        if is_namespaces_enabled((*This).saxreader) != 0 {
            local = (*element).local;
        } else {
            local = ::core::ptr::null_mut::<OLECHAR>();
            uri = local;
        }
        if (*This).vbInterface != 0 {
            hr = IVBSAXContentHandler_startElement(
                (*handler).vbhandler,
                &raw mut uri,
                &raw mut local,
                &raw mut (*element).qname,
                &raw mut (*This).IVBSAXAttributes_iface,
            );
        } else {
            hr = ISAXContentHandler_startElement(
                (*handler).handler,
                if !uri.is_null() {
                    uri as *const WCHAR
                } else {
                    &raw const empty_str
                },
                SysStringLen(uri) as ::core::ffi::c_int,
                if !local.is_null() {
                    local as *const WCHAR
                } else {
                    &raw const empty_str
                },
                SysStringLen(local) as ::core::ffi::c_int,
                (*element).qname as *const WCHAR,
                SysStringLen((*element).qname) as ::core::ffi::c_int,
                &raw mut (*This).ISAXAttributes_iface,
            );
        }
        if sax_callback_failed(This, hr) != 0 {
            format_error_message_from_id(This, hr);
        }
    }
}

unsafe extern "C" fn libxmlEndElementNS(
    ctx: *mut ::core::ffi::c_void,
    localname: *const xmlChar,
    prefix: *const xmlChar,
    URI: *const xmlChar,
) {
    let This: *mut saxlocator = ctx as *mut saxlocator;
    let handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*This).saxreader);
    let mut element: *mut element_entry = core::ptr::null_mut();
    let mut p: *const xmlChar = core::ptr::null();
    let mut uri: BSTR = core::ptr::null_mut();
    let mut local: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    update_position(This, (FALSE) as BOOL);
    p = (*(*(*This).pParserCtxt).input).cur;

    if (*(*This).saxreader).version as ::core::ffi::c_uint
        >= MSXML4 as ::core::ffi::c_uint
    {
        p = p.offset(-1);
        while p > (*(*(*This).pParserCtxt).input).base && *p as ::core::ffi::c_int != '>' as ::core::ffi::c_int {
            if *p as ::core::ffi::c_int == '\n' as ::core::ffi::c_int
                || *p as ::core::ffi::c_int == '\r' as ::core::ffi::c_int
                    && *p.offset(1 as isize) as ::core::ffi::c_int != '\n' as ::core::ffi::c_int
            {
                (*This).line -= 1;
            }
            p = p.offset(-1);
        }
    } else if *p.offset(-(1 as isize)) as ::core::ffi::c_int != '>' as ::core::ffi::c_int
        || *p.offset(-(2 as isize)) as ::core::ffi::c_int != '/' as ::core::ffi::c_int
    {
        p = p.offset(-1);
        while p.offset(-(2 as isize)) >= (*(*(*This).pParserCtxt).input).base
            && *p.offset(-(2 as isize)) as ::core::ffi::c_int != '<' as ::core::ffi::c_int
            && *p.offset(-(1 as isize)) as ::core::ffi::c_int != '/' as ::core::ffi::c_int
        {
            if *p as ::core::ffi::c_int == '\n' as ::core::ffi::c_int
                || *p as ::core::ffi::c_int == '\r' as ::core::ffi::c_int
                    && *p.offset(1 as isize) as ::core::ffi::c_int != '\n' as ::core::ffi::c_int
            {
                (*This).line -= 1;
            }
            p = p.offset(-1);
        }
    }
    (*This).column = 0 as ::core::ffi::c_int;
    while p >= (*(*(*This).pParserCtxt).input).base
        && *p as ::core::ffi::c_int != '\n' as ::core::ffi::c_int
        && *p as ::core::ffi::c_int != '\r' as ::core::ffi::c_int
    {
        (*This).column += 1;
        p = p.offset(-1);
    }

    uri = find_element_uri(This, URI);
    element = pop_element_ns(This);

    if saxreader_has_handler(This, SAXContentHandler) == 0 {
        free_attribute_values(This);
        (*This).attr_count = 0 as ::core::ffi::c_int;
        free_element_entry(element);
        return;
    }

    if is_namespaces_enabled((*This).saxreader) != 0 {
        local = (*element).local;
    } else {
        local = core::ptr::null_mut();
        uri = local;
    }

    if (*This).vbInterface != 0 {
        hr = IVBSAXContentHandler_endElement(
            (*handler).vbhandler,
            core::ptr::addr_of_mut!(uri),
            core::ptr::addr_of_mut!(local),
            core::ptr::addr_of_mut!((*element).qname),
        );
    } else {
        hr = ISAXContentHandler_endElement(
            (*handler).handler,
            if !uri.is_null() {
                uri as *const WCHAR
            } else {
                core::ptr::addr_of!(empty_str)
            },
            SysStringLen(uri) as ::core::ffi::c_int,
            if !local.is_null() {
                local as *const WCHAR
            } else {
                core::ptr::addr_of!(empty_str)
            },
            SysStringLen(local) as ::core::ffi::c_int,
            (*element).qname as *const WCHAR,
            SysStringLen((*element).qname) as ::core::ffi::c_int,
        );
    }

    free_attribute_values(This);
    (*This).attr_count = 0 as ::core::ffi::c_int;

    if sax_callback_failed(This, hr) != 0 {
        format_error_message_from_id(This, hr);
        free_element_entry(element);
        return;
    }

    if is_namespaces_enabled((*This).saxreader) != 0 {
        let mut i: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
        while iterate_endprefix_index(This, element, core::ptr::addr_of_mut!(i)) != 0
            && saxreader_has_handler(This, SAXContentHandler) != 0
        {
            if (*This).vbInterface != 0 {
                hr = IVBSAXContentHandler_endPrefixMapping(
                    (*handler).vbhandler,
                    core::ptr::addr_of_mut!((*(*element).ns.offset(i as isize)).prefix),
                );
            } else {
                hr = ISAXContentHandler_endPrefixMapping(
                    (*handler).handler,
                    (*(*element).ns.offset(i as isize)).prefix as *const WCHAR,
                    SysStringLen((*(*element).ns.offset(i as isize)).prefix) as ::core::ffi::c_int,
                );
            }

            if sax_callback_failed(This, hr) != 0 {
                break;
            }
        }

        if sax_callback_failed(This, hr) != 0 {
            format_error_message_from_id(This, hr);
        }
    }

    free_element_entry(element);
}

unsafe extern "C" fn libxmlCharacters(
    ctx: *mut ::core::ffi::c_void,
    ch: *const xmlChar,
    len: ::core::ffi::c_int,
) {
    let This: *mut saxlocator = ctx as *mut saxlocator;
    let mut Chars: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut cur: *mut xmlChar;
    let mut end: *mut xmlChar;
    let mut lastEvent: BOOL = (FALSE as i32);

    if saxreader_has_handler(This, SAXContentHandler) == 0 {
        return;
    }

    update_position(This, (FALSE) as BOOL);
    cur = (*(*(*This).pParserCtxt).input).cur as *mut xmlChar;
    while cur >= (*(*(*This).pParserCtxt).input).base as *mut xmlChar
        && *cur as ::core::ffi::c_int != '>' as i32
    {
        if *cur as ::core::ffi::c_int == '\n' as i32
            || *cur as ::core::ffi::c_int == '\r' as i32
                && *cur.offset(1 as isize) as ::core::ffi::c_int
                    != '\n' as i32
        {
            (*This).line -= 1;
        }
        cur = cur.offset(-1);
    }
    (*This).column = 1;
    while cur >= (*(*(*This).pParserCtxt).input).base as *mut xmlChar
        && *cur as ::core::ffi::c_int != '\n' as i32
        && *cur as ::core::ffi::c_int != '\r' as i32
    {
        (*This).column += 1;
        cur = cur.offset(-1);
    }

    cur = ch as *mut xmlChar;
    if *ch.offset(-(1 as isize)) as ::core::ffi::c_int == '\r' as i32 {
        cur = cur.offset(-1);
    }
    end = cur;

    while 1 != 0 {
        while (end.offset_from(ch) as ::core::ffi::c_longlong) < len as ::core::ffi::c_longlong
            && *end as ::core::ffi::c_int != '\r' as i32
        {
            end = end.offset(1);
        }
        if end.offset_from(ch) as ::core::ffi::c_longlong == len as ::core::ffi::c_longlong {
            lastEvent = (TRUE as i32);
        } else {
            *end = '\n' as i32 as xmlChar;
            end = end.offset(1);
        }

        if (*(*This).saxreader).version as ::core::ffi::c_uint
            >= MSXML4 as ::core::ffi::c_uint
        {
            let mut p: *mut xmlChar;

            p = cur;
            while p != end {
                if *p as ::core::ffi::c_int == '\n' as i32 {
                    (*This).line += 1;
                    (*This).column = 1;
                } else {
                    (*This).column += 1;
                }
                p = p.offset(1);
            }

            if lastEvent == 0 {
                (*This).column = 0;
            }
        }

        Chars = pooled_bstr_from_xmlCharN(
            core::ptr::addr_of_mut!((*(*This).saxreader).pool),
            cur,
            end.offset_from(cur) as ::core::ffi::c_longlong as ::core::ffi::c_int,
        );
        hr = saxreader_saxcharacters(This, Chars);

        if sax_callback_failed(This, hr) != 0 {
            format_error_message_from_id(This, hr);
            return;
        }

        if ((*(*This).saxreader).version as ::core::ffi::c_uint)
            < MSXML4 as ::core::ffi::c_uint
        {
            (*This).column = ((*This).column as ::core::ffi::c_longlong
                + end.offset_from(cur) as ::core::ffi::c_longlong)
                as ::core::ffi::c_int;
        }

        if lastEvent != 0 {
            break;
        }

        *end.offset(-(1 as isize)) = '\r' as i32 as xmlChar;
        if *end as ::core::ffi::c_int == '\n' as i32 {
            end = end.offset(1);
            (*This).column += 1;
        }
        cur = end;

        if end.offset_from(ch) as ::core::ffi::c_longlong == len as ::core::ffi::c_longlong {
            break;
        }
    }
}

unsafe extern "C" fn libxmlSetDocumentLocator(
    ctx: *mut ::core::ffi::c_void,
    loc: xmlSAXLocatorPtr,
) {
    let This: *mut saxlocator = ctx as *mut saxlocator;
    let handler: *mut saxcontenthandler_iface = saxreader_get_contenthandler((*This).saxreader);
    let mut hr: HRESULT = S_OK;

    if saxreader_has_handler(This, SAXContentHandler) != 0 {
        if (*This).vbInterface != 0 {
            hr = IVBSAXContentHandler_putref_documentLocator(
                (*handler).vbhandler,
                core::ptr::addr_of_mut!((*This).IVBSAXLocator_iface),
            );
        } else {
            hr = ISAXContentHandler_putDocumentLocator(
                (*handler).handler,
                core::ptr::addr_of_mut!((*This).ISAXLocator_iface),
            );
        }
    }

    if ((hr) < 0) {
        format_error_message_from_id(This, hr);
    }
}

unsafe extern "C" fn libxmlComment(mut ctx: *mut ::core::ffi::c_void, mut value: *const xmlChar) {
    let mut This: *mut saxlocator = ctx as *mut saxlocator;
    let mut handler: *mut saxlexicalhandler_iface = saxreader_get_lexicalhandler((*This).saxreader);
    let mut bValue: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut hr: HRESULT = 0;
    let mut p: *const xmlChar = (*(*(*This).pParserCtxt).input).cur;

    update_position(This, (FALSE) as BOOL);
    while p.offset(-(4 as isize)) >= (*(*(*This).pParserCtxt).input).base
        && memcmp(
            p.offset(-(4 as isize)) as *const ::core::ffi::c_void,
            b"<!--\0".as_ptr() as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize,
        ) != 0
    {
        if *p == b'\n' || (*p == b'\r' && *p.offset(1 as isize) != b'\n') {
            (*This).line -= 1;
        }
        p = p.offset(-1);
    }

    (*This).column = 0;
    while p >= (*(*(*This).pParserCtxt).input).base && *p != b'\n' && *p != b'\r' {
        (*This).column += 1;
        p = p.offset(-1);
    }

    if saxreader_has_handler(This, SAXLexicalHandler) == 0 {
        return;
    }

    bValue = pooled_bstr_from_xmlChar(::core::ptr::addr_of_mut!((*(*This).saxreader).pool), value);

    if (*This).vbInterface != 0 {
        hr = IVBSAXLexicalHandler_comment((*handler).vbhandler, ::core::ptr::addr_of_mut!(bValue));
    } else {
        hr = ISAXLexicalHandler_comment(
            (*handler).handler,
            bValue as *const WCHAR,
            SysStringLen(bValue) as ::core::ffi::c_int,
        );
    }

    if hr < 0 {
        format_error_message_from_id(This, hr);
    }
}

#[no_mangle]
unsafe extern "C" fn libxmlFatalError_v(ctx: *mut ::core::ffi::c_void, msg: *const ::core::ffi::c_char, ap_list: *mut ::core::ffi::c_void) {
    let mut This: *mut saxlocator = ctx as *mut saxlocator;
    let mut handler: *mut saxerrorhandler_iface = saxreader_get_errorhandler((*This).saxreader);
    let mut message: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut error: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut args_0: va_list = *(ap_list as *mut va_list);

    if (*This).ret != S_OK {
        xmlStopParser((*This).pParserCtxt);
        return;
    }


    vsprintf(
        core::ptr::addr_of_mut!(message) as *mut ::core::ffi::c_char,
        msg,
        args_0,
    );


    len = MultiByteToWideChar(
        CP_UNIXCP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!(message) as *mut ::core::ffi::c_char as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    error = malloc(
        (::core::mem::size_of::<WCHAR>() as usize).wrapping_mul(len as usize),
    ) as *mut WCHAR;
    if !error.is_null() {
        MultiByteToWideChar(
            CP_UNIXCP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(message) as *mut ::core::ffi::c_char as LPCSTR,
            -(1 as ::core::ffi::c_int),
            error as LPWSTR,
            len as ::core::ffi::c_int,
        );
        TRACE!(
            "fatal error for %p: %s\n",
            This,
            debugstr_w(error)
        );
    }

    if saxreader_has_handler(This, SAXErrorHandler) == 0 {
        xmlStopParser((*This).pParserCtxt);
        (*This).ret = E_FAIL;
        free(error as *mut ::core::ffi::c_void);
        return;
    }

    if (*This).vbInterface != 0 {
        let mut bstrError: BSTR = SysAllocString(error);
        IVBSAXErrorHandler_fatalError(
            (*handler).vbhandler,
            core::ptr::addr_of_mut!((*This).IVBSAXLocator_iface),
            core::ptr::addr_of_mut!(bstrError),
            E_FAIL,
        );
        SysFreeString(bstrError);
    } else {
        ISAXErrorHandler_fatalError(
            (*handler).handler,
            core::ptr::addr_of_mut!((*This).ISAXLocator_iface),
            error,
            E_FAIL,
        );
    }

    free(error as *mut ::core::ffi::c_void);

    xmlStopParser((*This).pParserCtxt);
    (*This).ret = E_FAIL;
}



unsafe extern "C" fn saxreader_get_cdata_chunk(str: *const xmlChar, mut len: c_int) -> BSTR {
    let mut bstr: BSTR = bstr_from_xmlCharN(str, len);
    let mut ret: BSTR;
    let mut ptr: *mut WCHAR;

    len = SysStringLen(bstr) as c_int;
    ptr = bstr.offset(len as isize).offset(-(1 as isize)) as *mut WCHAR;
    while (*ptr as c_int == '\r' as c_int || *ptr as c_int == '\n' as c_int) && ptr >= bstr {
        ptr = ptr.offset(-1);
    }

    loop {
        ptr = ptr.offset(1);
        if !(*ptr != 0) {
            break;
        }
        if *ptr as c_int == '\r' as c_int {
            if *ptr.offset(1 as isize) as c_int == '\r' as c_int
                || *ptr.offset(1 as isize) as c_int == '\n' as c_int
            {
                /* shift tail */
                let fresh15 = len;
                len = len - 1;
                memmove(
                    ptr as *mut c_void,
                    ptr.offset(1 as isize) as *const c_void,
                    (fresh15 as i64 - ptr.offset_from(bstr) as i64) as usize,
                );
            } else {
                *ptr = '\n' as WCHAR;
            }
        }
    }

    ret = SysAllocStringLen(bstr as *const OLECHAR, len as UINT);
    SysFreeString(bstr);
    return ret;
}

unsafe extern "C" fn libxml_cdatablock(ctx: *mut ::core::ffi::c_void, value: *const xmlChar, len: ::core::ffi::c_int) {
    let mut start: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut end: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let locator: *mut saxlocator = ctx as *mut saxlocator;
    let lexical: *mut saxlexicalhandler_iface = saxreader_get_lexicalhandler((*locator).saxreader);
    let mut hr: HRESULT = S_OK;
    let mut chars: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut i: ::core::ffi::c_int = 0;

    update_position(locator, (FALSE) as BOOL);
    if saxreader_has_handler(locator, SAXLexicalHandler) != 0 {
        if (*locator).vbInterface != 0 {
            hr = IVBSAXLexicalHandler_startCDATA((*lexical).vbhandler);
        } else {
            hr = ISAXLexicalHandler_startCDATA((*lexical).handler);
        }
    }

    if hr < 0 {
        format_error_message_from_id(locator, hr);
        return;
    }

    start = value;
    end = ::core::ptr::null::<xmlChar>();
    i = 0;

    while i < len {
        /* scan for newlines */
        if *value.offset(i as isize) as ::core::ffi::c_int == '\r' as ::core::ffi::c_int
            || *value.offset(i as isize) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int
        {
            /* skip newlines/linefeeds */
            while i < len {
                if *value.offset(i as isize) as ::core::ffi::c_int != '\r' as ::core::ffi::c_int
                    && *value.offset(i as isize) as ::core::ffi::c_int != '\n' as ::core::ffi::c_int
                {
                    break;
                }
                i += 1;
            }
            end = value.offset(i as isize);

            /* report */
            chars = saxreader_get_cdata_chunk(start, end.offset_from(start) as ::core::ffi::c_int);
            hr = saxreader_saxcharacters(locator, chars);
            SysFreeString(chars);

            start = value.offset(i as isize);
            end = ::core::ptr::null::<xmlChar>();
        }
        i += 1;
        (*locator).column += 1;
    }

    /* no newline chars (or last chunk) report as a whole */
    if end.is_null() && start == value {
        /* report */
        chars = bstr_from_xmlCharN(
            start,
            (len as isize - start.offset_from(value)) as ::core::ffi::c_int,
        );
        hr = saxreader_saxcharacters(locator, chars);
        SysFreeString(chars);
    }

    if saxreader_has_handler(locator, SAXLexicalHandler) != 0 {
        if (*locator).vbInterface != 0 {
            hr = IVBSAXLexicalHandler_endCDATA((*lexical).vbhandler);
        } else {
            hr = ISAXLexicalHandler_endCDATA((*lexical).handler);
        }
    }

    if hr < 0 {
        format_error_message_from_id(locator, hr);
    }
}

unsafe extern "C" fn libxmlresolveentity(
    ctx: *mut core::ffi::c_void,
    publicid: *const xmlChar,
    systemid: *const xmlChar,
) -> xmlParserInputPtr {
    // FIXME("entity resolving not implemented, %s, %s\n", publicid, systemid);
    xmlSAX2ResolveEntity(ctx, publicid, systemid)
}

unsafe extern "system" fn ivbsaxlocator_QueryInterface(iface: *mut IVBSAXLocator, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXLocator(iface);

    *ppvObject = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IVBSAXLocator)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IVBSAXAttributes)) != false {
        *ppvObject = core::ptr::addr_of_mut!((*This).IVBSAXAttributes_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IVBSAXLocator_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn ivbsaxlocator_AddRef(iface: *mut IVBSAXLocator) -> ULONG {
    let mut This: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    TRACE!("%p\n", This);
    return ISAXLocator_AddRef(core::ptr::addr_of_mut!((*This).ISAXLocator_iface));
}

unsafe extern "system" fn ivbsaxlocator_Release(iface: *mut IVBSAXLocator) -> ULONG {
    let This: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    return ISAXLocator_Release(core::ptr::addr_of_mut!((*This).ISAXLocator_iface));
}

unsafe extern "system" fn ivbsaxlocator_GetTypeInfoCount(iface: *mut IVBSAXLocator, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut saxlocator = impl_from_IVBSAXLocator(iface);

    *pctinfo = 1;

    return S_OK;
}
unsafe extern "system" fn ivbsaxlocator_GetTypeInfo(
    iface: *mut IVBSAXLocator,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    return get_typeinfo(IVBSAXLocator_tid, ppTInfo);
}
unsafe extern "system" fn ivbsaxlocator_GetIDsOfNames(
    mut iface: *mut IVBSAXLocator,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }
    hr = get_typeinfo(IVBSAXLocator_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn ivbsaxlocator_Invoke(
    iface: *mut IVBSAXLocator,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n",
        iface,
        dispIdMember,
        debugstr_guid(riid as *const _GUID),
        lcid,
        wFlags as i32,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr
    );

    hr = get_typeinfo(IVBSAXLocator_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn ivbsaxlocator_get_columnNumber(
    iface: *mut IVBSAXLocator,
    pnColumn: *mut core::ffi::c_int,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    return ISAXLocator_getColumnNumber(core::ptr::addr_of_mut!((*This).ISAXLocator_iface), pnColumn);
}

unsafe extern "system" fn ivbsaxlocator_get_lineNumber(
    iface: *mut IVBSAXLocator,
    pnLine: *mut ::core::ffi::c_int,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    return ISAXLocator_getLineNumber(core::ptr::addr_of_mut!((*This).ISAXLocator_iface), pnLine);
}
unsafe extern "system" fn ivbsaxlocator_get_publicId(iface: *mut IVBSAXLocator, ret: *mut BSTR) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    let mut publicidW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT;

    TRACE!("(%p)->(%p)\n", This, ret);

    if ret.is_null() {
        return E_POINTER;
    }

    *ret = core::ptr::null_mut();
    hr = ISAXLocator_getPublicId(core::ptr::addr_of_mut!((*This).ISAXLocator_iface), core::ptr::addr_of_mut!(publicidW));
    if hr < 0 {
        return hr;
    }

    return return_bstr(publicidW, ret);
}

unsafe extern "system" fn ivbsaxlocator_get_systemId(iface: *mut IVBSAXLocator, ret: *mut BSTR) -> HRESULT {
    let This: *mut saxlocator = impl_from_IVBSAXLocator(iface);
    let mut systemidW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT;

    if ret.is_null() {
        return E_POINTER;
    }

    *ret = core::ptr::null_mut();
    hr = ISAXLocator_getSystemId(core::ptr::addr_of_mut!((*This).ISAXLocator_iface), core::ptr::addr_of_mut!(systemidW));
    if hr < 0 {
        return hr;
    }

    return return_bstr(systemidW, ret);
}
unsafe extern "system" fn isaxlocator_QueryInterface(iface: *mut ISAXLocator, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXLocator(iface);

    *ppvObject = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISAXLocator)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISAXAttributes)) != false {
        *ppvObject = core::ptr::addr_of_mut!((*This).ISAXAttributes_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("interface %s not implemented\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    ISAXLocator_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn isaxlocator_AddRef(iface: *mut ISAXLocator) -> ULONG {
    let This: *mut saxlocator = impl_from_ISAXLocator(iface);
    let ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn isaxlocator_Release(iface: *mut ISAXLocator) -> ULONG {
    let This: *mut saxlocator = impl_from_ISAXLocator(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    // TRACE("%p, refcount %ld.\n", iface, ref); (trace-only, no behavioral effect)

    if ref_0 == 0 {
        let mut element: *mut element_entry = core::ptr::null_mut();
        let mut element2: *mut element_entry = core::ptr::null_mut();
        let mut index: ::core::ffi::c_int = 0;

        SysFreeString((*This).publicId);
        SysFreeString((*This).systemId);
        SysFreeString((*This).namespaceUri);

        index = 0 as ::core::ffi::c_int;
        while index < (*This).attr_alloc_count {
            SysFreeString((*(*This).attributes.offset(index as isize)).szLocalname);
            SysFreeString((*(*This).attributes.offset(index as isize)).szValue);
            SysFreeString((*(*This).attributes.offset(index as isize)).szQName);
            index += 1;
        }
        free((*This).attributes as *mut ::core::ffi::c_void);

        /* element stack */
        element = ((*This).elements.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(element_entry, entry) as isize),
        ) as *mut element_entry;
        element2 = ((*element).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(element_entry, entry) as isize),
        ) as *mut element_entry;
        while core::ptr::addr_of_mut!((*element).entry)
            != core::ptr::addr_of_mut!((*This).elements)
        {
            list_remove(core::ptr::addr_of_mut!((*element).entry));
            free_element_entry(element);
            element = element2;
            element2 = ((*element).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(element_entry, entry) as isize),
            ) as *mut element_entry;
        }

        ISAXXMLReader_Release(core::ptr::addr_of_mut!(
            (*(*This).saxreader).ISAXXMLReader_iface
        ));
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn isaxlocator_getColumnNumber(
    iface: *mut ISAXLocator,
    pnColumn: *mut i32,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXLocator(iface);

    *pnColumn = (*This).column;
    return S_OK;
}

unsafe extern "system" fn isaxlocator_getLineNumber(
    iface: *mut ISAXLocator,
    pnLine: *mut ::core::ffi::c_int,
) -> HRESULT {
    let This: *mut saxlocator = impl_from_ISAXLocator(iface);

    *pnLine = (*This).line;
    return S_OK;
}

unsafe extern "system" fn isaxlocator_getPublicId(
    iface: *mut ISAXLocator,
    ppwchPublicId: *mut *const WCHAR,
) -> HRESULT {
    let publicId: BSTR;
    let This: *mut saxlocator = impl_from_ISAXLocator(iface);

    SysFreeString((*This).publicId);

    publicId = bstr_from_xmlChar(xmlSAX2GetPublicId((*This).pParserCtxt as *mut core::ffi::c_void));
    if SysStringLen(publicId) != 0 {
        (*This).publicId = publicId;
    } else {
        SysFreeString(publicId);
        (*This).publicId = core::ptr::null_mut();
    }

    *ppwchPublicId = (*This).publicId as *const WCHAR;
    return S_OK;
}

unsafe extern "system" fn isaxlocator_getSystemId(
    iface: *mut ISAXLocator,
    ppwchSystemId: *mut *const WCHAR,
) -> HRESULT {
    let mut systemId: BSTR;
    let This: *mut saxlocator = impl_from_ISAXLocator(iface);

    SysFreeString((*This).systemId);

    systemId = bstr_from_xmlChar(xmlSAX2GetSystemId(((*This).pParserCtxt).cast()));
    if SysStringLen(systemId) != 0 {
        (*This).systemId = systemId;
    } else {
        SysFreeString(systemId);
        (*This).systemId = core::ptr::null_mut();
    }

    *ppwchSystemId = (*This).systemId as *const WCHAR;
    return S_OK;
}

unsafe extern "C" fn SAXLocator_create(
    reader: *mut saxreader,
    ppsaxlocator: *mut *mut saxlocator,
    vbInterface: BOOL,
) -> HRESULT {
    static w3xmlns: [WCHAR; 30] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0077, 0x0077, 0x0077,
    0x002E, 0x0077, 0x0033, 0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0032, 0x0030,
    0x0030, 0x0030, 0x002F, 0x0078, 0x006D, 0x006C, 0x006E, 0x0073, 0x002F, 0x0000,
];

    let mut locator: *mut saxlocator = core::ptr::null_mut::<saxlocator>();

    locator = malloc(core::mem::size_of::<saxlocator>() as usize) as *mut saxlocator;
    if locator.is_null() {
        return E_OUTOFMEMORY;
    }

    (*locator).IVBSAXLocator_iface.lpVtbl = &raw const VBSAXLocatorVtbl as *const IVBSAXLocatorVtbl;
    (*locator).ISAXLocator_iface.lpVtbl = &raw const SAXLocatorVtbl as *const ISAXLocatorVtbl;
    (*locator).IVBSAXAttributes_iface.lpVtbl =
        &raw const ivbsaxattributes_vtbl as *const IVBSAXAttributesVtbl;
    (*locator).ISAXAttributes_iface.lpVtbl =
        &raw const isaxattributes_vtbl as *const ISAXAttributesVtbl;
    (*locator).ref_ = 1;
    (*locator).vbInterface = vbInterface;

    (*locator).saxreader = reader;
    ISAXXMLReader_AddRef(&raw mut (*reader).ISAXXMLReader_iface);

    (*locator).pParserCtxt = core::ptr::null_mut::<xmlParserCtxt>();
    (*locator).publicId = core::ptr::null_mut::<OLECHAR>();
    (*locator).systemId = core::ptr::null_mut::<OLECHAR>();
    (*locator).line = if ((*reader).version as u32) < MSXML4 {
        0
    } else {
        1
    };
    (*locator).column = 0;
    (*locator).ret = S_OK;
    if ((*(*locator).saxreader).version as u32) >= MSXML6 {
        (*locator).namespaceUri = SysAllocString(&raw const w3xmlns as *const u16);
    } else {
        (*locator).namespaceUri =
            SysAllocStringLen(core::ptr::null::<u16>(), 0);
    }
    if (*locator).namespaceUri.is_null() {
        ISAXXMLReader_Release(&raw mut (*reader).ISAXXMLReader_iface);
        free(locator as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*locator).attr_alloc_count = 8;
    (*locator).attr_count = 0;
    (*locator).attributes = calloc(
        ((*locator).attr_alloc_count as usize) as _,
        (core::mem::size_of::<_attributes>() as usize) as _,
    ) as *mut _attributes;
    if (*locator).attributes.is_null() {
        ISAXXMLReader_Release(&raw mut (*reader).ISAXXMLReader_iface);
        SysFreeString((*locator).namespaceUri);
        free(locator as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    list_init(&raw mut (*locator).elements);

    *ppsaxlocator = locator;

    return S_OK;
}

unsafe extern "C" fn internal_parseBuffer(This: *mut saxreader, buffer: *const core::ffi::c_char, size: core::ffi::c_int, vbInterface: BOOL) -> HRESULT {
    let mut encoding: xmlCharEncoding = XML_CHAR_ENCODING_NONE;
    let mut enc_name: *mut xmlChar = core::ptr::null_mut();
    let mut locator: *mut saxlocator = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = SAXLocator_create(This, core::ptr::addr_of_mut!(locator), vbInterface);
    if hr < 0 {
        return hr;
    }

    if size >= 4 {
        encoding = xmlDetectCharEncoding(buffer as *mut xmlChar, 4);
        enc_name = xmlGetCharEncodingName(encoding) as *mut xmlChar;
    }

    /* if libxml2 detection failed try to guess */
    if encoding == XML_CHAR_ENCODING_NONE {
        let ptr: *const WCHAR = buffer as *mut WCHAR;
        /* an xml declaration with optional encoding will still be handled by the parser */
        if (size >= 2)
            && *ptr == '<' as u16
            && *ptr.offset(1 as isize) != '?' as u16
        {
            enc_name = xmlGetCharEncodingName(XML_CHAR_ENCODING_UTF16LE) as *mut xmlChar;
            encoding = XML_CHAR_ENCODING_UTF16LE;
        }
    } else if encoding == XML_CHAR_ENCODING_UTF8 {
        enc_name = xmlGetCharEncodingName(encoding) as *mut xmlChar;
    } else {
        enc_name = core::ptr::null_mut();
    }

    (*locator).pParserCtxt = xmlCreateMemoryParserCtxt(buffer, size);
    if (*locator).pParserCtxt.is_null() {
        ISAXLocator_Release(core::ptr::addr_of_mut!((*locator).ISAXLocator_iface));
        return E_FAIL;
    }

    if !enc_name.is_null() {
        (*(*locator).pParserCtxt).encoding = xmlStrdup(enc_name);
        if encoding == XML_CHAR_ENCODING_UTF16LE {
            xmlSwitchEncoding((*locator).pParserCtxt, encoding);
        }
    }

    xmlFree((*(*locator).pParserCtxt).sax as *mut core::ffi::c_void);
    (*(*locator).pParserCtxt).sax = core::ptr::addr_of_mut!((*(*locator).saxreader).sax) as *mut _xmlSAXHandler;
    (*(*locator).pParserCtxt).userData = locator as *mut core::ffi::c_void;

    (*This).isParsing = (TRUE as i32);
    if xmlParseDocument((*locator).pParserCtxt) == -1
        && (*locator).ret == S_OK
    {
        hr = E_FAIL;
    } else {
        hr = (*locator).ret;
    }
    (*This).isParsing = (FALSE as i32);

    if !(*locator).pParserCtxt.is_null() {
        (*(*locator).pParserCtxt).sax = core::ptr::null_mut();
        xmlFreeParserCtxt((*locator).pParserCtxt);
        (*locator).pParserCtxt = core::ptr::null_mut();
    }

    ISAXLocator_Release(core::ptr::addr_of_mut!((*locator).ISAXLocator_iface));
    return hr;
}

unsafe extern "C" fn internal_parseStream(This: *mut saxreader, stream: *mut ISequentialStream, vbInterface: BOOL) -> HRESULT {
    let mut locator: *mut saxlocator = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut dataRead: ULONG;
    let mut data: [core::ffi::c_char; 2048] = [0; 2048];
    let mut ret: core::ffi::c_int;

    dataRead = 0;
    hr = ISequentialStream_Read(
        stream,
        core::ptr::addr_of_mut!(data) as *mut core::ffi::c_char as *mut core::ffi::c_void,
        core::mem::size_of_val(&data) as ULONG,
        core::ptr::addr_of_mut!(dataRead),
    );
    if hr < 0 {
        return hr;
    }

    hr = SAXLocator_create(This, core::ptr::addr_of_mut!(locator), vbInterface);
    if hr < 0 {
        return hr;
    }

    (*locator).pParserCtxt = xmlCreatePushParserCtxt(
        core::ptr::addr_of_mut!((*(*locator).saxreader).sax),
        locator as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(data) as *mut core::ffi::c_char,
        dataRead as core::ffi::c_int,
        core::ptr::null::<core::ffi::c_char>(),
    );
    if (*locator).pParserCtxt.is_null() {
        ISAXLocator_Release(core::ptr::addr_of_mut!((*locator).ISAXLocator_iface));
        return E_FAIL;
    }

    (*This).isParsing = (TRUE as i32);

    loop {
        dataRead = 0;
        hr = ISequentialStream_Read(
            stream,
            core::ptr::addr_of_mut!(data) as *mut core::ffi::c_char as *mut core::ffi::c_void,
            core::mem::size_of_val(&data) as ULONG,
            core::ptr::addr_of_mut!(dataRead),
        );
        if hr < 0 || dataRead == 0 {
            break;
        }

        ret = xmlParseChunk(
            (*locator).pParserCtxt,
            core::ptr::addr_of_mut!(data) as *mut core::ffi::c_char,
            dataRead as core::ffi::c_int,
            0,
        );
        hr = if (ret) as u32 != XML_ERR_OK && (*locator).ret == S_OK {
            E_FAIL
        } else {
            (*locator).ret
        };
        if !(hr == S_OK) {
            break;
        }
    }

    if hr >= 0 {
        ret = xmlParseChunk(
            (*locator).pParserCtxt,
            core::ptr::addr_of_mut!(data) as *mut core::ffi::c_char,
            0,
            1,
        );
        hr = if (ret) as u32 != XML_ERR_OK && (*locator).ret == S_OK {
            E_FAIL
        } else {
            (*locator).ret
        };
    }

    (*This).isParsing = (FALSE as i32);

    xmlFreeParserCtxt((*locator).pParserCtxt);
    (*locator).pParserCtxt = core::ptr::null_mut();
    ISAXLocator_Release(core::ptr::addr_of_mut!((*locator).ISAXLocator_iface));
    return hr;
}

unsafe extern "C" fn internal_parse(
    This: *mut saxreader,
    mut varInput: VARIANT,
    vbInterface: BOOL,
) -> HRESULT {
    let mut hr: HRESULT = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut varInput));

    /* Dispose of the BSTRs in the pool from a prior run, if any. */
    free_bstr_pool(core::ptr::addr_of_mut!((*This).pool));

    let vt: i32 = V_VT!(&raw mut varInput) as i32;
    'sw: {
        if vt == VT_BSTR || vt == (VT_BSTR | VT_BYREF) {
            let mut str: BSTR = if V_ISBYREF!(&raw mut varInput) != 0 {
                *V_BSTRREF!(&raw mut varInput)
            } else {
                V_BSTR!(&raw mut varInput)
            };
            hr = internal_parseBuffer(
                This,
                str as *const core::ffi::c_char,
                (lstrlenW(str) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()) as core::ffi::c_int,
                vbInterface,
            );
        } else if vt == (VT_ARRAY | VT_UI1) {
            let mut pSAData: *mut core::ffi::c_void = core::ptr::null_mut();
            let mut lBound: LONG = 0;
            let mut uBound: LONG = 0;
            let mut dataRead: ULONG = 0;

            hr = SafeArrayGetLBound(V_ARRAY!(&raw mut varInput), 1, &raw mut lBound);
            if hr != S_OK {
                break 'sw;
            }
            hr = SafeArrayGetUBound(V_ARRAY!(&raw mut varInput), 1, &raw mut uBound);
            if hr != S_OK {
                break 'sw;
            }
            dataRead = ((uBound - lBound) as UINT)
                .wrapping_mul(SafeArrayGetElemsize(V_ARRAY!(&raw mut varInput))) as ULONG;
            hr = SafeArrayAccessData(V_ARRAY!(&raw mut varInput), &raw mut pSAData);
            if hr != S_OK {
                break 'sw;
            }
            hr = internal_parseBuffer(
                This,
                pSAData as *const core::ffi::c_char,
                dataRead as core::ffi::c_int,
                vbInterface,
            );
            SafeArrayUnaccessData(V_ARRAY!(&raw mut varInput));
        } else if vt == VT_UNKNOWN || vt == VT_DISPATCH {
            let mut stream: *mut ISequentialStream = core::ptr::null_mut();
            let mut xmlDoc: *mut IXMLDOMDocument = core::ptr::null_mut();

            if V_UNKNOWN!(&raw mut varInput).is_null() {
                return E_INVALIDARG;
            }

            if IUnknown_QueryInterface(
                V_UNKNOWN!(&raw mut varInput),
                &raw const IID_IXMLDOMDocument,
                &raw mut xmlDoc as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                let mut bstrData: BSTR = core::ptr::null_mut();

                IXMLDOMDocument_get_xml(xmlDoc, &raw mut bstrData);
                hr = internal_parseBuffer(
                    This,
                    bstrData as *const core::ffi::c_char,
                    SysStringByteLen(bstrData) as core::ffi::c_int,
                    vbInterface,
                );
                IXMLDOMDocument_Release(xmlDoc);
                SysFreeString(bstrData);
                break 'sw;
            }

            /* try base interface first */
            IUnknown_QueryInterface(
                V_UNKNOWN!(&raw mut varInput),
                &raw const IID_ISequentialStream,
                &raw mut stream as *mut *mut core::ffi::c_void,
            );
            if stream.is_null() {
                /* this should never happen if IStream is implemented properly, but just in case */
                IUnknown_QueryInterface(
                    V_UNKNOWN!(&raw mut varInput),
                    &raw const IID_IStream,
                    &raw mut stream as *mut *mut core::ffi::c_void,
                );
            }

            if !stream.is_null() {
                hr = internal_parseStream(This, stream, vbInterface);
                ISequentialStream_Release(stream);
            } else {
                WARN!("IUnknown* input doesn't support any of expected interfaces\n");
                hr = E_INVALIDARG;
            }
        } else {
            WARN!("vt %d not implemented\n", V_VT!(&raw mut varInput) as c_int);
            hr = E_INVALIDARG;
        }
    }

    return hr;
}

unsafe extern "C" fn internal_vbonDataAvailable(obj: *mut core::ffi::c_void, ptr: *mut core::ffi::c_char, len: DWORD) -> HRESULT {
    let This: *mut saxreader = obj as *mut saxreader;

    return internal_parseBuffer(This, ptr, len as core::ffi::c_int, (TRUE) as BOOL);
}

unsafe extern "C" fn internal_onDataAvailable(obj: *mut core::ffi::c_void, ptr: *mut core::ffi::c_char, len: DWORD) -> HRESULT {
    let mut This: *mut saxreader = obj as *mut saxreader;
    return internal_parseBuffer(This, ptr, len as core::ffi::c_int, (FALSE) as BOOL);
}

unsafe extern "C" fn internal_parseURL(
    reader: *mut saxreader,
    url: *const WCHAR,
    vbInterface: BOOL,
) -> HRESULT {
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut bsc: *mut bsc_t = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s.\n", reader, debugstr_w(url));

    if url.is_null() && (*reader).version < MSXML4 {
        return E_INVALIDARG;
    }

    hr = create_moniker_from_url(url, core::ptr::addr_of_mut!(mon));
    if hr < 0 {
        return hr;
    }

    if vbInterface != 0 {
        hr = bind_url(
            mon,
            Some(
                internal_vbonDataAvailable
                    as unsafe extern "C" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_char,
                        DWORD,
                    ) -> HRESULT,
            ),
            reader as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(bsc),
        );
    } else {
        hr = bind_url(
            mon,
            Some(
                internal_onDataAvailable
                    as unsafe extern "C" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_char,
                        DWORD,
                    ) -> HRESULT,
            ),
            reader as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(bsc),
        );
    }
    IMoniker_Release(mon);

    if hr < 0 {
        return hr;
    }

    return detach_bsc(bsc);
}

unsafe extern "C" fn saxreader_put_handler_from_variant(This: *mut saxreader, type_0: saxhandler_type, v: *const VARIANT, vb: BOOL) -> HRESULT {
    let mut riid: *const IID = core::ptr::null::<IID>();

    if V_VT!(v) == (VT_EMPTY as u16) {
        return saxreader_put_handler(This, type_0, core::ptr::null_mut(), vb);
    }

    match type_0 as u32 {
        1 => {
            // SAXDeclHandler
            riid = if vb != 0 {
                core::ptr::addr_of!(IID_IVBSAXDeclHandler)
            } else {
                core::ptr::addr_of!(IID_ISAXDeclHandler)
            };
        }
        5 => {
            // SAXLexicalHandler
            riid = if vb != 0 {
                core::ptr::addr_of!(IID_IVBSAXLexicalHandler)
            } else {
                core::ptr::addr_of!(IID_ISAXLexicalHandler)
            };
        }
        _ => {
            ERR!("wrong handler type %d\n", type_0 as u32);
            return E_FAIL;
        }
    }

    let vt: u32 = V_VT!(v) as u32;
    if vt == (VT_DISPATCH as u32) || vt == (VT_UNKNOWN as u32) {
        let mut handler: *mut IUnknown = core::ptr::null_mut();

        if !V_UNKNOWN!(v).is_null() {
            let hr: HRESULT = IUnknown_QueryInterface(
                V_UNKNOWN!(v),
                riid,
                core::ptr::addr_of_mut!(handler) as *mut *mut core::ffi::c_void,
            );
            if hr < 0 {
                return hr;
            }
        }

        saxreader_put_handler(This, type_0, handler as *mut core::ffi::c_void, vb);
        if !handler.is_null() {
            IUnknown_Release(handler);
        }
    } else {
        ERR!("value type %d not supported\n", V_VT!(v) as u32);
        return E_INVALIDARG;
    }

    S_OK
}

unsafe extern "C" fn internal_putProperty(
    mut This: *mut saxreader,
    mut prop: *const WCHAR,
    mut value: VARIANT,
    mut vbInterface: BOOL,
) -> HRESULT {
    let mut v: *mut VARIANT;

    if (*This).isParsing != 0 {
        return E_FAIL;
    }

    v = if V_VT!(&raw mut value) == (VT_VARIANT | (VT_BYREF as u16)) {
        V_VARIANTREF!(&raw mut value)
    } else {
        &raw mut value
    };
    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyDeclHandlerW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 50]>() as size_t,
    ) == 0
    {
        return saxreader_put_handler_from_variant(This, SAXDeclHandler, v, vbInterface);
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyLexicalHandlerW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 46]>() as size_t,
    ) == 0
    {
        return saxreader_put_handler_from_variant(This, SAXLexicalHandler, v, vbInterface);
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyMaxXMLSizeW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 13]>() as size_t,
    ) == 0
    {
        if V_VT!(v) == (VT_I4 as u16) && V_I4!(v) == 0 {
            return S_OK;
        }
        return E_NOTIMPL;
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyMaxElementDepthW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 18]>() as size_t,
    ) == 0
    {
        if V_VT!(v) == (VT_I4 as u16) && V_I4!(v) == 0 {
            return S_OK;
        }
        return E_NOTIMPL;
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyCharsetW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 8]>() as size_t,
    ) == 0
    {
        return E_NOTIMPL;
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyDomNodeW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 39]>() as size_t,
    ) == 0
    {
        return E_FAIL;
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyInputSourceW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 13]>() as size_t,
    ) == 0
    {
        return E_NOTIMPL;
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertySchemaDeclHandlerW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 27]>() as size_t,
    ) == 0
    {
        return E_NOTIMPL;
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyXMLDeclEncodingW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 17]>() as size_t,
    ) == 0
    {
        return E_FAIL;
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyXMLDeclStandaloneW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 19]>() as size_t,
    ) == 0
    {
        return E_FAIL;
    }

    if memcmp(
        prop as *const core::ffi::c_void,
        &raw const PropertyXMLDeclVersionW as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 16]>() as size_t,
    ) == 0
    {
        return E_FAIL;
    }

    return E_INVALIDARG;
}

unsafe extern "C" fn internal_getProperty(This: *const saxreader, prop: *const WCHAR, value: *mut VARIANT, vb: BOOL) -> HRESULT {
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(prop));
    if value.is_null() {
        return E_POINTER;
    }
    if memcmp(
        &raw const PropertyLexicalHandlerW as *const WCHAR as *const ::core::ffi::c_void,
        prop as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[WCHAR; 46]>() as size_t,
    ) == 0
    {
        (*value).n1.n2.vt = VT_UNKNOWN as VARTYPE;
        saxreader_get_handler(
            This,
            SAXLexicalHandler,
            vb,
            &raw mut (*value).n1.n2.n3.punkVal as *mut *mut ::core::ffi::c_void,
        );
        return S_OK;
    }
    if memcmp(
        &raw const PropertyDeclHandlerW as *const WCHAR as *const ::core::ffi::c_void,
        prop as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[WCHAR; 50]>() as size_t,
    ) == 0
    {
        (*value).n1.n2.vt = VT_UNKNOWN as VARTYPE;
        saxreader_get_handler(
            This,
            SAXDeclHandler,
            vb,
            &raw mut (*value).n1.n2.n3.punkVal as *mut *mut ::core::ffi::c_void,
        );
        return S_OK;
    }
    if memcmp(
        &raw const PropertyXmlDeclVersionW as *const WCHAR as *const ::core::ffi::c_void,
        prop as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[WCHAR; 16]>() as size_t,
    ) == 0
    {
        (*value).n1.n2.vt = VT_BSTR as VARTYPE;
        (*value).n1.n2.n3.bstrVal = SysAllocString((*This).xmldecl_version as *const OLECHAR);
        return S_OK;
    }
    WINE_FIXME!("(%p)->(%s) unsupported property\n", This, debugstr_w(prop));
    return E_NOTIMPL;
}

unsafe extern "system" fn saxxmlreader_QueryInterface(iface: *mut IVBSAXXMLReader, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);

    *ppvObject = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IVBSAXXMLReader))
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISAXXMLReader)) {
        *ppvObject = core::ptr::addr_of_mut!((*This).ISAXXMLReader_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        return E_NOINTERFACE;
    }

    IVBSAXXMLReader_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn saxxmlreader_AddRef(iface: *mut IVBSAXXMLReader) -> ULONG {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
}

unsafe extern "system" fn saxxmlreader_Release(iface: *mut IVBSAXXMLReader) -> ULONG {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    let mut r#ref: LONG;

    r#ref = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if r#ref == 0 {
        let mut i: core::ffi::c_int;

        i = 0;
        while i < SAXHandler_Last as core::ffi::c_int {
            let saxiface: *mut saxanyhandler_iface = core::ptr::addr_of_mut!(
                (*((core::ptr::addr_of_mut!((*This).saxhandlers) as *mut saxhandler_iface)
                    .offset(i as isize)))
                .u
                .anyhandler
            ) as *mut saxanyhandler_iface;

            if !(*saxiface).handler.is_null() {
                IUnknown_Release((*saxiface).handler);
            }

            if !(*saxiface).vbhandler.is_null() {
                IUnknown_Release((*saxiface).vbhandler);
            }
            i += 1;
        }

        SysFreeString((*This).xmldecl_version);
        free_bstr_pool(core::ptr::addr_of_mut!((*This).pool));

        free(This as *mut core::ffi::c_void);
    }

    return r#ref as ULONG;
}

unsafe extern "system" fn saxxmlreader_GetTypeInfoCount(iface: *mut IVBSAXXMLReader, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn saxxmlreader_GetTypeInfo(
    iface: *mut IVBSAXXMLReader,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn saxxmlreader_GetIDsOfNames(
    iface: *mut IVBSAXXMLReader,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn saxxmlreader_Invoke(
    iface: *mut IVBSAXXMLReader,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        dispIdMember,
        riid,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn saxxmlreader_getFeature(
    iface: *mut IVBSAXXMLReader,
    feature_name: BSTR,
    value: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return ISAXXMLReader_getFeature(core::ptr::addr_of_mut!((*This).ISAXXMLReader_iface), feature_name, value);
}

unsafe extern "system" fn saxxmlreader_putFeature(
    iface: *mut IVBSAXXMLReader,
    feature_name: BSTR,
    value: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return ISAXXMLReader_putFeature(core::ptr::addr_of_mut!((*This).ISAXXMLReader_iface), feature_name, value);
}

unsafe extern "system" fn saxxmlreader_getProperty(
    mut iface: *mut IVBSAXXMLReader,
    mut prop: BSTR,
    mut value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return internal_getProperty(This, prop as *const WCHAR, value, (TRUE) as BOOL);
}

unsafe extern "system" fn saxxmlreader_putProperty(
    mut iface: *mut IVBSAXXMLReader,
    mut pProp: BSTR,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return internal_putProperty(This, pProp as *const WCHAR, value, (TRUE) as BOOL);
}

unsafe extern "system" fn saxxmlreader_get_entityResolver(
    iface: *mut IVBSAXXMLReader,
    resolver: *mut *mut IVBSAXEntityResolver,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_get_handler(This, SAXEntityResolver, (TRUE) as BOOL, resolver as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn saxxmlreader_put_entityResolver(
    iface: *mut IVBSAXXMLReader,
    resolver: *mut IVBSAXEntityResolver,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_put_handler(This, SAXEntityResolver as _, resolver as *mut core::ffi::c_void, (TRUE) as BOOL);
}

unsafe extern "system" fn saxxmlreader_get_contentHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut *mut IVBSAXContentHandler,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_get_handler(This, SAXContentHandler, (TRUE) as BOOL, handler as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn saxxmlreader_put_contentHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut IVBSAXContentHandler,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_put_handler(This, SAXContentHandler, handler as *mut core::ffi::c_void, (TRUE) as BOOL);
}

unsafe extern "system" fn saxxmlreader_get_dtdHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut *mut IVBSAXDTDHandler,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_get_handler(This, SAXDTDHandler, (TRUE) as BOOL, handler as *mut *mut core::ffi::c_void);
}
unsafe extern "system" fn saxxmlreader_put_dtdHandler(
    mut iface: *mut IVBSAXXMLReader,
    mut handler: *mut IVBSAXDTDHandler,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_put_handler(
        This,
        SAXDTDHandler,
        handler as *mut ::core::ffi::c_void,
        (TRUE) as BOOL,
    );
}

unsafe extern "system" fn saxxmlreader_get_errorHandler(iface: *mut IVBSAXXMLReader, handler: *mut *mut IVBSAXErrorHandler) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_get_handler(This, SAXErrorHandler, (TRUE) as BOOL, handler as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn saxxmlreader_put_errorHandler(
    iface: *mut IVBSAXXMLReader,
    handler: *mut IVBSAXErrorHandler,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return saxreader_put_handler(This, SAXErrorHandler as _, handler as *mut core::ffi::c_void, (TRUE) as BOOL);
}

unsafe extern "system" fn saxxmlreader_get_baseURL(
    iface: *mut IVBSAXXMLReader,
    pBaseUrl: *mut BSTR,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn saxxmlreader_put_baseURL(
    iface: *mut IVBSAXXMLReader,
    pBaseUrl: BSTR,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return ISAXXMLReader_putBaseURL(
        core::ptr::addr_of_mut!((*This).ISAXXMLReader_iface),
        pBaseUrl as *const WCHAR,
    );
}

unsafe extern "system" fn saxxmlreader_get_secureBaseURL(
    iface: *mut IVBSAXXMLReader,
    pSecureBaseUrl: *mut BSTR,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    WINE_FIXME!("(%p)->(%p) stub\n", This, pSecureBaseUrl);
    return E_NOTIMPL;
}

unsafe extern "system" fn saxxmlreader_put_secureBaseURL(
    iface: *mut IVBSAXXMLReader,
    secureBaseUrl: BSTR,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return ISAXXMLReader_putSecureBaseURL(core::ptr::addr_of_mut!((*This).ISAXXMLReader_iface), secureBaseUrl);
}

unsafe extern "system" fn saxxmlreader_parse(
    iface: *mut IVBSAXXMLReader,
    varInput: VARIANT,
) -> HRESULT {
    let This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return internal_parse(This, varInput, (TRUE) as BOOL);
}

unsafe extern "system" fn saxxmlreader_parseURL(
    mut iface: *mut IVBSAXXMLReader,
    mut url: BSTR,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_IVBSAXXMLReader(iface);
    return internal_parseURL(This, url as *const WCHAR, (TRUE) as BOOL);
}

unsafe extern "system" fn isaxxmlreader_QueryInterface(iface: *mut ISAXXMLReader, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return IVBSAXXMLReader_QueryInterface(core::ptr::addr_of_mut!((*This).IVBSAXXMLReader_iface), riid, ppvObject);
}

unsafe extern "system" fn isaxxmlreader_AddRef(iface: *mut ISAXXMLReader) -> ULONG {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return IVBSAXXMLReader_AddRef(core::ptr::addr_of_mut!((*This).IVBSAXXMLReader_iface));
}

unsafe extern "system" fn isaxxmlreader_Release(iface: *mut ISAXXMLReader) -> ULONG {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return IVBSAXXMLReader_Release(core::ptr::addr_of_mut!((*This).IVBSAXXMLReader_iface));
}

unsafe extern "system" fn isaxxmlreader_getFeature(
    iface: *mut ISAXXMLReader,
    feature_name: *const WCHAR,
    value: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    let mut feature: saxreader_feature;

    DPRINT1!("(%p)->(%s %p)\n", This, debugstr_w(feature_name), value);

    feature = get_saxreader_feature(feature_name);

    if (*This).version < MSXML4 && (feature == ExhaustiveErrors || feature == SchemaValidation) {
        return E_INVALIDARG;
    }

    if feature == Namespaces ||
            feature == NamespacePrefixes ||
            feature == ExhaustiveErrors ||
            feature == SchemaValidation {
        return get_feature_value(This, feature, value);
    }

    FIXME!("(%p)->(%s %p) stub\n", This, debugstr_w(feature_name), value);
    return E_NOTIMPL;
}

unsafe extern "system" fn isaxxmlreader_putFeature(
    iface: *mut ISAXXMLReader,
    feature_name: *const WCHAR,
    value: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    let mut feature: saxreader_feature = FeatureUnknown;

    TRACE!(
        "(%p)->(%s %x)\n",
        This,
        debugstr_w(feature_name),
        value as i32
    );

    feature = get_saxreader_feature(feature_name);

    /* accepted cases */
    if (feature as u32 == ExhaustiveErrors as u32 && value == VARIANT_FALSE)
        || (feature as u32 == SchemaValidation as u32 && value == VARIANT_FALSE)
        || feature as u32 == Namespaces as u32
        || feature as u32 == NamespacePrefixes as u32
    {
        return set_feature_value(This, feature, value);
    }

    if feature as u32 == LexicalHandlerParEntities as u32
        || feature as u32 == ProhibitDTD as u32
        || feature as u32 == ExternalGeneralEntities as u32
        || feature as u32 == ExternalParameterEntities as u32
    {
        FIXME!(
            "(%p)->(%s %x) stub\n",
            This,
            debugstr_w(feature_name),
            value as i32
        );
        return set_feature_value(This, feature, value);
    }

    FIXME!(
        "(%p)->(%s %x) stub\n",
        This,
        debugstr_w(feature_name),
        value as i32
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn isaxxmlreader_getProperty(
    iface: *mut ISAXXMLReader,
    prop: *const WCHAR,
    value: *mut VARIANT,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return internal_getProperty(This, prop, value, (FALSE) as BOOL);
}

unsafe extern "system" fn isaxxmlreader_putProperty(
    iface: *mut ISAXXMLReader,
    pProp: *const WCHAR,
    value: VARIANT,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return internal_putProperty(This, pProp, value, (FALSE) as BOOL);
}

unsafe extern "system" fn isaxxmlreader_getEntityResolver(
    iface: *mut ISAXXMLReader,
    resolver: *mut *mut ISAXEntityResolver,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_get_handler(This, SAXEntityResolver, (FALSE) as BOOL, resolver as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn isaxxmlreader_putEntityResolver(
    mut iface: *mut ISAXXMLReader,
    mut resolver: *mut ISAXEntityResolver,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_put_handler(This, SAXEntityResolver, resolver as *mut ::core::ffi::c_void, (FALSE) as BOOL);
}

unsafe extern "system" fn isaxxmlreader_getContentHandler(
    iface: *mut ISAXXMLReader,
    handler: *mut *mut ISAXContentHandler,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_get_handler(
        This,
        SAXContentHandler,
        (FALSE) as BOOL,
        handler as *mut *mut ::core::ffi::c_void,
    );
}

unsafe extern "system" fn isaxxmlreader_putContentHandler(
    iface: *mut ISAXXMLReader,
    handler: *mut ISAXContentHandler,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_put_handler(
        This,
        SAXContentHandler,
        handler as *mut core::ffi::c_void,
        (FALSE) as BOOL,
    );
}

unsafe extern "system" fn isaxxmlreader_getDTDHandler(
    iface: *mut ISAXXMLReader,
    handler: *mut *mut ISAXDTDHandler,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_get_handler(
        This,
        SAXDTDHandler,
        (FALSE) as BOOL,
        handler as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn isaxxmlreader_putDTDHandler(
    iface: *mut ISAXXMLReader,
    handler: *mut ISAXDTDHandler,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_put_handler(This, SAXDTDHandler, handler as *mut core::ffi::c_void, (FALSE) as BOOL);
}
unsafe extern "system" fn isaxxmlreader_getErrorHandler(
    mut iface: *mut ISAXXMLReader,
    mut handler: *mut *mut ISAXErrorHandler,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_get_handler(This, SAXErrorHandler, (FALSE) as BOOL, handler as *mut *mut ::core::ffi::c_void);
}

unsafe extern "system" fn isaxxmlreader_putErrorHandler(iface: *mut ISAXXMLReader, handler: *mut ISAXErrorHandler) -> HRESULT {
    let mut This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return saxreader_put_handler(This, SAXErrorHandler, handler as *mut ::core::ffi::c_void, (FALSE) as BOOL);
}

unsafe extern "system" fn isaxxmlreader_getBaseURL(
    iface: *mut ISAXXMLReader,
    base_url: *mut *const WCHAR,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn isaxxmlreader_putBaseURL(
    mut iface: *mut ISAXXMLReader,
    mut pBaseUrl: *const WCHAR,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    WINE_FIXME!("(%p)->(%s) stub\n", This, debugstr_w(pBaseUrl));
    return E_NOTIMPL;
}

unsafe extern "system" fn isaxxmlreader_getSecureBaseURL(
    iface: *mut ISAXXMLReader,
    pSecureBaseUrl: *mut *const WCHAR,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    FIXME!("(%p)->(%p) stub\n", This, pSecureBaseUrl);
    return E_NOTIMPL;
}
unsafe extern "system" fn isaxxmlreader_putSecureBaseURL(
    mut iface: *mut ISAXXMLReader,
    mut secureBaseUrl: *const WCHAR,
) -> HRESULT {
    let mut This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    FIXME!("(%p)->(%s) stub\n", This, debugstr_w(secureBaseUrl));
    return E_NOTIMPL;
}

unsafe extern "system" fn isaxxmlreader_parse(
    iface: *mut ISAXXMLReader,
    varInput: VARIANT,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return internal_parse(This, varInput, (FALSE) as BOOL);
}

unsafe extern "system" fn isaxxmlreader_parseURL(
    iface: *mut ISAXXMLReader,
    url: *const WCHAR,
) -> HRESULT {
    let This: *mut saxreader = impl_from_ISAXXMLReader(iface);
    return internal_parseURL(This, url, (FALSE) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn SAXXMLReader_create(mut version: MSXML_VERSION, mut ppObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut reader: *mut saxreader = ::core::ptr::null_mut::<saxreader>();
    WINE_TRACE!("(%p)\n", ppObj);
    reader = malloc(::core::mem::size_of::<saxreader>() as size_t) as *mut saxreader;
    if reader.is_null() {
        return E_OUTOFMEMORY;
    }
    (*reader).IVBSAXXMLReader_iface.lpVtbl =
        &raw const VBSAXXMLReaderVtbl as *const IVBSAXXMLReaderVtbl;
    (*reader).ISAXXMLReader_iface.lpVtbl = &raw const SAXXMLReaderVtbl as *const ISAXXMLReaderVtbl;
    (*reader).ref_ = 1;
    memset(
        &raw mut (*reader).saxhandlers as *mut saxhandler_iface as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<[saxhandler_iface; 6]>() as size_t,
    );
    (*reader).isParsing = (FALSE as i32);
    (*reader).xmldecl_version = ::core::ptr::null_mut::<OLECHAR>();
    (*reader).pool.pool = ::core::ptr::null_mut::<BSTR>();
    (*reader).pool.index = 0;
    (*reader).pool.len = 0;
    (*reader).features = (Namespaces as ::core::ffi::c_int
        | NamespacePrefixes as ::core::ffi::c_int) as saxreader_feature;
    (*reader).version = version;
    init_dispex(
        &raw mut (*reader).dispex,
        &raw mut (*reader).IVBSAXXMLReader_iface as *mut IUnknown,
        &raw mut saxreader_dispex,
    );
    memset(
        &raw mut (*reader).sax as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<xmlSAXHandler>() as size_t,
    );
    (*reader).sax.initialized = XML_SAX2_MAGIC;
    (*reader).sax.startDocument =
        Some(libxmlStartDocument as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ())
            as startDocumentSAXFunc;
    (*reader).sax.endDocument =
        Some(libxmlEndDocument as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ())
            as endDocumentSAXFunc;
    (*reader).sax.startElementNs = Some(
        libxmlStartElementNS
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
                ::core::ffi::c_int,
                *mut *const xmlChar,
                ::core::ffi::c_int,
                ::core::ffi::c_int,
                *mut *const xmlChar,
            ) -> (),
    ) as startElementNsSAX2Func;
    (*reader).sax.endElementNs = Some(
        libxmlEndElementNS
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
                *const xmlChar,
            ) -> (),
    ) as endElementNsSAX2Func;
    (*reader).sax.characters = Some(
        libxmlCharacters
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const xmlChar,
                ::core::ffi::c_int,
            ) -> (),
    ) as charactersSAXFunc;
    (*reader).sax.setDocumentLocator = Some(
        libxmlSetDocumentLocator
            as unsafe extern "C" fn(*mut ::core::ffi::c_void, xmlSAXLocatorPtr) -> (),
    ) as setDocumentLocatorSAXFunc;
    (*reader).sax.comment =
        Some(libxmlComment as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> ())
            as commentSAXFunc;
    (*reader).sax.error = Some(
        libxmlFatalError
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                ...
            ) -> (),
    ) as errorSAXFunc;
    (*reader).sax.fatalError = Some(
        libxmlFatalError
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const ::core::ffi::c_char,
                ...
            ) -> (),
    ) as fatalErrorSAXFunc;
    (*reader).sax.cdataBlock = Some(
        libxml_cdatablock
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const xmlChar,
                ::core::ffi::c_int,
            ) -> (),
    ) as cdataBlockSAXFunc;
    (*reader).sax.resolveEntity = Some(
        libxmlresolveentity
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *const xmlChar,
                *const xmlChar,
            ) -> xmlParserInputPtr,
    ) as resolveEntitySAXFunc;
    *ppObj = &raw mut (*reader).IVBSAXXMLReader_iface as LPVOID;
    WINE_TRACE!("returning iface %p\n", *ppObj);
    return S_OK;
}

// COM vtable tables — generated from saxreader.c by vtbl_gen.py
/// saxreader.c:1054 `static const IVBSAXAttributesVtbl ivbsaxattributes_vtbl`  (slot order: rust:types_amd64.rs)
pub static ivbsaxattributes_vtbl: IVBSAXAttributesVtbl = IVBSAXAttributesVtbl {
    QueryInterface: Some(ivbsaxattributes_QueryInterface),
    AddRef: Some(ivbsaxattributes_AddRef),
    Release: Some(ivbsaxattributes_Release),
    GetTypeInfoCount: Some(ivbsaxattributes_GetTypeInfoCount),
    GetTypeInfo: Some(ivbsaxattributes_GetTypeInfo),
    GetIDsOfNames: Some(ivbsaxattributes_GetIDsOfNames),
    Invoke: Some(ivbsaxattributes_Invoke),
    get_length: Some(ivbsaxattributes_get_length),
    getURI: Some(ivbsaxattributes_getURI),
    getLocalName: Some(ivbsaxattributes_getLocalName),
    getQName: Some(ivbsaxattributes_getQName),
    getIndexFromName: Some(ivbsaxattributes_getIndexFromName),
    getIndexFromQName: Some(ivbsaxattributes_getIndexFromQName),
    getType: Some(ivbsaxattributes_getType),
    getTypeFromName: Some(ivbsaxattributes_getTypeFromName),
    getTypeFromQName: Some(ivbsaxattributes_getTypeFromQName),
    getValue: Some(ivbsaxattributes_getValue),
    getValueFromName: Some(ivbsaxattributes_getValueFromName),
    getValueFromQName: Some(ivbsaxattributes_getValueFromQName),
};

/// saxreader.c:1366 `static const ISAXAttributesVtbl isaxattributes_vtbl`  (slot order: rust:types_amd64.rs)
pub static isaxattributes_vtbl: ISAXAttributesVtbl = ISAXAttributesVtbl {
    QueryInterface: Some(isaxattributes_QueryInterface),
    AddRef: Some(isaxattributes_AddRef),
    Release: Some(isaxattributes_Release),
    getLength: Some(isaxattributes_getLength),
    getURI: Some(isaxattributes_getURI),
    getLocalName: Some(isaxattributes_getLocalName),
    getQName: Some(isaxattributes_getQName),
    getName: Some(isaxattributes_getName),
    getIndexFromName: Some(isaxattributes_getIndexFromName),
    getIndexFromQName: Some(isaxattributes_getIndexFromQName),
    getType: Some(isaxattributes_getType),
    getTypeFromName: Some(isaxattributes_getTypeFromName),
    getTypeFromQName: Some(isaxattributes_getTypeFromQName),
    getValue: Some(isaxattributes_getValue),
    getValueFromName: Some(isaxattributes_getValueFromName),
    getValueFromQName: Some(isaxattributes_getValueFromQName),
};

/// saxreader.c:2264 `static const IVBSAXLocatorVtbl VBSAXLocatorVtbl`  (slot order: rust:types_amd64.rs)
pub static VBSAXLocatorVtbl: IVBSAXLocatorVtbl = IVBSAXLocatorVtbl {
    QueryInterface: Some(ivbsaxlocator_QueryInterface),
    AddRef: Some(ivbsaxlocator_AddRef),
    Release: Some(ivbsaxlocator_Release),
    GetTypeInfoCount: Some(ivbsaxlocator_GetTypeInfoCount),
    GetTypeInfo: Some(ivbsaxlocator_GetTypeInfo),
    GetIDsOfNames: Some(ivbsaxlocator_GetIDsOfNames),
    Invoke: Some(ivbsaxlocator_Invoke),
    get_columnNumber: Some(ivbsaxlocator_get_columnNumber),
    get_lineNumber: Some(ivbsaxlocator_get_lineNumber),
    get_publicId: Some(ivbsaxlocator_get_publicId),
    get_systemId: Some(ivbsaxlocator_get_systemId),
};

/// saxreader.c:2421 `static const ISAXLocatorVtbl SAXLocatorVtbl`  (slot order: rust:types_amd64.rs)
pub static SAXLocatorVtbl: ISAXLocatorVtbl = ISAXLocatorVtbl {
    QueryInterface: Some(isaxlocator_QueryInterface),
    AddRef: Some(isaxlocator_AddRef),
    Release: Some(isaxlocator_Release),
    getColumnNumber: Some(isaxlocator_getColumnNumber),
    getLineNumber: Some(isaxlocator_getLineNumber),
    getPublicId: Some(isaxlocator_getPublicId),
    getSystemId: Some(isaxlocator_getSystemId),
};

/// saxreader.c:3147 `static const IVBSAXXMLReaderVtbl VBSAXXMLReaderVtbl`  (slot order: rust:types_amd64.rs)
pub static VBSAXXMLReaderVtbl: IVBSAXXMLReaderVtbl = IVBSAXXMLReaderVtbl {
    QueryInterface: Some(saxxmlreader_QueryInterface),
    AddRef: Some(saxxmlreader_AddRef),
    Release: Some(saxxmlreader_Release),
    GetTypeInfoCount: Some(saxxmlreader_GetTypeInfoCount),
    GetTypeInfo: Some(saxxmlreader_GetTypeInfo),
    GetIDsOfNames: Some(saxxmlreader_GetIDsOfNames),
    Invoke: Some(saxxmlreader_Invoke),
    getFeature: Some(saxxmlreader_getFeature),
    putFeature: Some(saxxmlreader_putFeature),
    getProperty: Some(saxxmlreader_getProperty),
    putProperty: Some(saxxmlreader_putProperty),
    get_entityResolver: Some(saxxmlreader_get_entityResolver),
    putref_entityResolver: Some(saxxmlreader_put_entityResolver),
    get_contentHandler: Some(saxxmlreader_get_contentHandler),
    putref_contentHandler: Some(saxxmlreader_put_contentHandler),
    get_dtdHandler: Some(saxxmlreader_get_dtdHandler),
    putref_dtdHandler: Some(saxxmlreader_put_dtdHandler),
    get_errorHandler: Some(saxxmlreader_get_errorHandler),
    putref_errorHandler: Some(saxxmlreader_put_errorHandler),
    get_baseURL: Some(saxxmlreader_get_baseURL),
    put_baseURL: Some(saxxmlreader_put_baseURL),
    get_secureBaseURL: Some(saxxmlreader_get_secureBaseURL),
    put_secureBaseURL: Some(saxxmlreader_put_secureBaseURL),
    parse: Some(saxxmlreader_parse),
    parseURL: Some(saxxmlreader_parseURL),
};

/// saxreader.c:3391 `static const ISAXXMLReaderVtbl SAXXMLReaderVtbl`  (slot order: rust:types_amd64.rs)
pub static SAXXMLReaderVtbl: ISAXXMLReaderVtbl = ISAXXMLReaderVtbl {
    QueryInterface: Some(isaxxmlreader_QueryInterface),
    AddRef: Some(isaxxmlreader_AddRef),
    Release: Some(isaxxmlreader_Release),
    getFeature: Some(isaxxmlreader_getFeature),
    putFeature: Some(isaxxmlreader_putFeature),
    getProperty: Some(isaxxmlreader_getProperty),
    putProperty: Some(isaxxmlreader_putProperty),
    getEntityResolver: Some(isaxxmlreader_getEntityResolver),
    putEntityResolver: Some(isaxxmlreader_putEntityResolver),
    getContentHandler: Some(isaxxmlreader_getContentHandler),
    putContentHandler: Some(isaxxmlreader_putContentHandler),
    getDTDHandler: Some(isaxxmlreader_getDTDHandler),
    putDTDHandler: Some(isaxxmlreader_putDTDHandler),
    getErrorHandler: Some(isaxxmlreader_getErrorHandler),
    putErrorHandler: Some(isaxxmlreader_putErrorHandler),
    getBaseURL: Some(isaxxmlreader_getBaseURL),
    putBaseURL: Some(isaxxmlreader_putBaseURL),
    getSecureBaseURL: Some(isaxxmlreader_getSecureBaseURL),
    putSecureBaseURL: Some(isaxxmlreader_putSecureBaseURL),
    parse: Some(isaxxmlreader_parse),
    parseURL: Some(isaxxmlreader_parseURL),
};
