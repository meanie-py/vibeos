use crate::hhctrl::content::ActivateContentTopic;
use crate::hhctrl::chm::CloseCHM;
use crate::hhctrl::chm::GetDocumentTitle;
use crate::hhctrl::content::InitContent;
use crate::hhctrl::chm::LoadWinTypeFromCHM;
use crate::hhctrl::chm::OpenCHM;
use crate::hhctrl::content::ReleaseContent;
use crate::hhctrl::chm::SetChmPath;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static TOOLBARCLASSNAMEW: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"T\0o\0o\0l\0b\0a\0r\0W\0i\0n\0d\0o\0w\x003\x002\0\0\0",
    )
};

pub static WC_LISTVIEWW: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"S\0y\0s\0L\0i\0s\0t\0V\0i\0e\0w\x003\x002\0\0\0",
    )
};

pub static WC_TREEVIEWW: [::core::ffi::c_ushort; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_ushort; 14]>(
        *b"S\0y\0s\0T\0r\0e\0e\0V\0i\0e\0w\x003\x002\0\0\0",
    )
};

pub static WC_TABCONTROLW: [::core::ffi::c_ushort; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_ushort; 16]>(
        *b"S\0y\0s\0T\0a\0b\0C\0o\0n\0t\0r\0o\0l\x003\x002\0\0\0",
    )
};

pub static WC_EDITW: [::core::ffi::c_ushort; 5] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(*b"E\0d\0i\0t\0\0\0") };

#[no_mangle]
pub static mut window_list: list = unsafe {
    list {
        next: &raw const window_list as *mut list,
        prev: &raw const window_list as *mut list,
    }
};

static mut szEmpty: [WCHAR; 1] = [0 as ::core::ffi::c_int as WCHAR];

static mut html_encoded_symbols: [html_encoded_symbol; 100] = [
    html_encoded_symbol {
        html_code: b"AElig\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc6 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Aacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc1 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Acirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc2 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Agrave\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc0 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Aring\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc5 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Atilde\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc3 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Auml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc4 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Ccedil\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc7 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ETH\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd0 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Eacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc9 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Ecirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xca as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Egrave\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xc8 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Euml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xcb as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Iacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xcd as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Icirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xce as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Igrave\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xcc as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Iuml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xcf as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Ntilde\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd1 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Oacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd3 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Ocirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd4 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Ograve\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd2 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Oslash\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd8 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Otilde\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd5 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Ouml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd6 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"THORN\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xde as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Uacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xda as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Ucirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xdb as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Ugrave\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd9 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Uuml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xdc as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"Yacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xdd as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"aacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe1 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"acirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe2 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"acute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb4 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"aelig\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe6 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"agrave\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe0 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"amp\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: '&' as i32 as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"aring\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe5 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"atilde\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe3 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"auml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe4 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"brvbar\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xa6 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ccedil\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe7 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"cedil\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb8 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"cent\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xa2 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"copy\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xa9 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"curren\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xa4 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"deg\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb0 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"divide\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf7 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"eacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe9 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ecirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xea as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"egrave\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xe8 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"eth\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf0 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"euml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xeb as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"frac12\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xbd as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"frac14\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xbc as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"frac34\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xbe as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"gt\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: '>' as i32 as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"iacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xed as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"icirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xee as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"iexcl\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xa1 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"igrave\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xec as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"iquest\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xbf as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"iuml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xef as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"laquo\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xab as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"lt\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: '<' as i32 as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"macr\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xaf as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"micro\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb5 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"middot\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb7 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"nbsp\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: ' ' as i32 as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"not\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xac as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ntilde\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf1 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"oacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf3 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ocirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf4 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ograve\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf2 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ordf\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xaa as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ordm\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xba as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"oslash\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf8 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"otilde\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf5 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ouml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf6 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"para\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb6 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"plusmn\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb1 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"pound\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xa3 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"quot\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: '"' as i32 as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"raquo\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xbb as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"reg\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xae as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"sect\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xa7 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"shy\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xad as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"sup1\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb9 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"sup2\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb2 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"sup3\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xb3 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"szlig\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xdf as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"thorn\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xfe as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"times\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xd7 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"uacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xfa as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ucirc\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xfb as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"ugrave\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xf9 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"uml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xa8 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"uuml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xfc as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"yacute\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xfd as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"yen\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xa5 as ::core::ffi::c_int as ::core::ffi::c_char,
    },
    html_encoded_symbol {
        html_code: b"yuml\0" as *const u8 as *const ::core::ffi::c_char,
        ansi_symbol: 0xff as ::core::ffi::c_int as ::core::ffi::c_char,
    },
];

