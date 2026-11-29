use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::get_typeinfo;
use crate::msxml3::dispex::init_dispex;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut emptyW: [WCHAR; 1] = [0 as ::core::ffi::c_int as WCHAR];

static mut spaceW: [WCHAR; 1] = [' ' as i32 as WCHAR];

static mut quotW: [WCHAR; 1] = ['"' as i32 as WCHAR];

static mut closetagW: [WCHAR; 3] = [
    '>' as i32 as WCHAR,
    '\r' as i32 as WCHAR,
    '\n' as i32 as WCHAR,
];

static mut crlfW: [WCHAR; 2] = ['\r' as i32 as WCHAR, '\n' as i32 as WCHAR];

static mut entityW: [WCHAR; 9] = [
    '<' as i32 as WCHAR,
    '!' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'Y' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
];

static mut publicW: [WCHAR; 7] = [
    'P' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    'B' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'I' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
];

static mut systemW: [WCHAR; 7] = [
    'S' as i32 as WCHAR,
    'Y' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
];

static mut iso_8859_1W: [WCHAR; 11] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut iso_8859_2W: [WCHAR; 11] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut iso_8859_3W: [WCHAR; 11] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '3' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut iso_8859_4W: [WCHAR; 11] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '4' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut iso_8859_5W: [WCHAR; 11] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut iso_8859_7W: [WCHAR; 11] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '7' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut iso_8859_9W: [WCHAR; 11] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut iso_8859_13W: [WCHAR; 12] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '3' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut iso_8859_15W: [WCHAR; 12] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut utf16W: [WCHAR; 7] = [
    'U' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'F' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '6' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut utf8W: [WCHAR; 6] = [
    'U' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'F' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windows_1250W: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windows_1251W: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windows_1252W: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windows_1253W: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '3' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windows_1254W: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '4' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windows_1255W: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windows_1256W: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '6' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windows_1257W: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '7' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut windows_1258W: [WCHAR; 13] = [
    'w' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut xml_encoding_map: [xml_encoding_data; 20] = unsafe {
    [
        xml_encoding_data {
            encoding: &raw const iso_8859_1W as *const WCHAR,
            enc: XmlEncoding_ISO_8859_1,
            cp: 28591 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const iso_8859_13W as *const WCHAR,
            enc: XmlEncoding_ISO_8859_13,
            cp: 28603 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const iso_8859_15W as *const WCHAR,
            enc: XmlEncoding_ISO_8859_15,
            cp: 28605 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const iso_8859_2W as *const WCHAR,
            enc: XmlEncoding_ISO_8859_2,
            cp: 28592 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const iso_8859_3W as *const WCHAR,
            enc: XmlEncoding_ISO_8859_3,
            cp: 28593 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const iso_8859_4W as *const WCHAR,
            enc: XmlEncoding_ISO_8859_4,
            cp: 28594 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const iso_8859_5W as *const WCHAR,
            enc: XmlEncoding_ISO_8859_5,
            cp: 28595 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const iso_8859_7W as *const WCHAR,
            enc: XmlEncoding_ISO_8859_7,
            cp: 28597 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const iso_8859_9W as *const WCHAR,
            enc: XmlEncoding_ISO_8859_9,
            cp: 28599 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const utf16W as *const WCHAR,
            enc: XmlEncoding_UTF16,
            cp: !(0 as ::core::ffi::c_int) as UINT,
        },
        xml_encoding_data {
            encoding: &raw const utf8W as *const WCHAR,
            enc: XmlEncoding_UTF8,
            cp: CP_UTF8 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const windows_1250W as *const WCHAR,
            enc: XmlEncoding_windows_1250,
            cp: 1250 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const windows_1251W as *const WCHAR,
            enc: XmlEncoding_windows_1251,
            cp: 1251 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const windows_1252W as *const WCHAR,
            enc: XmlEncoding_windows_1252,
            cp: 1252 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const windows_1253W as *const WCHAR,
            enc: XmlEncoding_windows_1253,
            cp: 1253 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const windows_1254W as *const WCHAR,
            enc: XmlEncoding_windows_1254,
            cp: 1254 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const windows_1255W as *const WCHAR,
            enc: XmlEncoding_windows_1255,
            cp: 1255 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const windows_1256W as *const WCHAR,
            enc: XmlEncoding_windows_1256,
            cp: 1256 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const windows_1257W as *const WCHAR,
            enc: XmlEncoding_windows_1257,
            cp: 1257 as UINT,
        },
        xml_encoding_data {
            encoding: &raw const windows_1258W as *const WCHAR,
            enc: XmlEncoding_windows_1258,
            cp: 1258 as UINT,
        },
    ]
};

static mut mxwriter_iface_tids: [tid_t; 2] = [IMXWriter_tid, NULL_tid];

static mut mxwriter_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IMXWriter_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const mxwriter_iface_tids as *const tid_t,
    }
};

static mut mxattrs_iface_tids: [tid_t; 2] = [IMXAttributes_tid, NULL_tid];

static mut mxattrs_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IMXAttributes_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const mxattrs_iface_tids as *const tid_t,
    }
};

pub type xml_encoding = i32;
pub const XmlEncoding_ISO_8859_1: i32 = 0;
pub const XmlEncoding_ISO_8859_13: i32 = 1;
pub const XmlEncoding_ISO_8859_15: i32 = 2;
pub const XmlEncoding_ISO_8859_2: i32 = 3;
pub const XmlEncoding_ISO_8859_3: i32 = 4;
pub const XmlEncoding_ISO_8859_4: i32 = 5;
pub const XmlEncoding_ISO_8859_5: i32 = 6;
pub const XmlEncoding_ISO_8859_7: i32 = 7;
pub const XmlEncoding_ISO_8859_9: i32 = 8;
pub const XmlEncoding_UTF16: i32 = 9;
pub const XmlEncoding_UTF8: i32 = 10;
pub const XmlEncoding_windows_1250: i32 = 11;
pub const XmlEncoding_windows_1251: i32 = 12;
pub const XmlEncoding_windows_1252: i32 = 13;
pub const XmlEncoding_windows_1253: i32 = 14;
pub const XmlEncoding_windows_1254: i32 = 15;
pub const XmlEncoding_windows_1255: i32 = 16;
pub const XmlEncoding_windows_1256: i32 = 17;
pub const XmlEncoding_windows_1257: i32 = 18;
pub const XmlEncoding_windows_1258: i32 = 19;
pub const XmlEncoding_Unknown: i32 = 20;

#[repr(C)]
pub struct xml_encoding_data {
    pub encoding: *const WCHAR,
    pub enc: xml_encoding,
    pub cp: UINT,
}

pub type mxwriter_prop = i32;
pub const MXWriter_BOM: i32 = 0;
pub const MXWriter_DisableEscaping: i32 = 1;
pub const MXWriter_Indent: i32 = 2;
pub const MXWriter_OmitXmlDecl: i32 = 3;
pub const MXWriter_Standalone: i32 = 4;
pub const MXWriter_LastProp: i32 = 5;

pub type escape_mode = i32;
pub const EscapeValue: i32 = 0;
pub const EscapeText: i32 = 1;

#[repr(C)]
pub struct encoded_buffer {
    pub entry: list,
    pub data: *mut i8,
    pub allocated: u32,
    pub written: u32,
}

#[repr(C)]
pub struct output_buffer {
    pub encoded: encoded_buffer,
    pub code_page: UINT,
    pub utf16_total: UINT,
    pub blocks: list,
}

#[repr(C)]
pub struct mxwriter {
    pub dispex: DispatchEx,
    pub IMXWriter_iface: IMXWriter,
    pub ISAXContentHandler_iface: ISAXContentHandler,
    pub ISAXLexicalHandler_iface: ISAXLexicalHandler,
    pub ISAXDeclHandler_iface: ISAXDeclHandler,
    pub ISAXDTDHandler_iface: ISAXDTDHandler,
    pub ISAXErrorHandler_iface: ISAXErrorHandler,
    pub IVBSAXDeclHandler_iface: IVBSAXDeclHandler,
    pub IVBSAXLexicalHandler_iface: IVBSAXLexicalHandler,
    pub IVBSAXContentHandler_iface: IVBSAXContentHandler,
    pub IVBSAXDTDHandler_iface: IVBSAXDTDHandler,
    pub IVBSAXErrorHandler_iface: IVBSAXErrorHandler,

    pub ref_: LONG,
    pub class_version: MSXML_VERSION,

    pub props: [VARIANT_BOOL; MXWriter_LastProp as usize],
    pub prop_changed: BOOL,
    pub cdata: BOOL,

    pub text: BOOL,
    pub newline: BOOL,
    pub indent: UINT,

    pub version: BSTR,

    pub encoding: BSTR,
    pub xml_enc: xml_encoding,

    pub element: BSTR,

    pub dest: *mut IStream,

    pub buffer: output_buffer,
}

#[repr(C)]
pub struct mxattribute {
    pub qname: BSTR,
    pub local: BSTR,
    pub uri: BSTR,
    pub type_: BSTR,
    pub value: BSTR,
}

#[repr(C)]
pub struct mxattributes {
    pub dispex: DispatchEx,
    pub IMXAttributes_iface: IMXAttributes,
    pub ISAXAttributes_iface: ISAXAttributes,
    pub IVBSAXAttributes_iface: IVBSAXAttributes,
    pub ref_: LONG,

    pub class_version: MSXML_VERSION,

    pub attr: *mut mxattribute,
    pub length: i32,
    pub allocated: i32,
}
unsafe extern "C" fn impl_from_IMXAttributes(iface: *mut IMXAttributes) -> *mut mxattributes {
    return CONTAINING_RECORD!(iface, mxattributes, IMXAttributes_iface) as *mut mxattributes;
}

unsafe extern "C" fn impl_from_ISAXAttributes(iface: *mut ISAXAttributes) -> *mut mxattributes {
    return ((iface as *mut u8).sub(core::mem::offset_of!(mxattributes, ISAXAttributes_iface))) as *mut mxattributes;
}

unsafe extern "C" fn impl_from_IVBSAXAttributes(iface: *mut IVBSAXAttributes) -> *mut mxattributes {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(mxattributes, IVBSAXAttributes_iface)) as *mut mxattributes;
}

unsafe extern "C" fn mxattributes_grow(This: *mut mxattributes) -> HRESULT {
    if (*This).length < (*This).allocated { return S_OK; }
    (*This).allocated *= 2;
    (*This).attr = realloc(
        (*This).attr as *mut core::ffi::c_void,
        ((*This).allocated as usize).wrapping_mul(core::mem::size_of::<mxattribute>()),
    ) as *mut mxattribute;
    return if !(*This).attr.is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "C" fn parse_encoding_name(encoding: *const WCHAR) -> xml_encoding {
    let mut min: core::ffi::c_int;
    let mut max: core::ffi::c_int;
    let mut n: core::ffi::c_int;
    let mut c: core::ffi::c_int;

    min = 0;
    max = ARRAY_SIZE!(xml_encoding_map) as core::ffi::c_int - 1;

    while min <= max {
        n = (min + max) / 2;

        c = lstrcmpiW(xml_encoding_map[n as usize].encoding, encoding);
        if c == 0 {
            return xml_encoding_map[n as usize].enc;
        }

        if c > 0 {
            max = n - 1;
        } else {
            min = n + 1;
        }
    }

    return XmlEncoding_Unknown;
}

unsafe extern "C" fn init_encoded_buffer(buffer: *mut encoded_buffer) -> HRESULT {
    let initial_len: ::core::ffi::c_int = 0x1000;
    (*buffer).data = malloc(initial_len as usize) as *mut ::core::ffi::c_char;
    if (*buffer).data.is_null() {
        return E_OUTOFMEMORY;
    }

    memset(
        (*buffer).data as *mut ::core::ffi::c_void,
        0,
        4,
    );
    (*buffer).allocated = initial_len as ::core::ffi::c_uint;
    (*buffer).written = 0;

    return S_OK;
}

unsafe extern "C" fn free_encoded_buffer(buffer: *mut encoded_buffer) {
    free((*buffer).data as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn get_code_page(encoding: xml_encoding, cp: *mut UINT) -> HRESULT {
    let mut data: *const xml_encoding_data = core::ptr::null::<xml_encoding_data>();
    if encoding as u32 == XmlEncoding_Unknown as u32 {
        FIXME!("unsupported encoding %d\n", encoding as u32);
        return E_NOTIMPL;
    }
    data = (core::ptr::addr_of!(xml_encoding_map) as *const xml_encoding_data).offset(encoding as isize)
        as *const xml_encoding_data;
    *cp = (*data).cp;
    return S_OK;
}

unsafe extern "C" fn init_output_buffer(
    mut encoding: xml_encoding,
    mut buffer: *mut output_buffer,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    hr = get_code_page(encoding, core::ptr::addr_of_mut!((*buffer).code_page));
    if hr != S_OK {
        return hr;
    }
    hr = init_encoded_buffer(core::ptr::addr_of_mut!((*buffer).encoded));
    if hr != S_OK {
        return hr;
    }
    list_init(core::ptr::addr_of_mut!((*buffer).blocks));
    (*buffer).utf16_total = 0;

    return S_OK;
}

unsafe extern "C" fn free_output_buffer(buffer: *mut output_buffer) {
    let mut cur: *mut encoded_buffer = core::ptr::null_mut();
    let mut cur2: *mut encoded_buffer = core::ptr::null_mut();
    free_encoded_buffer(core::ptr::addr_of_mut!((*buffer).encoded));
    cur = ((*buffer).blocks.next as *mut u8)
        .sub(core::mem::offset_of!(encoded_buffer, entry)) as *mut encoded_buffer;
    cur2 = ((*cur).entry.next as *mut u8)
        .sub(core::mem::offset_of!(encoded_buffer, entry)) as *mut encoded_buffer;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*buffer).blocks) {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free_encoded_buffer(cur);
        free(cur as *mut core::ffi::c_void);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut u8)
            .sub(core::mem::offset_of!(encoded_buffer, entry)) as *mut encoded_buffer;
    }
}

unsafe extern "C" fn write_output_buffer(
    mut writer: *mut mxwriter,
    mut data: *const WCHAR,
    mut len: ::core::ffi::c_int,
) -> HRESULT {
    let mut buffer: *mut output_buffer = &raw mut (*writer).buffer;
    let mut buff: *mut encoded_buffer = ::core::ptr::null_mut::<encoded_buffer>();
    let mut written: ULONG = 0;
    let mut src_len: ::core::ffi::c_int = 0;
    if len == 0 || *data == 0 {
        return S_OK;
    }
    src_len = if len == -(1 as ::core::ffi::c_int) {
        lstrlenW(data as LPCWSTR)
    } else {
        len
    };
    if !(*writer).dest.is_null() {
        buff = &raw mut (*buffer).encoded;
        if (*buffer).code_page == !(0 as ::core::ffi::c_int) as UINT {
            let mut avail: ::core::ffi::c_uint = (*buff).allocated.wrapping_sub((*buff).written);
            src_len = (src_len as ::core::ffi::c_ulonglong)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize as ::core::ffi::c_ulonglong)
                as ::core::ffi::c_int as ::core::ffi::c_int;
            written = (if avail < src_len as ::core::ffi::c_uint {
                avail
            } else {
                src_len as ::core::ffi::c_uint
            }) as ULONG;
            if avail != 0 {
                memcpy(
                    (*buff).data.offset((*buff).written as isize) as *mut ::core::ffi::c_void,
                    data as *const ::core::ffi::c_void,
                    written as usize,
                );
                data = data.offset(
                    (written as usize).wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                        as isize,
                );
                (*buff).written = (*buff).written.wrapping_add(written as ::core::ffi::c_uint);
                avail = avail.wrapping_sub(written as ::core::ffi::c_uint);
                src_len = (src_len as ULONG).wrapping_sub(written) as ::core::ffi::c_int
                    as ::core::ffi::c_int;
            }
            if avail == 0 {
                IStream_Write(
                    (*writer).dest,
                    (*buff).data as *const ::core::ffi::c_void,
                    (*buff).written as ULONG,
                    &raw mut written,
                );
                (*buff).written = 0 as ::core::ffi::c_uint;
                if src_len as ::core::ffi::c_uint >= (*buff).allocated {
                    IStream_Write(
                        (*writer).dest,
                        data as *const ::core::ffi::c_void,
                        src_len as ULONG,
                        &raw mut written,
                    );
                } else if src_len != 0 {
                    memcpy(
                        (*buff).data as *mut ::core::ffi::c_void,
                        data as *const ::core::ffi::c_void,
                        src_len as usize,
                    );
                    (*buff).written = (*buff).written.wrapping_add(src_len as ::core::ffi::c_uint);
                }
            }
        } else {
            let mut avail_0: ::core::ffi::c_uint = (*buff).allocated.wrapping_sub((*buff).written);
            let mut length: ::core::ffi::c_int = 0;
            length = WideCharToMultiByte(
                (*buffer).code_page,
                0 as DWORD,
                data as LPCWSTR,
                src_len,
                ::core::ptr::null_mut::<CHAR>(),
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
            if avail_0 >= length as ::core::ffi::c_uint {
                length = WideCharToMultiByte(
                    (*buffer).code_page,
                    0 as DWORD,
                    data as LPCWSTR,
                    src_len,
                    (*buff).data.offset((*buff).written as isize),
                    length,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                );
                (*buff).written = (*buff).written.wrapping_add(length as ::core::ffi::c_uint);
            } else {
                if (*buff).written != 0 {
                    IStream_Write(
                        (*writer).dest,
                        (*buff).data as *const ::core::ffi::c_void,
                        (*buff).written as ULONG,
                        &raw mut written,
                    );
                    (*buff).written = 0 as ::core::ffi::c_uint;
                    avail_0 = (*buff).allocated;
                }
                if avail_0 >= length as ::core::ffi::c_uint {
                    length = WideCharToMultiByte(
                        (*buffer).code_page,
                        0 as DWORD,
                        data as LPCWSTR,
                        src_len,
                        (*buff).data.offset((*buff).written as isize),
                        length,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    );
                    (*buff).written = (*buff).written.wrapping_add(length as ::core::ffi::c_uint);
                } else {
                    let mut mb: *mut ::core::ffi::c_char =
                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                    mb = malloc(length as usize) as *mut ::core::ffi::c_char;
                    if mb.is_null() {
                        return E_OUTOFMEMORY;
                    }
                    length = WideCharToMultiByte(
                        (*buffer).code_page,
                        0 as DWORD,
                        data as LPCWSTR,
                        src_len,
                        mb as LPSTR,
                        length,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    );
                    IStream_Write(
                        (*writer).dest,
                        mb as *const ::core::ffi::c_void,
                        length as ULONG,
                        &raw mut written,
                    );
                    free(mb as *mut ::core::ffi::c_void);
                }
            }
        }
    } else {
        if list_empty(&raw mut (*buffer).blocks) != 0 {
            buff = &raw mut (*buffer).encoded;
        } else {
            buff = (list_tail(&raw mut (*buffer).blocks) as *mut ::core::ffi::c_char)
                .sub(::core::mem::offset_of!(encoded_buffer, entry))
                as *mut encoded_buffer;
        }
        src_len = (src_len as ::core::ffi::c_ulonglong)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize as ::core::ffi::c_ulonglong)
            as ::core::ffi::c_int as ::core::ffi::c_int;
        while src_len != 0 {
            let mut avail_1: ::core::ffi::c_uint = (*buff).allocated.wrapping_sub((*buff).written);
            let mut written_0: ::core::ffi::c_uint = if avail_1 < src_len as ::core::ffi::c_uint {
                avail_1
            } else {
                src_len as ::core::ffi::c_uint
            };
            if avail_1 != 0 {
                memcpy(
                    (*buff).data.offset((*buff).written as isize) as *mut ::core::ffi::c_void,
                    data as *const ::core::ffi::c_void,
                    written_0 as usize,
                );
                (*buff).written = (*buff).written.wrapping_add(written_0);
                (*buffer).utf16_total = ((*buffer).utf16_total as ::core::ffi::c_uint)
                    .wrapping_add(written_0) as UINT
                    as UINT;
                src_len = (src_len as ::core::ffi::c_uint).wrapping_sub(written_0)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            if src_len != 0 {
                let mut next: *mut encoded_buffer =
                    malloc(::core::mem::size_of::<encoded_buffer>() as usize)
                        as *mut encoded_buffer;
                let mut hr: HRESULT = 0;
                hr = init_encoded_buffer(next);
                if hr < 0 as HRESULT {
                    free(next as *mut ::core::ffi::c_void);
                    return hr;
                }
                list_add_tail(&raw mut (*buffer).blocks, &raw mut (*next).entry);
                buff = next;
            }
        }
    }
    return S_OK;
}

