use crate::msxml3::bsc::bind_url;
use crate::msxml3::bsc::create_moniker_from_url;
use crate::msxml3::bsc::detach_bsc;
use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::domdoc::dom_document_create;
use crate::msxml3::domdoc::domdoc;
use crate::msxml3::saxreader::enumeration;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::saxreader::stream_wrapper_create;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub x: [xmlChar; 16],
    pub w: [WCHAR; 16],
}

static mut XSD_schema: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"schema\0") };

static mut XSD_nsURI: [xmlChar; 33] = unsafe {
    ::core::mem::transmute::<[u8; 33], [xmlChar; 33]>(*b"http://www.w3.org/2001/XMLSchema\0")
};

static mut XDR_schema: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"Schema\0") };

static mut XDR_nsURI: [xmlChar; 35] = unsafe {
    ::core::mem::transmute::<[u8; 35], [xmlChar; 35]>(*b"urn:schemas-microsoft-com:xml-data\0")
};

static mut DT_nsURI: [xmlChar; 36] = unsafe {
    ::core::mem::transmute::<[u8; 36], [xmlChar; 36]>(*b"urn:schemas-microsoft-com:datatypes\0")
};

static mut datatypes_src: *mut xmlChar = ::core::ptr::null::<xmlChar>() as *mut xmlChar;

static mut datatypes_len: ::core::ffi::c_int = 0;

static mut datatypes_handle: HGLOBAL =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut datatypes_rsrc: HRSRC = ::core::ptr::null::<HRSRC__>() as *mut HRSRC__;

static mut datatypes_schema: xmlSchemaPtr = ::core::ptr::null::<xmlSchema>() as *mut xmlSchema;

static mut emptyW: [WCHAR; 1] = [0 as ::core::ffi::c_int as WCHAR];

static mut schema_cache_se_tids: [tid_t; 3] = [
    IXMLDOMSchemaCollection_tid,
    IXMLDOMSchemaCollection2_tid,
    NULL_tid,
];

static mut hash_assoc_values: [BYTE; 256] = [
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    55 as ::core::ffi::c_int as BYTE,
    45 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    5 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    5 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    20 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    15 as ::core::ffi::c_int as BYTE,
    5 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    5 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    20 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    15 as ::core::ffi::c_int as BYTE,
    5 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
    116 as ::core::ffi::c_int as BYTE,
];

static mut schemacache_enumvariant: enumvariant_funcs = unsafe {
    enumvariant_funcs {
        get_item: Some(
            schema_cache_get_item
                as unsafe extern "C" fn(*mut IUnknown, LONG, *mut VARIANT) -> HRESULT,
        ),
        next: None,
    }
};

