use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::domdoc::dom_document_create;
use crate::msxml3::domdoc::domdoc;
use crate::msxml3::domdoc::get_domdoc_from_xmldoc;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::node::node_create_supporterrorinfo;
use crate::msxml3::main::wineXmlCallbackError;
use crate::msxml3::node::xmlNodePtr_from_domnode;
use crate::msxml3::domdoc::xmldoc_add_ref;
use crate::msxml3::domdoc::xmldoc_init;
use crate::msxml3::domdoc::xmldoc_release;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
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

static mut DT_bin_base64: [xmlChar; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [xmlChar; 11]>(*b"bin.base64\0") };

static mut DT_bin_hex: [xmlChar; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [xmlChar; 8]>(*b"bin.hex\0") };

static mut DT_boolean: [xmlChar; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [xmlChar; 8]>(*b"boolean\0") };

static mut DT_char: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"char\0") };

static mut DT_date: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"date\0") };

static mut DT_date_tz: [xmlChar; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [xmlChar; 8]>(*b"date.tz\0") };

static mut DT_dateTime: [xmlChar; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [xmlChar; 9]>(*b"dateTime\0") };

static mut DT_dateTime_tz: [xmlChar; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [xmlChar; 12]>(*b"dateTime.tz\0") };

static mut DT_entity: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"entity\0") };

static mut DT_entities: [xmlChar; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [xmlChar; 9]>(*b"entities\0") };

static mut DT_enumeration: [xmlChar; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [xmlChar; 12]>(*b"enumeration\0") };

static mut DT_fixed_14_4: [xmlChar; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [xmlChar; 11]>(*b"fixed.14.4\0") };

static mut DT_float: [xmlChar; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [xmlChar; 6]>(*b"float\0") };

static mut DT_i1: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"i1\0") };

static mut DT_i2: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"i2\0") };

static mut DT_i4: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"i4\0") };

static mut DT_i8: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"i8\0") };

static mut DT_id: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"id\0") };

static mut DT_idref: [xmlChar; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [xmlChar; 6]>(*b"idref\0") };

static mut DT_idrefs: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"idrefs\0") };

static mut DT_int: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"int\0") };

static mut DT_nmtoken: [xmlChar; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [xmlChar; 8]>(*b"nmtoken\0") };

static mut DT_nmtokens: [xmlChar; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [xmlChar; 9]>(*b"nmtokens\0") };

static mut DT_notation: [xmlChar; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [xmlChar; 9]>(*b"notation\0") };

static mut DT_number: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"number\0") };

static mut DT_r4: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"r4\0") };

static mut DT_r8: [xmlChar; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [xmlChar; 3]>(*b"r8\0") };

static mut DT_string: [xmlChar; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [xmlChar; 7]>(*b"string\0") };

static mut DT_time: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"time\0") };

static mut DT_time_tz: [xmlChar; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [xmlChar; 8]>(*b"time.tz\0") };

static mut DT_ui1: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"ui1\0") };

static mut DT_ui2: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"ui2\0") };

static mut DT_ui4: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"ui4\0") };

static mut DT_ui8: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"ui8\0") };

static mut DT_uri: [xmlChar; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [xmlChar; 4]>(*b"uri\0") };

static mut DT_uuid: [xmlChar; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [xmlChar; 5]>(*b"uuid\0") };

