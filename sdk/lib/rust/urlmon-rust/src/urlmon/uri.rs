// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_03971BB4A692: [u16; 12] = [
    0x0025u16, 0x0075, 0x002E, 0x0025, 0x0075, 0x002E, 0x0025, 0x0075, 0x002E, 0x0025,
    0x0075, 0x0000,
];
pub static RUSTCONV_WSTR_08784EFC934C: [u16; 5] = [0x0066u16, 0x0069, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_B3EC63A2C2D1: [u16; 10] = [0x006Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0068, 0x006F, 0x0073, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_BCE941D196C2: [u16; 2] = [0x002Fu16, 0x0000];
pub static RUSTCONV_WSTR_E8A4B2EE7EDE: [u16; 2] = [0x002Au16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_30 {
    pub scheme: URL_SCHEME,
    pub port: USHORT,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
    pub tld_name: [WCHAR; 4],
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_32 {
    pub scheme: URL_SCHEME,
    pub scheme_name: [WCHAR; 16],
}

pub const INTERNET_MAX_URL_LENGTH: usize = (INTERNET_MAX_SCHEME_LENGTH as usize)
    .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
    .wrapping_add(INTERNET_MAX_PATH_LENGTH as usize);

static mut IID_IUriObj: IID = _GUID {
    Data1: 0x4b364760 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x9f51 as ::core::ffi::c_ushort,
    Data3: 0x11df as ::core::ffi::c_ushort,
    Data4: [
        0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut hexDigits: [CHAR; 17] =
    unsafe { ::core::mem::transmute::<[u8; 17], [CHAR; 17]>(*b"0123456789ABCDEF\0") };

static mut recognized_schemes: [C2RustUnnamed_32; 22] = unsafe {
    [
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_FTP,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"f\0t\0p\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_HTTP,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"h\0t\0t\0p\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_GOPHER,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"g\0o\0p\0h\0e\0r\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_MAILTO,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"m\0a\0i\0l\0t\0o\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_NEWS,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"n\0e\0w\0s\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_NNTP,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"n\0n\0t\0p\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_TELNET,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"t\0e\0l\0n\0e\0t\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_WAIS,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"w\0a\0i\0s\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_FILE,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"f\0i\0l\0e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_MK,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"m\0k\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_HTTPS,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"h\0t\0t\0p\0s\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_SHELL,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"s\0h\0e\0l\0l\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_SNEWS,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"s\0n\0e\0w\0s\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_LOCAL,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"l\0o\0c\0a\0l\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_JAVASCRIPT,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"j\0a\0v\0a\0s\0c\0r\0i\0p\0t\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_VBSCRIPT,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"v\0b\0s\0c\0r\0i\0p\0t\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_ABOUT,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"a\0b\0o\0u\0t\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_RES,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"r\0e\0s\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_MSSHELLROOTED,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"m\0s\0-\0s\0h\0e\0l\0l\0-\0r\0o\0o\0t\0e\0d\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_MSSHELLIDLIST,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"m\0s\0-\0s\0h\0e\0l\0l\0-\0i\0d\0l\0i\0s\0t\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_MSHELP,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"h\0c\0p\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_32 {
            scheme: URL_SCHEME_WILDCARD,
            scheme_name: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"*\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
    ]
};

static mut default_ports: [C2RustUnnamed_30; 7] = [
    C2RustUnnamed_30 {
        scheme: URL_SCHEME_FTP,
        port: 21 as USHORT,
    },
    C2RustUnnamed_30 {
        scheme: URL_SCHEME_HTTP,
        port: 80 as USHORT,
    },
    C2RustUnnamed_30 {
        scheme: URL_SCHEME_GOPHER,
        port: 70 as USHORT,
    },
    C2RustUnnamed_30 {
        scheme: URL_SCHEME_NNTP,
        port: 119 as USHORT,
    },
    C2RustUnnamed_30 {
        scheme: URL_SCHEME_TELNET,
        port: 23 as USHORT,
    },
    C2RustUnnamed_30 {
        scheme: URL_SCHEME_WAIS,
        port: 210 as USHORT,
    },
    C2RustUnnamed_30 {
        scheme: URL_SCHEME_HTTPS,
        port: 443 as USHORT,
    },
];

static mut recognized_tlds: [C2RustUnnamed_31; 7] = unsafe {
    [
        C2RustUnnamed_31 {
            tld_name: ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"c\0o\0m\0\0\0"),
        },
        C2RustUnnamed_31 {
            tld_name: ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"e\0d\0u\0\0\0"),
        },
        C2RustUnnamed_31 {
            tld_name: ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"g\0o\0v\0\0\0"),
        },
        C2RustUnnamed_31 {
            tld_name: ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"i\0n\0t\0\0\0"),
        },
        C2RustUnnamed_31 {
            tld_name: ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"m\0i\0l\0\0\0"),
        },
        C2RustUnnamed_31 {
            tld_name: ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"n\0e\0t\0\0\0"),
        },
        C2RustUnnamed_31 {
            tld_name: ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"o\0r\0g\0\0\0"),
        },
    ]
};

pub const URI_DISPLAY_NO_ABSOLUTE_URI: u32 = 0x1;
pub const URI_DISPLAY_NO_DEFAULT_PORT_AUTH: u32 = 0x2;
pub const ALLOW_NULL_TERM_SCHEME: u32 = 0x01;
pub const ALLOW_NULL_TERM_USER_NAME: u32 = 0x02;
pub const ALLOW_NULL_TERM_PASSWORD: u32 = 0x04;
pub const ALLOW_BRACKETLESS_IP_LITERAL: u32 = 0x08;
pub const SKIP_IP_FUTURE_CHECK: u32 = 0x10;
pub const IGNORE_PORT_DELIMITER: u32 = 0x20;
pub const RAW_URI_FORCE_PORT_DISP: u32 = 0x1;
pub const RAW_URI_CONVERT_TO_DOS_PATH: u32 = 0x2;
pub const COMBINE_URI_FORCE_FLAG_USE: u32 = 0x1;

// WINE_DEFAULT_DEBUG_CHANNEL(urlmon)

#[repr(C)]
pub struct Uri {
    pub IUri_iface: IUri,
    pub IUriBuilderFactory_iface: IUriBuilderFactory,
    pub IPersistStream_iface: IPersistStream,
    pub IMarshal_iface: IMarshal,

    pub ref_: LONG,

    pub raw_uri: BSTR,

    /* Information about the canonicalized URI's buffer. */
    pub canon_uri: *mut WCHAR,
    pub canon_size: DWORD,
    pub canon_len: DWORD,
    pub display_modifiers: BOOL,
    pub create_flags: DWORD,

    pub scheme_start: INT,
    pub scheme_len: DWORD,
    pub scheme_type: URL_SCHEME,

    pub userinfo_start: INT,
    pub userinfo_len: DWORD,
    pub userinfo_split: INT,

    pub host_start: INT,
    pub host_len: DWORD,
    pub host_type: Uri_HOST_TYPE,

    pub port_offset: INT,
    pub port: DWORD,
    pub has_port: BOOL,

    pub authority_start: INT,
    pub authority_len: DWORD,

    pub domain_offset: INT,

    pub path_start: INT,
    pub path_len: DWORD,
    pub extension_offset: INT,

    pub query_start: INT,
    pub query_len: DWORD,

    pub fragment_start: INT,
    pub fragment_len: DWORD,
}

#[repr(C)]
pub struct UriBuilder {
    pub IUriBuilder_iface: IUriBuilder,
    pub ref_: LONG,

    pub uri: *mut Uri,
    pub modified_props: DWORD,

    pub fragment: *mut WCHAR,
    pub fragment_len: DWORD,

    pub host: *mut WCHAR,
    pub host_len: DWORD,

    pub password: *mut WCHAR,
    pub password_len: DWORD,

    pub path: *mut WCHAR,
    pub path_len: DWORD,

    pub has_port: BOOL,
    pub port: DWORD,

    pub query: *mut WCHAR,
    pub query_len: DWORD,

    pub scheme: *mut WCHAR,
    pub scheme_len: DWORD,

    pub username: *mut WCHAR,
    pub username_len: DWORD,
}

#[repr(C)]
pub struct parse_data {
    pub uri: BSTR,

    pub is_relative: BOOL,
    pub is_opaque: BOOL,
    pub has_implicit_scheme: BOOL,
    pub has_implicit_ip: BOOL,
    pub implicit_ipv4: UINT,
    pub must_have_path: BOOL,

    pub scheme: *const WCHAR,
    pub scheme_len: DWORD,
    pub scheme_type: URL_SCHEME,

    pub username: *const WCHAR,
    pub username_len: DWORD,

    pub password: *const WCHAR,
    pub password_len: DWORD,

    pub host: *const WCHAR,
    pub host_len: DWORD,
    pub host_type: Uri_HOST_TYPE,

    pub ipv6_address: IN6_ADDR,

    pub has_port: BOOL,
    pub port: *const WCHAR,
    pub port_len: DWORD,
    pub port_value: DWORD,

    pub path: *const WCHAR,
    pub path_len: DWORD,

    pub query: *const WCHAR,
    pub query_len: DWORD,

    pub fragment: *const WCHAR,
    pub fragment_len: DWORD,
}

#[repr(C)]
pub struct RecognizedScheme {
    pub scheme: URL_SCHEME,
    pub scheme_name: [WCHAR; 16],
}

#[repr(C)]
pub struct DefaultPort {
    pub scheme: URL_SCHEME,
    pub port: USHORT,
}

#[repr(C)]
pub struct RecognizedTld {
    pub tld_name: [WCHAR; 4],
}

#[repr(C)]
pub struct persist_uri {
    pub size: DWORD,
    pub unk1: [DWORD; 2],
    pub create_flags: DWORD,
    pub unk2: [DWORD; 3],
    pub fields_no: DWORD,
    pub data: [BYTE; 1],
}

#[repr(C)]
pub struct inproc_marshal_uri {
    pub size: DWORD,
    pub mshlflags: DWORD,
    pub unk: [DWORD; 4], /* process identifier? */
    pub uri: *mut Uri,
}



const Uri_PROPERTY_AUTHORITY: i32 = 1;

const Uri_PROPERTY_DOMAIN: u32 = 3; // Uri_PROPERTY_DOMAIN

const Uri_PROPERTY_PATH_AND_QUERY: u32 = 9; // Uri_PROPERTY_PATH_AND_QUERY

#[allow(non_upper_case_globals)]
const Uri_PROPERTY_DISPLAY_URI: i32 = 2;

const Uri_PROPERTY_HOST: u32 = 6;
unsafe extern "C" fn get_uri_obj(uri: *mut IUri) -> *mut Uri {
    let mut ret: *mut Uri = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    hres = IUri_QueryInterface(
        uri,
        core::ptr::addr_of!(IID_IUriObj),
        core::ptr::addr_of_mut!(ret) as *mut *mut core::ffi::c_void,
    );
    return if hres >= 0 {
        ret
    } else {
        core::ptr::null_mut()
    };
}

unsafe extern "C" fn is_alpha(val: WCHAR) -> BOOL {
    return ((val >= 'a' as u16 && val <= 'z' as u16) || (val >= 'A' as u16 && val <= 'Z' as u16)) as BOOL;
}

unsafe extern "C" fn is_num(val: WCHAR) -> BOOL {
    return (val as i32 >= '0' as i32 && val as i32 <= '9' as i32) as i32;
}

unsafe extern "C" fn is_drive_path(str: *const WCHAR) -> BOOL {
    return (is_alpha(*str.offset(0 as isize)) != 0
        && (*str.offset(1 as isize) == ':' as WCHAR
            || *str.offset(1 as isize) == '|' as WCHAR)) as BOOL;
}

unsafe extern "C" fn is_unc_path(str: *const WCHAR) -> BOOL {
    return (*str.offset(0 as isize) == '\\' as WCHAR
        && *str.offset(1 as isize) == '\\' as WCHAR) as BOOL;
}

unsafe extern "C" fn is_forbidden_dos_path_char(val: WCHAR) -> BOOL {
    return (val as i32 == '>' as i32 || val as i32 == '<' as i32 || val as i32 == '"' as i32) as i32;
}

unsafe extern "C" fn is_implicit_file_path(str: *const WCHAR) -> BOOL {
    return (is_unc_path(str) != 0
        || (is_alpha(*str.offset(0 as isize)) != 0
            && *str.offset(1 as isize) == ':' as WCHAR)) as BOOL;
}