unsafe extern "C" fn write_output_buffer_quoted(writer: *mut mxwriter, data: *const WCHAR, len: i32) -> HRESULT {
    write_output_buffer(writer, core::ptr::addr_of!(quotW) as *const WCHAR, 1);
    write_output_buffer(writer, data, len);
    write_output_buffer(writer, core::ptr::addr_of!(quotW) as *const WCHAR, 1);

    return S_OK;
}

unsafe extern "C" fn close_output_buffer(writer: *mut mxwriter) {
    let mut cur: *mut encoded_buffer = core::ptr::null_mut::<encoded_buffer>();
    let mut cur2: *mut encoded_buffer = core::ptr::null_mut::<encoded_buffer>();
    free((*writer).buffer.encoded.data as *mut core::ffi::c_void);
    cur = ((*writer).buffer.blocks.next as *mut u8)
        .sub(core::mem::offset_of!(encoded_buffer, entry)) as *mut encoded_buffer;
    cur2 = ((*cur).entry.next as *mut u8)
        .sub(core::mem::offset_of!(encoded_buffer, entry)) as *mut encoded_buffer;
    while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!((*writer).buffer.blocks) {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free_encoded_buffer(cur);
        free(cur as *mut core::ffi::c_void);
        cur = cur2;
        cur2 = ((*cur).entry.next as *mut u8)
            .sub(core::mem::offset_of!(encoded_buffer, entry)) as *mut encoded_buffer;
    }
    init_encoded_buffer(core::ptr::addr_of_mut!((*writer).buffer.encoded));
    get_code_page((*writer).xml_enc, core::ptr::addr_of_mut!((*writer).buffer.code_page));
    (*writer).buffer.utf16_total = 0;
    list_init(core::ptr::addr_of_mut!((*writer).buffer.blocks));
}

unsafe extern "C" fn get_escaped_string(mut str: *const WCHAR, mut mode: escape_mode, mut len: *mut core::ffi::c_int) -> *mut WCHAR {
    static ltW: [WCHAR; 4] = [0x0026u16, 0x006C, 0x0074, 0x003B];
    static ampW: [WCHAR; 5] = [0x0026u16, 0x0061, 0x006D, 0x0070, 0x003B];
    static equotW: [WCHAR; 6] = [0x0026u16, 0x0071, 0x0075, 0x006F, 0x0074, 0x003B];
    static gtW: [WCHAR; 4] = [0x0026u16, 0x0067, 0x0074, 0x003B];

    let default_alloc: core::ffi::c_int = 100;
    let grow_thresh: core::ffi::c_int = 10;
    let mut p: core::ffi::c_int = *len;
    let mut conv_len: core::ffi::c_int;
    let mut ptr: *mut WCHAR;
    let mut ret: *mut WCHAR;

    /* default buffer size to something if length is unknown */
    conv_len = max!(2 * *len, default_alloc);
    ret = malloc((conv_len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    ptr = ret;

    while p != 0 {
        if (ptr.offset_from(ret) as i64) > ((conv_len - grow_thresh) as i64) {
            let written: core::ffi::c_int = ptr.offset_from(ret) as core::ffi::c_int;
            conv_len *= 2;
            ret = realloc(ret as *mut core::ffi::c_void, (conv_len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
            ptr = ret;
            ptr = ptr.offset(written as isize);
        }

        match *str {
            60 => {
                /* '<' */
                memcpy(ptr as *mut core::ffi::c_void, core::ptr::addr_of!(ltW) as *const WCHAR as *const core::ffi::c_void, core::mem::size_of_val(&ltW));
                ptr = ptr.offset(ARRAY_SIZE!(ltW) as isize);

            }
            38 => {
                /* '&' */
                memcpy(ptr as *mut core::ffi::c_void, core::ptr::addr_of!(ampW) as *const WCHAR as *const core::ffi::c_void, core::mem::size_of_val(&ampW));
                ptr = ptr.offset(ARRAY_SIZE!(ampW) as isize);
            }
            62 => {
                /* '>' */
                memcpy(ptr as *mut core::ffi::c_void, core::ptr::addr_of!(gtW) as *const WCHAR as *const core::ffi::c_void, core::mem::size_of_val(&gtW));
                ptr = ptr.offset(ARRAY_SIZE!(gtW) as isize);
            }
            34 => {
                /* '"' */
                if mode == EscapeValue {
                    memcpy(ptr as *mut core::ffi::c_void, core::ptr::addr_of!(equotW) as *const WCHAR as *const core::ffi::c_void, core::mem::size_of_val(&equotW));
                    ptr = ptr.offset(ARRAY_SIZE!(equotW) as isize);
                } else {
                    /* fallthrough for text mode */
                    *ptr = *str;
                    ptr = ptr.offset(1);
                }
            }
            _ => {
                *ptr = *str;
                ptr = ptr.offset(1);
            }
        }

        str = str.offset(1);
        p -= 1;
    }

    *len = ptr.offset_from(ret) as core::ffi::c_int;
    ptr = ptr.offset(1);
    *ptr = 0;

    return ret;
}

unsafe extern "C" fn write_prolog_buffer(writer: *mut mxwriter) {
    static versionW: [u16; 14] = [
    0x003Cu16, 0x003F, 0x0078, 0x006D, 0x006C, 0x0020, 0x0076, 0x0065, 0x0072, 0x0073,
    0x0069, 0x006F, 0x006E, 0x003D,
];
    static encodingW: [u16; 11] = [
    0x0020u16, 0x0065, 0x006E, 0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x003D,
    0x0022,
];
    static standaloneW: [u16; 13] = [
    0x0020u16, 0x0073, 0x0074, 0x0061, 0x006E, 0x0064, 0x0061, 0x006C, 0x006F, 0x006E,
    0x0065, 0x003D, 0x0022,
];
    static yesW: [u16; 6] = [0x0079u16, 0x0065, 0x0073, 0x0022, 0x003F, 0x003E];
    static noW: [u16; 5] = [0x006Eu16, 0x006F, 0x0022, 0x003F, 0x003E];

    /* version */
    write_output_buffer(writer, core::ptr::addr_of!(versionW) as *const WCHAR, (ARRAY_SIZE!(versionW)) as i32);
    write_output_buffer_quoted(writer, (*writer).version as *const WCHAR, -1);

    /* encoding */
    write_output_buffer(writer, core::ptr::addr_of!(encodingW) as *const WCHAR, (ARRAY_SIZE!(encodingW)) as i32);

    if !(*writer).dest.is_null() {
        write_output_buffer(writer, (*writer).encoding as *const WCHAR, -1);
    } else {
        write_output_buffer(writer, core::ptr::addr_of!(utf16W) as *const WCHAR, (ARRAY_SIZE!(utf16W) - 1) as i32);
    }
    write_output_buffer(writer, core::ptr::addr_of!(quotW) as *const WCHAR, 1);

    /* standalone */
    write_output_buffer(writer, core::ptr::addr_of!(standaloneW) as *const WCHAR, (ARRAY_SIZE!(standaloneW)) as i32);
    if (*writer).props[MXWriter_Standalone as usize] == VARIANT_TRUE {
        write_output_buffer(writer, core::ptr::addr_of!(yesW) as *const WCHAR, (ARRAY_SIZE!(yesW)) as i32);
    } else {
        write_output_buffer(writer, core::ptr::addr_of!(noW) as *const WCHAR, (ARRAY_SIZE!(noW)) as i32);
    }

    write_output_buffer(writer, core::ptr::addr_of!(crlfW) as *const WCHAR, (ARRAY_SIZE!(crlfW)) as i32);
    (*writer).newline = (TRUE as i32);
}

unsafe extern "C" fn write_data_to_stream(writer: *mut mxwriter) -> HRESULT {
    let buffer: *mut encoded_buffer = core::ptr::addr_of_mut!((*writer).buffer.encoded);
    let mut written: ULONG = 0;

    if (*writer).dest.is_null() {
        return S_OK;
    }

    if (*buffer).written == 0 {
        if (*writer).xml_enc as ::core::ffi::c_uint
            == XmlEncoding_UTF8 as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            IStream_Write(
                (*writer).dest,
                (*buffer).data as *const ::core::ffi::c_void,
                0,
                core::ptr::addr_of_mut!(written),
            );
        }
    } else {
        IStream_Write(
            (*writer).dest,
            (*buffer).data as *const ::core::ffi::c_void,
            (*buffer).written as ULONG,
            core::ptr::addr_of_mut!(written),
        );
        (*buffer).written = 0;
    }

    return S_OK;
}

unsafe extern "C" fn close_element_starttag(writer: *mut mxwriter) {
    static gtW: [u16; 1] = [0x003Eu16];
    if (*writer).element.is_null() {
        return;
    }
    write_output_buffer(writer, core::ptr::addr_of!(gtW) as *const u16, 1);
}

unsafe extern "C" fn write_node_indent(writer: *mut mxwriter) {
    static tabW: [WCHAR; 1] = [0x0009u16];
    let mut indent: i32 = (*writer).indent as i32;

    if (*writer).props[MXWriter_Indent as usize] == 0 || (*writer).text != 0 {
        (*writer).text = (FALSE as i32);
        return;
    }

    /* This is to workaround PI output logic that always puts newline chars,
       document prolog PI does that too. */
    if (*writer).newline == 0 {
        write_output_buffer(
            writer,
            core::ptr::addr_of!(crlfW) as *const WCHAR,
            ARRAY_SIZE!(crlfW) as i32,
        );
    }
    loop {
        let fresh16 = indent;
        indent = indent.wrapping_sub(1);
        if !(fresh16 != 0) {
            break;
        }
        write_output_buffer(
            writer,
            core::ptr::addr_of!(tabW) as *const WCHAR,
            1,
        );
    }

    (*writer).newline = (FALSE as i32);
    (*writer).text = (FALSE as i32);
}

unsafe extern "C" fn writer_inc_indent(This: *mut mxwriter) {
    (*This).indent = (*This).indent.wrapping_add(1);
}

unsafe extern "C" fn writer_dec_indent(This: *mut mxwriter) {
    if (*This).indent != 0 {
        (*This).indent = (*This).indent.wrapping_sub(1);
    }
    (*This).text = FALSE as BOOL;
}

unsafe extern "C" fn set_element_name(This: *mut mxwriter, name: *const WCHAR, len: core::ffi::c_int) {
    SysFreeString((*This).element);
    if !name.is_null() {
        (*This).element = if len != -1 {
            SysAllocStringLen(name as *const OLECHAR, len as UINT)
        } else {
            SysAllocString(name as *const OLECHAR)
        };
    } else {
        (*This).element = core::ptr::null_mut::<OLECHAR>();
    }
}

unsafe extern "C" fn flush_output_buffer(This: *mut mxwriter) -> HRESULT {
    close_element_starttag(This);
    set_element_name(This, core::ptr::null::<WCHAR>(), 0);
    (*This).cdata = (FALSE as i32);
    return write_data_to_stream(This);
}

unsafe extern "C" fn writer_set_property(writer: *mut mxwriter, property: mxwriter_prop, value: VARIANT_BOOL) -> HRESULT {
    (*writer).props[property as usize] = value;
    (*writer).prop_changed = TRUE as BOOL;
    return S_OK;
}

unsafe extern "C" fn writer_get_property(writer: *const mxwriter, property: mxwriter_prop, value: *mut VARIANT_BOOL) -> HRESULT {
    if value.is_null() { return E_POINTER; }
    *value = (*writer).props[property as usize];
    return S_OK;
}

unsafe extern "C" fn impl_from_IMXWriter(iface: *mut IMXWriter) -> *mut mxwriter {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(mxwriter, IMXWriter_iface)) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_ISAXContentHandler(iface: *mut ISAXContentHandler) -> *mut mxwriter {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(mxwriter, ISAXContentHandler_iface)) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_IVBSAXContentHandler(iface: *mut IVBSAXContentHandler) -> *mut mxwriter {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(mxwriter, IVBSAXContentHandler_iface),
    ) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_ISAXLexicalHandler(iface: *mut ISAXLexicalHandler) -> *mut mxwriter {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(mxwriter, ISAXLexicalHandler_iface) as ULONG_PTR,
    ) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_IVBSAXLexicalHandler(iface: *mut IVBSAXLexicalHandler) -> *mut mxwriter {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(mxwriter, IVBSAXLexicalHandler_iface)) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_ISAXDeclHandler(iface: *mut ISAXDeclHandler) -> *mut mxwriter {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(mxwriter, ISAXDeclHandler_iface)) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_IVBSAXDeclHandler(mut iface: *mut IVBSAXDeclHandler) -> *mut mxwriter {
    return (iface as *mut u8).sub(core::mem::offset_of!(mxwriter, IVBSAXDeclHandler_iface)) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_ISAXDTDHandler(mut iface: *mut ISAXDTDHandler) -> *mut mxwriter {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(mxwriter, ISAXDTDHandler_iface)) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_IVBSAXDTDHandler(iface: *mut IVBSAXDTDHandler) -> *mut mxwriter {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(mxwriter, IVBSAXDTDHandler_iface)) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_ISAXErrorHandler(iface: *mut ISAXErrorHandler) -> *mut mxwriter {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(mxwriter, ISAXErrorHandler_iface)) as *mut mxwriter;
}

unsafe extern "C" fn impl_from_IVBSAXErrorHandler(mut iface: *mut IVBSAXErrorHandler) -> *mut mxwriter {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(mxwriter, IVBSAXErrorHandler_iface) as ULONG_PTR,
    ) as *mut mxwriter;
}

unsafe extern "system" fn mxwriter_QueryInterface(iface: *mut IMXWriter, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);

    *obj = core::ptr::null_mut();

    if IsEqualGUID!(riid, &raw const IID_IMXWriter) != false
        || IsEqualGUID!(riid, &raw const IID_IDispatch) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *obj = core::ptr::addr_of_mut!((*This).IMXWriter_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_ISAXContentHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).ISAXContentHandler_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_ISAXLexicalHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).ISAXLexicalHandler_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_ISAXDeclHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).ISAXDeclHandler_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_ISAXDTDHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).ISAXDTDHandler_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_ISAXErrorHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).ISAXErrorHandler_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IVBSAXDeclHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).IVBSAXDeclHandler_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IVBSAXLexicalHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).IVBSAXLexicalHandler_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IVBSAXContentHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).IVBSAXContentHandler_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IVBSAXDTDHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).IVBSAXDTDHandler_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IVBSAXErrorHandler) != false {
        *obj = core::ptr::addr_of_mut!((*This).IVBSAXErrorHandler_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, obj) != 0 {
        return if !(*obj).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        ERR!(
            "interface %s not implemented\n",
            debugstr_guid(riid)
        );
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IMXWriter_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn mxwriter_AddRef(mut iface: *mut IMXWriter) -> ULONG {
    let mut writer: *mut mxwriter = impl_from_IMXWriter(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*writer).ref_)) as LONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn mxwriter_Release(iface: *mut IMXWriter) -> ULONG {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        /* Windows flushes the buffer when the interface is destroyed. */
        flush_output_buffer(This);
        free_output_buffer(core::ptr::addr_of_mut!((*This).buffer));

        if !(*This).dest.is_null() {
            IStream_Release((*This).dest);
        }
        SysFreeString((*This).version);
        SysFreeString((*This).encoding);

        SysFreeString((*This).element);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn mxwriter_GetTypeInfoCount(iface: *mut IMXWriter, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn mxwriter_GetTypeInfo(
    iface: *mut IMXWriter,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn mxwriter_GetIDsOfNames(
    iface: *mut IMXWriter,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn mxwriter_Invoke(
    mut iface: *mut IMXWriter,
    mut dispIdMember: DISPID,
    riid: *const IID,
    mut lcid: LCID,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);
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

unsafe extern "system" fn mxwriter_put_output(iface: *mut IMXWriter, mut dest: VARIANT) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);
    let mut hr: HRESULT;

    hr = flush_output_buffer(This);
    if hr < 0 {
        return hr;
    }

    let vt: i32 = V_VT!(&raw mut dest) as i32;
    if vt == VT_EMPTY {
        if !(*This).dest.is_null() {
            IStream_Release((*This).dest);
        }
        (*This).dest = core::ptr::null_mut::<IStream>();
        close_output_buffer(This);
    } else if vt == VT_UNKNOWN {
        let mut stream: *mut IStream = core::ptr::null_mut::<IStream>();

        hr = IUnknown_QueryInterface(
            V_UNKNOWN!(&raw mut dest),
            &raw const IID_IStream,
            &raw mut stream as *mut *mut core::ffi::c_void,
        );
        if hr == S_OK {
            /* Recreate the output buffer to make sure it's using the correct encoding. */
            close_output_buffer(This);

            if !(*This).dest.is_null() {
                IStream_Release((*This).dest);
            }
            (*This).dest = stream;
        } else {
            return E_NOTIMPL;
        }
    } else {
        FIXME!(
            "unhandled destination type %s\n",
            debugstr_variant(&raw mut dest)
        );
        return E_NOTIMPL;
    }

    return S_OK;
}

unsafe extern "system" fn mxwriter_get_output(iface: *mut IMXWriter, dest: *mut VARIANT) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);

    if dest.is_null() {
        return E_POINTER;
    }

    if !(*This).dest.is_null() {
        (*dest).n1.n2.vt = VT_UNKNOWN as VARTYPE;
        (*dest).n1.n2.n3.punkVal = (*This).dest as *mut IUnknown;
        IStream_AddRef((*This).dest);
    } else {
        let mut buff: *mut encoded_buffer = core::ptr::null_mut::<encoded_buffer>();
        let mut dest_ptr: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
        let mut hr: HRESULT = 0;

        hr = flush_output_buffer(This);
        if hr < 0 {
            return hr;
        }

        (*dest).n1.n2.vt = VT_BSTR as VARTYPE;
        (*dest).n1.n2.n3.bstrVal = SysAllocStringLen(
            core::ptr::null_mut(),
            ((*This).buffer.utf16_total as usize).wrapping_div(core::mem::size_of::<WCHAR>()) as UINT,
        );
        if (*dest).n1.n2.n3.bstrVal.is_null() {
            return E_OUTOFMEMORY;
        }

        dest_ptr = (*dest).n1.n2.n3.bstrVal as *mut core::ffi::c_char;
        buff = core::ptr::addr_of_mut!((*This).buffer.encoded);

        if (*buff).written != 0 {
            memcpy(
                dest_ptr as *mut core::ffi::c_void,
                (*buff).data as *const core::ffi::c_void,
                (*buff).written as usize,
            );
            dest_ptr = dest_ptr.offset((*buff).written as isize);
        }

        buff = ((*This).buffer.blocks.next as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(encoded_buffer, entry) as isize))
            as *mut encoded_buffer;
        while core::ptr::addr_of_mut!((*buff).entry) != core::ptr::addr_of_mut!((*This).buffer.blocks) {
            memcpy(
                dest_ptr as *mut core::ffi::c_void,
                (*buff).data as *const core::ffi::c_void,
                (*buff).written as usize,
            );
            dest_ptr = dest_ptr.offset((*buff).written as isize);
            buff = ((*buff).entry.next as *mut core::ffi::c_char)
                .offset(-(core::mem::offset_of!(encoded_buffer, entry) as isize))
                as *mut encoded_buffer;
        }
    }

    return S_OK;
}
unsafe extern "system" fn mxwriter_put_encoding(
    mut iface: *mut IMXWriter,
    mut encoding: BSTR,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);
    let mut enc: xml_encoding = XmlEncoding_ISO_8859_1;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(encoding as *const WCHAR));
    enc = parse_encoding_name(encoding as *const WCHAR);
    if enc as ::core::ffi::c_uint
        == XmlEncoding_Unknown as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WINE_FIXME!("unsupported encoding %s\n", debugstr_w(encoding as *const WCHAR));
        return E_INVALIDARG;
    }
    hr = flush_output_buffer(This);
    if hr < 0 {
        return hr;
    }
    SysReAllocString(
        core::ptr::addr_of_mut!((*This).encoding),
        encoding as *const OLECHAR,
    );
    (*This).xml_enc = enc;
    WINE_TRACE!("got encoding %d\n", (*This).xml_enc as ::core::ffi::c_uint);
    close_output_buffer(This);
    return S_OK;
}

