use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use crate::mshtml::dispex::remove_attribute;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut attrBackground: [WCHAR; 11] = [
    'b' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBackgroundAttachment: [WCHAR; 22] = [
    'b' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBackgroundColor: [WCHAR; 17] = [
    'b' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBackgroundImage: [WCHAR; 17] = [
    'b' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBackgroundPosition: [WCHAR; 20] = [
    'b' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBackgroundPositionX: [WCHAR; 22] = [
    'b' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBackgroundPositionY: [WCHAR; 22] = [
    'b' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBackgroundRepeat: [WCHAR; 18] = [
    'b' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorder: [WCHAR; 7] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderBottom: [WCHAR; 14] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderBottomColor: [WCHAR; 20] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderBottomStyle: [WCHAR; 20] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderBottomWidth: [WCHAR; 20] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderColor: [WCHAR; 13] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderLeft: [WCHAR; 12] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderLeftColor: [WCHAR; 18] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderLeftStyle: [WCHAR; 18] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderLeftWidth: [WCHAR; 18] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderRight: [WCHAR; 13] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderRightColor: [WCHAR; 19] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderRightStyle: [WCHAR; 19] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderRightWidth: [WCHAR; 19] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderTop: [WCHAR; 11] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderTopColor: [WCHAR; 17] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderStyle: [WCHAR; 13] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderTopStyle: [WCHAR; 17] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderTopWidth: [WCHAR; 17] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBorderWidth: [WCHAR; 13] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBottom: [WCHAR; 7] = [
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrBoxSizing: [WCHAR; 16] = [
    '-' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrClear: [WCHAR; 6] = [
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrClip: [WCHAR; 5] = [
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrColor: [WCHAR; 6] = [
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrCursor: [WCHAR; 7] = [
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrDirection: [WCHAR; 10] = [
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrDisplay: [WCHAR; 8] = [
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrFilter: [WCHAR; 8] = [
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrFloat: [WCHAR; 6] = [
    'f' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrFontFamily: [WCHAR; 12] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrFontSize: [WCHAR; 10] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrFontStyle: [WCHAR; 11] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrFontVariant: [WCHAR; 13] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrFontWeight: [WCHAR; 12] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrHeight: [WCHAR; 7] = [
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrLeft: [WCHAR; 5] = [
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrLetterSpacing: [WCHAR; 15] = [
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrLineHeight: [WCHAR; 12] = [
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrListStyle: [WCHAR; 11] = [
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrListStyleType: [WCHAR; 16] = [
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrListStylePosition: [WCHAR; 20] = [
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrMargin: [WCHAR; 7] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrMarginBottom: [WCHAR; 14] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrMarginLeft: [WCHAR; 12] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrMarginRight: [WCHAR; 13] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrMarginTop: [WCHAR; 11] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrMaxHeight: [WCHAR; 11] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrMaxWidth: [WCHAR; 10] = [
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrMinHeight: [WCHAR; 11] = [
    'm' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrMinWidth: [WCHAR; 10] = [
    'm' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrOutline: [WCHAR; 8] = [
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrOverflow: [WCHAR; 9] = [
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrOverflowX: [WCHAR; 11] = [
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrOverflowY: [WCHAR; 11] = [
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrPadding: [WCHAR; 8] = [
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrPaddingBottom: [WCHAR; 15] = [
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrPaddingLeft: [WCHAR; 13] = [
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrPaddingRight: [WCHAR; 14] = [
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrPaddingTop: [WCHAR; 12] = [
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrPageBreakAfter: [WCHAR; 17] = [
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrPageBreakBefore: [WCHAR; 18] = [
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrPosition: [WCHAR; 9] = [
    'p' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrRight: [WCHAR; 6] = [
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrTableLayout: [WCHAR; 13] = [
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrTextAlign: [WCHAR; 11] = [
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrTextDecoration: [WCHAR; 16] = [
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrTextIndent: [WCHAR; 12] = [
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrTextTransform: [WCHAR; 15] = [
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrTop: [WCHAR; 4] = [
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrVerticalAlign: [WCHAR; 15] = [
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrVisibility: [WCHAR; 11] = [
    'v' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrWhiteSpace: [WCHAR; 12] = [
    'w' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrWidth: [WCHAR; 6] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrWordSpacing: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrWordWrap: [WCHAR; 10] = [
    'w' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attrZIndex: [WCHAR; 8] = [
    'z' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut pxW: [WCHAR; 3] = [
    'p' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut style_tbl: [style_tbl_entry_t; 85] = [
        style_tbl_entry_t {
            name: &raw const attrBackground as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BACKGROUND as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBackgroundAttachment as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BACKGROUNDATTACHMENT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBackgroundColor as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BACKGROUNDCOLOR,
        },
        style_tbl_entry_t {
            name: &raw const attrBackgroundImage as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BACKGROUNDIMAGE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBackgroundPosition as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BACKGROUNDPOSITION as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBackgroundPositionX as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BACKGROUNDPOSITIONX as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBackgroundPositionY as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BACKGROUNDPOSITIONY as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBackgroundRepeat as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BACKGROUNDREPEAT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorder as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDER as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderBottom as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERBOTTOM as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderBottomColor as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERBOTTOMCOLOR as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderBottomStyle as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERBOTTOMSTYLE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderBottomWidth as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERBOTTOMWIDTH as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderColor as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERCOLOR as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderLeft as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERLEFT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderLeftColor as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERLEFTCOLOR as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderLeftStyle as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERLEFTSTYLE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderLeftWidth as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERLEFTWIDTH as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderRight as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERRIGHT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderRightColor as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERRIGHTCOLOR as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderRightStyle as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERRIGHTSTYLE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderRightWidth as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERRIGHTWIDTH as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderStyle as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERSTYLE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderTop as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERTOP as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderTopColor as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERTOPCOLOR as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderTopStyle as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERTOPSTYLE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderTopWidth as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERTOPWIDTH as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBorderWidth as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_BORDERWIDTH as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBottom as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE2_BOTTOM as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrBoxSizing as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE6_BOXSIZING as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrClear as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_CLEAR as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrClip as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_CLIP as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrColor as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_COLOR as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrCursor as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_CURSOR as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrDirection as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE2_DIRECTION as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrDisplay as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_DISPLAY as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrFilter as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_FILTER as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrFloat as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_STYLEFLOAT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrFontFamily as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_FONTFAMILY as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrFontSize as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_FONTSIZE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrFontStyle as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_FONTSTYLE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrFontVariant as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_FONTVARIANT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrFontWeight as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_FONTWEIGHT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrHeight as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_HEIGHT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrLeft as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_LEFT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrLetterSpacing as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_LETTERSPACING as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrLineHeight as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_LINEHEIGHT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrListStyle as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_LISTSTYLE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrListStylePosition as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_LISTSTYLEPOSITION as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrListStyleType as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_LISTSTYLETYPE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrMargin as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_MARGIN as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrMarginBottom as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_MARGINBOTTOM as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrMarginLeft as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_MARGINLEFT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrMarginRight as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_MARGINRIGHT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrMarginTop as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_MARGINTOP as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrMaxHeight as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE5_MAXHEIGHT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrMaxWidth as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE5_MAXWIDTH as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrMinHeight as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE4_MINHEIGHT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrMinWidth as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE5_MINWIDTH as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrOutline as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE6_OUTLINE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrOverflow as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_OVERFLOW as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrOverflowX as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE2_OVERFLOWX as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrOverflowY as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE2_OVERFLOWY as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrPadding as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_PADDING as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrPaddingBottom as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_PADDINGBOTTOM as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrPaddingLeft as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_PADDINGLEFT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrPaddingRight as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_PADDINGRIGHT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrPaddingTop as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_PADDINGTOP as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrPageBreakAfter as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_PAGEBREAKAFTER as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrPageBreakBefore as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_PAGEBREAKBEFORE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrPosition as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE2_POSITION as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrRight as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE2_RIGHT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrTableLayout as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE2_TABLELAYOUT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrTextAlign as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_TEXTALIGN as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrTextDecoration as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_TEXTDECORATION as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrTextIndent as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_TEXTINDENT as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrTextTransform as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_TEXTTRANSFORM as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrTop as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_TOP as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrVerticalAlign as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_VERTICALALIGN as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrVisibility as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_VISIBILITY as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrWhiteSpace as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_WHITESPACE as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrWidth as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_WIDTH as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrWordSpacing as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_WORDSPACING as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrWordWrap as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE3_WORDWRAP as DISPID,
        },
        style_tbl_entry_t {
            name: &raw const attrZIndex as *const WCHAR,
            dispid: DISPID_IHTMLSTYLE_ZINDEX as DISPID,
        },
    ];

static mut valLineThrough: [WCHAR; 13] = [
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut valUnderline: [WCHAR; 10] = [
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut szNormal: [WCHAR; 7] = [
    'n' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut styleNone: [WCHAR; 5] = [
    'n' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut valOverline: [WCHAR; 9] = [
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut valBlink: [WCHAR; 6] = [
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut px_formatW: [WCHAR; 5] = [
    '%' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut emptyW: [WCHAR; 1] = [0 as ::core::ffi::c_int as WCHAR];

static mut HTMLStyle_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: None,
        get_dispid: Some(
            HTMLStyle_get_dispid
                as unsafe extern "C" fn(*mut DispatchEx, BSTR, DWORD, *mut DISPID) -> HRESULT,
        ),
        invoke: None,
        populate_props: None,
        get_event_target_ptr: None,
        bind_event: None,
    }
};

static mut HTMLStyle_iface_tids: [tid_t; 7] = [
    IHTMLStyle6_tid,
    IHTMLStyle5_tid,
    IHTMLStyle4_tid,
    IHTMLStyle3_tid,
    IHTMLStyle2_tid,
    IHTMLStyle_tid,
    NULL_tid,
];

static mut HTMLStyle_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLStyle_dispex_vtbl,
        disp_tid: DispHTMLStyle_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLStyle_iface_tids as *const tid_t,
    }
};

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct style_tbl_entry_t {
    pub name: *const WCHAR,
    pub dispid: DISPID,
}

// C_ASSERT(sizeof(style_tbl)/sizeof(*style_tbl) == STYLEID_MAX_VALUE);
// Not emitted here: style_tbl is provided by c2rust's file-scope data.

#[allow(non_snake_case)]

static HTMLStyle_put_top_dummy_unused: () = ();

static HRESULT_PLACEHOLDER_NONE: () = ();

unsafe extern "C" fn lookup_style_tbl(name: *const WCHAR) -> *const style_tbl_entry_t {
    let mut c: i32 = 0;
    let mut i: i32 = 0;
    let mut min: i32 = 0;
    let mut max: i32 = (core::mem::size_of::<[style_tbl_entry_t; 85]>() / core::mem::size_of::<style_tbl_entry_t>()) as i32 - 1;

    while min <= max {
        i = (min + max) / 2;

        c = strcmpW(style_tbl[i as usize].name, name);
        if c == 0 {
            return (core::ptr::addr_of!(style_tbl) as *const style_tbl_entry_t).offset(i as isize);
        }

        if c > 0 {
            max = i - 1;
        } else {
            min = i + 1;
        }
    }

    core::ptr::null()
}

unsafe extern "C" fn fix_px_value(val: LPCWSTR) -> LPWSTR {
    let mut ptr: LPCWSTR = val;
    while *ptr != 0 {
        while *ptr != 0 && isspaceW(*ptr) != 0 {
            ptr = ptr.add(1);
        }
        if *ptr == 0 {
            break;
        }

        while *ptr != 0 && isdigitW(*ptr) != 0 {
            ptr = ptr.add(1);
        }

        if *ptr == 0 || isspaceW(*ptr) != 0 {
            let mut ret: LPWSTR = core::ptr::null_mut();
            let mut p: LPWSTR = core::ptr::null_mut();
            let len: i32 = strlenW(val) as i32 + 1;

            ret = heap_alloc(
                ((len + 2) as usize) * core::mem::size_of::<WCHAR>(),
            ) as LPWSTR;
            memcpy(
                ret as *mut core::ffi::c_void,
                val as *const core::ffi::c_void,
                (ptr.offset_from(val) as usize) * core::mem::size_of::<WCHAR>(),
            );
            p = ret.offset(ptr.offset_from(val) as isize);
            let fresh18 = p;
            p = p.add(1);
            *fresh18 = 'p' as WCHAR;
            let fresh19 = p;
            p = p.add(1);
            *fresh19 = 'x' as WCHAR;
            strcpyW(p, ptr);

            TRACE!(
                "fixed %s -> %s\n",
                debugstr_w(val as *const WCHAR),
                debugstr_w(ret as *const WCHAR)
            );
            return ret;
        }

        while *ptr != 0 && isspaceW(*ptr) == 0 {
            ptr = ptr.add(1);
        }
    }

    core::ptr::null_mut()
}

unsafe extern "C" fn fix_url_value(val: LPCWSTR) -> LPWSTR {
    let mut ret: *mut WCHAR;
    let mut ptr: *mut WCHAR;

    static urlW: [u16; 4] = [0x0075u16, 0x0072, 0x006C, 0x0028];

    if strncmpW(val, urlW.as_ptr(), core::mem::size_of::<[u16; 4]>() / core::mem::size_of::<WCHAR>()) != 0 || strchrW(val, '\\' as WCHAR).is_null() {
        return core::ptr::null_mut();
    }

    ret = heap_strdupW(val) as *mut WCHAR;

    ptr = ret;
    while *ptr != 0 {
        if *ptr == '\\' as WCHAR {
            *ptr = '/' as WCHAR;
        }
        ptr = ptr.offset(1);
    }

    return ret as LPWSTR;
}
#[no_mangle]
pub unsafe extern "C" fn set_nsstyle_attr(
    mut nsstyle: *mut nsIDOMCSSStyleDeclaration,
    mut sid: styleid_t,
    mut value: *const WCHAR,
    mut flags: DWORD,
) -> HRESULT {
    let mut str_name: nsAString = core::mem::zeroed();
    let mut str_value: nsAString = core::mem::zeroed();
    let mut str_empty: nsAString = core::mem::zeroed();
    let mut val: LPWSTR = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if !value.is_null() {
        if flags & ATTR_FIX_PX != 0 {
            val = fix_px_value(value as LPCWSTR);
        } else if flags & ATTR_FIX_URL != 0 {
            val = fix_url_value(value as LPCWSTR);
        }
    }

    nsAString_InitDepend(
        core::ptr::addr_of_mut!(str_name),
        style_tbl[sid as usize].name as *const PRUnichar,
    );
    nsAString_InitDepend(
        core::ptr::addr_of_mut!(str_value),
        if !val.is_null() {
            val as *const PRUnichar
        } else {
            value as *const PRUnichar
        },
    );
    nsAString_InitDepend(
        core::ptr::addr_of_mut!(str_empty),
        core::ptr::addr_of!(emptyW) as *const PRUnichar,
    );

    nsres = nsIDOMCSSStyleDeclaration_SetProperty(
        nsstyle,
        core::ptr::addr_of_mut!(str_name),
        core::ptr::addr_of_mut!(str_value),
        core::ptr::addr_of_mut!(str_empty),
    );
    if NS_FAILED(nsres) {
        ERR!("SetProperty failed: %08x\n", nsres);
    }

    nsAString_Finish(core::ptr::addr_of_mut!(str_name));
    nsAString_Finish(core::ptr::addr_of_mut!(str_value));
    nsAString_Finish(core::ptr::addr_of_mut!(str_empty));
    heap_free(val as *mut core::ffi::c_void);

    return S_OK;
}

unsafe extern "C" fn var_to_styleval(
    v: *const VARIANT,
    buf: *mut WCHAR,
    flags: DWORD,
    ret: *mut *const WCHAR,
) -> HRESULT {
    match V_VT(v) as i32 {
        VT_NULL => {
            *ret = core::ptr::addr_of!(emptyW) as *const WCHAR;
            return S_OK;
        }
        VT_BSTR => {
            *ret = V_BSTR(v) as *const WCHAR;
            return S_OK;
        }
        vt if vt == (VT_BSTR | VT_BYREF) => {
            *ret = *V_BSTRREF(v) as *const WCHAR;
            return S_OK;
        }
        VT_I4 => {
            static mut formatW: [WCHAR; 3] = [0x0025u16, 0x0064, 0x0000];
            static mut hex_formatW: [WCHAR; 6] = [0x0023u16, 0x0025, 0x0030, 0x0036, 0x0078, 0x0000];

            if flags & ATTR_HEX_INT != 0 {
                wsprintfW(
                    buf,
                    core::ptr::addr_of!(hex_formatW) as *const WCHAR,
                    V_I4(v),
                );
            } else if flags & ATTR_FIX_PX != 0 {
                wsprintfW(
                    buf,
                    core::ptr::addr_of!(px_formatW) as *const WCHAR,
                    V_I4(v),
                );
            } else {
                wsprintfW(
                    buf,
                    core::ptr::addr_of!(formatW) as *const WCHAR,
                    V_I4(v),
                );
            }

            *ret = buf as *const WCHAR;
            return S_OK;
        }
        _ => {
            FIXME!("not implemented for %s\n", debugstr_variant(v));
            return E_NOTIMPL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn set_nsstyle_attr_var(nsstyle: *mut nsIDOMCSSStyleDeclaration, sid: styleid_t, value: *mut VARIANT, flags: DWORD) -> HRESULT {
    let mut val: *const WCHAR = core::ptr::null();
    let mut buf: [WCHAR; 14] = [0; 14];
    let mut hres: HRESULT;

    hres = var_to_styleval(value, buf.as_mut_ptr(), flags, core::ptr::addr_of_mut!(val));
    if hres < 0 {
        return hres;
    }

    return set_nsstyle_attr(nsstyle, sid, val, flags);
}

unsafe extern "C" fn set_style_attr(
    This: *mut HTMLStyle,
    sid: styleid_t,
    value: LPCWSTR,
    flags: DWORD,
) -> HRESULT {
    return set_nsstyle_attr((*This).nsstyle, sid, value as *const WCHAR, flags);
}

unsafe extern "C" fn get_nsstyle_attr_nsval(nsstyle: *mut nsIDOMCSSStyleDeclaration, sid: styleid_t, value: *mut nsAString) -> HRESULT {
    let mut str_name: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(str_name), style_tbl[sid as usize].name as *const PRUnichar);

    nsres = nsIDOMCSSStyleDeclaration_GetPropertyValue(nsstyle, core::ptr::addr_of_mut!(str_name), value);
    if NS_FAILED(nsres) {
        ERR!("SetProperty failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsAString_Finish(core::ptr::addr_of_mut!(str_name));

    return NS_OK;
}

unsafe extern "C" fn nsstyle_to_bstr(val: *const WCHAR, flags: DWORD, p: *mut BSTR) -> HRESULT {
    let mut ret: BSTR = core::ptr::null_mut();
    let mut len: DWORD = 0;

    if *val == 0 {
        *p = if (flags & (ATTR_NO_NULL as DWORD)) != 0 {
            SysAllocStringLen(core::ptr::null(), 0 as UINT)
        } else {
            core::ptr::null_mut()
        };
        return S_OK;
    }

    ret = SysAllocString(val as *const OLECHAR);
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    len = SysStringLen(ret) as DWORD;

    if (flags & (ATTR_REMOVE_COMMA as DWORD)) != 0 {
        let mut new_len: DWORD = len;
        let mut ptr: *mut WCHAR = core::ptr::null_mut();
        let mut ptr2: *mut WCHAR = core::ptr::null_mut();

        ptr = ret as *mut WCHAR;
        loop {
            ptr = strchrW(ptr, ',' as WCHAR);
            if ptr.is_null() {
                break;
            }
            new_len = new_len.wrapping_sub(1);
            ptr = ptr.offset(1);
        }

        if new_len != len {
            let mut new_ret: BSTR = core::ptr::null_mut();

            new_ret = SysAllocStringLen(core::ptr::null(), new_len as UINT);
            if new_ret.is_null() {
                SysFreeString(ret);
                return E_OUTOFMEMORY;
            }

            ptr2 = new_ret as *mut WCHAR;
            ptr = ret as *mut WCHAR;
            while *ptr != 0 {
                if *ptr != ',' as WCHAR {
                    let fresh17 = ptr2;
                    ptr2 = ptr2.offset(1);
                    *fresh17 = *ptr;
                }
                ptr = ptr.offset(1);
            }

            SysFreeString(ret);
            ret = new_ret;
        }
    }

    *p = ret;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_nsstyle_attr(
    nsstyle: *mut nsIDOMCSSStyleDeclaration,
    sid: styleid_t,
    p: *mut BSTR,
    flags: DWORD,
) -> HRESULT {
    let mut str_value: nsAString = core::mem::zeroed();
    let mut value: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut hres: HRESULT = 0;

    nsAString_Init(core::ptr::addr_of_mut!(str_value), core::ptr::null::<PRUnichar>());

    get_nsstyle_attr_nsval(nsstyle, sid, core::ptr::addr_of_mut!(str_value));

    nsAString_GetData(core::ptr::addr_of_mut!(str_value), core::ptr::addr_of_mut!(value));
    hres = nsstyle_to_bstr(value as *const WCHAR, flags, p);
    nsAString_Finish(core::ptr::addr_of_mut!(str_value));

    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"get_nsstyle_attr\0" as *const u8 as *const core::ffi::c_char,
            543 as i32,
            b"%s -> %s\n\0" as *const u8 as *const core::ffi::c_char,
            debugstr_w((*style_tbl.as_ptr().add(sid as usize)).name),
            debugstr_w(*p as *const WCHAR),
        );
    }
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn get_nsstyle_attr_var(
    nsstyle: *mut nsIDOMCSSStyleDeclaration,
    sid: styleid_t,
    p: *mut VARIANT,
    flags: DWORD,
) -> HRESULT {
    let mut str_value: nsAString = core::mem::zeroed();
    let mut value: *const PRUnichar = core::ptr::null();
    let mut set: BOOL = FALSE;
    let mut hres: HRESULT = S_OK;

    nsAString_Init(core::ptr::addr_of_mut!(str_value), core::ptr::null());

    get_nsstyle_attr_nsval(nsstyle, sid, core::ptr::addr_of_mut!(str_value));

    nsAString_GetData(core::ptr::addr_of_mut!(str_value), core::ptr::addr_of_mut!(value));

    if (flags & ATTR_STR_TO_INT) != 0 {
        let mut ptr: *const PRUnichar = value;
        let mut neg: BOOL = FALSE;
        let mut i: INT = 0;

        if *ptr == '-' as PRUnichar {
            neg = TRUE;
            ptr = ptr.offset(1);
        }

        while isdigitW(*ptr) != 0 {
            let fresh = ptr;
            ptr = ptr.offset(1);
            i = i * 10 + (*fresh as INT - '0' as INT);
        }

        if *ptr == 0 {
            (*p).n1.n2.vt = VT_I4 as VARTYPE;
            (*p).n1.n2.n3.lVal = (if neg != 0 { -i } else { i }) as LONG;
            set = TRUE;
        }
    }

    if set == 0 {
        let mut str: BSTR = core::ptr::null_mut();

        hres = nsstyle_to_bstr(value, flags, core::ptr::addr_of_mut!(str));
        if hres >= 0 {
            (*p).n1.n2.vt = VT_BSTR as VARTYPE;
            (*p).n1.n2.n3.bstrVal = str;
        }
    }

    nsAString_Finish(core::ptr::addr_of_mut!(str_value));

    return S_OK;
}

unsafe extern "C" fn get_style_attr(This: *mut HTMLStyle, sid: styleid_t, p: *mut BSTR) -> HRESULT {
    return get_nsstyle_attr((*This).nsstyle, sid, p, 0 as DWORD);
}

unsafe extern "C" fn check_style_attr_value(
    This: *mut HTMLStyle,
    sid: styleid_t,
    exval: LPCWSTR,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut str_value: nsAString = core::mem::zeroed();
    let mut value: *const PRUnichar = core::ptr::null();

    nsAString_Init(core::ptr::addr_of_mut!(str_value), core::ptr::null());

    get_nsstyle_attr_nsval((*This).nsstyle, sid, core::ptr::addr_of_mut!(str_value));

    nsAString_GetData(core::ptr::addr_of_mut!(str_value), core::ptr::addr_of_mut!(value));
    *p = if strcmpW(value, exval) != 0 {
        VARIANT_FALSE
    } else {
        VARIANT_TRUE
    };
    nsAString_Finish(core::ptr::addr_of_mut!(str_value));

    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"check_style_attr_value\0" as *const u8 as *const i8,
            614i32,
            b"%s -> %x\n\0" as *const u8 as *const i8,
            debugstr_w(style_tbl[sid as usize].name),
            *p as i32,
        );
    }
    return S_OK;
}

unsafe extern "C" fn set_style_pos(mut This: *mut HTMLStyle, mut sid: styleid_t, mut value: f32) -> HRESULT {
    let mut szValue: [WCHAR; 25] = [0; 25];
    let mut szFormat: [u16; 7] = [0x0025u16, 0x002E, 0x0030, 0x0066, 0x0070, 0x0078, 0x0000];

    value = floor(value as f64) as f32;

    sprintfW(
        core::ptr::addr_of_mut!(szValue) as *mut WCHAR,
        core::ptr::addr_of_mut!(szFormat) as *mut WCHAR,
        value as f64,
    );

    return set_style_attr(
        This,
        sid,
        core::ptr::addr_of_mut!(szValue) as *mut WCHAR as LPCWSTR,
        0,
    );
}

unsafe extern "C" fn set_style_pxattr(mut nsstyle: *mut nsIDOMCSSStyleDeclaration, mut sid: styleid_t, mut value: LONG) -> HRESULT {
    let mut value_str: [WCHAR; 16] = [0 as WCHAR; 16];

    sprintfW(core::ptr::addr_of_mut!(value_str) as *mut WCHAR, core::ptr::addr_of!(px_formatW) as *const WCHAR, value);

    return set_nsstyle_attr(nsstyle, sid, core::ptr::addr_of_mut!(value_str) as *mut WCHAR as *const WCHAR, 0);
}

unsafe extern "C" fn get_nsstyle_pos(
    This: *mut HTMLStyle,
    sid: styleid_t,
    p: *mut f32,
) -> HRESULT {
    let mut str_value: nsAString = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"get_nsstyle_pos\0" as *const u8 as *const i8,
            644 as i32,
            b"%p %d %p\n\0" as *const u8 as *const i8,
            This,
            sid as u32,
            p,
        );
    }
    *p = 0.0f32;
    nsAString_Init(&raw mut str_value, core::ptr::null::<PRUnichar>());
    hres = get_nsstyle_attr_nsval((*This).nsstyle, sid, &raw mut str_value);
    if hres == S_OK {
        let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut value: *const PRUnichar = core::ptr::null::<PRUnichar>();
        nsAString_GetData(&raw mut str_value, &raw mut value);
        if !value.is_null() {
            *p = strtolW(value as *const WCHAR, &raw mut ptr, 10) as f32;

            if *ptr != 0 && strcmpW(ptr, core::ptr::addr_of!(pxW) as *const WCHAR) != 0 {
                nsAString_Finish(&raw mut str_value);
                if ((*__wine_dbch___default).flags as i32)
                    & ((1i32) << (__WINE_DBCL_FIXME as i32))
                    != 0
                {
                    let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl_0,
                        __dbch_0,
                        b"dll/win32/mshtml/htmlstyle.c\0"
                            as *const u8 as *const i8,
                        b"get_nsstyle_pos\0" as *const u8 as *const i8,
                        664 as i32,
                        b"only px values are currently supported\n\0" as *const u8 as *const i8,
                    );
                }
                hres = E_FAIL;
            }
        }
    }
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_1,
            __dbch_1,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"get_nsstyle_pos\0" as *const u8 as *const i8,
            670 as i32,
            b"ret %f\n\0" as *const u8 as *const i8,
            *p as f64,
        );
    }
    nsAString_Finish(&raw mut str_value);
    return hres;
}

unsafe extern "C" fn get_nsstyle_pixel_val(This: *mut HTMLStyle, sid: styleid_t, p: *mut LONG) -> HRESULT {
    let mut str_value: nsAString = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    if p.is_null() {
        return E_POINTER;
    }

    nsAString_Init(core::ptr::addr_of_mut!(str_value), core::ptr::null());

    hres = get_nsstyle_attr_nsval((*This).nsstyle, sid, core::ptr::addr_of_mut!(str_value));
    if hres == S_OK {
        let mut ptr: *mut WCHAR = core::ptr::null_mut();
        let mut value: *const PRUnichar = core::ptr::null();

        nsAString_GetData(core::ptr::addr_of_mut!(str_value), core::ptr::addr_of_mut!(value));
        if !value.is_null() {
            *p = strtolW(value, core::ptr::addr_of_mut!(ptr), 10);

            if *ptr == '.' as u16 {
                /* Skip all digits. We have tests showing that we should not round the value. */
                loop {
                    ptr = ptr.add(1);
                    if !(isdigitW(*ptr) != 0) {
                        break;
                    }
                }
            }

            if *ptr != 0 && strcmpW(ptr, core::ptr::addr_of!(pxW) as *const WCHAR) != 0 {
                nsAString_Finish(core::ptr::addr_of_mut!(str_value));

                hres = E_NOTIMPL;
            }
        } else {
            *p = 0;
        }
    }

    nsAString_Finish(core::ptr::addr_of_mut!(str_value));
    return hres;
}

unsafe extern "C" fn is_valid_border_style(v: BSTR) -> BOOL {
    static styleDotted: [WCHAR; 7] = [0x0064u16, 0x006F, 0x0074, 0x0074, 0x0065, 0x0064, 0x0000];
    static styleDashed: [WCHAR; 7] = [0x0064u16, 0x0061, 0x0073, 0x0068, 0x0065, 0x0064, 0x0000];
    static styleSolid: [WCHAR; 6] = [0x0073u16, 0x006F, 0x006C, 0x0069, 0x0064, 0x0000];
    static styleDouble: [WCHAR; 7] = [0x0064u16, 0x006F, 0x0075, 0x0062, 0x006C, 0x0065, 0x0000];
    static styleGroove: [WCHAR; 7] = [0x0067u16, 0x0072, 0x006F, 0x006F, 0x0076, 0x0065, 0x0000];
    static styleRidge: [WCHAR; 6] = [0x0072u16, 0x0069, 0x0064, 0x0067, 0x0065, 0x0000];
    static styleInset: [WCHAR; 6] = [0x0069u16, 0x006E, 0x0073, 0x0065, 0x0074, 0x0000];
    static styleOutset: [WCHAR; 7] = [0x006Fu16, 0x0075, 0x0074, 0x0073, 0x0065, 0x0074, 0x0000];

    if v.is_null()
        || strcmpiW(v, core::ptr::addr_of!(styleNone) as *const WCHAR) == 0
        || strcmpiW(v, core::ptr::addr_of!(styleDotted) as *const WCHAR) == 0
        || strcmpiW(v, core::ptr::addr_of!(styleDashed) as *const WCHAR) == 0
        || strcmpiW(v, core::ptr::addr_of!(styleSolid) as *const WCHAR) == 0
        || strcmpiW(v, core::ptr::addr_of!(styleDouble) as *const WCHAR) == 0
        || strcmpiW(v, core::ptr::addr_of!(styleGroove) as *const WCHAR) == 0
        || strcmpiW(v, core::ptr::addr_of!(styleRidge) as *const WCHAR) == 0
        || strcmpiW(v, core::ptr::addr_of!(styleInset) as *const WCHAR) == 0
        || strcmpiW(v, core::ptr::addr_of!(styleOutset) as *const WCHAR) == 0
    {
        return TRUE;
    }

    return FALSE;
}

unsafe extern "C" fn impl_from_IHTMLStyle(iface: *mut IHTMLStyle) -> *mut HTMLStyle {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyle, IHTMLStyle_iface)) as *mut HTMLStyle
}
unsafe extern "system" fn HTMLStyle_QueryInterface(iface: *mut IHTMLStyle, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyle_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLStyle), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyle_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLStyle2), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyle2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLStyle3), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyle3_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLStyle4), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyle4_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLStyle5), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyle5_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLStyle6), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyle6_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("unsupported iface %s\n", debugstr_mshtml_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLStyle_AddRef(iface: *mut IHTMLStyle) -> ULONG {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLStyle_Release(iface: *mut IHTMLStyle) -> ULONG {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    if ref_ == 0 {
        ASSERT!(!(*This).elem.is_null());
        if !(*This).nsstyle.is_null() {
            nsIDOMCSSStyleDeclaration_Release((*This).nsstyle);
        }
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLStyle_GetTypeInfoCount(iface: *mut IHTMLStyle, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLStyle_GetTypeInfo(iface: *mut IHTMLStyle, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLStyle_GetIDsOfNames(iface: *mut IHTMLStyle, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLStyle_Invoke(iface: *mut IHTMLStyle, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLStyle_put_fontFamily(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));

    return set_style_attr(This, STYLEID_FONT_FAMILY, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_fontFamily(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_fontFamily\0" as *const u8 as *const ::core::ffi::c_char,
            848 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_FONT_FAMILY, p);
}

unsafe extern "system" fn HTMLStyle_put_fontStyle(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    static mut szItalic: [WCHAR; 7] = [0x0069u16, 0x0074, 0x0061, 0x006C, 0x0069, 0x0063, 0x0000];
    static mut szOblique: [WCHAR; 8] = [0x006Fu16, 0x0062, 0x006C, 0x0069, 0x0071, 0x0075, 0x0065, 0x0000];
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_fontStyle\0" as *const u8 as *const ::core::ffi::c_char,
            859 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    if v.is_null()
        || strcmpiW(core::ptr::addr_of!(szNormal) as *const WCHAR, v as *const WCHAR)
            == 0
        || strcmpiW(core::ptr::addr_of!(szItalic) as *const WCHAR, v as *const WCHAR)
            == 0
        || strcmpiW(core::ptr::addr_of!(szOblique) as *const WCHAR, v as *const WCHAR)
            == 0
    {
        return set_nsstyle_attr(
            (*This).nsstyle,
            STYLEID_FONT_STYLE,
            v as *const WCHAR,
            0,
        );
    }
    return E_INVALIDARG;
}
unsafe extern "system" fn HTMLStyle_get_fontStyle(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    return get_style_attr(This, STYLEID_FONT_STYLE, p);
}
unsafe extern "system" fn HTMLStyle_put_fontVariant(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    static szCaps: [u16; 11] = [
    0x0073u16, 0x006D, 0x0061, 0x006C, 0x006C, 0x002D, 0x0063, 0x0061, 0x0070, 0x0073,
    0x0000,
];

    /* fontVariant can only be one of the follow values. */
    if v.is_null()
        || strcmpiW(core::ptr::addr_of!(szNormal) as *const WCHAR, v as *const WCHAR) == 0
        || strcmpiW(core::ptr::addr_of!(szCaps) as *const WCHAR, v as *const WCHAR) == 0
    {
        return set_nsstyle_attr((*This).nsstyle, STYLEID_FONT_VARIANT, v as *const WCHAR, 0);
    }

    return E_INVALIDARG;
}

unsafe extern "system" fn HTMLStyle_get_fontVariant(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    return get_style_attr(This, STYLEID_FONT_VARIANT, p);
}

unsafe extern "system" fn HTMLStyle_put_fontWeight(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    static styleBold: [u16; 5] = [0x0062u16, 0x006F, 0x006C, 0x0064, 0x0000];
    static styleBolder: [u16; 7] = [0x0062u16, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000];
    static styleLighter: [u16; 8] = [0x006Cu16, 0x0069, 0x0067, 0x0068, 0x0074, 0x0065, 0x0072, 0x0000];
    static style100: [u16; 4] = [0x0031u16, 0x0030, 0x0030, 0x0000];
    static style200: [u16; 4] = [0x0032u16, 0x0030, 0x0030, 0x0000];
    static style300: [u16; 4] = [0x0033u16, 0x0030, 0x0030, 0x0000];
    static style400: [u16; 4] = [0x0034u16, 0x0030, 0x0030, 0x0000];
    static style500: [u16; 4] = [0x0035u16, 0x0030, 0x0030, 0x0000];
    static style600: [u16; 4] = [0x0036u16, 0x0030, 0x0030, 0x0000];
    static style700: [u16; 4] = [0x0037u16, 0x0030, 0x0030, 0x0000];
    static style800: [u16; 4] = [0x0038u16, 0x0030, 0x0030, 0x0000];
    static style900: [u16; 4] = [0x0039u16, 0x0030, 0x0030, 0x0000];

    /* fontWeight can only be one of the following */
    if !v.is_null()
        && *v != 0
        && strcmpiW(addr_of!(szNormal) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(styleBold) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(styleBolder) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(styleLighter) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(style100) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(style200) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(style300) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(style400) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(style500) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(style600) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(style700) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(style800) as *const WCHAR, v as *const WCHAR) != 0
        && strcmpiW(addr_of!(style900) as *const WCHAR, v as *const WCHAR) != 0
    {
        return E_INVALIDARG;
    }

    return set_nsstyle_attr((*This).nsstyle, STYLEID_FONT_WEIGHT, v as *const WCHAR, 0);
}

unsafe extern "system" fn HTMLStyle_get_fontWeight(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return get_style_attr(This, STYLEID_FONT_WEIGHT, p);
}

unsafe extern "system" fn HTMLStyle_put_fontSize(mut iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_fontSize\0" as *const u8 as *const ::core::ffi::c_char,
            948 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_FONT_SIZE,
        &raw mut v,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_fontSize(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_fontSize\0" as *const u8 as *const ::core::ffi::c_char,
            957 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_FONT_SIZE, p, 0);
}

unsafe extern "system" fn HTMLStyle_put_font(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_font\0" as *const u8 as *const ::core::ffi::c_char,
            965 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle_get_font(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_font\0" as *const u8 as *const ::core::ffi::c_char,
            972 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle_put_color(iface: *mut IHTMLStyle, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_color\0" as *const u8 as *const ::core::ffi::c_char,
            980 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_COLOR,
        core::ptr::addr_of_mut!(v),
        ATTR_HEX_INT,
    );
}

unsafe extern "system" fn HTMLStyle_get_color(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_COLOR, p, 0);
}

unsafe extern "system" fn HTMLStyle_put_background(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_style_attr(This, STYLEID_BACKGROUND, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_background(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return get_style_attr(This, STYLEID_BACKGROUND, p);
}
unsafe extern "system" fn HTMLStyle_put_backgroundColor(
    mut iface: *mut IHTMLStyle,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_backgroundColor\0" as *const u8 as *const ::core::ffi::c_char,
            1016 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BACKGROUND_COLOR,
        &raw mut v,
        ATTR_HEX_INT,
    );
}
unsafe extern "system" fn HTMLStyle_get_backgroundColor(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BACKGROUND_COLOR, p, 0);
}

unsafe extern "system" fn HTMLStyle_put_backgroundImage(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_backgroundImage\0" as *const u8 as *const ::core::ffi::c_char,
            1034 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(
        This,
        STYLEID_BACKGROUND_IMAGE,
        v as LPCWSTR,
        ATTR_FIX_URL as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_backgroundImage(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_style_attr(This, STYLEID_BACKGROUND_IMAGE, p);
}
unsafe extern "system" fn HTMLStyle_put_backgroundRepeat(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    static styleRepeat: [WCHAR; 7] = [0x0072u16, 0x0065, 0x0070, 0x0065, 0x0061, 0x0074, 0x0000];
    static styleNoRepeat: [WCHAR; 10] = [0x006Eu16, 0x006F, 0x002D, 0x0072, 0x0065, 0x0070, 0x0065, 0x0061, 0x0074, 0x0000];
    static styleRepeatX: [WCHAR; 9] = [0x0072u16, 0x0065, 0x0070, 0x0065, 0x0061, 0x0074, 0x002D, 0x0078, 0x0000];
    static styleRepeatY: [WCHAR; 9] = [0x0072u16, 0x0065, 0x0070, 0x0065, 0x0061, 0x0074, 0x002D, 0x0079, 0x0000];

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));

    /* fontWeight can only be one of the following */
    if v.is_null()
        || strcmpiW(core::ptr::addr_of!(styleRepeat) as *const WCHAR, v as *const WCHAR) == 0
        || strcmpiW(core::ptr::addr_of!(styleNoRepeat) as *const WCHAR, v as *const WCHAR) == 0
        || strcmpiW(core::ptr::addr_of!(styleRepeatX) as *const WCHAR, v as *const WCHAR) == 0
        || strcmpiW(core::ptr::addr_of!(styleRepeatY) as *const WCHAR, v as *const WCHAR) == 0
    {
        return set_style_attr(This, STYLEID_BACKGROUND_REPEAT, v as LPCWSTR, 0);
    }

    return E_INVALIDARG;
}

unsafe extern "system" fn HTMLStyle_get_backgroundRepeat(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_style_attr(This, STYLEID_BACKGROUND_REPEAT, p);
}

unsafe extern "system" fn HTMLStyle_put_backgroundAttachment(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_put_backgroundAttachment\0" as *const u8 as *const i8,
            1081 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(
        This,
        STYLEID_BACKGROUND_ATTACHMENT,
        v as LPCWSTR,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_backgroundAttachment(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    return get_style_attr(This, STYLEID_BACKGROUND_ATTACHMENT, p);
}

unsafe extern "system" fn HTMLStyle_put_backgroundPosition(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_backgroundPosition\0" as *const u8 as *const ::core::ffi::c_char,
            1099 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_BACKGROUND_POSITION, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_backgroundPosition(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_backgroundPosition\0" as *const u8 as *const ::core::ffi::c_char,
            1108 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BACKGROUND_POSITION, p);
}

unsafe extern "system" fn HTMLStyle_put_backgroundPositionX(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut buf: [WCHAR; 14] = [0; 14];
    let mut pos_val: *mut WCHAR = core::ptr::null_mut();
    let mut pos_str: nsAString = core::mem::zeroed();
    let mut val: *const WCHAR = core::ptr::null();
    let mut val_len: DWORD = 0;
    let mut hres: HRESULT = 0;

    hres = var_to_styleval(
        core::ptr::addr_of_mut!(v),
        buf.as_mut_ptr(),
        ATTR_FIX_PX as DWORD,
        core::ptr::addr_of_mut!(val),
    );
    if hres < 0 {
        return hres;
    }

    val_len = (if !val.is_null() { strlenW(val) } else { 0 as DWORD }) as DWORD;

    nsAString_Init(core::ptr::addr_of_mut!(pos_str), core::ptr::null());
    hres = get_nsstyle_attr_nsval(
        (*This).nsstyle,
        STYLEID_BACKGROUND_POSITION,
        core::ptr::addr_of_mut!(pos_str),
    );
    if hres >= 0 {
        let mut pos: *const PRUnichar = core::ptr::null();
        let mut posy: *const PRUnichar = core::ptr::null();
        let mut posy_len: DWORD = 0;

        nsAString_GetData(core::ptr::addr_of_mut!(pos_str), core::ptr::addr_of_mut!(pos));
        posy = strchrW(pos, ' ' as WCHAR) as *const PRUnichar;
        if posy.is_null() {
            static zero_pxW: [WCHAR; 5] = [0x0020u16, 0x0030, 0x0070, 0x0078, 0x0000];

            posy = core::ptr::addr_of!(zero_pxW) as *const WCHAR as *const PRUnichar;
        }

        posy_len = strlenW(posy as *const WCHAR) as DWORD;
        pos_val = heap_alloc(
            ((val_len + posy_len + 1) as usize)
                * core::mem::size_of::<WCHAR>(),
        ) as *mut WCHAR;
        if !pos_val.is_null() {
            if val_len != 0 {
                memcpy(
                    pos_val as *mut core::ffi::c_void,
                    val as *const core::ffi::c_void,
                    (val_len as usize) * core::mem::size_of::<WCHAR>(),
                );
            }
            if posy_len != 0 {
                memcpy(
                    pos_val.offset(val_len as isize) as *mut core::ffi::c_void,
                    posy as *const core::ffi::c_void,
                    (posy_len as usize) * core::mem::size_of::<WCHAR>(),
                );
            }
            *pos_val.offset((val_len + posy_len) as isize) = 0 as WCHAR;
        } else {
            hres = E_OUTOFMEMORY;
        }
    }
    nsAString_Finish(core::ptr::addr_of_mut!(pos_str));
    if hres < 0 {
        return hres;
    }

    hres = set_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_BACKGROUND_POSITION,
        pos_val as *const WCHAR,
        ATTR_FIX_PX as DWORD,
    );
    heap_free(pos_val as *mut core::ffi::c_void);
    return hres;
}

unsafe extern "system" fn HTMLStyle_get_backgroundPositionX(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut pos_str: nsAString = core::mem::zeroed();
    let mut ret: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    nsAString_Init(core::ptr::addr_of_mut!(pos_str), core::ptr::null());
    hres = get_nsstyle_attr_nsval((*This).nsstyle, STYLEID_BACKGROUND_POSITION, core::ptr::addr_of_mut!(pos_str));
    if hres >= 0 {
        let mut pos: *const PRUnichar = core::ptr::null();
        let mut space: *const PRUnichar = core::ptr::null();

        nsAString_GetData(core::ptr::addr_of_mut!(pos_str), core::ptr::addr_of_mut!(pos));
        space = strchrW(pos, ' ' as u16);
        if space.is_null() {
            WARN!("no space in %s\n", debugstr_w(pos));
            space = pos.add(strlenW(pos) as usize);
        }

        if space != pos {
            ret = SysAllocStringLen(pos, space.offset_from(pos) as UINT);
            if ret.is_null() {
                hres = E_OUTOFMEMORY;
            }
        } else {
            ret = core::ptr::null_mut();
        }
    }
    nsAString_Finish(core::ptr::addr_of_mut!(pos_str));
    if hres < 0 {
        return hres;
    }

    *V_VT(p) = VT_BSTR;
    *V_BSTR(p) = ret;
    return S_OK;
}
unsafe extern "system" fn HTMLStyle_put_backgroundPositionY(mut iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut buf: [WCHAR; 14] = [0 as WCHAR; 14];
    let mut pos_val: *mut WCHAR = core::ptr::null_mut();
    let mut pos_str: nsAString = core::mem::zeroed();
    let mut val: *const WCHAR = core::ptr::null();
    let mut val_len: DWORD = 0;
    let mut hres: HRESULT = 0;

    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0" as *const u8 as *const i8,
            b"HTMLStyle_put_backgroundPositionY\0" as *const u8 as *const i8,
            1215 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }

    hres = var_to_styleval(
        core::ptr::addr_of_mut!(v),
        buf.as_mut_ptr(),
        ATTR_FIX_PX,
        core::ptr::addr_of_mut!(val),
    );
    if hres < 0 {
        return hres;
    }

    val_len = if !val.is_null() {
        strlenW(val)
    } else {
        0
    } as DWORD;

    nsAString_Init(core::ptr::addr_of_mut!(pos_str), core::ptr::null());
    hres = get_nsstyle_attr_nsval(
        (*This).nsstyle,
        STYLEID_BACKGROUND_POSITION,
        core::ptr::addr_of_mut!(pos_str),
    );
    if hres >= 0 {
        let mut pos: *const PRUnichar = core::ptr::null();
        let mut space: *const PRUnichar = core::ptr::null();
        let mut posx_len: DWORD = 0;

        nsAString_GetData(core::ptr::addr_of_mut!(pos_str), core::ptr::addr_of_mut!(pos));
        space = strchrW(pos, ' ' as WCHAR);
        if !space.is_null() {
            space = space.offset(1 as isize);
        } else {
            static zero_pxW: [WCHAR; 5] = [0x0030u16, 0x0070, 0x0078, 0x0020, 0x0000];

            if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/htmlstyle.c\0" as *const u8 as *const i8,
                    b"HTMLStyle_put_backgroundPositionY\0" as *const u8 as *const i8,
                    1236 as i32,
                    b"no space in %s\n\0" as *const u8 as *const i8,
                    debugstr_w(pos as *const WCHAR),
                );
            }
            pos = core::ptr::addr_of!(zero_pxW) as *const WCHAR as *const PRUnichar;
            space = pos.offset(
                (core::mem::size_of::<[WCHAR; 5]>() / core::mem::size_of::<WCHAR>()) as isize
                    - 1 as isize,
            );
        }

        posx_len = space.offset_from(pos) as DWORD;

        pos_val = heap_alloc(
            ((posx_len.wrapping_add(val_len).wrapping_add(1 as DWORD)) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if !pos_val.is_null() {
            memcpy(
                pos_val as *mut core::ffi::c_void,
                pos as *const core::ffi::c_void,
                (posx_len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            );
            if val_len != 0 {
                memcpy(
                    pos_val.offset(posx_len as isize) as *mut core::ffi::c_void,
                    val as *const core::ffi::c_void,
                    (val_len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
                );
            }
            *pos_val.offset(posx_len.wrapping_add(val_len) as isize) = 0 as WCHAR;
        } else {
            hres = E_OUTOFMEMORY;
        }
    }
    nsAString_Finish(core::ptr::addr_of_mut!(pos_str));
    if hres < 0 {
        return hres;
    }

    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_1,
            __dbch_1,
            b"dll/win32/mshtml/htmlstyle.c\0" as *const u8 as *const i8,
            b"HTMLStyle_put_backgroundPositionY\0" as *const u8 as *const i8,
            1257 as i32,
            b"setting position to %s\n\0" as *const u8 as *const i8,
            debugstr_w(pos_val as *const WCHAR),
        );
    }
    hres = set_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_BACKGROUND_POSITION,
        pos_val as *const WCHAR,
        ATTR_FIX_PX,
    );
    heap_free(pos_val as *mut core::ffi::c_void);
    return hres;
}

unsafe extern "system" fn HTMLStyle_get_backgroundPositionY(mut iface: *mut IHTMLStyle, mut p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut pos_str: nsAString = core::mem::zeroed();
    let mut ret: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    nsAString_Init(core::ptr::addr_of_mut!(pos_str), core::ptr::null_mut());
    hres = get_nsstyle_attr_nsval((*This).nsstyle, STYLEID_BACKGROUND_POSITION, core::ptr::addr_of_mut!(pos_str));
    if hres >= 0 {
        let mut pos: *const PRUnichar = core::ptr::null();
        let mut posy: *const PRUnichar = core::ptr::null();

        nsAString_GetData(core::ptr::addr_of_mut!(pos_str), core::ptr::addr_of_mut!(pos));
        posy = strchrW(pos, ' ' as u16);
        if !posy.is_null() {
            ret = SysAllocString(posy.offset(1 as isize));
            if ret.is_null() {
                hres = E_OUTOFMEMORY;
            }
        } else {
            ret = core::ptr::null_mut();
        }
    }
    nsAString_Finish(core::ptr::addr_of_mut!(pos_str));
    if hres < 0 {
        return hres;
    }

    (*p).n1.n2.vt = VT_BSTR as VARTYPE;
    (*p).n1.n2.n3.bstrVal = ret;
    return S_OK;
}

unsafe extern "system" fn HTMLStyle_put_wordSpacing(mut iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_put_wordSpacing\0" as *const u8 as *const i8,
            1301i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_WORD_SPACING,
        core::ptr::addr_of_mut!(v),
        0,
    );
}
unsafe extern "system" fn HTMLStyle_get_wordSpacing(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_wordSpacing\0" as *const u8 as *const ::core::ffi::c_char,
            1309 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_WORD_SPACING,
        p,
        0,
    );
}
unsafe extern "system" fn HTMLStyle_put_letterSpacing(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_letterSpacing\0" as *const u8 as *const ::core::ffi::c_char,
            1317 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_LETTER_SPACING,
        core::ptr::addr_of_mut!(v),
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_letterSpacing(
    mut iface: *mut IHTMLStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_letterSpacing\0" as *const u8 as *const ::core::ffi::c_char,
            1325 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_LETTER_SPACING,
        p,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_put_textDecoration(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    /* textDecoration can only be one of the following */
    if v.is_null() || strcmpiW(&raw const styleNone as *const WCHAR, v as LPCWSTR) == 0 || strcmpiW(&raw const valUnderline as *const WCHAR, v as LPCWSTR) == 0 ||
             strcmpiW(&raw const valOverline as *const WCHAR, v as LPCWSTR) == 0 || strcmpiW(&raw const valLineThrough as *const WCHAR, v as LPCWSTR) == 0 ||
             strcmpiW(&raw const valBlink as *const WCHAR, v as LPCWSTR) == 0
    {
        return set_style_attr(This, STYLEID_TEXT_DECORATION, v as LPCWSTR, 0);
    }

    return E_INVALIDARG;
}

unsafe extern "system" fn HTMLStyle_get_textDecoration(
    iface: *mut IHTMLStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_textDecoration\0" as *const u8 as *const ::core::ffi::c_char,
            1350 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_TEXT_DECORATION, p);
}

unsafe extern "system" fn HTMLStyle_put_textDecorationNone(iface: *mut IHTMLStyle, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_style_attr(
        This,
        STYLEID_TEXT_DECORATION,
        if v != 0 {
            &raw const styleNone as LPCWSTR
        } else {
            &raw const emptyW as LPCWSTR
        },
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_textDecorationNone(iface: *mut IHTMLStyle, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return check_style_attr_value(This, STYLEID_TEXT_DECORATION, core::ptr::addr_of!(styleNone) as LPCWSTR, p);
}

unsafe extern "system" fn HTMLStyle_put_textDecorationUnderline(iface: *mut IHTMLStyle, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_style_attr(
        This,
        STYLEID_TEXT_DECORATION,
        if v != 0 {
            core::ptr::addr_of!(valUnderline) as LPCWSTR
        } else {
            core::ptr::addr_of!(emptyW) as LPCWSTR
        },
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_textDecorationUnderline(iface: *mut IHTMLStyle, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_textDecorationUnderline\0" as *const u8 as *const ::core::ffi::c_char,
            1386 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return check_style_attr_value(
        This,
        STYLEID_TEXT_DECORATION,
        &raw const valUnderline as LPCWSTR,
        p,
    );
}

unsafe extern "system" fn HTMLStyle_put_textDecorationOverline(iface: *mut IHTMLStyle, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0" as *const u8 as *const i8,
            b"HTMLStyle_put_textDecorationOverline\0" as *const u8 as *const i8,
            1395i32,
            b"(%p)->(%x)\n\0" as *const u8 as *const i8,
            This,
            v as i32,
        );
    }
    return set_style_attr(
        This,
        STYLEID_TEXT_DECORATION,
        if v as i32 != 0 {
            core::ptr::addr_of!(valOverline) as LPCWSTR
        } else {
            core::ptr::addr_of!(emptyW) as LPCWSTR
        },
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_textDecorationOverline(iface: *mut IHTMLStyle, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return check_style_attr_value(This, STYLEID_TEXT_DECORATION, core::ptr::addr_of!(valOverline) as LPCWSTR, p);
}

unsafe extern "system" fn HTMLStyle_put_textDecorationLineThrough(iface: *mut IHTMLStyle, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_textDecorationLineThrough\0" as *const u8 as *const ::core::ffi::c_char,
            1413 as ::core::ffi::c_int,
            b"(%p)->(%x)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v as ::core::ffi::c_int,
        );
    }
    return set_style_attr(
        This,
        STYLEID_TEXT_DECORATION,
        if v as ::core::ffi::c_int != 0 {
            &raw const valLineThrough as LPCWSTR
        } else {
            &raw const emptyW as LPCWSTR
        },
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_textDecorationLineThrough(
    mut iface: *mut IHTMLStyle,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_textDecorationLineThrough\0" as *const u8 as *const ::core::ffi::c_char,
            1422 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return check_style_attr_value(
        This,
        STYLEID_TEXT_DECORATION,
        core::ptr::addr_of!(valLineThrough) as LPCWSTR,
        p,
    );
}
unsafe extern "system" fn HTMLStyle_put_textDecorationBlink(iface: *mut IHTMLStyle, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0" as *const u8 as *const i8,
            b"HTMLStyle_put_textDecorationBlink\0" as *const u8 as *const i8,
            1431i32,
            b"(%p)->(%x)\n\0" as *const u8 as *const i8,
            This,
            v as i32,
        );
    }
    return set_style_attr(
        This,
        STYLEID_TEXT_DECORATION,
        if v as i32 != 0 {
            &raw const valBlink as LPCWSTR
        } else {
            &raw const emptyW as LPCWSTR
        },
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_textDecorationBlink(iface: *mut IHTMLStyle, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return check_style_attr_value(This, STYLEID_TEXT_DECORATION, core::ptr::addr_of!(valBlink) as LPCWSTR, p);
}
unsafe extern "system" fn HTMLStyle_put_verticalAlign(
    mut iface: *mut IHTMLStyle,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_verticalAlign\0" as *const u8 as *const ::core::ffi::c_char,
            1449 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_VERTICAL_ALIGN,
        &raw mut v,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_verticalAlign(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0" as *const u8 as *const i8,
            b"HTMLStyle_get_verticalAlign\0" as *const u8 as *const i8,
            1458 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_VERTICAL_ALIGN, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_put_textTransform(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_textTransform\0" as *const u8 as *const ::core::ffi::c_char,
            1467 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_TEXT_TRANSFORM, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_textTransform(
    mut iface: *mut IHTMLStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_textTransform\0" as *const u8 as *const i8,
            1476i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_TEXT_TRANSFORM, p);
}
unsafe extern "system" fn HTMLStyle_put_textAlign(mut iface: *mut IHTMLStyle, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_put_textAlign\0" as *const u8 as *const i8,
            1485 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_TEXT_ALIGN, v as LPCWSTR, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_textAlign(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_textAlign\0" as *const u8 as *const ::core::ffi::c_char,
            1494 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_TEXT_ALIGN, p);
}

unsafe extern "system" fn HTMLStyle_put_textIndent(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_textIndent\0" as *const u8 as *const ::core::ffi::c_char,
            1503 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_TEXT_INDENT,
        &raw mut v,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_textIndent(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_textIndent\0" as *const u8 as *const ::core::ffi::c_char,
            1512 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_TEXT_INDENT, p, 0);
}
unsafe extern "system" fn HTMLStyle_put_lineHeight(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_lineHeight\0" as *const u8 as *const ::core::ffi::c_char,
            1521 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_LINE_HEIGHT,
        core::ptr::addr_of_mut!(v),
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_lineHeight(
    iface: *mut IHTMLStyle,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0".as_ptr() as *const i8,
            b"HTMLStyle_get_lineHeight\0".as_ptr() as *const i8,
            1530 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_LINE_HEIGHT, p, 0);
}

unsafe extern "system" fn HTMLStyle_put_marginTop(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut v));
    return set_nsstyle_attr_var((*This).nsstyle, STYLEID_MARGIN_TOP, &raw mut v, ATTR_FIX_PX as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_marginTop(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MARGIN_TOP, p, 0);
}
unsafe extern "system" fn HTMLStyle_put_marginRight(mut iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_marginRight\0" as *const u8 as *const ::core::ffi::c_char,
            1557 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_MARGIN_RIGHT,
        &raw mut v,
        ATTR_FIX_PX,
    );
}
unsafe extern "system" fn HTMLStyle_get_marginRight(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_marginRight\0" as *const u8 as *const i8,
            1565i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MARGIN_RIGHT, p, 0);
}

unsafe extern "system" fn HTMLStyle_put_marginBottom(mut iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_put_marginBottom\0" as *const u8 as *const i8,
            1573 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_MARGIN_BOTTOM,
        core::ptr::addr_of_mut!(v),
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_marginBottom(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_marginBottom\0" as *const u8 as *const ::core::ffi::c_char,
            1582 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MARGIN_BOTTOM, p, 0);
}
unsafe extern "system" fn HTMLStyle_put_marginLeft(mut iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_marginLeft\0" as *const u8 as *const ::core::ffi::c_char,
            1591 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_MARGIN_LEFT,
        &raw mut v,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_put_margin(mut iface: *mut IHTMLStyle, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_margin\0" as *const u8 as *const ::core::ffi::c_char,
            1600 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_MARGIN, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_margin(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_style_attr(This, STYLEID_MARGIN, p);
}
unsafe extern "system" fn HTMLStyle_get_marginLeft(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_MARGIN_LEFT, p, 0);
}
unsafe extern "system" fn HTMLStyle_put_paddingTop(mut iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_paddingTop\0" as *const u8 as *const ::core::ffi::c_char,
            1625 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_PADDING_TOP,
        core::ptr::addr_of_mut!(v),
        ATTR_FIX_PX,
    );
}
unsafe extern "system" fn HTMLStyle_get_paddingTop(
    mut iface: *mut IHTMLStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_paddingTop\0" as *const u8 as *const ::core::ffi::c_char,
            1634 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_PADDING_TOP,
        p,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_put_paddingRight(
    mut iface: *mut IHTMLStyle,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_paddingRight\0" as *const u8 as *const ::core::ffi::c_char,
            1643 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_PADDING_RIGHT,
        &raw mut v,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_paddingRight(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_paddingRight\0" as *const u8 as *const ::core::ffi::c_char,
            1652 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_PADDING_RIGHT, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_put_paddingBottom(
    mut iface: *mut IHTMLStyle,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_paddingBottom\0" as *const u8 as *const ::core::ffi::c_char,
            1661 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_PADDING_BOTTOM,
        core::ptr::addr_of_mut!(v),
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_paddingBottom(
    iface: *mut IHTMLStyle,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_paddingBottom\0" as *const u8 as *const ::core::ffi::c_char,
            1670 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_PADDING_BOTTOM, p, 0);
}
unsafe extern "system" fn HTMLStyle_put_paddingLeft(iface: *mut IHTMLStyle, v: VARIANT) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_nsstyle_attr_var((*This).nsstyle, STYLEID_PADDING_LEFT, &mut v as *mut VARIANT, ATTR_FIX_PX);
}

unsafe extern "system" fn HTMLStyle_get_paddingLeft(
    mut iface: *mut IHTMLStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_paddingLeft\0" as *const u8 as *const ::core::ffi::c_char,
            1688 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_PADDING_LEFT, p, 0);
}
unsafe extern "system" fn HTMLStyle_put_padding(mut iface: *mut IHTMLStyle, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_padding\0" as *const u8 as *const ::core::ffi::c_char,
            1697 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_PADDING, v as LPCWSTR, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_padding(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_padding\0" as *const u8 as *const ::core::ffi::c_char,
            1706 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_PADDING, p);
}

unsafe extern "system" fn HTMLStyle_put_border(mut iface: *mut IHTMLStyle, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_border\0" as *const u8 as *const ::core::ffi::c_char,
            1715 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_BORDER, v as LPCWSTR, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_border(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_style_attr(This, STYLEID_BORDER, p);
}
unsafe extern "system" fn HTMLStyle_put_borderTop(mut iface: *mut IHTMLStyle, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderTop\0" as *const u8 as *const ::core::ffi::c_char,
            1732 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(
        This,
        STYLEID_BORDER_TOP,
        v as LPCWSTR,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderTop(
    mut iface: *mut IHTMLStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderTop\0" as *const u8 as *const ::core::ffi::c_char,
            1739 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_TOP, p);
}

unsafe extern "system" fn HTMLStyle_put_borderRight(mut iface: *mut IHTMLStyle, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderRight\0" as *const u8 as *const ::core::ffi::c_char,
            1746 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(
        This,
        STYLEID_BORDER_RIGHT,
        v as LPCWSTR,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderRight(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderRight\0" as *const u8 as *const ::core::ffi::c_char,
            1753 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_RIGHT, p);
}

unsafe extern "system" fn HTMLStyle_put_borderBottom(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderBottom\0" as *const u8 as *const ::core::ffi::c_char,
            1760 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(
        This,
        STYLEID_BORDER_BOTTOM,
        v as LPCWSTR,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderBottom(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderBottom\0" as *const u8 as *const ::core::ffi::c_char,
            1767 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_BOTTOM, p);
}
unsafe extern "system" fn HTMLStyle_put_borderLeft(mut iface: *mut IHTMLStyle, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderLeft\0" as *const u8 as *const ::core::ffi::c_char,
            1775 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(
        This,
        STYLEID_BORDER_LEFT,
        v as LPCWSTR,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderLeft(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderLeft\0" as *const u8 as *const ::core::ffi::c_char,
            1784 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_LEFT, p);
}

unsafe extern "system" fn HTMLStyle_put_borderColor(mut iface: *mut IHTMLStyle, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_put_borderColor\0" as *const u8 as *const i8,
            1793 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_BORDER_COLOR, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_borderColor(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderColor\0" as *const u8 as *const ::core::ffi::c_char,
            1802 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_COLOR, p);
}

unsafe extern "system" fn HTMLStyle_put_borderTopColor(mut iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderTopColor\0" as *const u8 as *const ::core::ffi::c_char,
            1811 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_TOP_COLOR,
        core::ptr::addr_of_mut!(v),
        ATTR_HEX_INT,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderTopColor(
    mut iface: *mut IHTMLStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderTopColor\0" as *const u8 as *const ::core::ffi::c_char,
            1820 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_TOP_COLOR,
        p,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_put_borderRightColor(
    mut iface: *mut IHTMLStyle,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderRightColor\0" as *const u8 as *const ::core::ffi::c_char,
            1829 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_RIGHT_COLOR,
        core::ptr::addr_of_mut!(v),
        ATTR_HEX_INT as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderRightColor(
    mut iface: *mut IHTMLStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderRightColor\0" as *const u8 as *const ::core::ffi::c_char,
            1838 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_RIGHT_COLOR, p, 0);
}

unsafe extern "system" fn HTMLStyle_put_borderBottomColor(mut iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderBottomColor\0" as *const u8 as *const ::core::ffi::c_char,
            1847 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_BOTTOM_COLOR,
        &raw mut v,
        ATTR_HEX_INT as DWORD,
    );
}
unsafe extern "system" fn HTMLStyle_get_borderBottomColor(
    mut iface: *mut IHTMLStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderBottomColor\0" as *const u8 as *const ::core::ffi::c_char,
            1856 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_BOTTOM_COLOR,
        p,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_put_borderLeftColor(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderLeftColor\0" as *const u8 as *const ::core::ffi::c_char,
            1865 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_LEFT_COLOR,
        &raw mut v,
        ATTR_HEX_INT,
    );
}
unsafe extern "system" fn HTMLStyle_get_borderLeftColor(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int))) != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderLeftColor\0" as *const u8 as *const ::core::ffi::c_char,
            1874 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_LEFT_COLOR, p, 0);
}
unsafe extern "system" fn HTMLStyle_put_borderWidth(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderWidth\0" as *const u8 as *const ::core::ffi::c_char,
            1882 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(
        This,
        STYLEID_BORDER_WIDTH,
        v as LPCWSTR,
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderWidth(
    iface: *mut IHTMLStyle,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_borderWidth\0" as *const u8 as *const i8,
            1889 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_WIDTH, p);
}
unsafe extern "system" fn HTMLStyle_put_borderTopWidth(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderTopWidth\0" as *const u8 as *const ::core::ffi::c_char,
            1897 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_TOP_WIDTH,
        core::ptr::addr_of_mut!(v),
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderTopWidth(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_TOP_WIDTH, p, 0);
}

unsafe extern "system" fn HTMLStyle_put_borderRightWidth(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0".as_ptr() as *const i8,
            b"HTMLStyle_put_borderRightWidth\0".as_ptr() as *const i8,
            1915 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_RIGHT_WIDTH,
        core::ptr::addr_of_mut!(v),
        0,
    );
}
unsafe extern "system" fn HTMLStyle_get_borderRightWidth(
    mut iface: *mut IHTMLStyle,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderRightWidth\0" as *const u8 as *const ::core::ffi::c_char,
            1924 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_RIGHT_WIDTH, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_put_borderBottomWidth(iface: *mut IHTMLStyle, v: VARIANT) -> HRESULT {
    let mut v = v;
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int))) != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderBottomWidth\0" as *const u8 as *const ::core::ffi::c_char,
            1933 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_BOTTOM_WIDTH,
        &raw mut v,
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderBottomWidth(
    iface: *mut IHTMLStyle,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_borderBottomWidth\0" as *const u8 as *const i8,
            1941 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_BOTTOM_WIDTH, p, 0);
}
unsafe extern "system" fn HTMLStyle_put_borderLeftWidth(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderLeftWidth\0" as *const u8 as *const ::core::ffi::c_char,
            1949 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_BORDER_LEFT_WIDTH,
        core::ptr::addr_of_mut!(v),
        0,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderLeftWidth(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderLeftWidth\0" as *const u8 as *const ::core::ffi::c_char,
            1957 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_BORDER_LEFT_WIDTH, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_put_borderStyle(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let styleWindowInset: [u16; 13] = [
    0x0077u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x002D, 0x0069, 0x006E, 0x0073,
    0x0065, 0x0074, 0x0000,
];
    let mut hres: HRESULT = S_OK;
    let mut pstyle: BSTR;
    let mut i: i32 = 0;
    let mut last: i32 = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));

    while *v.offset(i as isize) != 0 && hres == S_OK {
        if *v.offset(i as isize) == (' ' as u16) {
            pstyle = SysAllocStringLen(v.offset(last as isize) as *mut OLECHAR, (i - last) as u32);
            if !(is_valid_border_style(pstyle) != 0
                || strcmpiW(styleWindowInset.as_ptr(), pstyle) == 0)
            {
                WARN!("1. Invalid style (%s)\n", debugstr_w(pstyle as *const WCHAR));
                hres = E_INVALIDARG;
            }
            SysFreeString(pstyle);
            last = i + 1;
        }
        i += 1;
    }

    if hres == S_OK {
        pstyle = SysAllocStringLen(v.offset(last as isize) as *mut OLECHAR, (i - last) as u32);
        if !(is_valid_border_style(pstyle) != 0
            || strcmpiW(styleWindowInset.as_ptr(), pstyle) == 0)
        {
            WARN!("2. Invalid style (%s)\n", debugstr_w(pstyle as *const WCHAR));
            hres = E_INVALIDARG;
        }
        SysFreeString(pstyle);
    }

    if hres == S_OK {
        hres = set_nsstyle_attr(
            (*This).nsstyle,
            STYLEID_BORDER_STYLE,
            v as *const WCHAR,
            0 as DWORD,
        );
    }

    return hres;
}
unsafe extern "system" fn HTMLStyle_get_borderStyle(
    mut iface: *mut IHTMLStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderStyle\0" as *const u8 as *const ::core::ffi::c_char,
            2008 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_STYLE, p);
}

unsafe extern "system" fn HTMLStyle_put_borderTopStyle(
    iface: *mut IHTMLStyle,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_put_borderTopStyle\0" as *const u8 as *const i8,
            2015 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    if is_valid_border_style(v) == 0 {
        return E_INVALIDARG;
    }
    return set_style_attr(This, STYLEID_BORDER_TOP_STYLE, v as LPCWSTR, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_borderTopStyle(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0" as *const u8 as *const i8,
            b"HTMLStyle_get_borderTopStyle\0" as *const u8 as *const i8,
            2026i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_TOP_STYLE, p);
}

unsafe extern "system" fn HTMLStyle_put_borderRightStyle(
    mut iface: *mut IHTMLStyle,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderRightStyle\0" as *const u8 as *const ::core::ffi::c_char,
            2033 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    if is_valid_border_style(v) == 0 {
        return E_INVALIDARG;
    }
    return set_style_attr(This, STYLEID_BORDER_RIGHT_STYLE, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_borderRightStyle(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    return get_style_attr(This, STYLEID_BORDER_RIGHT_STYLE, p);
}
unsafe extern "system" fn HTMLStyle_put_borderBottomStyle(
    mut iface: *mut IHTMLStyle,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_borderBottomStyle\0" as *const u8 as *const ::core::ffi::c_char,
            2051 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    if is_valid_border_style(v) == 0 {
        return E_INVALIDARG;
    }
    return set_style_attr(
        This,
        STYLEID_BORDER_BOTTOM_STYLE,
        v as LPCWSTR,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_borderBottomStyle(
    mut iface: *mut IHTMLStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderBottomStyle\0" as *const u8 as *const ::core::ffi::c_char,
            2062 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_BOTTOM_STYLE, p);
}

unsafe extern "system" fn HTMLStyle_put_borderLeftStyle(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    if is_valid_border_style(v) == 0 {
        return E_INVALIDARG;
    }

    return set_style_attr(This, STYLEID_BORDER_LEFT_STYLE, v as LPCWSTR, 0);
}
unsafe extern "system" fn HTMLStyle_get_borderLeftStyle(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_borderLeftStyle\0" as *const u8 as *const ::core::ffi::c_char,
            2080 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_BORDER_LEFT_STYLE, p);
}

unsafe extern "system" fn HTMLStyle_put_width(iface: *mut IHTMLStyle, v: VARIANT) -> HRESULT {
    let mut v = v;
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_width\0" as *const u8 as *const ::core::ffi::c_char,
            2088 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_WIDTH,
        core::ptr::addr_of_mut!(v),
        ATTR_FIX_PX as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_width(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_width\0" as *const u8 as *const ::core::ffi::c_char,
            2097 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_WIDTH, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_put_height(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_nsstyle_attr_var((*This).nsstyle, STYLEID_HEIGHT, &raw mut v, ATTR_FIX_PX);
}

unsafe extern "system" fn HTMLStyle_get_height(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_height\0" as *const u8 as *const ::core::ffi::c_char,
            2115 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_HEIGHT, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_put_styleFloat(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_styleFloat\0" as *const u8 as *const ::core::ffi::c_char,
            2124 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_FLOAT, v as LPCWSTR, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_styleFloat(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_styleFloat\0" as *const u8 as *const i8,
            2133i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_FLOAT, p);
}

unsafe extern "system" fn HTMLStyle_put_clear(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_put_clear\0" as *const u8 as *const i8,
            2142 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_CLEAR, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_clear(mut iface: *mut IHTMLStyle, mut p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_clear\0" as *const u8 as *const ::core::ffi::c_char,
            2151 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_CLEAR, p);
}

unsafe extern "system" fn HTMLStyle_put_display(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_display\0" as *const u8 as *const ::core::ffi::c_char,
            2160 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_DISPLAY, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_display(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_style_attr(This, STYLEID_DISPLAY, p);
}

unsafe extern "system" fn HTMLStyle_put_visibility(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_style_attr(This, STYLEID_VISIBILITY, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_visibility(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    return get_style_attr(This, STYLEID_VISIBILITY, p);
}

unsafe extern "system" fn HTMLStyle_put_listStyleType(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    DPRINT1!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));

    return set_style_attr(This, STYLEID_LISTSTYLETYPE, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_listStyleType(
    iface: *mut IHTMLStyle,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLStyle_get_listStyleType\0" as *const u8 as *const core::ffi::c_char,
            2205 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_LISTSTYLETYPE, p);
}

unsafe extern "system" fn HTMLStyle_put_listStylePosition(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_put_listStylePosition\0" as *const u8 as *const i8,
            2214i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_LISTSTYLEPOSITION, v as LPCWSTR, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_listStylePosition(
    mut iface: *mut IHTMLStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0)
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_listStylePosition\0" as *const u8 as *const ::core::ffi::c_char,
            2223 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_LISTSTYLEPOSITION, p);
}

unsafe extern "system" fn HTMLStyle_put_listStyleImage(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_put_listStyleImage\0" as *const u8 as *const i8,
            2231i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyle_get_listStyleImage(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyle_put_listStyle(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    return set_style_attr(This, STYLEID_LIST_STYLE, v as LPCWSTR, 0);
}

unsafe extern "system" fn HTMLStyle_get_listStyle(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_listStyle\0" as *const u8 as *const ::core::ffi::c_char,
            2255 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_LIST_STYLE, p);
}

unsafe extern "system" fn HTMLStyle_put_whiteSpace(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_nsstyle_attr((*This).nsstyle, STYLEID_WHITE_SPACE, v as *const WCHAR, 0);
}
unsafe extern "system" fn HTMLStyle_get_whiteSpace(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_whiteSpace\0" as *const u8 as *const ::core::ffi::c_char,
            2273 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_WHITE_SPACE, p, 0);
}

unsafe extern "system" fn HTMLStyle_put_top(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_top\0" as *const u8 as *const ::core::ffi::c_char,
            2282 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_TOP,
        core::ptr::addr_of_mut!(v),
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_get_top(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_TOP, p, 0);
}

unsafe extern "system" fn HTMLStyle_put_left(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_nsstyle_attr_var((*This).nsstyle, STYLEID_LEFT, core::ptr::addr_of_mut!(v), 0);
}

unsafe extern "system" fn HTMLStyle_get_left(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_left\0" as *const u8 as *const ::core::ffi::c_char,
            2309 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var((*This).nsstyle, STYLEID_LEFT, p, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_position(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_position\0" as *const u8 as *const ::core::ffi::c_char,
            2317 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLStyle2_get_position(&raw mut (*This).IHTMLStyle2_iface, p);
}

unsafe extern "system" fn HTMLStyle_put_zIndex(iface: *mut IHTMLStyle, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_nsstyle_attr_var((*This).nsstyle, STYLEID_Z_INDEX, core::ptr::addr_of_mut!(v), 0);
}

unsafe extern "system" fn HTMLStyle_get_zIndex(iface: *mut IHTMLStyle, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_zIndex\0" as *const u8 as *const ::core::ffi::c_char,
            2334 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr_var(
        (*This).nsstyle,
        STYLEID_Z_INDEX,
        p,
        ATTR_STR_TO_INT as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_put_overflow(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    static szVisible: [u16; 8] = [0x0076u16, 0x0069, 0x0073, 0x0069, 0x0062, 0x006C, 0x0065, 0x0000];
    static szScroll: [u16; 7] = [0x0073u16, 0x0063, 0x0072, 0x006F, 0x006C, 0x006C, 0x0000];
    static szHidden: [u16; 7] = [0x0068u16, 0x0069, 0x0064, 0x0064, 0x0065, 0x006E, 0x0000];
    static szAuto: [u16; 5] = [0x0061u16, 0x0075, 0x0074, 0x006F, 0x0000];
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_overflow\0" as *const u8 as *const ::core::ffi::c_char,
            2347 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    /* overflow can only be one of the follow values. */
    if v.is_null()
        || *v == 0
        || strcmpiW(&raw const szVisible as *const WCHAR, v as *const WCHAR) == 0
        || strcmpiW(&raw const szScroll as *const WCHAR, v as *const WCHAR) == 0
        || strcmpiW(&raw const szHidden as *const WCHAR, v as *const WCHAR) == 0
        || strcmpiW(&raw const szAuto as *const WCHAR, v as *const WCHAR) == 0
    {
        return set_nsstyle_attr(
            (*This).nsstyle,
            STYLEID_OVERFLOW,
            v as *const WCHAR,
            0,
        );
    }
    return E_INVALIDARG;
}

unsafe extern "system" fn HTMLStyle_get_overflow(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    return get_style_attr(This, STYLEID_OVERFLOW, p);
}

unsafe extern "system" fn HTMLStyle_put_pageBreakBefore(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0" as *const u8 as *const core::ffi::c_char,
            b"HTMLStyle_put_pageBreakBefore\0" as *const u8 as *const core::ffi::c_char,
            2376 as core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_PAGE_BREAK_BEFORE,
        v as *const WCHAR,
        0 as DWORD,
    );
}
unsafe extern "system" fn HTMLStyle_get_pageBreakBefore(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_pageBreakBefore\0" as *const u8 as *const ::core::ffi::c_char,
            2385 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_PAGE_BREAK_BEFORE, p, 0);
}
unsafe extern "system" fn HTMLStyle_put_pageBreakAfter(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_nsstyle_attr((*This).nsstyle, STYLEID_PAGE_BREAK_AFTER, v as *const WCHAR, 0);
}

unsafe extern "system" fn HTMLStyle_get_pageBreakAfter(
    mut iface: *mut IHTMLStyle,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_pageBreakAfter\0" as *const u8 as *const ::core::ffi::c_char,
            2403 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_attr(
        (*This).nsstyle,
        STYLEID_PAGE_BREAK_AFTER,
        p,
        0 as DWORD,
    );
}

unsafe extern "system" fn HTMLStyle_put_cssText(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut text_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(text_str), v as *const PRUnichar);
    nsres = nsIDOMCSSStyleDeclaration_SetCssText((*This).nsstyle, core::ptr::addr_of_mut!(text_str));
    nsAString_Finish(core::ptr::addr_of_mut!(text_str));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLStyle_get_cssText(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut text_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_cssText\0" as *const u8 as *const i8,
            2433i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }

    /* FIXME: Gecko style formatting is different than IE (uppercase). */
    nsAString_Init(&mut text_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMCSSStyleDeclaration_GetCssText((*This).nsstyle, &mut text_str);
    if NS_SUCCEEDED(nsres) {
        let mut text: *const PRUnichar = core::ptr::null::<PRUnichar>();

        nsAString_GetData(&mut text_str, &mut text);
        *p = if *text != 0 {
            SysAllocString(text as *const OLECHAR)
        } else {
            core::ptr::null_mut::<OLECHAR>()
        };
    } else {
        if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlstyle.c\0"
                    as *const u8 as *const i8,
                b"HTMLStyle_get_cssText\0" as *const u8 as *const i8,
                2444i32,
                b"GetCssStyle failed: %08x\n\0" as *const u8 as *const i8,
                nsres,
            );
        }
        *p = core::ptr::null_mut::<OLECHAR>();
    }

    nsAString_Finish(&mut text_str);
    return S_OK;
}

unsafe extern "system" fn HTMLStyle_put_pixelTop(iface: *mut IHTMLStyle, v: LONG) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    TRACE!("(%p)->(%d)\n", This, v);

    return set_style_pxattr((*This).nsstyle, STYLEID_TOP, v);
}

unsafe extern "system" fn HTMLStyle_get_pixelTop(iface: *mut IHTMLStyle, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0".as_ptr() as *const i8,
            b"HTMLStyle_get_pixelTop\0".as_ptr() as *const i8,
            2465i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_pixel_val(This, STYLEID_TOP, p);
}

unsafe extern "system" fn HTMLStyle_put_pixelLeft(mut iface: *mut IHTMLStyle, mut v: LONG) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_pixelLeft\0" as *const u8 as *const ::core::ffi::c_char,
            2474 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return set_style_pxattr((*This).nsstyle, STYLEID_LEFT, v);
}

unsafe extern "system" fn HTMLStyle_get_pixelLeft(iface: *mut IHTMLStyle, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_pixelLeft\0" as *const u8 as *const i8,
            2483 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_pixel_val(This, STYLEID_LEFT, p);
}
unsafe extern "system" fn HTMLStyle_put_pixelWidth(mut iface: *mut IHTMLStyle, mut v: LONG) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_pixelWidth\0" as *const u8 as *const ::core::ffi::c_char,
            2492 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return set_style_pxattr((*This).nsstyle, STYLEID_WIDTH, v);
}

unsafe extern "system" fn HTMLStyle_get_pixelWidth(
    mut iface: *mut IHTMLStyle,
    mut p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_pixelWidth\0" as *const u8 as *const i8,
            2501 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_pixel_val(This, STYLEID_WIDTH, p);
}

unsafe extern "system" fn HTMLStyle_put_pixelHeight(iface: *mut IHTMLStyle, v: LONG) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    TRACE!("(%p)->(%d)\n", This, v);

    return set_style_pxattr((*This).nsstyle, STYLEID_HEIGHT, v);
}

unsafe extern "system" fn HTMLStyle_get_pixelHeight(iface: *mut IHTMLStyle, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_get_pixelHeight\0" as *const u8 as *const ::core::ffi::c_char,
            2519 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_nsstyle_pixel_val(This, STYLEID_HEIGHT, p);
}

unsafe extern "system" fn HTMLStyle_put_posTop(mut iface: *mut IHTMLStyle, mut v: f32) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_posTop\0" as *const u8 as *const ::core::ffi::c_char,
            2528 as ::core::ffi::c_int,
            b"(%p)->(%f)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v as ::core::ffi::c_double,
        );
    }
    return set_style_pos(This, STYLEID_TOP, v);
}
unsafe extern "system" fn HTMLStyle_get_posTop(iface: *mut IHTMLStyle, p: *mut f32) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_posTop\0" as *const u8 as *const i8,
            2537 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    if p.is_null() {
        return E_POINTER;
    }
    return get_nsstyle_pos(This, STYLEID_TOP, p);
}

unsafe extern "system" fn HTMLStyle_put_posLeft(iface: *mut IHTMLStyle, v: f32) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    return set_style_pos(This, STYLEID_LEFT, v);
}
unsafe extern "system" fn HTMLStyle_get_posLeft(mut iface: *mut IHTMLStyle, mut p: *mut f32) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if p.is_null() {
        return E_POINTER;
    }
    return get_nsstyle_pos(This, STYLEID_LEFT, p);
}
unsafe extern "system" fn HTMLStyle_put_posWidth(iface: *mut IHTMLStyle, v: f32) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_posWidth\0" as *const u8 as *const ::core::ffi::c_char,
            2570 as ::core::ffi::c_int,
            b"(%p)->(%f)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v as ::core::ffi::c_double,
        );
    }
    return set_style_pos(This, STYLEID_WIDTH, v);
}

unsafe extern "system" fn HTMLStyle_get_posWidth(
    iface: *mut IHTMLStyle,
    p: *mut f32,
) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_posWidth\0" as *const u8 as *const i8,
            2579 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    if p.is_null() {
        return E_POINTER;
    }
    if get_nsstyle_pos(This, STYLEID_WIDTH, p) != S_OK {
        *p = 0.0f32;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLStyle_put_posHeight(iface: *mut IHTMLStyle, v: f32) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    // TRACE("(%p)->(%f)\n", This, v) omitted: no TRACE! macro is defined for this crate.

    return set_style_pos(This, STYLEID_HEIGHT, v);
}

unsafe extern "system" fn HTMLStyle_get_posHeight(
    mut iface: *mut IHTMLStyle,
    mut p: *mut f32,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_posHeight\0" as *const u8 as *const i8,
            2603 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    if p.is_null() {
        return E_POINTER;
    }
    if get_nsstyle_pos(This, STYLEID_HEIGHT, p) != S_OK {
        *p = 0.0f32;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLStyle_put_cursor(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_cursor\0" as *const u8 as *const ::core::ffi::c_char,
            2618 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_CURSOR, v as LPCWSTR, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_cursor(mut iface: *mut IHTMLStyle, mut p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32)) != 0) {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const i8,
            b"HTMLStyle_get_cursor\0" as *const u8 as *const i8,
            2627 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_style_attr(This, STYLEID_CURSOR, p);
}
unsafe extern "system" fn HTMLStyle_put_clip(mut iface: *mut IHTMLStyle, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLStyle_put_clip\0" as *const u8 as *const ::core::ffi::c_char,
            2636 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return set_style_attr(This, STYLEID_CLIP, v as LPCWSTR, 0 as DWORD);
}

unsafe extern "system" fn HTMLStyle_get_clip(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlstyle.c\0" as *const u8 as *const i8,
            b"HTMLStyle_get_clip\0" as *const u8 as *const i8,
            2645i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_nsstyle_attr((*This).nsstyle, STYLEID_CLIP, p, ATTR_REMOVE_COMMA as DWORD);
}

unsafe extern "C" fn set_opacity(mut This: *mut HTMLStyle, mut val: *const WCHAR) {
    let mut name_str: nsAString = core::mem::zeroed();
    let mut val_str: nsAString = core::mem::zeroed();
    let mut empty_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    static opacityW: [WCHAR; 8] = [0x006Fu16, 0x0070, 0x0061, 0x0063, 0x0069, 0x0074, 0x0079, 0x0000];

    TRACE!("%s\n", debugstr_w(val));

    nsAString_InitDepend(&raw mut name_str, &raw const opacityW as *const PRUnichar);
    nsAString_InitDepend(&raw mut val_str, val as *const PRUnichar);
    nsAString_InitDepend(&raw mut empty_str, &raw const emptyW as *const PRUnichar);

    nsres = nsIDOMCSSStyleDeclaration_SetProperty(
        (*This).nsstyle,
        &raw mut name_str,
        &raw mut val_str,
        &raw mut empty_str,
    );
    if NS_FAILED(nsres) {
        ERR!("SetProperty failed: %08x\n", nsres);
    }

    nsAString_Finish(&raw mut name_str);
    nsAString_Finish(&raw mut val_str);
    nsAString_Finish(&raw mut empty_str);
}

unsafe extern "C" fn update_filter(This: *mut HTMLStyle) {
    let mut ptr: *const WCHAR = (*(*This).elem).filter as *const WCHAR;
    let mut ptr2: *const WCHAR = core::ptr::null();

    static alphaW: [WCHAR; 5] = [0x0061u16, 0x006C, 0x0070, 0x0068, 0x0061];

    if ptr.is_null() {
        set_opacity(This, core::ptr::addr_of!(emptyW) as *const WCHAR);
        return;
    }

    while 1 != 0 {
        while isspaceW(*ptr) != 0 {
            ptr = ptr.add(1);
        }
        if *ptr == 0 {
            break;
        }

        ptr2 = ptr;
        while isalnumW(*ptr) != 0 {
            ptr = ptr.add(1);
        }
        if ptr == ptr2 {
            WARN!("unexpected char '%c'\n", *ptr);
            break;
        }
        if *ptr as i32 != '(' as i32 {
            WARN!("expected '('\n");
            continue;
        }

        if ptr2.add(core::mem::size_of::<[WCHAR; 5]>() / core::mem::size_of::<WCHAR>()) == ptr
            && memcmp(
                ptr2 as *const core::ffi::c_void,
                core::ptr::addr_of!(alphaW) as *const core::ffi::c_void,
                core::mem::size_of::<[WCHAR; 5]>(),
            ) == 0
        {
            static formatW: [WCHAR; 3] = [0x0025u16, 0x0066, 0x0000];
            static opacityW: [WCHAR; 8] = [0x006Fu16, 0x0070, 0x0061, 0x0063, 0x0069, 0x0074, 0x0079, 0x003D];

            ptr = ptr.add(1);
            loop {
                while isspaceW(*ptr) != 0 {
                    ptr = ptr.add(1);
                }

                ptr2 = ptr;
                while *ptr as i32 != 0 && *ptr as i32 != ',' as i32 && *ptr as i32 != ')' as i32 {
                    ptr = ptr.add(1);
                }
                if *ptr == 0 {
                    WARN!("unexpected end of string\n");
                    break;
                }

                if (ptr.offset_from(ptr2) as usize)
                    > core::mem::size_of::<[WCHAR; 8]>() / core::mem::size_of::<WCHAR>()
                    && memcmp(
                        ptr2 as *const core::ffi::c_void,
                        core::ptr::addr_of!(opacityW) as *const core::ffi::c_void,
                        core::mem::size_of::<[WCHAR; 8]>(),
                    ) == 0
                {
                    let mut fval: f32 = 0.0f32;
                    let mut e: f32 = 0.1f32;
                    let mut buf: [WCHAR; 32] = [0; 32];

                    ptr2 = ptr2.add(core::mem::size_of::<[WCHAR; 8]>() / core::mem::size_of::<WCHAR>());

                    while isdigitW(*ptr2) != 0 {
                        let fresh = ptr2;
                        ptr2 = ptr2.add(1);
                        fval = fval * 10.0f32 + (((*fresh as i32) - ('0' as i32)) as f32);
                    }

                    if *ptr2 as i32 == '.' as i32 {
                        loop {
                            ptr2 = ptr2.add(1);
                            if !(isdigitW(*ptr2) != 0) {
                                break;
                            }
                            let fresh = ptr2;
                            ptr2 = ptr2.add(1);
                            fval += e * (((*fresh as i32) - ('0' as i32)) as f32);
                            e *= 0.1f32;
                        }
                    }

                    sprintfW(
                        core::ptr::addr_of_mut!(buf) as *mut WCHAR,
                        core::ptr::addr_of!(formatW) as *const WCHAR,
                        (fval * 0.01f32) as f64,
                    );
                    set_opacity(This, core::ptr::addr_of!(buf) as *const WCHAR);
                } else {
                }

                if *ptr as i32 == ',' as i32 {
                    ptr = ptr.add(1);
                }
                if *ptr as i32 != ')' as i32 {
                    continue;
                }
                break;
            }
        } else {
            ptr = strchrW(ptr, ')' as WCHAR) as *const WCHAR;
            if ptr.is_null() {
                break;
            }
            ptr = ptr.add(1);
        }
    }
}

unsafe extern "system" fn HTMLStyle_put_filter(iface: *mut IHTMLStyle, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut new_filter: *mut WCHAR = core::ptr::null_mut();

    DPRINT1!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));

    if (*This).elem.is_null() {
        DPRINT1!("Element already destroyed\n");
        return E_UNEXPECTED;
    }

    if !v.is_null() {
        new_filter = heap_strdupW(v as LPCWSTR) as *mut WCHAR;
        if new_filter.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    heap_free((*(*This).elem).filter as *mut core::ffi::c_void);
    (*(*This).elem).filter = new_filter;

    update_filter(This);
    return S_OK;
}
unsafe extern "system" fn HTMLStyle_get_filter(iface: *mut IHTMLStyle, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);

    if (*This).elem.is_null() {
        return E_UNEXPECTED;
    }

    if !(*(*This).elem).filter.is_null() {
        *p = SysAllocString((*(*This).elem).filter);
        if (*p).is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        *p = core::ptr::null_mut();
    }

    return S_OK;
}
unsafe extern "system" fn HTMLStyle_setAttribute(iface: *mut IHTMLStyle, mut strAttributeName: BSTR, mut AttributeValue: VARIANT, mut lFlags: LONG) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut hres: HRESULT;
    let mut dispid: DISPID;

    if strAttributeName.is_null() {
        return E_INVALIDARG;
    }

    if lFlags == 1 {
        FIXME!("Parameter lFlags ignored\n");
    }

    hres = HTMLStyle_GetIDsOfNames(
        iface,
        core::ptr::addr_of!(IID_NULL),
        core::ptr::addr_of_mut!(strAttributeName),
        1,
        LOCALE_USER_DEFAULT,
        core::ptr::addr_of_mut!(dispid),
    );
    if hres == S_OK {
        let mut ret: VARIANT = core::mem::zeroed();
        let mut dispidNamed: DISPID = DISPID_PROPERTYPUT;
        let mut params: DISPPARAMS = core::mem::zeroed();

        params.cArgs = 1;
        params.rgvarg = core::ptr::addr_of_mut!(AttributeValue);
        params.cNamedArgs = 1;
        params.rgdispidNamedArgs = core::ptr::addr_of_mut!(dispidNamed);

        hres = HTMLStyle_Invoke(
            iface,
            dispid,
            core::ptr::addr_of!(IID_NULL),
            LOCALE_SYSTEM_DEFAULT,
            DISPATCH_PROPERTYPUT,
            core::ptr::addr_of_mut!(params),
            core::ptr::addr_of_mut!(ret),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    } else {
        FIXME!("Custom attributes not supported.\n");
    }

    TRACE!("ret: %08x\n", hres);

    return hres;
}
unsafe extern "system" fn HTMLStyle_getAttribute(
    mut iface: *mut IHTMLStyle,
    mut strAttributeName: BSTR,
    mut lFlags: LONG,
    mut AttributeValue: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut hres: HRESULT = 0;
    let mut dispid: DISPID = 0;

    TRACE!(
        "(%p)->(%s v%p %08x)\n",
        This,
        debugstr_w(strAttributeName as *const WCHAR),
        AttributeValue,
        lFlags
    );

    if AttributeValue.is_null() || strAttributeName.is_null() {
        return E_INVALIDARG;
    }

    if lFlags == 1 {
        FIXME!("Parameter lFlags ignored\n");
    }

    hres = HTMLStyle_GetIDsOfNames(
        iface,
        &raw const IID_NULL,
        &raw mut strAttributeName,
        1,
        LOCALE_USER_DEFAULT,
        &raw mut dispid,
    );
    if hres == S_OK {
        let mut params: DISPPARAMS = DISPPARAMS {
            rgvarg: core::ptr::null_mut(),
            rgdispidNamedArgs: core::ptr::null_mut(),
            cArgs: 0,
            cNamedArgs: 0,
        };

        hres = HTMLStyle_Invoke(
            iface,
            dispid,
            &raw const IID_NULL,
            LOCALE_SYSTEM_DEFAULT,
            DISPATCH_PROPERTYGET as WORD,
            &raw mut params,
            AttributeValue,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    } else {
        FIXME!("Custom attributes not supported.\n");
    }

    return hres;
}

unsafe extern "system" fn HTMLStyle_removeAttribute(iface: *mut IHTMLStyle, strAttributeName: BSTR, lFlags: LONG, pfSuccess: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    let mut style_entry: *const style_tbl_entry_t;
    let mut name_str: nsAString = core::mem::zeroed();
    let mut ret_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    TRACE!("(%p)->(%s %08x %p)\n", This, debugstr_w(strAttributeName as *const WCHAR), lFlags, pfSuccess);

    style_entry = lookup_style_tbl(strAttributeName as *const WCHAR);
    if style_entry.is_null() {
        let mut dispid: DISPID = 0;
        let mut i: usize;

        hres = IDispatchEx_GetDispID(&raw mut (*This).dispex.IDispatchEx_iface, strAttributeName,
                (if lFlags & 1 != 0 { fdexNameCaseSensitive } else { fdexNameCaseInsensitive }) as DWORD, &raw mut dispid);
        if hres != S_OK {
            *pfSuccess = VARIANT_FALSE;
            return S_OK;
        }

        i = 0;
        while i < (core::mem::size_of::<[style_tbl_entry_t; 85]>() / core::mem::size_of::<style_tbl_entry_t>()) {
            if dispid == style_tbl[i].dispid {
                break;
            }
            i += 1;
        }

        if i == (core::mem::size_of::<[style_tbl_entry_t; 85]>() / core::mem::size_of::<style_tbl_entry_t>()) {
            return remove_attribute(&raw mut (*This).dispex, dispid, pfSuccess);
        }
        style_entry = (&raw const style_tbl as *const style_tbl_entry_t).add(i);
    }

    /* filter property is a special case */
    if (*style_entry).dispid == DISPID_IHTMLSTYLE_FILTER {
        *pfSuccess = if !(*(*This).elem).filter.is_null() && *(*(*This).elem).filter != 0 {
            VARIANT_TRUE
        } else {
            VARIANT_FALSE
        };
        heap_free((*(*This).elem).filter as *mut core::ffi::c_void);
        (*(*This).elem).filter = core::ptr::null_mut();
        update_filter(This);
        return S_OK;
    }

    nsAString_InitDepend(&raw mut name_str, (*style_entry).name as *const PRUnichar);
    nsAString_Init(&raw mut ret_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMCSSStyleDeclaration_RemoveProperty((*This).nsstyle, &raw mut name_str, &raw mut ret_str);
    if NS_SUCCEEDED(nsres) {
        let mut ret: *const PRUnichar = core::ptr::null::<PRUnichar>();
        nsAString_GetData(&raw mut ret_str, &raw mut ret);
        *pfSuccess = if *ret != 0 {
            VARIANT_TRUE
        } else {
            VARIANT_FALSE
        };
    } else {
        ERR!("RemoveProperty failed: %08x\n", nsres);
    }
    nsAString_Finish(&raw mut name_str);
    nsAString_Finish(&raw mut ret_str);
    return if NS_SUCCEEDED(nsres) { S_OK } else { E_FAIL };
}

unsafe extern "system" fn HTMLStyle_toString(iface: *mut IHTMLStyle, String: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyle = impl_from_IHTMLStyle(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn HTMLStyle_get_dispid(dispex: *mut DispatchEx, name: BSTR, flags: DWORD, dispid: *mut DISPID) -> HRESULT {
    let mut style_entry: *const style_tbl_entry_t = core::ptr::null::<style_tbl_entry_t>();

    style_entry = lookup_style_tbl(name as *const WCHAR) as *const style_tbl_entry_t;
    if !style_entry.is_null() {
        *dispid = (*style_entry).dispid;
        return S_OK;
    }

    return DISP_E_UNKNOWNNAME;
}

unsafe extern "C" fn get_style_from_elem(
    mut elem: *mut HTMLElement,
    mut ret: *mut *mut nsIDOMCSSStyleDeclaration,
) -> HRESULT {
    let mut nselemstyle: *mut nsIDOMElementCSSInlineStyle = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if (*elem).nselem.is_null() {
        return E_NOTIMPL;
    }

    nsres = nsIDOMHTMLElement_QueryInterface(
        (*elem).nselem,
        core::ptr::addr_of!(IID_nsIDOMElementCSSInlineStyle),
        core::ptr::addr_of_mut!(nselemstyle) as *mut *mut core::ffi::c_void,
    );
    assert(nsres == NS_OK);

    nsres = nsIDOMElementCSSInlineStyle_GetStyle(nselemstyle, ret);
    nsIDOMElementCSSInlineStyle_Release(nselemstyle);
    if NS_FAILED(nsres) {
        ERR!("GetStyle failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLStyle_Create(elem: *mut HTMLElement, ret: *mut *mut HTMLStyle) -> HRESULT {
    let mut nsstyle: *mut nsIDOMCSSStyleDeclaration = core::ptr::null_mut();
    let mut style: *mut HTMLStyle = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_style_from_elem(elem, core::ptr::addr_of_mut!(nsstyle));
    if hres < 0 {
        return hres;
    }

    style = heap_alloc_zero(core::mem::size_of::<HTMLStyle>() as usize) as *mut HTMLStyle;
    if style.is_null() {
        nsIDOMCSSStyleDeclaration_Release(nsstyle);
        return E_OUTOFMEMORY;
    }

    (*style).IHTMLStyle_iface.lpVtbl = core::ptr::addr_of!(HTMLStyleVtbl) as *mut _;
    (*style).ref_ = 1;
    (*style).nsstyle = nsstyle;
    (*style).elem = elem;
    HTMLStyle2_Init(style);
    HTMLStyle3_Init(style);

    nsIDOMCSSStyleDeclaration_AddRef(nsstyle);

    init_dispex(
        core::ptr::addr_of_mut!((*style).dispex),
        core::ptr::addr_of_mut!((*style).IHTMLStyle_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLStyle_dispex),
    );

    *ret = style;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_elem_style(elem: *mut HTMLElement, styleid: styleid_t, ret: *mut BSTR) -> HRESULT {
    let mut style: *mut nsIDOMCSSStyleDeclaration = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_style_from_elem(elem, core::ptr::addr_of_mut!(style));
    if hres < 0 {
        return hres;
    }

    hres = get_nsstyle_attr(style, styleid, ret, 0);
    nsIDOMCSSStyleDeclaration_Release(style);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn set_elem_style(elem: *mut HTMLElement, styleid: styleid_t, val: *const WCHAR) -> HRESULT {
    let mut style: *mut nsIDOMCSSStyleDeclaration = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_style_from_elem(elem, core::ptr::addr_of_mut!(style));
    if hres < 0 {
        return hres;
    }

    hres = set_nsstyle_attr(style, styleid, val, 0);
    nsIDOMCSSStyleDeclaration_Release(style);
    return hres;
}

// COM vtable tables — generated from htmlstyle.c by vtbl_gen.py
/// htmlstyle.c:2939 `static const IHTMLStyleVtbl HTMLStyleVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyleVtbl: IHTMLStyleVtbl = IHTMLStyleVtbl {
    QueryInterface: Some(HTMLStyle_QueryInterface),
    AddRef: Some(HTMLStyle_AddRef),
    Release: Some(HTMLStyle_Release),
    GetTypeInfoCount: Some(HTMLStyle_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyle_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyle_GetIDsOfNames),
    Invoke: Some(HTMLStyle_Invoke),
    put_fontFamily: Some(HTMLStyle_put_fontFamily),
    get_fontFamily: Some(HTMLStyle_get_fontFamily),
    put_fontStyle: Some(HTMLStyle_put_fontStyle),
    get_fontStyle: Some(HTMLStyle_get_fontStyle),
    put_fontVariant: Some(HTMLStyle_put_fontVariant),
    get_fontVariant: Some(HTMLStyle_get_fontVariant),
    put_fontWeight: Some(HTMLStyle_put_fontWeight),
    get_fontWeight: Some(HTMLStyle_get_fontWeight),
    put_fontSize: Some(HTMLStyle_put_fontSize),
    get_fontSize: Some(HTMLStyle_get_fontSize),
    put_font: Some(HTMLStyle_put_font),
    get_font: Some(HTMLStyle_get_font),
    put_color: Some(HTMLStyle_put_color),
    get_color: Some(HTMLStyle_get_color),
    put_background: Some(HTMLStyle_put_background),
    get_background: Some(HTMLStyle_get_background),
    put_backgroundColor: Some(HTMLStyle_put_backgroundColor),
    get_backgroundColor: Some(HTMLStyle_get_backgroundColor),
    put_backgroundImage: Some(HTMLStyle_put_backgroundImage),
    get_backgroundImage: Some(HTMLStyle_get_backgroundImage),
    put_backgroundRepeat: Some(HTMLStyle_put_backgroundRepeat),
    get_backgroundRepeat: Some(HTMLStyle_get_backgroundRepeat),
    put_backgroundAttachment: Some(HTMLStyle_put_backgroundAttachment),
    get_backgroundAttachment: Some(HTMLStyle_get_backgroundAttachment),
    put_backgroundPosition: Some(HTMLStyle_put_backgroundPosition),
    get_backgroundPosition: Some(HTMLStyle_get_backgroundPosition),
    put_backgroundPositionX: Some(HTMLStyle_put_backgroundPositionX),
    get_backgroundPositionX: Some(HTMLStyle_get_backgroundPositionX),
    put_backgroundPositionY: Some(HTMLStyle_put_backgroundPositionY),
    get_backgroundPositionY: Some(HTMLStyle_get_backgroundPositionY),
    put_wordSpacing: Some(HTMLStyle_put_wordSpacing),
    get_wordSpacing: Some(HTMLStyle_get_wordSpacing),
    put_letterSpacing: Some(HTMLStyle_put_letterSpacing),
    get_letterSpacing: Some(HTMLStyle_get_letterSpacing),
    put_textDecoration: Some(HTMLStyle_put_textDecoration),
    get_textDecoration: Some(HTMLStyle_get_textDecoration),
    put_textDecorationNone: Some(HTMLStyle_put_textDecorationNone),
    get_textDecorationNone: Some(HTMLStyle_get_textDecorationNone),
    put_textDecorationUnderline: Some(HTMLStyle_put_textDecorationUnderline),
    get_textDecorationUnderline: Some(HTMLStyle_get_textDecorationUnderline),
    put_textDecorationOverline: Some(HTMLStyle_put_textDecorationOverline),
    get_textDecorationOverline: Some(HTMLStyle_get_textDecorationOverline),
    put_textDecorationLineThrough: Some(HTMLStyle_put_textDecorationLineThrough),
    get_textDecorationLineThrough: Some(HTMLStyle_get_textDecorationLineThrough),
    put_textDecorationBlink: Some(HTMLStyle_put_textDecorationBlink),
    get_textDecorationBlink: Some(HTMLStyle_get_textDecorationBlink),
    put_verticalAlign: Some(HTMLStyle_put_verticalAlign),
    get_verticalAlign: Some(HTMLStyle_get_verticalAlign),
    put_textTransform: Some(HTMLStyle_put_textTransform),
    get_textTransform: Some(HTMLStyle_get_textTransform),
    put_textAlign: Some(HTMLStyle_put_textAlign),
    get_textAlign: Some(HTMLStyle_get_textAlign),
    put_textIndent: Some(HTMLStyle_put_textIndent),
    get_textIndent: Some(HTMLStyle_get_textIndent),
    put_lineHeight: Some(HTMLStyle_put_lineHeight),
    get_lineHeight: Some(HTMLStyle_get_lineHeight),
    put_marginTop: Some(HTMLStyle_put_marginTop),
    get_marginTop: Some(HTMLStyle_get_marginTop),
    put_marginRight: Some(HTMLStyle_put_marginRight),
    get_marginRight: Some(HTMLStyle_get_marginRight),
    put_marginBottom: Some(HTMLStyle_put_marginBottom),
    get_marginBottom: Some(HTMLStyle_get_marginBottom),
    put_marginLeft: Some(HTMLStyle_put_marginLeft),
    get_marginLeft: Some(HTMLStyle_get_marginLeft),
    put_margin: Some(HTMLStyle_put_margin),
    get_margin: Some(HTMLStyle_get_margin),
    put_paddingTop: Some(HTMLStyle_put_paddingTop),
    get_paddingTop: Some(HTMLStyle_get_paddingTop),
    put_paddingRight: Some(HTMLStyle_put_paddingRight),
    get_paddingRight: Some(HTMLStyle_get_paddingRight),
    put_paddingBottom: Some(HTMLStyle_put_paddingBottom),
    get_paddingBottom: Some(HTMLStyle_get_paddingBottom),
    put_paddingLeft: Some(HTMLStyle_put_paddingLeft),
    get_paddingLeft: Some(HTMLStyle_get_paddingLeft),
    put_padding: Some(HTMLStyle_put_padding),
    get_padding: Some(HTMLStyle_get_padding),
    put_border: Some(HTMLStyle_put_border),
    get_border: Some(HTMLStyle_get_border),
    put_borderTop: Some(HTMLStyle_put_borderTop),
    get_borderTop: Some(HTMLStyle_get_borderTop),
    put_borderRight: Some(HTMLStyle_put_borderRight),
    get_borderRight: Some(HTMLStyle_get_borderRight),
    put_borderBottom: Some(HTMLStyle_put_borderBottom),
    get_borderBottom: Some(HTMLStyle_get_borderBottom),
    put_borderLeft: Some(HTMLStyle_put_borderLeft),
    get_borderLeft: Some(HTMLStyle_get_borderLeft),
    put_borderColor: Some(HTMLStyle_put_borderColor),
    get_borderColor: Some(HTMLStyle_get_borderColor),
    put_borderTopColor: Some(HTMLStyle_put_borderTopColor),
    get_borderTopColor: Some(HTMLStyle_get_borderTopColor),
    put_borderRightColor: Some(HTMLStyle_put_borderRightColor),
    get_borderRightColor: Some(HTMLStyle_get_borderRightColor),
    put_borderBottomColor: Some(HTMLStyle_put_borderBottomColor),
    get_borderBottomColor: Some(HTMLStyle_get_borderBottomColor),
    put_borderLeftColor: Some(HTMLStyle_put_borderLeftColor),
    get_borderLeftColor: Some(HTMLStyle_get_borderLeftColor),
    put_borderWidth: Some(HTMLStyle_put_borderWidth),
    get_borderWidth: Some(HTMLStyle_get_borderWidth),
    put_borderTopWidth: Some(HTMLStyle_put_borderTopWidth),
    get_borderTopWidth: Some(HTMLStyle_get_borderTopWidth),
    put_borderRightWidth: Some(HTMLStyle_put_borderRightWidth),
    get_borderRightWidth: Some(HTMLStyle_get_borderRightWidth),
    put_borderBottomWidth: Some(HTMLStyle_put_borderBottomWidth),
    get_borderBottomWidth: Some(HTMLStyle_get_borderBottomWidth),
    put_borderLeftWidth: Some(HTMLStyle_put_borderLeftWidth),
    get_borderLeftWidth: Some(HTMLStyle_get_borderLeftWidth),
    put_borderStyle: Some(HTMLStyle_put_borderStyle),
    get_borderStyle: Some(HTMLStyle_get_borderStyle),
    put_borderTopStyle: Some(HTMLStyle_put_borderTopStyle),
    get_borderTopStyle: Some(HTMLStyle_get_borderTopStyle),
    put_borderRightStyle: Some(HTMLStyle_put_borderRightStyle),
    get_borderRightStyle: Some(HTMLStyle_get_borderRightStyle),
    put_borderBottomStyle: Some(HTMLStyle_put_borderBottomStyle),
    get_borderBottomStyle: Some(HTMLStyle_get_borderBottomStyle),
    put_borderLeftStyle: Some(HTMLStyle_put_borderLeftStyle),
    get_borderLeftStyle: Some(HTMLStyle_get_borderLeftStyle),
    put_width: Some(HTMLStyle_put_width),
    get_width: Some(HTMLStyle_get_width),
    put_height: Some(HTMLStyle_put_height),
    get_height: Some(HTMLStyle_get_height),
    put_styleFloat: Some(HTMLStyle_put_styleFloat),
    get_styleFloat: Some(HTMLStyle_get_styleFloat),
    put_clear: Some(HTMLStyle_put_clear),
    get_clear: Some(HTMLStyle_get_clear),
    put_display: Some(HTMLStyle_put_display),
    get_display: Some(HTMLStyle_get_display),
    put_visibility: Some(HTMLStyle_put_visibility),
    get_visibility: Some(HTMLStyle_get_visibility),
    put_listStyleType: Some(HTMLStyle_put_listStyleType),
    get_listStyleType: Some(HTMLStyle_get_listStyleType),
    put_listStylePosition: Some(HTMLStyle_put_listStylePosition),
    get_listStylePosition: Some(HTMLStyle_get_listStylePosition),
    put_listStyleImage: Some(HTMLStyle_put_listStyleImage),
    get_listStyleImage: Some(HTMLStyle_get_listStyleImage),
    put_listStyle: Some(HTMLStyle_put_listStyle),
    get_listStyle: Some(HTMLStyle_get_listStyle),
    put_whiteSpace: Some(HTMLStyle_put_whiteSpace),
    get_whiteSpace: Some(HTMLStyle_get_whiteSpace),
    put_top: Some(HTMLStyle_put_top),
    get_top: Some(HTMLStyle_get_top),
    put_left: Some(HTMLStyle_put_left),
    get_left: Some(HTMLStyle_get_left),
    get_position: Some(HTMLStyle_get_position),
    put_zIndex: Some(HTMLStyle_put_zIndex),
    get_zIndex: Some(HTMLStyle_get_zIndex),
    put_overflow: Some(HTMLStyle_put_overflow),
    get_overflow: Some(HTMLStyle_get_overflow),
    put_pageBreakBefore: Some(HTMLStyle_put_pageBreakBefore),
    get_pageBreakBefore: Some(HTMLStyle_get_pageBreakBefore),
    put_pageBreakAfter: Some(HTMLStyle_put_pageBreakAfter),
    get_pageBreakAfter: Some(HTMLStyle_get_pageBreakAfter),
    put_cssText: Some(HTMLStyle_put_cssText),
    get_cssText: Some(HTMLStyle_get_cssText),
    put_pixelTop: Some(HTMLStyle_put_pixelTop),
    get_pixelTop: Some(HTMLStyle_get_pixelTop),
    put_pixelLeft: Some(HTMLStyle_put_pixelLeft),
    get_pixelLeft: Some(HTMLStyle_get_pixelLeft),
    put_pixelWidth: Some(HTMLStyle_put_pixelWidth),
    get_pixelWidth: Some(HTMLStyle_get_pixelWidth),
    put_pixelHeight: Some(HTMLStyle_put_pixelHeight),
    get_pixelHeight: Some(HTMLStyle_get_pixelHeight),
    put_posTop: Some(HTMLStyle_put_posTop),
    get_posTop: Some(HTMLStyle_get_posTop),
    put_posLeft: Some(HTMLStyle_put_posLeft),
    get_posLeft: Some(HTMLStyle_get_posLeft),
    put_posWidth: Some(HTMLStyle_put_posWidth),
    get_posWidth: Some(HTMLStyle_get_posWidth),
    put_posHeight: Some(HTMLStyle_put_posHeight),
    get_posHeight: Some(HTMLStyle_get_posHeight),
    put_cursor: Some(HTMLStyle_put_cursor),
    get_cursor: Some(HTMLStyle_get_cursor),
    put_clip: Some(HTMLStyle_put_clip),
    get_clip: Some(HTMLStyle_get_clip),
    put_filter: Some(HTMLStyle_put_filter),
    get_filter: Some(HTMLStyle_get_filter),
    setAttribute: Some(HTMLStyle_setAttribute),
    getAttribute: Some(HTMLStyle_getAttribute),
    removeAttribute: Some(HTMLStyle_removeAttribute),
    toString: Some(HTMLStyle_toString),
};
