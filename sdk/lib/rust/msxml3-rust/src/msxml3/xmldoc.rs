use crate::msxml3::saxreader::SAXXMLReader_create;
use crate::msxml3::saxreader::element;
use crate::msxml3::dispex::get_typeinfo;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;

pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_C9A96A98ED9B: [u16; 46] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0078, 0x006D, 0x006C,
    0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0073, 0x0061, 0x0078, 0x002F, 0x0070,
    0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0069, 0x0065, 0x0073, 0x002F,
    0x006C, 0x0065, 0x0078, 0x0069, 0x0063, 0x0061, 0x006C, 0x002D, 0x0068, 0x0061,
    0x006E, 0x0064, 0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_D698E77C4A4C: [u16; 4] = [0x0031u16, 0x002E, 0x0030, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub entry: list,
    pub name: BSTR,
    pub value: BSTR,
}
pub type Pattribute = *mut attribute;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct node {
    pub entry: list,
    pub refcount: LONG,
    pub name: BSTR,
    pub data: BSTR,
    pub type_: LONG,

    pub parent: *mut node,
    pub children: list,
    pub attributes: list,
}
pub type Pnode = *mut node;

pub const PARSE_TEXT_TYPE_NONE: i32 = 0;
pub const PARSE_TEXT_TYPE_CDATA: i32 = 1;
pub const PARSE_TEXT_TYPE_TEXT: i32 = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct buffer {
    pub text: *mut WCHAR,
    pub count: usize,
    pub size: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct parse_context_dtd {
    pub name: BSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct parse_context {
    pub content_handler: ISAXContentHandler,
    pub lexical_handler: ISAXLexicalHandler,
    pub reader: *mut ISAXXMLReader,

    pub node: *mut node,

    pub buffer: buffer,
    pub text_type: i32,

    /* Parsed output */
    pub root: *mut node,
    pub dtd: parse_context_dtd,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _xmlelem {
    pub IXMLElement2_iface: IXMLElement2,
    pub ref_: LONG,
    pub node: *mut node,
}
pub type xmlelem = _xmlelem;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _xmlelem_collection {
    pub IXMLElementCollection_iface: IXMLElementCollection,
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub ref_: LONG,
    pub length: LONG,
    pub node: *mut node,

    pub current: LONG,
}
pub type xmlelem_collection = _xmlelem_collection;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmldoc_dtd {
    pub name: BSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _xmldoc {
    pub IXMLDocument2_iface: IXMLDocument2,
    pub IPersistStreamInit_iface: IPersistStreamInit,
    pub ref_: LONG,

    pub root: *mut node,
    pub dtd: xmldoc_dtd,
}
pub type xmldoc = _xmldoc;

unsafe extern "C" fn _node_grab(node: *mut node) -> *mut node {
    (*node).refcount += 1;
    return node;
}

unsafe extern "C" fn _node_remove_child(parent: *mut node, child: *mut node) -> HRESULT {
    if parent != (*child).parent {
        return E_INVALIDARG;
    }

    list_remove(&raw mut (*child).entry);
    (*child).parent = core::ptr::null_mut::<node>();
    _node_release(child);

    return S_OK;
}

unsafe extern "C" fn _node_release(node: *mut node) {
    let mut attr: *mut attribute = core::ptr::null_mut::<attribute>();
    let mut next_attr: *mut attribute = core::ptr::null_mut::<attribute>();
    let mut child: *mut node = core::ptr::null_mut::<node>();
    let mut next_child: *mut node = core::ptr::null_mut::<node>();
    if node.is_null() || {
        (*node).refcount -= 1;
        (*node).refcount != 0
    } {
        return;
    }
    child = ((*node).children.next as *mut u8).offset(
        -(core::mem::offset_of!(node, entry) as isize),
    ) as *mut node;
    next_child = ((*child).entry.next as *mut u8).offset(
        -(core::mem::offset_of!(node, entry) as isize),
    ) as *mut node;
    while core::ptr::addr_of_mut!((*child).entry) != core::ptr::addr_of_mut!((*node).children) {
        _node_remove_child(node, child);
        child = next_child;
        next_child = ((*child).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(node, entry) as isize),
        ) as *mut node;
    }
    attr = ((*node).attributes.next as *mut u8).offset(
        -(core::mem::offset_of!(attribute, entry) as isize),
    ) as *mut attribute;
    next_attr = ((*attr).entry.next as *mut u8).offset(
        -(core::mem::offset_of!(attribute, entry) as isize),
    ) as *mut attribute;
    while core::ptr::addr_of_mut!((*attr).entry) != core::ptr::addr_of_mut!((*node).attributes) {
        _node_release_attribute(attr);
        attr = next_attr;
        next_attr = ((*attr).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(attribute, entry) as isize),
        ) as *mut attribute;
    }
    SysFreeString((*node).name);
    free(node as *mut core::ffi::c_void);
}

unsafe extern "C" fn _node_get_child(node: *mut node, mut index: LONG) -> *mut node {
    let mut child: *mut node = core::ptr::null_mut();

    if list_empty(core::ptr::addr_of_mut!((*node).children)) != 0 {
        return core::ptr::null_mut();
    }

    child = ((*node).children.next as *mut u8).offset(
        -(core::mem::offset_of!(node, entry) as isize),
    ) as *mut node;
    while core::ptr::addr_of_mut!((*child).entry) != core::ptr::addr_of_mut!((*node).children) {
        index -= 1;
        if index == -1 {
            break;
        }
        child = ((*child).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(node, entry) as isize),
        ) as *mut node;
    }

    if index > -1 {
        core::ptr::null_mut()
    } else {
        _node_grab(child)
    }
}

unsafe extern "C" fn _node_append_child(parent: *mut node, child: *mut node) {
    (*child).parent = parent;
    list_add_tail(&raw mut (*parent).children, &raw mut (*child).entry);
    _node_grab(child);
}

unsafe extern "C" fn _node_prepend_child(parent: *mut node, child: *mut node) {
    (*child).parent = parent;
    list_add_head(&raw mut (*parent).children, &raw mut (*child).entry);
    _node_grab(child);
}

unsafe extern "C" fn _node_add_child(parent: *mut node, child: *mut node) {
    _node_grab(child);
    if !(*child).parent.is_null() {
        _node_remove_child((*child).parent, child);
    }
    _node_prepend_child(parent, child);
    _node_release(child);
}

unsafe extern "C" fn _node_get_tagname(mut node: *mut node, mut p: *mut BSTR) -> HRESULT {
    let mut hr: HRESULT = E_NOTIMPL;
    if p.is_null() {
        return E_INVALIDARG;
    }
    if ((*node).type_) as u32 == XMLELEMTYPE_ELEMENT || ((*node).type_) as u32 == XMLELEMTYPE_PI {
        hr = return_bstr((*node).name as *const WCHAR, p);
        if hr >= 0 {
            CharUpperBuffW(*p, SysStringLen(*p) as DWORD);
        }
    } else {
        *p = ::core::ptr::null_mut::<OLECHAR>();
    }
    return hr;
}

unsafe extern "C" fn _node_put_tagname(node: *mut node, p: BSTR) -> HRESULT {
    SysFreeString((*node).name);
    return return_bstr(p as *const WCHAR, &raw mut (*node).name);
}

unsafe extern "C" fn _node_release_attribute(attr: *mut attribute) {
    list_remove(core::ptr::addr_of_mut!((*attr).entry));
    SysFreeString((*attr).name);
    SysFreeString((*attr).value);
    free(attr as *mut core::ffi::c_void);
}

unsafe extern "C" fn _node_get_attribute(node: *mut node, name: *const WCHAR) -> *mut attribute {
    let mut attr: *mut attribute = ::core::ptr::null_mut::<attribute>();
    attr = ((*node).attributes.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(attribute, entry) as isize),
    ) as *mut attribute;
    while core::ptr::addr_of_mut!((*attr).entry) != core::ptr::addr_of_mut!((*node).attributes) {
        if wcsicmp((*attr).name as *const wchar_t, name as *const wchar_t) == 0 {
            return attr;
        }
        attr = ((*attr).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(attribute, entry) as isize),
        ) as *mut attribute;
    }
    return ::core::ptr::null_mut::<attribute>();
}

