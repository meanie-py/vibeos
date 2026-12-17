use crate::msxml3::saxreader::SAXXMLReader_create;
use crate::msxml3::bsc::bind_url;
use crate::msxml3::attribute::create_attribute;
use crate::msxml3::cdata::create_cdata;
use crate::msxml3::comment::create_comment;
use crate::msxml3::docfrag::create_doc_fragment;
use crate::msxml3::doctype::create_doc_type;
use crate::msxml3::domdoc::create_domdoc;
use crate::msxml3::element::create_element;
use crate::msxml3::entity::create_entity;
use crate::msxml3::entityref::create_entity_ref;
use crate::msxml3::notation::create_notation;
use crate::msxml3::parseerror::create_parse_error;
use crate::msxml3::bsc::detach_bsc;
use crate::msxml3::domdoc::domdoc_properties_clear_selection_namespaces;
use crate::msxml3::mxwriter::get_codepage_for_encoding;
use crate::msxml3::dispex::get_riid_from_tid;
use crate::msxml3::xmldoc::xmldoc;
use crate::msxml3::xpath::xpath_parse_selection_namespaces;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0015D8943C43: [u16; 9] = [0x0065u16, 0x006E, 0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_00B6499F78A1: [u16; 22] = [
    0x003Cu16, 0x003F, 0x0078, 0x006D, 0x006C, 0x0020, 0x0076, 0x0065, 0x0072, 0x0073,
    0x0069, 0x006F, 0x006E, 0x003D, 0x0022, 0x0031, 0x002E, 0x0030, 0x0022, 0x003F,
    0x003E, 0x0000,
];
pub static RUSTCONV_WSTR_01AE8BCA3FED: [u16; 2] = [0x0026u16, 0x0000];
pub static RUSTCONV_WSTR_075DE2B906DB: [u16; 2] = [0x000Au16, 0x0000];
pub static RUSTCONV_WSTR_07676518D90A: [u16; 5] = [0x003Cu16, 0x0061, 0x002F, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_09F75F484B50: [u16; 11] = [
    0x0020u16, 0x0076, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x003D, 0x0022,
    0x0000,
];
pub static RUSTCONV_WSTR_0A6EE9F1CD00: [u16; 11] = [
    0x0073u16, 0x0074, 0x0061, 0x006E, 0x0064, 0x0061, 0x006C, 0x006F, 0x006E, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_0B1BE3F8A398: [u16; 10] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x003A, 0x0078, 0x006D, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_0B856F2A1EA6: [u16; 2] = [0xFEFFu16, 0x0000];
pub static RUSTCONV_WSTR_12961A6B30EB: [u16; 20] = [
    0x002Fu16, 0x0064, 0x0065, 0x0073, 0x0063, 0x0065, 0x006E, 0x0064, 0x0061, 0x006E,
    0x0074, 0x003A, 0x003A, 0x006E, 0x006F, 0x0064, 0x0065, 0x0028, 0x0029, 0x0000,
];
pub static RUSTCONV_WSTR_1B53BE2C3F80: [u16; 3] = [0x003Du16, 0x0022, 0x0000];
pub static RUSTCONV_WSTR_1B9334FEECE6: [u16; 2] = [0x0022u16, 0x0000];
pub static RUSTCONV_WSTR_1D456FA9468B: [u16; 36] = [
    0x0075u16, 0x0072, 0x006E, 0x003A, 0x0073, 0x0063, 0x0068, 0x0065, 0x006D, 0x0061,
    0x0073, 0x002D, 0x006D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066,
    0x0074, 0x002D, 0x0063, 0x006F, 0x006D, 0x003A, 0x0064, 0x0061, 0x0074, 0x0061,
    0x0074, 0x0079, 0x0070, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_1F5E3113EC92: [u16; 3] = [0x003Cu16, 0x002F, 0x0000];
pub static RUSTCONV_WSTR_265304F3C22F: [u16; 12] = [
    0x0020u16, 0x0065, 0x006E, 0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x003D,
    0x0022, 0x0000,
];
pub static RUSTCONV_WSTR_277B3F29D487: [u16; 17] = [
    0x002Au16, 0x005B, 0x006C, 0x006F, 0x0063, 0x0061, 0x006C, 0x002D, 0x006E, 0x0061,
    0x006D, 0x0065, 0x0028, 0x0029, 0x003D, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_2A9A62982560: [u16; 3] = [0x003Cu16, 0x003F, 0x0000];
pub static RUSTCONV_WSTR_3ABFFC2BA08F: [u16; 10] = [0x003Cu16, 0x0021, 0x005B, 0x0043, 0x0044, 0x0041, 0x0054, 0x0041, 0x005B, 0x0000];
pub static RUSTCONV_WSTR_3C5E51FF7B23: [u16; 5] = [0x0026u16, 0x0067, 0x0074, 0x003B, 0x0000];
pub static RUSTCONV_WSTR_415A7A584334: [u16; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_45073E4BBC8E: [u16; 37] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0077, 0x0077, 0x0077,
    0x002E, 0x0077, 0x0033, 0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0058, 0x004D,
    0x004C, 0x002F, 0x0031, 0x0039, 0x0039, 0x0038, 0x002F, 0x006E, 0x0061, 0x006D,
    0x0065, 0x0073, 0x0070, 0x0061, 0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_48077B3A03B9: [u16; 6] = [0x004Eu16, 0x0044, 0x0041, 0x0054, 0x0041, 0x0000];
pub static RUSTCONV_WSTR_48B06AB93347: [u16; 5] = [0x0026u16, 0x006C, 0x0074, 0x003B, 0x0000];
pub static RUSTCONV_WSTR_4A633A0962CC: [u16; 4] = [0x002Du16, 0x002D, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_4C07E874F88B: [u16; 14] = [
    0x0020u16, 0x0073, 0x0074, 0x0061, 0x006E, 0x0064, 0x0061, 0x006C, 0x006F, 0x006E,
    0x0065, 0x003D, 0x0022, 0x0000,
];
pub static RUSTCONV_WSTR_4D70F4A881C7: [u16; 2] = [0x003Au16, 0x0000];
pub static RUSTCONV_WSTR_5D7C3C9CA61E: [u16; 6] = [0x0055u16, 0x0054, 0x0046, 0x002D, 0x0038, 0x0000];
pub static RUSTCONV_WSTR_621293836CAF: [u16; 2] = [0x003Cu16, 0x0000];
pub static RUSTCONV_WSTR_632A8A3E5C84: [u16; 3] = [0x0020u16, 0x0022, 0x0000];
pub static RUSTCONV_WSTR_63D562C9CB74: [u16; 6] = [0x0026u16, 0x0061, 0x006D, 0x0070, 0x003B, 0x0000];
pub static RUSTCONV_WSTR_71FD03B0C186: [u16; 3] = [0x002Fu16, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_72C9C2A1E5D3: [u16; 7] = [0x0050u16, 0x0055, 0x0042, 0x004C, 0x0049, 0x0043, 0x0000];
pub static RUSTCONV_WSTR_7759365BDB6C: [u16; 30] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0077, 0x0077, 0x0077,
    0x002E, 0x0077, 0x0033, 0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0032, 0x0030,
    0x0030, 0x0030, 0x002F, 0x0078, 0x006D, 0x006C, 0x006E, 0x0073, 0x002F, 0x0000,
];
pub static RUSTCONV_WSTR_79F036CF0D9B: [u16; 3] = [0x003Fu16, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_7C60158E705C: [u16; 8] = [0x0076u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_80CA3E003AE9: [u16; 51] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0077, 0x0069, 0x006E,
    0x0065, 0x0068, 0x0071, 0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061,
    0x0078, 0x002F, 0x0070, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0069,
    0x0065, 0x0073, 0x002F, 0x0065, 0x0078, 0x0074, 0x0065, 0x006E, 0x0073, 0x0069,
    0x006F, 0x006E, 0x002D, 0x0068, 0x0061, 0x006E, 0x0064, 0x006C, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_80E09B2F645F: [u16; 3] = [0x000Du16, 0x000A, 0x0000];
pub static RUSTCONV_WSTR_83434F631E6C: [u16; 7] = [0x0020u16, 0x0078, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_8D71B3FAAB82: [u16; 2] = [0x0020u16, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_9F076B7EB7FD: [u16; 2] = [0x0009u16, 0x0000];
pub static RUSTCONV_WSTR_9FD63677ACC7: [u16; 12] = [
    0x003Cu16, 0x0021, 0x004E, 0x004F, 0x0054, 0x0041, 0x0054, 0x0049, 0x004F, 0x004E,
    0x0020, 0x0000,
];
pub static RUSTCONV_WSTR_B98E282E4861: [u16; 7] = [0x0055u16, 0x0054, 0x0046, 0x002D, 0x0031, 0x0036, 0x0000];
pub static RUSTCONV_WSTR_C0C3C6C72909: [u16; 6] = [0x0073u16, 0x0070, 0x0061, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_C3C12F481566: [u16; 3] = [0x0027u16, 0x005D, 0x0000];
pub static RUSTCONV_WSTR_C46FF937C94F: [u16; 18] = [
    0x006Du16, 0x0061, 0x0078, 0x002D, 0x0065, 0x006C, 0x0065, 0x006D, 0x0065, 0x006E,
    0x0074, 0x002D, 0x0064, 0x0065, 0x0070, 0x0074, 0x0068, 0x0000,
];
pub static RUSTCONV_WSTR_C53F1704ADF8: [u16; 2] = [0x003Bu16, 0x0000];
pub static RUSTCONV_WSTR_C5D24A653DA6: [u16; 7] = [0x0026u16, 0x0071, 0x0075, 0x006F, 0x0074, 0x003B, 0x0000];
pub static RUSTCONV_WSTR_C8EDD75B0565: [u16; 6] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_C9A96A98ED9B: [u16; 46] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0070,
    0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0069, 0x0065, 0x0073, 0x002F,
    0x006C, 0x0065, 0x0078, 0x0069, 0x0063, 0x0061, 0x006C, 0x002D, 0x0068, 0x0061,
    0x006E, 0x0064, 0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_CF36B8167E00: [u16; 13] = [
    0x0064u16, 0x0065, 0x0073, 0x0063, 0x0065, 0x006E, 0x0064, 0x0061, 0x006E, 0x0074,
    0x003A, 0x003A, 0x0000,
];
pub static RUSTCONV_WSTR_CF71D260620F: [u16; 9] = [0x0070u16, 0x0072, 0x0065, 0x0073, 0x0065, 0x0072, 0x0076, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_D698E77C4A4C: [u16; 4] = [0x0031u16, 0x002E, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_D886B71B0E44: [u16; 3] = [0x0064u16, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_E5A4CC049F6B: [u16; 13] = [
    0x0070u16, 0x0072, 0x006F, 0x0068, 0x0069, 0x0062, 0x0069, 0x0074, 0x002D, 0x0064,
    0x0074, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_EA22493F9E34: [u16; 27] = [
    0x006Eu16, 0x006F, 0x0072, 0x006D, 0x0061, 0x006C, 0x0069, 0x007A, 0x0065, 0x002D,
    0x0061, 0x0074, 0x0074, 0x0072, 0x0069, 0x0062, 0x0075, 0x0074, 0x0065, 0x002D,
    0x0076, 0x0061, 0x006C, 0x0075, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_EEA078F18CE7: [u16; 5] = [0x003Cu16, 0x0021, 0x002D, 0x002D, 0x0000];
pub static RUSTCONV_WSTR_F34A5B6F7540: [u16; 4] = [0x003Eu16, 0x003C, 0x002F, 0x0000];
pub static RUSTCONV_WSTR_F5411BD97DAA: [u16; 4] = [0x005Du16, 0x005D, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_F5DE841BA3F9: [u16; 50] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0070,
    0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0069, 0x0065, 0x0073, 0x002F,
    0x0064, 0x0065, 0x0063, 0x006C, 0x0061, 0x0072, 0x0061, 0x0074, 0x0069, 0x006F,
    0x006E, 0x002D, 0x0068, 0x0061, 0x006E, 0x0064, 0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_F9F36001AF87: [u16; 7] = [0x0053u16, 0x0059, 0x0053, 0x0054, 0x0045, 0x004D, 0x0000];
pub static RUSTCONV_WSTR_FA802ED35611: [u16; 2] = [0x003Eu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut IID_domnode: IID = _GUID {
    Data1: 0x4f2f4ba2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb822 as ::core::ffi::c_ushort,
    Data3: 0x11df as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct string_buffer {
    pub data: *mut WCHAR,
    pub count: usize,
    pub capacity: usize,
    pub _status: HRESULT,
    pub status: *mut HRESULT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SupportErrorInfo {
    pub ISupportErrorInfo_iface: ISupportErrorInfo,
    pub ref_: LONG,
    pub iids: *const tid_t,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct node_dump_ns {
    pub entry: list,
    pub prefix: BSTR,
    pub uri: BSTR,
    pub own_uri: bool,
    pub depth: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct node_dump_context_scratch {
    pub data: *mut c_char,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct node_dump_context {
    pub buffer: string_buffer,
    pub scratch: node_dump_context_scratch,
    pub namespaces: list,
    pub depth: i32,
    pub indent: u32,
    pub needs_formatting: bool,
    pub only_utf16_encoding_decl: bool,
    pub stream: *mut ISequentialStream,
    pub codepage: UINT,
    pub status: HRESULT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct node_get_text_context {
    pub buffer: string_buffer,
    pub first_textual_child: bool,
    pub preserve: bool,
    pub ignored_ws: bool,
    pub depth: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct import_buffer {
    pub data: *mut c_char,
    pub cur: i32,
    pub len: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xsl_scripts_entry {
    pub script: *mut IActiveScript,
    pub uri: *const xmlChar,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xsl_scripts {
    pub entries: *mut xsl_scripts_entry,
    pub count: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct msxsl_script_site {
    pub IActiveScriptSite_iface: IActiveScriptSite,
    pub IServiceProvider_iface: IServiceProvider,
    pub refcount: LONG,
    pub provider: *mut IServiceProvider,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct parse_context {
    pub extension_handler: ISAXExtensionHandler,
    pub content_handler: ISAXContentHandler,
    pub lexical_handler: ISAXLexicalHandler,
    pub dtd_handler: ISAXDTDHandler,
    pub decl_handler: ISAXDeclHandler,
    pub reader_extension: *mut ISAXXMLReaderExtension,
    pub reader: *mut ISAXXMLReader,
    pub node: *mut domnode,
    pub buffer: string_buffer,
    pub root: *mut domnode,
    pub version: MSXML_VERSION,
    pub status: HRESULT,
    pub max_depth: i32,
    pub depth: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmldoc_context {
    pub xmldoc: xmlDocPtr,
    pub node: *mut domnode,
    pub xmlnode: *mut xmlNodePtr,
    pub tree: xmlNodePtr,
}


unsafe extern "C" fn string_buffer_init(buffer: *mut string_buffer) {
    memset(
        buffer as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<string_buffer>(),
    );
    (*buffer).status = core::ptr::addr_of_mut!((*buffer)._status);
}

unsafe extern "C" fn string_buffer_cleanup(buffer: *mut string_buffer) {
    free((*buffer).data as *mut core::ffi::c_void);
    (*buffer).data = core::ptr::null_mut();
    (*buffer).capacity = 0;
    (*buffer).count = 0;
}

unsafe extern "C" fn string_append(buffer: *mut string_buffer, str: *const WCHAR, len: UINT) {
    if *(*buffer).status != S_OK {
        return;
    }
    if !array_reserve(
        &raw mut (*buffer).data as *mut *mut core::ffi::c_void,
        &raw mut (*buffer).capacity,
        (*buffer).count.wrapping_add(len as usize),
        core::mem::size_of::<WCHAR>(),
    ) {
        *(*buffer).status = E_OUTOFMEMORY;
        string_buffer_cleanup(buffer);
        return;
    }
    memcpy(
        (*buffer).data.add((*buffer).count) as *mut core::ffi::c_void,
        str as *const core::ffi::c_void,
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    (*buffer).count = (*buffer).count.wrapping_add(len as usize);
}

unsafe extern "C" fn string_to_bstr_slice(
    buffer: *mut string_buffer,
    offset: size_t,
    length: size_t,
    str: *mut BSTR,
) -> HRESULT {
    if str.is_null() {
        string_buffer_cleanup(buffer);
        return E_INVALIDARG;
    }

    *str = core::ptr::null_mut();

    if *(*buffer).status != S_OK {
        string_buffer_cleanup(buffer);
        return *(*buffer).status;
    }

    if (length != 0 && offset >= (*buffer).count) || length.wrapping_add(offset) > (*buffer).count {
        *(*buffer).status = E_INVALIDARG;
        string_buffer_cleanup(buffer);
        return *(*buffer).status;
    }

    *str = SysAllocStringLen((*buffer).data.offset(offset as isize), length as UINT);
    string_buffer_cleanup(buffer);

    if !(*str).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    }
}

unsafe extern "C" fn string_to_bstr(buffer: *mut string_buffer, str: *mut BSTR) -> HRESULT {
    return string_to_bstr_slice(buffer, 0, (*buffer).count, str);
}
#[no_mangle]
pub unsafe extern "C" fn node_query_interface(node: *mut domnode, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> bool {
    if IsEqualGUID!(&raw const IID_domnode, riid) != false {
        *obj = node as *mut core::ffi::c_void;
        return true;
    }

    return false;
}

unsafe extern "C" fn impl_from_ISupportErrorInfo(
    iface: *mut ISupportErrorInfo,
) -> *mut SupportErrorInfo {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(SupportErrorInfo, ISupportErrorInfo_iface),
    ) as *mut SupportErrorInfo;
}

unsafe extern "system" fn SupportErrorInfo_QueryInterface(iface: *mut ISupportErrorInfo, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    *obj = core::ptr::null_mut();

    if IsEqualGUID!(riid, &raw const IID_IUnknown) || IsEqualGUID!(riid, &raw const IID_ISupportErrorInfo) {
        *obj = iface as *mut core::ffi::c_void;
        ISupportErrorInfo_AddRef(iface);
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn SupportErrorInfo_AddRef(iface: *mut ISupportErrorInfo) -> ULONG {
    let This: *mut SupportErrorInfo = impl_from_ISupportErrorInfo(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    return ref_0;
}

unsafe extern "system" fn SupportErrorInfo_Release(iface: *mut ISupportErrorInfo) -> ULONG {
    let This: *mut SupportErrorInfo = impl_from_ISupportErrorInfo(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}
unsafe extern "system" fn SupportErrorInfo_InterfaceSupportsErrorInfo(iface: *mut ISupportErrorInfo, riid: *const IID) -> HRESULT {
    let This: *mut SupportErrorInfo = impl_from_ISupportErrorInfo(iface);
    let mut tid: *const tid_t;

    tid = (*This).iids as *const tid_t;
    while *tid as ::core::ffi::c_uint != NULL_tid as ::core::ffi::c_int as ::core::ffi::c_uint {
        if IsEqualGUID!(riid, get_riid_from_tid(*tid)) != false {
            return S_OK;
        }
        tid = tid.offset(1);
    }

    return S_FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn node_create_supporterrorinfo(iids: *const tid_t, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut SupportErrorInfo = core::ptr::null_mut::<SupportErrorInfo>();
    This = malloc(core::mem::size_of::<SupportErrorInfo>()) as *mut SupportErrorInfo;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).ISupportErrorInfo_iface.lpVtbl =
        core::ptr::addr_of!(SupportErrorInfoVtbl) as *const ISupportErrorInfoVtbl;
    (*This).ref_ = 1;
    (*This).iids = iids;

    *obj = core::ptr::addr_of_mut!((*This).ISupportErrorInfo_iface) as *mut core::ffi::c_void;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_node_obj(node: *mut core::ffi::c_void) -> *mut domnode {
    let mut obj: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IUnknown_QueryInterface(node as *mut IUnknown, &IID_domnode, &mut obj as *mut *mut domnode as *mut *mut core::ffi::c_void);
    if obj.is_null() {
        WARN!("Node is not our IXMLDOMNode implementation.\n");
    }
    return if ((hr) >= 0) { obj } else { core::ptr::null_mut() };
}

unsafe extern "C" fn node_get_doc(node: *mut domnode) -> *mut domnode {
    return if !(*node).owner.is_null() {
        (*node).owner
    } else {
        node
    };
}
#[no_mangle]
pub unsafe extern "C" fn node_get_name(node: *mut domnode, name: *mut BSTR) -> HRESULT {
    return return_bstr((*node).qname as *const WCHAR, name);
}
#[no_mangle]
pub unsafe extern "C" fn node_append_data(node: *mut domnode, data: BSTR) -> HRESULT {
    let mut len: UINT;
    let mut current: UINT;
    let mut str: BSTR;

    len = SysStringLen(data);
    if len == 0 {
        return S_OK;
    }

    current = SysStringLen((*node).data);
    str = SysAllocStringLen(core::ptr::null_mut(), current.wrapping_add(len));
    if str.is_null() {
        return E_OUTOFMEMORY;
    }

    memcpy(
        str as *mut core::ffi::c_void,
        (*node).data as *const core::ffi::c_void,
        (current as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    memcpy(
        str.offset(current as isize) as *mut core::ffi::c_void,
        data as *const core::ffi::c_void,
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    *str.offset(current.wrapping_add(len) as isize) = 0;

    SysFreeString((*node).data);
    (*node).data = str;

    return S_OK;
}

unsafe extern "C" fn variant_get_str_value(
    src: *const VARIANT,
    tmp: *mut VARIANT,
    value: *mut BSTR,
) -> HRESULT {
    let mut hr: HRESULT;

    VariantInit(tmp);
    *value = core::ptr::null_mut();

    if V_VT!(src) == (VT_BSTR as u16) {
        *value = V_BSTR!(src);
        return S_OK;
    }

    hr = VariantChangeType(tmp, src, 0, (VT_BSTR as u16));
    if hr != S_OK {
        WARN!("Failed to change to BSTR\n");
        return hr;
    }

    *value = V_BSTR!(tmp);
    return S_OK;
}

unsafe extern "C" fn node_put_text_value(node: *mut domnode, value: *const VARIANT) -> HRESULT {
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();
    let mut str: BSTR = core::ptr::null_mut();

    if {
        hr = variant_get_str_value(value, &mut v, &mut str);
        hr
    } < 0
    {
        return hr;
    }

    hr = node_put_data(node, str as *const WCHAR);
    VariantClear(&mut v);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn node_put_value(node: *mut domnode, value: *mut VARIANT) -> HRESULT {
    let mut hr: HRESULT;

    match (*node).type_ {
        NODE_TEXT
        | NODE_COMMENT
        | NODE_PROCESSING_INSTRUCTION
        | NODE_CDATA_SECTION
        | NODE_ATTRIBUTE => {
            hr = node_put_text_value(node, value);
        }
        _ => {
            FIXME!("Unimplemented type %d.\n", (*node).type_);
            hr = E_NOTIMPL;
        }
    }

    return hr;
}

unsafe extern "C" fn get_node(node: *mut domnode, out: *mut *mut IXMLDOMNode) -> HRESULT {
    if out.is_null() {
        return E_INVALIDARG;
    }

    return create_node(node, out);
}

#[no_mangle]
pub unsafe extern "C" fn node_get_parent(
    node: *mut domnode,
    ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return get_node((*node).parent, ret);
}
#[no_mangle]
pub unsafe extern "C" fn node_get_child_nodes(
    node: *mut domnode,
    ret: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    if ret.is_null() {
        return E_INVALIDARG;
    }

    return create_children_nodelist(node, ret);
}

unsafe extern "C" fn node_from_entry(entry: *mut list) -> *mut domnode {
    return if !entry.is_null() {
        (entry as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode
    } else {
        core::ptr::null_mut()
    };
}
#[no_mangle]
pub unsafe extern "C" fn domnode_get_root_element(doc: *mut domnode) -> *mut domnode {
    let mut node: *mut domnode;

    node = ((*doc).children.next as *mut u8).sub(core::mem::offset_of!(domnode, entry)) as *mut domnode;
    while core::ptr::addr_of_mut!((*node).entry) != core::ptr::addr_of_mut!((*doc).children) {
        if (*node).type_ == NODE_ELEMENT {
            return node;
        }
        node = ((*node).entry.next as *mut u8).sub(core::mem::offset_of!(domnode, entry)) as *mut domnode;
    }

    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn domnode_get_dtd(doc: *mut domnode) -> *mut domnode {
    let mut node: *mut domnode;
    node = ((*doc).children.next as *mut u8).offset(
        -(core::mem::offset_of!(domnode, entry) as isize),
    ) as *mut domnode;
    while core::ptr::addr_of_mut!((*node).entry) != core::ptr::addr_of_mut!((*doc).children) {
        if (*node).type_ == NODE_DOCUMENT_TYPE {
            return node;
        }
        node = ((*node).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(domnode, entry) as isize),
        ) as *mut domnode;
    }
    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn domnode_get_first_child(node: *mut domnode) -> *mut domnode {
    return node_from_entry(list_head(core::ptr::addr_of_mut!((*node).children)));
}
#[no_mangle]
pub unsafe extern "C" fn domnode_get_last_child(node: *mut domnode) -> *mut domnode {
    return node_from_entry(list_tail(core::ptr::addr_of_mut!((*node).children)));
}

#[no_mangle]
pub unsafe extern "C" fn domnode_get_first_attribute(node: *mut domnode) -> *mut domnode {
    return node_from_entry(list_head(core::ptr::addr_of_mut!((*node).attributes)));
}
#[no_mangle]
pub unsafe extern "C" fn domnode_get_previous_sibling(mut node: *mut domnode) -> *mut domnode {
    if !(*node).parent.is_null() {
        return node_from_entry(list_prev(&raw mut (*(*node).parent).children, &raw mut (*node).entry));
    }

    return core::ptr::null_mut::<domnode>();
}

#[no_mangle]
pub unsafe extern "C" fn node_get_first_child(
    node: *mut domnode,
    ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return get_node(domnode_get_first_child(node), ret);
}
#[no_mangle]
pub unsafe extern "C" fn node_get_last_child(node: *mut domnode, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    return get_node(domnode_get_last_child(node), ret);
}
#[no_mangle]
pub unsafe extern "C" fn node_get_previous_sibling(
    node: *mut domnode,
    ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut sibling: *mut domnode = core::ptr::null_mut();

    if !(*node).parent.is_null() {
        sibling = node_from_entry(list_prev(
            core::ptr::addr_of_mut!((*(*node).parent).children),
            core::ptr::addr_of_mut!((*node).entry),
        ));
    }
    return get_node(sibling, ret);
}
#[no_mangle]
pub unsafe extern "C" fn domnode_get_next_sibling(node: *mut domnode) -> *mut domnode {
    if !(*node).parent.is_null() {
        return node_from_entry(list_next(
            &raw mut (*(*node).parent).children,
            &raw mut (*node).entry,
        ));
    }

    return ::core::ptr::null_mut::<domnode>();
}
#[no_mangle]
pub unsafe extern "C" fn domnode_get_next_attribute_sibling(node: *mut domnode) -> *mut domnode {
    if !(*node).parent.is_null() {
        return node_from_entry(list_next(
            &raw mut (*(*node).parent).attributes,
            &raw mut (*node).entry,
        ));
    }

    ::core::ptr::null_mut::<domnode>()
}
#[no_mangle]
pub unsafe extern "C" fn node_get_next_sibling(
    node: *mut domnode,
    ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return get_node(domnode_get_next_sibling(node), ret);
}

unsafe extern "C" fn domnode_is_valid_child_type(node: *const domnode, child: *mut domnode) -> bool {
    let mut n: *mut domnode = core::ptr::null_mut();
    if !((*node).type_ as u32 == NODE_DOCUMENT as u32
        || (*node).type_ as u32 == NODE_DOCUMENT_FRAGMENT as u32
        || (*node).type_ as u32 == NODE_ELEMENT as u32
        || (*node).type_ as u32 == NODE_ATTRIBUTE as u32)
    {
        return false;
    }

    if (*child).type_ as u32 == NODE_DOCUMENT_FRAGMENT as u32 {
        n = ((*child).children.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        while &raw mut (*n).entry != &raw mut (*child).children {
            if !domnode_is_valid_child_type(node, n) {
                return false;
            }
            n = ((*n).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        }
        return true;
    }

    match (*node).type_ as u32 {
        NODE_DOCUMENT => {
            if (*child).type_ as u32 == NODE_ELEMENT as u32 {
                // Document is allowed a single element child.
                n = ((*node).children.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
                while &raw mut (*n).entry != &raw const (*node).children as *mut list {
                    if (*n).type_ as u32 == NODE_ELEMENT as u32 {
                        return false;
                    }
                    n = ((*n).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
                }
                return true;
            }

            return (*child).type_ as u32 == NODE_COMMENT as u32
                || (*child).type_ as u32 == NODE_PROCESSING_INSTRUCTION as u32;
        }
        NODE_DOCUMENT_FRAGMENT | NODE_ELEMENT => {
            return (*child).type_ as u32 == NODE_TEXT as u32
                || (*child).type_ as u32 == NODE_COMMENT as u32
                || (*child).type_ as u32 == NODE_ELEMENT as u32
                || (*child).type_ as u32 == NODE_CDATA_SECTION as u32
                || (*child).type_ as u32 == NODE_ENTITY_REFERENCE as u32
                || (*child).type_ as u32 == NODE_PROCESSING_INSTRUCTION as u32;
        }
        NODE_ATTRIBUTE => {
            return (*child).type_ as u32 == NODE_TEXT as u32
                || (*child).type_ as u32 == NODE_ENTITY_REFERENCE as u32;
        }
        _ => return false,
    }
}

unsafe extern "C" fn domnode_set_owner(node: *mut domnode, owner: *mut domnode) {
    let mut n: *mut domnode = core::ptr::null_mut();
    let mut old_owner: *mut domnode = core::ptr::null_mut();
    let mut owner = node_get_doc(owner);

    assert!(!owner.is_null());

    old_owner = (*node).owner;
    if old_owner == owner {
        return;
    }

    list_remove(&raw mut (*node).owner_entry);
    (*node).owner = owner;
    (*owner).refcount = (*owner).refcount.wrapping_add((*node).refcount);
    list_add_tail(&raw mut (*owner).owned, &raw mut (*node).owner_entry);

    n = ((*node).children.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize))
        as *mut domnode;
    while &raw mut (*n).entry != &raw mut (*node).children {
        domnode_set_owner(n, owner);
        n = ((*n).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize))
            as *mut domnode;
    }

    n = ((*node).attributes.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize))
        as *mut domnode;
    while &raw mut (*n).entry != &raw mut (*node).attributes {
        domnode_set_owner(n, owner);
        n = ((*n).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize))
            as *mut domnode;
    }

    (*old_owner).refcount = (*old_owner).refcount.wrapping_sub((*node).refcount);
    if (*old_owner).refcount == 0 {
        domnode_destroy_tree(old_owner);
    }
}

unsafe extern "C" fn domnode_unlink_child(child: *mut domnode) {
    let mut node: *mut domnode;
    let mut top: *mut domnode = core::ptr::null_mut();

    if (*child).parent.is_null() {
        return;
    }

    /* TODO: should fail to remove doctype child */

    /* Drop references for the parent and up */
    node = (*child).parent;
    while !node.is_null() {
        top = node;
        (*node).refcount -= (*child).refcount;
        node = (*node).parent;
    }

    list_remove(core::ptr::addr_of_mut!((*child).entry));
    (*child).parent = core::ptr::null_mut();

    if (*top).refcount == 0 {
        domnode_destroy_tree(top);
    }
}

unsafe extern "C" fn domnode_add_refs(node: *mut domnode, count: u32) {
    let mut p: *mut domnode = node;

    while !p.is_null() {
        (*p).refcount = (*p).refcount.wrapping_add(count);
        p = (*p).parent;
    }
}

unsafe extern "C" fn domnode_insert_domnode(node: *mut domnode, child: *mut domnode, ref_child: *mut domnode) {
    let mut n: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut next: *mut domnode = core::ptr::null_mut::<domnode>();

    if (*child).type_ == NODE_DOCUMENT_FRAGMENT {
        n = ((*child).children.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        next = ((*n).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        while core::ptr::addr_of_mut!((*n).entry) != core::ptr::addr_of_mut!((*child).children) {
            domnode_insert_domnode(node, n, ref_child);
            n = next;
            next = ((*n).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        }

        return;
    }

    domnode_unlink_child(child);

    if !ref_child.is_null() {
        list_add_before(core::ptr::addr_of_mut!((*ref_child).entry), core::ptr::addr_of_mut!((*child).entry));
    } else {
        list_add_tail(core::ptr::addr_of_mut!((*node).children), core::ptr::addr_of_mut!((*child).entry));
    }

    (*child).parent = node;
    domnode_add_refs((*child).parent, (*child).refcount);
    domnode_set_owner(child, node);
}
#[no_mangle]
pub unsafe extern "C" fn node_insert_before(
    node: *mut domnode,
    new_child: *mut IXMLDOMNode,
    ref_child: *const VARIANT,
    ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut child_node: *mut domnode = core::ptr::null_mut();
    let mut ref_node: *mut domnode = core::ptr::null_mut();

    if new_child.is_null() {
        return E_INVALIDARG;
    }

    if !ret.is_null() {
        *ret = core::ptr::null_mut();
    }

    child_node = get_node_obj(new_child as *mut core::ffi::c_void);
    if child_node.is_null() {
        return E_FAIL;
    }

    match (*ref_child).n1.n2.vt as i32 {
        VT_EMPTY | VT_NULL => {}

        VT_UNKNOWN | VT_DISPATCH => {
            if (*ref_child).n1.n2.n3.punkVal.is_null() {
                // break out of match
            } else {
                ref_node = get_node_obj((*ref_child).n1.n2.n3.punkVal as *mut core::ffi::c_void);
                if ref_node.is_null() {
                    return E_FAIL;
                }
                if (*ref_node).parent != node {
                    WARN!("Reference node is not a child of this node.\n");
                    return E_FAIL;
                }
            }
        }

        _ => {
            FIXME!(
                "Unexpected reference node type %s.\n",
                debugstr_variant(ref_child)
            );
            return E_FAIL;
        }
    }

    if !domnode_is_valid_child_type(node, child_node) {
        WARN!(
            "Can't add node %p as a child for %p.\n",
            child_node,
            node
        );
        return E_FAIL;
    }

    domnode_insert_domnode(node, child_node, ref_node);

    if !ret.is_null() {
        *ret = new_child;
        IXMLDOMNode_AddRef(*ret);
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "C" fn node_replace_child(
    node: *mut domnode,
    newChild: *mut IXMLDOMNode,
    oldChild: *mut IXMLDOMNode,
    ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut old_child: *mut domnode;
    let mut new_child: *mut domnode;
    let mut curr: *mut domnode;
    let mut ref_: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if newChild.is_null() || oldChild.is_null() {
        return E_INVALIDARG;
    }

    if !ret.is_null() {
        *ret = core::ptr::null_mut();
    }

    new_child = get_node_obj(newChild as *mut core::ffi::c_void);
    if new_child.is_null() {
        return E_FAIL;
    }

    old_child = get_node_obj(oldChild as *mut core::ffi::c_void);
    if old_child.is_null() {
        return E_FAIL;
    }

    if (*old_child).parent != node {
        WARN!("Node %p is not a child of %p.\n", old_child, node);
        return E_INVALIDARG;
    }

    curr = node;
    while !curr.is_null() {
        if curr == new_child {
            WARN!("Attempt to create a cycle.\n");
            return E_FAIL;
        }
        curr = (*curr).parent;
    }

    V_VT!(&mut ref_) = (VT_DISPATCH as u16);
    V_DISPATCH!(&mut ref_) = oldChild as *mut IDispatch;
    hr = node_insert_before(node, newChild, &mut ref_, core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    node_remove_child(node, oldChild, ret)
}
#[no_mangle]
pub unsafe extern "C" fn node_unlink_children(mut node: *mut domnode) {
    let mut child: *mut domnode = ::core::ptr::null_mut::<domnode>();
    let mut next: *mut domnode = ::core::ptr::null_mut::<domnode>();
    child = ((*node).children.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(domnode, entry) as isize),
    ) as *mut domnode;
    next = ((*child).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(domnode, entry) as isize),
    ) as *mut domnode;
    while &raw mut (*child).entry != &raw mut (*node).children {
        domnode_unlink_child(child);
        child = next;
        next = ((*child).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, entry) as isize),
        ) as *mut domnode;
    }
}
unsafe extern "C" fn domnode_append_child(parent: *mut domnode, node: *mut domnode) {
    domnode_unlink_child(node);

    list_add_tail(core::ptr::addr_of_mut!((*parent).children), core::ptr::addr_of_mut!((*node).entry));
    (*node).parent = parent;
    domnode_add_refs((*node).parent, (*node).refcount);
    domnode_set_owner(node, parent);
}
#[no_mangle]
pub unsafe extern "C" fn node_put_data(node: *mut domnode, data: *const WCHAR) -> HRESULT {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
        _status: 0,
        status: core::ptr::null_mut::<HRESULT>(),
    };
    let mut p: *const WCHAR = data;
    let mut child: *mut domnode = core::ptr::null_mut::<domnode>();

    if (*node).flags & DOMNODE_READONLY_VALUE != 0 {
        return E_FAIL;
    }

    /* Markup is checked and rejected. */

    if (*node).type_ == NODE_COMMENT
        && !data.is_null()
        && !wcsstr(data, RUSTCONV_WSTR_4A633A0962CC.as_ptr()).is_null()
    {
        return E_INVALIDARG;
    }

    if (*node).type_ == NODE_PROCESSING_INSTRUCTION
        && !data.is_null()
        && !wcsstr(data, RUSTCONV_WSTR_79F036CF0D9B.as_ptr()).is_null()
    {
        return E_INVALIDARG;
    }

    string_buffer_init(&mut buffer);

    while !p.is_null() && *p != 0 {
        if *p == '\r' as WCHAR {
            if *p.offset(1) == '\n' as WCHAR {
                p = p.offset(1);
            }
            string_append(&mut buffer, RUSTCONV_WSTR_075DE2B906DB.as_ptr(), 1);
        } else {
            string_append(&mut buffer, p, 1);
        }
        p = p.offset(1);
    }

    (*node).flags &= !DOMNODE_PARSED_VALUE;

    match (*node).type_ {
        NODE_ATTRIBUTE | NODE_ELEMENT => {
            node_unlink_children(node);

            /* TODO: error handling */
            domnode_create(
                NODE_TEXT,
                core::ptr::null(),
                0,
                core::ptr::null(),
                0,
                (*node).owner,
                &mut child,
            );
            domnode_append_child(node, child);

            return string_to_bstr(&mut buffer, &mut (*child).data);
        }
        _ => {
            SysFreeString((*node).data);
            return string_to_bstr(&mut buffer, &mut (*node).data);
        }
    }
}

unsafe extern "C" fn node_dump_push_namespace(
    context: *mut node_dump_context,
    prefix: BSTR,
    uri: BSTR,
    own_uri: bool,
) {
    let mut ns: *mut node_dump_ns = core::ptr::null_mut();

    if (*context).status != S_OK {
        return;
    }

    ns = calloc(1, (core::mem::size_of::<node_dump_ns>()) as _) as *mut node_dump_ns;
    if ns.is_null() {
        (*context).status = E_OUTOFMEMORY;
        return;
    }

    (*ns).depth = (*context).depth;
    (*ns).prefix = prefix;
    (*ns).uri = uri;
    (*ns).own_uri = own_uri;

    list_add_tail(
        core::ptr::addr_of_mut!((*context).namespaces),
        core::ptr::addr_of_mut!((*ns).entry),
    );
}

unsafe extern "C" fn node_dump_pop_namespaces(context: *mut node_dump_context) {
    let mut ns: *mut node_dump_ns = core::ptr::null_mut::<node_dump_ns>();
    let mut next: *mut node_dump_ns = core::ptr::null_mut::<node_dump_ns>();
    ns = ((*context).namespaces.prev as *mut u8)
        .offset(-(core::mem::offset_of!(node_dump_ns, entry) as isize))
        as *mut node_dump_ns;
    next = ((*ns).entry.prev as *mut u8)
        .offset(-(core::mem::offset_of!(node_dump_ns, entry) as isize))
        as *mut node_dump_ns;
    while core::ptr::addr_of_mut!((*ns).entry) != core::ptr::addr_of_mut!((*context).namespaces) {
        if (*ns).depth != (*context).depth {
            break;
        }
        list_remove(core::ptr::addr_of_mut!((*ns).entry));
        if (*ns).own_uri {
            SysFreeString((*ns).uri);
        }
        free(ns as *mut core::ffi::c_void);
        ns = next;
        next = ((*ns).entry.prev as *mut u8)
            .offset(-(core::mem::offset_of!(node_dump_ns, entry) as isize))
            as *mut node_dump_ns;
    }
}

unsafe extern "C" fn node_dump_append(
    context: *mut node_dump_context,
    text: *const WCHAR,
    length: ::core::ffi::c_uint,
) {
    let mut written: ULONG = 0;
    let mut required: ULONG = 0;

    if (*context).status != S_OK {
        return;
    }

    if !(*context).stream.is_null() {
        if (*context).codepage == !(0 as ::core::ffi::c_uint) {
            (*context).status = ISequentialStream_Write(
                (*context).stream,
                text as *const ::core::ffi::c_void,
                (length as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()) as ULONG,
                &raw mut written,
            );
        } else {
            required = WideCharToMultiByte(
                (*context).codepage,
                0,
                text as LPCWSTR,
                length as ::core::ffi::c_int,
                ::core::ptr::null_mut::<CHAR>(),
                0,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) as ULONG;

            if !array_reserve(
                &raw mut (*context).scratch.data as *mut *mut ::core::ffi::c_void,
                &raw mut (*context).scratch.capacity,
                required as size_t,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            ) {
                (*context).status = E_OUTOFMEMORY;
                return;
            }

            WideCharToMultiByte(
                (*context).codepage,
                0,
                text as LPCWSTR,
                length as ::core::ffi::c_int,
                (*context).scratch.data as LPSTR,
                required as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
            (*context).status = ISequentialStream_Write(
                (*context).stream,
                (*context).scratch.data as *const ::core::ffi::c_void,
                required,
                &raw mut written,
            );
        }
    } else {
        string_append(&raw mut (*context).buffer, text, length as UINT);
    }
}

unsafe extern "C" fn node_get_pi_data(node: *const domnode, p: *mut BSTR) -> HRESULT {
    let mut context: node_dump_context = node_dump_context {
        buffer: string_buffer {
            data: core::ptr::null_mut::<WCHAR>(),
            count: 0,
            capacity: 0,
            _status: 0,
            status: core::ptr::null_mut::<HRESULT>(),
        },
        scratch: node_dump_context_scratch {
            data: core::ptr::null_mut::<core::ffi::c_char>(),
            capacity: 0,
        },
        namespaces: list {
            next: core::ptr::null_mut::<list>(),
            prev: core::ptr::null_mut::<list>(),
        },
        depth: 0,
        indent: 0,
        needs_formatting: false,
        only_utf16_encoding_decl: false,
        stream: core::ptr::null_mut::<ISequentialStream>(),
        codepage: 0,
        status: 0,
    };
    let mut separate: bool = false;
    let mut attr: *mut domnode = core::ptr::null_mut::<domnode>();
    if wcscmp(
        (*node).name as *const wchar_t,
        RUSTCONV_WSTR_415A7A584334.as_ptr() as *const wchar_t,
    ) == 0
    {
        string_buffer_init(&raw mut context.buffer);

        attr = ((*node).attributes.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong
                as isize),
        ) as *mut domnode;
        while &raw mut (*attr).entry != &raw const (*node).attributes as *mut list {
            if separate {
                node_dump_append(
                    &raw mut context,
                    RUSTCONV_WSTR_8D71B3FAAB82.as_ptr() as *const WCHAR,
                    1 as core::ffi::c_uint,
                );
            }
            node_dump(attr, &raw mut context);
            separate = true;
            attr = ((*attr).entry.next as *mut core::ffi::c_char).offset(
                -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong
                    as isize),
            ) as *mut domnode;
        }
        return string_to_bstr(&raw mut context.buffer, p);
    } else {
        return return_bstr(
            if !(*node).data.is_null() {
                (*node).data as *const WCHAR
            } else {
                RUSTCONV_WSTR_96A296D224F2.as_ptr() as *const WCHAR
            },
            p,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn node_get_data(node: *mut domnode, p: *mut BSTR) -> HRESULT {
    match (*node).type_ as u32 {
        NODE_TEXT | NODE_COMMENT | NODE_CDATA_SECTION => {
            return return_bstr(
                if !(*node).data.is_null() {
                    (*node).data as *const u16
                } else {
                    RUSTCONV_WSTR_96A296D224F2.as_ptr()
                },
                p,
            );
        }
        NODE_PROCESSING_INSTRUCTION => return node_get_pi_data(node, p),
        _ => {
            FIXME!("Unhandled type %d.\n", (*node).type_ as u32);
            return E_NOTIMPL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn node_remove_child(
    node: *mut domnode,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut child_node: *mut domnode = core::ptr::null_mut();

    if child.is_null() {
        return E_INVALIDARG;
    }

    if !oldChild.is_null() {
        *oldChild = core::ptr::null_mut();
    }

    child_node = get_node_obj(child as *mut core::ffi::c_void);
    if child_node.is_null() {
        return E_FAIL;
    }

    if (*child_node).parent != node {
        WARN!("Node %p is not a child of %p.\n", child, node);
        return E_INVALIDARG;
    }

    if (*child_node).type_ == NODE_DOCUMENT_TYPE {
        WARN!("Can't remove doctype child.\n");
        return E_FAIL;
    }

    domnode_unlink_child(child_node);

    if !oldChild.is_null() {
        IXMLDOMNode_AddRef(child);
        *oldChild = child;
    }

    S_OK
}

unsafe extern "C" fn domnode_unlink_attribute(attr: *mut domnode) {
    let mut node: *mut domnode = ::core::ptr::null_mut::<domnode>();
    let mut top: *mut domnode = ::core::ptr::null_mut::<domnode>();
    if (*attr).parent.is_null() {
        return;
    }
    node = (*attr).parent;
    while !node.is_null() {
        top = node;
        (*node).refcount = (*node).refcount.wrapping_sub((*attr).refcount);
        node = (*node).parent;
    }
    list_remove(&raw mut (*attr).entry);
    (*attr).parent = ::core::ptr::null_mut::<domnode>();
    if (*top).refcount == 0 {
        domnode_destroy_tree(top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn node_remove_attribute_node(
    node: *mut domnode,
    attr: *mut IXMLDOMAttribute,
    old_attr: *mut *mut IXMLDOMAttribute,
) -> HRESULT {
    let mut attr_node: *mut domnode;

    if attr.is_null() {
        return E_INVALIDARG;
    }

    if !old_attr.is_null() {
        *old_attr = core::ptr::null_mut();
    }

    attr_node = get_node_obj(attr as *mut core::ffi::c_void);
    if attr_node.is_null() {
        return E_FAIL;
    }

    if (*attr_node).parent != node {
        WARN!(
            "Node %p is not an attribute of %p.\n",
            attr,
            node
        );
        return E_INVALIDARG;
    }

    domnode_unlink_attribute(attr_node);

    if !old_attr.is_null() {
        IXMLDOMAttribute_AddRef(attr);
        *old_attr = attr;
    }

    /* Attribute node is never freed here, we'll always have outstanding references at this point. */

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn domnode_get_attribute(node: *const domnode, name: *const WCHAR, attr: *mut *mut domnode) -> HRESULT {
    let mut n: *mut domnode = core::ptr::null_mut::<domnode>();
    n = ((*node).attributes.next as *mut u8).offset(
        -(core::mem::offset_of!(domnode, entry) as isize),
    ) as *mut domnode;
    while core::ptr::addr_of_mut!((*n).entry) != core::ptr::addr_of!((*node).attributes) as *mut list {
        if wcscmp((*n).qname as *const wchar_t, name as *const wchar_t) == 0 {
            *attr = n;
            return S_OK;
        }
        n = ((*n).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(domnode, entry) as isize),
        ) as *mut domnode;
    }
    *attr = core::ptr::null_mut::<domnode>();
    return S_FALSE;
}

unsafe extern "C" fn is_same_uri(node: *const domnode, uri: *const WCHAR) -> bool {
    if !(*node).uri.is_null() {
        return !uri.is_null() && wcscmp((*node).uri, uri) == 0;
    }
    return uri.is_null();
}

unsafe extern "C" fn domnode_get_qualified_attribute(node: *const domnode, name: *const WCHAR, uri: *const WCHAR, attr: *mut *mut domnode) -> HRESULT {
    let mut n: *mut domnode = core::ptr::null_mut();
    n = ((*node).attributes.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    while core::ptr::addr_of_mut!((*n).entry) != core::ptr::addr_of!((*node).attributes) as *mut list {
        if wcscmp((*n).name as *const u16, name as *const u16) == 0 && is_same_uri(n, uri) as i32 != 0 {
            *attr = n;
            return S_OK;
        }
        n = ((*n).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    }
    *attr = core::ptr::null_mut();
    return S_FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn node_remove_attribute(node: *mut domnode, name: *const WCHAR, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut attr: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT;

    if name.is_null() {
        return E_INVALIDARG;
    }

    if !ret.is_null() {
        *ret = core::ptr::null_mut();
    }

    hr = domnode_get_attribute(node, name, &raw mut attr);
    if hr != S_OK {
        return hr;
    }

    if !ret.is_null() {
        hr = create_node(attr, ret);
    }

    if hr >= 0 {
        domnode_unlink_attribute(attr);
    }

    hr
}

unsafe extern "C" fn is_same_namespace_prefix(node: *const domnode, prefix: *const WCHAR) -> bool {
    if !(*node).prefix.is_null() {
        return !prefix.is_null() && wcscmp((*node).prefix, prefix) == 0;
    }

    return prefix.is_null();
}

unsafe extern "C" fn domnode_has_namespace_declaration_name(node: *const domnode) -> bool {
    if wcscmp((*node).qname as *const wchar_t, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0 {
        return true;
    }
    if is_same_namespace_prefix(node, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) {
        return true;
    }
    false
}

unsafe extern "C" fn domnode_insert_attribute(
    parent: *mut domnode,
    node: *mut domnode,
    ref_node: *mut domnode,
) {
    domnode_unlink_attribute(node);

    if !ref_node.is_null() {
        list_add_before(core::ptr::addr_of_mut!((*ref_node).entry), core::ptr::addr_of_mut!((*node).entry));
    } else {
        list_add_tail(core::ptr::addr_of_mut!((*parent).attributes), core::ptr::addr_of_mut!((*node).entry));
    }
    (*node).parent = parent;
    domnode_add_refs((*node).parent, (*node).refcount);
    domnode_set_owner(node, parent);
}
#[no_mangle]
pub unsafe extern "C" fn domnode_create(
    type_: DOMNodeType,
    name: *const WCHAR,
    name_len: c_int,
    uri: *const WCHAR,
    uri_len: c_int,
    owner: *mut domnode,
    node: *mut *mut domnode,
) -> HRESULT {
    let mut object: *mut domnode;
    let mut xmlns_xml: *mut domnode = core::ptr::null_mut();
    let mut p: *mut WCHAR;

    *node = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<domnode>()) as _) as *mut domnode;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    list_init(core::ptr::addr_of_mut!((*object).entry));
    list_init(core::ptr::addr_of_mut!((*object).owner_entry));
    list_init(core::ptr::addr_of_mut!((*object).children));
    list_init(core::ptr::addr_of_mut!((*object).attributes));
    list_init(core::ptr::addr_of_mut!((*object).owned));
    (*object).owner = owner;
    /* Document node does not have an owner */
    if !owner.is_null() {
        list_add_tail(core::ptr::addr_of_mut!((*owner).owned), core::ptr::addr_of_mut!((*object).owner_entry));
    }

    (*object).qname = SysAllocStringLen(name as *const OLECHAR, name_len as UINT);
    if type_ as c_uint == NODE_ELEMENT as c_uint || type_ as c_uint == NODE_ATTRIBUTE as c_uint
    {
        if !parser_is_valid_qualified_name((*object).qname as *const WCHAR) {
            domnode_destroy_tree(object);
            return E_FAIL;
        }

        p = wcschr((*object).qname as *const WCHAR, ':' as wchar_t) as *mut WCHAR;
        if !p.is_null() {
            (*object).prefix = SysAllocStringLen((*object).qname as *const OLECHAR, p.offset_from((*object).qname) as UINT);
            (*object).name = SysAllocString(p.offset(1 as isize) as *const OLECHAR);
        } else {
            (*object).name = (*object).qname;
        }
    } else {
        (*object).name = (*object).qname;
    }

    if uri_len != 0 {
        (*object).uri = SysAllocStringLen(uri as *const OLECHAR, uri_len as UINT);
        if (*object).uri.is_null() {
            domnode_destroy_tree(object);
            return E_OUTOFMEMORY;
        }
    }

    (*object).type_ = type_;
    match (*object).type_ as c_uint {
        x if x == NODE_PROCESSING_INSTRUCTION as c_uint => {
            if wcscmp((*object).name as *const wchar_t, RUSTCONV_WSTR_415A7A584334.as_ptr() as *const wchar_t) == 0 {
                (*object).flags |= DOMNODE_READONLY_VALUE as c_uint;
            }
        }
        x if x == NODE_ATTRIBUTE as c_uint => {
            if domnode_has_namespace_declaration_name(object) {
                (*object).flags |= DOMNODE_NS_DECL as c_uint;
            }
        }
        x if x == NODE_DOCUMENT as c_uint => {
            /* Stash implicit namespace as a document attribute, without a parent. */
            domnode_create(
                NODE_ATTRIBUTE,
                RUSTCONV_WSTR_0B1BE3F8A398.as_ptr(),
                9,
                core::ptr::null(),
                0,
                object,
                core::ptr::addr_of_mut!(xmlns_xml),
            );
            node_put_data(xmlns_xml, RUSTCONV_WSTR_45073E4BBC8E.as_ptr() as *const WCHAR);
            (*xmlns_xml).flags |= (DOMNODE_READONLY_VALUE | DOMNODE_NO_PARENT) as c_uint;
            domnode_insert_attribute(object, xmlns_xml, core::ptr::null_mut());
        }
        _ => {}
    }

    *node = object;

    S_OK
}

unsafe extern "C" fn parse_xml_decl_append_attribute(
    pi: *mut domnode,
    name: *const WCHAR,
    value: BSTR,
) -> HRESULT {
    let mut attribute: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = domnode_create(
        NODE_ATTRIBUTE,
        name,
        wcslen(name) as i32,
        core::ptr::null(),
        0,
        (*pi).owner,
        &mut attribute,
    );
    if hr < 0 {
        return hr;
    }

    hr = node_put_data(attribute, value);
    if hr >= 0 {
        domnode_insert_attribute(pi, attribute, core::ptr::null_mut());
    } else {
        domnode_destroy_tree(attribute);
    }

    hr
}

unsafe extern "C" fn parse_xml_decl(pi: *mut domnode, data: *const WCHAR) -> HRESULT {
    let mut version: BSTR = core::ptr::null_mut();
    let mut encoding: BSTR = core::ptr::null_mut();
    let mut standalone: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = parse_xml_decl_body(data, &raw mut version, &raw mut encoding, &raw mut standalone);
    if hr < 0 {
        return hr;
    }

    hr = parse_xml_decl_append_attribute(pi, RUSTCONV_WSTR_7C60158E705C.as_ptr(), version);

    if hr >= 0 && !encoding.is_null() {
        hr = parse_xml_decl_append_attribute(pi, RUSTCONV_WSTR_0015D8943C43.as_ptr(), encoding);
    }

    if hr >= 0 && !standalone.is_null() {
        hr = parse_xml_decl_append_attribute(pi, RUSTCONV_WSTR_0A6EE9F1CD00.as_ptr(), standalone);
    }

    SysFreeString(version);
    SysFreeString(encoding);
    SysFreeString(standalone);

    hr
}

#[no_mangle]
pub unsafe extern "C" fn create_pi_node(
    doc: *mut domnode,
    target: *const WCHAR,
    data: *const WCHAR,
    ret: *mut *mut IXMLDOMProcessingInstruction,
) -> HRESULT {
    let mut pi: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT;

    if ret.is_null() {
        return E_INVALIDARG;
    }

    if target.is_null() || *target == 0 {
        return E_FAIL;
    }

    *ret = core::ptr::null_mut();

    hr = domnode_create(
        NODE_PROCESSING_INSTRUCTION,
        target,
        wcslen(target) as core::ffi::c_int,
        core::ptr::null::<WCHAR>(),
        0,
        doc,
        &mut pi,
    );
    if hr < 0 {
        return hr;
    }

    if wcscmp(target, RUSTCONV_WSTR_415A7A584334.as_ptr()) == 0 {
        hr = parse_xml_decl(pi, data);
    } else {
        hr = node_put_data(pi, data);
    }

    if hr >= 0 {
        return create_node(pi, ret as *mut *mut IXMLDOMNode);
    }

    domnode_destroy_tree(pi);

    hr
}
#[no_mangle]
pub unsafe extern "C" fn node_append_child(
    node: *mut domnode,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut var: VARIANT = core::mem::zeroed();
    VariantInit(core::ptr::addr_of_mut!(var));
    return node_insert_before(node, child, core::ptr::addr_of_mut!(var), outChild);
}
#[no_mangle]
pub unsafe extern "C" fn node_has_childnodes(node: *const domnode, ret: *mut VARIANT_BOOL) -> HRESULT {
    if ret.is_null() {
        return E_INVALIDARG;
    }

    if list_empty(&raw const (*node).children) != 0 {
        *ret = VARIANT_FALSE;
        return S_FALSE;
    }

    *ret = VARIANT_TRUE;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_owner_document(node: *const domnode, doc: *mut *mut IXMLDOMDocument) -> HRESULT {
    let mut node_obj: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut hr: HRESULT;

    if doc.is_null() {
        return E_INVALIDARG;
    }

    hr = get_node((*node).owner, &mut node_obj);
    if hr < 0 {
        return hr;
    }

    hr = IXMLDOMNode_QueryInterface(node_obj, &IID_IXMLDOMDocument, doc as *mut *mut core::ffi::c_void);
    IXMLDOMNode_Release(node_obj);

    hr
}
#[no_mangle]
pub unsafe extern "C" fn domnode_addref(node: *mut domnode) -> *mut domnode {
    if !(*node).owner.is_null() {
        (*(*node).owner).refcount = (*(*node).owner).refcount.wrapping_add(1);
    }
    domnode_add_refs(node, 1);
    return node;
}
#[no_mangle]
pub unsafe extern "C" fn domdoc_create_properties(version: MSXML_VERSION) -> *mut domdoc_properties {
    let properties: *mut domdoc_properties =
        calloc(1, (core::mem::size_of::<domdoc_properties>()) as _) as *mut domdoc_properties;

    list_init(core::ptr::addr_of_mut!((*properties).namespaces.entries));
    (*properties).preserving = VARIANT_FALSE;
    (*properties).validating = VARIANT_TRUE;
    (*properties).schemaCache = core::ptr::null_mut();

    /* properties that are dependent on object versions */
    (*properties).version = version;
    (*properties).XPath = (version as u32 == MSXML4 as u32 || version as u32 == MSXML6 as u32);
    (*properties).prohibit_dtd = version as u32 == MSXML6 as u32;
    (*properties).normalize_attribute_values = false;
    (*properties).max_element_depth = if version as u32 > MSXML3 as u32 { 256 } else { 5000 };

    return properties;
}

unsafe extern "C" fn domdoc_properties_destroy(properties: *mut domdoc_properties) {
    if !(*properties).schemaCache.is_null() {
        IXMLDOMSchemaCollection2_Release((*properties).schemaCache);
    }
    domdoc_properties_clear_selection_namespaces(properties);
    SysFreeString((*properties).namespaces.value);
    (*properties).namespaces.value = core::ptr::null_mut();
    if !(*properties).uri.is_null() {
        IUri_Release((*properties).uri);
    }
    free(properties as *mut core::ffi::c_void);
}

unsafe extern "C" fn domdoc_properties_clone(
    properties: *const domdoc_properties,
) -> *mut domdoc_properties {
    let pcopy: *mut domdoc_properties =
        malloc(::core::mem::size_of::<domdoc_properties>() as size_t) as *mut domdoc_properties;

    if !pcopy.is_null() {
        (*pcopy).version = (*properties).version;
        (*pcopy).preserving = (*properties).preserving;
        (*pcopy).validating = (*properties).validating;
        (*pcopy).prohibit_dtd = (*properties).prohibit_dtd;
        (*pcopy).normalize_attribute_values = (*properties).normalize_attribute_values;
        (*pcopy).schemaCache = (*properties).schemaCache;
        if !(*pcopy).schemaCache.is_null() {
            IXMLDOMSchemaCollection2_AddRef((*pcopy).schemaCache);
        }
        (*pcopy).XPath = (*properties).XPath;
        (*pcopy).max_element_depth = (*properties).max_element_depth;
        list_init(&raw mut (*pcopy).namespaces.entries);
        (*pcopy).namespaces.value =
            SysAllocString((*properties).namespaces.value as *const OLECHAR);
        if !(*pcopy).namespaces.value.is_null() {
            xpath_parse_selection_namespaces((*pcopy).namespaces.value as *const WCHAR, pcopy);
        }

        (*pcopy).uri = (*properties).uri;
        if !(*pcopy).uri.is_null() {
            IUri_AddRef((*pcopy).uri);
        }
    }

    return pcopy;
}
#[no_mangle]
pub unsafe extern "C" fn domnode_destroy_tree(mut tree: *mut domnode) {
    let mut node: *mut domnode = ::core::ptr::null_mut::<domnode>();
    let mut next: *mut domnode = ::core::ptr::null_mut::<domnode>();
    if (*tree).type_ as ::core::ffi::c_uint == NODE_DOCUMENT as ::core::ffi::c_uint {
        node = ((*tree).owned.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, owner_entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut domnode;
        next = ((*node).owner_entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, owner_entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut domnode;
        while &raw mut (*node).owner_entry != &raw mut (*tree).owned {
            list_remove(&raw mut (*node).owner_entry);
            (*node).owner = ::core::ptr::null_mut::<domnode>();
            list_init(&raw mut (*node).children);
            list_init(&raw mut (*node).attributes);
            domnode_destroy_tree(node);
            node = next;
            next = ((*node).owner_entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(domnode, owner_entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut domnode;
        }
        domdoc_properties_destroy((*tree).__bindgen_anon_1.properties);
        (*tree).__bindgen_anon_1.properties = ::core::ptr::null_mut::<domdoc_properties>();
    } else {
        list_remove(&raw mut (*tree).owner_entry);
        node = ((*tree).children.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut domnode;
        next = ((*node).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut domnode;
        while &raw mut (*node).entry != &raw mut (*tree).children {
            list_remove(&raw mut (*node).entry);
            (*node).parent = ::core::ptr::null_mut::<domnode>();
            domnode_destroy_tree(node);
            node = next;
            next = ((*node).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(domnode, entry) as ::core::ffi::c_ulonglong
                    as isize),
            ) as *mut domnode;
        }
        node = ((*tree).attributes.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut domnode;
        next = ((*node).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut domnode;
        while &raw mut (*node).entry != &raw mut (*tree).attributes {
            list_remove(&raw mut (*node).entry);
            domnode_destroy_tree(node);
            node = next;
            next = ((*node).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(domnode, entry) as ::core::ffi::c_ulonglong
                    as isize),
            ) as *mut domnode;
        }
        if (*tree).type_ as ::core::ffi::c_uint == NODE_DOCUMENT_TYPE as ::core::ffi::c_uint {
            parser_dtd_release((*tree).__bindgen_anon_1.dtd as *mut dtd);
            (*tree).__bindgen_anon_1.dtd = ::core::ptr::null_mut::<dtd>();
        }
    }
    if !(*tree).prefix.is_null() {
        SysFreeString((*tree).prefix);
        SysFreeString((*tree).qname);
    }
    SysFreeString((*tree).name);
    SysFreeString((*tree).data);
    SysFreeString((*tree).uri);
    free(tree as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn domnode_release(mut node: *mut domnode) {
    let mut top: *mut domnode = ::core::ptr::null_mut::<domnode>();
    if !(*node).owner.is_null() {
        (*(*node).owner).refcount = (*(*node).owner).refcount.wrapping_sub(1);
    }
    while !node.is_null() {
        top = node;
        (*node).refcount = (*node).refcount.wrapping_sub(1);
        node = (*node).parent;
    }
    if (*top).refcount == 0 {
        domnode_destroy_tree(top);
    }
}
#[no_mangle]
pub unsafe extern "C" fn node_clone_domnode(
    node: *mut domnode,
    deep: bool,
    cloned: *mut *mut domnode,
) -> HRESULT {
    let mut object: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut n: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut child: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut hr: HRESULT = 0;

    *cloned = core::ptr::null_mut::<domnode>();

    hr = domnode_create(
        (*node).type_,
        (*node).qname as *const WCHAR,
        SysStringLen((*node).qname) as core::ffi::c_int,
        (*node).uri as *const WCHAR,
        SysStringLen((*node).uri) as core::ffi::c_int,
        (*node).owner,
        &raw mut object,
    );
    if hr < 0 {
        return hr;
    }
    (*object).flags |= (*node).flags & DOMNODE_USE_EMPTY_TAG as core::ffi::c_uint;

    if (*node).type_ as core::ffi::c_uint == NODE_DOCUMENT as core::ffi::c_uint {
        (*object).__bindgen_anon_1.properties =
            domdoc_properties_clone((*node).__bindgen_anon_1.properties);
    } else if (*node).type_ as core::ffi::c_uint == NODE_DOCUMENT_TYPE as core::ffi::c_uint {
        (*object).__bindgen_anon_1.dtd =
            parser_dtd_addref((*node).__bindgen_anon_1.dtd as *mut dtd) as *mut dtd;
    }

    if deep {
        n = ((*node).children.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong
                as isize),
        ) as *mut domnode;
        while &raw mut (*n).entry != &raw mut (*node).children {
            node_clone_domnode(n, true, &raw mut child);
            domnode_append_child(object, child);
            n = ((*n).entry.next as *mut core::ffi::c_char).offset(
                -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong
                    as isize),
            ) as *mut domnode;
        }
    }

    n = ((*node).attributes.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong as isize),
    ) as *mut domnode;
    while &raw mut (*n).entry != &raw mut (*node).attributes {
        node_clone_domnode(n, true, &raw mut child);
        domnode_insert_attribute(object, child, core::ptr::null_mut::<domnode>());
        n = ((*n).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong
                as isize),
        ) as *mut domnode;
    }

    if !(*node).data.is_null() {
        (*object).data = SysAllocStringLen(
            (*node).data as *const OLECHAR,
            SysStringLen((*node).data),
        );
    }

    *cloned = object;

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn node_clone(node: *mut domnode, deep: VARIANT_BOOL, out: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut cloned_node: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT;

    if out.is_null() {
        return E_INVALIDARG;
    }

    *out = core::ptr::null_mut();

    hr = node_clone_domnode(node, deep != 0, &raw mut cloned_node);
    if hr < 0 {
        return hr;
    }

    hr = create_node(cloned_node, out);
    if hr < 0 {
        domnode_destroy_tree(cloned_node);
    }

    hr
}

unsafe extern "C" fn is_preserving_whitespace(mut node: *const domnode) -> bool {
    let mut doc: *const domnode = if !(*node).owner.is_null() {
        (*node).owner as *const domnode
    } else {
        node
    };
    let mut attr: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut value: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut ret: bool = false;
    if (*(*doc).__bindgen_anon_1.properties).preserving as i32 == (VARIANT_TRUE) as _ {
        return true;
    }
    if (*node).type_ as u32 != NODE_ELEMENT as u32 {
        return false;
    }
    while !node.is_null() {
        if domnode_get_qualified_attribute(
            node,
            RUSTCONV_WSTR_C0C3C6C72909.as_ptr(),
            RUSTCONV_WSTR_45073E4BBC8E.as_ptr(),
            &mut attr,
        ) == S_OK
        {
            if node_get_text(attr, &mut value) == S_OK {
                ret = wcscmp(value, RUSTCONV_WSTR_CF71D260620F.as_ptr()) == 0;
                SysFreeString(value);
                return ret;
            }
        }
        node = (*node).parent;
    }
    false
}

unsafe extern "C" fn domnode_get_text_trim(text: *mut WCHAR, length: *mut UINT) -> *mut WCHAR {
    let mut start: *mut WCHAR = text;
    let mut len: UINT = *length;

    while !start.is_null() && xml_is_space(*start) as ::core::ffi::c_int != 0 {
        start = start.offset(1);
        len = len.wrapping_sub(1);
    }

    while len != 0
        && xml_is_space(*start.offset(len.wrapping_sub(1) as isize)) as ::core::ffi::c_int != 0
    {
        len = len.wrapping_sub(1);
    }

    *length = len;
    return start;
}

unsafe extern "C" fn domnode_get_text_trim_leading(text: *const WCHAR, length: *mut UINT) -> *const WCHAR {
    let mut start: *const WCHAR = text;
    let mut len: UINT = *length;
    while !start.is_null() && xml_is_space(*start) != false {
        start = start.offset(1);
        len = len.wrapping_sub(1);
    }
    *length = len;
    return start;
}

unsafe extern "C" fn domnode_get_text_trim_trailing(buffer: *mut string_buffer) {
    while (*buffer).count != 0
        && xml_is_space(
            *(*buffer)
                .data
                .offset(((*buffer).count - 1) as isize),
        ) != false
    {
        (*buffer).count -= 1;
    }
}

unsafe extern "C" fn domnode_append_ignored(node: *const domnode, flags: UINT, context: *mut node_get_text_context) {
    /* Skip all leading ignored space */
    if (*context).buffer.count == 0 {
        return;
    }

    if !(*context).ignored_ws && ((*node).flags & flags) != 0 {
        (*context).ignored_ws = true;
        if !(*context).first_textual_child || (*context).preserve {
            string_append(&raw mut (*context).buffer, RUSTCONV_WSTR_8D71B3FAAB82.as_ptr(), 1);
            (*context).first_textual_child = false;
        }
    }
}

unsafe extern "C" fn domnode_append_ignored_pre(
    node: *mut domnode,
    context: *mut node_get_text_context,
) {
    let sibling: *mut domnode = domnode_get_previous_sibling(node);

    if !sibling.is_null() {
        if (*sibling).type_ == NODE_ELEMENT {
            return domnode_append_ignored(sibling, DOMNODE_IGNORED_WS, context);
        }
    } else if !(*node).parent.is_null() && (*(*node).parent).type_ == NODE_ELEMENT {
        domnode_append_ignored(node, DOMNODE_IGNORED_WS_AFTER_STARTTAG, context);
    }
}

unsafe extern "C" fn is_space_data(mut data: *const WCHAR) -> bool {
    while *data != 0 {
        if !xml_is_space(*data) {
            return false;
        }
        data = data.offset(1);
    }
    true
}

unsafe extern "C" fn domnode_get_text(node: *const domnode, context: *mut node_get_text_context) {
    let buffer: *mut string_buffer = &raw mut (*context).buffer;
    let mut child: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut start: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut length: UINT = 0;
    match (*node).type_ as core::ffi::c_uint {
        NODE_TEXT => {
            if (*context).first_textual_child as core::ffi::c_int != 0 && !(*context).preserve {
                length = SysStringLen((*node).data);
                start = domnode_get_text_trim_leading((*node).data as *const WCHAR, &raw mut length);
                string_append(&raw mut (*context).buffer, start, length);
            } else if !(*context).preserve
                && is_space_data((*node).data as *const WCHAR) as core::ffi::c_int != 0
            {
                string_append(
                    &raw mut (*context).buffer,
                    RUSTCONV_WSTR_8D71B3FAAB82.as_ptr(),
                    1,
                );
            } else {
                string_append(
                    &raw mut (*context).buffer,
                    (*node).data as *const WCHAR,
                    SysStringLen((*node).data),
                );
            }
            (*context).first_textual_child = false;
            (*context).ignored_ws = false;
        }
        NODE_CDATA_SECTION => {
            string_append(
                buffer,
                (*node).data as *const WCHAR,
                SysStringLen((*node).data),
            );
            (*context).first_textual_child = false;
            (*context).ignored_ws = false;
        }
        NODE_ELEMENT => {
            child = ((*node).children.next as *mut core::ffi::c_char).offset(
                -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong
                    as isize),
            ) as *mut domnode;
            while &raw mut (*child).entry != &raw const (*node).children as *mut list {
                domnode_append_ignored_pre(child, context);
                if (*child).type_ as core::ffi::c_uint == NODE_ELEMENT as core::ffi::c_uint {
                    (*context).depth += 1;
                }
                domnode_get_text(child, context);
                if (*child).type_ as core::ffi::c_uint == NODE_ELEMENT as core::ffi::c_uint {
                    (*context).depth -= 1;
                }
                child = ((*child).entry.next as *mut core::ffi::c_char).offset(
                    -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong
                        as isize),
                ) as *mut domnode;
            }
        }
        _ => {}
    };
}

unsafe extern "C" fn domnode_get_attribute_value(attr: *mut domnode, buffer: *mut string_buffer) {
    let doc: *mut domnode = node_get_doc(attr);
    let properties: *const domdoc_properties = (*doc).__bindgen_anon_1.properties;
    let mut child: *mut domnode;
    let mut p: *const WCHAR;

    if (*properties).normalize_attribute_values != false && ((*attr).flags & DOMNODE_PARSED_VALUE) != 0 {
        child = ((*attr).children.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        while &raw mut (*child).entry != &raw mut (*attr).children {
            p = (*child).data as *const WCHAR;
            while *p != 0 {
                if *p == '\n' as WCHAR || *p == '\t' as WCHAR {
                    string_append(buffer, RUSTCONV_WSTR_8D71B3FAAB82.as_ptr(), 1);
                } else {
                    string_append(buffer, p, 1);
                }
                p = p.offset(1);
            }
            child = ((*child).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        }
    } else {
        child = ((*attr).children.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        while &raw mut (*child).entry != &raw mut (*attr).children {
            string_append(buffer, (*child).data as *const WCHAR, SysStringLen((*child).data));
            child = ((*child).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn node_get_text(node: *mut domnode, text: *mut BSTR) -> HRESULT {
    let mut context: node_get_text_context = core::mem::zeroed();
    let mut child: *mut domnode;
    let mut start: *const WCHAR;
    let mut length: UINT;

    string_buffer_init(core::ptr::addr_of_mut!(context.buffer));
    context.preserve = is_preserving_whitespace(node);
    match (*node).type_ as u32 {
        NODE_COMMENT | NODE_ENTITY_REFERENCE | NODE_CDATA_SECTION | NODE_ENTITY => {
            return return_bstr((*node).data as *const WCHAR, text);
        }
        NODE_PROCESSING_INSTRUCTION => {
            return node_get_pi_data(node, text);
        }
        NODE_TEXT => {
            if context.preserve {
                string_append(
                    core::ptr::addr_of_mut!(context.buffer),
                    (*node).data as *const WCHAR,
                    SysStringLen((*node).data),
                );
            } else {
                length = SysStringLen((*node).data);
                start = domnode_get_text_trim((*node).data as *mut WCHAR, core::ptr::addr_of_mut!(length));
                string_append(core::ptr::addr_of_mut!(context.buffer), start, length);
            }
            return string_to_bstr(core::ptr::addr_of_mut!(context.buffer), text);
        }
        NODE_ATTRIBUTE => {
            domnode_get_attribute_value(node, core::ptr::addr_of_mut!(context.buffer));
            return string_to_bstr(core::ptr::addr_of_mut!(context.buffer), text);
        }
        NODE_DOCUMENT | NODE_DOCUMENT_FRAGMENT => {
            context.first_textual_child = true;
            child = ((*node).children.next as *mut u8).offset(
                -(core::mem::offset_of!(domnode, entry) as isize),
            ) as *mut domnode;
            while core::ptr::addr_of_mut!((*child).entry) != core::ptr::addr_of_mut!((*node).children) {
                domnode_get_text(child, core::ptr::addr_of_mut!(context));
                child = ((*child).entry.next as *mut u8).offset(
                    -(core::mem::offset_of!(domnode, entry) as isize),
                ) as *mut domnode;
            }
            if !context.preserve {
                domnode_get_text_trim_trailing(core::ptr::addr_of_mut!(context.buffer));
            }
            return string_to_bstr(core::ptr::addr_of_mut!(context.buffer), text);
        }
        NODE_ELEMENT => {
            context.first_textual_child = true;
            domnode_get_text(node, core::ptr::addr_of_mut!(context));
            if !context.preserve {
                domnode_get_text_trim_trailing(core::ptr::addr_of_mut!(context.buffer));
            }
            return string_to_bstr(core::ptr::addr_of_mut!(context.buffer), text);
        }
        _ => {
            FIXME!("not implemented for node type %d\n", (*node).type_ as u32);
            return E_NOTIMPL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn node_get_preserved_text(
    node: *const domnode,
    text: *mut BSTR,
) -> HRESULT {
    let mut context: node_get_text_context = node_get_text_context {
        buffer: string_buffer {
            data: core::ptr::null_mut::<WCHAR>(),
            count: 0,
            capacity: 0,
            _status: 0,
            status: core::ptr::null_mut::<HRESULT>(),
        },
        first_textual_child: false,
        preserve: false,
        ignored_ws: false,
        depth: 0,
    };
    string_buffer_init(core::ptr::addr_of_mut!(context.buffer));
    context.preserve = true;

    match (*node).type_ as u32 {
        NODE_ELEMENT => {
            domnode_get_text(node, core::ptr::addr_of_mut!(context));
            return string_to_bstr(core::ptr::addr_of_mut!(context.buffer), text);
        }
        _ => {
            FIXME!("not implemented for node type %d\n", (*node).type_ as u32);
            return E_NOTIMPL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn node_get_value(node: *mut domnode, value: *mut VARIANT) -> HRESULT {
    if value.is_null() {
        return E_INVALIDARG;
    }

    match (*node).type_ {
        NODE_TEXT
        | NODE_CDATA_SECTION
        | NODE_ATTRIBUTE
        | NODE_PROCESSING_INSTRUCTION
        | NODE_COMMENT => {
            (*value).n1.n2.vt = (VT_BSTR as u16);
            return node_get_text(node, &raw mut (*value).n1.n2.n3.bstrVal);
        }
        _ => {
            FIXME!("Unsupported type %d.\n", (*node).type_);
            return E_NOTIMPL;
        }
    }
}

unsafe extern "C" fn node_dump_xml_text(node: *mut domnode, context: *mut node_dump_context) {
    let mut p: BSTR = (*node).data;
    while !p.is_null() && *p != 0 {
        if *p == '<' as u16 {
            node_dump_append(context, RUSTCONV_WSTR_48B06AB93347.as_ptr(), 4);
        } else if *p == '>' as u16 {
            node_dump_append(context, RUSTCONV_WSTR_3C5E51FF7B23.as_ptr(), 4);
        } else if *p == '&' as u16 {
            node_dump_append(context, RUSTCONV_WSTR_63D562C9CB74.as_ptr(), 5);
        } else if *p == '\n' as u16 {
            node_dump_append(context, RUSTCONV_WSTR_80E09B2F645F.as_ptr(), 2);
        } else {
            node_dump_append(context, p as *const WCHAR, 1);
        }
        p = p.offset(1);
    }
}

unsafe extern "C" fn node_dump_xml_attr(node: *mut domnode, context: *mut node_dump_context) {
    let mut p: BSTR = (*node).data;
    while !p.is_null() && *p != 0 {
        if *p == '<' as WCHAR {
            node_dump_append(context, RUSTCONV_WSTR_48B06AB93347.as_ptr(), 4);
        } else if *p == '>' as WCHAR {
            node_dump_append(context, RUSTCONV_WSTR_3C5E51FF7B23.as_ptr(), 4);
        } else if *p == '&' as WCHAR {
            node_dump_append(context, RUSTCONV_WSTR_63D562C9CB74.as_ptr(), 5);
        } else if *p == '"' as WCHAR {
            node_dump_append(context, RUSTCONV_WSTR_C5D24A653DA6.as_ptr(), 6);
        } else {
            node_dump_append(context, p as *const WCHAR, 1);
        }
        p = p.offset(1);
    }
}

unsafe extern "C" fn node_dump_xml(node: *mut domnode, context: *mut node_dump_context) {
    let mut p: BSTR = (*node).data;
    while !p.is_null() && *p != 0 {
        if *p == '\n' as u16 {
            node_dump_append(context, RUSTCONV_WSTR_80E09B2F645F.as_ptr(), 2);
        } else {
            node_dump_append(context, p as *const u16, 1);
        }
        p = p.offset(1);
    }
}

unsafe extern "C" fn node_dump_pi(node: *mut domnode, context: *mut node_dump_context) {
    let mut value: VARIANT = core::mem::zeroed();

    node_dump_append(context, RUSTCONV_WSTR_2A9A62982560.as_ptr(), 2);
    node_dump_append(context, (*node).name, SysStringLen((*node).name));
    if wcscmp((*node).name, RUSTCONV_WSTR_415A7A584334.as_ptr()) == 0
    {
        /* Make sure attributes are in correct order. */

        node_dump_append(context, RUSTCONV_WSTR_09F75F484B50.as_ptr(), 10);
        if node_get_attribute_value(node, RUSTCONV_WSTR_7C60158E705C.as_ptr(), &mut value) == S_OK
        {
            node_dump_append(context, V_BSTR!(&mut value), SysStringLen(V_BSTR!(&mut value)));
            VariantClear(&mut value);
        }
        else
        {
            node_dump_append(context, RUSTCONV_WSTR_D698E77C4A4C.as_ptr(), 3);
        }
        node_dump_append(context, RUSTCONV_WSTR_1B9334FEECE6.as_ptr(), 1);

        if node_get_attribute_value(node, RUSTCONV_WSTR_0015D8943C43.as_ptr(), &mut value) == S_OK
        {
            if ((*context).only_utf16_encoding_decl && wcsicmp(V_BSTR!(&mut value), RUSTCONV_WSTR_B98E282E4861.as_ptr()) == 0)
                    || !(*context).only_utf16_encoding_decl
            {
                node_dump_append(context, RUSTCONV_WSTR_265304F3C22F.as_ptr(), 11);
                node_dump_append(context, V_BSTR!(&mut value), SysStringLen(V_BSTR!(&mut value)));
                node_dump_append(context, RUSTCONV_WSTR_1B9334FEECE6.as_ptr(), 1);
            }
            VariantClear(&mut value);
        }

        if node_get_attribute_value(node, RUSTCONV_WSTR_0A6EE9F1CD00.as_ptr(), &mut value) == S_OK
        {
            node_dump_append(context, RUSTCONV_WSTR_4C07E874F88B.as_ptr(), 13);
            node_dump_append(context, V_BSTR!(&mut value), SysStringLen(V_BSTR!(&mut value)));
            node_dump_append(context, RUSTCONV_WSTR_1B9334FEECE6.as_ptr(), 1);
            VariantClear(&mut value);
        }
    }
    else
    {
        node_dump_append(context, RUSTCONV_WSTR_8D71B3FAAB82.as_ptr(), 1);
        node_dump_xml(node, context);
    }
    node_dump_append(context, RUSTCONV_WSTR_79F036CF0D9B.as_ptr(), 2);
}

unsafe extern "C" fn node_dump_format(context: *mut node_dump_context) {
    let mut indent: u32 = (*context).indent;

    if !(*context).needs_formatting {
        return;
    }

    node_dump_append(context, RUSTCONV_WSTR_80E09B2F645F.as_ptr(), 2);

    while indent != 0 {
        indent = indent.wrapping_sub(1);
        node_dump_append(context, RUSTCONV_WSTR_9F076B7EB7FD.as_ptr(), 1);
    }
}

unsafe extern "C" fn node_dump_qualified_name(context: *mut node_dump_context, node: *mut domnode) {
    node_dump_append(
        context,
        (*node).qname as *const WCHAR,
        SysStringLen((*node).qname) as core::ffi::c_uint,
    );
}
#[no_mangle]
pub unsafe extern "C" fn domnode_is_namespace_declaration(node: *const domnode) -> bool {
    return (*node).flags & DOMNODE_NS_DECL != 0;
}

unsafe extern "C" fn is_namespace_defined(
    context: *mut node_dump_context,
    node: *mut domnode,
) -> bool {
    let mut ns: *mut node_dump_ns;

    if (*node).uri.is_null() {
        return true;
    }

    /* The xmlns:xml namespace is predefined. */
    if is_same_namespace_prefix(node, RUSTCONV_WSTR_415A7A584334.as_ptr()) {
        return true;
    }

    ns = ((*context).namespaces.prev as *mut u8).offset(
        -(core::mem::offset_of!(node_dump_ns, entry) as isize),
    ) as *mut node_dump_ns;
    while &raw mut (*ns).entry != &raw mut (*context).namespaces {
        if is_same_namespace_prefix(node, (*ns).prefix) {
            return (((wcscmp((*node).uri, (*ns).uri))) == 0);
        }
        ns = ((*ns).entry.prev as *mut u8).offset(
            -(core::mem::offset_of!(node_dump_ns, entry) as isize),
        ) as *mut node_dump_ns;
    }

    false
}

unsafe extern "C" fn node_dump_namespace_for_node(context: *mut node_dump_context, node: *mut domnode) {
    node_dump_push_namespace(context, (*node).prefix, (*node).uri, false);
    node_dump_append(context, RUSTCONV_WSTR_83434F631E6C.as_ptr() as *const WCHAR, 6 as ::core::ffi::c_uint);
    if !(*node).prefix.is_null() {
        node_dump_append(context, RUSTCONV_WSTR_4D70F4A881C7.as_ptr() as *const WCHAR, 1 as ::core::ffi::c_uint);
        node_dump_append(context, (*node).prefix as *const WCHAR, SysStringLen((*node).prefix) as ::core::ffi::c_uint);
    }
    node_dump_append(context, RUSTCONV_WSTR_1B53BE2C3F80.as_ptr() as *const WCHAR, 2 as ::core::ffi::c_uint);
    node_dump_append(context, (*node).uri as *const WCHAR, SysStringLen((*node).uri) as ::core::ffi::c_uint);
    node_dump_append(context, RUSTCONV_WSTR_1B9334FEECE6.as_ptr() as *const WCHAR, 1 as ::core::ffi::c_uint);
}

unsafe extern "C" fn node_dump_get_namespace_prefix(attr: *mut domnode) -> *mut WCHAR {
    return if !(*attr).prefix.is_null() {
        (*attr).name as *mut WCHAR
    } else {
        core::ptr::null_mut::<WCHAR>()
    };
}

unsafe extern "C" fn node_dump_element_attributes(context: *mut node_dump_context, node: *mut domnode) {
    let mut attr: *mut domnode = core::ptr::null_mut();
    let mut text: BSTR = core::ptr::null_mut();

    /* Collect explicitly defined namespaces */
    attr = ((*node).attributes.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    while core::ptr::addr_of_mut!((*attr).entry) != core::ptr::addr_of_mut!((*node).attributes) {
        if domnode_is_namespace_declaration(attr) {
            node_get_text(attr, &mut text);
            node_dump_push_namespace(context, node_dump_get_namespace_prefix(attr) as BSTR, text, true);
        }
        attr = ((*attr).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    }

    /* If namespace is implied, check if it's been defined already. This needs to be done for
       the element too. */

    if !is_namespace_defined(context, node) {
        node_dump_namespace_for_node(context, node);
    }

    attr = ((*node).attributes.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    while core::ptr::addr_of_mut!((*attr).entry) != core::ptr::addr_of_mut!((*node).attributes) {
        if domnode_is_namespace_declaration(attr) {
            attr = ((*attr).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
            continue;
        }

        if !is_namespace_defined(context, attr) {
            node_dump_namespace_for_node(context, attr);
        }
        attr = ((*attr).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    }

    attr = ((*node).attributes.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    while core::ptr::addr_of_mut!((*attr).entry) != core::ptr::addr_of_mut!((*node).attributes) {
        node_dump_append(context, RUSTCONV_WSTR_8D71B3FAAB82.as_ptr(), 1);
        node_dump(attr, context);
        attr = ((*attr).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    }
}

unsafe extern "C" fn node_dump_attribute_value(
    context: *mut node_dump_context,
    node: *mut domnode,
) {
    let mut n: *mut domnode = core::ptr::null_mut::<domnode>();
    n = ((*node).children.next as *mut u8).offset(
        -(core::mem::offset_of!(domnode, entry) as isize),
    ) as *mut domnode;
    while core::ptr::addr_of_mut!((*n).entry) != core::ptr::addr_of_mut!((*node).children) {
        node_dump_xml_attr(n, context);
        n = ((*n).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(domnode, entry) as isize),
        ) as *mut domnode;
    }
}

unsafe extern "C" fn node_dump(mut node: *mut domnode, mut context: *mut node_dump_context) {
    let mut n: *mut domnode = core::ptr::null_mut::<domnode>();
    match (*node).type_ as core::ffi::c_uint {
        NODE_COMMENT => {
            node_dump_format(context);
            node_dump_append(context, RUSTCONV_WSTR_EEA078F18CE7.as_ptr() as *const WCHAR, 4 as core::ffi::c_uint);
            node_dump_xml(node, context);
            node_dump_append(context, RUSTCONV_WSTR_4A633A0962CC.as_ptr() as *const WCHAR, 3 as core::ffi::c_uint);
            (*context).needs_formatting = (*node).flags & DOMNODE_IGNORED_WS as core::ffi::c_uint != 0;
        }
        NODE_PROCESSING_INSTRUCTION => {
            node_dump_format(context);
            node_dump_pi(node, context);
            (*context).needs_formatting = (*node).flags & DOMNODE_IGNORED_WS as core::ffi::c_uint != 0;
        }
        NODE_TEXT => {
            node_dump_xml_text(node, context);
            (*context).needs_formatting = false;
        }
        NODE_CDATA_SECTION => {
            node_dump_format(context);
            node_dump_append(context, RUSTCONV_WSTR_3ABFFC2BA08F.as_ptr() as *const WCHAR, 9 as core::ffi::c_uint);
            node_dump_xml(node, context);
            node_dump_append(context, RUSTCONV_WSTR_F5411BD97DAA.as_ptr() as *const WCHAR, 3 as core::ffi::c_uint);
            (*context).needs_formatting = (*node).flags & DOMNODE_IGNORED_WS as core::ffi::c_uint != 0;
        }
        NODE_ELEMENT => {
            node_dump_format(context);
            node_dump_append(context, RUSTCONV_WSTR_621293836CAF.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);
            node_dump_qualified_name(context, node);
            node_dump_element_attributes(context, node);
            if list_empty(&raw mut (*node).children) != 0 {
                if (*node).flags & DOMNODE_USE_EMPTY_TAG as core::ffi::c_uint != 0 {
                    node_dump_append(context, RUSTCONV_WSTR_71FD03B0C186.as_ptr() as *const WCHAR, 2 as core::ffi::c_uint);
                } else {
                    node_dump_append(context, RUSTCONV_WSTR_F34A5B6F7540.as_ptr() as *const WCHAR, 3 as core::ffi::c_uint);
                    node_dump_qualified_name(context, node);
                    node_dump_append(context, RUSTCONV_WSTR_FA802ED35611.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);
                }
            } else {
                node_dump_append(context, RUSTCONV_WSTR_FA802ED35611.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);
                (*context).depth += 1;
                (*context).indent = (*context).indent.wrapping_add(1);
                (*context).needs_formatting = (*node).flags & DOMNODE_IGNORED_WS_AFTER_STARTTAG as core::ffi::c_uint != 0;
                n = ((*node).children.next as *mut core::ffi::c_char).offset(
                    -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong as isize),
                ) as *mut domnode;
                while &raw mut (*n).entry != &raw mut (*node).children {
                    node_dump(n, context);
                    n = ((*n).entry.next as *mut core::ffi::c_char).offset(
                        -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong as isize),
                    ) as *mut domnode;
                }
                (*context).indent = (*context).indent.wrapping_sub(1);
                (*context).depth -= 1;
                node_dump_format(context);
                node_dump_append(context, RUSTCONV_WSTR_1F5E3113EC92.as_ptr() as *const WCHAR, 2 as core::ffi::c_uint);
                node_dump_qualified_name(context, node);
                node_dump_append(context, RUSTCONV_WSTR_FA802ED35611.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);
            }
            node_dump_pop_namespaces(context);
            (*context).needs_formatting = (*node).flags & DOMNODE_IGNORED_WS as core::ffi::c_uint != 0;
        }
        NODE_DOCUMENT_FRAGMENT => {
            n = ((*node).children.next as *mut core::ffi::c_char).offset(
                -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong as isize),
            ) as *mut domnode;
            while &raw mut (*n).entry != &raw mut (*node).children {
                node_dump(n, context);
                n = ((*n).entry.next as *mut core::ffi::c_char).offset(
                    -(core::mem::offset_of!(domnode, entry) as core::ffi::c_ulonglong as isize),
                ) as *mut domnode;
            }
        }
        NODE_ATTRIBUTE => {
            node_dump_qualified_name(context, node);
            node_dump_append(context, RUSTCONV_WSTR_1B53BE2C3F80.as_ptr() as *const WCHAR, 2 as core::ffi::c_uint);
            node_dump_attribute_value(context, node);
            node_dump_append(context, RUSTCONV_WSTR_1B9334FEECE6.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);
        }
        NODE_ENTITY_REFERENCE => {
            node_dump_append(context, RUSTCONV_WSTR_01AE8BCA3FED.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);
            node_dump_append(context, (*node).name as *const WCHAR, SysStringLen((*node).name) as core::ffi::c_uint);
            node_dump_append(context, RUSTCONV_WSTR_C53F1704ADF8.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);
        }
        NODE_DOCUMENT_TYPE => {
            node_dump_append(context, (*node).data as *const WCHAR, SysStringLen((*node).data) as core::ffi::c_uint);
        }
        NODE_NOTATION => {
            node_dump_append(context, RUSTCONV_WSTR_9FD63677ACC7.as_ptr() as *const WCHAR, 11 as core::ffi::c_uint);
            node_dump_append(context, (*node).name as *const WCHAR, SysStringLen((*node).name) as core::ffi::c_uint);
            node_dump_append(context, RUSTCONV_WSTR_8D71B3FAAB82.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);

            n = domnode_get_first_attribute(node);
            if !n.is_null() {
                node_dump_append(context, (*n).name as *const WCHAR, SysStringLen((*n).name) as core::ffi::c_uint);
                node_dump_append(context, RUSTCONV_WSTR_632A8A3E5C84.as_ptr() as *const WCHAR, 2 as core::ffi::c_uint);
                node_dump_attribute_value(context, n);
                node_dump_append(context, RUSTCONV_WSTR_1B9334FEECE6.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);

                n = domnode_get_next_attribute_sibling(n);
                if !n.is_null() {
                    node_dump_append(context, RUSTCONV_WSTR_632A8A3E5C84.as_ptr() as *const WCHAR, 2 as core::ffi::c_uint);
                    node_dump_attribute_value(context, n);
                    node_dump_append(context, RUSTCONV_WSTR_1B9334FEECE6.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);
                }
            }
            node_dump_append(context, RUSTCONV_WSTR_FA802ED35611.as_ptr() as *const WCHAR, 1 as core::ffi::c_uint);
        }
        _ => {
            WINE_FIXME!("Unimplemented for type %d.\n", (*node).type_ as core::ffi::c_uint);
            (*context).status = E_NOTIMPL as HRESULT;
        }
    }
}

unsafe extern "C" fn node_dump_context_init(context: *mut node_dump_context, codepage: UINT, stream: *mut ISequentialStream) {
    memset(context as *mut core::ffi::c_void, 0, core::mem::size_of::<node_dump_context>());
    string_buffer_init(core::ptr::addr_of_mut!((*context).buffer));
    list_init(core::ptr::addr_of_mut!((*context).namespaces));
    (*context).buffer.status = core::ptr::addr_of_mut!((*context).status);
    (*context).codepage = codepage;
    (*context).stream = stream;
}

unsafe extern "C" fn node_dump_context_cleanup(context: *mut node_dump_context) -> HRESULT {
    let mut status: HRESULT = (*context).status;
    free((*context).scratch.data as *mut ::core::ffi::c_void);
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_xml(node: *mut domnode, ret: *mut BSTR) -> HRESULT {
    let mut context: node_dump_context = core::mem::zeroed();
    let mut n: *mut domnode = core::ptr::null_mut();

    if ret.is_null() {
        return E_INVALIDARG;
    }

    node_dump_context_init(&mut context, !0, core::ptr::null_mut());
    context.only_utf16_encoding_decl = true;

    if (*node).type_ == NODE_DOCUMENT {
        n = ((*node).children.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        while core::ptr::addr_of_mut!((*n).entry) != core::ptr::addr_of_mut!((*node).children) {
            node_dump(n, &mut context);
            node_dump_append(&mut context, RUSTCONV_WSTR_80E09B2F645F.as_ptr(), 2);
            n = ((*n).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
        }
    } else {
        node_dump(node, &mut context);
    }
    string_to_bstr(&mut context.buffer, ret)
}

unsafe extern "C" fn xml_write_quotedstring(mut buf: xmlOutputBufferPtr, mut string: *const xmlChar) {
    let mut cur: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut base: *const xmlChar = ::core::ptr::null::<xmlChar>();
    if !xmlStrchr(string, '"' as i32 as xmlChar).is_null() {
        if !xmlStrchr(string, '\'' as i32 as xmlChar).is_null() {
            xmlOutputBufferWrite(
                buf,
                1,
                b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            );
            cur = string;
            base = cur;
            while *cur != 0 {
                if *cur as ::core::ffi::c_int == '"' as i32 {
                    if base != cur {
                        xmlOutputBufferWrite(
                            buf,
                            cur.offset_from(base) as ::core::ffi::c_longlong as ::core::ffi::c_int,
                            base as *const ::core::ffi::c_char,
                        );
                    }
                    xmlOutputBufferWrite(
                        buf,
                        6,
                        b"&quot;\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    cur = cur.offset(1);
                    base = cur;
                } else {
                    cur = cur.offset(1);
                }
            }
            if base != cur {
                xmlOutputBufferWrite(
                    buf,
                    cur.offset_from(base) as ::core::ffi::c_longlong as ::core::ffi::c_int,
                    base as *const ::core::ffi::c_char,
                );
            }
            xmlOutputBufferWrite(
                buf,
                1,
                b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            xmlOutputBufferWrite(
                buf,
                1,
                b"'\0" as *const u8 as *const ::core::ffi::c_char,
            );
            xmlOutputBufferWriteString(buf, string as *const ::core::ffi::c_char);
            xmlOutputBufferWrite(
                buf,
                1,
                b"'\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        xmlOutputBufferWrite(
            buf,
            1,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
        );
        xmlOutputBufferWriteString(buf, string as *const ::core::ffi::c_char);
        xmlOutputBufferWrite(
            buf,
            1,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}

unsafe extern "C" fn transform_to_stream_write(context: *mut core::ffi::c_void, buffer: *const core::ffi::c_char, len: core::ffi::c_int) -> core::ffi::c_int {
    let mut written: DWORD = 0;
    let mut hr: HRESULT = ISequentialStream_Write(
        context as *mut ISequentialStream,
        buffer as *const core::ffi::c_void,
        len as ULONG,
        core::ptr::addr_of_mut!(written),
    );
    return (if hr == S_OK {
        written as core::ffi::c_int
    } else {
        -(1 as core::ffi::c_int)
    }) as core::ffi::c_int;
}

unsafe extern "C" fn transform_write_text(result: xmlDocPtr, style: xsltStylesheetPtr, output: xmlOutputBufferPtr) {
    let mut cur: xmlNodePtr = (*result).children as xmlNodePtr;
    while !cur.is_null() {
        if (*cur).type_ as ::core::ffi::c_uint == XML_TEXT_NODE as ::core::ffi::c_uint {
            xmlOutputBufferWriteString(output, (*cur).content as *const ::core::ffi::c_char);
        }

        /* skip to next node */
        if !(*cur).children.is_null() {
            if (*(*cur).children).type_ as ::core::ffi::c_uint != XML_ENTITY_DECL as ::core::ffi::c_uint
                && (*(*cur).children).type_ as ::core::ffi::c_uint != XML_ENTITY_REF_NODE as ::core::ffi::c_uint
                && (*(*cur).children).type_ as ::core::ffi::c_uint != XML_ENTITY_NODE as ::core::ffi::c_uint
            {
                cur = (*cur).children as xmlNodePtr;
                continue;
            }
        }

        if !(*cur).next.is_null() {
            cur = (*cur).next as xmlNodePtr;
            continue;
        }

        loop {
            cur = (*cur).parent as xmlNodePtr;
            if cur.is_null() {
                break;
            }
            if cur == (*style).doc as xmlNodePtr {
                cur = ::core::ptr::null_mut::<xmlNode>();
                break;
            }
            if !(*cur).next.is_null() {
                cur = (*cur).next as xmlNodePtr;
                break;
            }
            if cur.is_null() {
                break;
            }
        }
    }
}

unsafe extern "C" fn xmldoc_unlink_xmldecl(doc: xmlDocPtr) {
    let mut first: xmlNodePtr;

    first = (*doc).children as xmlNodePtr;
    if !first.is_null()
        && (*first).type_ as u32 == XML_PI_NODE as u32
        && xmlStrEqual((*first).name, b"xml\0".as_ptr() as *const xmlChar) != 0
    {
        xmlUnlinkNode(first);
        xmlFreeNode(first);
    }
}

unsafe extern "C" fn transform_write_xmldecl(result: xmlDocPtr, style: xsltStylesheetPtr, omit_encoding: BOOL, output: xmlOutputBufferPtr) {
    let mut omit_xmldecl: i32;
    let mut standalone: i32;

    xmldoc_unlink_xmldecl(result);

    omit_xmldecl = -1;
    {
        let mut st: xsltStylesheetPtr = style;
        while !st.is_null() {
            if (*st).omitXmlDeclaration != -1 {
                omit_xmldecl = (*st).omitXmlDeclaration;
                break;
            }
            st = xsltNextImport(st);
        }
    }
    if omit_xmldecl == 1 {
        return;
    }

    standalone = -1;
    {
        let mut st: xsltStylesheetPtr = style;
        while !st.is_null() {
            if (*st).standalone != -1 {
                standalone = (*st).standalone;
                break;
            }
            st = xsltNextImport(st);
        }
    }

    xmlOutputBufferWriteString(output, b"<?xml version=\0".as_ptr() as *const i8);
    if !(*result).version.is_null() {
        xmlOutputBufferWriteString(output, b"\"\0".as_ptr() as *const i8);
        xmlOutputBufferWriteString(output, (*result).version as *const i8);
        xmlOutputBufferWriteString(output, b"\"\0".as_ptr() as *const i8);
    } else {
        xmlOutputBufferWriteString(output, b"\"1.0\"\0".as_ptr() as *const i8);
    }

    if omit_encoding == 0 {
        let mut encoding: *const xmlChar = core::ptr::null();
        {
            let mut st: xsltStylesheetPtr = style;
            while !st.is_null() {
                if !(*st).encoding.is_null() {
                    encoding = (*st).encoding;
                    break;
                }
                st = xsltNextImport(st);
            }
        }
        xmlOutputBufferWriteString(output, b" encoding=\0".as_ptr() as *const i8);
        xmlOutputBufferWriteString(output, b"\"\0".as_ptr() as *const i8);
        xmlOutputBufferWriteString(
            output,
            if !encoding.is_null() {
                encoding as *const i8
            } else {
                b"UTF-16\0".as_ptr() as *const i8
            },
        );
        xmlOutputBufferWriteString(output, b"\"\0".as_ptr() as *const i8);
    }

    if standalone != -1 {
        xmlOutputBufferWriteString(
            output,
            if standalone == 0 {
                b" standalone=\"no\"\0".as_ptr() as *const i8
            } else {
                b" standalone=\"yes\"\0".as_ptr() as *const i8
            },
        );
    }

    xmlOutputBufferWriteString(output, b"?>\0".as_ptr() as *const i8);
}

unsafe extern "C" fn htmldtd_dumpcontent(buf: xmlOutputBufferPtr, doc: xmlDocPtr) {
    let mut cur: xmlDtdPtr = (*doc).intSubset as xmlDtdPtr;

    xmlOutputBufferWriteString(buf, b"<!DOCTYPE \0".as_ptr() as *const ::core::ffi::c_char);
    xmlOutputBufferWriteString(buf, (*cur).name as *const ::core::ffi::c_char);
    if !(*cur).ExternalID.is_null() {
        xmlOutputBufferWriteString(buf, b" PUBLIC \0".as_ptr() as *const ::core::ffi::c_char);
        xml_write_quotedstring(buf, (*cur).ExternalID);
        if !(*cur).SystemID.is_null() {
            xmlOutputBufferWriteString(buf, b" \0".as_ptr() as *const ::core::ffi::c_char);
            xml_write_quotedstring(buf, (*cur).SystemID);
        }
    } else if !(*cur).SystemID.is_null() {
        xmlOutputBufferWriteString(buf, b" SYSTEM \0".as_ptr() as *const ::core::ffi::c_char);
        xml_write_quotedstring(buf, (*cur).SystemID);
    }
    xmlOutputBufferWriteString(buf, b">\n\0".as_ptr() as *const ::core::ffi::c_char);
}

unsafe extern "C" fn htmldoc_dumpcontent(
    mut buf: xmlOutputBufferPtr,
    mut doc: xmlDocPtr,
    mut encoding: *const ::core::ffi::c_char,
    mut format: ::core::ffi::c_int,
) {
    let mut type_0: xmlElementType = 0 as xmlElementType;
    type_0 = (*doc).type_;
    (*doc).type_ = XML_HTML_DOCUMENT_NODE;
    if !(*doc).intSubset.is_null() {
        htmldtd_dumpcontent(buf, doc);
    }
    if !(*doc).children.is_null() {
        let mut cur: xmlNodePtr = (*doc).children as xmlNodePtr;
        while !cur.is_null() {
            htmlNodeDumpFormatOutput(buf, doc, cur, encoding, format);
            cur = (*cur).next as xmlNodePtr;
        }
    }
    (*doc).type_ = type_0;
}

unsafe extern "C" fn transform_is_empty_resultdoc(result: xmlDocPtr) -> BOOL {
    return ((*result).children.is_null()
        || (((*(*result).children).type_ as ::core::ffi::c_uint == XML_DTD_NODE as ::core::ffi::c_uint)
            && (*(*result).children).next.is_null())) as BOOL;
}

unsafe extern "C" fn transform_is_valid_method(mut style: xsltStylesheetPtr) -> BOOL {
    return ((*style).methodURI.is_null()
        || !(!(*style).method.is_null()
            && xmlStrEqual(
                (*style).method,
                b"xhtml\0".as_ptr() as *const xmlChar,
            ) != 0)) as BOOL;
}

unsafe extern "C" fn node_transform_write(
    mut style: xsltStylesheetPtr,
    mut result: xmlDocPtr,
    mut omit_encoding: BOOL,
    mut encoding: *const ::core::ffi::c_char,
    mut output: xmlOutputBufferPtr,
) -> HRESULT {
    let mut method: *const xmlChar = ::core::ptr::null::<xmlChar>();
    let mut indent: ::core::ffi::c_int = 0;
    if transform_is_valid_method(style) == 0 {
        ERR!("unknown output method\n");
        return E_FAIL;
    }
    let mut st: xsltStylesheetPtr = style;
    method = ::core::ptr::null::<xmlChar>();
    while !st.is_null() {
        if !(*st).method.is_null() {
            method = (*st).method;
            break;
        } else {
            st = xsltNextImport(st);
        }
    }
    let mut st_0: xsltStylesheetPtr = style;
    indent = -(1 as ::core::ffi::c_int);
    while !st_0.is_null() {
        if (*st_0).indent != -(1 as ::core::ffi::c_int) {
            indent = (*st_0).indent;
            break;
        } else {
            st_0 = xsltNextImport(st_0);
        }
    }
    if method.is_null()
        && (*result).type_ as ::core::ffi::c_uint
            == XML_HTML_DOCUMENT_NODE as ::core::ffi::c_uint
    {
        method = b"html\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar;
    }
    if !method.is_null()
        && xmlStrEqual(
            method,
            b"html\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar,
        ) != 0
    {
        htmlSetMetaEncoding(
            result,
            encoding as *const xmlChar,
        );
        if indent == -1 {
            indent = 1;
        }
        htmldoc_dumpcontent(output, result, encoding, indent);
    } else if !method.is_null()
        && xmlStrEqual(
            method,
            b"xhtml\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar,
        ) != 0
    {
        htmlSetMetaEncoding(
            result,
            encoding as *const xmlChar,
        );
        htmlDocContentDumpOutput(output, result, encoding);
    } else if !method.is_null()
        && xmlStrEqual(
            method,
            b"text\0" as *const u8 as *const ::core::ffi::c_char as *const xmlChar,
        ) != 0
    {
        transform_write_text(result, style, output);
    } else {
        transform_write_xmldecl(result, style, omit_encoding, output);

        if !(*result).children.is_null() {
            let mut child: xmlNodePtr = (*result).children as xmlNodePtr;
            while !child.is_null() {
                xmlNodeDumpOutput(
                    output,
                    result,
                    child,
                    0,
                    (indent == 1) as ::core::ffi::c_int,
                    encoding,
                );
                if indent != 0
                    && ((*child).type_ as ::core::ffi::c_uint
                        == XML_DTD_NODE as ::core::ffi::c_uint
                        || (*child).type_ as ::core::ffi::c_uint
                            == XML_COMMENT_NODE as ::core::ffi::c_uint
                            && !(*child).next.is_null())
                {
                    xmlOutputBufferWriteString(
                        output,
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                child = (*child).next as xmlNodePtr;
            }
        }
    }
    xmlOutputBufferFlush(output);
    return S_OK;
}

unsafe extern "C" fn node_transform_write_to_bstr(style: xsltStylesheetPtr, result: xmlDocPtr, str: *mut BSTR) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    if transform_is_empty_resultdoc(result) != 0 {
        *str = SysAllocStringLen(core::ptr::null_mut(), 0 as UINT);
    } else {
        let output: xmlOutputBufferPtr = xmlAllocOutputBuffer(xmlFindCharEncodingHandler(b"UTF-16\0".as_ptr() as *const i8));
        let mut content: *const xmlChar = core::ptr::null();
        let mut len: size_t = 0;

        *str = core::ptr::null_mut();
        if output.is_null() {
            return E_OUTOFMEMORY;
        }

        hr = node_transform_write(style, result, TRUE as BOOL, b"UTF-16\0".as_ptr() as *const i8, output);
        content = xmlBufContent((*output).conv);
        len = xmlBufUse((*output).conv);
        /* UTF-16 encoder places UTF-16 bom, we don't need it for BSTR */
        content = content.offset(core::mem::size_of::<WCHAR>() as isize);
        *str = SysAllocStringLen(
            content as *mut WCHAR,
            ((len / core::mem::size_of::<WCHAR>()) - 1 as usize) as UINT,
        );
        xmlOutputBufferClose(output);
    }

    if !(*str).is_null() { hr } else { E_OUTOFMEMORY }
}

unsafe extern "C" fn node_transform_write_to_stream(
    mut style: xsltStylesheetPtr,
    mut result: xmlDocPtr,
    mut stream: *mut ISequentialStream,
) -> HRESULT {
    static mut utf16: *const xmlChar = b"UTF-16\0" as *const u8 as *const xmlChar;
    let mut output: xmlOutputBufferPtr = core::ptr::null_mut();
    let mut encoding: *const xmlChar = core::ptr::null();
    let mut hr: HRESULT;

    if transform_is_empty_resultdoc(result) != 0 {
        WARN!("empty result document\n");
        return S_OK;
    }

    if !(*style).methodURI.is_null()
        && ((*style).method.is_null()
            || xmlStrEqual(
                (*style).method,
                b"xhtml\0" as *const u8 as *const xmlChar,
            ) == 0)
    {
        ERR!("unknown output method\n");
        return E_FAIL;
    }

    /* default encoding is UTF-16 */
    {
        let mut st: xsltStylesheetPtr = style;
        encoding = core::ptr::null();
        while !st.is_null() {
            if !(*st).encoding.is_null() {
                encoding = (*st).encoding;
                break;
            } else {
                st = xsltNextImport(st);
            }
        }
    }
    if encoding.is_null() {
        encoding = utf16;
    }

    output = xmlOutputBufferCreateIO(
        Some(
            transform_to_stream_write
                as unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *const core::ffi::c_char,
                    core::ffi::c_int,
                ) -> core::ffi::c_int,
        ),
        None,
        stream as *mut core::ffi::c_void,
        xmlFindCharEncodingHandler(encoding as *const core::ffi::c_char),
    );
    if output.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = node_transform_write(
        style,
        result,
        (FALSE) as BOOL,
        encoding as *const core::ffi::c_char,
        output,
    );
    xmlOutputBufferClose(output);
    return hr;
}

unsafe extern "C" fn import_loader_io_read(context: *mut core::ffi::c_void, out: *mut core::ffi::c_char, len: core::ffi::c_int) -> core::ffi::c_int {
    let buffer: *mut import_buffer = context as *mut import_buffer;

    if (*buffer).cur == (*buffer).len {
        return 0;
    }

    let len = min!(len, (*buffer).len - (*buffer).cur);
    memcpy(
        out as *mut core::ffi::c_void,
        (*buffer).data.offset((*buffer).cur as isize) as *const core::ffi::c_void,
        len as usize,
    );
    (*buffer).cur += len;

    return len;
}

unsafe extern "C" fn import_loader_io_close(mut context: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    let mut buffer: *mut import_buffer = context as *mut import_buffer;
    WINE_TRACE!("%p\n", context);
    free((*buffer).data as *mut ::core::ffi::c_void);
    free(buffer as *mut ::core::ffi::c_void);
    return 0;
}

unsafe extern "C" fn import_loader_onDataAvailable(mut ctxt: *mut ::core::ffi::c_void, mut ptr: *mut ::core::ffi::c_char, mut len: DWORD) -> HRESULT {
    let mut input: *mut xmlParserInputPtr = ctxt as *mut xmlParserInputPtr;
    let mut inputbuffer: xmlParserInputBufferPtr = ::core::ptr::null_mut::<xmlParserInputBuffer>();
    let mut buffer: *mut import_buffer = ::core::ptr::null_mut::<import_buffer>();

    buffer = malloc(::core::mem::size_of::<import_buffer>() as size_t) as *mut import_buffer;

    (*buffer).data = malloc(len as size_t) as *mut ::core::ffi::c_char;
    memcpy((*buffer).data as *mut ::core::ffi::c_void, ptr as *const ::core::ffi::c_void, len as size_t);
    (*buffer).cur = 0;
    (*buffer).len = len as ::core::ffi::c_int;

    inputbuffer = xmlParserInputBufferCreateIO(
        Some(
            import_loader_io_read
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        Some(
            import_loader_io_close
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
        ),
        buffer as *mut ::core::ffi::c_void,
        XML_CHAR_ENCODING_NONE,
    );
    *input = xmlNewIOInputStream(
        ::core::ptr::null_mut::<xmlParserCtxt>(),
        inputbuffer,
        XML_CHAR_ENCODING_NONE,
    );
    if (*input).is_null() {
        xmlFreeParserInputBuffer(inputbuffer);
    }

    return if !(*input).is_null() { S_OK } else { E_FAIL };
}

unsafe extern "C" fn xslt_doc_get_uri(uri: *const xmlChar, _ctxt: *mut ::core::ffi::c_void, type_0: xsltLoadType, doc_uri: *mut *mut IUri) -> HRESULT {
    let style: xsltStylesheetPtr = _ctxt as xsltStylesheetPtr;
    let mut href_uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
    let mut hr: HRESULT = 0;
    let mut uriW: BSTR = ::core::ptr::null_mut::<OLECHAR>();

    *doc_uri = ::core::ptr::null_mut::<IUri>();

    uriW = bstr_from_xmlChar(uri);
    hr = CreateUri(
        uriW as LPCWSTR,
        (Uri_CREATE_ALLOW_RELATIVE | Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME) as DWORD,
        0 as DWORD_PTR,
        ::core::ptr::addr_of_mut!(href_uri),
    );
    SysFreeString(uriW);
    if hr < 0 {
        WARN!("Failed to create href uri, %#lx.\n", hr);
        return hr;
    }

    if type_0 as ::core::ffi::c_uint == XSLT_LOAD_STYLESHEET as ::core::ffi::c_uint
        && !(*style).doc.is_null()
        && !(*(*style).doc).name.is_null()
    {
        let mut base_uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
        let mut baseuriW: BSTR = ::core::ptr::null_mut::<OLECHAR>();

        baseuriW = bstr_from_xmlChar((*(*style).doc).name as *mut xmlChar);
        hr = CreateUri(
            baseuriW as LPCWSTR,
            Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME as DWORD,
            0 as DWORD_PTR,
            ::core::ptr::addr_of_mut!(base_uri),
        );
        SysFreeString(baseuriW);
        if hr < 0 {
            WARN!("Failed to create base uri, %#lx.\n", hr);
            return hr;
        }

        hr = CoInternetCombineIUri(
            base_uri,
            href_uri,
            0 as DWORD,
            doc_uri,
            0 as DWORD_PTR,
        );
        IUri_Release(base_uri);
        if hr < 0 {
            WARN!("Failed to combine uris, hr %#lx.\n", hr);
        }
    } else {
        *doc_uri = href_uri;
        IUri_AddRef(*doc_uri);
    }

    IUri_Release(href_uri);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn xslt_doc_default_loader(mut uri: *const xmlChar, mut dict: xmlDictPtr, mut options: ::core::ffi::c_int, mut _ctxt: *mut ::core::ffi::c_void, mut type_: xsltLoadType) -> xmlDocPtr {
    let mut import_uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
    let mut input: xmlParserInputPtr = ::core::ptr::null_mut::<xmlParserInput>();
    let mut pctxt: xmlParserCtxtPtr = ::core::ptr::null_mut::<xmlParserCtxt>();
    let mut doc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut moniker: *mut IMoniker = ::core::ptr::null_mut::<IMoniker>();
    let mut hr: HRESULT = 0;
    let mut bsc: *mut bsc_t = ::core::ptr::null_mut::<bsc_t>();
    let mut uriW: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    WINE_TRACE!("%s, %p, %#x, %p, %d\n", debugstr_a(uri as *const ::core::ffi::c_char), dict, options, _ctxt, type_ as ::core::ffi::c_uint);
    pctxt = xmlNewParserCtxt();
    if pctxt.is_null() {
        return ::core::ptr::null_mut::<xmlDoc>();
    }
    if !dict.is_null() && !(*pctxt).dict.is_null() {
        xmlDictFree((*pctxt).dict);
        (*pctxt).dict = ::core::ptr::null_mut::<xmlDict>();
    }
    if !dict.is_null() {
        (*pctxt).dict = dict;
        xmlDictReference((*pctxt).dict);
    }
    xmlCtxtUseOptions(pctxt, options);
    hr = xslt_doc_get_uri(uri, _ctxt, type_, core::ptr::addr_of_mut!(import_uri));
    'failed: {
        if hr < 0 {
            break 'failed;
        }
        hr = CreateURLMonikerEx2(
            ::core::ptr::null_mut::<IMoniker>(),
            import_uri,
            core::ptr::addr_of_mut!(moniker),
            0,
        );
        if hr < 0 {
            break 'failed;
        }
        hr = bind_url(
            moniker,
            Some(
                import_loader_onDataAvailable
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_char,
                        DWORD,
                    ) -> HRESULT,
            ),
            core::ptr::addr_of_mut!(input) as *mut ::core::ffi::c_void,
            core::ptr::addr_of_mut!(bsc),
        );
        IMoniker_Release(moniker);
        if hr < 0 {
            break 'failed;
        }
        if detach_bsc(bsc) < 0 {
            break 'failed;
        }
        if input.is_null() {
            break 'failed;
        }
        inputPush(pctxt, input);
        xmlParseDocument(pctxt);
        if (*pctxt).wellFormed != 0 {
            doc = (*pctxt).myDoc;
            if IUri_GetPropertyBSTR(
                import_uri,
                Uri_PROPERTY_ABSOLUTE_URI,
                core::ptr::addr_of_mut!(uriW),
                0,
            ) == S_OK
            {
                (*doc).name = xmlchar_from_wcharn(
                    uriW as *const WCHAR,
                    SysStringLen(uriW) as ::core::ffi::c_int,
                    (TRUE) as BOOL,
                ) as *mut ::core::ffi::c_char;
                SysFreeString(uriW);
            }
        } else {
            doc = ::core::ptr::null_mut::<xmlDoc>();
            xmlFreeDoc((*pctxt).myDoc);
            (*pctxt).myDoc = ::core::ptr::null_mut::<xmlDoc>();
        }
    }
    xmlFreeParserCtxt(pctxt);
    if !import_uri.is_null() {
        IUri_Release(import_uri);
    }
    return doc;
}

unsafe extern "C" fn xpath_msxsl_script_get_script(
    ctxt: xmlXPathParserContextPtr,
    uri: *const xmlChar,
) -> *mut IActiveScript {
    let xslt_ctxt: xsltTransformContextPtr = xsltXPathGetTransformContext(ctxt);
    let scripts: *mut xsl_scripts = (*xslt_ctxt).userData as *mut xsl_scripts;

    let mut i: size_t = 0;
    while i < (*scripts).count {
        if xmlStrEqual((*(*scripts).entries.offset(i as isize)).uri, uri) != 0 {
            return (*(*scripts).entries.offset(i as isize)).script;
        }
        i = i.wrapping_add(1);
    }

    ::core::ptr::null_mut::<IActiveScript>()
}

unsafe extern "C" fn xpath_create_nodelist_from_set(
    mut set: xmlNodeSetPtr,
    mut needs_copy: bool,
    mut ret: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut _copy: xmlNodeSet = _xmlNodeSet {
        nodeNr: 0 as ::core::ffi::c_int,
        nodeMax: 0,
        nodeTab: ::core::ptr::null_mut::<xmlNodePtr>(),
    };
    let mut obj: xmlXPathObjectPtr = ::core::ptr::null_mut::<xmlXPathObject>();
    let mut hr: HRESULT = 0;
    if needs_copy {
        _copy.nodeTab = xmlMalloc(
            ((*set).nodeNr as size_t).wrapping_mul(::core::mem::size_of::<xmlNode>() as size_t),
        ) as *mut xmlNodePtr;
        _copy.nodeNr = (*set).nodeNr;
        _copy.nodeMax = (*set).nodeNr;
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*set).nodeNr {
            let ref mut fresh27 = *_copy.nodeTab.offset(i as isize);
            *fresh27 = xmlCopyNode(
                *(*set).nodeTab.offset(i as isize),
                1 as ::core::ffi::c_int,
            );
            i += 1;
        }
        set = &raw mut _copy as xmlNodeSetPtr;
    }
    obj = xmlXPathNewNodeSetList(set);
    hr = create_selection_from_nodeset(obj, ret);
    xmlFree(_copy.nodeTab as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn xpath_msxsl_script_function(ctxt: xmlXPathParserContextPtr, nargs: i32) {
    let xslt_ctxt: xsltTransformContextPtr = xsltXPathGetTransformContext(ctxt);
    let xpath: xmlXPathContextPtr = ((*(xslt_ctxt as *mut _xsltTransformContext)).xpathCtxt);
    let mut params: DISPPARAMS = core::mem::zeroed();
    let mut script: *mut IActiveScript;
    let mut args: *mut VARIANT = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut result: VARIANT = core::mem::zeroed();
    let mut dispid: DISPID = 0;
    let mut hr: HRESULT;
    let mut name: BSTR;

    script = xpath_msxsl_script_get_script(ctxt, (*xpath).functionURI);
    if script.is_null() {
        WARN!("Couldn't find a script for %s.\n", (*xpath).functionURI);
        return;
    }

    if (IActiveScript_GetScriptDispatch(script, core::ptr::null(), &mut disp)) < 0 {
        return;
    }

    name = bstr_from_xmlChar((*xpath).function);
    hr = IDispatch_GetIDsOfNames(disp, &raw const IID_NULL, &mut name, 1, 0, &mut dispid);
    SysFreeString(name);
    if hr < 0 {
        WARN!("Couldn't find %s function.\n", (*xpath).function);
        IDispatch_Release(disp);
        return;
    }

    if nargs != 0 {
        args = calloc((nargs as usize) as _, (core::mem::size_of::<VARIANT>()) as _) as *mut VARIANT;

        let mut i: i32 = 0;
        while i < nargs {
            let mut obj_type: xmlXPathObjectType = XPATH_UNDEFINED;
            let mut obj: xmlXPathObjectPtr = core::ptr::null_mut();
            let mut s: *mut xmlChar;

            if (*ctxt).valueNr > 0 {
                obj = *(*ctxt).valueTab.offset(((*ctxt).valueNr - 1) as isize);
                obj_type = (*obj).type_;
            }

            match obj_type as u32 {
                x if x == XPATH_XSLT_TREE as u32 || x == XPATH_NODESET as u32 => {
                    let nodeset: xmlNodeSetPtr = xmlXPathPopNodeSet(ctxt);
                    let mut nodelist: *mut IXMLDOMNodeList = core::ptr::null_mut();

                    hr = xpath_create_nodelist_from_set(nodeset, obj_type as u32 == XPATH_XSLT_TREE as u32, &mut nodelist);

                    V_VT!(&mut *args.offset(i as isize)) = (VT_DISPATCH as u16);
                    V_DISPATCH!(&mut *args.offset(i as isize)) = nodelist as *mut IDispatch;
                }
                x if x == XPATH_STRING as u32 => {
                    s = xmlXPathPopString(ctxt);
                    V_VT!(&mut *args.offset(i as isize)) = (VT_BSTR as u16);
                    V_BSTR!(&mut *args.offset(i as isize)) = bstr_from_xmlChar(s);
                    xmlFree((s).cast());
                }
                x if x == XPATH_NUMBER as u32 => {
                    V_VT!(&mut *args.offset(i as isize)) = (VT_R8 as u16);
                    V_R8!(&mut *args.offset(i as isize)) = xmlXPathPopNumber(ctxt);
                }
                x if x == XPATH_BOOLEAN as u32 => {
                    V_VT!(&mut *args.offset(i as isize)) = VT_BOOL;
                    V_BOOL!(&mut *args.offset(i as isize)) = if xmlXPathPopBoolean(ctxt) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
                }
                _ => {
                    FIXME!("Unexpected XPath (%s) value type %d.\n", (*xpath).function, (*obj).type_);
                    return;
                }
            }
            i += 1;
        }

        params.rgvarg = args;
        params.cArgs = nargs as u32;
    }

    VariantInit(&mut result);
    hr = IDispatch_Invoke(disp, dispid, &raw const IID_NULL, 0, (DISPATCH_METHOD) as WORD, &mut params, &mut result, core::ptr::null_mut(), core::ptr::null_mut());
    if hr < 0 {
        WARN!("User script Invoke() failed %#lx, function %s.\n", hr, (*xpath).function);
    }

    if !args.is_null() {
        let mut i: i32 = 0;
        while i < nargs {
            VariantClear(&mut *args.offset(i as isize));
            i += 1;
        }
        free((args).cast());
    }

    match V_VT!(&mut result) as u32 {
        x if x == VT_BSTR as u32 => {
            let s: *mut xmlChar = xmlchar_from_wcharn(V_BSTR!(&mut result), -1, (TRUE) as BOOL);
            xmlXPathReturnString!(ctxt, s);
        }
        x if x == VT_BOOL as u32 => {
            xmlXPathReturnBoolean!(ctxt, (V_BOOL!(&mut result) != 0) as i32);
        }
        x if x == VT_INT as u32
            || x == VT_I1 as u32
            || x == VT_UI1 as u32
            || x == VT_I2 as u32
            || x == VT_UI2 as u32
            || x == VT_I4 as u32
            || x == VT_UI4 as u32
            || x == VT_R4 as u32
            || x == VT_R8 as u32 =>
        {
            VariantChangeType(&mut result, &mut result, 0, (VT_R8 as u16));
            xmlXPathReturnNumber!(ctxt, V_R8!(&mut result));
        }
        x if x == VT_EMPTY as u32 => {
            xmlXPathReturnEmptyString!(ctxt);
        }
        _ => {
            FIXME!("Unexpected return value %s.\n", debugstr_variant(&mut result));
            xmlXPathReturnEmptyString!(ctxt);
        }
    }

    IDispatch_Release(disp);
    VariantClear(&mut result);
}

unsafe extern "C" fn impl_from_IActiveScriptSite(iface: *mut IActiveScriptSite) -> *mut msxsl_script_site {
    return CONTAINING_RECORD!(iface, msxsl_script_site, IActiveScriptSite_iface);
}

unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut msxsl_script_site {
    return CONTAINING_RECORD!(iface, msxsl_script_site, IServiceProvider_iface);
}

unsafe extern "system" fn msxsl_script_site_QueryInterface(iface: *mut IActiveScriptSite, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let site: *mut msxsl_script_site = impl_from_IActiveScriptSite(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid)
        || IsEqualGUID!(&raw const IID_IActiveScriptSite, riid)
    {
        *obj = iface as *mut core::ffi::c_void;
        IActiveScriptSite_AddRef(iface);
        return S_OK;
    } else if IsEqualGUID!(&raw const IID_IServiceProvider, riid) {
        *obj = &raw mut (*site).IServiceProvider_iface as *mut core::ffi::c_void;
        IServiceProvider_AddRef(&raw mut (*site).IServiceProvider_iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn msxsl_script_site_AddRef(iface: *mut IActiveScriptSite) -> ULONG {
    let site: *mut msxsl_script_site = impl_from_IActiveScriptSite(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*site).refcount)) as ULONG;
}

unsafe extern "system" fn msxsl_script_site_Release(iface: *mut IActiveScriptSite) -> ULONG {
    let site: *mut msxsl_script_site = impl_from_IActiveScriptSite(iface);
    let refcount: LONG = InterlockedDecrement(&raw mut (*site).refcount);

    if refcount == 0 {
        if !(*site).provider.is_null() {
            IServiceProvider_Release((*site).provider);
        }
        free(site as *mut ::core::ffi::c_void);
    }

    return refcount as ULONG;
}
unsafe extern "system" fn msxsl_script_site_GetLCID(
    iface: *mut IActiveScriptSite,
    lcid: *mut LCID,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn msxsl_script_site_GetItemInfo(
    iface: *mut IActiveScriptSite,
    name: LPCOLESTR,
    mask: DWORD,
    item: *mut *mut IUnknown,
    typeinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn msxsl_script_site_GetDocVersionString(
    iface: *mut IActiveScriptSite,
    version: *mut BSTR,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn msxsl_script_site_OnScriptTerminate(
    iface: *mut IActiveScriptSite,
    result: *const VARIANT,
    ei: *const EXCEPINFO,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn msxsl_script_site_OnStateChange(
    iface: *mut IActiveScriptSite,
    state: SCRIPTSTATE,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn msxsl_script_site_OnScriptError(
    iface: *mut IActiveScriptSite,
    script_error: *mut IActiveScriptError,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn msxsl_script_site_OnEnterScript(
    iface: *mut IActiveScriptSite,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn msxsl_script_site_OnLeaveScript(
    iface: *mut IActiveScriptSite,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn msxsl_script_site_servprov_QueryInterface(
    iface: *mut IServiceProvider,
    riid: *const IID,
    obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let site: *mut msxsl_script_site = impl_from_IServiceProvider(iface);
    return IActiveScriptSite_QueryInterface(core::ptr::addr_of_mut!((*site).IActiveScriptSite_iface), riid, obj);
}

unsafe extern "system" fn msxsl_script_site_servprov_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let site: *mut msxsl_script_site = impl_from_IServiceProvider(iface);
    return IActiveScriptSite_AddRef(core::ptr::addr_of_mut!((*site).IActiveScriptSite_iface));
}
unsafe extern "system" fn msxsl_script_site_servprov_Release(iface: *mut IServiceProvider) -> ULONG {
    let site: *mut msxsl_script_site = impl_from_IServiceProvider(iface);
    IActiveScriptSite_Release(core::ptr::addr_of_mut!((*site).IActiveScriptSite_iface))
}

unsafe extern "system" fn msxsl_script_site_servprov_QueryService(
    iface: *mut IServiceProvider,
    service: *const GUID,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let site: *mut msxsl_script_site = impl_from_IServiceProvider(iface);

    if !(*site).provider.is_null() {
        return IServiceProvider_QueryService((*site).provider, service, riid, obj);
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "C" fn msxsl_create_script_site(doc: *mut IXMLDOMDocument, obj: *mut *mut IActiveScriptSite) -> HRESULT {
    let mut object: *mut msxsl_script_site = core::ptr::null_mut();
    let mut provider: *mut IServiceProvider = core::ptr::null_mut();
    let mut ows: *mut IObjectWithSite = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IXMLDOMDocument_QueryInterface(doc, core::ptr::addr_of!(IID_IObjectWithSite), core::ptr::addr_of_mut!(ows) as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    IObjectWithSite_GetSite(ows, core::ptr::addr_of!(IID_IServiceProvider), core::ptr::addr_of_mut!(provider) as *mut PVOID);
    IObjectWithSite_Release(ows);

    object = calloc((1 as size_t) as _, (core::mem::size_of::<msxsl_script_site>()) as _) as *mut msxsl_script_site;
    (*object).IActiveScriptSite_iface.lpVtbl = core::ptr::addr_of!(msxsl_script_site_vtbl);
    (*object).IServiceProvider_iface.lpVtbl = core::ptr::addr_of!(msxsl_script_site_servprov_vtbl);
    (*object).refcount = 1 as LONG;
    (*object).provider = provider;

    *obj = core::ptr::addr_of_mut!((*object).IActiveScriptSite_iface);

    S_OK
}

unsafe extern "C" fn node_transform_bind_scripts(
    ctxt: xsltTransformContextPtr,
    owner_doc: *mut IXMLDOMDocument,
    sheet: xmlDocPtr,
    scripts: *mut xsl_scripts,
) {
    let mut script_site: *mut IActiveScriptSite = core::ptr::null_mut();
    let mut root: xmlNodePtr;
    let mut child: xmlNodePtr;
    let mut node: xmlNodePtr;
    let mut supported: DWORD = 0;
    let mut enabled: DWORD = 0;
    let mut object_safety: *mut IObjectSafety = core::ptr::null_mut();
    let mut ns: xmlNsPtr;

    IXMLDOMDocument_QueryInterface(
        owner_doc,
        core::ptr::addr_of!(IID_IObjectSafety),
        &mut object_safety as *mut *mut IObjectSafety as *mut *mut core::ffi::c_void,
    );
    IObjectSafety_GetInterfaceSafetyOptions(object_safety, core::ptr::null(), &mut supported, &mut enabled);
    IObjectSafety_Release(object_safety);

    if msxsl_create_script_site(owner_doc, &mut script_site) < 0 {
        return;
    }

    root = xmlDocGetRootElement(sheet);
    node = (*root).children;
    while !node.is_null() {
        // C: `for (node = root->children; node; node = node->next)`. Every `continue` there
        // still takes the step; as a while loop each one skipped it and spun on one node.
        'next: {
        if xmlStrEqual((*node).name, b"script\0".as_ptr() as *const xmlChar) != 0
            && !(*node).ns.is_null()
            && xmlStrEqual((*(*node).ns).prefix, b"msxsl\0".as_ptr() as *const xmlChar) != 0
            && xmlStrEqual(
                (*(*node).ns).href,
                b"urn:schemas-microsoft-com:xslt\0".as_ptr() as *const xmlChar,
            ) != 0
        {
            child = (*node).children;

            if !child.is_null() && (*child).type_ == XML_CDATA_SECTION_NODE {
                let mut active_script: *mut IActiveScript = core::ptr::null_mut();
                let mut language: *mut xmlChar;
                let mut prefix: *mut xmlChar;
                let mut parser: *mut IActiveScriptParse = core::ptr::null_mut();
                let mut typeattr: *mut TYPEATTR = core::ptr::null_mut();
                let mut text: BSTR;
                let mut progid: BSTR;
                let mut disp: *mut IDispatch = core::ptr::null_mut();
                let mut ti: *mut ITypeInfo = core::ptr::null_mut();
                let mut clsid: CLSID = core::mem::zeroed();
                let mut hr: HRESULT;

                prefix = xmlGetProp(node, b"implements-prefix\0".as_ptr() as *const xmlChar);
                if prefix.is_null() {
                    WARN!("<msxsl:script> without 'implements-prefix'.\n");
                    break 'next;
                }

                ns = xmlSearchNs(sheet, node, prefix);
                if ns.is_null() {
                    WARN!(
                        "Couldn't locate script element namespace for \"%s\".\n",
                        debugstr_a(prefix as *mut core::ffi::c_char)
                    );
                    break 'next;
                }

                language = xmlGetProp(node, b"language\0".as_ptr() as *const xmlChar);
                if language.is_null() {
                    language = b"javascript\0".as_ptr() as *const xmlChar as *mut xmlChar;
                }

                progid = bstr_from_xmlChar(language);
                hr = CLSIDFromProgID(progid, &mut clsid);
                if hr < 0 {
                    WARN!("Unknown engine progid %s.\n", debugstr_w(progid));
                }
                SysFreeString(progid);
                if hr < 0 {
                    return;
                }

                hr = CoCreateInstance(
                    &mut clsid,
                    core::ptr::null_mut(),
                    CLSCTX_INPROC_SERVER | CLSCTX_INPROC_HANDLER,
                    core::ptr::addr_of!(IID_IActiveScript),
                    &mut active_script as *mut *mut IActiveScript as *mut *mut core::ffi::c_void,
                );
                if hr < 0 {
                    WARN!("Failed to create a script engine instance, hr %#lx.\n", hr);
                    break 'next;
                }

                IActiveScript_QueryInterface(
                    active_script,
                    core::ptr::addr_of!(IID_IObjectSafety),
                    &mut object_safety as *mut *mut IObjectSafety as *mut *mut core::ffi::c_void,
                );
                IObjectSafety_SetInterfaceSafetyOptions(object_safety, core::ptr::null(), enabled, enabled);
                IObjectSafety_Release(object_safety);

                IActiveScript_QueryInterface(
                    active_script,
                    core::ptr::addr_of!(IID_IActiveScriptParse),
                    &mut parser as *mut *mut IActiveScriptParse as *mut *mut core::ffi::c_void,
                );
                IActiveScript_SetScriptSite(active_script, script_site);
                IActiveScriptParse_InitNew(parser);
                IActiveScript_SetScriptState(active_script, SCRIPTSTATE_STARTED);

                text = bstr_from_xmlChar((*child).content);
                hr = IActiveScriptParse_ParseScriptText(
                    parser,
                    text,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                    core::ptr::null(),
                    0,
                    0,
                    0,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
                IActiveScriptParse_Release(parser);
                SysFreeString(text);
                if hr < 0 {
                    WARN!(
                        "Failed to parse script for the namespace %s, hr %#lx.\n",
                        prefix,
                        hr
                    );
                    IActiveScript_Release(active_script);
                    break 'next;
                }

                IActiveScript_GetScriptDispatch(active_script, core::ptr::null(), &mut disp);
                IDispatch_GetTypeInfo(disp, 0, LOCALE_USER_DEFAULT, &mut ti);

                ITypeInfo_GetTypeAttr(ti, &mut typeattr);

                let mut i: i32 = 0;
                while i < (*typeattr).cFuncs as i32 {
                    let mut funcdesc: *mut FUNCDESC = core::ptr::null_mut();
                    let mut func_name: *mut xmlChar;
                    let mut name: BSTR = core::ptr::null_mut();

                    ITypeInfo_GetFuncDesc(ti, i as u32, &mut funcdesc);
                    ITypeInfo_GetDocumentation(
                        ti,
                        (*funcdesc).memid,
                        &mut name,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    );
                    func_name = xmlchar_from_wchar(name);

                    xsltRegisterExtFunction(ctxt, func_name, (*ns).href, Some(xpath_msxsl_script_function));

                    SysFreeString(name);
                    free((func_name).cast());
                    i += 1;
                }

                IDispatch_Release(disp);
                ITypeInfo_Release(ti);

                array_reserve(
                    &mut (*scripts).entries as *mut _ as *mut *mut core::ffi::c_void,
                    &mut (*scripts).capacity,
                    (*scripts).count + 1,
                    core::mem::size_of::<xsl_scripts_entry>(),
                );

                (*(*scripts).entries.add((*scripts).count)).script = active_script;
                (*(*scripts).entries.add((*scripts).count)).uri = (*ns).href;
                (*scripts).count += 1;
            }
        }
        }
        node = (*node).next;
    }

    IActiveScriptSite_Release(script_site);
}
#[no_mangle]
pub unsafe extern "C" fn node_transform_node_params(
    node: *mut domnode,
    stylesheet: *mut IXMLDOMNode,
    p: *mut BSTR,
    stream: *mut ISequentialStream,
    params: *const xslprocessor_params,
) -> HRESULT {
    let mut sheet_doc: xmlDocPtr = core::ptr::null_mut();
    let mut node_doc: xmlDocPtr = core::ptr::null_mut();
    let mut sheet_domdoc: *mut domnode = core::ptr::null_mut();
    let mut owner_doc: *mut IXMLDOMDocument = core::ptr::null_mut();
    let mut xsltSS: xsltStylesheetPtr = core::ptr::null_mut();
    let mut xmlnode: xmlNodePtr = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    if stylesheet.is_null() || (p.is_null() && stream.is_null()) {
        return E_INVALIDARG;
    }

    if !p.is_null() {
        *p = core::ptr::null_mut();
    }

    if IXMLDOMNode_QueryInterface(
        stylesheet,
        core::ptr::addr_of!(IID_IXMLDOMDocument),
        &mut owner_doc as *mut *mut IXMLDOMDocument as *mut *mut core::ffi::c_void,
    ) < 0
    {
        hr = IXMLDOMNode_get_ownerDocument(stylesheet, &mut owner_doc);
        if hr < 0 {
            return hr;
        }
    }

    sheet_domdoc = get_node_obj(owner_doc as *mut core::ffi::c_void);
    if sheet_domdoc.is_null() {
        IXMLDOMDocument_Release(owner_doc);
        return E_FAIL;
    }

    sheet_doc = create_xmldoc_from_domdoc(sheet_domdoc, &mut xmlnode);
    node_doc = create_xmldoc_from_domdoc(node, &mut xmlnode);

    xsltSS = xsltParseStylesheetDoc(sheet_doc);
    if !xsltSS.is_null() {
        let mut scripts: xsl_scripts = xsl_scripts {
            entries: core::ptr::null_mut(),
            count: 0,
            capacity: 0,
        };
        let mut xslparams: *mut *const core::ffi::c_char = core::ptr::null_mut();
        let mut ctxt: xsltTransformContextPtr = core::ptr::null_mut();
        let mut result: xmlDocPtr = core::ptr::null_mut();
        let mut i: core::ffi::c_uint;

        /* convert our parameter list to libxml2 format */
        if !params.is_null() && (*params).count != 0 {
            let mut par: *mut xslprocessor_par;

            i = 0;
            xslparams = malloc(
                (((*params).count as usize) * 2 + 1)
                    * core::mem::size_of::<*mut core::ffi::c_char>(),
            ) as *mut *const core::ffi::c_char;
            par = ((*params).list.next as *mut u8)
                .offset(-(core::mem::offset_of!(xslprocessor_par, entry) as isize))
                as *mut xslprocessor_par;
            while core::ptr::addr_of_mut!((*par).entry)
                != core::ptr::addr_of!((*params).list) as *mut list
            {
                let idx = i;
                i += 1;
                *xslparams.offset(idx as isize) =
                    xmlchar_from_wchar((*par).name as *const WCHAR) as *const core::ffi::c_char;
                let idx2 = i;
                i += 1;
                *xslparams.offset(idx2 as isize) =
                    xmlchar_from_wchar((*par).value as *const WCHAR) as *const core::ffi::c_char;
                par = ((*par).entry.next as *mut u8)
                    .offset(-(core::mem::offset_of!(xslprocessor_par, entry) as isize))
                    as *mut xslprocessor_par;
            }
            *xslparams.offset(i as isize) = core::ptr::null();
        }

        ctxt = xsltNewTransformContext(xsltSS, node_doc);

        node_transform_bind_scripts(ctxt, owner_doc, sheet_doc, &mut scripts);
        (*ctxt).userData = &mut scripts as *mut _ as *mut core::ffi::c_void;

        if !xslparams.is_null() {
            /* push parameters to user context */
            xsltQuoteUserParams(ctxt, xslparams);
            result = xsltApplyStylesheetUser(
                xsltSS,
                node_doc,
                core::ptr::null_mut(),
                core::ptr::null(),
                core::ptr::null_mut(),
                ctxt,
            );

            i = 0;
            while i < (*params).count * 2 {
                free(*xslparams.offset(i as isize) as *mut core::ffi::c_char as *mut core::ffi::c_void);
                i += 1;
            }
            free(xslparams as *mut core::ffi::c_void);
        } else {
            result = xsltApplyStylesheetUser(
                xsltSS,
                node_doc,
                core::ptr::null_mut(),
                core::ptr::null(),
                core::ptr::null_mut(),
                ctxt,
            );
        }

        let mut i2: usize = 0;
        while i2 < scripts.count {
            if !(*scripts.entries.add(i2)).script.is_null() {
                IActiveScript_Release((*scripts.entries.add(i2)).script);
            }
            i2 += 1;
        }
        free(scripts.entries as *mut core::ffi::c_void);

        (*ctxt).userData = core::ptr::null_mut();
        xsltFreeTransformContext(ctxt);

        if !result.is_null() {
            if !stream.is_null() {
                hr = node_transform_write_to_stream(xsltSS, result, stream);
            } else {
                hr = node_transform_write_to_bstr(xsltSS, result, p);
            }
            xmlFreeDoc(result);
        }

        xsltFreeStylesheet(xsltSS);
    } else {
        xmlFreeDoc(sheet_doc);
    }

    xmlFreeDoc(node_doc);

    if !p.is_null() && (*p).is_null() {
        *p = SysAllocStringLen(core::ptr::null(), 0);
    }

    IXMLDOMDocument_Release(owner_doc);

    hr
}

#[no_mangle]
pub unsafe extern "C" fn node_transform_node(
    node: *mut domnode,
    stylesheet: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    node_transform_node_params(node, stylesheet, p, core::ptr::null_mut(), core::ptr::null())
}
#[no_mangle]
pub unsafe extern "C" fn node_transform_node_to_object(
    node: *mut domnode,
    stylesheet: *mut IXMLDOMNode,
    output: *const VARIANT,
) -> HRESULT {
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    match (*output).n1.n2.vt as i32 {
        VT_UNKNOWN | VT_DISPATCH => {
            let mut stream: *mut ISequentialStream = core::ptr::null_mut();
            let mut hr: HRESULT = 0;

            if (*output).n1.n2.n3.punkVal.is_null() {
                return E_INVALIDARG;
            }

            if IUnknown_QueryInterface((*output).n1.n2.n3.punkVal, &IID_IHTMLObjectElement, &mut unk as *mut *mut IUnknown as *mut *mut core::ffi::c_void) == S_OK {
                IUnknown_Release(unk);
                return E_NOTIMPL;
            }

            if IUnknown_QueryInterface((*output).n1.n2.n3.punkVal, &IID_IStream, &mut stream as *mut *mut ISequentialStream as *mut *mut core::ffi::c_void) == S_OK
                || IUnknown_QueryInterface((*output).n1.n2.n3.punkVal, &IID_ISequentialStream, &mut stream as *mut *mut ISequentialStream as *mut *mut core::ffi::c_void) == S_OK
            {
                hr = node_transform_node_params(node, stylesheet, core::ptr::null_mut(), stream, core::ptr::null());
                ISequentialStream_Release(stream);
                return hr;
            }

            if IUnknown_QueryInterface((*output).n1.n2.n3.punkVal, &IID_IResponse, &mut unk as *mut *mut IUnknown as *mut *mut core::ffi::c_void) == S_OK {
                return E_NOTIMPL;
            }

            WARN!("Unsupported destination type.\n");
            return E_INVALIDARG;
        }
        _ => {
            FIXME!("Output %s not handled.\n", debugstr_variant(output));
        }
    }

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn node_select_nodes(
    node: *mut domnode,
    query: BSTR,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let doc: *mut domnode = node_get_doc(node);

    if query.is_null() || list.is_null() {
        return E_INVALIDARG;
    }

    return create_selection(node, query, (*(*doc).__bindgen_anon_1.properties).XPath, list);
}
#[no_mangle]
pub unsafe extern "C" fn node_select_singlenode(
    node: *mut domnode,
    query: BSTR,
    ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut list: *mut IXMLDOMNodeList = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !ret.is_null() {
        *ret = core::ptr::null_mut();
    }

    hr = node_select_nodes(node, query, &mut list);
    if hr == S_OK {
        hr = IXMLDOMNodeList_nextNode(list, ret);
        IXMLDOMNodeList_Release(list);
    }
    hr
}
#[no_mangle]
pub unsafe extern "C" fn node_get_namespaceURI(node: *mut domnode, uri: *mut BSTR) -> HRESULT {
    if uri.is_null() {
        return E_INVALIDARG;
    }

    *uri = core::ptr::null_mut();

    if !(*node).uri.is_null() {
        return_bstr((*node).uri as *const WCHAR, uri)
    } else {
        S_FALSE
    }
}
#[no_mangle]
pub unsafe extern "C" fn node_attribute_get_namespace_uri(node: *mut domnode, uri: *mut BSTR) -> HRESULT {
    let doc: *mut domnode = (*node).owner;
    let version6: bool;
    let defaultns: bool;

    if uri.is_null() {
        return E_INVALIDARG;
    }

    *uri = core::ptr::null_mut();

    version6 = (*(*doc).__bindgen_anon_1.properties).version == MSXML6;
    defaultns = wcscmp((*node).qname as *const u16, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0;

    if defaultns || is_same_namespace_prefix(node, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) != false {
        if version6 {
            *uri = SysAllocString(RUSTCONV_WSTR_7759365BDB6C.as_ptr());
        } else if (*node).uri.is_null() || !defaultns {
            *uri = SysAllocStringLen(core::ptr::null(), 0);
        } else {
            *uri = SysAllocString(RUSTCONV_WSTR_C8EDD75B0565.as_ptr());
        }

        return if !(*uri).is_null() { S_OK } else { E_OUTOFMEMORY };
    }

    node_get_namespaceURI(node, uri)
}
#[no_mangle]
pub unsafe extern "C" fn node_get_prefix(node: *mut domnode, prefix: *mut BSTR) -> HRESULT {
    if prefix.is_null() {
        return E_INVALIDARG;
    }

    *prefix = core::ptr::null_mut();

    if !(*node).prefix.is_null() {
        return_bstr((*node).prefix as *const WCHAR, prefix)
    } else {
        S_FALSE
    }
}
#[no_mangle]
pub unsafe extern "C" fn node_get_attribute(node: *const domnode, name: *const WCHAR, attribute: *mut *mut IXMLDOMAttribute) -> HRESULT {
    let mut attr: *mut domnode = core::ptr::null_mut();
    let mut obj: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !attribute.is_null() {
        *attribute = core::ptr::null_mut();
    }

    if !parser_is_valid_qualified_name(name) {
        return E_FAIL;
    }

    if attribute.is_null() {
        return S_FALSE;
    }

    if domnode_get_attribute(node, name, &mut attr) != S_OK {
        return S_FALSE;
    }

    hr = create_attribute(attr, &mut obj);
    if hr >= 0 {
        hr = IUnknown_QueryInterface(obj, &IID_IXMLDOMAttribute, attribute as *mut *mut core::ffi::c_void);
        IUnknown_Release(obj);
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn node_get_qualified_attribute(
    node: *const domnode,
    name: *const WCHAR,
    uri: *const WCHAR,
    ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut attr: *mut domnode = core::ptr::null_mut::<domnode>();

    if ret.is_null() {
        return S_FALSE;
    }

    if !ret.is_null() {
        *ret = core::ptr::null_mut::<IXMLDOMNode>();
    }

    if domnode_get_qualified_attribute(node, name, uri, core::ptr::addr_of_mut!(attr)) != S_OK {
        return S_FALSE;
    }

    return create_node(attr, ret);
}
#[no_mangle]
pub unsafe extern "C" fn node_remove_qualified_attribute(
    mut node: *mut domnode,
    mut name: *const WCHAR,
    mut uri: *const WCHAR,
    mut ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut attr: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT;
    if name.is_null() {
        return E_INVALIDARG;
    }
    if !ret.is_null() {
        *ret = core::ptr::null_mut();
    }
    hr = domnode_get_qualified_attribute(node, name, uri, core::ptr::addr_of_mut!(attr));
    if hr != S_OK {
        return hr;
    }
    if !ret.is_null() {
        hr = create_node(attr, ret);
    }
    if hr >= 0 {
        domnode_unlink_attribute(attr);
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_attribute_by_index(node: *const domnode, index: LONG, attr: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut n: *mut domnode = core::ptr::null_mut();
    let mut curr: *mut domnode = core::ptr::null_mut();
    let mut index = index;

    *attr = core::ptr::null_mut();

    if index < 0 {
        return S_FALSE;
    }

    n = ((*node).attributes.next as *mut u8).offset(
        -(core::mem::offset_of!(domnode, entry) as isize),
    ) as *mut domnode;
    while core::ptr::addr_of_mut!((*n).entry) != core::ptr::addr_of!((*node).attributes) as *mut list {
        curr = n;
        let fresh16 = index;
        index -= 1;
        if fresh16 == 0 {
            break;
        }
        curr = core::ptr::null_mut();
        n = ((*n).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(domnode, entry) as isize),
        ) as *mut domnode;
    }

    if curr.is_null() {
        return S_FALSE;
    }

    create_node(curr, attr)
}
#[no_mangle]
pub unsafe extern "C" fn node_get_attribute_count(node: *const domnode, count: *mut LONG) -> HRESULT {
    if count.is_null() {
        return E_INVALIDARG;
    }
    *count = list_count(core::ptr::addr_of!((*node).attributes)) as LONG;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_next_attribute(node: *const domnode, iter: *mut LONG, attr: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut curr: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut n: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut count: LONG = *iter;

    *attr = core::ptr::null_mut::<IXMLDOMNode>();

    n = ((*node).attributes.next as *mut u8).offset(
        -(core::mem::offset_of!(domnode, entry) as isize),
    ) as *mut domnode;
    while core::ptr::addr_of_mut!((*n).entry) != core::ptr::addr_of!((*node).attributes) as *mut list {
        curr = n;
        let fresh17 = count;
        count = count - 1;
        if fresh17 == 0 {
            break;
        }
        curr = core::ptr::null_mut::<domnode>();
        n = ((*n).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(domnode, entry) as isize),
        ) as *mut domnode;
    }

    if curr.is_null() {
        return S_FALSE;
    }

    *iter += 1;
    return create_node(curr, attr);
}
#[no_mangle]
pub unsafe extern "C" fn node_get_attribute_value(
    node: *mut domnode,
    name: *const WCHAR,
    value: *mut VARIANT,
) -> HRESULT {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
        _status: 0,
        status: core::ptr::null_mut::<HRESULT>(),
    };
    let mut attr: *mut domnode = core::ptr::null_mut::<domnode>();

    if name.is_null() || value.is_null() {
        return E_INVALIDARG;
    }

    VariantInit(value);

    if !parser_is_valid_qualified_name(name) {
        return E_FAIL;
    }

    if domnode_get_attribute(node, name, &raw mut attr) != S_OK {
        (*value).n1.n2.vt = VT_NULL as VARTYPE;
        return S_FALSE;
    }

    string_buffer_init(&raw mut buffer);
    domnode_get_attribute_value(attr, &raw mut buffer);

    (*value).n1.n2.vt = VT_BSTR as VARTYPE;
    string_to_bstr(&raw mut buffer, &raw mut (*value).n1.n2.n3.bstrVal)
}
#[no_mangle]
pub unsafe extern "C" fn node_set_attribute(node: *mut domnode, attribute: *mut IXMLDOMNode, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut attr: *mut domnode = core::ptr::null_mut();
    let mut old_attr: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT;

    if attribute.is_null() {
        return E_INVALIDARG;
    }

    attr = get_node_obj(attribute as *mut core::ffi::c_void);
    if attr.is_null() {
        return E_FAIL;
    }

    if (*attr).type_ as u32 != NODE_ATTRIBUTE as u32 {
        return E_FAIL;
    }

    if !(*attr).parent.is_null() {
        return E_FAIL;
    }

    if !ret.is_null() {
        *ret = core::ptr::null_mut();
    }

    if domnode_get_attribute(node, (*attr).qname, &mut old_attr) == S_OK {
        if !ret.is_null() {
            hr = create_node(old_attr, ret);
            if hr < 0 {
                return hr;
            }
        }

        domnode_insert_attribute(node, attr, old_attr);
        domnode_unlink_attribute(old_attr);
    } else {
        domnode_insert_attribute(node, attr, core::ptr::null_mut());
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn node_set_named_attribute(node: *mut domnode, attribute: *mut IXMLDOMNode, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut attr: *mut domnode = core::ptr::null_mut();
    let mut old_attr: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    if attribute.is_null() {
        return E_INVALIDARG;
    }

    attr = get_node_obj(attribute as *mut core::ffi::c_void);
    if attr.is_null() {
        return E_FAIL;
    }

    if (*attr).type_ as u32 != NODE_ATTRIBUTE as u32 {
        return E_FAIL;
    }

    if !(*attr).parent.is_null() {
        return E_FAIL;
    }

    if !ret.is_null() {
        *ret = core::ptr::null_mut();
    }

    if domnode_get_attribute(node, (*attr).qname as *const WCHAR, &raw mut old_attr) == S_OK {
        domnode_insert_attribute(node, attr, old_attr);
        domnode_unlink_attribute(old_attr);
    } else {
        domnode_insert_attribute(node, attr, core::ptr::null_mut());
    }

    if !ret.is_null() {
        hr = create_node(attr, ret);
    }

    return hr;
}

unsafe extern "C" fn is_namespace_definition_name(name: *const parsed_name) -> bool {
    if (*name).prefix.is_null() && wcscmp((*name).local as *const u16, RUSTCONV_WSTR_C8EDD75B0565.as_ptr() as *const u16) == 0 {
        return true;
    }
    return !(*name).prefix.is_null() && wcscmp((*name).prefix as *const u16, RUSTCONV_WSTR_C8EDD75B0565.as_ptr() as *const u16) == 0;
}
#[no_mangle]
pub unsafe extern "C" fn node_set_attribute_value(node: *mut domnode, name: *const WCHAR, value: *const VARIANT) -> HRESULT {
    let mut attr_name: parsed_name = parsed_name {
        prefix: core::ptr::null_mut::<OLECHAR>(),
        local: core::ptr::null_mut::<OLECHAR>(),
        qname: core::ptr::null_mut::<OLECHAR>(),
    };
    let mut attr: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut attr_value: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut match_0: bool = false;
    let mut hr: HRESULT = 0;
    let mut v: VARIANT = core::mem::zeroed::<VARIANT>();

    if parse_qualified_name(name, &mut attr_name as *mut parsed_name) < 0 {
        return E_FAIL;
    }

    hr = variant_get_str_value(value, &mut v as *mut VARIANT, &mut attr_value as *mut BSTR);
    if hr < 0 {
        parsed_name_cleanup(&mut attr_name as *mut parsed_name);
        return hr;
    }

    /* Check for conflict with element namespace. It's possible to have no uri set on element,
       while still having qualified name. */
    match_0 = !(*node).uri.is_null()
        && is_namespace_definition_name(&mut attr_name as *mut parsed_name) as i32 != 0
        && is_same_namespace_prefix(node, attr_name.local as *const WCHAR) as i32 != 0
        && is_same_uri(node, attr_value as *const WCHAR) as i32 == 0;
    parsed_name_cleanup(&mut attr_name as *mut parsed_name);

    if match_0 {
        VariantClear(&mut v as *mut VARIANT);
        return E_INVALIDARG;
    }

    if domnode_get_attribute(node, name, &mut attr as *mut *mut domnode) != S_OK {
        hr = domnode_create(
            NODE_ATTRIBUTE,
            name,
            wcslen(name) as i32,
            core::ptr::null::<WCHAR>(),
            0,
            (*node).owner,
            &mut attr as *mut *mut domnode,
        );
        if hr >= 0 {
            domnode_insert_attribute(node, attr, core::ptr::null_mut::<domnode>());
        }
    }

    if hr >= 0 {
        hr = node_put_data(attr, attr_value as *const WCHAR);
    }
    VariantClear(&mut v as *mut VARIANT);

    /* Allow setting namespace declaration node once. */
    if !attr.is_null() && domnode_is_namespace_declaration(attr) as i32 != 0 {
        (*attr).flags |= DOMNODE_READONLY_VALUE;
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn node_get_base_name(node: *mut domnode, name: *mut BSTR) -> HRESULT {
    return return_bstr((*node).name as *const WCHAR, name);
}
#[no_mangle]
pub unsafe extern "C" fn create_node(node: *mut domnode, ret: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut obj: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ret = core::ptr::null_mut();

    if node.is_null() {
        return S_FALSE;
    }

    match (*node).type_ {
        NODE_ELEMENT => {
            hr = create_element(node, &mut obj);
        }
        NODE_ATTRIBUTE => {
            hr = create_attribute(node, &mut obj);
        }
        NODE_TEXT => {
            hr = create_text(node, &mut obj);
        }
        NODE_CDATA_SECTION => {
            hr = create_cdata(node, &mut obj);
        }
        NODE_ENTITY_REFERENCE => {
            hr = create_entity_ref(node, &mut obj);
        }
        NODE_PROCESSING_INSTRUCTION => {
            hr = create_pi(node, &mut obj);
        }
        NODE_COMMENT => {
            hr = create_comment(node, &mut obj);
        }
        NODE_DOCUMENT => {
            hr = create_domdoc(node, &mut obj);
        }
        NODE_DOCUMENT_FRAGMENT => {
            hr = create_doc_fragment(node, &mut obj);
        }
        NODE_DOCUMENT_TYPE => {
            hr = create_doc_type(node, &mut obj);
        }
        NODE_ENTITY => {
            hr = create_entity(node, &mut obj);
        }
        NODE_NOTATION => {
            hr = create_notation(node, &mut obj);
        }
        _ => {
            WARN!("Invalid node type %d\n", (*node).type_);
            return E_FAIL;
        }
    }

    if hr == S_OK {
        hr = IUnknown_QueryInterface(obj, &IID_IXMLDOMNode, ret as *mut *mut core::ffi::c_void);
        IUnknown_Release(obj);
    }

    hr
}

unsafe extern "C" fn parse_context_node_create(
    context: *mut parse_context,
    type_: DOMNodeType,
    name: *const WCHAR,
    name_len: i32,
    uri: *const WCHAR,
    uri_len: i32,
    owner: *mut domnode,
    node: *mut *mut domnode,
) {
    *node = core::ptr::null_mut();

    if (*context).status != S_OK {
        return;
    }

    (*context).status = domnode_create(type_, name, name_len, uri, uri_len, owner, node);
}

unsafe extern "C" fn parse_context_append_child(
    context: *mut parse_context,
    parent: *mut domnode,
    child: *mut domnode,
) {
    if (*context).status == S_OK {
        domnode_append_child(parent, child);
    }
}

unsafe extern "C" fn parse_context_append_attribute(
    context: *mut parse_context,
    node: *mut domnode,
    attribute: *mut domnode,
) {
    if (*context).status == S_OK {
        domnode_insert_attribute(node, attribute, core::ptr::null_mut());
    }
}

unsafe extern "C" fn parse_context_node_put_data(context: *mut parse_context, node: *mut domnode, data: *const WCHAR, data_len: ::core::ffi::c_int) {
    let mut str: BSTR = ::core::ptr::null_mut::<OLECHAR>();

    if (*context).status != S_OK {
        return;
    }

    str = SysAllocStringLen(data as *const OLECHAR, data_len as UINT);
    if str.is_null() {
        (*context).status = E_OUTOFMEMORY;
        return;
    }

    (*context).status = node_put_data(node, str as *const WCHAR);
    SysFreeString(str);
}

unsafe extern "C" fn parse_context_create_text_node(c: *mut parse_context, type_: DOMNodeType) -> HRESULT {
    let preserve: bool = is_preserving_whitespace((*c).node);
    let mut space: bool = true;
    let mut ignored_whitespace: bool = false;
    let mut node: *mut domnode = core::ptr::null_mut();

    if (*c).status != S_OK {
        return (*c).status;
    }

    if type_ == NODE_CDATA_SECTION {
        parse_context_node_create(c, type_, core::ptr::null(), 0, core::ptr::null(), 0, (*c).root, &raw mut node);
        parse_context_node_put_data(c, node, (*c).buffer.data, ((*c).buffer.count) as i32);
        parse_context_append_child(c, (*c).node, node);

        (*c).buffer.count = 0;

        return (*c).status;
    }

    if (*c).buffer.count == 0 {
        return S_OK;
    }

    if !preserve {
        let mut i: usize = 0;
        while i < (*c).buffer.count {
            if !xml_is_space(*(*c).buffer.data.add(i)) {
                space = false;
                break;
            }
            i += 1;
        }

        if space {
            (*c).buffer.count = 0;
            ignored_whitespace = true;
        }
    }

    if (*c).buffer.count != 0 {
        parse_context_node_create(c, type_, core::ptr::null(), 0, core::ptr::null(), 0, (*c).root, &raw mut node);
        parse_context_node_put_data(c, node, (*c).buffer.data, ((*c).buffer.count) as i32);
        parse_context_append_child(c, (*c).node, node);

        (*c).buffer.count = 0;
    } else if ignored_whitespace {
        if list_empty(&raw mut (*(*c).node).children) != 0 {
            (*(*c).node).flags |= DOMNODE_IGNORED_WS_AFTER_STARTTAG;
        } else {
            let last_child: *mut domnode =
                node_from_entry(list_tail(&raw mut (*(*c).node).children));
            (*last_child).flags |= DOMNODE_IGNORED_WS;
        }
    }

    (*c).status
}

unsafe extern "C" fn impl_from_ISAXContentHandler(iface: *mut ISAXContentHandler) -> *mut parse_context {
    return CONTAINING_RECORD!(iface, parse_context, content_handler);
}

unsafe extern "C" fn impl_from_ISAXExtensionHandler(iface: *mut ISAXExtensionHandler) -> *mut parse_context {
    return CONTAINING_RECORD!(iface, parse_context, extension_handler);
}

unsafe extern "C" fn impl_from_ISAXDTDHandler(iface: *mut ISAXDTDHandler) -> *mut parse_context {
    return CONTAINING_RECORD!(iface, parse_context, dtd_handler);
}

unsafe extern "C" fn impl_from_ISAXDeclHandler(iface: *mut ISAXDeclHandler) -> *mut parse_context {
    return CONTAINING_RECORD!(iface, parse_context, decl_handler);
}

unsafe extern "system" fn parse_content_handler_QueryInterface(iface: *mut ISAXContentHandler, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ISAXContentHandler) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *obj = iface as *mut core::ffi::c_void;
        ISAXContentHandler_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn parse_content_handler_AddRef(
    iface: *mut ISAXContentHandler,
) -> ULONG {
    2
}
unsafe extern "system" fn parse_content_handler_Release(
    iface: *mut ISAXContentHandler,
) -> ULONG {
    1
}
unsafe extern "system" fn parse_content_handler_putDocumentLocator(
    iface: *mut ISAXContentHandler,
    locator: *mut ISAXLocator,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn parse_content_handler_startDocument(
    iface: *mut ISAXContentHandler,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn parse_content_handler_endDocument(
    iface: *mut ISAXContentHandler,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn parse_content_handler_startPrefixMapping(
    iface: *mut ISAXContentHandler,
    prefix: *const WCHAR,
    prefix_len: i32,
    uri: *const WCHAR,
    uri_len: i32,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn parse_content_handler_endPrefixMapping(
    iface: *mut ISAXContentHandler,
    prefix: *const WCHAR,
    prefix_len: i32,
) -> HRESULT {
    S_OK
}

unsafe extern "C" fn parse_context_start_element(c: *mut parse_context, uri: *const WCHAR, uri_len: i32, name: *const WCHAR, name_len: i32, qname: *const WCHAR, qname_len: i32, attrs: *mut ISAXAttributes, is_empty: bool) -> HRESULT {
    let mut element: *mut domnode = core::ptr::null_mut();
    let mut attr: *mut domnode = core::ptr::null_mut();
    let max_depth = (*c).max_depth;
    let mut count: i32 = 0;
    let mut length: i32 = 0;
    let mut str: *const WCHAR = core::ptr::null();
    let mut uri = uri;
    let mut uri_len = uri_len;

    (*c).depth += 1;
    if max_depth != 0 && (*c).depth > max_depth {
        return if (*c).version < MSXML6 { E_ABORT } else { (E_DOM_MAX_ELEMENT_DEPTH) as i32 };
    }

    parse_context_create_text_node(c, NODE_TEXT);
    parse_context_node_create(c, NODE_ELEMENT, qname, qname_len, uri, uri_len, (*c).root, &mut element);
    parse_context_append_child(c, (*c).node, element);
    (*c).node = element;

    if is_empty {
        (*element).flags |= DOMNODE_USE_EMPTY_TAG;
    }

    if !attrs.is_null() {
        ISAXAttributes_getLength(attrs, &mut count);

        let mut i: i32 = 0;
        while i < count {
            ISAXAttributes_getQName(attrs, i, &mut str, &mut length);
            ISAXAttributes_getURI(attrs, i, &mut uri, &mut uri_len);

            parse_context_node_create(c, NODE_ATTRIBUTE, str, length, uri, uri_len, (*c).root, &mut attr);
            parse_context_append_attribute(c, element, attr);

            ISAXAttributes_getValue(attrs, i, &mut str, &mut length);
            parse_context_node_put_data(c, attr, str, length);

            if !attr.is_null() {
                (*attr).flags |= DOMNODE_PARSED_VALUE;
                if domnode_is_namespace_declaration(attr) {
                    (*attr).flags |= DOMNODE_READONLY_VALUE;
                }
            }
            i += 1;
        }
    }

    (*c).status
}

unsafe extern "C" fn parse_context_end_element(c: *mut parse_context) -> HRESULT {
    (*c).depth -= 1;
    parse_context_create_text_node(c, NODE_TEXT);
    (*c).node = (*(*c).node).parent;

    (*c).status
}

unsafe extern "system" fn parse_content_handler_startElement(iface: *mut ISAXContentHandler, uri: *const WCHAR, uri_len: i32, name: *const WCHAR, name_len: i32, qname: *const WCHAR, qname_len: i32, attrs: *mut ISAXAttributes) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXContentHandler(iface);
    return parse_context_start_element(c, uri, uri_len, name, name_len, qname, qname_len, attrs, false);
}

unsafe extern "system" fn parse_content_handler_endElement(
    iface: *mut ISAXContentHandler,
    uri: *const WCHAR,
    uri_len: i32,
    name: *const WCHAR,
    name_len: i32,
    qname: *const WCHAR,
    qname_len: i32,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXContentHandler(iface);
    return parse_context_end_element(c);
}

unsafe extern "system" fn parse_content_handler_characters(
    iface: *mut ISAXContentHandler,
    chars: *const WCHAR,
    count: i32,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXContentHandler(iface);

    string_append(core::ptr::addr_of_mut!((*c).buffer), chars, count as UINT);

    (*c).status
}
unsafe extern "system" fn parse_content_handler_ignorableWhitespace(
    iface: *mut ISAXContentHandler,
    chars: *const WCHAR,
    count: i32,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn parse_content_handler_processingInstruction(
    iface: *mut ISAXContentHandler,
    target: *const WCHAR,
    target_len: i32,
    data: *const WCHAR,
    data_len: i32,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXContentHandler(iface);
    let mut pi: *mut domnode = core::ptr::null_mut();

    parse_context_create_text_node(c, NODE_TEXT);
    parse_context_node_create(c, NODE_PROCESSING_INSTRUCTION, target, target_len, core::ptr::null(), 0, (*c).root, &raw mut pi);
    parse_context_append_child(c, (*c).node, pi);
    parse_context_node_put_data(c, pi, data, data_len);

    (*c).status
}
unsafe extern "system" fn parse_content_handler_skippedEntity(
    iface: *mut ISAXContentHandler,
    name: *const WCHAR,
    name_len: i32,
) -> HRESULT {
    S_OK
}

unsafe extern "system" fn parse_dtd_handler_QueryInterface(iface: *mut ISAXDTDHandler, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ISAXDTDHandler)
            || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
        ISAXDTDHandler_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn parse_dtd_handler_AddRef(iface: *mut ISAXDTDHandler) -> ULONG {
    2
}
unsafe extern "system" fn parse_dtd_handler_Release(iface: *mut ISAXDTDHandler) -> ULONG {
    1
}
unsafe extern "system" fn parse_dtd_handler_notationDecl(
    iface: *mut ISAXDTDHandler,
    name: *const WCHAR,
    name_len: i32,
    pubid: *const WCHAR,
    pubid_len: i32,
    sysid: *const WCHAR,
    sysid_len: i32,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXDTDHandler(iface);
    let mut node: *mut domnode = core::ptr::null_mut();
    let mut attr: *mut domnode = core::ptr::null_mut();

    parse_context_node_create(c, NODE_NOTATION, name, name_len, core::ptr::null(), 0, (*c).root, &mut node);
    parse_context_append_child(c, (*c).node, node);

    if !pubid.is_null() {
        parse_context_node_create(c, NODE_ATTRIBUTE, RUSTCONV_WSTR_72C9C2A1E5D3.as_ptr(), 6, core::ptr::null(), 0, (*c).root, &mut attr);
        parse_context_append_attribute(c, node, attr);
        parse_context_node_put_data(c, attr, pubid, pubid_len);
    }

    if !sysid.is_null() {
        parse_context_node_create(c, NODE_ATTRIBUTE, RUSTCONV_WSTR_F9F36001AF87.as_ptr(), 6, core::ptr::null(), 0, (*c).root, &mut attr);
        parse_context_append_attribute(c, node, attr);
        parse_context_node_put_data(c, attr, sysid, sysid_len);
    }

    (*c).status
}
unsafe extern "system" fn parse_dtd_handler_unparsedEntityDecl(
    iface: *mut ISAXDTDHandler,
    name: *const WCHAR,
    name_len: ::core::ffi::c_int,
    pubid: *const WCHAR,
    pubid_len: ::core::ffi::c_int,
    sysid: *const WCHAR,
    sysid_len: ::core::ffi::c_int,
    notation_name: *const WCHAR,
    notation_name_len: ::core::ffi::c_int,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXDTDHandler(iface);
    let mut node: *mut domnode = ::core::ptr::null_mut::<domnode>();
    let mut attr: *mut domnode = ::core::ptr::null_mut::<domnode>();

    parse_context_node_create(
        c,
        NODE_ENTITY as DOMNodeType,
        name,
        name_len,
        ::core::ptr::null::<WCHAR>(),
        0 as ::core::ffi::c_int,
        (*c).root,
        &raw mut node,
    );
    parse_context_node_put_data(
        c,
        node,
        ::core::ptr::null::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );

    if !pubid.is_null() {
        parse_context_node_create(
            c,
            NODE_ATTRIBUTE as DOMNodeType,
            RUSTCONV_WSTR_72C9C2A1E5D3.as_ptr(),
            6 as ::core::ffi::c_int,
            ::core::ptr::null::<WCHAR>(),
            0 as ::core::ffi::c_int,
            (*c).root,
            &raw mut attr,
        );
        parse_context_append_attribute(c, node, attr);
        parse_context_node_put_data(c, attr, pubid, pubid_len);
    }

    if !sysid.is_null() {
        parse_context_node_create(
            c,
            NODE_ATTRIBUTE as DOMNodeType,
            RUSTCONV_WSTR_F9F36001AF87.as_ptr(),
            6 as ::core::ffi::c_int,
            ::core::ptr::null::<WCHAR>(),
            0 as ::core::ffi::c_int,
            (*c).root,
            &raw mut attr,
        );
        parse_context_append_attribute(c, node, attr);
        parse_context_node_put_data(c, attr, sysid, sysid_len);
    }

    if !notation_name.is_null() {
        parse_context_node_create(
            c,
            NODE_ATTRIBUTE as DOMNodeType,
            RUSTCONV_WSTR_48077B3A03B9.as_ptr(),
            6 as ::core::ffi::c_int,
            ::core::ptr::null::<WCHAR>(),
            0 as ::core::ffi::c_int,
            (*c).root,
            &raw mut attr,
        );
        parse_context_append_attribute(c, node, attr);
        parse_context_node_put_data(c, attr, notation_name, notation_name_len);
    }

    parse_context_append_child(c, (*c).node, node);

    (*c).status
}

unsafe extern "system" fn parse_decl_handler_QueryInterface(iface: *mut ISAXDeclHandler, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ISAXDeclHandler)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
        ISAXDeclHandler_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn parse_decl_handler_AddRef(iface: *mut ISAXDeclHandler) -> ULONG {
    2
}
unsafe extern "system" fn parse_decl_handler_Release(iface: *mut ISAXDeclHandler) -> ULONG {
    1
}
unsafe extern "system" fn parse_decl_handler_elementDecl(
    iface: *mut ISAXDeclHandler,
    name: *const WCHAR,
    name_len: i32,
    model: *const WCHAR,
    model_len: i32,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn parse_decl_handler_attributeDecl(
    iface: *mut ISAXDeclHandler,
    element_name: *const WCHAR,
    element_name_len: i32,
    attribute_name: *const WCHAR,
    attribute_name_len: i32,
    r#type: *const WCHAR,
    type_len: i32,
    value_default: *const WCHAR,
    value_default_len: i32,
    value: *const WCHAR,
    value_len: i32,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn parse_decl_handler_internalEntityDecl(
    iface: *mut ISAXDeclHandler,
    name: *const WCHAR,
    name_len: i32,
    value: *const WCHAR,
    value_len: i32,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXDeclHandler(iface);
    let mut node: *mut domnode = core::ptr::null_mut();

    if *name.offset(0 as isize) != '%' as WCHAR {
        parse_context_node_create(c, NODE_ENTITY, name, name_len, core::ptr::null(), 0, (*c).root, &raw mut node);
        parse_context_append_child(c, (*c).node, node);
        parse_context_node_put_data(c, node, value, value_len);
    }

    (*c).status
}
unsafe extern "system" fn parse_decl_handler_externalEntityDecl(
    iface: *mut ISAXDeclHandler,
    name: *const WCHAR,
    name_len: i32,
    pubid: *const WCHAR,
    pubid_len: i32,
    sysid: *const WCHAR,
    sysid_len: i32,
) -> HRESULT {
    S_OK
}

unsafe extern "system" fn parse_extension_handler_QueryInterface(iface: *mut ISAXExtensionHandler, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ISAXExtensionHandler)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
        ISAXExtensionHandler_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn parse_extension_handler_AddRef(
    iface: *mut ISAXExtensionHandler,
) -> ULONG {
    2
}
unsafe extern "system" fn parse_extension_handler_Release(
    iface: *mut ISAXExtensionHandler,
) -> ULONG {
    1
}
unsafe extern "system" fn parse_extension_handler_xmldecl(
    iface: *mut ISAXExtensionHandler,
    version: BSTR,
    encoding: BSTR,
    standalone: BSTR,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXExtensionHandler(iface);
    let mut pi: *mut domnode = core::ptr::null_mut();
    let mut node: *mut domnode = core::ptr::null_mut();

    parse_context_node_create(c, NODE_PROCESSING_INSTRUCTION, RUSTCONV_WSTR_415A7A584334.as_ptr(), 3, core::ptr::null(), 0, (*c).root, &mut pi);
    parse_context_append_child(c, (*c).root, pi);

    parse_context_node_create(c, NODE_ATTRIBUTE, RUSTCONV_WSTR_7C60158E705C.as_ptr(), 7, core::ptr::null(), 0, (*c).root, &mut node);

    parse_context_node_put_data(c, node, version, (SysStringLen(version)) as i32);
    parse_context_append_attribute(c, pi, node);

    if !encoding.is_null() {
        parse_context_node_create(c, NODE_ATTRIBUTE, RUSTCONV_WSTR_0015D8943C43.as_ptr(), 8, core::ptr::null(), 0, (*c).root, &mut node);
        parse_context_node_put_data(c, node, encoding, (SysStringLen(encoding)) as i32);
        parse_context_append_attribute(c, pi, node);
    }

    if !standalone.is_null() {
        parse_context_node_create(c, NODE_ATTRIBUTE, RUSTCONV_WSTR_0A6EE9F1CD00.as_ptr(), 10, core::ptr::null(), 0, (*c).root, &mut node);
        parse_context_node_put_data(c, node, standalone, (SysStringLen(standalone)) as i32);
        parse_context_append_attribute(c, pi, node);
    }

    (*c).status
}
unsafe extern "system" fn parse_extension_handler_dtd(
    iface: *mut ISAXExtensionHandler,
    data: BSTR,
    dtd: *mut dtd,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXExtensionHandler(iface);

    if !(*c).node.is_null() && (*(*c).node).type_ as u32 == NODE_DOCUMENT_TYPE as u32 {
        (*(*c).node).data = SysAllocStringLen(data as *const OLECHAR, SysStringLen(data));
        if (*(*c).node).data.is_null() {
            (*c).status = E_OUTOFMEMORY;
        }
        (*(*c).node).__bindgen_anon_1.dtd = parser_dtd_addref(dtd) as *mut dtd;
    }

    return (*c).status;
}

unsafe extern "system" fn parse_extension_handler_startEmptyElement(
    iface: *mut ISAXExtensionHandler,
    uri: *const WCHAR,
    uri_len: i32,
    name: *const WCHAR,
    name_len: i32,
    qname: *const WCHAR,
    qname_len: i32,
    attrs: *mut ISAXAttributes,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXExtensionHandler(iface);
    return parse_context_start_element(c, uri, uri_len, name, name_len, qname, qname_len, attrs, true);
}

unsafe extern "system" fn parse_extension_handler_endEmptyElement(
    iface: *mut ISAXExtensionHandler,
    uri: *const WCHAR,
    uri_len: i32,
    name: *const WCHAR,
    name_len: i32,
    qname: *const WCHAR,
    qname_len: i32,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXExtensionHandler(iface);
    return parse_context_end_element(c);
}

unsafe extern "C" fn impl_from_ISAXLexicalHandler(iface: *mut ISAXLexicalHandler) -> *mut parse_context {
    return CONTAINING_RECORD!(iface, parse_context, lexical_handler);
}

unsafe extern "system" fn parse_lexical_handler_QueryInterface(
    iface: *mut ISAXLexicalHandler,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISAXLexicalHandler))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        *obj = iface as *mut core::ffi::c_void;
        ISAXLexicalHandler_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn parse_lexical_handler_AddRef(
    iface: *mut ISAXLexicalHandler,
) -> ULONG {
    2
}
unsafe extern "system" fn parse_lexical_handler_Release(
    iface: *mut ISAXLexicalHandler,
) -> ULONG {
    1
}

unsafe extern "system" fn parse_lexical_handler_startDTD(
    iface: *mut ISAXLexicalHandler,
    name: *const WCHAR,
    name_len: i32,
    pubid: *const WCHAR,
    pubid_len: i32,
    sysid: *const WCHAR,
    sysid_len: i32,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXLexicalHandler(iface);
    let mut dtd: *mut domnode = core::ptr::null_mut();

    parse_context_node_create(
        c,
        NODE_DOCUMENT_TYPE,
        name,
        name_len,
        core::ptr::null(),
        0,
        (*c).root,
        &mut dtd,
    );
    parse_context_append_child(c, (*c).root, dtd);
    (*c).node = dtd;

    (*c).status
}

unsafe extern "system" fn parse_lexical_handler_endDTD(iface: *mut ISAXLexicalHandler) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXLexicalHandler(iface);

    if !(*c).node.is_null() {
        (*c).node = (*(*c).node).parent;
    }

    S_OK
}
unsafe extern "system" fn parse_lexical_handler_startEntity(
    iface: *mut ISAXLexicalHandler,
    name: *const WCHAR,
    name_len: i32,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn parse_lexical_handler_endEntity(
    iface: *mut ISAXLexicalHandler,
    name: *const WCHAR,
    name_len: i32,
) -> HRESULT {
    S_OK
}

unsafe extern "system" fn parse_lexical_handler_startCDATA(iface: *mut ISAXLexicalHandler) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXLexicalHandler(iface);
    return parse_context_create_text_node(c, NODE_TEXT);
}

unsafe extern "system" fn parse_lexical_handler_endCDATA(iface: *mut ISAXLexicalHandler) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXLexicalHandler(iface);
    return parse_context_create_text_node(c, NODE_CDATA_SECTION);
}

unsafe extern "system" fn parse_lexical_handler_comment(
    iface: *mut ISAXLexicalHandler,
    chars: *const WCHAR,
    count: i32,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXLexicalHandler(iface);
    let mut comment: *mut domnode = core::ptr::null_mut();

    parse_context_create_text_node(c, NODE_TEXT);
    parse_context_node_create(
        c,
        NODE_COMMENT,
        core::ptr::null(),
        0,
        core::ptr::null(),
        0,
        (*c).root,
        &mut comment,
    );
    parse_context_append_child(c, (*c).node, comment);
    parse_context_node_put_data(c, comment, chars, count);

    (*c).status
}

unsafe extern "C" fn parse_context_init(
    c: *mut parse_context,
    properties: *const domdoc_properties,
) -> HRESULT {
    let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT = 0;
    let mut v: VARIANT = core::mem::zeroed();

    memset(c as *mut core::ffi::c_void, 0 as i32, core::mem::size_of::<parse_context>());
    (*c).content_handler.lpVtbl = &parse_content_handler_vtbl;
    (*c).extension_handler.lpVtbl = &parse_extension_handler_vtbl;
    (*c).lexical_handler.lpVtbl = &parse_lexical_handler_vtbl;
    (*c).dtd_handler.lpVtbl = &parse_dtd_handler_vtbl;
    (*c).decl_handler.lpVtbl = &parse_decl_handler_vtbl;
    (*c).buffer.status = &mut (*c).status;
    (*c).max_depth = (*properties).max_element_depth;
    (*c).version = (*properties).version;

    hr = SAXXMLReader_create(MSXML3, &mut unk as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    IUnknown_QueryInterface(unk, &IID_ISAXXMLReader, &mut (*c).reader as *mut *mut ISAXXMLReader as *mut *mut core::ffi::c_void);
    IUnknown_QueryInterface(unk, &IID_ISAXXMLReaderExtension, &mut (*c).reader_extension as *mut *mut ISAXXMLReaderExtension as *mut *mut core::ffi::c_void);
    IUnknown_Release(unk);

    ISAXXMLReader_putContentHandler((*c).reader, &mut (*c).content_handler);
    ISAXXMLReader_putDTDHandler((*c).reader, &mut (*c).dtd_handler);

    V_VT!(&mut v) = VT_UNKNOWN as VARTYPE;
    V_UNKNOWN!(&mut v) = &mut (*c).lexical_handler as *mut _ as *mut IUnknown;
    ISAXXMLReader_putProperty((*c).reader, RUSTCONV_WSTR_C9A96A98ED9B.as_ptr(), v);

    V_VT!(&mut v) = VT_UNKNOWN as VARTYPE;
    V_UNKNOWN!(&mut v) = &mut (*c).decl_handler as *mut _ as *mut IUnknown;
    ISAXXMLReader_putProperty((*c).reader, RUSTCONV_WSTR_F5DE841BA3F9.as_ptr(), v);

    V_VT!(&mut v) = VT_UNKNOWN as VARTYPE;
    V_UNKNOWN!(&mut v) = &mut (*c).extension_handler as *mut _ as *mut IUnknown;
    ISAXXMLReader_putProperty((*c).reader, RUSTCONV_WSTR_80CA3E003AE9.as_ptr(), v);

    V_VT!(&mut v) = VT_I4 as VARTYPE;
    V_I4!(&mut v) = 0 as LONG;
    ISAXXMLReader_putProperty((*c).reader, RUSTCONV_WSTR_C46FF937C94F.as_ptr(), v);
    ISAXXMLReader_putFeature((*c).reader, RUSTCONV_WSTR_E5A4CC049F6B.as_ptr(), if (*properties).prohibit_dtd { VARIANT_TRUE } else { VARIANT_FALSE });
    ISAXXMLReader_putFeature((*c).reader, RUSTCONV_WSTR_EA22493F9E34.as_ptr(), VARIANT_FALSE);

    domnode_create(NODE_DOCUMENT, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), &mut (*c).root);
    (*(*c).root).__bindgen_anon_1.properties = domdoc_create_properties(MSXML_DEFAULT);
    (*(*(*c).root).__bindgen_anon_1.properties).preserving = (*properties).preserving;
    (*c).node = (*c).root;

    return hr;
}

unsafe extern "C" fn parse_context_cleanup(c: *mut parse_context) {
    free((*c).buffer.data as *mut ::core::ffi::c_void);
    if !(*c).reader.is_null() {
        ISAXXMLReader_Release((*c).reader);
    }
    if !(*c).reader_extension.is_null() {
        ISAXXMLReaderExtension_Release((*c).reader_extension);
    }
}
#[no_mangle]
pub unsafe extern "C" fn parse_stream(
    stream: *mut ISequentialStream,
    utf16: bool,
    properties: *const domdoc_properties,
    tree: *mut *mut domnode,
) -> HRESULT {
    let mut context: parse_context = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    *tree = core::ptr::null_mut();

    hr = parse_context_init(&mut context as *mut parse_context, properties);
    if hr < 0 {
        return hr;
    }

    if utf16 {
        hr = ISAXXMLReaderExtension_parseUTF16(context.reader_extension, stream);
    } else {
        V_VT!(&mut v as *mut VARIANT) = (VT_UNKNOWN as u16);
        V_UNKNOWN!(&mut v as *mut VARIANT) = stream as *mut IUnknown;
        hr = ISAXXMLReader_parse(context.reader, v);
    }

    if hr == S_OK {
        *tree = context.root;
        context.root = core::ptr::null_mut();
    }

    parse_context_cleanup(&mut context as *mut parse_context);

    hr
}

unsafe extern "C" fn xmlnode_get_ns(tree: xmlNodePtr, node: *mut domnode, element: xmlNodePtr) -> xmlNsPtr {
    let mut uri: *mut xmlChar;
    let mut prefix: *mut xmlChar;
    let mut ns: xmlNsPtr;

    if (*node).uri.is_null() {
        return core::ptr::null_mut();
    }

    uri = xmlchar_from_wchar((*node).uri as *const WCHAR);
    prefix = if !(*node).prefix.is_null() {
        xmlchar_from_wchar((*node).prefix as *const WCHAR)
    } else {
        core::ptr::null_mut()
    };

    ns = xmlSearchNs((*tree).doc as xmlDocPtr, element, prefix);
    if !ns.is_null() {
        if xmlStrEqual((*ns).href, uri) == 0 {
            ns = xmlNewNs(element, uri, prefix);
        }
    } else {
        ns = xmlNewNs(element, uri, prefix);
    }

    free(uri as *mut core::ffi::c_void);
    free(prefix as *mut core::ffi::c_void);

    ns
}

unsafe extern "C" fn create_xmlnode_element(
    context: *mut xmldoc_context,
    node: *mut domnode,
) -> xmlNodePtr {
    let mut name: *mut xmlChar;
    let mut value: *mut xmlChar;
    let mut uri: *mut xmlChar;
    let mut prefix: *mut xmlChar;
    let mut attr: *mut domnode;
    let mut xmlnode: xmlNodePtr;
    let mut xmlattr: xmlAttrPtr;
    let mut ns: xmlNsPtr;
    let mut text: BSTR = core::ptr::null_mut();

    name = xmlchar_from_wchar((*node).name as *const WCHAR);
    xmlnode = xmlNewDocNode((*context).xmldoc, core::ptr::null_mut(), name, core::ptr::null());
    xmlAddChild((*context).tree, xmlnode);
    free(name as *mut core::ffi::c_void);

    ns = xmlnode_get_ns((*context).tree, node, xmlnode);
    xmlSetNs(xmlnode, ns);

    /* Add explicit definitions first. */
    attr = ((*node).attributes.next as *mut core::ffi::c_char)
        .offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    while core::ptr::addr_of_mut!((*attr).entry) != core::ptr::addr_of_mut!((*node).attributes) {
        if ((!(*attr).prefix.is_null()
            && wcscmp((*attr).prefix as *const WCHAR, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0)
            || wcscmp((*attr).qname as *const WCHAR, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0)
        {
            node_get_text(attr, &mut text);
            uri = xmlchar_from_wchar(text as *const WCHAR);
            prefix = if wcscmp((*attr).qname as *const WCHAR, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) != 0 {
                xmlchar_from_wchar((*attr).name as *const WCHAR)
            } else {
                core::ptr::null_mut()
            };

            xmlNewNs(xmlnode, uri, prefix);

            SysFreeString(text);
            free(prefix as *mut core::ffi::c_void);
            free(uri as *mut core::ffi::c_void);
        }
        attr = ((*attr).entry.next as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    }

    attr = ((*node).attributes.next as *mut core::ffi::c_char)
        .offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    while core::ptr::addr_of_mut!((*attr).entry) != core::ptr::addr_of_mut!((*node).attributes) {
        if ((!(*attr).prefix.is_null()
            && wcscmp((*attr).prefix as *const WCHAR, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0)
            || wcscmp((*attr).qname as *const WCHAR, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0)
        {
            attr = ((*attr).entry.next as *mut core::ffi::c_char)
                .offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
            continue;
        }

        node_get_text(attr, &mut text);

        name = xmlchar_from_wchar((*attr).name as *const WCHAR);
        value = xmlchar_from_wchar(text as *const WCHAR);

        ns = xmlnode_get_ns(xmlnode, attr, xmlnode);
        xmlattr = xmlNewProp(xmlnode, name, value);
        (*xmlattr)._private2 = attr as *mut core::ffi::c_void;
        xmlSetNs(xmlattr as xmlNodePtr, ns);

        if (*context).node == attr {
            *(*context).xmlnode = xmlattr as xmlNodePtr;
        }

        SysFreeString(text);
        free(value as *mut core::ffi::c_void);
        free(name as *mut core::ffi::c_void);

        attr = ((*attr).entry.next as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    }

    xmlnode
}

unsafe extern "C" fn create_xmldtd_from_domnode(node: *mut domnode) -> xmlDtdPtr {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut(),
        count: 0,
        capacity: 0,
        _status: 0,
        status: core::ptr::null_mut(),
    };
    let mut dtd: xmlDtdPtr = core::ptr::null_mut();
    let mut doc: xmlDocPtr;
    let mut str: BSTR = core::mem::zeroed();

    string_buffer_init(core::ptr::addr_of_mut!(buffer));

    string_append(core::ptr::addr_of_mut!(buffer), RUSTCONV_WSTR_00B6499F78A1.as_ptr(), 21);
    string_append(core::ptr::addr_of_mut!(buffer), (*node).data, SysStringLen((*node).data));
    string_append(core::ptr::addr_of_mut!(buffer), RUSTCONV_WSTR_07676518D90A.as_ptr(), 4);
    string_to_bstr(core::ptr::addr_of_mut!(buffer), core::ptr::addr_of_mut!(str));

    doc = xmlParseMemory(str as *const i8, (SysStringByteLen(str)) as i32);
    SysFreeString(str);

    dtd = xmlGetIntSubset(doc);
    if !dtd.is_null() {
        dtd = xmlCopyDtd(dtd);
    }
    xmlFreeDoc(doc);

    return dtd;
}

unsafe extern "C" fn create_xmlnode_from_domnode(
    context: *mut xmldoc_context,
    node: *mut domnode,
) -> xmlNodePtr {
    let mut xmlnode: xmlNodePtr = core::ptr::null_mut();
    let mut old_tree: xmlNodePtr;
    let mut name: *mut xmlChar;
    let mut data: *mut xmlChar;
    let mut n: *mut domnode;
    let mut dtd: xmlDtdPtr;

    name = if !(*node).name.is_null() {
        xmlchar_from_wchar((*node).name as *const WCHAR)
    } else {
        core::ptr::null_mut()
    };
    data = if !(*node).data.is_null() {
        xmlchar_from_wchar((*node).data as *const WCHAR)
    } else {
        core::ptr::null_mut()
    };

    match (*node).type_ as core::ffi::c_uint {
        NODE_ELEMENT => {
            xmlnode = create_xmlnode_element(context, node);
        }
        NODE_COMMENT => {
            xmlnode = xmlNewDocComment((*context).xmldoc, data);
            xmlAddChild((*context).tree, xmlnode);
        }
        NODE_TEXT => {
            xmlnode = xmlNewDocText((*context).xmldoc, data);
            xmlAddChild((*context).tree, xmlnode);
        }
        NODE_PROCESSING_INSTRUCTION => {
            xmlnode = xmlNewDocPI((*context).xmldoc, name, data);
            xmlAddChild((*context).tree, xmlnode);
        }
        NODE_CDATA_SECTION => {
            xmlnode = xmlNewCDataBlock(
                (*context).xmldoc,
                data,
                xmlStrlen(data),
            );
            xmlAddChild((*context).tree, xmlnode);
        }
        NODE_DOCUMENT_TYPE => {
            dtd = create_xmldtd_from_domnode(node);
            (*(*context).xmldoc).intSubset = dtd as *mut _xmlDtd;
        }
        _ => {
            WINE_FIXME!("Not supported for node type %d.\n", (*node).type_ as core::ffi::c_uint);
        }
    }

    free(name as *mut core::ffi::c_void);
    free(data as *mut core::ffi::c_void);

    if xmlnode.is_null() {
        return core::ptr::null_mut();
    }

    (*xmlnode)._private2 = node as *mut core::ffi::c_void;

    if (*context).node == node {
        *(*context).xmlnode = xmlnode;
    }

    old_tree = (*context).tree;
    if (*node).type_ as core::ffi::c_uint == NODE_ELEMENT as core::ffi::c_uint {
        (*context).tree = xmlnode;
    }

    n = ((*node).children.next as *mut core::ffi::c_char)
        .offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    while &raw mut (*n).entry != &raw mut (*node).children {
        create_xmlnode_from_domnode(context, n);
        n = ((*n).entry.next as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    }
    (*context).tree = old_tree;

    xmlnode
}
#[no_mangle]
pub unsafe extern "C" fn create_xmldoc_from_domdoc(
    node: *mut domnode,
    xmlnode: *mut xmlNodePtr,
) -> xmlDocPtr {
    let mut context: xmldoc_context = xmldoc_context {
        xmldoc: core::ptr::null_mut::<xmlDoc>(),
        node: core::ptr::null_mut::<domnode>(),
        xmlnode: core::ptr::null_mut::<xmlNodePtr>(),
        tree: core::ptr::null_mut::<xmlNode>(),
    };
    let mut n: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut doc: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut xmldoc: xmlDocPtr = core::ptr::null_mut::<xmlDoc>();

    *xmlnode = core::ptr::null_mut::<xmlNode>();

    doc = node_get_doc(node);
    xmldoc = xmlNewDoc(core::ptr::null::<xmlChar>());
    (*xmldoc)._private2 = doc as *mut core::ffi::c_void;

    context.xmldoc = xmldoc;
    context.node = node;
    context.xmlnode = xmlnode;

    if node == doc {
        *context.xmlnode = xmldoc as xmlNodePtr;
    }

    context.tree = xmldoc as xmlNodePtr;
    n = ((*doc).children.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(domnode, entry) as isize),
    ) as *mut domnode;
    while core::ptr::addr_of_mut!((*n).entry) != core::ptr::addr_of_mut!((*doc).children) {
        create_xmlnode_from_domnode(core::ptr::addr_of_mut!(context), n);
        n = ((*n).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(domnode, entry) as isize),
        ) as *mut domnode;
    }

    xmldoc
}
#[no_mangle]
pub unsafe extern "C" fn node_save(doc: *mut domnode, stream: *mut ISequentialStream) -> HRESULT {
    let mut context: node_dump_context = core::mem::zeroed();
    let mut child: *mut domnode;
    let mut attr: *mut domnode = core::ptr::null_mut();
    let mut node: *mut domnode;
    let mut encoding: *const u16 = core::ptr::null();
    let mut codepage: UINT;

    ASSERT!((*doc).type_ == NODE_DOCUMENT);

    /* Get desired encoding from declaration. */
    child = domnode_get_first_child(doc);
    if !child.is_null() {
        if (*child).type_ == NODE_PROCESSING_INSTRUCTION && wcscmp((*child).name, RUSTCONV_WSTR_415A7A584334.as_ptr()) == 0 {
            if domnode_get_attribute(child, RUSTCONV_WSTR_0015D8943C43.as_ptr(), &mut attr) == S_OK {
                node = domnode_get_first_child(attr);
                if !node.is_null() {
                    encoding = (*node).data;
                }
            }
        }
    }

    if encoding.is_null() {
        encoding = RUSTCONV_WSTR_5D7C3C9CA61E.as_ptr();
    }

    codepage = get_codepage_for_encoding(encoding);
    if codepage == 0 {
        return E_FAIL;
    }

    node_dump_context_init(&mut context, codepage, stream);

    /* UTF-16 BE BOM */
    if codepage == !0 {
        node_dump_append(&mut context, RUSTCONV_WSTR_0B856F2A1EA6.as_ptr(), 1);
    }

    let head = core::ptr::addr_of_mut!((*doc).children);
    node = CONTAINING_RECORD!((*head).next, domnode, entry);
    while core::ptr::addr_of_mut!((*node).entry) != head {
        node_dump(node, &mut context);
        node_dump_append(&mut context, RUSTCONV_WSTR_80E09B2F645F.as_ptr(), 2);
        node = CONTAINING_RECORD!((*node).entry.next, domnode, entry);
    }

    node_dump_context_cleanup(&mut context)
}

unsafe extern "C" fn create_xpath_query_for_tagname(name: BSTR, query: *mut BSTR) -> HRESULT {
    let mut buffer: string_buffer = core::mem::zeroed();
    let mut p: *const WCHAR;
    let mut end: *const WCHAR;

    *query = core::ptr::null_mut();

    string_buffer_init(core::ptr::addr_of_mut!(buffer));

    if *name == 0 {
        string_append(core::ptr::addr_of_mut!(buffer), RUSTCONV_WSTR_12961A6B30EB.as_ptr(), 19);
        return string_to_bstr(core::ptr::addr_of_mut!(buffer), query);
    }

    string_append(core::ptr::addr_of_mut!(buffer), RUSTCONV_WSTR_CF36B8167E00.as_ptr(), 12);

    p = name as *const WCHAR;
    while !p.is_null() && *p != 0 {
        match *p as u32 {
            0x2F | 0x2A => {
                string_append(core::ptr::addr_of_mut!(buffer), p, 1);
                p = p.add(1);
            }
            _ => {
                string_append(core::ptr::addr_of_mut!(buffer), RUSTCONV_WSTR_277B3F29D487.as_ptr(), 16);
                end = p;
                while *end != 0 && *end != b'/' as WCHAR {
                    end = end.add(1);
                }
                string_append(core::ptr::addr_of_mut!(buffer), p, end.offset_from(p) as UINT);
                p = end;
                string_append(core::ptr::addr_of_mut!(buffer), RUSTCONV_WSTR_C3C12F481566.as_ptr(), 2);
            }
        }
    }

    string_to_bstr(core::ptr::addr_of_mut!(buffer), query)
}
#[no_mangle]
pub unsafe extern "C" fn node_get_elements_by_tagname(
    node: *mut domnode,
    name: BSTR,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut query: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT;

    if name.is_null() || list.is_null() {
        return E_INVALIDARG;
    }

    hr = create_xpath_query_for_tagname(name, &mut query);
    if ((hr) >= 0) {
        hr = create_selection(node, query, true, list);
    }
    SysFreeString(query);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn node_get_data_type(node: *const domnode) -> XDR_DT {
    let mut doc: *mut domnode = (*node).owner;
    let mut attr: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut schema: *mut IXMLDOMSchemaCollection2 = core::ptr::null_mut::<IXMLDOMSchemaCollection2>();
    let mut dt: XDR_DT = DT_INVALID;
    let mut hr: HRESULT;
    let mut value: BSTR = core::mem::zeroed();

    if (*node).type_ != NODE_ELEMENT {
        return dt;
    }

    if is_same_uri(node, RUSTCONV_WSTR_1D456FA9468B.as_ptr()) != false {
        dt = bstr_to_dt((*node).name, -1);
    } else {
        domnode_get_qualified_attribute(node, RUSTCONV_WSTR_D886B71B0E44.as_ptr(), RUSTCONV_WSTR_1D456FA9468B.as_ptr(), &mut attr);
        if !attr.is_null() {
            hr = node_get_text(attr, &mut value);
            if hr < 0 {
                return dt;
            }

            dt = bstr_to_dt(value, -1);
            SysFreeString(value);
        } else {
            schema = (*(*doc).__bindgen_anon_1.properties).schemaCache;
            if !schema.is_null() {
                dt = SchemaCache_get_node_dt(schema, (*node).name, (*node).uri);
            }
        }
    }

    return dt;
}
#[no_mangle]
pub unsafe extern "C" fn create_attribute_node(
    name: *const WCHAR,
    uri: *const WCHAR,
    owner: *mut domnode,
    ret: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut attr: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ret = core::ptr::null_mut();

    hr = domnode_create(
        NODE_ATTRIBUTE,
        name,
        wcslen(name as *const WCHAR) as i32,
        uri,
        wcslen(uri as *const WCHAR) as i32,
        owner,
        &mut attr,
    );
    if hr < 0 {
        return hr;
    }

    create_node(attr, ret)
}

unsafe extern "C" fn return_validation_error(
    ctxt: *mut validation_context,
    err: *mut *mut IXMLDOMParseError,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut i: size_t = 0;
    while i < (*ctxt).id.count {
        SysFreeString((*(*ctxt).id.values.offset(i as isize)));
        i = i.wrapping_add(1);
    }
    free((*ctxt).id.values as *mut ::core::ffi::c_void);
    memset(
        &raw mut (*ctxt).id as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<validation_context__bindgen_ty_1>() as size_t,
    );

    let mut i_0: size_t = 0;
    while i_0 < (*ctxt).idref.count {
        SysFreeString((*(*ctxt).idref.refs.offset(i_0 as isize)).value);
        i_0 = i_0.wrapping_add(1);
    }
    free((*ctxt).idref.refs as *mut ::core::ffi::c_void);
    memset(
        &raw mut (*ctxt).idref as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<validation_context__bindgen_ty_2>() as size_t,
    );

    if !err.is_null() {
        hr = create_parse_error((*ctxt).code, ::core::ptr::null_mut::<OLECHAR>(), err);
        if hr < 0 {
            return hr;
        }
    }

    return S_FALSE;
}

unsafe extern "C" fn node_validate_root(
    ctxt: *mut validation_context,
    node: *mut domnode,
) -> bool {
    let mut dtd: *mut domnode = core::ptr::null_mut();
    let mut root: *mut domnode = core::ptr::null_mut();

    if (*node).type_ != NODE_DOCUMENT {
        return true;
    }

    // Check for root element presence. Tree manipulation should ensure that there is only
    // one top level element.
    root = domnode_get_root_element(node);
    if root.is_null() {
        (*ctxt).code = (E_XML_NOTWF) as i32;
        return false;
    }

    dtd = domnode_get_dtd(node);
    if !dtd.is_null() {
        if wcscmp((*dtd).qname as *const u16, (*root).qname as *const u16) != 0 {
            (*ctxt).code = (E_DOM_ROOT_NAME_MISMATCH) as i32;
            return false;
        }
    }

    true
}

unsafe extern "C" fn node_dtd_validate_attribute(
    mut ctxt: *mut validation_context,
    mut dtd: *mut dtd,
    mut attr: *mut domnode,
) -> bool {
    let mut elem: *mut domnode = (*attr).parent;
    let mut decl: *mut attlist_attr = core::ptr::null_mut::<attlist_attr>();

    /* Detached attribute node */
    if elem.is_null() {
        return true;
    }

    decl = parser_dtd_get_attr_decl(dtd, attr);
    if decl.is_null() {
        (*ctxt).code = (E_DOM_ATTRIBUTE_NOT_DEFINED) as i32;
        return false;
    }

    return parser_dtd_validate_attribute_value(ctxt, dtd, decl, attr);
}

unsafe extern "C" fn node_dtd_validate_single_node(
    ctxt: *mut validation_context,
    dtd: *mut dtd,
    node: *mut domnode,
) -> bool {
    let mut elem_decl: *mut element_decl = core::ptr::null_mut();

    if (*node).type_ == NODE_ATTRIBUTE {
        return node_dtd_validate_attribute(ctxt, dtd, node);
    }

    if (*node).type_ != NODE_ELEMENT {
        return true;
    }

    elem_decl = parser_dtd_get_element_decl(dtd, (*node).qname) as *mut element_decl;
    if elem_decl.is_null() {
        (*ctxt).code = (E_DOM_ELEMENT_UNDECLARED) as i32;
        return false;
    }

    return parser_dtd_validate_element_content(ctxt, dtd, elem_decl, node);
}

unsafe extern "C" fn node_dtd_validate_node(
    ctxt: *mut validation_context,
    dtd: *mut dtd,
    node: *mut domnode,
) -> bool {
    let mut attr: *mut domnode;
    let mut root: *mut domnode;
    let mut child: *mut domnode;
    let mut ret: bool = true;
    let mut node = node;

    root = node;
    while ret {
        ret &= node_dtd_validate_single_node(ctxt, dtd, node);

        if (*node).type_ == NODE_ELEMENT {
            attr = domnode_get_first_attribute(node);

            while !attr.is_null() && ret {
                ret &= node_dtd_validate_attribute(ctxt, dtd, attr);
                attr = domnode_get_next_attribute_sibling(attr);
            }

            if ret {
                ret &= parser_dtd_check_required_attributes(ctxt, dtd, node);
            }

            child = domnode_get_first_child(node);
            if !child.is_null() {
                node = child;
                continue;
            }
        }

        loop {
            if node == root {
                return ret;
            }
            if (!(domnode_get_next_sibling(node)).is_null()) {
                break;
            }
            node = (*node).parent;
        }

        node = domnode_get_next_sibling(node);
    }

    ret
}
#[no_mangle]
pub unsafe extern "C" fn node_validate(
    doc: *mut domnode,
    node_obj: *mut IXMLDOMNode,
    err: *mut *mut IXMLDOMParseError,
) -> HRESULT {
    let mut ctxt: validation_context = validation_context {
        code: 0 as LONG,
        id: validation_context__bindgen_ty_1 { values: core::ptr::null_mut::<BSTR>(),
            count: 0,
            capacity: 0,
        },
        idref: validation_context__bindgen_ty_2 { refs: core::ptr::null_mut(),
            count: 0,
            capacity: 0,
        },
    };
    let mut node: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut root: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut dtd: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut schema: *mut IXMLDOMSchemaCollection2 = core::ptr::null_mut::<IXMLDOMSchemaCollection2>();
    let mut hr: HRESULT = S_OK;
    let mut validated: core::ffi::c_int = 0;
    let mut xmldoc: xmlDocPtr = core::ptr::null_mut::<xmlDoc>();
    let mut xmlnode: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    if !node_obj.is_null() {
        node = get_node_obj(node_obj as *mut core::ffi::c_void);
        if node.is_null() {
            return E_FAIL;
        }
        if (*node).owner != doc && node != doc {
            return_validation_error(&raw mut ctxt, err);
            return E_FAIL;
        }
        match (*node).type_ as core::ffi::c_uint {
            NODE_DOCUMENT | NODE_DOCUMENT_TYPE | NODE_DOCUMENT_FRAGMENT => {
                ctxt.code = E_DOM_INVALIDTYPE as core::ffi::c_uint as LONG;
                return return_validation_error(&raw mut ctxt, err);
            }
            _ => {}
        }
    } else {
        node = doc;
    }
    if (*node).type_ as core::ffi::c_uint == NODE_DOCUMENT as core::ffi::c_uint {
        if !node_validate_root(&raw mut ctxt, node) {
            return return_validation_error(&raw mut ctxt, err);
        }
    }
    dtd = domnode_get_dtd(node_get_doc(node));
    if !dtd.is_null() {
        if (*node).type_ as core::ffi::c_uint == NODE_DOCUMENT as core::ffi::c_uint {
            root = domnode_get_root_element(node);
        } else {
            root = node;
            if (*node).parent != node_get_doc(node) {
                parser_dtd_collect_ids(&raw mut ctxt, (*dtd).__bindgen_anon_1.dtd as *mut dtd, node);
            }
        }
        if !node_dtd_validate_node(&raw mut ctxt, (*dtd).__bindgen_anon_1.dtd as *mut dtd, root) {
            return return_validation_error(&raw mut ctxt, err);
        }
        validated += 1;
    }
    if !parser_dtd_validate_references(&raw mut ctxt) {
        return return_validation_error(&raw mut ctxt, err);
    }
    schema = (*(*doc).__bindgen_anon_1.properties).schemaCache;
    if hr == S_OK && !schema.is_null() {
        xmldoc = create_xmldoc_from_domdoc(node, &raw mut xmlnode);
        hr = SchemaCache_validate_tree(schema, xmlnode);
        if hr >= 0 {
            validated += 1;
            if hr == S_OK {
            } else {
                WARN!("schema validation failed\n");
                ctxt.code = (E_XML_INVALID) as i32;
            }
        } else {
            hr = S_OK;
        }
        xmlFreeDoc(xmldoc);
    }
    if validated == 0 {
        WARN!("no DTD or schema found\n");
        ctxt.code = (E_XML_NODTD) as i32;
        hr = S_FALSE;
    }
    return_validation_error(&raw mut ctxt, err);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn node_move_children(dest: *mut domnode, src: *mut domnode) {
    let mut child: *mut domnode;
    let mut next: *mut domnode;
    node_unlink_children(dest);
    child = (*src).children.next.cast::<u8>().sub(core::mem::offset_of!(domnode, entry)).cast::<domnode>();
    next = (*child).entry.next.cast::<u8>().sub(core::mem::offset_of!(domnode, entry)).cast::<domnode>();
    while core::ptr::addr_of_mut!((*child).entry) != core::ptr::addr_of_mut!((*src).children) {
        domnode_append_child(dest, child);
        child = next;
        next = (*child).entry.next.cast::<u8>().sub(core::mem::offset_of!(domnode, entry)).cast::<domnode>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn node_split_text(node: *mut domnode, offset: LONG, out: *mut *mut IXMLDOMText) -> HRESULT {
    let mut child: *mut domnode = core::ptr::null_mut();
    let mut length: ULONG;
    let mut hr: HRESULT;
    let mut head: BSTR;

    if out.is_null() || offset < 0 {
        return E_INVALIDARG;
    }

    *out = core::ptr::null_mut();

    length = SysStringLen((*node).data) as ULONG;
    if offset as ULONG > length {
        return E_INVALIDARG;
    }
    if offset as ULONG == length {
        return S_FALSE;
    }

    hr = domnode_create(
        (*node).type_,
        core::ptr::null::<WCHAR>(),
        0,
        core::ptr::null::<WCHAR>(),
        0,
        (*node).owner,
        &raw mut child,
    );
    if hr < 0 {
        return hr;
    }

    if offset != 0 {
        (*child).data = SysAllocStringLen(
            (*node).data.offset(offset as isize) as *const OLECHAR,
            (length as UINT).wrapping_sub(offset as UINT),
        );
        head = SysAllocStringLen((*node).data as *const OLECHAR, offset as UINT);
        SysFreeString((*node).data);
        (*node).data = head;
    } else {
        (*child).data = (*node).data;
        (*node).data = core::ptr::null_mut();
    }

    if !(*node).parent.is_null() {
        domnode_insert_domnode((*node).parent, child, domnode_get_next_sibling(node));
    }

    hr = create_node(child, out as *mut *mut IXMLDOMNode);
    if hr < 0 {
        domnode_unlink_child(child);
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn node_delete_data(node: *mut domnode, offset: LONG, count: LONG) -> HRESULT {
    let mut length: ULONG = SysStringLen((*node).data) as ULONG;
    let mut str: BSTR = core::ptr::null_mut();

    if offset < 0 || count < 0 || offset as ULONG > length {
        return E_INVALIDARG;
    }

    if length == 0 || count == 0 {
        return S_OK;
    }

    if offset == 0 {
        if (count as ULONG) < length {
            str = SysAllocStringLen(
                (*node).data.offset(count as isize) as *const OLECHAR,
                (length as UINT).wrapping_sub(count as UINT),
            );
            if str.is_null() {
                return E_OUTOFMEMORY;
            }
        }
    } else {
        if (offset + count) as ULONG >= length {
            str = SysAllocStringLen((*node).data as *const OLECHAR, offset as UINT);
            if str.is_null() {
                return E_OUTOFMEMORY;
            }
        } else {
            str = SysAllocStringLen(
                core::ptr::null::<OLECHAR>(),
                (length as UINT).wrapping_sub(count as UINT),
            );
            if str.is_null() {
                return E_OUTOFMEMORY;
            }
            memcpy(
                str as *mut core::ffi::c_void,
                (*node).data as *const core::ffi::c_void,
                (offset as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            memcpy(
                str.offset(offset as isize) as *mut core::ffi::c_void,
                (*node).data.offset(offset as isize).offset(count as isize) as *const core::ffi::c_void,
                ((length.wrapping_sub(count as ULONG).wrapping_sub(offset as ULONG)) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            *str.offset(length.wrapping_sub(count as ULONG) as isize) = 0;
        }
    }

    SysFreeString((*node).data);
    (*node).data = str;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn node_substring_data(node: *mut domnode, offset: LONG, count: LONG, p: *mut BSTR) -> HRESULT {
    let length: LONG = SysStringLen((*node).data) as LONG;

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut::<OLECHAR>();

    if offset < 0 || count < 0 {
        return E_INVALIDARG;
    }

    if count == 0 || offset >= length {
        return S_FALSE;
    }

    if offset + count > length {
        *p = SysAllocString((*node).data.offset(offset as isize) as *const OLECHAR);
    } else {
        *p = SysAllocStringLen(
            (*node).data.offset(offset as isize) as *const OLECHAR,
            count as UINT,
        );
    }

    return if !(*p).is_null() { S_OK } else { E_OUTOFMEMORY };
}
#[no_mangle]
pub unsafe extern "C" fn node_insert_data(node: *mut domnode, offset: LONG, data: BSTR) -> HRESULT {
    let length: LONG = SysStringLen((*node).data) as LONG;
    let data_length: LONG = SysStringLen(data) as LONG;
    let mut str: BSTR;

    if data_length == 0 {
        return S_OK;
    }

    if offset < 0 || length < offset {
        return E_INVALIDARG;
    }

    str = SysAllocStringLen(core::ptr::null::<OLECHAR>(), (length + data_length) as UINT);
    if str.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        str as *mut core::ffi::c_void,
        (*node).data as *const core::ffi::c_void,
        (offset as usize) * core::mem::size_of::<WCHAR>(),
    );
    memcpy(
        str.offset(offset as isize) as *mut core::ffi::c_void,
        data as *const core::ffi::c_void,
        (data_length as usize) * core::mem::size_of::<WCHAR>(),
    );
    memcpy(
        str.offset(offset as isize).offset(data_length as isize) as *mut core::ffi::c_void,
        (*node).data.offset(offset as isize) as *const core::ffi::c_void,
        ((length - offset) as usize) * core::mem::size_of::<WCHAR>(),
    );
    *str.offset((length + data_length) as isize) = 0;

    SysFreeString((*node).data);
    (*node).data = str;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn node_replace_data(node: *mut domnode, offset: LONG, count: LONG, data: BSTR) -> HRESULT {
    let mut hr: HRESULT;

    hr = node_delete_data(node, offset, count);
    if hr < 0 {
        return hr;
    }

    return node_insert_data(node, offset, data);
}
#[no_mangle]
pub unsafe extern "C" fn node_get_data_length(node: *mut domnode, length: *mut LONG) -> HRESULT {
    if length.is_null() {
        return E_INVALIDARG;
    }

    *length = SysStringLen((*node).data) as LONG;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn xpath_translate_function(
    to: *const WCHAR,
    from: *const WCHAR,
    str: *const WCHAR,
) -> *mut WCHAR {
    let mut buffer: string_buffer = string_buffer {
        data: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        capacity: 0,
        _status: 0,
        status: core::ptr::null_mut::<HRESULT>(),
    };
    let mut point: *const WCHAR;
    let mut cptr: *const WCHAR;
    let mut offset: i32;
    let mut max: i32;
    let mut ch: i32;

    string_buffer_init(&mut buffer);

    max = wcslen(to as *const wchar_t) as i32;
    cptr = str;
    loop {
        ch = *cptr as i32;
        if ch == 0 {
            break;
        }
        point = wcschr(from as *const wchar_t, *cptr);
        offset = if !point.is_null() {
            point.offset_from(from) as i32
        } else {
            -(1) as i32
        };

        if offset >= 0 {
            if offset < max {
                string_append(&mut buffer, to.offset(offset as isize), 1 as UINT);
            }
        } else {
            string_append(&mut buffer, cptr, 1 as UINT);
        }

        cptr = cptr.offset(1);
    }

    string_append(&mut buffer, RUSTCONV_WSTR_96A296D224F2.as_ptr(), 1 as UINT);

    if buffer._status != S_OK {
        string_buffer_cleanup(&mut buffer);
    }

    buffer.data
}

// COM vtable tables — generated from node.c by vtbl_gen.py
/// node.c:213 `static const ISupportErrorInfoVtbl SupportErrorInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static SupportErrorInfoVtbl: ISupportErrorInfoVtbl = ISupportErrorInfoVtbl {
    QueryInterface: Some(SupportErrorInfo_QueryInterface),
    AddRef: Some(SupportErrorInfo_AddRef),
    Release: Some(SupportErrorInfo_Release),
    InterfaceSupportsErrorInfo: Some(SupportErrorInfo_InterfaceSupportsErrorInfo),
};

/// node.c:3034 `static const IActiveScriptSiteVtbl msxsl_script_site_vtbl`  (slot order: rust:types_amd64.rs)
pub static msxsl_script_site_vtbl: IActiveScriptSiteVtbl = IActiveScriptSiteVtbl {
    QueryInterface: Some(msxsl_script_site_QueryInterface),
    AddRef: Some(msxsl_script_site_AddRef),
    Release: Some(msxsl_script_site_Release),
    GetLCID: Some(msxsl_script_site_GetLCID),
    GetItemInfo: Some(msxsl_script_site_GetItemInfo),
    GetDocVersionString: Some(msxsl_script_site_GetDocVersionString),
    OnScriptTerminate: Some(msxsl_script_site_OnScriptTerminate),
    OnStateChange: Some(msxsl_script_site_OnStateChange),
    OnScriptError: Some(msxsl_script_site_OnScriptError),
    OnEnterScript: Some(msxsl_script_site_OnEnterScript),
    OnLeaveScript: Some(msxsl_script_site_OnLeaveScript),
};

/// node.c:3079 `static const IServiceProviderVtbl msxsl_script_site_servprov_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static msxsl_script_site_servprov_vtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(msxsl_script_site_servprov_QueryInterface),
    AddRef: Some(msxsl_script_site_servprov_AddRef),
    Release: Some(msxsl_script_site_servprov_Release),
    QueryService: Some(msxsl_script_site_servprov_QueryService),
};

/// node.c:4117 `static const ISAXContentHandlerVtbl parse_content_handler_vtbl`  (slot order: rust:types_amd64.rs)
pub static parse_content_handler_vtbl: ISAXContentHandlerVtbl = ISAXContentHandlerVtbl {
    QueryInterface: Some(parse_content_handler_QueryInterface),
    AddRef: Some(parse_content_handler_AddRef),
    Release: Some(parse_content_handler_Release),
    putDocumentLocator: Some(parse_content_handler_putDocumentLocator),
    startDocument: Some(parse_content_handler_startDocument),
    endDocument: Some(parse_content_handler_endDocument),
    startPrefixMapping: Some(parse_content_handler_startPrefixMapping),
    endPrefixMapping: Some(parse_content_handler_endPrefixMapping),
    startElement: Some(parse_content_handler_startElement),
    endElement: Some(parse_content_handler_endElement),
    characters: Some(parse_content_handler_characters),
    ignorableWhitespace: Some(parse_content_handler_ignorableWhitespace),
    processingInstruction: Some(parse_content_handler_processingInstruction),
    skippedEntity: Some(parse_content_handler_skippedEntity),
};

/// node.c:4221 `static const ISAXDTDHandlerVtbl parse_dtd_handler_vtbl`  (slot order: rust:types_amd64.rs)
pub static parse_dtd_handler_vtbl: ISAXDTDHandlerVtbl = ISAXDTDHandlerVtbl {
    QueryInterface: Some(parse_dtd_handler_QueryInterface),
    AddRef: Some(parse_dtd_handler_AddRef),
    Release: Some(parse_dtd_handler_Release),
    notationDecl: Some(parse_dtd_handler_notationDecl),
    unparsedEntityDecl: Some(parse_dtd_handler_unparsedEntityDecl),
};

/// node.c:4290 `static const ISAXDeclHandlerVtbl parse_decl_handler_vtbl`  (slot order: rust:types_amd64.rs)
pub static parse_decl_handler_vtbl: ISAXDeclHandlerVtbl = ISAXDeclHandlerVtbl {
    QueryInterface: Some(parse_decl_handler_QueryInterface),
    AddRef: Some(parse_decl_handler_AddRef),
    Release: Some(parse_decl_handler_Release),
    elementDecl: Some(parse_decl_handler_elementDecl),
    attributeDecl: Some(parse_decl_handler_attributeDecl),
    internalEntityDecl: Some(parse_decl_handler_internalEntityDecl),
    externalEntityDecl: Some(parse_decl_handler_externalEntityDecl),
};

/// node.c:4387 `static const ISAXExtensionHandlerVtbl parse_extension_handler_vtbl`  (slot order: rust:types_amd64.rs)
pub static parse_extension_handler_vtbl: ISAXExtensionHandlerVtbl = ISAXExtensionHandlerVtbl {
    QueryInterface: Some(parse_extension_handler_QueryInterface),
    AddRef: Some(parse_extension_handler_AddRef),
    Release: Some(parse_extension_handler_Release),
    xmldecl: Some(parse_extension_handler_xmldecl),
    dtd: Some(parse_extension_handler_dtd),
    startEmptyElement: Some(parse_extension_handler_startEmptyElement),
    endEmptyElement: Some(parse_extension_handler_endEmptyElement),
};

/// node.c:4488 `static const ISAXLexicalHandlerVtbl parse_lexical_handler_vtbl`  (slot order: rust:types_amd64.rs)
pub static parse_lexical_handler_vtbl: ISAXLexicalHandlerVtbl = ISAXLexicalHandlerVtbl {
    QueryInterface: Some(parse_lexical_handler_QueryInterface),
    AddRef: Some(parse_lexical_handler_AddRef),
    Release: Some(parse_lexical_handler_Release),
    startDTD: Some(parse_lexical_handler_startDTD),
    endDTD: Some(parse_lexical_handler_endDTD),
    startEntity: Some(parse_lexical_handler_startEntity),
    endEntity: Some(parse_lexical_handler_endEntity),
    startCDATA: Some(parse_lexical_handler_startCDATA),
    endCDATA: Some(parse_lexical_handler_endCDATA),
    comment: Some(parse_lexical_handler_comment),
};