unsafe extern "system" fn mxwriter_get_encoding(iface: *mut IMXWriter, encoding: *mut BSTR) -> HRESULT {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);

    if encoding.is_null() {
        return E_POINTER;
    }

    *encoding = SysAllocString((*This).encoding as *const u16);
    if (*encoding).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "system" fn mxwriter_put_byteOrderMark(iface: *mut IMXWriter, value: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);
    WINE_TRACE!("(%p)->(%d)\n", This, value as i32);
    return writer_set_property(This, MXWriter_BOM, value);
}

unsafe extern "system" fn mxwriter_get_byteOrderMark(iface: *mut IMXWriter, value: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);

    return writer_get_property(This, MXWriter_BOM, value);
}

unsafe extern "system" fn mxwriter_put_indent(iface: *mut IMXWriter, value: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);

    return writer_set_property(This, MXWriter_Indent, value);
}

unsafe extern "system" fn mxwriter_get_indent(iface: *mut IMXWriter, value: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);

    return writer_get_property(This, 2 /* MXWriter_Indent */, value);
}
unsafe extern "system" fn mxwriter_put_standalone(iface: *mut IMXWriter, value: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);
    WINE_TRACE!("(%p)->(%d)\n", This, value as core::ffi::c_int);
    return writer_set_property(This, MXWriter_Standalone, value);
}
unsafe extern "system" fn mxwriter_get_standalone(
    iface: *mut IMXWriter,
    value: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, value);
    return writer_get_property(This, MXWriter_Standalone, value);
}

unsafe extern "system" fn mxwriter_put_omitXMLDeclaration(iface: *mut IMXWriter, value: VARIANT_BOOL) -> HRESULT {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);

    return writer_set_property(This, MXWriter_OmitXmlDecl, value);
}

unsafe extern "system" fn mxwriter_get_omitXMLDeclaration(iface: *mut IMXWriter, value: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);

    return writer_get_property(This, MXWriter_OmitXmlDecl, value);
}

unsafe extern "system" fn mxwriter_put_version(iface: *mut IMXWriter, version: BSTR) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);

    if version.is_null() {
        return E_INVALIDARG;
    }

    SysFreeString((*This).version);
    (*This).version = SysAllocString(version as *const OLECHAR);

    return S_OK;
}

unsafe extern "system" fn mxwriter_get_version(iface: *mut IMXWriter, version: *mut BSTR) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);

    if version.is_null() {
        return E_POINTER;
    }

    return return_bstr((*This).version as *const WCHAR, version);
}

unsafe extern "system" fn mxwriter_put_disableOutputEscaping(iface: *mut IMXWriter, value: VARIANT_BOOL) -> HRESULT {
    let This: *mut mxwriter = impl_from_IMXWriter(iface);
    TRACE!("(%p)->(%d)\n", This, value as i32);
    return writer_set_property(This, 1 /* MXWriter_DisableEscaping */, value);
}

unsafe extern "system" fn mxwriter_get_disableOutputEscaping(iface: *mut IMXWriter, value: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);

    return writer_get_property(This, MXWriter_DisableEscaping, value);
}

unsafe extern "system" fn mxwriter_flush(iface: *mut IMXWriter) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IMXWriter(iface);
    WINE_TRACE!("(%p)\n", This);
    return flush_output_buffer(This);
}

unsafe extern "system" fn SAXContentHandler_QueryInterface(
    iface: *mut ISAXContentHandler,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn SAXContentHandler_AddRef(iface: *mut ISAXContentHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn SAXContentHandler_Release(iface: *mut ISAXContentHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}
unsafe extern "system" fn SAXContentHandler_putDocumentLocator(
    iface: *mut ISAXContentHandler,
    locator: *mut ISAXLocator,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    DPRINT1!("(%p)->(%p)\n", This, locator);
    return E_NOTIMPL;
}

unsafe extern "system" fn SAXContentHandler_startDocument(iface: *mut ISAXContentHandler) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_ISAXContentHandler(iface);

    /* If properties have been changed since the last "endDocument" call
     * we need to reset the output buffer. If we don't the output buffer
     * could end up with multiple XML documents in it, plus this seems to
     * be how Windows works.
     */
    if (*This).prop_changed != 0 {
        close_output_buffer(This);
        (*This).prop_changed = (FALSE as i32);
    }

    if (*This).props[MXWriter_OmitXmlDecl as usize] as i32 == (VARIANT_TRUE) as _ {
        return S_OK;
    }

    write_prolog_buffer(This);

    if !(*This).dest.is_null() && (*This).xml_enc as u32 == XmlEncoding_UTF16 as u32 {
        static mut utf16BOM: [core::ffi::c_char; 2] = [0xffu8 as core::ffi::c_char, 0xfeu8 as core::ffi::c_char];

        if (*This).props[MXWriter_BOM as usize] as i32 == (VARIANT_TRUE) as _ {
            /* Windows passes a NULL pointer as the pcbWritten parameter and
             * ignores any error codes returned from this Write call.
             */
            IStream_Write(
                (*This).dest,
                core::ptr::addr_of!(utf16BOM) as *const core::ffi::c_void,
                core::mem::size_of::<[core::ffi::c_char; 2]>() as ULONG,
                core::ptr::null_mut::<ULONG>(),
            );
        }
    }

    return S_OK;
}

unsafe extern "system" fn SAXContentHandler_endDocument(iface: *mut ISAXContentHandler) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    (*This).prop_changed = (FALSE as i32);
    return flush_output_buffer(This);
}

unsafe extern "system" fn SAXContentHandler_startPrefixMapping(
    iface: *mut ISAXContentHandler,
    prefix: *const WCHAR,
    nprefix: i32,
    uri: *const WCHAR,
    nuri: i32,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    TRACE!(
        "(%p)->(%s %s)\n",
        This,
        debugstr_wn(prefix, nprefix),
        debugstr_wn(uri, nuri)
    );
    return S_OK;
}

unsafe extern "system" fn SAXContentHandler_endPrefixMapping(
    iface: *mut ISAXContentHandler,
    prefix: *const WCHAR,
    nprefix: i32,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_wn(prefix, nprefix));
    return S_OK;
}

unsafe extern "C" fn mxwriter_write_attribute(writer: *mut mxwriter, qname: *const WCHAR, qname_len: i32, value: *const WCHAR, value_len: i32, escape: BOOL) {
    static mut eqW: [u16; 1] = [0x003Du16];
    let mut value_len = value_len;

    /* space separator in front of every attribute */
    write_output_buffer(writer, core::ptr::addr_of!(spaceW) as *const WCHAR, 1);
    write_output_buffer(writer, qname, qname_len);
    write_output_buffer(writer, core::ptr::addr_of!(eqW) as *const WCHAR, 1);

    if escape != 0 {
        let escaped: *mut WCHAR = get_escaped_string(value, EscapeValue, core::ptr::addr_of_mut!(value_len));
        write_output_buffer_quoted(writer, escaped, value_len);
        free(escaped as *mut core::ffi::c_void);
    } else {
        write_output_buffer_quoted(writer, value, value_len);
    }
}

unsafe extern "C" fn mxwriter_write_starttag(writer: *mut mxwriter, qname: *const WCHAR, len: ::core::ffi::c_int) {
    static ltW: [u16; 1] = [0x003Cu16];

    close_element_starttag(writer);
    set_element_name(
        writer,
        if !qname.is_null() { qname } else { core::ptr::addr_of!(emptyW) as *const WCHAR },
        if !qname.is_null() { len } else { 0 },
    );

    write_node_indent(writer);

    write_output_buffer(writer, core::ptr::addr_of!(ltW) as *const WCHAR, 1);
    write_output_buffer(
        writer,
        if !qname.is_null() { qname } else { core::ptr::addr_of!(emptyW) as *const WCHAR },
        if !qname.is_null() { len } else { 0 },
    );
    writer_inc_indent(writer);
}

unsafe extern "system" fn SAXContentHandler_startElement(
    iface: *mut ISAXContentHandler,
    namespaceUri: *const WCHAR,
    nnamespaceUri: ::core::ffi::c_int,
    local_name: *const WCHAR,
    nlocal_name: ::core::ffi::c_int,
    QName: *const WCHAR,
    nQName: ::core::ffi::c_int,
    attr: *mut ISAXAttributes,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    WINE_TRACE!("(%p)->(%s %s %s %p)\n", This, debugstr_wn(namespaceUri, nnamespaceUri), debugstr_wn(local_name, nlocal_name), debugstr_wn(QName, nQName), attr);
    if ((namespaceUri.is_null() || local_name.is_null() || QName.is_null())
        && (*This).class_version as ::core::ffi::c_uint
            != MSXML6 as ::core::ffi::c_uint)
        || (nQName == -1
            && (*This).class_version as ::core::ffi::c_uint
                == MSXML6 as ::core::ffi::c_uint)
    {
        return E_INVALIDARG;
    }
    mxwriter_write_starttag(This, QName, nQName);
    if !attr.is_null() {
        let mut length: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut escape: ::core::ffi::c_int = 0;
        let mut hr: HRESULT = 0;
        hr = ISAXAttributes_getLength(attr, &raw mut length);
        if hr < 0 {
            return hr;
        }
        escape = ((*This).props[MXWriter_DisableEscaping as ::core::ffi::c_int as usize]
            as ::core::ffi::c_int
            == VARIANT_FALSE as ::core::ffi::c_int
            || ((*This).class_version as ::core::ffi::c_uint
                == MSXML4 as ::core::ffi::c_uint
                || (*This).class_version as ::core::ffi::c_uint
                    == MSXML6 as ::core::ffi::c_uint))
            as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < length {
            let mut qname_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut value_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut qname: *const WCHAR = ::core::ptr::null::<WCHAR>();
            let mut value: *const WCHAR = ::core::ptr::null::<WCHAR>();
            hr = ISAXAttributes_getQName(attr, i, &raw mut qname, &raw mut qname_len);
            if hr < 0 {
                return hr;
            }
            hr = ISAXAttributes_getValue(attr, i, &raw mut value, &raw mut value_len);
            if hr < 0 {
                return hr;
            }
            mxwriter_write_attribute(This, qname, qname_len, value, value_len, escape as BOOL);
            i += 1;
        }
    }
    return S_OK;
}

unsafe extern "system" fn SAXContentHandler_endElement(
    iface: *mut ISAXContentHandler,
    namespaceUri: *const WCHAR,
    nnamespaceUri: core::ffi::c_int,
    local_name: *const WCHAR,
    nlocal_name: core::ffi::c_int,
    QName: *const WCHAR,
    nQName: core::ffi::c_int,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    WINE_TRACE!("(%p)->(%s:%d %s:%d %s:%d)\n", This, debugstr_wn(namespaceUri, nnamespaceUri), nnamespaceUri, debugstr_wn(local_name, nlocal_name), nlocal_name, debugstr_wn(QName, nQName), nQName);

    if (((namespaceUri.is_null() || local_name.is_null() || QName.is_null())
        && (*This).class_version != MSXML6)
        || (nQName == -1 && (*This).class_version == MSXML6))
    {
        return E_INVALIDARG;
    }

    writer_dec_indent(This);

    if !(*This).element.is_null() {
        static closeW: [u16; 2] = [0x002Fu16, 0x003E];
        write_output_buffer(This, closeW.as_ptr() as *const WCHAR, 2);
    } else {
        static closetagW: [u16; 2] = [0x003Cu16, 0x002F];
        static gtW: [u16; 1] = [0x003Eu16];

        write_node_indent(This);
        write_output_buffer(This, closetagW.as_ptr() as *const WCHAR, 2);
        write_output_buffer(This, QName, nQName);
        write_output_buffer(This, gtW.as_ptr() as *const WCHAR, 1);
    }

    set_element_name(This, core::ptr::null::<WCHAR>(), 0);

    return S_OK;
}

unsafe extern "system" fn SAXContentHandler_characters(
    iface: *mut ISAXContentHandler,
    chars: *const WCHAR,
    nchars: i32,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    WINE_TRACE!("(%p)->(%s:%d)\n", This, debugstr_wn(chars, nchars), nchars);

    if chars.is_null() {
        return E_INVALIDARG;
    }

    close_element_starttag(This);
    set_element_name(This, core::ptr::null::<WCHAR>(), 0);

    if (*This).cdata == 0 {
        (*This).text = (TRUE as i32);
    }

    if nchars != 0 {
        if (*This).cdata != 0
            || (*This).props[MXWriter_DisableEscaping as usize] == VARIANT_TRUE
        {
            write_output_buffer(This, chars, nchars);
        } else {
            let mut len: i32 = nchars;
            let mut escaped: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

            escaped = get_escaped_string(chars, EscapeText, core::ptr::addr_of_mut!(len));
            write_output_buffer(This, escaped, len);
            free(escaped as *mut core::ffi::c_void);
        }
    }

    return S_OK;
}