static mut szSizeBarClass: [WCHAR; 11] = [
    'H' as i32 as WCHAR,
    'H' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'B' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut szChildClass: [WCHAR; 9] = [
    'H' as i32 as WCHAR,
    'H' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub const WINTYPE_DEFAULT_X: i32 = 280;
pub const WINTYPE_DEFAULT_Y: i32 = 100;
pub const WINTYPE_DEFAULT_WIDTH: i32 = 740;
pub const WINTYPE_DEFAULT_HEIGHT: i32 = 640;
pub const WINTYPE_DEFAULT_NAVWIDTH: i32 = 250;
pub const TAB_TOP_PADDING: i32 = 8;
pub const TAB_RIGHT_PADDING: i32 = 4;
pub const TAB_MARGIN: i32 = 8;
pub const EDIT_HEIGHT: i32 = 20;
pub const SIZEBAR_WIDTH: i32 = 4;
pub const ICON_SIZE: i32 = 20;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct html_encoded_symbol {
    pub html_code: *const i8,
    pub ansi_symbol: i8,
}

unsafe extern "C" fn navigation_visible(info: *mut HHInfo) -> BOOL {
    return (((*info).WinType.fsWinProperties & HHWIN_PROP_TRI_PANE) != 0 && (*info).WinType.fNotExpanded == 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn HH_LoadString(dwID: DWORD) -> LPWSTR {
    let mut string: LPWSTR = core::ptr::null_mut();
    let mut stringresource: LPCWSTR = core::ptr::null();
    let mut iSize: ::core::ffi::c_int;

    iSize = LoadStringW(
        hhctrl_hinstance,
        dwID as UINT,
        core::ptr::addr_of_mut!(stringresource) as LPWSTR,
        0 as ::core::ffi::c_int,
    );

    string = malloc(
        ((iSize + 2) as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
    ) as LPWSTR; /* some strings (tab text) needs double-null termination */
    memcpy(
        string as *mut ::core::ffi::c_void,
        stringresource as *const ::core::ffi::c_void,
        (iSize as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    *string.offset(iSize as isize) = 0 as WCHAR;

    return string;
}

unsafe extern "C" fn navigate_url(info: *mut HHInfo, surl: LPCWSTR) -> HRESULT {
    let mut url: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    TRACE!("%s\n", debugstr_w(surl as *const WCHAR));

    (*core::ptr::addr_of_mut!(url)).n1.n2.vt = VT_BSTR as VARTYPE;
    (*core::ptr::addr_of_mut!(url)).n1.n2.n3.bstrVal = SysAllocString(surl as *const OLECHAR);

    hres = IWebBrowser2_Navigate2(
        (*(*info).web_browser).web_browser,
        core::ptr::addr_of_mut!(url),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    VariantClear(core::ptr::addr_of_mut!(url));

    if hres < 0 {
        TRACE!("Navigation failed: %08lx\n", hres);
    }

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn NavigateToUrl(info: *mut HHInfo, surl: LPCWSTR) -> BOOL {
    let mut chm_path: ChmPath = ChmPath {
        chm_file: core::ptr::null_mut(),
        chm_index: core::ptr::null_mut(),
    };
    let mut ret: BOOL = 0;
    let mut hres: HRESULT = 0;
    static url_indicator: [u16; 4] = [0x003Au16, 0x002F, 0x002F, 0x0000];

    if !wcsstr(surl as *const WCHAR, core::ptr::addr_of!(url_indicator) as *const WCHAR).is_null() {
        hres = navigate_url(info, surl);
        if hres >= 0 {
            return (TRUE) as BOOL;
        }
    }

    SetChmPath(
        core::ptr::addr_of_mut!(chm_path),
        (*(*info).pCHMInfo).szFile as LPCWSTR,
        surl,
    );
    ret = NavigateToChm(
        info,
        chm_path.chm_file as LPCWSTR,
        chm_path.chm_index as LPCWSTR,
    );

    free(chm_path.chm_file as *mut core::ffi::c_void);
    free(chm_path.chm_index as *mut core::ffi::c_void);

    return ret;
}

unsafe extern "C" fn AppendFullPathURL(file: LPCWSTR, buf: LPWSTR, index: LPCWSTR) -> BOOL {
    static url_format: [WCHAR; 23] = [
    0x006Du16, 0x006B, 0x003A, 0x0040, 0x004D, 0x0053, 0x0049, 0x0054, 0x0053, 0x0074,
    0x006F, 0x0072, 0x0065, 0x003A, 0x0025, 0x0073, 0x003A, 0x003A, 0x0025, 0x0073,
    0x0025, 0x0073, 0x0000,
];
    static slash: [WCHAR; 2] = [0x002Fu16, 0x0000];
    static empty: [WCHAR; 1] = [0];
    let mut full_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    TRACE!(
        "%s %p %s\n",
        debugstr_w(file as *const WCHAR),
        buf,
        debugstr_w(index as *const WCHAR)
    );

    if GetFullPathNameW(
        file,
        ARRAY_SIZE!(full_path) as DWORD,
        core::ptr::addr_of_mut!(full_path) as LPWSTR,
        core::ptr::null_mut(),
    ) == 0
    {
        WARN!("GetFullPathName failed: %lu\n", GetLastError());
        return (FALSE) as BOOL;
    }

    wsprintfW(
        buf,
        url_format.as_ptr(),
        full_path.as_mut_ptr(),
        if index.is_null() || *index.offset(0 as isize) == '/' as WCHAR {
            empty.as_ptr()
        } else {
            slash.as_ptr()
        },
        index,
    );
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn NavigateToChm(info: *mut HHInfo, file: LPCWSTR, index: LPCWSTR) -> BOOL {
    let mut buf: [WCHAR; (INTERNET_MAX_URL_LENGTH) as _] = [0; (INTERNET_MAX_URL_LENGTH) as _];

    if (*info).web_browser.is_null() || AppendFullPathURL(file, core::ptr::addr_of_mut!(buf) as LPWSTR, index) == 0 {
        return (FALSE) as BOOL;
    }

    return (navigate_url(info, core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR) >= 0) as BOOL;
}

unsafe extern "C" fn DoSync(info: *mut HHInfo) {
    let mut buf: [WCHAR; (INTERNET_MAX_URL_LENGTH) as _] = [0; (INTERNET_MAX_URL_LENGTH) as _];
    let mut hres: HRESULT;
    let mut url: BSTR = core::ptr::null_mut();

    hres = IWebBrowser2_get_LocationURL((*(*info).web_browser).web_browser, core::ptr::addr_of_mut!(url));

    if hres < 0 {
        WARN!("get_LocationURL failed: %08lx\n", hres);
        return;
    }

    /* If we're not currently viewing a page in the active .chm file, abort */
    if (AppendFullPathURL((*info).WinType.pszFile, core::ptr::addr_of_mut!(buf) as LPWSTR, core::ptr::null()) == 0)
        || (lstrlenW(core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR)
            > lstrlenW(url as LPCWSTR))
    {
        SysFreeString(url);
        return;
    }

    if lstrcmpiW(core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR, url as LPCWSTR) > 0 {
        static mut delimW: [WCHAR; 4] = [0x003Au16, 0x003A, 0x002F, 0x0000];
        let mut index: *const WCHAR = core::ptr::null::<WCHAR>();

        index = wcsstr(url as *const wchar_t, core::ptr::addr_of!(delimW) as *const wchar_t);

        if !index.is_null() {
            ActivateContentTopic(
                (*info).tabs[TAB_CONTENTS as usize].hwnd,
                index.offset(3 as isize),
                (*info).content,
            ); /* skip over ::/ */
        }
    }

    SysFreeString(url);
}

unsafe extern "C" fn SB_OnPaint(hWnd: HWND) {
    let mut ps: PAINTSTRUCT = core::mem::zeroed();
    let mut hdc: HDC;
    let mut rc: RECT = core::mem::zeroed();

    hdc = BeginPaint(hWnd, core::ptr::addr_of_mut!(ps));

    GetClientRect(hWnd, core::ptr::addr_of_mut!(rc));

    /* dark frame */
    rc.right += 1;
    rc.bottom -= 1;
    FrameRect(
        hdc,
        core::ptr::addr_of_mut!(rc) as *const RECT,
        GetStockObject((GRAY_BRUSH as i32)) as HBRUSH,
    );

    /* white highlight */
    SelectObject(hdc, GetStockObject((WHITE_PEN as i32)));
    MoveToEx(hdc, rc.right, 1, core::ptr::null_mut());
    LineTo(hdc, 1, 1);
    LineTo(hdc, 1, rc.bottom - 1);

    MoveToEx(hdc, 0, rc.bottom, core::ptr::null_mut());
    LineTo(hdc, rc.right, rc.bottom);

    EndPaint(hWnd, core::ptr::addr_of_mut!(ps));
}

unsafe extern "C" fn SB_OnLButtonDown(hWnd: HWND, wParam: WPARAM, lParam: LPARAM) {
    SetCapture(hWnd);
}

unsafe extern "C" fn SB_OnLButtonUp(hWnd: HWND, wParam: WPARAM, lParam: LPARAM) {
    let pHHInfo: *mut HHInfo = GetWindowLongPtrW(hWnd, 0) as *mut HHInfo;
    let mut pt: POINT = POINT { x: 0, y: 0 };

    pt.x = LOWORD!(lParam) as i16 as i32;
    pt.y = HIWORD!(lParam) as i16 as i32;

    /* update the window sizes */
    (*pHHInfo).WinType.iNavWidth += pt.x;
    Help_OnSize(hWnd);

    ReleaseCapture();
}

unsafe extern "C" fn SB_OnMouseMove(mut hWnd: HWND, mut wParam: WPARAM, mut lParam: LPARAM) {
    /* ignore WM_MOUSEMOVE if not dragging the SizeBar */
    if (wParam & (MK_LBUTTON as WPARAM)) == 0 {
        return;
    }
}

unsafe extern "system" fn SizeBar_WndProc(hWnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    match message {
        WM_LBUTTONDOWN => {
            SB_OnLButtonDown(hWnd, wParam, lParam);
        }
        WM_LBUTTONUP => {
            SB_OnLButtonUp(hWnd, wParam, lParam);
        }
        WM_MOUSEMOVE => {
            SB_OnMouseMove(hWnd, wParam, lParam);
        }
        WM_PAINT => {
            SB_OnPaint(hWnd);
        }
        _ => {
            return DefWindowProcW(hWnd, message, wParam, lParam);
        }
    }

    return 0;
}

unsafe extern "C" fn HH_RegisterSizeBarClass(pHHInfo: *mut HHInfo) {
    let mut wcex: WNDCLASSEXW = core::mem::zeroed();

    wcex.cbSize = core::mem::size_of::<WNDCLASSEXW>() as UINT;
    wcex.style = 0 as UINT;
    wcex.lpfnWndProc =
        Some(SizeBar_WndProc);
    wcex.cbClsExtra = 0 as core::ffi::c_int;
    wcex.cbWndExtra = core::mem::size_of::<LONG_PTR>() as core::ffi::c_int;
    wcex.hInstance = hhctrl_hinstance;
    wcex.hIcon = LoadIconW(
        core::ptr::null_mut(),
        IDI_APPLICATION as LPCWSTR,
    );
    wcex.hCursor = LoadCursorW(
        core::ptr::null_mut(),
        IDC_SIZEWE as LPCWSTR,
    );
    wcex.hbrBackground = (COLOR_MENU + 1) as HBRUSH;
    wcex.lpszMenuName = core::ptr::null();
    wcex.lpszClassName = core::ptr::addr_of!(szSizeBarClass) as *const WCHAR as LPCWSTR;
    wcex.hIconSm = LoadIconW(
        core::ptr::null_mut(),
        IDI_APPLICATION as LPCWSTR,
    );

    RegisterClassExW(core::ptr::addr_of_mut!(wcex));
}

unsafe extern "C" fn SB_GetSizeBarRect(info: *mut HHInfo, rc: *mut RECT) {
    let mut rectWND: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut rectTB: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut rectNP: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

    GetClientRect((*info).WinType.hwndHelp, core::ptr::addr_of_mut!(rectWND));
    GetClientRect((*info).WinType.hwndToolBar, core::ptr::addr_of_mut!(rectTB));
    GetClientRect((*info).WinType.hwndNavigation, core::ptr::addr_of_mut!(rectNP));

    SetRect(
        rc,
        rectNP.right,
        rectTB.bottom,
        SIZEBAR_WIDTH,
        rectWND.bottom - rectTB.bottom,
    );
}

unsafe extern "C" fn HH_AddSizeBar(mut pHHInfo: *mut HHInfo) -> BOOL {
    let mut hWnd: HWND = core::ptr::null_mut();
    let mut hwndParent: HWND = (*pHHInfo).WinType.hwndHelp;
    let mut dwStyles: DWORD = (WS_CHILDWINDOW | WS_OVERLAPPED) as DWORD;
    let mut dwExStyles: DWORD = (WS_EX_LEFT | WS_EX_LTRREADING | WS_EX_RIGHTSCROLLBAR) as DWORD;
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if navigation_visible(pHHInfo) != 0 {
        dwStyles |= WS_VISIBLE as DWORD;
    }
    SB_GetSizeBarRect(pHHInfo, core::ptr::addr_of_mut!(rc));
    hWnd = CreateWindowExW(
        dwExStyles,
        core::ptr::addr_of!(szSizeBarClass) as LPCWSTR,
        core::ptr::addr_of!(szEmpty) as LPCWSTR,
        dwStyles,
        rc.left,
        rc.top,
        rc.right,
        rc.bottom,
        hwndParent,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hWnd.is_null() {
        return (FALSE) as BOOL;
    }
    /* store the pointer to the HH info struct */
    SetWindowLongPtrW(hWnd, 0, pHHInfo as LONG_PTR);
    (*pHHInfo).hwndSizeBar = hWnd;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn Child_OnPaint(hWnd: HWND) -> LRESULT {
    let mut ps: PAINTSTRUCT = core::mem::zeroed();
    let mut hdc: HDC = core::ptr::null_mut();
    let mut rc: RECT = core::mem::zeroed();

    hdc = BeginPaint(hWnd, core::ptr::addr_of_mut!(ps));

    /* Only paint the Navigation pane, identified by the fact
     * that it has a child window
     */
    if GetWindow(hWnd, GW_CHILD as UINT).is_null() == false {
        GetClientRect(hWnd, core::ptr::addr_of_mut!(rc));

        /* set the border color */
        SelectObject(hdc, GetStockObject((DC_PEN as UINT) as i32));
        SetDCPenColor(hdc, GetSysColor(COLOR_BTNSHADOW as core::ffi::c_int) as COLORREF);

        /* Draw the top border */
        LineTo(hdc, rc.right as core::ffi::c_int, 0 as core::ffi::c_int);

        SelectObject(hdc, GetStockObject((WHITE_PEN as UINT) as i32));
        MoveToEx(
            hdc,
            0 as core::ffi::c_int,
            1 as core::ffi::c_int,
            core::ptr::null_mut(),
        );
        LineTo(hdc, rc.right as core::ffi::c_int, 1 as core::ffi::c_int);
    }

    EndPaint(hWnd, core::ptr::addr_of_mut!(ps));

    return 0 as LRESULT;
}

unsafe extern "C" fn ResizeTabChild(info: *mut HHInfo, tab: ::core::ffi::c_int) {
    let hwnd: HWND = (*info).tabs[tab as usize].hwnd;
    let mut width: INT = 0;
    let mut height: INT = 0;
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut tabrc: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut cnt: DWORD = 0;

    GetClientRect((*info).WinType.hwndNavigation, core::ptr::addr_of_mut!(rect));
    SendMessageW(
        (*info).hwndTabCtrl,
        TCM_GETITEMRECT as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(tabrc) as LPARAM,
    );
    cnt = SendMessageW(
        (*info).hwndTabCtrl,
        TCM_GETROWCOUNT as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as DWORD;

    rect.left = TAB_MARGIN as LONG;
    rect.top = (TAB_TOP_PADDING as DWORD)
        .wrapping_add(cnt.wrapping_mul((tabrc.bottom - tabrc.top) as DWORD))
        .wrapping_add(TAB_MARGIN as DWORD) as LONG;
    rect.right -= (TAB_RIGHT_PADDING + TAB_MARGIN) as LONG;
    rect.bottom -= TAB_MARGIN as LONG;
    width = (rect.right - rect.left) as INT;
    height = (rect.bottom - rect.top) as INT;

    SetWindowPos(
        hwnd,
        core::ptr::null_mut(),
        rect.left as ::core::ffi::c_int,
        rect.top as ::core::ffi::c_int,
        width as ::core::ffi::c_int,
        height as ::core::ffi::c_int,
        (SWP_NOZORDER | SWP_NOACTIVATE) as UINT,
    );

    match (tab) as u32 {
        TAB_INDEX => {
            let scroll_width: ::core::ffi::c_int = GetSystemMetrics((SM_CXVSCROLL as i32));
            let border_width: ::core::ffi::c_int = GetSystemMetrics((SM_CXBORDER as i32));
            let edge_width: ::core::ffi::c_int = GetSystemMetrics((SM_CXEDGE as i32));

            /* Resize the tab widget column to perfectly fit the tab window and
             * leave sufficient space for the scroll widget.
             */
            SendMessageW(
                (*info).tabs[TAB_INDEX as usize].hwnd,
                LVM_SETCOLUMNWIDTH as UINT,
                0 as WPARAM,
                (width as ::core::ffi::c_int
                    - scroll_width
                    - 2 as ::core::ffi::c_int * border_width
                    - 2 as ::core::ffi::c_int * edge_width) as LPARAM,
            );
        }
        TAB_SEARCH => {
            let scroll_width_0: ::core::ffi::c_int = GetSystemMetrics((SM_CXVSCROLL as i32));
            let border_width_0: ::core::ffi::c_int = GetSystemMetrics((SM_CXBORDER as i32));
            let edge_width_0: ::core::ffi::c_int = GetSystemMetrics((SM_CXEDGE as i32));
            let mut top_pos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

            SetWindowPos(
                (*info).search.hwndEdit,
                core::ptr::null_mut(),
                0 as ::core::ffi::c_int,
                top_pos,
                width as ::core::ffi::c_int,
                EDIT_HEIGHT as ::core::ffi::c_int,
                (SWP_NOZORDER | SWP_NOACTIVATE) as UINT,
            );
            top_pos += EDIT_HEIGHT + TAB_MARGIN;
            SetWindowPos(
                (*info).search.hwndList,
                core::ptr::null_mut(),
                0 as ::core::ffi::c_int,
                top_pos,
                width as ::core::ffi::c_int,
                height as ::core::ffi::c_int - top_pos,
                (SWP_NOZORDER | SWP_NOACTIVATE) as UINT,
            );
            /* Resize the tab widget column to perfectly fit the tab window and
             * leave sufficient space for the scroll widget.
             */
            SendMessageW(
                (*info).search.hwndList,
                LVM_SETCOLUMNWIDTH as UINT,
                0 as WPARAM,
                (width as ::core::ffi::c_int
                    - scroll_width_0
                    - 2 as ::core::ffi::c_int * border_width_0
                    - 2 as ::core::ffi::c_int * edge_width_0) as LPARAM,
            );
        }
        _ => {}
    }
}

unsafe extern "C" fn Child_OnSize(hwnd: HWND) -> LRESULT {
    let mut info: *mut HHInfo = GetWindowLongPtrW(hwnd, 0 as ::core::ffi::c_int) as *mut HHInfo;
    let mut rect: RECT = core::mem::zeroed();

    if info.is_null() || hwnd != (*info).WinType.hwndNavigation {
        return 0 as LRESULT;
    }

    GetClientRect(hwnd, core::ptr::addr_of_mut!(rect));
    SetWindowPos(
        (*info).hwndTabCtrl,
        HWND_TOP,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        (rect.right - TAB_RIGHT_PADDING as LONG) as ::core::ffi::c_int,
        (rect.bottom - TAB_TOP_PADDING as LONG) as ::core::ffi::c_int,
        SWP_NOMOVE as UINT,
    );

    ResizeTabChild(info, TAB_CONTENTS as ::core::ffi::c_int);
    ResizeTabChild(info, TAB_INDEX as ::core::ffi::c_int);
    ResizeTabChild(info, TAB_SEARCH as ::core::ffi::c_int);
    return 0 as LRESULT;
}

unsafe extern "C" fn OnTabChange(hwnd: HWND) -> LRESULT {
    let info: *mut HHInfo = GetWindowLongPtrW(hwnd, 0 as ::core::ffi::c_int) as *mut HHInfo;
    let mut tab_id: ::core::ffi::c_int;
    let mut tab_index: ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int;

    TRACE!("%p\n", hwnd);

    if info.is_null() {
        return 0 as LRESULT;
    }

    if !(*info).tabs[(*info).current_tab as usize].hwnd.is_null() {
        ShowWindow((*info).tabs[(*info).current_tab as usize].hwnd, SW_HIDE as ::core::ffi::c_int);
    }

    tab_id = SendMessageW(
        (*info).hwndTabCtrl,
        TCM_GETCURSEL as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as ::core::ffi::c_int;
    /* convert the ID of the tab to an index in our tab list */
    tab_index = -(1 as ::core::ffi::c_int);
    i = 0 as ::core::ffi::c_int;
    while i < TAB_NUMTABS as ::core::ffi::c_int {
        if (*info).tabs[i as usize].id == tab_id as DWORD {
            tab_index = i;
            break;
        } else {
            i += 1;
        }
    }
    if tab_index == -(1 as ::core::ffi::c_int) {
        FIXME!("Tab ID %d does not correspond to a valid index in the tab list.\n", tab_id);
        return 0 as LRESULT;
    }
    (*info).current_tab = tab_index as DWORD;

    if !(*info).tabs[(*info).current_tab as usize].hwnd.is_null() {
        ShowWindow((*info).tabs[(*info).current_tab as usize].hwnd, SW_SHOW as ::core::ffi::c_int);
    }

    return 0 as LRESULT;
}

unsafe extern "C" fn OnTopicChange(info: *mut HHInfo, user_data: *mut ::core::ffi::c_void) -> LRESULT {
    let mut chmfile: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut name: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut local: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut citer: *mut ContentItem = core::ptr::null_mut::<ContentItem>();
    let mut siter: *mut SearchItem = core::ptr::null_mut::<SearchItem>();
    let mut iiter: *mut IndexItem = core::ptr::null_mut::<IndexItem>();

    if user_data.is_null() || info.is_null() {
        return 0 as LRESULT;
    }

    match (*info).current_tab {
        TAB_CONTENTS => {
            citer = user_data as *mut ContentItem;
            name = (*citer).name as LPCWSTR;
            local = (*citer).local as LPCWSTR;
            while !citer.is_null() {
                if !(*citer).merge.chm_file.is_null() {
                    chmfile = (*citer).merge.chm_file as LPCWSTR;
                    break;
                }
                citer = (*citer).parent as *mut ContentItem;
            }
        }
        TAB_INDEX => {
            iiter = user_data as *mut IndexItem;
            if (*iiter).nItems == 0 as ::core::ffi::c_int {
                FIXME!("No entries for this item!\n");
                return 0 as LRESULT;
            }
            if (*iiter).nItems > 1 as ::core::ffi::c_int {
                let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut lvi: LVITEMW = core::mem::zeroed();

                SendMessageW(
                    (*info).popup.hwndList,
                    LVM_DELETEALLITEMS as UINT,
                    0 as WPARAM,
                    0 as LPARAM,
                );
                i = 0 as ::core::ffi::c_int;
                while i < (*iiter).nItems {
                    let mut item: *mut IndexSubItem =
                        (*iiter).items.offset(i as isize) as *mut IndexSubItem;
                    let mut name_0: *mut WCHAR = (*iiter).keyword as *mut WCHAR;

                    if (*item).name.is_null() {
                        (*item).name =
                            GetDocumentTitle((*info).pCHMInfo, (*item).local as LPCWSTR) as LPWSTR;
                    }
                    if !(*item).name.is_null() {
                        name_0 = (*item).name as *mut WCHAR;
                    }

                    memset(
                        core::ptr::addr_of_mut!(lvi) as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        core::mem::size_of::<LVITEMW>(),
                    );
                    lvi.iItem = i;
                    lvi.mask = (LVIF_TEXT | LVIF_PARAM) as UINT;
                    lvi.cchTextMax =
                        lstrlenW(name_0 as LPCWSTR) + 1 as ::core::ffi::c_int;
                    lvi.pszText = name_0 as LPWSTR;
                    lvi.lParam = item as LPARAM;
                    SendMessageW(
                        (*info).popup.hwndList,
                        LVM_INSERTITEMW as UINT,
                        0 as WPARAM,
                        core::ptr::addr_of_mut!(lvi) as LPARAM,
                    );
                    i += 1;
                }
                ShowWindow((*info).popup.hwndPopup, SW_SHOW as ::core::ffi::c_int);
                return 0 as LRESULT;
            }
            name = (*(*iiter).items.offset(0 as isize)).name as LPCWSTR;
            local = (*(*iiter).items.offset(0 as isize)).local as LPCWSTR;
            chmfile = (*iiter).merge.chm_file as LPCWSTR;
        }
        TAB_SEARCH => {
            siter = user_data as *mut SearchItem;
            name = (*siter).filename as LPCWSTR;
            local = (*siter).filename as LPCWSTR;
            chmfile = (*(*info).pCHMInfo).szFile as LPCWSTR;
        }
        _ => {
            FIXME!("Unhandled operation for this tab!\n");
            return 0 as LRESULT;
        }
    }

    if chmfile.is_null() {
        FIXME!("No help file found for this item!\n");
        return 0 as LRESULT;
    }

    TRACE!(
        "name %s loal %s\n",
        debugstr_w(name as *const WCHAR),
        debugstr_w(local as *const WCHAR),
    );

    NavigateToChm(info, chmfile, local);
    return 0 as LRESULT;
}
unsafe extern "system" fn EditChild_WndProc(
    mut hWnd: HWND,
    mut message: UINT,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
) -> LRESULT {
    let mut editWndProc: WNDPROC = core::mem::transmute::<isize, WNDPROC>(
        GetWindowLongPtrW(hWnd, GWLP_USERDATA) as isize,
    );

    if message == WM_KEYUP as UINT && wParam == VK_RETURN as WPARAM {
        let mut nmhdr: NMHDR = NMHDR {
            hwndFrom: core::ptr::null_mut(),
            idFrom: 0,
            code: 0,
        };

        nmhdr.hwndFrom = hWnd;
        nmhdr.code = NM_RETURN as UINT;
        SendMessageW(
            GetParent(GetParent(hWnd)),
            WM_NOTIFY as UINT,
            wParam,
            core::ptr::addr_of_mut!(nmhdr) as LPARAM,
        );
    }
    return (editWndProc.unwrap_unchecked())(hWnd, message, wParam, lParam);
}

unsafe extern "system" fn Child_WndProc(hWnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => {
            return Child_OnPaint(hWnd);
        }
        WM_SIZE => {
            return Child_OnSize(hWnd);
        }
        WM_NOTIFY => {
            let mut info: *mut HHInfo =
                GetWindowLongPtrW(hWnd, 0) as *mut HHInfo;
            let mut nmhdr: *mut NMHDR = lParam as *mut NMHDR;

            match ((*nmhdr).code) as i32 {
                TCN_SELCHANGE => {
                    return OnTabChange(hWnd);
                }
                TVN_SELCHANGEDW => {
                    return OnTopicChange(
                        info,
                        (*(lParam as *mut NMTREEVIEWW)).itemNew.lParam as *mut ::core::ffi::c_void,
                    );
                }
                TVN_ITEMEXPANDINGW => {
                    let mut item: *mut TVITEMW =
                        core::ptr::addr_of_mut!((*(lParam as *mut NMTREEVIEWW)).itemNew);
                    let mut hwndTreeView: HWND =
                        (*info).tabs[TAB_CONTENTS as usize].hwnd;

                    (*item).mask = (TVIF_IMAGE | TVIF_SELECTEDIMAGE) as UINT;
                    if ((*item).state & (TVIS_EXPANDED as UINT)) != 0 {
                        (*item).iImage = (HHTV_FOLDER as i32);
                        (*item).iSelectedImage = (HHTV_FOLDER as i32);
                    } else {
                        (*item).iImage = (HHTV_OPENFOLDER as i32);
                        (*item).iSelectedImage = (HHTV_OPENFOLDER as i32);
                    }
                    SendMessageW(
                        hwndTreeView,
                        TVM_SETITEMW,
                        0,
                        item as LPARAM,
                    );
                    return 0;
                }
                _ if ((*nmhdr).code) as u32 == NM_DBLCLK => {
                    if info.is_null() {
                        return 0;
                    }
                    match (*info).current_tab {
                        TAB_INDEX => {
                            return OnTopicChange(
                                info,
                                (*(lParam as *mut NMITEMACTIVATE)).lParam as *mut ::core::ffi::c_void,
                            );
                        }
                        TAB_SEARCH => {
                            return OnTopicChange(
                                info,
                                (*(lParam as *mut NMITEMACTIVATE)).lParam as *mut ::core::ffi::c_void,
                            );
                        }
                        _ => {}
                    }
                }
                _ if ((*nmhdr).code) as u32 == NM_RETURN => {
                    if info.is_null() {
                        return 0;
                    }
                    match (*info).current_tab {
                        TAB_INDEX => {
                            let mut hwndList: HWND = (*info).tabs[TAB_INDEX as usize].hwnd;
                            let mut lvItem: LVITEMW = tagLVITEMW {
                                mask: 0,
                                iItem: 0,
                                iSubItem: 0,
                                state: 0,
                                stateMask: 0,
                                pszText: ::core::ptr::null_mut::<WCHAR>(),
                                cchTextMax: 0,
                                iImage: 0,
                                lParam: 0,
                                iIndent: 0,
                                iGroupId: 0,
                                cColumns: 0,
                                puColumns: ::core::ptr::null_mut::<::core::ffi::c_uint>(),
                            };

                            lvItem.iItem = SendMessageW(
                                hwndList,
                                LVM_GETSELECTIONMARK,
                                0,
                                0,
                            ) as ::core::ffi::c_int;
                            lvItem.mask = TVIF_PARAM;
                            SendMessageW(
                                hwndList,
                                LVM_GETITEMW,
                                0,
                                core::ptr::addr_of_mut!(lvItem) as LPARAM,
                            );
                            OnTopicChange(info, lvItem.lParam as *mut ::core::ffi::c_void);
                            return 0;
                        }
                        TAB_SEARCH => {
                            if (*nmhdr).hwndFrom == (*info).search.hwndEdit {
                                let mut needle: [::core::ffi::c_char; 100 as usize] =
                                    [0; 100 as usize];
                                let mut i: DWORD = 0;
                                let mut len: DWORD = 0;

                                len = GetWindowTextA(
                                    (*info).search.hwndEdit,
                                    core::ptr::addr_of_mut!(needle) as LPSTR,
                                    core::mem::size_of::<[::core::ffi::c_char; 100 as usize]>()
                                        as ::core::ffi::c_int,
                                ) as DWORD;
                                if len == 0 {
                                    return 0;
                                }
                                /* Convert the requested text for comparison later against the
                                 * lower case version of HTML file contents.
                                 */
                                i = 0 as DWORD;
                                while i < len {
                                    needle[i as usize] = tolower(
                                        needle[i as usize] as ::core::ffi::c_int,
                                    ) as ::core::ffi::c_char;
                                    i = i.wrapping_add(1);
                                }
                                InitSearch(
                                    info,
                                    core::ptr::addr_of_mut!(needle) as *mut ::core::ffi::c_char,
                                );
                                return 0;
                            } else if (*nmhdr).hwndFrom == (*info).search.hwndList {
                                let mut hwndList_0: HWND = (*info).search.hwndList;
                                let mut lvItem_0: LVITEMW = tagLVITEMW {
                                    mask: 0,
                                    iItem: 0,
                                    iSubItem: 0,
                                    state: 0,
                                    stateMask: 0,
                                    pszText: ::core::ptr::null_mut::<WCHAR>(),
                                    cchTextMax: 0,
                                    iImage: 0,
                                    lParam: 0,
                                    iIndent: 0,
                                    iGroupId: 0,
                                    cColumns: 0,
                                    puColumns: ::core::ptr::null_mut::<::core::ffi::c_uint>(),
                                };

                                lvItem_0.iItem = SendMessageW(
                                    hwndList_0,
                                    LVM_GETSELECTIONMARK,
                                    0,
                                    0,
                                ) as ::core::ffi::c_int;
                                lvItem_0.mask = TVIF_PARAM;
                                SendMessageW(
                                    hwndList_0,
                                    LVM_GETITEMW,
                                    0,
                                    core::ptr::addr_of_mut!(lvItem_0) as LPARAM,
                                );
                                OnTopicChange(
                                    info,
                                    lvItem_0.lParam as *mut ::core::ffi::c_void,
                                );
                                return 0;
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        _ => {
            return DefWindowProcW(hWnd, message, wParam, lParam);
        }
    }

    return 0;
}

unsafe extern "C" fn HH_RegisterChildWndClass(mut pHHInfo: *mut HHInfo) {
    let mut wcex: WNDCLASSEXW = core::mem::zeroed();
    wcex.cbSize = ::core::mem::size_of::<WNDCLASSEXW>() as UINT;
    wcex.style = 0 as UINT;
    wcex.lpfnWndProc =
        Some(Child_WndProc);
    wcex.cbClsExtra = 0 as ::core::ffi::c_int;
    wcex.cbWndExtra = ::core::mem::size_of::<LONG_PTR>() as ::core::ffi::c_int;
    wcex.hInstance = hhctrl_hinstance;
    wcex.hIcon = LoadIconW(
        ::core::ptr::null_mut::<HINSTANCE__>(),
        IDI_APPLICATION as LPCWSTR,
    );
    wcex.hCursor = LoadCursorW(
        ::core::ptr::null_mut::<HINSTANCE__>(),
        IDC_ARROW as LPCWSTR,
    );
    wcex.hbrBackground =
        (COLOR_BTNFACE + 1) as HBRUSH;
    wcex.lpszMenuName = ::core::ptr::null::<WCHAR>();
    wcex.lpszClassName = &raw const szChildClass as *const WCHAR as LPCWSTR;
    wcex.hIconSm = LoadIconW(
        ::core::ptr::null_mut::<HINSTANCE__>(),
        IDI_APPLICATION as LPCWSTR,
    );
    RegisterClassExW(&raw mut wcex);
}

unsafe extern "C" fn DisplayPopupMenu(mut info: *mut HHInfo) {
    let mut menu: HMENU = ::core::ptr::null_mut::<HMENU__>();
    let mut submenu: HMENU = ::core::ptr::null_mut::<HMENU__>();
    let mut button: TBBUTTONINFOW = TBBUTTONINFOW {
        cbSize: 0,
        dwMask: 0,
        idCommand: 0,
        iImage: 0,
        fsState: 0,
        fsStyle: 0,
        cx: 0,
        lParam: 0,
        pszText: ::core::ptr::null_mut::<WCHAR>(),
        cchText: 0,
    };
    let mut item: MENUITEMINFOW = tagMENUITEMINFOW {
        cbSize: 0,
        fMask: 0,
        fType: 0,
        fState: 0,
        wID: 0,
        hSubMenu: ::core::ptr::null_mut::<HMENU__>(),
        hbmpChecked: ::core::ptr::null_mut::<HBITMAP__>(),
        hbmpUnchecked: ::core::ptr::null_mut::<HBITMAP__>(),
        dwItemData: 0,
        dwTypeData: ::core::ptr::null_mut::<WCHAR>(),
        cch: 0,
        hbmpItem: ::core::ptr::null_mut::<HBITMAP__>(),
    };
    let mut coords: POINT = tagPOINT { x: 0, y: 0 };
    let mut rect: RECT = tagRECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut index: DWORD = 0;

    menu = LoadMenuW(
        hhctrl_hinstance,
        MAKEINTRESOURCEW!(MENU_POPUP as WORD as ULONG_PTR as LPWSTR as LPCWSTR),
    );

    if menu.is_null() {
        return;
    }

    submenu = GetSubMenu(menu, 0 as ::core::ffi::c_int);

    /* Update the Show/Hide menu item */
    item.cbSize = core::mem::size_of::<MENUITEMINFOW>() as UINT;
    item.fMask = (MIIM_FTYPE | MIIM_STATE | MIIM_STRING) as UINT;
    item.fType = MFT_STRING as UINT;
    item.fState = MF_ENABLED as UINT;

    if (*info).WinType.fNotExpanded != 0 {
        item.dwTypeData = HH_LoadString(IDS_SHOWTABS as DWORD);
    } else {
        item.dwTypeData = HH_LoadString(IDS_HIDETABS as DWORD);
    }

    SetMenuItemInfoW(
        submenu,
        IDTB_EXPAND as UINT,
        FALSE as BOOL,
        &raw mut item as LPCMENUITEMINFOW,
    );
    free(item.dwTypeData as *mut ::core::ffi::c_void);

    /* Find the index toolbar button */
    button.cbSize = core::mem::size_of::<TBBUTTONINFOW>() as UINT;
    button.dwMask = TBIF_COMMAND as DWORD;
    index = SendMessageW(
        (*info).WinType.hwndToolBar,
        TB_GETBUTTONINFOW as UINT,
        IDTB_OPTIONS as WPARAM,
        &raw mut button as LPARAM,
    ) as DWORD;

    if index == (-(1 as ::core::ffi::c_int)) as DWORD {
        return;
    }

    /* Get position */
    SendMessageW(
        (*info).WinType.hwndToolBar,
        TB_GETITEMRECT as UINT,
        index as WPARAM,
        &raw mut rect as LPARAM,
    );

    coords.x = rect.left;
    coords.y = rect.bottom;

    ClientToScreen((*info).WinType.hwndToolBar, &raw mut coords);
    TrackPopupMenu(
        submenu,
        (TPM_LEFTALIGN | TPM_TOPALIGN | TPM_LEFTBUTTON | TPM_NOANIMATION) as UINT,
        coords.x as ::core::ffi::c_int,
        coords.y as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        (*info).WinType.hwndHelp,
        ::core::ptr::null::<RECT>(),
    );
}

unsafe extern "C" fn TB_OnClick(mut hWnd: HWND, mut dwID: DWORD) {
    let mut info: *mut HHInfo = GetWindowLongPtrW(hWnd, 0) as *mut HHInfo;
    match dwID {
        IDTB_STOP => {
            DoPageAction((*info).web_browser, WB_STOP as DWORD);
        }
        IDTB_REFRESH => {
            DoPageAction((*info).web_browser, WB_REFRESH as DWORD);
        }
        IDTB_BACK => {
            DoPageAction((*info).web_browser, WB_GOBACK as DWORD);
        }
        IDTB_HOME => {
            NavigateToChm(info, (*(*info).pCHMInfo).szFile as LPCWSTR, (*info).WinType.pszHome);
        }
        IDTB_FORWARD => {
            DoPageAction((*info).web_browser, WB_GOFORWARD as DWORD);
        }
        IDTB_PRINT => {
            DoPageAction((*info).web_browser, WB_PRINT as DWORD);
        }
        IDTB_EXPAND | IDTB_CONTRACT => {
            ExpandContract(info);
        }
        IDTB_SYNC => {
            DoSync(info);
        }
        IDTB_OPTIONS => {
            DisplayPopupMenu(info);
        }
        IDTB_NOTES
        | IDTB_CONTENTS
        | IDTB_INDEX
        | IDTB_SEARCH
        | IDTB_HISTORY
        | IDTB_FAVORITES => {
            // These are officially unimplemented as of the Windows 7 SDK
        }
        IDTB_BROWSE_FWD
        | IDTB_BROWSE_BACK
        | IDTB_JUMP1
        | IDTB_JUMP2
        | IDTB_CUSTOMIZE
        | IDTB_ZOOM
        | IDTB_TOC_NEXT
        | IDTB_TOC_PREV => {}
        _ => {}
    }
}

unsafe extern "C" fn TB_AddButton(pButtons: *mut TBBUTTON, dwIndex: DWORD, dwID: DWORD, dwBitmap: DWORD) {
    (*pButtons.offset(dwIndex as isize)).iBitmap = dwBitmap as ::core::ffi::c_int;
    (*pButtons.offset(dwIndex as isize)).idCommand = dwID as ::core::ffi::c_int;
    (*pButtons.offset(dwIndex as isize)).fsState = TBSTATE_ENABLED as BYTE;
    (*pButtons.offset(dwIndex as isize)).fsStyle = BTNS_BUTTON as BYTE;
    (*pButtons.offset(dwIndex as isize)).dwData = 0 as DWORD_PTR;
    (*pButtons.offset(dwIndex as isize)).iString = 0 as INT_PTR;
}

unsafe extern "C" fn TB_AddButtonsFromFlags(pHHInfo: *mut HHInfo, pButtons: *mut TBBUTTON, dwButtonFlags: DWORD, pdwNumButtons: LPDWORD) {
    let mut nHistBitmaps: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut nStdBitmaps: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut nHHBitmaps: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut hToolbar: HWND = (*pHHInfo).WinType.hwndToolBar;
    let mut tbAB: TBADDBITMAP = tagTBADDBITMAP {
        hInst: core::ptr::null_mut::<HINSTANCE__>(),
        nID: 0,
    };
    let mut unsupported: DWORD = 0;

    /* Common bitmaps */
    tbAB.hInst = HINST_COMMCTRL;
    tbAB.nID = IDB_HIST_LARGE_COLOR as UINT_PTR;
    nHistBitmaps = SendMessageW(
        hToolbar,
        TB_ADDBITMAP as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(tbAB) as LPARAM,
    ) as ::core::ffi::c_int;
    tbAB.nID = IDB_STD_LARGE_COLOR as UINT_PTR;
    nStdBitmaps = SendMessageW(
        hToolbar,
        TB_ADDBITMAP as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(tbAB) as LPARAM,
    ) as ::core::ffi::c_int;
    /* hhctrl.ocx bitmaps */
    tbAB.hInst = hhctrl_hinstance;
    tbAB.nID = IDB_HHTOOLBAR as UINT_PTR;
    nHHBitmaps = SendMessageW(
        hToolbar,
        TB_ADDBITMAP as UINT,
        HHTB_NUMBITMAPS as WPARAM,
        core::ptr::addr_of_mut!(tbAB) as LPARAM,
    ) as ::core::ffi::c_int;

    *pdwNumButtons = 0 as DWORD;

    unsupported = dwButtonFlags
        & (HHWIN_BUTTON_BROWSE_FWD
            | HHWIN_BUTTON_BROWSE_BCK
            | HHWIN_BUTTON_NOTES
            | HHWIN_BUTTON_CONTENTS
            | HHWIN_BUTTON_INDEX
            | HHWIN_BUTTON_SEARCH
            | HHWIN_BUTTON_HISTORY
            | HHWIN_BUTTON_FAVORITES
            | HHWIN_BUTTON_JUMP1
            | HHWIN_BUTTON_JUMP2
            | HHWIN_BUTTON_ZOOM
            | HHWIN_BUTTON_TOC_NEXT
            | HHWIN_BUTTON_TOC_PREV) as DWORD;
    if unsupported != 0 {
        FIXME!("got asked for unsupported buttons: %06lx\n", unsupported);
    }

    if dwButtonFlags & HHWIN_BUTTON_EXPAND as DWORD != 0 {
        let fresh15 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh15,
            IDTB_EXPAND as DWORD,
            (nHHBitmaps + HHTB_EXPAND as ::core::ffi::c_int) as DWORD,
        );
        let fresh16 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh16,
            IDTB_CONTRACT as DWORD,
            (nHHBitmaps + HHTB_CONTRACT as ::core::ffi::c_int) as DWORD,
        );

        if (*pHHInfo).WinType.fNotExpanded != 0 {
            let fresh17 = &mut (*pButtons.offset(1 as isize)).fsState as *mut BYTE;
            *fresh17 = (*fresh17 as ::core::ffi::c_int | TBSTATE_HIDDEN as ::core::ffi::c_int) as BYTE;
        } else {
            let fresh18 = &mut (*pButtons.offset(0 as isize)).fsState as *mut BYTE;
            *fresh18 = (*fresh18 as ::core::ffi::c_int | TBSTATE_HIDDEN as ::core::ffi::c_int) as BYTE;
        }
    }

    if dwButtonFlags & HHWIN_BUTTON_BACK as DWORD != 0 {
        let fresh19 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh19,
            IDTB_BACK as DWORD,
            (nHistBitmaps + HIST_BACK as ::core::ffi::c_int) as DWORD,
        );
    }

    if dwButtonFlags & HHWIN_BUTTON_FORWARD as DWORD != 0 {
        let fresh20 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh20,
            IDTB_FORWARD as DWORD,
            (nHistBitmaps + HIST_FORWARD as ::core::ffi::c_int) as DWORD,
        );
    }

    if dwButtonFlags & HHWIN_BUTTON_STOP as DWORD != 0 {
        let fresh21 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh21,
            IDTB_STOP as DWORD,
            (nHHBitmaps + HHTB_STOP as ::core::ffi::c_int) as DWORD,
        );
    }

    if dwButtonFlags & HHWIN_BUTTON_REFRESH as DWORD != 0 {
        let fresh22 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh22,
            IDTB_REFRESH as DWORD,
            (nHHBitmaps + HHTB_REFRESH as ::core::ffi::c_int) as DWORD,
        );
    }

    if dwButtonFlags & HHWIN_BUTTON_HOME as DWORD != 0 {
        let fresh23 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh23,
            IDTB_HOME as DWORD,
            (nHHBitmaps + HHTB_HOME as ::core::ffi::c_int) as DWORD,
        );
    }

    if dwButtonFlags & HHWIN_BUTTON_SYNC as DWORD != 0 {
        let fresh24 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh24,
            IDTB_SYNC as DWORD,
            (nHHBitmaps + HHTB_SYNC as ::core::ffi::c_int) as DWORD,
        );
    }

    if dwButtonFlags & HHWIN_BUTTON_OPTIONS as DWORD != 0 {
        let fresh25 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh25,
            IDTB_OPTIONS as DWORD,
            (nStdBitmaps + STD_PROPERTIES as ::core::ffi::c_int) as DWORD,
        );
    }

    if dwButtonFlags & HHWIN_BUTTON_PRINT as DWORD != 0 {
        let fresh26 = *pdwNumButtons;
        *pdwNumButtons = (*pdwNumButtons).wrapping_add(1);
        TB_AddButton(
            pButtons,
            fresh26,
            IDTB_PRINT as DWORD,
            (nStdBitmaps + STD_PRINT as ::core::ffi::c_int) as DWORD,
        );
    }
}

unsafe extern "C" fn HH_AddToolbar(pHHInfo: *mut HHInfo) -> BOOL {
    let mut hToolbar: HWND;
    let mut hwndParent: HWND = (*pHHInfo).WinType.hwndHelp;
    let mut toolbarFlags: DWORD;
    let mut buttons: [TBBUTTON; (IDTB_TOC_PREV - IDTB_EXPAND) as usize] = core::mem::zeroed();
    let mut dwStyles: DWORD;
    let mut dwExStyles: DWORD;
    let mut dwNumButtons: DWORD = 0;
    let mut dwIndex: DWORD;

    if (*pHHInfo).WinType.fsWinProperties & (HHWIN_PARAM_TB_FLAGS as DWORD) != 0 {
        toolbarFlags = (*pHHInfo).WinType.fsToolBarFlags;
    } else {
        toolbarFlags = HHWIN_DEF_BUTTONS as DWORD;
    }

    dwStyles = (WS_CHILDWINDOW as DWORD) | (TBSTYLE_FLAT as DWORD) | (TBSTYLE_WRAPABLE as DWORD) | (TBSTYLE_TOOLTIPS as DWORD) | (CCS_NODIVIDER as DWORD);
    dwExStyles = (WS_EX_LEFT as DWORD) | (WS_EX_LTRREADING as DWORD) | (WS_EX_RIGHTSCROLLBAR as DWORD);

    hToolbar = CreateWindowExW(dwExStyles, (TOOLBARCLASSNAMEW).as_ptr() as LPCWSTR, core::ptr::null_mut(), dwStyles,
                               0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int, hwndParent, core::ptr::null_mut(),
                               hhctrl_hinstance, core::ptr::null_mut());
    if hToolbar.is_null() {
        return FALSE as BOOL;
    }
    (*pHHInfo).WinType.hwndToolBar = hToolbar;

    SendMessageW(hToolbar, TB_SETBITMAPSIZE as UINT, 0 as WPARAM, MAKELONG!(ICON_SIZE as WORD, ICON_SIZE as WORD) as LPARAM);
    SendMessageW(hToolbar, TB_BUTTONSTRUCTSIZE as UINT, core::mem::size_of::<TBBUTTON>() as WPARAM, 0 as LPARAM);
    SendMessageW(hToolbar, WM_SETFONT as UINT, (*pHHInfo).hFont as WPARAM, TRUE as LPARAM);

    TB_AddButtonsFromFlags(pHHInfo, buttons.as_mut_ptr(), toolbarFlags, core::ptr::addr_of_mut!(dwNumButtons));

    dwIndex = 0 as DWORD;
    while dwIndex < dwNumButtons {
        let mut szBuf: LPWSTR = HH_LoadString(buttons[dwIndex as usize].idCommand as DWORD);
        let mut dwLen: DWORD = lstrlenW(szBuf as LPCWSTR) as DWORD;
        *szBuf.offset((dwLen.wrapping_add(1 as DWORD)) as isize) = 0 as WCHAR; /* Double-null terminate */

        buttons[dwIndex as usize].iString = SendMessageW(hToolbar, TB_ADDSTRINGW as UINT, 0 as WPARAM, szBuf as LPARAM) as DWORD as INT_PTR;
        free(szBuf as *mut ::core::ffi::c_void);
        dwIndex = dwIndex.wrapping_add(1);
    }

    SendMessageW(hToolbar, TB_ADDBUTTONSW as UINT, dwNumButtons as WPARAM, buttons.as_mut_ptr() as LPARAM);
    SendMessageW(hToolbar, TB_AUTOSIZE as UINT, 0 as WPARAM, 0 as LPARAM);
    if (*pHHInfo).WinType.fsWinProperties & (HHWIN_PROP_TRI_PANE as DWORD) != 0 {
        ShowWindow(hToolbar, SW_SHOW as ::core::ffi::c_int);
    }

    return TRUE as BOOL;
}

unsafe extern "C" fn NP_GetNavigationRect(pHHInfo: *mut HHInfo, rc: *mut RECT) {
    let hwndParent: HWND = (*pHHInfo).WinType.hwndHelp;
    let hwndToolbar: HWND = (*pHHInfo).WinType.hwndToolBar;
    let mut rectWND: RECT = core::mem::zeroed();
    let mut rectTB: RECT = core::mem::zeroed();

    GetClientRect(hwndParent, core::ptr::addr_of_mut!(rectWND));
    GetClientRect(hwndToolbar, core::ptr::addr_of_mut!(rectTB));

    (*rc).left = 0;
    (*rc).top = rectTB.bottom;
    (*rc).bottom = rectWND.bottom - rectTB.bottom;

    if (((*pHHInfo).WinType.fsValidMembers & HHWIN_PARAM_NAV_WIDTH) == 0)
        && ((*pHHInfo).WinType.iNavWidth == 0)
    {
        (*pHHInfo).WinType.iNavWidth = WINTYPE_DEFAULT_NAVWIDTH;
    }

    (*rc).right = (*pHHInfo).WinType.iNavWidth;
}

unsafe extern "C" fn NP_CreateTab(hInstance: HINSTANCE, hwndTabCtrl: HWND, index: DWORD) -> DWORD {
    let mut tie: TCITEMW = core::mem::zeroed();
    let tabText: LPWSTR = HH_LoadString(index);
    let mut ret: DWORD;

    tie.mask = TCIF_TEXT as UINT;
    tie.pszText = tabText;

    ret = SendMessageW(
        hwndTabCtrl,
        TCM_INSERTITEMW as UINT,
        index as WPARAM,
        core::ptr::addr_of_mut!(tie) as LPARAM,
    ) as DWORD;

    free(tabText as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn HH_AddNavigationPane(mut info: *mut HHInfo) -> BOOL {
    let mut hWnd: HWND = ::core::ptr::null_mut::<HWND__>();
    let mut hwndTabCtrl: HWND = ::core::ptr::null_mut::<HWND__>();
    let mut hwndParent: HWND = (*info).WinType.hwndHelp;
    let mut dwStyles: DWORD = WS_CHILDWINDOW as DWORD;
    let mut dwExStyles: DWORD = (WS_EX_LEFT | WS_EX_LTRREADING | WS_EX_RIGHTSCROLLBAR) as DWORD;
    let mut rc: RECT = tagRECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if navigation_visible(info) != 0 {
        dwStyles |= WS_VISIBLE as DWORD;
    }
    NP_GetNavigationRect(info, &raw mut rc);
    hWnd = CreateWindowExW(
        dwExStyles,
        &raw const szChildClass as LPCWSTR,
        &raw const szEmpty as LPCWSTR,
        dwStyles,
        rc.left as ::core::ffi::c_int,
        rc.top as ::core::ffi::c_int,
        rc.right as ::core::ffi::c_int,
        rc.bottom as ::core::ffi::c_int,
        hwndParent,
        ::core::ptr::null_mut::<HMENU__>(),
        hhctrl_hinstance,
        NULL,
    );
    if hWnd.is_null() {
        return FALSE as BOOL;
    }
    SetWindowLongPtrW(hWnd, 0 as ::core::ffi::c_int, info as LONG_PTR);
    hwndTabCtrl = CreateWindowExW(
        dwExStyles,
        (WC_TABCONTROLW).as_ptr() as LPCWSTR,
        &raw const szEmpty as LPCWSTR,
        dwStyles | WS_VISIBLE as DWORD,
        0 as ::core::ffi::c_int,
        TAB_TOP_PADDING as ::core::ffi::c_int,
        (rc.right - TAB_RIGHT_PADDING as LONG) as ::core::ffi::c_int,
        (rc.bottom - TAB_TOP_PADDING as LONG) as ::core::ffi::c_int,
        hWnd,
        ::core::ptr::null_mut::<HMENU__>(),
        hhctrl_hinstance,
        NULL,
    );
    if hwndTabCtrl.is_null() {
        return FALSE as BOOL;
    }
    if *(*info).WinType.pszToc != 0 {
        (*info).tabs[TAB_CONTENTS as usize].id =
            NP_CreateTab(hhctrl_hinstance, hwndTabCtrl, IDS_CONTENTS as DWORD);
    }
    if *(*info).WinType.pszIndex != 0 {
        (*info).tabs[TAB_INDEX as usize].id =
            NP_CreateTab(hhctrl_hinstance, hwndTabCtrl, IDS_INDEX as DWORD);
    }
    if (*info).WinType.fsWinProperties & HHWIN_PROP_TAB_SEARCH as DWORD != 0 {
        (*info).tabs[TAB_SEARCH as usize].id =
            NP_CreateTab(hhctrl_hinstance, hwndTabCtrl, IDS_SEARCH as DWORD);
    }
    if (*info).WinType.fsWinProperties & HHWIN_PROP_TAB_FAVORITES as DWORD != 0 {
        (*info).tabs[TAB_FAVORITES as usize].id =
            NP_CreateTab(hhctrl_hinstance, hwndTabCtrl, IDS_FAVORITES as DWORD);
    }
    SendMessageW(
        hwndTabCtrl,
        WM_SETFONT as UINT,
        (*info).hFont as WPARAM,
        TRUE as LPARAM,
    );
    (*info).hwndTabCtrl = hwndTabCtrl;
    (*info).WinType.hwndNavigation = hWnd;
    return TRUE as BOOL;
}

unsafe extern "C" fn HP_GetHTMLRect(info: *mut HHInfo, rc: *mut RECT) {
    let mut rectTB: RECT = core::mem::zeroed();
    let mut rectWND: RECT = core::mem::zeroed();
    let mut rectNP: RECT = core::mem::zeroed();
    let mut rectSB: RECT = core::mem::zeroed();

    GetClientRect((*info).WinType.hwndHelp, core::ptr::addr_of_mut!(rectWND));
    GetClientRect((*info).hwndSizeBar, core::ptr::addr_of_mut!(rectSB));

    (*rc).left = 0 as LONG;
    (*rc).top = 0 as LONG;
    if navigation_visible(info) != 0 {
        GetClientRect((*info).WinType.hwndNavigation, core::ptr::addr_of_mut!(rectNP));
        (*rc).left += rectNP.right + rectSB.right;
    }
    if ((*info).WinType.fsWinProperties & (HHWIN_PROP_TRI_PANE as DWORD)) != 0 {
        GetClientRect((*info).WinType.hwndToolBar, core::ptr::addr_of_mut!(rectTB));
        (*rc).top += rectTB.bottom;
    }
    (*rc).right = rectWND.right - (*rc).left;
    (*rc).bottom = rectWND.bottom - (*rc).top;
}

unsafe extern "C" fn HH_AddHTMLPane(mut pHHInfo: *mut HHInfo) -> BOOL {
    let mut hWnd: HWND = core::ptr::null_mut();
    let mut hwndParent: HWND = (*pHHInfo).WinType.hwndHelp;
    let mut dwStyles: DWORD = (WS_CHILDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN) as DWORD;
    let mut dwExStyles: DWORD = (WS_EX_LEFT | WS_EX_LTRREADING | WS_EX_RIGHTSCROLLBAR | WS_EX_CLIENTEDGE) as DWORD;
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    HP_GetHTMLRect(pHHInfo, core::ptr::addr_of_mut!(rc));

    hWnd = CreateWindowExW(
        dwExStyles,
        core::ptr::addr_of!(szChildClass) as LPCWSTR,
        core::ptr::addr_of!(szEmpty) as LPCWSTR,
        dwStyles,
        rc.left,
        rc.top,
        rc.right,
        rc.bottom,
        hwndParent,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hWnd.is_null() {
        return (FALSE) as BOOL;
    }

    if InitWebBrowser(pHHInfo, hWnd) == 0 {
        return (FALSE) as BOOL;
    }

    /* store the pointer to the HH info struct */
    SetWindowLongPtrW(hWnd, 0, pHHInfo as LONG_PTR);

    ShowWindow(hWnd, (SW_SHOW as i32));
    UpdateWindow(hWnd);

    (*pHHInfo).WinType.hwndHTML = hWnd;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn AddContentTab(info: *mut HHInfo) -> BOOL {
    let mut hImageList: HIMAGELIST = core::ptr::null_mut();
    let mut hBitmap: HBITMAP = core::ptr::null_mut();
    let mut hWnd: HWND = core::ptr::null_mut();

    if (*info).tabs[TAB_CONTENTS as usize].id == -(1 as ::core::ffi::c_int) as DWORD {
        return (TRUE) as BOOL;
    }
    hWnd = CreateWindowExW(
        WS_EX_CLIENTEDGE as DWORD,
        (WC_TREEVIEWW).as_ptr() as LPCWSTR,
        core::ptr::addr_of!(szEmpty) as LPCWSTR,
        (WS_CHILD | WS_BORDER | TVS_LINESATROOT
            | TVS_SHOWSELALWAYS | TVS_HASBUTTONS) as DWORD,
        50 as ::core::ffi::c_int,
        50 as ::core::ffi::c_int,
        100 as ::core::ffi::c_int,
        100 as ::core::ffi::c_int,
        (*info).WinType.hwndNavigation,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hWnd.is_null() {
        ERR!("Could not create treeview control\n");
        return (FALSE) as BOOL;
    }

    hImageList = ImageList_Create(
        16 as ::core::ffi::c_int,
        16 as ::core::ffi::c_int,
        ILC_COLOR32 as UINT,
        0 as ::core::ffi::c_int,
        (HHTV_NUMBITMAPS as i32),
    );
    hBitmap = LoadBitmapW(
        hhctrl_hinstance,
        MAKEINTRESOURCEW!(IDB_HHTREEVIEW) as LPCWSTR,
    );
    ImageList_Add(hImageList, hBitmap, core::ptr::null_mut());
    SendMessageW(
        hWnd,
        TVM_SETIMAGELIST as UINT,
        TVSIL_NORMAL as WPARAM,
        hImageList as LPARAM,
    );

    (*info).contents.hImageList = hImageList;
    (*info).tabs[TAB_CONTENTS as usize].hwnd = hWnd;
    ResizeTabChild(info, (TAB_CONTENTS as i32));
    ShowWindow(hWnd, SW_SHOW as ::core::ffi::c_int);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn AddIndexTab(info: *mut HHInfo) -> BOOL {
    let mut hidden_column: [u8; 7] = *b"Column\0";
    let mut lvc: LVCOLUMNA = core::mem::zeroed();

    if (*info).tabs[TAB_INDEX as usize].id == -(1 as ::core::ffi::c_int) as DWORD {
        return TRUE as BOOL; /* No "Index" tab */
    }
    (*info).tabs[TAB_INDEX as usize].hwnd = CreateWindowExW(
        WS_EX_CLIENTEDGE as DWORD,
        (WC_LISTVIEWW).as_ptr() as LPCWSTR,
        core::ptr::addr_of!(szEmpty) as LPCWSTR,
        (WS_CHILD | WS_BORDER | LVS_SINGLESEL | LVS_REPORT | LVS_NOCOLUMNHEADER) as DWORD,
        50 as ::core::ffi::c_int,
        50 as ::core::ffi::c_int,
        100 as ::core::ffi::c_int,
        100 as ::core::ffi::c_int,
        (*info).WinType.hwndNavigation,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if (*info).tabs[TAB_INDEX as usize].hwnd.is_null() {
        ERR!("Could not create ListView control\n");
        return FALSE as BOOL;
    }
    memset(
        core::ptr::addr_of_mut!(lvc) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<LVCOLUMNA>() as size_t,
    );
    lvc.mask = LVCF_TEXT as UINT;
    lvc.pszText = hidden_column.as_mut_ptr() as LPSTR;
    if SendMessageW(
        (*info).tabs[TAB_INDEX as usize].hwnd,
        LVM_INSERTCOLUMNA as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(lvc) as LPARAM,
    ) == -(1 as ::core::ffi::c_int) as LRESULT
    {
        ERR!("Could not create ListView column\n");
        return FALSE as BOOL;
    }

    ResizeTabChild(info, TAB_INDEX as ::core::ffi::c_int);
    ShowWindow((*info).tabs[TAB_INDEX as usize].hwnd, SW_HIDE as ::core::ffi::c_int);

    return TRUE as BOOL;
}

unsafe extern "C" fn AddSearchTab(info: *mut HHInfo) -> BOOL {
    let mut hwndList: HWND = core::ptr::null_mut();
    let mut hwndEdit: HWND = core::ptr::null_mut();
    let mut hwndContainer: HWND = core::ptr::null_mut();
    let mut hidden_column: [::core::ffi::c_char; 7] =
        ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"Column\0");
    let mut editWndProc: WNDPROC = None;
    let mut lvc: LVCOLUMNA = ::core::mem::zeroed();

    if (*info).tabs[TAB_SEARCH as usize].id
        == (-(1 as ::core::ffi::c_int)) as DWORD
    {
        return TRUE as BOOL; /* No "Search" tab */
    }
    hwndContainer = CreateWindowExW(
        WS_EX_CONTROLPARENT as DWORD,
        &raw const szChildClass as LPCWSTR,
        &raw const szEmpty as LPCWSTR,
        WS_CHILD as DWORD,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        (*info).WinType.hwndNavigation,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hwndContainer.is_null() {
        ERR!("Could not create search window container control.\n");
        return FALSE as BOOL;
    }
    hwndEdit = CreateWindowExW(
        WS_EX_CLIENTEDGE as DWORD,
        (WC_EDITW).as_ptr(),
        &raw const szEmpty as LPCWSTR,
        (WS_CHILD | WS_VISIBLE | ES_LEFT | SS_NOTIFY)
            as DWORD,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        hwndContainer,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hwndEdit.is_null() {
        ERR!("Could not create search ListView control.\n");
        return FALSE as BOOL;
    }
    if SendMessageW(
        hwndEdit,
        WM_SETFONT as UINT,
        (*info).hFont as WPARAM,
        FALSE as LPARAM,
    ) == (-(1 as ::core::ffi::c_int)) as LRESULT
    {
        ERR!("Could not set font for edit control.\n");
        return FALSE as BOOL;
    }
    editWndProc = ::core::mem::transmute::<LONG_PTR, WNDPROC>(SetWindowLongPtrW(
        hwndEdit,
        GWLP_WNDPROC as ::core::ffi::c_int,
        (EditChild_WndProc as usize) as LONG_PTR,
    ));
    if editWndProc.is_none() {
        ERR!("Could not redirect messages for edit control.\n");
        return FALSE as BOOL;
    }
    SetWindowLongPtrW(
        hwndEdit,
        GWLP_USERDATA as ::core::ffi::c_int,
        ::core::mem::transmute::<WNDPROC, LONG_PTR>(editWndProc),
    );
    hwndList = CreateWindowExW(
        WS_EX_CLIENTEDGE as DWORD,
        (WC_LISTVIEWW).as_ptr(),
        &raw const szEmpty as LPCWSTR,
        (WS_CHILD
            | WS_VISIBLE
            | WS_BORDER
            | LVS_SINGLESEL
            | LVS_REPORT
            | LVS_NOCOLUMNHEADER) as DWORD,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        hwndContainer,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hwndList.is_null() {
        ERR!("Could not create search ListView control.\n");
        return FALSE as BOOL;
    }
    memset(
        &raw mut lvc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<LVCOLUMNA>() as size_t,
    );
    lvc.mask = LVCF_TEXT as UINT;
    lvc.pszText = &raw mut hidden_column as *mut ::core::ffi::c_char as LPSTR;
    if SendMessageW(
        hwndList,
        LVM_INSERTCOLUMNA as UINT,
        0 as WPARAM,
        &raw mut lvc as LPARAM,
    ) == (-(1 as ::core::ffi::c_int)) as LRESULT
    {
        ERR!("Could not create ListView column\n");
        return FALSE as BOOL;
    }

    (*info).search.hwndEdit = hwndEdit;
    (*info).search.hwndList = hwndList;
    (*info).search.hwndContainer = hwndContainer;
    (*info).tabs[TAB_SEARCH as usize].hwnd = hwndContainer;

    SetWindowLongPtrW(
        hwndContainer,
        0 as ::core::ffi::c_int,
        info as LONG_PTR,
    );

    ResizeTabChild(info, TAB_SEARCH as ::core::ffi::c_int);

    return TRUE as BOOL;
}

unsafe extern "C" fn ResizePopupChild(info: *mut HHInfo) {
    let scroll_width: ::core::ffi::c_int = GetSystemMetrics((SM_CXVSCROLL as i32));
    let border_width: ::core::ffi::c_int = GetSystemMetrics((SM_CXBORDER as i32));
    let edge_width: ::core::ffi::c_int = GetSystemMetrics((SM_CXEDGE as i32));
    let mut width: INT = 0;
    let mut height: INT = 0;
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    if info.is_null() {
        return;
    }

    GetClientRect((*info).popup.hwndPopup, core::ptr::addr_of_mut!(rect));
    SetWindowPos(
        (*info).popup.hwndCallback,
        HWND_TOP,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        rect.right as ::core::ffi::c_int,
        rect.bottom as ::core::ffi::c_int,
        SWP_NOMOVE as UINT,
    );

    rect.left = TAB_MARGIN as LONG;
    rect.top = (TAB_TOP_PADDING + TAB_MARGIN) as LONG;
    rect.right -= (TAB_RIGHT_PADDING + TAB_MARGIN) as LONG;
    rect.bottom -= TAB_MARGIN as LONG;
    width = (rect.right - rect.left) as INT;
    height = (rect.bottom - rect.top) as INT;

    SetWindowPos(
        (*info).popup.hwndList,
        core::ptr::null_mut::<HWND__>(),
        rect.left as ::core::ffi::c_int,
        rect.top as ::core::ffi::c_int,
        width as ::core::ffi::c_int,
        height as ::core::ffi::c_int,
        (SWP_NOZORDER | SWP_NOACTIVATE) as UINT,
    );

    SendMessageW(
        (*info).popup.hwndList,
        LVM_SETCOLUMNWIDTH as UINT,
        0 as WPARAM,
        (width as ::core::ffi::c_int
            - scroll_width
            - 2 as ::core::ffi::c_int * border_width
            - 2 as ::core::ffi::c_int * edge_width) as LPARAM,
    );
}

unsafe extern "system" fn HelpPopup_WndProc(hWnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let info: *mut HHInfo = GetWindowLongPtrW(hWnd, 0 as ::core::ffi::c_int) as *mut HHInfo;

    match message {
        WM_SIZE => {
            ResizePopupChild(info);
            return 0 as LRESULT;
        }
        WM_DESTROY => {
            DestroyWindow(hWnd);
            return 0 as LRESULT;
        }
        WM_CLOSE => {
            ShowWindow(hWnd, (SW_HIDE as i32));
            return 0 as LRESULT;
        }
        _ => {
            return DefWindowProcW(hWnd, message, wParam, lParam);
        }
    }

    return 0 as LRESULT;
}

unsafe extern "system" fn PopupChild_WndProc(hWnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    match message {
        WM_NOTIFY => {
            let nmhdr: *mut NMHDR = lParam as *mut NMHDR;
            match (*nmhdr).code {
                NM_DBLCLK => {
                    let info: *mut HHInfo = GetWindowLongPtrW(hWnd, 0) as *mut HHInfo;
                    let mut iter: *mut IndexSubItem;

                    if info == core::ptr::null_mut() || lParam == 0 {
                        return 0;
                    }
                    iter = (*(lParam as *mut NMITEMACTIVATE)).lParam as *mut IndexSubItem;
                    if iter == core::ptr::null_mut() {
                        return 0;
                    }
                    NavigateToChm(
                        info,
                        (*(*info).index).merge.chm_file as LPCWSTR,
                        (*iter).local as LPCWSTR,
                    );
                    ShowWindow((*info).popup.hwndPopup, (SW_HIDE as i32));
                    return 0;
                }
                NM_RETURN => {
                    let info: *mut HHInfo = GetWindowLongPtrW(hWnd, 0) as *mut HHInfo;
                    let mut iter: *mut IndexSubItem;
                    let mut lvItem: LVITEMW = core::mem::zeroed();

                    if info == core::ptr::null_mut() {
                        return 0;
                    }

                    lvItem.iItem = SendMessageW(
                        (*info).popup.hwndList,
                        LVM_GETSELECTIONMARK,
                        0,
                        0,
                    ) as ::core::ffi::c_int;
                    lvItem.mask = TVIF_PARAM;
                    SendMessageW(
                        (*info).popup.hwndList,
                        LVM_GETITEMW,
                        0,
                        &raw mut lvItem as LPARAM,
                    );
                    iter = lvItem.lParam as *mut IndexSubItem;
                    NavigateToChm(
                        info,
                        (*(*info).index).merge.chm_file as LPCWSTR,
                        (*iter).local as LPCWSTR,
                    );
                    ShowWindow((*info).popup.hwndPopup, (SW_HIDE as i32));
                    return 0;
                }
                _ => {}
            }
        }
        _ => {
            return DefWindowProcW(hWnd, message, wParam, lParam);
        }
    }

    return 0;
}

unsafe extern "C" fn AddIndexPopup(info: *mut HHInfo) -> BOOL {
    static szPopupChildClass: [u16; 15] = [
    0x0048u16, 0x0048, 0x0020, 0x0050, 0x006F, 0x0070, 0x0075, 0x0070, 0x0020, 0x0043,
    0x0068, 0x0069, 0x006C, 0x0064, 0x0000,
];
    static windowCaptionW: [u16; 14] = [
    0x0053u16, 0x0065, 0x006C, 0x0065, 0x0063, 0x0074, 0x0020, 0x0054, 0x006F, 0x0070,
    0x0069, 0x0063, 0x003A, 0x0000,
];
    static windowClassW: [u16; 9] = [0x0048u16, 0x0048, 0x0020, 0x0050, 0x006F, 0x0070, 0x0075, 0x0070, 0x0000];
    let mut hwndList: HWND = core::ptr::null_mut();
    let mut hwndPopup: HWND = core::ptr::null_mut();
    let mut hwndCallback: HWND = core::ptr::null_mut();
    let mut hidden_column: [::core::ffi::c_char; 7] =
        ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"Column\0");
    let mut wcex: WNDCLASSEXW = core::mem::zeroed();
    let mut lvc: LVCOLUMNA = core::mem::zeroed();

    if (*info).tabs[TAB_INDEX as usize].id == (1 as u32).wrapping_neg() as DWORD {
        return TRUE as BOOL; /* No "Index" tab */
    }

    wcex.cbSize = core::mem::size_of::<WNDCLASSEXW>() as UINT;
    wcex.style = (CS_HREDRAW | CS_VREDRAW) as UINT;
    wcex.lpfnWndProc =
        Some(HelpPopup_WndProc);
    wcex.cbClsExtra = 0 as ::core::ffi::c_int;
    wcex.cbWndExtra = core::mem::size_of::<LONG_PTR>() as ::core::ffi::c_int;
    wcex.hInstance = hhctrl_hinstance;
    wcex.hIcon = LoadIconW(
        core::ptr::null_mut(),
        IDI_APPLICATION as LPCWSTR,
    );
    wcex.hCursor = LoadCursorW(
        core::ptr::null_mut(),
        IDC_ARROW as LPCWSTR,
    );
    wcex.hbrBackground = (COLOR_MENU + 1) as HBRUSH;
    wcex.lpszMenuName = core::ptr::null();
    wcex.lpszClassName = core::ptr::addr_of!(windowClassW) as *const WCHAR as LPCWSTR;
    wcex.hIconSm = LoadIconW(
        core::ptr::null_mut(),
        IDI_APPLICATION as LPCWSTR,
    );
    RegisterClassExW(core::ptr::addr_of_mut!(wcex));

    wcex.cbSize = core::mem::size_of::<WNDCLASSEXW>() as UINT;
    wcex.style = 0 as UINT;
    wcex.lpfnWndProc =
        Some(PopupChild_WndProc);
    wcex.cbClsExtra = 0 as ::core::ffi::c_int;
    wcex.cbWndExtra = core::mem::size_of::<LONG_PTR>() as ::core::ffi::c_int;
    wcex.hInstance = hhctrl_hinstance;
    wcex.hIcon = LoadIconW(
        core::ptr::null_mut(),
        IDI_APPLICATION as LPCWSTR,
    );
    wcex.hCursor = LoadCursorW(
        core::ptr::null_mut(),
        IDC_ARROW as LPCWSTR,
    );
    wcex.hbrBackground = (COLOR_BTNFACE + 1) as HBRUSH;
    wcex.lpszMenuName = core::ptr::null();
    wcex.lpszClassName = core::ptr::addr_of!(szPopupChildClass) as *const WCHAR as LPCWSTR;
    wcex.hIconSm = LoadIconW(
        core::ptr::null_mut(),
        IDI_APPLICATION as LPCWSTR,
    );
    RegisterClassExW(core::ptr::addr_of_mut!(wcex));

    hwndPopup = CreateWindowExW(
        (WS_EX_LEFT | WS_EX_LTRREADING | WS_EX_APPWINDOW
            | WS_EX_WINDOWEDGE | WS_EX_RIGHTSCROLLBAR) as DWORD,
        core::ptr::addr_of!(windowClassW) as LPCWSTR,
        core::ptr::addr_of!(windowCaptionW) as LPCWSTR,
        (WS_POPUPWINDOW | WS_OVERLAPPEDWINDOW | WS_VISIBLE
            | WS_CLIPSIBLINGS | WS_CLIPCHILDREN) as DWORD,
        CW_USEDEFAULT as ::core::ffi::c_int,
        CW_USEDEFAULT as ::core::ffi::c_int,
        300 as ::core::ffi::c_int,
        200 as ::core::ffi::c_int,
        (*info).WinType.hwndHelp,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hwndPopup.is_null() {
        return FALSE as BOOL;
    }

    hwndCallback = CreateWindowExW(
        (WS_EX_LEFT | WS_EX_LTRREADING | WS_EX_RIGHTSCROLLBAR) as DWORD,
        core::ptr::addr_of!(szPopupChildClass) as LPCWSTR,
        core::ptr::addr_of!(szEmpty) as LPCWSTR,
        (WS_CHILDWINDOW | WS_VISIBLE) as DWORD,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        hwndPopup,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hwndCallback.is_null() {
        return FALSE as BOOL;
    }

    ShowWindow(hwndPopup, SW_HIDE as ::core::ffi::c_int);
    hwndList = CreateWindowExW(
        WS_EX_CLIENTEDGE as DWORD,
        (WC_LISTVIEWW).as_ptr() as LPCWSTR,
        core::ptr::addr_of!(szEmpty) as LPCWSTR,
        (WS_CHILD | WS_BORDER | LVS_SINGLESEL
            | LVS_REPORT | LVS_NOCOLUMNHEADER) as DWORD,
        50 as ::core::ffi::c_int,
        50 as ::core::ffi::c_int,
        100 as ::core::ffi::c_int,
        100 as ::core::ffi::c_int,
        hwndCallback,
        core::ptr::null_mut(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hwndList.is_null() {
        ERR!("Could not create popup ListView control\n");
        return FALSE as BOOL;
    }
    memset(
        core::ptr::addr_of_mut!(lvc) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<LVCOLUMNA>() as size_t,
    );
    lvc.mask = LVCF_TEXT as UINT;
    lvc.pszText = core::ptr::addr_of_mut!(hidden_column) as *mut ::core::ffi::c_char as LPSTR;
    if SendMessageW(
        hwndList,
        LVM_INSERTCOLUMNA as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(lvc) as LPARAM,
    ) == -(1) as LRESULT
    {
        ERR!("Could not create popup ListView column\n");
        return FALSE as BOOL;
    }

    (*info).popup.hwndCallback = hwndCallback;
    (*info).popup.hwndPopup = hwndPopup;
    (*info).popup.hwndList = hwndList;
    SetWindowLongPtrW(
        hwndPopup,
        0 as ::core::ffi::c_int,
        info as LONG_PTR,
    );
    SetWindowLongPtrW(
        hwndCallback,
        0 as ::core::ffi::c_int,
        info as LONG_PTR,
    );

    ResizePopupChild(info);
    ShowWindow(hwndList, SW_SHOW as ::core::ffi::c_int);

    return TRUE as BOOL;
}

unsafe extern "C" fn ExpandContract(pHHInfo: *mut HHInfo) {
    let mut r: RECT = core::mem::zeroed();
    let mut nav: RECT = core::mem::zeroed();

    (*pHHInfo).WinType.fNotExpanded = ((*pHHInfo).WinType.fNotExpanded == 0) as BOOL;
    GetWindowRect((*pHHInfo).WinType.hwndHelp, core::ptr::addr_of_mut!(r));
    NP_GetNavigationRect(pHHInfo, core::ptr::addr_of_mut!(nav));

    /* hide/show both the nav bar and the size bar */
    if (*pHHInfo).WinType.fNotExpanded != 0 {
        ShowWindow((*pHHInfo).WinType.hwndNavigation, (SW_HIDE as i32));
        ShowWindow((*pHHInfo).hwndSizeBar, (SW_HIDE as i32));
        r.left = r.left + nav.right;

        SendMessageW(
            (*pHHInfo).WinType.hwndToolBar,
            TB_HIDEBUTTON,
            (IDTB_EXPAND) as WPARAM,
            MAKELPARAM!(FALSE, 0),
        );
        SendMessageW(
            (*pHHInfo).WinType.hwndToolBar,
            TB_HIDEBUTTON,
            (IDTB_CONTRACT) as WPARAM,
            MAKELPARAM!(TRUE, 0),
        );
    } else {
        ShowWindow((*pHHInfo).WinType.hwndNavigation, (SW_SHOW as i32));
        ShowWindow((*pHHInfo).hwndSizeBar, (SW_SHOW as i32));
        r.left = r.left - nav.right;

        SendMessageW(
            (*pHHInfo).WinType.hwndToolBar,
            TB_HIDEBUTTON,
            (IDTB_EXPAND) as WPARAM,
            MAKELPARAM!(TRUE, 0),
        );
        SendMessageW(
            (*pHHInfo).WinType.hwndToolBar,
            TB_HIDEBUTTON,
            (IDTB_CONTRACT) as WPARAM,
            MAKELPARAM!(FALSE, 0),
        );
    }

    MoveWindow(
        (*pHHInfo).WinType.hwndHelp,
        r.left as i32,
        r.top as i32,
        (r.right - r.left) as i32,
        (r.bottom - r.top) as i32,
        (TRUE) as BOOL,
    );
}

unsafe extern "C" fn Help_OnSize(hWnd: HWND) -> LRESULT {
    let pHHInfo: *mut HHInfo = GetWindowLongPtrW(hWnd, 0) as *mut HHInfo;
    let mut dwSize: DWORD = 0;
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    if pHHInfo.is_null() {
        return 0 as LRESULT;
    }

    if navigation_visible(pHHInfo) != 0 {
        NP_GetNavigationRect(pHHInfo, core::ptr::addr_of_mut!(rc));
        SetWindowPos(
            (*pHHInfo).WinType.hwndNavigation,
            HWND_TOP,
            0,
            0,
            rc.right as ::core::ffi::c_int,
            rc.bottom as ::core::ffi::c_int,
            SWP_NOMOVE as UINT,
        );

        SB_GetSizeBarRect(pHHInfo, core::ptr::addr_of_mut!(rc));
        SetWindowPos(
            (*pHHInfo).hwndSizeBar,
            HWND_TOP,
            rc.left as ::core::ffi::c_int,
            rc.top as ::core::ffi::c_int,
            rc.right as ::core::ffi::c_int,
            rc.bottom as ::core::ffi::c_int,
            SWP_SHOWWINDOW as UINT,
        );
    }

    HP_GetHTMLRect(pHHInfo, core::ptr::addr_of_mut!(rc));
    SetWindowPos(
        (*pHHInfo).WinType.hwndHTML,
        HWND_TOP,
        rc.left as ::core::ffi::c_int,
        rc.top as ::core::ffi::c_int,
        rc.right as ::core::ffi::c_int,
        rc.bottom as ::core::ffi::c_int,
        SWP_SHOWWINDOW as UINT,
    );

    /* Resize browser window taking the frame size into account */
    dwSize = GetSystemMetrics((SM_CXFRAME as i32)) as DWORD;
    ResizeWebBrowser(
        pHHInfo,
        (rc.right as DWORD).wrapping_sub(dwSize),
        (rc.bottom as DWORD).wrapping_sub(dwSize),
    );

    return 0 as LRESULT;
}

#[no_mangle]
pub unsafe extern "C" fn UpdateHelpWindow(info: *mut HHInfo) {
    if (*info).WinType.hwndHelp.is_null() {
        return;
    }

    WARN!("Only the size of the window is currently updated.\n");
    if (*info).WinType.fsValidMembers & HHWIN_PARAM_RECT != 0 {
        let rect: *mut RECT = core::ptr::addr_of_mut!((*info).WinType.rcWindowPos);
        let mut x: INT;
        let mut y: INT;
        let mut width: INT;
        let mut height: INT;

        x = (*rect).left as INT;
        y = (*rect).top as INT;
        width = (*rect).right - x;
        height = (*rect).bottom - y;
        SetWindowPos(
            (*info).WinType.hwndHelp,
            core::ptr::null_mut(),
            (*rect).left,
            (*rect).top,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

unsafe extern "system" fn Help_WndProc(hWnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    match message {
        WM_COMMAND => {
            if (HIWORD!(wParam) as u32) == BN_CLICKED {
                TB_OnClick(hWnd, LOWORD!(wParam) as DWORD);
            }
        }
        WM_SIZE => {
            return Help_OnSize(hWnd);
        }
        WM_CLOSE => {
            ReleaseHelpViewer(GetWindowLongPtrW(hWnd, 0) as *mut HHInfo);
            return 0;
        }
        WM_DESTROY => {
            if hh_process != 0 {
                PostQuitMessage(0);
            }
        }

        _ => {
            return DefWindowProcW(hWnd, message, wParam, lParam);
        }
    }

    return 0;
}

unsafe extern "C" fn HH_CreateHelpWindow(info: *mut HHInfo) -> BOOL {
    let mut hWnd: HWND;
    let mut winPos: RECT = (*info).WinType.rcWindowPos;
    let mut wcex: WNDCLASSEXW = core::mem::zeroed();
    let mut dwStyles: DWORD;
    let mut dwExStyles: DWORD;
    let mut x: DWORD = core::mem::zeroed();
    let mut y: DWORD = core::mem::zeroed();
    let mut width: DWORD = 0 as DWORD;
    let mut height: DWORD = 0 as DWORD;
    let mut caption: LPCWSTR;

    static windowClassW: [WCHAR; 10] = [0x0048u16, 0x0048, 0x0020, 0x0050, 0x0061, 0x0072, 0x0065, 0x006E, 0x0074, 0x0000];

    wcex.cbSize = core::mem::size_of::<WNDCLASSEXW>() as UINT;
    wcex.style = (CS_HREDRAW | CS_VREDRAW) as UINT;
    wcex.lpfnWndProc = Some(Help_WndProc);
    wcex.cbClsExtra = 0 as ::core::ffi::c_int;
    wcex.cbWndExtra = core::mem::size_of::<LONG_PTR>() as ::core::ffi::c_int;
    wcex.hInstance = hhctrl_hinstance;
    wcex.hIcon = LoadIconW(
        hhctrl_hinstance,
        MAKEINTRESOURCEW!(IDI_HHICON as WORD) as LPCWSTR,
    );
    wcex.hCursor = LoadCursorW(core::ptr::null_mut::<HINSTANCE__>(), IDC_ARROW as LPCWSTR);
    wcex.hbrBackground = ((COLOR_MENU + 1) as HBRUSH);
    wcex.lpszMenuName = core::ptr::null::<WCHAR>();
    wcex.lpszClassName = core::ptr::addr_of!(windowClassW) as *const WCHAR as LPCWSTR;
    wcex.hIconSm = core::ptr::null_mut::<HICON__>();

    RegisterClassExW(core::ptr::addr_of_mut!(wcex));

    /* Read in window parameters if available */
    if (*info).WinType.fsValidMembers & (HHWIN_PARAM_STYLES as DWORD) != 0 {
        dwStyles = (*info).WinType.dwStyles;
        if (*info).WinType.dwStyles & (WS_CHILD as DWORD) == 0 {
            dwStyles |= WS_OVERLAPPEDWINDOW as DWORD;
        }
    } else {
        dwStyles = (WS_OVERLAPPEDWINDOW | WS_VISIBLE
            | WS_CLIPSIBLINGS | WS_CLIPCHILDREN) as DWORD;
    }

    if (*info).WinType.fsValidMembers & (HHWIN_PARAM_EXSTYLES as DWORD) != 0 {
        dwExStyles = (*info).WinType.dwExStyles;
    } else {
        dwExStyles = (WS_EX_LEFT | WS_EX_LTRREADING | WS_EX_APPWINDOW
            | WS_EX_WINDOWEDGE | WS_EX_RIGHTSCROLLBAR) as DWORD;
    }

    if (*info).WinType.fsValidMembers & (HHWIN_PARAM_RECT as DWORD) != 0 {
        x = winPos.left as DWORD;
        y = winPos.top as DWORD;
        width = (winPos.right as DWORD).wrapping_sub(x);
        height = (winPos.bottom as DWORD).wrapping_sub(y);
    }
    if width == 0 || height == 0 {
        x = WINTYPE_DEFAULT_X as DWORD;
        y = WINTYPE_DEFAULT_Y as DWORD;
        width = WINTYPE_DEFAULT_WIDTH as DWORD;
        height = WINTYPE_DEFAULT_HEIGHT as DWORD;
    }

    if (*info).WinType.fsWinProperties & (HHWIN_PROP_TRI_PANE as DWORD) == 0
        && (*info).WinType.fNotExpanded != 0
    {
        if (*info).WinType.fsValidMembers & (HHWIN_PARAM_NAV_WIDTH as DWORD) == 0
            && (*info).WinType.iNavWidth == 0 as ::core::ffi::c_int
        {
            (*info).WinType.iNavWidth = WINTYPE_DEFAULT_NAVWIDTH as ::core::ffi::c_int;
        }

        x = x.wrapping_add((*info).WinType.iNavWidth as DWORD);
        width = width.wrapping_sub((*info).WinType.iNavWidth as DWORD);
    }

    caption = (*info).WinType.pszCaption;
    if *caption == 0 {
        caption = (*(*info).pCHMInfo).defTitle as LPCWSTR;
    }

    hWnd = CreateWindowExW(
        dwExStyles,
        core::ptr::addr_of!(windowClassW) as LPCWSTR,
        caption,
        dwStyles,
        x as ::core::ffi::c_int,
        y as ::core::ffi::c_int,
        width as ::core::ffi::c_int,
        height as ::core::ffi::c_int,
        (*info).WinType.hwndCaller,
        core::ptr::null_mut::<HMENU__>(),
        hhctrl_hinstance,
        core::ptr::null_mut(),
    );
    if hWnd.is_null() {
        return FALSE as BOOL;
    }

    ShowWindow(hWnd, SW_SHOW as ::core::ffi::c_int);
    UpdateWindow(hWnd);

    /* store the pointer to the HH info struct */
    SetWindowLongPtrW(hWnd, 0 as ::core::ffi::c_int, info as LONG_PTR);

    (*info).WinType.hwndHelp = hWnd;
    return TRUE as BOOL;
}

unsafe extern "C" fn HH_CreateFont(pHHInfo: *mut HHInfo) {
    let mut lf: LOGFONTW = core::mem::zeroed();
    GetObjectW(GetStockObject((DEFAULT_GUI_FONT as i32)) as HANDLE, core::mem::size_of::<LOGFONTW>() as ::core::ffi::c_int, core::ptr::addr_of_mut!(lf) as LPVOID);
    lf.lfWeight = FW_NORMAL as LONG;
    lf.lfItalic = FALSE as BYTE;
    lf.lfUnderline = FALSE as BYTE;

    (*pHHInfo).hFont = CreateFontIndirectW(core::ptr::addr_of_mut!(lf));
}

unsafe extern "C" fn HH_InitRequiredControls(dwControls: DWORD) {
    let mut icex: INITCOMMONCONTROLSEX = core::mem::zeroed();
    icex.dwSize = core::mem::size_of::<INITCOMMONCONTROLSEX>() as DWORD;
    icex.dwICC = dwControls;
    InitCommonControlsEx(core::ptr::addr_of_mut!(icex));
}

unsafe extern "C" fn CreateViewer(pHHInfo: *mut HHInfo) -> BOOL {
    HH_CreateFont(pHHInfo);

    if HH_CreateHelpWindow(pHHInfo) == 0 {
        return (FALSE) as BOOL;
    }

    HH_InitRequiredControls(ICC_BAR_CLASSES);

    if HH_AddToolbar(pHHInfo) == 0 {
        return (FALSE) as BOOL;
    }

    HH_RegisterChildWndClass(pHHInfo);

    if HH_AddNavigationPane(pHHInfo) == 0 {
        return (FALSE) as BOOL;
    }

    HH_RegisterSizeBarClass(pHHInfo);

    if HH_AddSizeBar(pHHInfo) == 0 {
        return (FALSE) as BOOL;
    }

    if HH_AddHTMLPane(pHHInfo) == 0 {
        return (FALSE) as BOOL;
    }

    if AddContentTab(pHHInfo) == 0 {
        return (FALSE) as BOOL;
    }

    if AddIndexTab(pHHInfo) == 0 {
        return (FALSE) as BOOL;
    }

    if AddIndexPopup(pHHInfo) == 0 {
        return (FALSE) as BOOL;
    }

    if AddSearchTab(pHHInfo) == 0 {
        return (FALSE) as BOOL;
    }

    InitContent(pHHInfo);
    InitIndex(pHHInfo);

    (*pHHInfo).viewer_initialized = (TRUE as i32);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn wintype_stringsW_free(stringsW: *mut wintype_stringsW) {
    free((*stringsW).pszType as *mut ::core::ffi::c_void);
    free((*stringsW).pszCaption as *mut ::core::ffi::c_void);
    free((*stringsW).pszToc as *mut ::core::ffi::c_void);
    free((*stringsW).pszIndex as *mut ::core::ffi::c_void);
    free((*stringsW).pszFile as *mut ::core::ffi::c_void);
    free((*stringsW).pszHome as *mut ::core::ffi::c_void);
    free((*stringsW).pszJump1 as *mut ::core::ffi::c_void);
    free((*stringsW).pszJump2 as *mut ::core::ffi::c_void);
    free((*stringsW).pszUrlJump1 as *mut ::core::ffi::c_void);
    free((*stringsW).pszUrlJump2 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn wintype_stringsA_free(stringsA: *mut wintype_stringsA) {
    free((*stringsA).pszType as *mut core::ffi::c_void);
    free((*stringsA).pszCaption as *mut core::ffi::c_void);
    free((*stringsA).pszToc as *mut core::ffi::c_void);
    free((*stringsA).pszIndex as *mut core::ffi::c_void);
    free((*stringsA).pszFile as *mut core::ffi::c_void);
    free((*stringsA).pszHome as *mut core::ffi::c_void);
    free((*stringsA).pszJump1 as *mut core::ffi::c_void);
    free((*stringsA).pszJump2 as *mut core::ffi::c_void);
    free((*stringsA).pszUrlJump1 as *mut core::ffi::c_void);
    free((*stringsA).pszUrlJump2 as *mut core::ffi::c_void);
    free((*stringsA).pszCustomTabs as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ReleaseHelpViewer(info: *mut HHInfo) {
    if info.is_null() {
        return;
    }

    list_remove(core::ptr::addr_of_mut!((*info).entry));

    wintype_stringsA_free(core::ptr::addr_of_mut!((*info).stringsA));
    wintype_stringsW_free(core::ptr::addr_of_mut!((*info).stringsW));

    if !(*info).pCHMInfo.is_null() {
        CloseCHM((*info).pCHMInfo);
    }

    ReleaseWebBrowser(info);
    ReleaseContent(info);
    ReleaseIndex(info);
    ReleaseSearch(info);

    if !(*info).contents.hImageList.is_null() {
        ImageList_Destroy((*info).contents.hImageList);
    }
    if !(*info).WinType.hwndHelp.is_null() {
        DestroyWindow((*info).WinType.hwndHelp);
    }

    free(info as *mut core::ffi::c_void);
    OleUninitialize();
}
#[no_mangle]
pub unsafe extern "C" fn CreateHelpViewer(mut info: *mut HHInfo, filename: LPCWSTR, caller: HWND) -> *mut HHInfo {
    let mut tmp_info: *mut HHInfo = core::ptr::null_mut();
    let mut i: u32;

    if info.is_null() {
        info = calloc(1 as usize, core::mem::size_of::<HHInfo>() as usize) as *mut HHInfo;
        list_add_tail(core::ptr::addr_of_mut!(window_list), core::ptr::addr_of_mut!((*info).entry));
    }

    /* Set the invalid tab ID (-1) as the default value for all
     * of the tabs, this matches a failed TCM_INSERTITEM call.
     */
    i = 0 as u32;
    while (i as usize) < ARRAY_SIZE!((*info).tabs) as usize {
        (*info).tabs[i as usize].id = -(1 as core::ffi::c_int) as DWORD;
        i = i.wrapping_add(1);
    }

    OleInitialize(core::ptr::null_mut());

    (*info).pCHMInfo = OpenCHM(filename);
    if (*info).pCHMInfo.is_null() {
        ReleaseHelpViewer(info);
        return core::ptr::null_mut();
    }

    if LoadWinTypeFromCHM(info) == 0 {
        ReleaseHelpViewer(info);
        return core::ptr::null_mut();
    }
    (*info).WinType.hwndCaller = caller;

    /* If the window is already open then load the file in that existing window */
    tmp_info = find_window((*info).WinType.pszType as *const WCHAR);
    if !tmp_info.is_null() && tmp_info != info {
        ReleaseHelpViewer(info);
        return CreateHelpViewer(tmp_info, filename, caller);
    }

    if (*info).viewer_initialized == 0 && CreateViewer(info) == 0 {
        ReleaseHelpViewer(info);
        return core::ptr::null_mut();
    }

    return info;
}

unsafe extern "C" fn find_html_symbol(
    entity: *const core::ffi::c_char,
    entity_len: core::ffi::c_int,
) -> core::ffi::c_char {
    let mut max: core::ffi::c_int = (ARRAY_SIZE!(html_encoded_symbols) as core::ffi::c_int) - 1;
    let mut min: core::ffi::c_int = 0;
    let mut dir: core::ffi::c_int;

    while min <= max {
        let pos: core::ffi::c_int = (min + max) / 2;
        let encoded_symbol: *const core::ffi::c_char = html_encoded_symbols[pos as usize].html_code;
        dir = strncmp(encoded_symbol, entity, entity_len as usize);
        if dir == 0 && *encoded_symbol.offset(entity_len as isize) == 0 {
            return html_encoded_symbols[pos as usize].ansi_symbol;
        }
        if dir < 0 {
            min = pos + 1;
        } else {
            max = pos - 1;
        }
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn decode_html(html_fragment: *const ::core::ffi::c_char, html_fragment_len: ::core::ffi::c_int, code_page: UINT) -> *mut WCHAR {
    let mut h: *const ::core::ffi::c_char = html_fragment;
    let mut amp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut sem: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut symbol: ::core::ffi::c_char = 0;
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: ::core::ffi::c_int = 0;
    let mut tmp_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut unicode_text: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

    tmp = malloc(
        (html_fragment_len + 1 as ::core::ffi::c_int) as size_t,
    ) as *mut ::core::ffi::c_char;
    while 1 != 0 {
        symbol = 0 as ::core::ffi::c_char;
        amp = memchr(
            h as *const ::core::ffi::c_void,
            '&' as i32,
            html_fragment
                .offset(html_fragment_len as isize)
                .offset_from(h) as ::core::ffi::c_longlong as size_t,
        ) as *const ::core::ffi::c_char;
        if amp.is_null() {
            break;
        }
        len = amp.offset_from(h) as ::core::ffi::c_longlong as ::core::ffi::c_int;
        memcpy(
            tmp.offset(tmp_len as isize) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            h as *const ::core::ffi::c_void,
            len as size_t,
        );
        tmp_len += len;
        amp = amp.offset(1);
        sem = memchr(
            amp as *const ::core::ffi::c_void,
            ';' as i32,
            html_fragment
                .offset(html_fragment_len as isize)
                .offset_from(amp) as ::core::ffi::c_longlong as size_t,
        ) as *const ::core::ffi::c_char;
        if sem.is_null() {
            h = amp;
            let fresh0 = tmp_len;
            tmp_len = tmp_len + 1;
            *tmp.offset(fresh0 as isize) = '&' as i32 as ::core::ffi::c_char;
            continue;
        }
        len = sem.offset_from(amp) as ::core::ffi::c_longlong as ::core::ffi::c_int;
        if *amp.offset(0 as isize) as ::core::ffi::c_int == '#' as i32 {
            let mut endnum: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut tmp: ::core::ffi::c_int = 0;
            tmp = strtol(
                amp,
                &raw mut endnum,
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_char as ::core::ffi::c_int;
            if endnum == sem as *mut ::core::ffi::c_char {
                symbol = tmp as ::core::ffi::c_char;
            }
        } else {
            symbol = find_html_symbol(amp, len);
        }
        if symbol == 0 {
            h = amp;
            let fresh1 = tmp_len;
            tmp_len = tmp_len + 1;
            *tmp.offset(fresh1 as isize) = '&' as i32 as ::core::ffi::c_char;
            continue;
        }
        h = sem.offset(1 as isize);
        let fresh2 = tmp_len;
        tmp_len = tmp_len + 1;
        *tmp.offset(fresh2 as isize) = symbol;
    }
    len = (html_fragment_len as ::core::ffi::c_longlong
        - h.offset_from(html_fragment) as ::core::ffi::c_longlong) as ::core::ffi::c_int;
    memcpy(
        tmp.offset(tmp_len as isize) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        h as *const ::core::ffi::c_void,
        len as size_t,
    );
    tmp_len += len;
    let fresh3 = tmp_len;
    tmp_len = tmp_len + 1;
    *tmp.offset(fresh3 as isize) = 0 as ::core::ffi::c_char;

    len = MultiByteToWideChar(
        code_page,
        0 as DWORD,
        tmp as LPCSTR,
        tmp_len,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );
    unicode_text = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    MultiByteToWideChar(
        code_page,
        0 as DWORD,
        tmp as LPCSTR,
        tmp_len,
        unicode_text as LPWSTR,
        len,
    );
    free(tmp as *mut ::core::ffi::c_void);
    return unicode_text;
}
#[no_mangle]
pub unsafe extern "C" fn find_window(window: *const WCHAR) -> *mut HHInfo {
    let mut info: *mut HHInfo = core::ptr::null_mut::<HHInfo>();
    info = (window_list.next as *mut u8).offset(-(core::mem::offset_of!(HHInfo, entry) as isize)) as *mut HHInfo;
    while core::ptr::addr_of_mut!((*info).entry) != core::ptr::addr_of_mut!(window_list) {
        if lstrcmpW((*info).WinType.pszType, window as LPCWSTR) == 0 {
            return info;
        }
        info = ((*info).entry.next as *mut u8).offset(-(core::mem::offset_of!(HHInfo, entry) as isize)) as *mut HHInfo;
    }
    return core::ptr::null_mut::<HHInfo>();
}