static mut DT_string_table: [C2RustUnnamed_18; 36] = unsafe {
    [
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"bin.base64\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"b\0i\0n\0.\0b\0a\0s\0e\x006\x004\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"bin.hex\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"b\0i\0n\0.\0h\0e\0x\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"boolean\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"b\0o\0o\0l\0e\0a\0n\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"char\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"c\0h\0a\0r\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"date\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"d\0a\0t\0e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"date.tz\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"d\0a\0t\0e\0.\0t\0z\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"dateTime\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"d\0a\0t\0e\0T\0i\0m\0e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"dateTime.tz\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"d\0a\0t\0e\0T\0i\0m\0e\0.\0t\0z\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"entity\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"e\0n\0t\0i\0t\0y\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"entities\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"e\0n\0t\0i\0t\0i\0e\0s\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"enumeration\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"e\0n\0u\0m\0e\0r\0a\0t\0i\0o\0n\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"fixed.14.4\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"f\0i\0x\0e\0d\0.\x001\x004\0.\x004\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"float\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"f\0l\0o\0a\0t\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(
                *b"i1\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"i\x001\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(
                *b"i2\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"i\x002\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(
                *b"i4\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"i\x004\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(
                *b"i8\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"i\08\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(
                *b"id\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"i\0d\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"idref\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"i\0d\0r\0e\0f\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"idrefs\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"i\0d\0r\0e\0f\0s\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"int\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"i\0n\0t\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"nmtoken\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"n\0m\0t\0o\0k\0e\0n\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"nmtokens\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"n\0m\0t\0o\0k\0e\0n\0s\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"notation\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"n\0o\0t\0a\0t\0i\0o\0n\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"number\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"n\0u\0m\0b\0e\0r\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(
                *b"r4\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"r\x004\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(
                *b"r8\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"r\08\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"string\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"s\0t\0r\0i\0n\0g\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"time\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"t\0i\0m\0e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"time.tz\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"t\0i\0m\0e\0.\0t\0z\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"ui1\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"u\0i\x001\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"ui2\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"u\0i\x002\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"ui4\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"u\0i\x004\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"ui8\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"u\0i\08\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"uri\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"u\0r\0i\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
        C2RustUnnamed_18 {
            x: ::core::mem::transmute::<[u8; 16], [xmlChar; 16]>(*b"uuid\0\0\0\0\0\0\0\0\0\0\0\0"),
            w: ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
                *b"u\0u\0i\0d\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
        },
    ]
};

static mut DT_lookup_table: [XDR_DT; 116] = [
    DT_INVALID,
    DT_INVALID,
    DT_I8,
    DT_UI8,
    DT_TIME,
    DT_INVALID,
    DT_INVALID,
    DT_I4,
    DT_UI4,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_R8,
    DT_URI,
    DT_INVALID,
    DT_FLOAT,
    DT_INVALID,
    DT_R4,
    DT_INT,
    DT_CHAR,
    DT_INVALID,
    DT_ENTITY,
    DT_ID,
    DT_ENTITIES,
    DT_UUID,
    DT_INVALID,
    DT_INVALID,
    DT_TIME_TZ,
    DT_INVALID,
    DT_DATE,
    DT_INVALID,
    DT_NUMBER,
    DT_BIN_HEX,
    DT_DATETIME,
    DT_INVALID,
    DT_IDREF,
    DT_IDREFS,
    DT_BOOLEAN,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_STRING,
    DT_NMTOKEN,
    DT_NMTOKENS,
    DT_INVALID,
    DT_BIN_BASE64,
    DT_INVALID,
    DT_I2,
    DT_UI2,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_DATE_TZ,
    DT_NOTATION,
    DT_INVALID,
    DT_INVALID,
    DT_DATETIME_TZ,
    DT_I1,
    DT_UI1,
    DT_INVALID,
    DT_INVALID,
    DT_ENUMERATION,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_INVALID,
    DT_FIXED_14_4,
];

static mut _external_entity_loader: xmlExternalEntityLoader = None;

static mut schemacache_iface_tids: [tid_t; 2] = [IXMLDOMSchemaCollection2_tid, NULL_tid];

static mut schemacache_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMSchemaCollection2_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const schemacache_iface_tids as *const tid_t,
    }
};

pub const DEFAULT_HASHTABLE_SIZE: i32 = 17;

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug-channel macro, handled by the crate's debug setup.
// COBJMACROS: configuration define with no value, nothing to emit.
// XDR_to_XSD_doc: prototype only, no definition to emit.

pub type CacheEntryType = i32;
pub const CacheEntryType_Invalid: i32 = 0;
pub const CacheEntryType_XDR: i32 = 1;
pub const CacheEntryType_XSD: i32 = 2;
pub const CacheEntryType_NS: i32 = 3;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct schema_cache {
    pub dispex: DispatchEx,
    pub IXMLDOMSchemaCollection2_iface: IXMLDOMSchemaCollection2,
    pub refcount: LONG,

    pub version: MSXML_VERSION,
    pub cache: xmlHashTablePtr,
    pub uris: *mut *mut xmlChar,
    pub allocated: i32,
    pub count: i32,

    pub validateOnLoad: VARIANT_BOOL,
    pub read_only: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct cache_entry {
    pub type_: CacheEntryType,
    pub schema: xmlSchemaPtr,
    pub doc: xmlDocPtr,
    pub ref_: LONG,
}

pub const DT_MIN_STR_LEN: i32 = 2;
pub const DT_MAX_STR_LEN: i32 = 11;
pub const DT_MIN_HASH_VALUE: i32 = 2;
pub const DT_MAX_HASH_VALUE: i32 = 115;

// DT_ENTRY(name): function-like macro, skipped.
// DT_string_table, DT_lookup_table, hash_assoc_values, schemacache_enumvariant,
// schema_cache_se_tids, schemacache_iface_tids, schemacache_dispex, XSD_schema,
// XSD_nsURI, XDR_schema, XDR_nsURI, DT_nsURI, emptyW: c2rust file-scope data, not emitted here.

// XMLDOMSchemaCollection2Vtbl: COM vtable table, generated by vtbl_gen.py, skipped.

#[no_mangle]
unsafe extern "C" fn parser_error_v(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) {
    let mut ap: va_list = *(ap_list as *mut va_list);

    wineXmlCallbackLog(
        b"Schema_parse\0" as *const u8 as *const ::core::ffi::c_char,
        XML_ERR_ERROR,
        msg,
        ap,
    );
}



#[no_mangle]
unsafe extern "C" fn parser_warning_v(ctx: *mut core::ffi::c_void, msg: *const core::ffi::c_char, ap_list: *mut ::core::ffi::c_void) {
    let mut ap: va_list = *(ap_list as *mut va_list);

    LIBXML2_CALLBACK_WARN!(Schema_parse, msg, ap);

}



unsafe extern "C" fn parser_serror(ctx: *mut ::core::ffi::c_void, err: *const xmlError) {
    wineXmlCallbackError(
        b"Schema_parse\0" as *const u8 as *const ::core::ffi::c_char,
        err,
    );
}

unsafe extern "C" fn Schema_parse(mut spctx: xmlSchemaParserCtxtPtr) -> xmlSchemaPtr {
    TRACE!("(%p)\n", spctx);
    xmlSchemaSetParserErrors(
        spctx,
        Some(
            parser_error
                as unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *const core::ffi::c_char,
                    ...
                ) -> (),
        ),
        Some(
            parser_warning
                as unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *const core::ffi::c_char,
                    ...
                ) -> (),
        ),
        core::ptr::null_mut(),
    );
    xmlSchemaSetParserStructuredErrors(
        spctx,
        Some(
            parser_serror as unsafe extern "C" fn(*mut core::ffi::c_void, *const xmlError) -> (),
        ),
        core::ptr::null_mut(),
    );
    return xmlSchemaParse(spctx);
}

#[no_mangle]
unsafe extern "C" fn validate_error_v(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) {
    let mut ap: va_list = *(ap_list as *mut va_list);

    wineXmlCallbackLog(
        b"Schema_validate_tree\0" as *const u8 as *const ::core::ffi::c_char,
        XML_ERR_ERROR,
        msg,
        ap,
    );
}



#[no_mangle]
unsafe extern "C" fn validate_warning_v(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) {
    let mut ap: va_list = *(ap_list as *mut va_list);

    wineXmlCallbackLog(
        b"Schema_validate_tree\0" as *const u8 as *const ::core::ffi::c_char,
        XML_ERR_WARNING,
        msg,
        ap,
    );
}



unsafe extern "C" fn validate_serror(ctx: *mut ::core::ffi::c_void, err: *const xmlError) {
    wineXmlCallbackError(
        b"Schema_validate_tree\0" as *const u8 as *const ::core::ffi::c_char,
        err,
    );
}

unsafe extern "C" fn schema_cache_get_item(
    mut iface: *mut IUnknown,
    mut index: LONG,
    mut item: *mut VARIANT,
) -> HRESULT {
    (*item).n1.n2.vt = VT_BSTR as ::core::ffi::c_int as VARTYPE;
    return IXMLDOMSchemaCollection2_get_namespaceURI(
        iface as *mut IXMLDOMSchemaCollection2,
        index,
        &raw mut (*item).n1.n2.n3.bstrVal,
    );
}

unsafe extern "C" fn Schema_validate_tree(mut schema: xmlSchemaPtr, mut tree: xmlNodePtr) -> HRESULT {
    let mut svctx: xmlSchemaValidCtxtPtr = ::core::ptr::null_mut::<xmlSchemaValidCtxt>();
    let mut err: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p, %p)\n", schema, tree);
    svctx = xmlSchemaNewValidCtxt(schema);
    xmlSchemaSetValidErrors(
        svctx,
        Some(
            validate_error
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
        Some(
            validate_warning
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
        NULL,
    );
    xmlSchemaSetValidStructuredErrors(
        svctx,
        Some(
            validate_serror
                as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlError) -> (),
        ),
        NULL,
    );
    if (*tree).type_ as ::core::ffi::c_uint == XML_DOCUMENT_NODE as ::core::ffi::c_uint {
        err = xmlSchemaValidateDoc(svctx, tree as xmlDocPtr);
    } else {
        err = xmlSchemaValidateOneElement(svctx, tree);
    }
    xmlSchemaFreeValidCtxt(svctx);
    return if err != 0 { S_FALSE } else { S_OK };
}

unsafe extern "C" fn dt_hash(str: *const xmlChar, len: ::core::ffi::c_int) -> DWORD {
    let mut hval: DWORD = (if len == -1 {
        xmlStrlen(str)
    } else {
        len
    }) as DWORD;

    // Entry state for the switch: 0 = default, 1..=10 = case bodies in C order.
    let mut at: u8 = if hval == 10 {
        1
    } else if hval == 9 {
        2
    } else if hval == 8 {
        3
    } else if hval == 7 {
        4
    } else if hval == 6 {
        5
    } else if hval == 5 {
        6
    } else if hval == 4 {
        7
    } else if hval == 3 {
        8
    } else if hval == 2 {
        9
    } else if hval == 1 {
        10
    } else {
        0
    };

    loop {
        match at {
            0 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(10 as isize) as usize] as DWORD,
                );
                // FALLTHROUGH
                at = 1;
                continue;
            }
            1 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(9 as isize) as usize] as DWORD,
                );
                at = 2;
                continue;
            }
            2 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(8 as isize) as usize] as DWORD,
                );
                at = 3;
                continue;
            }
            3 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(7 as isize) as usize] as DWORD,
                );
                at = 4;
                continue;
            }
            4 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(6 as isize) as usize] as DWORD,
                );
                at = 5;
                continue;
            }
            5 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(5 as isize) as usize] as DWORD,
                );
                at = 6;
                continue;
            }
            6 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(4 as isize) as usize] as DWORD,
                );
                at = 7;
                continue;
            }
            7 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(3 as isize) as usize] as DWORD,
                );
                at = 8;
                continue;
            }
            8 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(2 as isize) as usize] as DWORD,
                );
                at = 9;
                continue;
            }
            9 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(1 as isize) as usize] as DWORD,
                );
                at = 10;
                continue;
            }
            10 => {
                hval = hval.wrapping_add(
                    hash_assoc_values[*str.offset(0 as isize) as usize] as DWORD,
                );
                break;
            }
            _ => break,
        }
    }
    return hval;
}