unsafe extern "C" fn _node_remove_attribute(
    node: *mut node,
    name: *const WCHAR,
) -> HRESULT {
    let mut attr: *mut attribute;

    if name.is_null() {
        return E_INVALIDARG;
    }

    attr = _node_get_attribute(node, name);
    if attr.is_null() {
        return S_FALSE;
    }

    _node_release_attribute(attr);
    S_OK
}

unsafe extern "C" fn _node_append_attribute(
    node: *mut node,
    name: *const WCHAR,
    n_len: i32,
    value: *const WCHAR,
    v_len: i32,
) -> HRESULT {
    let mut attr: *mut attribute = core::ptr::null_mut();

    attr = calloc(1, (core::mem::size_of::<attribute>()) as _) as *mut attribute;
    if attr.is_null() {
        return E_OUTOFMEMORY;
    }
    (*attr).name = if n_len == -1 {
        SysAllocString(name)
    } else {
        SysAllocStringLen(name, n_len as u32)
    };
    (*attr).value = if v_len == -1 {
        SysAllocString(value)
    } else {
        SysAllocStringLen(value, v_len as u32)
    };
    list_add_tail(core::ptr::addr_of_mut!((*node).attributes), core::ptr::addr_of_mut!((*attr).entry));

    return S_OK;
}

unsafe extern "C" fn _node_set_attribute_value(node: *mut node, name: *const WCHAR, value: *const VARIANT) -> HRESULT {
    let mut attr: *mut attribute = core::ptr::null_mut::<attribute>();
    if name.is_null() || V_VT!(value) as i32 != VT_BSTR as i32 {
        return E_INVALIDARG;
    }
    attr = _node_get_attribute(node, name);
    if attr.is_null() {
        return _node_append_attribute(node, name, -(1 as i32), V_BSTR!(value) as *const WCHAR, SysStringLen(V_BSTR!(value)) as i32);
    }
    SysFreeString((*attr).value);
    return return_bstr(V_BSTR!(value) as *const WCHAR, core::ptr::addr_of_mut!((*attr).value));
}

unsafe extern "C" fn _node_get_attribute_value(
    node: *mut node,
    name: *const WCHAR,
    value: *mut VARIANT,
) -> HRESULT {
    let mut attr: *mut attribute;

    if value.is_null() {
        return E_INVALIDARG;
    }

    VariantInit(value);

    attr = _node_get_attribute(node, name);
    if attr.is_null() {
        return S_FALSE;
    }

    (*value).n1.n2.vt = VT_BSTR as VARTYPE;
    return return_bstr((*attr).value as *const WCHAR, &raw mut (*value).n1.n2.n3.bstrVal);
}

unsafe extern "C" fn node_create(name: *const WCHAR, name_len: i32, type_: LONG, ret: *mut *mut node) -> HRESULT {
    let mut node: *mut node = core::ptr::null_mut();
    *ret = core::ptr::null_mut();

    node = calloc(1, (core::mem::size_of::<node>()) as _) as *mut node;
    if node.is_null() {
        return E_OUTOFMEMORY;
    }

    (*node).refcount = 1;
    (*node).name = SysAllocStringLen(name, name_len as u32);
    (*node).type_ = type_;
    list_init(core::ptr::addr_of_mut!((*node).children));
    list_init(core::ptr::addr_of_mut!((*node).attributes));

    *ret = node;

    S_OK
}

unsafe extern "C" fn text_buffer_append(
    buffer: *mut buffer,
    chars: *const WCHAR,
    count: i32,
) -> HRESULT {
    if count == 0 {
        return S_OK;
    }

    if !array_reserve(
        core::ptr::addr_of_mut!((*buffer).text) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*buffer).size),
        (*buffer).count + count as usize,
        core::mem::size_of::<WCHAR>(),
    ) {
        return E_OUTOFMEMORY;
    }

    memcpy(
        ((*buffer).text.add((*buffer).count)).cast(),
        (chars).cast(),
        count as usize * core::mem::size_of::<WCHAR>(),
    );
    (*buffer).count += count as usize;

    S_OK
}