unsafe extern "system" fn SAXContentHandler_ignorableWhitespace(
    iface: *mut ISAXContentHandler,
    chars: *const WCHAR,
    nchars: i32,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXContentHandler(iface);

    if chars.is_null() {
        return E_INVALIDARG;
    }

    write_output_buffer(This, chars, nchars);

    return S_OK;
}

unsafe extern "system" fn SAXContentHandler_processingInstruction(
    iface: *mut ISAXContentHandler,
    target: *const u16,
    ntarget: i32,
    data: *const u16,
    ndata: i32,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    static openpiW: [u16; 2] = [0x003Cu16, 0x003F];
    static closepiW: [u16; 4] = [0x003Fu16, 0x003E, 0x000D, 0x000A];

    if target.is_null() {
        return E_INVALIDARG;
    }

    write_node_indent(This);
    write_output_buffer(
        This,
        core::ptr::addr_of!(openpiW) as *const u16,
        (ARRAY_SIZE!(openpiW)) as i32,
    );

    if *target != 0 {
        write_output_buffer(This, target, ntarget);
    }

    if !data.is_null() && *data != 0 && ndata != 0 {
        write_output_buffer(
            This,
            core::ptr::addr_of!(spaceW) as *const u16,
            1,
        );
        write_output_buffer(This, data, ndata);
    }

    write_output_buffer(
        This,
        core::ptr::addr_of!(closepiW) as *const u16,
        ARRAY_SIZE!(closepiW) as c_int,
    );
    (*This).newline = (TRUE as i32);

    return S_OK;
}
unsafe extern "system" fn SAXContentHandler_skippedEntity(
    mut iface: *mut ISAXContentHandler,
    mut name: *const WCHAR,
    mut nname: ::core::ffi::c_int,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_ISAXContentHandler(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_wn(name, nname));
    return E_NOTIMPL;
}

unsafe extern "system" fn SAXLexicalHandler_QueryInterface(
    iface: *mut ISAXLexicalHandler,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn SAXLexicalHandler_AddRef(iface: *mut ISAXLexicalHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn SAXLexicalHandler_Release(iface: *mut ISAXLexicalHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn SAXLexicalHandler_startDTD(iface: *mut ISAXLexicalHandler, name: *const WCHAR, name_len: ::core::ffi::c_int, publicId: *const WCHAR, publicId_len: ::core::ffi::c_int, systemId: *const WCHAR, systemId_len: ::core::ffi::c_int) -> HRESULT {
    static doctypeW: [u16; 10] = [0x003Cu16, 0x0021, 0x0044, 0x004F, 0x0043, 0x0054, 0x0059, 0x0050, 0x0045, 0x0020];
    static openintW: [u16; 3] = [0x005Bu16, 0x000D, 0x000A];

    let mut This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);

    WINE_TRACE!("(%p)->(%s %s %s)\n", This, debugstr_wn(name, name_len), debugstr_wn(publicId, publicId_len), debugstr_wn(systemId, systemId_len));

    if name.is_null() {
        return E_INVALIDARG;
    }

    write_output_buffer(This, core::ptr::addr_of!(doctypeW) as *const WCHAR, ARRAY_SIZE!(doctypeW) as ::core::ffi::c_int);

    if *name != 0 {
        write_output_buffer(This, name, name_len);
        write_output_buffer(This, core::ptr::addr_of!(spaceW) as *const WCHAR, 1);
    }

    if !publicId.is_null() {
        write_output_buffer(This, core::ptr::addr_of!(publicW) as *const WCHAR, ARRAY_SIZE!(publicW) as ::core::ffi::c_int);
        write_output_buffer_quoted(This, publicId, publicId_len);

        if systemId.is_null() {
            return E_INVALIDARG;
        }

        if *publicId != 0 {
            write_output_buffer(This, core::ptr::addr_of!(spaceW) as *const WCHAR, 1);
        }

        write_output_buffer_quoted(This, systemId, systemId_len);

        if *systemId != 0 {
            write_output_buffer(This, core::ptr::addr_of!(spaceW) as *const WCHAR, 1);
        }
    } else if !systemId.is_null() {
        write_output_buffer(This, core::ptr::addr_of!(systemW) as *const WCHAR, ARRAY_SIZE!(systemW) as ::core::ffi::c_int);
        write_output_buffer_quoted(This, systemId, systemId_len);
        if *systemId != 0 {
            write_output_buffer(This, core::ptr::addr_of!(spaceW) as *const WCHAR, 1);
        }
    }

    write_output_buffer(This, core::ptr::addr_of!(openintW) as *const WCHAR, ARRAY_SIZE!(openintW) as ::core::ffi::c_int);

    return S_OK;
}

unsafe extern "system" fn SAXLexicalHandler_endDTD(iface: *mut ISAXLexicalHandler) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);
    static closedtdW: [u16; 4] = [0x005Du16, 0x003E, 0x000D, 0x000A];

    write_output_buffer(This, core::ptr::addr_of!(closedtdW) as *const u16, ARRAY_SIZE!(closedtdW) as i32);

    return S_OK;
}

unsafe extern "system" fn SAXLexicalHandler_startEntity(iface: *mut ISAXLexicalHandler, name: *const WCHAR, len: i32) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);
    FIXME!("(%p)->(%s): stub\n", This, debugstr_wn(name, len));
    return E_NOTIMPL;
}

unsafe extern "system" fn SAXLexicalHandler_endEntity(
    iface: *mut ISAXLexicalHandler,
    name: *const WCHAR,
    len: core::ffi::c_int,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_wn(name, len));
    return E_NOTIMPL;
}

unsafe extern "system" fn SAXLexicalHandler_startCDATA(iface: *mut ISAXLexicalHandler) -> HRESULT {
    static scdataW: [u16; 9] = [0x003Cu16, 0x0021, 0x005B, 0x0043, 0x0044, 0x0041, 0x0054, 0x0041, 0x005B];
    let mut This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);

    write_node_indent(This);
    write_output_buffer(This, core::ptr::addr_of!(scdataW) as *const u16, ARRAY_SIZE!(scdataW) as i32);
    (*This).cdata = (TRUE as i32);

    return S_OK;
}

unsafe extern "system" fn SAXLexicalHandler_endCDATA(iface: *mut ISAXLexicalHandler) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);
    static ecdataW: [u16; 3] = [0x005Du16, 0x005D, 0x003E];

    write_output_buffer(This, core::ptr::addr_of!(ecdataW) as *const WCHAR, (ARRAY_SIZE!(ecdataW)) as i32);
    (*This).cdata = (FALSE as i32);

    return S_OK;
}

unsafe extern "system" fn SAXLexicalHandler_comment(iface: *mut ISAXLexicalHandler, chars: *const WCHAR, nchars: i32) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXLexicalHandler(iface);
    static copenW: [u16; 4] = [0x003Cu16, 0x0021, 0x002D, 0x002D];
    static ccloseW: [u16; 5] = [0x002Du16, 0x002D, 0x003E, 0x000D, 0x000A];

    if chars.is_null() {
        return E_INVALIDARG;
    }

    close_element_starttag(This);
    write_node_indent(This);

    write_output_buffer(This, core::ptr::addr_of!(copenW) as *const WCHAR, ARRAY_SIZE!(copenW) as i32);
    if nchars != 0 {
        write_output_buffer(This, chars, nchars);
    }
    write_output_buffer(This, core::ptr::addr_of!(ccloseW) as *const WCHAR, ARRAY_SIZE!(ccloseW) as i32);

    return S_OK;
}

unsafe extern "system" fn SAXDeclHandler_QueryInterface(
    iface: *mut ISAXDeclHandler,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXDeclHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn SAXDeclHandler_AddRef(iface: *mut ISAXDeclHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_ISAXDeclHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}
unsafe extern "system" fn SAXDeclHandler_Release(iface: *mut ISAXDeclHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_ISAXDeclHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}
unsafe extern "system" fn SAXDeclHandler_elementDecl(
    mut iface: *mut ISAXDeclHandler,
    mut name: *const WCHAR,
    mut n_name: ::core::ffi::c_int,
    mut model: *const WCHAR,
    mut n_model: ::core::ffi::c_int,
) -> HRESULT {
    static elementW: [u16; 10] = [0x003Cu16, 0x0021, 0x0045, 0x004C, 0x0045, 0x004D, 0x0045, 0x004E, 0x0054, 0x0020];
    let mut This: *mut mxwriter = impl_from_ISAXDeclHandler(iface);

    if name.is_null() || model.is_null() {
        return E_INVALIDARG;
    }

    write_output_buffer(
        This,
        core::ptr::addr_of!(elementW) as *const WCHAR,
        ARRAY_SIZE!(elementW) as ::core::ffi::c_int,
    );
    if n_name != 0 {
        write_output_buffer(This, name, n_name);
        write_output_buffer(
            This,
            core::ptr::addr_of!(spaceW) as *const WCHAR,
            ARRAY_SIZE!(spaceW) as ::core::ffi::c_int,
        );
    }
    if n_model != 0 {
        write_output_buffer(This, model, n_model);
    }
    write_output_buffer(
        This,
        core::ptr::addr_of!(closetagW) as *const WCHAR,
        ARRAY_SIZE!(closetagW) as ::core::ffi::c_int,
    );

    return S_OK;
}

unsafe extern "system" fn SAXDeclHandler_attributeDecl(
    iface: *mut ISAXDeclHandler,
    element: *const WCHAR,
    n_element: i32,
    attr: *const WCHAR,
    n_attr: i32,
    type_0: *const WCHAR,
    n_type: i32,
    Default: *const WCHAR,
    n_default: i32,
    value: *const WCHAR,
    n_value: i32,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXDeclHandler(iface);
    static attlistW: [u16; 10] = [0x003Cu16, 0x0021, 0x0041, 0x0054, 0x0054, 0x004C, 0x0049, 0x0053, 0x0054, 0x0020];
    static closetagW: [u16; 3] = [0x003Eu16, 0x000D, 0x000A];

    WINE_TRACE!("(%p)->(%s:%d %s:%d %s:%d %s:%d %s:%d)\n", This, debugstr_wn(element, n_element), n_element, debugstr_wn(attr, n_attr), n_attr, debugstr_wn(type_0, n_type), n_type, debugstr_wn(Default, n_default), n_default, debugstr_wn(value, n_value), n_value);

    write_output_buffer(
        This,
        core::ptr::addr_of!(attlistW) as *const WCHAR,
        ARRAY_SIZE!(attlistW) as i32,
    );
    if n_element != 0 {
        write_output_buffer(This, element, n_element);
        write_output_buffer(
            This,
            core::ptr::addr_of!(spaceW) as *const WCHAR,
            ARRAY_SIZE!(spaceW) as i32,
        );
    }

    if n_attr != 0 {
        write_output_buffer(This, attr, n_attr);
        write_output_buffer(
            This,
            core::ptr::addr_of!(spaceW) as *const WCHAR,
            ARRAY_SIZE!(spaceW) as i32,
        );
    }

    if n_type != 0 {
        write_output_buffer(This, type_0, n_type);
        write_output_buffer(
            This,
            core::ptr::addr_of!(spaceW) as *const WCHAR,
            ARRAY_SIZE!(spaceW) as i32,
        );
    }

    if n_default != 0 {
        write_output_buffer(This, Default, n_default);
        write_output_buffer(
            This,
            core::ptr::addr_of!(spaceW) as *const WCHAR,
            ARRAY_SIZE!(spaceW) as i32,
        );
    }

    if n_value != 0 {
        write_output_buffer_quoted(This, value, n_value);
    }

    write_output_buffer(
        This,
        core::ptr::addr_of!(closetagW) as *const WCHAR,
        ARRAY_SIZE!(closetagW) as i32,
    );

    return S_OK;
}

unsafe extern "system" fn SAXDeclHandler_internalEntityDecl(iface: *mut ISAXDeclHandler, name: *const WCHAR, n_name: core::ffi::c_int, value: *const WCHAR, n_value: core::ffi::c_int) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXDeclHandler(iface);

    if name.is_null() || value.is_null() { return E_INVALIDARG; }

    write_output_buffer(This, &raw const entityW as *const WCHAR, ARRAY_SIZE!(entityW) as core::ffi::c_int);
    if n_name != 0 {
        write_output_buffer(This, name, n_name);
        write_output_buffer(This, &raw const spaceW as *const WCHAR, ARRAY_SIZE!(spaceW) as core::ffi::c_int);
    }

    if n_value != 0 {
        write_output_buffer_quoted(This, value, n_value);
    }

    write_output_buffer(This, &raw const closetagW as *const WCHAR, ARRAY_SIZE!(closetagW) as core::ffi::c_int);

    return S_OK;
}
unsafe extern "system" fn SAXDeclHandler_externalEntityDecl(
    iface: *mut ISAXDeclHandler,
    name: *const WCHAR,
    n_name: ::core::ffi::c_int,
    publicId: *const WCHAR,
    n_publicId: ::core::ffi::c_int,
    systemId: *const WCHAR,
    n_systemId: ::core::ffi::c_int,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXDeclHandler(iface);
    WINE_TRACE!("(%p)->(%s:%d %s:%d %s:%d)\n", This, debugstr_wn(name, n_name), n_name, debugstr_wn(publicId, n_publicId), n_publicId, debugstr_wn(systemId, n_systemId), n_systemId);

    if name.is_null() || systemId.is_null() {
        return E_INVALIDARG;
    }

    write_output_buffer(This, &raw const entityW as *const WCHAR, ARRAY_SIZE!(entityW) as ::core::ffi::c_int);
    if n_name != 0 {
        write_output_buffer(This, name, n_name);
        write_output_buffer(This, &raw const spaceW as *const WCHAR, ARRAY_SIZE!(spaceW) as ::core::ffi::c_int);
    }

    if !publicId.is_null() {
        write_output_buffer(This, &raw const publicW as *const WCHAR, ARRAY_SIZE!(publicW) as ::core::ffi::c_int);
        write_output_buffer_quoted(This, publicId, n_publicId);
        write_output_buffer(This, &raw const spaceW as *const WCHAR, ARRAY_SIZE!(spaceW) as ::core::ffi::c_int);
        write_output_buffer_quoted(This, systemId, n_systemId);
    } else {
        write_output_buffer(This, &raw const systemW as *const WCHAR, ARRAY_SIZE!(systemW) as ::core::ffi::c_int);
        write_output_buffer_quoted(This, systemId, n_systemId);
    }

    write_output_buffer(This, &raw const closetagW as *const WCHAR, ARRAY_SIZE!(closetagW) as ::core::ffi::c_int);

    return S_OK;
}

unsafe extern "system" fn VBSAXDeclHandler_QueryInterface(iface: *mut IVBSAXDeclHandler, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn VBSAXDeclHandler_AddRef(iface: *mut IVBSAXDeclHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXDeclHandler_Release(iface: *mut IVBSAXDeclHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXDeclHandler_GetTypeInfoCount(iface: *mut IVBSAXDeclHandler, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);
    return IMXWriter_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IMXWriter_iface), pctinfo);
}
unsafe extern "system" fn VBSAXDeclHandler_GetTypeInfo(iface: *mut IVBSAXDeclHandler, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);
    return IMXWriter_GetTypeInfo(core::ptr::addr_of_mut!((*This).IMXWriter_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn VBSAXDeclHandler_GetIDsOfNames(iface: *mut IVBSAXDeclHandler, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);
    return IMXWriter_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn VBSAXDeclHandler_Invoke(iface: *mut IVBSAXDeclHandler, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);
    return IMXWriter_Invoke(core::ptr::addr_of_mut!((*This).IMXWriter_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn VBSAXDeclHandler_elementDecl(iface: *mut IVBSAXDeclHandler, name: *mut BSTR, model: *mut BSTR) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);

    if name.is_null() || model.is_null() {
        return E_POINTER;
    }

    return ISAXDeclHandler_elementDecl(core::ptr::addr_of_mut!((*This).ISAXDeclHandler_iface), *name as *const WCHAR, -1, *model as *const WCHAR, -1);
}
unsafe extern "system" fn VBSAXDeclHandler_attributeDecl(
    mut iface: *mut IVBSAXDeclHandler,
    mut element: *mut BSTR,
    mut attr: *mut BSTR,
    mut type_0: *mut BSTR,
    mut default_value: *mut BSTR,
    mut value: *mut BSTR,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);
    WINE_TRACE!("(%p)->(%p %p %p %p %p)\n", This, element, attr, type_0, default_value, value);
    if element.is_null()
        || attr.is_null()
        || type_0.is_null()
        || default_value.is_null()
        || value.is_null()
    {
        return E_POINTER;
    }
    return ISAXDeclHandler_attributeDecl(
        core::ptr::addr_of_mut!((*This).ISAXDeclHandler_iface),
        *element as *const WCHAR,
        -1,
        *attr as *const WCHAR,
        -1,
        *type_0 as *const WCHAR,
        -1,
        *default_value as *const WCHAR,
        -1,
        *value as *const WCHAR,
        -1,
    );
}

unsafe extern "system" fn VBSAXDeclHandler_internalEntityDecl(iface: *mut IVBSAXDeclHandler, name: *mut BSTR, value: *mut BSTR) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);

    if name.is_null() || value.is_null() {
        return E_POINTER;
    }

    return ISAXDeclHandler_internalEntityDecl(&raw mut (*This).ISAXDeclHandler_iface, *name as *const WCHAR, -1, *value as *const WCHAR, -1);
}