unsafe extern "C" fn dt_hash_bstr(bstr: *const OLECHAR, len: ::core::ffi::c_int) -> DWORD {
    let mut hval: DWORD = (if len == -1 {
        lstrlenW(bstr as LPCWSTR)
    } else {
        len
    }) as DWORD;

    let mut at: u8 = match hval {
        10 => 1,
        9 => 2,
        8 => 3,
        7 => 4,
        6 => 5,
        5 => 6,
        4 => 7,
        3 => 8,
        2 => 9,
        1 => 10,
        _ => 0,
    };

    loop {
        match at {
            0 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(10 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(10 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 1;
                continue;
            }
            1 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(9 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(9 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 2;
                continue;
            }
            2 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(8 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(8 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 3;
                continue;
            }
            3 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(7 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(7 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 4;
                continue;
            }
            4 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(6 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(6 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 5;
                continue;
            }
            5 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(5 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(5 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 6;
                continue;
            }
            6 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(4 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(4 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 7;
                continue;
            }
            7 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(3 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(3 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 8;
                continue;
            }
            8 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(2 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(2 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 9;
                continue;
            }
            9 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(1 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(1 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                at = 10;
                continue;
            }
            10 => {
                hval = hval.wrapping_add(
                    (if (*bstr.offset(0 as isize) as ::core::ffi::c_int
                        & 0xFF00)
                        != 0
                    {
                        116 as ::core::ffi::c_int
                    } else {
                        hash_assoc_values[*bstr.offset(0 as isize) as usize]
                            as ::core::ffi::c_int
                    }) as DWORD,
                );
                break;
            }
            _ => break,
        }
    }
    return hval;
}
#[no_mangle]
pub unsafe extern "C" fn str_to_dt(str: *const xmlChar, len: ::core::ffi::c_int) -> XDR_DT {
    let hash: DWORD = dt_hash(str, len);
    let mut dt: XDR_DT = DT_INVALID;

    if hash <= DT_MAX_HASH_VALUE as DWORD {
        dt = DT_lookup_table[hash as usize];
    }

    if dt as ::core::ffi::c_int != DT_INVALID as ::core::ffi::c_int
        && xmlStrcasecmp(
            str,
            &raw const (*(&raw const DT_string_table as *const C2RustUnnamed_18)
                .offset(dt as isize))
            .x as *const xmlChar,
        ) == 0 as ::core::ffi::c_int
    {
        return dt;
    }

    return DT_INVALID;
}
#[no_mangle]
pub unsafe extern "C" fn bstr_to_dt(bstr: *const OLECHAR, len: ::core::ffi::c_int) -> XDR_DT {
    let hash: DWORD = dt_hash_bstr(bstr, len);
    let mut dt: XDR_DT = DT_INVALID;

    if hash <= (DT_MAX_HASH_VALUE as DWORD) {
        dt = DT_lookup_table[hash as usize];
    }

    if dt != DT_INVALID
        && wcsicmp(bstr, DT_string_table[dt as usize].w.as_ptr()) == 0
    {
        return dt;
    }

    DT_INVALID
}
#[no_mangle]
pub unsafe extern "C" fn dt_to_str(dt: XDR_DT) -> *const xmlChar {
    if dt as i32 == DT_INVALID {
        return core::ptr::null();
    }
    return (*(core::ptr::addr_of!(DT_string_table) as *const C2RustUnnamed_18).offset(dt as isize))
        .x
        .as_ptr();
}
#[no_mangle]
pub unsafe extern "C" fn dt_to_bstr(dt: XDR_DT) -> *const OLECHAR {
    if dt == DT_INVALID {
        return core::ptr::null();
    }

    return core::ptr::addr_of!((*(core::ptr::addr_of!(DT_string_table) as *const C2RustUnnamed_18).offset(dt as isize)).w) as *const OLECHAR;
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_dt(dt: XDR_DT) -> *const ::core::ffi::c_char {
    return debugstr_a(
        if dt as ::core::ffi::c_int != DT_INVALID as ::core::ffi::c_int {
            &raw const (*(&raw const DT_string_table as *const C2RustUnnamed_18)
                .offset(dt as isize))
            .x as *const xmlChar as *const ::core::ffi::c_char
        } else {
            ::core::ptr::null::<::core::ffi::c_char>()
        },
    );
}
#[no_mangle]
pub unsafe extern "C" fn dt_validate(dt: XDR_DT, contentW: *const WCHAR) -> HRESULT {
    let mut tmp_doc: xmlDocPtr;
    let mut content: *mut xmlChar;
    let mut node: xmlNodePtr;
    let mut ns: xmlNsPtr;
    let mut hr: HRESULT;

    if datatypes_schema.is_null() {
        let mut spctx: xmlSchemaParserCtxtPtr;
        assert!(!datatypes_src.is_null());
        spctx = xmlSchemaNewMemParserCtxt(datatypes_src as *const ::core::ffi::c_char, datatypes_len);
        datatypes_schema = Schema_parse(spctx);
        xmlSchemaFreeParserCtxt(spctx);
    }

    match dt as ::core::ffi::c_int {
        DT_INVALID => {
            return E_FAIL;
        }
        DT_BIN_BASE64
        | DT_BIN_HEX
        | DT_BOOLEAN
        | DT_CHAR
        | DT_DATE
        | DT_DATE_TZ
        | DT_DATETIME
        | DT_DATETIME_TZ
        | DT_FIXED_14_4
        | DT_FLOAT
        | DT_I1
        | DT_I2
        | DT_I4
        | DT_I8
        | DT_INT
        | DT_NMTOKEN
        | DT_NMTOKENS
        | DT_NUMBER
        | DT_R4
        | DT_R8
        | DT_STRING
        | DT_TIME
        | DT_TIME_TZ
        | DT_UI1
        | DT_UI2
        | DT_UI4
        | DT_UI8
        | DT_URI
        | DT_UUID => {
            if datatypes_schema.is_null() {
                ERR!(
                    "failed to load schema for urn:schemas-microsoft-com:datatypes, \
                     you're probably using an old version of libxml2: LIBXML_DOTTED_VERSION\n"
                );

                /* Hopefully they don't need much in the way of XDR datatypes support... */
                return S_OK;
            }

            if !contentW.is_null() && *contentW != 0 {
                content = xmlchar_from_wchar(contentW);

                tmp_doc = xmlNewDoc(core::ptr::null());
                node = xmlNewChild(
                    tmp_doc as xmlNodePtr,
                    core::ptr::null_mut(),
                    dt_to_str(dt),
                    content,
                );
                ns = xmlNewNs(node, core::ptr::addr_of!(DT_nsURI) as *const xmlChar, b"dt\0".as_ptr() as *const xmlChar);
                xmlSetNs(node, ns);
                xmlDocSetRootElement(tmp_doc, node);

                hr = Schema_validate_tree(datatypes_schema, tmp_doc as xmlNodePtr);
                xmlFreeDoc(tmp_doc);

                free((content).cast());
            } else {
                /* probably the node is being created manually and has no content yet */
                hr = S_OK;
            }
            return hr;
        }
        _ => {
            FIXME!("need to handle dt:%s\n", debugstr_dt(dt));
            return S_OK;
        }
    }
}

unsafe extern "C" fn get_node_nsURI(node: xmlNodePtr) -> *const xmlChar {
    return if !(*node).ns.is_null() {
        (*(*node).ns).href
    } else {
        core::ptr::null::<xmlChar>()
    };
}

unsafe extern "C" fn get_entry(
    mut This: *mut schema_cache,
    mut nsURI: *const xmlChar,
) -> *mut cache_entry {
    return (if nsURI.is_null() {
        xmlHashLookup(
            (*This).cache,
            b"\0" as *const u8 as *const ::core::ffi::c_char as *mut xmlChar,
        )
    } else {
        xmlHashLookup((*This).cache, nsURI)
    }) as *mut cache_entry;
}

unsafe extern "C" fn get_node_schema(This: *mut schema_cache, node: xmlNodePtr) -> xmlSchemaPtr {
    let entry: *mut cache_entry = get_entry(This, get_node_nsURI(node));
    return if entry.is_null() {
        core::ptr::null_mut()
    } else {
        (*entry).schema
    };
}

unsafe extern "C" fn external_entity_loader(
    URL: *const core::ffi::c_char,
    ID: *const core::ffi::c_char,
    ctxt: xmlParserCtxtPtr,
) -> xmlParserInputPtr {
    let mut input: xmlParserInputPtr = core::ptr::null_mut();

    assert!(!MSXML_hInstance.is_null());
    assert!(!datatypes_rsrc.is_null());
    assert!(!datatypes_handle.is_null());
    assert!(!datatypes_src.is_null());

    /* TODO: if the desired schema is in the cache, load it from there */
    if lstrcmpA(URL, b"urn:schemas-microsoft-com:datatypes\0".as_ptr() as LPCSTR) == 0
    {
        input = xmlNewStringInputStream(ctxt, datatypes_src);
    }
    else
    {
        input = (_external_entity_loader.unwrap_unchecked())(URL, ID, ctxt);
    }

    return input;
}
#[no_mangle]
pub unsafe extern "C" fn schemasInit() {
    let mut buf: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    datatypes_rsrc = FindResourceA(
        MSXML_hInstance as HMODULE,
        b"DATATYPES\0".as_ptr() as LPCSTR,
        b"XML\0".as_ptr() as LPCSTR,
    );
    if datatypes_rsrc.is_null() {
        return;
    }
    datatypes_handle = LoadResource(MSXML_hInstance, datatypes_rsrc);
    if datatypes_handle.is_null() {
        return;
    }
    buf = LockResource(datatypes_handle) as *mut xmlChar;
    datatypes_len = SizeofResource(MSXML_hInstance, datatypes_rsrc) as i32;

    /* Resource is loaded as raw data,
     * need a null-terminated string */
    while *buf.offset((datatypes_len - 1) as isize) as i32 != '>' as i32 {
        datatypes_len -= 1;
    }
    datatypes_src = malloc((datatypes_len + 1) as size_t) as *mut xmlChar;
    memcpy(
        datatypes_src as *mut core::ffi::c_void,
        buf as *const core::ffi::c_void,
        datatypes_len as size_t,
    );
    *datatypes_src.offset(datatypes_len as isize) = 0 as xmlChar;

    if xmlGetExternalEntityLoader()
        != Some(
            external_entity_loader
                as unsafe extern "C" fn(
                    *const core::ffi::c_char,
                    *const core::ffi::c_char,
                    xmlParserCtxtPtr,
                ) -> xmlParserInputPtr,
        )
    {
        _external_entity_loader = xmlGetExternalEntityLoader();
        xmlSetExternalEntityLoader(Some(
            external_entity_loader
                as unsafe extern "C" fn(
                    *const core::ffi::c_char,
                    *const core::ffi::c_char,
                    xmlParserCtxtPtr,
                ) -> xmlParserInputPtr,
        ));
    }
}

#[no_mangle]
pub unsafe extern "C" fn schemasCleanup() {
    xmlSchemaFree(datatypes_schema);
    free(datatypes_src as *mut core::ffi::c_void);
    xmlSetExternalEntityLoader(_external_entity_loader);
}

unsafe extern "C" fn cache_entry_add_ref(entry: *mut cache_entry) -> LONG {
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*entry).ref_));
    return ref_0;
}

unsafe extern "C" fn cache_entry_release(entry: *mut cache_entry) -> LONG {
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*entry).ref_) as *mut core::ffi::c_long) as LONG;
    if ref_0 == 0 {
        if (*entry).type_ as core::ffi::c_uint == CacheEntryType_XSD as core::ffi::c_uint {
            (*(*entry).schema).doc = core::ptr::null_mut::<xmlDoc>();
            xmlSchemaFree((*entry).schema);
        } else if (*entry).type_ as core::ffi::c_uint == CacheEntryType_XDR as core::ffi::c_uint {
            (*(*entry).schema).doc = core::ptr::null_mut::<xmlDoc>();
            xmlSchemaFree((*entry).schema);
        }
        free(entry as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "C" fn impl_from_IXMLDOMSchemaCollection2(
    mut iface: *mut IXMLDOMSchemaCollection2,
) -> *mut schema_cache {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(schema_cache, IXMLDOMSchemaCollection2_iface),
    ) as *mut schema_cache;
}

unsafe extern "C" fn impl_from_IXMLDOMSchemaCollection(
    mut iface: *mut IXMLDOMSchemaCollection,
) -> *mut schema_cache {
    return (iface as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(schema_cache, IXMLDOMSchemaCollection2_iface) as ULONG_PTR)
        as *mut schema_cache;
}

unsafe extern "C" fn unsafe_impl_from_IXMLDOMSchemaCollection(
    mut iface: *mut IXMLDOMSchemaCollection,
) -> *mut schema_cache {
    return if (*iface).lpVtbl
        == &raw const XMLDOMSchemaCollection2Vtbl as *mut ::core::ffi::c_void
            as *const IXMLDOMSchemaCollectionVtbl
    {
        impl_from_IXMLDOMSchemaCollection(iface)
    } else {
        ::core::ptr::null_mut::<schema_cache>()
    };
}

unsafe extern "C" fn cache_type_from_xmlDocPtr(mut schema: xmlDocPtr) -> CacheEntryType {
    let mut root: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    if !schema.is_null() {
        root = xmlDocGetRootElement(schema as *const xmlDoc);
    }
    if !root.is_null() && !(*root).ns.is_null() {
        if xmlStrEqual((*root).name, core::ptr::addr_of!(XDR_schema) as *const xmlChar) != 0
            && xmlStrEqual((*(*root).ns).href, core::ptr::addr_of!(XDR_nsURI) as *const xmlChar) != 0
        {
            return CacheEntryType_XDR;
        } else if xmlStrEqual((*root).name, core::ptr::addr_of!(XSD_schema) as *const xmlChar) != 0
            && xmlStrEqual((*(*root).ns).href, core::ptr::addr_of!(XSD_nsURI) as *const xmlChar) != 0
        {
            return CacheEntryType_XSD;
        }
    }
    return CacheEntryType_Invalid;
}

unsafe extern "C" fn link_datatypes(mut schema: xmlDocPtr) -> BOOL {
    let mut root: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut next: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut child: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut ns: xmlNsPtr = ::core::ptr::null_mut::<xmlNs>();
    assert!(
        xmlGetExternalEntityLoader()
            == Some(
                external_entity_loader
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *const ::core::ffi::c_char,
                        xmlParserCtxtPtr,
                    ) -> xmlParserInputPtr,
            ),
    );
    root = xmlDocGetRootElement(schema as *const xmlDoc);
    if root.is_null() {
        return (FALSE) as BOOL;
    }
    ns = (*root).nsDef as xmlNsPtr;
    while !ns.is_null() {
        if xmlStrEqual((*ns).href, &raw const DT_nsURI as *const xmlChar) != 0 {
            break;
        }
        ns = (*ns).next as xmlNsPtr;
    }
    if ns.is_null() {
        return (FALSE) as BOOL;
    }
    next = xmlFirstElementChild(root);
    child = xmlNewChild(
        root,
        ::core::ptr::null_mut::<xmlNs>(),
        {
            b"import\0".as_ptr() as *const ::core::ffi::c_char as *mut xmlChar
        },
        ::core::ptr::null::<xmlChar>(),
    );
    if !next.is_null() {
        child = xmlAddPrevSibling(next, child);
    }
    xmlSetProp(
        child,
        {
            b"namespace\0".as_ptr() as *const ::core::ffi::c_char as *mut xmlChar
        },
        &raw const DT_nsURI as *const xmlChar,
    );
    xmlSetProp(
        child,
        {
            b"schemaLocation\0".as_ptr() as *const ::core::ffi::c_char as *mut xmlChar
        },
        &raw const DT_nsURI as *const xmlChar,
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn cache_entry_from_xsd_doc(
    mut doc: xmlDocPtr,
    mut nsURI: *const xmlChar,
    mut v: MSXML_VERSION,
) -> *mut cache_entry {
    let mut entry: *mut cache_entry = malloc(::core::mem::size_of::<cache_entry>() as size_t) as *mut cache_entry;
    let mut spctx: xmlSchemaParserCtxtPtr = ::core::ptr::null_mut::<xmlSchemaParserCtxt>();
    let mut new_doc: xmlDocPtr = xmlCopyDoc(doc, 1);
    link_datatypes(new_doc);
    (*entry).type_ = CacheEntryType_XSD;
    (*entry).ref_ = 0;
    spctx = xmlSchemaNewDocParserCtxt(new_doc);
    (*entry).schema = Schema_parse(spctx);
    if !(*entry).schema.is_null() {
        (*entry).doc = (*(*entry).schema).doc;
    } else {
        WINE_FIXME!("failed to parse doc\n");
        xmlFreeDoc(new_doc);
        free((entry).cast());
        entry = ::core::ptr::null_mut::<cache_entry>();
    }
    xmlSchemaFreeParserCtxt(spctx);
    return entry;
}

unsafe extern "C" fn cache_entry_from_xdr_doc(doc: xmlDocPtr, nsURI: *const xmlChar, version: MSXML_VERSION) -> *mut cache_entry {
    let mut entry: *mut cache_entry = malloc(::core::mem::size_of::<cache_entry>() as size_t) as *mut cache_entry;
    let mut spctx: xmlSchemaParserCtxtPtr;
    let new_doc: xmlDocPtr = xmlCopyDoc(doc, 1);
    let xsd_doc: xmlDocPtr = XDR_to_XSD_doc(doc, nsURI);

    link_datatypes(xsd_doc);

    (*entry).type_ = CacheEntryType_XDR;
    (*entry).ref_ = 0;
    spctx = xmlSchemaNewDocParserCtxt(xsd_doc);

    if { (*entry).schema = Schema_parse(spctx); !(*entry).schema.is_null() } {
        (*entry).doc = new_doc;
    } else {
        WINE_FIXME!("failed to parse doc\n");
        xmlFreeDoc(new_doc);
        xmlFreeDoc(xsd_doc);
        free(entry as *mut ::core::ffi::c_void);
        entry = ::core::ptr::null_mut::<cache_entry>();
    }
    xmlSchemaFreeParserCtxt(spctx);

    return entry;
}

unsafe extern "C" fn cache_entry_on_data_available(obj: *mut core::ffi::c_void, ptr: *mut core::ffi::c_char, len: DWORD) -> HRESULT {
    let doc: *mut xmlDocPtr = obj as *mut xmlDocPtr;
    *doc = xmlParseMemory(ptr, len as core::ffi::c_int);
    if (*doc).is_null() {
        WARN!("Failed to parse a document.\n");
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "C" fn cache_entry_from_url(
    url: *const WCHAR,
    nsURI: *const xmlChar,
    version: MSXML_VERSION,
) -> *mut cache_entry {
    let mut type_: CacheEntryType = CacheEntryType_Invalid;
    let mut doc: xmlDocPtr = core::ptr::null_mut();
    let mut entry: *mut cache_entry;
    let mut moniker: *mut IMoniker = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut bsc: *mut bsc_t = core::ptr::null_mut();

    hr = create_moniker_from_url(url as LPCWSTR, &raw mut moniker);
    if hr < 0 {
        WARN!("Failed to create a url moniker, hr %#lx.\n", hr);
        return core::ptr::null_mut();
    }

    hr = bind_url(
        moniker,
        Some(cache_entry_on_data_available as unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_char, DWORD) -> HRESULT),
        &raw mut doc as *mut core::ffi::c_void,
        &raw mut bsc,
    );
    IMoniker_Release(moniker);
    if hr < 0 {
        return core::ptr::null_mut();
    }

    detach_bsc(bsc);

    type_ = cache_type_from_xmlDocPtr(doc);

    match type_ as core::ffi::c_uint {
        2 => {
            entry = cache_entry_from_xsd_doc(doc, nsURI, version);
        }
        1 => {
            entry = cache_entry_from_xdr_doc(doc, nsURI, version);
        }
        _ => {
            entry = core::ptr::null_mut();
        }
    }

    xmlFreeDoc(doc);

    return entry;
}

unsafe extern "C" fn cache_free(data: *mut core::ffi::c_void, name: *const xmlChar) {
    let _ = name;
    cache_entry_release(data as *mut cache_entry);
}

unsafe extern "C" fn cache_free_uri(mut cache: *mut schema_cache, mut uri: *const xmlChar) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < (*cache).count {
        if xmlStrEqual(*(*cache).uris.offset(i as isize), uri) != 0 {
            free(*(*cache).uris.offset(i as isize) as *mut ::core::ffi::c_void);
            return i;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}

unsafe extern "C" fn cache_add_entry(
    cache: *mut schema_cache,
    uri: *const xmlChar,
    entry: *mut cache_entry,
) {
    let mut i: ::core::ffi::c_int = 0;

    /* meaning no entry found with this name */
    if xmlHashRemoveEntry(
        (*cache).cache,
        uri,
        Some(cache_free as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar)),
    ) != 0
    {
        if (*cache).count == (*cache).allocated {
            (*cache).allocated *= 2 as ::core::ffi::c_int;
            (*cache).uris = realloc(
                (*cache).uris as *mut ::core::ffi::c_void,
                ((*cache).allocated as usize)
                    .wrapping_mul(::core::mem::size_of::<*mut xmlChar>()),
            ) as *mut *mut xmlChar;
        }
        let fresh15 = (*cache).count;
        (*cache).count = (*cache).count + 1;
        i = fresh15;
    } else {
        i = cache_free_uri(cache, uri);
    }

    *(*cache).uris.offset(i as isize) = strdupxmlChar(uri);
    xmlHashAddEntry((*cache).cache, uri, entry as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn cache_remove_entry(cache: *mut schema_cache, uri: *const xmlChar) {
    if xmlHashRemoveEntry(
        (*cache).cache,
        uri,
        Some(cache_free as unsafe extern "C" fn(*mut core::ffi::c_void, *const xmlChar) -> ()),
    ) == 0
    {
        let mut i: core::ffi::c_int = cache_free_uri(cache, uri);
        if i == -1 {
            return;
        }
        (*cache).count -= 1;
        if i != (*cache).count {
            memmove(
                (*cache).uris.offset(i as isize) as *mut *mut xmlChar as *mut core::ffi::c_void,
                (*cache).uris.offset((i + 1) as isize) as *mut *mut xmlChar
                    as *const core::ffi::c_void,
                (((*cache).count - i) as usize).wrapping_mul(core::mem::size_of::<*mut xmlChar>()),
            );
        }
    }
}

unsafe extern "C" fn create_xmldoc_for_text(xml: BSTR) -> xmlDocPtr {
    let str: *mut xmlChar = xmlchar_from_wchar(xml as *const WCHAR);
    let doc: xmlDocPtr;

    doc = xmlParseMemory(str as *const ::core::ffi::c_char, xmlStrlen(str));
    free(str as *mut ::core::ffi::c_void);
    return doc;
}
#[no_mangle]
pub unsafe extern "C" fn cache_from_doc_ns(
    iface: *mut IXMLDOMSchemaCollection2,
    node: *mut domnode,
) -> HRESULT {
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    static mut query: [xmlChar; 17] =
        unsafe { ::core::mem::transmute::<[u8; 17], [xmlChar; 17]>(*b"//*/namespace::*\0") };
    let mut nodeset: xmlXPathObjectPtr = ::core::ptr::null_mut::<xmlXPathObject>();
    let mut ctxt: xmlXPathContextPtr = ::core::ptr::null_mut::<xmlXPathContext>();
    let mut xmlnode: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut doc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();

    (*This).read_only = 1;

    doc = create_xmldoc_from_domdoc(node, &raw mut xmlnode);
    ctxt = xmlXPathNewContext(doc);

    nodeset = xmlXPathEvalExpression(&raw const query as *const xmlChar, ctxt);
    xmlXPathFreeContext(ctxt);

    if !nodeset.is_null() {
        let mut pos: ::core::ffi::c_int = 0;
        let mut len: ::core::ffi::c_int = if !(*nodeset).nodesetval.is_null() {
            (*(*nodeset).nodesetval).nodeNr
        } else {
            0 as ::core::ffi::c_int
        };

        while pos < len {
            let node: xmlNodePtr = if !(*nodeset).nodesetval.is_null()
                && pos >= 0 as ::core::ffi::c_int
                && pos < (*(*nodeset).nodesetval).nodeNr
            {
                *(*(*nodeset).nodesetval).nodeTab.offset(pos as isize)
            } else {
                ::core::ptr::null_mut::<xmlNode>()
            };
            if (*node).type_ as ::core::ffi::c_uint
                == XML_NAMESPACE_DECL as ::core::ffi::c_uint
            {
                static mut defns: [xmlChar; 37] = unsafe {
                    ::core::mem::transmute::<[u8; 37], [xmlChar; 37]>(
                        *b"http://www.w3.org/XML/1998/namespace\0",
                    )
                };
                let ns: xmlNsPtr = node as xmlNsPtr;
                let mut entry: *mut cache_entry = ::core::ptr::null_mut::<cache_entry>();

                /* filter out default uri */
                if xmlStrEqual((*ns).href, &raw const defns as *const xmlChar) != 0 {
                    pos += 1;
                    continue;
                }

                entry = malloc(::core::mem::size_of::<cache_entry>() as size_t)
                    as *mut cache_entry;
                (*entry).type_ = CacheEntryType_NS;
                (*entry).ref_ = 1;
                (*entry).schema = ::core::ptr::null_mut::<xmlSchema>();
                (*entry).doc = ::core::ptr::null_mut::<xmlDoc>();

                cache_add_entry(This, (*ns).href, entry);
            }
            pos += 1;
        }

        xmlXPathFreeObject(nodeset);
    }

    xmlFreeDoc(doc);

    return S_OK;
}
unsafe extern "system" fn schema_cache_QueryInterface(iface: *mut IXMLDOMSchemaCollection2, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);

    TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppvObject);

    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDispatch))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IXMLDOMSchemaCollection))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IXMLDOMSchemaCollection2))) != 0)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if ((*This).version as i32) as u32 == MSXML6
        && ((IsEqualIID!(riid, core::ptr::addr_of!(CLSID_XMLSchemaCache60))) != 0)
    {
        /*
         * Version 6 can be queried for an interface with IID equal to CLSID.
         * There is no public interface with that IID and returned pointer
         * is equal to returned IXMLDOMSchemaCollection2 iface. We assume
         * that it's just another way for querying IXMLDOMSchemaCollection2
         * interface. Office 2013 ClickToRun installer uses this.
         */
        WARN!("riid CLSID_XMLSchemaCache60, returning IXMLDOMSchemaCollection2 interface.\n");
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISupportErrorInfo)) {
        return node_create_supporterrorinfo(core::ptr::addr_of!(schema_cache_se_tids) as *const tid_t, ppvObject);
    } else {
        FIXME!("interface %s not implemented\n", debugstr_guid(riid));
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMSchemaCollection2_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn schema_cache_AddRef(iface: *mut IXMLDOMSchemaCollection2) -> ULONG {
    let cache: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let refcount: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*cache).refcount));

    return refcount as ULONG;
}
unsafe extern "system" fn schema_cache_Release(mut iface: *mut IXMLDOMSchemaCollection2) -> ULONG {
    let mut cache: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut refcount: LONG = InterlockedDecrement(&raw mut (*cache).refcount as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long) as LONG;

    if refcount == 0 {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < (*cache).count {
            free(*(*cache).uris.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
        free((*cache).uris as *mut ::core::ffi::c_void);
        xmlHashFree((*cache).cache, Some(cache_free as unsafe extern "C" fn(*mut ::core::ffi::c_void, *const xmlChar) -> ()));
        free(cache as *mut ::core::ffi::c_void);
    }

    return refcount as ULONG;
}

unsafe extern "system" fn schema_cache_GetTypeInfoCount(iface: *mut IXMLDOMSchemaCollection2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn schema_cache_GetTypeInfo(
    iface: *mut IXMLDOMSchemaCollection2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn schema_cache_GetIDsOfNames(iface: *mut IXMLDOMSchemaCollection2, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn schema_cache_Invoke(
    iface: *mut IXMLDOMSchemaCollection2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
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

unsafe extern "system" fn schema_cache_add(iface: *mut IXMLDOMSchemaCollection2, uri: BSTR, var: VARIANT) -> HRESULT {
    let cache: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut name: *mut xmlChar;

    if (*cache).read_only != 0 {
        return E_FAIL;
    }

    name = if !uri.is_null() {
        xmlchar_from_wchar(uri)
    } else {
        xmlchar_from_wchar(core::ptr::addr_of!(emptyW) as *const WCHAR)
    };

    match V_VT!(&var) as i32 {
        VT_NULL => {
            {
                cache_remove_entry(cache, name);
            }
        }

        VT_BSTR => {
            {
                let entry: *mut cache_entry = cache_entry_from_url(V_BSTR!(&var), name, (*cache).version);

                if !entry.is_null() {
                    cache_entry_add_ref(entry);
                } else {
                    free((name).cast());
                    return E_FAIL;
                }

                cache_add_entry(cache, name, entry);
            }
        }

        VT_DISPATCH | VT_UNKNOWN => {
            {
                let mut doc: xmlDocPtr = core::ptr::null_mut();
                let mut entry: *mut cache_entry;
                let mut type_: CacheEntryType;
                let mut domnode: *mut IXMLDOMNode = core::ptr::null_mut();
                let mut domdoc: *mut IXMLDOMDocument = core::mem::zeroed();
                let mut xml: BSTR = core::mem::zeroed();

                IUnknown_QueryInterface(V_UNKNOWN!(&var), &IID_IXMLDOMNode, &mut domnode as *mut _ as *mut *mut core::ffi::c_void);

                if !domnode.is_null() {
                    let mut type_n: DOMNodeType = core::mem::zeroed();

                    IXMLDOMNode_get_nodeType(domnode, &mut type_n);
                    if type_n == NODE_ELEMENT || type_n == NODE_DOCUMENT {
                        IXMLDOMNode_get_xml(domnode, &mut xml);
                    } else {
                        IXMLDOMNode_get_ownerDocument(domnode, &mut domdoc);
                        IXMLDOMDocument_get_xml(domdoc, &mut xml);
                        IXMLDOMDocument_Release(domdoc);
                    }

                    IXMLDOMNode_Release(domnode);

                    doc = create_xmldoc_for_text(xml);
                    SysFreeString(xml);
                }

                if doc.is_null() {
                    free((name).cast());
                    return E_INVALIDARG;
                }

                type_ = cache_type_from_xmlDocPtr(doc);
                if type_ == CacheEntryType_XSD {
                    entry = cache_entry_from_xsd_doc(doc, name, (*cache).version);
                } else if type_ == CacheEntryType_XDR {
                    entry = cache_entry_from_xdr_doc(doc, name, (*cache).version);
                } else {
                    WARN!("invalid schema!\n");
                    entry = core::ptr::null_mut();
                }
                xmlFreeDoc(doc);

                if !entry.is_null() {
                    cache_entry_add_ref(entry);
                } else {
                    free((name).cast());
                    return E_FAIL;
                }

                cache_add_entry(cache, name, entry);
            }
        }

        _ => {
            FIXME!("arg type is not supported, %s\n", debugstr_variant(&var));
            free((name).cast());
            return E_INVALIDARG;
        }
    }
    free((name).cast());
    return S_OK;
}
unsafe extern "system" fn schema_cache_get(
    iface: *mut IXMLDOMSchemaCollection2,
    uri: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let cache: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut entry: *mut cache_entry;
    let mut name: *mut xmlChar;
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    if (*cache).version == MSXML6 {
        if !node.is_null() {
            *node = core::ptr::null_mut();
        }
        return E_NOTIMPL;
    }

    if node.is_null() {
        return E_POINTER;
    }

    *node = core::ptr::null_mut();

    name = if !uri.is_null() {
        xmlchar_from_wchar(uri)
    } else {
        xmlchar_from_wchar(core::ptr::addr_of!(emptyW) as *const u16)
    };
    entry = xmlHashLookup((*cache).cache, name) as *mut cache_entry;
    free(name as *mut core::ffi::c_void);

    /* TODO: this should be read-only */
    if !entry.is_null() && !(*entry).doc.is_null() {
        let mut stream: *mut ISequentialStream = core::mem::zeroed();
        let mut doc: *mut IXMLDOMDocument = core::mem::zeroed();
        let mut buffer: xmlBufferPtr;
        let mut save: xmlSaveCtxtPtr;
        let mut b: VARIANT_BOOL = core::mem::zeroed();

        buffer = xmlBufferCreate();
        save = xmlSaveToBuffer(buffer, b"UTF-8\0".as_ptr() as *const core::ffi::c_char, 0);
        xmlSaveDoc(save, (*entry).doc);

        dom_document_create((*cache).version, &mut doc as *mut *mut IXMLDOMDocument as *mut *mut core::ffi::c_void);
        hr = stream_wrapper_create((xmlBufferContent(buffer)).cast(), (xmlBufferLength(buffer)) as DWORD, &mut stream);
        if hr >= 0 {
            v.n1.n2.vt = VT_UNKNOWN as VARTYPE;
            v.n1.n2.n3.punkVal = stream as *mut IUnknown;
            hr = IXMLDOMDocument_load(doc, v, &mut b);
            ISequentialStream_Release(stream);
        }

        xmlSaveClose(save);
        xmlBufferFree(buffer);

        hr = IXMLDOMDocument_QueryInterface(doc, core::ptr::addr_of!(IID_IXMLDOMNode), node as *mut *mut core::ffi::c_void);
        IXMLDOMDocument_Release(doc);

        return hr;
    }

    S_OK
}
unsafe extern "system" fn schema_cache_remove(iface: *mut IXMLDOMSchemaCollection2, uri: BSTR) -> HRESULT {
    let cache: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut name: *mut xmlChar;

    if (*cache).version == MSXML6 {
        return E_NOTIMPL;
    }

    name = if !uri.is_null() {
        xmlchar_from_wchar(uri as *const WCHAR)
    } else {
        xmlchar_from_wchar(&raw const emptyW as *const WCHAR)
    };
    cache_remove_entry(cache, name);
    free(name as *mut ::core::ffi::c_void);
    return S_OK;
}

unsafe extern "system" fn schema_cache_get_length(iface: *mut IXMLDOMSchemaCollection2, length: *mut LONG) -> HRESULT {
    let cache: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);

    if length.is_null() {
        return E_POINTER;
    }

    *length = (*cache).count;
    return S_OK;
}

unsafe extern "system" fn schema_cache_get_namespaceURI(
    mut iface: *mut IXMLDOMSchemaCollection2,
    mut index: LONG,
    mut uri: *mut BSTR,
) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);

    if uri.is_null() {
        return E_POINTER;
    }

    if (*This).version as ::core::ffi::c_uint == MSXML6 {
        *uri = ::core::ptr::null_mut::<OLECHAR>();
    }

    if index >= (*This).count {
        return E_FAIL;
    }

    *uri = bstr_from_xmlChar(*(*This).uris.offset(index as isize));
    return S_OK;
}

unsafe extern "C" fn cache_copy(data: *mut core::ffi::c_void, dest: *mut core::ffi::c_void, name: *const xmlChar) {
    let mut This: *mut schema_cache = dest as *mut schema_cache;
    let mut entry: *mut cache_entry = data as *mut cache_entry;
    if xmlHashLookup((*This).cache, name).is_null() {
        cache_entry_add_ref(entry);
        cache_add_entry(This, name, entry);
    }
}

unsafe extern "system" fn schema_cache_addCollection(
    iface: *mut IXMLDOMSchemaCollection2,
    collection: *mut IXMLDOMSchemaCollection,
) -> HRESULT {
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut That: *mut schema_cache;

    if collection.is_null() {
        return E_POINTER;
    }

    That = unsafe_impl_from_IXMLDOMSchemaCollection(collection);
    if That.is_null() {
        ERR!("external collection implementation\n");
        return E_FAIL;
    }

    xmlHashScan((*That).cache, Some(cache_copy), This as *mut core::ffi::c_void);

    return S_OK;
}

unsafe extern "system" fn schema_cache_get__newEnum(iface: *mut IXMLDOMSchemaCollection2, enumv: *mut *mut IUnknown) -> HRESULT {
    return create_enumvariant(iface as *mut IUnknown, (TRUE) as BOOL, &raw const schemacache_enumvariant, enumv as *mut *mut IEnumVARIANT);
}
unsafe extern "system" fn schema_cache_validate(
    iface: *mut IXMLDOMSchemaCollection2,
) -> HRESULT {
    FIXME!("%p: stub\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn schema_cache_put_validateOnLoad(iface: *mut IXMLDOMSchemaCollection2, value: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);

    (*This).validateOnLoad = value;
    /* it's ok to disable it, cause we don't validate on load anyway */
    if value == VARIANT_FALSE {
        return S_OK;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn schema_cache_get_validateOnLoad(
    iface: *mut IXMLDOMSchemaCollection2,
    value: *mut VARIANT_BOOL,
) -> HRESULT {
    let cache: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);

    if value.is_null() {
        return E_POINTER;
    }
    *value = (*cache).validateOnLoad;

    return S_OK;
}
unsafe extern "system" fn schema_cache_getSchema(iface: *mut IXMLDOMSchemaCollection2, namespaceURI: BSTR, schema: *mut *mut ISchema) -> HRESULT {
    WINE_FIXME!("%p, %s, %p: stub\n", iface, debugstr_w(namespaceURI as *const WCHAR), schema);
    if !schema.is_null() {
        *schema = ::core::ptr::null_mut::<ISchema>();
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn schema_cache_getDeclaration(
    iface: *mut IXMLDOMSchemaCollection2,
    node: *mut IXMLDOMNode,
    item: *mut *mut ISchemaItem,
) -> HRESULT {
    if !item.is_null() {
        *item = core::ptr::null_mut();
    }
    E_NOTIMPL
}

unsafe extern "C" fn lookup_schema_elemDecl(
    mut schema: xmlSchemaPtr,
    mut name: *const xmlChar,
    mut uri: *const xmlChar,
) -> xmlSchemaElementPtr {
    let mut decl: xmlSchemaElementPtr = core::ptr::null_mut();
    let mut nsURI: *const xmlChar = uri;

    if xmlStrEqual(nsURI, (*schema).targetNamespace) != 0 {
        decl = xmlHashLookup((*schema).elemDecl, name) as xmlSchemaElementPtr;
    }

    if decl.is_null() && xmlHashSize((*schema).schemasImports) > 1 {
        // declaration not found in main schema - need to check schema imports!
        // (import lookup logic is commented out in the C source)
    }

    return decl;
}

unsafe extern "C" fn lookup_schema_element(
    mut schema: xmlSchemaPtr,
    mut name: *const xmlChar,
    mut uri: *const xmlChar,
) -> xmlNodePtr {
    let mut decl: xmlSchemaElementPtr = lookup_schema_elemDecl(schema, name, uri);
    while !decl.is_null() && !(*decl).refDecl.is_null() {
        decl = (*decl).refDecl as xmlSchemaElementPtr;
    }
    return if !decl.is_null() {
        (*decl).node
    } else {
        ::core::ptr::null_mut::<xmlNode>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn SchemaCache_validate_tree(
    mut iface: *mut IXMLDOMSchemaCollection2,
    mut tree: xmlNodePtr,
) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut schema: xmlSchemaPtr = core::ptr::null_mut::<xmlSchema>();
    WINE_TRACE!("(%p, %p)\n", This, tree);
    if tree.is_null() {
        return E_POINTER;
    }
    if (*tree).type_ as ::core::ffi::c_uint
        == XML_DOCUMENT_NODE as ::core::ffi::c_uint
    {
        tree = xmlDocGetRootElement((*tree).doc);
    }
    schema = get_node_schema(This, tree);
    if !schema.is_null() {
        return Schema_validate_tree(schema, tree);
    } else {
        WARN!("no schema found for xmlns=%s\n", get_node_nsURI(tree));
    }

    return E_FAIL;
}
#[no_mangle]
pub unsafe extern "C" fn SchemaCache_get_node_dt(
    mut iface: *mut IXMLDOMSchemaCollection2,
    mut nameW: *const WCHAR,
    mut uriW: *const WCHAR,
) -> XDR_DT {
    let mut cache: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut schema: xmlSchemaPtr = core::ptr::null_mut();
    let mut dt: XDR_DT = DT_INVALID;
    let mut uri: *mut xmlChar;
    let mut name: *mut xmlChar;
    let mut entry: *mut cache_entry;

    uri = if !uriW.is_null() {
        xmlchar_from_wchar(uriW)
    } else {
        core::ptr::null_mut()
    };
    name = xmlchar_from_wchar(nameW);

    entry = get_entry(cache, uri);
    if !entry.is_null() {
        schema = (*entry).schema;
    }

    if !uri.is_null() && xmlStrEqual(uri, DT_nsURI.as_ptr()) != 0 {
        dt = str_to_dt(name, -1);
    } else if !schema.is_null() {
        let mut str: *mut xmlChar;
        let schema_node: xmlNodePtr = lookup_schema_element(schema, name, uri);

        str = xmlGetNsProp(
            schema_node as *const xmlNode,
            b"dt\0".as_ptr() as *const xmlChar,
            DT_nsURI.as_ptr(),
        );
        if !str.is_null() {
            dt = str_to_dt(str, -1);
            xmlFree((str).cast());
        }
    }

    free(uri as *mut core::ffi::c_void);
    free(name as *mut core::ffi::c_void);

    dt
}
#[no_mangle]
pub unsafe extern "C" fn SchemaCache_create(version: MSXML_VERSION, ret: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut object: *mut schema_cache;

    object = calloc(1, (core::mem::size_of::<schema_cache>()) as _) as *mut schema_cache;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMSchemaCollection2_iface.lpVtbl = core::ptr::addr_of!(XMLDOMSchemaCollection2Vtbl);
    (*object).cache = xmlHashCreate(DEFAULT_HASHTABLE_SIZE);
    (*object).allocated = 10;
    (*object).uris = malloc(((*object).allocated as usize) * core::mem::size_of::<*mut xmlChar>()) as *mut *mut xmlChar;
    (*object).refcount = 1;
    (*object).version = version;
    (*object).validateOnLoad = VARIANT_TRUE;
    init_dispex(core::ptr::addr_of_mut!((*object).dispex), core::ptr::addr_of_mut!((*object).IXMLDOMSchemaCollection2_iface) as *mut IUnknown, core::ptr::addr_of!(schemacache_dispex) as *mut _);

    *ret = core::ptr::addr_of_mut!((*object).IXMLDOMSchemaCollection2_iface) as *mut core::ffi::c_void;

    return S_OK;
}

// COM vtable tables — generated from schema.c by vtbl_gen.py
/// schema.c:1420 `static const IXMLDOMSchemaCollection2Vtbl XMLDOMSchemaCollection2Vtbl`  (slot order: rust:types_amd64.rs)
pub static XMLDOMSchemaCollection2Vtbl: IXMLDOMSchemaCollection2Vtbl = IXMLDOMSchemaCollection2Vtbl {
    QueryInterface: Some(schema_cache_QueryInterface),
    AddRef: Some(schema_cache_AddRef),
    Release: Some(schema_cache_Release),
    GetTypeInfoCount: Some(schema_cache_GetTypeInfoCount),
    GetTypeInfo: Some(schema_cache_GetTypeInfo),
    GetIDsOfNames: Some(schema_cache_GetIDsOfNames),
    Invoke: Some(schema_cache_Invoke),
    add: Some(schema_cache_add),
    get: Some(schema_cache_get),
    remove: Some(schema_cache_remove),
    get_length: Some(schema_cache_get_length),
    get_namespaceURI: Some(schema_cache_get_namespaceURI),
    addCollection: Some(schema_cache_addCollection),
    get__newEnum: Some(schema_cache_get__newEnum),
    validate: Some(schema_cache_validate),
    put_validateOnLoad: Some(schema_cache_put_validateOnLoad),
    get_validateOnLoad: Some(schema_cache_get_validateOnLoad),
    getSchema: Some(schema_cache_getSchema),
    getDeclaration: Some(schema_cache_getDeclaration),
};