unsafe extern "C" fn node_dump_text(node: *const node, buffer: *mut buffer) {
    let mut child: *mut node = ::core::ptr::null_mut::<node>();
    child = ((*node).children.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(node, entry) as ::core::ffi::c_ulonglong as isize),
    ) as *mut node;
    while &raw mut (*child).entry != &raw const (*node).children as *mut list {
        if ((*child).type_) as u32 == XMLELEMTYPE_TEXT {
            text_buffer_append(
                buffer,
                (*child).data as *const WCHAR,
                SysStringLen((*child).data) as ::core::ffi::c_int,
            );
        } else {
            node_dump_text(child, buffer);
        }
        child = ((*child).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(node, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut node;
    }
}

unsafe extern "C" fn _node_get_text(node: *mut node, p: *mut BSTR) -> HRESULT {
    let mut buffer: buffer = buffer {
        text: core::ptr::null_mut::<WCHAR>(),
        count: 0,
        size: 0,
    };

    if p.is_null() {
        return E_INVALIDARG;
    }

    if ((*node).type_) as u32 == XMLELEMTYPE_ELEMENT {
        node_dump_text(node, &mut buffer);
        *p = SysAllocStringLen(buffer.text, (buffer.count) as UINT);
        free(buffer.text as *mut core::ffi::c_void);
        return if !(*p).is_null() { S_OK } else { E_OUTOFMEMORY };
    }

    return_bstr(
        if !(*node).data.is_null() { (*node).data as *const WCHAR } else { RUSTCONV_WSTR_96A296D224F2.as_ptr() },
        p,
    )
}

unsafe extern "C" fn is_whitespace(mut chars: *const WCHAR, mut count: size_t) -> bool {
    while count != 0 {
        count = count.wrapping_sub(1);
        if !(*chars == 0x20 || *chars == 0x9 || *chars == 0xd || *chars == 0xa) {
            return false;
        }
        chars = chars.offset(1);
    }

    true
}

unsafe extern "C" fn parse_create_text_node(c: *mut parse_context) -> HRESULT {
    let mut node: *mut node = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*c).node.is_null() {
        return E_UNEXPECTED;
    }

    if (*c).text_type == PARSE_TEXT_TYPE_NONE {
        return S_OK;
    }

    if (*c).text_type == PARSE_TEXT_TYPE_TEXT {
        if is_whitespace((*c).buffer.text, (*c).buffer.count) != false {
            (*c).buffer.count = 0;
            (*c).text_type = PARSE_TEXT_TYPE_NONE;
            return S_OK;
        }
    }

    hr = node_create(
        RUSTCONV_WSTR_96A296D224F2.as_ptr(),
        0,
        (XMLELEMTYPE_TEXT) as LONG,
        &mut node,
    );
    if hr < 0 {
        return hr;
    }
    (*node).data = SysAllocStringLen((*c).buffer.text, (*c).buffer.count as u32);

    _node_append_child((*c).node, node);
    _node_release(node);

    (*c).buffer.count = 0;
    (*c).text_type = PARSE_TEXT_TYPE_NONE;

    hr
}

unsafe extern "C" fn impl_from_ISAXContentHandler(iface: *mut ISAXContentHandler) -> *mut parse_context {
    return CONTAINING_RECORD!(iface, parse_context, content_handler);
}

unsafe extern "system" fn parse_content_handler_QueryInterface(iface: *mut ISAXContentHandler, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ISAXContentHandler)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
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

unsafe extern "C" fn node_set_attributes(node: *mut node, attrs: *mut ISAXAttributes) {
    let mut count: ::core::ffi::c_int = 0;
    let mut n_len: ::core::ffi::c_int = 0;
    let mut v_len: ::core::ffi::c_int = 0;
    let mut n: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut v: *const WCHAR = ::core::ptr::null::<WCHAR>();
    ISAXAttributes_getLength(attrs, &raw mut count);
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < count {
        ISAXAttributes_getQName(attrs, i, &raw mut n, &raw mut n_len);
        ISAXAttributes_getValue(attrs, i, &raw mut v, &raw mut v_len);
        _node_append_attribute(node, n, n_len, v, v_len);
        i += 1;
    }
}
unsafe extern "system" fn parse_content_handler_startElement(
    iface: *mut ISAXContentHandler,
    uri: *const WCHAR,
    uri_len: i32,
    name: *const WCHAR,
    name_len: i32,
    qname: *const WCHAR,
    qname_len: i32,
    attrs: *mut ISAXAttributes,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXContentHandler(iface);
    let mut node: *mut node = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = parse_create_text_node(c);

    hr = node_create(qname, qname_len, (XMLELEMTYPE_ELEMENT) as LONG, &mut node);
    if hr < 0 {
        return hr;
    }

    if !(*c).node.is_null() {
        _node_append_child((*c).node, node);
        _node_release(node);
    }

    if (*c).root.is_null() {
        (*c).root = node;
    }

    (*c).node = node;
    if !attrs.is_null() {
        node_set_attributes(node, attrs);
    }

    return S_OK;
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
    let mut hr: HRESULT;

    hr = parse_create_text_node(c);
    if hr < 0 {
        return hr;
    }
    (*c).node = (*(*c).node).parent;
    return S_OK;
}

unsafe extern "system" fn parse_content_handler_characters(
    iface: *mut ISAXContentHandler,
    chars: *const WCHAR,
    count: core::ffi::c_int,
) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXContentHandler(iface);

    if (*c).node.is_null() {
        return E_UNEXPECTED;
    }

    if (*c).text_type as core::ffi::c_uint
        == PARSE_TEXT_TYPE_NONE as core::ffi::c_int as core::ffi::c_uint
    {
        (*c).text_type = PARSE_TEXT_TYPE_TEXT;
    }

    return text_buffer_append(core::ptr::addr_of_mut!((*c).buffer), chars, count);
}
unsafe extern "system" fn parse_content_handler_ignorableWhitespace(
    iface: *mut ISAXContentHandler,
    chars: *const WCHAR,
    count: i32,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn parse_content_handler_processingInstruction(iface: *mut ISAXContentHandler, target: *const WCHAR, target_len: i32, data: *const WCHAR, data_len: i32) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXContentHandler(iface);
    let mut pi: *mut node = core::ptr::null_mut();
    let mut text: *mut node = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*c).node.is_null() {
        return E_UNEXPECTED;
    }

    hr = parse_create_text_node(c);
    if hr < 0 {
        return hr;
    }

    /* TODO: error path */
    hr = node_create(target, target_len, (XMLELEMTYPE_PI) as LONG, &mut pi);
    if hr < 0 {
        return hr;
    }

    hr = node_create(RUSTCONV_WSTR_96A296D224F2.as_ptr(), 0, (XMLELEMTYPE_TEXT) as LONG, &mut text);
    (*text).data = SysAllocStringLen(data, (data_len) as UINT);

    _node_append_child((*c).node, pi);
    _node_append_child((*c).node, text);
    _node_release(pi);
    _node_release(text);

    return S_OK;
}
unsafe extern "system" fn parse_content_handler_skippedEntity(
    iface: *mut ISAXContentHandler,
    name: *const WCHAR,
    name_len: i32,
) -> HRESULT {
    S_OK
}

unsafe extern "C" fn impl_from_ISAXLexicalHandler(iface: *mut ISAXLexicalHandler) -> *mut parse_context {
    CONTAINING_RECORD!(iface, parse_context, lexical_handler)
}

