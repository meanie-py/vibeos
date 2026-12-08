use crate::xmllite::reader::get_code_page;
use crate::xmllite::reader::get_encoding_from_codepage;
use crate::xmllite::reader::get_encoding_name;
use crate::xmllite::reader::is_namechar;
use crate::xmllite::reader::is_namestartchar;
use crate::xmllite::reader::is_ncnamechar;
use crate::xmllite::reader::is_pubchar;
use crate::xmllite::reader::parse_encoding_name;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0A6EE9F1CD00: [u16; 11] = [
    0x0073u16, 0x0074, 0x0061, 0x006E, 0x0064, 0x0061, 0x006C, 0x006F, 0x006E, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_1F5E3113EC92: [u16; 3] = [0x003Cu16, 0x002F, 0x0000];
pub static RUSTCONV_WSTR_2A9A62982560: [u16; 3] = [0x003Cu16, 0x003F, 0x0000];
pub static RUSTCONV_WSTR_2E5001BAD58E: [u16; 9] = [0x0020u16, 0x0050, 0x0055, 0x0042, 0x004C, 0x0049, 0x0043, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_3ABFFC2BA08F: [u16; 10] = [0x003Cu16, 0x0021, 0x005B, 0x0043, 0x0044, 0x0041, 0x0054, 0x0041, 0x005B, 0x0000];
pub static RUSTCONV_WSTR_3C5E51FF7B23: [u16; 5] = [0x0026u16, 0x0067, 0x0074, 0x003B, 0x0000];
pub static RUSTCONV_WSTR_3ED39A5B9164: [u16; 11] = [
    0x003Cu16, 0x0021, 0x0044, 0x004F, 0x0043, 0x0054, 0x0059, 0x0050, 0x0045, 0x0020,
    0x0000,
];
pub static RUSTCONV_WSTR_415A7A584334: [u16; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_48B06AB93347: [u16; 5] = [0x0026u16, 0x006C, 0x0074, 0x003B, 0x0000];
pub static RUSTCONV_WSTR_4A633A0962CC: [u16; 4] = [0x002Du16, 0x002D, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_4C07E874F88B: [u16; 14] = [
    0x0020u16, 0x0073, 0x0074, 0x0061, 0x006E, 0x0064, 0x0061, 0x006C, 0x006F, 0x006E,
    0x0065, 0x003D, 0x0022, 0x0000,
];
pub static RUSTCONV_WSTR_4D70F4A881C7: [u16; 2] = [0x003Au16, 0x0000];
pub static RUSTCONV_WSTR_5B90567003D2: [u16; 7] = [0x0026u16, 0x0023, 0x0078, 0x0025, 0x0078, 0x003B, 0x0000];
pub static RUSTCONV_WSTR_6392234AD10A: [u16; 11] = [
    0x0020u16, 0x0065, 0x006E, 0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x003D,
    0x0000,
];
pub static RUSTCONV_WSTR_63D562C9CB74: [u16; 6] = [0x0026u16, 0x0061, 0x006D, 0x0070, 0x003B, 0x0000];
pub static RUSTCONV_WSTR_6D1618CC9381: [u16; 4] = [0x0079u16, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_72BDF4B795E9: [u16; 8] = [0x0064u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_7738C36C251C: [u16; 7] = [0x0079u16, 0x0065, 0x0073, 0x0022, 0x003F, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_79F036CF0D9B: [u16; 3] = [0x003Fu16, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_80E09B2F645F: [u16; 3] = [0x000Du16, 0x000A, 0x0000];
pub static RUSTCONV_WSTR_83434F631E6C: [u16; 7] = [0x0020u16, 0x0078, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_8B4170959575: [u16; 9] = [0x0020u16, 0x0053, 0x0059, 0x0053, 0x0054, 0x0045, 0x004D, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_90BDB603B3E6: [u16; 4] = [0x0020u16, 0x002F, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_A2FF2DDCAEDE: [u16; 3] = [0x0020u16, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_A448C306F447: [u16; 6] = [0x006Eu16, 0x006F, 0x0022, 0x003F, 0x003E, 0x0000];
pub static RUSTCONV_WSTR_BA835B9CE950: [u16; 7] = [0x0026u16, 0x0023, 0x0078, 0x0025, 0x0058, 0x003B, 0x0000];
pub static RUSTCONV_WSTR_C0C3C6C72909: [u16; 6] = [0x0073u16, 0x0070, 0x0061, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_C8EDD75B0565: [u16; 6] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_CF71D260620F: [u16; 9] = [0x0070u16, 0x0072, 0x0065, 0x0073, 0x0065, 0x0072, 0x0076, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_D9E1D91D1608: [u16; 20] = [
    0x003Cu16, 0x003F, 0x0078, 0x006D, 0x006C, 0x0020, 0x0076, 0x0065, 0x0072, 0x0073,
    0x0069, 0x006F, 0x006E, 0x003D, 0x0022, 0x0031, 0x002E, 0x0030, 0x0022, 0x0000,
];
pub static RUSTCONV_WSTR_EEA078F18CE7: [u16; 5] = [0x003Cu16, 0x0021, 0x002D, 0x002D, 0x0000];
pub static RUSTCONV_WSTR_F5411BD97DAA: [u16; 4] = [0x005Du16, 0x005D, 0x003E, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IXmlWriterOutput: GUID = _GUID {
    Data1: 0xc1131708 as ::core::ffi::c_uint,
    Data2: 0xf59 as ::core::ffi::c_ushort,
    Data3: 0x477f as ::core::ffi::c_ushort,
    Data4: [
        0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut xmlnsuriW: [WCHAR; 30] = unsafe {
    ::core::mem::transmute::<
        [u8; 60],
        [WCHAR; 30],
    >(
        *b"h\0t\0t\0p\0:\0/\0/\0w\0w\0w\0.\0w\x003\0.\0o\0r\0g\0/\x002\x000\x000\x000\0/\0x\0m\0l\0n\0s\0/\0\0\0",
    )
};

// WINE_DEFAULT_DEBUG_CHANNEL(xmllite)

// DEFINE_GUID(IID_IXmlWriterOutput, ...)

#[repr(C)]
pub struct output_buffer {
    pub data: *mut i8,
    pub allocated: u32,
    pub written: u32,
    pub codepage: UINT,
}

pub type XmlWriterState = i32;
pub const XmlWriterState_Initial: i32 = 0; // output is not set yet
pub const XmlWriterState_Ready: i32 = 1; // SetOutput() was called, ready to start
pub const XmlWriterState_InvalidEncoding: i32 = 2; // SetOutput() was called, but output had invalid encoding
pub const XmlWriterState_PIDocStarted: i32 = 3; // document was started with manually added 'xml' PI
pub const XmlWriterState_DocStarted: i32 = 4; // document was started with WriteStartDocument()
pub const XmlWriterState_ElemStarted: i32 = 5; // writing element
pub const XmlWriterState_Content: i32 = 6; // content is accepted at this point
pub const XmlWriterState_DocClosed: i32 = 7; // WriteEndDocument was called

#[repr(C)]
pub struct xmlwriteroutput {
    pub IXmlWriterOutput_iface: IXmlWriterOutput,
    pub ref_: LONG,
    pub output: *mut IUnknown,
    pub stream: *mut ISequentialStream,
    pub imalloc: *mut IMalloc,
    pub encoding: xml_encoding,
    pub encoding_name: *mut WCHAR, // exactly as specified on output creation
    pub buffer: output_buffer,
    // C bitfield `DWORD written : 1;` stored as bit 0 of `bitfields`
    pub bitfields: DWORD,
}
pub type PXMLWRITEROUTPUT = *mut xmlwriteroutput;

/// The C's `DWORD x : 1` bitfields, packed in `bitfields` as the C lays them out (bit 0 first).
#[allow(dead_code)]
impl xmlwriteroutput {
    #[inline] pub fn written(&self) -> DWORD { (self.bitfields >> 0) & 1 }
    #[inline] pub fn set_written(&mut self, v: DWORD) {
        self.bitfields = (self.bitfields & !(1 << 0)) | ((v & 1) << 0);
    }
}

#[repr(C)]
pub struct element {
    pub entry: list,
    pub qname: *mut WCHAR,
    pub len: u32, // qname length in chars
    pub ns: list,
}

#[repr(C)]
pub struct ns {
    pub entry: list,
    pub prefix: *mut WCHAR,
    pub prefix_len: i32,
    pub uri: *mut WCHAR,
    pub emitted: BOOL,
    pub element: *mut element,
}

#[repr(C)]
pub struct _xmlwriter {
    pub IXmlWriter_iface: IXmlWriter,
    pub ref_: LONG,
    pub imalloc: *mut IMalloc,
    pub output: *mut xmlwriteroutput,
    pub indent_level: u32,
    pub indent: BOOL,
    pub bom: BOOL,
    pub omitxmldecl: BOOL,
    pub conformance: XmlConformanceLevel,
    pub state: XmlWriterState,
    pub elements: list,
    // C bitfields: bit 0 = bomwritten, bit 1 = starttagopen, bit 2 = textnode
    pub bitfields: DWORD,
}
pub type xmlwriter = _xmlwriter;

/// The C's `DWORD x : 1` bitfields, packed in `bitfields` as the C lays them out (bit 0 first).
#[allow(dead_code)]
impl _xmlwriter {
    #[inline] pub fn bomwritten(&self) -> DWORD { (self.bitfields >> 0) & 1 }
    #[inline] pub fn set_bomwritten(&mut self, v: DWORD) {
        self.bitfields = (self.bitfields & !(1 << 0)) | ((v & 1) << 0);
    }
    #[inline] pub fn starttagopen(&self) -> DWORD { (self.bitfields >> 1) & 1 }
    #[inline] pub fn set_starttagopen(&mut self, v: DWORD) {
        self.bitfields = (self.bitfields & !(1 << 1)) | ((v & 1) << 1);
    }
    #[inline] pub fn textnode(&self) -> DWORD { (self.bitfields >> 2) & 1 }
    #[inline] pub fn set_textnode(&mut self, v: DWORD) {
        self.bitfields = (self.bitfields & !(1 << 2)) | ((v & 1) << 2);
    }
}

unsafe extern "C" fn impl_from_IXmlWriter(iface: *mut IXmlWriter) -> *mut xmlwriter {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(xmlwriter, IXmlWriter_iface)) as *mut xmlwriter;
}

unsafe extern "C" fn impl_from_IXmlWriterOutput(iface: *mut IXmlWriterOutput) -> *mut xmlwriteroutput {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(xmlwriteroutput, IXmlWriterOutput_iface)) as *mut xmlwriteroutput;
}

unsafe extern "C" fn debugstr_writer_prop(mut prop: XmlWriterProperty) -> *const i8 {
    static mut prop_names: [*const i8; 5] = [
        b"MultiLanguage\0".as_ptr() as *const i8,
        b"Indent\0".as_ptr() as *const i8,
        b"ByteOrderMark\0".as_ptr() as *const i8,
        b"OmitXmlDeclaration\0".as_ptr() as *const i8,
        b"ConformanceLevel\0".as_ptr() as *const i8,
    ];
    if prop as u32 > 4u32 /* _XmlWriterProperty_Last */ {
        return wine_dbg_sprintf(b"unknown property=%d\0".as_ptr() as *const i8, prop as u32);
    }
    return prop_names[prop as usize];
}

unsafe extern "C" fn writeroutput_alloc(output: *mut xmlwriteroutput, len: usize) -> *mut core::ffi::c_void {
    return m_alloc((*output).imalloc, len);
}

unsafe extern "C" fn writeroutput_free(output: *mut xmlwriteroutput, mem: *mut core::ffi::c_void) {
    m_free((*output).imalloc, mem);
}

unsafe extern "C" fn writeroutput_realloc(output: *mut xmlwriteroutput, mem: *mut core::ffi::c_void, len: usize) -> *mut core::ffi::c_void {
    return m_realloc((*output).imalloc, mem, len);
}

unsafe extern "C" fn writer_alloc(writer: *const xmlwriter, len: size_t) -> *mut ::core::ffi::c_void {
    return m_alloc((*writer).imalloc, len);
}

unsafe extern "C" fn writer_free(writer: *const xmlwriter, mem: *mut core::ffi::c_void) {
    m_free((*writer).imalloc, mem);
}

unsafe extern "C" fn is_empty_string(str: *const WCHAR) -> BOOL {
    return (str.is_null() || *str == 0) as BOOL;
}

unsafe extern "C" fn alloc_element(
    mut writer: *mut xmlwriter,
    mut prefix: *const WCHAR,
    mut local: *const WCHAR,
) -> *mut element {
    let mut ret: *mut element = core::ptr::null_mut::<element>();
    let mut len: i32 = 0;

    ret = writer_alloc(writer, core::mem::size_of::<element>()) as *mut element;
    if ret.is_null() {
        return ret;
    }

    len = if is_empty_string(prefix) != 0 {
        0
    } else {
        lstrlenW(prefix) + 1 /* ':' */
    };
    len += lstrlenW(local);

    (*ret).qname = writer_alloc(
        writer,
        ((len + 1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;

    if (*ret).qname.is_null() {
        writer_free(writer, ret as *mut core::ffi::c_void);
        return core::ptr::null_mut::<element>();
    }

    (*ret).len = len as core::ffi::c_uint;
    if is_empty_string(prefix) != 0 {
        *(*ret).qname.offset(0 as isize) = 0 as WCHAR;
    } else {
        lstrcpyW((*ret).qname, prefix);
        lstrcatW((*ret).qname, RUSTCONV_WSTR_4D70F4A881C7.as_ptr());
    }
    lstrcatW((*ret).qname, local);
    list_init(core::ptr::addr_of_mut!((*ret).ns));

    return ret;
}

unsafe extern "C" fn writer_free_element(mut writer: *mut xmlwriter, mut element: *mut element) {
    let mut ns: *mut ns = ::core::ptr::null_mut::<ns>();
    let mut ns2: *mut ns = ::core::ptr::null_mut::<ns>();
    ns = ((*element).ns.next as *mut u8).sub(core::mem::offset_of!(ns, entry)) as *mut ns;
    ns2 = ((*ns).entry.next as *mut u8).sub(core::mem::offset_of!(ns, entry)) as *mut ns;
    while core::ptr::addr_of_mut!((*ns).entry) != core::ptr::addr_of_mut!((*element).ns) {
        list_remove(core::ptr::addr_of_mut!((*ns).entry));
        writer_free(writer, (*ns).prefix as *mut core::ffi::c_void);
        writer_free(writer, (*ns).uri as *mut core::ffi::c_void);
        writer_free(writer, ns as *mut core::ffi::c_void);
        ns = ns2;
        ns2 = ((*ns).entry.next as *mut u8).sub(core::mem::offset_of!(ns, entry)) as *mut ns;
    }
    writer_free(writer, (*element).qname as *mut core::ffi::c_void);
    writer_free(writer, element as *mut core::ffi::c_void);
}

unsafe extern "C" fn writer_free_element_stack(writer: *mut xmlwriter) {
    let mut element: *mut element = ::core::ptr::null_mut::<element>();
    let mut element2: *mut element = ::core::ptr::null_mut::<element>();
    element = ((*writer).elements.next as *mut u8)
        .sub(core::mem::offset_of!(element, entry)) as *mut element;
    element2 = ((*element).entry.next as *mut u8)
        .sub(core::mem::offset_of!(element, entry)) as *mut element;
    while core::ptr::addr_of_mut!((*element).entry) != core::ptr::addr_of_mut!((*writer).elements) {
        list_remove(core::ptr::addr_of_mut!((*element).entry));
        writer_free_element(writer, element);
        element = element2;
        element2 = ((*element).entry.next as *mut u8)
            .sub(core::mem::offset_of!(element, entry)) as *mut element;
    }
}

unsafe extern "C" fn writer_push_element(writer: *mut xmlwriter, element: *mut element) {
    list_add_head(
        core::ptr::addr_of_mut!((*writer).elements),
        core::ptr::addr_of_mut!((*element).entry),
    );
}

unsafe extern "C" fn pop_element(writer: *mut xmlwriter) -> *mut element {
    let mut element: *mut element = (list_head(&raw mut (*writer).elements)
        as *mut u8)
        .sub(core::mem::offset_of!(element, entry)) as *mut element;
    if !element.is_null() {
        list_remove(&raw mut (*element).entry);
    }
    return element;
}

unsafe extern "C" fn writer_strndupW(writer: *const xmlwriter, str: *const WCHAR, mut len: ::core::ffi::c_int) -> *mut WCHAR {
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

    if str.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }

    if len == -1 {
        len = lstrlenW(str);
    }

    ret = writer_alloc(
        writer,
        ((len + 1) as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if !ret.is_null() {
        memcpy(
            ret as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
        );
        *ret.offset(len as isize) = 0 as WCHAR;
    }

    return ret;
}

unsafe extern "C" fn writer_strdupW(writer: *const xmlwriter, str: *const WCHAR) -> *mut WCHAR {
    return writer_strndupW(writer, str, -1);
}

unsafe extern "C" fn writer_push_ns(writer: *mut xmlwriter, prefix: *const WCHAR, prefix_len: i32, uri: *const WCHAR) -> *mut ns {
    let mut element: *mut element = core::ptr::null_mut::<element>();
    let mut ns: *mut ns = core::ptr::null_mut::<ns>();
    element = (list_head(core::ptr::addr_of_mut!((*writer).elements)) as *mut u8)
        .sub(core::mem::offset_of!(element, entry)) as *mut element;
    if element.is_null() {
        return core::ptr::null_mut::<ns>();
    }
    ns = writer_alloc(writer, core::mem::size_of::<ns>()) as *mut ns;
    if !ns.is_null() {
        (*ns).prefix = writer_strndupW(writer, prefix, prefix_len);
        (*ns).prefix_len = prefix_len;
        (*ns).uri = writer_strdupW(writer, uri);
        (*ns).emitted = (FALSE as i32);
        (*ns).element = element;
        list_add_tail(core::ptr::addr_of_mut!((*element).ns), core::ptr::addr_of_mut!((*ns).entry));
    }
    return ns;
}

unsafe extern "C" fn writer_find_ns_current(writer: *const xmlwriter, prefix: *const WCHAR, uri: *const WCHAR) -> *mut ns {
    let mut element: *mut element = core::ptr::null_mut::<element>();
    let mut ns: *mut ns = core::ptr::null_mut::<ns>();

    if is_empty_string(prefix) != 0 || is_empty_string(uri) != 0 {
        return core::ptr::null_mut::<ns>();
    }

    element = (list_head(core::ptr::addr_of!((*writer).elements) as *mut list) as *mut u8)
        .sub(core::mem::offset_of!(element, entry)) as *mut element;

    ns = ((*element).ns.next as *mut u8).sub(core::mem::offset_of!(ns, entry)) as *mut ns;
    while core::ptr::addr_of_mut!((*ns).entry) != core::ptr::addr_of_mut!((*element).ns) {
        if wcscmp(uri, (*ns).uri) == 0 && wcscmp(prefix, (*ns).prefix) == 0 {
            return ns;
        }
        ns = ((*ns).entry.next as *mut u8).sub(core::mem::offset_of!(ns, entry)) as *mut ns;
    }

    return core::ptr::null_mut::<ns>();
}

unsafe extern "C" fn writer_find_ns(
    writer: *const xmlwriter,
    prefix: *const WCHAR,
    uri: *const WCHAR,
) -> *mut ns {
    let mut element: *mut element = core::ptr::null_mut::<element>();
    let mut ns: *mut ns = core::ptr::null_mut::<ns>();

    if is_empty_string(prefix) != 0 && is_empty_string(uri) != 0 {
        return core::ptr::null_mut::<ns>();
    }

    element = ((*writer).elements.next as *mut u8)
        .offset(-(core::mem::offset_of!(element, entry) as isize)) as *mut element;
    while core::ptr::addr_of_mut!((*element).entry)
        != core::ptr::addr_of!((*writer).elements) as *mut list
    {
        ns = ((*element).ns.next as *mut u8).offset(-(core::mem::offset_of!(ns, entry) as isize))
            as *mut ns;
        while core::ptr::addr_of_mut!((*ns).entry) != core::ptr::addr_of_mut!((*element).ns) {
            if uri.is_null() {
                if !(*ns).prefix.is_null() {
                    if wcscmp((*ns).prefix as *const wchar_t, prefix as *const wchar_t)
                        == 0
                    {
                        return ns;
                    }
                }
            } else if wcscmp(uri as *const wchar_t, (*ns).uri as *const wchar_t)
                == 0
            {
                if !prefix.is_null() && *prefix == 0 {
                    return core::ptr::null_mut::<ns>();
                }
                if prefix.is_null()
                    || wcscmp(prefix as *const wchar_t, (*ns).prefix as *const wchar_t)
                        == 0
                {
                    return ns;
                }
            }
            ns = ((*ns).entry.next as *mut u8).offset(-(core::mem::offset_of!(ns, entry) as isize))
                as *mut ns;
        }
        element = ((*element).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(element, entry) as isize)) as *mut element;
    }

    return core::ptr::null_mut::<ns>();
}

unsafe extern "C" fn is_valid_ncname(mut str: *const WCHAR, mut out: *mut ::core::ffi::c_int) -> HRESULT {
    let mut len: ::core::ffi::c_int = 0;
    *out = 0;
    if str.is_null() || *str == 0 {
        return S_OK;
    }
    while *str != 0 {
        if is_ncnamechar(*str) == 0 {
            return (WC_E_NAMECHARACTER) as HRESULT;
        }
        len += 1;
        str = str.offset(1);
    }
    *out = len;
    return S_OK;
}

unsafe extern "C" fn is_valid_name(mut str: *const WCHAR, mut out: *mut ::core::ffi::c_uint) -> HRESULT {
    let mut len: ::core::ffi::c_uint = 1;

    *out = 0;

    if str.is_null() || *str == 0 {
        return S_OK;
    }

    let fresh17 = str;
    str = str.offset(1);
    if is_namestartchar(*fresh17) == 0 {
        return (WC_E_NAMECHARACTER) as HRESULT;
    }

    while *str != 0 {
        if is_namechar(*str) == 0 {
            return (WC_E_NAMECHARACTER) as HRESULT;
        }
        len = len.wrapping_add(1);
        str = str.offset(1);
    }

    *out = len;
    return S_OK;
}

unsafe extern "C" fn is_valid_pubid(str: *const WCHAR, out: *mut ::core::ffi::c_uint) -> HRESULT {
    let mut str = str;
    let mut len: ::core::ffi::c_uint = 0;

    *out = 0;

    if str.is_null() || *str == 0 {
        return S_OK;
    }

    while *str != 0 {
        let fresh = str;
        str = str.add(1);
        if is_pubchar(*fresh) == 0 {
            return (WC_E_PUBLICID) as HRESULT;
        }
        len = len.wrapping_add(1);
    }

    *out = len;

    return S_OK;
}

unsafe extern "C" fn init_output_buffer(output: *mut xmlwriteroutput) -> HRESULT {
    let buffer: *mut output_buffer = core::ptr::addr_of_mut!((*output).buffer);
    let initial_len: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
    let mut cp: UINT = !(0 as UINT);
    let mut hr: HRESULT;

    hr = get_code_page((*output).encoding, core::ptr::addr_of_mut!(cp));
    if hr < 0 as HRESULT {
        WARN!("Failed to get code page for specified encoding.\n");
    }

    (*buffer).data = writeroutput_alloc(output, initial_len as size_t) as *mut ::core::ffi::c_char;
    if (*buffer).data.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    memset(
        (*buffer).data as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        4 as size_t,
    );
    (*buffer).allocated = initial_len as ::core::ffi::c_uint;
    (*buffer).written = 0 as ::core::ffi::c_uint;
    (*buffer).codepage = cp;

    return S_OK as HRESULT;
}

unsafe extern "C" fn free_output_buffer(output: *mut xmlwriteroutput) {
    let buffer: *mut output_buffer = core::ptr::addr_of_mut!((*output).buffer);
    writeroutput_free(output, (*buffer).data as *mut core::ffi::c_void);
    (*buffer).data = core::ptr::null_mut();
    (*buffer).allocated = 0;
    (*buffer).written = 0;
}

unsafe extern "C" fn grow_output_buffer(output: *mut xmlwriteroutput, length: i32) -> HRESULT {
    let buffer: *mut output_buffer = core::ptr::addr_of_mut!((*output).buffer);
    /* grow if needed, plus 4 bytes to be sure null terminator will fit in */
    if ((*buffer).allocated as i32) < ((*buffer).written as i32) + length + 4 {
        let grown_size: i32 = max!(
            2 * ((*buffer).allocated as i32),
            ((*buffer).allocated as i32) + length,
        );
        let ptr: *mut c_char = writeroutput_realloc(
            output,
            (*buffer).data as *mut c_void,
            grown_size as usize,
        ) as *mut c_char;
        if ptr.is_null() {
            return E_OUTOFMEMORY;
        }
        (*buffer).data = ptr;
        (*buffer).allocated = grown_size as u32;
    }

    return S_OK;
}

unsafe extern "C" fn write_output_buffer(
    mut output: *mut xmlwriteroutput,
    mut data: *const WCHAR,
    mut len: ::core::ffi::c_int,
) -> HRESULT {
    let mut buffer: *mut output_buffer = &raw mut (*output).buffer;
    let mut length: ::core::ffi::c_int = 0;
    let mut hr: HRESULT = 0;
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*buffer).codepage == 1200 as UINT {
        length = if len == -(1 as ::core::ffi::c_int) {
            lstrlenW(data as LPCWSTR)
        } else {
            len
        };
        if length != 0 {
            length = (length as ::core::ffi::c_ulonglong)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize as ::core::ffi::c_ulonglong)
                as ::core::ffi::c_int as ::core::ffi::c_int;
            hr = grow_output_buffer(output, length);
            if hr < 0 as HRESULT {
                return hr;
            }
            ptr = (*buffer).data.offset((*buffer).written as isize);
            memcpy(
                ptr as *mut ::core::ffi::c_void,
                data as *const ::core::ffi::c_void,
                length as size_t,
            );
            (*buffer).written = (*buffer)
                .written
                .wrapping_add(length as ::core::ffi::c_uint);
            ptr = ptr.offset(length as isize);
            *(ptr as *mut WCHAR) = 0 as WCHAR;
        }
    } else {
        length = WideCharToMultiByte(
            (*buffer).codepage,
            0 as DWORD,
            data as LPCWSTR,
            len,
            ::core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        hr = grow_output_buffer(output, length);
        if hr < 0 as HRESULT {
            return hr;
        }
        ptr = (*buffer).data.offset((*buffer).written as isize);
        length = WideCharToMultiByte(
            (*buffer).codepage,
            0 as DWORD,
            data as LPCWSTR,
            len,
            ptr as LPSTR,
            length,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        (*buffer).written = (*buffer).written.wrapping_add(
            (if len == -(1 as ::core::ffi::c_int) {
                length - 1 as ::core::ffi::c_int
            } else {
                length
            }) as ::core::ffi::c_uint,
        );
    }
    (*output)
        .set_written((length != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as DWORD as DWORD);
    return S_OK as HRESULT;
}

unsafe extern "C" fn write_output_buffer_char(mut output: *mut xmlwriteroutput, mut ch: WCHAR) -> HRESULT {
    return write_output_buffer(output, core::ptr::addr_of_mut!(ch), 1);
}

unsafe extern "C" fn write_output_buffer_quoted(output: *mut xmlwriteroutput, data: *const WCHAR, len: ::core::ffi::c_int) -> HRESULT {
    write_output_buffer_char(output, '"' as u16);
    if is_empty_string(data) == 0 {
        write_output_buffer(output, data, len);
    }
    write_output_buffer_char(output, '"' as u16);
    return S_OK;
}

unsafe extern "C" fn write_output_qname(output: *mut xmlwriteroutput, prefix: *const WCHAR, prefix_len: i32, local_name: *const WCHAR, local_len: i32) -> HRESULT {
    assert!(prefix_len >= 0 && local_len >= 0);

    if prefix_len != 0 {
        write_output_buffer(output, prefix, prefix_len);
    }

    if prefix_len != 0 && local_len != 0 {
        write_output_buffer_char(output, ':' as WCHAR);
    }

    write_output_buffer(output, local_name, local_len);

    return S_OK;
}

unsafe extern "C" fn writeroutput_release_stream(writeroutput: *mut xmlwriteroutput) {
    if !(*writeroutput).stream.is_null() {
        ISequentialStream_Release((*writeroutput).stream);
        (*writeroutput).stream = core::ptr::null_mut();
    }
}

unsafe extern "C" fn writeroutput_query_for_stream(writeroutput: *mut xmlwriteroutput) -> HRESULT {
    let mut hr: HRESULT;

    writeroutput_release_stream(writeroutput);
    hr = IUnknown_QueryInterface(
        (*writeroutput).output,
        core::ptr::addr_of!(IID_IStream),
        core::ptr::addr_of_mut!((*writeroutput).stream) as *mut *mut core::ffi::c_void,
    );
    if hr != S_OK {
        hr = IUnknown_QueryInterface(
            (*writeroutput).output,
            core::ptr::addr_of!(IID_ISequentialStream),
            core::ptr::addr_of_mut!((*writeroutput).stream) as *mut *mut core::ffi::c_void,
        );
    }

    return hr;
}

unsafe extern "C" fn writeroutput_flush_stream(output: *mut xmlwriteroutput) -> HRESULT {
    let mut buffer: *mut output_buffer;
    let mut written: ULONG;
    let mut offset: ULONG = 0;
    let mut hr: HRESULT;

    if output.is_null() || (*output).stream.is_null() {
        return S_OK;
    }

    buffer = core::ptr::addr_of_mut!((*output).buffer);

    /* It will loop forever until everything is written or an error occurred. */
    loop {
        written = 0;
        hr = ISequentialStream_Write(
            (*output).stream,
            (*buffer).data.add(offset as usize) as *const core::ffi::c_void,
            (*buffer).written as ULONG,
            core::ptr::addr_of_mut!(written),
        );
        if hr < 0 {
            WARN!("write to stream failed %#lx.\n", hr);
            (*buffer).written = 0;
            return hr;
        }

        offset = offset.wrapping_add(written);
        (*buffer).written = (*buffer).written.wrapping_sub(written);

        if !((*buffer).written > 0) {
            break;
        }
    }

    return S_OK;
}

unsafe extern "C" fn write_encoding_bom(writer: *mut xmlwriter) -> HRESULT {
    if (*writer).bom == 0 || (*writer).bomwritten() as ::core::ffi::c_int != 0 {
        return S_OK;
    }

    if (*(*writer).output).encoding as ::core::ffi::c_uint
        == XmlEncoding_UTF16 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        static utf16bom: [::core::ffi::c_char; 2] = [
            0xffu8 as ::core::ffi::c_char,
            0xfeu8 as ::core::ffi::c_char,
        ];
        let buffer: *mut output_buffer = core::ptr::addr_of_mut!((*(*writer).output).buffer);
        let len: ::core::ffi::c_int =
            ::core::mem::size_of::<[::core::ffi::c_char; 2]>() as ::core::ffi::c_int;
        let mut hr: HRESULT = 0;

        hr = grow_output_buffer((*writer).output, len);
        if hr < 0 as HRESULT {
            return hr;
        }
        memcpy(
            (*buffer).data.offset((*buffer).written as isize) as *mut ::core::ffi::c_void,
            core::ptr::addr_of!(utf16bom) as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            len as size_t,
        );
        (*buffer).written = (*buffer).written.wrapping_add(len as ::core::ffi::c_uint);
    }

    (*writer).set_bomwritten(TRUE as DWORD);
    return S_OK;
}

unsafe extern "C" fn get_output_encoding_name(output: *mut xmlwriteroutput) -> *const WCHAR {
    if !(*output).encoding_name.is_null() {
        return (*output).encoding_name;
    }

    return get_encoding_name((*output).encoding);
}

unsafe extern "C" fn write_xmldecl(writer: *mut xmlwriter, standalone: XmlStandalone) -> HRESULT {
    write_encoding_bom(writer);
    (*writer).state = XmlWriterState_DocStarted;
    if (*writer).omitxmldecl != 0 {
        return S_OK;
    }

    /* version */
    write_output_buffer((*writer).output, RUSTCONV_WSTR_D9E1D91D1608.as_ptr(), 19);

    /* encoding */
    write_output_buffer((*writer).output, RUSTCONV_WSTR_6392234AD10A.as_ptr(), 10);
    write_output_buffer_quoted(
        (*writer).output,
        get_output_encoding_name((*writer).output),
        -1,
    );

    /* standalone */
    if standalone as i32 == XmlStandalone_Omit as i32 {
        write_output_buffer((*writer).output, RUSTCONV_WSTR_79F036CF0D9B.as_ptr(), 2);
    } else {
        write_output_buffer((*writer).output, RUSTCONV_WSTR_4C07E874F88B.as_ptr(), 13);
        if standalone as i32 == XmlStandalone_Yes as i32 {
            write_output_buffer((*writer).output, RUSTCONV_WSTR_7738C36C251C.as_ptr(), 6);
        } else {
            write_output_buffer((*writer).output, RUSTCONV_WSTR_A448C306F447.as_ptr(), 5);
        }
    }

    return S_OK;
}

unsafe extern "C" fn writer_output_ns(mut writer: *mut xmlwriter, mut element: *mut element) {
    let mut ns: *mut ns = ::core::ptr::null_mut::<ns>();
    ns = ((*element).ns.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(ns, entry) as ::core::ffi::c_long as isize),
    ) as *mut ns;
    while &raw mut (*ns).entry != &raw mut (*element).ns {
        if !((*ns).emitted != 0) {
            write_output_qname(
                (*writer).output,
                RUSTCONV_WSTR_83434F631E6C.as_ptr(),
                6,
                (*ns).prefix,
                (*ns).prefix_len,
            );
            write_output_buffer_char((*writer).output, '=' as u16);
            write_output_buffer_quoted((*writer).output, (*ns).uri, -1);
        }
        ns = ((*ns).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(ns, entry) as ::core::ffi::c_long as isize),
        ) as *mut ns;
    }
}

unsafe extern "C" fn writer_close_starttag(writer: *mut xmlwriter) -> HRESULT {
    let mut hr: HRESULT;

    if (*writer).starttagopen() == 0 {
        return S_OK;
    }

    writer_output_ns(
        writer,
        LIST_ENTRY!(list_head(&raw mut (*writer).elements), element, entry),
    );
    hr = write_output_buffer_char((*writer).output, '>' as WCHAR);
    (*writer).set_starttagopen(0 as DWORD);
    return hr;
}

unsafe extern "C" fn writer_inc_indent(writer: *mut xmlwriter) {
    (*writer).indent_level = (*writer).indent_level.wrapping_add(1);
}

unsafe extern "C" fn writer_dec_indent(writer: *mut xmlwriter) {
    if (*writer).indent_level != 0 {
        (*writer).indent_level = (*writer).indent_level.wrapping_sub(1);
    }
}

unsafe extern "C" fn write_node_indent(mut writer: *mut xmlwriter) {
    let mut indent_level: ::core::ffi::c_uint = (*writer).indent_level;
    if (*writer).indent == 0 || (*writer).textnode() as ::core::ffi::c_int != 0 {
        (*writer).set_textnode(0 as DWORD);
        return;
    }
    if (*(*writer).output).written() as ::core::ffi::c_int != 0
        && (*writer).state as ::core::ffi::c_uint
            != XmlWriterState_Ready as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        write_output_buffer(
            (*writer).output,
            RUSTCONV_WSTR_80E09B2F645F.as_ptr(),
            2 as ::core::ffi::c_int,
        );
    }
    loop {
        let fresh15 = indent_level;
        indent_level = indent_level.wrapping_sub(1);
        if !(fresh15 != 0) {
            break;
        }
        write_output_buffer(
            (*writer).output,
            RUSTCONV_WSTR_A2FF2DDCAEDE.as_ptr(),
            2 as ::core::ffi::c_int,
        );
    }
    (*writer).set_textnode(0 as DWORD);
}

unsafe extern "system" fn xmlwriter_QueryInterface(
    iface: *mut IXmlWriter,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut xmlwriter = impl_from_IXmlWriter(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXmlWriter)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXmlWriter_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn xmlwriter_AddRef(iface: *mut IXmlWriter) -> ULONG {
    let writer: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*writer).ref_) as *mut i32) as ULONG;
    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn xmlwriter_Release(iface: *mut IXmlWriter) -> ULONG {
    let writer: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let ref_0: ULONG = InterlockedDecrement(&raw mut (*writer).ref_ as *mut i32) as ULONG;

    TRACE!(
        "%p, refcount %lu.\n",
        iface,
        ref_0
    );

    if ref_0 == 0 {
        let imalloc: *mut IMalloc = (*writer).imalloc;

        writeroutput_flush_stream((*writer).output);
        if !(*writer).output.is_null() {
            IUnknown_Release(&raw mut (*(*writer).output).IXmlWriterOutput_iface);
        }

        writer_free_element_stack(writer);

        writer_free(writer, writer as *mut core::ffi::c_void);
        if !imalloc.is_null() {
            IMalloc_Release(imalloc);
        }
    }

    ref_0
}

unsafe extern "system" fn xmlwriter_SetOutput(iface: *mut IXmlWriter, output: *mut IUnknown) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut writeroutput: *mut IXmlWriterOutput = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", This, output);

    if !(*This).output.is_null() {
        writeroutput_release_stream((*This).output);
        IUnknown_Release(&raw mut (*(*This).output).IXmlWriterOutput_iface as *mut IUnknown);
        (*This).output = core::ptr::null_mut();
        (*This).set_bomwritten(0 as DWORD);
        (*This).set_textnode(0 as DWORD);
        (*This).indent_level = 0 as u32;
        writer_free_element_stack(This);
    }

    /* just reset current output */
    if output.is_null() {
        (*This).state = XmlWriterState_Initial;
        return S_OK;
    }

    /* now try IXmlWriterOutput, ISequentialStream, IStream */
    hr = IUnknown_QueryInterface(
        output,
        &raw const IID_IXmlWriterOutput,
        &raw mut writeroutput as *mut *mut core::ffi::c_void,
    );
    if hr == S_OK {
        if (*writeroutput).lpVtbl == &raw const xmlwriteroutputvtbl {
            (*This).output = impl_from_IXmlWriterOutput(writeroutput);
        } else {
            ERR!(
                "got external IXmlWriterOutput implementation: %p, vtbl=%p\n",
                writeroutput,
                (*writeroutput).lpVtbl
            );
            IUnknown_Release(writeroutput as *mut IUnknown);
            return E_FAIL;
        }
    }

    if hr != S_OK || writeroutput.is_null() {
        /* Create output for given stream. */
        hr = create_writer_output(
            output,
            (*This).imalloc,
            XmlEncoding_UTF8,
            core::ptr::null::<WCHAR>(),
            &raw mut (*This).output,
        );
        if hr != S_OK {
            return hr;
        }
    }

    if (*(*This).output).encoding == XmlEncoding_Unknown {
        (*This).state = XmlWriterState_InvalidEncoding;
    } else {
        (*This).state = XmlWriterState_Ready;
    }
    return writeroutput_query_for_stream((*This).output);
}

unsafe extern "system" fn xmlwriter_GetProperty(iface: *mut IXmlWriter, property: UINT, value: *mut LONG_PTR) -> HRESULT {
    let This: *mut xmlwriter = impl_from_IXmlWriter(iface);

    TRACE!("(%p)->(%s %p)\n", This, debugstr_writer_prop(property as XmlWriterProperty), value);

    if value.is_null() {
        return E_INVALIDARG;
    }

    match property {
        1 => {
            *value = (*This).indent as LONG_PTR;
        }
        2 => {
            *value = (*This).bom as LONG_PTR;
        }
        3 => {
            *value = (*This).omitxmldecl as LONG_PTR;
        }
        4 => {
            *value = (*This).conformance as LONG_PTR;
        }
        _ => {
            FIXME!("Unimplemented property (%u)\n", property);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}

unsafe extern "system" fn xmlwriter_SetProperty(iface: *mut IXmlWriter, property: UINT, value: LONG_PTR) -> HRESULT {
    let mut writer: *mut xmlwriter = impl_from_IXmlWriter(iface);

    match property {
        1 => {
            // XmlWriterProperty_Indent
            (*writer).indent = (value != 0) as i32 as BOOL;
        }
        2 => {
            // XmlWriterProperty_ByteOrderMark
            (*writer).bom = (value != 0) as i32 as BOOL;
        }
        3 => {
            // XmlWriterProperty_OmitXmlDeclaration
            (*writer).omitxmldecl = (value != 0) as i32 as BOOL;
        }
        _ => {
            FIXME!("Unimplemented property (%u)\n", property);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn writer_write_attribute(writer: *mut IXmlWriter, reader: *mut IXmlReader, write_default_attributes: BOOL) -> HRESULT {
    let mut prefix: *const WCHAR = core::ptr::null();
    let mut local: *const WCHAR = core::ptr::null();
    let mut uri: *const WCHAR = core::ptr::null();
    let mut value: *const WCHAR = core::ptr::null();
    let mut hr: HRESULT = 0;

    if IXmlReader_IsDefault(reader) != 0 && write_default_attributes == 0 {
        return S_OK;
    }

    hr = IXmlReader_GetPrefix(reader, core::ptr::addr_of_mut!(prefix), core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }
    hr = IXmlReader_GetLocalName(reader, core::ptr::addr_of_mut!(local), core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }
    hr = IXmlReader_GetNamespaceUri(reader, core::ptr::addr_of_mut!(uri), core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }
    hr = IXmlReader_GetValue(reader, core::ptr::addr_of_mut!(value), core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }
    return IXmlWriter_WriteAttributeString(
        writer,
        prefix as LPCWSTR,
        local as LPCWSTR,
        uri as LPCWSTR,
        value as LPCWSTR,
    );
}

unsafe extern "system" fn xmlwriter_WriteAttributes(iface: *mut IXmlWriter, reader: *mut IXmlReader, write_default_attributes: BOOL) -> HRESULT {
    let mut node_type: XmlNodeType = XmlNodeType_None;
    let mut hr: HRESULT = S_OK;

    hr = IXmlReader_GetNodeType(reader, core::ptr::addr_of_mut!(node_type));
    if hr < 0 {
        return hr;
    }

    match node_type {
        XmlNodeType_Element | XmlNodeType_XmlDeclaration | XmlNodeType_Attribute => {
            if node_type != XmlNodeType_Attribute {
                hr = IXmlReader_MoveToFirstAttribute(reader);
                if hr < 0 {
                    return hr;
                }
                if hr == S_FALSE {
                    return S_OK;
                }
            }
            hr = writer_write_attribute(iface, reader, write_default_attributes);
            if hr < 0 {
                return hr;
            }
            while IXmlReader_MoveToNextAttribute(reader) == S_OK {
                hr = writer_write_attribute(iface, reader, write_default_attributes);
                if hr < 0 {
                    break;
                }
            }
            if node_type != XmlNodeType_Attribute && hr >= 0 {
                hr = IXmlReader_MoveToElement(reader);
            }
        }
        _ => {
            WARN!("Unexpected node type %d.\n", node_type);
            return E_UNEXPECTED;
        }
    }

    return hr;
}

unsafe extern "C" fn write_output_attribute(writer: *mut xmlwriter, prefix: *const WCHAR, prefix_len: i32, local: *const WCHAR, local_len: i32, value: *const WCHAR) {
    write_output_buffer_char((*writer).output, ' ' as WCHAR);
    write_output_qname((*writer).output, prefix, prefix_len, local, local_len);
    write_output_buffer_char((*writer).output, '=' as WCHAR);
    write_output_buffer_quoted((*writer).output, value, -1);
}

unsafe extern "C" fn is_valid_xml_space_value(value: *const WCHAR) -> BOOL {
    return (!value.is_null()
        && (wcscmp(value, RUSTCONV_WSTR_CF71D260620F.as_ptr()) == 0
            || wcscmp(value, RUSTCONV_WSTR_72BDF4B795E9.as_ptr()) == 0)) as BOOL;
}

unsafe extern "system" fn xmlwriter_WriteAttributeString(
    iface: *mut IXmlWriter,
    prefix: LPCWSTR,
    local: LPCWSTR,
    uri: LPCWSTR,
    value: LPCWSTR,
) -> HRESULT {
    let writer: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut is_xmlns_prefix: BOOL = 0;
    let mut is_xmlns_local: BOOL = 0;
    let mut prefix_len: core::ffi::c_int = 0;
    let mut local_len: core::ffi::c_int = 0;
    let mut ns: *mut ns = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "%p, %s, %s, %s, %s.\n",
        iface,
        debugstr_w(prefix),
        debugstr_w(local),
        debugstr_w(uri),
        debugstr_w(value)
    );

    match (*writer).state as core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        1 | 7 => {
            (*writer).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        2 => return (MX_E_ENCODING) as i32,
        _ => {}
    }

    /* Prefix "xmlns" */
    is_xmlns_prefix = (!prefix.is_null()
        && wcscmp(prefix, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0) as BOOL;
    if is_xmlns_prefix != 0
        && is_empty_string(uri) != 0
        && is_empty_string(local) != 0
    {
        return (WR_E_NSPREFIXDECLARED) as HRESULT;
    }

    if is_empty_string(local) != 0 {
        return E_INVALIDARG;
    }

    /* Validate prefix and local name */
    hr = is_valid_ncname(prefix, core::ptr::addr_of_mut!(prefix_len));
    if hr < 0 {
        return hr;
    }

    hr = is_valid_ncname(local, core::ptr::addr_of_mut!(local_len));
    if hr < 0 {
        return hr;
    }

    is_xmlns_local = (wcscmp(local, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0) as BOOL;

    /* Trivial case, no prefix. */
    if prefix_len == 0 && is_empty_string(uri) != 0 {
        write_output_attribute(writer, prefix, prefix_len, local, local_len, value);
        return S_OK;
    }

    /* Predefined "xml" prefix. */
    if prefix_len != 0 && wcscmp(prefix, RUSTCONV_WSTR_415A7A584334.as_ptr()) != 0 {
        /* Valid "space" value is enforced. */
        if wcscmp(local, RUSTCONV_WSTR_C0C3C6C72909.as_ptr()) == 0
            && is_valid_xml_space_value(value) == 0
        {
            return (WR_E_INVALIDXMLSPACE) as HRESULT;
        }

        /* Redefinition is not allowed. */
        if is_empty_string(uri) == 0 {
            return (WR_E_XMLPREFIXDECLARATION) as HRESULT;
        }

        write_output_attribute(writer, prefix, prefix_len, local, local_len, value);

        return S_OK;
    }

    if is_xmlns_prefix != 0
        || (prefix_len == 0
            && !uri.is_null()
            && wcscmp(uri, core::ptr::addr_of!(xmlnsuriW) as LPCWSTR) == 0)
    {
        if prefix_len != 0 && is_empty_string(uri) == 0 {
            return (WR_E_XMLNSPREFIXDECLARATION) as HRESULT;
        }

        /* Look for exact match defined in current element, and write it out. */
        ns = writer_find_ns_current(writer, prefix, value);
        if ns.is_null() {
            ns = writer_push_ns(writer, local, local_len, value);
        }
        (*ns).emitted = (TRUE as i32);

        write_output_attribute(
            writer,
            RUSTCONV_WSTR_C8EDD75B0565.as_ptr(),
            5,
            local,
            local_len,
            value,
        );

        return S_OK;
    }

    /* Ignore prefix if URI wasn't specified. */
    if is_xmlns_local != 0 && is_empty_string(uri) != 0 {
        write_output_attribute(
            writer,
            core::ptr::null::<WCHAR>(),
            0,
            RUSTCONV_WSTR_C8EDD75B0565.as_ptr(),
            5,
            value,
        );
        return S_OK;
    }

    ns = writer_find_ns(writer, prefix, uri);
    if ns.is_null() {
        if is_empty_string(prefix) != 0 && is_empty_string(uri) == 0 {
            FIXME!("Prefix autogeneration is not implemented.\n");
            return E_NOTIMPL;
        }
        if is_empty_string(uri) == 0 {
            ns = writer_push_ns(writer, prefix, prefix_len, uri);
        }
    }

    if !ns.is_null() {
        write_output_attribute(writer, (*ns).prefix, (*ns).prefix_len, local, local_len, value);
    } else {
        write_output_attribute(writer, prefix, prefix_len, local, local_len, value);
    }

    return S_OK;
}

unsafe extern "C" fn write_cdata_section(
    mut output: *mut xmlwriteroutput,
    mut data: *const WCHAR,
    mut len: ::core::ffi::c_int,
) {
    write_output_buffer(output, RUSTCONV_WSTR_3ABFFC2BA08F.as_ptr(), 9);
    if !data.is_null() {
        write_output_buffer(output, data, len);
    }
    write_output_buffer(output, RUSTCONV_WSTR_F5411BD97DAA.as_ptr(), 3);
}

unsafe extern "system" fn xmlwriter_WriteCData(mut iface: *mut IXmlWriter, mut data: LPCWSTR) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut len: i32 = 0;
    WINE_TRACE!("%p %s\n", This, debugstr_w(data as *const WCHAR));
    match (*This).state as u32 {
        0 => return E_UNEXPECTED,
        5 => {
            writer_close_starttag(This);
        }
        1 | 7 => {
            (*This).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        2 => return (MX_E_ENCODING) as i32,
        _ => {}
    }
    len = if !data.is_null() {
        lstrlenW(data) as i32
    } else {
        0
    };
    write_node_indent(This);
    if len == 0 {
        write_cdata_section((*This).output, core::ptr::null::<WCHAR>(), 0);
    } else {
        while len != 0 {
            let mut str: *const WCHAR = wcsstr(data, RUSTCONV_WSTR_F5411BD97DAA.as_ptr());
            if !str.is_null() {
                str = str.offset(2 as isize);
                write_cdata_section(
                    (*This).output,
                    data as *const WCHAR,
                    str.offset_from(data) as i32,
                );
                len -= str.offset_from(data) as i32;
                data = str as LPCWSTR;
            } else {
                write_cdata_section((*This).output, data as *const WCHAR, len);
                break;
            }
        }
    }
    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteCharEntity(iface: *mut IXmlWriter, ch: WCHAR) -> HRESULT {
    let This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut bufW: [WCHAR; 16] = [0; 16];

    match (*This).state as u32 {
        0 => return E_UNEXPECTED, // XmlWriterState_Initial
        2 => return (MX_E_ENCODING) as i32, // XmlWriterState_InvalidEncoding
        5 => {
            // XmlWriterState_ElemStarted
            writer_close_starttag(This);
        }
        7 => return (WR_E_INVALIDACTION) as i32, // XmlWriterState_DocClosed
        _ => {}
    }

    swprintf(
        bufW.as_mut_ptr(),
        (ARRAY_SIZE!(bufW)) as _,
        RUSTCONV_WSTR_5B90567003D2.as_ptr(),
        ch as core::ffi::c_int,
    );
    write_output_buffer(
        (*This).output,
        bufW.as_mut_ptr(),
        -1,
    );

    return S_OK;
}

unsafe extern "C" fn writer_get_next_write_count(str: *const WCHAR, length: ::core::ffi::c_uint, count: *mut ::core::ffi::c_uint) -> HRESULT {
    if is_char(*str) == 0 {
        return (WC_E_XMLCHARACTER) as HRESULT;
    }

    if IS_HIGH_SURROGATE!(*str) != 0 {
        if length < 2 || IS_LOW_SURROGATE!(*str.offset(1 as isize)) == 0 {
            return (WR_E_INVALIDSURROGATEPAIR) as HRESULT;
        }

        *count = 2;
    } else if IS_LOW_SURROGATE!(*str) != 0 {
        return (WR_E_INVALIDSURROGATEPAIR) as HRESULT;
    } else {
        *count = 1;
    }

    return S_OK;
}

unsafe extern "C" fn write_escaped_char(
    mut writer: *mut xmlwriter,
    mut string: *const WCHAR,
    mut count: ::core::ffi::c_uint,
) -> HRESULT {
    let mut hr: HRESULT;
    match *string as ::core::ffi::c_int {
        60 => {
            hr = write_output_buffer(
                (*writer).output,
                RUSTCONV_WSTR_48B06AB93347.as_ptr(),
                4,
            );
        }
        38 => {
            hr = write_output_buffer(
                (*writer).output,
                RUSTCONV_WSTR_63D562C9CB74.as_ptr(),
                5,
            );
        }
        62 => {
            hr = write_output_buffer(
                (*writer).output,
                RUSTCONV_WSTR_3C5E51FF7B23.as_ptr(),
                4,
            );
        }
        _ => {
            hr = write_output_buffer(
                (*writer).output,
                string,
                count as ::core::ffi::c_int,
            );
        }
    }

    return hr;
}

unsafe extern "C" fn write_escaped_string(
    mut writer: *mut xmlwriter,
    mut string: *const WCHAR,
    mut length: ::core::ffi::c_uint,
) -> HRESULT {
    let mut count: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = S_OK;

    if length == !0 {
        while *string != 0 {
            hr = writer_get_next_write_count(string, !0, core::ptr::addr_of_mut!(count));
            if hr < 0 {
                return hr;
            }
            hr = write_escaped_char(writer, string, count);
            if hr < 0 {
                return hr;
            }

            string = string.offset(count as isize);
        }
    } else {
        while length != 0 {
            hr = writer_get_next_write_count(string, length, core::ptr::addr_of_mut!(count));
            if hr < 0 {
                return hr;
            }
            hr = write_escaped_char(writer, string, count);
            if hr < 0 {
                return hr;
            }

            string = string.offset(count as isize);
            length = length.wrapping_sub(count);
        }
    }

    return hr;
}

unsafe extern "system" fn xmlwriter_WriteChars(iface: *mut IXmlWriter, characters: *const WCHAR, length: UINT) -> HRESULT {
    let writer: *mut xmlwriter = impl_from_IXmlWriter(iface);
    WINE_TRACE!("%p, %s, %d.\n", iface, debugstr_wn(characters, length as core::ffi::c_int), length);

    if (characters.is_null() && length != 0) {
        return E_INVALIDARG;
    }

    if (length == 0) {
        return S_OK;
    }

    match (*writer).state as core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        2 => return (MX_E_ENCODING) as i32,
        5 => {
            writer_close_starttag(writer);
        }
        1 | 7 => {
            (*writer).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        _ => {}
    }

    (*writer).set_textnode(1);
    return write_escaped_string(writer, characters, length);
}

unsafe extern "system" fn xmlwriter_WriteComment(
    mut iface: *mut IXmlWriter,
    mut comment: LPCWSTR,
) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    WINE_TRACE!("%p %s\n", This, debugstr_w(comment as *const WCHAR));

    match (*This).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        2 => return (MX_E_ENCODING) as i32,
        5 => {
            writer_close_starttag(This);
        }
        7 => return (WR_E_INVALIDACTION) as i32,
        _ => {}
    }

    write_node_indent(This);
    write_output_buffer(
        (*This).output,
        RUSTCONV_WSTR_EEA078F18CE7.as_ptr(),
        4,
    );
    if !comment.is_null() {
        let mut len: ::core::ffi::c_int = lstrlenW(comment);
        let mut i: ::core::ffi::c_int = 0;

        /* Make sure there's no two hyphen sequences in a string, space is used as a separator to produce compliant
           comment string */
        if len > 1 {
            i = 0;
            while i < len {
                write_output_buffer(
                    (*This).output,
                    comment.offset(i as isize),
                    1,
                );
                if *comment.offset(i as isize) as ::core::ffi::c_int == '-' as i32
                    && (i + 1) < len
                    && *comment.offset((i + 1) as isize) as ::core::ffi::c_int
                        == '-' as i32
                {
                    write_output_buffer_char((*This).output, ' ' as i32 as WCHAR);
                }
                i += 1;
            }
        } else {
            write_output_buffer((*This).output, comment as *const WCHAR, len);
        }

        if len != 0
            && *comment.offset((len - 1) as isize) as ::core::ffi::c_int
                == '-' as i32
        {
            write_output_buffer_char((*This).output, ' ' as i32 as WCHAR);
        }
    }
    write_output_buffer(
        (*This).output,
        RUSTCONV_WSTR_4A633A0962CC.as_ptr(),
        3,
    );

    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteDocType(iface: *mut IXmlWriter, name: LPCWSTR, pubid: LPCWSTR, sysid: LPCWSTR, subset: LPCWSTR) -> HRESULT {
    let This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut name_len: ::core::ffi::c_uint = 0;
    let mut pubid_len: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %s %s %s)\n", This, wine_dbgstr_w(name as *const WCHAR), wine_dbgstr_w(pubid as *const WCHAR), wine_dbgstr_w(sysid as *const WCHAR), wine_dbgstr_w(subset as *const WCHAR));

    match (*This).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        2 => return (MX_E_ENCODING) as i32,
        6 | 7 => return (WR_E_INVALIDACTION) as i32,
        _ => {}
    }

    if is_empty_string(name as *const WCHAR) != 0 {
        return E_INVALIDARG;
    }

    hr = is_valid_name(name as *const WCHAR, &raw mut name_len);
    if hr < 0 {
        return hr;
    }

    hr = is_valid_pubid(pubid as *const WCHAR, &raw mut pubid_len);
    if hr < 0 {
        return hr;
    }

    write_output_buffer(
        (*This).output,
        RUSTCONV_WSTR_3ED39A5B9164.as_ptr(),
        10 as ::core::ffi::c_int,
    );
    write_output_buffer(
        (*This).output,
        name as *const WCHAR,
        name_len as ::core::ffi::c_int,
    );

    if !pubid.is_null() {
        write_output_buffer(
            (*This).output,
            RUSTCONV_WSTR_2E5001BAD58E.as_ptr(),
            8 as ::core::ffi::c_int,
        );
        write_output_buffer_quoted(
            (*This).output,
            pubid as *const WCHAR,
            pubid_len as ::core::ffi::c_int,
        );
        write_output_buffer_char((*This).output, ' ' as i32 as WCHAR);
        write_output_buffer_quoted(
            (*This).output,
            sysid as *const WCHAR,
            -1 as ::core::ffi::c_int,
        );
    } else if !sysid.is_null() {
        write_output_buffer(
            (*This).output,
            RUSTCONV_WSTR_8B4170959575.as_ptr(),
            8 as ::core::ffi::c_int,
        );
        write_output_buffer_quoted(
            (*This).output,
            sysid as *const WCHAR,
            -1 as ::core::ffi::c_int,
        );
    }

    if !subset.is_null() {
        write_output_buffer_char((*This).output, ' ' as i32 as WCHAR);
        write_output_buffer_char((*This).output, '[' as i32 as WCHAR);
        write_output_buffer(
            (*This).output,
            subset as *const WCHAR,
            -1 as ::core::ffi::c_int,
        );
        write_output_buffer_char((*This).output, ']' as i32 as WCHAR);
    }
    write_output_buffer_char((*This).output, '>' as i32 as WCHAR);

    (*This).state = XmlWriterState_Content;

    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteElementString(iface: *mut IXmlWriter, prefix: LPCWSTR, local_name: LPCWSTR, uri: LPCWSTR, value: LPCWSTR) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut prefix_len: i32 = 0;
    let mut local_len: i32 = 0;
    let mut ns: *mut ns = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    match (*This).state as u32 {
        0 => return E_UNEXPECTED,
        2 => return (MX_E_ENCODING) as i32,
        5 => {
            writer_close_starttag(This);
        }
        7 => return (WR_E_INVALIDACTION) as i32,
        _ => {}
    }

    if local_name.is_null() {
        return E_INVALIDARG;
    }

    hr = is_valid_ncname(prefix, core::ptr::addr_of_mut!(prefix_len));
    if hr < 0 {
        return hr;
    }

    hr = is_valid_ncname(local_name, core::ptr::addr_of_mut!(local_len));
    if hr < 0 {
        return hr;
    }

    ns = writer_find_ns(This, prefix, uri);
    if ns.is_null() && is_empty_string(prefix) == 0 && is_empty_string(uri) != 0 {
        return (WR_E_NSPREFIXWITHEMPTYNSURI) as HRESULT;
    }

    if !uri.is_null() && wcscmp(uri as *const WCHAR, core::ptr::addr_of!(xmlnsuriW) as *const WCHAR) == 0 {
        if prefix.is_null() {
            return (WR_E_XMLNSPREFIXDECLARATION) as HRESULT;
        }

        if is_empty_string(prefix) == 0 {
            return (WR_E_XMLNSURIDECLARATION) as HRESULT;
        }
    }

    write_encoding_bom(This);
    write_node_indent(This);

    write_output_buffer_char((*This).output, '<' as i32 as WCHAR);
    if !ns.is_null() {
        write_output_qname((*This).output, (*ns).prefix, (*ns).prefix_len, local_name, local_len);
    } else {
        write_output_qname((*This).output, prefix, prefix_len, local_name, local_len);
    }

    if ns.is_null() && (prefix_len != 0 || is_empty_string(uri) == 0) {
        write_output_qname((*This).output, RUSTCONV_WSTR_83434F631E6C.as_ptr(), 6, prefix, prefix_len);
        write_output_buffer_char((*This).output, '=' as i32 as WCHAR);
        write_output_buffer_quoted((*This).output, uri, -1);
    }

    if !value.is_null() {
        write_output_buffer_char((*This).output, '>' as i32 as WCHAR);
        write_output_buffer((*This).output, value, -1);
        write_output_buffer((*This).output, RUSTCONV_WSTR_1F5E3113EC92.as_ptr(), 2);
        write_output_qname((*This).output, prefix, prefix_len, local_name, local_len);
        write_output_buffer_char((*This).output, '>' as i32 as WCHAR);
    } else {
        write_output_buffer((*This).output, RUSTCONV_WSTR_90BDB603B3E6.as_ptr(), 3);
    }

    (*This).state = XmlWriterState_Content;

    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteEndDocument(mut iface: *mut IXmlWriter) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    WINE_TRACE!("%p\n", This);
    match (*This).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        1 | 7 => {
            (*This).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        2 => return (MX_E_ENCODING) as i32,
        _ => {}
    }
    while IXmlWriter_WriteEndElement(iface) == S_OK {}
    (*This).state = XmlWriterState_DocClosed;
    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteEndElement(mut iface: *mut IXmlWriter) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut element: *mut element = core::ptr::null_mut::<element>();
    WINE_TRACE!("%p\n", This);

    match (*This).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        1 | 7 => {
            (*This).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        2 => return (MX_E_ENCODING) as i32,
        _ => {}
    }

    element = pop_element(This);
    if element.is_null() {
        return (WR_E_INVALIDACTION) as HRESULT;
    }

    writer_dec_indent(This);

    if (*This).starttagopen() != 0 {
        writer_output_ns(This, element);
        write_output_buffer(
            (*This).output,
            RUSTCONV_WSTR_90BDB603B3E6.as_ptr(),
            3 as ::core::ffi::c_int,
        );
        (*This).set_starttagopen(0 as DWORD as DWORD);
    } else {
        /* Write full end tag. */
        write_node_indent(This);
        write_output_buffer(
            (*This).output,
            RUSTCONV_WSTR_1F5E3113EC92.as_ptr(),
            2 as ::core::ffi::c_int,
        );
        write_output_buffer(
            (*This).output,
            (*element).qname,
            (*element).len as ::core::ffi::c_int,
        );
        write_output_buffer_char((*This).output, '>' as i32 as WCHAR);
    }
    writer_free_element(This, element);

    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteEntityRef(iface: *mut IXmlWriter, pwszName: LPCWSTR) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    WINE_FIXME!("%p %s\n", This, wine_dbgstr_w(pwszName as *const WCHAR));
    match (*This).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        2 => return (MX_E_ENCODING) as i32,
        7 => return (WR_E_INVALIDACTION) as i32,
        _ => {}
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn xmlwriter_WriteFullEndElement(iface: *mut IXmlWriter) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut element: *mut element;

    match (*This).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        1 | 7 => {
            (*This).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        2 => return (MX_E_ENCODING) as i32,
        5 => {
            writer_close_starttag(This);
        }
        _ => {}
    }

    element = pop_element(This);
    if element.is_null() {
        return (WR_E_INVALIDACTION) as HRESULT;
    }

    writer_dec_indent(This);

    /* don't force full end tag to the next line */
    if (*This).state as ::core::ffi::c_uint
        == XmlWriterState_ElemStarted as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*This).state = XmlWriterState_Content;
        (*This).set_textnode(0 as DWORD);
    } else {
        write_node_indent(This);
    }

    /* write full end tag */
    write_output_buffer(
        (*This).output,
        RUSTCONV_WSTR_1F5E3113EC92.as_ptr(),
        2 as ::core::ffi::c_int,
    );
    write_output_buffer(
        (*This).output,
        (*element).qname,
        (*element).len as ::core::ffi::c_int,
    );
    write_output_buffer_char((*This).output, '>' as i32 as WCHAR);

    writer_free_element(This, element);

    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteName(iface: *mut IXmlWriter, pwszName: LPCWSTR) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    WINE_FIXME!("%p %s\n", This, wine_dbgstr_w(pwszName as *const WCHAR));
    match (*This).state as core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        1 | 7 => {
            (*This).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        2 => return (MX_E_ENCODING) as i32,
        _ => {}
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn xmlwriter_WriteNmToken(iface: *mut IXmlWriter, pwszNmToken: LPCWSTR) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    WINE_FIXME!("%p %s\n", This, wine_dbgstr_w(pwszNmToken as *const WCHAR));
    match (*This).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        1 | 7 => {
            (*This).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        2 => return (MX_E_ENCODING) as i32,
        _ => {}
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn writer_write_node(writer: *mut IXmlWriter, reader: *mut IXmlReader, shallow: BOOL, write_default_attributes: BOOL) -> HRESULT {
    let mut standalone: XmlStandalone = XmlStandalone_Omit;
    let mut name: *const WCHAR = core::ptr::null();
    let mut value: *const WCHAR = core::ptr::null();
    let mut prefix: *const WCHAR = core::ptr::null();
    let mut uri: *const WCHAR = core::ptr::null();
    let mut start_depth: ::core::ffi::c_uint = 0;
    let mut depth: ::core::ffi::c_uint = 0;
    let mut node_type: XmlNodeType = XmlNodeType_None;
    let mut hr: HRESULT = 0;

    hr = IXmlReader_GetNodeType(reader, core::ptr::addr_of_mut!(node_type));
    if hr < 0 {
        return hr;
    }

    match node_type as ::core::ffi::c_uint {
        0 => {
            if shallow != 0 {
                return S_OK;
            }
            loop {
                hr = IXmlReader_Read(reader, core::ptr::null_mut::<UINT>());
                if !(hr == S_OK) {
                    break;
                }
                hr = writer_write_node(writer, reader, (FALSE) as BOOL, write_default_attributes);
                if hr < 0 {
                    return hr;
                }
            }
        }
        1 => {
            hr = IXmlReader_GetPrefix(reader, core::ptr::addr_of_mut!(prefix), core::ptr::null_mut::<UINT>());
            if hr < 0 {
                return hr;
            }
            hr = IXmlReader_GetLocalName(reader, core::ptr::addr_of_mut!(name), core::ptr::null_mut::<UINT>());
            if hr < 0 {
                return hr;
            }
            hr = IXmlReader_GetNamespaceUri(reader, core::ptr::addr_of_mut!(uri), core::ptr::null_mut::<UINT>());
            if hr < 0 {
                return hr;
            }
            hr = IXmlWriter_WriteStartElement(writer, prefix, name, uri);
            if hr < 0 {
                return hr;
            }
            hr = IXmlWriter_WriteAttributes(writer, reader, write_default_attributes);
            if hr < 0 {
                return hr;
            }
            if IXmlReader_IsEmptyElement(reader) != 0 {
                hr = IXmlWriter_WriteEndElement(writer);
            } else {
                if shallow != 0 {
                    return S_OK;
                }
                hr = IXmlReader_MoveToElement(reader);
                if hr < 0 {
                    return hr;
                }
                hr = IXmlReader_GetDepth(reader, core::ptr::addr_of_mut!(start_depth));
                if hr < 0 {
                    return hr;
                }
                loop {
                    hr = IXmlReader_Read(reader, core::ptr::addr_of_mut!(node_type));
                    if !(hr == S_OK) {
                        break;
                    }
                    hr = writer_write_node(writer, reader, (FALSE) as BOOL, write_default_attributes);
                    if hr < 0 {
                        return hr;
                    }
                    hr = IXmlReader_MoveToElement(reader);
                    if hr < 0 {
                        return hr;
                    }

                    depth = 0;
                    hr = IXmlReader_GetDepth(reader, core::ptr::addr_of_mut!(depth));
                    if hr < 0 {
                        return hr;
                    }
                    if node_type as ::core::ffi::c_uint == XmlNodeType_EndElement as ::core::ffi::c_uint
                        && start_depth == depth.wrapping_sub(1)
                    {
                        break;
                    }
                }
            }
        }
        2 => {}
        3 => {
            hr = IXmlReader_GetValue(reader, core::ptr::addr_of_mut!(value), core::ptr::null_mut::<UINT>());
            if hr < 0 {
                return hr;
            }
            hr = IXmlWriter_WriteRaw(writer, value);
        }
        4 => {
            hr = IXmlReader_GetValue(reader, core::ptr::addr_of_mut!(value), core::ptr::null_mut::<UINT>());
            if hr < 0 {
                return hr;
            }
            hr = IXmlWriter_WriteCData(writer, value);
        }
        7 => {
            hr = IXmlReader_GetLocalName(reader, core::ptr::addr_of_mut!(name), core::ptr::null_mut::<UINT>());
            if hr < 0 {
                return hr;
            }
            hr = IXmlReader_GetValue(reader, core::ptr::addr_of_mut!(value), core::ptr::null_mut::<UINT>());
            if hr < 0 {
                return hr;
            }
            hr = IXmlWriter_WriteProcessingInstruction(writer, name, value);
        }
        8 => {
            hr = IXmlReader_GetValue(reader, core::ptr::addr_of_mut!(value), core::ptr::null_mut::<UINT>());
            if hr < 0 {
                return hr;
            }
            hr = IXmlWriter_WriteComment(writer, value);
        }
        13 => {
            hr = IXmlReader_GetValue(reader, core::ptr::addr_of_mut!(value), core::ptr::null_mut::<UINT>());
            if hr < 0 {
                return hr;
            }
            hr = IXmlWriter_WriteWhitespace(writer, value);
        }
        15 => {
            hr = IXmlWriter_WriteFullEndElement(writer);
        }
        17 => {
            loop {
                hr = IXmlReader_MoveToNextAttribute(reader);
                if !(hr == S_OK) {
                    break;
                }
                hr = IXmlReader_GetLocalName(reader, core::ptr::addr_of_mut!(name), core::ptr::null_mut::<UINT>());
                if hr < 0 {
                    return hr;
                }
                if wcscmp(name, RUSTCONV_WSTR_0A6EE9F1CD00.as_ptr()) == 0 {
                    hr = IXmlReader_GetValue(reader, core::ptr::addr_of_mut!(value), core::ptr::null_mut::<UINT>());
                    if hr < 0 {
                        return hr;
                    }
                    standalone = if wcscmp(value, RUSTCONV_WSTR_6D1618CC9381.as_ptr()) == 0 {
                        XmlStandalone_Yes
                    } else {
                        XmlStandalone_No
                    };
                }
            }
            if hr >= 0 {
                hr = IXmlWriter_WriteStartDocument(writer, standalone);
            }
        }
        _ => {
            WARN!("Unknown node type %d.\n", node_type);
            return E_UNEXPECTED;
        }
    }

    return hr;
}

unsafe extern "system" fn xmlwriter_WriteNode(iface: *mut IXmlWriter, reader: *mut IXmlReader, write_default_attributes: BOOL) -> HRESULT {
    let mut hr: HRESULT;

    if reader.is_null() {
        return E_INVALIDARG;
    }

    hr = writer_write_node(iface, reader, (FALSE) as BOOL, write_default_attributes);
    if hr >= 0 {
        hr = IXmlReader_Read(reader, core::ptr::null_mut());
    }

    return hr;
}

unsafe extern "system" fn xmlwriter_WriteNodeShallow(iface: *mut IXmlWriter, reader: *mut IXmlReader, write_default_attributes: BOOL) -> HRESULT {
    if reader.is_null() {
        return E_INVALIDARG;
    }

    return writer_write_node(iface, reader, (TRUE) as BOOL, write_default_attributes);
}

unsafe extern "system" fn xmlwriter_WriteProcessingInstruction(
    mut iface: *mut IXmlWriter,
    mut name: LPCWSTR,
    mut text: LPCWSTR,
) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    WINE_TRACE!("(%p)->(%s %s)\n", This, wine_dbgstr_w(name as *const u16), wine_dbgstr_w(text as *const u16));

    // switch ((*This).state)
    // XmlWriterState: Initial=0, Ready=1, InvalidEncoding=2, PIDocStarted=3,
    // DocStarted=4, ElemStarted=5, Content=6, DocClosed=7
    match (*This).state as u32 {
        0 => {
            // XmlWriterState_Initial
            return E_UNEXPECTED;
        }
        2 => {
            // XmlWriterState_InvalidEncoding
            return (MX_E_ENCODING) as HRESULT;
        }
        4 => {
            // XmlWriterState_DocStarted
            if wcscmp(name, RUSTCONV_WSTR_415A7A584334.as_ptr()) == 0 {
                return (WR_E_INVALIDACTION) as HRESULT;
            }
        }
        5 => {
            // XmlWriterState_ElemStarted
            writer_close_starttag(This);
        }
        7 => {
            // XmlWriterState_DocClosed
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        _ => {}
    }

    write_encoding_bom(This);
    write_node_indent(This);
    write_output_buffer((*This).output, RUSTCONV_WSTR_2A9A62982560.as_ptr(), 2);
    write_output_buffer((*This).output, name, -1);
    write_output_buffer_char((*This).output, ' ' as u16);
    write_output_buffer((*This).output, text, -1);
    write_output_buffer((*This).output, RUSTCONV_WSTR_79F036CF0D9B.as_ptr(), 2);

    if wcscmp(name, RUSTCONV_WSTR_415A7A584334.as_ptr()) == 0 {
        // XmlWriterState_PIDocStarted
        (*This).state = 3;
    }

    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteQualifiedName(iface: *mut IXmlWriter, pwszLocalName: LPCWSTR, pwszNamespaceUri: LPCWSTR) -> HRESULT {
    let This: *mut xmlwriter = impl_from_IXmlWriter(iface);

    match (*This).state as u32 {
        0 => return E_UNEXPECTED,
        2 => return (MX_E_ENCODING) as i32,
        7 => return (WR_E_INVALIDACTION) as i32,
        _ => {}
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn xmlwriter_WriteRaw(mut iface: *mut IXmlWriter, mut data: LPCWSTR) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut count: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = S_OK as HRESULT;
    WINE_TRACE!("%p %s\n", This, debugstr_w(data as *const WCHAR));
    if data.is_null() {
        return S_OK as HRESULT;
    }
    match (*This).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED as HRESULT,
        1 => {
            write_xmldecl(This, XmlStandalone_Omit);
        }
        4 | 3 => {}
        2 => return MX_E_ENCODING as HRESULT,
        5 => {
            writer_close_starttag(This);
        }
        _ => {
            (*This).state = XmlWriterState_DocClosed;
            return WR_E_INVALIDACTION as HRESULT;
        }
    }
    while *data != 0 {
        hr = writer_get_next_write_count(
            data as *const WCHAR,
            !(0 as ::core::ffi::c_uint),
            &raw mut count,
        );
        if hr < 0 as HRESULT {
            return hr;
        }
        hr = write_output_buffer(
            (*This).output,
            data as *const WCHAR,
            count as ::core::ffi::c_int,
        );
        if hr < 0 as HRESULT {
            return hr;
        }
        data = data.offset(count as isize);
    }
    return hr;
}
unsafe extern "system" fn xmlwriter_WriteRawChars(
    mut iface: *mut IXmlWriter,
    mut characters: *const WCHAR,
    mut length: UINT,
) -> HRESULT {
    let mut writer: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut hr: HRESULT = S_OK;
    let mut count: ::core::ffi::c_uint = 0;
    WINE_TRACE!("%p, %s, %d.\n", iface, debugstr_wn(characters, length as ::core::ffi::c_int), length);
    if characters.is_null() && length != 0 {
        return E_INVALIDARG;
    }
    if length == 0 {
        return S_OK;
    }
    match (*writer).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED,
        2 => return MX_E_ENCODING as ::core::ffi::c_uint as HRESULT,
        7 => return WR_E_INVALIDACTION as ::core::ffi::c_uint as HRESULT,
        1 => {
            write_xmldecl(writer, XmlStandalone_Omit);
        }
        5 => {
            writer_close_starttag(writer);
        }
        _ => {}
    }
    while length != 0 {
        hr = writer_get_next_write_count(characters, length as ::core::ffi::c_uint, &raw mut count);
        if hr < 0 {
            return hr;
        }
        hr = write_output_buffer((*writer).output, characters, count as ::core::ffi::c_int);
        if hr < 0 {
            return hr;
        }
        characters = characters.offset(count as isize);
        length = (length as ::core::ffi::c_uint).wrapping_sub(count) as UINT as UINT;
    }
    return hr;
}

unsafe extern "system" fn xmlwriter_WriteStartDocument(iface: *mut IXmlWriter, standalone: XmlStandalone) -> HRESULT {
    let This: *mut xmlwriter = impl_from_IXmlWriter(iface);

    match (*This).state as u32 {
        0 => return E_UNEXPECTED,
        3 => {
            (*This).state = XmlWriterState_DocStarted;
            return S_OK;
        }
        1 => {}
        2 => return (MX_E_ENCODING) as i32,
        _ => {
            (*This).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
    }

    return write_xmldecl(This, standalone);
}

unsafe extern "system" fn xmlwriter_WriteStartElement(iface: *mut IXmlWriter, prefix: LPCWSTR, local_name: LPCWSTR, uri: LPCWSTR) -> HRESULT {
    let This: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut prefix_len: i32 = 0;
    let mut local_len: i32 = 0;
    let mut element: *mut element = core::ptr::null_mut();
    let mut ns: *mut ns = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "(%p)->(%s %s %s)\n",
        This,
        wine_dbgstr_w(prefix as *const WCHAR),
        wine_dbgstr_w(local_name as *const WCHAR),
        wine_dbgstr_w(uri as *const WCHAR)
    );

    if local_name.is_null() {
        return E_INVALIDARG;
    }

    match (*This).state as u32 {
        0 => return E_UNEXPECTED,
        2 => return (MX_E_ENCODING) as i32,
        7 => return (WR_E_INVALIDACTION) as i32,
        5 => {
            writer_close_starttag(This);
        }
        _ => {}
    }

    /* Validate prefix and local name */
    hr = is_valid_ncname(prefix as *const WCHAR, core::ptr::addr_of_mut!(prefix_len));
    if hr < 0 {
        return hr;
    }

    hr = is_valid_ncname(local_name as *const WCHAR, core::ptr::addr_of_mut!(local_len));
    if hr < 0 {
        return hr;
    }

    if !uri.is_null()
        && wcscmp(uri as *const WCHAR, core::ptr::addr_of!(xmlnsuriW) as *const WCHAR) == 0
    {
        if prefix.is_null() {
            return (WR_E_XMLNSPREFIXDECLARATION) as HRESULT;
        }

        if is_empty_string(prefix as *const WCHAR) == 0 {
            return (WR_E_XMLNSURIDECLARATION) as HRESULT;
        }
    }

    ns = writer_find_ns(This, prefix as *const WCHAR, uri as *const WCHAR);

    element = alloc_element(This, prefix as *const WCHAR, local_name as *const WCHAR);
    if element.is_null() {
        return E_OUTOFMEMORY;
    }

    write_encoding_bom(This);
    write_node_indent(This);

    (*This).state = XmlWriterState_ElemStarted;
    (*This).set_starttagopen(1 as DWORD);

    writer_push_element(This, element);

    if ns.is_null() && is_empty_string(uri as *const WCHAR) == 0 {
        writer_push_ns(This, prefix as *const WCHAR, prefix_len, uri as *const WCHAR);
    }

    write_output_buffer_char((*This).output, '<' as u16);
    if !ns.is_null() {
        write_output_qname(
            (*This).output,
            (*ns).prefix,
            (*ns).prefix_len,
            local_name as *const WCHAR,
            local_len,
        );
    } else {
        write_output_qname(
            (*This).output,
            prefix as *const WCHAR,
            prefix_len,
            local_name as *const WCHAR,
            local_len,
        );
    }
    writer_inc_indent(This);

    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteString(iface: *mut IXmlWriter, string: *const WCHAR) -> HRESULT {
    let This: *mut xmlwriter = impl_from_IXmlWriter(iface);

    if string.is_null() {
        return S_OK;
    }

    match (*This).state as u32 {
        // XmlWriterState_Initial
        0 => return E_UNEXPECTED,
        // XmlWriterState_ElemStarted
        5 => {
            writer_close_starttag(This);
        }
        // XmlWriterState_Ready, XmlWriterState_DocClosed
        1 | 7 => {
            (*This).state = XmlWriterState_DocClosed;
            return (WR_E_INVALIDACTION) as HRESULT;
        }
        // XmlWriterState_InvalidEncoding
        2 => return (MX_E_ENCODING) as i32,
        _ => {}
    }

    (*This).set_textnode(1 as DWORD);
    return write_escaped_string(This, string, !(0));
}

unsafe extern "system" fn xmlwriter_WriteSurrogateCharEntity(iface: *mut IXmlWriter, wchLow: WCHAR, wchHigh: WCHAR) -> HRESULT {
    let mut writer: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut codepoint: ::core::ffi::c_int = 0;
    let mut bufW: [WCHAR; 16] = [0; 16];
    WINE_TRACE!("%p, %d, %d.\n", iface, wchLow as ::core::ffi::c_int, wchHigh as ::core::ffi::c_int);

    if ((IS_SURROGATE_PAIR!(wchHigh, wchLow)) == 0) {
        return (WC_E_XMLCHARACTER) as HRESULT;
    }

    match (*writer).state as ::core::ffi::c_uint {
        0 => return E_UNEXPECTED, // XmlWriterState_Initial
        2 => return (MX_E_ENCODING) as i32, // XmlWriterState_InvalidEncoding
        5 => {
            // XmlWriterState_ElemStarted
            writer_close_starttag(writer);
        }
        7 => return (WR_E_INVALIDACTION) as i32, // XmlWriterState_DocClosed
        _ => {}
    }

    codepoint = ((wchHigh as ::core::ffi::c_int - 0xd800) * 0x400)
        + (wchLow as ::core::ffi::c_int - 0xdc00)
        + 0x10000;
    swprintf(
        core::ptr::addr_of_mut!(bufW) as *mut WCHAR,
        (ARRAY_SIZE!(bufW)) as _,
        RUSTCONV_WSTR_BA835B9CE950.as_ptr(),
        codepoint,
    );
    write_output_buffer(
        (*writer).output,
        core::ptr::addr_of_mut!(bufW) as *mut WCHAR,
        -1,
    );

    return S_OK;
}

unsafe extern "system" fn xmlwriter_WriteWhitespace(iface: *mut IXmlWriter, text: LPCWSTR) -> HRESULT {
    let writer: *mut xmlwriter = impl_from_IXmlWriter(iface);
    let mut length: usize = 0;

    TRACE!("%p, %s.\n", iface, wine_dbgstr_w(text));

    match (*writer).state as u32 {
        // XmlWriterState_Initial
        0 => return E_UNEXPECTED,
        // XmlWriterState_ElemStarted
        5 => {
            writer_close_starttag(writer);
        }
        // XmlWriterState_InvalidEncoding
        2 => return (MX_E_ENCODING) as i32,
        // XmlWriterState_Ready
        1 => {}
        _ => return (WR_E_INVALIDACTION) as i32,
    }

    while *text.offset(length as isize) != 0 {
        if is_wchar_space(*text.offset(length as isize)) == 0 {
            return (WR_E_NONWHITESPACE) as HRESULT;
        }
        length = length.wrapping_add(1);
    }

    write_output_buffer((*writer).output, text as *const WCHAR, length as i32);
    return S_OK;
}

unsafe extern "system" fn xmlwriter_Flush(iface: *mut IXmlWriter) -> HRESULT {
    let mut This: *mut xmlwriter = impl_from_IXmlWriter(iface);

    // TRACE("%p\n", This) elided: no trace macro is defined for this crate and the C source omits it.

    return writeroutput_flush_stream((*This).output);
}

unsafe extern "system" fn xmlwriteroutput_QueryInterface(iface: *mut IXmlWriterOutput, riid: *const GUID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut xmlwriteroutput = impl_from_IXmlWriterOutput(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXmlWriterOutput)) != false ||
        IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    }
    else
    {
        WARN!("interface %s not implemented\n", debugstr_guid(riid));
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(iface as *mut IUnknown);

    return S_OK;
}

unsafe extern "system" fn xmlwriteroutput_AddRef(iface: *mut IXmlWriterOutput) -> ULONG {
    let output: *mut xmlwriteroutput = impl_from_IXmlWriterOutput(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*output).ref_) as *mut core::ffi::c_long) as ULONG;
    return ref_;
}

unsafe extern "system" fn xmlwriteroutput_Release(iface: *mut IXmlWriterOutput) -> ULONG {
    let This: *mut xmlwriteroutput = impl_from_IXmlWriterOutput(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, ref_0);

    if ref_0 == 0 {
        let imalloc: *mut IMalloc = (*This).imalloc;
        if !(*This).output.is_null() {
            IUnknown_Release((*This).output);
        }
        if !(*This).stream.is_null() {
            ISequentialStream_Release((*This).stream);
        }
        free_output_buffer(This);
        writeroutput_free(This, (*This).encoding_name as *mut ::core::ffi::c_void);
        writeroutput_free(This, This as *mut ::core::ffi::c_void);
        if !imalloc.is_null() {
            IMalloc_Release(imalloc);
        }
    }

    return ref_0 as ULONG;
}

#[no_mangle]
pub unsafe extern "system" fn CreateXmlWriter(
    riid: *const IID,
    mut obj: *mut *mut ::core::ffi::c_void,
    mut imalloc: *mut IMalloc,
) -> HRESULT {
    let mut writer: *mut xmlwriter = ::core::ptr::null_mut::<xmlwriter>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%s, %p, %p)\n", wine_dbgstr_guid(riid as *const GUID), obj, imalloc);
    writer = m_alloc(imalloc, ::core::mem::size_of::<xmlwriter>() as size_t) as *mut xmlwriter;
    if writer.is_null() {
        return E_OUTOFMEMORY;
    }
    memset(
        writer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlwriter>() as size_t,
    );

    (*writer).IXmlWriter_iface.lpVtbl = &raw const xmlwriter_vtbl as *const IXmlWriterVtbl;
    (*writer).ref_ = 1 as LONG;
    (*writer).imalloc = imalloc;
    if !imalloc.is_null() {
        IMalloc_AddRef(imalloc);
    }
    (*writer).bom = TRUE as BOOL;
    (*writer).conformance = XmlConformanceLevel_Document;
    (*writer).state = XmlWriterState_Initial;
    list_init(&raw mut (*writer).elements);

    hr = IXmlWriter_QueryInterface(&raw mut (*writer).IXmlWriter_iface, riid, obj);
    IXmlWriter_Release(&raw mut (*writer).IXmlWriter_iface);

    WINE_TRACE!("returning iface %p, hr %#lx.\n", *obj, hr);
    return hr;
}

unsafe extern "C" fn create_writer_output(
    mut stream: *mut IUnknown,
    mut imalloc: *mut IMalloc,
    mut encoding: xml_encoding,
    mut encoding_name: *const WCHAR,
    mut out: *mut *mut xmlwriteroutput,
) -> HRESULT {
    let mut writeroutput: *mut xmlwriteroutput = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    *out = core::ptr::null_mut();

    writeroutput = m_alloc(imalloc, core::mem::size_of::<xmlwriteroutput>() as size_t) as *mut xmlwriteroutput;
    if writeroutput.is_null() {
        return E_OUTOFMEMORY;
    }
    memset(
        writeroutput as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<xmlwriteroutput>() as size_t,
    );

    (*writeroutput).IXmlWriterOutput_iface.lpVtbl =
        core::ptr::addr_of!(xmlwriteroutputvtbl) as *const IUnknownVtbl;
    (*writeroutput).ref_ = 1;
    (*writeroutput).imalloc = imalloc;
    if !imalloc.is_null() {
        IMalloc_AddRef(imalloc);
    }
    (*writeroutput).encoding = encoding;
    hr = init_output_buffer(writeroutput);
    if hr < 0 {
        IUnknown_Release(core::ptr::addr_of_mut!((*writeroutput).IXmlWriterOutput_iface));
        return hr;
    }

    if !encoding_name.is_null() {
        let mut size: ::core::ffi::c_uint = ((lstrlenW(encoding_name as LPCWSTR)
            + 1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>())
            as ::core::ffi::c_uint;
        (*writeroutput).encoding_name =
            writeroutput_alloc(writeroutput, size as size_t) as *mut WCHAR;
        memcpy(
            (*writeroutput).encoding_name as *mut ::core::ffi::c_void,
            encoding_name as *const ::core::ffi::c_void,
            size as size_t,
        );
    }

    IUnknown_QueryInterface(
        stream,
        core::ptr::addr_of!(IID_IUnknown),
        core::ptr::addr_of_mut!((*writeroutput).output) as *mut *mut ::core::ffi::c_void,
    );

    *out = writeroutput;

    WINE_TRACE!("Created writer output %p\n", *out);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateXmlWriterOutputWithEncodingName(
    stream: *mut IUnknown,
    imalloc: *mut IMalloc,
    encoding: *const WCHAR,
    out: *mut *mut IXmlWriterOutput,
) -> HRESULT {
    let mut output: *mut xmlwriteroutput = core::ptr::null_mut::<xmlwriteroutput>();
    let mut xml_enc: xml_encoding = XmlEncoding_USASCII;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p %p %s %p\n", stream, imalloc, debugstr_w(encoding), out);
    if stream.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    *out = core::ptr::null_mut::<IXmlWriterOutput>();
    xml_enc = if !encoding.is_null() {
        parse_encoding_name(encoding, -1) as xml_encoding
    } else {
        XmlEncoding_UTF8 as xml_encoding
    };
    hr = create_writer_output(
        stream,
        imalloc,
        xml_enc,
        encoding,
        core::ptr::addr_of_mut!(output),
    );
    if hr >= 0 {
        *out = core::ptr::addr_of_mut!((*output).IXmlWriterOutput_iface);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CreateXmlWriterOutputWithEncodingCodePage(
    stream: *mut IUnknown,
    imalloc: *mut IMalloc,
    codepage: UINT,
    out: *mut *mut IXmlWriterOutput,
) -> HRESULT {
    let mut output: *mut xmlwriteroutput = core::ptr::null_mut();
    let mut xml_enc: xml_encoding;
    let mut hr: HRESULT;

    TRACE!("%p %p %u %p\n", stream, imalloc, codepage, out);

    if stream.is_null() || out.is_null() {
        return E_INVALIDARG;
    }

    *out = core::ptr::null_mut();

    xml_enc = get_encoding_from_codepage(codepage);
    hr = create_writer_output(
        stream,
        imalloc,
        xml_enc,
        core::ptr::null(),
        core::ptr::addr_of_mut!(output),
    );
    if hr >= 0 {
        *out = core::ptr::addr_of_mut!((*output).IXmlWriterOutput_iface) as *mut IXmlWriterOutput;
    }

    return hr;
}

// COM vtable tables — generated from writer.c by vtbl_gen.py
/// writer.c:2058 `static const IXmlWriterVtbl xmlwriter_vtbl`  (slot order: rust:types_amd64.rs)
pub static xmlwriter_vtbl: IXmlWriterVtbl = IXmlWriterVtbl {
    QueryInterface: Some(xmlwriter_QueryInterface),
    AddRef: Some(xmlwriter_AddRef),
    Release: Some(xmlwriter_Release),
    SetOutput: Some(xmlwriter_SetOutput),
    GetProperty: Some(xmlwriter_GetProperty),
    SetProperty: Some(xmlwriter_SetProperty),
    WriteAttributes: Some(xmlwriter_WriteAttributes),
    WriteAttributeString: Some(xmlwriter_WriteAttributeString),
    WriteCData: Some(xmlwriter_WriteCData),
    WriteCharEntity: Some(xmlwriter_WriteCharEntity),
    WriteChars: Some(xmlwriter_WriteChars),
    WriteComment: Some(xmlwriter_WriteComment),
    WriteDocType: Some(xmlwriter_WriteDocType),
    WriteElementString: Some(xmlwriter_WriteElementString),
    WriteEndDocument: Some(xmlwriter_WriteEndDocument),
    WriteEndElement: Some(xmlwriter_WriteEndElement),
    WriteEntityRef: Some(xmlwriter_WriteEntityRef),
    WriteFullEndElement: Some(xmlwriter_WriteFullEndElement),
    WriteName: Some(xmlwriter_WriteName),
    WriteNmToken: Some(xmlwriter_WriteNmToken),
    WriteNode: Some(xmlwriter_WriteNode),
    WriteNodeShallow: Some(xmlwriter_WriteNodeShallow),
    WriteProcessingInstruction: Some(xmlwriter_WriteProcessingInstruction),
    WriteQualifiedName: Some(xmlwriter_WriteQualifiedName),
    WriteRaw: Some(xmlwriter_WriteRaw),
    WriteRawChars: Some(xmlwriter_WriteRawChars),
    WriteStartDocument: Some(xmlwriter_WriteStartDocument),
    WriteStartElement: Some(xmlwriter_WriteStartElement),
    WriteString: Some(xmlwriter_WriteString),
    WriteSurrogateCharEntity: Some(xmlwriter_WriteSurrogateCharEntity),
    WriteWhitespace: Some(xmlwriter_WriteWhitespace),
    Flush: Some(xmlwriter_Flush),
};

/// writer.c:2147 `static const IUnknownVtbl xmlwriteroutputvtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmlwriteroutputvtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(xmlwriteroutput_QueryInterface),
    AddRef: Some(xmlwriteroutput_AddRef),
    Release: Some(xmlwriteroutput_Release),
};