unsafe extern "system" fn VBSAXDeclHandler_externalEntityDecl(iface: *mut IVBSAXDeclHandler, name: *mut BSTR, publicid: *mut BSTR, systemid: *mut BSTR) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXDeclHandler(iface);

    TRACE!("(%p)->(%p %p %p)\n", This, name, publicid, systemid);

    if name.is_null() || publicid.is_null() || systemid.is_null() {
        return E_POINTER;
    }

    return ISAXDeclHandler_externalEntityDecl(
        &raw mut (*This).ISAXDeclHandler_iface,
        *name as *const WCHAR,
        -1,
        *publicid as *const WCHAR,
        -1,
        *systemid as *const WCHAR,
        -1,
    );
}

unsafe extern "system" fn VBSAXLexicalHandler_QueryInterface(iface: *mut IVBSAXLexicalHandler, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn VBSAXLexicalHandler_AddRef(iface: *mut IVBSAXLexicalHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXLexicalHandler_Release(iface: *mut IVBSAXLexicalHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXLexicalHandler_GetTypeInfoCount(iface: *mut IVBSAXLexicalHandler, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return IMXWriter_GetTypeInfoCount(&raw mut (*This).IMXWriter_iface, pctinfo);
}

unsafe extern "system" fn VBSAXLexicalHandler_GetTypeInfo(iface: *mut IVBSAXLexicalHandler, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return IMXWriter_GetTypeInfo(core::ptr::addr_of_mut!((*This).IMXWriter_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn VBSAXLexicalHandler_GetIDsOfNames(iface: *mut IVBSAXLexicalHandler, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return IMXWriter_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn VBSAXLexicalHandler_Invoke(iface: *mut IVBSAXLexicalHandler, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return IMXWriter_Invoke(core::ptr::addr_of_mut!((*This).IMXWriter_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn VBSAXLexicalHandler_startDTD(iface: *mut IVBSAXLexicalHandler, name: *mut BSTR, publicId: *mut BSTR, systemId: *mut BSTR) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    if name.is_null() || publicId.is_null() || systemId.is_null() {
        return E_POINTER;
    }
    return ISAXLexicalHandler_startDTD(core::ptr::addr_of_mut!((*This).ISAXLexicalHandler_iface), *name as *const WCHAR, -1, *publicId as *const WCHAR, -1, *systemId as *const WCHAR, -1);
}

unsafe extern "system" fn VBSAXLexicalHandler_endDTD(iface: *mut IVBSAXLexicalHandler) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return ISAXLexicalHandler_endDTD(core::ptr::addr_of_mut!((*This).ISAXLexicalHandler_iface));
}

unsafe extern "system" fn VBSAXLexicalHandler_startEntity(iface: *mut IVBSAXLexicalHandler, name: *mut BSTR) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);

    TRACE!("(%p)->(%p)\n", This, name);

    if name.is_null() {
        return E_POINTER;
    }

    return ISAXLexicalHandler_startEntity(
        core::ptr::addr_of_mut!((*This).ISAXLexicalHandler_iface),
        *name as *const WCHAR,
        -1,
    );
}

unsafe extern "system" fn VBSAXLexicalHandler_endEntity(iface: *mut IVBSAXLexicalHandler, name: *mut BSTR) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);

    if name.is_null() {
        return E_POINTER;
    }

    return ISAXLexicalHandler_endEntity(core::ptr::addr_of_mut!((*This).ISAXLexicalHandler_iface), *name as *const WCHAR, -1);
}

unsafe extern "system" fn VBSAXLexicalHandler_startCDATA(iface: *mut IVBSAXLexicalHandler) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return ISAXLexicalHandler_startCDATA(core::ptr::addr_of_mut!((*This).ISAXLexicalHandler_iface));
}

unsafe extern "system" fn VBSAXLexicalHandler_endCDATA(iface: *mut IVBSAXLexicalHandler) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);
    return ISAXLexicalHandler_endCDATA(core::ptr::addr_of_mut!((*This).ISAXLexicalHandler_iface));
}

unsafe extern "system" fn VBSAXLexicalHandler_comment(iface: *mut IVBSAXLexicalHandler, chars: *mut BSTR) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXLexicalHandler(iface);

    if chars.is_null() {
        return E_POINTER;
    }

    return ISAXLexicalHandler_comment(core::ptr::addr_of_mut!((*This).ISAXLexicalHandler_iface), *chars, -1);
}

unsafe extern "system" fn VBSAXContentHandler_QueryInterface(iface: *mut IVBSAXContentHandler, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn VBSAXContentHandler_AddRef(iface: *mut IVBSAXContentHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXContentHandler_Release(iface: *mut IVBSAXContentHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXContentHandler_GetTypeInfoCount(iface: *mut IVBSAXContentHandler, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return IMXWriter_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IMXWriter_iface), pctinfo);
}

unsafe extern "system" fn VBSAXContentHandler_GetTypeInfo(iface: *mut IVBSAXContentHandler, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return IMXWriter_GetTypeInfo(core::ptr::addr_of_mut!((*This).IMXWriter_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn VBSAXContentHandler_GetIDsOfNames(iface: *mut IVBSAXContentHandler, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return IMXWriter_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn VBSAXContentHandler_Invoke(iface: *mut IVBSAXContentHandler, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return IMXWriter_Invoke(core::ptr::addr_of_mut!((*This).IMXWriter_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn VBSAXContentHandler_putref_documentLocator(iface: *mut IVBSAXContentHandler, locator: *mut IVBSAXLocator) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return S_OK;
}

unsafe extern "system" fn VBSAXContentHandler_startDocument(iface: *mut IVBSAXContentHandler) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return ISAXContentHandler_startDocument(core::ptr::addr_of_mut!((*This).ISAXContentHandler_iface));
}

unsafe extern "system" fn VBSAXContentHandler_endDocument(iface: *mut IVBSAXContentHandler) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    return ISAXContentHandler_endDocument(core::ptr::addr_of_mut!((*This).ISAXContentHandler_iface));
}

unsafe extern "system" fn VBSAXContentHandler_startPrefixMapping(iface: *mut IVBSAXContentHandler, prefix: *mut BSTR, uri: *mut BSTR) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, prefix, uri);

    if prefix.is_null() || uri.is_null() {
        return E_POINTER;
    }

    return ISAXContentHandler_startPrefixMapping(
        &raw mut (*This).ISAXContentHandler_iface,
        *prefix as *const WCHAR,
        -(1),
        *uri as *const WCHAR,
        -(1),
    );
}

unsafe extern "system" fn VBSAXContentHandler_endPrefixMapping(iface: *mut IVBSAXContentHandler, prefix: *mut BSTR) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);

    if prefix.is_null() {
        return E_POINTER;
    }

    return ISAXContentHandler_endPrefixMapping(core::ptr::addr_of_mut!((*This).ISAXContentHandler_iface), *prefix as *const WCHAR, -1);
}
unsafe extern "system" fn VBSAXContentHandler_startElement(
    iface: *mut IVBSAXContentHandler,
    namespaceURI: *mut BSTR,
    localName: *mut BSTR,
    QName: *mut BSTR,
    attrs: *mut IVBSAXAttributes,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);

    TRACE!(
        "(%p)->(%p %p %p %p)\n",
        This,
        namespaceURI,
        localName,
        QName,
        attrs
    );

    if namespaceURI.is_null() || (*namespaceURI).is_null() || localName.is_null() || QName.is_null() {
        return E_INVALIDARG;
    }

    TRACE!(
        "(%s %s %s)\n",
        debugstr_w(*namespaceURI as *const WCHAR),
        debugstr_w(*localName as *const WCHAR),
        debugstr_w(*QName as *const WCHAR)
    );

    mxwriter_write_starttag(
        This,
        *QName as *const WCHAR,
        SysStringLen(*QName) as ::core::ffi::c_int,
    );

    if !attrs.is_null() {
        let mut length: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut escape: ::core::ffi::c_int = 0;
        let mut hr: HRESULT = 0;

        hr = IVBSAXAttributes_get_length(attrs, &raw mut length);
        if hr < 0 as HRESULT {
            return hr;
        }

        escape = ((*This).props[MXWriter_DisableEscaping as usize] as ::core::ffi::c_int
            == VARIANT_FALSE as ::core::ffi::c_int
            || ((*This).class_version as ::core::ffi::c_uint
                == MSXML4 as ::core::ffi::c_uint
                || (*This).class_version as ::core::ffi::c_uint
                    == MSXML6 as ::core::ffi::c_uint)) as ::core::ffi::c_int;

        i = 0 as ::core::ffi::c_int;
        while i < length {
            let mut qname: BSTR = ::core::ptr::null_mut::<OLECHAR>();
            let mut value: BSTR = ::core::ptr::null_mut::<OLECHAR>();

            hr = IVBSAXAttributes_getQName(attrs, i, &raw mut qname);
            if hr < 0 as HRESULT {
                return hr;
            }

            hr = IVBSAXAttributes_getValue(attrs, i, &raw mut value);
            if hr < 0 as HRESULT {
                SysFreeString(qname);
                return hr;
            }

            mxwriter_write_attribute(
                This,
                qname as *const WCHAR,
                SysStringLen(qname) as ::core::ffi::c_int,
                value as *const WCHAR,
                SysStringLen(value) as ::core::ffi::c_int,
                escape as BOOL,
            );
            SysFreeString(qname);
            SysFreeString(value);

            i += 1;
        }
    }

    return S_OK;
}

unsafe extern "system" fn VBSAXContentHandler_endElement(iface: *mut IVBSAXContentHandler, namespaceURI: *mut BSTR, localName: *mut BSTR, QName: *mut BSTR) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    TRACE!("(%p)->(%p %p %p)\n", This, namespaceURI, localName, QName);

    if namespaceURI.is_null() || localName.is_null() || QName.is_null() {
        return E_POINTER;
    }

    return ISAXContentHandler_endElement(
        core::ptr::addr_of_mut!((*This).ISAXContentHandler_iface),
        *namespaceURI as *const WCHAR,
        SysStringLen(*namespaceURI) as i32,
        *localName as *const WCHAR,
        SysStringLen(*localName) as i32,
        *QName as *const WCHAR,
        SysStringLen(*QName) as i32,
    );
}

unsafe extern "system" fn VBSAXContentHandler_characters(iface: *mut IVBSAXContentHandler, chars: *mut BSTR) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);

    TRACE!("(%p)->(%p)\n", This, chars);

    if chars.is_null() {
        return E_POINTER;
    }

    return ISAXContentHandler_characters(
        core::ptr::addr_of_mut!((*This).ISAXContentHandler_iface),
        *chars as *const WCHAR,
        SysStringLen(*chars) as i32,
    );
}

unsafe extern "system" fn VBSAXContentHandler_ignorableWhitespace(iface: *mut IVBSAXContentHandler, chars: *mut BSTR) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);

    if chars.is_null() {
        return E_POINTER;
    }

    return ISAXContentHandler_ignorableWhitespace(core::ptr::addr_of_mut!((*This).ISAXContentHandler_iface), *chars, -1);
}

unsafe extern "system" fn VBSAXContentHandler_processingInstruction(iface: *mut IVBSAXContentHandler, target: *mut BSTR, data: *mut BSTR) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);
    if target.is_null() || data.is_null() {
        return E_POINTER;
    }
    return ISAXContentHandler_processingInstruction(
        core::ptr::addr_of_mut!((*This).ISAXContentHandler_iface),
        *target as *const WCHAR,
        -1,
        *data as *const WCHAR,
        -1,
    );
}

unsafe extern "system" fn VBSAXContentHandler_skippedEntity(iface: *mut IVBSAXContentHandler, name: *mut BSTR) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXContentHandler(iface);

    if name.is_null() {
        return E_POINTER;
    }

    return ISAXContentHandler_skippedEntity(core::ptr::addr_of_mut!((*This).ISAXContentHandler_iface), *name, -1);
}

