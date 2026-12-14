// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::cmp::min;
use crate::winhttp::session::WinHttpCloseHandle;
use crate::winhttp::session::WinHttpConnect;
use crate::winhttp::url::WinHttpCrackUrl;
use crate::winhttp::session::WinHttpOpen;
use crate::winhttp::session::WinHttpOpenRequest;
use crate::winhttp::session::WinHttpSetOption;
use crate::winhttp::session::WinHttpSetStatusCallback;
use crate::winhttp::session::WinHttpSetTimeouts;
use crate::winhttp::session::WinHttpTimeToSystemTime;
use crate::winhttp::cookie::add_cookie_headers;
use crate::winhttp::handle::addref_object;
use crate::winhttp::cookie::attr;
use crate::winhttp::cookie::cookie;
use crate::winhttp::cookie::domain;
use crate::winhttp::handle::grab_object;
use crate::winhttp::net::netconn_close;
use crate::winhttp::net::netconn_create;
use crate::winhttp::net::netconn_get_certificate;
use crate::winhttp::net::netconn_is_alive;
use crate::winhttp::net::netconn_query_data_available;
use crate::winhttp::net::netconn_recv;
use crate::winhttp::net::netconn_resolve;
use crate::winhttp::net::netconn_secure_connect;
use crate::winhttp::net::netconn_send;
use crate::winhttp::net::netconn_set_timeout;
use crate::winhttp::handle::release_object;
use crate::winhttp::session::send_callback;
use crate::winhttp::cookie::set_cookies;
use crate::winhttp::session::set_server_for_hostname;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_28 {
    pub str_0: *const WCHAR,
    pub len: ::core::ffi::c_uint,
    pub scheme: DWORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

pub static mut UNISP_NAME_W: [::core::ffi::c_ushort; 45] = unsafe {
    ::core::mem::transmute::<
        [u8; 90],
        [::core::ffi::c_ushort; 45],
    >(
        *b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0U\0n\0i\0f\0i\0e\0d\0 \0S\0e\0c\0u\0r\0i\0t\0y\0 \0P\0r\0o\0t\0o\0c\0o\0l\0 \0P\0r\0o\0v\0i\0d\0e\0r\0\0\0",
    )
};

static mut getW: [WCHAR; 4] = [
    'G' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut postW: [WCHAR; 5] = [
    'P' as i32 as WCHAR,
    'O' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut headW: [WCHAR; 5] = [
    'H' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut slashW: [WCHAR; 2] = ['/' as i32 as WCHAR, 0 as ::core::ffi::c_int as WCHAR];

static mut http1_0: [WCHAR; 9] = [
    'H' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut http1_1: [WCHAR; 9] = [
    'H' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    '/' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '.' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut chunkedW: [WCHAR; 8] = [
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_accept: [WCHAR; 7] = [
    'A' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_accept_charset: [WCHAR; 15] = [
    'A' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_accept_encoding: [WCHAR; 16] = [
    'A' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_accept_language: [WCHAR; 16] = [
    'A' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_accept_ranges: [WCHAR; 14] = [
    'A' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_age: [WCHAR; 4] = [
    'A' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_allow: [WCHAR; 6] = [
    'A' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_authorization: [WCHAR; 14] = [
    'A' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_cache_control: [WCHAR; 14] = [
    'C' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_connection: [WCHAR; 11] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_base: [WCHAR; 13] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'B' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_encoding: [WCHAR; 17] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_id: [WCHAR; 11] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_language: [WCHAR; 17] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_length: [WCHAR; 15] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_location: [WCHAR; 17] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_md5: [WCHAR; 12] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_range: [WCHAR; 14] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_transfer_encoding: [WCHAR; 26] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_content_type: [WCHAR; 13] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_cookie: [WCHAR; 7] = [
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_date: [WCHAR; 5] = [
    'D' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_from: [WCHAR; 5] = [
    'F' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_etag: [WCHAR; 5] = [
    'E' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_expect: [WCHAR; 7] = [
    'E' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_expires: [WCHAR; 8] = [
    'E' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_host: [WCHAR; 5] = [
    'H' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_if_match: [WCHAR; 9] = [
    'I' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_if_modified_since: [WCHAR; 18] = [
    'I' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_if_none_match: [WCHAR; 14] = [
    'I' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_if_range: [WCHAR; 9] = [
    'I' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_if_unmodified_since: [WCHAR; 20] = [
    'I' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_last_modified: [WCHAR; 14] = [
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_location: [WCHAR; 9] = [
    'L' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_max_forwards: [WCHAR; 13] = [
    'M' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'F' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_mime_version: [WCHAR; 13] = [
    'M' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_pragma: [WCHAR; 7] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_proxy_authenticate: [WCHAR; 19] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_proxy_authorization: [WCHAR; 20] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_proxy_connection: [WCHAR; 17] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_public: [WCHAR; 7] = [
    'P' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_range: [WCHAR; 6] = [
    'R' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_referer: [WCHAR; 8] = [
    'R' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_retry_after: [WCHAR; 12] = [
    'R' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_server: [WCHAR; 7] = [
    'S' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_set_cookie: [WCHAR; 11] = [
    'S' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_status: [WCHAR; 7] = [
    'S' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_transfer_encoding: [WCHAR; 18] = [
    'T' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_unless_modified_since: [WCHAR; 22] = [
    'U' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_upgrade: [WCHAR; 8] = [
    'U' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_uri: [WCHAR; 4] = [
    'U' as i32 as WCHAR,
    'R' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_user_agent: [WCHAR; 11] = [
    'U' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_vary: [WCHAR; 5] = [
    'V' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_via: [WCHAR; 4] = [
    'V' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_warning: [WCHAR; 8] = [
    'W' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attr_www_authenticate: [WCHAR; 17] = [
    'W' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut attribute_table: [*const WCHAR; 75] = unsafe {
    [
        &raw const attr_mime_version as *const WCHAR,
        &raw const attr_content_type as *const WCHAR,
        &raw const attr_content_transfer_encoding as *const WCHAR,
        &raw const attr_content_id as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        &raw const attr_content_length as *const WCHAR,
        &raw const attr_content_language as *const WCHAR,
        &raw const attr_allow as *const WCHAR,
        &raw const attr_public as *const WCHAR,
        &raw const attr_date as *const WCHAR,
        &raw const attr_expires as *const WCHAR,
        &raw const attr_last_modified as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        &raw const attr_uri as *const WCHAR,
        &raw const attr_from as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        &raw const attr_pragma as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        &raw const attr_status as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        &raw const attr_connection as *const WCHAR,
        &raw const attr_accept as *const WCHAR,
        &raw const attr_accept_charset as *const WCHAR,
        &raw const attr_accept_encoding as *const WCHAR,
        &raw const attr_accept_language as *const WCHAR,
        &raw const attr_authorization as *const WCHAR,
        &raw const attr_content_encoding as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        &raw const attr_if_modified_since as *const WCHAR,
        &raw const attr_location as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        &raw const attr_referer as *const WCHAR,
        &raw const attr_retry_after as *const WCHAR,
        &raw const attr_server as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        &raw const attr_user_agent as *const WCHAR,
        &raw const attr_www_authenticate as *const WCHAR,
        &raw const attr_proxy_authenticate as *const WCHAR,
        &raw const attr_accept_ranges as *const WCHAR,
        &raw const attr_set_cookie as *const WCHAR,
        &raw const attr_cookie as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        &raw const attr_age as *const WCHAR,
        &raw const attr_cache_control as *const WCHAR,
        &raw const attr_content_base as *const WCHAR,
        &raw const attr_content_location as *const WCHAR,
        &raw const attr_content_md5 as *const WCHAR,
        &raw const attr_content_range as *const WCHAR,
        &raw const attr_etag as *const WCHAR,
        &raw const attr_host as *const WCHAR,
        &raw const attr_if_match as *const WCHAR,
        &raw const attr_if_none_match as *const WCHAR,
        &raw const attr_if_range as *const WCHAR,
        &raw const attr_if_unmodified_since as *const WCHAR,
        &raw const attr_max_forwards as *const WCHAR,
        &raw const attr_proxy_authorization as *const WCHAR,
        &raw const attr_range as *const WCHAR,
        &raw const attr_transfer_encoding as *const WCHAR,
        &raw const attr_upgrade as *const WCHAR,
        &raw const attr_vary as *const WCHAR,
        &raw const attr_via as *const WCHAR,
        &raw const attr_warning as *const WCHAR,
        &raw const attr_expect as *const WCHAR,
        &raw const attr_proxy_connection as *const WCHAR,
        &raw const attr_unless_modified_since as *const WCHAR,
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
        ::core::ptr::null::<WCHAR>(),
    ]
};

static mut basicW: [WCHAR; 6] = [
    'B' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut ntlmW: [WCHAR; 5] = [
    'N' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut passportW: [WCHAR; 9] = [
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut digestW: [WCHAR; 7] = [
    'D' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut negotiateW: [WCHAR; 10] = [
    'N' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut auth_schemes: [C2RustUnnamed_28; 5] = [
        C2RustUnnamed_28 {
            str_0: &raw const basicW as *const WCHAR,
            len: (::core::mem::size_of::<[WCHAR; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: WINHTTP_AUTH_SCHEME_BASIC as DWORD,
        },
        C2RustUnnamed_28 {
            str_0: &raw const ntlmW as *const WCHAR,
            len: (::core::mem::size_of::<[WCHAR; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: WINHTTP_AUTH_SCHEME_NTLM as DWORD,
        },
        C2RustUnnamed_28 {
            str_0: &raw const passportW as *const WCHAR,
            len: (::core::mem::size_of::<[WCHAR; 9]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: WINHTTP_AUTH_SCHEME_PASSPORT as DWORD,
        },
        C2RustUnnamed_28 {
            str_0: &raw const digestW as *const WCHAR,
            len: (::core::mem::size_of::<[WCHAR; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: WINHTTP_AUTH_SCHEME_DIGEST as DWORD,
        },
        C2RustUnnamed_28 {
            str_0: &raw const negotiateW as *const WCHAR,
            len: (::core::mem::size_of::<[WCHAR; 10]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            scheme: WINHTTP_AUTH_SCHEME_NEGOTIATE as DWORD,
        },
    ];

static mut connection_pool_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut connection_pool_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut connection_pool_debug.ProcessLocksList,
            Blink: &raw mut connection_pool_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 {
            Spare: [0; 1] },
    }};

static mut connection_pool_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const connection_pool_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut connection_pool: list = unsafe {
    list {
        next: &raw const connection_pool as *mut list,
        prev: &raw const connection_pool as *mut list,
    }
};

static mut connection_collector_running: BOOL = 0;

static mut winhttp_typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut winhttp_typeinfo: [*mut ITypeInfo; 1] =
    [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 1];

static mut winhttp_tid_id: [*const IID; 1] = unsafe { [&raw const IID_IWinHttpRequest] };

pub const DEFAULT_KEEP_ALIVE_TIMEOUT: u32 = 30000;

pub const QUERY_MODIFIER_MASK: u32 = WINHTTP_QUERY_FLAG_REQUEST_HEADERS | WINHTTP_QUERY_FLAG_SYSTEMTIME | WINHTTP_QUERY_FLAG_NUMBER;

pub const ESCAPE_FLAG_NON_PRINTABLE: i32 = 0x01;
pub const ESCAPE_FLAG_SPACE: i32 = 0x02;
pub const ESCAPE_FLAG_PERCENT: i32 = 0x04;
pub const ESCAPE_FLAG_UNSAFE: i32 = 0x08;
pub const ESCAPE_FLAG_DEL: i32 = 0x10;
pub const ESCAPE_FLAG_8BIT: i32 = 0x20;
pub const ESCAPE_FLAG_STRIP_CRLF: i32 = 0x40;

pub const ESCAPE_MASK_DEFAULT: i32 = ESCAPE_FLAG_NON_PRINTABLE | ESCAPE_FLAG_SPACE | ESCAPE_FLAG_UNSAFE | ESCAPE_FLAG_DEL | ESCAPE_FLAG_8BIT;

pub const ESCAPE_MASK_PERCENT: i32 = ESCAPE_FLAG_PERCENT | ESCAPE_MASK_DEFAULT;

pub const ESCAPE_MASK_DISABLE: i32 = ESCAPE_FLAG_SPACE | ESCAPE_FLAG_8BIT | ESCAPE_FLAG_STRIP_CRLF;

pub const MAX_REPLY_LEN: u32 = 1460;

pub const INITIAL_HEADER_BUFFER_LEN: u32 = 512;

pub const REQUEST_STATE_INITIALIZED: i32 = 0;
pub const REQUEST_STATE_CANCELLED: i32 = 1;
pub const REQUEST_STATE_OPEN: i32 = 2;
pub const REQUEST_STATE_SENT: i32 = 3;
pub const REQUEST_STATE_RESPONSE_RECEIVED: i32 = 4;

#[repr(C)]
pub struct winhttp_request {
    pub IWinHttpRequest_iface: IWinHttpRequest,
    pub refs: LONG,
    pub cs: CRITICAL_SECTION,
    pub state: i32,
    pub hsession: HINTERNET,
    pub hconnect: HINTERNET,
    pub hrequest: HINTERNET,
    pub data: VARIANT,
    pub verb: *mut WCHAR,
    pub thread: HANDLE,
    pub wait: HANDLE,
    pub cancel: HANDLE,
    pub buffer: *mut i8,
    pub offset: DWORD,
    pub bytes_available: DWORD,
    pub bytes_read: DWORD,
    pub error: DWORD,
    pub logon_policy: DWORD,
    pub disable_feature: DWORD,
    pub resolve_timeout: LONG,
    pub connect_timeout: LONG,
    pub send_timeout: LONG,
    pub receive_timeout: LONG,
    pub proxy: WINHTTP_PROXY_INFO,
    pub async_: BOOL,
    pub url_codepage: UINT,
}
pub type Pwinhttp_request = *mut winhttp_request;

pub const IWinHttpRequest_tid: i32 = 0;
pub const last_tid: i32 = 1;

#[repr(C)]
pub struct stream {
    pub IStream_iface: IStream,
    pub refs: LONG,
    pub data: *mut i8,
    pub pos: ULARGE_INTEGER,
    pub size: ULARGE_INTEGER,
}
pub type Pstream = *mut stream;
unsafe extern "C" fn dequeue_task(request: *mut request) -> *mut task_header {
    let mut task: *mut task_header;
    EnterCriticalSection(&raw mut (*request).task_cs);
    task = (list_head(&raw mut (*request).task_queue) as *mut u8)
        .wrapping_sub(core::mem::offset_of!(task_header, entry)) as *mut task_header;
    if !task.is_null() {
        list_remove(&raw mut (*task).entry);
    }
    LeaveCriticalSection(&raw mut (*request).task_cs);
    return task;
}

unsafe extern "system" fn task_proc(param: LPVOID) -> DWORD {
    let request: *mut request = param as *mut request;
    let mut handles: [HANDLE; 2] = [core::ptr::null_mut(); 2];

    handles[0 as usize] = (*request).task_wait;
    handles[1 as usize] = (*request).task_cancel;
    loop {
        let err: DWORD = WaitForMultipleObjects(
            2,
            handles.as_ptr(),
            (FALSE) as BOOL,
            INFINITE,
        );
        if err == WAIT_OBJECT_0 {
            let mut task: *mut task_header;
            loop {
                task = dequeue_task(request);
                if task.is_null() {
                    break;
                }
                (*task).proc_.unwrap_unchecked()(task);
                release_object(core::ptr::addr_of_mut!((*(*task).request).hdr));
                heap_free(task as *mut core::ffi::c_void);
            }
        } else if err == WAIT_OBJECT_0 + 1 {
            TRACE!(b"exiting\n\0" as *const u8 as *const core::ffi::c_char);
            CloseHandle((*request).task_cancel);
            CloseHandle((*request).task_wait);
            (*(*request).task_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0;
            DeleteCriticalSection(core::ptr::addr_of_mut!((*request).task_cs));
            (*(*request).hdr.vtbl).destroy.unwrap_unchecked()(
                core::ptr::addr_of_mut!((*request).hdr),
            );
            return 0;
        } else {
            ERR!(
                b"wait failed %u (%u)\n\0" as *const u8 as *const core::ffi::c_char,
                err,
                GetLastError(),
            );
        }
    }
    #[allow(unreachable_code)]
    return 0;
}
unsafe extern "C" fn queue_task(task: *mut task_header) -> BOOL {
    let request: *mut request = (*task).request;

    if (*request).task_thread.is_null() {
        (*request).task_wait = CreateEventW(
            core::ptr::null_mut(),
            (FALSE) as BOOL,
            (FALSE) as BOOL,
            core::ptr::null(),
        );
        if (*request).task_wait.is_null() {
            return (FALSE) as BOOL;
        }
        (*request).task_cancel = CreateEventW(
            core::ptr::null_mut(),
            (FALSE) as BOOL,
            (FALSE) as BOOL,
            core::ptr::null(),
        );
        if (*request).task_cancel.is_null() {
            CloseHandle((*request).task_wait);
            (*request).task_wait = core::ptr::null_mut();
            return (FALSE) as BOOL;
        }
        (*request).task_thread = CreateThread(
            core::ptr::null_mut(),
            0,
            Some(task_proc),
            request as PVOID,
            0,
            core::ptr::null_mut(),
        );
        if (*request).task_thread.is_null() {
            CloseHandle((*request).task_wait);
            (*request).task_wait = core::ptr::null_mut();
            CloseHandle((*request).task_cancel);
            (*request).task_cancel = core::ptr::null_mut();
            return (FALSE) as BOOL;
        }
        InitializeCriticalSection(core::ptr::addr_of_mut!((*request).task_cs));
        (*(*request).task_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            b"dll/win32/winhttp/request.c: request.task_cs\0".as_ptr() as DWORD_PTR;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).task_cs));

    list_add_tail(
        core::ptr::addr_of_mut!((*request).task_queue),
        core::ptr::addr_of_mut!((*task).entry),
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).task_cs));

    SetEvent((*request).task_wait);
    return (TRUE) as BOOL;
}
unsafe extern "C" fn free_header(header: *mut header) {
    heap_free((*header).field as *mut core::ffi::c_void);
    heap_free((*header).value as *mut core::ffi::c_void);
    heap_free(header as *mut core::ffi::c_void);
}
unsafe extern "C" fn valid_token_char(c: WCHAR) -> BOOL {
    if c < 32 || c == 127 {
        return (FALSE) as BOOL;
    }
    if matches!(c, 40 | 41 | 60 | 62 | 64 | 44 | 59 | 58 | 92 | 34 | 47 | 91 | 93 | 63 | 61 | 123 | 125 | 32 | 9) {
        return (FALSE) as BOOL;
    }
    (TRUE as i32)
}
unsafe extern "C" fn parse_header(string: *const WCHAR) -> *mut header {
    let mut p: *const WCHAR = string;
    let mut q: *const WCHAR;
    let mut header: *mut header;
    let mut len: core::ffi::c_int;

    q = strchrW(p, ':' as WCHAR);
    if q.is_null() {
        WARN!(b"no ':' in line %s\n\0".as_ptr() as *const core::ffi::c_char, debugstr_w(string));
        return core::ptr::null_mut();
    }
    if q == string {
        WARN!(b"empty field name in line %s\n\0".as_ptr() as *const core::ffi::c_char, debugstr_w(string));
        return core::ptr::null_mut();
    }
    while *p != ':' as WCHAR {
        if valid_token_char(*p) == 0 {
            WARN!(b"invalid character in field name %s\n\0".as_ptr() as *const core::ffi::c_char, debugstr_w(string));
            return core::ptr::null_mut();
        }
        p = p.offset(1);
    }
    len = q.offset_from(string) as core::ffi::c_int;
    header = heap_alloc_zero((core::mem::size_of::<header>() as SIZE_T) as _) as *mut header;
    if header.is_null() {
        return core::ptr::null_mut();
    }
    (*header).field = heap_alloc(
        (((len + 1) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as *mut WCHAR;
    if (*header).field.is_null() {
        heap_free(header as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    memcpy(
        (*header).field as *mut core::ffi::c_void,
        string as *const core::ffi::c_void,
        ((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    );
    *(*header).field.offset(len as isize) = 0 as WCHAR;

    q = q.offset(1);
    while *q == ' ' as WCHAR {
        q = q.offset(1);
    }
    len = strlenW(q) as core::ffi::c_int;

    (*header).value = heap_alloc(
        (((len + 1) as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as *mut WCHAR;
    if (*header).value.is_null() {
        free_header(header);
        return core::ptr::null_mut();
    }
    memcpy(
        (*header).value as *mut core::ffi::c_void,
        q as *const core::ffi::c_void,
        ((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    );
    *(*header).value.offset(len as isize) = 0 as WCHAR;

    return header;
}
unsafe extern "C" fn get_header_index(
    request: *mut request,
    field: *const WCHAR,
    mut requested_index: ::core::ffi::c_int,
    request_only: BOOL,
) -> ::core::ffi::c_int {
    let mut index: ::core::ffi::c_int = 0;
    while (index as u32) < (*request).num_headers {
        let hdr = (*request).headers.offset(index as isize);
        let matched = strcmpiW((*hdr).field, field) == 0
            && !(request_only != 0 && (*hdr).is_request == 0)
            && !(request_only == 0 && (*hdr).is_request != 0);
        if matched {
            if requested_index == 0 {
                break;
            }
            requested_index -= 1;
        }
        index += 1;
    }
    if (index as u32) >= (*request).num_headers {
        index = -1;
    }
    return index;
}
unsafe extern "C" fn insert_header(request: *mut request, header: *mut header) -> BOOL {
    let count: DWORD = (*request).num_headers.wrapping_add(1);
    let mut hdrs: *mut header;
    if !(*request).headers.is_null() {
        hdrs = heap_realloc_zero(
            (*request).headers as LPVOID,
            (core::mem::size_of::<header>() as SIZE_T).wrapping_mul(count as SIZE_T),
        ) as *mut header;
    } else {
        hdrs = heap_alloc_zero((core::mem::size_of::<header>() as SIZE_T) as _) as *mut header;
    }
    if hdrs.is_null() {
        return (FALSE) as BOOL;
    }
    (*request).headers = hdrs;
    (*(*request).headers.offset(count.wrapping_sub(1) as isize)).field =
        strdupW((*header).field);
    (*(*request).headers.offset(count.wrapping_sub(1) as isize)).value =
        strdupW((*header).value);
    (*(*request).headers.offset(count.wrapping_sub(1) as isize)).is_request =
        (*header).is_request;
    (*request).num_headers = count;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn delete_header(request: *mut request, index: DWORD) -> BOOL {
    if (*request).num_headers == 0 {
        return (FALSE) as BOOL;
    }
    if index >= (*request).num_headers {
        return (FALSE) as BOOL;
    }
    (*request).num_headers = (*request).num_headers.wrapping_sub(1);

    heap_free((*(*request).headers.offset(index as isize)).field as *mut core::ffi::c_void);
    heap_free((*(*request).headers.offset(index as isize)).value as *mut core::ffi::c_void);

    memmove(
        (*request).headers.offset(index as isize) as *mut header as *mut core::ffi::c_void,
        (*request).headers.offset(index.wrapping_add(1) as isize) as *mut header
            as *const core::ffi::c_void,
        ((*request).num_headers.wrapping_sub(index) as size_t)
            .wrapping_mul(core::mem::size_of::<header>() as size_t),
    );
    memset(
        (*request).headers.offset((*request).num_headers as isize) as *mut header
            as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<header>() as size_t,
    );
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn process_header(request: *mut request, field: *const WCHAR, value: *const WCHAR, flags: DWORD, request_only: BOOL) -> BOOL {
    let mut index: ::core::ffi::c_int = 0;
    let mut hdr: header = header {
        field: core::ptr::null_mut(),
        value: core::ptr::null_mut(),
        is_request: 0,
    };
    index = get_header_index(request, field, 0 as ::core::ffi::c_int, request_only);
    if index >= 0 {
        if (flags & WINHTTP_ADDREQ_FLAG_ADD_IF_NEW) != 0 {
            return (FALSE) as BOOL;
        }
    }

    if (flags & WINHTTP_ADDREQ_FLAG_REPLACE) != 0 {
        if index >= 0 {
            delete_header(request, index as DWORD);
            if value.is_null() || *value.offset(0 as isize) == 0 {
                return (TRUE) as BOOL;
            }
        } else if (flags & WINHTTP_ADDREQ_FLAG_ADD) == 0 {
            SetLastError(ERROR_WINHTTP_HEADER_NOT_FOUND as DWORD);
            return (FALSE) as BOOL;
        }

        hdr.field = field as *mut WCHAR;
        hdr.value = value as *mut WCHAR;
        hdr.is_request = request_only;
        return insert_header(request, core::ptr::addr_of_mut!(hdr));
    } else if !value.is_null() {
        if ((flags & (WINHTTP_ADDREQ_FLAG_COALESCE_WITH_COMMA | WINHTTP_ADDREQ_FLAG_COALESCE_WITH_SEMICOLON)) != 0)
            && index >= 0
        {
            let mut tmp: *mut WCHAR = core::ptr::null_mut();
            let mut len: ::core::ffi::c_int = 0;
            let mut len_orig: ::core::ffi::c_int = 0;
            let mut len_value: ::core::ffi::c_int = 0;
            let header: *mut header = (*request).headers.offset(index as isize);

            len_orig = strlenW((*header).value) as ::core::ffi::c_int;
            len_value = strlenW(value) as ::core::ffi::c_int;

            len = len_orig + len_value + 2;
            tmp = heap_realloc(
                (*header).value as *mut ::core::ffi::c_void,
                (((len + 1) as SIZE_T)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
            ) as *mut WCHAR;
            if tmp.is_null() {
                return (FALSE) as BOOL;
            }
            (*header).value = tmp;

            let fresh15 = len_orig;
            len_orig = len_orig + 1;
            *(*header).value.offset(fresh15 as isize) = if (flags & WINHTTP_ADDREQ_FLAG_COALESCE_WITH_COMMA) != 0 {
                ',' as WCHAR
            } else {
                ';' as WCHAR
            };

            let fresh16 = len_orig;
            len_orig = len_orig + 1;
            *(*header).value.offset(fresh16 as isize) = ' ' as WCHAR;

            memcpy(
                (*header).value.offset(len_orig as isize) as *mut ::core::ffi::c_void,
                value as *const ::core::ffi::c_void,
                (len_value as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
            );
            *(*header).value.offset(len as isize) = 0 as WCHAR;
            return (TRUE) as BOOL;
        } else {
            hdr.field = field as *mut WCHAR;
            hdr.value = value as *mut WCHAR;
            hdr.is_request = request_only;
            return insert_header(request, core::ptr::addr_of_mut!(hdr));
        }
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn add_request_headers(request: *mut request, headers: *const WCHAR, mut len: DWORD, flags: DWORD) -> BOOL {
    let mut ret: BOOL = FALSE as BOOL;
    let mut buffer: *mut WCHAR;
    let mut p: *mut WCHAR;
    let mut q: *mut WCHAR;
    let mut header: *mut header;

    if len == !(0 as DWORD) {
        len = strlenW(headers) as DWORD;
    }
    if len == 0 {
        return TRUE as BOOL;
    }
    buffer = heap_alloc(
        ((len.wrapping_add(1 as DWORD) as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as *mut WCHAR;
    if buffer.is_null() {
        return FALSE as BOOL;
    }
    memcpy(
        buffer as *mut ::core::ffi::c_void,
        headers as *const ::core::ffi::c_void,
        ((len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    );
    *buffer.offset(len as isize) = 0 as WCHAR;

    p = buffer;
    loop {
        q = p;
        while *q != 0 {
            if *q.offset(0 as isize) == '\n' as WCHAR
                && *q.offset(1 as isize) == '\r' as WCHAR
            {
                *q.offset(0 as isize) = '\r' as WCHAR;
                *q.offset(1 as isize) = '\n' as WCHAR;
            }
            if *q.offset(0 as isize) == '\r' as WCHAR
                && *q.offset(1 as isize) == '\n' as WCHAR
            {
                break;
            }
            q = q.offset(1);
        }
        if *p == 0 {
            break;
        }
        if *q == '\r' as WCHAR {
            *q = 0 as WCHAR;
            q = q.offset(2 as isize); /* jump over \r\n */
        }
        header = parse_header(p);
        if !header.is_null() {
            ret = process_header(
                request,
                (*header).field,
                (*header).value,
                flags,
                TRUE as BOOL,
            );
            free_header(header);
        }
        p = q;
        if ret == 0 {
            break;
        }
    }

    heap_free(buffer as *mut ::core::ffi::c_void);
    ret
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpAddRequestHeaders(hrequest: HINTERNET, headers: LPCWSTR, len: DWORD, flags: DWORD) -> BOOL {
    let mut ret: BOOL;
    let mut request: *mut request;

    if headers.is_null() || len == 0 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    request = grab_object(hrequest) as *mut request;
    if request.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }
    if (*request).hdr.type_ != WINHTTP_HANDLE_TYPE_REQUEST {
        release_object(core::ptr::addr_of_mut!((*request).hdr));
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE);
        return (FALSE) as BOOL;
    }

    ret = add_request_headers(request, headers as *const WCHAR, len, flags);

    release_object(core::ptr::addr_of_mut!((*request).hdr));
    if ret != 0 {
        SetLastError(ERROR_SUCCESS);
    }
    return ret;
}
unsafe extern "C" fn build_absolute_request_path(request: *mut request, path: *mut *const WCHAR) -> *mut WCHAR {
    static HTTP: [WCHAR; 5] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0000];
    static HTTPS: [WCHAR; 6] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x0000];
    static FMT: [WCHAR; 8] = [0x0025u16, 0x0073, 0x003A, 0x002F, 0x002F, 0x0025, 0x0073, 0x0000];
    let mut scheme: *const WCHAR;
    let mut ret: *mut WCHAR;
    let mut len: core::ffi::c_int;

    scheme = if (if !(*request).netconn.is_null() {
        (*(*request).netconn).secure as DWORD
    } else {
        (*request).hdr.flags & WINHTTP_FLAG_SECURE
    }) != 0 {
        core::ptr::addr_of!(HTTPS) as *const WCHAR
    } else {
        core::ptr::addr_of!(HTTP) as *const WCHAR
    };

    len = strlenW(scheme) as core::ffi::c_int
        + strlenW((*(*request).connect).hostname) as core::ffi::c_int
        + 4;
    if (*(*request).connect).hostport != 0 {
        len += 6;
    }

    len += strlenW((*request).path) as core::ffi::c_int;
    ret = heap_alloc(((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _)
        as *mut WCHAR;
    if !ret.is_null() {
        len = sprintfW(
            ret,
            core::ptr::addr_of!(FMT) as *const WCHAR,
            scheme,
            (*(*request).connect).hostname,
        );
        if (*(*request).connect).hostport != 0 {
            static PORT_FMT: [WCHAR; 4] = [0x003Au16, 0x0025, 0x0075, 0x0000];
            len += sprintfW(
                ret.offset(len as isize),
                core::ptr::addr_of!(PORT_FMT) as *const WCHAR,
                (*(*request).connect).hostport as core::ffi::c_int,
            );
        }
        strcpyW(ret.offset(len as isize), (*request).path);
        if !path.is_null() {
            *path = ret.offset(len as isize);
        }
    }

    ret
}
unsafe extern "C" fn build_request_string(request: *mut request) -> *mut WCHAR {
    static spaceW: [u16; 2] = [0x0020u16, 0x0000];
    static crlfW: [u16; 3] = ['\r' as u16, '\n' as u16, 0];
    static colonW: [u16; 3] = [':' as u16, ' ' as u16, 0];
    static twocrlfW: [u16; 5] = [0x000Du16, 0x000A, 0x000D, 0x000A, 0x0000];
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut i: u32;
    let mut len: u32;

    if strcmpiW((*(*request).connect).hostname, (*(*request).connect).servername) == 0 {
        path = (*request).path;
    } else {
        path = build_absolute_request_path(request, core::ptr::null_mut());
        if path.is_null() {
            return core::ptr::null_mut();
        }
    }

    len = (strlenW((*request).verb) + 1) as u32;
    len += (strlenW(path) + 1) as u32;
    len += strlenW((*request).version) as u32;

    i = 0;
    while i < (*request).num_headers {
        if (*(*request).headers.add(i as usize)).is_request != 0 {
            len += (strlenW((*(*request).headers.add(i as usize)).field)
                + strlenW((*(*request).headers.add(i as usize)).value)
                + 4) as u32;
        }
        i += 1;
    }
    len += 4;

    ret = heap_alloc(
        (((len + 1) as SIZE_T)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as *mut WCHAR;
    if !ret.is_null() {
        strcpyW(ret, (*request).verb);
        strcatW(ret, spaceW.as_ptr() as *mut WCHAR);
        strcatW(ret, path);
        strcatW(ret, spaceW.as_ptr() as *mut WCHAR);
        strcatW(ret, (*request).version);

        i = 0;
        while i < (*request).num_headers {
            if (*(*request).headers.add(i as usize)).is_request != 0 {
                strcatW(ret, crlfW.as_ptr() as *mut WCHAR);
                strcatW(ret, (*(*request).headers.add(i as usize)).field);
                strcatW(ret, colonW.as_ptr() as *mut WCHAR);
                strcatW(ret, (*(*request).headers.add(i as usize)).value);
            }
            i += 1;
        }
        strcatW(ret, twocrlfW.as_ptr() as *mut WCHAR);
    }

    if path != (*request).path {
        heap_free(path as *mut core::ffi::c_void);
    }
    ret
}
unsafe extern "C" fn query_headers(
    request: *mut request,
    level: DWORD,
    name: *const WCHAR,
    buffer: *mut ::core::ffi::c_void,
    buflen: *mut DWORD,
    index: *mut DWORD,
) -> BOOL {
    let mut header: *mut header = core::ptr::null_mut::<header>();
    let mut request_only: BOOL = 0;
    let mut ret: BOOL = FALSE as BOOL;
    let mut requested_index: ::core::ffi::c_int = 0;
    let mut header_index: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut attr: DWORD = 0;
    let mut len: DWORD = 0;

    request_only = (level & (WINHTTP_QUERY_FLAG_REQUEST_HEADERS as DWORD)) as BOOL;
    requested_index = if !index.is_null() {
        *index as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };

    attr = level & !(QUERY_MODIFIER_MASK as DWORD);
    if attr == WINHTTP_QUERY_CUSTOM as DWORD {
        header_index = get_header_index(request, name, requested_index, request_only);
    } else if attr == WINHTTP_QUERY_RAW_HEADERS as DWORD {
        let mut headers: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut p: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut q: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        if request_only != 0 {
            headers = build_request_string(request);
        } else {
            headers = (*request).raw_headers;
        }

        p = headers;
        if p.is_null() {
            return FALSE as BOOL;
        }
        len = 0 as DWORD;
        while *p != 0 {
            if *p != '\r' as WCHAR {
                len = len.wrapping_add(1);
            }
            p = p.offset(1);
        }

        if buffer.is_null()
            || (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
                > *buflen as usize
        {
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
        } else {
            p = headers;
            q = buffer as *mut WCHAR;
            while *p != 0 {
                if *p != '\r' as WCHAR {
                    *q = *p;
                } else {
                    *q = 0 as WCHAR;
                    p = p.offset(1);
                }
                p = p.offset(1);
                q = q.offset(1);
            }
            TRACE!(b"returning data: %s\n\0".as_ptr() as PCHAR, debugstr_wn(buffer as *const WCHAR, len as i32));
            if len != 0 {
                len = len.wrapping_sub(1);
            }
            ret = TRUE as BOOL;
        }
        *buflen = (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        if request_only != 0 {
            heap_free(headers as *mut ::core::ffi::c_void);
        }
        return ret;
    } else if attr == WINHTTP_QUERY_RAW_HEADERS_CRLF as DWORD {
        let mut headers: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        if request_only != 0 {
            headers = build_request_string(request);
        } else {
            headers = (*request).raw_headers;
        }

        if headers.is_null() {
            return FALSE as BOOL;
        }
        len = (strlenW(headers) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        if buffer.is_null()
            || (len as usize).wrapping_add(core::mem::size_of::<WCHAR>()) > *buflen as usize
        {
            len = len.wrapping_add(core::mem::size_of::<WCHAR>() as DWORD);
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
        } else {
            memcpy(
                buffer,
                headers as *const ::core::ffi::c_void,
                (len as usize).wrapping_add(core::mem::size_of::<WCHAR>()),
            );
            TRACE!(b"returning data: %s\n\0".as_ptr() as PCHAR, debugstr_wn(buffer as *const WCHAR, (len / core::mem::size_of::<WCHAR>() as DWORD) as i32));
            ret = TRUE as BOOL;
        }
        *buflen = len;
        if request_only != 0 {
            heap_free(headers as *mut ::core::ffi::c_void);
        }
        return ret;
    } else if attr == WINHTTP_QUERY_VERSION as DWORD {
        len = (strlenW((*request).version) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        if buffer.is_null()
            || (len as usize).wrapping_add(core::mem::size_of::<WCHAR>()) > *buflen as usize
        {
            len = len.wrapping_add(core::mem::size_of::<WCHAR>() as DWORD);
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
        } else {
            strcpyW(buffer as *mut WCHAR, (*request).version);
            TRACE!(b"returning string: %s\n\0".as_ptr() as PCHAR, debugstr_w(buffer as *const WCHAR));
            ret = TRUE as BOOL;
        }
        *buflen = len;
        return ret;
    } else if attr == WINHTTP_QUERY_STATUS_TEXT as DWORD {
        len = (strlenW((*request).status_text) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        if buffer.is_null()
            || (len as usize).wrapping_add(core::mem::size_of::<WCHAR>()) > *buflen as usize
        {
            len = len.wrapping_add(core::mem::size_of::<WCHAR>() as DWORD);
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
        } else {
            strcpyW(buffer as *mut WCHAR, (*request).status_text);
            TRACE!(b"returning string: %s\n\0".as_ptr() as PCHAR, debugstr_w(buffer as *const WCHAR));
            ret = TRUE as BOOL;
        }
        *buflen = len;
        return ret;
    } else if attr == WINHTTP_QUERY_REQUEST_METHOD as DWORD {
        len = (strlenW((*request).verb) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        if buffer.is_null()
            || (len as usize).wrapping_add(core::mem::size_of::<WCHAR>()) > *buflen as usize
        {
            len = len.wrapping_add(core::mem::size_of::<WCHAR>() as DWORD);
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
        } else {
            strcpyW(buffer as *mut WCHAR, (*request).verb);
            TRACE!(b"returning string: %s\n\0".as_ptr() as PCHAR, debugstr_w(buffer as *const WCHAR));
            ret = TRUE as BOOL;
        }
        *buflen = len;
        return ret;
    } else {
        if attr as usize >= ARRAY_SIZE!(attribute_table) as usize {
            SetLastError(ERROR_INVALID_PARAMETER);
            return FALSE as BOOL;
        }
        if attribute_table[attr as usize].is_null() {
            FIXME!(b"attribute %u not implemented\n\0".as_ptr() as PCHAR, attr as c_int);
            SetLastError(ERROR_WINHTTP_HEADER_NOT_FOUND);
            return FALSE as BOOL;
        }
        TRACE!(b"attribute %s\n\0".as_ptr() as PCHAR, debugstr_w(attribute_table[attr as usize]));
        header_index = get_header_index(
            request,
            attribute_table[attr as usize],
            requested_index,
            request_only,
        );
    }

    if header_index >= 0 as ::core::ffi::c_int {
        header = (*request).headers.offset(header_index as isize) as *mut header;
    }
    if header.is_null() || (request_only != 0 && (*header).is_request == 0) {
        SetLastError(ERROR_WINHTTP_HEADER_NOT_FOUND);
        return FALSE as BOOL;
    }
    if (level & (WINHTTP_QUERY_FLAG_NUMBER as DWORD)) != 0 {
        if buffer.is_null()
            || core::mem::size_of::<::core::ffi::c_int>() > *buflen as usize
        {
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
        } else {
            let number: *mut ::core::ffi::c_int = buffer as *mut ::core::ffi::c_int;
            *number = atoiW((*header).value);
            TRACE!(b"returning number: %d\n\0".as_ptr() as PCHAR, *number as c_int);
            ret = TRUE as BOOL;
        }
        *buflen = core::mem::size_of::<::core::ffi::c_int>() as DWORD;
    } else if (level & (WINHTTP_QUERY_FLAG_SYSTEMTIME as DWORD)) != 0 {
        let st: *mut SYSTEMTIME = buffer as *mut SYSTEMTIME;
        if buffer.is_null() || core::mem::size_of::<SYSTEMTIME>() > *buflen as usize {
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
        } else {
            ret = WinHttpTimeToSystemTime((*header).value as LPCWSTR, st);
            if ret != 0 {
                TRACE!(b"returning time: %04d/%02d/%02d - %d - %02d:%02d:%02d.%02d\n\0".as_ptr() as PCHAR, (*st).wYear as c_int, (*st).wMonth as c_int, (*st).wDay as c_int, (*st).wDayOfWeek as c_int, (*st).wHour as c_int, (*st).wMinute as c_int, (*st).wSecond as c_int, (*st).wMilliseconds as c_int);
            }
        }
        *buflen = core::mem::size_of::<SYSTEMTIME>() as DWORD;
    } else if !(*header).value.is_null() {
        len = (strlenW((*header).value) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        if buffer.is_null()
            || (len as usize).wrapping_add(core::mem::size_of::<WCHAR>()) > *buflen as usize
        {
            len = len.wrapping_add(core::mem::size_of::<WCHAR>() as DWORD);
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
        } else {
            strcpyW(buffer as *mut WCHAR, (*header).value);
            TRACE!(b"returning string: %s\n\0".as_ptr() as PCHAR, debugstr_w(buffer as *const WCHAR));
            ret = TRUE as BOOL;
        }
        *buflen = len;
    }
    if ret != 0 && !index.is_null() {
        *index = (*index).wrapping_add(1 as DWORD);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpQueryHeaders(
    hrequest: HINTERNET,
    level: DWORD,
    name: LPCWSTR,
    buffer: LPVOID,
    buflen: LPDWORD,
    index: LPDWORD,
) -> BOOL {
    let mut ret: BOOL;
    let mut request: *mut request;

    request = grab_object(hrequest) as *mut request;
    if request.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }
    if (*request).hdr.type_ != WINHTTP_HANDLE_TYPE_REQUEST {
        release_object(&raw mut (*request).hdr);
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE);
        return (FALSE) as BOOL;
    }

    ret = query_headers(
        request,
        level,
        name as *const WCHAR,
        buffer as *mut ::core::ffi::c_void,
        buflen as *mut DWORD,
        index as *mut DWORD,
    );

    release_object(&raw mut (*request).hdr);
    if ret != 0 {
        SetLastError(ERROR_SUCCESS);
    }
    return ret;
}
unsafe extern "C" fn scheme_from_flag(flag: DWORD) -> auth_scheme {
    let mut i: core::ffi::c_int = 0 as core::ffi::c_int;
    while (i as usize) < (ARRAY_SIZE!(auth_schemes) as usize) {
        if flag == auth_schemes[i as usize].scheme {
            return i as auth_scheme;
        }
        i += 1;
    }
    return SCHEME_INVALID as auth_scheme;
}
unsafe extern "C" fn auth_scheme_from_header(header: *const WCHAR) -> DWORD {
    let mut i: ::core::ffi::c_uint = 0;
    while (i as usize) < (ARRAY_SIZE!(auth_schemes) as usize) {
        if strncmpiW(header, auth_schemes[i as usize].str_0, auth_schemes[i as usize].len as usize) == 0
            && (*header.offset(auth_schemes[i as usize].len as isize) == ' ' as WCHAR
                || *header.offset(auth_schemes[i as usize].len as isize) == 0)
        {
            return auth_schemes[i as usize].scheme;
        }
        i = i.wrapping_add(1);
    }
    return 0;
}
unsafe extern "C" fn query_auth_schemes(request: *mut request, level: DWORD, supported: *mut DWORD, first: *mut DWORD) -> BOOL {
    let mut index: DWORD = 0;
    let mut supported_schemes: DWORD = 0;
    let mut first_scheme: DWORD = 0;
    let mut ret: BOOL = (FALSE) as BOOL;

    loop {
        let mut buffer: *mut WCHAR;
        let mut size: DWORD;
        let mut scheme: DWORD;

        size = 0;
        query_headers(request, level, core::ptr::null(), core::ptr::null_mut(), &raw mut size, &raw mut index);
        if GetLastError() != ERROR_INSUFFICIENT_BUFFER {
            break;
        }

        buffer = heap_alloc((size as SIZE_T) as _) as *mut WCHAR;
        if buffer.is_null() {
            return (FALSE) as BOOL;
        }
        if query_headers(request, level, core::ptr::null(), buffer as *mut ::core::ffi::c_void, &raw mut size, &raw mut index) == 0 {
            heap_free(buffer as *mut ::core::ffi::c_void);
            return (FALSE) as BOOL;
        }
        scheme = auth_scheme_from_header(buffer);
        heap_free(buffer as *mut ::core::ffi::c_void);
        if scheme == 0 {
            continue;
        }

        if first_scheme == 0 {
            first_scheme = scheme;
        }
        supported_schemes |= scheme;

        ret = (TRUE) as BOOL;
    }

    if ret != 0 {
        *supported = supported_schemes;
        *first = first_scheme;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpQueryAuthSchemes(hrequest: HINTERNET, supported: LPDWORD, first: LPDWORD, target: LPDWORD) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut request: *mut request;

    request = grab_object(hrequest) as *mut request;
    if request.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }
    if (*request).hdr.type_ != WINHTTP_HANDLE_TYPE_REQUEST {
        release_object(core::ptr::addr_of_mut!((*request).hdr));
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE);
        return (FALSE) as BOOL;
    }
    if supported.is_null() || first.is_null() || target.is_null() {
        release_object(core::ptr::addr_of_mut!((*request).hdr));
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    if query_auth_schemes(request, WINHTTP_QUERY_WWW_AUTHENTICATE, supported as *mut DWORD, first as *mut DWORD) != 0 {
        *target = WINHTTP_AUTH_TARGET_SERVER;
        ret = (TRUE) as BOOL;
    } else if query_auth_schemes(request, WINHTTP_QUERY_PROXY_AUTHENTICATE, supported as *mut DWORD, first as *mut DWORD) != 0 {
        *target = WINHTTP_AUTH_TARGET_PROXY;
        ret = (TRUE) as BOOL;
    } else {
        SetLastError(ERROR_INVALID_OPERATION);
    }

    release_object(core::ptr::addr_of_mut!((*request).hdr));
    if ret != 0 {
        SetLastError(ERROR_SUCCESS);
    }
    return ret;
}
unsafe extern "C" fn encode_base64(mut bin: *const ::core::ffi::c_char, mut len: UINT, base64: *mut WCHAR) -> UINT {
    let mut n: UINT = 0 as UINT;
    let mut x: UINT;
    const BASE64ENC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    while len > 0 as UINT {
        *base64.offset(n as isize) = BASE64ENC[((((*bin.offset(0 as isize)) as ::core::ffi::c_int) & 0xfc as ::core::ffi::c_int) >> 2 as ::core::ffi::c_int) as usize] as WCHAR;
        n = n.wrapping_add(1);
        x = ((((*bin.offset(0 as isize)) as ::core::ffi::c_int) & 3 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as UINT;

        if len == 1 as UINT {
            *base64.offset(n as isize) = BASE64ENC[x as usize] as WCHAR;
            n = n.wrapping_add(1);
            *base64.offset(n as isize) = '=' as WCHAR;
            n = n.wrapping_add(1);
            *base64.offset(n as isize) = '=' as WCHAR;
            n = n.wrapping_add(1);
            break;
        }
        *base64.offset(n as isize) = BASE64ENC[(x | ((((*bin.offset(1 as isize)) as ::core::ffi::c_int) & 0xf0 as ::core::ffi::c_int) >> 4 as ::core::ffi::c_int) as UINT) as usize] as WCHAR;
        n = n.wrapping_add(1);
        x = ((((*bin.offset(1 as isize)) as ::core::ffi::c_int) & 0x0f as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as UINT;

        if len == 2 as UINT {
            *base64.offset(n as isize) = BASE64ENC[x as usize] as WCHAR;
            n = n.wrapping_add(1);
            *base64.offset(n as isize) = '=' as WCHAR;
            n = n.wrapping_add(1);
            break;
        }
        *base64.offset(n as isize) = BASE64ENC[(x | ((((*bin.offset(2 as isize)) as ::core::ffi::c_int) & 0xc0 as ::core::ffi::c_int) >> 6 as ::core::ffi::c_int) as UINT) as usize] as WCHAR;
        n = n.wrapping_add(1);

        *base64.offset(n as isize) = BASE64ENC[(((*bin.offset(2 as isize)) as ::core::ffi::c_int) & 0x3f as ::core::ffi::c_int) as usize] as WCHAR;
        n = n.wrapping_add(1);
        bin = bin.offset(3 as isize);
        len = len.wrapping_sub(3 as UINT);
    }
    *base64.offset(n as isize) = 0 as WCHAR;
    return n;
}
unsafe extern "C" fn decode_char(c: WCHAR) -> core::ffi::c_char {
    let c = c as i32;
    if c >= 'A' as i32 && c <= 'Z' as i32 {
        return (c - 'A' as i32) as core::ffi::c_char;
    }
    if c >= 'a' as i32 && c <= 'z' as i32 {
        return (c - 'a' as i32 + 26) as core::ffi::c_char;
    }
    if c >= '0' as i32 && c <= '9' as i32 {
        return (c - '0' as i32 + 52) as core::ffi::c_char;
    }
    if c == '+' as i32 {
        return 62 as core::ffi::c_char;
    }
    if c == '/' as i32 {
        return 63 as core::ffi::c_char;
    }
    64 as core::ffi::c_char
}
unsafe extern "C" fn decode_base64(base64: *const WCHAR, mut len: ::core::ffi::c_uint, buf: *mut ::core::ffi::c_char) -> ::core::ffi::c_uint {
    let mut i: ::core::ffi::c_uint = 0;
    let mut c0: ::core::ffi::c_char = 0;
    let mut c1: ::core::ffi::c_char = 0;
    let mut c2: ::core::ffi::c_char = 0;
    let mut c3: ::core::ffi::c_char = 0;
    let mut p: *const WCHAR = base64;

    while len > 4 {
        c0 = decode_char(*p.offset(0 as isize));
        if (c0 as ::core::ffi::c_int) > 63 {
            return 0;
        }
        c1 = decode_char(*p.offset(1 as isize));
        if (c1 as ::core::ffi::c_int) > 63 {
            return 0;
        }
        c2 = decode_char(*p.offset(2 as isize));
        if (c2 as ::core::ffi::c_int) > 63 {
            return 0;
        }
        c3 = decode_char(*p.offset(3 as isize));
        if (c3 as ::core::ffi::c_int) > 63 {
            return 0;
        }

        if !buf.is_null() {
            *buf.offset(i.wrapping_add(0) as isize) =
                (((c0 as ::core::ffi::c_int) << 2)
                    | ((c1 as ::core::ffi::c_int) >> 4)) as ::core::ffi::c_char;
            *buf.offset(i.wrapping_add(1) as isize) =
                (((c1 as ::core::ffi::c_int) << 4)
                    | ((c2 as ::core::ffi::c_int) >> 2)) as ::core::ffi::c_char;
            *buf.offset(i.wrapping_add(2) as isize) =
                (((c2 as ::core::ffi::c_int) << 6)
                    | (c3 as ::core::ffi::c_int)) as ::core::ffi::c_char;
        }
        len = len.wrapping_sub(4);
        i = i.wrapping_add(3);
        p = p.offset(4 as isize);
    }

    if *p.offset(2 as isize) == '=' as WCHAR {
        c0 = decode_char(*p.offset(0 as isize));
        if (c0 as ::core::ffi::c_int) > 63 {
            return 0;
        }
        c1 = decode_char(*p.offset(1 as isize));
        if (c1 as ::core::ffi::c_int) > 63 {
            return 0;
        }

        if !buf.is_null() {
            *buf.offset(i as isize) =
                (((c0 as ::core::ffi::c_int) << 2)
                    | ((c1 as ::core::ffi::c_int) >> 4)) as ::core::ffi::c_char;
        }
        i = i.wrapping_add(1);
    } else if *p.offset(3 as isize) == '=' as WCHAR {
        c0 = decode_char(*p.offset(0 as isize));
        if (c0 as ::core::ffi::c_int) > 63 {
            return 0;
        }
        c1 = decode_char(*p.offset(1 as isize));
        if (c1 as ::core::ffi::c_int) > 63 {
            return 0;
        }
        c2 = decode_char(*p.offset(2 as isize));
        if (c2 as ::core::ffi::c_int) > 63 {
            return 0;
        }

        if !buf.is_null() {
            *buf.offset(i.wrapping_add(0) as isize) =
                (((c0 as ::core::ffi::c_int) << 2)
                    | ((c1 as ::core::ffi::c_int) >> 4)) as ::core::ffi::c_char;
            *buf.offset(i.wrapping_add(1) as isize) =
                (((c1 as ::core::ffi::c_int) << 4)
                    | ((c2 as ::core::ffi::c_int) >> 2)) as ::core::ffi::c_char;
        }
        i = i.wrapping_add(2);
    } else {
        c0 = decode_char(*p.offset(0 as isize));
        if (c0 as ::core::ffi::c_int) > 63 {
            return 0;
        }
        c1 = decode_char(*p.offset(1 as isize));
        if (c1 as ::core::ffi::c_int) > 63 {
            return 0;
        }
        c2 = decode_char(*p.offset(2 as isize));
        if (c2 as ::core::ffi::c_int) > 63 {
            return 0;
        }
        c3 = decode_char(*p.offset(3 as isize));
        if (c3 as ::core::ffi::c_int) > 63 {
            return 0;
        }

        if !buf.is_null() {
            *buf.offset(i.wrapping_add(0) as isize) =
                (((c0 as ::core::ffi::c_int) << 2)
                    | ((c1 as ::core::ffi::c_int) >> 4)) as ::core::ffi::c_char;
            *buf.offset(i.wrapping_add(1) as isize) =
                (((c1 as ::core::ffi::c_int) << 4)
                    | ((c2 as ::core::ffi::c_int) >> 2)) as ::core::ffi::c_char;
            *buf.offset(i.wrapping_add(2) as isize) =
                (((c2 as ::core::ffi::c_int) << 6)
                    | (c3 as ::core::ffi::c_int)) as ::core::ffi::c_char;
        }
        i = i.wrapping_add(3);
    }
    return i;
}
unsafe extern "C" fn alloc_authinfo() -> *mut authinfo {
    let mut ret: *mut authinfo = core::ptr::null_mut::<authinfo>();
    ret = heap_alloc((core::mem::size_of::<authinfo>() as SIZE_T) as _) as *mut authinfo;
    if ret.is_null() {
        return core::ptr::null_mut::<authinfo>();
    }
    SecInvalidateHandle(&raw mut (*ret).cred as PSecHandle);
    SecInvalidateHandle(&raw mut (*ret).ctx as PSecHandle);
    memset(
        &raw mut (*ret).exp as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<TimeStamp>() as size_t,
    );
    (*ret).scheme = 0;
    (*ret).attr = 0;
    (*ret).max_token = 0;
    (*ret).data = core::ptr::null_mut::<core::ffi::c_char>();
    (*ret).data_len = 0;
    (*ret).finished = (FALSE as i32);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn destroy_authinfo(authinfo: *mut authinfo) {
    if authinfo.is_null() {
        return;
    }

    if SecIsValidHandle(core::ptr::addr_of_mut!((*authinfo).ctx)) {
        DeleteSecurityContext(core::ptr::addr_of_mut!((*authinfo).ctx));
    }
    if SecIsValidHandle(core::ptr::addr_of_mut!((*authinfo).cred)) {
        FreeCredentialsHandle(core::ptr::addr_of_mut!((*authinfo).cred));
    }

    heap_free((*authinfo).data as *mut core::ffi::c_void);
    heap_free(authinfo as *mut core::ffi::c_void);
}
unsafe extern "C" fn get_authvalue(request: *mut request, level: DWORD, scheme: DWORD, buffer: *mut WCHAR, len: DWORD) -> BOOL {
    let mut size: DWORD = 0;
    let mut index: DWORD = 0;
    loop {
        size = len;
        if query_headers(request, level, core::ptr::null(), buffer as *mut ::core::ffi::c_void, &mut size, &mut index) == 0 {
            return (FALSE) as BOOL;
        }
        if auth_scheme_from_header(buffer) == scheme {
            break;
        }
    }
    (TRUE as i32)
}
unsafe extern "C" fn do_authorization(request: *mut request, target: DWORD, scheme_flag: DWORD) -> BOOL {
    let mut authinfo: *mut authinfo = core::ptr::null_mut();
    let mut auth_ptr: *mut *mut authinfo = core::ptr::null_mut();
    let scheme: auth_scheme = scheme_from_flag(scheme_flag);
    let mut auth_target: *const WCHAR = core::ptr::null();
    let mut username: *const WCHAR = core::ptr::null();
    let mut password: *const WCHAR = core::ptr::null();
    let mut auth_value: [WCHAR; 2048] = [0; 2048];
    let mut auth_reply: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = core::mem::size_of::<[WCHAR; 2048]>() as DWORD;
    let mut len_scheme: DWORD = 0;
    let mut flags: DWORD = 0;
    let mut ret: BOOL = 0;
    let mut has_auth_value: BOOL = 0;

    if scheme as ::core::ffi::c_int == SCHEME_INVALID as ::core::ffi::c_int {
        return (FALSE) as BOOL;
    }

    match target {
        WINHTTP_AUTH_TARGET_SERVER => {
            has_auth_value = get_authvalue(
                request,
                WINHTTP_QUERY_WWW_AUTHENTICATE,
                scheme_flag,
                auth_value.as_mut_ptr(),
                len,
            );
            auth_ptr = core::ptr::addr_of_mut!((*request).authinfo);
            auth_target = attr_authorization.as_ptr();
            if !(*request).creds[TARGET_SERVER as usize][scheme as usize]
                .username
                .is_null()
            {
                if scheme as ::core::ffi::c_int != SCHEME_BASIC as ::core::ffi::c_int
                    && has_auth_value == 0
                {
                    return (FALSE) as BOOL;
                }
                username = (*request).creds[TARGET_SERVER as usize][scheme as usize].username;
                password = (*request).creds[TARGET_SERVER as usize][scheme as usize].password;
            } else {
                if has_auth_value == 0 {
                    return (FALSE) as BOOL;
                }
                username = (*(*request).connect).username;
                password = (*(*request).connect).password;
            }
        }
        WINHTTP_AUTH_TARGET_PROXY => {
            if get_authvalue(
                request,
                WINHTTP_QUERY_PROXY_AUTHENTICATE,
                scheme_flag,
                auth_value.as_mut_ptr(),
                len,
            ) == 0
            {
                return (FALSE) as BOOL;
            }
            auth_ptr = core::ptr::addr_of_mut!((*request).proxy_authinfo);
            auth_target = attr_proxy_authorization.as_ptr();
            if !(*request).creds[TARGET_PROXY as usize][scheme as usize]
                .username
                .is_null()
            {
                username = (*request).creds[TARGET_PROXY as usize][scheme as usize].username;
                password = (*request).creds[TARGET_PROXY as usize][scheme as usize].password;
            } else {
                username = (*(*(*request).connect).session).proxy_username;
                password = (*(*(*request).connect).session).proxy_password;
            }
        }
        _ => {
            WARN!(b"unknown target %x\n\0".as_ptr() as PCHAR, target);
            return (FALSE) as BOOL;
        }
    }
    authinfo = *auth_ptr;

    match scheme as ::core::ffi::c_int {
        SCHEME_BASIC => {
            let mut userlen: ::core::ffi::c_int = 0;
            let mut passlen: ::core::ffi::c_int = 0;

            if username.is_null() || password.is_null() {
                return (FALSE) as BOOL;
            }
            if (authinfo.is_null() && {
                authinfo = alloc_authinfo();
                authinfo.is_null()
            }) || (*authinfo).finished != 0
            {
                return (FALSE) as BOOL;
            }

            userlen = WideCharToMultiByte(
                CP_UTF8 as UINT,
                0 as DWORD,
                username as LPCWSTR,
                strlenW(username) as ::core::ffi::c_int,
                core::ptr::null_mut(),
                0 as ::core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
            passlen = WideCharToMultiByte(
                CP_UTF8 as UINT,
                0 as DWORD,
                password as LPCWSTR,
                strlenW(password) as ::core::ffi::c_int,
                core::ptr::null_mut(),
                0 as ::core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            );

            (*authinfo).data_len =
                (userlen + 1 as ::core::ffi::c_int + passlen) as ::core::ffi::c_uint;
            (*authinfo).data =
                heap_alloc(((*authinfo).data_len as SIZE_T) as _) as *mut ::core::ffi::c_char;
            if (*authinfo).data.is_null() {
                return (FALSE) as BOOL;
            }

            WideCharToMultiByte(
                CP_UTF8 as UINT,
                0 as DWORD,
                username as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                (*authinfo).data as LPSTR,
                userlen,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
            *(*authinfo).data.offset(userlen as isize) = ':' as ::core::ffi::c_char;
            WideCharToMultiByte(
                CP_UTF8 as UINT,
                0 as DWORD,
                password as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                (*authinfo)
                    .data
                    .offset(userlen as isize)
                    .offset(1 as isize),
                passlen,
                core::ptr::null(),
                core::ptr::null_mut(),
            );

            (*authinfo).scheme = SCHEME_BASIC;
            (*authinfo).finished = (TRUE as i32);
        }
        SCHEME_NTLM | SCHEME_NEGOTIATE => {
            let mut status: SECURITY_STATUS = 0;
            let mut out_desc: SecBufferDesc = core::mem::zeroed();
            let mut in_desc: SecBufferDesc = core::mem::zeroed();
            let mut out: SecBuffer = core::mem::zeroed();
            let mut in_buf: SecBuffer = core::mem::zeroed();
            let mut flags_0: ULONG = (ISC_REQ_CONNECTION
                | ISC_REQ_USE_DCE_STYLE
                | ISC_REQ_MUTUAL_AUTH
                | ISC_REQ_DELEGATE) as ULONG;
            let mut p: *const WCHAR = core::ptr::null();
            let mut first: BOOL = (FALSE) as BOOL;

            if authinfo.is_null() {
                let mut exp: TimeStamp = core::mem::zeroed();
                let mut id: SEC_WINNT_AUTH_IDENTITY_W = core::mem::zeroed();
                let mut domain: *mut WCHAR = core::ptr::null_mut();
                let mut user: *mut WCHAR = core::ptr::null_mut();

                if username.is_null()
                    || password.is_null()
                    || {
                        authinfo = alloc_authinfo();
                        authinfo.is_null()
                    }
                {
                    return (FALSE) as BOOL;
                }

                first = (TRUE) as BOOL;
                domain = username as *mut WCHAR;
                user = strchrW(username, '\\' as WCHAR) as *mut WCHAR;

                if !user.is_null() {
                    user = user.offset(1);
                } else {
                    user = username as *mut WCHAR;
                    domain = core::ptr::null_mut();
                }

                id.Flags = SEC_WINNT_AUTH_IDENTITY_UNICODE as ULONG;
                id.User = user as *mut ::core::ffi::c_ushort;
                id.UserLength = strlenW(user) as ULONG;
                id.Domain = domain as *mut ::core::ffi::c_ushort;
                id.DomainLength = if !domain.is_null() {
                    (user.offset_from(domain) - 1 as isize) as ULONG
                } else {
                    0 as ULONG
                };
                id.Password = password as *mut WCHAR as *mut ::core::ffi::c_ushort;
                id.PasswordLength = strlenW(password) as ULONG;

                status = AcquireCredentialsHandleW(
                    core::ptr::null_mut(),
                    auth_schemes[scheme as usize].str_0 as *mut SEC_WCHAR,
                    SECPKG_CRED_OUTBOUND as ULONG,
                    core::ptr::null_mut(),
                    &mut id as *mut _ as PVOID,
                    None,
                    core::ptr::null_mut(),
                    &mut (*authinfo).cred,
                    &mut exp,
                );
                if status == SEC_E_OK {
                    let mut info: PSecPkgInfoW = core::ptr::null_mut();
                    status = QuerySecurityPackageInfoW(
                        auth_schemes[scheme as usize].str_0 as *mut SEC_WCHAR,
                        &mut info,
                    );
                    if status == SEC_E_OK {
                        (*authinfo).max_token = (*info).cbMaxToken;
                        FreeContextBuffer(info as PVOID);
                    }
                }
                if status != SEC_E_OK {
                    WARN!(
                        b"AcquireCredentialsHandleW for scheme %s failed with error 0x%08x\n\0"
                            .as_ptr() as PCHAR,
                        debugstr_w(auth_schemes[scheme as usize].str_0),
                        status,
                    );
                    heap_free(authinfo as *mut ::core::ffi::c_void);
                    return (FALSE) as BOOL;
                }
                (*authinfo).scheme = scheme;
            } else if (*authinfo).finished != 0 {
                return (FALSE) as BOOL;
            }

            if strlenW(auth_value.as_mut_ptr()) < auth_schemes[(*authinfo).scheme as usize].len as usize
                || strncmpiW(
                    auth_value.as_mut_ptr(),
                    auth_schemes[(*authinfo).scheme as usize].str_0,
                    auth_schemes[(*authinfo).scheme as usize].len as usize,
                ) != 0
            {
                ERR!(
                    b"authentication scheme changed from %s to %s\n\0".as_ptr() as PCHAR,
                    debugstr_w(auth_schemes[(*authinfo).scheme as usize].str_0),
                    debugstr_w(auth_value.as_mut_ptr()),
                );
                destroy_authinfo(authinfo);
                *auth_ptr = core::ptr::null_mut();
                return (FALSE) as BOOL;
            }

            in_buf.BufferType = SECBUFFER_TOKEN as ULONG;
            in_buf.cbBuffer = 0 as ULONG;
            in_buf.pvBuffer = core::ptr::null_mut();

            in_desc.ulVersion = 0 as ULONG;
            in_desc.cBuffers = 1 as ULONG;
            in_desc.pBuffers = &mut in_buf as PSecBuffer;

            p = auth_value.as_ptr().offset(auth_schemes[scheme as usize].len as isize);
            if *p == ' ' as WCHAR {
                p = p.offset(1);
                let len_0: ::core::ffi::c_int = strlenW(p) as ::core::ffi::c_int;
                in_buf.cbBuffer = decode_base64(
                    p,
                    len_0 as ::core::ffi::c_uint,
                    core::ptr::null_mut(),
                ) as ULONG;
                in_buf.pvBuffer = heap_alloc((in_buf.cbBuffer as SIZE_T) as _);
                if in_buf.pvBuffer.is_null() {
                    destroy_authinfo(authinfo);
                    *auth_ptr = core::ptr::null_mut();
                    return FALSE as BOOL;
                }
                decode_base64(
                    p,
                    len_0 as ::core::ffi::c_uint,
                    in_buf.pvBuffer as *mut ::core::ffi::c_char,
                );
            }

            out.BufferType = SECBUFFER_TOKEN as ULONG;
            out.cbBuffer = (*authinfo).max_token;
            out.pvBuffer = heap_alloc(((*authinfo).max_token as SIZE_T) as _);
            if out.pvBuffer.is_null() {
                heap_free(in_buf.pvBuffer);
                destroy_authinfo(authinfo);
                *auth_ptr = core::ptr::null_mut();
                return (FALSE) as BOOL;
            }

            out_desc.ulVersion = 0 as ULONG;
            out_desc.cBuffers = 1 as ULONG;
            out_desc.pBuffers = &mut out as PSecBuffer;

            status = InitializeSecurityContextW(
                if first != 0 {
                    &mut (*authinfo).cred
                } else {
                    core::ptr::null_mut()
                },
                if first != 0 {
                    core::ptr::null_mut()
                } else {
                    &mut (*authinfo).ctx
                },
                if first != 0 {
                    (*(*request).connect).servername as *mut SEC_WCHAR
                } else {
                    core::ptr::null_mut()
                },
                flags_0,
                0 as ULONG,
                SECURITY_NETWORK_DREP as ULONG,
                if !in_buf.pvBuffer.is_null() {
                    &mut in_desc
                } else {
                    core::ptr::null_mut()
                },
                0 as ULONG,
                &mut (*authinfo).ctx,
                &mut out_desc,
                &mut (*authinfo).attr,
                &mut (*authinfo).exp,
            );
            heap_free(in_buf.pvBuffer);

            if status == SEC_E_OK {
                heap_free((*authinfo).data as *mut ::core::ffi::c_void);
                (*authinfo).data = out.pvBuffer as *mut ::core::ffi::c_char;
                (*authinfo).data_len = out.cbBuffer as ::core::ffi::c_uint;
                (*authinfo).finished = (TRUE as i32);
            } else if status == SEC_I_CONTINUE_NEEDED {
                heap_free((*authinfo).data as *mut ::core::ffi::c_void);
                (*authinfo).data = out.pvBuffer as *mut ::core::ffi::c_char;
                (*authinfo).data_len = out.cbBuffer as ::core::ffi::c_uint;
            } else {
                ERR!(
                    b"InitializeSecurityContextW failed with error 0x%08x\n\0".as_ptr() as PCHAR,
                    status,
                );
                heap_free(out.pvBuffer);
                destroy_authinfo(authinfo);
                *auth_ptr = core::ptr::null_mut();
                return (FALSE) as BOOL;
            }
        }
        _ => {
            ERR!(
                b"invalid scheme %u\n\0".as_ptr() as PCHAR,
                scheme as ::core::ffi::c_int,
            );
            return (FALSE) as BOOL;
        }
    }

    *auth_ptr = authinfo;

    len_scheme = auth_schemes[(*authinfo).scheme as usize].len as DWORD;
    len = len_scheme
        + 1 as DWORD
        + (((*authinfo).data_len as DWORD + 2 as DWORD)
            * 4 as DWORD)
            / 3 as DWORD;
    auth_reply = heap_alloc(
        (((len + 1 as DWORD) as SIZE_T)
            * core::mem::size_of::<WCHAR>() as SIZE_T) as _,
    ) as *mut WCHAR;
    if auth_reply.is_null() {
        return (FALSE) as BOOL;
    }

    memcpy(
        auth_reply as *mut ::core::ffi::c_void,
        auth_schemes[(*authinfo).scheme as usize].str_0 as *const ::core::ffi::c_void,
        ((len_scheme as SIZE_T) * core::mem::size_of::<WCHAR>() as SIZE_T) as _,
    );
    *auth_reply.offset(len_scheme as isize) = ' ' as WCHAR;
    encode_base64(
        (*authinfo).data as *const ::core::ffi::c_char,
        (*authinfo).data_len,
        auth_reply.offset(len_scheme as isize + 1 as isize),
    );

    flags = (WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE) as DWORD;
    ret = process_header(
        request,
        auth_target,
        auth_reply,
        flags,
        TRUE as BOOL,
    );
    heap_free(auth_reply as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn build_proxy_connect_string(request: *mut request) -> *mut WCHAR {
    static fmtW: [u16; 6] = [0x0025u16, 0x0073, 0x003A, 0x0025, 0x0075, 0x0000];
    static connectW: [u16; 8] = [0x0043u16, 0x004F, 0x004E, 0x004E, 0x0045, 0x0043, 0x0054, 0x0000];
    static spaceW: [u16; 2] = [0x0020u16, 0x0000];
    static crlfW: [u16; 3] = ['\r' as u16, '\n' as u16, 0];
    static colonW: [u16; 3] = [':' as u16, ' ' as u16, 0];
    static twocrlfW: [u16; 5] = [0x000Du16, 0x000A, 0x000D, 0x000A, 0x0000];
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut host: *mut WCHAR;
    let mut i: u32;
    let mut len: i32;

    host = heap_alloc(
        (((strlenW((*(*request).connect).hostname) + 7)
            * core::mem::size_of::<WCHAR>()) as SIZE_T) as _,
    ) as *mut WCHAR;
    if host.is_null() {
        return core::ptr::null_mut();
    }
    len = sprintfW(
        host,
        fmtW.as_ptr(),
        (*(*request).connect).hostname,
        (*(*request).connect).hostport as i32,
    );

    len += ARRAY_SIZE!(connectW) as i32;
    len += ARRAY_SIZE!(http1_1) as i32;

    i = 0;
    while i < (*request).num_headers {
        if (*(*request).headers.add(i as usize)).is_request != 0 {
            len += (strlenW((*(*request).headers.add(i as usize)).field)
                + strlenW((*(*request).headers.add(i as usize)).value)
                + 4) as i32;
        }
        i += 1;
    }
    len += 4 as i32;

    ret = heap_alloc(
        (((len + 1) as SIZE_T)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as *mut WCHAR;
    if !ret.is_null() {
        strcpyW(ret, connectW.as_ptr());
        strcatW(ret, spaceW.as_ptr());
        strcatW(ret, host);
        strcatW(ret, spaceW.as_ptr());
        strcatW(ret, http1_1.as_ptr());

        i = 0;
        while i < (*request).num_headers {
            if (*(*request).headers.add(i as usize)).is_request != 0 {
                strcatW(ret, crlfW.as_ptr());
                strcatW(ret, (*(*request).headers.add(i as usize)).field);
                strcatW(ret, colonW.as_ptr());
                strcatW(ret, (*(*request).headers.add(i as usize)).value);
            }
            i += 1;
        }
        strcatW(ret, twocrlfW.as_ptr());
    }

    heap_free(host as *mut core::ffi::c_void);
    ret
}
unsafe extern "C" fn secure_proxy_connect(request: *mut request) -> BOOL {
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut strA: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut len: core::ffi::c_int = 0;
    let mut bytes_sent: core::ffi::c_int = 0;
    let mut ret: BOOL;

    str = build_proxy_connect_string(request);
    if str.is_null() {
        return (FALSE) as BOOL;
    }
    strA = strdupWA(str);
    heap_free(str as *mut core::ffi::c_void);
    if strA.is_null() {
        return (FALSE) as BOOL;
    }

    len = strlen(strA) as core::ffi::c_int;
    ret = netconn_send(
        (*request).netconn,
        strA as *const core::ffi::c_void,
        len as usize,
        &mut bytes_sent,
    );
    heap_free(strA as *mut core::ffi::c_void);
    if ret != 0 {
        ret = read_reply(request);
    }

    ret
}
unsafe extern "C" fn addr_to_str(addr: *mut sockaddr_storage) -> *mut WCHAR {
    let mut buf = [0 as ::core::ffi::c_char; (INET6_ADDRSTRLEN as _)];
    let mut src: *mut ::core::ffi::c_void = core::ptr::null_mut();

    match ((*addr).ss_family as i32) as u32 {
        AF_INET => {
            src = core::ptr::addr_of_mut!((*(addr as *mut sockaddr_in)).sin_addr) as *mut ::core::ffi::c_void;
        }
        AF_INET6 => {
            src = core::ptr::addr_of_mut!((*(addr as *mut sockaddr_in6)).sin6_addr) as *mut ::core::ffi::c_void;
        }
        _ => {
            WARN!("unsupported address family %d\n", (*addr).ss_family as core::ffi::c_uint);
            return core::ptr::null_mut();
        }
    }

    if inet_ntop(
        (*addr).ss_family as INT,
        src,
        buf.as_mut_ptr() as PSTR,
        ::core::mem::size_of::<[::core::ffi::c_char; (INET6_ADDRSTRLEN as _)]>() as size_t,
    )
    .is_null()
    {
        return core::ptr::null_mut();
    }

    strdupAW(buf.as_ptr())
}
#[no_mangle]
pub unsafe extern "C" fn release_host(host: *mut hostdata) {
    let mut ref_0: LONG = 0;
    EnterCriticalSection(&raw mut connection_pool_cs);
    (*host).ref_ -= 1;
    ref_0 = (*host).ref_;
    if ref_0 == 0 {
        list_remove(&raw mut (*host).entry);
    }
    LeaveCriticalSection(&raw mut connection_pool_cs);
    if ref_0 != 0 {
        return;
    }
    assert!(list_empty(&raw mut (*host).connections) != 0);
    heap_free((*host).hostname as *mut core::ffi::c_void);
    heap_free(host as *mut core::ffi::c_void);
}

unsafe extern "system" fn connection_collector(arg: LPVOID) -> DWORD {
    let _ = arg;
    let mut remaining_connections: u32;
    let mut netconn: *mut netconn;
    let mut next_netconn: *mut netconn;
    let mut host: *mut hostdata;
    let mut next_host: *mut hostdata;
    let mut now: ULONGLONG;

    loop {
        Sleep(5000);
        remaining_connections = 0;
        now = GetTickCount64();

        EnterCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));

        host = ((*core::ptr::addr_of_mut!(connection_pool)).next as *mut u8)
            .sub(core::mem::offset_of!(hostdata, entry)) as *mut hostdata;
        next_host = (((*host).entry.next as *mut u8)
            .sub(core::mem::offset_of!(hostdata, entry))) as *mut hostdata;
        while core::ptr::addr_of_mut!((*host).entry)
            != core::ptr::addr_of_mut!(connection_pool)
        {
            netconn = (((*host).connections.next as *mut u8)
                .sub(core::mem::offset_of!(netconn, entry))) as *mut netconn;
            next_netconn = (((*netconn).entry.next as *mut u8)
                .sub(core::mem::offset_of!(netconn, entry))) as *mut netconn;
            while core::ptr::addr_of_mut!((*netconn).entry)
                != core::ptr::addr_of_mut!((*host).connections)
            {
                if (*netconn).keep_until < now {
                    list_remove(core::ptr::addr_of_mut!((*netconn).entry));
                    netconn_close(netconn);
                } else {
                    remaining_connections = remaining_connections.wrapping_add(1);
                }
                netconn = next_netconn;
                next_netconn = (((*netconn).entry.next as *mut u8)
                    .sub(core::mem::offset_of!(netconn, entry))) as *mut netconn;
            }
            host = next_host;
            next_host = (((*host).entry.next as *mut u8)
                .sub(core::mem::offset_of!(hostdata, entry))) as *mut hostdata;
        }

        if remaining_connections == 0 {
            connection_collector_running = (FALSE as i32);
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!(connection_pool_cs));
        if !(remaining_connections != 0) {
            break;
        }
    }

    // DECLSPEC_NORETURN, declared `-> !`: nothing follows it in the C either.
    FreeLibraryAndExitThread(winhttp_instance as HMODULE, 0 as DWORD)
}
unsafe extern "C" fn cache_connection(netconn: *mut netconn) {
    EnterCriticalSection(&raw mut connection_pool_cs);

    (*netconn).keep_until = GetTickCount64().wrapping_add((DEFAULT_KEEP_ALIVE_TIMEOUT as _));
    list_add_head(
        &raw mut (*(*netconn).host).connections,
        &raw mut (*netconn).entry,
    );

    if connection_collector_running == 0 {
        let mut module: HMODULE = core::ptr::null_mut();
        let mut thread: HANDLE = core::ptr::null_mut();

        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
            winhttp_instance as LPCWSTR,
            &raw mut module,
        );

        thread = CreateThread(
            core::ptr::null_mut(),
            0,
            Some(connection_collector),
            core::ptr::null_mut(),
            0,
            core::ptr::null_mut(),
        );
        if !thread.is_null() {
            CloseHandle(thread);
            connection_collector_running = (TRUE as i32);
        } else {
            FreeLibrary(winhttp_instance as HMODULE);
        }
    }

    LeaveCriticalSection(&raw mut connection_pool_cs);
}
unsafe extern "C" fn map_secure_protocols(mask: DWORD) -> DWORD {
    let mut ret: DWORD = 0 as DWORD;
    if (mask & (WINHTTP_FLAG_SECURE_PROTOCOL_SSL2 as DWORD)) != 0 {
        ret |= SP_PROT_SSL2_CLIENT as DWORD;
    }
    if (mask & (WINHTTP_FLAG_SECURE_PROTOCOL_SSL3 as DWORD)) != 0 {
        ret |= SP_PROT_SSL3_CLIENT as DWORD;
    }
    if (mask & (WINHTTP_FLAG_SECURE_PROTOCOL_TLS1 as DWORD)) != 0 {
        ret |= SP_PROT_TLS1_CLIENT as DWORD;
    }
    if (mask & (WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_1 as DWORD)) != 0 {
        ret |= SP_PROT_TLS1_1_CLIENT as DWORD;
    }
    if (mask & (WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 as DWORD)) != 0 {
        ret |= SP_PROT_TLS1_2_CLIENT as DWORD;
    }
    return ret;
}
unsafe extern "C" fn ensure_cred_handle(request: *mut request) -> BOOL {
    let mut status: SECURITY_STATUS = SEC_E_OK;

    if (*request).cred_handle_initialized != 0 {
        return (TRUE) as BOOL;
    }

    if (*request).cred_handle_initialized == 0 {
        let mut cred: SCHANNEL_CRED = core::mem::zeroed();
        memset(
            &raw mut cred as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<SCHANNEL_CRED>() as size_t,
        );
        cred.dwVersion = SCHANNEL_CRED_VERSION as DWORD;
        cred.grbitEnabledProtocols =
            map_secure_protocols((*(*(*request).connect).session).secure_protocols);
        if !(*request).client_cert.is_null() {
            cred.paCred = core::ptr::addr_of_mut!((*request).client_cert) as *mut PCCERT_CONTEXT;
            cred.cCreds = 1 as DWORD;
        }
        status = AcquireCredentialsHandleW(
            core::ptr::null_mut::<SEC_WCHAR>(),
            (UNISP_NAME_W).as_mut_ptr() as *mut SEC_WCHAR,
            SECPKG_CRED_OUTBOUND as ULONG,
            core::ptr::null_mut::<_LUID>(),
            &raw mut cred as PVOID,
            None,
            core::ptr::null_mut(),
            &raw mut (*request).cred_handle,
            core::ptr::null_mut::<SECURITY_INTEGER>(),
        );
        if status == SEC_E_OK {
            (*request).cred_handle_initialized = (TRUE as i32);
        }
    }

    if status != SEC_E_OK {
        WARN!(
            b"AcquireCredentialsHandleW failed: 0x%08x\n\0".as_ptr() as *const core::ffi::c_char,
            status,
        );
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn open_connection(request: *mut request) -> BOOL {
    let is_secure: BOOL = ((*request).hdr.flags & (WINHTTP_FLAG_SECURE as DWORD)) as BOOL;
    let mut host: *mut hostdata = core::ptr::null_mut();
    let mut iter: *mut hostdata = core::ptr::null_mut();
    let mut netconn: *mut netconn = core::ptr::null_mut();
    let mut connect: *mut connect = core::ptr::null_mut();
    let mut addressW: *mut WCHAR = core::ptr::null_mut();
    let mut port: INTERNET_PORT = 0;
    let mut len: DWORD = 0;

    'work: {
        if !(*request).netconn.is_null() {
            break 'work;
        }
        connect = (*request).connect;
        port = (if (*connect).serverport as ::core::ffi::c_int != 0 {
            (*connect).serverport as ::core::ffi::c_int
        } else if ((*request).hdr.flags & (WINHTTP_FLAG_SECURE as DWORD)) != 0 {
            443 as ::core::ffi::c_int
        } else {
            80 as ::core::ffi::c_int
        }) as INTERNET_PORT;

        EnterCriticalSection(&raw mut connection_pool_cs);

        iter = ((*(&raw mut connection_pool)).next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(hostdata, entry) as isize),
        ) as *mut hostdata;
        while &raw mut (*iter).entry != &raw mut connection_pool {
            if (*iter).port == port
                && strcmpW((*connect).servername, (*iter).hostname) == 0
                && ((is_secure == 0) == ((*iter).secure == 0))
            {
                host = iter;
                (*host).ref_ += 1;
                break;
            }
            iter = ((*iter).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(hostdata, entry) as isize),
            ) as *mut hostdata;
        }

        if host.is_null() {
            host = heap_alloc((core::mem::size_of::<hostdata>() as SIZE_T) as _) as *mut hostdata;
            if !host.is_null() {
                (*host).ref_ = 1 as LONG;
                (*host).secure = is_secure;
                (*host).port = port;
                list_init(&raw mut (*host).connections);
                (*host).hostname = strdupW((*connect).servername);
                if !(*host).hostname.is_null() {
                    list_add_head(&raw mut connection_pool, &raw mut (*host).entry);
                } else {
                    heap_free(host as LPVOID);
                    host = core::ptr::null_mut();
                }
            }
        }

        LeaveCriticalSection(&raw mut connection_pool_cs);

        if host.is_null() {
            return FALSE as BOOL;
        }

        loop {
            EnterCriticalSection(&raw mut connection_pool_cs);
            if list_empty(&raw mut (*host).connections) == 0 {
                netconn = (list_head(&raw mut (*host).connections) as *mut ::core::ffi::c_char)
                    .offset(-(core::mem::offset_of!(netconn, entry) as isize))
                    as *mut netconn;
                list_remove(&raw mut (*netconn).entry);
            }
            LeaveCriticalSection(&raw mut connection_pool_cs);
            if netconn.is_null() {
                break;
            }
            if netconn_is_alive(netconn) != 0 {
                break;
            }
            netconn_close(netconn);
            netconn = core::ptr::null_mut();
        }

        if (*connect).resolved == 0 && !netconn.is_null() {
            (*connect).sockaddr = (*netconn).sockaddr;
            (*connect).resolved = TRUE as BOOL;
        }

        if (*connect).resolved == 0 {
            len = (strlenW((*host).hostname) as DWORD + 1 as DWORD) as DWORD;
            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_RESOLVING_NAME as DWORD,
                (*host).hostname as LPVOID,
                len,
            );

            if netconn_resolve(
                (*host).hostname,
                port,
                &raw mut (*connect).sockaddr,
                (*request).resolve_timeout,
            ) == 0
            {
                release_host(host);
                return FALSE as BOOL;
            }
            (*connect).resolved = TRUE as BOOL;

            addressW = addr_to_str(&raw mut (*connect).sockaddr);
            if addressW.is_null() {
                release_host(host);
                return FALSE as BOOL;
            }
            len = (strlenW(addressW) as DWORD + 1 as DWORD) as DWORD;
            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_NAME_RESOLVED as DWORD,
                addressW as LPVOID,
                len,
            );
        }

        if netconn.is_null() {
            if addressW.is_null() {
                addressW = addr_to_str(&raw mut (*connect).sockaddr);
                if addressW.is_null() {
                    release_host(host);
                    return FALSE as BOOL;
                }
            }

            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_CONNECTING_TO_SERVER as DWORD,
                addressW as LPVOID,
                0 as DWORD,
            );

            netconn = netconn_create(
                host,
                &raw mut (*connect).sockaddr,
                (*request).connect_timeout,
            );
            if netconn.is_null() {
                heap_free(addressW as LPVOID);
                release_host(host);
                return FALSE as BOOL;
            }
            netconn_set_timeout(netconn, TRUE as BOOL, (*request).send_timeout);
            netconn_set_timeout(netconn, FALSE as BOOL, (*request).receive_response_timeout);

            (*request).netconn = netconn;

            if is_secure != 0 {
                if !(*(*connect).session).proxy_server.is_null()
                    && strcmpiW((*connect).hostname, (*connect).servername) != 0
                {
                    if secure_proxy_connect(request) == 0 {
                        (*request).netconn = core::ptr::null_mut();
                        heap_free(addressW as LPVOID);
                        netconn_close(netconn);
                        return FALSE as BOOL;
                    }
                }

                CertFreeCertificateContext((*request).server_cert as PCCERT_CONTEXT);
                (*request).server_cert = core::ptr::null::<CERT_CONTEXT>();

                if ensure_cred_handle(request) == 0
                    || netconn_secure_connect(
                        netconn,
                        (*connect).hostname,
                        (*request).security_flags,
                        &raw mut (*request).cred_handle,
                        (*request).check_revocation,
                    ) == 0
                {
                    (*request).netconn = core::ptr::null_mut();
                    heap_free(addressW as LPVOID);
                    netconn_close(netconn);
                    return FALSE as BOOL;
                }
            }

            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_CONNECTED_TO_SERVER as DWORD,
                addressW as LPVOID,
                strlenW(addressW) as DWORD + 1 as DWORD,
            );
        } else {
            netconn_set_timeout(netconn, TRUE as BOOL, (*request).send_timeout);
            netconn_set_timeout(netconn, FALSE as BOOL, (*request).receive_response_timeout);
            (*request).netconn = netconn;
        }

        if (*netconn).secure != 0 {
            (*request).server_cert = netconn_get_certificate(netconn) as *const CERT_CONTEXT;
            if (*request).server_cert.is_null() {
                heap_free(addressW as LPVOID);
                netconn_close(netconn);
                return FALSE as BOOL;
            }
        }
    }

    (*request).read_size = 0 as DWORD;
    (*request).read_pos = (*request).read_size;
    (*request).read_chunked = FALSE as BOOL;
    (*request).read_chunked_size = !(0 as ::core::ffi::c_uint) as BOOL;
    (*request).read_chunked_eof = FALSE as BOOL;
    heap_free(addressW as LPVOID);
    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn close_connection(request: *mut request) {
    if (*request).netconn.is_null() {
        return;
    }
    send_callback(core::ptr::addr_of_mut!((*request).hdr), WINHTTP_CALLBACK_STATUS_CLOSING_CONNECTION, core::ptr::null_mut(), 0);
    netconn_close((*request).netconn);
    (*request).netconn = core::ptr::null_mut();
    send_callback(core::ptr::addr_of_mut!((*request).hdr), WINHTTP_CALLBACK_STATUS_CONNECTION_CLOSED, core::ptr::null_mut(), 0);
}
unsafe extern "C" fn add_host_header(request: *mut request, modifier: DWORD) -> BOOL {
    let mut ret: BOOL;
    let mut len: DWORD;
    let mut host: *mut WCHAR;
    static fmt: [WCHAR; 6] = [0x0025u16, 0x0073, 0x003A, 0x0025, 0x0075, 0x0000];
    let connect = (*request).connect;
    let mut port: INTERNET_PORT;

    port = (if (*connect).hostport != 0 {
        (*connect).hostport as DWORD
    } else if (*request).hdr.flags & WINHTTP_FLAG_SECURE != 0 {
        443
    } else {
        80
    }) as INTERNET_PORT;

    if port as core::ffi::c_int == (INTERNET_DEFAULT_HTTP_PORT as i32) || port as core::ffi::c_int == (INTERNET_DEFAULT_HTTPS_PORT as i32)
    {
        return process_header(
            request,
            &raw const attr_host as *const WCHAR,
            (*connect).hostname,
            modifier,
            (TRUE) as BOOL,
        );
    }
    len = strlenW((*connect).hostname) as DWORD + 7;
    host = heap_alloc(((len as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as _) as *mut WCHAR;
    if host.is_null() {
        return (FALSE) as BOOL;
    }
    sprintfW(host, fmt.as_ptr(), (*connect).hostname, port as core::ffi::c_int);
    ret = process_header(
        request,
        &raw const attr_host as *const WCHAR,
        host,
        modifier,
        (TRUE) as BOOL,
    );
    heap_free(host as *mut core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn clear_response_headers(request: *mut request) {
    let mut i: DWORD = 0;
    while i < (*request).num_headers {
        let header = (*request).headers.add(i as usize);
        if !(*header).field.is_null() {
            if !(*header).value.is_null() {
                if (*header).is_request == 0 {
                    delete_header(request, i);
                    i = i.wrapping_sub(1);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn remove_data(request: *mut request, count: core::ffi::c_int) {
    (*request).read_size = (*request).read_size.wrapping_sub(count as DWORD);
    if (*request).read_size == 0 {
        (*request).read_pos = 0;
    } else {
        (*request).read_pos = (*request).read_pos.wrapping_add(count as DWORD);
    }
}
unsafe extern "C" fn read_more_data(mut request: *mut request, mut maxlen: ::core::ffi::c_int, mut notify: BOOL) -> BOOL {
    let mut len: ::core::ffi::c_int = 0;
    let mut ret: BOOL = 0;
    if (*request).read_chunked_eof != 0 {
        return (FALSE) as BOOL;
    }
    // DIVERGES from the C (no check): the read twin of write_data's guard. WinHttpReadData
    // on a request that never connected reaches here through refill_buffer (its content
    // length is still unknown, so end_of_read_data is false) and netconn_recv would read a
    // NULL netconn. Same answer as receive_response gives.
    if (*request).netconn.is_null() {
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_STATE as DWORD);
        return (FALSE) as BOOL;
    }
    if (*request).read_size != 0 && (*request).read_pos != 0 {
        memmove(
            &raw mut (*request).read_buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (&raw mut (*request).read_buf as *mut ::core::ffi::c_char)
                .offset((*request).read_pos as isize) as *const ::core::ffi::c_void,
            (*request).read_size as size_t,
        );
        (*request).read_pos = 0;
    }
    if maxlen == -1 {
        maxlen = ::core::mem::size_of::<[::core::ffi::c_char; 8192]>() as ::core::ffi::c_int;
    }
    if notify != 0 {
        send_callback(
            &raw mut (*request).hdr,
            WINHTTP_CALLBACK_STATUS_RECEIVING_RESPONSE,
            NULL,
            0,
        );
    }
    ret = netconn_recv(
        (*request).netconn,
        (&raw mut (*request).read_buf as *mut ::core::ffi::c_char)
            .offset((*request).read_size as isize) as *mut ::core::ffi::c_void,
        (maxlen as DWORD).wrapping_sub((*request).read_size) as size_t,
        0,
        &raw mut len,
    );
    if notify != 0 {
        send_callback(
            &raw mut (*request).hdr,
            WINHTTP_CALLBACK_STATUS_RESPONSE_RECEIVED,
            &raw mut len as LPVOID,
            ::core::mem::size_of::<::core::ffi::c_int>() as DWORD,
        );
    }
    (*request).read_size = (*request).read_size.wrapping_add(len as DWORD);
    return ret;
}
unsafe extern "C" fn discard_eol(request: *mut request, notify: BOOL) -> BOOL {
    loop {
        let buf_start: *mut core::ffi::c_char =
            core::ptr::addr_of_mut!((*request).read_buf).cast::<core::ffi::c_char>().offset((*request).read_pos as isize);
        let eol: *mut core::ffi::c_char = memchr(
            buf_start as *const core::ffi::c_void,
            '\n' as core::ffi::c_int,
            (*request).read_size as usize,
        ) as *mut core::ffi::c_char;
        if !eol.is_null() {
            remove_data(
                request,
                eol.offset(1 as isize).offset_from(buf_start) as core::ffi::c_int,
            );
            break;
        }
        (*request).read_size = 0 as DWORD;
        (*request).read_pos = (*request).read_size;
        if read_more_data(request, -(1 as core::ffi::c_int), notify) == 0 {
            return (FALSE) as BOOL;
        }
        if (*request).read_size == 0 {
            break;
        }
    }
    (TRUE as i32)
}
unsafe extern "C" fn start_next_chunk(request: *mut request, notify: BOOL) -> BOOL {
    let mut chunk_size: DWORD = 0 as DWORD;

    assert!((*request).read_chunked_size == 0 || (*request).read_chunked_size as DWORD == !(0 as DWORD));

    if (*request).read_chunked_eof != 0 {
        return (FALSE) as BOOL;
    }

    if (*request).read_chunked_size == 0 && discard_eol(request, notify) == 0 {
        return (FALSE) as BOOL;
    }

    loop {
        while (*request).read_size != 0 {
            let ch: ::core::ffi::c_char = (*request).read_buf[(*request).read_pos as usize];
            if ch as ::core::ffi::c_int >= '0' as i32 && ch as ::core::ffi::c_int <= '9' as i32 {
                chunk_size = chunk_size
                    .wrapping_mul(16 as DWORD)
                    .wrapping_add(ch as DWORD)
                    .wrapping_sub('0' as i32 as DWORD);
            } else if ch as ::core::ffi::c_int >= 'a' as i32 && ch as ::core::ffi::c_int <= 'f' as i32 {
                chunk_size = chunk_size
                    .wrapping_mul(16 as DWORD)
                    .wrapping_add(ch as DWORD)
                    .wrapping_sub('a' as i32 as DWORD)
                    .wrapping_add(10 as DWORD);
            } else if ch as ::core::ffi::c_int >= 'A' as i32 && ch as ::core::ffi::c_int <= 'F' as i32 {
                chunk_size = chunk_size
                    .wrapping_mul(16 as DWORD)
                    .wrapping_add(ch as DWORD)
                    .wrapping_sub('A' as i32 as DWORD)
                    .wrapping_add(10 as DWORD);
            } else if ch as ::core::ffi::c_int == ';' as i32
                || ch as ::core::ffi::c_int == '\r' as i32
                || ch as ::core::ffi::c_int == '\n' as i32
            {
                if (*request).content_length == !(0 as DWORD) {
                    (*request).content_length = chunk_size;
                } else {
                    (*request).content_length = (*request).content_length.wrapping_add(chunk_size);
                }

                (*request).read_chunked_size = chunk_size as BOOL;
                if chunk_size == 0 {
                    (*request).read_chunked_eof = (TRUE as i32);
                }

                return discard_eol(request, notify);
            }
            remove_data(request, 1 as ::core::ffi::c_int);
        }

        if read_more_data(request, -(1 as ::core::ffi::c_int), notify) == 0 {
            return (FALSE) as BOOL;
        }

        if (*request).read_size == 0 {
            (*request).content_read = 0 as DWORD;
            (*request).content_length = (*request).content_read;
            (*request).read_chunked_size = 0 as BOOL;
            return (TRUE) as BOOL;
        }
    }
}
unsafe extern "C" fn refill_buffer(request: *mut request, notify: BOOL) -> BOOL {
    let mut len: ::core::ffi::c_int =
        ::core::mem::size_of::<[::core::ffi::c_char; 8192]>() as ::core::ffi::c_int;
    if (*request).read_chunked != 0 {
        if (*request).read_chunked_eof != 0 {
            return (FALSE) as BOOL;
        }
        if ((*request).read_chunked_size) as u32 == !(0 as ::core::ffi::c_uint) as DWORD
            || (*request).read_chunked_size == 0
        {
            if start_next_chunk(request, notify) == 0 {
                return (FALSE) as BOOL;
            }
        }
        len = min(len as DWORD, ((*request).read_chunked_size) as u32) as ::core::ffi::c_int;
    } else if (*request).content_length != !(0 as ::core::ffi::c_uint) as DWORD {
        len = min(
            len as DWORD,
            (*request).content_length.wrapping_sub((*request).content_read),
        ) as ::core::ffi::c_int;
    }

    if len as DWORD <= (*request).read_size {
        return (TRUE) as BOOL;
    }
    if read_more_data(request, len, notify) == 0 {
        return (FALSE) as BOOL;
    }
    if (*request).read_size == 0 {
        (*request).content_read = 0 as DWORD;
        (*request).content_length = (*request).content_read;
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn finished_reading(request: *mut request) {
    static closeW: [WCHAR; 6] = [0x0063u16, 0x006C, 0x006F, 0x0073, 0x0065, 0x0000];

    let mut close: BOOL = (FALSE) as BOOL;
    let mut connection: [WCHAR; 20] = [0; 20];
    let mut size: DWORD = ::core::mem::size_of::<[WCHAR; 20]>() as DWORD;

    if (*request).netconn.is_null() {
        return;
    }

    if ((*request).hdr.disable_flags & WINHTTP_DISABLE_KEEP_ALIVE) != 0 {
        close = (TRUE) as BOOL;
    } else if query_headers(
        request,
        WINHTTP_QUERY_CONNECTION,
        core::ptr::null(),
        connection.as_mut_ptr() as *mut ::core::ffi::c_void,
        &mut size,
        core::ptr::null_mut(),
    ) != 0
        || query_headers(
            request,
            WINHTTP_QUERY_PROXY_CONNECTION,
            core::ptr::null(),
            connection.as_mut_ptr() as *mut ::core::ffi::c_void,
            &mut size,
            core::ptr::null_mut(),
        ) != 0
    {
        if strcmpiW(connection.as_ptr(), closeW.as_ptr()) == 0 {
            close = (TRUE) as BOOL;
        }
    } else if strcmpW((*request).version, http1_0.as_ptr()) == 0 {
        close = (TRUE) as BOOL;
    }

    if close != 0 {
        close_connection(request);
        return;
    }

    cache_connection((*request).netconn);
    (*request).netconn = core::ptr::null_mut();
}
unsafe extern "C" fn get_available_data(request: *mut request) -> DWORD {
    if (*request).read_chunked != 0 {
        return min(((*request).read_chunked_size) as u32, (*request).read_size);
    }
    return (*request).read_size;
}
unsafe extern "C" fn end_of_read_data(request: *mut request) -> BOOL {
    if (*request).content_length == 0 {
        return TRUE as BOOL;
    }
    if (*request).read_chunked != 0 {
        return (*request).read_chunked_eof;
    }
    if (*request).content_length == !(0 as DWORD) {
        return FALSE as BOOL;
    }
    ((*request).content_length == (*request).content_read) as BOOL
}
unsafe extern "C" fn read_data(request: *mut request, buffer: *mut core::ffi::c_void, mut size: DWORD, read: *mut DWORD, async_: BOOL) -> BOOL {
    let mut count: core::ffi::c_int = 0;
    let mut bytes_read: core::ffi::c_int = 0;
    let mut ret: BOOL = (TRUE) as BOOL;
    'done: {
        if end_of_read_data(request) != 0 {
            break 'done;
        }
        while size != 0 {
            count = get_available_data(request) as core::ffi::c_int;
            if count == 0 {
                ret = refill_buffer(request, async_);
                if ret == 0 {
                    break 'done;
                }
                count = get_available_data(request) as core::ffi::c_int;
                if count == 0 {
                    break 'done;
                }
            }
            count = min(count as DWORD, size) as core::ffi::c_int;
            memcpy(
                (buffer as *mut core::ffi::c_char).offset(bytes_read as isize) as *mut core::ffi::c_void,
                (&raw mut (*request).read_buf as *mut core::ffi::c_char).offset((*request).read_pos as isize) as *const core::ffi::c_void,
                count as size_t,
            );
            remove_data(request, count);
            if (*request).read_chunked != 0 {
                (*request).read_chunked_size -= count;
            }
            size = size.wrapping_sub(count as DWORD);
            bytes_read += count;
            (*request).content_read = (*request).content_read.wrapping_add(count as DWORD);
            if end_of_read_data(request) != 0 {
                break 'done;
            }
        }
        if (*request).read_chunked != 0 && (*request).read_chunked_size == 0 {
            ret = refill_buffer(request, async_);
        }
    }
    if async_ != 0 {
        if ret != 0 {
            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_READ_COMPLETE,
                buffer as LPVOID,
                bytes_read as DWORD,
            );
        } else {
            let mut result: WINHTTP_ASYNC_RESULT = core::mem::zeroed();
            result.dwResult = (API_READ_DATA as _);
            result.dwError = GetLastError();
            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_REQUEST_ERROR,
                &raw mut result as LPVOID,
                core::mem::size_of::<WINHTTP_ASYNC_RESULT>() as DWORD,
            );
        }
    }
    if ret != 0 && !read.is_null() {
        *read = bytes_read as DWORD;
    }
    if end_of_read_data(request) != 0 {
        finished_reading(request);
    }
    return ret;
}
unsafe extern "C" fn drain_content(request: *mut request) {
    let mut size: DWORD = 0;
    let mut bytes_read: DWORD = 0;
    let mut bytes_total: DWORD = 0;
    let mut bytes_left: DWORD = (*request).content_length.wrapping_sub((*request).content_read);
    let mut buffer: [core::ffi::c_char; 2048] = [0; 2048];

    refill_buffer(request, (FALSE) as BOOL);
    loop {
        if (*request).read_chunked != 0 {
            size = core::mem::size_of::<[core::ffi::c_char; 2048]>() as DWORD;
        } else {
            if bytes_total >= bytes_left {
                return;
            }
            size = min(
                core::mem::size_of::<[core::ffi::c_char; 2048]>() as DWORD,
                bytes_left.wrapping_sub(bytes_total),
            );
        }
        if read_data(
            request,
            buffer.as_mut_ptr() as *mut core::ffi::c_void,
            size,
            &mut bytes_read,
            (FALSE) as BOOL,
        ) == 0
            || bytes_read == 0
        {
            return;
        }
        bytes_total = bytes_total.wrapping_add(bytes_read);
    }
}
unsafe extern "C" fn need_escape(ch: ::core::ffi::c_char, flags: escape_flags) -> BOOL {
    let unsafe_chars = b"\"#<>[\\]^`{|}\0";
    let mut ptr: *const ::core::ffi::c_char = unsafe_chars.as_ptr() as *const ::core::ffi::c_char;

    if (flags as ::core::ffi::c_uint & ESCAPE_FLAG_SPACE as ::core::ffi::c_uint) != 0
        && ch as ::core::ffi::c_int == ' ' as ::core::ffi::c_int
    {
        return (TRUE) as BOOL;
    }
    if (flags as ::core::ffi::c_uint & ESCAPE_FLAG_PERCENT as ::core::ffi::c_uint) != 0
        && ch as ::core::ffi::c_int == '%' as ::core::ffi::c_int
    {
        return (TRUE) as BOOL;
    }
    if (flags as ::core::ffi::c_uint & ESCAPE_FLAG_NON_PRINTABLE as ::core::ffi::c_uint) != 0
        && (ch as ::core::ffi::c_int) < 0x20 as ::core::ffi::c_int
    {
        return (TRUE) as BOOL;
    }
    if (flags as ::core::ffi::c_uint & ESCAPE_FLAG_DEL as ::core::ffi::c_uint) != 0
        && ch as ::core::ffi::c_int == 0x7f as ::core::ffi::c_int
    {
        return (TRUE) as BOOL;
    }
    if (flags as ::core::ffi::c_uint & ESCAPE_FLAG_8BIT as ::core::ffi::c_uint) != 0
        && (ch as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int) != 0
    {
        return (TRUE) as BOOL;
    }
    if (flags as ::core::ffi::c_uint & ESCAPE_FLAG_UNSAFE as ::core::ffi::c_uint) != 0 {
        while *ptr != 0 {
            let fresh = ptr;
            ptr = ptr.offset(1);
            if ch == *fresh {
                return (TRUE) as BOOL;
            }
        }
    }
    return (FALSE) as BOOL;
}
unsafe extern "C" fn escape_string(src: *const c_char, len: DWORD, dst: *mut c_char, flags: escape_flags) -> DWORD {
    let hex: &[u8; 16] = b"0123456789ABCDEF";
    let mut i: DWORD = 0;
    let mut ret: DWORD = len;
    let mut ptr: *mut c_char = dst;

    while i < len {
        if (flags as c_uint & ESCAPE_FLAG_STRIP_CRLF as c_uint) != 0
            && (*src.add(i as usize) == b'\r' as c_char || *src.add(i as usize) == b'\n' as c_char)
        {
            ret = ret.wrapping_sub(1);
        } else if need_escape(*src.add(i as usize), flags) != 0 {
            if !dst.is_null() {
                *ptr.add(0 as usize) = b'%' as c_char;
                *ptr.add(1 as usize) =
                    hex[((*src.add(i as usize) as u8) >> 4) as usize & 0xf as usize] as c_char;
                *ptr.add(2 as usize) =
                    hex[((*src.add(i as usize) as u8) & 0xf) as usize] as c_char;
                ptr = ptr.add(3 as usize);
            }
            ret = ret.wrapping_add(2);
        } else if !dst.is_null() {
            *ptr = *src.add(i as usize);
            ptr = ptr.add(1);
        }
        i = i.wrapping_add(1);
    }

    if !dst.is_null() {
        *dst.add(ret as usize) = 0 as c_char;
    }
    ret
}
unsafe extern "C" fn str_to_wire(src: *const WCHAR, mut src_len: core::ffi::c_int, dst: *mut core::ffi::c_char, flags: escape_flags) -> DWORD {
    let mut len: DWORD;
    let mut utf8: *mut core::ffi::c_char;
    if src_len < 0 as core::ffi::c_int {
        src_len = strlenW(src) as core::ffi::c_int;
    }
    len = WideCharToMultiByte(
        CP_UTF8 as UINT,
        0 as DWORD,
        src as LPCWSTR,
        src_len,
        core::ptr::null_mut(),
        0 as core::ffi::c_int,
        core::ptr::null(),
        core::ptr::null_mut(),
    ) as DWORD;
    utf8 = heap_alloc((len as SIZE_T) as _) as *mut core::ffi::c_char;
    if utf8.is_null() {
        return 0 as DWORD;
    }
    WideCharToMultiByte(
        CP_UTF8 as UINT,
        0 as DWORD,
        src as LPCWSTR,
        -(1 as core::ffi::c_int),
        utf8 as LPSTR,
        len as core::ffi::c_int,
        core::ptr::null(),
        core::ptr::null_mut(),
    );
    len = escape_string(utf8, len, dst, flags);
    heap_free(utf8 as *mut core::ffi::c_void);
    len
}
unsafe extern "C" fn build_wire_path(request: *mut request, ret_len: *mut DWORD) -> *mut core::ffi::c_char {
    let mut full_path: *mut WCHAR;
    let mut start: *const WCHAR = core::ptr::null();
    let mut path: *const WCHAR = core::ptr::null();
    let mut query: *const WCHAR = core::ptr::null();
    let mut len: DWORD;
    let mut len_path: DWORD = 0;
    let mut len_query: DWORD = 0;
    let mut path_flags: escape_flags;
    let mut query_flags: escape_flags;
    let mut ret: *mut core::ffi::c_char;

    if strcmpiW((*(*request).connect).hostname, (*(*request).connect).servername) == 0 {
        full_path = (*request).path;
        start = full_path;
    } else {
        full_path = build_absolute_request_path(request, core::ptr::addr_of_mut!(start));
        if full_path.is_null() {
            return core::ptr::null_mut();
        }
    }

    len = strlenW(full_path) as DWORD;
    path = strchrW(start, '/' as WCHAR);
    if !path.is_null() {
        len_path = strlenW(path) as DWORD;
        query = strchrW(path, '?' as WCHAR);
        if !query.is_null() {
            len_query = strlenW(query) as DWORD;
            len_path = len_path.wrapping_sub(len_query);
        }
    }

    if (*request).hdr.flags & WINHTTP_FLAG_ESCAPE_DISABLE != 0 {
        path_flags = (ESCAPE_MASK_DISABLE) as escape_flags;
    } else if (*request).hdr.flags & WINHTTP_FLAG_ESCAPE_PERCENT != 0 {
        path_flags = (ESCAPE_MASK_PERCENT) as escape_flags;
    } else {
        path_flags = (ESCAPE_MASK_DEFAULT) as escape_flags;
    }

    if (*request).hdr.flags & WINHTTP_FLAG_ESCAPE_DISABLE_QUERY != 0 {
        query_flags = (ESCAPE_MASK_DISABLE) as escape_flags;
    } else {
        query_flags = path_flags;
    }

    *ret_len = str_to_wire(
        full_path,
        len.wrapping_sub(len_path).wrapping_sub(len_query) as core::ffi::c_int,
        core::ptr::null_mut(),
        0,
    );
    if !path.is_null() {
        *ret_len = (*ret_len).wrapping_add(str_to_wire(
            path,
            len_path as core::ffi::c_int,
            core::ptr::null_mut(),
            path_flags,
        ));
    }
    if !query.is_null() {
        *ret_len = (*ret_len).wrapping_add(str_to_wire(
            query,
            len_query as core::ffi::c_int,
            core::ptr::null_mut(),
            query_flags,
        ));
    }

    ret = heap_alloc(((*ret_len).wrapping_add(1) as SIZE_T) as _)
        as *mut core::ffi::c_char;
    if !ret.is_null() {
        len = str_to_wire(
            full_path,
            len.wrapping_sub(len_path).wrapping_sub(len_query) as core::ffi::c_int,
            ret,
            0,
        );
        if !path.is_null() {
            len = len.wrapping_add(str_to_wire(
                path,
                len_path as core::ffi::c_int,
                ret.offset(len as isize),
                path_flags,
            ));
        }
        if !query.is_null() {
            str_to_wire(
                query,
                len_query as core::ffi::c_int,
                ret.offset(len as isize),
                query_flags,
            );
        }
    }

    if full_path != (*request).path {
        heap_free(full_path as *mut core::ffi::c_void);
    }
    return ret;
}
unsafe extern "C" fn build_wire_request(request: *mut request, len: *mut DWORD) -> *mut core::ffi::c_char {
    let mut path: *mut core::ffi::c_char;
    let mut ptr: *mut core::ffi::c_char;
    let mut ret: *mut core::ffi::c_char;
    let mut i: DWORD;
    let mut len_path: DWORD = 0;

    path = build_wire_path(request, &mut len_path);
    if path.is_null() {
        return core::ptr::null_mut();
    }

    *len = str_to_wire(
        (*request).verb,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut(),
        (0) as escape_flags,
    )
    .wrapping_add(1 as DWORD);
    *len = (*len).wrapping_add(len_path.wrapping_add(1 as DWORD));
    *len = (*len).wrapping_add(str_to_wire(
        (*request).version,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut(),
        (0) as escape_flags,
    ));

    i = 0 as DWORD;
    while i < (*request).num_headers {
        if (*(*request).headers.offset(i as isize)).is_request != 0 {
            *len = (*len).wrapping_add(
                str_to_wire(
                    (*(*request).headers.offset(i as isize)).field,
                    -(1 as core::ffi::c_int),
                    core::ptr::null_mut(),
                    (0) as escape_flags,
                )
                .wrapping_add(2 as DWORD),
            );
            *len = (*len).wrapping_add(
                str_to_wire(
                    (*(*request).headers.offset(i as isize)).value,
                    -(1 as core::ffi::c_int),
                    core::ptr::null_mut(),
                    (0) as escape_flags,
                )
                .wrapping_add(2 as DWORD),
            );
        }
        i = i.wrapping_add(1);
    }
    *len = (*len).wrapping_add(4 as DWORD);

    ptr = heap_alloc(((*len).wrapping_add(1 as DWORD) as SIZE_T) as _)
        as *mut core::ffi::c_char;
    ret = ptr;
    if !ret.is_null() {
        ptr = ptr.offset(str_to_wire(
            (*request).verb,
            -(1 as core::ffi::c_int),
            ptr,
            (0) as escape_flags,
        ) as isize);
        *ptr = b' ' as core::ffi::c_char;
        ptr = ptr.offset(1);
        memcpy(
            ptr as *mut core::ffi::c_void,
            path as *const core::ffi::c_void,
            len_path as usize,
        );
        ptr = ptr.offset(len_path as isize);
        *ptr = b' ' as core::ffi::c_char;
        ptr = ptr.offset(1);
        ptr = ptr.offset(str_to_wire(
            (*request).version,
            -(1 as core::ffi::c_int),
            ptr,
            (0) as escape_flags,
        ) as isize);

        i = 0 as DWORD;
        while i < (*request).num_headers {
            if (*(*request).headers.offset(i as isize)).is_request != 0 {
                *ptr = b'\r' as core::ffi::c_char;
                ptr = ptr.offset(1);
                *ptr = b'\n' as core::ffi::c_char;
                ptr = ptr.offset(1);
                ptr = ptr.offset(str_to_wire(
                    (*(*request).headers.offset(i as isize)).field,
                    -(1 as core::ffi::c_int),
                    ptr,
                    (0) as escape_flags,
                ) as isize);
                *ptr = b':' as core::ffi::c_char;
                ptr = ptr.offset(1);
                *ptr = b' ' as core::ffi::c_char;
                ptr = ptr.offset(1);
                ptr = ptr.offset(str_to_wire(
                    (*(*request).headers.offset(i as isize)).value,
                    -(1 as core::ffi::c_int),
                    ptr,
                    (0) as escape_flags,
                ) as isize);
            }
            i = i.wrapping_add(1);
        }
        memcpy(
            ptr as *mut core::ffi::c_void,
            b"\r\n\r\n\0".as_ptr() as *const core::ffi::c_void,
            core::mem::size_of::<[u8; 5]>(),
        );
    }

    heap_free(path as *mut core::ffi::c_void);
    ret
}
unsafe extern "C" fn send_request(request: *mut request, headers: *const WCHAR, headers_len: DWORD, optional: *mut core::ffi::c_void, optional_len: DWORD, total_len: DWORD, context: DWORD_PTR, async_: BOOL) -> BOOL {
    static keep_alive: [u16; 11] = [
    0x004Bu16, 0x0065, 0x0065, 0x0070, 0x002D, 0x0041, 0x006C, 0x0069, 0x0076, 0x0065,
    0x0000,
];
    static no_cache: [u16; 9] = [0x006Eu16, 0x006F, 0x002D, 0x0063, 0x0061, 0x0063, 0x0068, 0x0065, 0x0000];
    static length_fmt: [u16; 4] = [0x0025u16, 0x006C, 0x0064, 0x0000];

    let mut ret: BOOL = (FALSE) as BOOL;
    let connect: *mut connect = (*request).connect;
    let session: *mut session = (*connect).session;
    let mut wire_req: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut bytes_sent: core::ffi::c_int = 0;
    let mut len: DWORD = 0;

    clear_response_headers(request);
    drain_content(request);

    if !(*session).agent.is_null() {
        process_header(request, &raw const attr_user_agent as *const WCHAR, (*session).agent, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, (TRUE) as BOOL);
    }

    if !(*connect).hostname.is_null() {
        add_host_header(request, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW);
    }

    if !(*request).creds[(TARGET_SERVER) as usize][(SCHEME_BASIC) as usize].username.is_null() {
        do_authorization(request, WINHTTP_AUTH_TARGET_SERVER, WINHTTP_AUTH_SCHEME_BASIC);
    }

    if total_len != 0 || (!(*request).verb.is_null() && strcmpW((*request).verb, &raw const postW as *const WCHAR) == 0) {
        let mut length: [WCHAR; 21] = [0; 21];
        sprintfW(&raw mut length as *mut WCHAR, &raw const length_fmt as *const WCHAR, total_len);
        process_header(request, &raw const attr_content_length as *const WCHAR, &raw mut length as *mut WCHAR, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, (TRUE) as BOOL);
    }

    if ((*request).hdr.disable_flags & WINHTTP_DISABLE_KEEP_ALIVE) == 0 {
        process_header(request, &raw const attr_connection as *const WCHAR, &raw const keep_alive as *const WCHAR, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, (TRUE) as BOOL);
    }

    if ((*request).hdr.flags & WINHTTP_FLAG_REFRESH) != 0 {
        process_header(request, &raw const attr_pragma as *const WCHAR, &raw const no_cache as *const WCHAR, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, (TRUE) as BOOL);
        process_header(request, &raw const attr_cache_control as *const WCHAR, &raw const no_cache as *const WCHAR, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, (TRUE) as BOOL);
    }

    if !headers.is_null() && add_request_headers(request, headers, headers_len, WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE) == 0 {
        return (FALSE) as BOOL;
    }

    if ((*request).hdr.disable_flags & WINHTTP_DISABLE_COOKIES) == 0 && add_cookie_headers(request) == 0 {
        WARN!(b"failed to add cookie headers\n\0".as_ptr() as PCHAR);
        return (FALSE) as BOOL;
    }

    if context != 0 {
        (*request).hdr.context = context;
    }

    'end: {
        ret = open_connection(request);
        if ret == 0 {
            break 'end;
        }

        wire_req = build_wire_request(request, &raw mut len);
        if wire_req.is_null() {
            break 'end;
        }

        send_callback(&raw mut (*request).hdr, WINHTTP_CALLBACK_STATUS_SENDING_REQUEST, core::ptr::null_mut(), 0);

        ret = netconn_send((*request).netconn, wire_req as *const core::ffi::c_void, len as size_t, &raw mut bytes_sent);
        heap_free(wire_req as *mut core::ffi::c_void);
        if ret == 0 {
            break 'end;
        }

        if optional_len != 0 {
            if netconn_send((*request).netconn, optional, optional_len as size_t, &raw mut bytes_sent) == 0 {
                break 'end;
            }
            (*request).optional = optional;
            (*request).optional_len = optional_len;
            len = len.wrapping_add(optional_len);
        }

        send_callback(&raw mut (*request).hdr, WINHTTP_CALLBACK_STATUS_REQUEST_SENT, &raw mut len as LPVOID, core::mem::size_of::<DWORD>() as DWORD);
    }

    if async_ != 0 {
        if ret != 0 {
            send_callback(&raw mut (*request).hdr, WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE, core::ptr::null_mut(), 0);
        } else {
            let mut result: WINHTTP_ASYNC_RESULT = WINHTTP_ASYNC_RESULT {
                dwResult: 0,
                dwError: 0,
            };
            result.dwResult = (API_SEND_REQUEST as _);
            result.dwError = GetLastError();
            send_callback(&raw mut (*request).hdr, WINHTTP_CALLBACK_STATUS_REQUEST_ERROR, &raw mut result as LPVOID, core::mem::size_of::<WINHTTP_ASYNC_RESULT>() as DWORD);
        }
    }

    ret
}
unsafe extern "C" fn task_send_request(task: *mut task_header) {
    let s: *mut send_request = task as *mut send_request;
    send_request((*s).hdr.request, (*s).headers, (*s).headers_len, (*s).optional, (*s).optional_len, (*s).total_len, (*s).context, (TRUE) as BOOL);
    heap_free((*s).headers as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpSendRequest(
    hrequest: HINTERNET,
    headers: LPCWSTR,
    mut headers_len: DWORD,
    optional: LPVOID,
    optional_len: DWORD,
    total_len: DWORD,
    context: DWORD_PTR,
) -> BOOL {
    let mut ret: BOOL;
    let mut request: *mut request;

    request = grab_object( hrequest ) as *mut request;
    if request.is_null() {
        SetLastError( ERROR_INVALID_HANDLE as DWORD );
        return (FALSE) as BOOL;
    }
    if (*request).hdr.type_ != WINHTTP_HANDLE_TYPE_REQUEST as DWORD {
        release_object( &raw mut (*request).hdr );
        SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD );
        return (FALSE) as BOOL;
    }

    if !headers.is_null() && headers_len == 0 {
        headers_len = strlenW( headers as *const WCHAR ) as DWORD;
    }

    if (*(*request).connect).hdr.flags & WINHTTP_FLAG_ASYNC as DWORD != 0 {
        let mut s: *mut send_request;

        s = heap_alloc( (core::mem::size_of::<send_request>() as SIZE_T) as _ ) as *mut send_request;
        if s.is_null() {
            return (FALSE) as BOOL;
        }
        (*s).hdr.request = request;
        (*s).hdr.proc_ = Some(task_send_request as unsafe extern "C" fn(*mut task_header) -> ())
            as Option<unsafe extern "C" fn(*mut task_header) -> ()>;
        (*s).headers = strdupW( headers as *const WCHAR );
        (*s).headers_len = headers_len;
        (*s).optional = optional as *mut core::ffi::c_void;
        (*s).optional_len = optional_len;
        (*s).total_len = total_len;
        (*s).context = context;

        addref_object( &raw mut (*request).hdr );
        ret = queue_task( s as *mut task_header );
    } else {
        ret = send_request(
            request,
            headers as *const WCHAR,
            headers_len,
            optional as *mut core::ffi::c_void,
            optional_len,
            total_len,
            context,
            (FALSE) as BOOL,
        );
    }

    release_object( &raw mut (*request).hdr );
    if ret != 0 {
        SetLastError( ERROR_SUCCESS as DWORD );
    }
    return ret;
}
unsafe extern "C" fn set_credentials(
    request: *mut request,
    target: DWORD,
    scheme_flag: DWORD,
    username: *const WCHAR,
    password: *const WCHAR,
) -> BOOL {
    let scheme: auth_scheme = scheme_from_flag(scheme_flag);

    if scheme as ::core::ffi::c_int == SCHEME_INVALID as ::core::ffi::c_int
        || ((scheme as ::core::ffi::c_int == SCHEME_BASIC as ::core::ffi::c_int
            || scheme as ::core::ffi::c_int == SCHEME_DIGEST as ::core::ffi::c_int)
            && (username.is_null() || password.is_null()))
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    match target {
        WINHTTP_AUTH_TARGET_SERVER => {
            heap_free(
                (*request).creds[TARGET_SERVER as usize][scheme as usize].username
                    as *mut ::core::ffi::c_void,
            );
            if username.is_null() {
                (*request).creds[TARGET_SERVER as usize][scheme as usize].username =
                    core::ptr::null_mut();
            } else {
                (*request).creds[TARGET_SERVER as usize][scheme as usize].username =
                    strdupW(username);
                if (*request).creds[TARGET_SERVER as usize][scheme as usize]
                    .username
                    .is_null()
                {
                    return (FALSE) as BOOL;
                }
            }

            heap_free(
                (*request).creds[TARGET_SERVER as usize][scheme as usize].password
                    as *mut ::core::ffi::c_void,
            );
            if password.is_null() {
                (*request).creds[TARGET_SERVER as usize][scheme as usize].password =
                    core::ptr::null_mut();
            } else {
                (*request).creds[TARGET_SERVER as usize][scheme as usize].password =
                    strdupW(password);
                if (*request).creds[TARGET_SERVER as usize][scheme as usize]
                    .password
                    .is_null()
                {
                    return (FALSE) as BOOL;
                }
            }
        }
        WINHTTP_AUTH_TARGET_PROXY => {
            heap_free(
                (*request).creds[TARGET_PROXY as usize][scheme as usize].username
                    as *mut ::core::ffi::c_void,
            );
            if username.is_null() {
                (*request).creds[TARGET_PROXY as usize][scheme as usize].username =
                    core::ptr::null_mut();
            } else {
                (*request).creds[TARGET_PROXY as usize][scheme as usize].username =
                    strdupW(username);
                if (*request).creds[TARGET_PROXY as usize][scheme as usize]
                    .username
                    .is_null()
                {
                    return (FALSE) as BOOL;
                }
            }

            heap_free(
                (*request).creds[TARGET_PROXY as usize][scheme as usize].password
                    as *mut ::core::ffi::c_void,
            );
            if password.is_null() {
                (*request).creds[TARGET_PROXY as usize][scheme as usize].password =
                    core::ptr::null_mut();
            } else {
                (*request).creds[TARGET_PROXY as usize][scheme as usize].password =
                    strdupW(password);
                if (*request).creds[TARGET_PROXY as usize][scheme as usize]
                    .password
                    .is_null()
                {
                    return (FALSE) as BOOL;
                }
            }
        }
        _ => {
            WARN!(b"unknown target %u\n\0".as_ptr() as PCHAR, target);
            return (FALSE) as BOOL;
        }
    }
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpSetCredentials(
    hrequest: HINTERNET,
    target: DWORD,
    scheme: DWORD,
    username: LPCWSTR,
    password: LPCWSTR,
    params: LPVOID,
) -> BOOL {
    let ret: BOOL;
    let request: *mut request;

    request = grab_object(hrequest) as *mut request;
    if request.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }
    if (*request).hdr.type_ != WINHTTP_HANDLE_TYPE_REQUEST {
        release_object(core::ptr::addr_of_mut!((*request).hdr));
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE);
        return (FALSE) as BOOL;
    }

    ret = set_credentials(
        request,
        target,
        scheme,
        username as *const WCHAR,
        password as *const WCHAR,
    );

    release_object(core::ptr::addr_of_mut!((*request).hdr));
    if ret != 0 {
        SetLastError(ERROR_SUCCESS);
    }
    return ret;
}
unsafe extern "C" fn handle_authorization(request: *mut request, status: DWORD) -> BOOL {
    let mut i: DWORD;
    let mut schemes: DWORD = 0;
    let mut first: DWORD = 0;
    let mut level: DWORD;
    let mut target: DWORD;

    if status == HTTP_STATUS_DENIED {
        target = WINHTTP_AUTH_TARGET_SERVER;
        level = WINHTTP_QUERY_WWW_AUTHENTICATE;
    } else if status == HTTP_STATUS_PROXY_AUTH_REQ {
        target = WINHTTP_AUTH_TARGET_PROXY;
        level = WINHTTP_QUERY_PROXY_AUTHENTICATE;
    } else {
        WARN!("unhandled status %u\n", status);
        return (FALSE) as BOOL;
    }

    if query_auth_schemes(request, level, &mut schemes, &mut first) == 0 {
        return (FALSE) as BOOL;
    }
    if do_authorization(request, target, first) != 0 {
        return (TRUE) as BOOL;
    }

    schemes &= !first;
    i = 0;
    while (i as usize) < (ARRAY_SIZE!(auth_schemes) as usize) {
        if (schemes & auth_schemes[i as usize].scheme) != 0 {
            if do_authorization(request, target, auth_schemes[i as usize].scheme) != 0 {
                return (TRUE) as BOOL;
            }
        }
        i = i.wrapping_add(1);
    }
    (FALSE as i32)
}
unsafe extern "C" fn set_content_length(request: *mut request, status: DWORD) -> DWORD {
    let mut encoding: [WCHAR; 20] = [0; 20];
    let mut buflen: DWORD = core::mem::size_of::<DWORD>() as DWORD;

    if status == HTTP_STATUS_NO_CONTENT || status == HTTP_STATUS_NOT_MODIFIED || strcmpW((*request).verb, headW.as_ptr()) == 0 {
        (*request).content_length = 0;
    } else {
        if query_headers(
            request,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            core::ptr::null(),
            &raw mut (*request).content_length as *mut ::core::ffi::c_void,
            &raw mut buflen,
            core::ptr::null_mut(),
        ) == 0
        {
            (*request).content_length = !0;
        }

        buflen = core::mem::size_of::<[WCHAR; 20]>() as DWORD;
        if query_headers(
            request,
            WINHTTP_QUERY_TRANSFER_ENCODING,
            core::ptr::null(),
            encoding.as_mut_ptr() as *mut ::core::ffi::c_void,
            &raw mut buflen,
            core::ptr::null_mut(),
        ) != 0
            && strcmpiW(encoding.as_ptr(), chunkedW.as_ptr()) == 0
        {
            (*request).content_length = !0;
            (*request).read_chunked = (TRUE as i32);
            (*request).read_chunked_size = !0;
            (*request).read_chunked_eof = (FALSE as i32);
        }
    }

    (*request).content_read = 0;
    (*request).content_length
}
unsafe extern "C" fn read_line(request: *mut request, buffer: *mut core::ffi::c_char, len: *mut DWORD) -> BOOL {
    let mut count: core::ffi::c_int = 0;
    let mut bytes_read: core::ffi::c_int = 0;
    let mut pos: core::ffi::c_int = 0;
    loop {
        let eol: *mut core::ffi::c_char = memchr(
            (core::ptr::addr_of_mut!((*request).read_buf) as *mut core::ffi::c_char)
                .offset((*request).read_pos as isize) as *const core::ffi::c_void,
            '\n' as core::ffi::c_int,
            (*request).read_size as size_t,
        ) as *mut core::ffi::c_char;
        if !eol.is_null() {
            count = eol.offset_from(
                (core::ptr::addr_of_mut!((*request).read_buf) as *mut core::ffi::c_char)
                    .offset((*request).read_pos as isize),
            ) as core::ffi::c_int;
            bytes_read = count + 1;
        } else {
            bytes_read = (*request).read_size as core::ffi::c_int;
            count = bytes_read;
        }
        count = min(
            count as DWORD,
            (*len).wrapping_sub(pos as DWORD),
        ) as core::ffi::c_int;
        memcpy(
            buffer.offset(pos as isize) as *mut core::ffi::c_void,
            (core::ptr::addr_of_mut!((*request).read_buf) as *mut core::ffi::c_char)
                .offset((*request).read_pos as isize) as *const core::ffi::c_void,
            count as size_t,
        );
        pos += count;
        remove_data(request, bytes_read);
        if !eol.is_null() {
            break;
        }

        if read_more_data(request, -1, (TRUE) as BOOL) == 0 {
            return (FALSE) as BOOL;
        }
        if (*request).read_size == 0 {
            *len = 0;
            return (FALSE) as BOOL;
        }
    }
    if (pos as DWORD) < *len {
        if pos != 0
            && *buffer.offset((pos - 1) as isize) as core::ffi::c_int
                == '\r' as core::ffi::c_int
        {
            pos -= 1;
        }
        *len = (pos + 1) as DWORD;
    }
    *buffer.offset((*len).wrapping_sub(1) as isize) = 0;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn read_reply(request: *mut request) -> BOOL {
    static mut crlf: [WCHAR; 3] = [0x000Du16, 0x000A, 0x0000];

    let mut buffer: [core::ffi::c_char; (MAX_REPLY_LEN) as _] = [0; (MAX_REPLY_LEN) as _];
    let mut buflen: DWORD = 0;
    let mut len: DWORD = 0;
    let mut offset: DWORD = 0;
    let mut crlf_len: DWORD = 2;
    let mut status_code: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut status_text: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut versionW: *mut WCHAR = core::ptr::null_mut();
    let mut status_textW: *mut WCHAR = core::ptr::null_mut();
    let mut raw_headers: *mut WCHAR = core::ptr::null_mut();
    let mut status_codeW: [WCHAR; 4] = [0; 4];

    if (*request).netconn.is_null() {
        return (FALSE) as BOOL;
    }

    loop {
        buflen = MAX_REPLY_LEN;
        if read_line(request, buffer.as_mut_ptr(), &mut buflen) == 0 {
            return (FALSE) as BOOL;
        }

        status_code = strchr(buffer.as_mut_ptr(), ' ' as core::ffi::c_int);
        if status_code.is_null() {
            return (FALSE) as BOOL;
        }
        status_code = status_code.offset(1);
        status_text = strchr(status_code, ' ' as core::ffi::c_int);
        if status_text.is_null() {
            return (FALSE) as BOOL;
        }
        len = status_text.offset_from(status_code) as DWORD;
        if len != (4 - 1) {
            return (FALSE) as BOOL;
        }
        status_text = status_text.offset(1);

        if !(memcmp( // nolint: cmp-polarity-vs-c (the C `do { } while (!memcmp(..))` exit: break when NOT equal)
            status_code as *const core::ffi::c_void,
            b"100\0".as_ptr() as *const core::ffi::c_void,
            len as usize,
        ) == 0)
        {
            break;
        }
    }

    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        status_code as LPCSTR,
        len as core::ffi::c_int,
        status_codeW.as_mut_ptr() as LPWSTR,
        len as core::ffi::c_int,
    );
    status_codeW[len as usize] = 0;
    if process_header(
        request,
        attr_status.as_ptr(),
        status_codeW.as_mut_ptr(),
        (WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE) as DWORD,
        (FALSE) as BOOL,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    len = status_code.offset_from(buffer.as_mut_ptr()) as DWORD;
    versionW = heap_alloc((len as SIZE_T * core::mem::size_of::<WCHAR>() as SIZE_T) as _) as *mut WCHAR;
    if versionW.is_null() {
        return (FALSE) as BOOL;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        buffer.as_mut_ptr() as LPCSTR,
        (len - 1) as core::ffi::c_int,
        versionW as LPWSTR,
        (len - 1) as core::ffi::c_int,
    );
    *versionW.offset((len - 1) as isize) = 0;

    heap_free((*request).version as *mut core::ffi::c_void);
    (*request).version = versionW;

    len = buflen - (status_text.offset_from(buffer.as_mut_ptr()) as DWORD);
    status_textW = heap_alloc((len as SIZE_T * core::mem::size_of::<WCHAR>() as SIZE_T) as _) as *mut WCHAR;
    if status_textW.is_null() {
        return (FALSE) as BOOL;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        status_text as LPCSTR,
        len as core::ffi::c_int,
        status_textW as LPWSTR,
        len as core::ffi::c_int,
    );

    heap_free((*request).status_text as *mut core::ffi::c_void);
    (*request).status_text = status_textW;

    len = max(buflen + crlf_len, INITIAL_HEADER_BUFFER_LEN);
    raw_headers = heap_alloc((len as SIZE_T * core::mem::size_of::<WCHAR>() as SIZE_T) as _) as *mut WCHAR;
    if raw_headers.is_null() {
        return (FALSE) as BOOL;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        buffer.as_mut_ptr() as LPCSTR,
        buflen as core::ffi::c_int,
        raw_headers as LPWSTR,
        buflen as core::ffi::c_int,
    );
    memcpy(
        raw_headers.offset((buflen as isize) - 1) as *mut core::ffi::c_void,
        core::ptr::addr_of!(crlf) as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 3]>() as usize,
    );

    heap_free((*request).raw_headers as *mut core::ffi::c_void);
    (*request).raw_headers = raw_headers;

    offset = buflen + crlf_len - 1;
    loop {
        let mut header: *mut header = core::ptr::null_mut();

        buflen = MAX_REPLY_LEN;
        if read_line(request, buffer.as_mut_ptr(), &mut buflen) == 0 {
            return (TRUE) as BOOL;
        }
        if buffer[0] == 0 {
            buflen = 1;
        }

        while len.wrapping_sub(offset) < buflen.wrapping_add(crlf_len) {
            let mut tmp: *mut WCHAR = core::ptr::null_mut();
            len *= 2;
            tmp = heap_realloc(raw_headers as *mut core::ffi::c_void, (len as SIZE_T * core::mem::size_of::<WCHAR>() as SIZE_T) as _) as *mut WCHAR;
            if tmp.is_null() {
                return (FALSE) as BOOL;
            }
            raw_headers = tmp;
            (*request).raw_headers = raw_headers;
        }
        if buffer[0] == 0 {
            memcpy(
                raw_headers.offset(offset as isize) as *mut core::ffi::c_void,
                core::ptr::addr_of!(crlf) as *const core::ffi::c_void,
                core::mem::size_of::<[WCHAR; 3]>() as usize,
            );
            break;
        }
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            buffer.as_mut_ptr() as LPCSTR,
            buflen as core::ffi::c_int,
            raw_headers.offset(offset as isize),
            buflen as core::ffi::c_int,
        );

        header = parse_header(raw_headers.offset(offset as isize));
        if header.is_null() {
            break;
        }
        if process_header(
            request,
            (*header).field,
            (*header).value,
            WINHTTP_ADDREQ_FLAG_ADD as DWORD,
            (FALSE) as BOOL,
        ) == 0
        {
            free_header(header);
            break;
        }
        free_header(header);
        memcpy(
            raw_headers.offset((offset + buflen) as isize - 1) as *mut core::ffi::c_void,
            core::ptr::addr_of!(crlf) as *const core::ffi::c_void,
            core::mem::size_of::<[WCHAR; 3]>() as usize,
        );
        offset += buflen + crlf_len - 1;
    }

    return (TRUE) as BOOL;
}
unsafe extern "C" fn record_cookies(request: *mut request) {
    let mut i: u32 = 0;
    while i < (*request).num_headers {
        let set_cookie: *mut header = (*request).headers.offset(i as isize);
        if strcmpiW((*set_cookie).field, &raw const attr_set_cookie as LPCWSTR) == 0
            && (*set_cookie).is_request == 0
        {
            set_cookies(request, (*set_cookie).value);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn get_redirect_url(request: *mut request, len: *mut DWORD) -> *mut WCHAR {
    let mut size: DWORD = 0;
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    query_headers(
        request,
        WINHTTP_QUERY_LOCATION as DWORD,
        core::ptr::null::<WCHAR>(),
        core::ptr::null_mut::<core::ffi::c_void>(),
        &raw mut size,
        core::ptr::null_mut::<DWORD>(),
    );
    if GetLastError() != ERROR_INSUFFICIENT_BUFFER as DWORD {
        return core::ptr::null_mut();
    }
    ret = heap_alloc(size as usize) as *mut WCHAR;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    *len = (size / (core::mem::size_of::<WCHAR>() as DWORD))
        .wrapping_sub(1 as DWORD);
    if query_headers(
        request,
        WINHTTP_QUERY_LOCATION as DWORD,
        core::ptr::null::<WCHAR>(),
        ret as *mut core::ffi::c_void,
        &raw mut size,
        core::ptr::null_mut::<DWORD>(),
    ) != 0
    {
        return ret;
    }
    heap_free(ret as *mut core::ffi::c_void);
    core::ptr::null_mut()
}
unsafe extern "C" fn handle_redirect(request: *mut request, status: DWORD) -> BOOL {
    let mut ret: BOOL = FALSE as BOOL;
    let mut len: DWORD = 0;
    let mut len_loc: DWORD = 0;
    let mut uc: URL_COMPONENTS = core::mem::zeroed();
    let connect: *mut connect = (*request).connect;
    let mut port: INTERNET_PORT = 0;
    let mut hostname: *mut WCHAR = core::ptr::null_mut();
    let mut index: ::core::ffi::c_int = 0;

    let location: *mut WCHAR = get_redirect_url(request, &raw mut len_loc);
    if location.is_null() {
        return FALSE as BOOL;
    }

    memset(
        &raw mut uc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<URL_COMPONENTS>() as size_t,
    );
    uc.dwStructSize = core::mem::size_of::<URL_COMPONENTS>() as DWORD;
    uc.dwSchemeLength = !(0 as DWORD);
    uc.dwHostNameLength = uc.dwSchemeLength;
    uc.dwUrlPathLength = uc.dwSchemeLength;
    uc.dwExtraInfoLength = uc.dwSchemeLength;

    'end: {
        if WinHttpCrackUrl(
            location as LPCWSTR,
            len_loc,
            0 as DWORD,
            &raw mut uc,
        ) == 0
        {
            let mut path: *mut WCHAR = core::ptr::null_mut();
            let mut p: *mut WCHAR = core::ptr::null_mut();

            if *location.offset(0 as isize) == '/' as WCHAR {
                path = heap_alloc(
                    (((len_loc.wrapping_add(1 as DWORD)) as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
                ) as *mut WCHAR;
                if path.is_null() {
                    break 'end;
                }
                memcpy(
                    path as *mut ::core::ffi::c_void,
                    location as *const ::core::ffi::c_void,
                    (len_loc as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
                );
                *path.offset(len_loc as isize) = 0 as WCHAR;
            } else {
                p = strrchrW((*request).path, '/' as WCHAR);
                if !p.is_null() {
                    *p = 0 as WCHAR;
                }
                len = (strlenW((*request).path) as DWORD)
                    .wrapping_add(1 as DWORD)
                    .wrapping_add(len_loc);
                path = heap_alloc(
                    (((len.wrapping_add(1 as DWORD)) as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
                ) as *mut WCHAR;
                if path.is_null() {
                    break 'end;
                }
                strcpyW(path, (*request).path);
                strcatW(path, &raw const slashW as *const WCHAR);
                memcpy(
                    path.offset(strlenW(path) as isize) as *mut ::core::ffi::c_void,
                    location as *const ::core::ffi::c_void,
                    (len_loc as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
                );
                *path.offset(len_loc as isize) = 0 as WCHAR;
            }
            heap_free((*request).path as *mut ::core::ffi::c_void);
            (*request).path = path;

            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_REDIRECT as DWORD,
                location as LPVOID,
                len_loc.wrapping_add(1 as DWORD),
            );
        } else {
            if uc.nScheme == (INTERNET_SCHEME_HTTP as i32)
                && ((*request).hdr.flags & (WINHTTP_FLAG_SECURE as DWORD)) != 0
            {
                if (*request).hdr.redirect_policy == WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP as DWORD {
                    break 'end;
                }
                (*request).hdr.flags &= !(WINHTTP_FLAG_SECURE as DWORD);
            } else if uc.nScheme == (INTERNET_SCHEME_HTTPS as i32)
                && ((*request).hdr.flags & (WINHTTP_FLAG_SECURE as DWORD)) == 0
            {
                (*request).hdr.flags |= WINHTTP_FLAG_SECURE as DWORD;
            }

            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_REDIRECT as DWORD,
                location as LPVOID,
                len_loc.wrapping_add(1 as DWORD),
            );

            len = uc.dwHostNameLength;
            hostname = heap_alloc(
                (((len.wrapping_add(1 as DWORD)) as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
            ) as *mut WCHAR;
            if hostname.is_null() {
                break 'end;
            }
            memcpy(
                hostname as *mut ::core::ffi::c_void,
                uc.lpszHostName as *const ::core::ffi::c_void,
                (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            );
            *hostname.offset(len as isize) = 0 as WCHAR;

            port = if uc.nPort != 0 {
                uc.nPort
            } else if uc.nScheme == (INTERNET_SCHEME_HTTPS as i32) {
                443 as INTERNET_PORT
            } else {
                80 as INTERNET_PORT
            };

            if strcmpiW((*connect).hostname, hostname) != 0 || (*connect).serverport != port {
                heap_free((*connect).hostname as *mut ::core::ffi::c_void);
                (*connect).hostname = hostname;
                (*connect).hostport = port;
                ret = set_server_for_hostname(connect, hostname, port);
                if ret == 0 {
                    break 'end;
                }

                netconn_close((*request).netconn);
                (*request).netconn = core::ptr::null_mut();
                (*request).content_read = 0 as DWORD;
                (*request).content_length = (*request).content_read;
                (*request).read_size = 0 as DWORD;
                (*request).read_pos = (*request).read_size;
                (*request).read_chunked_eof = FALSE as BOOL;
                (*request).read_chunked = (*request).read_chunked_eof;
            } else {
                heap_free(hostname as *mut ::core::ffi::c_void);
            }

            ret = add_host_header(
                request,
                (WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE) as DWORD,
            );
            if ret == 0 {
                break 'end;
            }
            ret = open_connection(request);
            if ret == 0 {
                break 'end;
            }

            heap_free((*request).path as *mut ::core::ffi::c_void);
            (*request).path = core::ptr::null_mut();
            if uc.dwUrlPathLength != 0 {
                len = uc.dwUrlPathLength.wrapping_add(uc.dwExtraInfoLength);
                (*request).path = heap_alloc(
                    (((len.wrapping_add(1 as DWORD)) as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
                ) as *mut WCHAR;
                if (*request).path.is_null() {
                    break 'end;
                }
                memcpy(
                    (*request).path as *mut ::core::ffi::c_void,
                    uc.lpszUrlPath as *const ::core::ffi::c_void,
                    ((len.wrapping_add(1 as DWORD)) as size_t)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
                );
                *(*request).path.offset(len as isize) = 0 as WCHAR;
            } else {
                (*request).path =
                    strdupW(&raw const slashW as *const WCHAR);
            }
        }

        index = get_header_index(
            request,
            &raw const attr_content_type as *const WCHAR,
            0 as ::core::ffi::c_int,
            TRUE as BOOL,
        );
        if index >= 0 as ::core::ffi::c_int {
            delete_header(request, index as DWORD);
        }
        index = get_header_index(
            request,
            &raw const attr_content_length as *const WCHAR,
            0 as ::core::ffi::c_int,
            TRUE as BOOL,
        );
        if index >= 0 as ::core::ffi::c_int {
            delete_header(request, index as DWORD);
        }

        if status != HTTP_STATUS_REDIRECT_KEEP_VERB as DWORD
            && strcmpW((*request).verb, &raw const postW as *const WCHAR) == 0
        {
            heap_free((*request).verb as *mut ::core::ffi::c_void);
            (*request).verb = strdupW(&raw const getW as *const WCHAR);
            (*request).optional = core::ptr::null_mut();
            (*request).optional_len = 0 as DWORD;
        }
        ret = TRUE as BOOL;
    }

    heap_free(location as *mut ::core::ffi::c_void);
    ret
}
unsafe extern "C" fn is_passport_request(request: *mut request) -> BOOL {
    static passportW: [u16; 11] = [
    0x0050u16, 0x0061, 0x0073, 0x0073, 0x0070, 0x006F, 0x0072, 0x0074, 0x0031, 0x002E,
    0x0034,
];
    let mut buf: [WCHAR; 1024] = [0; 1024];
    let mut len: DWORD = ARRAY_SIZE!(buf) as DWORD;

    if ((*(*(*request).connect).session).passport_flags & WINHTTP_ENABLE_PASSPORT_AUTH) == 0
        || query_headers(
            request,
            WINHTTP_QUERY_WWW_AUTHENTICATE,
            core::ptr::null(),
            buf.as_mut_ptr() as *mut ::core::ffi::c_void,
            &mut len,
            core::ptr::null_mut(),
        ) == 0
    {
        return (FALSE) as BOOL;
    }

    if strncmpiW(buf.as_ptr(), passportW.as_ptr(), ARRAY_SIZE!(passportW) as usize) == 0
        && (buf[ARRAY_SIZE!(passportW) as usize] == ' ' as WCHAR
            || buf[ARRAY_SIZE!(passportW) as usize] == 0)
    {
        return (TRUE) as BOOL;
    }

    (FALSE as i32)
}
unsafe extern "C" fn handle_passport_redirect(request: *mut request) -> BOOL {
    static status401W: [u16; 4] = [0x0034u16, 0x0030, 0x0031, 0x0000];
    let flags: DWORD = WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE;
    let mut i: i32;
    let len: i32 = strlenW((*request).raw_headers) as i32;
    let p: *mut WCHAR = (*request).raw_headers;

    if process_header(request, attr_status.as_ptr(), status401W.as_ptr(), flags, (FALSE) as BOOL) == 0 {
        return (FALSE) as BOOL;
    }

    i = 0;
    while i < len {
        if i <= len - 3
            && *p.offset(i as isize) == '3' as WCHAR
            && *p.offset((i + 1) as isize) == '0' as WCHAR
            && *p.offset((i + 2) as isize) == '2' as WCHAR
        {
            *p.offset(i as isize) = '4' as WCHAR;
            *p.offset((i + 2) as isize) = '1' as WCHAR;
            break;
        }
        i += 1;
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn receive_response(request: *mut request, async_: BOOL) -> BOOL {
    let mut ret: BOOL = 0;
    let mut size: DWORD = 0;
    let mut query: DWORD = 0;
    let mut status: DWORD = 0;

    if (*request).netconn.is_null() {
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_STATE as DWORD);
        return (FALSE) as BOOL;
    }

    netconn_set_timeout((*request).netconn, (FALSE) as BOOL, (*request).receive_response_timeout);
    loop {
        ret = read_reply(request);
        if ret == 0 {
            SetLastError(ERROR_WINHTTP_INVALID_SERVER_RESPONSE as DWORD);
            break;
        }
        size = ::core::mem::size_of::<DWORD>() as DWORD;
        query = (WINHTTP_QUERY_STATUS_CODE as DWORD) | (WINHTTP_QUERY_FLAG_NUMBER as DWORD);
        ret = query_headers(
            request,
            query,
            ::core::ptr::null::<WCHAR>(),
            core::ptr::addr_of_mut!(status) as *mut ::core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
            ::core::ptr::null_mut::<DWORD>(),
        );
        if ret == 0 {
            break;
        }

        set_content_length(request, status);

        if ((*request).hdr.disable_flags & (WINHTTP_DISABLE_COOKIES as DWORD)) == 0 {
            record_cookies(request);
        }

        if status == (HTTP_STATUS_REDIRECT as DWORD) && is_passport_request(request) != 0 {
            ret = handle_passport_redirect(request);
        } else if status == (HTTP_STATUS_MOVED as DWORD)
            || status == (HTTP_STATUS_REDIRECT as DWORD)
            || status == (HTTP_STATUS_REDIRECT_KEEP_VERB as DWORD)
        {
            if ((*request).hdr.disable_flags & (WINHTTP_DISABLE_REDIRECTS as DWORD)) != 0
                || (*request).hdr.redirect_policy == (WINHTTP_OPTION_REDIRECT_POLICY_NEVER as DWORD)
            {
                break;
            }

            ret = handle_redirect(request, status);
            if ret == 0 {
                break;
            }

            /* recurse synchronously */
            ret = send_request(
                request,
                ::core::ptr::null::<WCHAR>(),
                0 as DWORD,
                (*request).optional,
                (*request).optional_len,
                0 as DWORD,
                0 as DWORD_PTR,
                (FALSE) as BOOL,
            );
            if ret != 0 {
                continue;
            }
        } else if status == (HTTP_STATUS_DENIED as DWORD)
            || status == (HTTP_STATUS_PROXY_AUTH_REQ as DWORD)
        {
            if (*request).hdr.disable_flags & (WINHTTP_DISABLE_AUTHENTICATION as DWORD) != 0 {
                break;
            }

            if handle_authorization(request, status) == 0 {
                break;
            }

            /* recurse synchronously */
            ret = send_request(
                request,
                ::core::ptr::null::<WCHAR>(),
                0 as DWORD,
                (*request).optional,
                (*request).optional_len,
                0 as DWORD,
                0 as DWORD_PTR,
                (FALSE) as BOOL,
            );
            if ret != 0 {
                continue;
            }
        }
        break;
    }

    netconn_set_timeout((*request).netconn, (FALSE) as BOOL, (*request).receive_timeout);
    if (*request).content_length != 0 {
        ret = refill_buffer(request, (FALSE) as BOOL);
    }

    if async_ != 0 {
        if ret != 0 {
            send_callback(
                core::ptr::addr_of_mut!((*request).hdr),
                WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE as DWORD,
                ::core::ptr::null_mut(),
                0 as DWORD,
            );
        } else {
            let mut result: WINHTTP_ASYNC_RESULT = core::mem::zeroed();
            result.dwResult = API_RECEIVE_RESPONSE as DWORD_PTR;
            result.dwError = GetLastError();
            send_callback(
                core::ptr::addr_of_mut!((*request).hdr),
                WINHTTP_CALLBACK_STATUS_REQUEST_ERROR as DWORD,
                core::ptr::addr_of_mut!(result) as LPVOID,
                ::core::mem::size_of::<WINHTTP_ASYNC_RESULT>() as DWORD,
            );
        }
    }
    return ret;
}
unsafe extern "C" fn task_receive_response(task: *mut task_header) {
    let r: *mut receive_response = task as *mut receive_response;
    receive_response((*r).hdr.request, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpReceiveResponse(hrequest: HINTERNET, reserved: LPVOID) -> BOOL {
    let mut ret: BOOL;
    let mut request: *mut request;

    request = grab_object(hrequest) as *mut request;
    if request.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }
    if (*request).hdr.type_ != WINHTTP_HANDLE_TYPE_REQUEST as DWORD {
        release_object(&raw mut (*request).hdr);
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD);
        return (FALSE) as BOOL;
    }

    if (*(*request).connect).hdr.flags & WINHTTP_FLAG_ASYNC as DWORD != 0 {
        let mut r: *mut receive_response;

        r = heap_alloc((::core::mem::size_of::<receive_response>() as SIZE_T) as _)
            as *mut receive_response;
        if r.is_null() {
            return (FALSE) as BOOL;
        }
        (*r).hdr.request = request;
        (*r).hdr.proc_ =
            Some(task_receive_response as unsafe extern "C" fn(*mut task_header) -> ())
                as Option<unsafe extern "C" fn(*mut task_header) -> ()>;

        addref_object(&raw mut (*request).hdr);
        ret = queue_task(r as *mut task_header);
    } else {
        ret = receive_response(request, (FALSE) as BOOL);
    }

    release_object(&raw mut (*request).hdr);
    if ret != 0 {
        SetLastError(ERROR_SUCCESS as DWORD);
    }
    return ret;
}
unsafe extern "C" fn query_data_available(request: *mut request, available: *mut DWORD, async_: BOOL) -> BOOL {
    let mut count: DWORD = 0;
    let mut ret: BOOL = (TRUE) as BOOL;
    'done: {
        if end_of_read_data(request) != 0 {
            break 'done;
        }
        count = get_available_data(request);
        if (*request).read_chunked == 0 && !(*request).netconn.is_null() {
            count = count.wrapping_add(netconn_query_data_available((*request).netconn) as DWORD);
        }
        if count == 0 {
            ret = refill_buffer(request, async_);
            if ret == 0 {
                break 'done;
            }
            count = get_available_data(request);
            if (*request).read_chunked == 0 && !(*request).netconn.is_null() {
                count = count.wrapping_add(netconn_query_data_available((*request).netconn) as DWORD);
            }
        }
    }
    WINE_TRACE!("%u bytes available\n", count);
    if async_ != 0 {
        if ret != 0 {
            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE as DWORD,
                &raw mut count as LPVOID,
                ::core::mem::size_of::<DWORD>() as DWORD,
            );
        } else {
            let mut result: WINHTTP_ASYNC_RESULT = WINHTTP_ASYNC_RESULT {
                dwResult: 0,
                dwError: 0,
            };
            result.dwResult = API_QUERY_DATA_AVAILABLE as DWORD_PTR;
            result.dwError = GetLastError();
            send_callback(
                &raw mut (*request).hdr,
                WINHTTP_CALLBACK_STATUS_REQUEST_ERROR as DWORD,
                &raw mut result as LPVOID,
                ::core::mem::size_of::<WINHTTP_ASYNC_RESULT>() as DWORD,
            );
        }
    }
    if ret != 0 && !available.is_null() {
        *available = count;
    }
    return ret;
}
unsafe extern "C" fn task_query_data_available(task: *mut task_header) {
    let q: *mut query_data = task as *mut query_data;
    query_data_available((*q).hdr.request, (*q).available, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpQueryDataAvailable(hrequest: HINTERNET, available: LPDWORD) -> BOOL {
    let mut ret: BOOL;
    let mut request: *mut request;

    request = grab_object(hrequest) as *mut request;
    if request.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }
    if (*request).hdr.type_ != WINHTTP_HANDLE_TYPE_REQUEST {
        release_object(&raw mut (*request).hdr);
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE);
        return (FALSE) as BOOL;
    }

    if ((*(*request).connect).hdr.flags & WINHTTP_FLAG_ASYNC) != 0 {
        let mut q: *mut query_data;

        q = heap_alloc((::core::mem::size_of::<query_data>() as SIZE_T) as _) as *mut query_data;
        if q.is_null() {
            return (FALSE) as BOOL;
        }
        (*q).hdr.request = request;
        (*q).hdr.proc_ = Some(task_query_data_available as unsafe extern "C" fn(*mut task_header) -> ());
        (*q).available = available;

        addref_object(&raw mut (*request).hdr);
        ret = queue_task(q as *mut task_header);
    } else {
        ret = query_data_available(request, available, (FALSE) as BOOL);
    }

    release_object(&raw mut (*request).hdr);
    if ret != 0 {
        SetLastError(ERROR_SUCCESS);
    }
    return ret;
}
unsafe extern "C" fn task_read_data(task: *mut task_header) {
    let r: *mut read_data = task as *mut read_data;
    read_data((*r).hdr.request, (*r).buffer, (*r).to_read, (*r).read, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpReadData(
    hrequest: HINTERNET,
    buffer: LPVOID,
    to_read: DWORD,
    read: LPDWORD,
) -> BOOL {
    let mut ret: BOOL;
    let mut request: *mut request;

    request = grab_object(hrequest) as *mut request;
    if request.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }
    if (*request).hdr.type_ != WINHTTP_HANDLE_TYPE_REQUEST as DWORD {
        release_object(&raw mut (*request).hdr);
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE as DWORD);
        return (FALSE) as BOOL;
    }

    if ((*(*request).connect).hdr.flags & WINHTTP_FLAG_ASYNC as DWORD) != 0 {
        let mut r: *mut read_data;

        r = heap_alloc((::core::mem::size_of::<read_data>() as SIZE_T) as _) as *mut read_data;
        if r.is_null() {
            return (FALSE) as BOOL;
        }
        (*r).hdr.request = request;
        (*r).hdr.proc_ = Some(task_read_data);
        (*r).buffer = buffer as *mut ::core::ffi::c_void;
        (*r).to_read = to_read;
        (*r).read = read;

        addref_object(&raw mut (*request).hdr);
        ret = queue_task(r as *mut task_header);
    } else {
        ret = read_data(
            request,
            buffer as *mut ::core::ffi::c_void,
            to_read,
            read,
            (FALSE) as BOOL,
        );
    }

    release_object(&raw mut (*request).hdr);
    if ret != 0 {
        SetLastError(ERROR_SUCCESS as DWORD);
    }
    return ret;
}
unsafe extern "C" fn write_data(request: *mut request, buffer: *const core::ffi::c_void, to_write: DWORD, written: *mut DWORD, async_0: BOOL) -> BOOL {
    let mut ret: BOOL = 0;
    let mut num_bytes: core::ffi::c_int = 0;
    // DIVERGES from the C, which has no check here: a request whose WinHttpSendRequest
    // failed before connecting (12007, no DNS) has a NULL netconn, and the C's write_data
    // handed it straight to netconn_send, which reads conn->secure (+0x98): an access
    // violation in the caller's WinHttpWriteData. Wine's winhttp.c test does exactly that
    // and died on the C and the Rust alike. receive_response already answers a NULL
    // netconn with ERROR_WINHTTP_INCORRECT_HANDLE_STATE; the write path now does the same.
    if (*request).netconn.is_null() {
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_STATE as DWORD);
        ret = FALSE as BOOL;
    } else {
        ret = netconn_send((*request).netconn, buffer, to_write as size_t, core::ptr::addr_of_mut!(num_bytes));
    }
    if async_0 != 0 {
        if ret != 0 {
            send_callback(core::ptr::addr_of_mut!((*request).hdr), WINHTTP_CALLBACK_STATUS_WRITE_COMPLETE as DWORD, core::ptr::addr_of_mut!(num_bytes) as LPVOID, core::mem::size_of::<core::ffi::c_int>() as DWORD);
        } else {
            let mut result: WINHTTP_ASYNC_RESULT = WINHTTP_ASYNC_RESULT {
                dwResult: 0,
                dwError: 0,
            };
            result.dwResult = API_WRITE_DATA as DWORD_PTR;
            result.dwError = GetLastError();
            send_callback(core::ptr::addr_of_mut!((*request).hdr), WINHTTP_CALLBACK_STATUS_REQUEST_ERROR as DWORD, core::ptr::addr_of_mut!(result) as LPVOID, core::mem::size_of::<WINHTTP_ASYNC_RESULT>() as DWORD);
        }
    }
    if ret != 0 && !written.is_null() {
        *written = num_bytes as DWORD;
    }
    return ret;
}
unsafe extern "C" fn task_write_data(task: *mut task_header) {
    let w: *mut write_data = task as *mut write_data;
    write_data((*w).hdr.request, (*w).buffer, (*w).to_write, (*w).written, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn WinHttpWriteData(hrequest: HINTERNET, buffer: LPCVOID, to_write: DWORD, written: LPDWORD) -> BOOL {
    let mut ret: BOOL;
    let mut request: *mut request;

    request = grab_object(hrequest) as *mut request;
    if request.is_null() {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }
    if (*request).hdr.type_ != WINHTTP_HANDLE_TYPE_REQUEST as DWORD {
        release_object(&raw mut (*request).hdr);
        SetLastError(ERROR_WINHTTP_INCORRECT_HANDLE_TYPE);
        return (FALSE) as BOOL;
    }

    if ((*(*request).connect).hdr.flags & WINHTTP_FLAG_ASYNC as DWORD) != 0 {
        let mut w: *mut write_data;

        w = heap_alloc(core::mem::size_of::<write_data>()) as *mut write_data;
        if w.is_null() {
            return (FALSE) as BOOL;
        }
        (*w).hdr.request = request;
        (*w).hdr.proc_ = Some(task_write_data);
        (*w).buffer = buffer;
        (*w).to_write = to_write;
        (*w).written = written;

        addref_object(&raw mut (*request).hdr);
        ret = queue_task(w as *mut task_header);
    } else {
        ret = write_data(request, buffer, to_write, written, (FALSE) as BOOL);
    }

    release_object(&raw mut (*request).hdr);
    if ret != 0 {
        SetLastError(ERROR_SUCCESS);
    }
    return ret;
}
unsafe extern "C" fn impl_from_IWinHttpRequest(iface: *mut IWinHttpRequest) -> *mut winhttp_request {
    CONTAINING_RECORD!(iface, winhttp_request, IWinHttpRequest_iface)
}

unsafe extern "system" fn winhttp_request_AddRef(iface: *mut IWinHttpRequest) -> ULONG {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*request).refs) as *mut ::core::ffi::c_long) as ULONG;
}
unsafe extern "C" fn cancel_request(request: *mut winhttp_request) {
    if (*request).state as u32 <= (REQUEST_STATE_CANCELLED as u32) {
        return;
    }

    SetEvent((*request).cancel);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    WaitForSingleObject((*request).thread, INFINITE);
    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));

    (*request).state = REQUEST_STATE_CANCELLED;

    CloseHandle((*request).thread);
    (*request).thread = core::ptr::null_mut();
}
unsafe extern "C" fn free_request(request: *mut winhttp_request) {
    if ((*request).state as u32) < (REQUEST_STATE_INITIALIZED as u32) {
        return;
    }
    WinHttpCloseHandle((*request).hrequest);
    WinHttpCloseHandle((*request).hconnect);
    WinHttpCloseHandle((*request).hsession);
    CloseHandle((*request).thread);
    CloseHandle((*request).wait);
    CloseHandle((*request).cancel);
    heap_free(((*request).proxy.lpszProxy as PWSTR).cast());
    heap_free(((*request).proxy.lpszProxyBypass as PWSTR).cast());
    heap_free(((*request).buffer).cast());
    heap_free(((*request).verb).cast());
    VariantClear(core::ptr::addr_of_mut!((*request).data));
}

unsafe extern "system" fn winhttp_request_Release(iface: *mut IWinHttpRequest) -> ULONG {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*request).refs));
    if refs == 0 {
        EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
        cancel_request(request);
        free_request(request);
        LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
        (*(*request).cs.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*request).cs));
        heap_free(request as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn winhttp_request_QueryInterface(
    iface: *mut IWinHttpRequest,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let request = impl_from_IWinHttpRequest(iface);
    TRACE!(b"%p, %s, %p\n\0".as_ptr() as PCHAR, request as *const c_void, debugstr_guid(riid), obj as *const c_void);

    if IsEqualGUID!(riid, &IID_IWinHttpRequest)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else {
        FIXME!(b"interface %s not implemented\n\0".as_ptr() as PCHAR, debugstr_guid(riid));
        return E_NOINTERFACE;
    }
    IWinHttpRequest_AddRef(iface);
    S_OK
}

unsafe extern "system" fn winhttp_request_GetTypeInfoCount(
    iface: *mut IWinHttpRequest,
    count: *mut UINT,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let _ = request;
    *count = 1;
    return S_OK;
}
unsafe extern "C" fn get_typeinfo(tid: type_id, ret: *mut *mut ITypeInfo) -> HRESULT {
    let mut hr: HRESULT = 0;

    if winhttp_typelib.is_null() {
        let mut typelib: *mut ITypeLib = core::ptr::null_mut();

        hr = LoadRegTypeLib(
            core::ptr::addr_of!(LIBID_WinHttp),
            5,
            1,
            LOCALE_SYSTEM_DEFAULT,
            &mut typelib,
        );
        if hr < 0 {
            ERR!(b"LoadRegTypeLib failed: %08x\n\0".as_ptr() as PCHAR, hr);
            return hr;
        }
        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(winhttp_typelib) as *mut *mut core::ffi::c_void,
            typelib as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeLib_Release(typelib);
        }
    }

    if winhttp_typeinfo[tid as usize].is_null() {
        let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();

        hr = ITypeLib_GetTypeInfoOfGuid(
            winhttp_typelib,
            winhttp_tid_id[tid as usize],
            &mut typeinfo,
        );
        if hr < 0 {
            ERR!(
                b"GetTypeInfoOfGuid(%s) failed: %08x\n\0".as_ptr() as PCHAR,
                debugstr_guid(winhttp_tid_id[tid as usize]),
                hr,
            );
            return hr;
        }
        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!(winhttp_typeinfo[tid as usize]) as *mut *mut core::ffi::c_void,
            typeinfo as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeInfo_Release(typeinfo);
        }
    }

    *ret = winhttp_typeinfo[tid as usize];
    ITypeInfo_AddRef(winhttp_typeinfo[tid as usize]);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn release_typelib() {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as usize) < (ARRAY_SIZE!(winhttp_typeinfo) as usize) {
        if !winhttp_typeinfo[i as usize].is_null() {
            ITypeInfo_Release(winhttp_typeinfo[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    if !winhttp_typelib.is_null() {
        ITypeLib_Release(winhttp_typelib);
    }
}

unsafe extern "system" fn winhttp_request_GetTypeInfo(
    iface: *mut IWinHttpRequest,
    index: UINT,
    lcid: LCID,
    info: *mut *mut ITypeInfo,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let _ = request;
    let _ = index;
    let _ = lcid;

    return get_typeinfo((IWinHttpRequest_tid) as type_id, info);
}

unsafe extern "system" fn winhttp_request_GetIDsOfNames(
    iface: *mut IWinHttpRequest,
    riid: REFIID,
    names: *mut LPOLESTR,
    count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if names.is_null() || count == 0 || dispid.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo((IWinHttpRequest_tid) as type_id, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, names, count, dispid as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn winhttp_request_Invoke(
    iface: *mut IWinHttpRequest,
    member: DISPID,
    riid: REFIID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    mut result: *mut VARIANT,
    excep_info: *mut EXCEPINFO,
    mut arg_err: *mut UINT,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if !IsEqualIID(riid, &IID_NULL) {
        return DISP_E_UNKNOWNINTERFACE;
    }

    if member == (DISPID_HTTPREQUEST_OPTION as DISPID) {
        let mut ret_value: VARIANT = core::mem::zeroed();
        let mut option: VARIANT = core::mem::zeroed();
        let mut err_pos: UINT = 0;

        if result.is_null() {
            result = &mut ret_value;
        }
        if arg_err.is_null() {
            arg_err = &mut err_pos;
        }

        VariantInit(&mut option);
        VariantInit(result);

        if flags == 0 {
            return S_OK;
        }

        if flags as u32 == DISPATCH_PROPERTYPUT {
            hr = DispGetParam(
                params,
                0,
                (VT_I4 as u16),
                &mut option,
                arg_err,
            );
            if hr < 0 {
                return hr;
            }

            hr = IWinHttpRequest_put_Option(
                core::ptr::addr_of_mut!((*request).IWinHttpRequest_iface),
                V_I4(&option) as WinHttpRequestOption,
                *(*params).rgvarg.add(0),
            );
            if hr < 0 {
                WARN!(
                    b"put_Option(%d) failed: %x\n\0".as_ptr() as PCHAR,
                    V_I4(&option),
                    hr,
                );
            }
            return hr;
        } else if (flags as u32 & (DISPATCH_PROPERTYGET | DISPATCH_METHOD)) != 0 {
            hr = DispGetParam(
                params,
                0,
                (VT_I4 as u16),
                &mut option,
                arg_err,
            );
            if hr < 0 {
                return hr;
            }

            hr = IWinHttpRequest_get_Option(
                core::ptr::addr_of_mut!((*request).IWinHttpRequest_iface),
                V_I4(&option) as WinHttpRequestOption,
                result,
            );
            if hr < 0 {
                WARN!(
                    b"get_Option(%d) failed: %x\n\0".as_ptr() as PCHAR,
                    V_I4(&option),
                    hr,
                );
            }
            return hr;
        }

        return E_NOTIMPL;
    }

    hr = get_typeinfo((IWinHttpRequest_tid) as type_id, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*request).IWinHttpRequest_iface) as PVOID,
            member as MEMBERID,
            flags,
            params,
            result,
            excep_info,
            arg_err,
        );
        ITypeInfo_Release(typeinfo);
    }
    hr
}
unsafe extern "system" fn winhttp_request_SetProxy(
    iface: *mut IWinHttpRequest,
    proxy_setting: HTTPREQUEST_PROXY_SETTING,
    mut proxy_server: VARIANT,
    mut bypass_list: VARIANT,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut err: DWORD = ERROR_SUCCESS as DWORD;

    EnterCriticalSection(&raw mut (*request).cs);
    match (proxy_setting) as u32 {
        HTTPREQUEST_PROXYSETTING_DEFAULT => {
            (*request).proxy.dwAccessType = WINHTTP_ACCESS_TYPE_DEFAULT_PROXY as DWORD;
            heap_free((*request).proxy.lpszProxy as *mut core::ffi::c_void);
            heap_free((*request).proxy.lpszProxyBypass as *mut core::ffi::c_void);
            (*request).proxy.lpszProxy = core::ptr::null_mut();
            (*request).proxy.lpszProxyBypass = core::ptr::null_mut();
        }
        HTTPREQUEST_PROXYSETTING_DIRECT => {
            (*request).proxy.dwAccessType = WINHTTP_ACCESS_TYPE_NO_PROXY as DWORD;
            heap_free((*request).proxy.lpszProxy as *mut core::ffi::c_void);
            heap_free((*request).proxy.lpszProxyBypass as *mut core::ffi::c_void);
            (*request).proxy.lpszProxy = core::ptr::null_mut();
            (*request).proxy.lpszProxyBypass = core::ptr::null_mut();
        }
        HTTPREQUEST_PROXYSETTING_PROXY => {
            (*request).proxy.dwAccessType = WINHTTP_ACCESS_TYPE_NAMED_PROXY as DWORD;
            if V_VT(&raw mut proxy_server) as ::core::ffi::c_int
                == VT_BSTR as ::core::ffi::c_int
            {
                heap_free((*request).proxy.lpszProxy as *mut core::ffi::c_void);
                (*request).proxy.lpszProxy =
                    strdupW(V_BSTR(&raw mut proxy_server) as *const WCHAR) as LPWSTR;
            }
            if V_VT(&raw mut bypass_list) as ::core::ffi::c_int
                == VT_BSTR as ::core::ffi::c_int
            {
                heap_free((*request).proxy.lpszProxyBypass as *mut core::ffi::c_void);
                (*request).proxy.lpszProxyBypass =
                    strdupW(V_BSTR(&raw mut bypass_list) as *const WCHAR) as LPWSTR;
            }
        }
        _ => {
            err = ERROR_INVALID_PARAMETER as DWORD;
        }
    }
    LeaveCriticalSection(&raw mut (*request).cs);
    return HRESULT_FROM_WIN32!(err);
}
unsafe extern "system" fn winhttp_request_SetCredentials(
    iface: *mut IWinHttpRequest,
    username: BSTR,
    password: BSTR,
    flags: HTTPREQUEST_SETCREDENTIALS_FLAGS,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut target: DWORD = 0;
    let mut scheme: DWORD = WINHTTP_AUTH_SCHEME_BASIC as DWORD;
    let mut err: DWORD = ERROR_SUCCESS as DWORD;

    EnterCriticalSection(&raw mut (*request).cs);
    'done: {
        if ((*request).state as i64) < (REQUEST_STATE_OPEN as i64) {
            err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_OPEN as DWORD;
            break 'done;
        }
        if (flags as i64) == (HTTPREQUEST_SETCREDENTIALS_FOR_SERVER as i64) {
            target = WINHTTP_AUTH_TARGET_SERVER as DWORD;
        } else if (flags as i64) == (HTTPREQUEST_SETCREDENTIALS_FOR_PROXY as i64) {
            target = WINHTTP_AUTH_TARGET_PROXY as DWORD;
        } else {
            err = ERROR_INVALID_PARAMETER as DWORD;
            break 'done;
        }
        if WinHttpSetCredentials(
            (*request).hrequest,
            target,
            scheme,
            username as LPCWSTR,
            password as LPCWSTR,
            core::ptr::null_mut(),
        ) == 0
        {
            err = GetLastError();
        }
    }
    LeaveCriticalSection(&raw mut (*request).cs);
    return HRESULT_FROM_WIN32!(err);
}
unsafe extern "C" fn initialize_request(request: *mut winhttp_request) {
    (*request).wait = CreateEventW(core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
    (*request).cancel = CreateEventW(core::ptr::null_mut(), (FALSE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
    (*request).connect_timeout = 60000;
    (*request).send_timeout = 30000;
    (*request).receive_timeout = 30000;
    (*request).url_codepage = CP_UTF8;
    VariantInit(core::ptr::addr_of_mut!((*request).data));
    (*request).state = REQUEST_STATE_INITIALIZED;
}
unsafe extern "C" fn reset_request(request: *mut winhttp_request) {
    cancel_request(request);
    WinHttpCloseHandle((*request).hrequest);
    (*request).hrequest = core::ptr::null_mut();
    WinHttpCloseHandle((*request).hconnect);
    (*request).hconnect = core::ptr::null_mut();
    heap_free((*request).buffer as *mut core::ffi::c_void);
    (*request).buffer = core::ptr::null_mut();
    heap_free((*request).verb as *mut core::ffi::c_void);
    (*request).verb = core::ptr::null_mut();
    (*request).offset = 0;
    (*request).bytes_available = 0;
    (*request).bytes_read = 0;
    (*request).error = ERROR_SUCCESS;
    (*request).logon_policy = 0;
    (*request).disable_feature = 0;
    (*request).async_ = (FALSE as i32);
    (*request).connect_timeout = 60000;
    (*request).send_timeout = 30000;
    (*request).receive_timeout = 30000;
    (*request).url_codepage = CP_UTF8;
    heap_free((*request).proxy.lpszProxy as *mut core::ffi::c_void);
    (*request).proxy.lpszProxy = core::ptr::null_mut();
    heap_free((*request).proxy.lpszProxyBypass as *mut core::ffi::c_void);
    (*request).proxy.lpszProxyBypass = core::ptr::null_mut();
    VariantClear(core::ptr::addr_of_mut!((*request).data));
    (*request).state = REQUEST_STATE_INITIALIZED;
}

unsafe extern "system" fn winhttp_request_Open(
    iface: *mut IWinHttpRequest,
    method: BSTR,
    url: BSTR,
    mut async_0: VARIANT,
) -> HRESULT {
    static typeW: [WCHAR; 4] = [0x002Au16, 0x002F, 0x002A, 0x0000];
    static mut acceptW: [*const WCHAR; 2] = [
        &raw const typeW as *const WCHAR,
        core::ptr::null(),
    ];
    static httpsW: [WCHAR; 5] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073];
    static user_agentW: [WCHAR; 58] = [
    0x004Du16, 0x006F, 0x007A, 0x0069, 0x006C, 0x006C, 0x0061, 0x002F, 0x0034, 0x002E,
    0x0030, 0x0020, 0x0028, 0x0063, 0x006F, 0x006D, 0x0070, 0x0061, 0x0074, 0x0069,
    0x0062, 0x006C, 0x0065, 0x003B, 0x0020, 0x0057, 0x0069, 0x006E, 0x0033, 0x0032,
    0x003B, 0x0020, 0x0057, 0x0069, 0x006E, 0x0048, 0x0074, 0x0074, 0x0070, 0x002E,
    0x0057, 0x0069, 0x006E, 0x0048, 0x0074, 0x0074, 0x0070, 0x0052, 0x0065, 0x0071,
    0x0075, 0x0065, 0x0073, 0x0074, 0x002E, 0x0035, 0x0029, 0x0000,
];

    let mut request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut uc: URL_COMPONENTS = core::mem::zeroed();
    let mut hostname: *mut WCHAR = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut verb: *mut WCHAR = core::ptr::null_mut();
    let mut err: DWORD = ERROR_OUTOFMEMORY as DWORD;
    let mut len: DWORD = 0;
    let mut flags: DWORD = 0 as DWORD;

    if method.is_null() || url.is_null() {
        return E_INVALIDARG;
    }

    memset(
        &raw mut uc as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<URL_COMPONENTS>() as size_t,
    );
    uc.dwStructSize = core::mem::size_of::<URL_COMPONENTS>() as DWORD;
    uc.dwSchemeLength = !(0 as DWORD);
    uc.dwHostNameLength = !(0 as DWORD);
    uc.dwUrlPathLength = !(0 as DWORD);
    uc.dwExtraInfoLength = !(0 as DWORD);
    if WinHttpCrackUrl(
        url as LPCWSTR,
        0 as DWORD,
        0 as DWORD,
        &raw mut uc,
    ) == 0
    {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    EnterCriticalSection(&raw mut (*request).cs);
    reset_request(request);

    'error: {
        hostname = heap_alloc(
            ((uc.dwHostNameLength.wrapping_add(1 as DWORD) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as *mut WCHAR;
        if hostname.is_null() {
            break 'error;
        }
        memcpy(
            hostname as *mut core::ffi::c_void,
            uc.lpszHostName as *const core::ffi::c_void,
            (uc.dwHostNameLength as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        *hostname.offset(uc.dwHostNameLength as isize) = 0 as WCHAR;

        path = heap_alloc(
            ((uc.dwUrlPathLength
                .wrapping_add(uc.dwExtraInfoLength)
                .wrapping_add(1 as DWORD) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as *mut WCHAR;
        if path.is_null() {
            break 'error;
        }
        memcpy(
            path as *mut core::ffi::c_void,
            uc.lpszUrlPath as *const core::ffi::c_void,
            (uc.dwUrlPathLength.wrapping_add(uc.dwExtraInfoLength) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        *path.offset(uc.dwUrlPathLength.wrapping_add(uc.dwExtraInfoLength) as isize) =
            0 as WCHAR;

        verb = strdupW(method as *const WCHAR);
        if verb.is_null() {
            break 'error;
        }
        if (VariantChangeType(
            &raw mut async_0,
            &raw mut async_0,
            0 as USHORT,
            VT_BOOL as VARTYPE,
        ) >= 0 as HRESULT)
            && V_BOOL(&raw mut async_0) != 0
        {
            (*request).async_ = TRUE as BOOL;
        } else {
            (*request).async_ = FALSE as BOOL;
        }

        if (*request).hsession.is_null() {
            (*request).hsession = WinHttpOpen(
                &raw const user_agentW as LPCWSTR,
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY as DWORD,
                core::ptr::null(),
                core::ptr::null(),
                WINHTTP_FLAG_ASYNC as DWORD,
            );
            if (*request).hsession.is_null() {
                err = GetLastError();
                break 'error;
            }
            (*request).hconnect = WinHttpConnect(
                (*request).hsession,
                hostname as LPCWSTR,
                uc.nPort,
                0 as DWORD,
            );
            if (*request).hconnect.is_null() {
                WinHttpCloseHandle((*request).hsession);
                (*request).hsession = core::ptr::null_mut();
                err = GetLastError();
                break 'error;
            }
        } else {
            (*request).hconnect = WinHttpConnect(
                (*request).hsession,
                hostname as LPCWSTR,
                uc.nPort,
                0 as DWORD,
            );
            if (*request).hconnect.is_null() {
                err = GetLastError();
                break 'error;
            }
        }

        len = ARRAY_SIZE!(httpsW) as DWORD;
        if uc.dwSchemeLength == len
            && memcmp(
                uc.lpszScheme as *const core::ffi::c_void,
                &raw const httpsW as *const core::ffi::c_void,
                (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) == 0
        {
            flags |= WINHTTP_FLAG_SECURE as DWORD;
        }

        (*request).hrequest = WinHttpOpenRequest(
            (*request).hconnect,
            method as LPCWSTR,
            path as LPCWSTR,
            core::ptr::null(),
            core::ptr::null(),
            &raw mut acceptW as *mut LPCWSTR,
            flags,
        );
        if (*request).hrequest.is_null() {
            err = GetLastError();
            break 'error;
        }
        WinHttpSetOption(
            (*request).hrequest,
            WINHTTP_OPTION_CONTEXT_VALUE as DWORD,
            &raw mut request as LPVOID,
            core::mem::size_of::<*mut winhttp_request>() as DWORD,
        );

        (*request).state = REQUEST_STATE_OPEN;
        (*request).verb = verb;
        heap_free(hostname as *mut core::ffi::c_void);
        heap_free(path as *mut core::ffi::c_void);
        LeaveCriticalSection(&raw mut (*request).cs);
        return S_OK;
    }

    WinHttpCloseHandle((*request).hconnect);
    (*request).hconnect = core::ptr::null_mut();
    heap_free(hostname as *mut core::ffi::c_void);
    heap_free(path as *mut core::ffi::c_void);
    heap_free(verb as *mut core::ffi::c_void);
    LeaveCriticalSection(&raw mut (*request).cs);
    return HRESULT_FROM_WIN32!(err);
}

unsafe extern "system" fn winhttp_request_SetRequestHeader(
    iface: *mut IWinHttpRequest,
    header: BSTR,
    value: BSTR,
) -> HRESULT {
    static fmtW: [u16; 9] = [0x0025u16, 0x0073, 0x003A, 0x0020, 0x0025, 0x0073, 0x000D, 0x000A, 0x0000];
    static emptyW: [u16; 1] = [0];
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut len: DWORD = 0;
    let mut err: DWORD = ERROR_SUCCESS;
    let mut str: *mut WCHAR = core::ptr::null_mut();

    if header.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    'done: {
        if (*request).state < REQUEST_STATE_OPEN {
            err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_OPEN;
            break 'done;
        }
        if (*request).state >= REQUEST_STATE_SENT {
            err = ERROR_WINHTTP_CANNOT_CALL_AFTER_SEND;
            break 'done;
        }
        len = (strlenW(header) + 4) as DWORD;
        if !value.is_null() {
            len += (strlenW(value)) as u32;
        }
        str = heap_alloc((((len + 1) as SIZE_T)
            * (core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as *mut WCHAR;
        if str.is_null() {
            err = ERROR_OUTOFMEMORY;
            break 'done;
        }
        sprintfW(
            str,
            fmtW.as_ptr() as *const WCHAR,
            header,
            if value.is_null() {
                emptyW.as_ptr() as BSTR
            } else {
                value
            },
        );
        if WinHttpAddRequestHeaders(
            (*request).hrequest,
            str as LPCWSTR,
            len,
            WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
        ) == 0
        {
            err = GetLastError();
        }
        heap_free(str as *mut core::ffi::c_void);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    HRESULT_FROM_WIN32!(err)
}
unsafe extern "system" fn winhttp_request_GetResponseHeader(
    iface: *mut IWinHttpRequest,
    header: BSTR,
    value: *mut BSTR,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut size: DWORD = 0;
    let mut err: DWORD = ERROR_SUCCESS;

    EnterCriticalSection(&raw mut (*request).cs);
    'done: {
        if ((*request).state as ::core::ffi::c_uint) < REQUEST_STATE_SENT as ::core::ffi::c_uint {
            err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND;
            break 'done;
        }
        if header.is_null() || value.is_null() {
            err = ERROR_INVALID_PARAMETER;
            break 'done;
        }
        size = 0;
        if WinHttpQueryHeaders(
            (*request).hrequest,
            WINHTTP_QUERY_CUSTOM,
            header as LPCWSTR,
            core::ptr::null_mut(),
            &raw mut size,
            core::ptr::null_mut(),
        ) == 0
        {
            err = GetLastError();
            if err != ERROR_INSUFFICIENT_BUFFER {
                break 'done;
            }
        }
        *value = SysAllocStringLen(
            core::ptr::null(),
            (size as usize / core::mem::size_of::<WCHAR>()) as UINT,
        );
        if (*value).is_null() {
            err = ERROR_OUTOFMEMORY;
            break 'done;
        }
        err = ERROR_SUCCESS;
        if WinHttpQueryHeaders(
            (*request).hrequest,
            WINHTTP_QUERY_CUSTOM,
            header as LPCWSTR,
            *value as LPVOID,
            &raw mut size,
            core::ptr::null_mut(),
        ) == 0
        {
            err = GetLastError();
            SysFreeString(*value);
        }
    }
    LeaveCriticalSection(&raw mut (*request).cs);
    return HRESULT_FROM_WIN32!(err);
}

unsafe extern "system" fn winhttp_request_GetAllResponseHeaders(
    iface: *mut IWinHttpRequest,
    headers: *mut BSTR,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut size: DWORD = 0;
    let mut err: DWORD = ERROR_SUCCESS as DWORD;

    if headers.is_null() {
        return E_INVALIDARG as HRESULT;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    'done: {
        if (*request).state < REQUEST_STATE_SENT as _ {
            err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND as DWORD;
            break 'done;
        }
        size = 0 as DWORD;
        if WinHttpQueryHeaders(
            (*request).hrequest,
            WINHTTP_QUERY_RAW_HEADERS_CRLF as DWORD,
            core::ptr::null(),
            core::ptr::null_mut(),
            &mut size,
            core::ptr::null_mut(),
        ) == 0
        {
            err = GetLastError();
            if err != ERROR_INSUFFICIENT_BUFFER as DWORD {
                break 'done;
            }
        }
        *headers = SysAllocStringLen(
            core::ptr::null(),
            size / core::mem::size_of::<WCHAR>() as DWORD,
        );
        if (*headers).is_null() {
            err = ERROR_OUTOFMEMORY as DWORD;
            break 'done;
        }
        err = ERROR_SUCCESS as DWORD;
        if WinHttpQueryHeaders(
            (*request).hrequest,
            WINHTTP_QUERY_RAW_HEADERS_CRLF as DWORD,
            core::ptr::null(),
            *headers as LPVOID,
            &mut size,
            core::ptr::null_mut(),
        ) == 0
        {
            err = GetLastError();
            SysFreeString(*headers);
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    return HRESULT_FROM_WIN32!(err);
}
unsafe extern "system" fn wait_status_callback(handle: HINTERNET, context: DWORD_PTR, status: DWORD, buffer: LPVOID, size: DWORD) {
    let request: *mut winhttp_request = context as *mut winhttp_request;
    match status {
        WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE => {
            (*request).bytes_available = *(buffer as *mut DWORD);
            (*request).error = ERROR_SUCCESS;
        }
        WINHTTP_CALLBACK_STATUS_READ_COMPLETE => {
            (*request).bytes_read = size;
            (*request).error = ERROR_SUCCESS;
        }
        WINHTTP_CALLBACK_STATUS_REQUEST_ERROR => {
            let result: *mut WINHTTP_ASYNC_RESULT = buffer as *mut WINHTTP_ASYNC_RESULT;
            (*request).error = (*result).dwError;
        }
        _ => {
            (*request).error = ERROR_SUCCESS;
        }
    }
    SetEvent((*request).wait);
}
unsafe extern "C" fn wait_set_status_callback(request: *mut winhttp_request, mut status: DWORD) {
    status |= WINHTTP_CALLBACK_STATUS_REQUEST_ERROR;
    WinHttpSetStatusCallback(
        (*request).hrequest,
        Some(wait_status_callback),
        status,
        0,
    );
}
unsafe extern "C" fn wait_for_completion(request: *mut winhttp_request) -> DWORD {
    let handles: [HANDLE; 2] = [(*request).wait, (*request).cancel];
    let result: DWORD = WaitForMultipleObjects(2, handles.as_ptr(), (FALSE) as BOOL, INFINITE);
    if result == WAIT_OBJECT_0 {
    } else if result == WAIT_OBJECT_0 + 1 {
        (*request).error = ERROR_CANCELLED as DWORD;
    } else {
        (*request).error = GetLastError();
    }
    (*request).error
}
unsafe extern "C" fn request_receive(request: *mut winhttp_request) -> HRESULT {
    let mut err: DWORD = 0;
    let mut size: DWORD;
    let mut buflen: DWORD = 4096;
    let mut failed: bool = false;

    wait_set_status_callback(request, WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE);
    if WinHttpReceiveResponse((*request).hrequest, core::ptr::null_mut()) == 0 {
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    err = wait_for_completion(request);
    if err != 0 {
        return HRESULT_FROM_WIN32!(err);
    }
    if strcmpW((*request).verb, headW.as_ptr()) == 0 {
        (*request).state = REQUEST_STATE_RESPONSE_RECEIVED;
        return S_OK;
    }
    (*request).buffer = heap_alloc((buflen as SIZE_T) as _) as *mut core::ffi::c_char;
    if (*request).buffer.is_null() {
        return E_OUTOFMEMORY;
    }
    *(*request).buffer.offset(0 as isize) = 0 as core::ffi::c_char;
    size = 0;
    loop {
        wait_set_status_callback(request, WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE);
        if WinHttpQueryDataAvailable((*request).hrequest, &raw mut (*request).bytes_available) == 0 {
            err = GetLastError();
            failed = true;
            break;
        }
        err = wait_for_completion(request);
        if err != 0 {
            failed = true;
            break;
        }
        if (*request).bytes_available == 0 {
            break;
        }
        size = size.wrapping_add((*request).bytes_available);
        if buflen < size {
            let mut tmp: *mut core::ffi::c_char = core::ptr::null_mut();
            while buflen < size {
                buflen = buflen.wrapping_mul(2);
            }
            tmp = heap_realloc((*request).buffer as *mut core::ffi::c_void, (buflen as SIZE_T) as _) as *mut core::ffi::c_char;
            if tmp.is_null() {
                err = ERROR_OUTOFMEMORY;
                failed = true;
                break;
            }
            (*request).buffer = tmp;
        }
        wait_set_status_callback(request, WINHTTP_CALLBACK_STATUS_READ_COMPLETE);
        if WinHttpReadData(
            (*request).hrequest,
            (*request).buffer.offset((*request).offset as isize) as LPVOID,
            (*request).bytes_available,
            &raw mut (*request).bytes_read,
        ) == 0 {
            err = GetLastError();
            failed = true;
            break;
        }
        err = wait_for_completion(request);
        if err != 0 {
            failed = true;
            break;
        }
        (*request).offset = (*request).offset.wrapping_add((*request).bytes_read);
        if (*request).bytes_read == 0 {
            break;
        }
    }

    if failed {
        heap_free((*request).buffer as *mut core::ffi::c_void);
        (*request).buffer = core::ptr::null_mut();
        return HRESULT_FROM_WIN32!(err);
    }

    (*request).state = REQUEST_STATE_RESPONSE_RECEIVED;
    return S_OK;
}
unsafe extern "C" fn request_set_parameters(request: *mut winhttp_request) -> DWORD {
    if WinHttpSetOption(
        (*request).hrequest,
        WINHTTP_OPTION_PROXY as DWORD,
        core::ptr::addr_of_mut!((*request).proxy) as LPVOID,
        core::mem::size_of::<WINHTTP_PROXY_INFO>() as DWORD,
    ) == 0
    {
        return GetLastError();
    }

    if WinHttpSetOption(
        (*request).hrequest,
        WINHTTP_OPTION_AUTOLOGON_POLICY as DWORD,
        core::ptr::addr_of_mut!((*request).logon_policy) as LPVOID,
        core::mem::size_of::<DWORD>() as DWORD,
    ) == 0
    {
        return GetLastError();
    }

    if WinHttpSetOption(
        (*request).hrequest,
        WINHTTP_OPTION_DISABLE_FEATURE as DWORD,
        core::ptr::addr_of_mut!((*request).disable_feature) as LPVOID,
        core::mem::size_of::<DWORD>() as DWORD,
    ) == 0
    {
        return GetLastError();
    }

    if WinHttpSetTimeouts(
        (*request).hrequest,
        (*request).resolve_timeout as core::ffi::c_int,
        (*request).connect_timeout as core::ffi::c_int,
        (*request).send_timeout as core::ffi::c_int,
        (*request).receive_timeout as core::ffi::c_int,
    ) == 0
    {
        return GetLastError();
    }

    return ERROR_SUCCESS as DWORD;
}
unsafe extern "C" fn request_set_utf8_content_type(request: *mut winhttp_request) {
    static fmtW: [u16; 7] = [0x0025u16, 0x0073, 0x003A, 0x0020, 0x0025, 0x0073, 0x0000];
    static text_plainW: [u16; 11] = [
    0x0074u16, 0x0065, 0x0078, 0x0074, 0x002F, 0x0070, 0x006C, 0x0061, 0x0069, 0x006E,
    0x0000,
];
    static charset_utf8W: [u16; 14] = [
    0x0063u16, 0x0068, 0x0061, 0x0072, 0x0073, 0x0065, 0x0074, 0x003D, 0x0075, 0x0074,
    0x0066, 0x002D, 0x0038, 0x0000,
];
    let mut headerW: [WCHAR; 64] = [0; 64];
    let mut len: core::ffi::c_int;

    len = sprintfW(
        headerW.as_mut_ptr() as *mut wchar_t,
        fmtW.as_ptr() as *const wchar_t,
        attr_content_type.as_ptr() as *const WCHAR,
        text_plainW.as_ptr() as *const WCHAR,
    );
    WinHttpAddRequestHeaders(
        (*request).hrequest,
        headerW.as_ptr() as LPCWSTR,
        len as DWORD,
        WINHTTP_ADDREQ_FLAG_ADD_IF_NEW as DWORD,
    );
    len = sprintfW(
        headerW.as_mut_ptr() as *mut wchar_t,
        fmtW.as_ptr() as *const wchar_t,
        attr_content_type.as_ptr() as *const WCHAR,
        charset_utf8W.as_ptr() as *const WCHAR,
    );
    WinHttpAddRequestHeaders(
        (*request).hrequest,
        headerW.as_ptr() as LPCWSTR,
        len as DWORD,
        WINHTTP_ADDREQ_FLAG_COALESCE_WITH_SEMICOLON as DWORD,
    );
}
unsafe extern "C" fn request_send(request: *mut winhttp_request) -> HRESULT {
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut data: VARIANT = core::mem::zeroed();
    let mut ptr: *mut c_char = core::ptr::null_mut();
    let mut size: LONG = 0;
    let mut hr: HRESULT = 0;
    let mut err: DWORD = 0;

    'body: {
        err = request_set_parameters(request);
        if err != 0 {
            return HRESULT_FROM_WIN32!(err);
        }
        if strcmpW((*request).verb, getW.as_ptr()) != 0 {
            VariantInit(&raw mut data);
            if V_VT(&raw mut (*request).data) == VT_BSTR {
                let mut cp: UINT = CP_ACP;
                let str: *const WCHAR = V_BSTR(&raw mut (*request).data) as *const WCHAR;
                let mut i: c_int = 0;
                let len: c_int = (strlenW(str)) as i32;

                i = 0;
                while i < len {
                    if *str.offset(i as isize) as c_int > 127 {
                        cp = CP_UTF8;
                        break;
                    }
                    i += 1;
                }
                size = WideCharToMultiByte(
                    cp,
                    0,
                    str,
                    len,
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                ) as LONG;
                ptr = heap_alloc(size as _) as *mut c_char;
                if ptr.is_null() {
                    return E_OUTOFMEMORY;
                }
                WideCharToMultiByte(
                    cp,
                    0,
                    str,
                    len,
                    ptr as LPSTR,
                    size as c_int,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                );
                if cp == CP_UTF8 {
                    request_set_utf8_content_type(request);
                }
            } else if VariantChangeType(
                &raw mut data,
                &raw mut (*request).data,
                0,
                VT_ARRAY | VT_UI1,
            ) == S_OK
            {
                sa = V_ARRAY(&raw mut data);
                hr = SafeArrayAccessData(sa, &raw mut ptr as *mut *mut c_void);
                if hr != S_OK {
                    return hr;
                }
                hr = SafeArrayGetUBound(sa, 1, &raw mut size);
                if hr != S_OK {
                    SafeArrayUnaccessData(sa);
                    return hr;
                }
                size += 1;
            }
        }
        wait_set_status_callback(request, WINHTTP_CALLBACK_STATUS_REQUEST_SENT);
        if WinHttpSendRequest(
            (*request).hrequest,
            core::ptr::null(),
            0,
            ptr as LPVOID,
            size as DWORD,
            size as DWORD,
            0,
        ) == 0
        {
            err = GetLastError();
            break 'body;
        }
        err = wait_for_completion(request);
        if err != 0 {
            break 'body;
        }
        if !sa.is_null() {
            SafeArrayUnaccessData(sa);
        } else {
            heap_free(ptr as *mut c_void);
        }
        (*request).state = REQUEST_STATE_SENT;
        return S_OK;
    }

    if !sa.is_null() {
        SafeArrayUnaccessData(sa);
    } else {
        heap_free(ptr as *mut c_void);
    }
    HRESULT_FROM_WIN32!(err)
}
unsafe extern "C" fn request_send_and_receive(request: *mut winhttp_request) -> HRESULT {
    let mut hr: HRESULT = request_send(request);
    if hr == S_OK {
        hr = request_receive(request);
    }
    hr
}

unsafe extern "system" fn send_and_receive_proc(arg: *mut core::ffi::c_void) -> DWORD {
    let request: *mut winhttp_request = arg as *mut winhttp_request;
    return request_send_and_receive(request) as DWORD;
}
unsafe extern "C" fn request_wait(request: *mut winhttp_request, timeout: DWORD) -> DWORD {
    let mut thread: HANDLE = (*request).thread;
    let mut err: DWORD = 0;
    let mut ret: DWORD = 0;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    loop {
        err = MsgWaitForMultipleObjects(
            1,
            &raw mut thread,
            (FALSE) as BOOL,
            timeout,
            QS_ALLINPUT,
        );
        if !(err == WAIT_OBJECT_0 + 1) {
            break;
        }
        let mut msg: MSG = core::mem::zeroed();
        while PeekMessageW(
            &raw mut msg,
            core::ptr::null_mut(),
            0,
            0,
            PM_REMOVE,
        ) != 0
        {
            TranslateMessage(&raw mut msg);
            DispatchMessageW(&raw mut msg);
        }
    }
    match err {
        WAIT_OBJECT_0 => {
            ret = (*request).error;
        }
        WAIT_TIMEOUT => {
            ret = ERROR_TIMEOUT;
        }
        _ => {
            ret = GetLastError();
        }
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    ret
}
unsafe extern "system" fn winhttp_request_Send(iface: *mut IWinHttpRequest, mut body: VARIANT) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut hr: HRESULT = 0;

    EnterCriticalSection(&raw mut (*request).cs);
    if ((*request).state as u32) < (REQUEST_STATE_OPEN as u32) {
        LeaveCriticalSection(&raw mut (*request).cs);
        return HRESULT_FROM_WIN32!(ERROR_WINHTTP_CANNOT_CALL_BEFORE_OPEN);
    }
    if ((*request).state as u32) >= (REQUEST_STATE_SENT as u32) {
        LeaveCriticalSection(&raw mut (*request).cs);
        return S_OK;
    }
    VariantClear(&raw mut (*request).data);
    hr = VariantCopyInd(&raw mut (*request).data, &raw mut body);
    if hr != S_OK {
        LeaveCriticalSection(&raw mut (*request).cs);
        return hr;
    }
    (*request).thread = CreateThread(
        core::ptr::null_mut(),
        0,
        Some(send_and_receive_proc as unsafe extern "system" fn(LPVOID) -> DWORD),
        request as LPVOID,
        0,
        core::ptr::null_mut(),
    );
    if (*request).thread.is_null() {
        LeaveCriticalSection(&raw mut (*request).cs);
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    if (*request).async_ == 0 {
        hr = HRESULT_FROM_WIN32!(request_wait(request, INFINITE));
    }
    LeaveCriticalSection(&raw mut (*request).cs);
    hr
}
unsafe extern "system" fn winhttp_request_get_Status(
    iface: *mut IWinHttpRequest,
    status: *mut LONG,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    let mut flags: DWORD = 0;
    let mut status_code: DWORD = 0;
    let mut len: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let mut index: DWORD = 0 as DWORD;

    if status.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(&raw mut (*request).cs);
    if ((*request).state as u32) < (REQUEST_STATE_SENT as u32) {
        err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND as DWORD;
    } else {
        flags = (WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER) as DWORD;
        if WinHttpQueryHeaders(
            (*request).hrequest,
            flags,
            core::ptr::null(),
            &raw mut status_code as LPVOID,
            &raw mut len,
            &raw mut index,
        ) == 0
        {
            err = GetLastError();
        } else {
            *status = status_code as LONG;
        }
    }
    LeaveCriticalSection(&raw mut (*request).cs);
    HRESULT_FROM_WIN32!(err)
}
unsafe extern "system" fn winhttp_request_get_StatusText(iface: *mut IWinHttpRequest, status: *mut BSTR) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    let mut len: DWORD = 0 as DWORD;
    let mut index: DWORD = 0 as DWORD;

    if status.is_null() {
        return E_INVALIDARG as HRESULT;
    }

    EnterCriticalSection(&raw mut (*request).cs);
    'done: {
        if ((*request).state as ::core::ffi::c_uint) < (REQUEST_STATE_SENT as ::core::ffi::c_uint) {
            err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND as DWORD;
            break 'done;
        }
        if WinHttpQueryHeaders(
            (*request).hrequest,
            WINHTTP_QUERY_STATUS_TEXT as DWORD,
            ::core::ptr::null::<WCHAR>(),
            core::ptr::null_mut(),
            &raw mut len,
            &raw mut index,
        ) == 0
        {
            err = GetLastError();
            if err != ERROR_INSUFFICIENT_BUFFER as DWORD {
                break 'done;
            }
        }
        *status = SysAllocStringLen(
            ::core::ptr::null::<OLECHAR>(),
            ((len as usize) / core::mem::size_of::<WCHAR>()) as UINT,
        );
        if (*status).is_null() {
            err = ERROR_OUTOFMEMORY as DWORD;
            break 'done;
        }
        index = 0 as DWORD;
        err = ERROR_SUCCESS as DWORD;
        if WinHttpQueryHeaders(
            (*request).hrequest,
            WINHTTP_QUERY_STATUS_TEXT as DWORD,
            ::core::ptr::null::<WCHAR>(),
            *status as LPVOID,
            &raw mut len,
            &raw mut index,
        ) == 0
        {
            err = GetLastError();
            SysFreeString(*status);
        }
    }
    LeaveCriticalSection(&raw mut (*request).cs);
    return HRESULT_FROM_WIN32!(err);
}
unsafe extern "C" fn request_get_codepage(request: *mut winhttp_request, codepage: *mut UINT) -> DWORD {
    static utf8W: [u16; 6] = [0x0075u16, 0x0074, 0x0066, 0x002D, 0x0038, 0x0000];
    static charsetW: [u16; 8] = [0x0063u16, 0x0068, 0x0061, 0x0072, 0x0073, 0x0065, 0x0074, 0x0000];
    let mut buffer: *mut WCHAR;
    let mut p: *mut WCHAR;
    let mut size: DWORD = 0;

    *codepage = CP_ACP as UINT;
    if WinHttpQueryHeaders(
        (*request).hrequest,
        WINHTTP_QUERY_CONTENT_TYPE as DWORD,
        core::ptr::null(),
        core::ptr::null_mut(),
        &mut size,
        core::ptr::null_mut(),
    ) == 0
        && GetLastError() == ERROR_INSUFFICIENT_BUFFER as DWORD
    {
        buffer = heap_alloc((size as SIZE_T) as _) as *mut WCHAR;
        if buffer.is_null() {
            return ERROR_OUTOFMEMORY as DWORD;
        }
        if WinHttpQueryHeaders(
            (*request).hrequest,
            WINHTTP_QUERY_CONTENT_TYPE as DWORD,
            core::ptr::null(),
            buffer as LPVOID,
            &mut size,
            core::ptr::null_mut(),
        ) == 0
        {
            return GetLastError();
        }
        p = strstrW(buffer, charsetW.as_ptr()) as *mut WCHAR;
        if !p.is_null() {
            p = p.offset(strlenW(charsetW.as_ptr()) as isize);
            while *p == (' ' as WCHAR) {
                p = p.offset(1);
            }
            let fresh = p;
            p = p.offset(1);
            if *fresh == ('=' as WCHAR) {
                while *p == (' ' as WCHAR) {
                    p = p.offset(1);
                }
                if strcmpiW(p, utf8W.as_ptr()) == 0 {
                    *codepage = CP_UTF8 as UINT;
                }
            }
        }
        heap_free(buffer as *mut core::ffi::c_void);
    }
    ERROR_SUCCESS as DWORD
}

unsafe extern "system" fn winhttp_request_get_ResponseText(
    iface: *mut IWinHttpRequest,
    body: *mut BSTR,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut codepage: UINT = 0;
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    let mut len: ::core::ffi::c_int = 0;

    if body.is_null() {
        return E_INVALIDARG as HRESULT;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    'done: {
        if ((*request).state as ::core::ffi::c_uint)
            < (REQUEST_STATE_SENT as ::core::ffi::c_uint)
        {
            err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND as DWORD;
            break 'done;
        }
        err = request_get_codepage(request, core::ptr::addr_of_mut!(codepage));
        if err != 0 {
            break 'done;
        }
        len = MultiByteToWideChar(
            codepage,
            0 as DWORD,
            (*request).buffer as LPCSTR,
            (*request).offset as ::core::ffi::c_int,
            core::ptr::null_mut(),
            0 as ::core::ffi::c_int,
        );
        *body = SysAllocStringLen(core::ptr::null(), len as UINT);
        if (*body).is_null() {
            err = ERROR_OUTOFMEMORY as DWORD;
            break 'done;
        }
        MultiByteToWideChar(
            codepage,
            0 as DWORD,
            (*request).buffer as LPCSTR,
            (*request).offset as ::core::ffi::c_int,
            *body,
            len,
        );
        *(*body).offset(len as isize) = 0 as OLECHAR;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    HRESULT_FROM_WIN32!(err)
}

unsafe extern "system" fn winhttp_request_get_ResponseBody(
    iface: *mut IWinHttpRequest,
    body: *mut VARIANT,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    let mut ptr: *mut core::ffi::c_char = core::ptr::null_mut();

    if body.is_null() {
        return E_INVALIDARG as HRESULT;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    'done: {
        if ((*request).state as u32) < (REQUEST_STATE_SENT as u32) {
            err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND as DWORD;
            break 'done;
        }
        sa = SafeArrayCreateVector(
            VT_UI1 as VARTYPE,
            0 as LONG,
            (*request).offset as ULONG,
        );
        if sa.is_null() {
            err = ERROR_OUTOFMEMORY as DWORD;
            break 'done;
        }
        hr = SafeArrayAccessData(sa, &raw mut ptr as *mut *mut core::ffi::c_void);
        if hr != (S_OK as HRESULT) {
            SafeArrayDestroy(sa);
            LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
            return hr;
        }
        memcpy(
            ptr as *mut core::ffi::c_void,
            (*request).buffer as *const core::ffi::c_void,
            (*request).offset as usize,
        );
        hr = SafeArrayUnaccessData(sa);
        if hr != (S_OK as HRESULT) {
            SafeArrayDestroy(sa);
            LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
            return hr;
        }
        *V_VT_mut(body) = (VT_ARRAY | VT_UI1) as VARTYPE;
        *V_ARRAY_mut(body) = sa;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    return HRESULT_FROM_WIN32!(err);
}
unsafe extern "C" fn impl_from_IStream(iface: *mut IStream) -> *mut stream {
    CONTAINING_RECORD!(iface, stream, IStream_iface)
}

unsafe extern "system" fn stream_QueryInterface(iface: *mut IStream, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let stream: *mut stream = impl_from_IStream(iface);
    let _ = stream;
    TRACE!(b"%p, %s, %p\n\0".as_ptr() as PCHAR, stream as *const c_void, debugstr_guid(riid), obj as *const c_void);

    if IsEqualGUID!(riid, &IID_IStream) != false || IsEqualGUID!(riid, &IID_IUnknown) != false {
        *obj = iface as *mut core::ffi::c_void;
    } else {
        FIXME!(b"interface %s not implemented\n\0".as_ptr() as PCHAR, debugstr_guid(riid));
        return E_NOINTERFACE;
    }
    IStream_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn stream_AddRef(iface: *mut IStream) -> ULONG {
    let stream: *mut stream = impl_from_IStream(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*stream).refs)) as ULONG;
}

unsafe extern "system" fn stream_Release(iface: *mut IStream) -> ULONG {
    let stream: *mut stream = impl_from_IStream(iface);
    let refs: LONG = InterlockedDecrement(&mut (*stream).refs);
    if refs == 0 {
        heap_free((*stream).data as *mut core::ffi::c_void);
        heap_free(stream as *mut core::ffi::c_void);
    }
    refs as ULONG
}

unsafe extern "system" fn stream_Read(iface: *mut IStream, buf: *mut core::ffi::c_void, len: ULONG, read: *mut ULONG) -> HRESULT {
    let stream: *mut stream = impl_from_IStream(iface);
    let mut size: ULONG;
    if (*stream).pos.QuadPart >= (*stream).size.QuadPart {
        *read = 0;
        return S_FALSE;
    }
    size = min((*stream).size.QuadPart.wrapping_sub((*stream).pos.QuadPart), len as ULONGLONG) as ULONG;
    memcpy(
        buf,
        (*stream).data.offset((*stream).pos.QuadPart as isize) as *const core::ffi::c_void,
        size as usize,
    );
    (*stream).pos.QuadPart = (*stream).pos.QuadPart.wrapping_add(size as ULONGLONG);
    *read = size;
    return S_OK;
}
unsafe extern "system" fn stream_Write(
    iface: *mut IStream,
    buf: *const core::ffi::c_void,
    len: ULONG,
    written: *mut ULONG,
) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}

unsafe extern "system" fn stream_Seek(iface: *mut IStream, move_: LARGE_INTEGER, origin: DWORD, newpos: *mut ULARGE_INTEGER) -> HRESULT {
    let stream: *mut stream = impl_from_IStream(iface);

    if origin == STREAM_SEEK_SET {
        (*stream).pos.QuadPart = move_.QuadPart as u64;
    } else if origin == STREAM_SEEK_CUR {
        (*stream).pos.QuadPart = (*stream).pos.QuadPart.wrapping_add(move_.QuadPart as u64);
    } else if origin == STREAM_SEEK_END {
        (*stream).pos.QuadPart = (*stream).size.QuadPart.wrapping_sub(move_.QuadPart as u64);
    }

    if !newpos.is_null() {
        (*newpos).QuadPart = (*stream).pos.QuadPart;
    }
    return S_OK;
}
unsafe extern "system" fn stream_SetSize(
    iface: *mut IStream,
    newsize: ULARGE_INTEGER,
) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}
unsafe extern "system" fn stream_CopyTo(
    iface: *mut IStream,
    stream: *mut IStream,
    len: ULARGE_INTEGER,
    read: *mut ULARGE_INTEGER,
    written: *mut ULARGE_INTEGER,
) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}
unsafe extern "system" fn stream_Commit(iface: *mut IStream, flags: DWORD) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}
unsafe extern "system" fn stream_Revert(iface: *mut IStream) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}
unsafe extern "system" fn stream_LockRegion(
    iface: *mut IStream,
    offset: ULARGE_INTEGER,
    len: ULARGE_INTEGER,
    locktype: DWORD,
) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}
unsafe extern "system" fn stream_UnlockRegion(
    iface: *mut IStream,
    offset: ULARGE_INTEGER,
    len: ULARGE_INTEGER,
    locktype: DWORD,
) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}
unsafe extern "system" fn stream_Stat(
    iface: *mut IStream,
    stg: *mut STATSTG,
    flag: DWORD,
) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}
unsafe extern "system" fn stream_Clone(
    iface: *mut IStream,
    stream: *mut *mut IStream,
) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}

unsafe extern "system" fn winhttp_request_get_ResponseStream(
    iface: *mut IWinHttpRequest,
    body: *mut VARIANT,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut err: DWORD = ERROR_SUCCESS as DWORD;
    let mut stream: *mut stream = core::ptr::null_mut();

    if body.is_null() {
        return E_INVALIDARG as HRESULT;
    }

    EnterCriticalSection(&raw mut (*request).cs);
    'done: {
        if ((*request).state as core::ffi::c_uint) < REQUEST_STATE_SENT as core::ffi::c_uint {
            err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND as DWORD;
            break 'done;
        }
        stream = heap_alloc((core::mem::size_of::<stream>() as SIZE_T) as _) as *mut stream;
        if stream.is_null() {
            err = ERROR_OUTOFMEMORY as DWORD;
            break 'done;
        }
        (*stream).IStream_iface.lpVtbl = &raw const stream_vtbl;
        (*stream).refs = 1 as LONG;
        (*stream).data = heap_alloc(((*request).offset as SIZE_T) as _) as *mut core::ffi::c_char;
        if (*stream).data.is_null() {
            heap_free(stream as *mut core::ffi::c_void);
            err = ERROR_OUTOFMEMORY as DWORD;
            break 'done;
        }
        memcpy(
            (*stream).data as *mut core::ffi::c_void,
            (*request).buffer as *const core::ffi::c_void,
            (*request).offset as size_t,
        );
        (*stream).pos.QuadPart = 0 as ULONGLONG;
        (*stream).size.QuadPart = (*request).offset as ULONGLONG;
        *V_VT_mut(body) = VT_UNKNOWN as VARTYPE;
        *V_UNKNOWN_mut(body) = &raw mut (*stream).IStream_iface as *mut IUnknown;
    }
    LeaveCriticalSection(&raw mut (*request).cs);
    return HRESULT_FROM_WIN32!(err);
}

unsafe extern "system" fn winhttp_request_get_Option(
    iface: *mut IWinHttpRequest,
    option: WinHttpRequestOption,
    value: *mut VARIANT,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut hr: HRESULT = S_OK;
    TRACE!(b"%p, %u, %p\n\0".as_ptr() as PCHAR, request as *const c_void, option as c_int, value as *const c_void);

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    match option as ::core::ffi::c_uint {
        2 => {
            *V_VT_mut(value) = VT_I4 as VARTYPE;
            *V_I4_mut(value) = (*request).url_codepage as LONG;
        }
        _ => {
            FIXME!("unimplemented option %u\n", option as ::core::ffi::c_uint);
            hr = E_NOTIMPL;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    return hr;
}

unsafe extern "system" fn winhttp_request_put_Option(
    iface: *mut IWinHttpRequest,
    option: WinHttpRequestOption,
    mut value: VARIANT,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    match option {
        WinHttpRequestOption_EnableRedirects => {
            if V_BOOL(&mut value) != 0 {
                (*request).disable_feature &= !(WINHTTP_DISABLE_REDIRECTS);
            } else {
                (*request).disable_feature |= WINHTTP_DISABLE_REDIRECTS;
            }
        }
        WinHttpRequestOption_URLCodePage => {
            static utf8W: [u16; 6] = [0x0075u16, 0x0074, 0x0066, 0x002D, 0x0038, 0x0000];
            let mut cp: VARIANT = core::mem::zeroed();

            VariantInit(&mut cp);
            hr = VariantChangeType(
                &mut cp,
                &mut value,
                0,
                (VT_UI4 as u16),
            );
            if hr >= 0 {
                (*request).url_codepage = V_UI4(&mut cp) as UINT;
            } else if V_VT(&mut value) == VT_BSTR
                && strcmpiW(V_BSTR(&mut value), utf8W.as_ptr()) == 0
            {
                (*request).url_codepage = CP_UTF8;
                hr = S_OK;
            } else {
                FIXME!(
                    b"URL codepage %s is not recognized\n\0".as_ptr() as PCHAR,
                    debugstr_variant(&mut value),
                );
            }
        }
        _ => {
            FIXME!(
                b"unimplemented option %u\n\0".as_ptr() as PCHAR,
                option as UINT,
            );
            hr = E_NOTIMPL;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    return hr;
}

unsafe extern "system" fn winhttp_request_WaitForResponse(
    iface: *mut IWinHttpRequest,
    mut timeout: VARIANT,
    succeeded: *mut VARIANT_BOOL,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut err: DWORD;
    let msecs: DWORD = if V_I4(&raw mut timeout) == -1 {
        INFINITE as DWORD
    } else {
        (V_I4(&raw mut timeout) * 1000) as DWORD
    };

    EnterCriticalSection(&raw mut (*request).cs);
    if (*request).state as u32 >= (REQUEST_STATE_RESPONSE_RECEIVED as u32) {
        LeaveCriticalSection(&raw mut (*request).cs);
        return S_OK;
    }
    err = request_wait(request, msecs);
    match err {
        ERROR_TIMEOUT => {
            if !succeeded.is_null() {
                *succeeded = VARIANT_FALSE;
            }
            err = ERROR_SUCCESS;
        }
        _ => {
            if !succeeded.is_null() {
                *succeeded = VARIANT_TRUE;
            }
        }
    }
    LeaveCriticalSection(&raw mut (*request).cs);
    return HRESULT_FROM_WIN32!(err);
}

unsafe extern "system" fn winhttp_request_Abort(iface: *mut IWinHttpRequest) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    cancel_request(request);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    return S_OK;
}

unsafe extern "system" fn winhttp_request_SetTimeouts(
    iface: *mut IWinHttpRequest,
    resolve_timeout: LONG,
    connect_timeout: LONG,
    send_timeout: LONG,
    receive_timeout: LONG,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    (*request).resolve_timeout = resolve_timeout;
    (*request).connect_timeout = connect_timeout;
    (*request).send_timeout = send_timeout;
    (*request).receive_timeout = receive_timeout;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*request).cs));
    return S_OK;
}
unsafe extern "system" fn winhttp_request_SetClientCertificate(
    iface: *mut IWinHttpRequest,
    certificate: BSTR,
) -> HRESULT {
    FIXME!(b"\n\0".as_ptr() as PCHAR);
    E_NOTIMPL
}

unsafe extern "system" fn winhttp_request_SetAutoLogonPolicy(
    iface: *mut IWinHttpRequest,
    policy: WinHttpRequestAutoLogonPolicy,
) -> HRESULT {
    let request: *mut winhttp_request = impl_from_IWinHttpRequest(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(&raw mut (*request).cs);
    match policy as ::core::ffi::c_uint {
        0 => {
            (*request).logon_policy = WINHTTP_AUTOLOGON_SECURITY_LEVEL_LOW as DWORD;
        }
        1 => {
            (*request).logon_policy = WINHTTP_AUTOLOGON_SECURITY_LEVEL_MEDIUM as DWORD;
        }
        2 => {
            (*request).logon_policy = WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH as DWORD;
        }
        _ => {
            hr = E_INVALIDARG;
        }
    }
    LeaveCriticalSection(&raw mut (*request).cs);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn WinHttpRequest_create(obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut request: *mut winhttp_request;
    request = heap_alloc_zero((core::mem::size_of::<winhttp_request>() as SIZE_T) as _) as *mut winhttp_request;
    if request.is_null() {
        return E_OUTOFMEMORY;
    }
    (*request).IWinHttpRequest_iface.lpVtbl = &raw const winhttp_request_vtbl as *const IWinHttpRequestVtbl;
    (*request).refs = 1 as LONG;
    InitializeCriticalSection(&raw mut (*request).cs);
    (*(*request).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = (b"dll/win32/winhttp/request.c: winhttp_request.cs\0".as_ptr() as *const core::ffi::c_char) as DWORD_PTR;
    initialize_request(request);

    *obj = &raw mut (*request).IWinHttpRequest_iface as *mut core::ffi::c_void;
    return S_OK;
}

// COM vtable tables — generated from request.c by vtbl_gen.py
/// request.c:4514 `static const IStreamVtbl stream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static stream_vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(stream_QueryInterface),
    AddRef: Some(stream_AddRef),
    Release: Some(stream_Release),
    Read: Some(stream_Read),
    Write: Some(stream_Write),
    Seek: Some(stream_Seek),
    SetSize: Some(stream_SetSize),
    CopyTo: Some(stream_CopyTo),
    Commit: Some(stream_Commit),
    Revert: Some(stream_Revert),
    LockRegion: Some(stream_LockRegion),
    UnlockRegion: Some(stream_UnlockRegion),
    Stat: Some(stream_Stat),
    Clone: Some(stream_Clone),
};

/// request.c:4752 `static const IWinHttpRequestVtbl winhttp_request_vtbl`  (slot order: rust:types_amd64.rs)
pub static winhttp_request_vtbl: IWinHttpRequestVtbl = IWinHttpRequestVtbl {
    QueryInterface: Some(winhttp_request_QueryInterface),
    AddRef: Some(winhttp_request_AddRef),
    Release: Some(winhttp_request_Release),
    GetTypeInfoCount: Some(winhttp_request_GetTypeInfoCount),
    GetTypeInfo: Some(winhttp_request_GetTypeInfo),
    GetIDsOfNames: Some(winhttp_request_GetIDsOfNames),
    Invoke: Some(winhttp_request_Invoke),
    SetProxy: Some(winhttp_request_SetProxy),
    SetCredentials: Some(winhttp_request_SetCredentials),
    Open: Some(winhttp_request_Open),
    SetRequestHeader: Some(winhttp_request_SetRequestHeader),
    GetResponseHeader: Some(winhttp_request_GetResponseHeader),
    GetAllResponseHeaders: Some(winhttp_request_GetAllResponseHeaders),
    Send: Some(winhttp_request_Send),
    get_Status: Some(winhttp_request_get_Status),
    get_StatusText: Some(winhttp_request_get_StatusText),
    get_ResponseText: Some(winhttp_request_get_ResponseText),
    get_ResponseBody: Some(winhttp_request_get_ResponseBody),
    get_ResponseStream: Some(winhttp_request_get_ResponseStream),
    get_Option: Some(winhttp_request_get_Option),
    put_Option: Some(winhttp_request_put_Option),
    WaitForResponse: Some(winhttp_request_WaitForResponse),
    Abort: Some(winhttp_request_Abort),
    SetTimeouts: Some(winhttp_request_SetTimeouts),
    SetClientCertificate: Some(winhttp_request_SetClientCertificate),
    SetAutoLogonPolicy: Some(winhttp_request_SetAutoLogonPolicy),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2004 Mike McCormack for CodeWeavers
//  * Copyright 2006 Rob Shearman for CodeWeavers
//  * Copyright 2008, 2011 Hans Leidekker for CodeWeavers
//  * Copyright 2009 Juan Lang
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
// #define COBJMACROS
// #include "config.h"
// #include "ws2tcpip.h"
// #include <stdarg.h>
// #include <assert.h>
//
// #include "windef.h"
// #include "winbase.h"
// #include "ole2.h"
// #include "initguid.h"
// #include "httprequest.h"
// #include "httprequestid.h"
// #include "schannel.h"
// #include "winhttp.h"
//
// #include "wine/debug.h"
// #include "winhttp_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(winhttp);
//
// #include "inet_ntop.c"
//
// #define DEFAULT_KEEP_ALIVE_TIMEOUT 30000
//
// static const WCHAR attr_accept[] = {'A','c','c','e','p','t',0};
// static const WCHAR attr_accept_charset[] = {'A','c','c','e','p','t','-','C','h','a','r','s','e','t', 0};
// static const WCHAR attr_accept_encoding[] = {'A','c','c','e','p','t','-','E','n','c','o','d','i','n','g',0};
// static const WCHAR attr_accept_language[] = {'A','c','c','e','p','t','-','L','a','n','g','u','a','g','e',0};
// static const WCHAR attr_accept_ranges[] = {'A','c','c','e','p','t','-','R','a','n','g','e','s',0};
// static const WCHAR attr_age[] = {'A','g','e',0};
// static const WCHAR attr_allow[] = {'A','l','l','o','w',0};
// static const WCHAR attr_authorization[] = {'A','u','t','h','o','r','i','z','a','t','i','o','n',0};
// static const WCHAR attr_cache_control[] = {'C','a','c','h','e','-','C','o','n','t','r','o','l',0};
// static const WCHAR attr_connection[] = {'C','o','n','n','e','c','t','i','o','n',0};
// static const WCHAR attr_content_base[] = {'C','o','n','t','e','n','t','-','B','a','s','e',0};
// static const WCHAR attr_content_encoding[] = {'C','o','n','t','e','n','t','-','E','n','c','o','d','i','n','g',0};
// static const WCHAR attr_content_id[] = {'C','o','n','t','e','n','t','-','I','D',0};
// static const WCHAR attr_content_language[] = {'C','o','n','t','e','n','t','-','L','a','n','g','u','a','g','e',0};
// static const WCHAR attr_content_length[] = {'C','o','n','t','e','n','t','-','L','e','n','g','t','h',0};
// static const WCHAR attr_content_location[] = {'C','o','n','t','e','n','t','-','L','o','c','a','t','i','o','n',0};
// static const WCHAR attr_content_md5[] = {'C','o','n','t','e','n','t','-','M','D','5',0};
// static const WCHAR attr_content_range[] = {'C','o','n','t','e','n','t','-','R','a','n','g','e',0};
// static const WCHAR attr_content_transfer_encoding[] = {'C','o','n','t','e','n','t','-','T','r','a','n','s','f','e','r','-','E','n','c','o','d','i','n','g',0};
// static const WCHAR attr_content_type[] = {'C','o','n','t','e','n','t','-','T','y','p','e',0};
// static const WCHAR attr_cookie[] = {'C','o','o','k','i','e',0};
// static const WCHAR attr_date[] = {'D','a','t','e',0};
// static const WCHAR attr_from[] = {'F','r','o','m',0};
// static const WCHAR attr_etag[] = {'E','T','a','g',0};
// static const WCHAR attr_expect[] = {'E','x','p','e','c','t',0};
// static const WCHAR attr_expires[] = {'E','x','p','i','r','e','s',0};
// static const WCHAR attr_host[] = {'H','o','s','t',0};
// static const WCHAR attr_if_match[] = {'I','f','-','M','a','t','c','h',0};
// static const WCHAR attr_if_modified_since[] = {'I','f','-','M','o','d','i','f','i','e','d','-','S','i','n','c','e',0};
// static const WCHAR attr_if_none_match[] = {'I','f','-','N','o','n','e','-','M','a','t','c','h',0};
// static const WCHAR attr_if_range[] = {'I','f','-','R','a','n','g','e',0};
// static const WCHAR attr_if_unmodified_since[] = {'I','f','-','U','n','m','o','d','i','f','i','e','d','-','S','i','n','c','e',0};
// static const WCHAR attr_last_modified[] = {'L','a','s','t','-','M','o','d','i','f','i','e','d',0};
// static const WCHAR attr_location[] = {'L','o','c','a','t','i','o','n',0};
// static const WCHAR attr_max_forwards[] = {'M','a','x','-','F','o','r','w','a','r','d','s',0};
// static const WCHAR attr_mime_version[] = {'M','i','m','e','-','V','e','r','s','i','o','n',0};
// static const WCHAR attr_pragma[] = {'P','r','a','g','m','a',0};
// static const WCHAR attr_proxy_authenticate[] = {'P','r','o','x','y','-','A','u','t','h','e','n','t','i','c','a','t','e',0};
// static const WCHAR attr_proxy_authorization[] = {'P','r','o','x','y','-','A','u','t','h','o','r','i','z','a','t','i','o','n',0};
// static const WCHAR attr_proxy_connection[] = {'P','r','o','x','y','-','C','o','n','n','e','c','t','i','o','n',0};
// static const WCHAR attr_public[] = {'P','u','b','l','i','c',0};
// static const WCHAR attr_range[] = {'R','a','n','g','e',0};
// static const WCHAR attr_referer[] = {'R','e','f','e','r','e','r',0};
// static const WCHAR attr_retry_after[] = {'R','e','t','r','y','-','A','f','t','e','r',0};
// static const WCHAR attr_server[] = {'S','e','r','v','e','r',0};
// static const WCHAR attr_set_cookie[] = {'S','e','t','-','C','o','o','k','i','e',0};
// static const WCHAR attr_status[] = {'S','t','a','t','u','s',0};
// static const WCHAR attr_transfer_encoding[] = {'T','r','a','n','s','f','e','r','-','E','n','c','o','d','i','n','g',0};
// static const WCHAR attr_unless_modified_since[] = {'U','n','l','e','s','s','-','M','o','d','i','f','i','e','d','-','S','i','n','c','e',0};
// static const WCHAR attr_upgrade[] = {'U','p','g','r','a','d','e',0};
// static const WCHAR attr_uri[] = {'U','R','I',0};
// static const WCHAR attr_user_agent[] = {'U','s','e','r','-','A','g','e','n','t',0};
// static const WCHAR attr_vary[] = {'V','a','r','y',0};
// static const WCHAR attr_via[] = {'V','i','a',0};
// static const WCHAR attr_warning[] = {'W','a','r','n','i','n','g',0};
// static const WCHAR attr_www_authenticate[] = {'W','W','W','-','A','u','t','h','e','n','t','i','c','a','t','e',0};
//
// static const WCHAR *attribute_table[] =
// {
//     attr_mime_version,              /* WINHTTP_QUERY_MIME_VERSION               = 0  */
//     attr_content_type,              /* WINHTTP_QUERY_CONTENT_TYPE               = 1  */
//     attr_content_transfer_encoding, /* WINHTTP_QUERY_CONTENT_TRANSFER_ENCODING  = 2  */
//     attr_content_id,                /* WINHTTP_QUERY_CONTENT_ID                 = 3  */
//     NULL,                           /* WINHTTP_QUERY_CONTENT_DESCRIPTION        = 4  */
//     attr_content_length,            /* WINHTTP_QUERY_CONTENT_LENGTH             = 5  */
//     attr_content_language,          /* WINHTTP_QUERY_CONTENT_LANGUAGE           = 6  */
//     attr_allow,                     /* WINHTTP_QUERY_ALLOW                      = 7  */
//     attr_public,                    /* WINHTTP_QUERY_PUBLIC                     = 8  */
//     attr_date,                      /* WINHTTP_QUERY_DATE                       = 9  */
//     attr_expires,                   /* WINHTTP_QUERY_EXPIRES                    = 10 */
//     attr_last_modified,             /* WINHTTP_QUERY_LAST_MODIFIEDcw            = 11 */
//     NULL,                           /* WINHTTP_QUERY_MESSAGE_ID                 = 12 */
//     attr_uri,                       /* WINHTTP_QUERY_URI                        = 13 */
//     attr_from,                      /* WINHTTP_QUERY_DERIVED_FROM               = 14 */
//     NULL,                           /* WINHTTP_QUERY_COST                       = 15 */
//     NULL,                           /* WINHTTP_QUERY_LINK                       = 16 */
//     attr_pragma,                    /* WINHTTP_QUERY_PRAGMA                     = 17 */
//     NULL,                           /* WINHTTP_QUERY_VERSION                    = 18 */
//     attr_status,                    /* WINHTTP_QUERY_STATUS_CODE                = 19 */
//     NULL,                           /* WINHTTP_QUERY_STATUS_TEXT                = 20 */
//     NULL,                           /* WINHTTP_QUERY_RAW_HEADERS                = 21 */
//     NULL,                           /* WINHTTP_QUERY_RAW_HEADERS_CRLF           = 22 */
//     attr_connection,                /* WINHTTP_QUERY_CONNECTION                 = 23 */
//     attr_accept,                    /* WINHTTP_QUERY_ACCEPT                     = 24 */
//     attr_accept_charset,            /* WINHTTP_QUERY_ACCEPT_CHARSET             = 25 */
//     attr_accept_encoding,           /* WINHTTP_QUERY_ACCEPT_ENCODING            = 26 */
//     attr_accept_language,           /* WINHTTP_QUERY_ACCEPT_LANGUAGE            = 27 */
//     attr_authorization,             /* WINHTTP_QUERY_AUTHORIZATION              = 28 */
//     attr_content_encoding,          /* WINHTTP_QUERY_CONTENT_ENCODING           = 29 */
//     NULL,                           /* WINHTTP_QUERY_FORWARDED                  = 30 */
//     NULL,                           /* WINHTTP_QUERY_FROM                       = 31 */
//     attr_if_modified_since,         /* WINHTTP_QUERY_IF_MODIFIED_SINCE          = 32 */
//     attr_location,                  /* WINHTTP_QUERY_LOCATION                   = 33 */
//     NULL,                           /* WINHTTP_QUERY_ORIG_URI                   = 34 */
//     attr_referer,                   /* WINHTTP_QUERY_REFERER                    = 35 */
//     attr_retry_after,               /* WINHTTP_QUERY_RETRY_AFTER                = 36 */
//     attr_server,                    /* WINHTTP_QUERY_SERVER                     = 37 */
//     NULL,                           /* WINHTTP_TITLE                            = 38 */
//     attr_user_agent,                /* WINHTTP_QUERY_USER_AGENT                 = 39 */
//     attr_www_authenticate,          /* WINHTTP_QUERY_WWW_AUTHENTICATE           = 40 */
//     attr_proxy_authenticate,        /* WINHTTP_QUERY_PROXY_AUTHENTICATE         = 41 */
//     attr_accept_ranges,             /* WINHTTP_QUERY_ACCEPT_RANGES              = 42 */
//     attr_set_cookie,                /* WINHTTP_QUERY_SET_COOKIE                 = 43 */
//     attr_cookie,                    /* WINHTTP_QUERY_COOKIE                     = 44 */
//     NULL,                           /* WINHTTP_QUERY_REQUEST_METHOD             = 45 */
//     NULL,                           /* WINHTTP_QUERY_REFRESH                    = 46 */
//     NULL,                           /* WINHTTP_QUERY_CONTENT_DISPOSITION        = 47 */
//     attr_age,                       /* WINHTTP_QUERY_AGE                        = 48 */
//     attr_cache_control,             /* WINHTTP_QUERY_CACHE_CONTROL              = 49 */
//     attr_content_base,              /* WINHTTP_QUERY_CONTENT_BASE               = 50 */
//     attr_content_location,          /* WINHTTP_QUERY_CONTENT_LOCATION           = 51 */
//     attr_content_md5,               /* WINHTTP_QUERY_CONTENT_MD5                = 52 */
//     attr_content_range,             /* WINHTTP_QUERY_CONTENT_RANGE              = 53 */
//     attr_etag,                      /* WINHTTP_QUERY_ETAG                       = 54 */
//     attr_host,                      /* WINHTTP_QUERY_HOST                       = 55 */
//     attr_if_match,                  /* WINHTTP_QUERY_IF_MATCH                   = 56 */
//     attr_if_none_match,             /* WINHTTP_QUERY_IF_NONE_MATCH              = 57 */
//     attr_if_range,                  /* WINHTTP_QUERY_IF_RANGE                   = 58 */
//     attr_if_unmodified_since,       /* WINHTTP_QUERY_IF_UNMODIFIED_SINCE        = 59 */
//     attr_max_forwards,              /* WINHTTP_QUERY_MAX_FORWARDS               = 60 */
//     attr_proxy_authorization,       /* WINHTTP_QUERY_PROXY_AUTHORIZATION        = 61 */
//     attr_range,                     /* WINHTTP_QUERY_RANGE                      = 62 */
//     attr_transfer_encoding,         /* WINHTTP_QUERY_TRANSFER_ENCODING          = 63 */
//     attr_upgrade,                   /* WINHTTP_QUERY_UPGRADE                    = 64 */
//     attr_vary,                      /* WINHTTP_QUERY_VARY                       = 65 */
//     attr_via,                       /* WINHTTP_QUERY_VIA                        = 66 */
//     attr_warning,                   /* WINHTTP_QUERY_WARNING                    = 67 */
//     attr_expect,                    /* WINHTTP_QUERY_EXPECT                     = 68 */
//     attr_proxy_connection,          /* WINHTTP_QUERY_PROXY_CONNECTION           = 69 */
//     attr_unless_modified_since,     /* WINHTTP_QUERY_UNLESS_MODIFIED_SINCE      = 70 */
//     NULL,                           /* WINHTTP_QUERY_PROXY_SUPPORT              = 75 */
//     NULL,                           /* WINHTTP_QUERY_AUTHENTICATION_INFO        = 76 */
//     NULL,                           /* WINHTTP_QUERY_PASSPORT_URLS              = 77 */
//     NULL                            /* WINHTTP_QUERY_PASSPORT_CONFIG            = 78 */
// };
//
// static struct task_header *dequeue_task( struct request *request )
// {
//     struct task_header *task;
//
//     EnterCriticalSection( &request->task_cs );
//     TRACE("%u tasks queued\n", list_count( &request->task_queue ));
//     task = LIST_ENTRY!( list_head( &request->task_queue ), struct task_header, entry );
//     if (task) list_remove( &task->entry );
//     LeaveCriticalSection( &request->task_cs );
//
//     TRACE("returning task %p\n", task);
//     return task;
// }
//
// static DWORD __stdcall task_proc( LPVOID param )
// {
//     struct request *request = param;
//     HANDLE handles[2];
//
//     handles[0] = request->task_wait;
//     handles[1] = request->task_cancel;
//     for (;;)
//     {
//         DWORD err = WaitForMultipleObjects( 2, handles, FALSE, INFINITE );
//         switch (err)
//         {
//         case WAIT_OBJECT_0:
//         {
//             struct task_header *task;
//             while ((task = dequeue_task( request )))
//             {
//                 task->proc( task );
//                 release_object( &task->request->hdr );
//                 heap_free( task );
//             }
//             break;
//         }
//         case WAIT_OBJECT_0 + 1:
//             TRACE("exiting\n");
//             CloseHandle( request->task_cancel );
//             CloseHandle( request->task_wait );
//             request->task_cs.DebugInfo->Spare[0] = 0;
//             DeleteCriticalSection( &request->task_cs );
//             request->hdr.vtbl->destroy( &request->hdr );
//             return 0;
//
//         default:
//             ERR("wait failed %u (%u)\n", err, GetLastError());
//             break;
//         }
//     }
//     return 0;
// }
//
// static BOOL queue_task( struct task_header *task )
// {
//     struct request *request = task->request;
//
//     if (!request->task_thread)
//     {
//         if (!(request->task_wait = CreateEventW( NULL, FALSE, FALSE, NULL ))) return FALSE;
//         if (!(request->task_cancel = CreateEventW( NULL, FALSE, FALSE, NULL )))
//         {
//             CloseHandle( request->task_wait );
//             request->task_wait = NULL;
//             return FALSE;
//         }
//         if (!(request->task_thread = CreateThread( NULL, 0, task_proc, request, 0, NULL )))
//         {
//             CloseHandle( request->task_wait );
//             request->task_wait = NULL;
//             CloseHandle( request->task_cancel );
//             request->task_cancel = NULL;
//             return FALSE;
//         }
//         InitializeCriticalSection( &request->task_cs );
//         request->task_cs.DebugInfo->Spare[0] = (DWORD_PTR)(__FILE__ ": request.task_cs");
//     }
//
//     EnterCriticalSection( &request->task_cs );
//     TRACE("queueing task %p\n", task );
//     list_add_tail( &request->task_queue, &task->entry );
//     LeaveCriticalSection( &request->task_cs );
//
//     SetEvent( request->task_wait );
//     return TRUE;
// }
//
// static void free_header( struct header *header )
// {
//     heap_free( header->field );
//     heap_free( header->value );
//     heap_free( header );
// }
//
// static BOOL valid_token_char( WCHAR c )
// {
//     if (c < 32 || c == 127) return FALSE;
//     switch (c)
//     {
//     case '(': case ')':
//     case '<': case '>':
//     case '@': case ',':
//     case ';': case ':':
//     case '\\': case '\"':
//     case '/': case '[':
//     case ']': case '?':
//     case '=': case '{':
//     case '}': case ' ':
//     case '\t':
//         return FALSE;
//     default:
//         return TRUE;
//     }
// }
//
// static struct header *parse_header( const WCHAR *string )
// {
//     const WCHAR *p, *q;
//     struct header *header;
//     int len;
//
//     p = string;
//     if (!(q = strchrW( p, ':' )))
//     {
//         WARN("no ':' in line %s\n", debugstr_w(string));
//         return NULL;
//     }
//     if (q == string)
//     {
//         WARN("empty field name in line %s\n", debugstr_w(string));
//         return NULL;
//     }
//     while (*p != ':')
//     {
//         if (!valid_token_char( *p ))
//         {
//             WARN("invalid character in field name %s\n", debugstr_w(string));
//             return NULL;
//         }
//         p++;
//     }
//     len = q - string;
//     if (!(header = heap_alloc_zero( sizeof(struct header) ))) return NULL;
//     if (!(header->field = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//     {
//         heap_free( header );
//         return NULL;
//     }
//     memcpy( header->field, string, len * sizeof(WCHAR) );
//     header->field[len] = 0;
//
//     q++; /* skip past colon */
//     while (*q == ' ') q++;
//     len = strlenW( q );
//
//     if (!(header->value = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//     {
//         free_header( header );
//         return NULL;
//     }
//     memcpy( header->value, q, len * sizeof(WCHAR) );
//     header->value[len] = 0;
//
//     return header;
// }
//
// static int get_header_index( struct request *request, const WCHAR *field, int requested_index, BOOL request_only )
// {
//     int index;
//
//     TRACE("%s\n", debugstr_w(field));
//
//     for (index = 0; index < request->num_headers; index++)
//     {
//         if (strcmpiW( request->headers[index].field, field )) continue;
//         if (request_only && !request->headers[index].is_request) continue;
//         if (!request_only && request->headers[index].is_request) continue;
//
//         if (!requested_index) break;
//         requested_index--;
//     }
//     if (index >= request->num_headers) index = -1;
//     TRACE("returning %d\n", index);
//     return index;
// }
//
// static BOOL insert_header( struct request *request, struct header *header )
// {
//     DWORD count = request->num_headers + 1;
//     struct header *hdrs;
//
//     if (request->headers)
//         hdrs = heap_realloc_zero( request->headers, sizeof(struct header) * count );
//     else
//         hdrs = heap_alloc_zero( sizeof(struct header) );
//     if (!hdrs) return FALSE;
//
//     request->headers = hdrs;
//     request->headers[count - 1].field = strdupW( header->field );
//     request->headers[count - 1].value = strdupW( header->value );
//     request->headers[count - 1].is_request = header->is_request;
//     request->num_headers = count;
//     return TRUE;
// }
//
// static BOOL delete_header( struct request *request, DWORD index )
// {
//     if (!request->num_headers) return FALSE;
//     if (index >= request->num_headers) return FALSE;
//     request->num_headers--;
//
//     heap_free( request->headers[index].field );
//     heap_free( request->headers[index].value );
//
//     memmove( &request->headers[index], &request->headers[index + 1],
//              (request->num_headers - index) * sizeof(struct header) );
//     memset( &request->headers[request->num_headers], 0, sizeof(struct header) );
//     return TRUE;
// }
//
// BOOL process_header( struct request *request, const WCHAR *field, const WCHAR *value, DWORD flags, BOOL request_only )
// {
//     int index;
//     struct header hdr;
//
//     TRACE("%s: %s 0x%08x\n", debugstr_w(field), debugstr_w(value), flags);
//
//     if ((index = get_header_index( request, field, 0, request_only )) >= 0)
//     {
//         if (flags & WINHTTP_ADDREQ_FLAG_ADD_IF_NEW) return FALSE;
//     }
//
//     if (flags & WINHTTP_ADDREQ_FLAG_REPLACE)
//     {
//         if (index >= 0)
//         {
//             delete_header( request, index );
//             if (!value || !value[0]) return TRUE;
//         }
//         else if (!(flags & WINHTTP_ADDREQ_FLAG_ADD))
//         {
//             SetLastError( ERROR_WINHTTP_HEADER_NOT_FOUND );
//             return FALSE;
//         }
//
//         hdr.field = (LPWSTR)field;
//         hdr.value = (LPWSTR)value;
//         hdr.is_request = request_only;
//         return insert_header( request, &hdr );
//     }
//     else if (value)
//     {
//
//         if ((flags & (WINHTTP_ADDREQ_FLAG_COALESCE_WITH_COMMA | WINHTTP_ADDREQ_FLAG_COALESCE_WITH_SEMICOLON)) &&
//             index >= 0)
//         {
//             WCHAR *tmp;
//             int len, len_orig, len_value;
//             struct header *header = &request->headers[index];
//
//             len_orig = strlenW( header->value );
//             len_value = strlenW( value );
//
//             len = len_orig + len_value + 2;
//             if (!(tmp = heap_realloc( header->value, (len + 1) * sizeof(WCHAR) ))) return FALSE;
//             header->value = tmp;
//             header->value[len_orig++] = (flags & WINHTTP_ADDREQ_FLAG_COALESCE_WITH_COMMA) ? ',' : ';';
//             header->value[len_orig++] = ' ';
//
//             memcpy( &header->value[len_orig], value, len_value * sizeof(WCHAR) );
//             header->value[len] = 0;
//             return TRUE;
//         }
//         else
//         {
//             hdr.field = (LPWSTR)field;
//             hdr.value = (LPWSTR)value;
//             hdr.is_request = request_only;
//             return insert_header( request, &hdr );
//         }
//     }
//
//     return TRUE;
// }
//
// BOOL add_request_headers( struct request *request, const WCHAR *headers, DWORD len, DWORD flags )
// {
//     BOOL ret = FALSE;
//     WCHAR *buffer, *p, *q;
//     struct header *header;
//
//     if (len == ~0u) len = strlenW( headers );
//     if (!len) return TRUE;
//     if (!(buffer = heap_alloc( (len + 1) * sizeof(WCHAR) ))) return FALSE;
//     memcpy( buffer, headers, len * sizeof(WCHAR) );
//     buffer[len] = 0;
//
//     p = buffer;
//     do
//     {
//         q = p;
//         while (*q)
//         {
//             if (q[0] == '\n' && q[1] == '\r')
//             {
//                 q[0] = '\r';
//                 q[1] = '\n';
//             }
//             if (q[0] == '\r' && q[1] == '\n') break;
//             q++;
//         }
//         if (!*p) break;
//         if (*q == '\r')
//         {
//             *q = 0;
//             q += 2; /* jump over \r\n */
//         }
//         if ((header = parse_header( p )))
//         {
//             ret = process_header( request, header->field, header->value, flags, TRUE );
//             free_header( header );
//         }
//         p = q;
//     } while (ret);
//
//     heap_free( buffer );
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpAddRequestHeaders (winhttp.@)
//  */
// BOOL WINAPI WinHttpAddRequestHeaders( HINTERNET hrequest, LPCWSTR headers, DWORD len, DWORD flags )
// {
//     BOOL ret;
//     struct request *request;
//
//     TRACE("%p, %s, %u, 0x%08x\n", hrequest, debugstr_wn(headers, len), len, flags);
//
//     if (!headers || !len)
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE;
//     }
//     if (!(request = (struct request *)grab_object( hrequest )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE;
//     }
//     if (request->hdr.type != WINHTTP_HANDLE_TYPE_REQUEST)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE;
//     }
//
//     ret = add_request_headers( request, headers, len, flags );
//
//     release_object( &request->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static WCHAR *build_absolute_request_path( struct request *request, const WCHAR **path )
// {
//     static const WCHAR http[] = {'h','t','t','p',0};
//     static const WCHAR https[] = {'h','t','t','p','s',0};
//     static const WCHAR fmt[] = {'%','s',':','/','/','%','s',0};
//     const WCHAR *scheme;
//     WCHAR *ret;
//     int len;
//
//     scheme = (request->netconn ? request->netconn->secure : (request->hdr.flags & WINHTTP_FLAG_SECURE)) ? https : http;
//
//     len = strlenW( scheme ) + strlenW( request->connect->hostname ) + 4; /* '://' + nul */
//     if (request->connect->hostport) len += 6; /* ':' between host and port, up to 5 for port */
//
//     len += strlenW( request->path );
//     if ((ret = heap_alloc( len * sizeof(WCHAR) )))
//     {
//         len = sprintfW( ret, fmt, scheme, request->connect->hostname );
//         if (request->connect->hostport)
//         {
//             static const WCHAR port_fmt[] = {':','%','u',0};
//             len += sprintfW( ret + len, port_fmt, request->connect->hostport );
//         }
//         strcpyW( ret + len, request->path );
//         if (path) *path = ret + len;
//     }
//
//     return ret;
// }
//
// static WCHAR *build_request_string( struct request *request )
// {
//     static const WCHAR spaceW[] = {' ',0}, crlfW[] = {'\r','\n',0}, colonW[] = {':',' ',0};
//     static const WCHAR twocrlfW[] = {'\r','\n','\r','\n',0};
//     WCHAR *path, *ret;
//     unsigned int i, len;
//
//     if (!strcmpiW( request->connect->hostname, request->connect->servername )) path = request->path;
//     else if (!(path = build_absolute_request_path( request, NULL ))) return NULL;
//
//     len = strlenW( request->verb ) + 1 /* ' ' */;
//     len += strlenW( path ) + 1 /* ' ' */;
//     len += strlenW( request->version );
//
//     for (i = 0; i < request->num_headers; i++)
//     {
//         if (request->headers[i].is_request)
//             len += strlenW( request->headers[i].field ) + strlenW( request->headers[i].value ) + 4; /* '\r\n: ' */
//     }
//     len += 4; /* '\r\n\r\n' */
//
//     if ((ret = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//     {
//         strcpyW( ret, request->verb );
//         strcatW( ret, spaceW );
//         strcatW( ret, path );
//         strcatW( ret, spaceW );
//         strcatW( ret, request->version );
//
//         for (i = 0; i < request->num_headers; i++)
//         {
//             if (request->headers[i].is_request)
//             {
//                 strcatW( ret, crlfW );
//                 strcatW( ret, request->headers[i].field );
//                 strcatW( ret, colonW );
//                 strcatW( ret, request->headers[i].value );
//             }
//         }
//         strcatW( ret, twocrlfW );
//     }
//
//     if (path != request->path) heap_free( path );
//     return ret;
// }
//
// #define QUERY_MODIFIER_MASK (WINHTTP_QUERY_FLAG_REQUEST_HEADERS | WINHTTP_QUERY_FLAG_SYSTEMTIME | WINHTTP_QUERY_FLAG_NUMBER)
//
// static BOOL query_headers( struct request *request, DWORD level, const WCHAR *name, void *buffer, DWORD *buflen,
//                            DWORD *index )
// {
//     struct header *header = NULL;
//     BOOL request_only, ret = FALSE;
//     int requested_index, header_index = -1;
//     DWORD attr, len;
//
//     request_only = level & WINHTTP_QUERY_FLAG_REQUEST_HEADERS;
//     requested_index = index ? *index : 0;
//
//     attr = level & ~QUERY_MODIFIER_MASK;
//     switch (attr)
//     {
//     case WINHTTP_QUERY_CUSTOM:
//     {
//         header_index = get_header_index( request, name, requested_index, request_only );
//         break;
//     }
//     case WINHTTP_QUERY_RAW_HEADERS:
//     {
//         WCHAR *headers, *p, *q;
//
//         if (request_only)
//             headers = build_request_string( request );
//         else
//             headers = request->raw_headers;
//
//         if (!(p = headers)) return FALSE;
//         for (len = 0; *p; p++) if (*p != '\r') len++;
//
//         if (!buffer || len * sizeof(WCHAR) > *buflen)
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//         else
//         {
//             for (p = headers, q = buffer; *p; p++, q++)
//             {
//                 if (*p != '\r') *q = *p;
//                 else
//                 {
//                     *q = 0;
//                     p++; /* skip '\n' */
//                 }
//             }
//             TRACE("returning data: %s\n", debugstr_wn(buffer, len));
//             if (len) len--;
//             ret = TRUE;
//         }
//         *buflen = len * sizeof(WCHAR);
//         if (request_only) heap_free( headers );
//         return ret;
//     }
//     case WINHTTP_QUERY_RAW_HEADERS_CRLF:
//     {
//         WCHAR *headers;
//
//         if (request_only)
//             headers = build_request_string( request );
//         else
//             headers = request->raw_headers;
//
//         if (!headers) return FALSE;
//         len = strlenW( headers ) * sizeof(WCHAR);
//         if (!buffer || len + sizeof(WCHAR) > *buflen)
//         {
//             len += sizeof(WCHAR);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//         }
//         else
//         {
//             memcpy( buffer, headers, len + sizeof(WCHAR) );
//             TRACE("returning data: %s\n", debugstr_wn(buffer, len / sizeof(WCHAR)));
//             ret = TRUE;
//         }
//         *buflen = len;
//         if (request_only) heap_free( headers );
//         return ret;
//     }
//     case WINHTTP_QUERY_VERSION:
//         len = strlenW( request->version ) * sizeof(WCHAR);
//         if (!buffer || len + sizeof(WCHAR) > *buflen)
//         {
//             len += sizeof(WCHAR);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//         }
//         else
//         {
//             strcpyW( buffer, request->version );
//             TRACE("returning string: %s\n", debugstr_w(buffer));
//             ret = TRUE;
//         }
//         *buflen = len;
//         return ret;
//
//     case WINHTTP_QUERY_STATUS_TEXT:
//         len = strlenW( request->status_text ) * sizeof(WCHAR);
//         if (!buffer || len + sizeof(WCHAR) > *buflen)
//         {
//             len += sizeof(WCHAR);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//         }
//         else
//         {
//             strcpyW( buffer, request->status_text );
//             TRACE("returning string: %s\n", debugstr_w(buffer));
//             ret = TRUE;
//         }
//         *buflen = len;
//         return ret;
//
//     case WINHTTP_QUERY_REQUEST_METHOD:
//         len = strlenW( request->verb ) * sizeof(WCHAR);
//         if (!buffer || len + sizeof(WCHAR) > *buflen)
//         {
//             len += sizeof(WCHAR);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//         }
//         else
//         {
//             strcpyW( buffer, request->verb );
//             TRACE("returning string: %s\n", debugstr_w(buffer));
//             ret = TRUE;
//         }
//         *buflen = len;
//         return ret;
//
//     default:
//         if (attr >= ARRAY_SIZE(attribute_table))
//         {
//             SetLastError( ERROR_INVALID_PARAMETER );
//             return FALSE;
//         }
//         if (!attribute_table[attr])
//         {
//             FIXME("attribute %u not implemented\n", attr);
//             SetLastError( ERROR_WINHTTP_HEADER_NOT_FOUND );
//             return FALSE;
//         }
//         TRACE("attribute %s\n", debugstr_w(attribute_table[attr]));
//         header_index = get_header_index( request, attribute_table[attr], requested_index, request_only );
//         break;
//     }
//
//     if (header_index >= 0)
//     {
//         header = &request->headers[header_index];
//     }
//     if (!header || (request_only && !header->is_request))
//     {
//         SetLastError( ERROR_WINHTTP_HEADER_NOT_FOUND );
//         return FALSE;
//     }
//     if (level & WINHTTP_QUERY_FLAG_NUMBER)
//     {
//         if (!buffer || sizeof(int) > *buflen)
//         {
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//         }
//         else
//         {
//             int *number = buffer;
//             *number = atoiW( header->value );
//             TRACE("returning number: %d\n", *number);
//             ret = TRUE;
//         }
//         *buflen = sizeof(int);
//     }
//     else if (level & WINHTTP_QUERY_FLAG_SYSTEMTIME)
//     {
//         SYSTEMTIME *st = buffer;
//         if (!buffer || sizeof(SYSTEMTIME) > *buflen)
//         {
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//         }
//         else if ((ret = WinHttpTimeToSystemTime( header->value, st )))
//         {
//             TRACE("returning time: %04d/%02d/%02d - %d - %02d:%02d:%02d.%02d\n",
//                   st->wYear, st->wMonth, st->wDay, st->wDayOfWeek,
//                   st->wHour, st->wMinute, st->wSecond, st->wMilliseconds);
//         }
//         *buflen = sizeof(SYSTEMTIME);
//     }
//     else if (header->value)
//     {
//         len = strlenW( header->value ) * sizeof(WCHAR);
//         if (!buffer || len + sizeof(WCHAR) > *buflen)
//         {
//             len += sizeof(WCHAR);
//             SetLastError( ERROR_INSUFFICIENT_BUFFER );
//         }
//         else
//         {
//             strcpyW( buffer, header->value );
//             TRACE("returning string: %s\n", debugstr_w(buffer));
//             ret = TRUE;
//         }
//         *buflen = len;
//     }
//     if (ret && index) *index += 1;
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpQueryHeaders (winhttp.@)
//  */
// BOOL WINAPI WinHttpQueryHeaders( HINTERNET hrequest, DWORD level, LPCWSTR name, LPVOID buffer, LPDWORD buflen, LPDWORD index )
// {
//     BOOL ret;
//     struct request *request;
//
//     TRACE("%p, 0x%08x, %s, %p, %p, %p\n", hrequest, level, debugstr_w(name), buffer, buflen, index);
//
//     if (!(request = (struct request *)grab_object( hrequest )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE;
//     }
//     if (request->hdr.type != WINHTTP_HANDLE_TYPE_REQUEST)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE;
//     }
//
//     ret = query_headers( request, level, name, buffer, buflen, index );
//
//     release_object( &request->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static const WCHAR basicW[]     = {'B','a','s','i','c',0};
// static const WCHAR ntlmW[]      = {'N','T','L','M',0};
// static const WCHAR passportW[]  = {'P','a','s','s','p','o','r','t',0};
// static const WCHAR digestW[]    = {'D','i','g','e','s','t',0};
// static const WCHAR negotiateW[] = {'N','e','g','o','t','i','a','t','e',0};
//
// static const struct
// {
//     const WCHAR *str;
//     unsigned int len;
//     DWORD scheme;
// }
// auth_schemes[] =
// {
//     { basicW,     ARRAY_SIZE(basicW) - 1,     WINHTTP_AUTH_SCHEME_BASIC },
//     { ntlmW,      ARRAY_SIZE(ntlmW) - 1,      WINHTTP_AUTH_SCHEME_NTLM },
//     { passportW,  ARRAY_SIZE(passportW) - 1,  WINHTTP_AUTH_SCHEME_PASSPORT },
//     { digestW,    ARRAY_SIZE(digestW) - 1,    WINHTTP_AUTH_SCHEME_DIGEST },
//     { negotiateW, ARRAY_SIZE(negotiateW) - 1, WINHTTP_AUTH_SCHEME_NEGOTIATE }
// };
//
// static enum auth_scheme scheme_from_flag( DWORD flag )
// {
//     int i;
//
//     for (i = 0; i < ARRAY_SIZE( auth_schemes ); i++) if (flag == auth_schemes[i].scheme) return i;
//     return SCHEME_INVALID;
// }
//
// static DWORD auth_scheme_from_header( const WCHAR *header )
// {
//     unsigned int i;
//
//     for (i = 0; i < ARRAY_SIZE( auth_schemes ); i++)
//     {
//         if (!strncmpiW( header, auth_schemes[i].str, auth_schemes[i].len ) &&
//             (header[auth_schemes[i].len] == ' ' || !header[auth_schemes[i].len])) return auth_schemes[i].scheme;
//     }
//     return 0;
// }
//
// static BOOL query_auth_schemes( struct request *request, DWORD level, DWORD *supported, DWORD *first )
// {
//     DWORD index = 0, supported_schemes = 0, first_scheme = 0;
//     BOOL ret = FALSE;
//
//     for (;;)
//     {
//         WCHAR *buffer;
//         DWORD size, scheme;
//
//         size = 0;
//         query_headers( request, level, NULL, NULL, &size, &index );
//         if (GetLastError() != ERROR_INSUFFICIENT_BUFFER) break;
//
//         if (!(buffer = heap_alloc( size ))) return FALSE;
//         if (!query_headers( request, level, NULL, buffer, &size, &index ))
//         {
//             heap_free( buffer );
//             return FALSE;
//         }
//         scheme = auth_scheme_from_header( buffer );
//         heap_free( buffer );
//         if (!scheme) continue;
//
//         if (!first_scheme) first_scheme = scheme;
//         supported_schemes |= scheme;
//
//         ret = TRUE;
//     }
//
//     if (ret)
//     {
//         *supported = supported_schemes;
//         *first = first_scheme;
//     }
//     return ret;
// }
//
// /***********************************************************************
//  *          WinHttpQueryAuthSchemes (winhttp.@)
//  */
// BOOL WINAPI WinHttpQueryAuthSchemes( HINTERNET hrequest, LPDWORD supported, LPDWORD first, LPDWORD target )
// {
//     BOOL ret = FALSE;
//     struct request *request;
//
//     TRACE("%p, %p, %p, %p\n", hrequest, supported, first, target);
//
//     if (!(request = (struct request *)grab_object( hrequest )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE;
//     }
//     if (request->hdr.type != WINHTTP_HANDLE_TYPE_REQUEST)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE;
//     }
//     if (!supported || !first || !target)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE;
//
//     }
//
//     if (query_auth_schemes( request, WINHTTP_QUERY_WWW_AUTHENTICATE, supported, first ))
//     {
//         *target = WINHTTP_AUTH_TARGET_SERVER;
//         ret = TRUE;
//     }
//     else if (query_auth_schemes( request, WINHTTP_QUERY_PROXY_AUTHENTICATE, supported, first ))
//     {
//         *target = WINHTTP_AUTH_TARGET_PROXY;
//         ret = TRUE;
//     }
//     else SetLastError( ERROR_INVALID_OPERATION );
//
//     release_object( &request->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static UINT encode_base64( const char *bin, unsigned int len, WCHAR *base64 )
// {
//     UINT n = 0, x;
//     static const char base64enc[] =
//         "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
//
//     while (len > 0)
//     {
//         /* first 6 bits, all from bin[0] */
//         base64[n++] = base64enc[(bin[0] & 0xfc) >> 2];
//         x = (bin[0] & 3) << 4;
//
//         /* next 6 bits, 2 from bin[0] and 4 from bin[1] */
//         if (len == 1)
//         {
//             base64[n++] = base64enc[x];
//             base64[n++] = '=';
//             base64[n++] = '=';
//             break;
//         }
//         base64[n++] = base64enc[x | ((bin[1] & 0xf0) >> 4)];
//         x = (bin[1] & 0x0f) << 2;
//
//         /* next 6 bits 4 from bin[1] and 2 from bin[2] */
//         if (len == 2)
//         {
//             base64[n++] = base64enc[x];
//             base64[n++] = '=';
//             break;
//         }
//         base64[n++] = base64enc[x | ((bin[2] & 0xc0) >> 6)];
//
//         /* last 6 bits, all from bin [2] */
//         base64[n++] = base64enc[bin[2] & 0x3f];
//         bin += 3;
//         len -= 3;
//     }
//     base64[n] = 0;
//     return n;
// }
//
// static inline char decode_char( WCHAR c )
// {
//     if (c >= 'A' && c <= 'Z') return c - 'A';
//     if (c >= 'a' && c <= 'z') return c - 'a' + 26;
//     if (c >= '0' && c <= '9') return c - '0' + 52;
//     if (c == '+') return 62;
//     if (c == '/') return 63;
//     return 64;
// }
//
// static unsigned int decode_base64( const WCHAR *base64, unsigned int len, char *buf )
// {
//     unsigned int i = 0;
//     char c0, c1, c2, c3;
//     const WCHAR *p = base64;
//
//     while (len > 4)
//     {
//         if ((c0 = decode_char( p[0] )) > 63) return 0;
//         if ((c1 = decode_char( p[1] )) > 63) return 0;
//         if ((c2 = decode_char( p[2] )) > 63) return 0;
//         if ((c3 = decode_char( p[3] )) > 63) return 0;
//
//         if (buf)
//         {
//             buf[i + 0] = (c0 << 2) | (c1 >> 4);
//             buf[i + 1] = (c1 << 4) | (c2 >> 2);
//             buf[i + 2] = (c2 << 6) |  c3;
//         }
//         len -= 4;
//         i += 3;
//         p += 4;
//     }
//     if (p[2] == '=')
//     {
//         if ((c0 = decode_char( p[0] )) > 63) return 0;
//         if ((c1 = decode_char( p[1] )) > 63) return 0;
//
//         if (buf) buf[i] = (c0 << 2) | (c1 >> 4);
//         i++;
//     }
//     else if (p[3] == '=')
//     {
//         if ((c0 = decode_char( p[0] )) > 63) return 0;
//         if ((c1 = decode_char( p[1] )) > 63) return 0;
//         if ((c2 = decode_char( p[2] )) > 63) return 0;
//
//         if (buf)
//         {
//             buf[i + 0] = (c0 << 2) | (c1 >> 4);
//             buf[i + 1] = (c1 << 4) | (c2 >> 2);
//         }
//         i += 2;
//     }
//     else
//     {
//         if ((c0 = decode_char( p[0] )) > 63) return 0;
//         if ((c1 = decode_char( p[1] )) > 63) return 0;
//         if ((c2 = decode_char( p[2] )) > 63) return 0;
//         if ((c3 = decode_char( p[3] )) > 63) return 0;
//
//         if (buf)
//         {
//             buf[i + 0] = (c0 << 2) | (c1 >> 4);
//             buf[i + 1] = (c1 << 4) | (c2 >> 2);
//             buf[i + 2] = (c2 << 6) |  c3;
//         }
//         i += 3;
//     }
//     return i;
// }
//
// static struct authinfo *alloc_authinfo(void)
// {
//     struct authinfo *ret;
//
//     if (!(ret = heap_alloc( sizeof(*ret) ))) return NULL;
//
//     SecInvalidateHandle( &ret->cred );
//     SecInvalidateHandle( &ret->ctx );
//     memset( &ret->exp, 0, sizeof(ret->exp) );
//     ret->scheme    = 0;
//     ret->attr      = 0;
//     ret->max_token = 0;
//     ret->data      = NULL;
//     ret->data_len  = 0;
//     ret->finished  = FALSE;
//     return ret;
// }
//
// void destroy_authinfo( struct authinfo *authinfo )
// {
//     if (!authinfo) return;
//
//     if (SecIsValidHandle( &authinfo->ctx ))
//         DeleteSecurityContext( &authinfo->ctx );
//     if (SecIsValidHandle( &authinfo->cred ))
//         FreeCredentialsHandle( &authinfo->cred );
//
//     heap_free( authinfo->data );
//     heap_free( authinfo );
// }
//
// static BOOL get_authvalue( struct request *request, DWORD level, DWORD scheme, WCHAR *buffer, DWORD len )
// {
//     DWORD size, index = 0;
//     for (;;)
//     {
//         size = len;
//         if (!query_headers( request, level, NULL, buffer, &size, &index )) return FALSE;
//         if (auth_scheme_from_header( buffer ) == scheme) break;
//     }
//     return TRUE;
// }
//
// static BOOL do_authorization( struct request *request, DWORD target, DWORD scheme_flag )
// {
//     struct authinfo *authinfo, **auth_ptr;
//     enum auth_scheme scheme = scheme_from_flag( scheme_flag );
//     const WCHAR *auth_target, *username, *password;
//     WCHAR auth_value[2048], *auth_reply;
//     DWORD len = sizeof(auth_value), len_scheme, flags;
//     BOOL ret, has_auth_value;
//
//     if (scheme == SCHEME_INVALID) return FALSE;
//
//     switch (target)
//     {
//     case WINHTTP_AUTH_TARGET_SERVER:
//         has_auth_value = get_authvalue( request, WINHTTP_QUERY_WWW_AUTHENTICATE, scheme_flag, auth_value, len );
//         auth_ptr = &request->authinfo;
//         auth_target = attr_authorization;
//         if (request->creds[TARGET_SERVER][scheme].username)
//         {
//             if (scheme != SCHEME_BASIC && !has_auth_value) return FALSE;
//             username = request->creds[TARGET_SERVER][scheme].username;
//             password = request->creds[TARGET_SERVER][scheme].password;
//         }
//         else
//         {
//             if (!has_auth_value) return FALSE;
//             username = request->connect->username;
//             password = request->connect->password;
//         }
//         break;
//
//     case WINHTTP_AUTH_TARGET_PROXY:
//         if (!get_authvalue( request, WINHTTP_QUERY_PROXY_AUTHENTICATE, scheme_flag, auth_value, len ))
//             return FALSE;
//         auth_ptr = &request->proxy_authinfo;
//         auth_target = attr_proxy_authorization;
//         if (request->creds[TARGET_PROXY][scheme].username)
//         {
//             username = request->creds[TARGET_PROXY][scheme].username;
//             password = request->creds[TARGET_PROXY][scheme].password;
//         }
//         else
//         {
//             username = request->connect->session->proxy_username;
//             password = request->connect->session->proxy_password;
//         }
//         break;
//
//     default:
//         WARN("unknown target %x\n", target);
//         return FALSE;
//     }
//     authinfo = *auth_ptr;
//
//     switch (scheme)
//     {
//     case SCHEME_BASIC:
//     {
//         int userlen, passlen;
//
//         if (!username || !password) return FALSE;
//         if ((!authinfo && !(authinfo = alloc_authinfo())) || authinfo->finished) return FALSE;
//
//         userlen = WideCharToMultiByte( CP_UTF8, 0, username, strlenW( username ), NULL, 0, NULL, NULL );
//         passlen = WideCharToMultiByte( CP_UTF8, 0, password, strlenW( password ), NULL, 0, NULL, NULL );
//
//         authinfo->data_len = userlen + 1 + passlen;
//         if (!(authinfo->data = heap_alloc( authinfo->data_len ))) return FALSE;
//
//         WideCharToMultiByte( CP_UTF8, 0, username, -1, authinfo->data, userlen, NULL, NULL );
//         authinfo->data[userlen] = ':';
//         WideCharToMultiByte( CP_UTF8, 0, password, -1, authinfo->data + userlen + 1, passlen, NULL, NULL );
//
//         authinfo->scheme   = SCHEME_BASIC;
//         authinfo->finished = TRUE;
//         break;
//     }
//     case SCHEME_NTLM:
//     case SCHEME_NEGOTIATE:
//     {
//         SECURITY_STATUS status;
//         SecBufferDesc out_desc, in_desc;
//         SecBuffer out, in;
//         ULONG flags = ISC_REQ_CONNECTION|ISC_REQ_USE_DCE_STYLE|ISC_REQ_MUTUAL_AUTH|ISC_REQ_DELEGATE;
//         const WCHAR *p;
//         BOOL first = FALSE;
//
//         if (!authinfo)
//         {
//             TimeStamp exp;
//             SEC_WINNT_AUTH_IDENTITY_W id;
//             WCHAR *domain, *user;
//
//             if (!username || !password || !(authinfo = alloc_authinfo())) return FALSE;
//
//             first = TRUE;
//             domain = (WCHAR *)username;
//             user = strchrW( username, '\\' );
//
//             if (user) user++;
//             else
//             {
//                 user = (WCHAR *)username;
//                 domain = NULL;
//             }
//             id.Flags          = SEC_WINNT_AUTH_IDENTITY_UNICODE;
//             id.User           = user;
//             id.UserLength     = strlenW( user );
//             id.Domain         = domain;
//             id.DomainLength   = domain ? user - domain - 1 : 0;
//             id.Password       = (WCHAR *)password;
//             id.PasswordLength = strlenW( password );
//
//             status = AcquireCredentialsHandleW( NULL, (SEC_WCHAR *)auth_schemes[scheme].str,
//                                                 SECPKG_CRED_OUTBOUND, NULL, &id, NULL, NULL,
//                                                 &authinfo->cred, &exp );
//             if (status == SEC_E_OK)
//             {
//                 PSecPkgInfoW info;
//                 status = QuerySecurityPackageInfoW( (SEC_WCHAR *)auth_schemes[scheme].str, &info );
//                 if (status == SEC_E_OK)
//                 {
//                     authinfo->max_token = info->cbMaxToken;
//                     FreeContextBuffer( info );
//                 }
//             }
//             if (status != SEC_E_OK)
//             {
//                 WARN("AcquireCredentialsHandleW for scheme %s failed with error 0x%08x\n",
//                      debugstr_w(auth_schemes[scheme].str), status);
//                 heap_free( authinfo );
//                 return FALSE;
//             }
//             authinfo->scheme = scheme;
//         }
//         else if (authinfo->finished) return FALSE;
//
//         if ((strlenW( auth_value ) < auth_schemes[authinfo->scheme].len ||
//             strncmpiW( auth_value, auth_schemes[authinfo->scheme].str, auth_schemes[authinfo->scheme].len )))
//         {
//             ERR("authentication scheme changed from %s to %s\n",
//                 debugstr_w(auth_schemes[authinfo->scheme].str), debugstr_w(auth_value));
//             destroy_authinfo( authinfo );
//             *auth_ptr = NULL;
//             return FALSE;
//         }
//         in.BufferType = SECBUFFER_TOKEN;
//         in.cbBuffer   = 0;
//         in.pvBuffer   = NULL;
//
//         in_desc.ulVersion = 0;
//         in_desc.cBuffers  = 1;
//         in_desc.pBuffers  = &in;
//
//         p = auth_value + auth_schemes[scheme].len;
//         if (*p == ' ')
//         {
//             int len = strlenW( ++p );
//             in.cbBuffer = decode_base64( p, len, NULL );
//             if (!(in.pvBuffer = heap_alloc( in.cbBuffer ))) {
//                 destroy_authinfo( authinfo );
//                 *auth_ptr = NULL;
//                 return FALSE;
//             }
//             decode_base64( p, len, in.pvBuffer );
//         }
//         out.BufferType = SECBUFFER_TOKEN;
//         out.cbBuffer   = authinfo->max_token;
//         if (!(out.pvBuffer = heap_alloc( authinfo->max_token )))
//         {
//             heap_free( in.pvBuffer );
//             destroy_authinfo( authinfo );
//             *auth_ptr = NULL;
//             return FALSE;
//         }
//         out_desc.ulVersion = 0;
//         out_desc.cBuffers  = 1;
//         out_desc.pBuffers  = &out;
//
//         status = InitializeSecurityContextW( first ? &authinfo->cred : NULL, first ? NULL : &authinfo->ctx,
//                                              first ? request->connect->servername : NULL, flags, 0,
//                                              SECURITY_NETWORK_DREP, in.pvBuffer ? &in_desc : NULL, 0,
//                                              &authinfo->ctx, &out_desc, &authinfo->attr, &authinfo->exp );
//         heap_free( in.pvBuffer );
//         if (status == SEC_E_OK)
//         {
//             heap_free( authinfo->data );
//             authinfo->data     = out.pvBuffer;
//             authinfo->data_len = out.cbBuffer;
//             authinfo->finished = TRUE;
//             TRACE("sending last auth packet\n");
//         }
//         else if (status == SEC_I_CONTINUE_NEEDED)
//         {
//             heap_free( authinfo->data );
//             authinfo->data     = out.pvBuffer;
//             authinfo->data_len = out.cbBuffer;
//             TRACE("sending next auth packet\n");
//         }
//         else
//         {
//             ERR("InitializeSecurityContextW failed with error 0x%08x\n", status);
//             heap_free( out.pvBuffer );
//             destroy_authinfo( authinfo );
//             *auth_ptr = NULL;
//             return FALSE;
//         }
//         break;
//     }
//     default:
//         ERR("invalid scheme %u\n", scheme);
//         return FALSE;
//     }
//     *auth_ptr = authinfo;
//
//     len_scheme = auth_schemes[authinfo->scheme].len;
//     len = len_scheme + 1 + ((authinfo->data_len + 2) * 4) / 3;
//     if (!(auth_reply = heap_alloc( (len + 1) * sizeof(WCHAR) ))) return FALSE;
//
//     memcpy( auth_reply, auth_schemes[authinfo->scheme].str, len_scheme * sizeof(WCHAR) );
//     auth_reply[len_scheme] = ' ';
//     encode_base64( authinfo->data, authinfo->data_len, auth_reply + len_scheme + 1 );
//
//     flags = WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE;
//     ret = process_header( request, auth_target, auth_reply, flags, TRUE );
//     heap_free( auth_reply );
//     return ret;
// }
//
// static WCHAR *build_proxy_connect_string( struct request *request )
// {
//     static const WCHAR fmtW[] = {'%','s',':','%','u',0};
//     static const WCHAR connectW[] = {'C','O','N','N','E','C','T', 0};
//     static const WCHAR spaceW[] = {' ',0}, crlfW[] = {'\r','\n',0}, colonW[] = {':',' ',0};
//     static const WCHAR twocrlfW[] = {'\r','\n','\r','\n',0};
//     WCHAR *ret, *host;
//     unsigned int i;
//     int len;
//
//     if (!(host = heap_alloc( (strlenW( request->connect->hostname ) + 7) * sizeof(WCHAR) ))) return NULL;
//     len = sprintfW( host, fmtW, request->connect->hostname, request->connect->hostport );
//
//     len += ARRAY_SIZE(connectW);
//     len += ARRAY_SIZE(http1_1);
//
//     for (i = 0; i < request->num_headers; i++)
//     {
//         if (request->headers[i].is_request)
//             len += strlenW( request->headers[i].field ) + strlenW( request->headers[i].value ) + 4; /* '\r\n: ' */
//     }
//     len += 4; /* '\r\n\r\n' */
//
//     if ((ret = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//     {
//         strcpyW( ret, connectW );
//         strcatW( ret, spaceW );
//         strcatW( ret, host );
//         strcatW( ret, spaceW );
//         strcatW( ret, http1_1 );
//
//         for (i = 0; i < request->num_headers; i++)
//         {
//             if (request->headers[i].is_request)
//             {
//                 strcatW( ret, crlfW );
//                 strcatW( ret, request->headers[i].field );
//                 strcatW( ret, colonW );
//                 strcatW( ret, request->headers[i].value );
//             }
//         }
//         strcatW( ret, twocrlfW );
//     }
//
//     heap_free( host );
//     return ret;
// }
//
// static BOOL read_reply( struct request *request );
//
// static BOOL secure_proxy_connect( struct request *request )
// {
//     WCHAR *str;
//     char *strA;
//     int len, bytes_sent;
//     BOOL ret;
//
//     if (!(str = build_proxy_connect_string( request ))) return FALSE;
//     strA = strdupWA( str );
//     heap_free( str );
//     if (!strA) return FALSE;
//
//     len = strlen( strA );
//     ret = netconn_send( request->netconn, strA, len, &bytes_sent );
//     heap_free( strA );
//     if (ret) ret = read_reply( request );
//
//     return ret;
// }
//
// static WCHAR *addr_to_str( struct sockaddr_storage *addr )
// {
//     char buf[INET6_ADDRSTRLEN];
//     void *src;
//
//     switch (addr->ss_family)
//     {
//     case AF_INET:
//         src = &((struct sockaddr_in *)addr)->sin_addr;
//         break;
//     case AF_INET6:
//         src = &((struct sockaddr_in6 *)addr)->sin6_addr;
//         break;
//     default:
//         WARN("unsupported address family %d\n", addr->ss_family);
//         return NULL;
//     }
//     if (!inet_ntop( addr->ss_family, src, buf, sizeof(buf) )) return NULL;
//     return strdupAW( buf );
// }
//
// static CRITICAL_SECTION connection_pool_cs;
// static CRITICAL_SECTION_DEBUG connection_pool_debug =
// {
//     0, 0, &connection_pool_cs,
//     { &connection_pool_debug.ProcessLocksList, &connection_pool_debug.ProcessLocksList },
//       0, 0, { (DWORD_PTR)(__FILE__ ": connection_pool_cs") }
// };
// static CRITICAL_SECTION connection_pool_cs = { &connection_pool_debug, -1, 0, 0, 0, 0 };
//
// static struct list connection_pool = LIST_INIT( connection_pool );
//
// void release_host( struct hostdata *host )
// {
//     LONG ref;
//
//     EnterCriticalSection( &connection_pool_cs );
//     if (!(ref = --host->ref)) list_remove( &host->entry );
//     LeaveCriticalSection( &connection_pool_cs );
//     if (ref) return;
//
//     assert( list_empty( &host->connections ) );
//     heap_free( host->hostname );
//     heap_free( host );
// }
//
// static BOOL connection_collector_running;
//
// static DWORD WINAPI connection_collector(void *arg)
// {
//     unsigned int remaining_connections;
//     struct netconn *netconn, *next_netconn;
//     struct hostdata *host, *next_host;
//     ULONGLONG now;
//
//     do
//     {
//         /* FIXME: Use more sophisticated method */
//         Sleep(5000);
//         remaining_connections = 0;
//         now = GetTickCount64();
//
//         EnterCriticalSection(&connection_pool_cs);
//
//         LIST_FOR_EACH_ENTRY_SAFE(host, next_host, &connection_pool, struct hostdata, entry)
//         {
//             LIST_FOR_EACH_ENTRY_SAFE(netconn, next_netconn, &host->connections, struct netconn, entry)
//             {
//                 if (netconn->keep_until < now)
//                 {
//                     TRACE("freeing %p\n", netconn);
//                     list_remove(&netconn->entry);
//                     netconn_close(netconn);
//                 }
//                 else remaining_connections++;
//             }
//         }
//
//         if (!remaining_connections) connection_collector_running = FALSE;
//
//         LeaveCriticalSection(&connection_pool_cs);
//     } while(remaining_connections);
//
//     FreeLibraryAndExitThread( winhttp_instance, 0 );
// }
//
// static void cache_connection( struct netconn *netconn )
// {
//     TRACE( "caching connection %p\n", netconn );
//
//     EnterCriticalSection( &connection_pool_cs );
//
//     netconn->keep_until = GetTickCount64() + DEFAULT_KEEP_ALIVE_TIMEOUT;
//     list_add_head( &netconn->host->connections, &netconn->entry );
//
//     if (!connection_collector_running)
//     {
//         HMODULE module;
//         HANDLE thread;
//
//         GetModuleHandleExW( GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, (const WCHAR *)winhttp_instance, &module );
//
//         thread = CreateThread(NULL, 0, connection_collector, NULL, 0, NULL);
//         if (thread)
//         {
//             CloseHandle( thread );
//             connection_collector_running = TRUE;
//         }
//         else
//         {
//             FreeLibrary( winhttp_instance );
//         }
//     }
//
//     LeaveCriticalSection( &connection_pool_cs );
// }
//
// static DWORD map_secure_protocols( DWORD mask )
// {
//     DWORD ret = 0;
//     if (mask & WINHTTP_FLAG_SECURE_PROTOCOL_SSL2) ret |= SP_PROT_SSL2_CLIENT;
//     if (mask & WINHTTP_FLAG_SECURE_PROTOCOL_SSL3) ret |= SP_PROT_SSL3_CLIENT;
//     if (mask & WINHTTP_FLAG_SECURE_PROTOCOL_TLS1) ret |= SP_PROT_TLS1_CLIENT;
//     if (mask & WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_1) ret |= SP_PROT_TLS1_1_CLIENT;
//     if (mask & WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2) ret |= SP_PROT_TLS1_2_CLIENT;
//     return ret;
// }
//
// static BOOL ensure_cred_handle( struct request *request )
// {
//     SECURITY_STATUS status = SEC_E_OK;
//
//     if (request->cred_handle_initialized) return TRUE;
//
//     if (!request->cred_handle_initialized)
//     {
//         SCHANNEL_CRED cred;
//         memset( &cred, 0, sizeof(cred) );
//         cred.dwVersion             = SCHANNEL_CRED_VERSION;
//         cred.grbitEnabledProtocols = map_secure_protocols( request->connect->session->secure_protocols );
//         if (request->client_cert)
//         {
//             cred.paCred = &request->client_cert;
//             cred.cCreds = 1;
//         }
//         status = AcquireCredentialsHandleW( NULL, (WCHAR *)UNISP_NAME_W, SECPKG_CRED_OUTBOUND, NULL,
//                                             &cred, NULL, NULL, &request->cred_handle, NULL );
//         if (status == SEC_E_OK)
//             request->cred_handle_initialized = TRUE;
//     }
//
//     if (status != SEC_E_OK)
//     {
//         WARN( "AcquireCredentialsHandleW failed: 0x%08x\n", status );
//         return FALSE;
//     }
//     return TRUE;
// }
//
// static BOOL open_connection( struct request *request )
// {
//     BOOL is_secure = request->hdr.flags & WINHTTP_FLAG_SECURE;
//     struct hostdata *host = NULL, *iter;
//     struct netconn *netconn = NULL;
//     struct connect *connect;
//     WCHAR *addressW = NULL;
//     INTERNET_PORT port;
//     DWORD len;
//
//     if (request->netconn) goto done;
//
//     connect = request->connect;
//     port = connect->serverport ? connect->serverport : (request->hdr.flags & WINHTTP_FLAG_SECURE ? 443 : 80);
//
//     EnterCriticalSection( &connection_pool_cs );
//
//     LIST_FOR_EACH_ENTRY( iter, &connection_pool, struct hostdata, entry )
//     {
//         if (iter->port == port && !strcmpW( connect->servername, iter->hostname ) && !is_secure == !iter->secure)
//         {
//             host = iter;
//             host->ref++;
//             break;
//         }
//     }
//
//     if (!host)
//     {
//         if ((host = heap_alloc( sizeof(*host) )))
//         {
//             host->ref = 1;
//             host->secure = is_secure;
//             host->port = port;
//             list_init( &host->connections );
//             if ((host->hostname = strdupW( connect->servername )))
//             {
//                 list_add_head( &connection_pool, &host->entry );
//             }
//             else
//             {
//                 heap_free( host );
//                 host = NULL;
//             }
//         }
//     }
//
//     LeaveCriticalSection( &connection_pool_cs );
//
//     if (!host) return FALSE;
//
//     for (;;)
//     {
//         EnterCriticalSection( &connection_pool_cs );
//         if (!list_empty( &host->connections ))
//         {
//             netconn = LIST_ENTRY!( list_head( &host->connections ), struct netconn, entry );
//             list_remove( &netconn->entry );
//         }
//         LeaveCriticalSection( &connection_pool_cs );
//         if (!netconn) break;
//
//         if (netconn_is_alive( netconn )) break;
//         TRACE("connection %p no longer alive, closing\n", netconn);
//         netconn_close( netconn );
//         netconn = NULL;
//     }
//
//     if (!connect->resolved && netconn)
//     {
//         connect->sockaddr = netconn->sockaddr;
//         connect->resolved = TRUE;
//     }
//
//     if (!connect->resolved)
//     {
//         len = strlenW( host->hostname ) + 1;
//         send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_RESOLVING_NAME, host->hostname, len );
//
//         if (!netconn_resolve( host->hostname, port, &connect->sockaddr, request->resolve_timeout ))
//         {
//             release_host( host );
//             return FALSE;
//         }
//         connect->resolved = TRUE;
//
//         if (!(addressW = addr_to_str( &connect->sockaddr )))
//         {
//             release_host( host );
//             return FALSE;
//         }
//         len = strlenW( addressW ) + 1;
//         send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_NAME_RESOLVED, addressW, len );
//     }
//
//     if (!netconn)
//     {
//         if (!addressW && !(addressW = addr_to_str( &connect->sockaddr )))
//         {
//             release_host( host );
//             return FALSE;
//         }
//
//         TRACE("connecting to %s:%u\n", debugstr_w(addressW), port);
//
//         send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_CONNECTING_TO_SERVER, addressW, 0 );
//
//         if (!(netconn = netconn_create( host, &connect->sockaddr, request->connect_timeout )))
//         {
//             heap_free( addressW );
//             release_host( host );
//             return FALSE;
//         }
//         netconn_set_timeout( netconn, TRUE, request->send_timeout );
//         netconn_set_timeout( netconn, FALSE, request->receive_response_timeout );
//
//         request->netconn = netconn;
//
//         if (is_secure)
//         {
//             if (connect->session->proxy_server &&
//                 strcmpiW( connect->hostname, connect->servername ))
//             {
//                 if (!secure_proxy_connect( request ))
//                 {
//                     request->netconn = NULL;
//                     heap_free( addressW );
//                     netconn_close( netconn );
//                     return FALSE;
//                 }
//             }
//
//             CertFreeCertificateContext( request->server_cert );
//             request->server_cert = NULL;
//
//             if (!ensure_cred_handle( request ) ||
//                 !netconn_secure_connect( netconn, connect->hostname, request->security_flags,
//                                          &request->cred_handle, request->check_revocation ))
//             {
//                 request->netconn = NULL;
//                 heap_free( addressW );
//                 netconn_close( netconn );
//                 return FALSE;
//             }
//         }
//
//         send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_CONNECTED_TO_SERVER, addressW, strlenW(addressW) + 1 );
//     }
//     else
//     {
//         TRACE("using connection %p\n", netconn);
//
//         netconn_set_timeout( netconn, TRUE, request->send_timeout );
//         netconn_set_timeout( netconn, FALSE, request->receive_response_timeout );
//         request->netconn = netconn;
//     }
//
//     if (netconn->secure && !(request->server_cert = netconn_get_certificate( netconn )))
//     {
//         heap_free( addressW );
//         netconn_close( netconn );
//         return FALSE;
//     }
//
// done:
//     request->read_pos = request->read_size = 0;
//     request->read_chunked = FALSE;
//     request->read_chunked_size = ~0u;
//     request->read_chunked_eof = FALSE;
//     heap_free( addressW );
//     return TRUE;
// }
//
// void close_connection( struct request *request )
// {
//     if (!request->netconn) return;
//
//     send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_CLOSING_CONNECTION, 0, 0 );
//     netconn_close( request->netconn );
//     request->netconn = NULL;
//     send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_CONNECTION_CLOSED, 0, 0 );
// }
//
// static BOOL add_host_header( struct request *request, DWORD modifier )
// {
//     BOOL ret;
//     DWORD len;
//     WCHAR *host;
//     static const WCHAR fmt[] = {'%','s',':','%','u',0};
//     struct connect *connect = request->connect;
//     INTERNET_PORT port;
//
//     port = connect->hostport ? connect->hostport : (request->hdr.flags & WINHTTP_FLAG_SECURE ? 443 : 80);
//
//     if (port == INTERNET_DEFAULT_HTTP_PORT || port == INTERNET_DEFAULT_HTTPS_PORT)
//     {
//         return process_header( request, attr_host, connect->hostname, modifier, TRUE );
//     }
//     len = strlenW( connect->hostname ) + 7; /* sizeof(":65335") */
//     if (!(host = heap_alloc( len * sizeof(WCHAR) ))) return FALSE;
//     sprintfW( host, fmt, connect->hostname, port );
//     ret = process_header( request, attr_host, host, modifier, TRUE );
//     heap_free( host );
//     return ret;
// }
//
// static void clear_response_headers( struct request *request )
// {
//     unsigned int i;
//
//     for (i = 0; i < request->num_headers; i++)
//     {
//         if (!request->headers[i].field) continue;
//         if (!request->headers[i].value) continue;
//         if (request->headers[i].is_request) continue;
//         delete_header( request, i );
//         i--;
//     }
// }
//
// /* remove some amount of data from the read buffer */
// static void remove_data( struct request *request, int count )
// {
//     if (!(request->read_size -= count)) request->read_pos = 0;
//     else request->read_pos += count;
// }
//
// /* read some more data into the read buffer */
// static BOOL read_more_data( struct request *request, int maxlen, BOOL notify )
// {
//     int len;
//     BOOL ret;
//
//     if (request->read_chunked_eof) return FALSE;
//
//     if (request->read_size && request->read_pos)
//     {
//         /* move existing data to the start of the buffer */
//         memmove( request->read_buf, request->read_buf + request->read_pos, request->read_size );
//         request->read_pos = 0;
//     }
//     if (maxlen == -1) maxlen = sizeof(request->read_buf);
//
//     if (notify) send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_RECEIVING_RESPONSE, NULL, 0 );
//
//     ret = netconn_recv( request->netconn, request->read_buf + request->read_size,
//                         maxlen - request->read_size, 0, &len );
//
//     if (notify) send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_RESPONSE_RECEIVED, &len, sizeof(len) );
//
//     request->read_size += len;
//     return ret;
// }
//
// /* discard data contents until we reach end of line */
// static BOOL discard_eol( struct request *request, BOOL notify )
// {
//     do
//     {
//         char *eol = memchr( request->read_buf + request->read_pos, '\n', request->read_size );
//         if (eol)
//         {
//             remove_data( request, (eol + 1) - (request->read_buf + request->read_pos) );
//             break;
//         }
//         request->read_pos = request->read_size = 0;  /* discard everything */
//         if (!read_more_data( request, -1, notify )) return FALSE;
//     } while (request->read_size);
//     return TRUE;
// }
//
// /* read the size of the next chunk */
// static BOOL start_next_chunk( struct request *request, BOOL notify )
// {
//     DWORD chunk_size = 0;
//
//     assert(!request->read_chunked_size || request->read_chunked_size == ~0u);
//
//     if (request->read_chunked_eof) return FALSE;
//
//     /* read terminator for the previous chunk */
//     if (!request->read_chunked_size && !discard_eol( request, notify )) return FALSE;
//
//     for (;;)
//     {
//         while (request->read_size)
//         {
//             char ch = request->read_buf[request->read_pos];
//             if (ch >= '0' && ch <= '9') chunk_size = chunk_size * 16 + ch - '0';
//             else if (ch >= 'a' && ch <= 'f') chunk_size = chunk_size * 16 + ch - 'a' + 10;
//             else if (ch >= 'A' && ch <= 'F') chunk_size = chunk_size * 16 + ch - 'A' + 10;
//             else if (ch == ';' || ch == '\r' || ch == '\n')
//             {
//                 TRACE("reading %u byte chunk\n", chunk_size);
//
//                 if (request->content_length == ~0u) request->content_length = chunk_size;
//                 else request->content_length += chunk_size;
//
//                 request->read_chunked_size = chunk_size;
//                 if (!chunk_size) request->read_chunked_eof = TRUE;
//
//                 return discard_eol( request, notify );
//             }
//             remove_data( request, 1 );
//         }
//         if (!read_more_data( request, -1, notify )) return FALSE;
//         if (!request->read_size)
//         {
//             request->content_length = request->content_read = 0;
//             request->read_chunked_size = 0;
//             return TRUE;
//         }
//     }
// }
//
// static BOOL refill_buffer( struct request *request, BOOL notify )
// {
//     int len = sizeof(request->read_buf);
//
//     if (request->read_chunked)
//     {
//         if (request->read_chunked_eof) return FALSE;
//         if (request->read_chunked_size == ~0u || !request->read_chunked_size)
//         {
//             if (!start_next_chunk( request, notify )) return FALSE;
//         }
//         len = min( len, request->read_chunked_size );
//     }
//     else if (request->content_length != ~0u)
//     {
//         len = min( len, request->content_length - request->content_read );
//     }
//
//     if (len <= request->read_size) return TRUE;
//     if (!read_more_data( request, len, notify )) return FALSE;
//     if (!request->read_size) request->content_length = request->content_read = 0;
//     return TRUE;
// }
//
// static void finished_reading( struct request *request )
// {
//     static const WCHAR closeW[] = {'c','l','o','s','e',0};
//
//     BOOL close = FALSE;
//     WCHAR connection[20];
//     DWORD size = sizeof(connection);
//
//     if (!request->netconn) return;
//
//     if (request->hdr.disable_flags & WINHTTP_DISABLE_KEEP_ALIVE) close = TRUE;
//     else if (query_headers( request, WINHTTP_QUERY_CONNECTION, NULL, connection, &size, NULL ) ||
//              query_headers( request, WINHTTP_QUERY_PROXY_CONNECTION, NULL, connection, &size, NULL ))
//     {
//         if (!strcmpiW( connection, closeW )) close = TRUE;
//     }
//     else if (!strcmpW( request->version, http1_0 )) close = TRUE;
//     if (close)
//     {
//         close_connection( request );
//         return;
//     }
//
//     cache_connection( request->netconn );
//     request->netconn = NULL;
// }
//
// /* return the size of data available to be read immediately */
// static DWORD get_available_data( struct request *request )
// {
//     if (request->read_chunked) return min( request->read_chunked_size, request->read_size );
//     return request->read_size;
// }
//
// /* check if we have reached the end of the data to read */
// static BOOL end_of_read_data( struct request *request )
// {
//     if (!request->content_length) return TRUE;
//     if (request->read_chunked) return request->read_chunked_eof;
//     if (request->content_length == ~0u) return FALSE;
//     return (request->content_length == request->content_read);
// }
//
// static BOOL read_data( struct request *request, void *buffer, DWORD size, DWORD *read, BOOL async )
// {
//     int count, bytes_read = 0;
//     BOOL ret = TRUE;
//
//     if (end_of_read_data( request )) goto done;
//
//     while (size)
//     {
//         if (!(count = get_available_data( request )))
//         {
//             if (!(ret = refill_buffer( request, async ))) goto done;
//             if (!(count = get_available_data( request ))) goto done;
//         }
//         count = min( count, size );
//         memcpy( (char *)buffer + bytes_read, request->read_buf + request->read_pos, count );
//         remove_data( request, count );
//         if (request->read_chunked) request->read_chunked_size -= count;
//         size -= count;
//         bytes_read += count;
//         request->content_read += count;
//         if (end_of_read_data( request )) goto done;
//     }
//     if (request->read_chunked && !request->read_chunked_size) ret = refill_buffer( request, async );
//
// done:
//     TRACE( "retrieved %u bytes (%u/%u)\n", bytes_read, request->content_read, request->content_length );
//     if (async)
//     {
//         if (ret) send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_READ_COMPLETE, buffer, bytes_read );
//         else
//         {
//             WINHTTP_ASYNC_RESULT result;
//             result.dwResult = API_READ_DATA;
//             result.dwError  = GetLastError();
//             send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_REQUEST_ERROR, &result, sizeof(result) );
//         }
//     }
//
//     if (ret && read) *read = bytes_read;
//     if (end_of_read_data( request )) finished_reading( request );
//     return ret;
// }
//
// /* read any content returned by the server so that the connection can be reused */
// static void drain_content( struct request *request )
// {
//     DWORD size, bytes_read, bytes_total = 0, bytes_left = request->content_length - request->content_read;
//     char buffer[2048];
//
//     refill_buffer( request, FALSE );
//     for (;;)
//     {
//         if (request->read_chunked) size = sizeof(buffer);
//         else
//         {
//             if (bytes_total >= bytes_left) return;
//             size = min( sizeof(buffer), bytes_left - bytes_total );
//         }
//         if (!read_data( request, buffer, size, &bytes_read, FALSE ) || !bytes_read) return;
//         bytes_total += bytes_read;
//     }
// }
//
// enum escape_flags
// {
//     ESCAPE_FLAG_NON_PRINTABLE = 0x01,
//     ESCAPE_FLAG_SPACE         = 0x02,
//     ESCAPE_FLAG_PERCENT       = 0x04,
//     ESCAPE_FLAG_UNSAFE        = 0x08,
//     ESCAPE_FLAG_DEL           = 0x10,
//     ESCAPE_FLAG_8BIT          = 0x20,
//     ESCAPE_FLAG_STRIP_CRLF    = 0x40,
// };
//
// #define ESCAPE_MASK_DEFAULT (ESCAPE_FLAG_NON_PRINTABLE | ESCAPE_FLAG_SPACE | ESCAPE_FLAG_UNSAFE |\
//                              ESCAPE_FLAG_DEL | ESCAPE_FLAG_8BIT)
// #define ESCAPE_MASK_PERCENT (ESCAPE_FLAG_PERCENT | ESCAPE_MASK_DEFAULT)
// #define ESCAPE_MASK_DISABLE (ESCAPE_FLAG_SPACE | ESCAPE_FLAG_8BIT | ESCAPE_FLAG_STRIP_CRLF)
//
// static inline BOOL need_escape( char ch, enum escape_flags flags )
// {
//     static const char unsafe[] = "\"#<>[\\]^`{|}";
//     const char *ptr = unsafe;
//
//     if ((flags & ESCAPE_FLAG_SPACE) && ch == ' ') return TRUE;
//     if ((flags & ESCAPE_FLAG_PERCENT) && ch == '%') return TRUE;
//     if ((flags & ESCAPE_FLAG_NON_PRINTABLE) && ch < 0x20) return TRUE;
//     if ((flags & ESCAPE_FLAG_DEL) && ch == 0x7f) return TRUE;
//     if ((flags & ESCAPE_FLAG_8BIT) && (ch & 0x80)) return TRUE;
//     if ((flags & ESCAPE_FLAG_UNSAFE)) while (*ptr) { if (ch == *ptr++) return TRUE; }
//     return FALSE;
// }
//
// static DWORD escape_string( const char *src, DWORD len, char *dst, enum escape_flags flags )
// {
//     static const char hex[] = "0123456789ABCDEF";
//     DWORD i, ret = len;
//     char *ptr = dst;
//
//     for (i = 0; i < len; i++)
//     {
//         if ((flags & ESCAPE_FLAG_STRIP_CRLF) && (src[i] == '\r' || src[i] == '\n'))
//         {
//             ret--;
//             continue;
//         }
//         if (need_escape( src[i], flags ))
//         {
//             if (dst)
//             {
//                 ptr[0] = '%';
//                 ptr[1] = hex[(src[i] >> 4) & 0xf];
//                 ptr[2] = hex[src[i] & 0xf];
//                 ptr += 3;
//             }
//             ret += 2;
//         }
//         else if (dst) *ptr++ = src[i];
//     }
//
//     if (dst) dst[ret] = 0;
//     return ret;
// }
//
// static DWORD str_to_wire( const WCHAR *src, int src_len, char *dst, enum escape_flags flags )
// {
//     DWORD len;
//     char *utf8;
//
//     if (src_len < 0) src_len = strlenW( src );
//     len = WideCharToMultiByte( CP_UTF8, 0, src, src_len, NULL, 0, NULL, NULL );
//     if (!(utf8 = heap_alloc( len ))) return 0;
//
//     WideCharToMultiByte( CP_UTF8, 0, src, -1, utf8, len, NULL, NULL );
//     len = escape_string( utf8, len, dst, flags );
//     heap_free( utf8 );
//
//     return len;
// }
//
// static char *build_wire_path( struct request *request, DWORD *ret_len )
// {
//     WCHAR *full_path;
//     const WCHAR *start, *path, *query = NULL;
//     DWORD len, len_path = 0, len_query = 0;
//     enum escape_flags path_flags, query_flags;
//     char *ret;
//
//     if (!strcmpiW( request->connect->hostname, request->connect->servername )) start = full_path = request->path;
//     else if (!(full_path = build_absolute_request_path( request, &start ))) return NULL;
//
//     len = strlenW( full_path );
//     if ((path = strchrW( start, '/' )))
//     {
//         len_path = strlenW( path );
//         if ((query = strchrW( path, '?' )))
//         {
//             len_query = strlenW( query );
//             len_path -= len_query;
//         }
//     }
//
//     if (request->hdr.flags & WINHTTP_FLAG_ESCAPE_DISABLE) path_flags = ESCAPE_MASK_DISABLE;
//     else if (request->hdr.flags & WINHTTP_FLAG_ESCAPE_PERCENT) path_flags = ESCAPE_MASK_PERCENT;
//     else path_flags = ESCAPE_MASK_DEFAULT;
//
//     if (request->hdr.flags & WINHTTP_FLAG_ESCAPE_DISABLE_QUERY) query_flags = ESCAPE_MASK_DISABLE;
//     else query_flags = path_flags;
//
//     *ret_len = str_to_wire( full_path, len - len_path - len_query, NULL, 0 );
//     if (path) *ret_len += str_to_wire( path, len_path, NULL, path_flags );
//     if (query) *ret_len += str_to_wire( query, len_query, NULL, query_flags );
//
//     if ((ret = heap_alloc( *ret_len + 1 )))
//     {
//         len = str_to_wire( full_path, len - len_path - len_query, ret, 0 );
//         if (path) len += str_to_wire( path, len_path, ret + len, path_flags );
//         if (query) str_to_wire( query, len_query, ret + len, query_flags );
//     }
//
//     if (full_path != request->path) heap_free( full_path );
//     return ret;
// }
//
// static char *build_wire_request( struct request *request, DWORD *len )
// {
//     char *path, *ptr, *ret;
//     DWORD i, len_path;
//
//     if (!(path = build_wire_path( request, &len_path ))) return NULL;
//
//     *len = str_to_wire( request->verb, -1, NULL, 0 ) + 1; /* ' ' */
//     *len += len_path + 1; /* ' ' */
//     *len += str_to_wire( request->version, -1, NULL, 0 );
//
//     for (i = 0; i < request->num_headers; i++)
//     {
//         if (request->headers[i].is_request)
//         {
//             *len += str_to_wire( request->headers[i].field, -1, NULL, 0 ) + 2; /* ': ' */
//             *len += str_to_wire( request->headers[i].value, -1, NULL, 0 ) + 2; /* '\r\n' */
//         }
//     }
//     *len += 4; /* '\r\n\r\n' */
//
//     if ((ret = ptr = heap_alloc( *len + 1 )))
//     {
//         ptr += str_to_wire( request->verb, -1, ptr, 0 );
//         *ptr++ = ' ';
//         memcpy( ptr, path, len_path );
//         ptr += len_path;
//         *ptr++ = ' ';
//         ptr += str_to_wire( request->version, -1, ptr, 0 );
//
//         for (i = 0; i < request->num_headers; i++)
//         {
//             if (request->headers[i].is_request)
//             {
//                 *ptr++ = '\r';
//                 *ptr++ = '\n';
//                 ptr += str_to_wire( request->headers[i].field, -1, ptr, 0 );
//                 *ptr++ = ':';
//                 *ptr++ = ' ';
//                 ptr += str_to_wire( request->headers[i].value, -1, ptr, 0 );
//             }
//         }
//         memcpy( ptr, "\r\n\r\n", sizeof("\r\n\r\n") );
//     }
//
//     heap_free( path );
//     return ret;
// }
//
// static BOOL send_request( struct request *request, const WCHAR *headers, DWORD headers_len, void *optional,
//                           DWORD optional_len, DWORD total_len, DWORD_PTR context, BOOL async )
// {
//     static const WCHAR keep_alive[] = {'K','e','e','p','-','A','l','i','v','e',0};
//     static const WCHAR no_cache[]   = {'n','o','-','c','a','c','h','e',0};
//     static const WCHAR length_fmt[] = {'%','l','d',0};
//
//     BOOL ret = FALSE;
//     struct connect *connect = request->connect;
//     struct session *session = connect->session;
//     char *wire_req;
//     int bytes_sent;
//     DWORD len;
//
//     clear_response_headers( request );
//     drain_content( request );
//
//     if (session->agent)
//         process_header( request, attr_user_agent, session->agent, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, TRUE );
//
//     if (connect->hostname)
//         add_host_header( request, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW );
//
//     if (request->creds[TARGET_SERVER][SCHEME_BASIC].username)
//         do_authorization( request, WINHTTP_AUTH_TARGET_SERVER, WINHTTP_AUTH_SCHEME_BASIC );
//
//     if (total_len || (request->verb && !strcmpW( request->verb, postW )))
//     {
//         WCHAR length[21]; /* decimal long int + null */
//         sprintfW( length, length_fmt, total_len );
//         process_header( request, attr_content_length, length, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, TRUE );
//     }
//     if (!(request->hdr.disable_flags & WINHTTP_DISABLE_KEEP_ALIVE))
//     {
//         process_header( request, attr_connection, keep_alive, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, TRUE );
//     }
//     if (request->hdr.flags & WINHTTP_FLAG_REFRESH)
//     {
//         process_header( request, attr_pragma, no_cache, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, TRUE );
//         process_header( request, attr_cache_control, no_cache, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW, TRUE );
//     }
//     if (headers && !add_request_headers( request, headers, headers_len, WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE ))
//     {
//         TRACE("failed to add request headers\n");
//         return FALSE;
//     }
//     if (!(request->hdr.disable_flags & WINHTTP_DISABLE_COOKIES) && !add_cookie_headers( request ))
//     {
//         WARN("failed to add cookie headers\n");
//         return FALSE;
//     }
//
//     if (context) request->hdr.context = context;
//
//     if (!(ret = open_connection( request ))) goto end;
//     if (!(wire_req = build_wire_request( request, &len ))) goto end;
//     TRACE("full request: %s\n", debugstr_a(wire_req));
//
//     send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_SENDING_REQUEST, NULL, 0 );
//
//     ret = netconn_send( request->netconn, wire_req, len, &bytes_sent );
//     heap_free( wire_req );
//     if (!ret) goto end;
//
//     if (optional_len)
//     {
//         if (!netconn_send( request->netconn, optional, optional_len, &bytes_sent )) goto end;
//         request->optional = optional;
//         request->optional_len = optional_len;
//         len += optional_len;
//     }
//     send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_REQUEST_SENT, &len, sizeof(len) );
//
// end:
//     if (async)
//     {
//         if (ret) send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE, NULL, 0 );
//         else
//         {
//             WINHTTP_ASYNC_RESULT result;
//             result.dwResult = API_SEND_REQUEST;
//             result.dwError  = GetLastError();
//             send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_REQUEST_ERROR, &result, sizeof(result) );
//         }
//     }
//     return ret;
// }
//
// static void task_send_request( struct task_header *task )
// {
//     struct send_request *s = (struct send_request *)task;
//     send_request( s->hdr.request, s->headers, s->headers_len, s->optional, s->optional_len, s->total_len, s->context, TRUE );
//     heap_free( s->headers );
// }
//
// /***********************************************************************
//  *          WinHttpSendRequest (winhttp.@)
//  */
// BOOL WINAPI WinHttpSendRequest( HINTERNET hrequest, LPCWSTR headers, DWORD headers_len,
//                                 LPVOID optional, DWORD optional_len, DWORD total_len, DWORD_PTR context )
// {
//     BOOL ret;
//     struct request *request;
//
//     TRACE("%p, %s, %u, %p, %u, %u, %lx\n", hrequest, debugstr_wn(headers, headers_len), headers_len, optional,
//           optional_len, total_len, context);
//
//     if (!(request = (struct request *)grab_object( hrequest )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE;
//     }
//     if (request->hdr.type != WINHTTP_HANDLE_TYPE_REQUEST)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE;
//     }
//
//     if (headers && !headers_len) headers_len = strlenW( headers );
//
//     if (request->connect->hdr.flags & WINHTTP_FLAG_ASYNC)
//     {
//         struct send_request *s;
//
//         if (!(s = heap_alloc( sizeof(struct send_request) ))) return FALSE;
//         s->hdr.request  = request;
//         s->hdr.proc     = task_send_request;
//         s->headers      = strdupW( headers );
//         s->headers_len  = headers_len;
//         s->optional     = optional;
//         s->optional_len = optional_len;
//         s->total_len    = total_len;
//         s->context      = context;
//
//         addref_object( &request->hdr );
//         ret = queue_task( (struct task_header *)s );
//     }
//     else
//         ret = send_request( request, headers, headers_len, optional, optional_len, total_len, context, FALSE );
//
//     release_object( &request->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static BOOL set_credentials( struct request *request, DWORD target, DWORD scheme_flag, const WCHAR *username,
//                              const WCHAR *password )
// {
//     enum auth_scheme scheme = scheme_from_flag( scheme_flag );
//
//     if (scheme == SCHEME_INVALID || ((scheme == SCHEME_BASIC || scheme == SCHEME_DIGEST) && (!username || !password)))
//     {
//         SetLastError( ERROR_INVALID_PARAMETER );
//         return FALSE;
//     }
//     switch (target)
//     {
//     case WINHTTP_AUTH_TARGET_SERVER:
//     {
//         heap_free( request->creds[TARGET_SERVER][scheme].username );
//         if (!username) request->creds[TARGET_SERVER][scheme].username = NULL;
//         else if (!(request->creds[TARGET_SERVER][scheme].username = strdupW( username ))) return FALSE;
//
//         heap_free( request->creds[TARGET_SERVER][scheme].password );
//         if (!password) request->creds[TARGET_SERVER][scheme].password = NULL;
//         else if (!(request->creds[TARGET_SERVER][scheme].password = strdupW( password ))) return FALSE;
//         break;
//     }
//     case WINHTTP_AUTH_TARGET_PROXY:
//     {
//         heap_free( request->creds[TARGET_PROXY][scheme].username );
//         if (!username) request->creds[TARGET_PROXY][scheme].username = NULL;
//         else if (!(request->creds[TARGET_PROXY][scheme].username = strdupW( username ))) return FALSE;
//
//         heap_free( request->creds[TARGET_PROXY][scheme].password );
//         if (!password) request->creds[TARGET_PROXY][scheme].password = NULL;
//         else if (!(request->creds[TARGET_PROXY][scheme].password = strdupW( password ))) return FALSE;
//         break;
//     }
//     default:
//         WARN("unknown target %u\n", target);
//         return FALSE;
//     }
//     return TRUE;
// }
//
// /***********************************************************************
//  *          WinHttpSetCredentials (winhttp.@)
//  */
// BOOL WINAPI WinHttpSetCredentials( HINTERNET hrequest, DWORD target, DWORD scheme, LPCWSTR username,
//                                    LPCWSTR password, LPVOID params )
// {
//     BOOL ret;
//     struct request *request;
//
//     TRACE("%p, %x, 0x%08x, %s, %p, %p\n", hrequest, target, scheme, debugstr_w(username), password, params);
//
//     if (!(request = (struct request *)grab_object( hrequest )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE;
//     }
//     if (request->hdr.type != WINHTTP_HANDLE_TYPE_REQUEST)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE;
//     }
//
//     ret = set_credentials( request, target, scheme, username, password );
//
//     release_object( &request->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static BOOL handle_authorization( struct request *request, DWORD status )
// {
//     DWORD i, schemes, first, level, target;
//
//     switch (status)
//     {
//     case HTTP_STATUS_DENIED:
//         target = WINHTTP_AUTH_TARGET_SERVER;
//         level  = WINHTTP_QUERY_WWW_AUTHENTICATE;
//         break;
//
//     case HTTP_STATUS_PROXY_AUTH_REQ:
//         target = WINHTTP_AUTH_TARGET_PROXY;
//         level  = WINHTTP_QUERY_PROXY_AUTHENTICATE;
//         break;
//
//     default:
//         WARN("unhandled status %u\n", status);
//         return FALSE;
//     }
//
//     if (!query_auth_schemes( request, level, &schemes, &first )) return FALSE;
//     if (do_authorization( request, target, first )) return TRUE;
//
//     schemes &= ~first;
//     for (i = 0; i < ARRAY_SIZE( auth_schemes ); i++)
//     {
//         if (!(schemes & auth_schemes[i].scheme)) continue;
//         if (do_authorization( request, target, auth_schemes[i].scheme )) return TRUE;
//     }
//     return FALSE;
// }
//
// /* set the request content length based on the headers */
// static DWORD set_content_length( struct request *request, DWORD status )
// {
//     WCHAR encoding[20];
//     DWORD buflen = sizeof(request->content_length);
//
//     if (status == HTTP_STATUS_NO_CONTENT || status == HTTP_STATUS_NOT_MODIFIED || !strcmpW( request->verb, headW ))
//         request->content_length = 0;
//     else
//     {
//         if (!query_headers( request, WINHTTP_QUERY_CONTENT_LENGTH|WINHTTP_QUERY_FLAG_NUMBER,
//                             NULL, &request->content_length, &buflen, NULL ))
//             request->content_length = ~0u;
//
//         buflen = sizeof(encoding);
//         if (query_headers( request, WINHTTP_QUERY_TRANSFER_ENCODING, NULL, encoding, &buflen, NULL ) &&
//             !strcmpiW( encoding, chunkedW ))
//         {
//             request->content_length = ~0u;
//             request->read_chunked = TRUE;
//             request->read_chunked_size = ~0u;
//             request->read_chunked_eof = FALSE;
//         }
//     }
//     request->content_read = 0;
//     return request->content_length;
// }
//
// static BOOL read_line( struct request *request, char *buffer, DWORD *len )
// {
//     int count, bytes_read, pos = 0;
//
//     for (;;)
//     {
//         char *eol = memchr( request->read_buf + request->read_pos, '\n', request->read_size );
//         if (eol)
//         {
//             count = eol - (request->read_buf + request->read_pos);
//             bytes_read = count + 1;
//         }
//         else count = bytes_read = request->read_size;
//
//         count = min( count, *len - pos );
//         memcpy( buffer + pos, request->read_buf + request->read_pos, count );
//         pos += count;
//         remove_data( request, bytes_read );
//         if (eol) break;
//
//         if (!read_more_data( request, -1, TRUE )) return FALSE;
//         if (!request->read_size)
//         {
//             *len = 0;
//             TRACE("returning empty string\n");
//             return FALSE;
//         }
//     }
//     if (pos < *len)
//     {
//         if (pos && buffer[pos - 1] == '\r') pos--;
//         *len = pos + 1;
//     }
//     buffer[*len - 1] = 0;
//     TRACE("returning %s\n", debugstr_a(buffer));
//     return TRUE;
// }
//
// #define MAX_REPLY_LEN   1460
// #define INITIAL_HEADER_BUFFER_LEN  512
//
// static BOOL read_reply( struct request *request )
// {
//     static const WCHAR crlf[] = {'\r','\n',0};
//
//     char buffer[MAX_REPLY_LEN];
//     DWORD buflen, len, offset, crlf_len = 2; /* strlenW(crlf) */
//     char *status_code, *status_text;
//     WCHAR *versionW, *status_textW, *raw_headers;
//     WCHAR status_codeW[4]; /* sizeof("nnn") */
//
//     if (!request->netconn) return FALSE;
//
//     do
//     {
//         buflen = MAX_REPLY_LEN;
//         if (!read_line( request, buffer, &buflen )) return FALSE;
//
//         /* first line should look like 'HTTP/1.x nnn OK' where nnn is the status code */
//         if (!(status_code = strchr( buffer, ' ' ))) return FALSE;
//         status_code++;
//         if (!(status_text = strchr( status_code, ' ' ))) return FALSE;
//         if ((len = status_text - status_code) != sizeof("nnn") - 1) return FALSE;
//         status_text++;
//
//         TRACE("version [%s] status code [%s] status text [%s]\n",
//               debugstr_an(buffer, status_code - buffer - 1),
//               debugstr_an(status_code, len),
//               debugstr_a(status_text));
//
//     } while (!memcmp( status_code, "100", len )); /* ignore "100 Continue" responses */
//
//     /*  we rely on the fact that the protocol is ascii */
//     MultiByteToWideChar( CP_ACP, 0, status_code, len, status_codeW, len );
//     status_codeW[len] = 0;
//     if (!(process_header( request, attr_status, status_codeW,
//                           WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE, FALSE )))
//         return FALSE;
//
//     len = status_code - buffer;
//     if (!(versionW = heap_alloc( len * sizeof(WCHAR) ))) return FALSE;
//     MultiByteToWideChar( CP_ACP, 0, buffer, len - 1, versionW, len -1 );
//     versionW[len - 1] = 0;
//
//     heap_free( request->version );
//     request->version = versionW;
//
//     len = buflen - (status_text - buffer);
//     if (!(status_textW = heap_alloc( len * sizeof(WCHAR) ))) return FALSE;
//     MultiByteToWideChar( CP_ACP, 0, status_text, len, status_textW, len );
//
//     heap_free( request->status_text );
//     request->status_text = status_textW;
//
//     len = max( buflen + crlf_len, INITIAL_HEADER_BUFFER_LEN );
//     if (!(raw_headers = heap_alloc( len * sizeof(WCHAR) ))) return FALSE;
//     MultiByteToWideChar( CP_ACP, 0, buffer, buflen, raw_headers, buflen );
//     memcpy( raw_headers + buflen - 1, crlf, sizeof(crlf) );
//
//     heap_free( request->raw_headers );
//     request->raw_headers = raw_headers;
//
//     offset = buflen + crlf_len - 1;
//     for (;;)
//     {
//         struct header *header;
//
//         buflen = MAX_REPLY_LEN;
//         if (!read_line( request, buffer, &buflen )) return TRUE;
//         if (!*buffer) buflen = 1;
//
//         while (len - offset < buflen + crlf_len)
//         {
//             WCHAR *tmp;
//             len *= 2;
//             if (!(tmp = heap_realloc( raw_headers, len * sizeof(WCHAR) ))) return FALSE;
//             request->raw_headers = raw_headers = tmp;
//         }
//         if (!*buffer)
//         {
//             memcpy( raw_headers + offset, crlf, sizeof(crlf) );
//             break;
//         }
//         MultiByteToWideChar( CP_ACP, 0, buffer, buflen, raw_headers + offset, buflen );
//
//         if (!(header = parse_header( raw_headers + offset ))) break;
//         if (!(process_header( request, header->field, header->value, WINHTTP_ADDREQ_FLAG_ADD, FALSE )))
//         {
//             free_header( header );
//             break;
//         }
//         free_header( header );
//         memcpy( raw_headers + offset + buflen - 1, crlf, sizeof(crlf) );
//         offset += buflen + crlf_len - 1;
//     }
//
//     TRACE("raw headers: %s\n", debugstr_w(raw_headers));
//     return TRUE;
// }
//
// static void record_cookies( struct request *request )
// {
//     unsigned int i;
//
//     for (i = 0; i < request->num_headers; i++)
//     {
//         struct header *set_cookie = &request->headers[i];
//         if (!strcmpiW( set_cookie->field, attr_set_cookie ) && !set_cookie->is_request)
//         {
//             set_cookies( request, set_cookie->value );
//         }
//     }
// }
//
// static WCHAR *get_redirect_url( struct request *request, DWORD *len )
// {
//     DWORD size;
//     WCHAR *ret;
//
//     query_headers( request, WINHTTP_QUERY_LOCATION, NULL, NULL, &size, NULL );
//     if (GetLastError() != ERROR_INSUFFICIENT_BUFFER) return NULL;
//     if (!(ret = heap_alloc( size ))) return NULL;
//     *len = size / sizeof(WCHAR) - 1;
//     if (query_headers( request, WINHTTP_QUERY_LOCATION, NULL, ret, &size, NULL )) return ret;
//     heap_free( ret );
//     return NULL;
// }
//
// static BOOL handle_redirect( struct request *request, DWORD status )
// {
//     BOOL ret = FALSE;
//     DWORD len, len_loc;
//     URL_COMPONENTS uc;
//     struct connect *connect = request->connect;
//     INTERNET_PORT port;
//     WCHAR *hostname = NULL, *location;
//     int index;
//
//     if (!(location = get_redirect_url( request, &len_loc ))) return FALSE;
//
//     memset( &uc, 0, sizeof(uc) );
//     uc.dwStructSize = sizeof(uc);
//     uc.dwSchemeLength = uc.dwHostNameLength = uc.dwUrlPathLength = uc.dwExtraInfoLength = ~0u;
//
//     if (!WinHttpCrackUrl( location, len_loc, 0, &uc )) /* assume relative redirect */
//     {
//         WCHAR *path, *p;
//
//         if (location[0] == '/')
//         {
//             if (!(path = heap_alloc( (len_loc + 1) * sizeof(WCHAR) ))) goto end;
//             memcpy( path, location, len_loc * sizeof(WCHAR) );
//             path[len_loc] = 0;
//         }
//         else
//         {
//             if ((p = strrchrW( request->path, '/' ))) *p = 0;
//             len = strlenW( request->path ) + 1 + len_loc;
//             if (!(path = heap_alloc( (len + 1) * sizeof(WCHAR) ))) goto end;
//             strcpyW( path, request->path );
//             strcatW( path, slashW );
//             memcpy( path + strlenW(path), location, len_loc * sizeof(WCHAR) );
//             path[len_loc] = 0;
//         }
//         heap_free( request->path );
//         request->path = path;
//
//         send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_REDIRECT, location, len_loc + 1 );
//     }
//     else
//     {
//         if (uc.nScheme == INTERNET_SCHEME_HTTP && request->hdr.flags & WINHTTP_FLAG_SECURE)
//         {
//             if (request->hdr.redirect_policy == WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP) goto end;
//             TRACE("redirect from secure page to non-secure page\n");
//             request->hdr.flags &= ~WINHTTP_FLAG_SECURE;
//         }
//         else if (uc.nScheme == INTERNET_SCHEME_HTTPS && !(request->hdr.flags & WINHTTP_FLAG_SECURE))
//         {
//             TRACE("redirect from non-secure page to secure page\n");
//             request->hdr.flags |= WINHTTP_FLAG_SECURE;
//         }
//
//         send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_REDIRECT, location, len_loc + 1 );
//
//         len = uc.dwHostNameLength;
//         if (!(hostname = heap_alloc( (len + 1) * sizeof(WCHAR) ))) goto end;
//         memcpy( hostname, uc.lpszHostName, len * sizeof(WCHAR) );
//         hostname[len] = 0;
//
//         port = uc.nPort ? uc.nPort : (uc.nScheme == INTERNET_SCHEME_HTTPS ? 443 : 80);
//         if (strcmpiW( connect->hostname, hostname ) || connect->serverport != port)
//         {
//             heap_free( connect->hostname );
//             connect->hostname = hostname;
//             connect->hostport = port;
//             if (!(ret = set_server_for_hostname( connect, hostname, port ))) goto end;
//
//             netconn_close( request->netconn );
//             request->netconn = NULL;
//             request->content_length = request->content_read = 0;
//             request->read_pos = request->read_size = 0;
//             request->read_chunked = request->read_chunked_eof = FALSE;
//         }
//         else heap_free( hostname );
//
//         if (!(ret = add_host_header( request, WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE ))) goto end;
//         if (!(ret = open_connection( request ))) goto end;
//
//         heap_free( request->path );
//         request->path = NULL;
//         if (uc.dwUrlPathLength)
//         {
//             len = uc.dwUrlPathLength + uc.dwExtraInfoLength;
//             if (!(request->path = heap_alloc( (len + 1) * sizeof(WCHAR) ))) goto end;
//             memcpy( request->path, uc.lpszUrlPath, (len + 1) * sizeof(WCHAR) );
//             request->path[len] = 0;
//         }
//         else request->path = strdupW( slashW );
//     }
//
//     /* remove content-type/length headers */
//     if ((index = get_header_index( request, attr_content_type, 0, TRUE )) >= 0) delete_header( request, index );
//     if ((index = get_header_index( request, attr_content_length, 0, TRUE )) >= 0 ) delete_header( request, index );
//
//     if (status != HTTP_STATUS_REDIRECT_KEEP_VERB && !strcmpW( request->verb, postW ))
//     {
//         heap_free( request->verb );
//         request->verb = strdupW( getW );
//         request->optional = NULL;
//         request->optional_len = 0;
//     }
//     ret = TRUE;
//
// end:
//     heap_free( location );
//     return ret;
// }
//
// static BOOL is_passport_request( struct request *request )
// {
//     static const WCHAR passportW[] = {'P','a','s','s','p','o','r','t','1','.','4'};
//     WCHAR buf[1024];
//     DWORD len = ARRAY_SIZE(buf);
//
//     if (!(request->connect->session->passport_flags & WINHTTP_ENABLE_PASSPORT_AUTH) ||
//         !query_headers( request, WINHTTP_QUERY_WWW_AUTHENTICATE, NULL, buf, &len, NULL )) return FALSE;
//
//     if (!strncmpiW( buf, passportW, ARRAY_SIZE(passportW) ) &&
//         (buf[ARRAY_SIZE(passportW)] == ' ' || !buf[ARRAY_SIZE(passportW)])) return TRUE;
//
//     return FALSE;
// }
//
// static BOOL handle_passport_redirect( struct request *request )
// {
//     static const WCHAR status401W[] = {'4','0','1',0};
//     DWORD flags = WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE;
//     int i, len = strlenW( request->raw_headers );
//     WCHAR *p = request->raw_headers;
//
//     if (!process_header( request, attr_status, status401W, flags, FALSE )) return FALSE;
//
//     for (i = 0; i < len; i++)
//     {
//         if (i <= len - 3 && p[i] == '3' && p[i + 1] == '0' && p[i + 2] == '2')
//         {
//             p[i] = '4';
//             p[i + 2] = '1';
//             break;
//         }
//     }
//     return TRUE;
// }
//
// static BOOL receive_response( struct request *request, BOOL async )
// {
//     BOOL ret;
//     DWORD size, query, status;
//
//     if (!request->netconn)
//     {
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_STATE );
//         return FALSE;
//     }
//
//     netconn_set_timeout( request->netconn, FALSE, request->receive_response_timeout );
//     for (;;)
//     {
//         if (!(ret = read_reply( request )))
//         {
//             SetLastError( ERROR_WINHTTP_INVALID_SERVER_RESPONSE );
//             break;
//         }
//         size = sizeof(DWORD);
//         query = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
//         if (!(ret = query_headers( request, query, NULL, &status, &size, NULL ))) break;
//
//         set_content_length( request, status );
//
//         if (!(request->hdr.disable_flags & WINHTTP_DISABLE_COOKIES)) record_cookies( request );
//
//         if (status == HTTP_STATUS_REDIRECT && is_passport_request( request ))
//         {
//             ret = handle_passport_redirect( request );
//         }
//         else if (status == HTTP_STATUS_MOVED || status == HTTP_STATUS_REDIRECT || status == HTTP_STATUS_REDIRECT_KEEP_VERB)
//         {
//             if (request->hdr.disable_flags & WINHTTP_DISABLE_REDIRECTS ||
//                 request->hdr.redirect_policy == WINHTTP_OPTION_REDIRECT_POLICY_NEVER) break;
//
//             if (!(ret = handle_redirect( request, status ))) break;
//
//             /* recurse synchronously */
//             if ((ret = send_request( request, NULL, 0, request->optional, request->optional_len, 0, 0, FALSE ))) continue;
//         }
//         else if (status == HTTP_STATUS_DENIED || status == HTTP_STATUS_PROXY_AUTH_REQ)
//         {
//             if (request->hdr.disable_flags & WINHTTP_DISABLE_AUTHENTICATION) break;
//
//             if (!handle_authorization( request, status )) break;
//
//             /* recurse synchronously */
//             if ((ret = send_request( request, NULL, 0, request->optional, request->optional_len, 0, 0, FALSE ))) continue;
//         }
//         break;
//     }
//
//     netconn_set_timeout( request->netconn, FALSE, request->receive_timeout );
//     if (request->content_length) ret = refill_buffer( request, FALSE );
//
//     if (async)
//     {
//         if (ret) send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE, NULL, 0 );
//         else
//         {
//             WINHTTP_ASYNC_RESULT result;
//             result.dwResult = API_RECEIVE_RESPONSE;
//             result.dwError  = GetLastError();
//             send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_REQUEST_ERROR, &result, sizeof(result) );
//         }
//     }
//     return ret;
// }
//
// static void task_receive_response( struct task_header *task )
// {
//     struct receive_response *r = (struct receive_response *)task;
//     receive_response( r->hdr.request, TRUE );
// }
//
// /***********************************************************************
//  *          WinHttpReceiveResponse (winhttp.@)
//  */
// BOOL WINAPI WinHttpReceiveResponse( HINTERNET hrequest, LPVOID reserved )
// {
//     BOOL ret;
//     struct request *request;
//
//     TRACE("%p, %p\n", hrequest, reserved);
//
//     if (!(request = (struct request *)grab_object( hrequest )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE;
//     }
//     if (request->hdr.type != WINHTTP_HANDLE_TYPE_REQUEST)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE;
//     }
//
//     if (request->connect->hdr.flags & WINHTTP_FLAG_ASYNC)
//     {
//         struct receive_response *r;
//
//         if (!(r = heap_alloc( sizeof(struct receive_response) ))) return FALSE;
//         r->hdr.request = request;
//         r->hdr.proc    = task_receive_response;
//
//         addref_object( &request->hdr );
//         ret = queue_task( (struct task_header *)r );
//     }
//     else
//         ret = receive_response( request, FALSE );
//
//     release_object( &request->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static BOOL query_data_available( struct request *request, DWORD *available, BOOL async )
// {
//     DWORD count = 0;
//     BOOL ret = TRUE;
//
//     if (end_of_read_data( request )) goto done;
//
//     count = get_available_data( request );
//     if (!request->read_chunked && request->netconn) count += netconn_query_data_available( request->netconn );
//     if (!count)
//     {
//         if (!(ret = refill_buffer( request, async ))) goto done;
//         count = get_available_data( request );
//         if (!request->read_chunked && request->netconn) count += netconn_query_data_available( request->netconn );
//     }
//
// done:
//     TRACE("%u bytes available\n", count);
//     if (async)
//     {
//         if (ret) send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE, &count, sizeof(count) );
//         else
//         {
//             WINHTTP_ASYNC_RESULT result;
//             result.dwResult = API_QUERY_DATA_AVAILABLE;
//             result.dwError  = GetLastError();
//             send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_REQUEST_ERROR, &result, sizeof(result) );
//         }
//     }
//
//     if (ret && available) *available = count;
//     return ret;
// }
//
// static void task_query_data_available( struct task_header *task )
// {
//     struct query_data *q = (struct query_data *)task;
//     query_data_available( q->hdr.request, q->available, TRUE );
// }
//
// /***********************************************************************
//  *          WinHttpQueryDataAvailable (winhttp.@)
//  */
// BOOL WINAPI WinHttpQueryDataAvailable( HINTERNET hrequest, LPDWORD available )
// {
//     BOOL ret;
//     struct request *request;
//
//     TRACE("%p, %p\n", hrequest, available);
//
//     if (!(request = (struct request *)grab_object( hrequest )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE;
//     }
//     if (request->hdr.type != WINHTTP_HANDLE_TYPE_REQUEST)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE;
//     }
//
//     if (request->connect->hdr.flags & WINHTTP_FLAG_ASYNC)
//     {
//         struct query_data *q;
//
//         if (!(q = heap_alloc( sizeof(struct query_data) ))) return FALSE;
//         q->hdr.request = request;
//         q->hdr.proc    = task_query_data_available;
//         q->available   = available;
//
//         addref_object( &request->hdr );
//         ret = queue_task( (struct task_header *)q );
//     }
//     else
//         ret = query_data_available( request, available, FALSE );
//
//     release_object( &request->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static void task_read_data( struct task_header *task )
// {
//     struct read_data *r = (struct read_data *)task;
//     read_data( r->hdr.request, r->buffer, r->to_read, r->read, TRUE );
// }
//
// /***********************************************************************
//  *          WinHttpReadData (winhttp.@)
//  */
// BOOL WINAPI WinHttpReadData( HINTERNET hrequest, LPVOID buffer, DWORD to_read, LPDWORD read )
// {
//     BOOL ret;
//     struct request *request;
//
//     TRACE("%p, %p, %d, %p\n", hrequest, buffer, to_read, read);
//
//     if (!(request = (struct request *)grab_object( hrequest )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE;
//     }
//     if (request->hdr.type != WINHTTP_HANDLE_TYPE_REQUEST)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE;
//     }
//
//     if (request->connect->hdr.flags & WINHTTP_FLAG_ASYNC)
//     {
//         struct read_data *r;
//
//         if (!(r = heap_alloc( sizeof(struct read_data) ))) return FALSE;
//         r->hdr.request = request;
//         r->hdr.proc    = task_read_data;
//         r->buffer      = buffer;
//         r->to_read     = to_read;
//         r->read        = read;
//
//         addref_object( &request->hdr );
//         ret = queue_task( (struct task_header *)r );
//     }
//     else
//         ret = read_data( request, buffer, to_read, read, FALSE );
//
//     release_object( &request->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// static BOOL write_data( struct request *request, const void *buffer, DWORD to_write, DWORD *written, BOOL async )
// {
//     BOOL ret;
//     int num_bytes;
//
//     ret = netconn_send( request->netconn, buffer, to_write, &num_bytes );
//
//     if (async)
//     {
//         if (ret) send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_WRITE_COMPLETE, &num_bytes, sizeof(num_bytes) );
//         else
//         {
//             WINHTTP_ASYNC_RESULT result;
//             result.dwResult = API_WRITE_DATA;
//             result.dwError  = GetLastError();
//             send_callback( &request->hdr, WINHTTP_CALLBACK_STATUS_REQUEST_ERROR, &result, sizeof(result) );
//         }
//     }
//     if (ret && written) *written = num_bytes;
//     return ret;
// }
//
// static void task_write_data( struct task_header *task )
// {
//     struct write_data *w = (struct write_data *)task;
//     write_data( w->hdr.request, w->buffer, w->to_write, w->written, TRUE );
// }
//
// /***********************************************************************
//  *          WinHttpWriteData (winhttp.@)
//  */
// BOOL WINAPI WinHttpWriteData( HINTERNET hrequest, LPCVOID buffer, DWORD to_write, LPDWORD written )
// {
//     BOOL ret;
//     struct request *request;
//
//     TRACE("%p, %p, %d, %p\n", hrequest, buffer, to_write, written);
//
//     if (!(request = (struct request *)grab_object( hrequest )))
//     {
//         SetLastError( ERROR_INVALID_HANDLE );
//         return FALSE;
//     }
//     if (request->hdr.type != WINHTTP_HANDLE_TYPE_REQUEST)
//     {
//         release_object( &request->hdr );
//         SetLastError( ERROR_WINHTTP_INCORRECT_HANDLE_TYPE );
//         return FALSE;
//     }
//
//     if (request->connect->hdr.flags & WINHTTP_FLAG_ASYNC)
//     {
//         struct write_data *w;
//
//         if (!(w = heap_alloc( sizeof(struct write_data) ))) return FALSE;
//         w->hdr.request = request;
//         w->hdr.proc    = task_write_data;
//         w->buffer      = buffer;
//         w->to_write    = to_write;
//         w->written     = written;
//
//         addref_object( &request->hdr );
//         ret = queue_task( (struct task_header *)w );
//     }
//     else
//         ret = write_data( request, buffer, to_write, written, FALSE );
//
//     release_object( &request->hdr );
//     if (ret) SetLastError( ERROR_SUCCESS );
//     return ret;
// }
//
// enum request_state
// {
//     REQUEST_STATE_INITIALIZED,
//     REQUEST_STATE_CANCELLED,
//     REQUEST_STATE_OPEN,
//     REQUEST_STATE_SENT,
//     REQUEST_STATE_RESPONSE_RECEIVED
// };
//
// struct winhttp_request
// {
//     IWinHttpRequest IWinHttpRequest_iface;
//     LONG refs;
//     CRITICAL_SECTION cs;
//     enum request_state state;
//     HINTERNET hsession;
//     HINTERNET hconnect;
//     HINTERNET hrequest;
//     VARIANT data;
//     WCHAR *verb;
//     HANDLE thread;
//     HANDLE wait;
//     HANDLE cancel;
//     char *buffer;
//     DWORD offset;
//     DWORD bytes_available;
//     DWORD bytes_read;
//     DWORD error;
//     DWORD logon_policy;
//     DWORD disable_feature;
//     LONG resolve_timeout;
//     LONG connect_timeout;
//     LONG send_timeout;
//     LONG receive_timeout;
//     WINHTTP_PROXY_INFO proxy;
//     BOOL async;
//     UINT url_codepage;
// };
//
// static inline struct winhttp_request *impl_from_IWinHttpRequest( IWinHttpRequest *iface )
// {
//     return CONTAINING_RECORD( iface, struct winhttp_request, IWinHttpRequest_iface );
// }
//
// static ULONG WINAPI winhttp_request_AddRef(
//     IWinHttpRequest *iface )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     return InterlockedIncrement( &request->refs );
// }
//
// /* critical section must be held */
// static void cancel_request( struct winhttp_request *request )
// {
//     if (request->state <= REQUEST_STATE_CANCELLED) return;
//
//     SetEvent( request->cancel );
//     LeaveCriticalSection( &request->cs );
//     WaitForSingleObject( request->thread, INFINITE );
//     EnterCriticalSection( &request->cs );
//
//     request->state = REQUEST_STATE_CANCELLED;
//
//     CloseHandle( request->thread );
//     request->thread = NULL;
// }
//
// /* critical section must be held */
// static void free_request( struct winhttp_request *request )
// {
//     if (request->state < REQUEST_STATE_INITIALIZED) return;
//     WinHttpCloseHandle( request->hrequest );
//     WinHttpCloseHandle( request->hconnect );
//     WinHttpCloseHandle( request->hsession );
//     CloseHandle( request->thread );
//     CloseHandle( request->wait );
//     CloseHandle( request->cancel );
//     heap_free( (WCHAR *)request->proxy.lpszProxy );
//     heap_free( (WCHAR *)request->proxy.lpszProxyBypass );
//     heap_free( request->buffer );
//     heap_free( request->verb );
//     VariantClear( &request->data );
// }
//
// static ULONG WINAPI winhttp_request_Release(
//     IWinHttpRequest *iface )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     LONG refs = InterlockedDecrement( &request->refs );
//     if (!refs)
//     {
//         TRACE("destroying %p\n", request);
//
//         EnterCriticalSection( &request->cs );
//         cancel_request( request );
//         free_request( request );
//         LeaveCriticalSection( &request->cs );
//         request->cs.DebugInfo->Spare[0] = 0;
//         DeleteCriticalSection( &request->cs );
//         heap_free( request );
//     }
//     return refs;
// }
//
// static HRESULT WINAPI winhttp_request_QueryInterface(
//     IWinHttpRequest *iface,
//     REFIID riid,
//     void **obj )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//
//     TRACE("%p, %s, %p\n", request, debugstr_guid(riid), obj );
//
//     if (IsEqualGUID( riid, &IID_IWinHttpRequest ) ||
//         IsEqualGUID( riid, &IID_IDispatch ) ||
//         IsEqualGUID( riid, &IID_IUnknown ))
//     {
//         *obj = iface;
//     }
//     else
//     {
//         FIXME("interface %s not implemented\n", debugstr_guid(riid));
//         return E_NOINTERFACE;
//     }
//     IWinHttpRequest_AddRef( iface );
//     return S_OK;
// }
//
// static HRESULT WINAPI winhttp_request_GetTypeInfoCount(
//     IWinHttpRequest *iface,
//     UINT *count )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//
//     TRACE("%p, %p\n", request, count);
//     *count = 1;
//     return S_OK;
// }
//
// enum type_id
// {
//     IWinHttpRequest_tid,
//     last_tid
// };
//
// static ITypeLib *winhttp_typelib;
// static ITypeInfo *winhttp_typeinfo[last_tid];
//
// static REFIID winhttp_tid_id[] =
// {
//     &IID_IWinHttpRequest
// };
//
// static HRESULT get_typeinfo( enum type_id tid, ITypeInfo **ret )
// {
//     HRESULT hr;
//
//     if (!winhttp_typelib)
//     {
//         ITypeLib *typelib;
//
//         hr = LoadRegTypeLib( &LIBID_WinHttp, 5, 1, LOCALE_SYSTEM_DEFAULT, &typelib );
//         if (FAILED(hr))
//         {
//             ERR("LoadRegTypeLib failed: %08x\n", hr);
//             return hr;
//         }
//         if (InterlockedCompareExchangePointer( (void **)&winhttp_typelib, typelib, NULL ))
//             ITypeLib_Release( typelib );
//     }
//     if (!winhttp_typeinfo[tid])
//     {
//         ITypeInfo *typeinfo;
//
//         hr = ITypeLib_GetTypeInfoOfGuid( winhttp_typelib, winhttp_tid_id[tid], &typeinfo );
//         if (FAILED(hr))
//         {
//             ERR("GetTypeInfoOfGuid(%s) failed: %08x\n", debugstr_guid(winhttp_tid_id[tid]), hr);
//             return hr;
//         }
//         if (InterlockedCompareExchangePointer( (void **)(winhttp_typeinfo + tid), typeinfo, NULL ))
//             ITypeInfo_Release( typeinfo );
//     }
//     *ret = winhttp_typeinfo[tid];
//     ITypeInfo_AddRef(winhttp_typeinfo[tid]);
//     return S_OK;
// }
//
// void release_typelib(void)
// {
//     unsigned i;
//
//     for (i = 0; i < ARRAY_SIZE(winhttp_typeinfo); i++)
//         if (winhttp_typeinfo[i])
//             ITypeInfo_Release(winhttp_typeinfo[i]);
//
//     if (winhttp_typelib)
//         ITypeLib_Release(winhttp_typelib);
// }
//
// static HRESULT WINAPI winhttp_request_GetTypeInfo(
//     IWinHttpRequest *iface,
//     UINT index,
//     LCID lcid,
//     ITypeInfo **info )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     TRACE("%p, %u, %u, %p\n", request, index, lcid, info);
//
//     return get_typeinfo( IWinHttpRequest_tid, info );
// }
//
// static HRESULT WINAPI winhttp_request_GetIDsOfNames(
//     IWinHttpRequest *iface,
//     REFIID riid,
//     LPOLESTR *names,
//     UINT count,
//     LCID lcid,
//     DISPID *dispid )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     ITypeInfo *typeinfo;
//     HRESULT hr;
//
//     TRACE("%p, %s, %p, %u, %u, %p\n", request, debugstr_guid(riid), names, count, lcid, dispid);
//
//     if (!names || !count || !dispid) return E_INVALIDARG;
//
//     hr = get_typeinfo( IWinHttpRequest_tid, &typeinfo );
//     if (SUCCEEDED(hr))
//     {
//         hr = ITypeInfo_GetIDsOfNames( typeinfo, names, count, dispid );
//         ITypeInfo_Release( typeinfo );
//     }
//     return hr;
// }
//
// static HRESULT WINAPI winhttp_request_Invoke(
//     IWinHttpRequest *iface,
//     DISPID member,
//     REFIID riid,
//     LCID lcid,
//     WORD flags,
//     DISPPARAMS *params,
//     VARIANT *result,
//     EXCEPINFO *excep_info,
//     UINT *arg_err )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     ITypeInfo *typeinfo;
//     HRESULT hr;
//
//     TRACE("%p, %d, %s, %d, %d, %p, %p, %p, %p\n", request, member, debugstr_guid(riid),
//           lcid, flags, params, result, excep_info, arg_err);
//
//     if (!IsEqualIID( riid, &IID_NULL )) return DISP_E_UNKNOWNINTERFACE;
//
//     if (member == DISPID_HTTPREQUEST_OPTION)
//     {
//         VARIANT ret_value, option;
//         UINT err_pos;
//
//         if (!result) result = &ret_value;
//         if (!arg_err) arg_err = &err_pos;
//
//         VariantInit( &option );
//         VariantInit( result );
//
//         if (!flags) return S_OK;
//
//         if (flags == DISPATCH_PROPERTYPUT)
//         {
//             hr = DispGetParam( params, 0, VT_I4, &option, arg_err );
//             if (FAILED(hr)) return hr;
//
//             hr = IWinHttpRequest_put_Option( &request->IWinHttpRequest_iface, V_I4( &option ), params->rgvarg[0] );
//             if (FAILED(hr))
//                 WARN("put_Option(%d) failed: %x\n", V_I4( &option ), hr);
//             return hr;
//         }
//         else if (flags & (DISPATCH_PROPERTYGET | DISPATCH_METHOD))
//         {
//             hr = DispGetParam( params, 0, VT_I4, &option, arg_err );
//             if (FAILED(hr)) return hr;
//
//             hr = IWinHttpRequest_get_Option( &request->IWinHttpRequest_iface, V_I4( &option ), result );
//             if (FAILED(hr))
//                 WARN("get_Option(%d) failed: %x\n", V_I4( &option ), hr);
//             return hr;
//         }
//
//         FIXME("unsupported flags %x\n", flags);
//         return E_NOTIMPL;
//     }
//
//     /* fallback to standard implementation */
//
//     hr = get_typeinfo( IWinHttpRequest_tid, &typeinfo );
//     if (SUCCEEDED(hr))
//     {
//         hr = ITypeInfo_Invoke( typeinfo, &request->IWinHttpRequest_iface, member, flags,
//                                params, result, excep_info, arg_err );
//         ITypeInfo_Release( typeinfo );
//     }
//     return hr;
// }
//
// static HRESULT WINAPI winhttp_request_SetProxy(
//     IWinHttpRequest *iface,
//     HTTPREQUEST_PROXY_SETTING proxy_setting,
//     VARIANT proxy_server,
//     VARIANT bypass_list )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     DWORD err = ERROR_SUCCESS;
//
//     TRACE("%p, %u, %s, %s\n", request, proxy_setting, debugstr_variant(&proxy_server),
//           debugstr_variant(&bypass_list));
//
//     EnterCriticalSection( &request->cs );
//     switch (proxy_setting)
//     {
//     case HTTPREQUEST_PROXYSETTING_DEFAULT:
//         request->proxy.dwAccessType = WINHTTP_ACCESS_TYPE_DEFAULT_PROXY;
//         heap_free( (WCHAR *)request->proxy.lpszProxy );
//         heap_free( (WCHAR *)request->proxy.lpszProxyBypass );
//         request->proxy.lpszProxy = NULL;
//         request->proxy.lpszProxyBypass = NULL;
//         break;
//
//     case HTTPREQUEST_PROXYSETTING_DIRECT:
//         request->proxy.dwAccessType = WINHTTP_ACCESS_TYPE_NO_PROXY;
//         heap_free( (WCHAR *)request->proxy.lpszProxy );
//         heap_free( (WCHAR *)request->proxy.lpszProxyBypass );
//         request->proxy.lpszProxy = NULL;
//         request->proxy.lpszProxyBypass = NULL;
//         break;
//
//     case HTTPREQUEST_PROXYSETTING_PROXY:
//         request->proxy.dwAccessType = WINHTTP_ACCESS_TYPE_NAMED_PROXY;
//         if (V_VT( &proxy_server ) == VT_BSTR)
//         {
//             heap_free( (WCHAR *)request->proxy.lpszProxy );
//             request->proxy.lpszProxy = strdupW( V_BSTR( &proxy_server ) );
//         }
//         if (V_VT( &bypass_list ) == VT_BSTR)
//         {
//             heap_free( (WCHAR *)request->proxy.lpszProxyBypass );
//             request->proxy.lpszProxyBypass = strdupW( V_BSTR( &bypass_list ) );
//         }
//         break;
//
//     default:
//         err = ERROR_INVALID_PARAMETER;
//         break;
//     }
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static HRESULT WINAPI winhttp_request_SetCredentials(
//     IWinHttpRequest *iface,
//     BSTR username,
//     BSTR password,
//     HTTPREQUEST_SETCREDENTIALS_FLAGS flags )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     DWORD target, scheme = WINHTTP_AUTH_SCHEME_BASIC; /* FIXME: query supported schemes */
//     DWORD err = ERROR_SUCCESS;
//
//     TRACE("%p, %s, %p, 0x%08x\n", request, debugstr_w(username), password, flags);
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_OPEN)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_OPEN;
//         goto done;
//     }
//     switch (flags)
//     {
//     case HTTPREQUEST_SETCREDENTIALS_FOR_SERVER:
//         target = WINHTTP_AUTH_TARGET_SERVER;
//         break;
//     case HTTPREQUEST_SETCREDENTIALS_FOR_PROXY:
//         target = WINHTTP_AUTH_TARGET_PROXY;
//         break;
//     default:
//         err = ERROR_INVALID_PARAMETER;
//         goto done;
//     }
//     if (!WinHttpSetCredentials( request->hrequest, target, scheme, username, password, NULL ))
//     {
//         err = GetLastError();
//     }
// done:
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static void initialize_request( struct winhttp_request *request )
// {
//     request->wait   = CreateEventW( NULL, FALSE, FALSE, NULL );
//     request->cancel = CreateEventW( NULL, FALSE, FALSE, NULL );
//     request->connect_timeout = 60000;
//     request->send_timeout    = 30000;
//     request->receive_timeout = 30000;
//     request->url_codepage = CP_UTF8;
//     VariantInit( &request->data );
//     request->state = REQUEST_STATE_INITIALIZED;
// }
//
// static void reset_request( struct winhttp_request *request )
// {
//     cancel_request( request );
//     WinHttpCloseHandle( request->hrequest );
//     request->hrequest = NULL;
//     WinHttpCloseHandle( request->hconnect );
//     request->hconnect = NULL;
//     heap_free( request->buffer );
//     request->buffer   = NULL;
//     heap_free( request->verb );
//     request->verb     = NULL;
//     request->offset   = 0;
//     request->bytes_available = 0;
//     request->bytes_read = 0;
//     request->error    = ERROR_SUCCESS;
//     request->logon_policy = 0;
//     request->disable_feature = 0;
//     request->async    = FALSE;
//     request->connect_timeout = 60000;
//     request->send_timeout    = 30000;
//     request->receive_timeout = 30000;
//     request->url_codepage = CP_UTF8;
//     heap_free( request->proxy.lpszProxy );
//     request->proxy.lpszProxy = NULL;
//     heap_free( request->proxy.lpszProxyBypass );
//     request->proxy.lpszProxyBypass = NULL;
//     VariantClear( &request->data );
//     request->state = REQUEST_STATE_INITIALIZED;
// }
//
// static HRESULT WINAPI winhttp_request_Open(
//     IWinHttpRequest *iface,
//     BSTR method,
//     BSTR url,
//     VARIANT async )
// {
//     static const WCHAR typeW[] = {'*','/','*',0};
//     static const WCHAR *acceptW[] = {typeW, NULL};
//     static const WCHAR httpsW[] = {'h','t','t','p','s'};
//     static const WCHAR user_agentW[] = {
//         'M','o','z','i','l','l','a','/','4','.','0',' ','(','c','o','m','p','a','t','i','b','l','e',';',' ',
//         'W','i','n','3','2',';',' ','W','i','n','H','t','t','p','.','W','i','n','H','t','t','p',
//         'R','e','q','u','e','s','t','.','5',')',0};
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     URL_COMPONENTS uc;
//     WCHAR *hostname, *path = NULL, *verb = NULL;
//     DWORD err = ERROR_OUTOFMEMORY, len, flags = 0;
//
//     TRACE("%p, %s, %s, %s\n", request, debugstr_w(method), debugstr_w(url),
//           debugstr_variant(&async));
//
//     if (!method || !url) return E_INVALIDARG;
//
//     memset( &uc, 0, sizeof(uc) );
//     uc.dwStructSize = sizeof(uc);
//     uc.dwSchemeLength   = ~0u;
//     uc.dwHostNameLength = ~0u;
//     uc.dwUrlPathLength  = ~0u;
//     uc.dwExtraInfoLength = ~0u;
//     if (!WinHttpCrackUrl( url, 0, 0, &uc )) return HRESULT_FROM_WIN32( GetLastError() );
//
//     EnterCriticalSection( &request->cs );
//     reset_request( request );
//
//     if (!(hostname = heap_alloc( (uc.dwHostNameLength + 1) * sizeof(WCHAR) ))) goto error;
//     memcpy( hostname, uc.lpszHostName, uc.dwHostNameLength * sizeof(WCHAR) );
//     hostname[uc.dwHostNameLength] = 0;
//
//     if (!(path = heap_alloc( (uc.dwUrlPathLength + uc.dwExtraInfoLength + 1) * sizeof(WCHAR) ))) goto error;
//     memcpy( path, uc.lpszUrlPath, (uc.dwUrlPathLength + uc.dwExtraInfoLength) * sizeof(WCHAR) );
//     path[uc.dwUrlPathLength + uc.dwExtraInfoLength] = 0;
//
//     if (!(verb = strdupW( method ))) goto error;
//     if (SUCCEEDED( VariantChangeType( &async, &async, 0, VT_BOOL )) && V_BOOL( &async )) request->async = TRUE;
//     else request->async = FALSE;
//
//     if (!request->hsession)
//     {
//         if (!(request->hsession = WinHttpOpen( user_agentW, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, NULL, NULL,
//                                                WINHTTP_FLAG_ASYNC )))
//         {
//             err = GetLastError();
//             goto error;
//         }
//         if (!(request->hconnect = WinHttpConnect( request->hsession, hostname, uc.nPort, 0 )))
//         {
//             WinHttpCloseHandle( request->hsession );
//             request->hsession = NULL;
//             err = GetLastError();
//             goto error;
//         }
//     }
//     else if (!(request->hconnect = WinHttpConnect( request->hsession, hostname, uc.nPort, 0 )))
//     {
//         err = GetLastError();
//         goto error;
//     }
//
//     len = ARRAY_SIZE( httpsW );
//     if (uc.dwSchemeLength == len && !memcmp( uc.lpszScheme, httpsW, len * sizeof(WCHAR) ))
//     {
//         flags |= WINHTTP_FLAG_SECURE;
//     }
//     if (!(request->hrequest = WinHttpOpenRequest( request->hconnect, method, path, NULL, NULL, acceptW, flags )))
//     {
//         err = GetLastError();
//         goto error;
//     }
//     WinHttpSetOption( request->hrequest, WINHTTP_OPTION_CONTEXT_VALUE, &request, sizeof(request) );
//
//     request->state = REQUEST_STATE_OPEN;
//     request->verb = verb;
//     heap_free( hostname );
//     heap_free( path );
//     LeaveCriticalSection( &request->cs );
//     return S_OK;
//
// error:
//     WinHttpCloseHandle( request->hconnect );
//     request->hconnect = NULL;
//     heap_free( hostname );
//     heap_free( path );
//     heap_free( verb );
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static HRESULT WINAPI winhttp_request_SetRequestHeader(
//     IWinHttpRequest *iface,
//     BSTR header,
//     BSTR value )
// {
//     static const WCHAR fmtW[] = {'%','s',':',' ','%','s','\r','\n',0};
//     static const WCHAR emptyW[] = {0};
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     DWORD len, err = ERROR_SUCCESS;
//     WCHAR *str;
//
//     TRACE("%p, %s, %s\n", request, debugstr_w(header), debugstr_w(value));
//
//     if (!header) return E_INVALIDARG;
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_OPEN)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_OPEN;
//         goto done;
//     }
//     if (request->state >= REQUEST_STATE_SENT)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_AFTER_SEND;
//         goto done;
//     }
//     len = strlenW( header ) + 4;
//     if (value) len += strlenW( value );
//     if (!(str = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//     {
//         err = ERROR_OUTOFMEMORY;
//         goto done;
//     }
//     sprintfW( str, fmtW, header, value ? value : emptyW );
//     if (!WinHttpAddRequestHeaders( request->hrequest, str, len,
//                                    WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE ))
//     {
//         err = GetLastError();
//     }
//     heap_free( str );
//
// done:
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static HRESULT WINAPI winhttp_request_GetResponseHeader(
//     IWinHttpRequest *iface,
//     BSTR header,
//     BSTR *value )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     DWORD size, err = ERROR_SUCCESS;
//
//     TRACE("%p, %p\n", request, header);
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_SENT)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND;
//         goto done;
//     }
//     if (!header || !value)
//     {
//         err = ERROR_INVALID_PARAMETER;
//         goto done;
//     }
//     size = 0;
//     if (!WinHttpQueryHeaders( request->hrequest, WINHTTP_QUERY_CUSTOM, header, NULL, &size, NULL ))
//     {
//         err = GetLastError();
//         if (err != ERROR_INSUFFICIENT_BUFFER) goto done;
//     }
//     if (!(*value = SysAllocStringLen( NULL, size / sizeof(WCHAR) )))
//     {
//         err = ERROR_OUTOFMEMORY;
//         goto done;
//     }
//     err = ERROR_SUCCESS;
//     if (!WinHttpQueryHeaders( request->hrequest, WINHTTP_QUERY_CUSTOM, header, *value, &size, NULL ))
//     {
//         err = GetLastError();
//         SysFreeString( *value );
//     }
// done:
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static HRESULT WINAPI winhttp_request_GetAllResponseHeaders(
//     IWinHttpRequest *iface,
//     BSTR *headers )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     DWORD size, err = ERROR_SUCCESS;
//
//     TRACE("%p, %p\n", request, headers);
//
//     if (!headers) return E_INVALIDARG;
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_SENT)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND;
//         goto done;
//     }
//     size = 0;
//     if (!WinHttpQueryHeaders( request->hrequest, WINHTTP_QUERY_RAW_HEADERS_CRLF, NULL, NULL, &size, NULL ))
//     {
//         err = GetLastError();
//         if (err != ERROR_INSUFFICIENT_BUFFER) goto done;
//     }
//     if (!(*headers = SysAllocStringLen( NULL, size / sizeof(WCHAR) )))
//     {
//         err = ERROR_OUTOFMEMORY;
//         goto done;
//     }
//     err = ERROR_SUCCESS;
//     if (!WinHttpQueryHeaders( request->hrequest, WINHTTP_QUERY_RAW_HEADERS_CRLF, NULL, *headers, &size, NULL ))
//     {
//         err = GetLastError();
//         SysFreeString( *headers );
//     }
// done:
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static void __stdcall wait_status_callback( HINTERNET handle, DWORD_PTR context, DWORD status, LPVOID buffer, DWORD size )
// {
//     struct winhttp_request *request = (struct winhttp_request *)context;
//
//     switch (status)
//     {
//     case WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE:
//         request->bytes_available = *(DWORD *)buffer;
//         request->error = ERROR_SUCCESS;
//         break;
//     case WINHTTP_CALLBACK_STATUS_READ_COMPLETE:
//         request->bytes_read = size;
//         request->error = ERROR_SUCCESS;
//         break;
//     case WINHTTP_CALLBACK_STATUS_REQUEST_ERROR:
//     {
//         WINHTTP_ASYNC_RESULT *result = (WINHTTP_ASYNC_RESULT *)buffer;
//         request->error = result->dwError;
//         break;
//     }
//     default:
//         request->error = ERROR_SUCCESS;
//         break;
//     }
//     SetEvent( request->wait );
// }
//
// static void wait_set_status_callback( struct winhttp_request *request, DWORD status )
// {
//     status |= WINHTTP_CALLBACK_STATUS_REQUEST_ERROR;
//     WinHttpSetStatusCallback( request->hrequest, wait_status_callback, status, 0 );
// }
//
// static DWORD wait_for_completion( struct winhttp_request *request )
// {
//     HANDLE handles[2] = { request->wait, request->cancel };
//
//     switch (WaitForMultipleObjects( 2, handles, FALSE, INFINITE ))
//     {
//     case WAIT_OBJECT_0:
//         break;
//     case WAIT_OBJECT_0 + 1:
//         request->error = ERROR_CANCELLED;
//         break;
//     default:
//         request->error = GetLastError();
//         break;
//     }
//     return request->error;
// }
//
// static HRESULT request_receive( struct winhttp_request *request )
// {
//     DWORD err, size, buflen = 4096;
//
//     wait_set_status_callback( request, WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE );
//     if (!WinHttpReceiveResponse( request->hrequest, NULL ))
//     {
//         return HRESULT_FROM_WIN32( GetLastError() );
//     }
//     if ((err = wait_for_completion( request ))) return HRESULT_FROM_WIN32( err );
//     if (!strcmpW( request->verb, headW ))
//     {
//         request->state = REQUEST_STATE_RESPONSE_RECEIVED;
//         return S_OK;
//     }
//     if (!(request->buffer = heap_alloc( buflen ))) return E_OUTOFMEMORY;
//     request->buffer[0] = 0;
//     size = 0;
//     do
//     {
//         wait_set_status_callback( request, WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE );
//         if (!WinHttpQueryDataAvailable( request->hrequest, &request->bytes_available ))
//         {
//             err = GetLastError();
//             goto error;
//         }
//         if ((err = wait_for_completion( request ))) goto error;
//         if (!request->bytes_available) break;
//         size += request->bytes_available;
//         if (buflen < size)
//         {
//             char *tmp;
//             while (buflen < size) buflen *= 2;
//             if (!(tmp = heap_realloc( request->buffer, buflen )))
//             {
//                 err = ERROR_OUTOFMEMORY;
//                 goto error;
//             }
//             request->buffer = tmp;
//         }
//         wait_set_status_callback( request, WINHTTP_CALLBACK_STATUS_READ_COMPLETE );
//         if (!WinHttpReadData( request->hrequest, request->buffer + request->offset,
//                               request->bytes_available, &request->bytes_read ))
//         {
//             err = GetLastError();
//             goto error;
//         }
//         if ((err = wait_for_completion( request ))) goto error;
//         request->offset += request->bytes_read;
//     } while (request->bytes_read);
//
//     request->state = REQUEST_STATE_RESPONSE_RECEIVED;
//     return S_OK;
//
// error:
//     heap_free( request->buffer );
//     request->buffer = NULL;
//     return HRESULT_FROM_WIN32( err );
// }
//
// static DWORD request_set_parameters( struct winhttp_request *request )
// {
//     if (!WinHttpSetOption( request->hrequest, WINHTTP_OPTION_PROXY, &request->proxy,
//                            sizeof(request->proxy) )) return GetLastError();
//
//     if (!WinHttpSetOption( request->hrequest, WINHTTP_OPTION_AUTOLOGON_POLICY, &request->logon_policy,
//                            sizeof(request->logon_policy) )) return GetLastError();
//
//     if (!WinHttpSetOption( request->hrequest, WINHTTP_OPTION_DISABLE_FEATURE, &request->disable_feature,
//                            sizeof(request->disable_feature) )) return GetLastError();
//
//     if (!WinHttpSetTimeouts( request->hrequest,
//                              request->resolve_timeout,
//                              request->connect_timeout,
//                              request->send_timeout,
//                              request->receive_timeout )) return GetLastError();
//     return ERROR_SUCCESS;
// }
//
// static void request_set_utf8_content_type( struct winhttp_request *request )
// {
//     static const WCHAR fmtW[] = {'%','s',':',' ','%','s',0};
//     static const WCHAR text_plainW[] = {'t','e','x','t','/','p','l','a','i','n',0};
//     static const WCHAR charset_utf8W[] = {'c','h','a','r','s','e','t','=','u','t','f','-','8',0};
//     WCHAR headerW[64];
//     int len;
//
//     len = sprintfW( headerW, fmtW, attr_content_type, text_plainW );
//     WinHttpAddRequestHeaders( request->hrequest, headerW, len, WINHTTP_ADDREQ_FLAG_ADD_IF_NEW );
//     len = sprintfW( headerW, fmtW, attr_content_type, charset_utf8W );
//     WinHttpAddRequestHeaders( request->hrequest, headerW, len, WINHTTP_ADDREQ_FLAG_COALESCE_WITH_SEMICOLON );
// }
//
// static HRESULT request_send( struct winhttp_request *request )
// {
//     SAFEARRAY *sa = NULL;
//     VARIANT data;
//     char *ptr = NULL;
//     LONG size = 0;
//     HRESULT hr;
//     DWORD err;
//
//     if ((err = request_set_parameters( request ))) return HRESULT_FROM_WIN32( err );
//     if (strcmpW( request->verb, getW ))
//     {
//         VariantInit( &data );
//         if (V_VT( &request->data ) == VT_BSTR)
//         {
//             UINT cp = CP_ACP;
//             const WCHAR *str = V_BSTR( &request->data );
//             int i, len = strlenW( str );
//
//             for (i = 0; i < len; i++)
//             {
//                 if (str[i] > 127)
//                 {
//                     cp = CP_UTF8;
//                     break;
//                 }
//             }
//             size = WideCharToMultiByte( cp, 0, str, len, NULL, 0, NULL, NULL );
//             if (!(ptr = heap_alloc( size ))) return E_OUTOFMEMORY;
//             WideCharToMultiByte( cp, 0, str, len, ptr, size, NULL, NULL );
//             if (cp == CP_UTF8) request_set_utf8_content_type( request );
//         }
//         else if (VariantChangeType( &data, &request->data, 0, VT_ARRAY|VT_UI1 ) == S_OK)
//         {
//             sa = V_ARRAY( &data );
//             if ((hr = SafeArrayAccessData( sa, (void **)&ptr )) != S_OK) return hr;
//             if ((hr = SafeArrayGetUBound( sa, 1, &size )) != S_OK)
//             {
//                 SafeArrayUnaccessData( sa );
//                 return hr;
//             }
//             size++;
//         }
//     }
//     wait_set_status_callback( request, WINHTTP_CALLBACK_STATUS_REQUEST_SENT );
//     if (!WinHttpSendRequest( request->hrequest, NULL, 0, ptr, size, size, 0 ))
//     {
//         err = GetLastError();
//         goto error;
//     }
//     if ((err = wait_for_completion( request ))) goto error;
//     if (sa) SafeArrayUnaccessData( sa );
//     else heap_free( ptr );
//     request->state = REQUEST_STATE_SENT;
//     return S_OK;
//
// error:
//     if (sa) SafeArrayUnaccessData( sa );
//     else heap_free( ptr );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static HRESULT request_send_and_receive( struct winhttp_request *request )
// {
//     HRESULT hr = request_send( request );
//     if (hr == S_OK) hr = request_receive( request );
//     return hr;
// }
//
// static DWORD __stdcall send_and_receive_proc( void *arg )
// {
//     struct winhttp_request *request = (struct winhttp_request *)arg;
//     return request_send_and_receive( request );
// }
//
// /* critical section must be held */
// static DWORD request_wait( struct winhttp_request *request, DWORD timeout )
// {
//     HANDLE thread = request->thread;
//     DWORD err, ret;
//
//     LeaveCriticalSection( &request->cs );
//     while ((err = MsgWaitForMultipleObjects( 1, &thread, FALSE, timeout, QS_ALLINPUT )) == WAIT_OBJECT_0 + 1)
//     {
//         MSG msg;
//         while (PeekMessageW( &msg, NULL, 0, 0, PM_REMOVE ))
//         {
//             TranslateMessage( &msg );
//             DispatchMessageW( &msg );
//         }
//     }
//     switch (err)
//     {
//     case WAIT_OBJECT_0:
//         ret = request->error;
//         break;
//     case WAIT_TIMEOUT:
//         ret = ERROR_TIMEOUT;
//         break;
//     default:
//         ret = GetLastError();
//         break;
//     }
//     EnterCriticalSection( &request->cs );
//     return ret;
// }
//
// static HRESULT WINAPI winhttp_request_Send(
//     IWinHttpRequest *iface,
//     VARIANT body )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     HRESULT hr;
//
//     TRACE("%p, %s\n", request, debugstr_variant(&body));
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_OPEN)
//     {
//         LeaveCriticalSection( &request->cs );
//         return HRESULT_FROM_WIN32( ERROR_WINHTTP_CANNOT_CALL_BEFORE_OPEN );
//     }
//     if (request->state >= REQUEST_STATE_SENT)
//     {
//         LeaveCriticalSection( &request->cs );
//         return S_OK;
//     }
//     VariantClear( &request->data );
//     if ((hr = VariantCopyInd( &request->data, &body )) != S_OK)
//     {
//         LeaveCriticalSection( &request->cs );
//         return hr;
//     }
//     if (!(request->thread = CreateThread( NULL, 0, send_and_receive_proc, request, 0, NULL )))
//     {
//         LeaveCriticalSection( &request->cs );
//         return HRESULT_FROM_WIN32( GetLastError() );
//     }
//     if (!request->async)
//     {
//         hr = HRESULT_FROM_WIN32( request_wait( request, INFINITE ) );
//     }
//     LeaveCriticalSection( &request->cs );
//     return hr;
// }
//
// static HRESULT WINAPI winhttp_request_get_Status(
//     IWinHttpRequest *iface,
//     LONG *status )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     DWORD err = ERROR_SUCCESS, flags, status_code, len = sizeof(status_code), index = 0;
//
//     TRACE("%p, %p\n", request, status);
//
//     if (!status) return E_INVALIDARG;
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_SENT)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND;
//         goto done;
//     }
//     flags = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
//     if (!WinHttpQueryHeaders( request->hrequest, flags, NULL, &status_code, &len, &index ))
//     {
//         err = GetLastError();
//         goto done;
//     }
//     *status = status_code;
//
// done:
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static HRESULT WINAPI winhttp_request_get_StatusText(
//     IWinHttpRequest *iface,
//     BSTR *status )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     DWORD err = ERROR_SUCCESS, len = 0, index = 0;
//
//     TRACE("%p, %p\n", request, status);
//
//     if (!status) return E_INVALIDARG;
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_SENT)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND;
//         goto done;
//     }
//     if (!WinHttpQueryHeaders( request->hrequest, WINHTTP_QUERY_STATUS_TEXT, NULL, NULL, &len, &index ))
//     {
//         err = GetLastError();
//         if (err != ERROR_INSUFFICIENT_BUFFER) goto done;
//     }
//     if (!(*status = SysAllocStringLen( NULL, len / sizeof(WCHAR) )))
//     {
//         err = ERROR_OUTOFMEMORY;
//         goto done;
//     }
//     index = 0;
//     err = ERROR_SUCCESS;
//     if (!WinHttpQueryHeaders( request->hrequest, WINHTTP_QUERY_STATUS_TEXT, NULL, *status, &len, &index ))
//     {
//         err = GetLastError();
//         SysFreeString( *status );
//     }
// done:
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static DWORD request_get_codepage( struct winhttp_request *request, UINT *codepage )
// {
//     static const WCHAR utf8W[] = {'u','t','f','-','8',0};
//     static const WCHAR charsetW[] = {'c','h','a','r','s','e','t',0};
//     WCHAR *buffer, *p;
//     DWORD size;
//
//     *codepage = CP_ACP;
//     if (!WinHttpQueryHeaders( request->hrequest, WINHTTP_QUERY_CONTENT_TYPE, NULL, NULL, &size, NULL ) &&
//         GetLastError() == ERROR_INSUFFICIENT_BUFFER)
//     {
//         if (!(buffer = heap_alloc( size ))) return ERROR_OUTOFMEMORY;
//         if (!WinHttpQueryHeaders( request->hrequest, WINHTTP_QUERY_CONTENT_TYPE, NULL, buffer, &size, NULL ))
//         {
//             return GetLastError();
//         }
//         if ((p = strstrW( buffer, charsetW )))
//         {
//             p += strlenW( charsetW );
//             while (*p == ' ') p++;
//             if (*p++ == '=')
//             {
//                 while (*p == ' ') p++;
//                 if (!strcmpiW( p, utf8W )) *codepage = CP_UTF8;
//             }
//         }
//         heap_free( buffer );
//     }
//     return ERROR_SUCCESS;
// }
//
// static HRESULT WINAPI winhttp_request_get_ResponseText(
//     IWinHttpRequest *iface,
//     BSTR *body )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     UINT codepage;
//     DWORD err = ERROR_SUCCESS;
//     int len;
//
//     TRACE("%p, %p\n", request, body);
//
//     if (!body) return E_INVALIDARG;
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_SENT)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND;
//         goto done;
//     }
//     if ((err = request_get_codepage( request, &codepage ))) goto done;
//     len = MultiByteToWideChar( codepage, 0, request->buffer, request->offset, NULL, 0 );
//     if (!(*body = SysAllocStringLen( NULL, len )))
//     {
//         err = ERROR_OUTOFMEMORY;
//         goto done;
//     }
//     MultiByteToWideChar( codepage, 0, request->buffer, request->offset, *body, len );
//     (*body)[len] = 0;
//
// done:
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static HRESULT WINAPI winhttp_request_get_ResponseBody(
//     IWinHttpRequest *iface,
//     VARIANT *body )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     SAFEARRAY *sa;
//     HRESULT hr;
//     DWORD err = ERROR_SUCCESS;
//     char *ptr;
//
//     TRACE("%p, %p\n", request, body);
//
//     if (!body) return E_INVALIDARG;
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_SENT)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND;
//         goto done;
//     }
//     if (!(sa = SafeArrayCreateVector( VT_UI1, 0, request->offset )))
//     {
//         err = ERROR_OUTOFMEMORY;
//         goto done;
//     }
//     if ((hr = SafeArrayAccessData( sa, (void **)&ptr )) != S_OK)
//     {
//         SafeArrayDestroy( sa );
//         LeaveCriticalSection( &request->cs );
//         return hr;
//     }
//     memcpy( ptr, request->buffer, request->offset );
//     if ((hr = SafeArrayUnaccessData( sa )) != S_OK)
//     {
//         SafeArrayDestroy( sa );
//         LeaveCriticalSection( &request->cs );
//         return hr;
//     }
//     V_VT( body ) =  VT_ARRAY|VT_UI1;
//     V_ARRAY( body ) = sa;
//
// done:
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// struct stream
// {
//     IStream IStream_iface;
//     LONG    refs;
//     char   *data;
//     ULARGE_INTEGER pos, size;
// };
//
// static inline struct stream *impl_from_IStream( IStream *iface )
// {
//     return CONTAINING_RECORD( iface, struct stream, IStream_iface );
// }
//
// static HRESULT WINAPI stream_QueryInterface( IStream *iface, REFIID riid, void **obj )
// {
//     struct stream *stream = impl_from_IStream( iface );
//
//     TRACE("%p, %s, %p\n", stream, debugstr_guid(riid), obj);
//
//     if (IsEqualGUID( riid, &IID_IStream ) || IsEqualGUID( riid, &IID_IUnknown ))
//     {
//         *obj = iface;
//     }
//     else
//     {
//         FIXME("interface %s not implemented\n", debugstr_guid(riid));
//         return E_NOINTERFACE;
//     }
//     IStream_AddRef( iface );
//     return S_OK;
// }
//
// static ULONG WINAPI stream_AddRef( IStream *iface )
// {
//     struct stream *stream = impl_from_IStream( iface );
//     return InterlockedIncrement( &stream->refs );
// }
//
// static ULONG WINAPI stream_Release( IStream *iface )
// {
//     struct stream *stream = impl_from_IStream( iface );
//     LONG refs = InterlockedDecrement( &stream->refs );
//     if (!refs)
//     {
//         heap_free( stream->data );
//         heap_free( stream );
//     }
//     return refs;
// }
//
// static HRESULT WINAPI stream_Read( IStream *iface, void *buf, ULONG len, ULONG *read )
// {
//     struct stream *stream = impl_from_IStream( iface );
//     ULONG size;
//
//     if (stream->pos.QuadPart >= stream->size.QuadPart)
//     {
//         *read = 0;
//         return S_FALSE;
//     }
//
//     size = min( stream->size.QuadPart - stream->pos.QuadPart, len );
//     memcpy( buf, stream->data + stream->pos.QuadPart, size );
//     stream->pos.QuadPart += size;
//     *read = size;
//
//     return S_OK;
// }
//
// static HRESULT WINAPI stream_Write( IStream *iface, const void *buf, ULONG len, ULONG *written )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI stream_Seek( IStream *iface, LARGE_INTEGER move, DWORD origin, ULARGE_INTEGER *newpos )
// {
//     struct stream *stream = impl_from_IStream( iface );
//
//     if (origin == STREAM_SEEK_SET)
//         stream->pos.QuadPart = move.QuadPart;
//     else if (origin == STREAM_SEEK_CUR)
//         stream->pos.QuadPart += move.QuadPart;
//     else if (origin == STREAM_SEEK_END)
//         stream->pos.QuadPart = stream->size.QuadPart - move.QuadPart;
//
//     if (newpos) newpos->QuadPart = stream->pos.QuadPart;
//     return S_OK;
// }
//
// static HRESULT WINAPI stream_SetSize( IStream *iface, ULARGE_INTEGER newsize )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI stream_CopyTo( IStream *iface, IStream *stream, ULARGE_INTEGER len, ULARGE_INTEGER *read,
//                                      ULARGE_INTEGER *written )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI stream_Commit( IStream *iface, DWORD flags )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI stream_Revert( IStream *iface )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI stream_LockRegion( IStream *iface, ULARGE_INTEGER offset, ULARGE_INTEGER len, DWORD locktype )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI stream_UnlockRegion( IStream *iface, ULARGE_INTEGER offset, ULARGE_INTEGER len, DWORD locktype )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI stream_Stat( IStream *iface, STATSTG *stg, DWORD flag )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI stream_Clone( IStream *iface, IStream **stream )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static const IStreamVtbl stream_vtbl =
// {
//     stream_QueryInterface,
//     stream_AddRef,
//     stream_Release,
//     stream_Read,
//     stream_Write,
//     stream_Seek,
//     stream_SetSize,
//     stream_CopyTo,
//     stream_Commit,
//     stream_Revert,
//     stream_LockRegion,
//     stream_UnlockRegion,
//     stream_Stat,
//     stream_Clone
// };
//
// static HRESULT WINAPI winhttp_request_get_ResponseStream(
//     IWinHttpRequest *iface,
//     VARIANT *body )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     DWORD err = ERROR_SUCCESS;
//     struct stream *stream;
//
//     TRACE("%p, %p\n", request, body);
//
//     if (!body) return E_INVALIDARG;
//
//     EnterCriticalSection( &request->cs );
//     if (request->state < REQUEST_STATE_SENT)
//     {
//         err = ERROR_WINHTTP_CANNOT_CALL_BEFORE_SEND;
//         goto done;
//     }
//     if (!(stream = heap_alloc( sizeof(*stream) )))
//     {
//         err = ERROR_OUTOFMEMORY;
//         goto done;
//     }
//     stream->IStream_iface.lpVtbl = &stream_vtbl;
//     stream->refs = 1;
//     if (!(stream->data = heap_alloc( request->offset )))
//     {
//         heap_free( stream );
//         err = ERROR_OUTOFMEMORY;
//         goto done;
//     }
//     memcpy( stream->data, request->buffer, request->offset );
//     stream->pos.QuadPart = 0;
//     stream->size.QuadPart = request->offset;
//     V_VT( body ) = VT_UNKNOWN;
//     V_UNKNOWN( body ) = (IUnknown *)&stream->IStream_iface;
//
// done:
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static HRESULT WINAPI winhttp_request_get_Option(
//     IWinHttpRequest *iface,
//     WinHttpRequestOption option,
//     VARIANT *value )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     HRESULT hr = S_OK;
//
//     TRACE("%p, %u, %p\n", request, option, value);
//
//     EnterCriticalSection( &request->cs );
//     switch (option)
//     {
//     case WinHttpRequestOption_URLCodePage:
//         V_VT( value ) = VT_I4;
//         V_I4( value ) = request->url_codepage;
//         break;
//     default:
//         FIXME("unimplemented option %u\n", option);
//         hr = E_NOTIMPL;
//         break;
//     }
//     LeaveCriticalSection( &request->cs );
//     return hr;
// }
//
// static HRESULT WINAPI winhttp_request_put_Option(
//     IWinHttpRequest *iface,
//     WinHttpRequestOption option,
//     VARIANT value )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     HRESULT hr = S_OK;
//
//     TRACE("%p, %u, %s\n", request, option, debugstr_variant(&value));
//
//     EnterCriticalSection( &request->cs );
//     switch (option)
//     {
//     case WinHttpRequestOption_EnableRedirects:
//     {
//         if (V_BOOL( &value ))
//             request->disable_feature &= ~WINHTTP_DISABLE_REDIRECTS;
//         else
//             request->disable_feature |= WINHTTP_DISABLE_REDIRECTS;
//         break;
//     }
//     case WinHttpRequestOption_URLCodePage:
//     {
//         static const WCHAR utf8W[] = {'u','t','f','-','8',0};
//         VARIANT cp;
//
//         VariantInit( &cp );
//         hr = VariantChangeType( &cp, &value, 0, VT_UI4 );
//         if (SUCCEEDED( hr ))
//         {
//             request->url_codepage = V_UI4( &cp );
//             TRACE("URL codepage: %u\n", request->url_codepage);
//         }
//         else if (V_VT( &value ) == VT_BSTR && !strcmpiW( V_BSTR( &value ), utf8W ))
//         {
//             TRACE("URL codepage: UTF-8\n");
//             request->url_codepage = CP_UTF8;
//             hr = S_OK;
//         }
//         else
//             FIXME("URL codepage %s is not recognized\n", debugstr_variant( &value ));
//         break;
//     }
//     default:
//         FIXME("unimplemented option %u\n", option);
//         hr = E_NOTIMPL;
//         break;
//     }
//     LeaveCriticalSection( &request->cs );
//     return hr;
// }
//
// static HRESULT WINAPI winhttp_request_WaitForResponse(
//     IWinHttpRequest *iface,
//     VARIANT timeout,
//     VARIANT_BOOL *succeeded )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     DWORD err, msecs = (V_I4(&timeout) == -1) ? INFINITE : V_I4(&timeout) * 1000;
//
//     TRACE("%p, %s, %p\n", request, debugstr_variant(&timeout), succeeded);
//
//     EnterCriticalSection( &request->cs );
//     if (request->state >= REQUEST_STATE_RESPONSE_RECEIVED)
//     {
//         LeaveCriticalSection( &request->cs );
//         return S_OK;
//     }
//     switch ((err = request_wait( request, msecs )))
//     {
//     case ERROR_TIMEOUT:
//         if (succeeded) *succeeded = VARIANT_FALSE;
//         err = ERROR_SUCCESS;
//         break;
//
//     default:
//         if (succeeded) *succeeded = VARIANT_TRUE;
//         break;
//     }
//     LeaveCriticalSection( &request->cs );
//     return HRESULT_FROM_WIN32( err );
// }
//
// static HRESULT WINAPI winhttp_request_Abort(
//     IWinHttpRequest *iface )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//
//     TRACE("%p\n", request);
//
//     EnterCriticalSection( &request->cs );
//     cancel_request( request );
//     LeaveCriticalSection( &request->cs );
//     return S_OK;
// }
//
// static HRESULT WINAPI winhttp_request_SetTimeouts(
//     IWinHttpRequest *iface,
//     LONG resolve_timeout,
//     LONG connect_timeout,
//     LONG send_timeout,
//     LONG receive_timeout )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//
//     TRACE("%p, %d, %d, %d, %d\n", request, resolve_timeout, connect_timeout, send_timeout, receive_timeout);
//
//     EnterCriticalSection( &request->cs );
//     request->resolve_timeout = resolve_timeout;
//     request->connect_timeout = connect_timeout;
//     request->send_timeout    = send_timeout;
//     request->receive_timeout = receive_timeout;
//     LeaveCriticalSection( &request->cs );
//     return S_OK;
// }
//
// static HRESULT WINAPI winhttp_request_SetClientCertificate(
//     IWinHttpRequest *iface,
//     BSTR certificate )
// {
//     FIXME("\n");
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI winhttp_request_SetAutoLogonPolicy(
//     IWinHttpRequest *iface,
//     WinHttpRequestAutoLogonPolicy policy )
// {
//     struct winhttp_request *request = impl_from_IWinHttpRequest( iface );
//     HRESULT hr = S_OK;
//
//     TRACE("%p, %u\n", request, policy );
//
//     EnterCriticalSection( &request->cs );
//     switch (policy)
//     {
//     case AutoLogonPolicy_Always:
//         request->logon_policy = WINHTTP_AUTOLOGON_SECURITY_LEVEL_LOW;
//         break;
//     case AutoLogonPolicy_OnlyIfBypassProxy:
//         request->logon_policy = WINHTTP_AUTOLOGON_SECURITY_LEVEL_MEDIUM;
//         break;
//     case AutoLogonPolicy_Never:
//         request->logon_policy = WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH;
//         break;
//     default: hr = E_INVALIDARG;
//         break;
//     }
//     LeaveCriticalSection( &request->cs );
//     return hr;
// }
//
// static const struct IWinHttpRequestVtbl winhttp_request_vtbl =
// {
//     winhttp_request_QueryInterface,
//     winhttp_request_AddRef,
//     winhttp_request_Release,
//     winhttp_request_GetTypeInfoCount,
//     winhttp_request_GetTypeInfo,
//     winhttp_request_GetIDsOfNames,
//     winhttp_request_Invoke,
//     winhttp_request_SetProxy,
//     winhttp_request_SetCredentials,
//     winhttp_request_Open,
//     winhttp_request_SetRequestHeader,
//     winhttp_request_GetResponseHeader,
//     winhttp_request_GetAllResponseHeaders,
//     winhttp_request_Send,
//     winhttp_request_get_Status,
//     winhttp_request_get_StatusText,
//     winhttp_request_get_ResponseText,
//     winhttp_request_get_ResponseBody,
//     winhttp_request_get_ResponseStream,
//     winhttp_request_get_Option,
//     winhttp_request_put_Option,
//     winhttp_request_WaitForResponse,
//     winhttp_request_Abort,
//     winhttp_request_SetTimeouts,
//     winhttp_request_SetClientCertificate,
//     winhttp_request_SetAutoLogonPolicy
// };
//
// HRESULT WinHttpRequest_create( void **obj )
// {
//     struct winhttp_request *request;
//
//     TRACE("%p\n", obj);
//
//     if (!(request = heap_alloc_zero( sizeof(*request) ))) return E_OUTOFMEMORY;
//     request->IWinHttpRequest_iface.lpVtbl = &winhttp_request_vtbl;
//     request->refs = 1;
//     InitializeCriticalSection( &request->cs );
//     request->cs.DebugInfo->Spare[0] = (DWORD_PTR)(__FILE__ ": winhttp_request.cs");
//     initialize_request( request );
//
//     *obj = &request->IWinHttpRequest_iface;
//     TRACE("returning iface %p\n", *obj);
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