unsafe extern "system" fn parse_lexical_handler_QueryInterface(iface: *mut ISAXLexicalHandler, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ISAXLexicalHandler)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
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
unsafe extern "system" fn parse_lexical_handler_startDTD(iface: *mut ISAXLexicalHandler, name: *const WCHAR, name_len: i32, pubid: *const WCHAR, pubid_len: i32, sysid: *const WCHAR, sysid_len: i32) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXLexicalHandler(iface);
    SysFreeString((*c).dtd.name);
    (*c).dtd.name = SysAllocStringLen(name, (name_len) as UINT);
    CharUpperBuffW((*c).dtd.name, SysStringLen((*c).dtd.name));
    return S_OK;
}
unsafe extern "system" fn parse_lexical_handler_endDTD(
    iface: *mut ISAXLexicalHandler,
) -> HRESULT {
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
    let mut hr: HRESULT;

    hr = parse_create_text_node(c);
    if hr < 0 {
        return hr;
    }
    (*c).text_type = PARSE_TEXT_TYPE_CDATA;
    return S_OK;
}
unsafe extern "system" fn parse_lexical_handler_endCDATA(iface: *mut ISAXLexicalHandler) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXLexicalHandler(iface);
    parse_create_text_node(c)
}
unsafe extern "system" fn parse_lexical_handler_comment(iface: *mut ISAXLexicalHandler, chars: *const u16, count: i32) -> HRESULT {
    let c: *mut parse_context = impl_from_ISAXLexicalHandler(iface);
    let mut node: *mut node = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*c).node.is_null() {
        return E_UNEXPECTED;
    }

    hr = parse_create_text_node(c);

    hr = node_create(RUSTCONV_WSTR_96A296D224F2.as_ptr(), 0, (XMLELEMTYPE_COMMENT) as LONG, &mut node);
    if hr < 0 {
        return hr;
    }
    (*node).data = SysAllocStringLen(chars, count as u32);

    _node_append_child((*c).node, node);
    _node_release(node);

    return S_OK;
}

unsafe extern "C" fn parse_context_init(c: *mut parse_context) -> HRESULT {
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut v: VARIANT = core::mem::zeroed();

    memset(c as *mut core::ffi::c_void, 0, core::mem::size_of::<parse_context>());
    (*c).content_handler.lpVtbl = &parse_content_handler_vtbl;
    (*c).lexical_handler.lpVtbl = &parse_lexical_handler_vtbl;

    hr = SAXXMLReader_create(MSXML3, &mut unk as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    IUnknown_QueryInterface(unk, &IID_ISAXXMLReader, &mut (*c).reader as *mut *mut ISAXXMLReader as *mut *mut core::ffi::c_void);
    IUnknown_Release(unk);

    ISAXXMLReader_putContentHandler((*c).reader, &mut (*c).content_handler);

    V_VT!(&mut v) = (VT_UNKNOWN as u16);
    V_UNKNOWN!(&mut v) = &mut (*c).lexical_handler as *mut _ as *mut IUnknown;
    ISAXXMLReader_putProperty((*c).reader, RUSTCONV_WSTR_C9A96A98ED9B.as_ptr(), v);

    hr
}

unsafe extern "C" fn parse_context_cleanup(c: *mut parse_context) {
    _node_release((*c).root);
    SysFreeString((*c).dtd.name);
    free(((*c).buffer.text).cast());
    if !(*c).reader.is_null() {
        ISAXXMLReader_Release((*c).reader);
    }
}

unsafe extern "C" fn impl_from_IXMLElement2(iface: *mut IXMLElement2) -> *mut xmlelem {
    return CONTAINING_RECORD!(iface, xmlelem, IXMLElement2_iface);
}

unsafe extern "system" fn xmlelem_QueryInterface(iface: *mut IXMLElement2, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut xmlelem = impl_from_IXMLElement2(iface);
    let _ = This;

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IXMLElement)
        || IsEqualGUID!(riid, &raw const IID_IXMLElement2)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLElement2_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn xmlelem_AddRef(iface: *mut IXMLElement2) -> ULONG {
    let This: *mut xmlelem = impl_from_IXMLElement2(iface);
    return (InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_))) as ULONG;
}

unsafe extern "system" fn xmlelem_Release(iface: *mut IXMLElement2) -> ULONG {
    let This: *mut xmlelem = impl_from_IXMLElement2(iface);
    let mut ref_: LONG;

    ref_ = InterlockedDecrement(&raw mut (*This).ref_) as LONG;
    if ref_ == 0 {
        _node_release((*This).node);
        free(This as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}

unsafe extern "system" fn xmlelem_GetTypeInfoCount(iface: *mut IXMLElement2, pctinfo: *mut UINT) -> HRESULT {
    TRACE!("{:p}, {:p}.\n", iface, pctinfo);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn xmlelem_GetTypeInfo(
    iface: *mut IXMLElement2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("%p, %u, %lx, %p.\n", iface, iTInfo, lcid, ppTInfo);
    return get_typeinfo(IXMLElement2_tid, ppTInfo);
}

unsafe extern "system" fn xmlelem_GetIDsOfNames(iface: *mut IXMLElement2, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);

    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(IXMLElement2_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn xmlelem_Invoke(
    iface: *mut IXMLElement2,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IXMLElement2_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(typeinfo, iface as PVOID, dispIdMember as MEMBERID, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}
unsafe extern "system" fn xmlelem_get_tagName(
    iface: *mut IXMLElement2,
    p: *mut BSTR,
) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);

    return _node_get_tagname((*element).node, p);
}

unsafe extern "system" fn xmlelem_put_tagName(iface: *mut IXMLElement2, p: BSTR) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);

    return _node_put_tagname((*element).node, p);
}
unsafe extern "system" fn xmlelem_get_parent(iface: *mut IXMLElement2, parent: *mut *mut IXMLElement2) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);

    if parent.is_null() {
        return E_INVALIDARG;
    }

    *parent = core::ptr::null_mut();

    if (*(*element).node).parent.is_null() {
        return S_FALSE;
    }

    xmlelement_create((*(*element).node).parent, parent)
}
unsafe extern "system" fn xmlelem_setAttribute(
    iface: *mut IXMLElement2,
    name: BSTR,
    mut value: VARIANT,
) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);

    return _node_set_attribute_value((*element).node, name as *const WCHAR, &raw mut value);
}

unsafe extern "system" fn xmlelem_getAttribute(
    iface: *mut IXMLElement2,
    name: BSTR,
    value: *mut VARIANT,
) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);

    return _node_get_attribute_value((*element).node, name as *const WCHAR, value);
}
unsafe extern "system" fn xmlelem_removeAttribute(iface: *mut IXMLElement2, name: BSTR) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);
    return _node_remove_attribute((*element).node, name as *const WCHAR);
}

unsafe extern "system" fn xmlelem_get_children(iface: *mut IXMLElement2, p: *mut *mut IXMLElementCollection) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    return xmlelementcollection_create((*element).node, p);
}
unsafe extern "system" fn xmlelem_get_type(iface: *mut IXMLElement2, p: *mut LONG) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = (*(*element).node).type_;
    return S_OK;
}
unsafe extern "system" fn xmlelem_get_text(iface: *mut IXMLElement2, p: *mut BSTR) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);

    return _node_get_text((*element).node, p);
}
unsafe extern "system" fn xmlelem_put_text(iface: *mut IXMLElement2, p: BSTR) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);

    if ((*(*element).node).type_) as u32 == XMLELEMTYPE_ELEMENT {
        return E_NOTIMPL;
    }

    SysFreeString((*(*element).node).data);
    (*(*element).node).data = core::ptr::null_mut();
    return return_bstr(p, &raw mut (*(*element).node).data);
}