unsafe extern "C" fn check_hierarchical(ptr: *mut *const WCHAR) -> BOOL {
    let start: *const WCHAR = *ptr;

    if **ptr != '/' as WCHAR {
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).offset(1);
    if **ptr != '/' as WCHAR {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).offset(1);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn is_unreserved(val: WCHAR) -> BOOL {
    return (is_alpha(val) != 0
        || is_num(val) != 0
        || val as i32 == '-' as i32
        || val as i32 == '.' as i32
        || val as i32 == '_' as i32
        || val as i32 == '~' as i32) as BOOL;
}

unsafe extern "C" fn is_subdelim(mut val: WCHAR) -> BOOL {
    return (val as i32 == '!' as i32
        || val as i32 == '$' as i32
        || val as i32 == '&' as i32
        || val as i32 == '\'' as i32
        || val as i32 == '(' as i32
        || val as i32 == ')' as i32
        || val as i32 == '*' as i32
        || val as i32 == '+' as i32
        || val as i32 == ',' as i32
        || val as i32 == ';' as i32
        || val as i32 == '=' as i32) as i32;
}

unsafe extern "C" fn is_gendelim(val: WCHAR) -> BOOL {
    return (val == ':' as u16
        || val == '/' as u16
        || val == '?' as u16
        || val == '#' as u16
        || val == '[' as u16
        || val == ']' as u16
        || val == '@' as u16) as BOOL;
}

unsafe extern "C" fn is_auth_delim(val: WCHAR, acceptSlash: BOOL) -> BOOL {
    return (val as i32 == '#' as i32
        || val as i32 == '/' as i32
        || val as i32 == '?' as i32
        || val as i32 == '\0' as i32
        || acceptSlash != 0 && val as i32 == '\\' as i32) as i32;
}

unsafe extern "C" fn is_reserved(val: WCHAR) -> BOOL {
    return (is_subdelim(val) != 0 || is_gendelim(val) != 0) as BOOL;
}

unsafe extern "C" fn is_hexdigit(val: WCHAR) -> BOOL {
    return ((val >= 'a' as WCHAR && val <= 'f' as WCHAR) ||
            (val >= 'A' as WCHAR && val <= 'F' as WCHAR) ||
            (val >= '0' as WCHAR && val <= '9' as WCHAR)) as BOOL;
}

unsafe extern "C" fn is_path_delim(mut scheme: URL_SCHEME, mut val: WCHAR) -> BOOL {
    return (val == 0
        || val as ::core::ffi::c_int == '#' as i32
            && scheme as ::core::ffi::c_int != URL_SCHEME_FILE as ::core::ffi::c_int
        || val as ::core::ffi::c_int == '?' as i32) as ::core::ffi::c_int;
}

unsafe extern "C" fn is_slash(c: WCHAR) -> BOOL {
    return (c as i32 == '/' as i32 || c as i32 == '\\' as i32) as i32;
}

unsafe extern "C" fn is_ascii(c: WCHAR) -> BOOL {
    return (c < 0x80) as BOOL;
}

unsafe extern "C" fn is_default_port(scheme: URL_SCHEME, port: DWORD) -> BOOL {
    let mut i: DWORD;

    i = 0;
    while (i as usize) < (ARRAY_SIZE!(default_ports) as usize) {
        if default_ports[i as usize].scheme as ::core::ffi::c_int == scheme as ::core::ffi::c_int
            && default_ports[i as usize].port != 0
        {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn is_hierarchical_scheme(type_: URL_SCHEME) -> BOOL {
    return (type_ as i32 == URL_SCHEME_HTTP as i32
        || type_ as i32 == URL_SCHEME_FTP as i32
        || type_ as i32 == URL_SCHEME_GOPHER as i32
        || type_ as i32 == URL_SCHEME_NNTP as i32
        || type_ as i32 == URL_SCHEME_TELNET as i32
        || type_ as i32 == URL_SCHEME_WAIS as i32
        || type_ as i32 == URL_SCHEME_FILE as i32
        || type_ as i32 == URL_SCHEME_HTTPS as i32
        || type_ as i32 == URL_SCHEME_RES as i32) as BOOL;
}

unsafe extern "C" fn has_invalid_flag_combination(mut flags: DWORD) -> BOOL {
    return (((flags & Uri_CREATE_DECODE_EXTRA_INFO) != 0 && (flags & Uri_CREATE_NO_DECODE_EXTRA_INFO) != 0)
        || ((flags & Uri_CREATE_CANONICALIZE) != 0 && (flags & Uri_CREATE_NO_CANONICALIZE) != 0)
        || ((flags & Uri_CREATE_CRACK_UNKNOWN_SCHEMES) != 0 && (flags & Uri_CREATE_NO_CRACK_UNKNOWN_SCHEMES) != 0)
        || ((flags & Uri_CREATE_PRE_PROCESS_HTML_URI) != 0 && (flags & Uri_CREATE_NO_PRE_PROCESS_HTML_URI) != 0)
        || ((flags & Uri_CREATE_IE_SETTINGS) != 0 && (flags & Uri_CREATE_NO_IE_SETTINGS) != 0)) as BOOL;
}

unsafe extern "C" fn apply_default_flags(mut flags: *mut DWORD) {
    if (*flags) & Uri_CREATE_NO_CANONICALIZE == 0 {
        *flags |= Uri_CREATE_CANONICALIZE;
    }
    if (*flags) & Uri_CREATE_NO_DECODE_EXTRA_INFO == 0 {
        *flags |= Uri_CREATE_DECODE_EXTRA_INFO;
    }
    if (*flags) & Uri_CREATE_NO_CRACK_UNKNOWN_SCHEMES == 0 {
        *flags |= Uri_CREATE_CRACK_UNKNOWN_SCHEMES;
    }
    if (*flags) & Uri_CREATE_NO_PRE_PROCESS_HTML_URI == 0 {
        *flags |= Uri_CREATE_PRE_PROCESS_HTML_URI;
    }
    if (*flags) & Uri_CREATE_IE_SETTINGS == 0 {
        *flags |= Uri_CREATE_NO_IE_SETTINGS;
    }
}

unsafe extern "C" fn is_hierarchical_uri(ptr: *mut *const WCHAR, data: *const parse_data) -> BOOL {
    let start: *const WCHAR = *ptr;

    if (*data).scheme_type as i32 == URL_SCHEME_WILDCARD as i32 {
        return (TRUE) as BOOL;
    } else if (*data).scheme_type as i32 == URL_SCHEME_FILE as i32 && (*data).has_implicit_scheme != 0 {
        return (TRUE) as BOOL;
    } else if is_hierarchical_scheme((*data).scheme_type) != 0
        && *(*ptr).offset(0) as i32 == '\\' as i32
        && *(*ptr).offset(1) as i32 == '\\' as i32
    {
        *ptr = (*ptr).offset(2);
        return (TRUE) as BOOL;
    } else if (*data).scheme_type as i32 != URL_SCHEME_MAILTO as i32 && check_hierarchical(ptr) != 0 {
        return (TRUE) as BOOL;
    }

    *ptr = start;
    return (FALSE) as BOOL;
}

unsafe extern "C" fn hex_to_int(val: WCHAR) -> ::core::ffi::c_int {
    if val as ::core::ffi::c_int >= '0' as ::core::ffi::c_int && val as ::core::ffi::c_int <= '9' as ::core::ffi::c_int {
        return val as ::core::ffi::c_int - '0' as ::core::ffi::c_int;
    } else if val as ::core::ffi::c_int >= 'a' as ::core::ffi::c_int && val as ::core::ffi::c_int <= 'f' as ::core::ffi::c_int {
        return val as ::core::ffi::c_int - 'a' as ::core::ffi::c_int + 10;
    } else if val as ::core::ffi::c_int >= 'A' as ::core::ffi::c_int && val as ::core::ffi::c_int <= 'F' as ::core::ffi::c_int {
        return val as ::core::ffi::c_int - 'A' as ::core::ffi::c_int + 10;
    }

    return -1;
}

unsafe extern "C" fn decode_pct_val(ptr: *const WCHAR) -> WCHAR {
    let mut ret: WCHAR = '\0' as WCHAR;

    if *ptr == '%' as WCHAR && is_hexdigit(*ptr.offset(1 as isize)) != 0 && is_hexdigit(*ptr.offset(2 as isize)) != 0 {
        let a: INT = hex_to_int(*ptr.offset(1 as isize)) as INT;
        let b: INT = hex_to_int(*ptr.offset(2 as isize)) as INT;

        ret = (a << 4) as WCHAR;
        ret = ((ret as INT) + b) as WCHAR;
    }

    return ret;
}

unsafe extern "C" fn pct_encode_val(mut val: WCHAR, mut dest: *mut WCHAR) {
    *dest.offset(0 as isize) = '%' as i32 as WCHAR;
    *dest.offset(1 as isize) = hexDigits[((val as i32 >> 4) & 0xf) as usize] as WCHAR;
    *dest.offset(2 as isize) = hexDigits[((val as i32) & 0xf) as usize] as WCHAR;
}
#[no_mangle]
pub unsafe extern "C" fn find_domain_name(
    host: *const WCHAR,
    host_len: DWORD,
    domain_start: *mut INT,
) {
    let mut last_tld: *const WCHAR = core::ptr::null();
    let mut sec_last_tld: *const WCHAR = core::ptr::null();
    let mut end: *const WCHAR = core::ptr::null();
    let mut p: *const WCHAR = core::ptr::null();

    end = host
        .offset(host_len as isize)
        .offset(-(1 as isize));

    *domain_start = -(1 as INT);

    if host_len < (4 as DWORD) {
        return;
    }

    sec_last_tld = core::ptr::null();
    last_tld = sec_last_tld;
    p = host;
    while p <= end {
        if *p == ('.' as WCHAR) {
            sec_last_tld = last_tld;
            last_tld = p;
        }
        p = p.offset(1);
    }

    if last_tld.is_null() {
        return;
    }

    if sec_last_tld.is_null() {
        if (last_tld.offset_from(host) as isize) == (0 as isize) {
            if ((end.offset_from(last_tld.offset(-(1 as isize)))) as isize)
                < (3 as isize)
            {
                return;
            }
        } else if (last_tld.offset_from(host) as isize) == (3 as isize) {
            let mut i: DWORD = 0;

            i = 0 as DWORD;
            while (i as usize) < (ARRAY_SIZE!(recognized_tlds) as usize) {
                if StrCmpNIW(
                    host as LPCWSTR,
                    &raw const (*(&raw const recognized_tlds as *const C2RustUnnamed_31)
                        .offset(i as isize))
                    .tld_name as LPCWSTR,
                    3 as INT,
                ) == 0
                {
                    return;
                }
                i = i.wrapping_add(1);
            }
        } else if (last_tld.offset_from(host) as isize) < (3 as isize) {
            p = host;
            while p < last_tld {
                if is_ascii(*p) == 0 {
                    break;
                }
                p = p.offset(1);
            }

            if p == last_tld {
                return;
            }
        }

        *domain_start = 0 as INT;
    } else if ((end
        .offset(1 as isize)
        .offset_from(last_tld)) as isize)
        > (3 as isize)
    {
        *domain_start = (sec_last_tld
            .offset(1 as isize)
            .offset_from(host)) as INT;
    } else if ((last_tld
        .offset_from(sec_last_tld.offset(1 as isize))) as isize)
        < (4 as isize)
    {
        let mut i_0: DWORD = 0;

        if ((last_tld.offset_from(sec_last_tld.offset(1 as isize)))
            as isize)
            == (3 as isize)
        {
            i_0 = 0 as DWORD;
            while (i_0 as usize) < (ARRAY_SIZE!(recognized_tlds) as usize) {
                if StrCmpNIW(
                    sec_last_tld.offset(1 as isize),
                    &raw const (*(&raw const recognized_tlds as *const C2RustUnnamed_31)
                        .offset(i_0 as isize))
                    .tld_name as LPCWSTR,
                    3 as INT,
                ) == 0
                {
                    p = sec_last_tld;
                    while p > host {
                        if *p.offset(-(1 as isize)) == ('.' as WCHAR) {
                            break;
                        }
                        p = p.offset(-1);
                    }
                    *domain_start = p.offset_from(host) as INT;
                    WINE_TRACE!("Found domain name %s\n", debugstr_wn( host.offset(*domain_start as isize), host .offset(host_len as isize) .offset_from(host.offset(*domain_start as isize)) as ::core::ffi::c_longlong as ::core::ffi::c_int, ));
                    return;
                }
                i_0 = i_0.wrapping_add(1);
            }

            *domain_start = (sec_last_tld
                .offset(1 as isize)
                .offset_from(host)) as INT;
        } else {
            p = sec_last_tld;
            while p > host {
                if *p.offset(-(1 as isize)) == ('.' as WCHAR) {
                    break;
                }
                p = p.offset(-1);
            }
            *domain_start = p.offset_from(host) as INT;
        }
    } else {
        *domain_start = (sec_last_tld
            .offset(1 as isize)
            .offset_from(host)) as INT;
    }

    WINE_TRACE!("Found domain name %s\n", debugstr_wn( host.offset(*domain_start as isize), host.offset(host_len as isize) .offset_from(host.offset(*domain_start as isize)) as ::core::ffi::c_longlong as ::core::ffi::c_int, ));
}

unsafe extern "C" fn remove_dot_segments(mut path: *mut WCHAR, mut path_len: DWORD) -> DWORD {
    let mut out: *mut WCHAR = path;
    let mut in_0: *const WCHAR = out;
    let mut end: *const WCHAR = out.offset(path_len as isize);
    let mut len: DWORD = 0;
    while in_0 < end {
        while in_0 < end && is_slash(*in_0) == 0 {
            let fresh15 = in_0;
            in_0 = in_0.offset(1);
            let fresh16 = out;
            out = out.offset(1);
            *fresh16 = *fresh15;
        }
        if in_0 == end {
            break;
        }
        let fresh17 = in_0;
        in_0 = in_0.offset(1);
        let fresh18 = out;
        out = out.offset(1);
        *fresh18 = *fresh17;
        while in_0 < end {
            if *in_0 as ::core::ffi::c_int != '.' as i32 {
                break;
            }
            if in_0.offset(1 as isize) == end {
                in_0 = in_0.offset(1);
                break;
            } else if is_slash(*in_0.offset(1 as isize)) != 0 {
                in_0 = in_0.offset(2 as isize);
            } else {
                if *in_0.offset(1 as isize) as ::core::ffi::c_int
                    != '.' as i32
                    || in_0.offset(2 as isize) != end
                        && is_slash(*in_0.offset(2 as isize)) == 0
                {
                    break;
                }
                if out > path.offset(1 as isize) && {
                    out = out.offset(-1);
                    is_slash(*out) != 0
                } {
                    out = out.offset(-1);
                }
                while out > path && {
                    out = out.offset(-1);
                    is_slash(*out) == 0
                } {}
                if is_slash(*out) != 0 {
                    out = out.offset(1);
                }
                in_0 = in_0.offset(2 as isize);
                if in_0 != end {
                    in_0 = in_0.offset(1);
                }
            }
        }
    }
    len = out.offset_from(path) as ::core::ffi::c_longlong as DWORD;
    WINE_TRACE!("(%p %ld): Path after dot segments removed %s len=%ld\n", path, path_len, debugstr_wn(path, len as ::core::ffi::c_int), len);
    return len;
}

unsafe extern "C" fn find_file_extension(path: *const WCHAR, path_len: DWORD) -> INT {
    let mut end: *const WCHAR = path.offset(path_len as isize - 1 as isize);
    while end >= path && *end != '/' as u16 && *end != '\\' as u16 {
        if *end == '.' as u16 {
            return end.offset_from(path) as INT;
        }
        end = end.offset(-1);
    }

    return -(1 as INT);
}

unsafe extern "C" fn pre_process_uri(uri: LPCWSTR) -> BSTR {
    let mut start: *const WCHAR;
    let mut end: *const WCHAR;
    let mut ptr: *const WCHAR;
    let mut ptr2: *mut WCHAR;
    let mut len: DWORD;
    let mut ret: BSTR;

    start = uri;
    /* Skip leading controls and whitespace. */
    while *start != 0 && (iswcntrl((*start as u32) as u16) != 0 || iswspace((*start as u32) as u16) != 0) {
        start = start.offset(1);
    }

    /* URI consisted only of control/whitespace. */
    if *start == 0 {
        return SysAllocStringLen(core::ptr::null_mut(), 0);
    }

    end = start.offset(lstrlenW(start) as isize);
    loop {
        end = end.offset(-1);
        if !(end > start && (iswcntrl((*end as u32) as u16) != 0 || iswspace((*end as u32) as u16) != 0)) {
            break;
        }
    }

    end = end.offset(1);
    len = end.offset_from(start) as core::ffi::c_longlong as DWORD;
    ptr = start;
    while ptr < end {
        if iswcntrl((*ptr as u32) as u16) != 0 {
            len = len.wrapping_sub(1);
        }
        ptr = ptr.offset(1);
    }

    ret = SysAllocStringLen(core::ptr::null_mut(), len as UINT);
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    ptr = start;
    ptr2 = ret as *mut WCHAR;
    while ptr < end {
        if iswcntrl((*ptr as u32) as u16) == 0 {
            *ptr2 = *ptr;
            ptr2 = ptr2.offset(1);
        }
        ptr = ptr.offset(1);
    }

    return ret;
}

unsafe extern "C" fn ui2ipv4(mut dest: *mut WCHAR, mut address: UINT) -> DWORD {
    let mut ret: DWORD = 0;
    let mut digits: [UCHAR; 4] = [0; 4];

    digits[0] = ((address >> 24) & 0xff) as UCHAR;
    digits[1] = ((address >> 16) & 0xff) as UCHAR;
    digits[2] = ((address >> 8) & 0xff) as UCHAR;
    digits[3] = (address & 0xff) as UCHAR;

    if dest.is_null() {
        let mut tmp: [WCHAR; 16] = [0; 16];
        ret = swprintf(
            tmp.as_mut_ptr(),
            (ARRAY_SIZE!(tmp)) as _,
            RUSTCONV_WSTR_03971BB4A692.as_ptr(),
            digits[0] as ::core::ffi::c_int,
            digits[1] as ::core::ffi::c_int,
            digits[2] as ::core::ffi::c_int,
            digits[3] as ::core::ffi::c_int,
        ) as DWORD;
    } else {
        ret = swprintf(
            dest,
            16,
            RUSTCONV_WSTR_03971BB4A692.as_ptr(),
            digits[0] as ::core::ffi::c_int,
            digits[1] as ::core::ffi::c_int,
            digits[2] as ::core::ffi::c_int,
            digits[3] as ::core::ffi::c_int,
        ) as DWORD;
    }

    return ret;
}

unsafe extern "C" fn ui2str(dest: *mut WCHAR, value: UINT) -> DWORD {
    let mut ret: DWORD = 0;
    if dest.is_null() {
        let mut tmp: [WCHAR; 11] = [0; 11];
        ret = swprintf(
            core::ptr::addr_of_mut!(tmp) as *mut WCHAR,
            ARRAY_SIZE!(tmp) as size_t,
            RUSTCONV_WSTR_69A283E639E4.as_ptr(),
            value,
        ) as DWORD;
    } else {
        ret = swprintf(
            dest,
            11,
            RUSTCONV_WSTR_69A283E639E4.as_ptr(),
            value,
        ) as DWORD;
    }
    return ret;
}

unsafe extern "C" fn check_pct_encoded(ptr: *mut *const WCHAR) -> BOOL {
    let start: *const WCHAR = *ptr;

    if **ptr != '%' as u16 {
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).add(1);
    if is_hexdigit(**ptr) == 0 {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).add(1);
    if is_hexdigit(**ptr) == 0 {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).add(1);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn check_dec_octet(ptr: *mut *const WCHAR) -> BOOL {
    let mut c1: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut c2: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut c3: *const WCHAR = core::ptr::null::<WCHAR>();

    c1 = *ptr;
    if (*c1 as i32) < '0' as i32 || (*c1 as i32) > '9' as i32 {
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).offset(1);

    c2 = *ptr;
    if (*c2 as i32) < '0' as i32 || (*c2 as i32) > '9' as i32 {
        return (TRUE) as BOOL;
    }

    *ptr = (*ptr).offset(1);

    c3 = *ptr;
    if (*c3 as i32) < '0' as i32 || (*c3 as i32) > '9' as i32 {
        return (TRUE) as BOOL;
    }

    if (*c1 as i32) >= '2' as i32
        && (*c2 as i32) >= '5' as i32
        && (*c3 as i32) >= '5' as i32
    {
        *ptr = c1;
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).offset(1);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn check_implicit_ipv4(ptr: *mut *const WCHAR, val: *mut UINT) -> BOOL {
    let start: *const WCHAR = *ptr;
    let mut ret: ULONGLONG = 0 as ULONGLONG;
    *val = 0 as UINT;

    while is_num(**ptr) != 0 {
        ret = ret
            .wrapping_mul(10 as ULONGLONG)
            .wrapping_add((**ptr as ::core::ffi::c_int - '0' as i32) as ULONGLONG);

        if ret > UINT_MAX as ULONGLONG {
            *ptr = start;
            return (FALSE) as BOOL;
        }
        *ptr = (*ptr).offset(1);
    }

    if *ptr == start {
        return (FALSE) as BOOL;
    }

    *val = ret as UINT;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn check_ipv4address(ptr: *mut *const WCHAR, strict: BOOL) -> BOOL {
    let start: *const WCHAR = *ptr;

    if check_dec_octet(ptr) == 0 {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    if **ptr != '.' as u16 {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).add(1);
    if check_dec_octet(ptr) == 0 {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    if **ptr != '.' as u16 {
        if strict != 0 {
            *ptr = start;
            return (FALSE) as BOOL;
        } else {
            return (TRUE) as BOOL;
        }
    }

    *ptr = (*ptr).add(1);
    if check_dec_octet(ptr) == 0 {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    if **ptr != '.' as u16 {
        if strict != 0 {
            *ptr = start;
            return FALSE as BOOL;
        } else {
            return TRUE as BOOL;
        }
    }

    *ptr = (*ptr).add(1);
    if check_dec_octet(ptr) == 0 {
        *ptr = start;
        return FALSE as BOOL;
    }

    /* Found a four digit ip address. */
    return TRUE as BOOL;
}

unsafe extern "C" fn parse_scheme_name(ptr: *mut *const WCHAR, data: *mut parse_data, extras: DWORD) -> BOOL {
    let start: *const WCHAR = *ptr;
    (*data).scheme = core::ptr::null();
    (*data).scheme_len = 0;
    while **ptr != 0 {
        if **ptr == '*' as WCHAR && *ptr == start {
            *ptr = (*ptr).offset(1);
            break;
        } else {
            if is_num(**ptr) == 0
                && is_alpha(**ptr) == 0
                && **ptr != '+' as WCHAR
                && **ptr != '-' as WCHAR
                && **ptr != '.' as WCHAR
            {
                break;
            }
            *ptr = (*ptr).offset(1);
        }
    }
    if *ptr == start {
        return (FALSE) as BOOL;
    }
    if **ptr != ':' as WCHAR && !((extras & ALLOW_NULL_TERM_SCHEME) != 0 && **ptr == 0) {
        *ptr = start;
        return (FALSE) as BOOL;
    }
    (*data).scheme = start;
    (*data).scheme_len = (*ptr).offset_from(start) as DWORD;
    *ptr = (*ptr).offset(1);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_scheme_type(data: *mut parse_data) -> BOOL {
    /* If there's scheme data then see if it's a recognized scheme. */
    if !(*data).scheme.is_null() && (*data).scheme_len != 0 {
        let mut i: DWORD;

        i = 0;
        while (i as usize) < ARRAY_SIZE!(recognized_schemes) as usize {
            if lstrlenW(core::ptr::addr_of!(recognized_schemes[i as usize].scheme_name) as LPCWSTR) as DWORD
                == (*data).scheme_len
            {
                /* Has to be a case insensitive compare. */
                if StrCmpNIW(
                    core::ptr::addr_of!(recognized_schemes[i as usize].scheme_name) as LPCWSTR,
                    (*data).scheme as LPCWSTR,
                    (*data).scheme_len as INT,
                ) == 0
                {
                    (*data).scheme_type = recognized_schemes[i as usize].scheme;
                    return (TRUE) as BOOL;
                }
            }
            i = i.wrapping_add(1);
        }

        /* If we get here it means it's not a recognized scheme. */
        (*data).scheme_type = URL_SCHEME_UNKNOWN;
        return (TRUE) as BOOL;
    } else if (*data).is_relative != 0 {
        /* Relative URI's have no scheme. */
        (*data).scheme_type = URL_SCHEME_UNKNOWN;
        return (TRUE) as BOOL;
    } else {
        /* Should never reach here! what happened... */

        return (FALSE) as BOOL;
    }
}

unsafe extern "C" fn parse_scheme(
    mut ptr: *mut *const WCHAR,
    mut data: *mut parse_data,
    mut flags: DWORD,
    mut extras: DWORD,
) -> BOOL {
    /* First check to see if the uri could implicitly be a file path. */
    if is_implicit_file_path(*ptr) != 0 {
        if (flags & (Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME as DWORD)) != 0 {
            (*data).scheme = RUSTCONV_WSTR_08784EFC934C.as_ptr();
            (*data).scheme_len = lstrlenW(RUSTCONV_WSTR_08784EFC934C.as_ptr()) as DWORD;
            (*data).has_implicit_scheme = (TRUE as i32);
            TRACE!("(%p %p %lx): URI is an implicit file path.\n", ptr, data, flags);
        } else {
            /* Windows does not consider anything that can implicitly be a file
             * path to be a valid URI if the ALLOW_IMPLICIT_FILE_SCHEME flag is not set...
             */
            TRACE!("(%p %p %lx): URI is implicitly a file path, but, the ALLOW_IMPLICIT_FILE_SCHEME flag wasn't set.\n", ptr, data, flags);
            return (FALSE) as BOOL;
        }
    } else if parse_scheme_name(ptr, data, extras) == 0 {
        /* No scheme was found, this means it could be:
         *      a) an implicit Wildcard scheme
         *      b) a relative URI
         *      c) an invalid URI.
         */
        if (flags & (Uri_CREATE_ALLOW_IMPLICIT_WILDCARD_SCHEME as DWORD)) != 0 {
            (*data).scheme = RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr();
            (*data).scheme_len = lstrlenW(RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr()) as DWORD;
            (*data).has_implicit_scheme = (TRUE as i32);
            TRACE!("(%p %p %lx): URI is an implicit wildcard scheme.\n", ptr, data, flags);
        } else if (flags & (Uri_CREATE_ALLOW_RELATIVE as DWORD)) != 0 {
            (*data).is_relative = (TRUE as i32);
            TRACE!("(%p %p %lx): URI is relative.\n", ptr, data, flags);
        } else {
            TRACE!("(%p %p %lx): Malformed URI found. Unable to deduce scheme name.\n", ptr, data, flags);
            return (FALSE) as BOOL;
        }
    }

    if (*data).is_relative == 0 {
        TRACE!(
            "(%p %p %lx): Found scheme=%s scheme_len=%ld\n",
            ptr,
            data,
            flags,
            debugstr_wn((*data).scheme, (*data).scheme_len as i32),
            (*data).scheme_len
        );
    }

    if parse_scheme_type(data) == 0 {
        return (FALSE) as BOOL;
    }

    TRACE!(
        "(%p %p %lx): Assigned %d as the URL_SCHEME.\n",
        ptr,
        data,
        flags,
        (*data).scheme_type as i32
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_username(ptr: *mut *const WCHAR, data: *mut parse_data, flags: DWORD, extras: DWORD) -> BOOL {
    (*data).username = *ptr;
    while **ptr != ':' as WCHAR && **ptr != '@' as WCHAR {
        if **ptr == '%' as WCHAR {
            if !(check_pct_encoded(ptr) == 0) {
                continue;
            }
            if (*data).scheme_type as ::core::ffi::c_int != URL_SCHEME_UNKNOWN {
                *ptr = (*data).username;
                (*data).username = ::core::ptr::null::<WCHAR>();
                return (FALSE) as BOOL;
            }
        } else if (extras & ALLOW_NULL_TERM_USER_NAME) != 0 && **ptr == 0 {
            break;
        } else if is_auth_delim(
            **ptr,
            ((*data).scheme_type as ::core::ffi::c_int != URL_SCHEME_UNKNOWN) as BOOL,
        ) != 0
        {
            *ptr = (*data).username;
            (*data).username = ::core::ptr::null::<WCHAR>();
            return (FALSE) as BOOL;
        }

        *ptr = (*ptr).offset(1);
    }
    (*data).username_len = (*ptr).offset_from((*data).username) as DWORD;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_password(
    ptr: *mut *const WCHAR,
    data: *mut parse_data,
    flags: DWORD,
    extras: DWORD,
) -> BOOL {
    (*data).password = *ptr;

    while **ptr as ::core::ffi::c_int != '@' as ::core::ffi::c_int {
        if **ptr as ::core::ffi::c_int == '%' as ::core::ffi::c_int {
            if !(check_pct_encoded(ptr) != 0) {
                if (*data).scheme_type as ::core::ffi::c_int
                    != URL_SCHEME_UNKNOWN as ::core::ffi::c_int
                {
                    *ptr = (*data).password;
                    (*data).password = core::ptr::null_mut::<WCHAR>();
                    return FALSE as BOOL;
                }
            } else {
                continue;
            }
        } else if (extras & (ALLOW_NULL_TERM_PASSWORD as DWORD)) != 0 && **ptr == 0 {
            break;
        } else if is_auth_delim(
            **ptr,
            ((*data).scheme_type as ::core::ffi::c_int
                != URL_SCHEME_UNKNOWN as ::core::ffi::c_int) as BOOL,
        ) != 0
        {
            *ptr = (*data).password;
            (*data).password = core::ptr::null_mut::<WCHAR>();
            return FALSE as BOOL;
        }

        *ptr = (*ptr).offset(1);
    }

    (*data).password_len = (*ptr).offset_from((*data).password) as DWORD;
    return TRUE as BOOL;
}

unsafe extern "C" fn parse_userinfo(ptr: *mut *const WCHAR, data: *mut parse_data, flags: DWORD) {
    let start: *const WCHAR = *ptr;

    if parse_username(ptr, data, flags, 0 as DWORD) == 0 {
        TRACE!("(%p %p %lx): URI contained no userinfo.\n", ptr, data, flags);
        return;
    }

    if **ptr == ':' as WCHAR {
        *ptr = (*ptr).add(1);
        if parse_password(ptr, data, flags, 0 as DWORD) == 0 {
            *ptr = start;
            (*data).username = core::ptr::null();
            (*data).username_len = 0 as DWORD;
            TRACE!("(%p %p %lx): URI contained no userinfo.\n", ptr, data, flags);
            return;
        }
    }

    if **ptr != '@' as WCHAR {
        *ptr = start;
        (*data).username = core::ptr::null();
        (*data).username_len = 0 as DWORD;
        (*data).password = core::ptr::null();
        (*data).password_len = 0 as DWORD;
        TRACE!("(%p %p %lx): URI contained no userinfo.\n", ptr, data, flags);
        return;
    }

    if !(*data).username.is_null() {
        TRACE!(
            "(%p %p %lx): Found username %s len=%ld.\n",
            ptr,
            data,
            flags,
            debugstr_wn((*data).username, (*data).username_len as core::ffi::c_int),
            (*data).username_len
        );
    }

    if !(*data).password.is_null() {
        TRACE!(
            "(%p %p %lx): Found password %s len=%ld.\n",
            ptr,
            data,
            flags,
            debugstr_wn((*data).password, (*data).password_len as core::ffi::c_int),
            (*data).password_len
        );
    }

    *ptr = (*ptr).add(1);
}

unsafe extern "C" fn parse_port(mut ptr: *mut *const WCHAR, mut data: *mut parse_data) -> BOOL {
    let mut port: UINT = 0 as UINT;
    (*data).port = *ptr;
    while is_auth_delim(
        **ptr,
        (((*data).scheme_type as ::core::ffi::c_int != URL_SCHEME_UNKNOWN as ::core::ffi::c_int)
            as ::core::ffi::c_int) as BOOL,
    ) == 0
    {
        if is_num(**ptr) == 0 {
            *ptr = (*data).port;
            (*data).port = ::core::ptr::null::<WCHAR>();
            return FALSE as BOOL;
        }
        port = port
            .wrapping_mul(10 as UINT)
            .wrapping_add((**ptr as ::core::ffi::c_int - '0' as ::core::ffi::c_int) as UINT);
        if port > USHRT_MAX as UINT {
            *ptr = (*data).port;
            (*data).port = ::core::ptr::null::<WCHAR>();
            return FALSE as BOOL;
        }
        *ptr = (*ptr).offset(1);
    }
    (*data).has_port = TRUE as BOOL;
    (*data).port_value = port as DWORD;
    (*data).port_len = (*ptr).offset_from((*data).port) as ::core::ffi::c_longlong as DWORD;
    WINE_TRACE!("(%p %p): Found port %s len=%ld value=%lu\n", ptr, data, debugstr_wn((*data).port, (*data).port_len as ::core::ffi::c_int), (*data).port_len, (*data).port_value);
    return TRUE as BOOL;
}

unsafe extern "C" fn parse_ipv4address(
    mut ptr: *mut *const WCHAR,
    mut data: *mut parse_data,
) -> BOOL {
    let is_unknown: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        == URL_SCHEME_UNKNOWN as ::core::ffi::c_int)
        as ::core::ffi::c_int;
    (*data).host = *ptr;
    if check_ipv4address(ptr, (FALSE) as BOOL) == 0 {
        if check_implicit_ipv4(ptr, &raw mut (*data).implicit_ipv4) == 0 {
            WINE_TRACE!("(%p %p): URI didn't contain anything looking like an IPv4 address.\n", ptr, data);
            *ptr = (*data).host;
            (*data).host = ::core::ptr::null::<WCHAR>();
            return (FALSE) as BOOL;
        } else {
            (*data).has_implicit_ip = (TRUE as i32);
        }
    }
    (*data).host_len = (*ptr).offset_from((*data).host) as ::core::ffi::c_longlong as DWORD;
    (*data).host_type = Uri_HOST_IPV4;
    if **ptr as ::core::ffi::c_int == ':' as i32 {
        *ptr = (*ptr).offset(1);
        if parse_port(ptr, data) == 0 {
            *ptr = (*data).host;
            (*data).host = ::core::ptr::null::<WCHAR>();
            return (FALSE) as BOOL;
        }
    } else if is_auth_delim(**ptr, (is_unknown == 0) as ::core::ffi::c_int) == 0 {
        *ptr = (*data).host;
        (*data).host = ::core::ptr::null::<WCHAR>();
        (*data).has_implicit_ip = (FALSE as i32);
        return (FALSE) as BOOL;
    }
    WINE_TRACE!("(%p %p): IPv4 address found. host=%s host_len=%ld host_type=%d\n", ptr, data, debugstr_wn((*data).host, (*data).host_len as ::core::ffi::c_int), (*data).host_len, (*data).host_type as ::core::ffi::c_uint);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_reg_name(ptr: *mut *const WCHAR, data: *mut parse_data, extras: DWORD) -> BOOL {
    let has_start_bracket: BOOL = (**ptr == '[' as WCHAR) as BOOL;
    let known_scheme: BOOL = ((*data).scheme_type != URL_SCHEME_UNKNOWN) as BOOL;
    let is_res: BOOL = ((*data).scheme_type == URL_SCHEME_RES) as BOOL;
    let mut inside_brackets: BOOL = has_start_bracket;

    /* res URIs don't have ports. */
    let mut ignore_col: BOOL = (((extras & IGNORE_PORT_DELIMITER as DWORD) != 0) || is_res != 0) as BOOL;

    /* We have to be careful with file schemes. */
    if (*data).scheme_type == URL_SCHEME_FILE {
        if is_drive_path(*ptr) != 0 {
            /* Regular old drive paths have no host type (or host name). */
            (*data).host_type = Uri_HOST_UNKNOWN;
            (*data).host = *ptr;
            (*data).host_len = 0 as DWORD;
            return (TRUE) as BOOL;
        } else if is_unc_path(*ptr) != 0 {
            /* Skip past the "\\" of a UNC path. */
            *ptr = (*ptr).offset(2 as isize);
        }
    }

    (*data).host = *ptr;

    /* For res URIs, everything before the first '/' is
     * considered the host.
     */
    while (is_res == 0 && is_auth_delim(**ptr, known_scheme) == 0)
        || (is_res != 0 && **ptr != 0 && **ptr != '/' as WCHAR)
    {
        if **ptr == ':' as WCHAR && ignore_col == 0 {
            /* We can ignore ':' if we are inside brackets.*/
            if inside_brackets == 0 {
                let tmp: *const WCHAR = *ptr;
                *ptr = (*ptr).add(1);

                /* Attempt to parse the port. */
                if parse_port(ptr, data) == 0 {
                    /* Windows expects there to be a valid port for known scheme types. */
                    if (*data).scheme_type != URL_SCHEME_UNKNOWN {
                        *ptr = (*data).host;
                        (*data).host = core::ptr::null_mut();
                        return (FALSE) as BOOL;
                    } else {
                        /* Windows gives up on trying to parse a port when it
                         * encounters an invalid port.
                         */
                        ignore_col = (TRUE) as BOOL;
                    }
                } else {
                    (*data).host_len = tmp.offset_from((*data).host) as DWORD;
                    break;
                }
            }
        } else if **ptr == '%' as WCHAR && (known_scheme != 0 && is_res == 0) {
            /* Has to be a legit % encoded value. */
            if check_pct_encoded(ptr) == 0 {
                *ptr = (*data).host;
                (*data).host = core::ptr::null_mut();
                return (FALSE) as BOOL;
            } else {
                continue;
            }
        } else if is_res != 0 && is_forbidden_dos_path_char(**ptr) != 0 {
            *ptr = (*data).host;
            (*data).host = core::ptr::null_mut();
            return (FALSE) as BOOL;
        } else if **ptr == ']' as WCHAR {
            inside_brackets = (FALSE) as BOOL;
        } else if **ptr == '[' as WCHAR {
            inside_brackets = (TRUE) as BOOL;
        }

        *ptr = (*ptr).add(1);
    }

    if has_start_bracket != 0 {
        /* Make sure the last character of the host wasn't a ']'. */
        if *(*ptr).offset(-(1 as isize)) == ']' as WCHAR {
            *ptr = (*data).host;
            (*data).host = core::ptr::null_mut();
            return (FALSE) as BOOL;
        }
    }

    /* Don't overwrite our length if we found a port earlier. */
    if (*data).port.is_null() {
        (*data).host_len = (*ptr).offset_from((*data).host) as DWORD;
    }

    /* If the host is empty, then it's an unknown host type. */
    if (*data).host_len == 0 as DWORD || is_res != 0 {
        (*data).host_type = Uri_HOST_UNKNOWN;
    } else {
        let mut i: u32 = 0 as u32;

        (*data).host_type = Uri_HOST_DNS;

        while (i as DWORD) < (*data).host_len {
            if is_ascii(*(*data).host.offset(i as isize)) == 0 {
                (*data).host_type = Uri_HOST_IDN;
                break;
            }
            i = i.wrapping_add(1);
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_ipv6address(ptr: *mut *const WCHAR, data: *mut parse_data) -> BOOL {
    let mut terminator: *const WCHAR = core::ptr::null();
    if RtlIpv6StringToAddressW(*ptr, core::ptr::addr_of_mut!(terminator), core::ptr::addr_of_mut!((*data).ipv6_address)) != 0 {
        return (FALSE) as BOOL;
    }
    if *terminator != (']' as u16)
        && is_auth_delim(*terminator, ((*data).scheme_type as i32 != URL_SCHEME_UNKNOWN) as BOOL) == 0
    {
        return (FALSE) as BOOL;
    }

    *ptr = terminator;
    (*data).host_type = Uri_HOST_IPV6;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_ipvfuture(mut ptr: *mut *const WCHAR, mut data: *mut parse_data) -> BOOL {
    let mut start: *const WCHAR = *ptr;

    /* IPvFuture has to start with a 'v' or 'V'. */
    if (**ptr as i32) != ('v' as i32) && (**ptr as i32) != ('V' as i32) {
        return (FALSE) as BOOL;
    }

    /* Following the v there must be at least 1 hex digit. */
    *ptr = (*ptr).offset(1);
    if is_hexdigit(**ptr) == 0 {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).offset(1);
    while is_hexdigit(**ptr) != 0 {
        *ptr = (*ptr).offset(1);
    }

    /* End of the hexdigit sequence must be a '.' */
    if (**ptr as i32) != ('.' as i32) {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).offset(1);
    if is_unreserved(**ptr) == 0
        && is_subdelim(**ptr) == 0
        && (**ptr as i32) != (':' as i32)
    {
        *ptr = start;
        return (FALSE) as BOOL;
    }

    *ptr = (*ptr).offset(1);
    while is_unreserved(**ptr) != 0
        || is_subdelim(**ptr) != 0
        || (**ptr as i32) == (':' as i32)
    {
        *ptr = (*ptr).offset(1);
    }

    (*data).host_type = Uri_HOST_UNKNOWN;

    WINE_TRACE!("(%p %p): Parsed IPvFuture address %s len=%d\n", ptr, data, debugstr_wn(start, (*ptr).offset_from(start) as i64 as i32), (*ptr).offset_from(start) as i64 as i32);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_ip_literal(
    mut ptr: *mut *const WCHAR,
    mut data: *mut parse_data,
    mut extras: DWORD,
) -> BOOL {
    (*data).host = *ptr;

    if (**ptr as ::core::ffi::c_int != '[' as i32)
        && ((extras & ALLOW_BRACKETLESS_IP_LITERAL) == 0)
    {
        (*data).host = ::core::ptr::null::<WCHAR>();
        return (FALSE) as BOOL;
    } else if **ptr as ::core::ffi::c_int == '[' as i32 {
        *ptr = (*ptr).offset(1);
    }

    if parse_ipv6address(ptr, data) == 0 {
        if ((extras & SKIP_IP_FUTURE_CHECK) != 0)
            || (parse_ipvfuture(ptr, data) == 0)
        {
            *ptr = (*data).host;
            (*data).host = ::core::ptr::null::<WCHAR>();
            return (FALSE) as BOOL;
        }
    }

    if (**ptr as ::core::ffi::c_int != ']' as i32)
        && ((extras & ALLOW_BRACKETLESS_IP_LITERAL) == 0)
    {
        *ptr = (*data).host;
        (*data).host = ::core::ptr::null::<WCHAR>();
        return (FALSE) as BOOL;
    } else if (**ptr == 0) && ((extras & ALLOW_BRACKETLESS_IP_LITERAL) != 0) {
        /* The IP literal didn't contain brackets and was followed by
         * a NULL terminator, so no reason to even check the port.
         */
        (*data).host_len = (*ptr).offset_from((*data).host) as DWORD;
        return (TRUE) as BOOL;
    }

    *ptr = (*ptr).offset(1);
    if **ptr as ::core::ffi::c_int == ':' as i32 {
        *ptr = (*ptr).offset(1);
        /* If a valid port is not found, then let it trickle down to
         * parse_reg_name.
         */
        if parse_port(ptr, data) == 0 {
            *ptr = (*data).host;
            (*data).host = ::core::ptr::null::<WCHAR>();
            return (FALSE) as BOOL;
        }
    } else {
        (*data).host_len = (*ptr).offset_from((*data).host) as DWORD;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_host(ptr: *mut *const WCHAR, data: *mut parse_data, extras: DWORD) -> BOOL {
    if parse_ip_literal(ptr, data, extras) == 0 {
        if parse_ipv4address(ptr, data) == 0 {
            if parse_reg_name(ptr, data, extras) == 0 {
                return (FALSE) as BOOL;
            }
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_authority(ptr: *mut *const WCHAR, data: *mut parse_data, flags: DWORD) -> BOOL {
    parse_userinfo(ptr, data, flags);

    /* Parsing the port will happen during one of the host parsing
     * routines (if the URI has a port).
     */
    if parse_host(ptr, data, 0) == 0 {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_path_hierarchical(ptr: *mut *const WCHAR, data: *mut parse_data, flags: DWORD) -> BOOL {
    let mut start: *const WCHAR = *ptr;
    let is_file: BOOL = ((*data).scheme_type == URL_SCHEME_FILE) as BOOL;

    if is_path_delim((*data).scheme_type, **ptr) != 0 {
        if (*data).scheme_type == URL_SCHEME_WILDCARD && (*data).must_have_path == 0 {
            (*data).path = core::ptr::null_mut();
            (*data).path_len = 0;
        } else if !(flags & Uri_CREATE_NO_CANONICALIZE != 0) {
            /* If the path component is empty, then a '/' is added. */
            (*data).path = RUSTCONV_WSTR_BCE941D196C2.as_ptr();
            (*data).path_len = 1;
        }
    } else {
        while is_path_delim((*data).scheme_type, **ptr) == 0 {
            if **ptr == '%' as WCHAR && (*data).scheme_type != URL_SCHEME_UNKNOWN && is_file == 0 {
                if !(check_pct_encoded(ptr) == 0) {
                    continue;
                } else {
                    *ptr = start;
                    return (FALSE) as BOOL;
                }
            } else if is_forbidden_dos_path_char(**ptr) != 0 && is_file != 0 &&
                      (flags & Uri_CREATE_FILE_USE_DOS_PATH != 0) {
                /* File schemes with USE_DOS_PATH set aren't allowed to have
                 * a '<' or '>' or '\"' appear in them.
                 */
                *ptr = start;
                return (FALSE) as BOOL;
            } else if **ptr == '\\' as WCHAR {
                /* Not allowed to have a backslash if NO_CANONICALIZE is set
                 * and the scheme is known type (but not a file scheme).
                 */
                if flags & Uri_CREATE_NO_CANONICALIZE != 0 {
                    if (*data).scheme_type != URL_SCHEME_FILE &&
                       (*data).scheme_type != URL_SCHEME_UNKNOWN {
                        *ptr = start;
                        return (FALSE) as BOOL;
                    }
                }
            }

            *ptr = (*ptr).add(1);
        }

        /* The only time a URI doesn't have a path is when
         * the NO_CANONICALIZE flag is set and the raw URI
         * didn't contain one.
         */
        if *ptr == start {
            (*data).path = core::ptr::null_mut();
            (*data).path_len = 0;
        } else {
            (*data).path = start;
            (*data).path_len = (*ptr).offset_from(start) as DWORD;
        }
    }

    if !(*data).path.is_null() {
        TRACE!("(%p %p %lx): Parsed path %s len=%ld\n", ptr, data, flags,
            debugstr_wn((*data).path, (*data).path_len as i32), (*data).path_len);
    } else {
        TRACE!("(%p %p %lx): The URI contained no path\n", ptr, data, flags);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_path_opaque(
    mut ptr: *mut *const WCHAR,
    mut data: *mut parse_data,
    mut flags: DWORD,
) -> BOOL {
    let known_scheme: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        != URL_SCHEME_UNKNOWN) as ::core::ffi::c_int;
    let is_file: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        == URL_SCHEME_FILE) as ::core::ffi::c_int;
    let is_mailto: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        == URL_SCHEME_MAILTO) as ::core::ffi::c_int;
    if is_mailto != 0
        && *(*ptr).offset(0) as ::core::ffi::c_int == '/' as i32
        && *(*ptr).offset(1) as ::core::ffi::c_int == '/' as i32
    {
        if *(*ptr).offset(2) != 0 {
            (*data).path = (*ptr).offset(2);
        } else {
            (*data).path = ::core::ptr::null::<WCHAR>();
        }
    } else {
        (*data).path = *ptr;
    }
    while is_path_delim((*data).scheme_type, **ptr) == 0 {
        if **ptr as ::core::ffi::c_int == '%' as i32 && known_scheme != 0 {
            if !(check_pct_encoded(ptr) == 0) {
                continue;
            }
            *ptr = (*data).path;
            (*data).path = ::core::ptr::null::<WCHAR>();
            return (FALSE) as BOOL;
        } else {
            if is_forbidden_dos_path_char(**ptr) != 0
                && is_file != 0
                && (flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD) != 0
            {
                *ptr = (*data).path;
                (*data).path = ::core::ptr::null::<WCHAR>();
                return (FALSE) as BOOL;
            }
            *ptr = (*ptr).offset(1);
        }
    }
    if !(*data).path.is_null() {
        (*data).path_len = (*ptr).offset_from((*data).path) as ::core::ffi::c_longlong as DWORD;
    }
    WINE_TRACE!("(%p %p %lx): Parsed opaque URI path %s len=%ld\n", ptr, data, flags, debugstr_wn((*data).path, (*data).path_len as ::core::ffi::c_int), (*data).path_len);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_hierpart(
    mut ptr: *mut *const WCHAR,
    mut data: *mut parse_data,
    mut flags: DWORD,
) -> BOOL {
    let mut start: *const WCHAR = *ptr;

    (*data).must_have_path = (FALSE as i32);

    /* For javascript: URIs, simply set everything as a path */
    if (*data).scheme_type == URL_SCHEME_JAVASCRIPT {
        (*data).path = *ptr;
        (*data).path_len = lstrlenW(*ptr) as DWORD;
        (*data).is_opaque = (TRUE as i32);
        *ptr = (*ptr).offset((*data).path_len as isize);
        return (TRUE) as BOOL;
    }

    /* Checks if the authority information needs to be parsed. */
    if is_hierarchical_uri(ptr, data) != 0 {
        /* Only treat it as a hierarchical URI if the scheme_type is known or
         * the Uri_CREATE_NO_CRACK_UNKNOWN_SCHEMES flag is not set.
         */
        if (*data).scheme_type != URL_SCHEME_UNKNOWN
            || flags & Uri_CREATE_NO_CRACK_UNKNOWN_SCHEMES as DWORD == 0
        {
            (*data).is_opaque = (FALSE as i32);

            if (*data).scheme_type == URL_SCHEME_WILDCARD && (*data).has_implicit_scheme == 0 {
                if **ptr == '/' as WCHAR
                    && *(*ptr).offset(1) == '/' as WCHAR
                {
                    (*data).must_have_path = (TRUE as i32);
                    *ptr = (*ptr).offset(2);
                }
            }

            /* TODO: Handle hierarchical URI's, parse authority then parse the path. */
            if parse_authority(ptr, data, flags) == 0 {
                return (FALSE) as BOOL;
            }

            return parse_path_hierarchical(ptr, data, flags);
        } else {
            /* Reset ptr to its starting position so opaque path parsing
             * begins at the correct location.
             */
            *ptr = start;
        }
    }

    /* If it reaches here, then the URI will be treated as an opaque
     * URI.
     */

    (*data).is_opaque = (TRUE as i32);
    if parse_path_opaque(ptr, data, flags) == 0 {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_query(
    mut ptr: *mut *const WCHAR,
    mut data: *mut parse_data,
    mut flags: DWORD,
) -> BOOL {
    let known_scheme: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        != URL_SCHEME_UNKNOWN) as ::core::ffi::c_int;
    if **ptr as ::core::ffi::c_int != '?' as i32 {
        WINE_TRACE!("(%p %p %lx): URI didn't contain a query string.\n", ptr, data, flags);
        return (TRUE) as BOOL;
    }
    (*data).query = *ptr;
    *ptr = (*ptr).offset(1);
    while **ptr as ::core::ffi::c_int != 0 && **ptr as ::core::ffi::c_int != '#' as i32 {
        if **ptr as ::core::ffi::c_int == '%' as i32
            && known_scheme != 0
            && (flags & (Uri_CREATE_NO_DECODE_EXTRA_INFO as DWORD)) == 0
        {
            if !(check_pct_encoded(ptr) == 0) {
                continue;
            }
            *ptr = (*data).query;
            (*data).query = ::core::ptr::null::<WCHAR>();
            return (FALSE) as BOOL;
        } else {
            *ptr = (*ptr).offset(1);
        }
    }
    (*data).query_len = (*ptr).offset_from((*data).query) as ::core::ffi::c_longlong as DWORD;
    WINE_TRACE!("(%p %p %lx): Parsed query string %s len=%ld\n", ptr, data, flags, debugstr_wn((*data).query, (*data).query_len as ::core::ffi::c_int), (*data).query_len);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_fragment(
    mut ptr: *mut *const WCHAR,
    mut data: *mut parse_data,
    mut flags: DWORD,
) -> BOOL {
    let known_scheme: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        != URL_SCHEME_UNKNOWN as ::core::ffi::c_int) as ::core::ffi::c_int;
    if **ptr as ::core::ffi::c_int != '#' as i32 {
        WINE_TRACE!("(%p %p %lx): URI didn't contain a fragment.\n", ptr, data, flags);
        return (TRUE) as BOOL;
    }
    (*data).fragment = *ptr;
    *ptr = (*ptr).offset(1);
    while **ptr != 0 {
        if **ptr as ::core::ffi::c_int == '%' as i32
            && known_scheme != 0
            && flags & Uri_CREATE_NO_DECODE_EXTRA_INFO as DWORD == 0
        {
            if !(check_pct_encoded(ptr) == 0) {
                continue;
            }
            *ptr = (*data).fragment;
            (*data).fragment = ::core::ptr::null::<WCHAR>();
            return (FALSE) as BOOL;
        } else {
            *ptr = (*ptr).offset(1);
        }
    }
    (*data).fragment_len = (*ptr).offset_from((*data).fragment) as ::core::ffi::c_longlong as DWORD;
    WINE_TRACE!("(%p %p %lx): Parsed fragment %s len=%ld\n", ptr, data, flags, debugstr_wn((*data).fragment, (*data).fragment_len as ::core::ffi::c_int), (*data).fragment_len);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_uri(data: *mut parse_data, flags: DWORD) -> BOOL {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut pptr: *mut *const WCHAR = core::ptr::null_mut();

    ptr = (*data).uri as *const WCHAR;
    pptr = core::ptr::addr_of_mut!(ptr);

    if parse_scheme(pptr, data, flags, 0) == 0 {
        return (FALSE) as BOOL;
    }

    if parse_hierpart(pptr, data, flags) == 0 {
        return (FALSE) as BOOL;
    }

    if parse_query(pptr, data, flags) == 0 {
        return (FALSE) as BOOL;
    }

    if parse_fragment(pptr, data, flags) == 0 {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_username(
    data: *const parse_data,
    uri: *mut Uri,
    flags: DWORD,
    computeOnly: BOOL,
) -> BOOL {
    let mut ptr: *const WCHAR;

    if (*data).username.is_null() {
        (*uri).userinfo_start = -(1 as INT);
        return (TRUE) as BOOL;
    }

    (*uri).userinfo_start = (*uri).canon_len as INT;
    ptr = (*data).username;
    while ptr < (*data).username.offset((*data).username_len as isize) {
        'body: {
            if *ptr as ::core::ffi::c_int == '%' as ::core::ffi::c_int {
                /* Only decode % encoded values for known scheme types. */
                if (*data).scheme_type as ::core::ffi::c_int
                    != URL_SCHEME_UNKNOWN as ::core::ffi::c_int
                {
                    /* See if the value really needs decoding. */
                    let val: WCHAR = decode_pct_val(ptr);
                    if is_unreserved(val) != 0 {
                        if computeOnly == 0 {
                            *(*uri).canon_uri.offset((*uri).canon_len as isize) = val;
                        }

                        (*uri).canon_len = (*uri).canon_len.wrapping_add(1);

                        /* Move pass the hex characters. */
                        ptr = ptr.offset(2 as isize);
                        break 'body;
                    }
                }
            } else if is_ascii(*ptr) != 0
                && is_reserved(*ptr) == 0
                && is_unreserved(*ptr) == 0
                && *ptr as ::core::ffi::c_int != '\\' as ::core::ffi::c_int
            {
                /* Only percent encode forbidden characters if the NO_ENCODE_FORBIDDEN_CHARACTERS flag
                 * is NOT set.
                 */
                if (flags & (Uri_CREATE_NO_ENCODE_FORBIDDEN_CHARACTERS as DWORD)) == 0 {
                    if computeOnly == 0 {
                        pct_encode_val(
                            *ptr,
                            (*uri).canon_uri.offset((*uri).canon_len as isize),
                        );
                    }

                    (*uri).canon_len = (*uri).canon_len.wrapping_add(3 as DWORD);
                    break 'body;
                }
            }

            if computeOnly == 0 {
                /* Nothing special, so just copy the character over. */
                *(*uri).canon_uri.offset((*uri).canon_len as isize) = *ptr;
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
        }
        ptr = ptr.offset(1);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_password(data: *const parse_data, uri: *mut Uri, flags: DWORD, computeOnly: BOOL) -> BOOL {
    let mut ptr: *const WCHAR = core::ptr::null::<WCHAR>();

    if (*data).password.is_null() {
        (*uri).userinfo_split = -1;
        return (TRUE) as BOOL;
    }

    if (*uri).userinfo_start == -1 {
        /* Has a password, but, doesn't have a username. */
        (*uri).userinfo_start = (*uri).canon_len as INT;
    }

    (*uri).userinfo_split = (*uri).canon_len.wrapping_sub((*uri).userinfo_start as DWORD) as INT;

    /* Add the ':' to the userinfo component. */
    if computeOnly == 0 {
        *(*uri).canon_uri.offset((*uri).canon_len as isize) = ':' as WCHAR;
    }
    (*uri).canon_len = (*uri).canon_len.wrapping_add(1);

    ptr = (*data).password;
    while ptr < (*data).password.offset((*data).password_len as isize) {
        'body: {
            if *ptr == '%' as WCHAR {
                /* Only decode % encoded values for known scheme types. */
                if (*data).scheme_type != URL_SCHEME_UNKNOWN {
                    /* See if the value really needs decoding. */
                    let val: WCHAR = decode_pct_val(ptr);
                    if is_unreserved(val) != 0 {
                        if computeOnly == 0 {
                            *(*uri).canon_uri.offset((*uri).canon_len as isize) = val;
                        }

                        (*uri).canon_len = (*uri).canon_len.wrapping_add(1);

                        /* Move pass the hex characters. */
                        ptr = ptr.offset(2 as isize);
                        break 'body; // continue
                    }
                }
            } else if is_ascii(*ptr) != 0
                && is_reserved(*ptr) == 0
                && is_unreserved(*ptr) == 0
                && *ptr != '\\' as WCHAR
            {
                /* Only percent encode forbidden characters if the NO_ENCODE_FORBIDDEN_CHARACTERS flag
                 * is NOT set.
                 */
                if flags & Uri_CREATE_NO_ENCODE_FORBIDDEN_CHARACTERS as DWORD == 0 {
                    if computeOnly == 0 {
                        pct_encode_val(*ptr, (*uri).canon_uri.offset((*uri).canon_len as isize));
                    }

                    (*uri).canon_len = (*uri).canon_len.wrapping_add(3 as DWORD);
                    break 'body; // continue
                }
            }

            if computeOnly == 0 {
                /* Nothing special, so just copy the character over. */
                *(*uri).canon_uri.offset((*uri).canon_len as isize) = *ptr;
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
        }
        ptr = ptr.offset(1);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_userinfo(
    mut data: *const parse_data,
    mut uri: *mut Uri,
    mut flags: DWORD,
    mut computeOnly: BOOL,
) -> BOOL {
    (*uri).userinfo_split = -(1 as INT);
    (*uri).userinfo_start = (*uri).userinfo_split;
    (*uri).userinfo_len = 0 as DWORD;
    if (*data).username.is_null() && (*data).password.is_null() {
        return (TRUE) as BOOL;
    }
    if canonicalize_username(data, uri, flags, computeOnly) == 0 {
        return (FALSE) as BOOL;
    }
    if canonicalize_password(data, uri, flags, computeOnly) == 0 {
        return (FALSE) as BOOL;
    }
    (*uri).userinfo_len = (*uri)
        .canon_len
        .wrapping_sub((*uri).userinfo_start as DWORD);
    if computeOnly == 0 {
        TRACE!(
            "(%p %p %lx %d): Canonicalized userinfo, userinfo_start=%d, userinfo=%s, userinfo_split=%d userinfo_len=%ld.\n",
            data,
            uri,
            flags,
            computeOnly,
            (*uri).userinfo_start,
            debugstr_wn(
                (*uri).canon_uri.offset((*uri).userinfo_start as isize),
                (*uri).userinfo_len as ::core::ffi::c_int,
            ),
            (*uri).userinfo_split,
            (*uri).userinfo_len
        );
    }
    if computeOnly == 0 {
        *(*uri).canon_uri.offset((*uri).canon_len as isize) = '@' as WCHAR;
    }
    (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_reg_name(
    data: *const parse_data,
    uri: *mut Uri,
    flags: DWORD,
    computeOnly: BOOL,
) -> BOOL {
    let mut ptr: *const WCHAR = core::ptr::null();
    let known_scheme: bool = (*data).scheme_type as ::core::ffi::c_int != URL_SCHEME_UNKNOWN;

    if (*data).scheme_type as ::core::ffi::c_int == URL_SCHEME_FILE
        && (*data).host_len == lstrlenW(RUSTCONV_WSTR_B3EC63A2C2D1.as_ptr()) as DWORD
    {
        if StrCmpNIW((*data).host, RUSTCONV_WSTR_B3EC63A2C2D1.as_ptr(), (*data).host_len as INT) == 0 {
            (*uri).host_start = -1 as INT;
            (*uri).host_len = 0 as DWORD;
            (*uri).host_type = Uri_HOST_UNKNOWN;
            return (TRUE) as BOOL;
        }
    }

    if (*data).scheme_type as ::core::ffi::c_int == URL_SCHEME_FILE
        && (flags & Uri_CREATE_FILE_USE_DOS_PATH) != 0
    {
        if computeOnly == 0 {
            *(*uri).canon_uri.offset((*uri).canon_len as isize) = '\\' as i32 as WCHAR;
            *(*uri)
                .canon_uri
                .offset((*uri).canon_len.wrapping_add(1 as DWORD) as isize) =
                '\\' as i32 as WCHAR;
        }
        (*uri).canon_len = (*uri).canon_len.wrapping_add(2 as DWORD);
        (*uri).authority_start = (*uri).canon_len as INT;
    }

    (*uri).host_start = (*uri).canon_len as INT;

    ptr = (*data).host;
    while ptr < (*data).host.offset((*data).host_len as isize) {
        if *ptr == '%' as WCHAR && known_scheme {
            let val: WCHAR = decode_pct_val(ptr);
            if is_unreserved(val) != 0 {
                /* If NO_CANONICALIZE is not set, then windows lower cases the
                 * decoded value.
                 */
                if (flags & Uri_CREATE_NO_CANONICALIZE) == 0 && iswupper(val as wint_t) != 0 {
                    if computeOnly == 0 {
                        *(*uri).canon_uri.offset((*uri).canon_len as isize) =
                            towlower(val as wint_t) as WCHAR;
                    }
                } else {
                    if computeOnly == 0 {
                        *(*uri).canon_uri.offset((*uri).canon_len as isize) = val;
                    }
                }
                (*uri).canon_len = (*uri).canon_len.wrapping_add(1);

                /* Skip past the % encoded character. */
                ptr = ptr.offset(2 as isize);
            } else {
                /* Just copy the % over. */
                if computeOnly == 0 {
                    *(*uri).canon_uri.offset((*uri).canon_len as isize) = *ptr;
                }
                (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
            }
        } else if *ptr == '\\' as WCHAR {
            /* Only unknown scheme types could have made it here with a '\\' in the host name. */
            if computeOnly == 0 {
                *(*uri).canon_uri.offset((*uri).canon_len as isize) = *ptr;
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
        } else if (flags & Uri_CREATE_NO_ENCODE_FORBIDDEN_CHARACTERS) == 0
            && is_ascii(*ptr) != 0
            && is_unreserved(*ptr) == 0
            && is_reserved(*ptr) == 0
            && known_scheme
        {
            if computeOnly == 0 {
                pct_encode_val(*ptr, (*uri).canon_uri.offset((*uri).canon_len as isize));

                /* The percent encoded value gets lower cased also. */
                if (flags & Uri_CREATE_NO_CANONICALIZE) == 0 {
                    *(*uri)
                        .canon_uri
                        .offset((*uri).canon_len.wrapping_add(1 as DWORD) as isize) =
                        towlower(
                            *(*uri)
                                .canon_uri
                                .offset((*uri).canon_len.wrapping_add(1 as DWORD) as isize)
                                as wint_t,
                        ) as WCHAR;
                    *(*uri)
                        .canon_uri
                        .offset((*uri).canon_len.wrapping_add(2 as DWORD) as isize) =
                        towlower(
                            *(*uri)
                                .canon_uri
                                .offset((*uri).canon_len.wrapping_add(2 as DWORD) as isize)
                                as wint_t,
                        ) as WCHAR;
                }
            }

            (*uri).canon_len = (*uri).canon_len.wrapping_add(3 as DWORD);
        } else {
            if computeOnly == 0 {
                if (flags & Uri_CREATE_NO_CANONICALIZE) == 0 && known_scheme {
                    *(*uri).canon_uri.offset((*uri).canon_len as isize) =
                        towlower(*ptr as wint_t) as WCHAR;
                } else {
                    *(*uri).canon_uri.offset((*uri).canon_len as isize) = *ptr;
                }
            }

            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
        }
        ptr = ptr.offset(1);
    }

    (*uri).host_len = (*uri).canon_len.wrapping_sub((*uri).host_start as DWORD);

    if computeOnly == 0 {
        TRACE!(
            "(%p %p %lx %d): Canonicalize reg_name=%s len=%ld\n",
            data,
            uri,
            flags,
            computeOnly,
            debugstr_wn(
                (*uri).canon_uri.offset((*uri).host_start as isize),
                (*uri).host_len as ::core::ffi::c_int,
            ),
            (*uri).host_len
        );
    }

    if computeOnly == 0 {
        find_domain_name(
            (*uri).canon_uri.offset((*uri).host_start as isize),
            (*uri).host_len,
            core::ptr::addr_of_mut!((*uri).domain_offset),
        );
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_implicit_ipv4address(
    data: *const parse_data,
    uri: *mut Uri,
    flags: DWORD,
    computeOnly: BOOL,
) -> BOOL {
    (*uri).host_start = (*uri).canon_len as INT;

    if (*data).scheme_type == URL_SCHEME_UNKNOWN {
        if computeOnly == 0 {
            memcpy(
                (*uri).canon_uri.offset((*uri).canon_len as isize) as *mut core::ffi::c_void,
                (*data).host as *const core::ffi::c_void,
                ((*data).host_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
        }
        (*uri).canon_len = (*uri).canon_len.wrapping_add((*data).host_len);
    } else if computeOnly == 0 {
        (*uri).canon_len = (*uri).canon_len.wrapping_add(ui2ipv4(
            (*uri).canon_uri.offset((*uri).canon_len as isize),
            (*data).implicit_ipv4,
        ));
    } else {
        (*uri).canon_len = (*uri).canon_len.wrapping_add(ui2ipv4(
            core::ptr::null_mut::<WCHAR>(),
            (*data).implicit_ipv4,
        ));
    }

    (*uri).host_len = (*uri).canon_len.wrapping_sub((*uri).host_start as DWORD);
    (*uri).host_type = Uri_HOST_IPV4;

    if computeOnly == 0 {
        TRACE!(
            "%p %p %lx %d): Canonicalized implicit IP address=%s len=%ld\n",
            data,
            uri,
            flags,
            computeOnly,
            debugstr_wn(
                (*uri).canon_uri.offset((*uri).host_start as isize),
                (*uri).host_len as core::ffi::c_int,
            ),
            (*uri).host_len
        );
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_ipv4address(data: *const parse_data, uri: *mut Uri, flags: DWORD, computeOnly: BOOL) -> BOOL {
    if (*data).has_implicit_ip != 0 {
        return canonicalize_implicit_ipv4address(data, uri, flags, computeOnly);
    } else {
        (*uri).host_start = (*uri).canon_len as INT;

        /* Windows only normalizes for known scheme types. */
        if (*data).scheme_type != URL_SCHEME_UNKNOWN {
            /* parse_data contains a partial or full IPv4 address, so normalize it. */
            let mut i: DWORD = 0;
            let mut octetDigitCount: DWORD = 0;
            let mut octetCount: DWORD = 0;
            let mut octetHasDigit: BOOL = (FALSE) as BOOL;

            i = 0;
            while i < (*data).host_len {
                if *(*data).host.offset(i as isize) == '0' as WCHAR && octetHasDigit == 0 {
                    /* Can ignore leading zeros if:
                     *  1) It isn't the last digit of the octet.
                     *  2) i+1 != data->host_len
                     *  3) i+1 != '.'
                     */
                    if octetDigitCount == 2
                        || i.wrapping_add(1) == (*data).host_len
                        || *(*data).host.offset(i.wrapping_add(1) as isize) == '.' as WCHAR
                    {
                        if computeOnly == 0 {
                            *(*uri).canon_uri.offset((*uri).canon_len as isize) =
                                *(*data).host.offset(i as isize);
                        }
                        (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
                    }
                } else if *(*data).host.offset(i as isize) == '.' as WCHAR {
                    if computeOnly == 0 {
                        *(*uri).canon_uri.offset((*uri).canon_len as isize) =
                            *(*data).host.offset(i as isize);
                    }
                    (*uri).canon_len = (*uri).canon_len.wrapping_add(1);

                    octetDigitCount = 0;
                    octetHasDigit = (FALSE) as BOOL;
                    octetCount = octetCount.wrapping_add(1);
                } else {
                    if computeOnly == 0 {
                        *(*uri).canon_uri.offset((*uri).canon_len as isize) =
                            *(*data).host.offset(i as isize);
                    }
                    (*uri).canon_len = (*uri).canon_len.wrapping_add(1);

                    octetDigitCount = octetDigitCount.wrapping_add(1);
                    octetHasDigit = (TRUE) as BOOL;
                }
                i = i.wrapping_add(1);
            }

            /* Make sure the canonicalized IP address has 4 dec-octets.
             * If doesn't add "0" ones until there is 4;
             */
            while octetCount < 3 {
                if computeOnly == 0 {
                    *(*uri).canon_uri.offset((*uri).canon_len as isize) = '.' as WCHAR;
                    *(*uri)
                        .canon_uri
                        .offset((*uri).canon_len.wrapping_add(1) as isize) = '0' as WCHAR;
                }

                (*uri).canon_len = (*uri).canon_len.wrapping_add(2);
                octetCount = octetCount.wrapping_add(1);
            }
        } else {
            /* Windows doesn't normalize addresses in unknown schemes. */
            if computeOnly == 0 {
                memcpy(
                    (*uri).canon_uri.offset((*uri).canon_len as isize) as *mut core::ffi::c_void,
                    (*data).host as *const core::ffi::c_void,
                    ((*data).host_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add((*data).host_len);
        }

        (*uri).host_len = (*uri).canon_len.wrapping_sub((*uri).host_start as DWORD);
        if computeOnly == 0 {
            TRACE!(
                "(%p %p %lx %d): Canonicalized IPv4 address, ip=%s len=%ld\n",
                data,
                uri,
                flags,
                computeOnly,
                debugstr_wn(
                    (*uri).canon_uri.offset((*uri).host_start as isize),
                    (*uri).host_len as INT,
                ),
                (*uri).host_len
            );
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_ipv6address(
    data: *const parse_data,
    uri: *mut Uri,
    flags: DWORD,
    computeOnly: BOOL,
) -> BOOL {
    (*uri).host_start = (*uri).canon_len as INT;

    if (*data).scheme_type as ::core::ffi::c_int == URL_SCHEME_UNKNOWN as ::core::ffi::c_int {
        if computeOnly == 0 {
            memcpy(
                (*uri).canon_uri.offset((*uri).canon_len as isize) as *mut ::core::ffi::c_void,
                (*data).host as *const ::core::ffi::c_void,
                ((*data).host_len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
            );
        }
        (*uri).canon_len = (*uri).canon_len.wrapping_add((*data).host_len);
    } else {
        let mut buffer: [WCHAR; 46] = [0; 46];
        let mut size: ULONG = ARRAY_SIZE!(buffer);

        if computeOnly != 0 {
            RtlIpv6AddressToStringExW(
                &raw const (*data).ipv6_address,
                (0 as LONG) as ULONG,
                0 as USHORT,
                &raw mut buffer as *mut WCHAR,
                &raw mut size,
            );
            (*uri).canon_len = ((*uri).canon_len as ::core::ffi::c_ulong)
                .wrapping_add(size.wrapping_add(1 as ULONG) as ::core::ffi::c_ulong)
                as DWORD;
        } else {
            let fresh19 = (*uri).canon_len;
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
            *(*uri).canon_uri.offset(fresh19 as isize) = '[' as i32 as WCHAR;
            RtlIpv6AddressToStringExW(
                &raw const (*data).ipv6_address,
                (0 as LONG) as ULONG,
                0 as USHORT,
                (*uri).canon_uri.offset((*uri).canon_len as isize),
                &raw mut size,
            );
            (*uri).canon_len = ((*uri).canon_len as ::core::ffi::c_ulong)
                .wrapping_add(size.wrapping_sub(1 as ULONG) as ::core::ffi::c_ulong)
                as DWORD;
            let fresh20 = (*uri).canon_len;
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
            *(*uri).canon_uri.offset(fresh20 as isize) = ']' as i32 as WCHAR;
        }
    }

    (*uri).host_len = (*uri).canon_len.wrapping_sub((*uri).host_start as DWORD);

    if computeOnly == 0 {
        TRACE!(
            "(%p %p %lx %d): Canonicalized IPv6 address %s, len=%ld\n",
            data,
            uri,
            flags,
            computeOnly,
            debugstr_wn(
                (*uri).canon_uri.offset((*uri).host_start as isize),
                (*uri).host_len as ::core::ffi::c_int,
            ),
            (*uri).host_len
        );
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_host(
    data: *const parse_data,
    uri: *mut Uri,
    flags: DWORD,
    computeOnly: BOOL,
) -> BOOL {
    (*uri).host_start = -(1 as INT);
    (*uri).host_len = 0 as DWORD;
    (*uri).domain_offset = -(1 as INT);

    if !(*data).host.is_null() {
        match (*data).host_type as ::core::ffi::c_uint {
            1 => {
                (*uri).host_type = Uri_HOST_DNS;
                if canonicalize_reg_name(data, uri, flags, computeOnly) == 0 {
                    return FALSE as BOOL;
                }
            }
            2 => {
                (*uri).host_type = Uri_HOST_IPV4;
                if canonicalize_ipv4address(data, uri, flags, computeOnly) == 0 {
                    return FALSE as BOOL;
                }
            }
            3 => {
                if canonicalize_ipv6address(data, uri, flags, computeOnly) == 0 {
                    return FALSE as BOOL;
                }
                (*uri).host_type = Uri_HOST_IPV6;
            }
            4 => {
                (*uri).host_type = Uri_HOST_IDN;
                if canonicalize_reg_name(data, uri, flags, computeOnly) == 0 {
                    return FALSE as BOOL;
                }
            }
            0 => {
                if (*data).host_len > (0 as DWORD)
                    || (*data).scheme_type as ::core::ffi::c_int
                        != (URL_SCHEME_FILE as ::core::ffi::c_int)
                {
                    (*uri).host_start = (*uri).canon_len as INT;

                    /* Nothing happens to unknown host types. */
                    if computeOnly == 0 {
                        memcpy(
                            (*uri).canon_uri.offset((*uri).canon_len as isize)
                                as *mut ::core::ffi::c_void,
                            (*data).host as *const ::core::ffi::c_void,
                            ((*data).host_len as usize)
                                .wrapping_mul(::core::mem::size_of::<WCHAR>()),
                        );
                    }
                    (*uri).canon_len = (*uri).canon_len.wrapping_add((*data).host_len);
                    (*uri).host_len = (*data).host_len;
                }

                (*uri).host_type = Uri_HOST_UNKNOWN;
            }
            _ => {
                FIXME!(
                    "(%p %p %lx %d): Canonicalization for host type %d not supported.\n",
                    data,
                    uri,
                    flags,
                    computeOnly,
                    (*data).host_type as ::core::ffi::c_uint
                );
                return FALSE as BOOL;
            }
        }
    }

    return TRUE as BOOL;
}

unsafe extern "C" fn canonicalize_port(data: *const parse_data, uri: *mut Uri, flags: DWORD, computeOnly: BOOL) -> BOOL {
    let mut has_default_port: BOOL = (FALSE) as BOOL;
    let mut default_port: USHORT = 0;
    let mut i: DWORD;

    (*uri).port_offset = -(1) as INT;

    /* Check if the scheme has a default port. */
    i = 0;
    while (i as usize) < ARRAY_SIZE!(default_ports) as usize {
        if default_ports[i as usize].scheme as i32 == (*data).scheme_type as i32 {
            has_default_port = (TRUE) as BOOL;
            default_port = default_ports[i as usize].port;
            break;
        }
        i = i.wrapping_add(1);
    }

    (*uri).has_port = ((*data).has_port != 0 || has_default_port != 0) as i32 as BOOL;

    /* Possible cases:
     *  1)  Has a port which is the default port.
     *  2)  Has a port (not the default).
     *  3)  Doesn't have a port, but, scheme has a default port.
     *  4)  No port.
     */
    if has_default_port != 0 && (*data).has_port != 0 && (*data).port_value == default_port as DWORD {
        /* If it's the default port and this flag isn't set, don't do anything. */
        if (flags & Uri_CREATE_NO_CANONICALIZE as DWORD) != 0 {
            (*uri).port_offset = (*uri).canon_len.wrapping_sub((*uri).authority_start as DWORD) as INT;
            if computeOnly == 0 {
                *(*uri).canon_uri.offset((*uri).canon_len as isize) = ':' as i32 as WCHAR;
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);

            if !(*data).port.is_null() {
                /* Copy the original port over. */
                if computeOnly == 0 {
                    memcpy(
                        (*uri).canon_uri.offset((*uri).canon_len as isize) as *mut core::ffi::c_void,
                        (*data).port as *const core::ffi::c_void,
                        ((*data).port_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                }
                (*uri).canon_len = (*uri).canon_len.wrapping_add((*data).port_len);
            } else {
                if computeOnly == 0 {
                    (*uri).canon_len = (*uri).canon_len.wrapping_add(ui2str(
                        (*uri).canon_uri.offset((*uri).canon_len as isize),
                        (*data).port_value as UINT,
                    ));
                } else {
                    (*uri).canon_len = (*uri).canon_len.wrapping_add(ui2str(
                        core::ptr::null_mut::<WCHAR>(),
                        (*data).port_value as UINT,
                    ));
                }
            }
        }

        (*uri).port = default_port as DWORD;
    } else if (*data).has_port != 0 {
        (*uri).port_offset = (*uri).canon_len.wrapping_sub((*uri).authority_start as DWORD) as INT;
        if computeOnly == 0 {
            *(*uri).canon_uri.offset((*uri).canon_len as isize) = ':' as i32 as WCHAR;
        }
        (*uri).canon_len = (*uri).canon_len.wrapping_add(1);

        if (flags & Uri_CREATE_NO_CANONICALIZE as DWORD) != 0 && !(*data).port.is_null() {
            /* Copy the original over without changes. */
            if computeOnly == 0 {
                memcpy(
                    (*uri).canon_uri.offset((*uri).canon_len as isize) as *mut core::ffi::c_void,
                    (*data).port as *const core::ffi::c_void,
                    ((*data).port_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add((*data).port_len);
        } else {
            if computeOnly == 0 {
                (*uri).canon_len = (*uri).canon_len.wrapping_add(ui2str(
                    (*uri).canon_uri.offset((*uri).canon_len as isize),
                    (*data).port_value as UINT,
                ));
            } else {
                (*uri).canon_len = (*uri).canon_len.wrapping_add(ui2str(
                    core::ptr::null_mut::<WCHAR>(),
                    (*data).port_value as UINT,
                ));
            }
        }

        (*uri).port = (*data).port_value;
    } else if has_default_port != 0 {
        (*uri).port = default_port as DWORD;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_authority(
    data: *const parse_data,
    uri: *mut Uri,
    flags: DWORD,
    computeOnly: BOOL,
) -> BOOL {
    (*uri).authority_start = (*uri).canon_len as INT;
    (*uri).authority_len = 0;

    if canonicalize_userinfo(data, uri, flags, computeOnly) == 0 {
        return (FALSE) as BOOL;
    }

    if canonicalize_host(data, uri, flags, computeOnly) == 0 {
        return (FALSE) as BOOL;
    }

    if canonicalize_port(data, uri, flags, computeOnly) == 0 {
        return (FALSE) as BOOL;
    }

    if (*uri).host_start != -(1) as INT
        || ((*data).is_relative != 0
            && (!(*data).password.is_null() || !(*data).username.is_null()))
    {
        (*uri).authority_len = (*uri)
            .canon_len
            .wrapping_sub((*uri).authority_start as DWORD);
    } else {
        (*uri).authority_start = -(1) as INT;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_path_hierarchical(
    path: *const WCHAR,
    path_len: DWORD,
    scheme_type: URL_SCHEME,
    has_host: BOOL,
    flags: DWORD,
    is_implicit_scheme: BOOL,
    ret_path: *mut WCHAR,
) -> DWORD {
    let known_scheme: BOOL = (scheme_type != URL_SCHEME_UNKNOWN) as BOOL;
    let is_file: BOOL = (scheme_type == URL_SCHEME_FILE) as BOOL;
    let is_res: BOOL = (scheme_type == URL_SCHEME_RES) as BOOL;
    let mut ptr: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut escape_pct: BOOL = (FALSE) as BOOL;
    let mut len: DWORD = 0;

    if path.is_null() {
        return 0;
    }

    ptr = path;

    if is_file != 0 && has_host == 0 {
        /* Check if a '/' needs to be appended for the file scheme. */
        if path_len > 1
            && is_drive_path(ptr) != 0
            && flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD == 0
        {
            if !ret_path.is_null() {
                *ret_path.offset(len as isize) = '/' as WCHAR;
            }
            len = len.wrapping_add(1);
            escape_pct = (TRUE) as BOOL;
        } else if *ptr == '/' as WCHAR {
            if flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD == 0 {
                /* Copy the extra '/' over. */
                if !ret_path.is_null() {
                    *ret_path.offset(len as isize) = '/' as WCHAR;
                }
                len = len.wrapping_add(1);
            }
            ptr = ptr.offset(1);
        }

        if is_drive_path(ptr) != 0 {
            if !ret_path.is_null() {
                *ret_path.offset(len as isize) = *ptr;
                /* If there's a '|' after the drive letter, convert it to a ':'. */
                *ret_path.offset(len.wrapping_add(1) as isize) = ':' as WCHAR;
            }
            ptr = ptr.offset(2 as isize);
            len = len.wrapping_add(2);
        }
    }

    if is_file == 0 && *path != 0 && *path != '/' as WCHAR {
        /* Prepend a '/' to the path if it doesn't have one. */
        if !ret_path.is_null() {
            *ret_path.offset(len as isize) = '/' as WCHAR;
        }
        len = len.wrapping_add(1);
    }

    while ptr < path.offset(path_len as isize) {
        let mut do_default_action: BOOL = (TRUE) as BOOL;

        if *ptr == '%' as WCHAR && is_res == 0 {
            let mut tmp: *const WCHAR = ptr;
            let mut val: WCHAR = 0;

            /* Check if the % represents a valid encoded char, or if it needs encoding. */
            let force_encode: BOOL = (check_pct_encoded(core::ptr::addr_of_mut!(tmp)) == 0
                && is_file != 0
                && flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD == 0) as BOOL;
            val = decode_pct_val(ptr);

            if force_encode != 0 || escape_pct != 0 {
                /* Escape the percent sign in the file URI. */
                if !ret_path.is_null() {
                    pct_encode_val(*ptr, ret_path.offset(len as isize));
                }
                len = len.wrapping_add(3);
                do_default_action = (FALSE) as BOOL;
            } else if (is_unreserved(val) != 0 && known_scheme != 0)
                || (is_file != 0
                    && is_implicit_scheme == 0
                    && (is_unreserved(val) != 0
                        || is_reserved(val) != 0
                        || (val != 0
                            && flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD != 0
                            && is_forbidden_dos_path_char(val) == 0)))
            {
                if !ret_path.is_null() {
                    *ret_path.offset(len as isize) = val;
                }
                len = len.wrapping_add(1);

                ptr = ptr.offset(2 as isize);
                ptr = ptr.offset(1);
                continue;
            }
        } else if *ptr == '/' as WCHAR && is_file != 0 && (flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD) != 0 {
            /* Convert the '/' back to a '\\'. */
            if !ret_path.is_null() {
                *ret_path.offset(len as isize) = '\\' as WCHAR;
            }
            len = len.wrapping_add(1);
            do_default_action = (FALSE) as BOOL;
        } else if *ptr == '\\' as WCHAR && known_scheme != 0 {
            if !(is_file != 0 && (flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD) != 0) {
                /* Convert '\\' into a '/'. */
                if !ret_path.is_null() {
                    *ret_path.offset(len as isize) = '/' as WCHAR;
                }
                len = len.wrapping_add(1);
                do_default_action = (FALSE) as BOOL;
            }
        } else if known_scheme != 0
            && is_res == 0
            && is_ascii(*ptr) != 0
            && is_unreserved(*ptr) == 0
            && is_reserved(*ptr) == 0
            && (!(flags & Uri_CREATE_NO_ENCODE_FORBIDDEN_CHARACTERS as DWORD != 0) || is_file != 0)
        {
            if is_file == 0 || flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD == 0 {
                /* Escape the forbidden character. */
                if !ret_path.is_null() {
                    pct_encode_val(*ptr, ret_path.offset(len as isize));
                }
                len = len.wrapping_add(3);
                do_default_action = (FALSE) as BOOL;
            }
        }

        if do_default_action != 0 {
            if !ret_path.is_null() {
                *ret_path.offset(len as isize) = *ptr;
            }
            len = len.wrapping_add(1);
        }

        ptr = ptr.offset(1);
    }

    /* Removing the dot segments only happens when it's not in
     * computeOnly mode and it's not a wildcard scheme. File schemes
     * with USE_DOS_PATH set don't get dot segments removed.
     */
    if !(is_file != 0 && (flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD) != 0)
        && scheme_type != URL_SCHEME_WILDCARD
    {
        if flags & Uri_CREATE_NO_CANONICALIZE as DWORD == 0 && !ret_path.is_null() {
            /* Remove the dot segments (if any) and reset everything to the new
             * correct length.
             */
            len = remove_dot_segments(ret_path, len);
        }
    }

    if !ret_path.is_null() {
        TRACE!(
            "Canonicalized path %s len=%ld\n",
            debugstr_wn(ret_path, len as ::core::ffi::c_int),
            len
        );
    }
    return len;
}

unsafe extern "C" fn canonicalize_path_opaque(
    mut data: *const parse_data,
    mut uri: *mut Uri,
    mut flags: DWORD,
    mut computeOnly: BOOL,
) -> BOOL {
    let mut ptr: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let known_scheme: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        != URL_SCHEME_UNKNOWN as ::core::ffi::c_int) as ::core::ffi::c_int;
    let is_file: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        == URL_SCHEME_FILE as ::core::ffi::c_int) as ::core::ffi::c_int;
    let is_mk: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        == URL_SCHEME_MK as ::core::ffi::c_int) as ::core::ffi::c_int;

    if (*data).path.is_null() {
        (*uri).path_start = -(1 as INT);
        (*uri).path_len = 0 as DWORD;
        return TRUE as BOOL;
    }

    (*uri).path_start = (*uri).canon_len as INT;

    if is_mk != 0 {
        flags |= Uri_CREATE_FILE_USE_DOS_PATH as DWORD;
    }

    if (*data).scheme_type as ::core::ffi::c_int
        == URL_SCHEME_JAVASCRIPT as ::core::ffi::c_int
    {
        if computeOnly == 0 {
            memcpy(
                (*uri).canon_uri.offset((*uri).canon_len as isize) as *mut ::core::ffi::c_void,
                (*data).path as *const ::core::ffi::c_void,
                ((*data).path_len as size_t)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
            );
        }
        (*uri).path_len = (*data).path_len;
        (*uri).canon_len = (*uri).canon_len.wrapping_add((*data).path_len);
        return TRUE as BOOL;
    }

    if !(*data).scheme.is_null()
        && *(*data).path as ::core::ffi::c_int == '/' as i32
        && *(*data).path.offset(1 as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        if computeOnly == 0 {
            *(*uri).canon_uri.offset((*uri).canon_len as isize) = '/' as i32 as WCHAR;
            *(*uri)
                .canon_uri
                .offset((*uri).canon_len.wrapping_add(1 as DWORD) as isize) =
                '.' as i32 as WCHAR;
        }
        (*uri).canon_len = (*uri).canon_len.wrapping_add(2 as DWORD);
    }

    ptr = (*data).path;
    while ptr < (*data).path.offset((*data).path_len as isize) {
        let mut do_default_action: BOOL = TRUE as BOOL;
        let mut skip_default: bool = false;

        if *ptr as ::core::ffi::c_int == '%' as i32 && known_scheme != 0 {
            let mut val: WCHAR = decode_pct_val(ptr);
            if is_unreserved(val) != 0 {
                if computeOnly == 0 {
                    *(*uri).canon_uri.offset((*uri).canon_len as isize) = val;
                }
                (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
                ptr = ptr.offset(2 as isize);
                skip_default = true;
            }
        } else if *ptr as ::core::ffi::c_int == '/' as i32
            && is_file != 0
            && (flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD) != 0
        {
            if computeOnly == 0 {
                *(*uri).canon_uri.offset((*uri).canon_len as isize) = '\\' as i32 as WCHAR;
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
            do_default_action = FALSE as BOOL;
        } else if *ptr as ::core::ffi::c_int == '\\' as i32 {
            if ((*data).is_relative != 0 || is_mk != 0 || is_file != 0)
                && (flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD) == 0
            {
                if computeOnly == 0 {
                    *(*uri).canon_uri.offset((*uri).canon_len as isize) = '/' as i32 as WCHAR;
                }
                (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
                do_default_action = FALSE as BOOL;
            }
        } else if is_mk != 0
            && *ptr as ::core::ffi::c_int == ':' as i32
            && ptr.offset(1 as isize)
                < (*data).path.offset((*data).path_len as isize)
            && *ptr.offset(1 as isize) as ::core::ffi::c_int == ':' as i32
        {
            flags &= !(Uri_CREATE_FILE_USE_DOS_PATH as DWORD);
        } else if known_scheme != 0
            && is_ascii(*ptr) != 0
            && is_unreserved(*ptr) == 0
            && is_reserved(*ptr) == 0
            && (flags & Uri_CREATE_NO_ENCODE_FORBIDDEN_CHARACTERS as DWORD) == 0
        {
            if !(is_file != 0 && (flags & Uri_CREATE_FILE_USE_DOS_PATH as DWORD) != 0) {
                if computeOnly == 0 {
                    pct_encode_val(
                        *ptr,
                        (*uri).canon_uri.offset((*uri).canon_len as isize),
                    );
                }
                (*uri).canon_len = (*uri).canon_len.wrapping_add(3 as DWORD);
                do_default_action = FALSE as BOOL;
            }
        }

        if !skip_default && do_default_action != 0 {
            if computeOnly == 0 {
                *(*uri).canon_uri.offset((*uri).canon_len as isize) = *ptr;
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
        }

        ptr = ptr.offset(1);
    }

    if is_mk != 0 && computeOnly == 0 && (flags & Uri_CREATE_NO_CANONICALIZE as DWORD) == 0 {
        let mut new_len: DWORD = remove_dot_segments(
            (*uri).canon_uri.offset((*uri).path_start as isize),
            (*uri).canon_len.wrapping_sub((*uri).path_start as DWORD),
        );
        (*uri).canon_len = ((*uri).path_start as DWORD).wrapping_add(new_len);
    }

    (*uri).path_len = (*uri).canon_len.wrapping_sub((*uri).path_start as DWORD);

    if computeOnly == 0 {
        WINE_TRACE!("(%p %p %lx %d): Canonicalized opaque URI path %s len=%ld\n", data, uri, flags, computeOnly, debugstr_wn( (*uri).canon_uri.offset((*uri).path_start as isize), (*uri).path_len as ::core::ffi::c_int, ), (*uri).path_len);
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn canonicalize_hierpart(
    data: *const parse_data,
    uri: *mut Uri,
    flags: DWORD,
    computeOnly: BOOL,
) -> BOOL {
    if (*data).is_opaque == 0
        || ((*data).is_relative != 0 && ((*data).password != core::ptr::null() as *const WCHAR || (*data).username != core::ptr::null() as *const WCHAR))
    {
        /* "//" is only added for non-wildcard scheme types.
         *
         * A "//" is only added to a relative URI if it has a
         * host or port component (this only happens if a IUriBuilder
         * is generating an IUri).
         */
        if ((*data).is_relative != 0 && ((*data).host != core::ptr::null() as *const WCHAR || (*data).has_port != 0))
            || ((*data).is_relative == 0 && (*data).scheme_type != URL_SCHEME_WILDCARD)
        {
            if (*data).scheme_type == URL_SCHEME_WILDCARD {
                FIXME!("Here\n");
            }

            if computeOnly == 0 {
                let mut pos: INT = (*uri).canon_len as INT;

                *(*uri).canon_uri.offset(pos as isize) = '/' as WCHAR;
                *(*uri).canon_uri.offset((pos + 1 as INT) as isize) = '/' as WCHAR;
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add(2 as DWORD);
        }

        if canonicalize_authority(data, uri, flags, computeOnly) == 0 {
            return (FALSE) as BOOL;
        }

        if (*data).is_relative != 0 && ((*data).password != core::ptr::null() as *const WCHAR || (*data).username != core::ptr::null() as *const WCHAR) {
            if canonicalize_path_opaque(data, uri, flags, computeOnly) == 0 {
                return (FALSE) as BOOL;
            }
        } else {
            if computeOnly == 0 {
                (*uri).path_start = (*uri).canon_len as INT;
            }
            (*uri).path_len = canonicalize_path_hierarchical(
                (*data).path,
                (*data).path_len,
                (*data).scheme_type,
                ((*data).host_len != 0) as BOOL,
                flags,
                (*data).has_implicit_scheme,
                if computeOnly != 0 {
                    core::ptr::null_mut::<WCHAR>()
                } else {
                    (*uri).canon_uri.offset((*uri).canon_len as isize)
                },
            );
            (*uri).canon_len = (*uri).canon_len.wrapping_add((*uri).path_len);
            if computeOnly == 0 && (*uri).path_len == 0 {
                (*uri).path_start = -(1 as INT);
            }
        }
    } else {
        /* Opaque URI's don't have an authority. */
        (*uri).userinfo_start = -(1 as INT);
        (*uri).userinfo_split = (*uri).userinfo_start;
        (*uri).userinfo_len = 0;
        (*uri).host_start = -(1 as INT);
        (*uri).host_len = 0;
        (*uri).host_type = Uri_HOST_UNKNOWN;
        (*uri).has_port = (FALSE as i32);
        (*uri).authority_start = -(1 as INT);
        (*uri).authority_len = 0;
        (*uri).domain_offset = -(1 as INT);
        (*uri).port_offset = -(1 as INT);

        if is_hierarchical_scheme((*data).scheme_type) != 0 {
            let mut i: DWORD;

            /* Absolute URIs aren't displayed for known scheme types
             * which should be hierarchical URIs.
             */
            (*uri).display_modifiers |= (URI_DISPLAY_NO_ABSOLUTE_URI as i32);

            /* Windows also sets the port for these (if they have one). */
            i = 0;
            while (i as usize) < ARRAY_SIZE!(default_ports) as usize {
                if (*data).scheme_type == default_ports[i as usize].scheme {
                    (*uri).has_port = (TRUE as i32);
                    (*uri).port = default_ports[i as usize].port as DWORD;
                    break;
                }
                i = i.wrapping_add(1);
            }
        }

        if canonicalize_path_opaque(data, uri, flags, computeOnly) == 0 {
            return (FALSE) as BOOL;
        }
    }

    if (*uri).path_start > -(1 as INT) && computeOnly == 0 {
        /* Finding file extensions happens for both types of URIs. */
        (*uri).extension_offset = find_file_extension(
            (*uri).canon_uri.offset((*uri).path_start as isize),
            (*uri).path_len,
        );
    } else {
        (*uri).extension_offset = -(1 as INT);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn canonicalize_query(
    mut data: *const parse_data,
    mut uri: *mut Uri,
    mut flags: DWORD,
    mut computeOnly: BOOL,
) -> BOOL {
    let mut ptr: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut end: *const WCHAR = core::ptr::null::<WCHAR>();
    let known_scheme: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        != URL_SCHEME_UNKNOWN as ::core::ffi::c_int) as ::core::ffi::c_int;

    if (*data).query.is_null() {
        (*uri).query_start = -(1 as INT);
        (*uri).query_len = 0 as DWORD;
        return TRUE as BOOL;
    }

    (*uri).query_start = (*uri).canon_len as INT;

    end = (*data).query.offset((*data).query_len as isize);
    ptr = (*data).query;
    while ptr < end {
        let mut plain: bool = true;
        if *ptr == '%' as WCHAR {
            if known_scheme != 0 && flags & Uri_CREATE_NO_DECODE_EXTRA_INFO as DWORD == 0 {
                let mut val: WCHAR = decode_pct_val(ptr);
                if is_unreserved(val) != 0 {
                    if computeOnly == 0 {
                        *(*uri).canon_uri.offset((*uri).canon_len as isize) = val;
                    }
                    (*uri).canon_len = (*uri).canon_len.wrapping_add(1);

                    ptr = ptr.offset(2 as isize);
                    plain = false;
                }
            }
        } else if known_scheme != 0
            && is_ascii(*ptr) != 0
            && is_unreserved(*ptr) == 0
            && is_reserved(*ptr) == 0
        {
            if flags & Uri_CREATE_NO_ENCODE_FORBIDDEN_CHARACTERS as DWORD == 0
                && flags & Uri_CREATE_NO_DECODE_EXTRA_INFO as DWORD == 0
            {
                if computeOnly == 0 {
                    pct_encode_val(*ptr, (*uri).canon_uri.offset((*uri).canon_len as isize));
                }
                (*uri).canon_len = (*uri).canon_len.wrapping_add(3 as DWORD);
                plain = false;
            }
        }

        if plain {
            if computeOnly == 0 {
                *(*uri).canon_uri.offset((*uri).canon_len as isize) = *ptr;
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
        }
        ptr = ptr.offset(1);
    }

    (*uri).query_len = (*uri).canon_len.wrapping_sub((*uri).query_start as DWORD);

    if computeOnly == 0 {
        TRACE!(
            "(%p %p %lx %d): Canonicalized query string %s len=%ld\n",
            data,
            uri,
            flags,
            computeOnly,
            debugstr_wn(
                (*uri).canon_uri.offset((*uri).query_start as isize),
                (*uri).query_len as ::core::ffi::c_int,
            ),
            (*uri).query_len
        );
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn canonicalize_fragment(
    mut data: *const parse_data,
    mut uri: *mut Uri,
    mut flags: DWORD,
    mut computeOnly: BOOL,
) -> BOOL {
    let mut ptr: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut end: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let known_scheme: BOOL = ((*data).scheme_type as ::core::ffi::c_int
        != URL_SCHEME_UNKNOWN as ::core::ffi::c_int) as ::core::ffi::c_int;
    if (*data).fragment.is_null() {
        (*uri).fragment_start = -(1 as INT);
        (*uri).fragment_len = 0 as DWORD;
        return TRUE as BOOL;
    }
    (*uri).fragment_start = (*uri).canon_len as INT;
    end = (*data).fragment.offset((*data).fragment_len as isize);
    ptr = (*data).fragment;
    while ptr < end {
        let mut copy_plain: BOOL = 1;
        if *ptr as ::core::ffi::c_int == '%' as ::core::ffi::c_int {
            if known_scheme != 0 && flags & Uri_CREATE_NO_DECODE_EXTRA_INFO as DWORD == 0 {
                let mut val: WCHAR = decode_pct_val(ptr);
                if is_unreserved(val) != 0 {
                    if computeOnly == 0 {
                        *(*uri).canon_uri.offset((*uri).canon_len as isize) = val;
                    }
                    (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
                    ptr = ptr.offset(2 as isize);
                    copy_plain = 0;
                }
            }
        } else if known_scheme != 0
            && is_ascii(*ptr) != 0
            && is_unreserved(*ptr) == 0
            && is_reserved(*ptr) == 0
        {
            if flags & Uri_CREATE_NO_ENCODE_FORBIDDEN_CHARACTERS as DWORD == 0
                && flags & Uri_CREATE_NO_DECODE_EXTRA_INFO as DWORD == 0
            {
                if computeOnly == 0 {
                    pct_encode_val(*ptr, (*uri).canon_uri.offset((*uri).canon_len as isize));
                }
                (*uri).canon_len = (*uri).canon_len.wrapping_add(3 as DWORD);
                copy_plain = 0;
            }
        }
        if copy_plain != 0 {
            if computeOnly == 0 {
                *(*uri).canon_uri.offset((*uri).canon_len as isize) = *ptr;
            }
            (*uri).canon_len = (*uri).canon_len.wrapping_add(1);
        }
        ptr = ptr.offset(1);
    }
    (*uri).fragment_len = (*uri)
        .canon_len
        .wrapping_sub((*uri).fragment_start as DWORD);
    if computeOnly == 0 {
        TRACE!(
            "(%p %p %lx %d): Canonicalized fragment %s len=%ld\n",
            data,
            uri,
            flags,
            computeOnly,
            debugstr_wn(
                (*uri).canon_uri.offset((*uri).fragment_start as isize),
                (*uri).fragment_len as ::core::ffi::c_int,
            ),
            (*uri).fragment_len
        );
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn canonicalize_scheme(data: *const parse_data, uri: *mut Uri, flags: DWORD, computeOnly: BOOL) -> BOOL {
    (*uri).scheme_start = -(1 as INT);
    (*uri).scheme_len = 0 as DWORD;

    if (*data).scheme.is_null() {
        /* The only type of URI that doesn't have to have a scheme is a relative
         * URI.
         */
        if (*data).is_relative == 0 {
            return (FALSE) as BOOL;
        }
    } else {
        if computeOnly == 0 {
            let mut i: DWORD;
            let mut pos: INT = (*uri).canon_len as INT;

            i = 0 as DWORD;
            while i < (*data).scheme_len {
                /* Scheme name must be lower case after canonicalization. */
                *(*uri).canon_uri.offset(i.wrapping_add(pos as DWORD) as isize) =
                    towlower(*(*data).scheme.offset(i as isize) as wint_t) as WCHAR;
                i = i.wrapping_add(1);
            }

            *(*uri).canon_uri.offset(i.wrapping_add(pos as DWORD) as isize) = ':' as i32 as WCHAR;
            (*uri).scheme_start = pos;
        }

        /* This happens in both computation modes. */
        (*uri).canon_len = (*uri)
            .canon_len
            .wrapping_add((*data).scheme_len.wrapping_add(1 as DWORD));
        (*uri).scheme_len = (*data).scheme_len;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn compute_canonicalized_length(data: *const parse_data, flags: DWORD) -> core::ffi::c_int {
    let mut uri: Uri = core::mem::zeroed();

    memset(core::ptr::addr_of_mut!(uri) as *mut core::ffi::c_void, 0, core::mem::size_of::<Uri>() as usize);

    if canonicalize_scheme(data, core::ptr::addr_of_mut!(uri), flags, (TRUE) as BOOL) == 0 {
        ERR!("(%p %lx): Failed to compute URI scheme length.\n", data, flags);
        return -(1);
    }

    if canonicalize_hierpart(data, core::ptr::addr_of_mut!(uri), flags, (TRUE) as BOOL) == 0 {
        ERR!("(%p %lx): Failed to compute URI hierpart length.\n", data, flags);
        return -(1);
    }

    if canonicalize_query(data, core::ptr::addr_of_mut!(uri), flags, (TRUE) as BOOL) == 0 {
        ERR!("(%p %lx): Failed to compute query string length.\n", data, flags);
        return -(1);
    }

    if canonicalize_fragment(data, core::ptr::addr_of_mut!(uri), flags, (TRUE) as BOOL) == 0 {
        ERR!("(%p %lx): Failed to compute fragment length.\n", data, flags);
        return -(1);
    }

    return uri.canon_len as core::ffi::c_int;
}

unsafe extern "C" fn canonicalize_uri(data: *const parse_data, uri: *mut Uri, flags: DWORD) -> HRESULT {
    let mut len: INT = 0;
    (*uri).canon_uri = core::ptr::null_mut();
    (*uri).canon_len = 0;
    (*uri).canon_size = (*uri).canon_len;
    TRACE!(
        "(%p %p %lx): beginning to canonicalize URI %s.\n",
        data,
        uri,
        flags,
        debugstr_w((*data).uri as *const WCHAR)
    );
    len = compute_canonicalized_length(data, flags) as INT;
    if len == -1 {
        ERR!(
            "(%p %p %lx): Could not compute the canonicalized length of %s.\n",
            data,
            uri,
            flags,
            debugstr_w((*data).uri as *const WCHAR)
        );
        return E_INVALIDARG;
    }

    (*uri).canon_uri = malloc(
        ((len + 1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if (*uri).canon_uri.is_null() {
        return E_OUTOFMEMORY;
    }

    (*uri).canon_size = len as DWORD;
    if canonicalize_scheme(data, uri, flags, (FALSE) as BOOL) == 0 {
        ERR!(
            "(%p %p %lx): Unable to canonicalize the scheme of the URI.\n",
            data,
            uri,
            flags
        );
        return E_INVALIDARG;
    }
    (*uri).scheme_type = (*data).scheme_type;

    if canonicalize_hierpart(data, uri, flags, (FALSE) as BOOL) == 0 {
        ERR!(
            "(%p %p %lx): Unable to canonicalize the hierpart of the URI\n",
            data,
            uri,
            flags
        );
        return E_INVALIDARG;
    }

    if canonicalize_query(data, uri, flags, (FALSE) as BOOL) == 0 {
        ERR!(
            "(%p %p %lx): Unable to canonicalize query string of the URI.\n",
            data,
            uri,
            flags
        );
        return E_INVALIDARG;
    }

    if canonicalize_fragment(data, uri, flags, (FALSE) as BOOL) == 0 {
        ERR!(
            "(%p %p %lx): Unable to canonicalize fragment of the URI.\n",
            data,
            uri,
            flags
        );
        return E_INVALIDARG;
    }

    if (*uri).canon_len < (*uri).canon_size {
        let mut tmp: *mut WCHAR = realloc(
            (*uri).canon_uri as *mut core::ffi::c_void,
            ((*uri).canon_len.wrapping_add(1) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if tmp.is_null() {
            return E_OUTOFMEMORY;
        }

        (*uri).canon_uri = tmp;
        (*uri).canon_size = (*uri).canon_len;
    }

    *(*uri).canon_uri.offset((*uri).canon_len as isize) = '\0' as WCHAR;

    TRACE!(
        "(%p %p %lx): finished canonicalizing the URI. uri=%s\n",
        data,
        uri,
        flags,
        debugstr_w((*uri).canon_uri)
    );

    return S_OK;
}

unsafe extern "C" fn get_builder_component(component: *mut LPWSTR, component_len: *mut DWORD, source: LPCWSTR, source_len: DWORD, output: *mut LPCWSTR, output_len: *mut DWORD) -> HRESULT {
    if output_len.is_null() {
        if !output.is_null() {
            *output = core::ptr::null::<WCHAR>();
        }
        return E_POINTER;
    }

    if output.is_null() {
        *output_len = 0;
        return E_POINTER;
    }

    if (*component).is_null() && !source.is_null() {
        *component = malloc(
            (source_len.wrapping_add(1) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as LPWSTR;
        if (*component).is_null() {
            return E_OUTOFMEMORY;
        }

        memcpy(
            *component as *mut core::ffi::c_void,
            source as *const core::ffi::c_void,
            (source_len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        *(*component).offset(source_len as isize) = 0 as WCHAR;
        *component_len = source_len;
    }

    *output = *component as LPCWSTR;
    *output_len = *component_len;
    return if !(*output).is_null() { S_OK } else { S_FALSE };
}

unsafe extern "C" fn set_builder_component(
    component: *mut LPWSTR,
    component_len: *mut DWORD,
    new_value: LPCWSTR,
    prefix: WCHAR,
    flags: *mut DWORD,
    success_flag: DWORD,
) -> HRESULT {
    free(*component as *mut core::ffi::c_void);

    if new_value.is_null() {
        *component = core::ptr::null_mut();
        *component_len = 0;
    } else {
        let mut add_prefix: BOOL = (FALSE) as BOOL;
        let len: DWORD = lstrlenW(new_value) as DWORD;
        let mut pos: DWORD = 0;

        if prefix != 0 && *new_value != prefix {
            add_prefix = (TRUE) as BOOL;
            *component = malloc(
                (len.wrapping_add(2) as size_t)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) as LPWSTR;
        } else {
            *component = malloc(
                (len.wrapping_add(1) as size_t)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) as LPWSTR;
        }

        if (*component).is_null() {
            return E_OUTOFMEMORY;
        }

        if add_prefix != 0 {
            let fresh23 = pos;
            pos = pos.wrapping_add(1);
            *(*component).offset(fresh23 as isize) = prefix;
        }

        memcpy(
            (*component).offset(pos as isize) as *mut core::ffi::c_void,
            new_value as *const core::ffi::c_void,
            (len.wrapping_add(1) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        *component_len = len.wrapping_add(pos);
    }

    *flags |= success_flag;
    return S_OK;
}

unsafe extern "C" fn reset_builder(builder: *mut UriBuilder) {
    if !(*builder).uri.is_null() {
        IUri_Release(core::ptr::addr_of_mut!((*(*builder).uri).IUri_iface));
    }
    (*builder).uri = core::ptr::null_mut();

    free((*builder).fragment as *mut core::ffi::c_void);
    (*builder).fragment = core::ptr::null_mut();
    (*builder).fragment_len = 0;

    free((*builder).host as *mut core::ffi::c_void);
    (*builder).host = core::ptr::null_mut();
    (*builder).host_len = 0;

    free((*builder).password as *mut core::ffi::c_void);
    (*builder).password = core::ptr::null_mut();
    (*builder).password_len = 0;

    free((*builder).path as *mut core::ffi::c_void);
    (*builder).path = core::ptr::null_mut();
    (*builder).path_len = 0;

    free((*builder).query as *mut core::ffi::c_void);
    (*builder).query = core::ptr::null_mut();
    (*builder).query_len = 0;

    free((*builder).scheme as *mut core::ffi::c_void);
    (*builder).scheme = core::ptr::null_mut();
    (*builder).scheme_len = 0;

    free((*builder).username as *mut core::ffi::c_void);
    (*builder).username = core::ptr::null_mut();
    (*builder).username_len = 0;

    (*builder).has_port = (FALSE as i32);
    (*builder).port = 0;
    (*builder).modified_props = 0;
}

unsafe extern "C" fn validate_scheme_name(
    builder: *const UriBuilder,
    data: *mut parse_data,
    flags: DWORD,
) -> HRESULT {
    let mut component: *const WCHAR;
    let mut ptr: *const WCHAR;
    let mut pptr: *mut *const WCHAR;
    let mut expected_len: DWORD;

    if !(*builder).scheme.is_null() {
        ptr = (*builder).scheme;
        expected_len = (*builder).scheme_len;
    } else if !(*builder).uri.is_null()
        && (*(*builder).uri).scheme_start > -1
    {
        ptr = (*(*builder).uri).canon_uri.offset((*(*builder).uri).scheme_start as isize);
        expected_len = (*(*builder).uri).scheme_len;
    } else {
        ptr = RUSTCONV_WSTR_96A296D224F2.as_ptr();
        expected_len = 0;
    }

    component = ptr;
    pptr = core::ptr::addr_of_mut!(ptr);
    if parse_scheme(pptr, data, flags, ALLOW_NULL_TERM_SCHEME) != 0
        && (*data).scheme_len == expected_len
    {
        if !(*data).scheme.is_null() {
            TRACE!(
                "(%p %p %lx): Found valid scheme component %s len=%ld.\n",
                builder,
                data,
                flags,
                debugstr_wn((*data).scheme, ((*data).scheme_len) as i32),
                (*data).scheme_len
            );
        }
    } else {
        return INET_E_INVALID_URL;
    }

    return S_OK;
}

unsafe extern "C" fn validate_username(builder: *const UriBuilder, data: *mut parse_data, flags: DWORD) -> HRESULT {
    let mut ptr: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut pptr: *mut *const WCHAR = core::ptr::null_mut::<*const WCHAR>();
    let mut expected_len: DWORD = 0;
    if !(*builder).username.is_null() {
        ptr = (*builder).username;
        expected_len = (*builder).username_len;
    } else if (*builder).modified_props
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_USER_NAME as ::core::ffi::c_int) as DWORD
        == 0
        && !(*builder).uri.is_null()
        && (*(*builder).uri).userinfo_start > -1
        && (*(*builder).uri).userinfo_split != 0
    {
        /* Just use the username from the base Uri. */
        (*data).username = (*(*builder).uri)
            .canon_uri
            .offset((*(*builder).uri).userinfo_start as isize);
        (*data).username_len = if (*(*builder).uri).userinfo_split > -1 {
            (*(*builder).uri).userinfo_split as DWORD
        } else {
            (*(*builder).uri).userinfo_len
        };
        ptr = core::ptr::null::<WCHAR>();
    } else {
        ptr = core::ptr::null::<WCHAR>();
        expected_len = 0 as DWORD;
    }
    if !ptr.is_null() {
        let component: *const WCHAR = ptr;
        pptr = core::ptr::addr_of_mut!(ptr);
        if parse_username(pptr, data, flags, ALLOW_NULL_TERM_USER_NAME) != 0
            && (*data).username_len == expected_len
        {
            WINE_TRACE!("(%p %p %lx): Found valid username component %s len=%ld.\n", builder, data, flags, debugstr_wn((*data).username, (*data).username_len as ::core::ffi::c_int), (*data).username_len);
        } else {
            WINE_TRACE!("(%p %p %lx): Invalid username component found %s.\n", builder, data, flags, debugstr_wn(component, expected_len as ::core::ffi::c_int));
            return INET_E_INVALID_URL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn validate_password(
    builder: *const UriBuilder,
    data: *mut parse_data,
    flags: DWORD,
) -> HRESULT {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut pptr: *mut *const WCHAR = core::ptr::null_mut();
    let mut expected_len: DWORD = 0;

    if !(*builder).password.is_null() {
        ptr = (*builder).password;
        expected_len = (*builder).password_len;
    } else if ((*builder).modified_props & ((1 as DWORD) << (Uri_PROPERTY_PASSWORD as DWORD))) == 0
        && !(*builder).uri.is_null()
        && (*(*builder).uri).userinfo_split > -1
    {
        (*data).password = (*(*builder).uri)
            .canon_uri
            .offset((*(*builder).uri).userinfo_start as isize)
            .offset((*(*builder).uri).userinfo_split as isize)
            .offset(1 as isize);
        (*data).password_len = (*(*builder).uri)
            .userinfo_len
            .wrapping_sub((*(*builder).uri).userinfo_split as DWORD)
            .wrapping_sub(1);
        ptr = core::ptr::null();
    } else {
        ptr = core::ptr::null();
        expected_len = 0;
    }

    if !ptr.is_null() {
        let component: *const WCHAR = ptr;
        pptr = core::ptr::addr_of_mut!(ptr);
        if parse_password(pptr, data, flags, ALLOW_NULL_TERM_PASSWORD) != 0
            && (*data).password_len == expected_len
        {
            TRACE!(
                "(%p %p %lx): Found valid password component %s len=%ld.\n",
                builder,
                data,
                flags,
                debugstr_wn((*data).password, (*data).password_len as i32),
                (*data).password_len
            );
        } else {
            TRACE!(
                "(%p %p %lx): Invalid password component found %s.\n",
                builder,
                data,
                flags,
                debugstr_wn(component, expected_len as i32)
            );
            return INET_E_INVALID_URL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn validate_userinfo(builder: *const UriBuilder, data: *mut parse_data, flags: DWORD) -> HRESULT {
    let mut hr: HRESULT;

    hr = validate_username(builder, data, flags);
    if hr < 0 {
        return hr;
    }

    hr = validate_password(builder, data, flags);
    if hr < 0 {
        return hr;
    }

    return S_OK;
}

unsafe extern "C" fn validate_host(builder: *const UriBuilder, data: *mut parse_data) -> HRESULT {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut pptr: *mut *const WCHAR = core::ptr::null_mut();
    let mut expected_len: DWORD = 0;
    if !(*builder).host.is_null() {
        ptr = (*builder).host;
        expected_len = (*builder).host_len;
    } else if ((*builder).modified_props & 0x40 /* Uri_HAS_HOST */) == 0
        && !(*builder).uri.is_null()
        && (*(*builder).uri).host_start > -(1)
    {
        ptr = (*(*builder).uri).canon_uri.offset((*(*builder).uri).host_start as isize);
        expected_len = (*(*builder).uri).host_len;
    } else {
        ptr = core::ptr::null();
    }

    if !ptr.is_null() {
        let component: *const WCHAR = ptr;
        let _ = component;
        let extras: DWORD = (ALLOW_BRACKETLESS_IP_LITERAL | IGNORE_PORT_DELIMITER | SKIP_IP_FUTURE_CHECK) as DWORD;
        pptr = core::ptr::addr_of_mut!(ptr);

        if parse_host(pptr, data, extras) != 0 && (*data).host_len == expected_len {
            TRACE!(
                "(%p %p): Found valid host name %s len=%ld type=%d.\n",
                builder,
                data,
                debugstr_wn((*data).host, (*data).host_len as i32),
                (*data).host_len,
                (*data).host_type as u32
            );
        } else {
            return INET_E_INVALID_URL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn setup_port(builder: *const UriBuilder, data: *mut parse_data, flags: DWORD) {
    if (*builder).modified_props
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_PORT as ::core::ffi::c_int) as DWORD
        != 0
    {
        if (*builder).has_port != 0 {
            (*data).has_port = (TRUE as i32);
            (*data).port_value = (*builder).port;
        }
    } else if !(*builder).uri.is_null() && (*(*builder).uri).has_port != 0 {
        (*data).has_port = (TRUE as i32);
        (*data).port_value = (*(*builder).uri).port;
    }

    if (*data).has_port != 0 {
        TRACE!(
            "(%p %p %lx): Using %lu as port for IUri.\n",
            builder,
            data,
            flags,
            (*data).port_value
        );
    }
}

unsafe extern "C" fn validate_path(builder: *const UriBuilder, data: *mut parse_data, flags: DWORD) -> HRESULT {
    let mut ptr: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut component: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut pptr: *mut *const WCHAR = ::core::ptr::null_mut::<*const WCHAR>();
    let mut expected_len: DWORD = 0;
    let mut check_len: BOOL = (TRUE) as BOOL;
    let mut valid: BOOL = (FALSE) as BOOL;

    if !(*builder).path.is_null() {
        ptr = (*builder).path;
        expected_len = (*builder).path_len;
    } else if ((*builder).modified_props
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_PATH as ::core::ffi::c_int) as DWORD)
        == 0
        && !(*builder).uri.is_null()
        && (*(*builder).uri).path_start > -(1 as ::core::ffi::c_int)
    {
        ptr = (*(*builder).uri)
            .canon_uri
            .offset((*(*builder).uri).path_start as isize);
        expected_len = (*(*builder).uri).path_len;
    } else {
        ptr = RUSTCONV_WSTR_96A296D224F2.as_ptr();
        check_len = (FALSE) as BOOL;
        expected_len = (-(1 as ::core::ffi::c_int)) as DWORD;
    }

    component = ptr;
    pptr = &raw mut ptr;

    valid = if (*data).is_opaque != 0 {
        parse_path_opaque(pptr, data, flags)
    } else {
        parse_path_hierarchical(pptr, data, flags)
    };

    if valid == 0 || (check_len != 0 && expected_len != (*data).path_len) {
        WINE_TRACE!("(%p %p %lx): Invalid path component %s.\n", builder, data, flags, debugstr_wn(component, expected_len as ::core::ffi::c_int));
        return INET_E_INVALID_URL;
    }

    WINE_TRACE!("(%p %p %lx): Valid path component %s len=%ld.\n", builder, data, flags, debugstr_wn((*data).path, (*data).path_len as ::core::ffi::c_int), (*data).path_len);

    return S_OK;
}

unsafe extern "C" fn validate_query(builder: *const UriBuilder, data: *mut parse_data, flags: DWORD) -> HRESULT {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut pptr: *mut *const WCHAR = core::ptr::null_mut();
    let mut expected_len: DWORD = 0;
    if !(*builder).query.is_null() {
        ptr = (*builder).query;
        expected_len = (*builder).query_len;
    } else if (((*builder).modified_props
        & (((1 as ::core::ffi::c_int) << Uri_PROPERTY_QUERY as ::core::ffi::c_int) as DWORD))
        == 0)
        && !(*builder).uri.is_null()
        && (*(*builder).uri).query_start > -1
    {
        ptr = (*(*builder).uri)
            .canon_uri
            .offset((*(*builder).uri).query_start as isize);
        expected_len = (*(*builder).uri).query_len;
    }

    if !ptr.is_null() {
        let component: *const WCHAR = ptr;
        pptr = core::ptr::addr_of_mut!(ptr);

        if parse_query(pptr, data, flags) != 0 && expected_len == (*data).query_len {
            TRACE!(
                "(%p %p %lx): Valid query component %s len=%ld.\n",
                builder,
                data,
                flags,
                debugstr_wn((*data).query, (*data).query_len as ::core::ffi::c_int),
                (*data).query_len
            );
        } else {
            return INET_E_INVALID_URL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn validate_fragment(
    builder: *const UriBuilder,
    data: *mut parse_data,
    flags: DWORD,
) -> HRESULT {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut pptr: *mut *const WCHAR = core::ptr::null_mut();
    let mut expected_len: DWORD = 0;
    if !(*builder).fragment.is_null() {
        ptr = (*builder).fragment;
        expected_len = (*builder).fragment_len;
    } else if ((*builder).modified_props
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_FRAGMENT as ::core::ffi::c_int) as DWORD)
        == 0
        && !(*builder).uri.is_null()
        && (*(*builder).uri).fragment_start > -1
    {
        ptr = (*(*builder).uri)
            .canon_uri
            .offset((*(*builder).uri).fragment_start as isize);
        expected_len = (*(*builder).uri).fragment_len;
    }
    if !ptr.is_null() {
        let component: *const WCHAR = ptr;
        pptr = core::ptr::addr_of_mut!(ptr);
        if parse_fragment(pptr, data, flags) != 0 && expected_len == (*data).fragment_len {
            WINE_TRACE!("(%p %p %lx): Valid fragment component %s len=%ld.\n", builder, data, flags, debugstr_wn((*data).fragment, (*data).fragment_len as ::core::ffi::c_int), (*data).fragment_len);
        } else {
            return INET_E_INVALID_URL;
        }
    }
    return S_OK;
}

unsafe extern "C" fn validate_components(builder: *const UriBuilder, data: *mut parse_data, flags: DWORD) -> HRESULT {
    let mut hr: HRESULT = 0;

    memset(data as *mut core::ffi::c_void, 0, core::mem::size_of::<parse_data>());

    hr = validate_scheme_name(builder, data, flags);
    if hr < 0 {
        return hr;
    }

    /* Extra validation for file schemes. */
    if (*data).scheme_type as i32 == URL_SCHEME_FILE {
        if (!(*builder).password.is_null() || (!(*builder).uri.is_null() && (*(*builder).uri).userinfo_split > -1))
            || (!(*builder).username.is_null() || (!(*builder).uri.is_null() && (*(*builder).uri).userinfo_start > -1))
        {
            return INET_E_INVALID_URL;
        }
    }

    hr = validate_userinfo(builder, data, flags);
    if hr < 0 {
        return hr;
    }

    hr = validate_host(builder, data);
    if hr < 0 {
        return hr;
    }

    setup_port(builder, data, flags);

    /* The URI is opaque if it doesn't have an authority component. */
    if (*data).is_relative == 0 {
        (*data).is_opaque = ((*data).username.is_null()
            && (*data).password.is_null()
            && (*data).host.is_null()
            && (*data).has_port == 0
            && (*data).scheme_type as i32 != URL_SCHEME_FILE) as i32 as BOOL;
    } else {
        (*data).is_opaque = ((*data).host.is_null() && (*data).has_port == 0) as i32 as BOOL;
    }

    hr = validate_path(builder, data, flags);
    if hr < 0 {
        return hr;
    }

    hr = validate_query(builder, data, flags);
    if hr < 0 {
        return hr;
    }

    hr = validate_fragment(builder, data, flags);
    if hr < 0 {
        return hr;
    }

    return S_OK;
}

unsafe extern "C" fn compare_file_paths(a: *const Uri, b: *const Uri, ret: *mut BOOL) -> HRESULT {
    let mut canon_path_a: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut canon_path_b: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut len_a: DWORD;
    let mut len_b: DWORD;

    if (*a).path_len == 0 {
        *ret = ((*b).path_len == 0) as ::core::ffi::c_int as BOOL;
        return S_OK;
    }

    if (*b).path_len == 0 {
        *ret = (FALSE as i32);
        return S_OK;
    }

    /* Fast path */
    if (*a).path_len == (*b).path_len
        && wcsnicmp(
            (*a).canon_uri.offset((*a).path_start as isize),
            (*b).canon_uri.offset((*b).path_start as isize),
            (*a).path_len as usize,
        ) == 0
    {
        *ret = (TRUE as i32);
        return S_OK;
    }

    len_a = canonicalize_path_hierarchical(
        (*a).canon_uri.offset((*a).path_start as isize),
        (*a).path_len,
        (*a).scheme_type,
        (FALSE) as BOOL,
        0,
        (FALSE) as BOOL,
        core::ptr::null_mut::<WCHAR>(),
    );
    len_b = canonicalize_path_hierarchical(
        (*b).canon_uri.offset((*b).path_start as isize),
        (*b).path_len,
        (*b).scheme_type,
        (FALSE) as BOOL,
        0,
        (FALSE) as BOOL,
        core::ptr::null_mut::<WCHAR>(),
    );

    canon_path_a = malloc(
        (len_a as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
    ) as *mut WCHAR;
    if canon_path_a.is_null() {
        return E_OUTOFMEMORY;
    }
    canon_path_b = malloc(
        (len_b as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
    ) as *mut WCHAR;
    if canon_path_b.is_null() {
        free(canon_path_a as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    len_a = canonicalize_path_hierarchical(
        (*a).canon_uri.offset((*a).path_start as isize),
        (*a).path_len,
        (*a).scheme_type,
        (FALSE) as BOOL,
        0,
        (FALSE) as BOOL,
        canon_path_a,
    );
    len_b = canonicalize_path_hierarchical(
        (*b).canon_uri.offset((*b).path_start as isize),
        (*b).path_len,
        (*b).scheme_type,
        (FALSE) as BOOL,
        0,
        (FALSE) as BOOL,
        canon_path_b,
    );

    *ret = (len_a == len_b
        && wcsnicmp(canon_path_a, canon_path_b, len_a as usize) == 0)
        as ::core::ffi::c_int as BOOL;

    free(canon_path_a as *mut ::core::ffi::c_void);
    free(canon_path_b as *mut ::core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn compare_uris(a: *const Uri, b: *const Uri, ret: *mut BOOL) -> HRESULT {
    let known_scheme: BOOL = ((*a).scheme_type as i32 != URL_SCHEME_UNKNOWN) as BOOL;
    let are_hierarchical: BOOL = ((*a).authority_start > -1
        && (*b).authority_start > -1) as BOOL;
    let mut hres: HRESULT = 0;

    *ret = (FALSE as i32);

    if (*a).scheme_type as i32 != (*b).scheme_type as i32 {
        return S_OK;
    }

    /* Only compare the scheme names (if any) if their unknown scheme types. */
    if known_scheme == 0 {
        if ((*a).scheme_start > -1 && (*b).scheme_start > -1)
            && ((*a).scheme_len == (*b).scheme_len)
        {
            /* Make sure the schemes are the same. */
            if StrCmpNW(
                (*a).canon_uri.offset((*a).scheme_start as isize) as LPCWSTR,
                (*b).canon_uri.offset((*b).scheme_start as isize) as LPCWSTR,
                (*a).scheme_len as INT,
            ) != 0
            {
                return S_OK;
            }
        } else if (*a).scheme_len != (*b).scheme_len {
            /* One of the Uri's has a scheme name, while the other doesn't. */
            return S_OK;
        }
    }

    /* If they have a userinfo component, perform case sensitive compare. */
    if ((*a).userinfo_start > -1 && (*b).userinfo_start > -1)
        && ((*a).userinfo_len == (*b).userinfo_len)
    {
        if StrCmpNW(
            (*a).canon_uri.offset((*a).userinfo_start as isize) as LPCWSTR,
            (*b).canon_uri.offset((*b).userinfo_start as isize) as LPCWSTR,
            (*a).userinfo_len as INT,
        ) != 0
        {
            return S_OK;
        }
    } else if (*a).userinfo_len != (*b).userinfo_len {
        /* One of the Uri's had a userinfo, while the other one doesn't. */
        return S_OK;
    }

    /* Check if they have a host name. */
    if ((*a).host_start > -1 && (*b).host_start > -1)
        && ((*a).host_len == (*b).host_len)
    {
        /* Perform a case insensitive compare if they are a known scheme type. */
        if known_scheme != 0 {
            if StrCmpNIW(
                (*a).canon_uri.offset((*a).host_start as isize) as LPCWSTR,
                (*b).canon_uri.offset((*b).host_start as isize) as LPCWSTR,
                (*a).host_len as INT,
            ) != 0
            {
                return S_OK;
            }
        } else if StrCmpNW(
            (*a).canon_uri.offset((*a).host_start as isize) as LPCWSTR,
            (*b).canon_uri.offset((*b).host_start as isize) as LPCWSTR,
            (*a).host_len as INT,
        ) != 0
        {
            return S_OK;
        }
    } else if (*a).host_len != (*b).host_len {
        /* One of the Uri's had a host, while the other one didn't. */
        return S_OK;
    }

    if (*a).has_port != 0 && (*b).has_port != 0 {
        if (*a).port != (*b).port {
            return S_OK;
        }
    } else if (*a).has_port != 0 || (*b).has_port != 0 {
        /* One had a port, while the other one didn't. */
        return S_OK;
    }

    /* Windows is weird with how it handles paths. For example
     * One URI could be "http://google.com" (after canonicalization)
     * and one could be "http://google.com/" and the IsEqual function
     * would still evaluate to TRUE, but, only if they are both hierarchical
     * URIs.
     */
    if (*a).scheme_type as i32 == URL_SCHEME_FILE {
        let mut cmp: BOOL = 0;

        hres = compare_file_paths(a, b, core::ptr::addr_of_mut!(cmp));
        if hres < 0 || cmp == 0 {
            return hres;
        }
    } else if ((*a).path_start > -1 && (*b).path_start > -1)
        && ((*a).path_len == (*b).path_len)
    {
        if StrCmpNW(
            (*a).canon_uri.offset((*a).path_start as isize) as LPCWSTR,
            (*b).canon_uri.offset((*b).path_start as isize) as LPCWSTR,
            (*a).path_len as INT,
        ) != 0
        {
            return S_OK;
        }
    } else if are_hierarchical != 0
        && (*a).path_len == (1 as u32).wrapping_neg() as DWORD
        && (*b).path_len == 0 as DWORD
    {
        if *(*a).canon_uri.offset((*a).path_start as isize) != '/' as u16 {
            return S_OK;
        }
    } else if are_hierarchical != 0
        && (*b).path_len == 1 as DWORD
        && (*a).path_len == 0 as DWORD
    {
        if *(*b).canon_uri.offset((*b).path_start as isize) != '/' as u16 {
            return S_OK;
        }
    } else if (*a).path_len != (*b).path_len {
        return S_OK;
    }

    /* Compare the query strings of the two URIs. */
    if ((*a).query_start > -1 && (*b).query_start > -1)
        && ((*a).query_len == (*b).query_len)
    {
        if StrCmpNW(
            (*a).canon_uri.offset((*a).query_start as isize) as LPCWSTR,
            (*b).canon_uri.offset((*b).query_start as isize) as LPCWSTR,
            (*a).query_len as INT,
        ) != 0
        {
            return S_OK;
        }
    } else if (*a).query_len != (*b).query_len {
        return S_OK;
    }

    if ((*a).fragment_start > -1 && (*b).fragment_start > -1)
        && ((*a).fragment_len == (*b).fragment_len)
    {
        if StrCmpNW(
            (*a).canon_uri.offset((*a).fragment_start as isize) as LPCWSTR,
            (*b).canon_uri.offset((*b).fragment_start as isize) as LPCWSTR,
            (*a).fragment_len as INT,
        ) != 0
        {
            return S_OK;
        }
    } else if (*a).fragment_len != (*b).fragment_len {
        return S_OK;
    }

    /* If we get here, the two URIs are equivalent. */
    *ret = (TRUE as i32);
    return S_OK;
}

unsafe extern "C" fn convert_to_dos_path(
    mut path: *const WCHAR,
    mut path_len: DWORD,
    mut output: *mut WCHAR,
    mut output_len: *mut DWORD,
) {
    let mut ptr: *const WCHAR = path;
    if path_len > 3 && *ptr as i32 == '/' as i32 && is_drive_path(path.offset(1 as isize)) != 0 {
        ptr = ptr.offset(1);
    }
    while ptr < path.offset(path_len as isize) {
        if *ptr as i32 == '/' as i32 {
            if !output.is_null() {
                let fresh24 = output;
                output = output.offset(1);
                *fresh24 = '\\' as i32 as WCHAR;
            }
            *output_len = (*output_len).wrapping_add(1);
        } else {
            if !output.is_null() {
                let fresh25 = output;
                output = output.offset(1);
                *fresh25 = *ptr;
            }
            *output_len = (*output_len).wrapping_add(1);
        }
        ptr = ptr.offset(1);
    }
}

unsafe extern "C" fn generate_raw_uri(data: *const parse_data, uri: BSTR, flags: DWORD) -> DWORD {
    let mut length: DWORD = 0;

    if !(*data).scheme.is_null() {
        if !uri.is_null() {
            memcpy(
                uri as *mut core::ffi::c_void,
                (*data).scheme as *const core::ffi::c_void,
                ((*data).scheme_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            *uri.offset((*data).scheme_len as isize) = ':' as u16;
        }
        length = length.wrapping_add((*data).scheme_len.wrapping_add(1));
    }

    if (*data).is_opaque == 0 {
        if !uri.is_null() {
            *uri.offset(length as isize) = '/' as u16;
            *uri.offset(length.wrapping_add(1) as isize) = '/' as u16;
        }
        length = length.wrapping_add(2);

        if (flags & RAW_URI_CONVERT_TO_DOS_PATH) != 0
            && (*data).scheme_type as i32 == URL_SCHEME_FILE
            && !(*data).host.is_null()
        {
            if !uri.is_null() {
                *uri.offset(length as isize) = '\\' as u16;
                *uri.offset(length.wrapping_add(1) as isize) = '\\' as u16;
            }
            length = length.wrapping_add(2);
        }
    }

    if !(*data).username.is_null() {
        if !uri.is_null() {
            memcpy(
                uri.offset(length as isize) as *mut core::ffi::c_void,
                (*data).username as *const core::ffi::c_void,
                ((*data).username_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
        }
        length = length.wrapping_add((*data).username_len);
    }

    if !(*data).password.is_null() {
        if !uri.is_null() {
            *uri.offset(length as isize) = ':' as u16;
            memcpy(
                uri.offset(length as isize).offset(1 as isize)
                    as *mut core::ffi::c_void,
                (*data).password as *const core::ffi::c_void,
                ((*data).password_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
        }
        length = length.wrapping_add((*data).password_len.wrapping_add(1));
    }

    if !(*data).password.is_null() || !(*data).username.is_null() {
        if !uri.is_null() {
            *uri.offset(length as isize) = '@' as u16;
        }
        length = length.wrapping_add(1);
    }

    if !(*data).host.is_null() {
        let add_brackets: BOOL = ((*data).host_type as u32 == Uri_HOST_IPV6 as u32
            && *(*data).host as i32 != '[' as i32) as BOOL;
        if add_brackets != 0 {
            if !uri.is_null() {
                *uri.offset(length as isize) = '[' as u16;
            }
            length = length.wrapping_add(1);
        }

        if !uri.is_null() {
            memcpy(
                uri.offset(length as isize) as *mut core::ffi::c_void,
                (*data).host as *const core::ffi::c_void,
                ((*data).host_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
        }
        length = length.wrapping_add((*data).host_len);

        if add_brackets != 0 {
            if !uri.is_null() {
                *uri.offset(length as isize) = ']' as u16;
            }
            length = length.wrapping_add(1);
        }
    }

    if (*data).has_port != 0 {
        let mut i: DWORD = 0;
        let mut is_default: BOOL = (FALSE) as BOOL;

        i = 0;
        while (i as usize) < ARRAY_SIZE!(default_ports) as usize {
            if (*data).scheme_type as i32 == default_ports[i as usize].scheme as i32
                && (*data).port_value == default_ports[i as usize].port as DWORD
            {
                is_default = (TRUE) as BOOL;
            }
            i = i.wrapping_add(1);
        }

        if is_default == 0 || (flags & RAW_URI_FORCE_PORT_DISP) != 0 {
            if !uri.is_null() {
                *uri.offset(length as isize) = ':' as u16;
            }
            length = length.wrapping_add(1);

            if !uri.is_null() {
                length = length.wrapping_add(ui2str(
                    uri.offset(length as isize),
                    (*data).port_value as UINT,
                ));
            } else {
                length = length.wrapping_add(ui2str(
                    core::ptr::null_mut::<WCHAR>(),
                    (*data).port_value as UINT,
                ));
            }
        }
    }

    if (*data).is_opaque == 0 && !(*data).path.is_null() && *(*data).path as i32 != '/' as i32 {
        if !uri.is_null() {
            *uri.offset(length as isize) = '/' as u16;
        }
        length = length.wrapping_add(1);
    }

    if !(*data).path.is_null() {
        if (*data).is_opaque == 0
            && (*data).scheme_type as i32 == URL_SCHEME_FILE
            && (flags & RAW_URI_CONVERT_TO_DOS_PATH) != 0
        {
            let mut len: DWORD = 0;

            if !uri.is_null() {
                convert_to_dos_path(
                    (*data).path,
                    (*data).path_len,
                    uri.offset(length as isize),
                    &mut len,
                );
            } else {
                convert_to_dos_path(
                    (*data).path,
                    (*data).path_len,
                    core::ptr::null_mut::<WCHAR>(),
                    &mut len,
                );
            }

            length = length.wrapping_add(len);
        } else {
            if !uri.is_null() {
                memcpy(
                    uri.offset(length as isize) as *mut core::ffi::c_void,
                    (*data).path as *const core::ffi::c_void,
                    ((*data).path_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
            }
            length = length.wrapping_add((*data).path_len);
        }
    }

    if !(*data).query.is_null() {
        if !uri.is_null() {
            memcpy(
                uri.offset(length as isize) as *mut core::ffi::c_void,
                (*data).query as *const core::ffi::c_void,
                ((*data).query_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
        }
        length = length.wrapping_add((*data).query_len);
    }

    if !(*data).fragment.is_null() {
        if !uri.is_null() {
            memcpy(
                uri.offset(length as isize) as *mut core::ffi::c_void,
                (*data).fragment as *const core::ffi::c_void,
                ((*data).fragment_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
        }
        length = length.wrapping_add((*data).fragment_len);
    }

    if !uri.is_null() {
        TRACE!(
            "(%p %p): Generated raw uri=%s len=%ld\n",
            data,
            uri,
            debugstr_wn(uri, (length) as i32),
            length
        );
    } else {
        TRACE!(
            "(%p %p): Computed raw uri len=%ld\n",
            data,
            uri,
            length
        );
    }

    return length;
}

unsafe extern "C" fn generate_uri(
    builder: *const UriBuilder,
    data: *const parse_data,
    uri: *mut Uri,
    flags: DWORD,
) -> HRESULT {
    let mut hr: HRESULT;
    let length: DWORD = generate_raw_uri(data, core::ptr::null_mut::<OLECHAR>(), 0 as DWORD);
    (*uri).raw_uri = SysAllocStringLen(core::ptr::null::<OLECHAR>(), length as UINT);
    if (*uri).raw_uri.is_null() {
        return E_OUTOFMEMORY;
    }

    generate_raw_uri(data, (*uri).raw_uri, 0 as DWORD);

    hr = canonicalize_uri(data, uri, flags);
    if hr < 0 {
        if hr == E_INVALIDARG {
            return INET_E_INVALID_URL;
        }
        return hr;
    }

    (*uri).create_flags = flags;
    return S_OK;
}

unsafe extern "C" fn impl_from_IUri(iface: *mut IUri) -> *mut Uri {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(Uri, IUri_iface))) as *mut Uri;
}

unsafe extern "C" fn destroy_uri_obj(This: *mut Uri) {
    SysFreeString((*This).raw_uri);
    free((*This).canon_uri as *mut ::core::ffi::c_void);
    free(This as *mut ::core::ffi::c_void);
}

unsafe extern "system" fn Uri_QueryInterface(iface: *mut IUri, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut Uri = impl_from_IUri(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IUri_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IUri), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IUri_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IUriBuilderFactory), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IUriBuilderFactory_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IPersistStream), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IPersistStream_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IMarshal), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IMarshal_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IUriObj), riid) != false {
        *ppv = This as *mut core::ffi::c_void;
        return S_OK;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn Uri_AddRef(iface: *mut IUri) -> ULONG {
    let This: *mut Uri = impl_from_IUri(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn Uri_Release(iface: *mut IUri) -> ULONG {
    let mut This: *mut Uri = impl_from_IUri(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        destroy_uri_obj(This);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn Uri_GetPropertyBSTR(iface: *mut IUri, uriProp: Uri_PROPERTY, pbstrProperty: *mut BSTR, dwFlags: DWORD) -> HRESULT {
    let This: *mut Uri = impl_from_IUri(iface);
    let mut hres: HRESULT = 0;

    TRACE!("(%p %s)->(%d %p %lx)\n", This, debugstr_w((*This).canon_uri), uriProp as u32, pbstrProperty, dwFlags);

    if (*This).create_flags == 0 {
        return E_UNEXPECTED;
    }
    if pbstrProperty.is_null() {
        return E_POINTER;
    }

    if uriProp as u32 > Uri_PROPERTY_STRING_LAST as u32 {
        /* It only returns S_FALSE for the ZONE property... */
        if uriProp as u32 == Uri_PROPERTY_ZONE as u32 {
            *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
            if (*pbstrProperty).is_null() {
                return E_OUTOFMEMORY;
            }
            return S_FALSE;
        }

        *pbstrProperty = core::ptr::null_mut();
        return E_INVALIDARG;
    }

    if dwFlags != 0 as DWORD && dwFlags != Uri_DISPLAY_NO_FRAGMENT as DWORD && dwFlags != Uri_PUNYCODE_IDN_HOST as DWORD
        && dwFlags != Uri_DISPLAY_IDN_HOST as DWORD
    {
        return E_INVALIDARG;
    }

    if (dwFlags == Uri_DISPLAY_NO_FRAGMENT as DWORD && uriProp as u32 != Uri_PROPERTY_DISPLAY_URI as u32)
        || (dwFlags == Uri_PUNYCODE_IDN_HOST as DWORD && uriProp as u32 != Uri_PROPERTY_ABSOLUTE_URI as u32
            && uriProp as u32 != Uri_PROPERTY_DOMAIN as u32 && uriProp as u32 != Uri_PROPERTY_HOST as u32)
        || (dwFlags == Uri_DISPLAY_IDN_HOST as DWORD && uriProp as u32 != Uri_PROPERTY_ABSOLUTE_URI as u32
            && uriProp as u32 != Uri_PROPERTY_DOMAIN as u32 && uriProp as u32 != Uri_PROPERTY_HOST as u32)
    {
        return E_INVALIDARG;
    }

    match uriProp as u32 {
        0 => {
            /* Uri_PROPERTY_ABSOLUTE_URI */
            if (*This).display_modifiers & (URI_DISPLAY_NO_ABSOLUTE_URI as BOOL) != 0 {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }
            /* Uri_PUNYCODE_IDN_HOST doesn't remove user info containing only "@" and ":@" */
            else if dwFlags == Uri_PUNYCODE_IDN_HOST as DWORD && (*This).host_type as u32 == Uri_HOST_IDN as u32
                && (*This).host_start > -1
            {
                let mut punycode_host_len: u32 = 0;

                punycode_host_len = IdnToAscii(
                    0 as DWORD,
                    (*This).canon_uri.offset((*This).host_start as isize) as LPCWSTR,
                    (*This).host_len as c_int,
                    core::ptr::null_mut(),
                    0 as c_int,
                ) as u32;
                *pbstrProperty = SysAllocStringLen(
                    core::ptr::null(),
                    (*This).canon_len.wrapping_sub((*This).host_len).wrapping_add(punycode_host_len) as UINT,
                );
                hres = S_OK;
                if !(*pbstrProperty).is_null() {
                    memcpy(
                        *pbstrProperty as *mut c_void,
                        (*This).canon_uri as *const c_void,
                        ((*This).host_start as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                    IdnToAscii(
                        0 as DWORD,
                        (*This).canon_uri.offset((*This).host_start as isize) as LPCWSTR,
                        (*This).host_len as c_int,
                        (*pbstrProperty).offset((*This).host_start as isize),
                        punycode_host_len as c_int,
                    );
                    memcpy(
                        (*pbstrProperty)
                            .offset((*This).host_start as isize)
                            .offset(punycode_host_len as isize) as *mut c_void,
                        (*This)
                            .canon_uri
                            .offset((*This).host_start as isize)
                            .offset((*This).host_len as isize) as *const c_void,
                        ((*This).canon_len.wrapping_sub((*This).host_start as DWORD).wrapping_sub((*This).host_len) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                }
            } else {
                if (*This).scheme_type as u32 != URL_SCHEME_UNKNOWN as u32 && (*This).userinfo_start > -1 {
                    if (*This).userinfo_len == 0 as DWORD {
                        /* Don't include the '@' after the userinfo component. */
                        *pbstrProperty = SysAllocStringLen(
                            core::ptr::null(),
                            (*This).canon_len.wrapping_sub(1 as DWORD) as UINT,
                        );
                        hres = S_OK;
                        if !(*pbstrProperty).is_null() {
                            /* Copy everything before it. */
                            memcpy(
                                *pbstrProperty as *mut c_void,
                                (*This).canon_uri as *const c_void,
                                ((*This).userinfo_start as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                            );

                            /* And everything after it. */
                            memcpy(
                                (*pbstrProperty).offset((*This).userinfo_start as isize) as *mut c_void,
                                (*This)
                                    .canon_uri
                                    .offset((*This).userinfo_start as isize)
                                    .offset(1 as isize) as *const c_void,
                                ((*This).canon_len.wrapping_sub((*This).userinfo_start as DWORD).wrapping_sub(1 as DWORD) as usize)
                                    .wrapping_mul(core::mem::size_of::<WCHAR>()),
                            );
                        }
                    } else if (*This).userinfo_split == 0 && (*This).userinfo_len == 1 as DWORD {
                        /* Don't include the ":@" */
                        *pbstrProperty = SysAllocStringLen(
                            core::ptr::null(),
                            (*This).canon_len.wrapping_sub(2 as DWORD) as UINT,
                        );
                        hres = S_OK;
                        if !(*pbstrProperty).is_null() {
                            memcpy(
                                *pbstrProperty as *mut c_void,
                                (*This).canon_uri as *const c_void,
                                ((*This).userinfo_start as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                            );
                            memcpy(
                                (*pbstrProperty).offset((*This).userinfo_start as isize) as *mut c_void,
                                (*This)
                                    .canon_uri
                                    .offset((*This).userinfo_start as isize)
                                    .offset(2 as isize) as *const c_void,
                                ((*This).canon_len.wrapping_sub((*This).userinfo_start as DWORD).wrapping_sub(2 as DWORD) as usize)
                                    .wrapping_mul(core::mem::size_of::<WCHAR>()),
                            );
                        }
                    } else {
                        *pbstrProperty = SysAllocString((*This).canon_uri as *const OLECHAR);
                        hres = S_OK;
                    }
                } else {
                    *pbstrProperty = SysAllocString((*This).canon_uri as *const OLECHAR);
                    hres = S_OK;
                }
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        1 => {
            /* Uri_PROPERTY_AUTHORITY */
            if (*This).authority_start > -1 {
                if (*This).port_offset > -1
                    && is_default_port((*This).scheme_type, (*This).port) != 0
                    && (*This).display_modifiers & (URI_DISPLAY_NO_DEFAULT_PORT_AUTH as BOOL) != 0
                {
                    /* Don't include the port in the authority component. */
                    *pbstrProperty = SysAllocStringLen(
                        (*This).canon_uri.offset((*This).authority_start as isize) as *const OLECHAR,
                        (*This).port_offset as UINT,
                    );
                } else {
                    *pbstrProperty = SysAllocStringLen(
                        (*This).canon_uri.offset((*This).authority_start as isize) as *const OLECHAR,
                        (*This).authority_len as UINT,
                    );
                }
                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        2 => {
            /* Uri_PROPERTY_DISPLAY_URI */
            /* The Display URI contains everything except for the userinfo for known
             * scheme types.
             */
            if (*This).scheme_type as u32 != URL_SCHEME_UNKNOWN as u32 && (*This).userinfo_start > -1 {
                let mut length: u32 = (*This).canon_len.wrapping_sub((*This).userinfo_len);

                /* Skip fragment if Uri_DISPLAY_NO_FRAGMENT is specified */
                if dwFlags == Uri_DISPLAY_NO_FRAGMENT as DWORD && (*This).fragment_start > -1 {
                    length = length.wrapping_sub((*This).fragment_len);
                }

                *pbstrProperty = SysAllocStringLen(core::ptr::null(), length as UINT);

                if !(*pbstrProperty).is_null() {
                    /* Copy everything before the userinfo over. */
                    memcpy(
                        *pbstrProperty as *mut c_void,
                        (*This).canon_uri as *const c_void,
                        ((*This).userinfo_start as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );

                    /* Copy everything after the userinfo over. */
                    length = length.wrapping_sub(((*This).userinfo_start + 1 as INT) as u32);
                    memcpy(
                        (*pbstrProperty).offset((*This).userinfo_start as isize) as *mut c_void,
                        (*This)
                            .canon_uri
                            .offset((*This).userinfo_start as isize)
                            .offset((*This).userinfo_len as isize)
                            .offset(1 as isize) as *const c_void,
                        (length as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                }
            } else {
                let mut length_0: u32 = (*This).canon_len;

                /* Skip fragment if Uri_DISPLAY_NO_FRAGMENT is specified */
                if dwFlags == Uri_DISPLAY_NO_FRAGMENT as DWORD && (*This).fragment_start > -1 {
                    length_0 = length_0.wrapping_sub((*This).fragment_len);
                }

                *pbstrProperty = SysAllocStringLen((*This).canon_uri as *const OLECHAR, length_0 as UINT);
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            } else {
                hres = S_OK;
            }
        }
        3 => {
            /* Uri_PROPERTY_DOMAIN */
            if (*This).domain_offset > -1 {
                if dwFlags == Uri_PUNYCODE_IDN_HOST as DWORD && (*This).host_type as u32 == Uri_HOST_IDN as u32 {
                    let mut punycode_length: u32 = 0;

                    punycode_length = IdnToAscii(
                        0 as DWORD,
                        (*This)
                            .canon_uri
                            .offset((*This).host_start as isize)
                            .offset((*This).domain_offset as isize) as LPCWSTR,
                        (*This).host_len.wrapping_sub((*This).domain_offset as DWORD) as c_int,
                        core::ptr::null_mut(),
                        0 as c_int,
                    ) as u32;
                    *pbstrProperty = SysAllocStringLen(core::ptr::null(), punycode_length as UINT);
                    if !(*pbstrProperty).is_null() {
                        IdnToAscii(
                            0 as DWORD,
                            (*This)
                                .canon_uri
                                .offset((*This).host_start as isize)
                                .offset((*This).domain_offset as isize) as LPCWSTR,
                            (*This).host_len.wrapping_sub((*This).domain_offset as DWORD) as c_int,
                            *pbstrProperty,
                            punycode_length as c_int,
                        );
                    }
                } else {
                    *pbstrProperty = SysAllocStringLen(
                        (*This)
                            .canon_uri
                            .offset((*This).host_start as isize)
                            .offset((*This).domain_offset as isize) as *const OLECHAR,
                        (*This).host_len.wrapping_sub((*This).domain_offset as DWORD) as UINT,
                    );
                }

                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        4 => {
            /* Uri_PROPERTY_EXTENSION */
            if (*This).extension_offset > -1 {
                *pbstrProperty = SysAllocStringLen(
                    (*This)
                        .canon_uri
                        .offset((*This).path_start as isize)
                        .offset((*This).extension_offset as isize) as *const OLECHAR,
                    (*This).path_len.wrapping_sub((*This).extension_offset as DWORD) as UINT,
                );
                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        5 => {
            /* Uri_PROPERTY_FRAGMENT */
            if (*This).fragment_start > -1 {
                *pbstrProperty = SysAllocStringLen(
                    (*This).canon_uri.offset((*This).fragment_start as isize) as *const OLECHAR,
                    (*This).fragment_len as UINT,
                );
                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        6 => {
            /* Uri_PROPERTY_HOST */
            if (*This).host_start > -1 {
                /* The '[' and ']' aren't included for IPv6 addresses. */
                if (*This).host_type as u32 == Uri_HOST_IPV6 as u32 {
                    *pbstrProperty = SysAllocStringLen(
                        (*This)
                            .canon_uri
                            .offset((*This).host_start as isize)
                            .offset(1 as isize) as *const OLECHAR,
                        (*This).host_len.wrapping_sub(2 as DWORD) as UINT,
                    );
                } else if dwFlags == Uri_PUNYCODE_IDN_HOST as DWORD && (*This).host_type as u32 == Uri_HOST_IDN as u32 {
                    let mut punycode_length_0: u32 = 0;

                    punycode_length_0 = IdnToAscii(
                        0 as DWORD,
                        (*This).canon_uri.offset((*This).host_start as isize) as LPCWSTR,
                        (*This).host_len as c_int,
                        core::ptr::null_mut(),
                        0 as c_int,
                    ) as u32;
                    *pbstrProperty = SysAllocStringLen(core::ptr::null(), punycode_length_0 as UINT);
                    if !(*pbstrProperty).is_null() {
                        IdnToAscii(
                            0 as DWORD,
                            (*This).canon_uri.offset((*This).host_start as isize) as LPCWSTR,
                            (*This).host_len as c_int,
                            *pbstrProperty,
                            punycode_length_0 as c_int,
                        );
                    }
                } else {
                    *pbstrProperty = SysAllocStringLen(
                        (*This).canon_uri.offset((*This).host_start as isize) as *const OLECHAR,
                        (*This).host_len as UINT,
                    );
                }

                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        7 => {
            /* Uri_PROPERTY_PASSWORD */
            if (*This).userinfo_split > -1 {
                *pbstrProperty = SysAllocStringLen(
                    (*This)
                        .canon_uri
                        .offset((*This).userinfo_start as isize)
                        .offset((*This).userinfo_split as isize)
                        .offset(1 as isize) as *const OLECHAR,
                    (*This)
                        .userinfo_len
                        .wrapping_sub((*This).userinfo_split as DWORD)
                        .wrapping_sub(1 as DWORD) as UINT,
                );
                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                return E_OUTOFMEMORY;
            }
        }
        8 => {
            /* Uri_PROPERTY_PATH */
            if (*This).path_start > -1 {
                *pbstrProperty = SysAllocStringLen(
                    (*This).canon_uri.offset((*This).path_start as isize) as *const OLECHAR,
                    (*This).path_len as UINT,
                );
                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        9 => {
            /* Uri_PROPERTY_PATH_AND_QUERY */
            if (*This).path_start > -1 {
                *pbstrProperty = SysAllocStringLen(
                    (*This).canon_uri.offset((*This).path_start as isize) as *const OLECHAR,
                    (*This).path_len.wrapping_add((*This).query_len) as UINT,
                );
                hres = S_OK;
            } else if (*This).query_start > -1 {
                *pbstrProperty = SysAllocStringLen(
                    (*This).canon_uri.offset((*This).query_start as isize) as *const OLECHAR,
                    (*This).query_len as UINT,
                );
                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        10 => {
            /* Uri_PROPERTY_QUERY */
            if (*This).query_start > -1 {
                *pbstrProperty = SysAllocStringLen(
                    (*This).canon_uri.offset((*This).query_start as isize) as *const OLECHAR,
                    (*This).query_len as UINT,
                );
                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        11 => {
            /* Uri_PROPERTY_RAW_URI */
            *pbstrProperty = SysAllocString((*This).raw_uri as *const OLECHAR);
            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            } else {
                hres = S_OK;
            }
        }
        12 => {
            /* Uri_PROPERTY_SCHEME_NAME */
            if (*This).scheme_start > -1 {
                *pbstrProperty = SysAllocStringLen(
                    (*This).canon_uri.offset((*This).scheme_start as isize) as *const OLECHAR,
                    (*This).scheme_len as UINT,
                );
                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        13 => {
            /* Uri_PROPERTY_USER_INFO */
            if (*This).userinfo_start > -1 {
                *pbstrProperty = SysAllocStringLen(
                    (*This).canon_uri.offset((*This).userinfo_start as isize) as *const OLECHAR,
                    (*This).userinfo_len as UINT,
                );
                hres = S_OK;
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                hres = E_OUTOFMEMORY;
            }
        }
        14 => {
            /* Uri_PROPERTY_USER_NAME */
            if (*This).userinfo_start > -1 && (*This).userinfo_split != 0 {
                /* If userinfo_split is set, that means a password exists
                 * so the username is only from userinfo_start to userinfo_split.
                 */
                if (*This).userinfo_split > -1 {
                    *pbstrProperty = SysAllocStringLen(
                        (*This).canon_uri.offset((*This).userinfo_start as isize) as *const OLECHAR,
                        (*This).userinfo_split as UINT,
                    );
                    hres = S_OK;
                } else {
                    *pbstrProperty = SysAllocStringLen(
                        (*This).canon_uri.offset((*This).userinfo_start as isize) as *const OLECHAR,
                        (*This).userinfo_len as UINT,
                    );
                    hres = S_OK;
                }
            } else {
                *pbstrProperty = SysAllocStringLen(core::ptr::null(), 0 as UINT);
                hres = S_FALSE;
            }

            if (*pbstrProperty).is_null() {
                return E_OUTOFMEMORY;
            }
        }
        _ => {
            FIXME!("(%p)->(%d %p %lx)\n", This, uriProp as u32, pbstrProperty, dwFlags);
            hres = E_NOTIMPL;
        }
    }

    return hres;
}

unsafe extern "system" fn Uri_GetPropertyLength(
    mut iface: *mut IUri,
    mut uriProp: Uri_PROPERTY,
    mut pcchProperty: *mut DWORD,
    mut dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut Uri = impl_from_IUri(iface);
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        TRACE!(
            "(%p %s)->(%d %p %lx)\n",
            This,
            debugstr_w((*This).canon_uri),
            uriProp as u32,
            pcchProperty,
            dwFlags
        );
    }
    if (*This).create_flags == 0 {
        return E_UNEXPECTED;
    }
    if pcchProperty.is_null() {
        return E_INVALIDARG;
    }
    if uriProp as u32 > Uri_PROPERTY_STRING_LAST as u32 {
        return E_INVALIDARG;
    }
    if dwFlags != 0
        && dwFlags != Uri_DISPLAY_NO_FRAGMENT as DWORD
        && dwFlags != Uri_PUNYCODE_IDN_HOST as DWORD
        && dwFlags != Uri_DISPLAY_IDN_HOST as DWORD
    {
        *pcchProperty = 0;
        return E_INVALIDARG;
    }
    match uriProp as u32 {
        0 => {
            if (*This).display_modifiers as i32 & (URI_DISPLAY_NO_ABSOLUTE_URI as i32) != 0 {
                *pcchProperty = 0;
                hres = S_FALSE;
            } else if dwFlags == Uri_PUNYCODE_IDN_HOST as DWORD
                && (*This).host_type as u32 == Uri_HOST_IDN as u32
                && (*This).host_start > -1
            {
                let mut punycode_host_len: u32 = IdnToAscii(
                    0,
                    (*This).canon_uri.offset((*This).host_start as isize) as LPCWSTR,
                    (*This).host_len as i32,
                    core::ptr::null_mut::<WCHAR>(),
                    0,
                ) as u32;
                *pcchProperty = (*This)
                    .canon_len
                    .wrapping_sub((*This).host_len)
                    .wrapping_add(punycode_host_len as DWORD);
                hres = S_OK;
            } else {
                if (*This).scheme_type as i32 != URL_SCHEME_UNKNOWN {
                    if (*This).userinfo_start > -1
                        && (*This).userinfo_len == 0
                    {
                        *pcchProperty = (*This).canon_len.wrapping_sub(1);
                    } else if (*This).userinfo_start > -1
                        && (*This).userinfo_len == 1
                        && (*This).userinfo_split == 0
                    {
                        *pcchProperty = (*This).canon_len.wrapping_sub(2);
                    } else {
                        *pcchProperty = (*This).canon_len;
                    }
                } else {
                    *pcchProperty = (*This).canon_len;
                }
                hres = S_OK;
            }
        }
        1 => {
            if (*This).port_offset > -1
                && (*This).display_modifiers as i32 & (URI_DISPLAY_NO_DEFAULT_PORT_AUTH as i32) != 0
                && is_default_port((*This).scheme_type, (*This).port) != 0
            {
                *pcchProperty = (*This).port_offset as DWORD;
            } else {
                *pcchProperty = (*This).authority_len;
            }
            hres = if (*This).authority_start > -1 {
                S_OK
            } else {
                S_FALSE
            };
        }
        2 => {
            if (*This).scheme_type as i32 != URL_SCHEME_UNKNOWN
                && (*This).userinfo_start > -1
            {
                *pcchProperty = (*This)
                    .canon_len
                    .wrapping_sub((*This).userinfo_len)
                    .wrapping_sub(1);
            } else {
                *pcchProperty = (*This).canon_len;
            }
            if dwFlags == Uri_DISPLAY_NO_FRAGMENT as DWORD
                && (*This).fragment_start > -1
            {
                *pcchProperty = (*pcchProperty).wrapping_sub((*This).fragment_len);
            }
            hres = S_OK;
        }
        3 => {
            if (*This).domain_offset > -1 {
                if dwFlags == Uri_PUNYCODE_IDN_HOST as DWORD
                    && (*This).host_type as u32 == Uri_HOST_IDN as u32
                {
                    *pcchProperty = IdnToAscii(
                        0,
                        (*This)
                            .canon_uri
                            .offset((*This).host_start as isize)
                            .offset((*This).domain_offset as isize)
                            as LPCWSTR,
                        (*This).host_len.wrapping_sub((*This).domain_offset as DWORD) as i32,
                        core::ptr::null_mut::<WCHAR>(),
                        0,
                    ) as DWORD;
                } else {
                    *pcchProperty = (*This).host_len.wrapping_sub((*This).domain_offset as DWORD);
                }
            } else {
                *pcchProperty = 0;
            }
            hres = if (*This).domain_offset > -1 {
                S_OK
            } else {
                S_FALSE
            };
        }
        4 => {
            if (*This).extension_offset > -1 {
                *pcchProperty = (*This).path_len.wrapping_sub((*This).extension_offset as DWORD);
                hres = S_OK;
            } else {
                *pcchProperty = 0;
                hres = S_FALSE;
            }
        }
        5 => {
            *pcchProperty = (*This).fragment_len;
            hres = if (*This).fragment_start > -1 {
                S_OK
            } else {
                S_FALSE
            };
        }
        6 => {
            *pcchProperty = (*This).host_len;
            if (*This).host_type as u32 == Uri_HOST_IPV6 as u32 {
                *pcchProperty = (*pcchProperty).wrapping_sub(2);
            } else if dwFlags == Uri_PUNYCODE_IDN_HOST as DWORD
                && (*This).host_type as u32 == Uri_HOST_IDN as u32
                && (*This).host_start > -1
            {
                *pcchProperty = IdnToAscii(
                    0,
                    (*This).canon_uri.offset((*This).host_start as isize) as LPCWSTR,
                    (*This).host_len as i32,
                    core::ptr::null_mut::<WCHAR>(),
                    0,
                ) as DWORD;
            }
            hres = if (*This).host_start > -1 {
                S_OK
            } else {
                S_FALSE
            };
        }
        7 => {
            *pcchProperty = if (*This).userinfo_split > -1 {
                (*This)
                    .userinfo_len
                    .wrapping_sub((*This).userinfo_split as DWORD)
                    .wrapping_sub(1)
            } else {
                0
            };
            hres = if (*This).userinfo_split > -1 {
                S_OK
            } else {
                S_FALSE
            };
        }
        8 => {
            *pcchProperty = (*This).path_len;
            hres = if (*This).path_start > -1 {
                S_OK
            } else {
                S_FALSE
            };
        }
        9 => {
            *pcchProperty = (*This).path_len.wrapping_add((*This).query_len);
            hres = if (*This).path_start > -1
                || (*This).query_start > -1
            {
                S_OK
            } else {
                S_FALSE
            };
        }
        10 => {
            *pcchProperty = (*This).query_len;
            hres = if (*This).query_start > -1 {
                S_OK
            } else {
                S_FALSE
            };
        }
        11 => {
            *pcchProperty = SysStringLen((*This).raw_uri) as DWORD;
            hres = S_OK;
        }
        12 => {
            *pcchProperty = (*This).scheme_len;
            hres = if (*This).scheme_start > -1 {
                S_OK
            } else {
                S_FALSE
            };
        }
        13 => {
            *pcchProperty = (*This).userinfo_len;
            hres = if (*This).userinfo_start > -1 {
                S_OK
            } else {
                S_FALSE
            };
        }
        14 => {
            *pcchProperty = if (*This).userinfo_split > -1 {
                (*This).userinfo_split as DWORD
            } else {
                (*This).userinfo_len
            };
            if (*This).userinfo_split == 0 {
                hres = S_FALSE;
            } else {
                hres = if (*This).userinfo_start > -1 {
                    S_OK
                } else {
                    S_FALSE
                };
            }
        }
        _ => {
            if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
                FIXME!(
                    "(%p)->(%d %p %lx)\n",
                    This,
                    uriProp as u32,
                    pcchProperty,
                    dwFlags
                );
            }
            hres = E_NOTIMPL;
        }
    }
    if hres == S_OK
        && ((dwFlags == Uri_DISPLAY_NO_FRAGMENT as DWORD
            && uriProp as u32 != Uri_PROPERTY_DISPLAY_URI as u32)
            || (dwFlags == Uri_PUNYCODE_IDN_HOST as DWORD
                && uriProp as u32 != Uri_PROPERTY_ABSOLUTE_URI as u32
                && uriProp as u32 != Uri_PROPERTY_DOMAIN as u32
                && uriProp as u32 != Uri_PROPERTY_HOST as u32)
            || (dwFlags == Uri_DISPLAY_IDN_HOST as DWORD
                && uriProp as u32 != Uri_PROPERTY_ABSOLUTE_URI as u32
                && uriProp as u32 != Uri_PROPERTY_DOMAIN as u32
                && uriProp as u32 != Uri_PROPERTY_HOST as u32))
    {
        *pcchProperty = 0;
        hres = E_INVALIDARG;
    }
    return hres;
}
unsafe extern "system" fn Uri_GetPropertyDWORD(iface: *mut IUri, uriProp: Uri_PROPERTY, pcchProperty: *mut DWORD, dwFlags: DWORD) -> HRESULT {
    let This: *mut Uri = impl_from_IUri(iface);
    let mut hres: HRESULT;

    if (*This).create_flags == 0 {
        return E_UNEXPECTED;
    }
    if pcchProperty.is_null() {
        return E_INVALIDARG;
    }

    /* Microsoft's implementation for the ZONE property of a URI seems to be lacking...
     * From what I can tell, instead of checking which URLZONE the URI belongs to it
     * simply assigns URLZONE_INVALID and returns E_NOTIMPL. This also applies to the GetZone
     * function.
     */
    if uriProp as ::core::ffi::c_uint == Uri_PROPERTY_ZONE as ::core::ffi::c_uint {
        *pcchProperty = (URLZONE_INVALID) as u32;
        return E_NOTIMPL;
    }

    if (uriProp as ::core::ffi::c_uint) < Uri_PROPERTY_DWORD_START as ::core::ffi::c_uint {
        *pcchProperty = 0;
        return E_INVALIDARG;
    }

    match uriProp as ::core::ffi::c_uint {
        // Uri_PROPERTY_HOST_TYPE
        15 => {
            *pcchProperty = (*This).host_type as DWORD;
            hres = S_OK;
        }
        // Uri_PROPERTY_PORT
        16 => {
            if (*This).has_port == 0 {
                *pcchProperty = 0;
                hres = S_FALSE;
            } else {
                *pcchProperty = (*This).port;
                hres = S_OK;
            }
        }
        // Uri_PROPERTY_SCHEME
        17 => {
            *pcchProperty = (*This).scheme_type as DWORD;
            hres = S_OK;
        }
        _ => {
            FIXME!("(%p)->(%d %p %lx)\n", This, uriProp as ::core::ffi::c_uint, pcchProperty, dwFlags);
            hres = E_NOTIMPL;
        }
    }

    return hres;
}

unsafe extern "system" fn Uri_HasProperty(iface: *mut IUri, uriProp: Uri_PROPERTY, pfHasProperty: *mut BOOL) -> HRESULT {
    let mut This: *mut Uri = impl_from_IUri(iface);

    if pfHasProperty.is_null() {
        return E_INVALIDARG;
    }

    match uriProp as u32 {
        0 => {
            // Uri_PROPERTY_ABSOLUTE_URI
            *pfHasProperty = (((*This).display_modifiers & (URI_DISPLAY_NO_ABSOLUTE_URI as BOOL)) == 0) as BOOL;
        }
        1 => {
            // Uri_PROPERTY_AUTHORITY
            *pfHasProperty = ((*This).authority_start > -1) as BOOL;
        }
        2 => {
            // Uri_PROPERTY_DISPLAY_URI
            *pfHasProperty = (TRUE as i32);
        }
        3 => {
            // Uri_PROPERTY_DOMAIN
            *pfHasProperty = ((*This).domain_offset > -1) as BOOL;
        }
        4 => {
            // Uri_PROPERTY_EXTENSION
            *pfHasProperty = ((*This).extension_offset > -1) as BOOL;
        }
        5 => {
            // Uri_PROPERTY_FRAGMENT
            *pfHasProperty = ((*This).fragment_start > -1) as BOOL;
        }
        6 => {
            // Uri_PROPERTY_HOST
            *pfHasProperty = ((*This).host_start > -1) as BOOL;
        }
        7 => {
            // Uri_PROPERTY_PASSWORD
            *pfHasProperty = ((*This).userinfo_split > -1) as BOOL;
        }
        8 => {
            // Uri_PROPERTY_PATH
            *pfHasProperty = ((*This).path_start > -1) as BOOL;
        }
        9 => {
            // Uri_PROPERTY_PATH_AND_QUERY
            *pfHasProperty = (((*This).path_start > -1)
                || ((*This).query_start > -1)) as BOOL;
        }
        10 => {
            // Uri_PROPERTY_QUERY
            *pfHasProperty = ((*This).query_start > -1) as BOOL;
        }
        11 => {
            // Uri_PROPERTY_RAW_URI
            *pfHasProperty = (TRUE as i32);
        }
        12 => {
            // Uri_PROPERTY_SCHEME_NAME
            *pfHasProperty = ((*This).scheme_start > -1) as BOOL;
        }
        13 => {
            // Uri_PROPERTY_USER_INFO
            *pfHasProperty = ((*This).userinfo_start > -1) as BOOL;
        }
        14 => {
            // Uri_PROPERTY_USER_NAME
            if (*This).userinfo_split == 0 {
                *pfHasProperty = (FALSE as i32);
            } else {
                *pfHasProperty = ((*This).userinfo_start > -1) as BOOL;
            }
        }
        15 => {
            // Uri_PROPERTY_HOST_TYPE
            *pfHasProperty = (TRUE as i32);
        }
        16 => {
            // Uri_PROPERTY_PORT
            *pfHasProperty = (*This).has_port;
        }
        17 => {
            // Uri_PROPERTY_SCHEME
            *pfHasProperty = (TRUE as i32);
        }
        18 => {
            // Uri_PROPERTY_ZONE
            *pfHasProperty = (FALSE as i32);
        }
        _ => {
            FIXME!("(%p)->(%d %p): Unsupported property type.\n", This, uriProp as u32, pfHasProperty);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}

unsafe extern "system" fn Uri_GetAbsoluteUri(iface: *mut IUri, pstrAbsoluteUri: *mut BSTR) -> HRESULT {
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_ABSOLUTE_URI, pstrAbsoluteUri, 0);
}

unsafe extern "system" fn Uri_GetAuthority(
    iface: *mut IUri,
    pstrAuthority: *mut BSTR,
) -> HRESULT {
    WINE_TRACE!("(%p)->(%p)\n", iface, pstrAuthority);
    return IUri_GetPropertyBSTR(iface, (Uri_PROPERTY_AUTHORITY) as Uri_PROPERTY, pstrAuthority, 0);
}

unsafe extern "system" fn Uri_GetDisplayUri(iface: *mut IUri, pstrDisplayUri: *mut BSTR) -> HRESULT {
    return IUri_GetPropertyBSTR(iface, (Uri_PROPERTY_DISPLAY_URI) as Uri_PROPERTY, pstrDisplayUri, 0);
}
unsafe extern "system" fn Uri_GetDomain(iface: *mut IUri, pstrDomain: *mut BSTR) -> HRESULT {
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_DOMAIN, pstrDomain, 0);
}

unsafe extern "system" fn Uri_GetExtension(
    mut iface: *mut IUri,
    mut pstrExtension: *mut BSTR,
) -> HRESULT {
    WINE_TRACE!("(%p)->(%p)\n", iface, pstrExtension);
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_EXTENSION, pstrExtension, 0 as DWORD);
}
unsafe extern "system" fn Uri_GetFragment(iface: *mut IUri, pstrFragment: *mut BSTR) -> HRESULT {
    WINE_TRACE!("(%p)->(%p)\n", iface, pstrFragment);
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_FRAGMENT, pstrFragment, 0);
}

unsafe extern "system" fn Uri_GetHost(iface: *mut IUri, pstrHost: *mut BSTR) -> HRESULT {
    WINE_TRACE!("(%p)->(%p)\n", iface, pstrHost);
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_HOST, pstrHost, 0);
}

unsafe extern "system" fn Uri_GetPassword(iface: *mut IUri, pstrPassword: *mut BSTR) -> HRESULT {
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_PASSWORD, pstrPassword, 0);
}

unsafe extern "system" fn Uri_GetPath(iface: *mut IUri, pstrPath: *mut BSTR) -> HRESULT {
    const Uri_PROPERTY_PATH: i32 = 8; // Uri_PROPERTY_PATH
    return IUri_GetPropertyBSTR(iface, (Uri_PROPERTY_PATH) as Uri_PROPERTY, pstrPath, 0);
}
unsafe extern "system" fn Uri_GetPathAndQuery(iface: *mut IUri, pstrPathAndQuery: *mut BSTR) -> HRESULT {
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_PATH_AND_QUERY, pstrPathAndQuery, 0);
}

unsafe extern "system" fn Uri_GetQuery(iface: *mut IUri, pstrQuery: *mut BSTR) -> HRESULT {
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_QUERY, pstrQuery, 0);
}

unsafe extern "system" fn Uri_GetRawUri(iface: *mut IUri, pstrRawUri: *mut BSTR) -> HRESULT {
    WINE_TRACE!("(%p)->(%p)\n", iface, pstrRawUri);
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_RAW_URI, pstrRawUri, 0);
}
unsafe extern "system" fn Uri_GetSchemeName(iface: *mut IUri, pstrSchemeName: *mut BSTR) -> HRESULT {
    TRACE!("(%p)->(%p)\n", iface, pstrSchemeName);
    return IUri_GetPropertyBSTR(iface, 12 /* Uri_PROPERTY_SCHEME_NAME */, pstrSchemeName, 0);
}

unsafe extern "system" fn Uri_GetUserInfo(iface: *mut IUri, pstrUserInfo: *mut BSTR) -> HRESULT {
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_USER_INFO, pstrUserInfo, 0);
}

unsafe extern "system" fn Uri_GetUserName(iface: *mut IUri, pstrUserName: *mut BSTR) -> HRESULT {
    return IUri_GetPropertyBSTR(iface, Uri_PROPERTY_USER_NAME, pstrUserName, 0);
}

unsafe extern "system" fn Uri_GetHostType(iface: *mut IUri, pdwHostType: *mut DWORD) -> HRESULT {
    return IUri_GetPropertyDWORD(iface, Uri_PROPERTY_HOST_TYPE, pdwHostType, 0);
}

unsafe extern "system" fn Uri_GetPort(iface: *mut IUri, pdwPort: *mut DWORD) -> HRESULT {
    return IUri_GetPropertyDWORD(iface, Uri_PROPERTY_PORT, pdwPort, 0);
}

unsafe extern "system" fn Uri_GetScheme(iface: *mut IUri, pdwScheme: *mut DWORD) -> HRESULT {
    WINE_TRACE!("(%p)->(%p)\n", iface, pdwScheme);
    return IUri_GetPropertyDWORD(iface, Uri_PROPERTY_SCHEME, pdwScheme, 0);
}

unsafe extern "system" fn Uri_GetZone(iface: *mut IUri, pdwZone: *mut DWORD) -> HRESULT {
    return IUri_GetPropertyDWORD(iface, Uri_PROPERTY_ZONE, pdwZone, 0);
}

unsafe extern "system" fn Uri_GetProperties(iface: *mut IUri, pdwProperties: *mut DWORD) -> HRESULT {
    let This: *mut Uri = impl_from_IUri(iface);
    TRACE!(
        "(%p %s)->(%p)\n",
        This,
        debugstr_w((*This).canon_uri),
        pdwProperties
    );

    if (*This).create_flags == 0 {
        return E_UNEXPECTED;
    }
    if pdwProperties.is_null() {
        return E_INVALIDARG;
    }

    /* All URIs have these. */
    *pdwProperties = (((1 << Uri_PROPERTY_DISPLAY_URI)
        | (1 << Uri_PROPERTY_RAW_URI)
        | (1 << Uri_PROPERTY_SCHEME)
        | (1 << Uri_PROPERTY_HOST_TYPE)) as DWORD);

    if ((*This).display_modifiers as i32 & (URI_DISPLAY_NO_ABSOLUTE_URI as i32)) == 0 {
        *pdwProperties |= ((1 << Uri_PROPERTY_ABSOLUTE_URI) as DWORD);
    }

    if (*This).scheme_start > -1 {
        *pdwProperties |= ((1 << Uri_PROPERTY_SCHEME_NAME) as DWORD);
    }

    if (*This).authority_start > -1 {
        *pdwProperties |= ((1 << Uri_PROPERTY_AUTHORITY) as DWORD);
        if (*This).userinfo_start > -1 {
            *pdwProperties |= ((1 << Uri_PROPERTY_USER_INFO) as DWORD);
            if (*This).userinfo_split != 0 {
                *pdwProperties |= ((1 << Uri_PROPERTY_USER_NAME) as DWORD);
            }
        }
        if (*This).userinfo_split > -1 {
            *pdwProperties |= ((1 << Uri_PROPERTY_PASSWORD) as DWORD);
        }
        if (*This).host_start > -1 {
            *pdwProperties |= ((1 << Uri_PROPERTY_HOST) as DWORD);
        }
        if (*This).domain_offset > -1 {
            *pdwProperties |= ((1 << Uri_PROPERTY_DOMAIN) as DWORD);
        }
    }

    if (*This).has_port != 0 {
        *pdwProperties |= ((1 << Uri_PROPERTY_PORT) as DWORD);
    }
    if (*This).path_start > -1 {
        *pdwProperties |= (((1 << Uri_PROPERTY_PATH) | (1 << Uri_PROPERTY_PATH_AND_QUERY)) as DWORD);
    }
    if (*This).query_start > -1 {
        *pdwProperties |= (((1 << Uri_PROPERTY_QUERY) | (1 << Uri_PROPERTY_PATH_AND_QUERY)) as DWORD);
    }

    if (*This).extension_offset > -1 {
        *pdwProperties |= ((1 << Uri_PROPERTY_EXTENSION) as DWORD);
    }

    if (*This).fragment_start > -1 {
        *pdwProperties |= ((1 << Uri_PROPERTY_FRAGMENT) as DWORD);
    }

    return S_OK;
}

unsafe extern "system" fn Uri_IsEqual(iface: *mut IUri, pUri: *mut IUri, pfEqual: *mut BOOL) -> HRESULT {
    let mut This: *mut Uri = impl_from_IUri(iface);
    let mut other: *mut Uri;

    TRACE!(
        "(%p %s)->(%p %p)\n",
        This,
        debugstr_w((*This).canon_uri),
        pUri,
        pfEqual
    );

    if (*This).create_flags == 0 {
        return E_UNEXPECTED;
    }
    if pfEqual.is_null() {
        return E_POINTER;
    }

    if pUri.is_null() {
        *pfEqual = (FALSE as i32);

        /* For some reason Windows returns S_OK here... */
        return S_OK;
    }

    /* Try to convert it to a Uri (allows for a more simple comparison). */
    other = get_uri_obj(pUri);
    if other.is_null() {
        FIXME!(
            "(%p)->(%p %p) No support for unknown IUri's yet.\n",
            iface,
            pUri,
            pfEqual
        );
        return E_NOTIMPL;
    }

    TRACE!("comparing to %s\n", debugstr_w((*other).canon_uri));
    return compare_uris(This, other, pfEqual);
}

unsafe extern "C" fn impl_from_IUriBuilderFactory(iface: *mut IUriBuilderFactory) -> *mut Uri {
    return (iface as *mut u8).sub(core::mem::offset_of!(Uri, IUriBuilderFactory_iface)) as *mut Uri;
}

unsafe extern "system" fn UriBuilderFactory_QueryInterface(iface: *mut IUriBuilderFactory, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut Uri = impl_from_IUriBuilderFactory(iface);
    return IUri_QueryInterface(core::ptr::addr_of_mut!((*This).IUri_iface), riid, ppv);
}

unsafe extern "system" fn UriBuilderFactory_AddRef(iface: *mut IUriBuilderFactory) -> ULONG {
    let This: *mut Uri = impl_from_IUriBuilderFactory(iface);
    return IUri_AddRef(core::ptr::addr_of_mut!((*This).IUri_iface));
}
unsafe extern "system" fn UriBuilderFactory_Release(iface: *mut IUriBuilderFactory) -> ULONG {
    let This: *mut Uri = impl_from_IUriBuilderFactory(iface);
    return IUri_Release(core::ptr::addr_of_mut!((*This).IUri_iface));
}
unsafe extern "system" fn UriBuilderFactory_CreateIUriBuilder(
    iface: *mut IUriBuilderFactory,
    dwFlags: DWORD,
    dwReserved: DWORD_PTR,
    ppIUriBuilder: *mut *mut IUriBuilder,
) -> HRESULT {
    let This: *mut Uri = impl_from_IUriBuilderFactory(iface);

    if ppIUriBuilder.is_null() {
        return E_POINTER;
    }

    if dwFlags != 0 || dwReserved != 0 {
        *ppIUriBuilder = core::ptr::null_mut();
        return E_INVALIDARG;
    }

    return CreateIUriBuilder(
        core::ptr::null_mut(),
        0,
        0,
        ppIUriBuilder,
    );
}

unsafe extern "system" fn UriBuilderFactory_CreateInitializedIUriBuilder(
    iface: *mut IUriBuilderFactory,
    dwFlags: DWORD,
    dwReserved: DWORD_PTR,
    ppIUriBuilder: *mut *mut IUriBuilder,
) -> HRESULT {
    let This: *mut Uri = impl_from_IUriBuilderFactory(iface);

    if ppIUriBuilder.is_null() {
        return E_POINTER;
    }

    if dwFlags != 0 || dwReserved != 0 {
        *ppIUriBuilder = core::ptr::null_mut::<IUriBuilder>();
        return E_INVALIDARG;
    }

    return CreateIUriBuilder(
        core::ptr::addr_of_mut!((*This).IUri_iface),
        0,
        0,
        ppIUriBuilder,
    );
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut Uri {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(Uri, IPersistStream_iface)) as *mut Uri;
}

unsafe extern "system" fn PersistStream_QueryInterface(iface: *mut IPersistStream, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut Uri = impl_from_IPersistStream(iface);
    return IUri_QueryInterface(core::ptr::addr_of_mut!((*This).IUri_iface), riid, ppvObject);
}

unsafe extern "system" fn PersistStream_AddRef(iface: *mut IPersistStream) -> ULONG {
    let mut This: *mut Uri = impl_from_IPersistStream(iface);
    return IUri_AddRef(core::ptr::addr_of_mut!((*This).IUri_iface));
}

unsafe extern "system" fn PersistStream_Release(iface: *mut IPersistStream) -> ULONG {
    let This: *mut Uri = impl_from_IPersistStream(iface);
    return IUri_Release(core::ptr::addr_of_mut!((*This).IUri_iface));
}

unsafe extern "system" fn PersistStream_GetClassID(iface: *mut IPersistStream, pClassID: *mut CLSID) -> HRESULT {
    let This: *mut Uri = impl_from_IPersistStream(iface);

    if pClassID.is_null() {
        return E_INVALIDARG;
    }

    *pClassID = CLSID_CUri;
    return S_OK;
}

unsafe extern "system" fn PersistStream_IsDirty(iface: *mut IPersistStream) -> HRESULT {
    let This: *mut Uri = impl_from_IPersistStream(iface);
    let _ = This;
    return S_FALSE;
}
unsafe extern "system" fn PersistStream_Load(iface: *mut IPersistStream, pStm: *mut IStream) -> HRESULT {
    let This: *mut Uri = impl_from_IPersistStream(iface);
    let mut data: *mut persist_uri;
    let mut parse: parse_data = core::mem::zeroed();
    let mut size: DWORD;
    let mut hr: HRESULT;

    if (*This).create_flags != 0 {
        return E_UNEXPECTED;
    }
    if pStm.is_null() {
        return E_INVALIDARG;
    }

    size = 0;
    hr = IStream_Read(
        pStm,
        core::ptr::addr_of_mut!(size) as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD>() as ULONG,
        core::ptr::null_mut::<ULONG>(),
    );
    if hr < 0 {
        return hr;
    }
    data = malloc(size as usize) as *mut persist_uri;
    if data.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = IStream_Read(
        pStm,
        core::ptr::addr_of_mut!((*data).unk1) as *mut DWORD as *mut core::ffi::c_void,
        (size as usize)
            .wrapping_sub(core::mem::size_of::<DWORD>() as usize)
            .wrapping_sub(2 as usize) as ULONG,
        core::ptr::null_mut::<ULONG>(),
    );
    if hr < 0 {
        free(data as *mut core::ffi::c_void);
        return hr;
    }

    if (size as usize) < core::mem::size_of::<persist_uri>() {
        free(data as *mut core::ffi::c_void);
        return S_OK;
    }

    if *(core::ptr::addr_of_mut!((*data).data) as *mut BYTE as *mut DWORD) != Uri_PROPERTY_RAW_URI as DWORD {
        free(data as *mut core::ffi::c_void);
        ERR!("Can't find raw_uri\n");
        return E_UNEXPECTED;
    }

    (*This).raw_uri = SysAllocString(
        (core::ptr::addr_of_mut!((*data).data) as *mut BYTE)
            .offset((core::mem::size_of::<DWORD>() as usize).wrapping_mul(2 as usize) as isize)
            as *mut WCHAR,
    );
    if (*This).raw_uri.is_null() {
        free(data as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    (*This).create_flags = (*data).create_flags;
    free(data as *mut core::ffi::c_void);

    TRACE!("(%p)->(%p)\n", This, pStm);

    memset(
        core::ptr::addr_of_mut!(parse) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<parse_data>() as size_t,
    );
    parse.uri = (*This).raw_uri;
    if parse_uri(core::ptr::addr_of_mut!(parse), (*This).create_flags) == 0 {
        SysFreeString((*This).raw_uri);
        (*This).create_flags = 0;
        return E_UNEXPECTED;
    }

    hr = canonicalize_uri(core::ptr::addr_of_mut!(parse), This, (*This).create_flags);
    if hr < 0 {
        SysFreeString((*This).raw_uri);
        (*This).create_flags = 0;
        return hr;
    }

    return S_OK;
}

unsafe extern "C" fn persist_stream_add_strprop(This: *mut Uri, mut p: *mut BYTE, type_: DWORD, mut len: DWORD, data: *mut WCHAR) -> *mut BYTE {
    len *= core::mem::size_of::<WCHAR>() as DWORD;
    *(p as *mut DWORD) = type_;
    p = p.add(core::mem::size_of::<DWORD>());
    *(p as *mut DWORD) = len + core::mem::size_of::<WCHAR>() as DWORD;
    p = p.add(core::mem::size_of::<DWORD>());
    memcpy(p as *mut core::ffi::c_void, data as *const core::ffi::c_void, len as usize);
    p = p.add(len as usize);
    *(p as *mut WCHAR) = 0 as WCHAR;
    return p.add(core::mem::size_of::<WCHAR>());
}

unsafe extern "C" fn persist_stream_save(
    This: *mut Uri,
    pStm: *mut IStream,
    marshal: BOOL,
    data: *mut persist_uri,
) {
    let mut p: *mut BYTE = core::ptr::null_mut();

    (*data).create_flags = (*This).create_flags;

    if (*This).create_flags != 0 {
        (*data).fields_no = 1 as DWORD;
        p = persist_stream_add_strprop(
            This,
            core::ptr::addr_of_mut!((*data).data) as *mut BYTE,
            Uri_PROPERTY_RAW_URI as DWORD,
            SysStringLen((*This).raw_uri) as DWORD,
            (*This).raw_uri as *mut WCHAR,
        );
    }
    if (*This).scheme_type as i32 != URL_SCHEME_HTTP
        && (*This).scheme_type as i32 != URL_SCHEME_HTTPS
        && (*This).scheme_type as i32 != URL_SCHEME_FTP
    {
        return;
    }

    if (*This).fragment_len != 0 {
        (*data).fields_no = (*data).fields_no.wrapping_add(1);
        p = persist_stream_add_strprop(
            This,
            p,
            Uri_PROPERTY_FRAGMENT as DWORD,
            (*This).fragment_len,
            (*This).canon_uri.offset((*This).fragment_start as isize),
        );
    }

    if (*This).host_len != 0 {
        (*data).fields_no = (*data).fields_no.wrapping_add(1);
        if (*This).host_type as u32 == Uri_HOST_IPV6 as u32 {
            p = persist_stream_add_strprop(
                This,
                p,
                Uri_PROPERTY_HOST as DWORD,
                (*This).host_len.wrapping_sub(2 as DWORD),
                (*This)
                    .canon_uri
                    .offset((*This).host_start as isize)
                    .offset(1 as isize),
            );
        } else {
            p = persist_stream_add_strprop(
                This,
                p,
                Uri_PROPERTY_HOST as DWORD,
                (*This).host_len,
                (*This).canon_uri.offset((*This).host_start as isize),
            );
        }
    }

    if (*This).userinfo_split > -1 {
        (*data).fields_no = (*data).fields_no.wrapping_add(1);
        p = persist_stream_add_strprop(
            This,
            p,
            Uri_PROPERTY_PASSWORD as DWORD,
            (*This)
                .userinfo_len
                .wrapping_sub((*This).userinfo_split as DWORD)
                .wrapping_sub(1 as DWORD),
            (*This)
                .canon_uri
                .offset((*This).userinfo_start as isize)
                .offset((*This).userinfo_split as isize)
                .offset(1 as isize),
        );
    }

    if (*This).path_len != 0 {
        (*data).fields_no = (*data).fields_no.wrapping_add(1);
        p = persist_stream_add_strprop(
            This,
            p,
            Uri_PROPERTY_PATH as DWORD,
            (*This).path_len,
            (*This).canon_uri.offset((*This).path_start as isize),
        );
    } else if marshal != 0 {
        let mut no_path: WCHAR = '/' as WCHAR;
        (*data).fields_no = (*data).fields_no.wrapping_add(1);
        p = persist_stream_add_strprop(
            This,
            p,
            Uri_PROPERTY_PATH as DWORD,
            1 as DWORD,
            core::ptr::addr_of_mut!(no_path),
        );
    }

    if (*This).has_port != 0 {
        (*data).fields_no = (*data).fields_no.wrapping_add(1);
        *(p as *mut DWORD) = Uri_PROPERTY_PORT as DWORD;
        p = p.offset(core::mem::size_of::<DWORD>() as isize);
        *(p as *mut DWORD) = core::mem::size_of::<DWORD>() as DWORD;
        p = p.offset(core::mem::size_of::<DWORD>() as isize);
        *(p as *mut DWORD) = (*This).port;
        p = p.offset(core::mem::size_of::<DWORD>() as isize);
    }

    if (*This).query_len != 0 {
        (*data).fields_no = (*data).fields_no.wrapping_add(1);
        p = persist_stream_add_strprop(
            This,
            p,
            Uri_PROPERTY_QUERY as DWORD,
            (*This).query_len,
            (*This).canon_uri.offset((*This).query_start as isize),
        );
    }

    if (*This).scheme_len != 0 {
        (*data).fields_no = (*data).fields_no.wrapping_add(1);
        p = persist_stream_add_strprop(
            This,
            p,
            Uri_PROPERTY_SCHEME_NAME as DWORD,
            (*This).scheme_len,
            (*This).canon_uri.offset((*This).scheme_start as isize),
        );
    }

    if (*This).userinfo_start > -1
        && (*This).userinfo_split != 0
    {
        (*data).fields_no = (*data).fields_no.wrapping_add(1);
        if (*This).userinfo_split > -1 {
            p = persist_stream_add_strprop(
                This,
                p,
                Uri_PROPERTY_USER_NAME as DWORD,
                (*This).userinfo_split as DWORD,
                (*This).canon_uri.offset((*This).userinfo_start as isize),
            );
        } else {
            p = persist_stream_add_strprop(
                This,
                p,
                Uri_PROPERTY_USER_NAME as DWORD,
                (*This).userinfo_len,
                (*This).canon_uri.offset((*This).userinfo_start as isize),
            );
        }
    }
}

unsafe extern "system" fn PersistStream_Save(
    mut iface: *mut IPersistStream,
    mut pStm: *mut IStream,
    mut fClearDirty: BOOL,
) -> HRESULT {
    let mut This: *mut Uri = impl_from_IPersistStream(iface);
    let mut data: *mut persist_uri = core::ptr::null_mut::<persist_uri>();
    let mut size: ULARGE_INTEGER = core::mem::zeroed();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p %x)\n", This, pStm, fClearDirty);
    if pStm.is_null() {
        return E_INVALIDARG;
    }
    hres = IPersistStream_GetSizeMax(&raw mut (*This).IPersistStream_iface, &raw mut size);
    if hres < 0 {
        return hres;
    }
    data = calloc(
        (1 as size_t) as _,
        (size.u.LowPart as size_t) as _,
    ) as *mut persist_uri;
    if data.is_null() {
        return E_OUTOFMEMORY;
    }
    (*data).size = size.u.LowPart;
    persist_stream_save(This, pStm, (FALSE) as BOOL, data);
    hres = IStream_Write(
        pStm,
        data as *const ::core::ffi::c_void,
        (*data).size.wrapping_sub(2),
        core::ptr::null_mut::<ULONG>(),
    );
    free(data as *mut ::core::ffi::c_void);
    return hres;
}
unsafe extern "system" fn PersistStream_GetSizeMax(iface: *mut IPersistStream, pcbSize: *mut ULARGE_INTEGER) -> HRESULT {
    let mut This: *mut Uri = impl_from_IPersistStream(iface);

    if pcbSize.is_null() {
        return E_INVALIDARG;
    }

    (*pcbSize).u.LowPart = (2 as usize).wrapping_add(::core::mem::size_of::<persist_uri>()) as DWORD;
    (*pcbSize).u.HighPart = 0 as DWORD;
    if (*This).create_flags != 0 {
        (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
            ((SysStringLen((*This).raw_uri).wrapping_add(1 as UINT)) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>())
                .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                as u64,
        ) as DWORD;
    } else {
        (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64)
            .wrapping_sub(::core::mem::size_of::<DWORD>() as u64) as DWORD;
    }
    if (*This).scheme_type as i32 != URL_SCHEME_HTTP as i32
        && (*This).scheme_type as i32 != URL_SCHEME_HTTPS as i32
        && (*This).scheme_type as i32 != URL_SCHEME_FTP as i32
    {
        return S_OK;
    }

    if (*This).fragment_len != 0 {
        (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
            (((*This).fragment_len.wrapping_add(1 as DWORD)) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>())
                .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                as u64,
        ) as DWORD;
    }
    if (*This).host_len != 0 {
        if (*This).host_type as u32 == Uri_HOST_IPV6 as u32 {
            (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
                (((*This).host_len.wrapping_sub(1 as DWORD)) as usize)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>())
                    .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                    as u64,
            ) as DWORD;
        } else {
            (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
                (((*This).host_len.wrapping_add(1 as DWORD)) as usize)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>())
                    .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                    as u64,
            ) as DWORD;
        }
    }
    if (*This).userinfo_split > -(1 as i32) {
        (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
            (((*This).userinfo_len.wrapping_sub((*This).userinfo_split as DWORD)) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>())
                .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                as u64,
        ) as DWORD;
    }
    if (*This).path_len != 0 {
        (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
            (((*This).path_len.wrapping_add(1 as DWORD)) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>())
                .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                as u64,
        ) as DWORD;
    }
    if (*This).has_port != 0 {
        (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
            (3 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()) as u64,
        ) as DWORD;
    }
    if (*This).query_len != 0 {
        (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
            (((*This).query_len.wrapping_add(1 as DWORD)) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>())
                .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                as u64,
        ) as DWORD;
    }
    if (*This).scheme_len != 0 {
        (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
            (((*This).scheme_len.wrapping_add(1 as DWORD)) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>())
                .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                as u64,
        ) as DWORD;
    }
    if (*This).userinfo_start > -(1 as i32)
        && (*This).userinfo_split != 0 as i32
    {
        if (*This).userinfo_split > -(1 as i32) {
            (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
                ((((*This).userinfo_split + 1 as i32) as usize))
                    .wrapping_mul(::core::mem::size_of::<WCHAR>())
                    .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                    as u64,
            ) as DWORD;
        } else {
            (*pcbSize).u.LowPart = ((*pcbSize).u.LowPart as u64).wrapping_add(
                (((*This).userinfo_len.wrapping_add(1 as DWORD)) as usize)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>())
                    .wrapping_add((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>()))
                    as u64,
            ) as DWORD;
        }
    }
    return S_OK;
}

unsafe extern "C" fn impl_from_IMarshal(iface: *mut IMarshal) -> *mut Uri {
    return (iface as *mut u8).sub(core::mem::offset_of!(Uri, IMarshal_iface)) as *mut Uri;
}

unsafe extern "system" fn Marshal_QueryInterface(iface: *mut IMarshal, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut Uri = impl_from_IMarshal(iface);
    return IUri_QueryInterface(core::ptr::addr_of_mut!((*This).IUri_iface), riid, ppvObject);
}

unsafe extern "system" fn Marshal_AddRef(iface: *mut IMarshal) -> ULONG {
    let This: *mut Uri = impl_from_IMarshal(iface);
    return IUri_AddRef(core::ptr::addr_of_mut!((*This).IUri_iface));
}

unsafe extern "system" fn Marshal_Release(iface: *mut IMarshal) -> ULONG {
    let This: *mut Uri = impl_from_IMarshal(iface);
    return IUri_Release(core::ptr::addr_of_mut!((*This).IUri_iface));
}
unsafe extern "system" fn Marshal_GetUnmarshalClass(iface: *mut IMarshal, riid: *const IID, pv: *mut ::core::ffi::c_void, dwDestContext: DWORD, pvDestContext: *mut ::core::ffi::c_void, mshlflags: DWORD, pCid: *mut CLSID) -> HRESULT {
    let This: *mut Uri = impl_from_IMarshal(iface);
    WINE_TRACE!("(%p)->(%s %p %lx %p %lx %p)\n", This, debugstr_guid(riid as *const _GUID), pv, dwDestContext, pvDestContext, mshlflags, pCid);
    if pCid.is_null()
        || dwDestContext != MSHCTX_LOCAL && dwDestContext != MSHCTX_NOSHAREDMEM
            && dwDestContext != MSHCTX_INPROC
    {
        return E_INVALIDARG;
    }
    *pCid = CLSID_CUri as CLSID;
    return S_OK;
}

unsafe extern "system" fn Marshal_GetMarshalSizeMax(iface: *mut IMarshal, riid: *const IID, pv: LPVOID, dwDestContext: DWORD, pvDestContext: LPVOID, mshlflags: DWORD, pSize: *mut DWORD) -> HRESULT {
    let This: *mut Uri = impl_from_IMarshal(iface);
    let mut size: ULARGE_INTEGER = core::mem::zeroed();
    let mut hres: HRESULT;

    if pSize.is_null() || (dwDestContext != MSHCTX_LOCAL && dwDestContext != MSHCTX_NOSHAREDMEM
                && dwDestContext != MSHCTX_INPROC) {
        return E_INVALIDARG;
    }

    if dwDestContext == MSHCTX_INPROC {
        *pSize = core::mem::size_of::<inproc_marshal_uri>() as DWORD;
        return S_OK;
    }

    hres = IPersistStream_GetSizeMax(core::ptr::addr_of_mut!((*This).IPersistStream_iface), core::ptr::addr_of_mut!(size));
    if hres < 0 {
        return hres;
    }
    if (*This).path_len == 0 && ((*This).scheme_type as i32 == URL_SCHEME_HTTP
                || (*This).scheme_type as i32 == URL_SCHEME_HTTPS
                || (*This).scheme_type as i32 == URL_SCHEME_FTP) {
        size.u.LowPart = size.u.LowPart.wrapping_add(
            (3 as usize).wrapping_mul(core::mem::size_of::<DWORD>()) as DWORD,
        );
    }
    *pSize = size.u.LowPart.wrapping_add(
        (2 as usize).wrapping_mul(core::mem::size_of::<DWORD>()) as DWORD,
    );
    return S_OK;
}

unsafe extern "system" fn Marshal_MarshalInterface(
    mut iface: *mut IMarshal,
    mut pStm: *mut IStream,
    riid: *const IID,
    mut pv: *mut ::core::ffi::c_void,
    mut dwDestContext: DWORD,
    mut pvDestContext: *mut ::core::ffi::c_void,
    mut mshlflags: DWORD,
) -> HRESULT {
    let mut This: *mut Uri = impl_from_IMarshal(iface);
    let mut data: *mut DWORD = core::ptr::null_mut::<DWORD>();
    let mut size: DWORD = 0;
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p %s %p %lx %p %lx)\n", This, pStm, debugstr_guid(riid as *const _GUID), pv, dwDestContext, pvDestContext, mshlflags);

    if pStm.is_null()
        || mshlflags != (MSHLFLAGS_NORMAL as DWORD)
        || (dwDestContext != (MSHCTX_LOCAL as DWORD)
            && dwDestContext != (MSHCTX_NOSHAREDMEM as DWORD)
            && dwDestContext != (MSHCTX_INPROC as DWORD))
    {
        return E_INVALIDARG as HRESULT;
    }

    if dwDestContext == (MSHCTX_INPROC as DWORD) {
        let mut data_0: inproc_marshal_uri = inproc_marshal_uri {
            size: 0,
            mshlflags: 0,
            unk: [0; 4],
            uri: core::ptr::null_mut::<Uri>(),
        };

        data_0.size = core::mem::size_of::<inproc_marshal_uri>() as DWORD;
        data_0.mshlflags = MSHCTX_INPROC as DWORD;
        data_0.unk[0 as usize] = 0 as DWORD;
        data_0.unk[1 as usize] = 0 as DWORD;
        data_0.unk[2 as usize] = 0 as DWORD;
        data_0.unk[3 as usize] = 0 as DWORD;
        data_0.uri = This;

        hres = IStream_Write(
            pStm,
            core::ptr::addr_of_mut!(data_0) as *const ::core::ffi::c_void,
            data_0.size as ULONG,
            core::ptr::null_mut::<ULONG>(),
        );
        if hres < (0 as HRESULT) {
            return hres;
        }

        IUri_AddRef(core::ptr::addr_of_mut!((*This).IUri_iface));
        return S_OK as HRESULT;
    }

    hres = IMarshal_GetMarshalSizeMax(
        iface,
        riid,
        pv,
        dwDestContext,
        pvDestContext,
        mshlflags,
        core::ptr::addr_of_mut!(size),
    );
    if hres < (0 as HRESULT) {
        return hres;
    }

    data = calloc((1 as size_t) as _, (size as size_t) as _) as *mut DWORD;
    if data.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    *data.offset(0 as isize) = size;
    *data.offset(1 as isize) = dwDestContext;
    *data.offset(2 as isize) = (size as usize)
        .wrapping_sub((2 as usize).wrapping_mul(core::mem::size_of::<DWORD>()))
        as DWORD;
    persist_stream_save(
        This,
        pStm,
        TRUE as BOOL,
        data.offset(2 as isize) as *mut persist_uri,
    );

    hres = IStream_Write(
        pStm,
        data as *const ::core::ffi::c_void,
        (*data.offset(0 as isize)).wrapping_sub(2 as DWORD)
            as ULONG,
        core::ptr::null_mut::<ULONG>(),
    );
    free(data as *mut ::core::ffi::c_void);
    return hres;
}

unsafe extern "system" fn Marshal_UnmarshalInterface(iface: *mut IMarshal, pStm: *mut IStream, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let This: *mut Uri = impl_from_IMarshal(iface);
    let mut header: [DWORD; 2] = [0; 2];
    let mut hres: HRESULT = 0;

    WINE_TRACE!("(%p)->(%p %s %p)\n", This, pStm, debugstr_guid(riid as *const _GUID), ppv);

    if (*This).create_flags != 0 {
        return E_UNEXPECTED;
    }
    if pStm.is_null() || riid.is_null() || ppv.is_null() {
        return E_INVALIDARG;
    }

    hres = IStream_Read(
        pStm,
        core::ptr::addr_of_mut!(header) as *mut DWORD as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[DWORD; 2]>() as ULONG,
        ::core::ptr::null_mut::<ULONG>(),
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    if header[1 as usize] != MSHCTX_LOCAL as DWORD
        && header[1 as usize] != MSHCTX_NOSHAREDMEM as DWORD
        && header[1 as usize] != MSHCTX_INPROC as DWORD
    {
        return E_UNEXPECTED;
    }

    if header[1 as usize] == MSHCTX_INPROC as DWORD {
        let mut data: inproc_marshal_uri = ::core::mem::zeroed();
        let mut parse: parse_data = ::core::mem::zeroed();

        hres = IStream_Read(
            pStm,
            core::ptr::addr_of_mut!(data.unk) as *mut DWORD as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<inproc_marshal_uri>() as usize)
                .wrapping_sub((2 as usize).wrapping_mul(::core::mem::size_of::<DWORD>() as usize))
                as ULONG,
            ::core::ptr::null_mut::<ULONG>(),
        );
        if hres < 0 as HRESULT {
            return hres;
        }

        (*This).raw_uri = SysAllocString((*data.uri).raw_uri as *const OLECHAR);
        if (*This).raw_uri.is_null() {
            return E_OUTOFMEMORY;
        }

        memset(
            core::ptr::addr_of_mut!(parse) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<parse_data>() as size_t,
        );
        parse.uri = (*This).raw_uri;

        if parse_uri(core::ptr::addr_of_mut!(parse), (*data.uri).create_flags) == 0 {
            return E_INVALIDARG;
        }

        hres = canonicalize_uri(core::ptr::addr_of_mut!(parse), This, (*data.uri).create_flags);
        if hres < 0 as HRESULT {
            return hres;
        }

        (*This).create_flags = (*data.uri).create_flags;
        IUri_Release(core::ptr::addr_of_mut!((*data.uri).IUri_iface));

        return IUri_QueryInterface(core::ptr::addr_of_mut!((*This).IUri_iface), riid, ppv);
    }

    hres = IPersistStream_Load(core::ptr::addr_of_mut!((*This).IPersistStream_iface), pStm);
    if hres < 0 as HRESULT {
        return hres;
    }

    return IUri_QueryInterface(core::ptr::addr_of_mut!((*This).IUri_iface), riid, ppv);
}

unsafe extern "system" fn Marshal_ReleaseMarshalData(iface: *mut IMarshal, pStm: *mut IStream) -> HRESULT {
    let mut This: *mut Uri = impl_from_IMarshal(iface);
    let mut off: LARGE_INTEGER = core::mem::zeroed();
    let mut header: [DWORD; 2] = [0; 2];
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", This, pStm);

    if pStm.is_null() {
        return E_INVALIDARG;
    }

    hres = IStream_Read(
        pStm,
        header.as_mut_ptr() as LPVOID,
        (2 * core::mem::size_of::<DWORD>()) as ULONG,
        core::ptr::null_mut(),
    );
    if hres < 0 {
        return hres;
    }

    if header[1] == MSHCTX_INPROC as DWORD {
        let mut data: inproc_marshal_uri = core::mem::zeroed();

        hres = IStream_Read(
            pStm,
            data.unk.as_mut_ptr() as LPVOID,
            (core::mem::size_of::<inproc_marshal_uri>()
                .wrapping_sub(2 * core::mem::size_of::<DWORD>())) as ULONG,
            core::ptr::null_mut(),
        );
        if hres < 0 {
            return hres;
        }

        IUri_Release(core::ptr::addr_of_mut!((*data.uri).IUri_iface));
        return S_OK;
    }

    off.u.LowPart = (header[0] as usize)
        .wrapping_sub(core::mem::size_of::<[DWORD; 2]>())
        .wrapping_sub(2) as DWORD;
    off.u.HighPart = 0 as LONG;
    return IStream_Seek(
        pStm,
        off,
        STREAM_SEEK_CUR as DWORD,
        core::ptr::null_mut(),
    );
}

unsafe extern "system" fn Marshal_DisconnectObject(iface: *mut IMarshal, dwReserved: DWORD) -> HRESULT {
    let This: *mut Uri = impl_from_IMarshal(iface);
    TRACE!("(%p)->(%lx)\n", This, dwReserved);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn Uri_Construct(pUnkOuter: *mut IUnknown, ppobj: *mut LPVOID) -> HRESULT {
    let mut ret: *mut Uri = calloc((1 as usize) as _, (core::mem::size_of::<Uri>() as usize) as _) as *mut Uri;

    *ppobj = ret as LPVOID;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IUri_iface.lpVtbl = &raw const UriVtbl;
    (*ret).IUriBuilderFactory_iface.lpVtbl = &raw const UriBuilderFactoryVtbl;
    (*ret).IPersistStream_iface.lpVtbl = &raw const PersistStreamVtbl;
    (*ret).IMarshal_iface.lpVtbl = &raw const MarshalVtbl;
    (*ret).ref_ = 1 as LONG;

    *ppobj = &raw mut (*ret).IUri_iface as LPVOID;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateUri(
    mut pwzURI: LPCWSTR,
    mut dwFlags: DWORD,
    mut dwReserved: DWORD_PTR,
    mut ppURI: *mut *mut IUri,
) -> HRESULT {
    let supported_flags: DWORD = (Uri_CREATE_ALLOW_RELATIVE
        | Uri_CREATE_ALLOW_IMPLICIT_WILDCARD_SCHEME
        | Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME
        | Uri_CREATE_NO_CANONICALIZE
        | Uri_CREATE_CANONICALIZE
        | Uri_CREATE_DECODE_EXTRA_INFO
        | Uri_CREATE_NO_DECODE_EXTRA_INFO
        | Uri_CREATE_CRACK_UNKNOWN_SCHEMES
        | Uri_CREATE_NO_CRACK_UNKNOWN_SCHEMES
        | Uri_CREATE_PRE_PROCESS_HTML_URI
        | Uri_CREATE_NO_PRE_PROCESS_HTML_URI
        | Uri_CREATE_NO_IE_SETTINGS
        | Uri_CREATE_NO_ENCODE_FORBIDDEN_CHARACTERS
        | Uri_CREATE_FILE_USE_DOS_PATH) as DWORD;
    let mut ret: *mut Uri = ::core::ptr::null_mut::<Uri>();
    let mut hr: HRESULT = 0;
    let mut data: parse_data = parse_data {
        uri: ::core::ptr::null_mut::<OLECHAR>(),
        is_relative: 0,
        is_opaque: 0,
        has_implicit_scheme: 0,
        has_implicit_ip: 0,
        implicit_ipv4: 0,
        must_have_path: 0,
        scheme: ::core::ptr::null::<WCHAR>(),
        scheme_len: 0,
        scheme_type: URL_SCHEME_UNKNOWN,
        username: ::core::ptr::null::<WCHAR>(),
        username_len: 0,
        password: ::core::ptr::null::<WCHAR>(),
        password_len: 0,
        host: ::core::ptr::null::<WCHAR>(),
        host_len: 0,
        host_type: Uri_HOST_UNKNOWN,
        ipv6_address: in6_addr {
            u: in6_addr__bindgen_ty_1 { Byte: [0; 16] },
        },
        has_port: 0,
        port: ::core::ptr::null::<WCHAR>(),
        port_len: 0,
        port_value: 0,
        path: ::core::ptr::null::<WCHAR>(),
        path_len: 0,
        query: ::core::ptr::null::<WCHAR>(),
        query_len: 0,
        fragment: ::core::ptr::null::<WCHAR>(),
        fragment_len: 0,
    };
    WINE_TRACE!("(%s %lx %Ix %p)\n", debugstr_w(pwzURI as *const WCHAR), dwFlags, dwReserved, ppURI);
    if ppURI.is_null() {
        return E_INVALIDARG;
    }
    if pwzURI.is_null() {
        *ppURI = ::core::ptr::null_mut::<IUri>();
        return E_INVALIDARG;
    }
    if has_invalid_flag_combination(dwFlags) != 0 {
        *ppURI = ::core::ptr::null_mut::<IUri>();
        return E_INVALIDARG;
    }
    if dwFlags & !supported_flags != 0 {
        WINE_FIXME!("Ignoring unsupported flag(s) %lx\n", dwFlags & !supported_flags);
    }
    hr = Uri_Construct(
        ::core::ptr::null_mut::<IUnknown>(),
        &raw mut ret as *mut LPVOID,
    );
    if hr < 0 {
        *ppURI = ::core::ptr::null_mut::<IUri>();
        return hr;
    }
    apply_default_flags(&raw mut dwFlags);
    if dwFlags & Uri_CREATE_NO_PRE_PROCESS_HTML_URI as DWORD == 0 {
        (*ret).raw_uri = pre_process_uri(pwzURI);
    } else {
        (*ret).raw_uri = SysAllocString(pwzURI as *const OLECHAR);
    }
    if (*ret).raw_uri.is_null() {
        free(ret as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    memset(
        &raw mut data as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<parse_data>() as size_t,
    );
    data.uri = (*ret).raw_uri;
    if parse_uri(&raw mut data, dwFlags) == 0 {
        IUri_Release(&raw mut (*ret).IUri_iface);
        *ppURI = ::core::ptr::null_mut::<IUri>();
        return E_INVALIDARG;
    }
    hr = canonicalize_uri(&raw mut data, ret, dwFlags);
    if hr < 0 {
        IUri_Release(&raw mut (*ret).IUri_iface);
        *ppURI = ::core::ptr::null_mut::<IUri>();
        return hr;
    }
    (*ret).create_flags = dwFlags;
    *ppURI = &raw mut (*ret).IUri_iface;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateUriWithFragment(
    pwzURI: LPCWSTR,
    pwzFragment: LPCWSTR,
    dwFlags: DWORD,
    dwReserved: DWORD_PTR,
    ppURI: *mut *mut IUri,
) -> HRESULT {
    let mut hres: HRESULT;

    if ppURI.is_null() {
        return E_INVALIDARG;
    }

    if pwzURI.is_null() {
        *ppURI = core::ptr::null_mut();
        return E_INVALIDARG;
    }

    /* Check if a fragment should be appended to the URI string. */
    if !pwzFragment.is_null() {
        let mut uriW: *mut WCHAR = core::ptr::null_mut();
        let mut uri_len: DWORD = 0;
        let mut frag_len: DWORD = 0;
        let mut add_pound: BOOL;

        /* Check if the original URI already has a fragment component. */
        if !StrChrW(pwzURI, '#' as WCHAR).is_null() {
            *ppURI = core::ptr::null_mut();
            return E_INVALIDARG;
        }

        uri_len = lstrlenW(pwzURI) as DWORD;
        frag_len = lstrlenW(pwzFragment) as DWORD;

        /* If the fragment doesn't start with a '#', one will be added. */
        add_pound = (*pwzFragment as i32 != '#' as i32) as i32 as BOOL;

        if add_pound != 0 {
            uriW = malloc(
                (uri_len.wrapping_add(frag_len).wrapping_add(2) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as *mut WCHAR;
        } else {
            uriW = malloc(
                (uri_len.wrapping_add(frag_len).wrapping_add(1) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as *mut WCHAR;
        }

        if uriW.is_null() {
            return E_OUTOFMEMORY;
        }

        memcpy(
            uriW as *mut core::ffi::c_void,
            pwzURI as *const core::ffi::c_void,
            (uri_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        if add_pound != 0 {
            let fresh26 = uri_len;
            uri_len = uri_len.wrapping_add(1);
            *uriW.offset(fresh26 as isize) = '#' as WCHAR;
        }
        memcpy(
            uriW.offset(uri_len as isize) as *mut core::ffi::c_void,
            pwzFragment as *const core::ffi::c_void,
            (frag_len.wrapping_add(1) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()),
        );

        hres = CreateUri(
            uriW as LPCWSTR,
            dwFlags,
            0 as DWORD_PTR,
            ppURI,
        );

        free(uriW as *mut core::ffi::c_void);
    } else {
        /* A fragment string wasn't specified, so just forward the call. */
        hres = CreateUri(
            pwzURI,
            dwFlags,
            0 as DWORD_PTR,
            ppURI,
        );
    }

    return hres;
}

unsafe extern "C" fn build_uri(builder: *const UriBuilder, uri: *mut *mut IUri, mut create_flags: DWORD, use_orig_flags: DWORD, encoding_mask: DWORD) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut data: parse_data = core::mem::zeroed();
    let mut ret: *mut Uri = core::ptr::null_mut();

    if uri.is_null() {
        return E_POINTER;
    }

    if encoding_mask != 0 && ((*builder).uri.is_null() || (*builder).modified_props != 0) {
        *uri = core::ptr::null_mut();
        return E_NOTIMPL;
    }

    /* Decide what flags should be used when creating the Uri. */
    if ((use_orig_flags & UriBuilder_USE_ORIGINAL_FLAGS as DWORD) != 0) && !(*builder).uri.is_null() {
        create_flags = (*(*builder).uri).create_flags;
    } else {
        if has_invalid_flag_combination(create_flags) != 0 {
            *uri = core::ptr::null_mut();
            return E_INVALIDARG;
        }

        /* Set the default flags if they don't cause a conflict. */
        apply_default_flags(core::ptr::addr_of_mut!(create_flags));
    }

    /* Return the base IUri if no changes have been made and the create_flags match. */
    if !(*builder).uri.is_null() && (*builder).modified_props == 0 && (*(*builder).uri).create_flags == create_flags {
        *uri = core::ptr::addr_of_mut!((*(*builder).uri).IUri_iface) as *mut IUri;
        IUri_AddRef(*uri);
        return S_OK;
    }

    hr = validate_components(builder, core::ptr::addr_of_mut!(data), create_flags);
    if hr < 0 {
        *uri = core::ptr::null_mut();
        return hr;
    }

    hr = Uri_Construct(core::ptr::null_mut(), core::ptr::addr_of_mut!(ret) as *mut LPVOID);
    if hr < 0 {
        *uri = core::ptr::null_mut();
        return hr;
    }

    hr = generate_uri(builder, core::ptr::addr_of_mut!(data), ret, create_flags);
    if hr < 0 {
        IUri_Release(core::ptr::addr_of_mut!((*ret).IUri_iface));
        *uri = core::ptr::null_mut();
        return hr;
    }

    *uri = core::ptr::addr_of_mut!((*ret).IUri_iface) as *mut IUri;
    return S_OK;
}

unsafe extern "C" fn impl_from_IUriBuilder(iface: *mut IUriBuilder) -> *mut UriBuilder {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(UriBuilder, IUriBuilder_iface)) as *mut UriBuilder;
}

unsafe extern "system" fn UriBuilder_QueryInterface(iface: *mut IUriBuilder, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IUriBuilder_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IUriBuilder), riid) != false {
        WINE_TRACE!("(%p)->(IID_IUriBuilder %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IUriBuilder_iface) as *mut core::ffi::c_void;
    } else {
        WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn UriBuilder_AddRef(iface: *mut IUriBuilder) -> ULONG {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}
unsafe extern "system" fn UriBuilder_Release(iface: *mut IUriBuilder) -> ULONG {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    // TRACE("(%p) ref=%ld\n", This, ref);

    if ref_0 == 0 {
        if !(*This).uri.is_null() {
            IUri_Release(core::ptr::addr_of_mut!((*(*This).uri).IUri_iface));
        }
        free((*This).fragment as *mut core::ffi::c_void);
        free((*This).host as *mut core::ffi::c_void);
        free((*This).password as *mut core::ffi::c_void);
        free((*This).path as *mut core::ffi::c_void);
        free((*This).query as *mut core::ffi::c_void);
        free((*This).scheme as *mut core::ffi::c_void);
        free((*This).username as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn UriBuilder_CreateUriSimple(iface: *mut IUriBuilder, dwAllowEncodingPropertyMask: DWORD, dwReserved: DWORD_PTR, ppIUri: *mut *mut IUri) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    let mut hr: HRESULT;

    hr = build_uri(This, ppIUri, 0, UriBuilder_USE_ORIGINAL_FLAGS, dwAllowEncodingPropertyMask);
    if hr == E_NOTIMPL {
        FIXME!("(%p)->(%ld %Id %p)\n", This, dwAllowEncodingPropertyMask, dwReserved, ppIUri);
    }
    return hr;
}

unsafe extern "system" fn UriBuilder_CreateUri(
    iface: *mut IUriBuilder,
    dwCreateFlags: DWORD,
    dwAllowEncodingPropertyMask: DWORD,
    dwReserved: DWORD_PTR,
    ppIUri: *mut *mut IUri,
) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    let mut hr: HRESULT = 0;

    if dwCreateFlags == (-(1 as i32)) as DWORD {
        hr = build_uri(
            This,
            ppIUri,
            0 as DWORD,
            UriBuilder_USE_ORIGINAL_FLAGS as DWORD,
            dwAllowEncodingPropertyMask,
        );
    } else {
        hr = build_uri(
            This,
            ppIUri,
            dwCreateFlags,
            0 as DWORD,
            dwAllowEncodingPropertyMask,
        );
    }

    if hr == E_NOTIMPL {
        FIXME!(
            "(%p)->(0x%08lx %ld %Id %p)\n",
            This,
            dwCreateFlags,
            dwAllowEncodingPropertyMask,
            dwReserved,
            ppIUri
        );
    }
    return hr;
}

unsafe extern "system" fn UriBuilder_CreateUriWithFlags(
    iface: *mut IUriBuilder,
    dwCreateFlags: DWORD,
    dwUriBuilderFlags: DWORD,
    dwAllowEncodingPropertyMask: DWORD,
    dwReserved: DWORD_PTR,
    ppIUri: *mut *mut IUri,
) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    let mut hr: HRESULT;

    hr = build_uri(This, ppIUri, dwCreateFlags, dwUriBuilderFlags, dwAllowEncodingPropertyMask);
    if hr == E_NOTIMPL {
        FIXME!(
            b"(%p)->(0x%08lx 0x%08lx %ld %Id %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            dwCreateFlags,
            dwUriBuilderFlags,
            dwAllowEncodingPropertyMask,
            dwReserved,
            ppIUri
        );
    }
    return hr;
}

unsafe extern "system" fn UriBuilder_GetIUri(mut iface: *mut IUriBuilder, mut ppIUri: *mut *mut IUri) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    if ppIUri.is_null() {
        return E_POINTER;
    }
    if !(*This).uri.is_null() {
        let mut uri: *mut IUri = core::ptr::addr_of_mut!((*(*This).uri).IUri_iface);
        IUri_AddRef(uri);
        *ppIUri = uri;
    } else {
        *ppIUri = core::ptr::null_mut::<IUri>();
    }
    return S_OK;
}

unsafe extern "system" fn UriBuilder_SetIUri(iface: *mut IUriBuilder, pIUri: *mut IUri) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);

    if !pIUri.is_null() {
        let mut uri: *mut Uri = core::ptr::null_mut::<Uri>();

        uri = get_uri_obj(pIUri);
        if !uri.is_null() {
            if (*This).uri != uri {
                reset_builder(This);

                (*This).uri = uri;
                if (*uri).has_port != 0 {
                    (*This).port = (*uri).port;
                }

                IUri_AddRef(pIUri);
            }
        } else {
            return E_NOTIMPL;
        }
    } else if !(*This).uri.is_null() {
        reset_builder(This);
    }

    return S_OK;
}

unsafe extern "system" fn UriBuilder_GetFragment(iface: *mut IUriBuilder, pcchFragment: *mut DWORD, ppwzFragment: *mut LPCWSTR) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);

    if (*This).uri.is_null()
        || (*(*This).uri).fragment_start == -1
        || (*This).modified_props & ((1 as i32) << Uri_PROPERTY_FRAGMENT as i32) as DWORD != 0
    {
        return get_builder_component(
            &raw mut (*This).fragment,
            &raw mut (*This).fragment_len,
            core::ptr::null::<WCHAR>(),
            0,
            ppwzFragment,
            pcchFragment,
        );
    } else {
        return get_builder_component(
            &raw mut (*This).fragment,
            &raw mut (*This).fragment_len,
            (*(*This).uri).canon_uri.offset((*(*This).uri).fragment_start as isize) as LPCWSTR,
            (*(*This).uri).fragment_len,
            ppwzFragment,
            pcchFragment,
        );
    }
}
unsafe extern "system" fn UriBuilder_GetHost(iface: *mut IUriBuilder, pcchHost: *mut DWORD, ppwzHost: *mut LPCWSTR) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, pcchHost, ppwzHost);
    if (*This).uri.is_null()
        || (*(*This).uri).host_start == -(1 as ::core::ffi::c_int)
        || (*This).modified_props
            & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_HOST as ::core::ffi::c_int) as DWORD
            != 0
    {
        return get_builder_component(
            &raw mut (*This).host,
            &raw mut (*This).host_len,
            ::core::ptr::null::<WCHAR>(),
            0 as DWORD,
            ppwzHost,
            pcchHost,
        );
    } else if (*(*This).uri).host_type as ::core::ffi::c_uint
        == Uri_HOST_IPV6 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return get_builder_component(
            &raw mut (*This).host,
            &raw mut (*This).host_len,
            (*(*This).uri)
                .canon_uri
                .offset((*(*This).uri).host_start as isize)
                .offset(1 as isize) as LPCWSTR,
            (*(*This).uri).host_len.wrapping_sub(2 as DWORD),
            ppwzHost,
            pcchHost,
        );
    } else {
        return get_builder_component(
            &raw mut (*This).host,
            &raw mut (*This).host_len,
            (*(*This).uri)
                .canon_uri
                .offset((*(*This).uri).host_start as isize) as LPCWSTR,
            (*(*This).uri).host_len,
            ppwzHost,
            pcchHost,
        );
    };
}

unsafe extern "system" fn UriBuilder_GetPassword(iface: *mut IUriBuilder, pcchPassword: *mut DWORD, ppwzPassword: *mut LPCWSTR) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);

    if (*This).uri.is_null() || (*(*This).uri).userinfo_split == -1 || (*This).modified_props & Uri_HAS_PASSWORD != 0 {
        return get_builder_component(
            &raw mut (*This).password,
            &raw mut (*This).password_len,
            core::ptr::null::<u16>(),
            0 as DWORD,
            ppwzPassword,
            pcchPassword,
        );
    } else {
        let mut start: *const u16 = (*(*This).uri)
            .canon_uri
            .offset((*(*This).uri).userinfo_start as isize)
            .offset((*(*This).uri).userinfo_split as isize)
            .offset(1 as isize);
        let mut len: DWORD = (*(*This).uri)
            .userinfo_len
            .wrapping_sub((*(*This).uri).userinfo_split as DWORD)
            .wrapping_sub(1 as DWORD);
        return get_builder_component(
            &raw mut (*This).password,
            &raw mut (*This).password_len,
            start as LPCWSTR,
            len,
            ppwzPassword,
            pcchPassword,
        );
    }
}
unsafe extern "system" fn UriBuilder_GetPath(iface: *mut IUriBuilder, pcchPath: *mut DWORD, ppwzPath: *mut LPCWSTR) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    TRACE!("(%p)->(%p %p)\n", This, pcchPath, ppwzPath);

    if (*This).uri.is_null()
        || (*(*This).uri).path_start == -(1 as core::ffi::c_int)
        || (*This).modified_props & ((1 as core::ffi::c_int) << Uri_PROPERTY_PATH as core::ffi::c_int) as DWORD != 0
    {
        return get_builder_component(
            core::ptr::addr_of_mut!((*This).path),
            core::ptr::addr_of_mut!((*This).path_len),
            core::ptr::null::<WCHAR>(),
            0 as DWORD,
            ppwzPath,
            pcchPath,
        );
    } else {
        return get_builder_component(
            core::ptr::addr_of_mut!((*This).path),
            core::ptr::addr_of_mut!((*This).path_len),
            (*(*This).uri).canon_uri.offset((*(*This).uri).path_start as isize) as LPCWSTR,
            (*(*This).uri).path_len,
            ppwzPath,
            pcchPath,
        );
    }
}
unsafe extern "system" fn UriBuilder_GetPort(
    mut iface: *mut IUriBuilder,
    mut pfHasPort: *mut BOOL,
    mut pdwPort: *mut DWORD,
) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, pfHasPort, pdwPort);
    if pfHasPort.is_null() {
        if !pdwPort.is_null() {
            *pdwPort = 0;
        }
        return E_POINTER;
    }
    if pdwPort.is_null() {
        *pfHasPort = (FALSE as i32);
        return E_POINTER;
    }
    *pfHasPort = (*This).has_port;
    *pdwPort = (*This).port;
    return S_OK;
}

unsafe extern "system" fn UriBuilder_GetQuery(
    iface: *mut IUriBuilder,
    pcchQuery: *mut DWORD,
    ppwzQuery: *mut LPCWSTR,
) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);

    if (*This).uri.is_null()
        || (*(*This).uri).query_start == -1
        || (*This).modified_props & (((1 as i32) << Uri_PROPERTY_QUERY as i32) as DWORD) != 0
    {
        return get_builder_component(
            core::ptr::addr_of_mut!((*This).query),
            core::ptr::addr_of_mut!((*This).query_len),
            core::ptr::null::<WCHAR>(),
            0 as DWORD,
            ppwzQuery,
            pcchQuery,
        );
    } else {
        return get_builder_component(
            core::ptr::addr_of_mut!((*This).query),
            core::ptr::addr_of_mut!((*This).query_len),
            (*(*This).uri).canon_uri.offset((*(*This).uri).query_start as isize) as LPCWSTR,
            (*(*This).uri).query_len,
            ppwzQuery,
            pcchQuery,
        );
    }
}
unsafe extern "system" fn UriBuilder_GetSchemeName(iface: *mut IUriBuilder, pcchSchemeName: *mut DWORD, ppwzSchemeName: *mut LPCWSTR) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);

    if (*This).uri.is_null() || (*(*This).uri).scheme_start == -1 || (*This).modified_props & (Uri_HAS_SCHEME_NAME as DWORD) != 0 {
        return get_builder_component(&raw mut (*This).scheme, &raw mut (*This).scheme_len, core::ptr::null_mut(), 0 as DWORD, ppwzSchemeName, pcchSchemeName);
    } else {
        return get_builder_component(&raw mut (*This).scheme, &raw mut (*This).scheme_len, (*(*This).uri).canon_uri.offset((*(*This).uri).scheme_start as isize), (*(*This).uri).scheme_len, ppwzSchemeName, pcchSchemeName);
    }
}

unsafe extern "system" fn UriBuilder_GetUserName(
    iface: *mut IUriBuilder,
    pcchUserName: *mut DWORD,
    ppwzUserName: *mut LPCWSTR,
) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, pcchUserName, ppwzUserName);
    if (*This).uri.is_null()
        || (*(*This).uri).userinfo_start == -(1)
        || (*(*This).uri).userinfo_split == 0
        || (*This).modified_props
            & ((1 as i32) << Uri_PROPERTY_USER_NAME as i32) as DWORD
            != 0
    {
        return get_builder_component(
            core::ptr::addr_of_mut!((*This).username),
            core::ptr::addr_of_mut!((*This).username_len),
            core::ptr::null(),
            0 as DWORD,
            ppwzUserName,
            pcchUserName,
        );
    } else {
        let start: *const WCHAR = (*(*This).uri)
            .canon_uri
            .offset((*(*This).uri).userinfo_start as isize);
        if (*(*This).uri).userinfo_split > -(1) {
            return get_builder_component(
                core::ptr::addr_of_mut!((*This).username),
                core::ptr::addr_of_mut!((*This).username_len),
                start as LPCWSTR,
                (*(*This).uri).userinfo_split as DWORD,
                ppwzUserName,
                pcchUserName,
            );
        } else {
            return get_builder_component(
                core::ptr::addr_of_mut!((*This).username),
                core::ptr::addr_of_mut!((*This).username_len),
                start as LPCWSTR,
                (*(*This).uri).userinfo_len,
                ppwzUserName,
                pcchUserName,
            );
        }
    }
}

unsafe extern "system" fn UriBuilder_SetFragment(
    iface: *mut IUriBuilder,
    pwzNewValue: LPCWSTR,
) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(pwzNewValue as *const WCHAR));
    return set_builder_component(
        &raw mut (*This).fragment,
        &raw mut (*This).fragment_len,
        pwzNewValue,
        '#' as i32 as WCHAR,
        &raw mut (*This).modified_props,
        ((1 as ::core::ffi::c_int) << Uri_PROPERTY_FRAGMENT as ::core::ffi::c_int) as DWORD,
    );
}

unsafe extern "system" fn UriBuilder_SetHost(iface: *mut IUriBuilder, pwzNewValue: LPCWSTR) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(pwzNewValue as *const WCHAR));

    /* Host name can't be set to NULL. */
    if pwzNewValue.is_null() {
        return E_INVALIDARG;
    }

    return set_builder_component(
        &raw mut (*This).host,
        &raw mut (*This).host_len,
        pwzNewValue,
        0,
        &raw mut (*This).modified_props,
        ((1 as ::core::ffi::c_int) << Uri_PROPERTY_HOST as ::core::ffi::c_int) as DWORD,
    );
}

unsafe extern "system" fn UriBuilder_SetPassword(iface: *mut IUriBuilder, pwzNewValue: LPCWSTR) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    TRACE!(
        "(%p)->(%s)\n",
        This,
        debugstr_w(pwzNewValue as *const WCHAR),
    );
    return set_builder_component(
        &raw mut (*This).password,
        &raw mut (*This).password_len,
        pwzNewValue,
        0 as WCHAR,
        &raw mut (*This).modified_props,
        ((1 as ::core::ffi::c_int) << Uri_PROPERTY_PASSWORD as ::core::ffi::c_int) as DWORD,
    );
}

unsafe extern "system" fn UriBuilder_SetPath(iface: *mut IUriBuilder, pwzNewValue: LPCWSTR) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(pwzNewValue as *const WCHAR));
    return set_builder_component(
        core::ptr::addr_of_mut!((*This).path),
        core::ptr::addr_of_mut!((*This).path_len),
        pwzNewValue,
        0 as WCHAR,
        core::ptr::addr_of_mut!((*This).modified_props),
        Uri_HAS_PATH,
    );
}

unsafe extern "system" fn UriBuilder_SetPort(iface: *mut IUriBuilder, fHasPort: BOOL, dwNewValue: DWORD) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);

    (*This).has_port = fHasPort;
    (*This).port = dwNewValue;
    (*This).modified_props |= Uri_HAS_PORT as DWORD;
    return S_OK;
}
unsafe extern "system" fn UriBuilder_SetQuery(
    iface: *mut IUriBuilder,
    pwzNewValue: LPCWSTR,
) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_w(pwzNewValue as *const WCHAR));
    return set_builder_component(
        &raw mut (*This).query,
        &raw mut (*This).query_len,
        pwzNewValue,
        '?' as i32 as WCHAR,
        &raw mut (*This).modified_props,
        Uri_HAS_QUERY as DWORD,
    );
}

unsafe extern "system" fn UriBuilder_SetSchemeName(iface: *mut IUriBuilder, pwzNewValue: LPCWSTR) -> HRESULT {
    let This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(pwzNewValue as *const WCHAR));
    if pwzNewValue.is_null() || *pwzNewValue == 0 {
        return E_INVALIDARG;
    }
    return set_builder_component(
        core::ptr::addr_of_mut!((*This).scheme),
        core::ptr::addr_of_mut!((*This).scheme_len),
        pwzNewValue,
        0,
        core::ptr::addr_of_mut!((*This).modified_props),
        ((1i32) << Uri_PROPERTY_SCHEME_NAME as i32) as DWORD,
    );
}

unsafe extern "system" fn UriBuilder_SetUserName(iface: *mut IUriBuilder, pwzNewValue: LPCWSTR) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(pwzNewValue as *const WCHAR));
    return set_builder_component(
        core::ptr::addr_of_mut!((*This).username),
        core::ptr::addr_of_mut!((*This).username_len),
        pwzNewValue,
        0 as WCHAR,
        core::ptr::addr_of_mut!((*This).modified_props),
        Uri_HAS_USER_NAME,
    );
}
unsafe extern "system" fn UriBuilder_RemoveProperties(
    mut iface: *mut IUriBuilder,
    mut dwPropertyMask: DWORD,
) -> HRESULT {
    let accepted_flags: DWORD = ((1 as ::core::ffi::c_int)
        << Uri_PROPERTY_AUTHORITY as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_DOMAIN as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_EXTENSION as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_FRAGMENT as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_HOST as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_PASSWORD as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_PATH as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_PATH_AND_QUERY as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_QUERY as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_USER_INFO as ::core::ffi::c_int
        | (1 as ::core::ffi::c_int) << Uri_PROPERTY_USER_NAME as ::core::ffi::c_int)
        as DWORD;
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);
    TRACE!("(%p)->(0x%08lx)\n", This, dwPropertyMask);
    if dwPropertyMask & !accepted_flags != 0 {
        return E_INVALIDARG;
    }
    if dwPropertyMask
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_FRAGMENT as ::core::ffi::c_int) as DWORD
        != 0
    {
        UriBuilder_SetFragment(iface, ::core::ptr::null::<WCHAR>());
    }
    if dwPropertyMask
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_HOST as ::core::ffi::c_int) as DWORD
        != 0
    {
        set_builder_component(
            &raw mut (*This).host,
            &raw mut (*This).host_len,
            ::core::ptr::null::<WCHAR>(),
            0,
            &raw mut (*This).modified_props,
            ((1 as ::core::ffi::c_int) << Uri_PROPERTY_HOST as ::core::ffi::c_int) as DWORD,
        );
    }
    if dwPropertyMask
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_PASSWORD as ::core::ffi::c_int) as DWORD
        != 0
    {
        UriBuilder_SetPassword(iface, ::core::ptr::null::<WCHAR>());
    }
    if dwPropertyMask
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_PATH as ::core::ffi::c_int) as DWORD
        != 0
    {
        UriBuilder_SetPath(iface, ::core::ptr::null::<WCHAR>());
    }
    if dwPropertyMask
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_PORT as ::core::ffi::c_int) as DWORD
        != 0
    {
        UriBuilder_SetPort(iface, (FALSE) as BOOL, 0);
    }
    if dwPropertyMask
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_QUERY as ::core::ffi::c_int) as DWORD
        != 0
    {
        UriBuilder_SetQuery(iface, ::core::ptr::null::<WCHAR>());
    }
    if dwPropertyMask
        & ((1 as ::core::ffi::c_int) << Uri_PROPERTY_USER_NAME as ::core::ffi::c_int) as DWORD
        != 0
    {
        UriBuilder_SetUserName(iface, ::core::ptr::null::<WCHAR>());
    }
    return S_OK;
}

unsafe extern "system" fn UriBuilder_HasBeenModified(iface: *mut IUriBuilder, pfModified: *mut BOOL) -> HRESULT {
    let mut This: *mut UriBuilder = impl_from_IUriBuilder(iface);

    if pfModified.is_null() {
        return E_POINTER;
    }

    *pfModified = ((*This).modified_props > 0) as i32;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateIUriBuilder(
    pIUri: *mut IUri,
    dwFlags: DWORD,
    dwReserved: DWORD_PTR,
    ppIUriBuilder: *mut *mut IUriBuilder,
) -> HRESULT {
    let mut ret: *mut UriBuilder = core::ptr::null_mut::<UriBuilder>();
    WINE_TRACE!("(%p %lx %Ix %p)\n", pIUri, dwFlags, dwReserved, ppIUriBuilder);
    if ppIUriBuilder.is_null() {
        return E_POINTER;
    }
    ret = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<UriBuilder>() as size_t) as _,
    ) as *mut UriBuilder;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IUriBuilder_iface.lpVtbl = &raw const UriBuilderVtbl;
    (*ret).ref_ = 1 as LONG;
    if !pIUri.is_null() {
        let mut uri: *mut Uri = core::ptr::null_mut::<Uri>();
        uri = get_uri_obj(pIUri);
        if !uri.is_null() {
            if (*uri).create_flags == 0 {
                free(ret as *mut core::ffi::c_void);
                return E_UNEXPECTED;
            }
            IUri_AddRef(pIUri);
            (*ret).uri = uri;
            if (*uri).has_port != 0 {
                (*ret).port = (*uri).port;
            }
        } else {
            free(ret as *mut core::ffi::c_void);
            *ppIUriBuilder = core::ptr::null_mut::<IUriBuilder>();
            WINE_FIXME!("(%p %lx %Ix %p): Unknown IUri types not supported yet.\n", pIUri, dwFlags, dwReserved, ppIUriBuilder);
            return E_NOTIMPL;
        }
    }
    *ppIUriBuilder = &raw mut (*ret).IUriBuilder_iface;
    return S_OK;
}

unsafe extern "C" fn merge_paths(
    data: *mut parse_data,
    base: *const WCHAR,
    base_len: DWORD,
    relative: *const WCHAR,
    relative_len: DWORD,
    result: *mut *mut WCHAR,
    result_len: *mut DWORD,
    flags: DWORD,
) -> HRESULT {
    let mut end: *const WCHAR = core::ptr::null();
    let mut base_copy_len: DWORD = 0;
    let mut ptr: *mut WCHAR;

    if base_len != 0 {
        if (*data).scheme_type as i32 == URL_SCHEME_MK && *relative == '/' as WCHAR {
            /* Find '::' segment */
            end = base;
            while end < base.offset(base_len as isize).offset(-(1 as isize)) {
                if *end.offset(0 as isize) == ':' as WCHAR
                    && *end.offset(1 as isize) == ':' as WCHAR
                {
                    end = end.offset(1);
                    break;
                } else {
                    end = end.offset(1);
                }
            }

            /* If not found, try finding the end of @xxx: */
            if end == base.offset(base_len as isize).offset(-(1 as isize)) {
                end = if *base == '@' as WCHAR {
                    wmemchr(base, ':' as WCHAR, base_len as usize) as *const WCHAR
                } else {
                    core::ptr::null()
                };
            }
        } else {
            /* Find the characters that will be copied over from the base path. */
            end = base.offset(base_len as isize).offset(-(1 as isize));
            while end >= base {
                if *end == '/' as WCHAR {
                    break;
                }
                end = end.offset(-1);
            }
            if end < base && (*data).scheme_type as i32 == URL_SCHEME_FILE {
                /* Try looking for a '\\'. */
                end = base.offset(base_len as isize).offset(-(1 as isize));
                while end >= base {
                    if *end == '\\' as WCHAR {
                        break;
                    }
                    end = end.offset(-1);
                }
            }
        }
    }

    if !end.is_null() {
        base_copy_len = end.offset(1 as isize).offset_from(base) as DWORD;
    }
    *result = malloc(
        (base_copy_len
            .wrapping_add(relative_len)
            .wrapping_add(1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;

    if (*result).is_null() {
        *result_len = 0;
        return E_OUTOFMEMORY;
    }

    ptr = *result;
    memcpy(
        ptr as *mut core::ffi::c_void,
        base as *const core::ffi::c_void,
        (base_copy_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    ptr = ptr.offset(base_copy_len as isize);

    memcpy(
        ptr as *mut core::ffi::c_void,
        relative as *const core::ffi::c_void,
        (relative_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    ptr = ptr.offset(relative_len as isize);
    *ptr = '\0' as WCHAR;

    *result_len = ptr.offset_from(*result) as DWORD;

    TRACE!(
        "ret %s\n",
        debugstr_wn(*result, *result_len as i32)
    );

    return S_OK;
}

unsafe extern "C" fn combine_uri(
    base: *mut Uri,
    relative: *mut Uri,
    flags: DWORD,
    result: *mut *mut IUri,
    extras: DWORD,
) -> HRESULT {
    let mut ret: *mut Uri = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut data: parse_data = core::mem::zeroed();
    let mut proc_uri: *mut Uri = base;
    let mut create_flags: DWORD = 0;
    let mut len: DWORD = 0;

    memset(
        &raw mut data as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<parse_data>() as usize,
    );

    /* Base case is when the relative Uri has a scheme name,
     * if it does, then 'result' will contain the same data
     * as the relative Uri.
     */
    if (*relative).scheme_start > -(1) {
        data.uri = SysAllocString((*relative).raw_uri as *const OLECHAR);
        if data.uri.is_null() {
            *result = core::ptr::null_mut();
            return E_OUTOFMEMORY;
        }

        parse_uri(&raw mut data, Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME as DWORD);

        hr = Uri_Construct(core::ptr::null_mut(), &raw mut ret as *mut LPVOID);
        if hr < 0 {
            *result = core::ptr::null_mut();
            return hr;
        }

        if (extras & COMBINE_URI_FORCE_FLAG_USE) != 0 {
            if (flags & URL_DONT_SIMPLIFY) != 0 {
                create_flags |= Uri_CREATE_NO_CANONICALIZE as DWORD;
            }
            if (flags & URL_DONT_UNESCAPE_EXTRA_INFO) != 0 {
                create_flags |= Uri_CREATE_NO_DECODE_EXTRA_INFO as DWORD;
            }
        }

        (*ret).raw_uri = data.uri;
        hr = canonicalize_uri(&raw mut data, ret, create_flags);
        if hr < 0 {
            IUri_Release(&raw mut (*ret).IUri_iface);
            *result = core::ptr::null_mut();
            return hr;
        }

        apply_default_flags(&raw mut create_flags);
        (*ret).create_flags = create_flags;

        *result = &raw mut (*ret).IUri_iface;
    } else {
        let mut path: *mut WCHAR = core::ptr::null_mut();
        let mut raw_flags: DWORD = 0;

        if (*base).scheme_start > -(1) {
            data.scheme = (*base).canon_uri.offset((*base).scheme_start as isize);
            data.scheme_len = (*base).scheme_len;
            data.scheme_type = (*base).scheme_type;
        } else {
            data.is_relative = (TRUE as i32);
            data.scheme_type = URL_SCHEME_UNKNOWN;
            create_flags |= Uri_CREATE_ALLOW_RELATIVE as DWORD;
        }

        if (*relative).authority_start > -(1) {
            proc_uri = relative;
        }

        if (*proc_uri).authority_start > -(1) {
            if (*proc_uri).userinfo_start > -(1)
                && (*proc_uri).userinfo_split != 0
            {
                data.username = (*proc_uri).canon_uri.offset((*proc_uri).userinfo_start as isize);
                data.username_len = if (*proc_uri).userinfo_split > -(1) {
                    (*proc_uri).userinfo_split as DWORD
                } else {
                    (*proc_uri).userinfo_len
                };
            }

            if (*proc_uri).userinfo_split > -(1) {
                data.password = (*proc_uri)
                    .canon_uri
                    .offset((*proc_uri).userinfo_start as isize)
                    .offset((*proc_uri).userinfo_split as isize)
                    .offset(1 as isize);
                data.password_len = (*proc_uri)
                    .userinfo_len
                    .wrapping_sub((*proc_uri).userinfo_split as DWORD)
                    .wrapping_sub(1 as DWORD);
            }

            if (*proc_uri).host_start > -(1) {
                let mut host: *const WCHAR = (*proc_uri).canon_uri.offset((*proc_uri).host_start as isize);
                parse_host(&raw mut host, &raw mut data, 0);
            }

            if (*proc_uri).has_port != 0 {
                data.has_port = (TRUE as i32);
                data.port_value = (*proc_uri).port;
            }
        } else if (*base).scheme_type != URL_SCHEME_FILE {
            data.is_opaque = (TRUE as i32);
        }

        if proc_uri == relative
            || (*relative).path_start == -(1)
            || (*relative).path_len == 0
        {
            if (*proc_uri).path_start > -(1) {
                data.path = (*proc_uri).canon_uri.offset((*proc_uri).path_start as isize);
                data.path_len = (*proc_uri).path_len;
            } else if data.is_opaque == 0 {
                /* Just set the path as a '/' if the base didn't have
                 * one and if it's a hierarchical URI.
                 */
                data.path = RUSTCONV_WSTR_BCE941D196C2.as_ptr();
                data.path_len = 1;
            }

            if (*relative).query_start > -(1) {
                proc_uri = relative;
            }

            if (*proc_uri).query_start > -(1) {
                data.query = (*proc_uri).canon_uri.offset((*proc_uri).query_start as isize);
                data.query_len = (*proc_uri).query_len;
            }
        } else {
            let mut ptr: *const WCHAR = core::ptr::null();
            let mut pptr: *mut *const WCHAR = core::ptr::null_mut();
            let mut path_offset: DWORD = 0;
            let mut path_len: DWORD = 0;

            /* There's two possibilities on what will happen to the path component
             * of the result IUri. First, if the relative path begins with a '/'
             * then the resulting path will just be the relative path. Second, if
             * relative path doesn't begin with a '/' then the base path and relative
             * path are merged together.
             */
            if (*relative).path_len != 0
                && *(*relative).canon_uri.offset((*relative).path_start as isize) == '/' as WCHAR
                && data.scheme_type != URL_SCHEME_MK
            {
                let mut tmp: *mut WCHAR = core::ptr::null_mut();
                let mut copy_drive_path: BOOL = (FALSE) as BOOL;

                /* If the relative IUri's path starts with a '/', then we
                 * don't use the base IUri's path. Unless the base IUri
                 * is a file URI, in which case it uses the drive path of
                 * the base IUri (if it has any) in the new path.
                 */
                if (*base).scheme_type == URL_SCHEME_FILE {
                    if (*base).path_len > 3
                        && *(*base).canon_uri.offset((*base).path_start as isize) == '/' as WCHAR
                        && is_drive_path(
                            (*base).canon_uri.offset((*base).path_start as isize).offset(1 as isize),
                        ) != 0
                    {
                        path_len = path_len.wrapping_add(3 as DWORD);
                        copy_drive_path = (TRUE) as BOOL;
                    }
                }

                path_len = path_len.wrapping_add((*relative).path_len);

                path = malloc(
                    ((path_len.wrapping_add(1 as DWORD)) as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                ) as *mut WCHAR;
                if path.is_null() {
                    *result = core::ptr::null_mut();
                    return E_OUTOFMEMORY;
                }

                tmp = path;

                /* Copy the base paths, drive path over. */
                if copy_drive_path != 0 {
                    memcpy(
                        tmp as *mut core::ffi::c_void,
                        (*base).canon_uri.offset((*base).path_start as isize) as *const core::ffi::c_void,
                        (3 as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                    );
                    tmp = tmp.offset(3 as isize);
                }

                memcpy(
                    tmp as *mut core::ffi::c_void,
                    (*relative).canon_uri.offset((*relative).path_start as isize) as *const core::ffi::c_void,
                    ((*relative).path_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                );
                *path.offset(path_len as isize) = '\0' as WCHAR;
            } else {
                /* Merge the base path with the relative path. */
                hr = merge_paths(
                    &raw mut data,
                    (*base).canon_uri.offset((*base).path_start as isize),
                    (*base).path_len,
                    (*relative).canon_uri.offset((*relative).path_start as isize),
                    (*relative).path_len,
                    &raw mut path,
                    &raw mut path_len,
                    flags,
                );
                if hr < 0 {
                    *result = core::ptr::null_mut();
                    return hr;
                }

                /* If the resulting IUri is a file URI, the drive path isn't
                 * reduced out when the dot segments are removed.
                 */
                if path_len >= 3
                    && data.scheme_type == URL_SCHEME_FILE
                    && data.host.is_null()
                {
                    if *path == '/' as WCHAR
                        && is_drive_path(path.offset(1 as isize)) != 0
                    {
                        path_offset = 2;
                    } else if is_drive_path(path) != 0 {
                        path_offset = 1;
                    }
                }
            }

            /* Check if the dot segments need to be removed from the path. */
            if (flags & URL_DONT_SIMPLIFY) == 0 && data.is_opaque == 0 {
                let mut offset: DWORD = if path_offset > 0 {
                    path_offset.wrapping_add(1 as DWORD)
                } else {
                    0 as DWORD
                };
                let mut new_len: DWORD = remove_dot_segments(
                    path.offset(offset as isize),
                    path_len.wrapping_sub(offset),
                );

                if new_len != path_len {
                    let mut tmp: *mut WCHAR = realloc(
                        path as *mut core::ffi::c_void,
                        ((offset.wrapping_add(new_len).wrapping_add(1 as DWORD)) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                    ) as *mut WCHAR;
                    if tmp.is_null() {
                        free(path as *mut core::ffi::c_void);
                        *result = core::ptr::null_mut();
                        return E_OUTOFMEMORY;
                    }

                    *tmp.offset(new_len.wrapping_add(offset) as isize) = '\0' as WCHAR;
                    path = tmp;
                    path_len = new_len.wrapping_add(offset);
                }
            }

            if (*relative).query_start > -(1) {
                data.query = (*relative).canon_uri.offset((*relative).query_start as isize);
                data.query_len = (*relative).query_len;
            }

            /* Make sure the path component is valid. */
            ptr = path as *const WCHAR;
            pptr = &raw mut ptr;
            if (data.is_opaque != 0
                && parse_path_opaque(pptr, &raw mut data, 0) == 0)
                || (data.is_opaque == 0
                    && parse_path_hierarchical(pptr, &raw mut data, 0) == 0)
            {
                free(path as *mut core::ffi::c_void);
                *result = core::ptr::null_mut();
                return E_INVALIDARG;
            }
        }

        if (*relative).fragment_start > -(1) {
            data.fragment = (*relative).canon_uri.offset((*relative).fragment_start as isize);
            data.fragment_len = (*relative).fragment_len;
        }

        if (flags & URL_DONT_SIMPLIFY) != 0 {
            raw_flags |= RAW_URI_FORCE_PORT_DISP;
        }
        if (flags & URL_FILE_USE_PATHURL) != 0 {
            raw_flags |= RAW_URI_CONVERT_TO_DOS_PATH;
        }

        len = generate_raw_uri(&raw mut data, data.uri, raw_flags);
        data.uri = SysAllocStringLen(core::ptr::null(), len as UINT);
        if data.uri.is_null() {
            free(path as *mut core::ffi::c_void);
            *result = core::ptr::null_mut();
            return E_OUTOFMEMORY;
        }

        generate_raw_uri(&raw mut data, data.uri, raw_flags);

        hr = Uri_Construct(core::ptr::null_mut(), &raw mut ret as *mut LPVOID);
        if hr < 0 {
            SysFreeString(data.uri);
            free(path as *mut core::ffi::c_void);
            *result = core::ptr::null_mut();
            return hr;
        }

        if (flags & URL_DONT_SIMPLIFY) != 0 {
            create_flags |= Uri_CREATE_NO_CANONICALIZE as DWORD;
        }
        if (flags & URL_FILE_USE_PATHURL) != 0 {
            create_flags |= Uri_CREATE_FILE_USE_DOS_PATH as DWORD;
        }

        (*ret).raw_uri = data.uri;
        hr = canonicalize_uri(&raw mut data, ret, create_flags);
        if hr < 0 {
            IUri_Release(&raw mut (*ret).IUri_iface);
            *result = core::ptr::null_mut();
            return hr;
        }

        if (flags & URL_DONT_SIMPLIFY) != 0 {
            (*ret).display_modifiers |= (URI_DISPLAY_NO_DEFAULT_PORT_AUTH as i32);
        }

        apply_default_flags(&raw mut create_flags);
        (*ret).create_flags = create_flags;
        *result = &raw mut (*ret).IUri_iface;

        free(path as *mut core::ffi::c_void);
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoInternetCombineIUri(
    pBaseUri: *mut IUri,
    pRelativeUri: *mut IUri,
    dwCombineFlags: DWORD,
    ppCombinedUri: *mut *mut IUri,
    dwReserved: DWORD_PTR,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut info: *mut IInternetProtocolInfo = core::ptr::null_mut::<IInternetProtocolInfo>();
    let mut relative: *mut Uri = core::ptr::null_mut::<Uri>();
    let mut base: *mut Uri = core::ptr::null_mut::<Uri>();

    TRACE!(
        "(%p %p %lx %p %Ix)\n",
        pBaseUri,
        pRelativeUri,
        dwCombineFlags,
        ppCombinedUri,
        dwReserved
    );

    if ppCombinedUri.is_null() {
        return E_INVALIDARG as HRESULT;
    }

    if pBaseUri.is_null() || pRelativeUri.is_null() {
        *ppCombinedUri = core::ptr::null_mut::<IUri>();
        return E_INVALIDARG as HRESULT;
    }

    relative = get_uri_obj(pRelativeUri);
    base = get_uri_obj(pBaseUri);
    if relative.is_null() || base.is_null() {
        *ppCombinedUri = core::ptr::null_mut::<IUri>();
        FIXME!(
            "(%p %p %lx %p %Ix) Unknown IUri types not supported yet.\n",
            pBaseUri,
            pRelativeUri,
            dwCombineFlags,
            ppCombinedUri,
            dwReserved
        );
        return E_NOTIMPL as HRESULT;
    }

    info = get_protocol_info((*base).canon_uri as LPCWSTR);
    if !info.is_null() {
        let mut result: [WCHAR; INTERNET_MAX_URL_LENGTH + 1] =
            [0; INTERNET_MAX_URL_LENGTH + 1];
        let mut result_len: DWORD = 0 as DWORD;

        hr = IInternetProtocolInfo_CombineUrl(
            info,
            (*base).canon_uri as LPCWSTR,
            (*relative).canon_uri as LPCWSTR,
            dwCombineFlags,
            core::ptr::addr_of_mut!(result) as LPWSTR,
            (INTERNET_MAX_URL_LENGTH + 1) as DWORD,
            core::ptr::addr_of_mut!(result_len),
            0 as DWORD,
        );
        IInternetProtocolInfo_Release(info);
        if hr >= 0 as HRESULT {
            hr = CreateUri(
                core::ptr::addr_of_mut!(result) as *mut WCHAR as LPCWSTR,
                Uri_CREATE_ALLOW_RELATIVE as DWORD,
                0 as DWORD_PTR,
                ppCombinedUri,
            );
            if hr >= 0 as HRESULT {
                return hr;
            }
        }
    }

    return combine_uri(
        base,
        relative,
        dwCombineFlags,
        ppCombinedUri,
        0 as DWORD,
    );
}

#[no_mangle]
pub unsafe extern "system" fn CoInternetCombineUrlEx(
    pBaseUri: *mut IUri,
    pwzRelativeUrl: LPCWSTR,
    dwCombineFlags: DWORD,
    ppCombinedUri: *mut *mut IUri,
    dwReserved: DWORD_PTR,
) -> HRESULT {
    let mut relative: *mut IUri = core::ptr::null_mut();
    let mut base: *mut Uri = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut info: *mut IInternetProtocolInfo = core::ptr::null_mut();

    if ppCombinedUri.is_null() {
        return E_POINTER;
    }

    if pwzRelativeUrl.is_null() {
        *ppCombinedUri = core::ptr::null_mut();
        return E_UNEXPECTED;
    }

    if pBaseUri.is_null() {
        *ppCombinedUri = core::ptr::null_mut();
        return E_INVALIDARG;
    }

    base = get_uri_obj(pBaseUri);
    if base.is_null() {
        *ppCombinedUri = core::ptr::null_mut();
        return E_NOTIMPL;
    }

    info = get_protocol_info((*base).canon_uri);
    if !info.is_null() {
        let mut result: [WCHAR; INTERNET_MAX_URL_LENGTH + 1] =
            [0; INTERNET_MAX_URL_LENGTH + 1];
        let mut result_len: DWORD = 0 as DWORD;

        hr = IInternetProtocolInfo_CombineUrl(
            info,
            (*base).canon_uri as LPCWSTR,
            pwzRelativeUrl,
            dwCombineFlags,
            core::ptr::addr_of_mut!(result) as LPWSTR,
            (INTERNET_MAX_URL_LENGTH + 1) as DWORD,
            core::ptr::addr_of_mut!(result_len),
            0 as DWORD,
        );
        IInternetProtocolInfo_Release(info);
        if hr >= 0 {
            hr = CreateUri(
                core::ptr::addr_of_mut!(result) as *mut WCHAR as LPCWSTR,
                Uri_CREATE_ALLOW_RELATIVE as DWORD,
                0 as DWORD_PTR,
                ppCombinedUri,
            );
            if hr >= 0 {
                return hr;
            }
        }
    }

    hr = CreateUri(
        pwzRelativeUrl,
        (Uri_CREATE_ALLOW_RELATIVE | Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME) as DWORD,
        0 as DWORD_PTR,
        core::ptr::addr_of_mut!(relative),
    );
    if hr < 0 {
        *ppCombinedUri = core::ptr::null_mut();
        return hr;
    }

    hr = combine_uri(
        base,
        get_uri_obj(relative),
        dwCombineFlags,
        ppCombinedUri,
        COMBINE_URI_FORCE_FLAG_USE as DWORD,
    );

    IUri_Release(relative);
    return hr;
}

unsafe extern "C" fn parse_canonicalize(
    uri: *const Uri,
    flags: DWORD,
    output: LPWSTR,
    output_len: DWORD,
    result_len: *mut DWORD,
) -> HRESULT {
    let mut ptr: *const WCHAR = core::ptr::null();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut pptr: *mut *const WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0 as DWORD;
    let mut reduce_path: BOOL = 0;

    /* URL_UNESCAPE only has effect if none of the URL_ESCAPE flags are set. */
    let allow_unescape: BOOL = (((flags & (URL_ESCAPE_UNSAFE as DWORD)) == 0)
        && ((flags & (URL_ESCAPE_SPACES_ONLY as DWORD)) == 0)
        && ((flags & (URL_ESCAPE_PERCENT as DWORD)) == 0)) as BOOL;

    /* Check if the dot segments need to be removed from the
     * path component.
     */
    if (*uri).scheme_start > -(1 as i32)
        && (*uri).path_start > -(1 as i32)
    {
        ptr = (*uri)
            .canon_uri
            .offset((*uri).scheme_start as isize)
            .offset((*uri).scheme_len as isize)
            .offset(1 as isize);
        pptr = core::ptr::addr_of_mut!(ptr);
    }
    reduce_path = (((flags & (URL_DONT_SIMPLIFY as DWORD)) == 0)
        && !ptr.is_null()
        && (check_hierarchical(pptr) != 0)) as BOOL;

    ptr = (*uri).canon_uri;
    while ptr < (*uri).canon_uri.offset((*uri).canon_len as isize) {
        let mut do_default_action: BOOL = TRUE as BOOL;

        /* Keep track of the path if we need to remove dot segments from
         * it later.
         */
        if reduce_path != 0
            && path.is_null()
            && ptr == (*uri).canon_uri.offset((*uri).path_start as isize)
        {
            path = output.offset(len as isize);
        }

        /* Check if it's time to reduce the path. */
        if reduce_path != 0
            && ptr
                == (*uri)
                    .canon_uri
                    .offset((*uri).path_start as isize)
                    .offset((*uri).path_len as isize)
        {
            let current_path_len: DWORD =
                output.offset(len as isize).offset_from(path) as DWORD;
            let new_path_len: DWORD = remove_dot_segments(path, current_path_len);

            /* Update the current length. */
            len = len.wrapping_sub(current_path_len.wrapping_sub(new_path_len));
            reduce_path = FALSE as BOOL;
        }

        if *ptr == ('%' as WCHAR) {
            let decoded: WCHAR = decode_pct_val(ptr) as WCHAR;
            if decoded != 0 {
                if allow_unescape != 0 && (flags & (URL_UNESCAPE as DWORD)) != 0 {
                    if len < output_len {
                        *output.offset(len as isize) = decoded;
                    }
                    len = len.wrapping_add(1);
                    ptr = ptr.offset(2 as isize);
                    do_default_action = FALSE as BOOL;
                }
            }

            /* See if %'s needed to encoded. */
            if do_default_action != 0 && (flags & (URL_ESCAPE_PERCENT as DWORD)) != 0 {
                if len.wrapping_add(3 as DWORD) < output_len {
                    pct_encode_val(*ptr, output.offset(len as isize));
                }
                len = len.wrapping_add(3 as DWORD);
                do_default_action = FALSE as BOOL;
            }
        } else if *ptr == (' ' as WCHAR) {
            if (flags & (URL_ESCAPE_SPACES_ONLY as DWORD)) != 0
                && (flags & (URL_ESCAPE_UNSAFE as DWORD)) == 0
            {
                if len.wrapping_add(3 as DWORD) < output_len {
                    pct_encode_val(*ptr, output.offset(len as isize));
                }
                len = len.wrapping_add(3 as DWORD);
                do_default_action = FALSE as BOOL;
            }
        } else if is_ascii(*ptr) != 0
            && is_reserved(*ptr) == 0
            && is_unreserved(*ptr) == 0
        {
            if (flags & (URL_ESCAPE_UNSAFE as DWORD)) != 0 {
                if len.wrapping_add(3 as DWORD) < output_len {
                    pct_encode_val(*ptr, output.offset(len as isize));
                }
                len = len.wrapping_add(3 as DWORD);
                do_default_action = FALSE as BOOL;
            }
        }

        if do_default_action != 0 {
            if len < output_len {
                *output.offset(len as isize) = *ptr;
            }
            len = len.wrapping_add(1);
        }

        ptr = ptr.offset(1);
    }

    /* Sometimes the path is the very last component of the IUri, so
     * see if the dot segments need to be reduced now.
     */
    if reduce_path != 0 && !path.is_null() {
        let current_path_len: DWORD =
            output.offset(len as isize).offset_from(path) as DWORD;
        let new_path_len: DWORD = remove_dot_segments(path, current_path_len);

        /* Update the current length. */
        len = len.wrapping_sub(current_path_len.wrapping_sub(new_path_len));
    }

    if len < output_len {
        *output.offset(len as isize) = 0 as WCHAR;
    } else {
        *output.offset(output_len.wrapping_sub(1 as DWORD) as isize) =
            0 as WCHAR;
    }

    /* The null terminator isn't included in the length. */
    *result_len = len;
    if len >= output_len {
        return STRSAFE_E_INSUFFICIENT_BUFFER as HRESULT;
    }

    return S_OK as HRESULT;
}

unsafe extern "C" fn parse_friendly(
    uri: *mut IUri,
    output: LPWSTR,
    output_len: DWORD,
    result_len: *mut DWORD,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut display_len: DWORD = core::mem::zeroed();
    let mut display: BSTR = core::mem::zeroed();

    hr = IUri_GetPropertyLength(
        uri,
        (Uri_PROPERTY_DISPLAY_URI) as Uri_PROPERTY,
        core::ptr::addr_of_mut!(display_len),
        0 as DWORD,
    );
    if hr < 0 as HRESULT {
        *result_len = 0 as DWORD;
        return hr;
    }

    *result_len = display_len;
    if display_len.wrapping_add(1 as DWORD) > output_len {
        return STRSAFE_E_INSUFFICIENT_BUFFER;
    }

    hr = IUri_GetDisplayUri(uri, core::ptr::addr_of_mut!(display));
    if hr < 0 as HRESULT {
        *result_len = 0 as DWORD;
        return hr;
    }

    memcpy(
        output as *mut ::core::ffi::c_void,
        display as *const ::core::ffi::c_void,
        (display_len.wrapping_add(1 as DWORD) as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    SysFreeString(display);
    return S_OK as HRESULT;
}

unsafe extern "C" fn parse_rootdocument(
    uri: *const Uri,
    output: LPWSTR,
    output_len: DWORD,
    result_len: *mut DWORD,
) -> HRESULT {
    static mut colon_slashesW: [WCHAR; 3] = [0x003Au16, 0x002F, 0x002F];

    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;

    /* Windows only returns the root document if the URI has an authority
     * and it's not an unknown scheme type or a file scheme type.
     */
    if (*uri).authority_start == -1
        || (*uri).scheme_type == URL_SCHEME_UNKNOWN
        || (*uri).scheme_type == URL_SCHEME_FILE
    {
        *result_len = 0;
        if output_len == 0 {
            return STRSAFE_E_INSUFFICIENT_BUFFER;
        }

        *output.offset(0 as isize) = 0;
        return S_OK;
    }

    len = (*uri).scheme_len.wrapping_add((*uri).authority_len);
    /* For the "://" and '/' which will be added. */
    len = len.wrapping_add(4);

    if len.wrapping_add(1) > output_len {
        *result_len = len;
        return STRSAFE_E_INSUFFICIENT_BUFFER;
    }

    ptr = output;
    memcpy(
        ptr as *mut core::ffi::c_void,
        (*uri).canon_uri.offset((*uri).scheme_start as isize) as *const core::ffi::c_void,
        ((*uri).scheme_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );

    /* Add the "://". */
    ptr = ptr.offset((*uri).scheme_len as isize);
    memcpy(
        ptr as *mut core::ffi::c_void,
        core::ptr::addr_of!(colon_slashesW) as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 3]>(),
    );

    /* Add the authority. */
    ptr = ptr.add((ARRAY_SIZE!(colon_slashesW)) as _);
    memcpy(
        ptr as *mut core::ffi::c_void,
        (*uri).canon_uri.offset((*uri).authority_start as isize) as *const core::ffi::c_void,
        ((*uri).authority_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );

    /* Add the '/' after the authority. */
    ptr = ptr.offset((*uri).authority_len as isize);
    *ptr = '/' as WCHAR;
    *ptr.offset(1 as isize) = 0;

    *result_len = len;
    return S_OK;
}

unsafe extern "C" fn parse_document(
    uri: *const Uri,
    output: LPWSTR,
    output_len: DWORD,
    result_len: *mut DWORD,
) -> HRESULT {
    let mut len: DWORD = 0 as DWORD;

    /* It has to be a known scheme type, but, it can't be a file
     * scheme. It also has to hierarchical.
     */
    if (*uri).scheme_type as ::core::ffi::c_int == URL_SCHEME_UNKNOWN as ::core::ffi::c_int
        || (*uri).scheme_type as ::core::ffi::c_int == URL_SCHEME_FILE as ::core::ffi::c_int
        || (*uri).authority_start == -(1 as ::core::ffi::c_int)
    {
        *result_len = 0 as DWORD;
        if output_len < 1 as DWORD {
            return STRSAFE_E_INSUFFICIENT_BUFFER;
        }

        *output.offset(0 as isize) = 0 as WCHAR;
        return S_OK;
    }

    if (*uri).fragment_start > -(1 as ::core::ffi::c_int) {
        len = (*uri).fragment_start as DWORD;
    } else {
        len = (*uri).canon_len;
    }

    *result_len = len;
    if len.wrapping_add(1 as DWORD) > output_len {
        return STRSAFE_E_INSUFFICIENT_BUFFER;
    }

    memcpy(
        output as *mut ::core::ffi::c_void,
        (*uri).canon_uri as *const ::core::ffi::c_void,
        (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    *output.offset(len as isize) = 0 as WCHAR;
    return S_OK;
}

unsafe extern "C" fn parse_path_from_url(
    uri: *const Uri,
    output: LPWSTR,
    output_len: DWORD,
    result_len: *mut DWORD,
) -> HRESULT {
    let mut path_ptr: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut buffer: [WCHAR; INTERNET_MAX_URL_LENGTH+1] = [0; INTERNET_MAX_URL_LENGTH+1];
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    if (*uri).scheme_type as i32 != URL_SCHEME_FILE {
        *result_len = 0;
        if output_len > 0 {
            *output.offset(0 as isize) = 0;
        }
        return E_INVALIDARG;
    }

    ptr = core::ptr::addr_of_mut!(buffer) as *mut WCHAR;
    if (*uri).host_start > -(1) {
        static slash_slashW: [WCHAR; 2] = [0x005Cu16, 0x005C];

        memcpy(
            ptr as *mut core::ffi::c_void,
            core::ptr::addr_of!(slash_slashW) as *const WCHAR as *const core::ffi::c_void,
            core::mem::size_of::<[WCHAR; 2]>() as size_t,
        );
        ptr = ptr.offset(ARRAY_SIZE!(slash_slashW) as isize);
        memcpy(
            ptr as *mut core::ffi::c_void,
            (*uri).canon_uri.offset((*uri).host_start as isize) as *const core::ffi::c_void,
            ((*uri).host_len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        ptr = ptr.offset((*uri).host_len as isize);
    }

    path_ptr = (*uri).canon_uri.offset((*uri).path_start as isize);
    if (*uri).path_len > 3
        && *path_ptr as i32 == '/' as i32
        && is_drive_path(path_ptr.offset(1 as isize)) != 0
    {
        /* Skip past the '/' in front of the drive path. */
        path_ptr = path_ptr.offset(1);
    }

    while path_ptr
        < (*uri)
            .canon_uri
            .offset((*uri).path_start as isize)
            .offset((*uri).path_len as isize) as *const WCHAR
    {
        let mut do_default_action: BOOL = (TRUE) as BOOL;

        if *path_ptr as i32 == '%' as i32 {
            let decoded: WCHAR = decode_pct_val(path_ptr) as WCHAR;
            if decoded != 0 {
                *ptr = decoded;
                path_ptr = path_ptr.offset(2 as isize);
                do_default_action = (FALSE) as BOOL;
            }
        } else if *path_ptr as i32 == '/' as i32 {
            *ptr = '\\' as i32 as WCHAR;
            do_default_action = (FALSE) as BOOL;
        }

        if do_default_action != 0 {
            *ptr = *path_ptr;
        }

        path_ptr = path_ptr.offset(1);
        ptr = ptr.offset(1);
    }

    *ptr = 0 as WCHAR;

    *result_len = ptr.offset_from(core::ptr::addr_of_mut!(buffer) as *mut WCHAR) as core::ffi::c_longlong as DWORD;
    if (*result_len).wrapping_add(1) > output_len {
        return STRSAFE_E_INSUFFICIENT_BUFFER;
    }

    memcpy(
        output as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(buffer) as *mut WCHAR as *const core::ffi::c_void,
        ((*result_len).wrapping_add(1) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    return S_OK;
}

unsafe extern "C" fn parse_url_from_path(
    uri: *mut IUri,
    output: LPWSTR,
    output_len: DWORD,
    result_len: *mut DWORD,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut received: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut len: DWORD = 0;

    hr = IUri_GetPropertyLength(uri, Uri_PROPERTY_ABSOLUTE_URI, core::ptr::addr_of_mut!(len), 0);
    if hr < 0 {
        *result_len = 0;
        return hr;
    }

    *result_len = len;
    if len.wrapping_add(1) > output_len {
        return STRSAFE_E_INSUFFICIENT_BUFFER;
    }

    hr = IUri_GetAbsoluteUri(uri, core::ptr::addr_of_mut!(received));
    if hr < 0 {
        *result_len = 0;
        return hr;
    }

    memcpy(
        output as *mut core::ffi::c_void,
        received as *const core::ffi::c_void,
        (len.wrapping_add(1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    SysFreeString(received);

    return S_OK;
}

unsafe extern "C" fn parse_schema(uri: *mut IUri, output: LPWSTR, output_len: DWORD, result_len: *mut DWORD) -> HRESULT {
    let mut hr: HRESULT;
    let mut len: DWORD = core::mem::zeroed();
    let mut received: BSTR = core::ptr::null_mut();

    hr = IUri_GetPropertyLength(uri, Uri_PROPERTY_SCHEME_NAME, core::ptr::addr_of_mut!(len), 0 as DWORD);
    if hr < 0 as HRESULT {
        *result_len = 0 as DWORD;
        return hr;
    }

    *result_len = len;
    if len.wrapping_add(1 as DWORD) > output_len {
        return STRSAFE_E_INSUFFICIENT_BUFFER as HRESULT;
    }

    hr = IUri_GetSchemeName(uri, core::ptr::addr_of_mut!(received));
    if hr < 0 as HRESULT {
        *result_len = 0 as DWORD;
        return hr;
    }

    memcpy(
        output as *mut core::ffi::c_void,
        received as *const core::ffi::c_void,
        ((len.wrapping_add(1 as DWORD)) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    SysFreeString(received);

    return S_OK as HRESULT;
}

unsafe extern "C" fn parse_site(uri: *mut IUri, output: LPWSTR, output_len: DWORD, result_len: *mut DWORD) -> HRESULT {
    let mut hr: HRESULT;
    let mut len: DWORD = 0;
    let mut received: BSTR = core::ptr::null_mut();

    hr = IUri_GetPropertyLength(uri, Uri_PROPERTY_HOST, core::ptr::addr_of_mut!(len), 0);
    if hr < 0 {
        *result_len = 0;
        return hr;
    }

    *result_len = len;
    if len.wrapping_add(1) > output_len {
        return STRSAFE_E_INSUFFICIENT_BUFFER;
    }

    hr = IUri_GetHost(uri, core::ptr::addr_of_mut!(received));
    if hr < 0 {
        *result_len = 0;
        return hr;
    }

    memcpy(
        output as *mut core::ffi::c_void,
        received as *const core::ffi::c_void,
        (len.wrapping_add(1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    SysFreeString(received);

    return S_OK;
}

unsafe extern "C" fn parse_domain(uri: *mut IUri, output: LPWSTR, output_len: DWORD, result_len: *mut DWORD) -> HRESULT {
    let mut hr: HRESULT;
    let mut len: DWORD = 0;
    let mut received: BSTR = core::ptr::null_mut();

    hr = IUri_GetPropertyLength(uri, Uri_PROPERTY_DOMAIN, core::ptr::addr_of_mut!(len), 0);
    if hr < 0 {
        *result_len = 0;
        return hr;
    }

    *result_len = len;
    if len.wrapping_add(1) > output_len {
        return STRSAFE_E_INSUFFICIENT_BUFFER;
    }

    hr = IUri_GetDomain(uri, core::ptr::addr_of_mut!(received));
    if hr < 0 {
        *result_len = 0;
        return hr;
    }

    memcpy(
        output as *mut core::ffi::c_void,
        received as *const core::ffi::c_void,
        (len.wrapping_add(1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    SysFreeString(received);

    return S_OK;
}

unsafe extern "C" fn parse_anchor(
    mut uri: *mut IUri,
    mut output: LPWSTR,
    mut output_len: DWORD,
    mut result_len: *mut DWORD,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut len: DWORD = core::mem::zeroed();
    let mut received: BSTR = core::ptr::null_mut();
    hr = IUri_GetPropertyLength(uri, Uri_PROPERTY_FRAGMENT, core::ptr::addr_of_mut!(len), 0);
    if hr < 0 {
        *result_len = 0;
        return hr;
    }

    *result_len = len;
    if len.wrapping_add(1) > output_len {
        return STRSAFE_E_INSUFFICIENT_BUFFER;
    }

    hr = IUri_GetFragment(uri, core::ptr::addr_of_mut!(received));
    if hr < 0 {
        *result_len = 0;
        return hr;
    }

    memcpy(
        output as *mut core::ffi::c_void,
        received as *const core::ffi::c_void,
        (len.wrapping_add(1) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    SysFreeString(received);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoInternetParseIUri(
    pIUri: *mut IUri,
    ParseAction: PARSEACTION,
    dwFlags: DWORD,
    pwzResult: LPWSTR,
    cchResult: DWORD,
    pcchResult: *mut DWORD,
    dwReserved: DWORD_PTR,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut uri: *mut Uri = ::core::ptr::null_mut::<Uri>();
    let mut info: *mut IInternetProtocolInfo = ::core::ptr::null_mut::<IInternetProtocolInfo>();
    WINE_TRACE!("(%p %d %lx %p %ld %p %Ix)\n", pIUri, ParseAction as ::core::ffi::c_uint, dwFlags, pwzResult, cchResult, pcchResult, dwReserved);

    if pcchResult.is_null() {
        return E_POINTER;
    }

    if pwzResult.is_null() || pIUri.is_null() {
        *pcchResult = 0;
        return E_INVALIDARG;
    }

    uri = get_uri_obj(pIUri);
    if uri.is_null() {
        *pcchResult = 0;
        WINE_FIXME!("(%p %d %lx %p %ld %p %Ix) Unknown IUri's not supported for this action.\n", pIUri, ParseAction as ::core::ffi::c_uint, dwFlags, pwzResult, cchResult, pcchResult, dwReserved);
        return E_NOTIMPL;
    }

    info = get_protocol_info((*uri).canon_uri as LPCWSTR);
    if !info.is_null() {
        hr = IInternetProtocolInfo_ParseUrl(
            info,
            (*uri).canon_uri as LPCWSTR,
            ParseAction,
            dwFlags,
            pwzResult,
            cchResult,
            pcchResult,
            0,
        );
        IInternetProtocolInfo_Release(info);
        if hr >= 0 {
            return hr;
        }
    }

    match ParseAction as ::core::ffi::c_uint {
        PARSE_CANONICALIZE => {
            hr = parse_canonicalize(uri, dwFlags, pwzResult, cchResult, pcchResult);
        }
        PARSE_FRIENDLY => {
            hr = parse_friendly(pIUri, pwzResult, cchResult, pcchResult);
        }
        PARSE_ROOTDOCUMENT => {
            hr = parse_rootdocument(uri, pwzResult, cchResult, pcchResult);
        }
        PARSE_DOCUMENT => {
            hr = parse_document(uri, pwzResult, cchResult, pcchResult);
        }
        PARSE_PATH_FROM_URL => {
            hr = parse_path_from_url(uri, pwzResult, cchResult, pcchResult);
        }
        PARSE_URL_FROM_PATH => {
            hr = parse_url_from_path(pIUri, pwzResult, cchResult, pcchResult);
        }
        PARSE_SCHEMA => {
            hr = parse_schema(pIUri, pwzResult, cchResult, pcchResult);
        }
        PARSE_SITE => {
            hr = parse_site(pIUri, pwzResult, cchResult, pcchResult);
        }
        PARSE_DOMAIN => {
            hr = parse_domain(pIUri, pwzResult, cchResult, pcchResult);
        }
        PARSE_LOCATION | PARSE_ANCHOR => {
            hr = parse_anchor(pIUri, pwzResult, cchResult, pcchResult);
        }
        PARSE_SECURITY_URL | PARSE_MIME | PARSE_SERVER | PARSE_SECURITY_DOMAIN => {
            *pcchResult = 0;
            hr = E_FAIL;
        }
        _ => {
            *pcchResult = 0;
            hr = E_NOTIMPL;
            WINE_FIXME!("(%p %d %lx %p %ld %p %Ix) Partial stub.\n", pIUri, ParseAction as ::core::ffi::c_uint, dwFlags, pwzResult, cchResult, pcchResult, dwReserved);
        }
    }

    return hr;
}

// COM vtable tables — generated from uri.c by vtbl_gen.py
/// uri.c:4709 `static const IUriVtbl UriVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static UriVtbl: IUriVtbl = IUriVtbl {
    QueryInterface: Some(Uri_QueryInterface),
    AddRef: Some(Uri_AddRef),
    Release: Some(Uri_Release),
    GetPropertyBSTR: Some(Uri_GetPropertyBSTR),
    GetPropertyLength: Some(Uri_GetPropertyLength),
    GetPropertyDWORD: Some(Uri_GetPropertyDWORD),
    HasProperty: Some(Uri_HasProperty),
    GetAbsoluteUri: Some(Uri_GetAbsoluteUri),
    GetAuthority: Some(Uri_GetAuthority),
    GetDisplayUri: Some(Uri_GetDisplayUri),
    GetDomain: Some(Uri_GetDomain),
    GetExtension: Some(Uri_GetExtension),
    GetFragment: Some(Uri_GetFragment),
    GetHost: Some(Uri_GetHost),
    GetPassword: Some(Uri_GetPassword),
    GetPath: Some(Uri_GetPath),
    GetPathAndQuery: Some(Uri_GetPathAndQuery),
    GetQuery: Some(Uri_GetQuery),
    GetRawUri: Some(Uri_GetRawUri),
    GetSchemeName: Some(Uri_GetSchemeName),
    GetUserInfo: Some(Uri_GetUserInfo),
    GetUserName: Some(Uri_GetUserName),
    GetHostType: Some(Uri_GetHostType),
    GetPort: Some(Uri_GetPort),
    GetScheme: Some(Uri_GetScheme),
    GetZone: Some(Uri_GetZone),
    GetProperties: Some(Uri_GetProperties),
    IsEqual: Some(Uri_IsEqual),
};

/// uri.c:4801 `static const IUriBuilderFactoryVtbl UriBuilderFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static UriBuilderFactoryVtbl: IUriBuilderFactoryVtbl = IUriBuilderFactoryVtbl {
    QueryInterface: Some(UriBuilderFactory_QueryInterface),
    AddRef: Some(UriBuilderFactory_AddRef),
    Release: Some(UriBuilderFactory_Release),
    CreateIUriBuilder: Some(UriBuilderFactory_CreateIUriBuilder),
    CreateInitializedIUriBuilder: Some(UriBuilderFactory_CreateInitializedIUriBuilder),
};

/// uri.c:5091 `static const IPersistStreamVtbl PersistStreamVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PersistStreamVtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(PersistStream_QueryInterface),
    AddRef: Some(PersistStream_AddRef),
    Release: Some(PersistStream_Release),
    GetClassID: Some(PersistStream_GetClassID),
    IsDirty: Some(PersistStream_IsDirty),
    Load: Some(PersistStream_Load),
    Save: Some(PersistStream_Save),
    GetSizeMax: Some(PersistStream_GetSizeMax),
};

// objidl.h IMarshal_GetMarshalSizeMax: the COM call through the vtable.
#[inline]
pub unsafe fn IMarshal_GetMarshalSizeMax(This: *mut IMarshal, riid: *const IID, pv: *mut c_void, dwDestContext: DWORD, pvDestContext: *mut c_void, mshlflags: DWORD, pSize: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetMarshalSizeMax.unwrap_unchecked())(This, riid, pv, dwDestContext, pvDestContext, mshlflags, pSize) }

/// uri.c:5326 `static const IMarshalVtbl MarshalVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static MarshalVtbl: IMarshalVtbl = IMarshalVtbl {
    QueryInterface: Some(Marshal_QueryInterface),
    AddRef: Some(Marshal_AddRef),
    Release: Some(Marshal_Release),
    GetUnmarshalClass: Some(Marshal_GetUnmarshalClass),
    GetMarshalSizeMax: Some(Marshal_GetMarshalSizeMax),
    MarshalInterface: Some(Marshal_MarshalInterface),
    UnmarshalInterface: Some(Marshal_UnmarshalInterface),
    ReleaseMarshalData: Some(Marshal_ReleaseMarshalData),
    DisconnectObject: Some(Marshal_DisconnectObject),
};

/// uri.c:6003 `static const IUriBuilderVtbl UriBuilderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static UriBuilderVtbl: IUriBuilderVtbl = IUriBuilderVtbl {
    QueryInterface: Some(UriBuilder_QueryInterface),
    AddRef: Some(UriBuilder_AddRef),
    Release: Some(UriBuilder_Release),
    CreateUriSimple: Some(UriBuilder_CreateUriSimple),
    CreateUri: Some(UriBuilder_CreateUri),
    CreateUriWithFlags: Some(UriBuilder_CreateUriWithFlags),
    GetIUri: Some(UriBuilder_GetIUri),
    SetIUri: Some(UriBuilder_SetIUri),
    GetFragment: Some(UriBuilder_GetFragment),
    GetHost: Some(UriBuilder_GetHost),
    GetPassword: Some(UriBuilder_GetPassword),
    GetPath: Some(UriBuilder_GetPath),
    GetPort: Some(UriBuilder_GetPort),
    GetQuery: Some(UriBuilder_GetQuery),
    GetSchemeName: Some(UriBuilder_GetSchemeName),
    GetUserName: Some(UriBuilder_GetUserName),
    SetFragment: Some(UriBuilder_SetFragment),
    SetHost: Some(UriBuilder_SetHost),
    SetPassword: Some(UriBuilder_SetPassword),
    SetPath: Some(UriBuilder_SetPath),
    SetPort: Some(UriBuilder_SetPort),
    SetQuery: Some(UriBuilder_SetQuery),
    SetSchemeName: Some(UriBuilder_SetSchemeName),
    SetUserName: Some(UriBuilder_SetUserName),
    RemoveProperties: Some(UriBuilder_RemoveProperties),
    HasBeenModified: Some(UriBuilder_HasBeenModified),
};