unsafe extern "system" fn SAXDTDHandler_QueryInterface(
    iface: *mut ISAXDTDHandler,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXDTDHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn SAXDTDHandler_AddRef(iface: *mut ISAXDTDHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_ISAXDTDHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn SAXDTDHandler_Release(iface: *mut ISAXDTDHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_ISAXDTDHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn SAXDTDHandler_notationDecl(
    iface: *mut ISAXDTDHandler,
    name: *const WCHAR,
    n_name: INT,
    publicid: *const WCHAR,
    n_publicid: INT,
    systemid: *const WCHAR,
    n_systemid: INT,
) -> HRESULT {
    static notationW: [u16; 11] = [
    0x003Cu16, 0x0021, 0x004E, 0x004F, 0x0054, 0x0041, 0x0054, 0x0049, 0x004F, 0x004E,
    0x0020,
];
    let mut This: *mut mxwriter = impl_from_ISAXDTDHandler(iface);

    if name.is_null() || n_name == 0 {
        return E_INVALIDARG;
    }

    write_output_buffer(This, core::ptr::addr_of!(notationW) as *const WCHAR, ARRAY_SIZE!(notationW) as INT);
    write_output_buffer(This, name, n_name);

    if publicid.is_null() && systemid.is_null() {
        return E_INVALIDARG;
    }

    write_output_buffer(This, core::ptr::addr_of!(spaceW) as *const WCHAR, ARRAY_SIZE!(spaceW) as INT);
    if !publicid.is_null() {
        write_output_buffer(This, core::ptr::addr_of!(publicW) as *const WCHAR, ARRAY_SIZE!(publicW) as INT);
        write_output_buffer_quoted(This, publicid, n_publicid);
        if !systemid.is_null() {
            write_output_buffer(This, core::ptr::addr_of!(spaceW) as *const WCHAR, ARRAY_SIZE!(spaceW) as INT);
            write_output_buffer_quoted(This, systemid, n_systemid);
        }
    } else {
        write_output_buffer(This, core::ptr::addr_of!(systemW) as *const WCHAR, ARRAY_SIZE!(systemW) as INT);
        write_output_buffer_quoted(This, systemid, n_systemid);
    }

    write_output_buffer(This, core::ptr::addr_of!(closetagW) as *const WCHAR, ARRAY_SIZE!(closetagW) as INT);

    return S_OK;
}

unsafe extern "system" fn SAXDTDHandler_unparsedEntityDecl(iface: *mut ISAXDTDHandler, name: *const WCHAR, nname: INT, publicid: *const WCHAR, npublicid: INT, systemid: *const WCHAR, nsystemid: INT, notation: *const WCHAR, nnotation: INT) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXDTDHandler(iface);
    FIXME!("(%p)->(%s:%d, %s:%d, %s:%d, %s:%d): stub\n", This, debugstr_wn(name, nname), nname, debugstr_wn(publicid, npublicid), npublicid, debugstr_wn(systemid, nsystemid), nsystemid, debugstr_wn(notation, nnotation), nnotation);
    return E_NOTIMPL;
}

unsafe extern "system" fn VBSAXDTDHandler_QueryInterface(iface: *mut IVBSAXDTDHandler, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXDTDHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn VBSAXDTDHandler_AddRef(iface: *mut IVBSAXDTDHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_IVBSAXDTDHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXDTDHandler_Release(iface: *mut IVBSAXDTDHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_IVBSAXDTDHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXDTDHandler_GetTypeInfoCount(iface: *mut IVBSAXDTDHandler, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXDTDHandler(iface);
    return IMXWriter_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IMXWriter_iface), pctinfo);
}
unsafe extern "system" fn VBSAXDTDHandler_GetTypeInfo(iface: *mut IVBSAXDTDHandler, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXDTDHandler(iface);
    return IMXWriter_GetTypeInfo(core::ptr::addr_of_mut!((*This).IMXWriter_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn VBSAXDTDHandler_GetIDsOfNames(iface: *mut IVBSAXDTDHandler, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXDTDHandler(iface);
    return IMXWriter_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn VBSAXDTDHandler_Invoke(iface: *mut IVBSAXDTDHandler, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXDTDHandler(iface);
    return IMXWriter_Invoke(
        core::ptr::addr_of_mut!((*This).IMXWriter_iface),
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

unsafe extern "system" fn VBSAXDTDHandler_notationDecl(iface: *mut IVBSAXDTDHandler, name: *mut BSTR, publicId: *mut BSTR, systemId: *mut BSTR) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXDTDHandler(iface);

    if name.is_null() || publicId.is_null() || systemId.is_null() {
        return E_POINTER;
    }

    return ISAXDTDHandler_notationDecl(
        core::ptr::addr_of_mut!((*This).ISAXDTDHandler_iface),
        *name as *const WCHAR,
        -1,
        *publicId as *const WCHAR,
        -1,
        *systemId as *const WCHAR,
        -1,
    );
}
unsafe extern "system" fn VBSAXDTDHandler_unparsedEntityDecl(
    mut iface: *mut IVBSAXDTDHandler,
    mut name: *mut BSTR,
    mut publicId: *mut BSTR,
    mut systemId: *mut BSTR,
    mut notation: *mut BSTR,
) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXDTDHandler(iface);

    if name.is_null() || publicId.is_null() || systemId.is_null() || notation.is_null() {
        return E_POINTER;
    }

    return ISAXDTDHandler_unparsedEntityDecl(
        &raw mut (*This).ISAXDTDHandler_iface,
        *name as *const WCHAR,
        -1,
        *publicId as *const WCHAR,
        -1,
        *systemId as *const WCHAR,
        -1,
        *notation as *const WCHAR,
        -1,
    );
}
unsafe extern "system" fn SAXErrorHandler_QueryInterface(iface: *mut ISAXErrorHandler, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut mxwriter = impl_from_ISAXErrorHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn SAXErrorHandler_AddRef(iface: *mut ISAXErrorHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_ISAXErrorHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn SAXErrorHandler_Release(iface: *mut ISAXErrorHandler) -> ULONG {
    let This: *mut mxwriter = impl_from_ISAXErrorHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}
unsafe extern "system" fn SAXErrorHandler_error(
    iface: *mut ISAXErrorHandler,
    locator: *mut ISAXLocator,
    message: *const WCHAR,
    hr: HRESULT,
) -> HRESULT {
    // FIXME("%p, %p, %s, %#lx.\n", iface, locator, debugstr_w(message), hr);
    E_NOTIMPL
}
unsafe extern "system" fn SAXErrorHandler_fatalError(
    iface: *mut ISAXErrorHandler,
    locator: *mut ISAXLocator,
    message: *const WCHAR,
    hr: HRESULT,
) -> HRESULT {
    // FIXME("%p, %p, %s, %#lx.\n", iface, locator, debugstr_w(message), hr);
    E_NOTIMPL
}
unsafe extern "system" fn SAXErrorHandler_ignorableWarning(
    iface: *mut ISAXErrorHandler,
    locator: *mut ISAXLocator,
    message: *const WCHAR,
    hr: HRESULT,
) -> HRESULT {
    // FIXME("%p, %p, %s, %#lx.\n", iface, locator, debugstr_w(message), hr);
    E_NOTIMPL
}

unsafe extern "system" fn VBSAXErrorHandler_QueryInterface(iface: *mut IVBSAXErrorHandler, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXErrorHandler(iface);
    return IMXWriter_QueryInterface(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, obj);
}

unsafe extern "system" fn VBSAXErrorHandler_AddRef(iface: *mut IVBSAXErrorHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_IVBSAXErrorHandler(iface);
    return IMXWriter_AddRef(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXErrorHandler_Release(iface: *mut IVBSAXErrorHandler) -> ULONG {
    let mut This: *mut mxwriter = impl_from_IVBSAXErrorHandler(iface);
    return IMXWriter_Release(core::ptr::addr_of_mut!((*This).IMXWriter_iface));
}

unsafe extern "system" fn VBSAXErrorHandler_GetTypeInfoCount(iface: *mut IVBSAXErrorHandler, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut mxwriter = impl_from_IVBSAXErrorHandler(iface);
    return IMXWriter_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IMXWriter_iface), pctinfo);
}

unsafe extern "system" fn VBSAXErrorHandler_GetTypeInfo(iface: *mut IVBSAXErrorHandler, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXErrorHandler(iface);
    return IMXWriter_GetTypeInfo(core::ptr::addr_of_mut!((*This).IMXWriter_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn VBSAXErrorHandler_GetIDsOfNames(iface: *mut IVBSAXErrorHandler, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXErrorHandler(iface);
    return IMXWriter_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IMXWriter_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn VBSAXErrorHandler_Invoke(iface: *mut IVBSAXErrorHandler, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut mxwriter = impl_from_IVBSAXErrorHandler(iface);
    return IMXWriter_Invoke(core::ptr::addr_of_mut!((*This).IMXWriter_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn VBSAXErrorHandler_error(
    iface: *mut IVBSAXErrorHandler,
    locator: *mut IVBSAXLocator,
    message: *mut BSTR,
    code: LONG,
) -> HRESULT {
    // FIXME("%p, %p, %p, %lx: stub\n", iface, locator, message, code);
    E_NOTIMPL
}
unsafe extern "system" fn VBSAXErrorHandler_fatalError(
    iface: *mut IVBSAXErrorHandler,
    locator: *mut IVBSAXLocator,
    message: *mut BSTR,
    code: LONG,
) -> HRESULT {
    // FIXME("%p, %p, %p, %lx: stub\n", iface, locator, message, code);
    E_NOTIMPL
}
unsafe extern "system" fn VBSAXErrorHandler_ignorableWarning(
    iface: *mut IVBSAXErrorHandler,
    locator: *mut IVBSAXLocator,
    message: *mut BSTR,
    code: LONG,
) -> HRESULT {
    // FIXME("%p, %p, %p, %lx: stub\n", iface, locator, message, code);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn MXWriter_create(version: MSXML_VERSION, ppObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    static mut version10W: [u16; 4] = [0x0031u16, 0x002E, 0x0030, 0x0000];
    let mut This: *mut mxwriter = core::ptr::null_mut();
    let mut hr: HRESULT;

    This = malloc(core::mem::size_of::<mxwriter>() as usize) as *mut mxwriter;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IMXWriter_iface.lpVtbl = core::ptr::addr_of!(MXWriterVtbl) as _;
    (*This).ISAXContentHandler_iface.lpVtbl = core::ptr::addr_of!(SAXContentHandlerVtbl) as _;
    (*This).ISAXLexicalHandler_iface.lpVtbl = core::ptr::addr_of!(SAXLexicalHandlerVtbl) as _;
    (*This).ISAXDeclHandler_iface.lpVtbl = core::ptr::addr_of!(SAXDeclHandlerVtbl) as _;
    (*This).ISAXDTDHandler_iface.lpVtbl = core::ptr::addr_of!(SAXDTDHandlerVtbl) as _;
    (*This).ISAXErrorHandler_iface.lpVtbl = core::ptr::addr_of!(SAXErrorHandlerVtbl) as _;
    (*This).IVBSAXDeclHandler_iface.lpVtbl = core::ptr::addr_of!(VBSAXDeclHandlerVtbl) as _;
    (*This).IVBSAXLexicalHandler_iface.lpVtbl = core::ptr::addr_of!(VBSAXLexicalHandlerVtbl) as _;
    (*This).IVBSAXContentHandler_iface.lpVtbl = core::ptr::addr_of!(VBSAXContentHandlerVtbl) as _;
    (*This).IVBSAXDTDHandler_iface.lpVtbl = core::ptr::addr_of!(VBSAXDTDHandlerVtbl) as _;
    (*This).IVBSAXErrorHandler_iface.lpVtbl = core::ptr::addr_of!(VBSAXErrorHandlerVtbl) as _;
    (*This).ref_ = 1;
    (*This).class_version = version;

    (*This).props[MXWriter_BOM as usize] = VARIANT_TRUE;
    (*This).props[MXWriter_DisableEscaping as usize] = VARIANT_FALSE;
    (*This).props[MXWriter_Indent as usize] = VARIANT_FALSE;
    (*This).props[MXWriter_OmitXmlDecl as usize] = VARIANT_FALSE;
    (*This).props[MXWriter_Standalone as usize] = VARIANT_FALSE;
    (*This).prop_changed = (FALSE as i32);
    (*This).encoding = SysAllocString(core::ptr::addr_of!(utf16W) as *const OLECHAR);
    (*This).version = SysAllocString(core::ptr::addr_of!(version10W) as *const OLECHAR);
    (*This).xml_enc = XmlEncoding_UTF16;

    (*This).element = core::ptr::null_mut();
    (*This).cdata = (FALSE as i32);
    (*This).indent = 0;
    (*This).text = (FALSE as i32);
    (*This).newline = (FALSE as i32);

    (*This).dest = core::ptr::null_mut();

    hr = init_output_buffer((*This).xml_enc, core::ptr::addr_of_mut!((*This).buffer));
    if hr != S_OK {
        SysFreeString((*This).encoding);
        SysFreeString((*This).version);
        free(This as *mut core::ffi::c_void);
        return hr;
    }

    init_dispex(
        core::ptr::addr_of_mut!((*This).dispex),
        core::ptr::addr_of_mut!((*This).IMXWriter_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(mxwriter_dispex),
    );

    *ppObj = core::ptr::addr_of_mut!((*This).IMXWriter_iface) as *mut core::ffi::c_void;

    return S_OK;
}
unsafe extern "system" fn MXAttributes_QueryInterface(iface: *mut IMXAttributes, riid: REFIID, ppObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut mxattributes = impl_from_IMXAttributes(iface);

    *ppObj = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMXAttributes)) != false
    {
        *ppObj = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISAXAttributes)) != false {
        *ppObj = core::ptr::addr_of_mut!((*This).ISAXAttributes_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IVBSAXAttributes)) != false {
        *ppObj = core::ptr::addr_of_mut!((*This).IVBSAXAttributes_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppObj) != 0 {
        return if !(*ppObj).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        return E_NOINTERFACE;
    }

    IMXAttributes_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn MXAttributes_AddRef(iface: *mut IMXAttributes) -> ULONG {
    let mut This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    return ref_0;
}
unsafe extern "system" fn MXAttributes_Release(mut iface: *mut IMXAttributes) -> ULONG {
    let mut This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    if ref_0 == 0 {
        let mut i: core::ffi::c_int = 0;
        i = 0 as core::ffi::c_int;
        while i < (*This).length {
            SysFreeString((*(*This).attr.offset(i as isize)).qname);
            SysFreeString((*(*This).attr.offset(i as isize)).local);
            SysFreeString((*(*This).attr.offset(i as isize)).uri);
            SysFreeString((*(*This).attr.offset(i as isize)).type_);
            SysFreeString((*(*This).attr.offset(i as isize)).value);
            i += 1;
        }
        free((*This).attr as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn MXAttributes_GetTypeInfoCount(iface: *mut IMXAttributes, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IMXAttributes(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn MXAttributes_GetTypeInfo(iface: *mut IMXAttributes, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IMXAttributes(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn MXAttributes_GetIDsOfNames(
    iface: *mut IMXAttributes,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut mxattributes = impl_from_IMXAttributes(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn MXAttributes_Invoke(
    iface: *mut IMXAttributes,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut mxattributes = impl_from_IMXAttributes(iface);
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

unsafe extern "system" fn MXAttributes_addAttribute(
    iface: *mut IMXAttributes,
    uri: BSTR,
    localName: BSTR,
    QName: BSTR,
    type_0: BSTR,
    value: BSTR,
) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut attr: *mut mxattribute = core::ptr::null_mut::<mxattribute>();
    let mut hr: HRESULT = 0;

    TRACE!(
        "(%p)->(%s %s %s %s %s)\n",
        This,
        debugstr_w(uri as *const WCHAR),
        debugstr_w(localName as *const WCHAR),
        debugstr_w(QName as *const WCHAR),
        debugstr_w(type_0 as *const WCHAR),
        debugstr_w(value as *const WCHAR)
    );

    if (uri.is_null()
        || localName.is_null()
        || QName.is_null()
        || type_0.is_null()
        || value.is_null())
        && (*This).class_version as ::core::ffi::c_uint
            != MSXML6 as ::core::ffi::c_uint
    {
        return E_INVALIDARG;
    }

    /* ensure array is large enough */
    hr = mxattributes_grow(This);
    if hr != S_OK {
        return hr;
    }

    attr = (*This).attr.offset((*This).length as isize) as *mut mxattribute;

    (*attr).qname = SysAllocString(QName as *const OLECHAR);
    (*attr).local = SysAllocString(localName as *const OLECHAR);
    (*attr).uri = SysAllocString(uri as *const OLECHAR);
    (*attr).type_ = SysAllocString(if !type_0.is_null() {
        type_0 as *const OLECHAR
    } else {
        &raw const emptyW as *const OLECHAR
    });
    (*attr).value = SysAllocString(value as *const OLECHAR);
    (*This).length += 1;

    return S_OK;
}

unsafe extern "system" fn MXAttributes_addAttributeFromIndex(
    iface: *mut IMXAttributes,
    atts: VARIANT,
    index: ::core::ffi::c_int,
) -> HRESULT {
    let mut atts = atts;
    let This: *mut mxattributes = impl_from_IMXAttributes(iface);
    WINE_FIXME!("(%p)->(%s %d): stub\n", This, debugstr_variant(core::ptr::addr_of_mut!(atts)), index);
    return E_NOTIMPL;
}

unsafe extern "system" fn MXAttributes_clear(iface: *mut IMXAttributes) -> HRESULT {
    let This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut i: i32;

    i = 0;
    while i < (*This).length {
        SysFreeString((*(*This).attr.offset(i as isize)).qname);
        SysFreeString((*(*This).attr.offset(i as isize)).local);
        SysFreeString((*(*This).attr.offset(i as isize)).uri);
        SysFreeString((*(*This).attr.offset(i as isize)).type_);
        SysFreeString((*(*This).attr.offset(i as isize)).value);
        memset(
            (*This).attr.offset(i as isize) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<mxattribute>() as usize,
        );
        i += 1;
    }

    (*This).length = 0;

    return S_OK;
}

unsafe extern "C" fn get_attribute_byindex(attrs: *mut mxattributes, index: i32) -> *mut mxattribute {
    if index < 0 || index >= (*attrs).length {
        return core::ptr::null_mut();
    }
    return (*attrs).attr.offset(index as isize);
}

unsafe extern "system" fn MXAttributes_removeAttribute(iface: *mut IMXAttributes, index: i32) -> HRESULT {
    let This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut dst: *mut mxattribute = core::ptr::null_mut();

    dst = get_attribute_byindex(This, index);
    if dst.is_null() {
        return E_INVALIDARG;
    }

    /* no need to remove last attribute, just make it inaccessible */
    if index + 1 == (*This).length {
        (*This).length -= 1;
        return S_OK;
    }

    memmove(
        dst as *mut ::core::ffi::c_void,
        dst.offset(1 as isize) as *const ::core::ffi::c_void,
        (((*This).length - index - 1) as usize)
            .wrapping_mul(::core::mem::size_of::<mxattribute>() as usize),
    );
    (*This).length -= 1;

    return S_OK;
}

unsafe extern "system" fn MXAttributes_setAttribute(
    iface: *mut IMXAttributes,
    index: ::core::ffi::c_int,
    uri: BSTR,
    localName: BSTR,
    QName: BSTR,
    type_0: BSTR,
    value: BSTR,
) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IMXAttributes(iface);
    WINE_FIXME!("(%p)->(%d %s %s %s %s %s): stub\n", This, index, debugstr_w(uri as *const WCHAR), debugstr_w(localName as *const WCHAR), debugstr_w(QName as *const WCHAR), debugstr_w(type_0 as *const WCHAR), debugstr_w(value as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn MXAttributes_setAttributes(iface: *mut IMXAttributes, mut atts: VARIANT) -> HRESULT {
    let This: *mut mxattributes = impl_from_IMXAttributes(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_variant(core::ptr::addr_of_mut!(atts)));
    return E_NOTIMPL;
}
unsafe extern "system" fn MXAttributes_setLocalName(mut iface: *mut IMXAttributes, mut index: ::core::ffi::c_int, mut localName: BSTR) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut attr: *mut mxattribute = ::core::ptr::null_mut::<mxattribute>();
    attr = get_attribute_byindex(This, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }
    SysFreeString((*attr).local);
    (*attr).local = SysAllocString(localName as *const OLECHAR);
    return S_OK;
}
unsafe extern "system" fn MXAttributes_setQName(
    mut iface: *mut IMXAttributes,
    mut index: ::core::ffi::c_int,
    mut QName: BSTR,
) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut attr: *mut mxattribute = ::core::ptr::null_mut::<mxattribute>();
    WINE_TRACE!("(%p)->(%d %s)\n", This, index, debugstr_w(QName as *const WCHAR));
    attr = get_attribute_byindex(This, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }
    SysFreeString((*attr).qname);
    (*attr).qname = SysAllocString(QName as *const OLECHAR);
    return S_OK;
}

unsafe extern "system" fn MXAttributes_setType(iface: *mut IMXAttributes, index: i32, type_0: BSTR) -> HRESULT {
    let This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut attr: *mut mxattribute = core::ptr::null_mut();

    attr = get_attribute_byindex(This, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }

    SysFreeString((*attr).type_);
    (*attr).type_ = SysAllocString(type_0 as *const OLECHAR);

    return S_OK;
}

unsafe extern "system" fn MXAttributes_setURI(iface: *mut IMXAttributes, index: ::core::ffi::c_int, uri: BSTR) -> HRESULT {
    let This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut attr: *mut mxattribute = core::ptr::null_mut();

    attr = get_attribute_byindex(This, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }

    SysFreeString((*attr).uri);
    (*attr).uri = SysAllocString(uri as *const OLECHAR);

    return S_OK;
}

unsafe extern "system" fn MXAttributes_setValue(iface: *mut IMXAttributes, index: i32, value: BSTR) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IMXAttributes(iface);
    let mut attr: *mut mxattribute = core::ptr::null_mut();

    TRACE!(
        "(%p)->(%d %s)\n",
        This,
        index,
        debugstr_w(value as *const WCHAR)
    );

    attr = get_attribute_byindex(This, index);
    if attr.is_null() {
        return E_INVALIDARG;
    }

    SysFreeString((*attr).value);
    (*attr).value = SysAllocString(value as *const OLECHAR);

    return S_OK;
}

unsafe extern "system" fn SAXAttributes_QueryInterface(iface: *mut ISAXAttributes, riid: *const IID, ppObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut mxattributes = impl_from_ISAXAttributes(iface);
    return IMXAttributes_QueryInterface(core::ptr::addr_of_mut!((*This).IMXAttributes_iface), riid, ppObj);
}

unsafe extern "system" fn SAXAttributes_AddRef(iface: *mut ISAXAttributes) -> ULONG {
    let mut This: *mut mxattributes = impl_from_ISAXAttributes(iface);
    return IMXAttributes_AddRef(core::ptr::addr_of_mut!((*This).IMXAttributes_iface));
}

unsafe extern "system" fn SAXAttributes_Release(iface: *mut ISAXAttributes) -> ULONG {
    let mut This: *mut mxattributes = impl_from_ISAXAttributes(iface);
    return IMXAttributes_Release(core::ptr::addr_of_mut!((*This).IMXAttributes_iface));
}

unsafe extern "system" fn SAXAttributes_getLength(iface: *mut ISAXAttributes, length: *mut i32) -> HRESULT {
    let This: *mut mxattributes = impl_from_ISAXAttributes(iface);

    if length.is_null() && ((*This).class_version == MSXML_DEFAULT || (*This).class_version == MSXML3) {
        return E_POINTER;
    }

    *length = (*This).length;

    return S_OK;
}

unsafe extern "system" fn SAXAttributes_getURI(iface: *mut ISAXAttributes, index: i32, uri: *mut *const WCHAR, len: *mut i32) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_ISAXAttributes(iface);

    if index >= (*This).length || index < 0 { return E_INVALIDARG; }
    if uri.is_null() || len.is_null() { return E_POINTER; }

    *len = SysStringLen((*(*This).attr.offset(index as isize)).uri) as i32;
    *uri = (*(*This).attr.offset(index as isize)).uri as *const WCHAR;

    return S_OK;
}

unsafe extern "system" fn SAXAttributes_getLocalName(iface: *mut ISAXAttributes, index: i32, name: *mut *const WCHAR, len: *mut i32) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_ISAXAttributes(iface);

    TRACE!("(%p)->(%d %p %p)\n", This, index, name, len);

    if index >= (*This).length || index < 0 {
        return E_INVALIDARG;
    }
    if name.is_null() || len.is_null() {
        return E_POINTER;
    }

    *len = SysStringLen((*(*This).attr.offset(index as isize)).local) as i32;
    *name = (*(*This).attr.offset(index as isize)).local as *const WCHAR;

    return S_OK;
}

unsafe extern "system" fn SAXAttributes_getQName(iface: *mut ISAXAttributes, index: i32, qname: *mut *const WCHAR, length: *mut i32) -> HRESULT {
    let This: *mut mxattributes = impl_from_ISAXAttributes(iface);

    if index >= (*This).length {
        return E_INVALIDARG;
    }
    if qname.is_null() || length.is_null() {
        return E_POINTER;
    }

    *qname = (*(*This).attr.offset(index as isize)).qname as *const WCHAR;
    *length = SysStringLen((*(*This).attr.offset(index as isize)).qname) as i32;

    return S_OK;
}

unsafe extern "system" fn SAXAttributes_getName(iface: *mut ISAXAttributes, index: i32, uri: *mut *const WCHAR, uri_len: *mut i32, local: *mut *const WCHAR, local_len: *mut i32, qname: *mut *const WCHAR, qname_len: *mut i32) -> HRESULT {
    let This: *mut mxattributes = impl_from_ISAXAttributes(iface);

    if index >= (*This).length || index < 0 {
        return E_INVALIDARG;
    }

    if uri.is_null() || uri_len.is_null() || local.is_null() || local_len.is_null() || qname.is_null() || qname_len.is_null() {
        return E_POINTER;
    }

    *uri_len = SysStringLen((*(*This).attr.offset(index as isize)).uri) as i32;
    *uri = (*(*This).attr.offset(index as isize)).uri as *const WCHAR;

    *local_len = SysStringLen((*(*This).attr.offset(index as isize)).local) as i32;
    *local = (*(*This).attr.offset(index as isize)).local as *const WCHAR;

    *qname_len = SysStringLen((*(*This).attr.offset(index as isize)).qname) as i32;
    *qname = (*(*This).attr.offset(index as isize)).qname as *const WCHAR;

    return S_OK;
}

unsafe extern "system" fn SAXAttributes_getIndexFromName(iface: *mut ISAXAttributes, uri: *const WCHAR, uri_len: i32, name: *const WCHAR, len: i32, index: *mut i32) -> HRESULT {
    let This: *mut mxattributes = impl_from_ISAXAttributes(iface);
    let mut i: i32;

    if index.is_null() && ((*This).class_version == MSXML_DEFAULT || (*This).class_version == MSXML3) {
        return E_POINTER;
    }

    if uri.is_null() || name.is_null() || index.is_null() {
        return E_INVALIDARG;
    }

    i = 0;
    while i < (*This).length {
        'next: {
            if uri_len as u32 != SysStringLen((*(*This).attr.offset(i as isize)).uri) {
                break 'next;
            }
            if wcsncmp(uri, (*(*This).attr.offset(i as isize)).uri, uri_len as usize) != 0 {
                break 'next;
            }

            if len as u32 != SysStringLen((*(*This).attr.offset(i as isize)).local) {
                break 'next;
            }
            if wcsncmp(name, (*(*This).attr.offset(i as isize)).local, len as usize) != 0 {
                break 'next;
            }

            *index = i;
            return S_OK;
        }
        i += 1;
    }

    return E_INVALIDARG;
}

unsafe extern "system" fn SAXAttributes_getIndexFromQName(
    iface: *mut ISAXAttributes,
    qname: *const WCHAR,
    len: ::core::ffi::c_int,
    index: *mut ::core::ffi::c_int,
) -> HRESULT {
    let This: *mut mxattributes = impl_from_ISAXAttributes(iface);
    let mut i: ::core::ffi::c_int;

    WINE_TRACE!("(%p)->(%s:%d %p)\n", This, debugstr_wn(qname, len), len, index);

    if index.is_null()
        && ((*This).class_version == MSXML_DEFAULT
            || (*This).class_version == MSXML3)
    {
        return E_POINTER;
    }

    if qname.is_null() || index.is_null() || len == 0 {
        return E_INVALIDARG;
    }

    i = 0;
    while i < (*This).length {
        if !(len as UINT != SysStringLen((*(*This).attr.offset(i as isize)).qname)) {
            if !(wcsncmp(
                qname as *const wchar_t,
                (*(*This).attr.offset(i as isize)).qname as *const wchar_t,
                len as size_t,
            ) != 0)
            {
                *index = i;
                return S_OK;
            }
        }
        i += 1;
    }

    return E_INVALIDARG;
}

unsafe extern "system" fn SAXAttributes_getType(iface: *mut ISAXAttributes, index: i32, type_: *mut *const WCHAR, len: *mut i32) -> HRESULT {
    let This: *mut mxattributes = impl_from_ISAXAttributes(iface);

    if index >= (*This).length {
        return E_INVALIDARG;
    }

    if (type_.is_null() || len.is_null())
        && ((*This).class_version as u32 == MSXML_DEFAULT as u32
            || (*This).class_version as u32 == MSXML3 as u32)
    {
        return E_POINTER;
    }

    *type_ = (*(*This).attr.offset(index as isize)).type_ as *const WCHAR;
    *len = SysStringLen((*(*This).attr.offset(index as isize)).type_) as i32;

    return S_OK;
}
unsafe extern "system" fn SAXAttributes_getTypeFromName(
    mut iface: *mut ISAXAttributes,
    mut pUri: *const WCHAR,
    mut nUri: ::core::ffi::c_int,
    mut pLocalName: *const WCHAR,
    mut nLocalName: ::core::ffi::c_int,
    mut pType: *mut *const WCHAR,
    mut nType: *mut ::core::ffi::c_int,
) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_ISAXAttributes(iface);
    WINE_FIXME!("(%p)->(%s:%d %s:%d %p %p): stub\n", This, debugstr_wn(pUri, nUri), nUri, debugstr_wn(pLocalName, nLocalName), nLocalName, pType, nType);
    return E_NOTIMPL;
}

unsafe extern "system" fn SAXAttributes_getTypeFromQName(iface: *mut ISAXAttributes, pQName: *const WCHAR, nQName: i32, pType: *mut *const WCHAR, nType: *mut i32) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_ISAXAttributes(iface);
    WINE_FIXME!("(%p)->(%s:%d %p %p): stub\n", This, debugstr_wn(pQName, nQName), nQName, pType, nType);
    return E_NOTIMPL;
}

unsafe extern "system" fn SAXAttributes_getValue(iface: *mut ISAXAttributes, index: i32, value: *mut *const WCHAR, len: *mut i32) -> HRESULT {
    let This: *mut mxattributes = impl_from_ISAXAttributes(iface);

    if index >= (*This).length {
        return E_INVALIDARG;
    }

    if (value.is_null() || len.is_null())
        && ((*This).class_version as u32 == MSXML_DEFAULT as u32
            || (*This).class_version as u32 == MSXML3 as u32)
    {
        return E_POINTER;
    }

    *value = (*(*This).attr.offset(index as isize)).value as *const WCHAR;
    *len = SysStringLen((*(*This).attr.offset(index as isize)).value) as i32;

    return S_OK;
}

unsafe extern "system" fn SAXAttributes_getValueFromName(iface: *mut ISAXAttributes, uri: *const WCHAR, uri_len: core::ffi::c_int, name: *const WCHAR, name_len: core::ffi::c_int, value: *mut *const WCHAR, value_len: *mut core::ffi::c_int) -> HRESULT {
    let This: *mut mxattributes = impl_from_ISAXAttributes(iface);
    let mut hr: HRESULT = 0;
    let mut index: core::ffi::c_int = 0;

    if uri.is_null() || name.is_null() || value.is_null() || value_len.is_null() {
        return if (*This).class_version as core::ffi::c_uint == MSXML_DEFAULT as core::ffi::c_uint
            || (*This).class_version as core::ffi::c_uint == MSXML3 as core::ffi::c_uint
        {
            E_POINTER
        } else {
            E_INVALIDARG
        };
    }

    hr = ISAXAttributes_getIndexFromName(iface, uri, uri_len, name, name_len, core::ptr::addr_of_mut!(index));
    if hr == S_OK {
        hr = ISAXAttributes_getValue(iface, index, value, value_len);
    }

    return hr;
}
unsafe extern "system" fn SAXAttributes_getValueFromQName(iface: *mut ISAXAttributes, qname: *const WCHAR, qname_len: ::core::ffi::c_int, value: *mut *const WCHAR, value_len: *mut ::core::ffi::c_int) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_ISAXAttributes(iface);
    let mut hr: HRESULT = 0;
    let mut index: ::core::ffi::c_int = 0;

    TRACE!(
        "(%p)->(%s:%d %p %p)\n",
        This,
        debugstr_wn(qname, qname_len),
        qname_len,
        value,
        value_len
    );

    if qname.is_null() || value.is_null() || value_len.is_null() {
        return if (*This).class_version as ::core::ffi::c_uint == MSXML_DEFAULT as ::core::ffi::c_uint
            || (*This).class_version as ::core::ffi::c_uint == MSXML3 as ::core::ffi::c_uint
        {
            E_POINTER
        } else {
            E_INVALIDARG
        };
    }

    hr = ISAXAttributes_getIndexFromQName(iface, qname, qname_len, core::ptr::addr_of_mut!(index));
    if hr == S_OK {
        hr = ISAXAttributes_getValue(iface, index, value, value_len);
    }

    return hr;
}

unsafe extern "system" fn VBSAXAttributes_QueryInterface(
    mut iface: *mut IVBSAXAttributes,
    riid: *const IID,
    mut ppvObject: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    WINE_TRACE!("%p %s %p\n", This, debugstr_guid(riid as *const _GUID), ppvObject);
    return ISAXAttributes_QueryInterface(&raw mut (*This).ISAXAttributes_iface, riid, ppvObject);
}

unsafe extern "system" fn VBSAXAttributes_AddRef(iface: *mut IVBSAXAttributes) -> ULONG {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    return ISAXAttributes_AddRef(core::ptr::addr_of_mut!((*This).ISAXAttributes_iface));
}

unsafe extern "system" fn VBSAXAttributes_Release(iface: *mut IVBSAXAttributes) -> ULONG {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    return ISAXAttributes_Release(core::ptr::addr_of_mut!((*This).ISAXAttributes_iface));
}

unsafe extern "system" fn VBSAXAttributes_GetTypeInfoCount(
    mut iface: *mut IVBSAXAttributes,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);

    *pctinfo = 1;

    return S_OK;
}

unsafe extern "system" fn VBSAXAttributes_GetTypeInfo(
    iface: *mut IVBSAXAttributes,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    return get_typeinfo(IVBSAXAttributes_tid, ppTInfo);
}
unsafe extern "system" fn VBSAXAttributes_GetIDsOfNames(
    mut iface: *mut IVBSAXAttributes,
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
    hr = get_typeinfo(IVBSAXAttributes_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn VBSAXAttributes_Invoke(
    mut iface: *mut IVBSAXAttributes,
    mut dispIdMember: DISPID,
    riid: *const IID,
    mut lcid: LCID,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IVBSAXAttributes_tid, &raw mut typeinfo);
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

unsafe extern "system" fn VBSAXAttributes_get_length(iface: *mut IVBSAXAttributes, len: *mut i32) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    return ISAXAttributes_getLength(core::ptr::addr_of_mut!((*This).ISAXAttributes_iface), len);
}

unsafe extern "system" fn VBSAXAttributes_getURI(iface: *mut IVBSAXAttributes, index: i32, uri: *mut BSTR) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    let mut uriW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT = 0;
    let mut len: i32 = 0;

    if uri.is_null() {
        return E_POINTER;
    }

    *uri = core::ptr::null_mut();
    hr = ISAXAttributes_getURI(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        index,
        core::ptr::addr_of_mut!(uriW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(uriW, len, uri);
}

unsafe extern "system" fn VBSAXAttributes_getLocalName(iface: *mut IVBSAXAttributes, index: i32, name: *mut BSTR) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    let mut nameW: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut hr: HRESULT;
    let mut len: i32 = 0;

    if name.is_null() {
        return E_POINTER;
    }

    *name = core::ptr::null_mut::<OLECHAR>();
    hr = ISAXAttributes_getLocalName(core::ptr::addr_of_mut!((*This).ISAXAttributes_iface), index, core::ptr::addr_of_mut!(nameW), core::ptr::addr_of_mut!(len));
    if hr < 0 {
        return hr;
    }

    return return_bstrn(nameW, len, name);
}

unsafe extern "system" fn VBSAXAttributes_getQName(iface: *mut IVBSAXAttributes, index: i32, qname: *mut BSTR) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    let mut qnameW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT = 0;
    let mut len: i32 = 0;
    TRACE!("(%p)->(%d %p)\n", This, index, qname);
    if qname.is_null() {
        return E_POINTER;
    }
    *qname = core::ptr::null_mut();
    hr = ISAXAttributes_getQName(
        &raw mut (*This).ISAXAttributes_iface,
        index,
        &raw mut qnameW,
        &raw mut len,
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(qnameW, len, qname);
}

unsafe extern "system" fn VBSAXAttributes_getIndexFromName(iface: *mut IVBSAXAttributes, uri: BSTR, name: BSTR, index: *mut i32) -> HRESULT {
    let This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    return ISAXAttributes_getIndexFromName(core::ptr::addr_of_mut!((*This).ISAXAttributes_iface), uri as *const u16, SysStringLen(uri) as i32, name as *const u16, SysStringLen(name) as i32, index);
}

unsafe extern "system" fn VBSAXAttributes_getIndexFromQName(iface: *mut IVBSAXAttributes, qname: BSTR, index: *mut ::core::ffi::c_int) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    return ISAXAttributes_getIndexFromQName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        qname,
        SysStringLen(qname) as ::core::ffi::c_int,
        index,
    );
}

unsafe extern "system" fn VBSAXAttributes_getType(
    iface: *mut IVBSAXAttributes,
    index: i32,
    type_: *mut BSTR,
) -> HRESULT {
    let This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    let mut typeW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT;
    let mut len: i32 = core::mem::zeroed();

    if type_.is_null() {
        return E_POINTER;
    }

    *type_ = core::ptr::null_mut();
    hr = ISAXAttributes_getType(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        index,
        core::ptr::addr_of_mut!(typeW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(typeW, len, type_);
}

unsafe extern "system" fn VBSAXAttributes_getTypeFromName(
    iface: *mut IVBSAXAttributes,
    uri: BSTR,
    name: BSTR,
    type_0: *mut BSTR,
) -> HRESULT {
    let This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    let mut typeW: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut len: core::ffi::c_int = 0;
    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_w(uri as *const WCHAR), debugstr_w(name as *const WCHAR), type_0);
    if type_0.is_null() {
        return E_POINTER;
    }
    *type_0 = core::ptr::null_mut::<OLECHAR>();
    hr = ISAXAttributes_getTypeFromName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        uri as *const WCHAR,
        SysStringLen(uri) as core::ffi::c_int,
        name as *const WCHAR,
        SysStringLen(name) as core::ffi::c_int,
        core::ptr::addr_of_mut!(typeW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }
    return return_bstrn(typeW, len, type_0);
}

unsafe extern "system" fn VBSAXAttributes_getTypeFromQName(iface: *mut IVBSAXAttributes, qname: BSTR, type_0: *mut BSTR) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    let mut typeW: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut len: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(qname as *const WCHAR), type_0);
    if type_0.is_null() {
        return E_POINTER;
    }
    *type_0 = core::ptr::null_mut::<OLECHAR>();
    hr = ISAXAttributes_getTypeFromQName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        qname as *const WCHAR,
        SysStringLen(qname) as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(typeW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }
    return return_bstrn(typeW, len, type_0);
}

unsafe extern "system" fn VBSAXAttributes_getValue(iface: *mut IVBSAXAttributes, index: c_int, value: *mut BSTR) -> HRESULT {
    let This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    let mut valueW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT = 0;
    let mut len: c_int = 0;

    if value.is_null() {
        return E_POINTER;
    }

    *value = core::ptr::null_mut();
    hr = ISAXAttributes_getValue(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        index,
        core::ptr::addr_of_mut!(valueW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(valueW, len, value);
}

unsafe extern "system" fn VBSAXAttributes_getValueFromName(
    mut iface: *mut IVBSAXAttributes,
    mut uri: BSTR,
    mut name: BSTR,
    mut value: *mut BSTR,
) -> HRESULT {
    let mut This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    let mut valueW: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut len: core::ffi::c_int = 0;
    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_w(uri as *const WCHAR), debugstr_w(name as *const WCHAR), value);
    if value.is_null() {
        return E_POINTER;
    }
    *value = core::ptr::null_mut::<OLECHAR>();
    hr = ISAXAttributes_getValueFromName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        uri as *const WCHAR,
        SysStringLen(uri) as core::ffi::c_int,
        name as *const WCHAR,
        SysStringLen(name) as core::ffi::c_int,
        core::ptr::addr_of_mut!(valueW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }
    return return_bstrn(valueW, len, value);
}

unsafe extern "system" fn VBSAXAttributes_getValueFromQName(iface: *mut IVBSAXAttributes, qname: BSTR, value: *mut BSTR) -> HRESULT {
    let This: *mut mxattributes = impl_from_IVBSAXAttributes(iface);
    let mut valueW: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT = 0;
    let mut len: i32 = 0;

    if value.is_null() {
        return E_POINTER;
    }

    *value = core::ptr::null_mut();
    hr = ISAXAttributes_getValueFromQName(
        core::ptr::addr_of_mut!((*This).ISAXAttributes_iface),
        qname as *const WCHAR,
        SysStringLen(qname) as i32,
        core::ptr::addr_of_mut!(valueW),
        core::ptr::addr_of_mut!(len),
    );
    if hr < 0 {
        return hr;
    }

    return return_bstrn(valueW, len, value);
}
#[no_mangle]
pub unsafe extern "C" fn SAXAttributes_create(version: MSXML_VERSION, ppObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let default_count: i32 = 10;
    let mut This: *mut mxattributes;

    This = malloc(core::mem::size_of::<mxattributes>()) as *mut mxattributes;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IMXAttributes_iface.lpVtbl = core::ptr::addr_of!(MXAttributesVtbl) as *const _;
    (*This).ISAXAttributes_iface.lpVtbl = core::ptr::addr_of!(SAXAttributesVtbl) as *const _;
    (*This).IVBSAXAttributes_iface.lpVtbl = core::ptr::addr_of!(VBSAXAttributesVtbl) as *const _;
    (*This).ref_ = 1;

    (*This).class_version = version;

    (*This).attr = malloc((default_count as usize) * core::mem::size_of::<mxattribute>()) as *mut mxattribute;
    (*This).length = 0;
    (*This).allocated = default_count;

    *ppObj = core::ptr::addr_of_mut!((*This).IMXAttributes_iface) as *mut core::ffi::c_void;

    init_dispex(
        core::ptr::addr_of_mut!((*This).dispex),
        core::ptr::addr_of_mut!((*This).IMXAttributes_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(mxattrs_dispex),
    );

    return S_OK;
}

// COM vtable tables — generated from mxwriter.c by vtbl_gen.py
/// mxwriter.c:1148 `static const IMXWriterVtbl MXWriterVtbl`  (slot order: rust:types_amd64.rs)
pub static MXWriterVtbl: IMXWriterVtbl = IMXWriterVtbl {
    QueryInterface: Some(mxwriter_QueryInterface),
    AddRef: Some(mxwriter_AddRef),
    Release: Some(mxwriter_Release),
    GetTypeInfoCount: Some(mxwriter_GetTypeInfoCount),
    GetTypeInfo: Some(mxwriter_GetTypeInfo),
    GetIDsOfNames: Some(mxwriter_GetIDsOfNames),
    Invoke: Some(mxwriter_Invoke),
    put_output: Some(mxwriter_put_output),
    get_output: Some(mxwriter_get_output),
    put_encoding: Some(mxwriter_put_encoding),
    get_encoding: Some(mxwriter_get_encoding),
    put_byteOrderMark: Some(mxwriter_put_byteOrderMark),
    get_byteOrderMark: Some(mxwriter_get_byteOrderMark),
    put_indent: Some(mxwriter_put_indent),
    get_indent: Some(mxwriter_get_indent),
    put_standalone: Some(mxwriter_put_standalone),
    get_standalone: Some(mxwriter_get_standalone),
    put_omitXMLDeclaration: Some(mxwriter_put_omitXMLDeclaration),
    get_omitXMLDeclaration: Some(mxwriter_get_omitXMLDeclaration),
    put_version: Some(mxwriter_put_version),
    get_version: Some(mxwriter_get_version),
    put_disableOutputEscaping: Some(mxwriter_put_disableOutputEscaping),
    get_disableOutputEscaping: Some(mxwriter_get_disableOutputEscaping),
    flush: Some(mxwriter_flush),
};

/// mxwriter.c:1489 `static const ISAXContentHandlerVtbl SAXContentHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static SAXContentHandlerVtbl: ISAXContentHandlerVtbl = ISAXContentHandlerVtbl {
    QueryInterface: Some(SAXContentHandler_QueryInterface),
    AddRef: Some(SAXContentHandler_AddRef),
    Release: Some(SAXContentHandler_Release),
    putDocumentLocator: Some(SAXContentHandler_putDocumentLocator),
    startDocument: Some(SAXContentHandler_startDocument),
    endDocument: Some(SAXContentHandler_endDocument),
    startPrefixMapping: Some(SAXContentHandler_startPrefixMapping),
    endPrefixMapping: Some(SAXContentHandler_endPrefixMapping),
    startElement: Some(SAXContentHandler_startElement),
    endElement: Some(SAXContentHandler_endElement),
    characters: Some(SAXContentHandler_characters),
    ignorableWhitespace: Some(SAXContentHandler_ignorableWhitespace),
    processingInstruction: Some(SAXContentHandler_processingInstruction),
    skippedEntity: Some(SAXContentHandler_skippedEntity),
};

/// mxwriter.c:1651 `static const ISAXLexicalHandlerVtbl SAXLexicalHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static SAXLexicalHandlerVtbl: ISAXLexicalHandlerVtbl = ISAXLexicalHandlerVtbl {
    QueryInterface: Some(SAXLexicalHandler_QueryInterface),
    AddRef: Some(SAXLexicalHandler_AddRef),
    Release: Some(SAXLexicalHandler_Release),
    startDTD: Some(SAXLexicalHandler_startDTD),
    endDTD: Some(SAXLexicalHandler_endDTD),
    startEntity: Some(SAXLexicalHandler_startEntity),
    endEntity: Some(SAXLexicalHandler_endEntity),
    startCDATA: Some(SAXLexicalHandler_startCDATA),
    endCDATA: Some(SAXLexicalHandler_endCDATA),
    comment: Some(SAXLexicalHandler_comment),
};

/// mxwriter.c:1809 `static const ISAXDeclHandlerVtbl SAXDeclHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static SAXDeclHandlerVtbl: ISAXDeclHandlerVtbl = ISAXDeclHandlerVtbl {
    QueryInterface: Some(SAXDeclHandler_QueryInterface),
    AddRef: Some(SAXDeclHandler_AddRef),
    Release: Some(SAXDeclHandler_Release),
    elementDecl: Some(SAXDeclHandler_elementDecl),
    attributeDecl: Some(SAXDeclHandler_attributeDecl),
    internalEntityDecl: Some(SAXDeclHandler_internalEntityDecl),
    externalEntityDecl: Some(SAXDeclHandler_externalEntityDecl),
};

/// mxwriter.c:1917 `static const IVBSAXDeclHandlerVtbl VBSAXDeclHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static VBSAXDeclHandlerVtbl: IVBSAXDeclHandlerVtbl = IVBSAXDeclHandlerVtbl {
    QueryInterface: Some(VBSAXDeclHandler_QueryInterface),
    AddRef: Some(VBSAXDeclHandler_AddRef),
    Release: Some(VBSAXDeclHandler_Release),
    GetTypeInfoCount: Some(VBSAXDeclHandler_GetTypeInfoCount),
    GetTypeInfo: Some(VBSAXDeclHandler_GetTypeInfo),
    GetIDsOfNames: Some(VBSAXDeclHandler_GetIDsOfNames),
    Invoke: Some(VBSAXDeclHandler_Invoke),
    elementDecl: Some(VBSAXDeclHandler_elementDecl),
    attributeDecl: Some(VBSAXDeclHandler_attributeDecl),
    internalEntityDecl: Some(VBSAXDeclHandler_internalEntityDecl),
    externalEntityDecl: Some(VBSAXDeclHandler_externalEntityDecl),
};

/// mxwriter.c:2044 `static const IVBSAXLexicalHandlerVtbl VBSAXLexicalHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static VBSAXLexicalHandlerVtbl: IVBSAXLexicalHandlerVtbl = IVBSAXLexicalHandlerVtbl {
    QueryInterface: Some(VBSAXLexicalHandler_QueryInterface),
    AddRef: Some(VBSAXLexicalHandler_AddRef),
    Release: Some(VBSAXLexicalHandler_Release),
    GetTypeInfoCount: Some(VBSAXLexicalHandler_GetTypeInfoCount),
    GetTypeInfo: Some(VBSAXLexicalHandler_GetTypeInfo),
    GetIDsOfNames: Some(VBSAXLexicalHandler_GetIDsOfNames),
    Invoke: Some(VBSAXLexicalHandler_Invoke),
    startDTD: Some(VBSAXLexicalHandler_startDTD),
    endDTD: Some(VBSAXLexicalHandler_endDTD),
    startEntity: Some(VBSAXLexicalHandler_startEntity),
    endEntity: Some(VBSAXLexicalHandler_endEntity),
    startCDATA: Some(VBSAXLexicalHandler_startCDATA),
    endCDATA: Some(VBSAXLexicalHandler_endCDATA),
    comment: Some(VBSAXLexicalHandler_comment),
};

/// mxwriter.c:2263 `static const IVBSAXContentHandlerVtbl VBSAXContentHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static VBSAXContentHandlerVtbl: IVBSAXContentHandlerVtbl = IVBSAXContentHandlerVtbl {
    QueryInterface: Some(VBSAXContentHandler_QueryInterface),
    AddRef: Some(VBSAXContentHandler_AddRef),
    Release: Some(VBSAXContentHandler_Release),
    GetTypeInfoCount: Some(VBSAXContentHandler_GetTypeInfoCount),
    GetTypeInfo: Some(VBSAXContentHandler_GetTypeInfo),
    GetIDsOfNames: Some(VBSAXContentHandler_GetIDsOfNames),
    Invoke: Some(VBSAXContentHandler_Invoke),
    putref_documentLocator: Some(VBSAXContentHandler_putref_documentLocator),
    startDocument: Some(VBSAXContentHandler_startDocument),
    endDocument: Some(VBSAXContentHandler_endDocument),
    startPrefixMapping: Some(VBSAXContentHandler_startPrefixMapping),
    endPrefixMapping: Some(VBSAXContentHandler_endPrefixMapping),
    startElement: Some(VBSAXContentHandler_startElement),
    endElement: Some(VBSAXContentHandler_endElement),
    characters: Some(VBSAXContentHandler_characters),
    ignorableWhitespace: Some(VBSAXContentHandler_ignorableWhitespace),
    processingInstruction: Some(VBSAXContentHandler_processingInstruction),
    skippedEntity: Some(VBSAXContentHandler_skippedEntity),
};

/// mxwriter.c:2357 `static const ISAXDTDHandlerVtbl SAXDTDHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static SAXDTDHandlerVtbl: ISAXDTDHandlerVtbl = ISAXDTDHandlerVtbl {
    QueryInterface: Some(SAXDTDHandler_QueryInterface),
    AddRef: Some(SAXDTDHandler_AddRef),
    Release: Some(SAXDTDHandler_Release),
    notationDecl: Some(SAXDTDHandler_notationDecl),
    unparsedEntityDecl: Some(SAXDTDHandler_unparsedEntityDecl),
};

/// mxwriter.c:2437 `static const IVBSAXDTDHandlerVtbl VBSAXDTDHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static VBSAXDTDHandlerVtbl: IVBSAXDTDHandlerVtbl = IVBSAXDTDHandlerVtbl {
    QueryInterface: Some(VBSAXDTDHandler_QueryInterface),
    AddRef: Some(VBSAXDTDHandler_AddRef),
    Release: Some(VBSAXDTDHandler_Release),
    GetTypeInfoCount: Some(VBSAXDTDHandler_GetTypeInfoCount),
    GetTypeInfo: Some(VBSAXDTDHandler_GetTypeInfo),
    GetIDsOfNames: Some(VBSAXDTDHandler_GetIDsOfNames),
    Invoke: Some(VBSAXDTDHandler_Invoke),
    notationDecl: Some(VBSAXDTDHandler_notationDecl),
    unparsedEntityDecl: Some(VBSAXDTDHandler_unparsedEntityDecl),
};

/// mxwriter.c:2492 `static const ISAXErrorHandlerVtbl SAXErrorHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static SAXErrorHandlerVtbl: ISAXErrorHandlerVtbl = ISAXErrorHandlerVtbl {
    QueryInterface: Some(SAXErrorHandler_QueryInterface),
    AddRef: Some(SAXErrorHandler_AddRef),
    Release: Some(SAXErrorHandler_Release),
    error: Some(SAXErrorHandler_error),
    fatalError: Some(SAXErrorHandler_fatalError),
    ignorableWarning: Some(SAXErrorHandler_ignorableWarning),
};

/// mxwriter.c:2565 `static const IVBSAXErrorHandlerVtbl VBSAXErrorHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static VBSAXErrorHandlerVtbl: IVBSAXErrorHandlerVtbl = IVBSAXErrorHandlerVtbl {
    QueryInterface: Some(VBSAXErrorHandler_QueryInterface),
    AddRef: Some(VBSAXErrorHandler_AddRef),
    Release: Some(VBSAXErrorHandler_Release),
    GetTypeInfoCount: Some(VBSAXErrorHandler_GetTypeInfoCount),
    GetTypeInfo: Some(VBSAXErrorHandler_GetTypeInfo),
    GetIDsOfNames: Some(VBSAXErrorHandler_GetIDsOfNames),
    Invoke: Some(VBSAXErrorHandler_Invoke),
    error: Some(VBSAXErrorHandler_error),
    fatalError: Some(VBSAXErrorHandler_fatalError),
    ignorableWarning: Some(VBSAXErrorHandler_ignorableWarning),
};

/// mxwriter.c:2948 `static const IMXAttributesVtbl MXAttributesVtbl`  (slot order: rust:types_amd64.rs)
pub static MXAttributesVtbl: IMXAttributesVtbl = IMXAttributesVtbl {
    QueryInterface: Some(MXAttributes_QueryInterface),
    AddRef: Some(MXAttributes_AddRef),
    Release: Some(MXAttributes_Release),
    GetTypeInfoCount: Some(MXAttributes_GetTypeInfoCount),
    GetTypeInfo: Some(MXAttributes_GetTypeInfo),
    GetIDsOfNames: Some(MXAttributes_GetIDsOfNames),
    Invoke: Some(MXAttributes_Invoke),
    addAttribute: Some(MXAttributes_addAttribute),
    addAttributeFromIndex: Some(MXAttributes_addAttributeFromIndex),
    clear: Some(MXAttributes_clear),
    removeAttribute: Some(MXAttributes_removeAttribute),
    setAttribute: Some(MXAttributes_setAttribute),
    setAttributes: Some(MXAttributes_setAttributes),
    setLocalName: Some(MXAttributes_setLocalName),
    setQName: Some(MXAttributes_setQName),
    setType: Some(MXAttributes_setType),
    setURI: Some(MXAttributes_setURI),
    setValue: Some(MXAttributes_setValue),
};

/// mxwriter.c:3222 `static const ISAXAttributesVtbl SAXAttributesVtbl`  (slot order: rust:types_amd64.rs)
pub static SAXAttributesVtbl: ISAXAttributesVtbl = ISAXAttributesVtbl {
    QueryInterface: Some(SAXAttributes_QueryInterface),
    AddRef: Some(SAXAttributes_AddRef),
    Release: Some(SAXAttributes_Release),
    getLength: Some(SAXAttributes_getLength),
    getURI: Some(SAXAttributes_getURI),
    getLocalName: Some(SAXAttributes_getLocalName),
    getQName: Some(SAXAttributes_getQName),
    getName: Some(SAXAttributes_getName),
    getIndexFromName: Some(SAXAttributes_getIndexFromName),
    getIndexFromQName: Some(SAXAttributes_getIndexFromQName),
    getType: Some(SAXAttributes_getType),
    getTypeFromName: Some(SAXAttributes_getTypeFromName),
    getTypeFromQName: Some(SAXAttributes_getTypeFromQName),
    getValue: Some(SAXAttributes_getValue),
    getValueFromName: Some(SAXAttributes_getValueFromName),
    getValueFromQName: Some(SAXAttributes_getValueFromQName),
};

/// mxwriter.c:3543 `static const IVBSAXAttributesVtbl VBSAXAttributesVtbl`  (slot order: rust:types_amd64.rs)
pub static VBSAXAttributesVtbl: IVBSAXAttributesVtbl = IVBSAXAttributesVtbl {
    QueryInterface: Some(VBSAXAttributes_QueryInterface),
    AddRef: Some(VBSAXAttributes_AddRef),
    Release: Some(VBSAXAttributes_Release),
    GetTypeInfoCount: Some(VBSAXAttributes_GetTypeInfoCount),
    GetTypeInfo: Some(VBSAXAttributes_GetTypeInfo),
    GetIDsOfNames: Some(VBSAXAttributes_GetIDsOfNames),
    Invoke: Some(VBSAXAttributes_Invoke),
    get_length: Some(VBSAXAttributes_get_length),
    getURI: Some(VBSAXAttributes_getURI),
    getLocalName: Some(VBSAXAttributes_getLocalName),
    getQName: Some(VBSAXAttributes_getQName),
    getIndexFromName: Some(VBSAXAttributes_getIndexFromName),
    getIndexFromQName: Some(VBSAXAttributes_getIndexFromQName),
    getType: Some(VBSAXAttributes_getType),
    getTypeFromName: Some(VBSAXAttributes_getTypeFromName),
    getTypeFromQName: Some(VBSAXAttributes_getTypeFromQName),
    getValue: Some(VBSAXAttributes_getValue),
    getValueFromName: Some(VBSAXAttributes_getValueFromName),
    getValueFromQName: Some(VBSAXAttributes_getValueFromQName),
};
