use crate::mshtml::nsevents::add_nsevent_listener;
use crate::mshtml::nsevents::detach_nsevent;
use crate::mshtml::dispex::dispex_get_dprop_ref;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::get_dispids;
use crate::mshtml::htmlelem::get_elem_attr_value;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::nsevents::init_nsevents;
use crate::mshtml::dispex::release_dispex;
use crate::mshtml::nsevents::release_nsevents;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut abortW: [WCHAR; 6] = [
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onabortW: [WCHAR; 8] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut beforeunloadW: [WCHAR; 13] = [
    'b' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onbeforeunloadW: [WCHAR; 15] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut blurW: [WCHAR; 5] = [
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onblurW: [WCHAR; 7] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut changeW: [WCHAR; 7] = [
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onchangeW: [WCHAR; 9] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut clickW: [WCHAR; 6] = [
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onclickW: [WCHAR; 8] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut contextmenuW: [WCHAR; 12] = [
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut oncontextmenuW: [WCHAR; 14] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut dataavailableW: [WCHAR; 14] = [
    'd' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut ondataavailableW: [WCHAR; 16] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut dblclickW: [WCHAR; 9] = [
    'd' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut ondblclickW: [WCHAR; 11] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut dragW: [WCHAR; 5] = [
    'd' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut ondragW: [WCHAR; 7] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut dragstartW: [WCHAR; 10] = [
    'd' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut ondragstartW: [WCHAR; 12] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut errorW: [WCHAR; 6] = [
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onerrorW: [WCHAR; 8] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut focusW: [WCHAR; 6] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onfocusW: [WCHAR; 8] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut focusinW: [WCHAR; 8] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onfocusinW: [WCHAR; 10] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut helpW: [WCHAR; 5] = [
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onhelpW: [WCHAR; 7] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut keydownW: [WCHAR; 8] = [
    'k' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onkeydownW: [WCHAR; 10] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut keypressW: [WCHAR; 9] = [
    'k' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onkeypressW: [WCHAR; 11] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut keyupW: [WCHAR; 6] = [
    'k' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onkeyupW: [WCHAR; 8] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut loadW: [WCHAR; 5] = [
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onloadW: [WCHAR; 7] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut mousedownW: [WCHAR; 10] = [
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onmousedownW: [WCHAR; 12] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut mousemoveW: [WCHAR; 10] = [
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onmousemoveW: [WCHAR; 12] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut mouseoutW: [WCHAR; 9] = [
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onmouseoutW: [WCHAR; 11] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut mouseoverW: [WCHAR; 10] = [
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onmouseoverW: [WCHAR; 12] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut mouseupW: [WCHAR; 8] = [
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onmouseupW: [WCHAR; 10] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut mousewheelW: [WCHAR; 11] = [
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onmousewheelW: [WCHAR; 13] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut pasteW: [WCHAR; 6] = [
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onpasteW: [WCHAR; 8] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut readystatechangeW: [WCHAR; 17] = [
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onreadystatechangeW: [WCHAR; 19] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut resizeW: [WCHAR; 7] = [
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onresizeW: [WCHAR; 9] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut scrollW: [WCHAR; 7] = [
    's' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onscrollW: [WCHAR; 9] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut selectstartW: [WCHAR; 12] = [
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onselectstartW: [WCHAR; 14] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut submitW: [WCHAR; 7] = [
    's' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onsubmitW: [WCHAR; 9] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut HTMLEventsW: [WCHAR; 11] = [
    'H' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut KeyboardEventW: [WCHAR; 14] = [
    'K' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut MouseEventW: [WCHAR; 11] = [
    'M' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut event_types: [*const WCHAR; 4] = unsafe {
    [
        ::core::ptr::null::<WCHAR>(),
        &raw const HTMLEventsW as *const WCHAR,
        &raw const KeyboardEventW as *const WCHAR,
        &raw const MouseEventW as *const WCHAR,
    ]
};

static mut event_info: [event_info_t; 30] = [
        event_info_t {
            name: &raw const abortW as LPCWSTR,
            attr_name: &raw const onabortW as LPCWSTR,
            type_0: EVENTT_NONE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONABORT,
            flags: EVENT_BIND_TO_BODY as DWORD,
        },
        event_info_t {
            name: &raw const beforeunloadW as LPCWSTR,
            attr_name: &raw const onbeforeunloadW as LPCWSTR,
            type_0: EVENTT_NONE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONBEFOREUNLOAD,
            flags: (EVENT_DEFAULTLISTENER | EVENT_FORWARDBODY) as DWORD,
        },
        event_info_t {
            name: &raw const blurW as LPCWSTR,
            attr_name: &raw const onblurW as LPCWSTR,
            type_0: EVENTT_HTML as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONBLUR as DISPID,
            flags: EVENT_DEFAULTLISTENER as DWORD,
        },
        event_info_t {
            name: &raw const changeW as LPCWSTR,
            attr_name: &raw const onchangeW as LPCWSTR,
            type_0: EVENTT_HTML as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONCHANGE,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE) as DWORD,
        },
        event_info_t {
            name: &raw const clickW as LPCWSTR,
            attr_name: &raw const onclickW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONCLICK,
            flags: (EVENT_DEFAULTLISTENER
                | EVENT_BUBBLE
                | EVENT_CANCELABLE
                | EVENT_HASDEFAULTHANDLERS) as DWORD,
        },
        event_info_t {
            name: &raw const contextmenuW as LPCWSTR,
            attr_name: &raw const oncontextmenuW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONCONTEXTMENU,
            flags: (EVENT_BUBBLE | EVENT_CANCELABLE) as DWORD,
        },
        event_info_t {
            name: &raw const dataavailableW as LPCWSTR,
            attr_name: &raw const ondataavailableW as LPCWSTR,
            type_0: EVENTT_NONE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONDATAAVAILABLE as DISPID,
            flags: EVENT_BUBBLE as DWORD,
        },
        event_info_t {
            name: &raw const dblclickW as LPCWSTR,
            attr_name: &raw const ondblclickW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONDBLCLICK,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE | EVENT_CANCELABLE) as DWORD,
        },
        event_info_t {
            name: &raw const dragW as LPCWSTR,
            attr_name: &raw const ondragW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONDRAG as DISPID,
            flags: EVENT_CANCELABLE as DWORD,
        },
        event_info_t {
            name: &raw const dragstartW as LPCWSTR,
            attr_name: &raw const ondragstartW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONDRAGSTART as DISPID,
            flags: EVENT_CANCELABLE as DWORD,
        },
        event_info_t {
            name: &raw const errorW as LPCWSTR,
            attr_name: &raw const onerrorW as LPCWSTR,
            type_0: EVENTT_NONE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONERROR,
            flags: EVENT_BIND_TO_BODY as DWORD,
        },
        event_info_t {
            name: &raw const focusW as LPCWSTR,
            attr_name: &raw const onfocusW as LPCWSTR,
            type_0: EVENTT_HTML as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONFOCUS as DISPID,
            flags: EVENT_DEFAULTLISTENER as DWORD,
        },
        event_info_t {
            name: &raw const focusinW as LPCWSTR,
            attr_name: &raw const onfocusinW as LPCWSTR,
            type_0: EVENTT_HTML as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONFOCUSIN,
            flags: EVENT_BUBBLE as DWORD,
        },
        event_info_t {
            name: &raw const helpW as LPCWSTR,
            attr_name: &raw const onhelpW as LPCWSTR,
            type_0: EVENTT_KEY as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONHELP as DISPID,
            flags: (EVENT_BUBBLE | EVENT_CANCELABLE) as DWORD,
        },
        event_info_t {
            name: &raw const keydownW as LPCWSTR,
            attr_name: &raw const onkeydownW as LPCWSTR,
            type_0: EVENTT_KEY as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONKEYDOWN,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE | EVENT_HASDEFAULTHANDLERS) as DWORD,
        },
        event_info_t {
            name: &raw const keypressW as LPCWSTR,
            attr_name: &raw const onkeypressW as LPCWSTR,
            type_0: EVENTT_KEY as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONKEYPRESS,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE) as DWORD,
        },
        event_info_t {
            name: &raw const keyupW as LPCWSTR,
            attr_name: &raw const onkeyupW as LPCWSTR,
            type_0: EVENTT_KEY as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONKEYUP,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE) as DWORD,
        },
        event_info_t {
            name: &raw const loadW as LPCWSTR,
            attr_name: &raw const onloadW as LPCWSTR,
            type_0: EVENTT_HTML as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONLOAD,
            flags: EVENT_BIND_TO_BODY as DWORD,
        },
        event_info_t {
            name: &raw const mousedownW as LPCWSTR,
            attr_name: &raw const onmousedownW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONMOUSEDOWN,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE | EVENT_CANCELABLE) as DWORD,
        },
        event_info_t {
            name: &raw const mousemoveW as LPCWSTR,
            attr_name: &raw const onmousemoveW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONMOUSEMOVE,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE) as DWORD,
        },
        event_info_t {
            name: &raw const mouseoutW as LPCWSTR,
            attr_name: &raw const onmouseoutW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONMOUSEOUT as DISPID,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE) as DWORD,
        },
        event_info_t {
            name: &raw const mouseoverW as LPCWSTR,
            attr_name: &raw const onmouseoverW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONMOUSEOVER as DISPID,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE) as DWORD,
        },
        event_info_t {
            name: &raw const mouseupW as LPCWSTR,
            attr_name: &raw const onmouseupW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONMOUSEUP,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE) as DWORD,
        },
        event_info_t {
            name: &raw const mousewheelW as LPCWSTR,
            attr_name: &raw const onmousewheelW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONMOUSEWHEEL,
            flags: 0 as DWORD,
        },
        event_info_t {
            name: &raw const pasteW as LPCWSTR,
            attr_name: &raw const onpasteW as LPCWSTR,
            type_0: EVENTT_NONE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONPASTE as DISPID,
            flags: EVENT_CANCELABLE as DWORD,
        },
        event_info_t {
            name: &raw const readystatechangeW as LPCWSTR,
            attr_name: &raw const onreadystatechangeW as LPCWSTR,
            type_0: EVENTT_NONE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONREADYSTATECHANGE,
            flags: 0 as DWORD,
        },
        event_info_t {
            name: &raw const resizeW as LPCWSTR,
            attr_name: &raw const onresizeW as LPCWSTR,
            type_0: EVENTT_NONE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONRESIZE,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE) as DWORD,
        },
        event_info_t {
            name: &raw const scrollW as LPCWSTR,
            attr_name: &raw const onscrollW as LPCWSTR,
            type_0: EVENTT_HTML as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONSCROLL,
            flags: (EVENT_DEFAULTLISTENER | EVENT_BUBBLE) as DWORD,
        },
        event_info_t {
            name: &raw const selectstartW as LPCWSTR,
            attr_name: &raw const onselectstartW as LPCWSTR,
            type_0: EVENTT_MOUSE as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONSELECTSTART as DISPID,
            flags: EVENT_CANCELABLE as DWORD,
        },
        event_info_t {
            name: &raw const submitW as LPCWSTR,
            attr_name: &raw const onsubmitW as LPCWSTR,
            type_0: EVENTT_HTML as ::core::ffi::c_int as DWORD,
            dispid: DISPID_EVMETH_ONSUBMIT,
            flags: (EVENT_DEFAULTLISTENER
                | EVENT_BUBBLE
                | EVENT_CANCELABLE
                | EVENT_HASDEFAULTHANDLERS) as DWORD,
        },
    ];

static mut HTMLEventObj_iface_tids: [tid_t; 2] = [IHTMLEventObj_tid, NULL_tid];

static mut HTMLEventObj_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispCEventObj_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLEventObj_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct handler_vector_t {
    pub handler_prop: *mut IDispatch,
    pub handler_cnt: DWORD,
    pub handlers: [*mut IDispatch; 0],
}
pub type Phandler_vector_t = *mut handler_vector_t;

#[repr(C)]
pub struct event_target_t {
    pub event_table: [*mut handler_vector_t; EVENTID_LAST as usize],
}

pub const EVENTT_NONE: i32 = 0;
pub const EVENTT_HTML: i32 = 1;
pub const EVENTT_KEY: i32 = 2;
pub const EVENTT_MOUSE: i32 = 3;

#[repr(C)]
pub struct event_info_t {
    pub name: LPCWSTR,
    pub attr_name: LPCWSTR,
    pub r#type: DWORD,
    pub dispid: DISPID,
    pub flags: DWORD,
}

pub const EVENT_DEFAULTLISTENER: u32 = 0x0001;
pub const EVENT_BUBBLE: u32 = 0x0002;
pub const EVENT_FORWARDBODY: u32 = 0x0004;
pub const EVENT_BIND_TO_BODY: u32 = 0x0008;
pub const EVENT_CANCELABLE: u32 = 0x0010;
pub const EVENT_HASDEFAULTHANDLERS: u32 = 0x0020;

#[repr(C)]
pub struct HTMLEventObj {
    pub dispex: DispatchEx,
    pub IHTMLEventObj_iface: IHTMLEventObj,
    pub r#ref: LONG,
    pub target: *mut HTMLDOMNode,
    pub r#type: *const event_info_t,
    pub nsevent: *mut nsIDOMEvent,
    pub return_value: VARIANT,
    pub prevent_default: BOOL,
    pub cancel_bubble: BOOL,
}
#[no_mangle]
pub unsafe extern "C" fn str_to_eid(str: LPCWSTR) -> eventid_t {
    let mut i: i32 = 0;
    i = 0;
    while (i as usize)
        < (core::mem::size_of_val(&event_info)
            / core::mem::size_of_val(&event_info[0 as usize]))
    {
        if strcmpW(event_info[i as usize].name, str) == 0 {
            return i as eventid_t;
        }
        i += 1;
    }
    ERR!("unknown type %s\n", debugstr_w(str));
    return EVENTID_LAST as eventid_t;
}

unsafe extern "C" fn attr_to_eid(str: LPCWSTR) -> eventid_t {
    let mut i: ::core::ffi::c_int = 0;
    while (i as usize)
        < (core::mem::size_of::<[event_info_t; 30]>()
            / core::mem::size_of_val(&event_info[0]))
    {
        if strcmpW(event_info[i as usize].attr_name, str) == 0 {
            return i as eventid_t;
        }
        i += 1;
    }

    return EVENTID_LAST;
}

unsafe extern "C" fn impl_from_IHTMLEventObj(
    iface: *mut IHTMLEventObj,
) -> *mut HTMLEventObj {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLEventObj, IHTMLEventObj_iface)) as *mut HTMLEventObj
}

unsafe extern "system" fn HTMLEventObj_QueryInterface(
    iface: *mut IHTMLEventObj,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLEventObj_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLEventObj, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLEventObj_iface as *mut ::core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!(
            "(%p)->(%s %p)\n",
            This,
            debugstr_mshtml_guid(riid),
            ppv
        );
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLEventObj_AddRef(iface: *mut IHTMLEventObj) -> ULONG {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLEventObj_Release(iface: *mut IHTMLEventObj) -> ULONG {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        if !(*This).target.is_null() {
            IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*(*This).target).IHTMLDOMNode_iface));
        }
        if !(*This).nsevent.is_null() {
            nsIDOMEvent_Release((*This).nsevent);
        }
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLEventObj_GetTypeInfoCount(iface: *mut IHTMLEventObj, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLEventObj_GetTypeInfo(iface: *mut IHTMLEventObj, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLEventObj_GetIDsOfNames(
    iface: *mut IHTMLEventObj,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLEventObj_Invoke(
    iface: *mut IHTMLEventObj,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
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

unsafe extern "system" fn HTMLEventObj_get_srcElement(iface: *mut IHTMLEventObj, p: *mut *mut IHTMLElement) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    *p = core::ptr::null_mut();
    if !(*This).target.is_null() {
        IHTMLDOMNode_QueryInterface(
            core::ptr::addr_of_mut!((*(*This).target).IHTMLDOMNode_iface),
            core::ptr::addr_of!(IID_IHTMLElement),
            p as *mut *mut core::ffi::c_void,
        );
    }
    return S_OK;
}
unsafe extern "system" fn HTMLEventObj_get_altKey(
    mut iface: *mut IHTMLEventObj,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut ret: cpp_bool = FALSE as cpp_bool;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlevent.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLEventObj_get_altKey\0" as *const u8 as *const ::core::ffi::c_char,
            360 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if !(*This).nsevent.is_null() {
        let mut key_event: *mut nsIDOMKeyEvent = ::core::ptr::null_mut::<nsIDOMKeyEvent>();
        let mut nsres: nsresult = 0;
        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            &raw const IID_nsIDOMKeyEvent,
            &raw mut key_event as *mut *mut ::core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) {
            nsIDOMKeyEvent_GetAltKey(key_event, &raw mut ret);
            nsIDOMKeyEvent_Release(key_event);
        } else {
            let mut mouse_event: *mut nsIDOMMouseEvent =
                ::core::ptr::null_mut::<nsIDOMMouseEvent>();
            nsres = nsIDOMEvent_QueryInterface(
                (*This).nsevent,
                &raw const IID_nsIDOMMouseEvent,
                &raw mut mouse_event as *mut *mut ::core::ffi::c_void,
            );
            if NS_SUCCEEDED(nsres) {
                nsIDOMMouseEvent_GetAltKey(mouse_event, &raw mut ret);
                nsIDOMMouseEvent_Release(mouse_event);
            }
        }
    }
    *p = (if ret as ::core::ffi::c_int != 0 {
        VARIANT_TRUE as ::core::ffi::c_int
    } else {
        VARIANT_FALSE as ::core::ffi::c_int
    }) as VARIANT_BOOL;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_ctrlKey(iface: *mut IHTMLEventObj, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut ret: cpp_bool = FALSE;

    if !(*This).nsevent.is_null() {
        let mut key_event: *mut nsIDOMKeyEvent = core::ptr::null_mut();
        let mut nsres: nsresult;

        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            core::ptr::addr_of!(IID_nsIDOMKeyEvent),
            core::ptr::addr_of_mut!(key_event) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) {
            nsIDOMKeyEvent_GetCtrlKey(key_event, core::ptr::addr_of_mut!(ret));
            nsIDOMKeyEvent_Release(key_event);
        } else {
            let mut mouse_event: *mut nsIDOMMouseEvent = core::ptr::null_mut();

            nsres = nsIDOMEvent_QueryInterface(
                (*This).nsevent,
                core::ptr::addr_of!(IID_nsIDOMMouseEvent),
                core::ptr::addr_of_mut!(mouse_event) as *mut *mut core::ffi::c_void,
            );
            if NS_SUCCEEDED(nsres) {
                nsIDOMMouseEvent_GetCtrlKey(mouse_event, core::ptr::addr_of_mut!(ret));
                nsIDOMMouseEvent_Release(mouse_event);
            }
        }
    }

    *p = if ret != 0 {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    } as VARIANT_BOOL;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_shiftKey(iface: *mut IHTMLEventObj, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut ret: cpp_bool = FALSE as cpp_bool;

    if !(*This).nsevent.is_null() {
        let mut key_event: *mut nsIDOMKeyEvent = core::ptr::null_mut::<nsIDOMKeyEvent>();
        let mut nsres: nsresult = 0;

        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            &raw const IID_nsIDOMKeyEvent,
            &raw mut key_event as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) {
            nsIDOMKeyEvent_GetShiftKey(key_event, &raw mut ret);
            nsIDOMKeyEvent_Release(key_event);
        } else {
            let mut mouse_event: *mut nsIDOMMouseEvent = core::ptr::null_mut::<nsIDOMMouseEvent>();

            nsres = nsIDOMEvent_QueryInterface(
                (*This).nsevent,
                &raw const IID_nsIDOMMouseEvent,
                &raw mut mouse_event as *mut *mut core::ffi::c_void,
            );
            if NS_SUCCEEDED(nsres) {
                nsIDOMMouseEvent_GetShiftKey(mouse_event, &raw mut ret);
                nsIDOMMouseEvent_Release(mouse_event);
            }
        }
    }

    *p = (if ret as core::ffi::c_int != 0 {
        VARIANT_TRUE as core::ffi::c_int
    } else {
        VARIANT_FALSE as core::ffi::c_int
    }) as VARIANT_BOOL;
    return S_OK as HRESULT;
}

unsafe extern "system" fn HTMLEventObj_put_returnValue(iface: *mut IHTMLEventObj, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    if V_VT(core::ptr::addr_of_mut!(v)) != VT_BOOL {
        return DISP_E_BADVARTYPE;
    }

    (*This).return_value = v;
    if V_BOOL(core::ptr::addr_of_mut!(v)) == 0 {
        (*This).prevent_default = TRUE;
    }
    return S_OK;
}
unsafe extern "system" fn HTMLEventObj_get_returnValue(
    mut iface: *mut IHTMLEventObj,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlevent.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLEventObj_get_returnValue\0" as *const u8 as *const ::core::ffi::c_char,
            466 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    (*p).n1.n2.vt = VT_EMPTY as VARTYPE;
    return VariantCopy(p as *mut VARIANTARG, &raw mut (*This).return_value);
}

unsafe extern "system" fn HTMLEventObj_put_cancelBubble(
    iface: *mut IHTMLEventObj,
    v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    (*This).cancel_bubble = (v != 0) as BOOL;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_cancelBubble(iface: *mut IHTMLEventObj, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    *p = if (*This).cancel_bubble != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_fromElement(iface: *mut IHTMLEventObj, p: *mut *mut IHTMLElement) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    *p = core::ptr::null_mut();
    return S_OK;
}
unsafe extern "system" fn HTMLEventObj_get_toElement(
    mut iface: *mut IHTMLEventObj,
    mut p: *mut *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlevent.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLEventObj_get_toElement\0" as *const u8 as *const ::core::ffi::c_char,
            506 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    *p = core::ptr::null_mut::<IHTMLElement>();
    return S_OK;
}
unsafe extern "system" fn HTMLEventObj_put_keyCode(iface: *mut IHTMLEventObj, v: LONG) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let _ = v;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEventObj_get_keyCode(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut key_code: UINT32 = 0;

    if !(*This).nsevent.is_null() {
        let mut key_event: *mut nsIDOMKeyEvent = core::ptr::null_mut();
        let mut nsres: nsresult = 0;

        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            core::ptr::addr_of!(IID_nsIDOMKeyEvent),
            core::ptr::addr_of_mut!(key_event) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) {
            nsIDOMKeyEvent_GetKeyCode(key_event, core::ptr::addr_of_mut!(key_code));
            nsIDOMKeyEvent_Release(key_event);
        }
    }

    *p = key_code as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_button(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut button: INT16 = 0;

    if !(*This).nsevent.is_null() {
        let mut mouse_event: *mut nsIDOMMouseEvent = core::ptr::null_mut();
        let mut nsres: nsresult = 0;

        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            core::ptr::addr_of!(IID_nsIDOMMouseEvent),
            core::ptr::addr_of_mut!(mouse_event) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) {
            nsIDOMMouseEvent_GetButton(mouse_event, core::ptr::addr_of_mut!(button));
            nsIDOMMouseEvent_Release(mouse_event);
        }
    }

    *p = button as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_type(
    mut iface: *mut IHTMLEventObj,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlevent.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLEventObj_get_type\0" as *const u8 as *const ::core::ffi::c_char,
            567 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if (*This).type_.is_null() {
        *p = ::core::ptr::null_mut::<OLECHAR>();
        return S_OK;
    }
    *p = SysAllocString((*(*This).type_).name as *const OLECHAR);
    return if !(*p).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "system" fn HTMLEventObj_get_qualifier(iface: *mut IHTMLEventObj, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    *p = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_reason(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    *p = 0;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_x(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut x: LONG = 0;

    if !(*This).nsevent.is_null() {
        let mut ui_event: *mut nsIDOMUIEvent = core::ptr::null_mut();
        let mut nsres: nsresult;

        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            core::ptr::addr_of!(IID_nsIDOMUIEvent),
            core::ptr::addr_of_mut!(ui_event) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) {
            /* NOTE: pageX is not exactly right here. */
            nsres = nsIDOMUIEvent_GetPageX(ui_event, core::ptr::addr_of_mut!(x));
            assert(nsres == NS_OK);
            nsIDOMUIEvent_Release(ui_event);
        }
    }

    *p = x;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_y(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut y: LONG = 0;

    if !(*This).nsevent.is_null() {
        let mut ui_event: *mut nsIDOMUIEvent = core::ptr::null_mut();
        let mut nsres: nsresult = 0;

        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            core::ptr::addr_of!(IID_nsIDOMUIEvent),
            core::ptr::addr_of_mut!(ui_event) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) {
            /* NOTE: pageY is not exactly right here. */
            nsres = nsIDOMUIEvent_GetPageY(ui_event, core::ptr::addr_of_mut!(y));
            assert(nsres == NS_OK);
            nsIDOMUIEvent_Release(ui_event);
        }
    }

    *p = y;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_clientX(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut x: LONG = 0;

    if !(*This).nsevent.is_null() {
        let mut mouse_event: *mut nsIDOMMouseEvent = core::ptr::null_mut();
        let mut nsres: nsresult;
        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            core::ptr::addr_of!(IID_nsIDOMMouseEvent),
            core::ptr::addr_of_mut!(mouse_event) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) != 0 {
            nsIDOMMouseEvent_GetClientX(mouse_event, core::ptr::addr_of_mut!(x));
            nsIDOMMouseEvent_Release(mouse_event);
        }
    }

    *p = x;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_clientY(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut y: LONG = 0;

    if !(*This).nsevent.is_null() {
        let mut mouse_event: *mut nsIDOMMouseEvent = core::ptr::null_mut();
        let mut nsres: nsresult = 0;

        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            core::ptr::addr_of!(IID_nsIDOMMouseEvent),
            core::ptr::addr_of_mut!(mouse_event) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) {
            nsIDOMMouseEvent_GetClientY(mouse_event, core::ptr::addr_of_mut!(y));
            nsIDOMMouseEvent_Release(mouse_event);
        }
    }

    *p = y;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_offsetX(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    *p = 0;
    return S_OK;
}
unsafe extern "system" fn HTMLEventObj_get_offsetY(
    mut iface: *mut IHTMLEventObj,
    mut p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlevent.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLEventObj_get_offsetY\0" as *const u8 as *const ::core::ffi::c_char,
            704 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    *p = 0;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_screenX(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut x: LONG = 0;

    if !(*This).nsevent.is_null() {
        let mut mouse_event: *mut nsIDOMMouseEvent = core::ptr::null_mut();
        let mut nsres: nsresult = 0;

        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            core::ptr::addr_of!(IID_nsIDOMMouseEvent),
            core::ptr::addr_of_mut!(mouse_event) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) {
            nsIDOMMouseEvent_GetScreenX(mouse_event, core::ptr::addr_of_mut!(x));
            nsIDOMMouseEvent_Release(mouse_event);
        }
    }

    *p = x;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_screenY(iface: *mut IHTMLEventObj, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);
    let mut y: LONG = 0;

    if !(*This).nsevent.is_null() {
        let mut mouse_event: *mut nsIDOMMouseEvent = core::ptr::null_mut();
        let mut nsres: nsresult = 0;

        nsres = nsIDOMEvent_QueryInterface(
            (*This).nsevent,
            core::ptr::addr_of!(IID_nsIDOMMouseEvent),
            core::ptr::addr_of_mut!(mouse_event) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED(nsres) != 0 {
            nsIDOMMouseEvent_GetScreenY(mouse_event, core::ptr::addr_of_mut!(y));
            nsIDOMMouseEvent_Release(mouse_event);
        }
    }

    *p = y;
    return S_OK;
}

unsafe extern "system" fn HTMLEventObj_get_srcFilter(iface: *mut IHTMLEventObj, p: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLEventObj = impl_from_IHTMLEventObj(iface);

    *p = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "C" fn unsafe_impl_from_IHTMLEventObj(
    iface: *mut IHTMLEventObj,
) -> *mut HTMLEventObj {
    return if (*iface).lpVtbl == core::ptr::addr_of!(HTMLEventObjVtbl) {
        impl_from_IHTMLEventObj(iface)
    } else {
        core::ptr::null_mut()
    };
}

unsafe extern "C" fn create_event() -> *mut HTMLEventObj {
    let mut ret: *mut HTMLEventObj = core::ptr::null_mut();

    ret = heap_alloc_zero(core::mem::size_of::<HTMLEventObj>() as usize) as *mut HTMLEventObj;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).IHTMLEventObj_iface.lpVtbl = core::ptr::addr_of!(HTMLEventObjVtbl);
    (*ret).ref_ = 1;

    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLEventObj_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLEventObj_dispex),
    );

    return ret;
}

unsafe extern "C" fn set_event_info(
    event: *mut HTMLEventObj,
    target: *mut HTMLDOMNode,
    eid: eventid_t,
    nsevent: *mut nsIDOMEvent,
) -> HRESULT {
    (*event).type_ =
        (&raw const event_info as *const event_info_t).offset(eid as isize);
    (*event).nsevent = nsevent;

    if !nsevent.is_null() {
        nsIDOMEvent_AddRef(nsevent);
    } else if !event_types[event_info[eid as usize].type_ as usize].is_null() {
        let mut type_str: nsAString = core::mem::zeroed();
        let mut nsres: nsresult = 0;

        nsAString_InitDepend(
            &raw mut type_str,
            event_types[event_info[eid as usize].type_ as usize],
        );
        nsres = nsIDOMHTMLDocument_CreateEvent(
            (*(*target).doc).nsdoc,
            &raw mut type_str,
            &raw mut (*event).nsevent,
        );
        nsAString_Finish(&raw mut type_str);
        if NS_FAILED(nsres) {
            ERR!("Could not create event: %08x\n", nsres);
            return E_FAIL;
        }
    }

    (*event).target = target;
    if !target.is_null() {
        IHTMLDOMNode_AddRef(&raw mut (*target).IHTMLDOMNode_iface);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_event_obj(ret: *mut *mut IHTMLEventObj) -> HRESULT {
    let mut event: *mut HTMLEventObj;
    event = create_event();
    if event.is_null() {
        return E_OUTOFMEMORY;
    }

    *ret = core::ptr::addr_of_mut!((*event).IHTMLEventObj_iface);
    return S_OK;
}

unsafe extern "C" fn get_event_target_data(
    mut event_target: *mut EventTarget,
    mut alloc: BOOL,
) -> *mut event_target_t {
    let mut ptr: *mut *mut event_target_t = core::ptr::null_mut::<*mut event_target_t>();
    ptr = if !(*(*event_target).dispex.data).vtbl.is_null()
        && (*(*(*event_target).dispex.data).vtbl)
            .get_event_target_ptr
            .is_some()
    {
        (*(*(*event_target).dispex.data).vtbl)
            .get_event_target_ptr
            .expect("non-null function pointer")(&raw mut (*event_target).dispex)
    } else {
        &raw mut (*event_target).ptr
    };
    if !(*ptr).is_null() || alloc == 0 {
        return *ptr;
    }
    *ptr = heap_alloc_zero(core::mem::size_of::<event_target_t>() as size_t) as *mut event_target_t;
    return *ptr;
}

unsafe extern "C" fn call_disp_func(
    mut disp: *mut IDispatch,
    mut dp: *mut DISPPARAMS,
    mut retv: *mut VARIANT,
) -> HRESULT {
    let mut dispex: *mut IDispatchEx = core::ptr::null_mut::<IDispatchEx>();
    let mut ei: EXCEPINFO = tagEXCEPINFO {
        wCode: 0,
        wReserved: 0,
        bstrSource: core::ptr::null_mut::<OLECHAR>(),
        bstrDescription: core::ptr::null_mut::<OLECHAR>(),
        bstrHelpFile: core::ptr::null_mut::<OLECHAR>(),
        dwHelpContext: 0,
        pvReserved: core::ptr::null_mut::<core::ffi::c_void>(),
        pfnDeferredFillIn: None,
        scode: 0,
    };
    let mut hres: HRESULT = 0;
    memset(
        core::ptr::addr_of_mut!(ei) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<EXCEPINFO>() as size_t,
    );
    hres = IDispatch_QueryInterface(
        disp,
        core::ptr::addr_of!(IID_IDispatchEx),
        core::ptr::addr_of_mut!(dispex) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IDispatchEx_InvokeEx(
            dispex,
            0,
            GetUserDefaultLCID(),
            DISPATCH_METHOD,
            dp,
            retv,
            core::ptr::addr_of_mut!(ei),
            core::ptr::null_mut::<IServiceProvider>(),
        );
        IDispatchEx_Release(dispex);
    } else {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmlevent.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"call_disp_func\0" as *const u8 as *const core::ffi::c_char,
                896 as core::ffi::c_int,
                b"Could not get IDispatchEx interface: %08x\n\0" as *const u8
                    as *const core::ffi::c_char,
                hres,
            );
        }
        hres = IDispatch_Invoke(
            disp,
            0,
            core::ptr::addr_of!(IID_NULL),
            GetUserDefaultLCID(),
            DISPATCH_METHOD,
            dp,
            retv,
            core::ptr::addr_of_mut!(ei),
            core::ptr::null_mut::<UINT>(),
        );
    }
    return hres;
}

unsafe extern "C" fn call_cp_func(
    disp: *mut IDispatch,
    dispid: DISPID,
    event_obj: *mut HTMLEventObj,
    retv: *mut VARIANT,
) -> HRESULT {
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0 as UINT,
        cNamedArgs: 0 as UINT,
    };
    let mut event_arg: VARIANT = core::mem::zeroed();
    let mut argerr: ULONG = 0;
    let mut ei: EXCEPINFO = core::mem::zeroed();

    if !event_obj.is_null() {
        *V_VT(&raw mut event_arg) = VT_DISPATCH as VARTYPE;
        *V_DISPATCH(&raw mut event_arg) = &raw mut (*event_obj).IHTMLEventObj_iface as *mut IDispatch;
        dp.rgvarg = &raw mut event_arg as *mut VARIANTARG;
        dp.cArgs = 1 as UINT;
    }

    memset(
        &raw mut ei as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<EXCEPINFO>() as size_t,
    );
    return IDispatch_Invoke(
        disp,
        dispid,
        &raw const IID_NULL,
        0 as LCID,
        DISPATCH_METHOD as WORD,
        &raw mut dp,
        retv,
        &raw mut ei,
        &raw mut argerr,
    );
}

unsafe extern "C" fn is_cp_event(mut data: *mut cp_static_data_t, mut dispid: DISPID) -> BOOL {
    let mut min: ::core::ffi::c_int;
    let mut max: ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int;
    let mut hres: HRESULT;

    if data.is_null() {
        return FALSE;
    }

    if (*data).ids.is_null() {
        hres = get_dispids(
            (*data).tid,
            core::ptr::addr_of_mut!((*data).id_cnt),
            core::ptr::addr_of_mut!((*data).ids),
        );
        if hres < 0 {
            return FALSE;
        }
    }

    min = 0;
    max = (*data).id_cnt.wrapping_sub(1 as DWORD) as ::core::ffi::c_int;
    while min <= max {
        i = (min + max) / 2;
        if *(*data).ids.offset(i as isize) == dispid {
            return TRUE;
        }

        if *(*data).ids.offset(i as isize) < dispid {
            min = i + 1;
        } else {
            max = i - 1;
        }
    }

    return FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn call_event_handlers(
    doc: *mut HTMLDocumentNode,
    event_obj: *mut HTMLEventObj,
    event_target: *mut EventTarget,
    cp_container: *mut ConnectionPointContainer,
    eid: eventid_t,
    this_obj: *mut IDispatch,
) {
    let data: *mut event_target_t = get_event_target_data(event_target, FALSE);
    let cancelable: BOOL = (event_info[eid as usize].flags & EVENT_CANCELABLE) as BOOL;
    let mut v: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    if !data.is_null()
        && !(*data).event_table[eid as usize].is_null()
        && !(*(*data).event_table[eid as usize]).handler_prop.is_null()
    {
        let mut named_arg: DISPID = DISPID_THIS;
        let mut arg: VARIANTARG = core::mem::zeroed();
        let mut dp: DISPPARAMS = DISPPARAMS {
            rgvarg: &raw mut arg,
            rgdispidNamedArgs: &raw mut named_arg,
            cArgs: 1 as UINT,
            cNamedArgs: 1 as UINT,
        };

        arg.n1.n2.vt = VT_DISPATCH as VARTYPE;
        arg.n1.n2.n3.pdispVal = this_obj;
        v.n1.n2.vt = VT_EMPTY as VARTYPE;

        hres = call_disp_func(
            (*(*data).event_table[eid as usize]).handler_prop,
            &raw mut dp,
            &raw mut v,
        );
        if hres == S_OK {
            if cancelable != 0 {
                if v.n1.n2.vt == VT_BOOL as VARTYPE {
                    if v.n1.n2.n3.boolVal == 0 {
                        (*event_obj).prevent_default = TRUE as BOOL;
                    }
                } else if v.n1.n2.vt != VT_EMPTY as VARTYPE {
                }
            }
            VariantClear(&raw mut v);
        } else {
            WARN!(
                "%s <<< %08x\n",
                debugstr_w(event_info[eid as usize].name),
                hres
            );
        }
    }

    if !data.is_null()
        && !(*data).event_table[eid as usize].is_null()
        && (*(*data).event_table[eid as usize]).handler_cnt != 0
    {
        let mut arg_0: VARIANTARG = core::mem::zeroed();
        let mut dp_0: DISPPARAMS = DISPPARAMS {
            rgvarg: &raw mut arg_0,
            rgdispidNamedArgs: core::ptr::null_mut::<DISPID>(),
            cArgs: 1 as UINT,
            cNamedArgs: 0 as UINT,
        };
        let mut i: i32 = 0;

        arg_0.n1.n2.vt = VT_DISPATCH as VARTYPE;
        arg_0.n1.n2.n3.pdispVal = event_obj as *mut IDispatch;

        i = (*(*data).event_table[eid as usize]).handler_cnt as i32;
        loop {
            let fresh15 = i;
            i = i - 1;
            if !(fresh15 != 0) {
                break;
            }
            if !(*(*(*data).event_table[eid as usize]).handlers.as_mut_ptr().offset(i as isize))
                .is_null()
            {
                v.n1.n2.vt = VT_EMPTY as VARTYPE;

                hres = call_disp_func(
                    *(*(*data).event_table[eid as usize]).handlers.as_mut_ptr().offset(i as isize),
                    &raw mut dp_0,
                    &raw mut v,
                );
                if hres == S_OK {
                    if cancelable != 0 {
                        if v.n1.n2.vt == VT_BOOL as VARTYPE {
                            if v.n1.n2.n3.boolVal == 0 {
                                (*event_obj).prevent_default = TRUE as BOOL;
                            }
                        } else if v.n1.n2.vt != VT_EMPTY as VARTYPE {
                        }
                    }
                    VariantClear(&raw mut v);
                } else {
                    WARN!(
                        "%s [%d] <<< %08x\n",
                        debugstr_w(event_info[eid as usize].name),
                        i,
                        hres
                    );
                }
            }
        }
    }

    /*
     * NOTE: CP events may require doc_obj reference, which we don't own. We make sure that
     * it's safe to call event handler by checking nsevent_listener, which is NULL for
     * detached documents.
     */
    if !cp_container.is_null() && !(*cp_container).forward_container.is_null() {
        cp_container = (*cp_container).forward_container as *mut ConnectionPointContainer;
    }
    if !cp_container.is_null()
        && !(*cp_container).cps.is_null()
        && !(*doc).nsevent_listener.is_null()
    {
        let mut cp: *mut ConnectionPoint = core::ptr::null_mut::<ConnectionPoint>();
        let mut i_0: u32 = 0;
        let mut j: u32 = 0;

        j = 0 as u32;
        'jloop: while !(*(*cp_container).cp_entries.offset(j as isize)).riid.is_null() {
            'jbody: {
                cp = (*cp_container).cps.offset(j as isize);
                if (*cp).sinks_size == 0
                    || is_cp_event((*cp).data, event_info[eid as usize].dispid) == 0
                {
                    break 'jbody;
                }

                i_0 = 0 as u32;
                while !(*doc).nsevent_listener.is_null() && i_0 < (*cp).sinks_size {
                    'ibody: {
                        if (*(*cp).sinks.offset(i_0 as isize)).disp.is_null() {
                            break 'ibody;
                        }

                        v.n1.n2.vt = VT_EMPTY as VARTYPE;

                        hres = call_cp_func(
                            (*(*cp).sinks.offset(i_0 as isize)).disp,
                            event_info[eid as usize].dispid,
                            if (*(*cp).data).pass_event_arg != 0 {
                                event_obj
                            } else {
                                core::ptr::null_mut::<HTMLEventObj>()
                            },
                            &raw mut v,
                        );
                        if hres == S_OK {
                            if cancelable != 0 {
                                if v.n1.n2.vt == VT_BOOL as VARTYPE {
                                    if v.n1.n2.n3.boolVal == 0 {
                                        (*event_obj).prevent_default =
                                            TRUE as BOOL;
                                    }
                                } else if v.n1.n2.vt != VT_EMPTY as VARTYPE {
                                }
                            }
                            VariantClear(&raw mut v);
                        } else {
                            WARN!(
                                "cp %s [%u] <<< %08x\n",
                                debugstr_w(event_info[eid as usize].name),
                                i_0,
                                hres
                            );
                        }
                    }
                    i_0 = i_0.wrapping_add(1);
                }

                if (*doc).nsevent_listener.is_null() {
                    break 'jloop;
                }
            }
            j = j.wrapping_add(1);
        }
    }
}

unsafe extern "C" fn fire_event_obj(
    mut doc: *mut HTMLDocumentNode,
    mut eid: eventid_t,
    mut event_obj: *mut HTMLEventObj,
    mut target: *mut nsIDOMNode,
    mut script_this: *mut IDispatch,
) {
    let mut prev_event: *mut IHTMLEventObj = core::ptr::null_mut::<IHTMLEventObj>();
    let mut parent: *mut nsIDOMNode = core::ptr::null_mut::<nsIDOMNode>();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut::<nsIDOMNode>();
    let mut prevent_default: BOOL = FALSE;
    let mut window: *mut HTMLInnerWindow = core::ptr::null_mut::<HTMLInnerWindow>();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut::<HTMLDOMNode>();
    let mut node_type: UINT16 = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    TRACE!(
        "(%p) %s\n",
        doc,
        debugstr_w(event_info[eid as usize].name as *const WCHAR)
    );

    window = (*doc).window;
    if window.is_null() {
        WARN!("NULL window\n");
        return;
    }

    htmldoc_addref(&raw mut (*doc).basedoc);

    prev_event = (*window).event;
    (*window).event = if !event_obj.is_null() {
        &raw mut (*event_obj).IHTMLEventObj_iface
    } else {
        core::ptr::null_mut::<IHTMLEventObj>()
    };

    nsIDOMNode_GetNodeType(target, &raw mut node_type);
    nsnode = target;
    nsIDOMNode_AddRef(nsnode);

    let mut go_body: bool = false;
    match node_type as ::core::ffi::c_int {
        ELEMENT_NODE => {
            loop {
                hres = get_node(doc, nsnode, FALSE, &raw mut node);
                if hres >= 0 && !node.is_null() {
                    call_event_handlers(
                        doc,
                        event_obj,
                        &raw mut (*node).event_target,
                        (*node).cp_container,
                        eid,
                        if !script_this.is_null() {
                            script_this
                        } else {
                            &raw mut (*node).IHTMLDOMNode_iface as *mut IDispatch
                        },
                    );
                    node_release(node);
                }

                if (event_info[eid as usize].flags & EVENT_BUBBLE as DWORD) == 0
                    || (!event_obj.is_null() && (*event_obj).cancel_bubble != 0)
                {
                    break;
                }

                nsIDOMNode_GetParentNode(nsnode, &raw mut parent);
                nsIDOMNode_Release(nsnode);
                nsnode = parent;
                if nsnode.is_null() {
                    break;
                }

                nsIDOMNode_GetNodeType(nsnode, &raw mut node_type);
                if !(node_type as ::core::ffi::c_int == ELEMENT_NODE) {
                    break;
                }
            }

            go_body = !((event_info[eid as usize].flags & EVENT_BUBBLE as DWORD) == 0
                || (!event_obj.is_null() && (*event_obj).cancel_bubble != 0));
        }
        DOCUMENT_NODE => {
            go_body = true;
        }
        _ => {
            FIXME!("unimplemented node type %d\n", node_type as ::core::ffi::c_int);
        }
    }

    if go_body {
        if (event_info[eid as usize].flags & EVENT_FORWARDBODY as DWORD) != 0 {
            let mut nsbody: *mut nsIDOMHTMLElement = core::ptr::null_mut::<nsIDOMHTMLElement>();
            let mut nsres: nsresult = 0;

            nsres = nsIDOMHTMLDocument_GetBody((*doc).nsdoc, &raw mut nsbody);
            if NS_SUCCEEDED(nsres) && !nsbody.is_null() {
                hres = get_node(
                    doc,
                    nsbody as *mut nsIDOMNode,
                    FALSE,
                    &raw mut node,
                );
                if hres >= 0 && !node.is_null() {
                    call_event_handlers(
                        doc,
                        event_obj,
                        &raw mut (*node).event_target,
                        (*node).cp_container,
                        eid,
                        if !script_this.is_null() {
                            script_this
                        } else {
                            &raw mut (*node).IHTMLDOMNode_iface as *mut IDispatch
                        },
                    );
                    node_release(node);
                }
                nsIDOMHTMLElement_Release(nsbody);
            } else {
                ERR!("Could not get body: %08x\n", nsres);
            }
        }

        call_event_handlers(
            doc,
            event_obj,
            &raw mut (*doc).node.event_target,
            &raw mut (*doc).basedoc.cp_container,
            eid,
            if !script_this.is_null() {
                script_this
            } else {
                &raw mut (*doc).basedoc.IHTMLDocument2_iface as *mut IDispatch
            },
        );
    }

    if !nsnode.is_null() {
        nsIDOMNode_Release(nsnode);
    }

    if !event_obj.is_null() && (*event_obj).prevent_default != 0 {
        prevent_default = TRUE as BOOL;
    }
    (*window).event = prev_event;

    if prevent_default == 0
        && (event_info[eid as usize].flags & EVENT_HASDEFAULTHANDLERS as DWORD) != 0
    {
        nsIDOMNode_AddRef(target);
        nsnode = target;

        loop {
            hres = get_node(doc, nsnode, TRUE, &raw mut node);
            if hres < 0 {
                break;
            }

            if !node.is_null() {
                if (*(*node).vtbl).handle_event.is_some() {
                    hres = (*(*node).vtbl)
                        .handle_event
                        .expect("non-null function pointer")(
                        node,
                        eid as DWORD,
                        if !event_obj.is_null() {
                            (*event_obj).nsevent
                        } else {
                            core::ptr::null_mut::<nsIDOMEvent>()
                        },
                        &raw mut prevent_default,
                    );
                }
                node_release(node);
                if hres < 0
                    || prevent_default != 0
                    || (!event_obj.is_null() && (*event_obj).cancel_bubble != 0)
                {
                    break;
                }
            }

            nsres = nsIDOMNode_GetParentNode(nsnode, &raw mut parent);
            if NS_FAILED(nsres) {
                break;
            }

            nsIDOMNode_Release(nsnode);
            nsnode = parent;
        }

        if !nsnode.is_null() {
            nsIDOMNode_Release(nsnode);
        }
    }

    if prevent_default != 0 && !event_obj.is_null() && !(*event_obj).nsevent.is_null() {
        TRACE!("calling PreventDefault\n");
        nsIDOMEvent_PreventDefault((*event_obj).nsevent);
    }

    htmldoc_release(&raw mut (*doc).basedoc);
}
#[no_mangle]
pub unsafe extern "C" fn fire_event(
    doc: *mut HTMLDocumentNode,
    eid: eventid_t,
    set_event: BOOL,
    target: *mut nsIDOMNode,
    nsevent: *mut nsIDOMEvent,
    script_this: *mut IDispatch,
) {
    let mut event_obj: *mut HTMLEventObj = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT;
    if set_event != 0 {
        hres = get_node(doc, target, TRUE, core::ptr::addr_of_mut!(node));
        if hres < 0 {
            return;
        }

        event_obj = create_event();
        node_release(node);
        if event_obj.is_null() {
            return;
        }

        hres = set_event_info(event_obj, node, eid, nsevent);
        if hres < 0 {
            IHTMLEventObj_Release(core::ptr::addr_of_mut!((*event_obj).IHTMLEventObj_iface));
            return;
        }
    }

    fire_event_obj(doc, eid, event_obj, target, script_this);

    if !event_obj.is_null() {
        IHTMLEventObj_Release(core::ptr::addr_of_mut!((*event_obj).IHTMLEventObj_iface));
    }
}
#[no_mangle]
pub unsafe extern "C" fn dispatch_event(
    node: *mut HTMLDOMNode,
    event_name: *const WCHAR,
    event_var: *mut VARIANT,
    cancelled: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut event_obj: *mut HTMLEventObj = core::ptr::null_mut();
    let mut eid: eventid_t;
    let mut hres: HRESULT;

    eid = attr_to_eid(event_name);
    if eid == EVENTID_LAST {
        WARN!("unknown event %s\n", debugstr_w(event_name));
        return E_INVALIDARG;
    }

    if !event_var.is_null() && V_VT(event_var) != VT_EMPTY && V_VT(event_var) != VT_ERROR {
        if V_VT(event_var) != VT_DISPATCH {
            return E_NOTIMPL;
        }

        if !V_DISPATCH(event_var).is_null() {
            let mut event_iface: *mut IHTMLEventObj = core::ptr::null_mut();

            hres = IDispatch_QueryInterface(
                V_DISPATCH(event_var),
                core::ptr::addr_of!(IID_IHTMLEventObj),
                core::ptr::addr_of_mut!(event_iface) as *mut *mut core::ffi::c_void,
            );
            if hres < 0 {
                return hres;
            }

            event_obj = unsafe_impl_from_IHTMLEventObj(event_iface);
            if event_obj.is_null() {
                ERR!("Not our IHTMLEventObj?\n");
                IHTMLEventObj_Release(event_iface);
                return E_FAIL;
            }
        }
    }

    if !event_obj.is_null() {
        hres = set_event_info(event_obj, node, eid, core::ptr::null_mut());
        if hres >= 0 {
            fire_event_obj(
                (*node).doc,
                eid,
                event_obj,
                (*node).nsnode,
                core::ptr::null_mut(),
            );
        }

        IHTMLEventObj_Release(core::ptr::addr_of_mut!((*event_obj).IHTMLEventObj_iface));
        if hres < 0 {
            return hres;
        }
    } else {
        if event_info[eid as usize].flags & EVENT_DEFAULTLISTENER == 0 {
            return E_NOTIMPL;
        }

        fire_event(
            (*node).doc,
            eid,
            TRUE,
            (*node).nsnode,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }

    *cancelled = VARIANT_TRUE; /* FIXME */
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn call_fire_event(node: *mut HTMLDOMNode, eid: eventid_t) -> HRESULT {
    let mut hres: HRESULT = 0;

    if (*(*node).vtbl).fire_event.is_some() {
        let mut handled: BOOL = FALSE;

        hres = (*(*node).vtbl).fire_event.expect("non-null function pointer")(
            node,
            eid as DWORD,
            core::ptr::addr_of_mut!(handled),
        );
        if handled != 0 {
            return hres;
        }
    }

    fire_event(
        (*node).doc,
        eid,
        TRUE,
        (*node).nsnode,
        core::ptr::null_mut::<nsIDOMEvent>(),
        core::ptr::null_mut::<IDispatch>(),
    );
    return S_OK;
}

unsafe extern "C" fn alloc_handler_vector(
    event_target: *mut event_target_t,
    eid: eventid_t,
    cnt: ::core::ffi::c_int,
) -> BOOL {
    let mut new_vector: *mut handler_vector_t;
    let handler_vector: *mut handler_vector_t = (*event_target).event_table[eid as usize];

    if !handler_vector.is_null() {
        if cnt as DWORD <= (*handler_vector).handler_cnt {
            return TRUE;
        }

        new_vector = heap_realloc_zero(
            handler_vector as *mut ::core::ffi::c_void,
            core::mem::size_of::<handler_vector_t>() + core::mem::size_of::<*mut IDispatch>() * (cnt as usize),
        ) as *mut handler_vector_t;
    } else {
        new_vector = heap_alloc_zero(
            core::mem::size_of::<handler_vector_t>() + core::mem::size_of::<*mut IDispatch>() * (cnt as usize),
        ) as *mut handler_vector_t;
    }

    if new_vector.is_null() {
        return FALSE;
    }

    (*new_vector).handler_cnt = cnt as DWORD;
    (*event_target).event_table[eid as usize] = new_vector;
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn ensure_doc_nsevent_handler(
    mut doc: *mut HTMLDocumentNode,
    mut eid: eventid_t,
) -> HRESULT {
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut::<nsIDOMNode>();
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlevent.c\0"
                as *const u8 as *const i8,
            b"ensure_doc_nsevent_handler\0" as *const u8 as *const i8,
            1323 as i32,
            b"%s\n\0" as *const u8 as *const i8,
            debugstr_w(event_info[eid as usize].name as *const WCHAR),
        );
    }
    if (*doc).nsdoc.is_null()
        || *(*doc).event_vector.offset(eid as isize) != 0
        || (event_info[eid as usize].flags & (EVENT_DEFAULTLISTENER | EVENT_BIND_TO_BODY) as DWORD)
            == 0
    {
        return S_OK;
    }
    if (event_info[eid as usize].flags & EVENT_BIND_TO_BODY as DWORD) != 0 {
        nsnode = (*doc).node.nsnode;
        nsIDOMNode_AddRef(nsnode);
    }
    *(*doc).event_vector.offset(eid as isize) = TRUE as BOOL;
    add_nsevent_listener(doc, nsnode, event_info[eid as usize].name);
    if !nsnode.is_null() {
        nsIDOMNode_Release(nsnode);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn detach_events(doc: *mut HTMLDocumentNode) {
    if !(*doc).event_vector.is_null() {
        let mut i: core::ffi::c_int;
        i = 0;
        while i < EVENTID_LAST {
            if *(*doc).event_vector.offset(i as isize) != 0 {
                detach_nsevent(doc, event_info[i as usize].name);
                *(*doc).event_vector.offset(i as isize) = FALSE;
            }
            i += 1;
        }
    }
    release_nsevents(doc);
}

unsafe extern "C" fn bind_event(event_target: *mut EventTarget, eid: eventid_t) {
    if (*(*(*event_target).dispex.data).vtbl).bind_event.is_some() {
        (*(*(*event_target).dispex.data).vtbl)
            .bind_event
            .expect("non-null function pointer")(
            core::ptr::addr_of_mut!((*event_target).dispex),
            eid as core::ffi::c_int,
        );
    } else {
        FIXME!("Unsupported event binding on target %p\n", event_target);
    }
}

unsafe extern "C" fn remove_event_handler(event_target: *mut EventTarget, eid: eventid_t) {
    let mut data: *mut event_target_t = core::ptr::null_mut();
    let mut store: *mut VARIANT = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = dispex_get_dprop_ref(core::ptr::addr_of_mut!((*event_target).dispex), event_info[eid as usize].attr_name as *const WCHAR, FALSE, &mut store);
    if hres >= 0 {
        VariantClear(store);
    }

    data = get_event_target_data(event_target, FALSE);
    if !data.is_null() && !(*data).event_table[eid as usize].is_null() && !(*(*data).event_table[eid as usize]).handler_prop.is_null() {
        IDispatch_Release((*(*data).event_table[eid as usize]).handler_prop);
        (*(*data).event_table[eid as usize]).handler_prop = core::ptr::null_mut();
    }
}

unsafe extern "C" fn set_event_handler_disp(event_target: *mut EventTarget, eid: eventid_t, disp: *mut IDispatch) -> HRESULT {
    let mut data: *mut event_target_t = core::ptr::null_mut();
    remove_event_handler(event_target, eid);
    if disp.is_null() {
        return S_OK;
    }
    data = get_event_target_data(event_target, TRUE);
    if data.is_null() {
        return E_OUTOFMEMORY;
    }
    if alloc_handler_vector(data, eid, 0) == 0 {
        return E_OUTOFMEMORY;
    }
    (*(*data).event_table[eid as usize]).handler_prop = disp;
    IDispatch_AddRef(disp);

    bind_event(event_target, eid);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn set_event_handler(
    event_target: *mut EventTarget,
    eid: eventid_t,
    var: *mut VARIANT,
) -> HRESULT {
    match V_VT(var) {
        VT_NULL => {
            remove_event_handler(event_target, eid);
            return S_OK;
        }
        VT_DISPATCH => {
            return set_event_handler_disp(event_target, eid, V_DISPATCH(var));
        }
        VT_BSTR => {
            let mut v: *mut VARIANT = core::ptr::null_mut();
            let mut hres: HRESULT;

            /*
             * Setting event handler to string is a rare case and we don't want to
             * complicate nor increase memory of event_target_t for that. Instead,
             * we store the value in DispatchEx, which can already handle custom
             * properties.
             */
            remove_event_handler(event_target, eid);

            hres = dispex_get_dprop_ref(
                core::ptr::addr_of_mut!((*event_target).dispex),
                event_info[eid as usize].attr_name as *const WCHAR,
                TRUE,
                core::ptr::addr_of_mut!(v),
            );
            if hres < 0 {
                return hres;
            }

            (*v).n1.n2.n3.bstrVal = SysAllocString(V_BSTR(var));
            if (*v).n1.n2.n3.bstrVal.is_null() {
                return E_OUTOFMEMORY;
            }
            (*v).n1.n2.vt = VT_BSTR;
            return S_OK;
        }
        _ => {
            FIXME!("not handler %s\n", debugstr_variant(var));
            /* fall through */
            return E_NOTIMPL;
        }
        VT_EMPTY => {
            return E_NOTIMPL;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_event_handler(
    event_target: *mut EventTarget,
    eid: eventid_t,
    var: *mut VARIANT,
) -> HRESULT {
    let mut data: *mut event_target_t = core::ptr::null_mut();
    let mut v: *mut VARIANT = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = dispex_get_dprop_ref(
        core::ptr::addr_of_mut!((*event_target).dispex),
        event_info[eid as usize].attr_name as *const WCHAR,
        FALSE,
        core::ptr::addr_of_mut!(v),
    );
    if (hres >= 0) && (*v).n1.n2.vt as ::core::ffi::c_int != VT_EMPTY as ::core::ffi::c_int {
        return VariantCopy(var as *mut VARIANTARG, v);
    }

    data = get_event_target_data(event_target, FALSE);
    if !data.is_null()
        && !(*data).event_table[eid as usize].is_null()
        && !(*(*data).event_table[eid as usize]).handler_prop.is_null()
    {
        (*var).n1.n2.vt = VT_DISPATCH as VARTYPE;
        (*var).n1.n2.n3.pdispVal = (*(*data).event_table[eid as usize]).handler_prop;
        IDispatch_AddRef((*var).n1.n2.n3.pdispVal);
    } else {
        (*var).n1.n2.vt = VT_NULL as VARTYPE;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn attach_event(
    event_target: *mut EventTarget,
    name: BSTR,
    disp: *mut IDispatch,
    res: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut data: *mut event_target_t = core::ptr::null_mut();
    let mut eid: eventid_t;
    let mut i: DWORD = 0;

    eid = attr_to_eid(name as LPCWSTR);
    if eid == EVENTID_LAST {
        WARN!("Unknown event\n");
        *res = VARIANT_TRUE;
        return S_OK;
    }

    data = get_event_target_data(event_target, TRUE);
    if data.is_null() {
        return E_OUTOFMEMORY;
    }

    if !(*data).event_table[eid as usize].is_null() {
        while i < (*(*data).event_table[eid as usize]).handler_cnt
            && !(*(*(*data).event_table[eid as usize]).handlers.as_mut_ptr().add(i as usize)).is_null()
        {
            i = i.wrapping_add(1);
        }
        if i == (*(*data).event_table[eid as usize]).handler_cnt
            && alloc_handler_vector(data, eid, i.wrapping_add(1) as i32) == 0
        {
            return E_OUTOFMEMORY;
        }
    } else if alloc_handler_vector(data, eid, i.wrapping_add(1) as i32) == 0 {
        return E_OUTOFMEMORY;
    }

    IDispatch_AddRef(disp);
    *(*(*data).event_table[eid as usize]).handlers.as_mut_ptr().add(i as usize) = disp;

    bind_event(event_target, eid);

    *res = VARIANT_TRUE;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn detach_event(
    event_target: *mut EventTarget,
    name: BSTR,
    disp: *mut IDispatch,
) -> HRESULT {
    let mut data: *mut event_target_t = core::ptr::null_mut();
    let mut eid: eventid_t = EVENTID_ABORT;
    let mut i: DWORD = 0;

    eid = attr_to_eid(name as LPCWSTR);
    if eid as core::ffi::c_uint == EVENTID_LAST as core::ffi::c_uint {
        WARN!("Unknown event\n");
        return S_OK;
    }

    data = get_event_target_data(event_target, FALSE);
    if data.is_null() {
        return S_OK;
    }

    if (*data).event_table[eid as usize].is_null() {
        return S_OK;
    }

    while i < (*(*data).event_table[eid as usize]).handler_cnt {
        if *(core::ptr::addr_of_mut!((*(*data).event_table[eid as usize]).handlers)
            as *mut *mut IDispatch)
            .offset(i as isize)
            == disp
        {
            IDispatch_Release(
                *(core::ptr::addr_of_mut!((*(*data).event_table[eid as usize]).handlers)
                    as *mut *mut IDispatch)
                    .offset(i as isize),
            );
            *(core::ptr::addr_of_mut!((*(*data).event_table[eid as usize]).handlers)
                as *mut *mut IDispatch)
                .offset(i as isize) = core::ptr::null_mut::<IDispatch>();
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn bind_target_event(doc: *mut HTMLDocumentNode, event_target: *mut EventTarget, event: *const WCHAR, disp: *mut IDispatch) {
    let mut eid: eventid_t;

    eid = attr_to_eid(event);
    if eid == EVENTID_LAST {
        WARN!("Unsupported event %s\n", debugstr_w(event));
        return;
    }

    set_event_handler_disp(event_target, eid, disp);
}
#[no_mangle]
pub unsafe extern "C" fn update_doc_cp_events(mut doc: *mut HTMLDocumentNode, mut cp: *mut cp_static_data_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < EVENTID_LAST as ::core::ffi::c_int {
        if event_info[i as usize].flags & EVENT_DEFAULTLISTENER as DWORD != 0
            && is_cp_event(cp, event_info[i as usize].dispid) != 0
        {
            ensure_doc_nsevent_handler(doc, i as eventid_t);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn check_event_attr(
    mut doc: *mut HTMLDocumentNode,
    mut nselem: *mut nsIDOMHTMLElement,
) {
    let mut attr_value: *const PRUnichar = core::ptr::null::<PRUnichar>();
    let mut attr_value_str: nsAString = nsAString {
        v: core::ptr::null_mut::<::core::ffi::c_void>(),
        d1: core::ptr::null_mut::<::core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut disp: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut::<HTMLDOMNode>();
    let mut i: ::core::ffi::c_int = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;
    i = 0 as ::core::ffi::c_int;
    while i < EVENTID_LAST as ::core::ffi::c_int {
        nsres = get_elem_attr_value(
            nselem,
            event_info[i as usize].attr_name as *const WCHAR,
            core::ptr::addr_of_mut!(attr_value_str),
            core::ptr::addr_of_mut!(attr_value),
        );
        if NS_SUCCEEDED(nsres) {
            if !(*attr_value == 0) {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/win32/mshtml/htmlevent.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"check_event_attr\0" as *const u8 as *const ::core::ffi::c_char,
                        1575 as ::core::ffi::c_int,
                        b"%p.%s = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        nselem,
                        debugstr_w(event_info[i as usize].attr_name as *const WCHAR),
                        debugstr_w(attr_value as *const WCHAR),
                    );
                }
                disp = script_parse_event((*doc).window, attr_value as LPCWSTR);
                if !disp.is_null() {
                    hres = get_node(
                        doc,
                        nselem as *mut nsIDOMNode,
                        TRUE,
                        core::ptr::addr_of_mut!(node),
                    );
                    if hres >= 0 as HRESULT {
                        set_event_handler_disp(
                            core::ptr::addr_of_mut!((*node).event_target),
                            i as eventid_t,
                            disp,
                        );
                        node_release(node);
                    }
                    IDispatch_Release(disp);
                }
                nsAString_Finish(core::ptr::addr_of_mut!(attr_value_str));
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn doc_init_events(doc: *mut HTMLDocumentNode) -> HRESULT {
    let mut i: u32 = 0;
    let mut hres: HRESULT = 0;
    (*doc).event_vector = heap_alloc_zero(
        (EVENTID_LAST as usize).wrapping_mul(core::mem::size_of::<BOOL>()),
    ) as *mut BOOL;
    if (*doc).event_vector.is_null() {
        return E_OUTOFMEMORY;
    }

    init_nsevents(doc);

    i = 0;
    while i < EVENTID_LAST {
        if event_info[i as usize].flags & EVENT_HASDEFAULTHANDLERS != 0 {
            hres = ensure_doc_nsevent_handler(doc, i as eventid_t);
            if hres < 0 {
                return hres;
            }
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn release_event_target(event_target: *mut event_target_t) {
    let mut i: ::core::ffi::c_int;
    let mut j: ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_int;
    while i < EVENTID_LAST as ::core::ffi::c_int {
        if !(*event_target).event_table[i as usize].is_null() {
            if !(*(*event_target).event_table[i as usize])
                .handler_prop
                .is_null()
            {
                IDispatch_Release((*(*event_target).event_table[i as usize]).handler_prop);
            }
            j = 0 as ::core::ffi::c_uint;
            while j < (*(*event_target).event_table[i as usize]).handler_cnt {
                if !(*(core::ptr::addr_of_mut!((*(*event_target).event_table[i as usize]).handlers)
                    as *mut *mut IDispatch)
                    .offset(j as isize))
                .is_null()
                {
                    IDispatch_Release(
                        *(core::ptr::addr_of_mut!((*(*event_target).event_table[i as usize]).handlers)
                            as *mut *mut IDispatch)
                            .offset(j as isize),
                    );
                }
                j = j.wrapping_add(1);
            }
        }
        i += 1;
    }
    heap_free(event_target as *mut ::core::ffi::c_void);
}

// COM vtable tables — generated from htmlevent.c by vtbl_gen.py
/// htmlevent.c:764 `static const IHTMLEventObjVtbl HTMLEventObjVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLEventObjVtbl: IHTMLEventObjVtbl = IHTMLEventObjVtbl {
    QueryInterface: Some(HTMLEventObj_QueryInterface),
    AddRef: Some(HTMLEventObj_AddRef),
    Release: Some(HTMLEventObj_Release),
    GetTypeInfoCount: Some(HTMLEventObj_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLEventObj_GetTypeInfo),
    GetIDsOfNames: Some(HTMLEventObj_GetIDsOfNames),
    Invoke: Some(HTMLEventObj_Invoke),
    get_srcElement: Some(HTMLEventObj_get_srcElement),
    get_altKey: Some(HTMLEventObj_get_altKey),
    get_ctrlKey: Some(HTMLEventObj_get_ctrlKey),
    get_shiftKey: Some(HTMLEventObj_get_shiftKey),
    put_returnValue: Some(HTMLEventObj_put_returnValue),
    get_returnValue: Some(HTMLEventObj_get_returnValue),
    put_cancelBubble: Some(HTMLEventObj_put_cancelBubble),
    get_cancelBubble: Some(HTMLEventObj_get_cancelBubble),
    get_fromElement: Some(HTMLEventObj_get_fromElement),
    get_toElement: Some(HTMLEventObj_get_toElement),
    put_keyCode: Some(HTMLEventObj_put_keyCode),
    get_keyCode: Some(HTMLEventObj_get_keyCode),
    get_button: Some(HTMLEventObj_get_button),
    get_type: Some(HTMLEventObj_get_type),
    get_qualifier: Some(HTMLEventObj_get_qualifier),
    get_reason: Some(HTMLEventObj_get_reason),
    get_x: Some(HTMLEventObj_get_x),
    get_y: Some(HTMLEventObj_get_y),
    get_clientX: Some(HTMLEventObj_get_clientX),
    get_clientY: Some(HTMLEventObj_get_clientY),
    get_offsetX: Some(HTMLEventObj_get_offsetX),
    get_offsetY: Some(HTMLEventObj_get_offsetY),
    get_screenX: Some(HTMLEventObj_get_screenX),
    get_screenY: Some(HTMLEventObj_get_screenY),
    get_srcFilter: Some(HTMLEventObj_get_srcFilter),
};