unsafe extern "system" fn xmlelem_addChild(
    iface: *mut IXMLElement2,
    child_iface: *mut IXMLElement2,
    index: LONG,
    reserved: LONG,
) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);
    let child: *mut xmlelem = impl_from_IXMLElement2(child_iface);

    /* TODO: test what index argument does */
    _node_add_child((*element).node, (*child).node);
    return S_OK;
}
unsafe extern "system" fn xmlelem_removeChild(
    iface: *mut IXMLElement2,
    child_iface: *mut IXMLElement2,
) -> HRESULT {
    let element: *mut xmlelem = impl_from_IXMLElement2(iface);
    let child: *mut xmlelem = impl_from_IXMLElement2(child_iface);

    if child_iface.is_null() {
        return E_INVALIDARG;
    }

    return _node_remove_child((*element).node, (*child).node);
}
unsafe extern "system" fn xmlelem_attributes(
    iface: *mut IXMLElement2,
    p: *mut *mut IXMLElementCollection,
) -> HRESULT {
    FIXME!("%p, %p stub\n", iface, p);
    E_NOTIMPL
}

unsafe extern "C" fn xmlelement_create(node: *mut node, ret: *mut *mut IXMLElement2) -> HRESULT {
    let mut elem: *mut xmlelem;

    if ret.is_null() {
        return E_INVALIDARG;
    }

    *ret = core::ptr::null_mut();

    elem = calloc(1, (core::mem::size_of::<xmlelem>()) as _) as *mut xmlelem;
    if elem.is_null() {
        return E_OUTOFMEMORY;
    }

    (*elem).IXMLElement2_iface.lpVtbl = &raw const xmlelem_vtbl as *const IXMLElement2Vtbl;
    (*elem).ref_ = 1;
    (*elem).node = _node_grab(node);

    *ret = &raw mut (*elem).IXMLElement2_iface;

    return S_OK;
}

unsafe extern "C" fn impl_from_IXMLElementCollection(
    iface: *mut IXMLElementCollection,
) -> *mut xmlelem_collection {
    return CONTAINING_RECORD!(iface, xmlelem_collection, IXMLElementCollection_iface);
}

unsafe extern "C" fn impl_from_IEnumVARIANT(iface: *mut IEnumVARIANT) -> *mut xmlelem_collection {
    return CONTAINING_RECORD!(iface, xmlelem_collection, IEnumVARIANT_iface);
}

unsafe extern "system" fn xmlelem_collection_QueryInterface(iface: *mut IXMLElementCollection, riid: REFIID, ppvObject: *mut LPVOID) -> HRESULT {
    let This: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IXMLElementCollection)
    {
        *ppvObject = iface as LPVOID;
    } else if IsEqualGUID!(riid, &raw const IID_IEnumVARIANT) {
        *ppvObject = &raw mut (*This).IEnumVARIANT_iface as LPVOID;
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLElementCollection_AddRef(iface);

    S_OK
}
unsafe extern "system" fn xmlelem_collection_AddRef(iface: *mut IXMLElementCollection) -> ULONG {
    let This: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);
    return InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;
}
unsafe extern "system" fn xmlelem_collection_Release(iface: *mut IXMLElementCollection) -> ULONG {
    let collection: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*collection).ref_) as *mut LONG);

    if ref_ == 0 {
        _node_release((*collection).node);
        free(collection as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn xmlelem_collection_GetTypeInfoCount(
    iface: *mut IXMLElementCollection,
    pctinfo: *mut UINT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn xmlelem_collection_GetTypeInfo(
    iface: *mut IXMLElementCollection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn xmlelem_collection_GetIDsOfNames(
    iface: *mut IXMLElementCollection,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn xmlelem_collection_Invoke(
    iface: *mut IXMLElementCollection,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    FIXME!("\n");
    E_NOTIMPL
}
unsafe extern "system" fn xmlelem_collection_put_length(
    iface: *mut IXMLElementCollection,
    v: LONG,
) -> HRESULT {
    TRACE!("%p, %ld.\n", iface, v);
    E_FAIL
}
unsafe extern "system" fn xmlelem_collection_get_length(
    iface: *mut IXMLElementCollection,
    p: *mut LONG,
) -> HRESULT {
    let collection: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = list_count(core::ptr::addr_of_mut!((*(*collection).node).children)) as LONG;
    return S_OK;
}
unsafe extern "system" fn xmlelem_collection_get__newEnum(
    iface: *mut IXMLElementCollection,
    ppUnk: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);

    if ppUnk.is_null() {
        return E_INVALIDARG;
    }

    IXMLElementCollection_AddRef(iface);
    *ppUnk = &raw mut (*This).IEnumVARIANT_iface as *mut IUnknown;
    return S_OK;
}
unsafe extern "system" fn xmlelem_collection_item(
    iface: *mut IXMLElementCollection,
    var1: VARIANT,
    var2: VARIANT,
    disp: *mut *mut IDispatch,
) -> HRESULT {
    let collection: *mut xmlelem_collection = impl_from_IXMLElementCollection(iface);
    let mut node: *mut node = core::ptr::null_mut();
    let mut hr: HRESULT;

    if disp.is_null() {
        return E_INVALIDARG;
    }

    *disp = core::ptr::null_mut();

    if var1.n1.n2.vt as i32 != VT_I4 as i32 || var1.n1.n2.n3.lVal < 0 {
        return E_INVALIDARG;
    }

    node = _node_get_child((*collection).node, var1.n1.n2.n3.lVal);
    if node.is_null() {
        return E_FAIL;
    }

    hr = xmlelement_create(node, disp as *mut *mut IXMLElement2);
    _node_release(node);

    hr
}
unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_QueryInterface(
    iface: *mut IEnumVARIANT,
    riid: *const IID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    let this: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false ||
        IsEqualGUID!(riid, &raw const IID_IEnumVARIANT) != false
    {
        *ppvObj = iface as LPVOID;
        IEnumVARIANT_AddRef(iface);
        return S_OK;
    }

    *ppvObj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let this: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);
    return IXMLElementCollection_AddRef(core::ptr::addr_of_mut!((*this).IXMLElementCollection_iface));
}

unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Release(
    iface: *mut IEnumVARIANT,
) -> ULONG {
    let this: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);
    return IXMLElementCollection_Release(core::ptr::addr_of_mut!((*this).IXMLElementCollection_iface));
}
unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    var: *mut VARIANT,
    fetched: *mut ULONG,
) -> HRESULT {
    let collection: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);
    let mut node: *mut node;
    let mut hr: HRESULT;
    let mut celt = celt;
    let mut var = var;

    if var.is_null() {
        return E_INVALIDARG;
    }

    if !fetched.is_null() {
        *fetched = 0;
    }

    while celt != 0 {
        node = _node_get_child((*collection).node, (*collection).current + 1);
        if node.is_null() {
            break;
        }

        (*var).n1.n2.vt = (VT_DISPATCH as u16);
        hr = xmlelement_create(node, &raw mut (*var).n1.n2.n3.pdispVal as *mut *mut IXMLElement2);
        _node_release(node);
        if hr < 0 {
            return hr;
        }

        (*collection).current += 1;
        if !fetched.is_null() {
            *fetched = (*fetched).wrapping_add(1);
        }
        var = var.offset(1);
        celt = celt.wrapping_sub(1);
    }
    if celt == 0 {
        return S_OK;
    }
    (*var).n1.n2.vt = (VT_EMPTY as u16);
    return S_FALSE;
}
unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Skip(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
) -> HRESULT {
    FIXME!("%p, %lu: stub\n", iface, celt);
    E_NOTIMPL
}
unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Reset(
    iface: *mut IEnumVARIANT,
) -> HRESULT {
    let collection: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);

    (*collection).current = -1;
    return S_OK;
}