static mut wDT_bin_base64: [OLECHAR; 11] = [
    'b' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    '.' as i32 as OLECHAR,
    'b' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    's' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    '6' as i32 as OLECHAR,
    '4' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_bin_hex: [OLECHAR; 8] = [
    'b' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    '.' as i32 as OLECHAR,
    'h' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'x' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_boolean: [OLECHAR; 8] = [
    'b' as i32 as OLECHAR,
    'o' as i32 as OLECHAR,
    'o' as i32 as OLECHAR,
    'l' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_char: [OLECHAR; 5] = [
    'c' as i32 as OLECHAR,
    'h' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    'r' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_date: [OLECHAR; 5] = [
    'd' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_date_tz: [OLECHAR; 8] = [
    'd' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    '.' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'z' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_dateTime: [OLECHAR; 9] = [
    'd' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'T' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'm' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_dateTime_tz: [OLECHAR; 12] = [
    'd' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'T' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'm' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    '.' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'z' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_entity: [OLECHAR; 7] = [
    'e' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'y' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_entities: [OLECHAR; 9] = [
    'e' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    's' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_enumeration: [OLECHAR; 12] = [
    'e' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    'u' as i32 as OLECHAR,
    'm' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'r' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'o' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_fixed_14_4: [OLECHAR; 11] = [
    'f' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'x' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'd' as i32 as OLECHAR,
    '.' as i32 as OLECHAR,
    '1' as i32 as OLECHAR,
    '4' as i32 as OLECHAR,
    '.' as i32 as OLECHAR,
    '4' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_float: [OLECHAR; 6] = [
    'f' as i32 as OLECHAR,
    'l' as i32 as OLECHAR,
    'o' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_i1: [OLECHAR; 3] = [
    'i' as i32 as OLECHAR,
    '1' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_i2: [OLECHAR; 3] = [
    'i' as i32 as OLECHAR,
    '2' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_i4: [OLECHAR; 3] = [
    'i' as i32 as OLECHAR,
    '4' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_i8: [OLECHAR; 3] = [
    'i' as i32 as OLECHAR,
    '8' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_id: [OLECHAR; 3] = [
    'i' as i32 as OLECHAR,
    'd' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_idref: [OLECHAR; 6] = [
    'i' as i32 as OLECHAR,
    'd' as i32 as OLECHAR,
    'r' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'f' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_idrefs: [OLECHAR; 7] = [
    'i' as i32 as OLECHAR,
    'd' as i32 as OLECHAR,
    'r' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'f' as i32 as OLECHAR,
    's' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_int: [OLECHAR; 4] = [
    'i' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_nmtoken: [OLECHAR; 8] = [
    'n' as i32 as OLECHAR,
    'm' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'o' as i32 as OLECHAR,
    'k' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_nmtokens: [OLECHAR; 9] = [
    'n' as i32 as OLECHAR,
    'm' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'o' as i32 as OLECHAR,
    'k' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    's' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_notation: [OLECHAR; 9] = [
    'n' as i32 as OLECHAR,
    'o' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'a' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'o' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_number: [OLECHAR; 7] = [
    'n' as i32 as OLECHAR,
    'u' as i32 as OLECHAR,
    'm' as i32 as OLECHAR,
    'b' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    'r' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_r4: [OLECHAR; 3] = [
    'r' as i32 as OLECHAR,
    '4' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_r8: [OLECHAR; 3] = [
    'r' as i32 as OLECHAR,
    '8' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_string: [OLECHAR; 7] = [
    's' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'r' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'n' as i32 as OLECHAR,
    'g' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_time: [OLECHAR; 5] = [
    't' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'm' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_time_tz: [OLECHAR; 8] = [
    't' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'm' as i32 as OLECHAR,
    'e' as i32 as OLECHAR,
    '.' as i32 as OLECHAR,
    't' as i32 as OLECHAR,
    'z' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_ui1: [OLECHAR; 4] = [
    'u' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    '1' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_ui2: [OLECHAR; 4] = [
    'u' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    '2' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_ui4: [OLECHAR; 4] = [
    'u' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    '4' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_ui8: [OLECHAR; 4] = [
    'u' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    '8' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_uri: [OLECHAR; 4] = [
    'u' as i32 as OLECHAR,
    'r' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
];

static mut wDT_uuid: [OLECHAR; 5] = [
    'u' as i32 as OLECHAR,
    'u' as i32 as OLECHAR,
    'i' as i32 as OLECHAR,
    'd' as i32 as OLECHAR,
    0 as ::core::ffi::c_int as OLECHAR,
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

static mut DT_string_table: [*const xmlChar; 36] = unsafe {
    [
        &raw const DT_bin_base64 as *const xmlChar,
        &raw const DT_bin_hex as *const xmlChar,
        &raw const DT_boolean as *const xmlChar,
        &raw const DT_char as *const xmlChar,
        &raw const DT_date as *const xmlChar,
        &raw const DT_date_tz as *const xmlChar,
        &raw const DT_dateTime as *const xmlChar,
        &raw const DT_dateTime_tz as *const xmlChar,
        &raw const DT_entity as *const xmlChar,
        &raw const DT_entities as *const xmlChar,
        &raw const DT_enumeration as *const xmlChar,
        &raw const DT_fixed_14_4 as *const xmlChar,
        &raw const DT_float as *const xmlChar,
        &raw const DT_i1 as *const xmlChar,
        &raw const DT_i2 as *const xmlChar,
        &raw const DT_i4 as *const xmlChar,
        &raw const DT_i8 as *const xmlChar,
        &raw const DT_id as *const xmlChar,
        &raw const DT_idref as *const xmlChar,
        &raw const DT_idrefs as *const xmlChar,
        &raw const DT_int as *const xmlChar,
        &raw const DT_nmtoken as *const xmlChar,
        &raw const DT_nmtokens as *const xmlChar,
        &raw const DT_notation as *const xmlChar,
        &raw const DT_number as *const xmlChar,
        &raw const DT_r4 as *const xmlChar,
        &raw const DT_r8 as *const xmlChar,
        &raw const DT_string as *const xmlChar,
        &raw const DT_time as *const xmlChar,
        &raw const DT_time_tz as *const xmlChar,
        &raw const DT_ui1 as *const xmlChar,
        &raw const DT_ui2 as *const xmlChar,
        &raw const DT_ui4 as *const xmlChar,
        &raw const DT_ui8 as *const xmlChar,
        &raw const DT_uri as *const xmlChar,
        &raw const DT_uuid as *const xmlChar,
    ]
};

static mut DT_wstring_table: [*const WCHAR; 36] = unsafe {
    [
        &raw const wDT_bin_base64 as *const OLECHAR,
        &raw const wDT_bin_hex as *const OLECHAR,
        &raw const wDT_boolean as *const OLECHAR,
        &raw const wDT_char as *const OLECHAR,
        &raw const wDT_date as *const OLECHAR,
        &raw const wDT_date_tz as *const OLECHAR,
        &raw const wDT_dateTime as *const OLECHAR,
        &raw const wDT_dateTime_tz as *const OLECHAR,
        &raw const wDT_entity as *const OLECHAR,
        &raw const wDT_entities as *const OLECHAR,
        &raw const wDT_enumeration as *const OLECHAR,
        &raw const wDT_fixed_14_4 as *const OLECHAR,
        &raw const wDT_float as *const OLECHAR,
        &raw const wDT_i1 as *const OLECHAR,
        &raw const wDT_i2 as *const OLECHAR,
        &raw const wDT_i4 as *const OLECHAR,
        &raw const wDT_i8 as *const OLECHAR,
        &raw const wDT_id as *const OLECHAR,
        &raw const wDT_idref as *const OLECHAR,
        &raw const wDT_idrefs as *const OLECHAR,
        &raw const wDT_int as *const OLECHAR,
        &raw const wDT_nmtoken as *const OLECHAR,
        &raw const wDT_nmtokens as *const OLECHAR,
        &raw const wDT_notation as *const OLECHAR,
        &raw const wDT_number as *const OLECHAR,
        &raw const wDT_r4 as *const OLECHAR,
        &raw const wDT_r8 as *const OLECHAR,
        &raw const wDT_string as *const OLECHAR,
        &raw const wDT_time as *const OLECHAR,
        &raw const wDT_time_tz as *const OLECHAR,
        &raw const wDT_ui1 as *const OLECHAR,
        &raw const wDT_ui2 as *const OLECHAR,
        &raw const wDT_ui4 as *const OLECHAR,
        &raw const wDT_ui8 as *const OLECHAR,
        &raw const wDT_uri as *const OLECHAR,
        &raw const wDT_uuid as *const OLECHAR,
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

pub type CacheEntryType = i32;
pub const CacheEntryType_Invalid: CacheEntryType = 0;
pub const CacheEntryType_XDR: CacheEntryType = 1;
pub const CacheEntryType_XSD: CacheEntryType = 2;
pub const CacheEntryType_NS: CacheEntryType = 3;

#[repr(C)]
pub struct schema_cache {
    pub dispex: DispatchEx,
    pub IXMLDOMSchemaCollection2_iface: IXMLDOMSchemaCollection2,
    pub ref_: LONG,

    pub version: MSXML_VERSION,
    pub cache: xmlHashTablePtr,
    pub uris: *mut *mut xmlChar,
    pub allocated: i32,
    pub count: i32,

    pub validateOnLoad: VARIANT_BOOL,
    pub read_only: i32,
}
pub type Pschema_cache = *mut schema_cache;

#[repr(C)]
pub struct cache_entry {
    pub type_: CacheEntryType,
    pub schema: xmlSchemaPtr,
    pub doc: xmlDocPtr,
    pub ref_: LONG,
}
pub type Pcache_entry = *mut cache_entry;

pub const DT_MIN_STR_LEN: i32 = 2;
pub const DT_MAX_STR_LEN: i32 = 11;
pub const DT_MIN_HASH_VALUE: i32 = 2;
pub const DT_MAX_HASH_VALUE: i32 = 115;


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
pub unsafe extern "C" fn str_to_dt(mut str: *const xmlChar, mut len: ::core::ffi::c_int) -> XDR_DT {
    let mut hash: DWORD = dt_hash(str, len);
    let mut dt: XDR_DT = DT_INVALID;
    if hash <= DT_MAX_HASH_VALUE as DWORD {
        dt = DT_lookup_table[hash as usize];
    }
    if dt as ::core::ffi::c_int != DT_INVALID as ::core::ffi::c_int
        && xmlStrcasecmp(str, DT_string_table[dt as usize]) == 0 as ::core::ffi::c_int
    {
        return dt;
    }
    return DT_INVALID;
}
#[no_mangle]
pub unsafe extern "C" fn bstr_to_dt(bstr: *const OLECHAR, len: ::core::ffi::c_int) -> XDR_DT {
    let hash: DWORD = dt_hash_bstr(bstr, len);
    let mut dt: XDR_DT = DT_INVALID;

    if hash <= DT_MAX_HASH_VALUE as DWORD {
        dt = DT_lookup_table[hash as usize];
    }

    if dt as ::core::ffi::c_int != DT_INVALID as ::core::ffi::c_int
        && lstrcmpiW(bstr as LPCWSTR, DT_wstring_table[dt as usize]) == 0
    {
        return dt;
    }

    return DT_INVALID;
}
#[no_mangle]
pub unsafe extern "C" fn dt_to_str(dt: XDR_DT) -> *const xmlChar {
    if dt as ::core::ffi::c_int == DT_INVALID {
        return ::core::ptr::null::<xmlChar>();
    }

    return DT_string_table[dt as usize];
}
#[no_mangle]
pub unsafe extern "C" fn dt_to_bstr(dt: XDR_DT) -> *const OLECHAR {
    if dt as ::core::ffi::c_int == DT_INVALID {
        return core::ptr::null_mut();
    }

    return DT_wstring_table[dt as usize];
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_dt(mut dt: XDR_DT) -> *const ::core::ffi::c_char {
    return debugstr_a(
        if dt as ::core::ffi::c_int != DT_INVALID {
            DT_string_table[dt as usize] as *const ::core::ffi::c_char
        } else {
            ::core::ptr::null::<::core::ffi::c_char>()
        },
    );
}
#[no_mangle]
pub unsafe extern "C" fn dt_validate(dt: XDR_DT, content: *const xmlChar) -> HRESULT {
    let mut tmp_doc: xmlDocPtr = core::ptr::null_mut();
    let mut node: xmlNodePtr = core::ptr::null_mut();
    let mut ns: xmlNsPtr = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if datatypes_schema.is_null() {
        let mut spctx: xmlSchemaParserCtxtPtr = core::ptr::null_mut();
        assert!(!datatypes_src.is_null());
        spctx = xmlSchemaNewMemParserCtxt(datatypes_src as *const i8, datatypes_len);
        datatypes_schema = Schema_parse(spctx);
        xmlSchemaFreeParserCtxt(spctx);
    }

    match dt as i32 {
        DT_INVALID => return E_FAIL,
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
                ERR!(concat!(
                    "failed to load schema for urn:schemas-microsoft-com:datatypes, ",
                    "you're probably using an old version of libxml2: ",
                    LIBXML_DOTTED_VERSION,
                    "\n"
                ));

                /* Hopefully they don't need much in the way of XDR datatypes support... */
                return S_OK;
            }

            if !content.is_null() && xmlStrlen(content) != 0 {
                tmp_doc = xmlNewDoc(core::ptr::null());
                node = xmlNewChild(
                    tmp_doc as xmlNodePtr,
                    core::ptr::null_mut(),
                    dt_to_str(dt),
                    content,
                );
                ns = xmlNewNs(
                    node,
                    core::ptr::addr_of!(DT_nsURI) as *const xmlChar,
                    concat!(BAD_CAST, "dt\0").as_ptr() as *mut xmlChar,
                );
                xmlSetNs(node, ns);
                xmlDocSetRootElement(tmp_doc, node);

                hr = Schema_validate_tree(datatypes_schema, tmp_doc as xmlNodePtr);
                xmlFreeDoc(tmp_doc);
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
    };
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
        let _empty_prefix = BAD_CAST;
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
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*entry).ref_)) as LONG;

    if ref_0 == 0 {
        if (*entry).type_ as ::core::ffi::c_uint
            == CacheEntryType_XSD as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            xmldoc_release((*entry).doc);
            (*(*entry).schema).doc = ::core::ptr::null_mut();
            xmlSchemaFree((*entry).schema);
        } else if (*entry).type_ as ::core::ffi::c_uint
            == CacheEntryType_XDR as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            xmldoc_release((*entry).doc);
            xmldoc_release((*(*entry).schema).doc);
            (*(*entry).schema).doc = ::core::ptr::null_mut();
            xmlSchemaFree((*entry).schema);
        }

        free(entry as *mut ::core::ffi::c_void);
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
            return CacheEntryType_CacheEntryType_XDR;
        } else if xmlStrEqual((*root).name, core::ptr::addr_of!(XSD_schema) as *const xmlChar) != 0
            && xmlStrEqual((*(*root).ns).href, core::ptr::addr_of!(XSD_nsURI) as *const xmlChar) != 0
        {
            return CacheEntryType_CacheEntryType_XSD;
        }
    }
    return CacheEntryType_CacheEntryType_Invalid;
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
            let _fact = BAD_CAST;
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
            let _fact = BAD_CAST;
            b"namespace\0".as_ptr() as *const ::core::ffi::c_char as *mut xmlChar
        },
        &raw const DT_nsURI as *const xmlChar,
    );
    xmlSetProp(
        child,
        {
            let _fact = BAD_CAST;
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
    let mut entry: *mut cache_entry =
        malloc(core::mem::size_of::<cache_entry>() as size_t) as *mut cache_entry;
    let mut spctx: xmlSchemaParserCtxtPtr = core::ptr::null_mut::<xmlSchemaParserCtxt>();
    let mut new_doc: xmlDocPtr = xmlCopyDoc(doc, 1);

    link_datatypes(new_doc);

    /* TODO: if the nsURI is different from the default xmlns or targetNamespace,
     *       do we need to do something special here? */
    (*entry).type_ = CacheEntryType_XSD;
    (*entry).ref_ = 0;
    spctx = xmlSchemaNewDocParserCtxt(new_doc);

    (*entry).schema = Schema_parse(spctx);
    if !(*entry).schema.is_null() {
        xmldoc_init((*(*entry).schema).doc, v);
        (*entry).doc = (*(*entry).schema).doc;
        xmldoc_add_ref((*entry).doc);
    } else {
        WINE_FIXME!("failed to parse doc\n");
        xmlFreeDoc(new_doc);
        free(entry as *mut ::core::ffi::c_void);
        entry = core::ptr::null_mut::<cache_entry>();
    }
    xmlSchemaFreeParserCtxt(spctx);
    return entry;
}

unsafe extern "C" fn cache_entry_from_xdr_doc(
    mut doc: xmlDocPtr,
    mut nsURI: *const xmlChar,
    mut version: MSXML_VERSION,
) -> *mut cache_entry {
    let mut entry: *mut cache_entry =
        malloc(::core::mem::size_of::<cache_entry>() as size_t) as *mut cache_entry;
    let mut spctx: xmlSchemaParserCtxtPtr = ::core::ptr::null_mut::<xmlSchemaParserCtxt>();
    let mut new_doc: xmlDocPtr = xmlCopyDoc(doc, 1 as ::core::ffi::c_int);
    let mut xsd_doc: xmlDocPtr = XDR_to_XSD_doc(doc, nsURI);

    link_datatypes(xsd_doc);

    (*entry).type_ = CacheEntryType_XDR;
    (*entry).ref_ = 0 as LONG;
    spctx = xmlSchemaNewDocParserCtxt(xsd_doc);

    (*entry).schema = Schema_parse(spctx);
    if !(*entry).schema.is_null() {
        (*entry).doc = new_doc;
        xmldoc_init((*(*entry).schema).doc, version);
        xmldoc_init((*entry).doc, version);
        xmldoc_add_ref((*entry).doc);
        xmldoc_add_ref((*(*entry).schema).doc);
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

unsafe extern "C" fn cache_entry_from_url(
    mut url: VARIANT,
    mut nsURI: *const xmlChar,
    mut version: MSXML_VERSION,
) -> *mut cache_entry {
    let mut entry: *mut cache_entry = core::ptr::null_mut::<cache_entry>();
    let mut domdoc: *mut IXMLDOMDocument3 = core::ptr::null_mut::<IXMLDOMDocument3>();
    let mut doc: xmlDocPtr = core::ptr::null_mut::<xmlDoc>();
    let mut hr: HRESULT = dom_document_create(
        version,
        core::ptr::addr_of_mut!(domdoc) as *mut *mut core::ffi::c_void,
    );
    let mut b: VARIANT_BOOL = VARIANT_FALSE;
    let mut type_0: CacheEntryType = CacheEntryType_Invalid;

    if hr != S_OK {
        return core::ptr::null_mut::<cache_entry>();
    }
    assert!((!domdoc.is_null()));
    assert!((V_VT!(core::ptr::addr_of_mut!(url)) == (VT_BSTR as u16)));

    hr = IXMLDOMDocument3_load(domdoc, url, core::ptr::addr_of_mut!(b));
    if hr != S_OK {
        ERR!("load() returned %#lx.\n", hr);
        if b != VARIANT_TRUE {
            IXMLDOMDocument3_Release(domdoc);
            return core::ptr::null_mut::<cache_entry>();
        }
    }
    doc = (*xmlNodePtr_from_domnode(domdoc as *mut IXMLDOMNode, XML_DOCUMENT_NODE)).doc
        as xmlDocPtr;
    type_0 = cache_type_from_xmlDocPtr(doc);

    match type_0 as core::ffi::c_uint {
        2 => {
            entry = cache_entry_from_xsd_doc(doc, nsURI, version);
        }
        1 => {
            entry = cache_entry_from_xdr_doc(doc, nsURI, version);
        }
        _ => {
            entry = core::ptr::null_mut::<cache_entry>();
        }
    }
    IXMLDOMDocument3_Release(domdoc);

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
#[no_mangle]
pub unsafe extern "C" fn cache_from_doc_ns(
    mut iface: *mut IXMLDOMSchemaCollection2,
    mut node: *mut xmlnode,
) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    static mut query: [xmlChar; 17] = *b"//*/namespace::*\0";
    let mut nodeset: xmlXPathObjectPtr = core::ptr::null_mut();
    let mut ctxt: xmlXPathContextPtr = core::ptr::null_mut();

    (*This).read_only = 1;

    ctxt = xmlXPathNewContext((*(*node).node).doc as xmlDocPtr);

    nodeset = xmlXPathEvalExpression(core::ptr::addr_of!(query) as *const xmlChar, ctxt);
    xmlXPathFreeContext(ctxt);

    if !nodeset.is_null() {
        let mut pos: core::ffi::c_int = 0;
        let mut len: core::ffi::c_int = xmlXPathNodeSetGetLength!((*nodeset).nodesetval);

        while pos < len {
            let mut node_0: xmlNodePtr = xmlXPathNodeSetItem!((*nodeset).nodesetval, pos);
            if (*node_0).type_ == XML_NAMESPACE_DECL {
                static mut defns: [xmlChar; 37] = *b"http://www.w3.org/XML/1998/namespace\0";
                let mut ns: xmlNsPtr = node_0 as xmlNsPtr;
                let mut entry: *mut cache_entry = core::ptr::null_mut();

                /* filter out default uri */
                if xmlStrEqual((*ns).href, core::ptr::addr_of!(defns) as *const xmlChar) != 0 {
                    pos += 1;
                    continue;
                }

                entry = malloc(core::mem::size_of::<cache_entry>()) as *mut cache_entry;
                (*entry).type_ = CacheEntryType_NS;
                (*entry).ref_ = 1;
                (*entry).schema = core::ptr::null_mut();
                (*entry).doc = core::ptr::null_mut();

                cache_add_entry(This, (*ns).href, entry);
            }
            pos += 1;
        }

        xmlXPathFreeObject(nodeset);
    }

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
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));
    return ref_0 as ULONG;
}
unsafe extern "system" fn schema_cache_Release(iface: *mut IXMLDOMSchemaCollection2) -> ULONG {
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    if ref_ == 0 {
        let mut i: core::ffi::c_int;

        i = 0;
        while i < (*This).count {
            free(*(*This).uris.offset(i as isize) as *mut core::ffi::c_void);
            i += 1;
        }
        free((*This).uris as *mut core::ffi::c_void);
        xmlHashFree((*This).cache, cache_free as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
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

unsafe extern "system" fn schema_cache_add(
    iface: *mut IXMLDOMSchemaCollection2,
    uri: BSTR,
    mut var: VARIANT,
) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut name: *mut xmlChar = core::ptr::null_mut::<xmlChar>();

    if (*This).read_only != 0 {
        return E_FAIL;
    }

    name = if !uri.is_null() {
        xmlchar_from_wchar(uri as *const WCHAR)
    } else {
        xmlchar_from_wchar(&raw const emptyW as *const WCHAR)
    };

    match (V_VT!(&raw mut var) as u32) as i32 {
        VT_NULL => {
            {
                cache_remove_entry(This, name);
            }
        }
        VT_BSTR => {
            {
                let mut entry: *mut cache_entry = cache_entry_from_url(var, name, (*This).version);

                if !entry.is_null() {
                    cache_entry_add_ref(entry);
                } else {
                    free(name as *mut core::ffi::c_void);
                    return E_FAIL;
                }

                cache_add_entry(This, name, entry);
            }
        }
        VT_DISPATCH | VT_UNKNOWN => {
            {
                let mut doc: xmlDocPtr = core::ptr::null_mut::<xmlDoc>();
                let mut entry_0: *mut cache_entry = core::ptr::null_mut::<cache_entry>();
                let mut type_0: CacheEntryType = CacheEntryType_Invalid;
                let mut domnode: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
                IUnknown_QueryInterface(
                    V_UNKNOWN!(&raw mut var),
                    &raw const IID_IXMLDOMNode,
                    &raw mut domnode as *mut *mut core::ffi::c_void,
                );

                if !domnode.is_null() {
                    let mut type_1: DOMNodeType = NODE_INVALID;

                    IXMLDOMNode_get_nodeType(domnode, &raw mut type_1);
                    match type_1 as ::core::ffi::c_uint {
                        NODE_ELEMENT => {
                            let mut domdoc: *mut IXMLDOMDocument =
                                core::ptr::null_mut::<IXMLDOMDocument>();
                            let mut b: VARIANT_BOOL = 0;
                            let mut xml: BSTR = core::ptr::null_mut::<OLECHAR>();

                            IXMLDOMNode_get_xml(domnode, &raw mut xml);
                            dom_document_create(
                                (*This).version,
                                &raw mut domdoc as *mut *mut core::ffi::c_void,
                            );
                            IXMLDOMDocument_loadXML(domdoc, xml, &raw mut b);
                            SysFreeString(xml);
                            doc = (*xmlNodePtr_from_domnode(
                                domdoc as *mut IXMLDOMNode,
                                XML_DOCUMENT_NODE,
                            ))
                            .doc;
                        }
                        _ => {
                            doc = (*xmlNodePtr_from_domnode(domnode, XML_DOCUMENT_NODE)).doc;
                        }
                    }
                }

                if doc.is_null() {
                    IXMLDOMNode_Release(domnode);
                    free(name as *mut core::ffi::c_void);
                    return E_INVALIDARG;
                }
                type_0 = cache_type_from_xmlDocPtr(doc);

                if type_0 as ::core::ffi::c_uint
                    == CacheEntryType_XSD as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    entry_0 = cache_entry_from_xsd_doc(doc, name, (*This).version);
                } else if type_0 as ::core::ffi::c_uint
                    == CacheEntryType_XDR as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    entry_0 = cache_entry_from_xdr_doc(doc, name, (*This).version);
                } else {
                    WARN!("invalid schema!\n");
                    entry_0 = core::ptr::null_mut::<cache_entry>();
                }

                IXMLDOMNode_Release(domnode);

                if !entry_0.is_null() {
                    cache_entry_add_ref(entry_0);
                } else {
                    free(name as *mut core::ffi::c_void);
                    return E_FAIL;
                }

                cache_add_entry(This, name, entry_0);
            }
        }
        _ => {
            FIXME!(
                "arg type is not supported, %s\n",
                debugstr_variant(&raw mut var)
            );
            free(name as *mut core::ffi::c_void);
            return E_INVALIDARG;
        }
    }
    free(name as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "system" fn schema_cache_get(iface: *mut IXMLDOMSchemaCollection2, uri: BSTR, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut entry: *mut cache_entry = ::core::ptr::null_mut::<cache_entry>();
    let mut name: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(uri as *const WCHAR), node);
    if (*This).version as ::core::ffi::c_uint == MSXML6 as ::core::ffi::c_uint
    {
        if !node.is_null() {
            *node = ::core::ptr::null_mut::<IXMLDOMNode>();
        }
        return E_NOTIMPL;
    }
    if node.is_null() {
        return E_POINTER;
    }
    *node = ::core::ptr::null_mut::<IXMLDOMNode>();
    name = if !uri.is_null() {
        xmlchar_from_wchar(uri as *const WCHAR)
    } else {
        xmlchar_from_wchar(&raw const emptyW as *const WCHAR)
    };
    entry = xmlHashLookup((*This).cache, name) as *mut cache_entry;
    free(name as *mut ::core::ffi::c_void);
    if !entry.is_null() && !(*entry).doc.is_null() {
        return get_domdoc_from_xmldoc((*entry).doc, node as *mut *mut IXMLDOMDocument3);
    }
    return S_OK;
}

unsafe extern "system" fn schema_cache_remove(iface: *mut IXMLDOMSchemaCollection2, uri: BSTR) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut name: *mut xmlChar;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(uri as *const WCHAR));
    if (*This).version as ::core::ffi::c_uint == MSXML6 as ::core::ffi::c_uint {
        return E_NOTIMPL;
    }
    name = if !uri.is_null() {
        xmlchar_from_wchar(uri as *const WCHAR)
    } else {
        xmlchar_from_wchar(core::ptr::addr_of!(emptyW) as *const WCHAR)
    };
    cache_remove_entry(This, name);
    free(name as *mut ::core::ffi::c_void);
    return S_OK;
}

unsafe extern "system" fn schema_cache_get_length(iface: *mut IXMLDOMSchemaCollection2, length: *mut LONG) -> HRESULT {
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);

    if length.is_null() {
        return E_POINTER;
    }

    *length = (*This).count as LONG;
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

    TRACE!("(%p)->(%p)\n", This, collection);

    if collection.is_null() {
        return E_POINTER;
    }

    That = unsafe_impl_from_IXMLDOMSchemaCollection(collection);
    if That.is_null() {
        ERR!("external collection implementation\n");
        return E_FAIL;
    }

    /* TODO: detect errors while copying & return E_FAIL */
    xmlHashScan(
        (*That).cache,
        Some(
            cache_copy
                as unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *const xmlChar,
                ) -> (),
        ),
        This as *mut core::ffi::c_void,
    );

    return S_OK;
}

unsafe extern "system" fn schema_cache_get__newEnum(iface: *mut IXMLDOMSchemaCollection2, enumv: *mut *mut IUnknown) -> HRESULT {
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    TRACE!("(%p)->(%p)\n", This, enumv);
    return create_enumvariant(iface as *mut IUnknown, (TRUE) as BOOL, core::ptr::addr_of!(schemacache_enumvariant), enumv as *mut *mut IEnumVARIANT);
}

unsafe extern "system" fn schema_cache_validate(iface: *mut IXMLDOMSchemaCollection2) -> HRESULT {
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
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
    mut iface: *mut IXMLDOMSchemaCollection2,
    mut value: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, value);

    if value.is_null() {
        return E_POINTER;
    }
    *value = (*This).validateOnLoad;

    return S_OK;
}

unsafe extern "system" fn schema_cache_getSchema(
    mut iface: *mut IXMLDOMSchemaCollection2,
    mut namespaceURI: BSTR,
    mut schema: *mut *mut ISchema,
) -> HRESULT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    WINE_FIXME!("(%p)->(%s %p): stub\n", This, debugstr_w(namespaceURI as *const WCHAR), schema);
    if !schema.is_null() {
        *schema = core::ptr::null_mut::<ISchema>();
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn schema_cache_getDeclaration(iface: *mut IXMLDOMSchemaCollection2, node: *mut IXMLDOMNode, item: *mut *mut ISchemaItem) -> HRESULT {
    let This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    if !item.is_null() {
        *item = core::ptr::null_mut();
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn lookup_schema_elemDecl(
    mut schema: xmlSchemaPtr,
    mut node: xmlNodePtr,
) -> xmlSchemaElementPtr {
    let mut decl: xmlSchemaElementPtr = core::ptr::null_mut::<xmlSchemaElement>();
    let mut nsURI: *const xmlChar = get_node_nsURI(node);
    WINE_TRACE!("(%p, %p)\n", schema, node);
    if xmlStrEqual(nsURI, (*schema).targetNamespace) != 0 {
        decl = xmlHashLookup((*schema).elemDecl, (*node).name) as xmlSchemaElementPtr;
    }
    if decl.is_null() && xmlHashSize((*schema).schemasImports) > 1 {
        WINE_FIXME!("declaration not found in main schema - need to check schema imports!\n");
    }
    return decl;
}

unsafe extern "C" fn lookup_schema_element(
    mut schema: xmlSchemaPtr,
    mut node: xmlNodePtr,
) -> xmlNodePtr {
    let mut decl: xmlSchemaElementPtr = lookup_schema_elemDecl(schema, node);
    while !decl.is_null() && !(*decl).refDecl.is_null() {
        decl = (*decl).refDecl as xmlSchemaElementPtr;
    }
    return if !decl.is_null() {
        (*decl).node
    } else {
        core::ptr::null_mut::<xmlNode>()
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
    mut node: xmlNodePtr,
) -> XDR_DT {
    let mut This: *mut schema_cache = impl_from_IXMLDOMSchemaCollection2(iface);
    let mut schema: xmlSchemaPtr = get_node_schema(This, node);
    let mut dt: XDR_DT = DT_INVALID;
    WINE_TRACE!("(%p, %p)\n", This, node);
    if !(*node).ns.is_null()
        && xmlStrEqual((*(*node).ns).href, core::ptr::addr_of!(DT_nsURI) as *const xmlChar) != 0
    {
        dt = str_to_dt((*node).name, -(1));
    } else if !schema.is_null() {
        let mut str: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
        let mut schema_node: xmlNodePtr = lookup_schema_element(schema, node);
        str = xmlGetNsProp(
            schema_node as *const xmlNode,
            concat!(BAD_CAST, "dt\0").as_ptr() as *mut xmlChar,
            core::ptr::addr_of!(DT_nsURI) as *const xmlChar,
        );
        if !str.is_null() {
            dt = str_to_dt(str, -(1));
            xmlFree(str as *mut ::core::ffi::c_void);
        }
    }
    return dt;
}
#[no_mangle]
pub unsafe extern "C" fn SchemaCache_create(version: MSXML_VERSION, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let This: *mut schema_cache = malloc(core::mem::size_of::<schema_cache>() as usize) as *mut schema_cache;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IXMLDOMSchemaCollection2_iface.lpVtbl = core::ptr::addr_of!(XMLDOMSchemaCollection2Vtbl) as *const IXMLDOMSchemaCollection2Vtbl;
    (*This).cache = xmlHashCreate(DEFAULT_HASHTABLE_SIZE);
    (*This).allocated = 10;
    (*This).count = 0;
    (*This).uris = malloc(
        ((*This).allocated as usize).wrapping_mul(core::mem::size_of::<*mut xmlChar>() as usize),
    ) as *mut *mut xmlChar;
    (*This).ref_ = 1 as LONG;
    (*This).version = version;
    (*This).validateOnLoad = VARIANT_TRUE as VARIANT_BOOL;
    (*This).read_only = 0;
    init_dispex(
        core::ptr::addr_of_mut!((*This).dispex),
        core::ptr::addr_of_mut!((*This).IXMLDOMSchemaCollection2_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(schemacache_dispex),
    );

    *obj = core::ptr::addr_of_mut!((*This).IXMLDOMSchemaCollection2_iface) as *mut core::ffi::c_void;
    return S_OK;
}

// COM vtable tables — generated from schema.c by vtbl_gen.py
/// schema.c:1480 `static const IXMLDOMSchemaCollection2Vtbl XMLDOMSchemaCollection2Vtbl`  (slot order: rust:types_amd64.rs)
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