unsafe extern "system" fn xmlelem_collection_IEnumVARIANT_Clone(
    iface: *mut IEnumVARIANT,
    ppEnum: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let This: *mut xmlelem_collection = impl_from_IEnumVARIANT(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn xmlelementcollection_create(
    mut node: *mut node,
    mut ret: *mut *mut IXMLElementCollection,
) -> HRESULT {
    let mut collection: *mut xmlelem_collection = ::core::ptr::null_mut::<xmlelem_collection>();

    *ret = ::core::ptr::null_mut::<IXMLElementCollection>();

    if list_empty(&raw mut (*node).children) != 0 {
        return S_FALSE;
    }

    collection = malloc(::core::mem::size_of::<xmlelem_collection>() as size_t)
        as *mut xmlelem_collection;
    if collection.is_null() {
        return E_OUTOFMEMORY;
    }

    (*collection).IXMLElementCollection_iface.lpVtbl =
        &raw const xmlelem_collection_vtbl as *const IXMLElementCollectionVtbl;
    (*collection).IEnumVARIANT_iface.lpVtbl =
        &raw const xmlelem_collection_IEnumVARIANTvtbl as *const IEnumVARIANTVtbl;
    (*collection).ref_ = 1 as LONG;
    (*collection).node = _node_grab(node);
    (*collection).current = -(1 as LONG);

    *ret = &raw mut (*collection).IXMLElementCollection_iface;

    return S_OK;
}

unsafe extern "C" fn impl_from_IXMLDocument2(iface: *mut IXMLDocument2) -> *mut xmldoc {
    return CONTAINING_RECORD!(iface, xmldoc, IXMLDocument2_iface);
}

unsafe extern "C" fn impl_from_IPersistStreamInit(iface: *mut IPersistStreamInit) -> *mut xmldoc {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(xmldoc, IPersistStreamInit_iface)) as *mut xmldoc;
}
unsafe extern "system" fn xmldoc_QueryInterface(iface: *mut IXMLDocument2, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut xmldoc = impl_from_IXMLDocument2(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IXMLDocument)
        || IsEqualGUID!(riid, &raw const IID_IXMLDocument2)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IPersistStreamInit, riid)
        || IsEqualGUID!(&raw const IID_IPersistStream, riid)
    {
        *ppvObject = &raw mut (*This).IPersistStreamInit_iface as *mut core::ffi::c_void;
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDocument2_AddRef(iface);

    return S_OK;
}
unsafe extern "system" fn xmldoc_AddRef(iface: *mut IXMLDocument2) -> ULONG {
    let This: *mut xmldoc = impl_from_IXMLDocument2(iface);
    let ref_0: ULONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;
    return ref_0;
}
unsafe extern "system" fn xmldoc_Release(iface: *mut IXMLDocument2) -> ULONG {
    let doc: *mut xmldoc = impl_from_IXMLDocument2(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*doc).ref_)) as LONG;

    if ref_ == 0 {
        _node_release((*doc).root);
        SysFreeString((*doc).dtd.name);
        free(doc as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}

unsafe extern "system" fn xmldoc_GetTypeInfoCount(iface: *mut IXMLDocument2, pctinfo: *mut UINT) -> HRESULT {
    *pctinfo = 1;

    return S_OK;
}

unsafe extern "system" fn xmldoc_GetTypeInfo(
    iface: *mut IXMLDocument2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    get_typeinfo(IXMLDocument2_tid, ppTInfo)
}
unsafe extern "system" fn xmldoc_GetIDsOfNames(
    iface: *mut IXMLDocument2,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);

    if rgszNames.is_null() || cNames == 0 || rgDispId.is_null() {
        return E_INVALIDARG;
    }

    hr = get_typeinfo(IXMLDocument2_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn xmldoc_Invoke(iface: *mut IXMLDocument2, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IXMLDocument2_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(typeinfo, (iface).cast(), dispIdMember, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}
unsafe extern "system" fn xmldoc_get_root(iface: *mut IXMLDocument2, p: *mut *mut IXMLElement2) -> HRESULT {
    let doc: *mut xmldoc = impl_from_IXMLDocument2(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();

    if (*doc).root.is_null() {
        return E_FAIL;
    }

    return xmlelement_create((*doc).root, p);
}
unsafe extern "system" fn xmldoc_get_fileSize(
    iface: *mut IXMLDocument2,
    p: *mut BSTR,
) -> HRESULT {
    FIXME!("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_put_fileModifiedDate(
    iface: *mut IXMLDocument2,
    p: *mut BSTR,
) -> HRESULT {
    FIXME!("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_get_fileUpdatedDate(
    iface: *mut IXMLDocument2,
    p: *mut BSTR,
) -> HRESULT {
    FIXME!("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_get_URL(iface: *mut IXMLDocument2, p: *mut BSTR) -> HRESULT {
    FIXME!("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}

unsafe extern "C" fn xmldoc_parse(mut doc: *mut xmldoc, mut stream: *mut IStream, mut url: *const WCHAR) -> HRESULT {
    let mut c: parse_context = parse_context {
        content_handler: ISAXContentHandler {
            lpVtbl: ::core::ptr::null::<ISAXContentHandlerVtbl>(),
        },
        lexical_handler: ISAXLexicalHandler {
            lpVtbl: ::core::ptr::null::<ISAXLexicalHandlerVtbl>(),
        },
        reader: ::core::ptr::null_mut::<ISAXXMLReader>(),
        node: ::core::ptr::null_mut::<node>(),
        buffer: buffer {
            text: ::core::ptr::null_mut::<WCHAR>(),
            count: 0,
            size: 0,
        },
        text_type: PARSE_TEXT_TYPE_NONE,
        root: ::core::ptr::null_mut::<node>(),
        dtd: parse_context_dtd {
            name: ::core::ptr::null_mut::<OLECHAR>(),
        },
    };
    let mut hr: HRESULT = 0;
    let mut v: VARIANT = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    hr = parse_context_init(&raw mut c);
    if hr < 0 {
        return hr;
    }
    if !url.is_null() {
        hr = ISAXXMLReader_parseURL(c.reader, url);
    } else {
        v.n1.n2.vt = VT_UNKNOWN as VARTYPE;
        v.n1.n2.n3.punkVal = stream as *mut IUnknown;
        hr = ISAXXMLReader_parse(c.reader, v);
    }
    if hr < 0 {
        WARN!("Failed to parse %#lx.\n", hr);
        parse_context_cleanup(&raw mut c);
        return hr;
    }
    _node_release((*doc).root);
    SysFreeString((*doc).dtd.name);
    memset(
        &raw mut (*doc).dtd as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of_val(&(*doc).dtd) as size_t,
    );
    (*doc).root = _node_grab(c.root);
    (*doc).dtd.name = c.dtd.name;
    c.dtd.name = ::core::ptr::null_mut::<OLECHAR>();
    parse_context_cleanup(&raw mut c);
    return S_OK;
}

unsafe extern "system" fn xmldoc_put_URL(iface: *mut IXMLDocument2, p: BSTR) -> HRESULT {
    let doc: *mut xmldoc = impl_from_IXMLDocument2(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    return xmldoc_parse(doc, core::ptr::null_mut(), p as *const WCHAR);
}
unsafe extern "system" fn xmldoc_get_mimeType(
    iface: *mut IXMLDocument2,
    p: *mut BSTR,
) -> HRESULT {
    FIXME!("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_get_readyState(
    iface: *mut IXMLDocument2,
    p: *mut LONG,
) -> HRESULT {
    FIXME!("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_get_charset(
    iface: *mut IXMLDocument2,
    p: *mut BSTR,
) -> HRESULT {
    FIXME!("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_put_charset(iface: *mut IXMLDocument2, p: BSTR) -> HRESULT {
    FIXME!("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}

unsafe extern "system" fn xmldoc_get_version(iface: *mut IXMLDocument2, p: *mut BSTR) -> HRESULT {
    let _ = iface;
    return return_bstr(RUSTCONV_WSTR_D698E77C4A4C.as_ptr(), p);
}

unsafe extern "system" fn xmldoc_get_doctype(iface: *mut IXMLDocument2, p: *mut BSTR) -> HRESULT {
    let doc: *mut xmldoc = impl_from_IXMLDocument2(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    if (*doc).dtd.name.is_null() {
        return S_FALSE;
    }

    return return_bstr((*doc).dtd.name as *const WCHAR, p);
}
unsafe extern "system" fn xmldoc_get_dtdURL(
    iface: *mut IXMLDocument2,
    p: *mut BSTR,
) -> HRESULT {
    FIXME!("(%p, %p): stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_createElement(
    iface: *mut IXMLDocument2,
    mut type_: VARIANT,
    var1: VARIANT,
    ret: *mut *mut IXMLElement2,
) -> HRESULT {
    let mut node: *mut node = core::ptr::null_mut();
    let mut hr: HRESULT;

    if ret.is_null() {
        return E_INVALIDARG;
    }

    *ret = core::ptr::null_mut();

    if V_VT!(&raw mut type_) != (VT_I4 as u16) {
        return E_INVALIDARG;
    }

    if ((V_I4!(&raw mut type_)) as u32) < XMLELEMTYPE_ELEMENT || (V_I4!(&raw mut type_)) as u32 > XMLELEMTYPE_OTHER {
        return E_NOTIMPL;
    }

    hr = node_create(RUSTCONV_WSTR_96A296D224F2.as_ptr(), 0, V_I4!(&raw mut type_), &raw mut node);
    if hr < 0 {
        return hr;
    }

    hr = xmlelement_create(node, ret);
    _node_release(node);

    return hr;
}
unsafe extern "system" fn xmldoc_get_async(
    iface: *mut IXMLDocument2,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("%p, %p stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_put_async(
    iface: *mut IXMLDocument2,
    v: VARIANT_BOOL,
) -> HRESULT {
    FIXME!("%p, %#x stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_IPersistStreamInit_QueryInterface(
    iface: *mut IPersistStreamInit,
    riid: *const IID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    let doc: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    return IXMLDocument2_QueryInterface(
        &raw mut (*doc).IXMLDocument2_iface,
        riid,
        ppvObj as *mut *mut ::core::ffi::c_void,
    );
}
unsafe extern "system" fn xmldoc_IPersistStreamInit_AddRef(iface: *mut IPersistStreamInit) -> ULONG {
    let doc: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    return IXMLDocument2_AddRef(core::ptr::addr_of_mut!((*doc).IXMLDocument2_iface));
}
unsafe extern "system" fn xmldoc_IPersistStreamInit_Release(iface: *mut IPersistStreamInit) -> ULONG {
    let doc: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    return IXMLDocument2_Release(core::ptr::addr_of_mut!((*doc).IXMLDocument2_iface));
}

unsafe extern "system" fn xmldoc_IPersistStreamInit_GetClassID(
    iface: *mut IPersistStreamInit,
    classid: *mut CLSID,
) -> HRESULT {
    WINE_TRACE!("%p, %p.\n", iface, classid);
    if classid.is_null() {
        return E_POINTER;
    }
    *classid = CLSID_XMLDocument as CLSID;
    return S_OK;
}
unsafe extern "system" fn xmldoc_IPersistStreamInit_IsDirty(
    iface: *mut IPersistStreamInit,
) -> HRESULT {
    FIXME!("(%p): stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn xmldoc_IPersistStreamInit_Load(iface: *mut IPersistStreamInit, stream: *mut IStream) -> HRESULT {
    let doc: *mut xmldoc = impl_from_IPersistStreamInit(iface);

    if stream.is_null() {
        return E_INVALIDARG;
    }

    return xmldoc_parse(doc, stream, core::ptr::null::<WCHAR>());
}
unsafe extern "system" fn xmldoc_IPersistStreamInit_Save(
    iface: *mut IPersistStreamInit,
    pStm: LPSTREAM,
    fClearDirty: BOOL,
) -> HRESULT {
    FIXME!("(%p, %p, %d): stub!\n", iface, pStm, fClearDirty);
    E_NOTIMPL
}

unsafe extern "system" fn xmldoc_IPersistStreamInit_GetSizeMax(
    mut iface: *mut IPersistStreamInit,
    mut pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    WINE_TRACE!("(%p, %p)\n", This, pcbSize);
    return E_NOTIMPL;
}

unsafe extern "system" fn xmldoc_IPersistStreamInit_InitNew(iface: *mut IPersistStreamInit) -> HRESULT {
    let This: *mut xmldoc = impl_from_IPersistStreamInit(iface);
    let _ = This;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn XMLDocument_create(ppObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut doc: *mut xmldoc;

    doc = calloc(1, (core::mem::size_of::<xmldoc>()) as _) as *mut xmldoc;
    if doc.is_null() {
        return E_OUTOFMEMORY;
    }

    (*doc).IXMLDocument2_iface.lpVtbl = core::ptr::addr_of!(xmldoc_vtbl);
    (*doc).IPersistStreamInit_iface.lpVtbl = core::ptr::addr_of!(xmldoc_IPersistStreamInit_VTable);
    (*doc).ref_ = 1;

    *ppObj = core::ptr::addr_of_mut!((*doc).IXMLDocument2_iface) as LPVOID;

    return S_OK;
}

// COM vtable tables — generated from xmldoc.c by vtbl_gen.py
/// xmldoc.c:558 `static const ISAXContentHandlerVtbl parse_content_handler_vtbl`  (slot order: rust:types_amd64.rs)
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

/// xmldoc.c:672 `static const ISAXLexicalHandlerVtbl parse_lexical_handler_vtbl`  (slot order: rust:types_amd64.rs)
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

/// xmldoc.c:993 `static const IXMLElement2Vtbl xmlelem_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmlelem_vtbl: IXMLElement2Vtbl = IXMLElement2Vtbl {
    QueryInterface: Some(xmlelem_QueryInterface),
    AddRef: Some(xmlelem_AddRef),
    Release: Some(xmlelem_Release),
    GetTypeInfoCount: Some(xmlelem_GetTypeInfoCount),
    GetTypeInfo: Some(xmlelem_GetTypeInfo),
    GetIDsOfNames: Some(xmlelem_GetIDsOfNames),
    Invoke: Some(xmlelem_Invoke),
    get_tagName: Some(xmlelem_get_tagName),
    put_tagName: Some(xmlelem_put_tagName),
    get_parent: Some(xmlelem_get_parent),
    setAttribute: Some(xmlelem_setAttribute),
    getAttribute: Some(xmlelem_getAttribute),
    removeAttribute: Some(xmlelem_removeAttribute),
    get_children: Some(xmlelem_get_children),
    get_type: Some(xmlelem_get_type),
    get_text: Some(xmlelem_get_text),
    put_text: Some(xmlelem_put_text),
    addChild: Some(xmlelem_addChild),
    removeChild: Some(xmlelem_removeChild),
    get_attributes: Some(xmlelem_attributes),
};

/// xmldoc.c:1205 `static const IXMLElementCollectionVtbl xmlelem_collection_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmlelem_collection_vtbl: IXMLElementCollectionVtbl = IXMLElementCollectionVtbl {
    QueryInterface: Some(xmlelem_collection_QueryInterface),
    AddRef: Some(xmlelem_collection_AddRef),
    Release: Some(xmlelem_collection_Release),
    GetTypeInfoCount: Some(xmlelem_collection_GetTypeInfoCount),
    GetTypeInfo: Some(xmlelem_collection_GetTypeInfo),
    GetIDsOfNames: Some(xmlelem_collection_GetIDsOfNames),
    Invoke: Some(xmlelem_collection_Invoke),
    put_length: Some(xmlelem_collection_put_length),
    get_length: Some(xmlelem_collection_get_length),
    get__newEnum: Some(xmlelem_collection_get__newEnum),
    item: Some(xmlelem_collection_item),
};

/// xmldoc.c:1318 `static const IEnumVARIANTVtbl xmlelem_collection_IEnumVARIANTvtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmlelem_collection_IEnumVARIANTvtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(xmlelem_collection_IEnumVARIANT_QueryInterface),
    AddRef: Some(xmlelem_collection_IEnumVARIANT_AddRef),
    Release: Some(xmlelem_collection_IEnumVARIANT_Release),
    Next: Some(xmlelem_collection_IEnumVARIANT_Next),
    Skip: Some(xmlelem_collection_IEnumVARIANT_Skip),
    Reset: Some(xmlelem_collection_IEnumVARIANT_Reset),
    Clone: Some(xmlelem_collection_IEnumVARIANT_Clone),
};

/// xmldoc.c:1681 `static const IXMLDocument2Vtbl xmldoc_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmldoc_vtbl: IXMLDocument2Vtbl = IXMLDocument2Vtbl {
    QueryInterface: Some(xmldoc_QueryInterface),
    AddRef: Some(xmldoc_AddRef),
    Release: Some(xmldoc_Release),
    GetTypeInfoCount: Some(xmldoc_GetTypeInfoCount),
    GetTypeInfo: Some(xmldoc_GetTypeInfo),
    GetIDsOfNames: Some(xmldoc_GetIDsOfNames),
    Invoke: Some(xmldoc_Invoke),
    get_root: Some(xmldoc_get_root),
    get_fileSize: Some(xmldoc_get_fileSize),
    get_fileModifiedDate: Some(xmldoc_put_fileModifiedDate),
    get_fileUpdatedDate: Some(xmldoc_get_fileUpdatedDate),
    get_URL: Some(xmldoc_get_URL),
    put_URL: Some(xmldoc_put_URL),
    get_mimeType: Some(xmldoc_get_mimeType),
    get_readyState: Some(xmldoc_get_readyState),
    get_charset: Some(xmldoc_get_charset),
    put_charset: Some(xmldoc_put_charset),
    get_version: Some(xmldoc_get_version),
    get_doctype: Some(xmldoc_get_doctype),
    get_dtdURL: Some(xmldoc_get_dtdURL),
    createElement: Some(xmldoc_createElement),
    get_async: Some(xmldoc_get_async),
    put_async: Some(xmldoc_put_async),
};

/// xmldoc.c:1786 `static const IPersistStreamInitVtbl xmldoc_IPersistStreamInit_VTable`  (slot order: com-sys/bindgen_i386.rs)
pub static xmldoc_IPersistStreamInit_VTable: IPersistStreamInitVtbl = IPersistStreamInitVtbl {
    QueryInterface: Some(xmldoc_IPersistStreamInit_QueryInterface),
    AddRef: Some(xmldoc_IPersistStreamInit_AddRef),
    Release: Some(xmldoc_IPersistStreamInit_Release),
    GetClassID: Some(xmldoc_IPersistStreamInit_GetClassID),
    IsDirty: Some(xmldoc_IPersistStreamInit_IsDirty),
    Load: Some(xmldoc_IPersistStreamInit_Load),
    Save: Some(xmldoc_IPersistStreamInit_Save),
    GetSizeMax: Some(xmldoc_IPersistStreamInit_GetSizeMax),
    InitNew: Some(xmldoc_IPersistStreamInit_InitNew),
};
