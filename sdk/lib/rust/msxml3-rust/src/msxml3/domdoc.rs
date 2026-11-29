use crate::msxml3::bsc::bind_url;
use crate::msxml3::bsc::create_uri;
use crate::msxml3::bsc::detach_bsc;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut PropertySelectionLanguageW: [WCHAR; 18] = [
    'S' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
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

static mut PropertySelectionNamespacesW: [WCHAR; 20] = [
    'S' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyProhibitDTDW: [WCHAR; 12] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyNewParserW: [WCHAR; 10] = [
    'N' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropValueXPathW: [WCHAR; 6] = [
    'X' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropValueXSLPatternW: [WCHAR; 11] = [
    'X' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'L' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyResolveExternalsW: [WCHAR; 17] = [
    'R' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyAllowXsltScriptW: [WCHAR; 16] = [
    'A' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'X' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyAllowDocumentFunctionW: [WCHAR; 22] = [
    'A' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'D' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'F' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyNormalizeAttributeValuesW: [WCHAR; 25] = [
    'N' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'A' as i32 as WCHAR,
    't' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'V' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut PropertyValidateOnParse: [WCHAR; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
        *b"V\0a\0l\0i\0d\0a\0t\0e\0O\0n\0P\0a\0r\0s\0e\0\0\0",
    )
};

static mut PropertyMaxElementDepth: [WCHAR; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
        *b"M\0a\0x\0E\0l\0e\0m\0e\0n\0t\0D\0e\0p\0t\0h\0\0\0",
    )
};

static mut domdoc_se_tids: [tid_t; 5] = [
    IXMLDOMNode_tid,
    IXMLDOMDocument_tid,
    IXMLDOMDocument2_tid,
    IXMLDOMDocument3_tid,
    NULL_tid,
];

static mut domdoc_iface_tids: [tid_t; 2] = [IXMLDOMDocument3_tid, NULL_tid];

static mut domdoc_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMDocument3_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domdoc_iface_tids as *const tid_t,
    }
};

pub const EVENTID_READYSTATECHANGE: i32 = 0;
pub const EVENTID_DATAAVAILABLE: i32 = 1;
pub const EVENTID_TRANSFORMNODE: i32 = 2;
pub const EVENTID_LAST: i32 = 3;
pub type eventid_t = i32;

#[repr(C)]
pub struct domdoc_properties {
    pub refs: LONG,
    pub version: MSXML_VERSION,
    pub preserving: VARIANT_BOOL,
    pub validating: VARIANT_BOOL,
    pub schemaCache: *mut IXMLDOMSchemaCollection2,
    pub selectNsList: list,
    pub selectNsStr: *const xmlChar,
    pub selectNsStr_len: LONG,
    pub XPath: BOOL,
    pub uri: *mut IUri,
}
pub type Pdomdoc_properties = *mut domdoc_properties;

pub type ConnectionPoint = _ConnectionPoint;
pub type domdoc = _domdoc;

#[repr(C)]
pub union ConnectionPoint_sinks {
    pub unk: *mut IUnknown,
    pub disp: *mut IDispatch,
    pub propnotif: *mut IPropertyNotifySink,
}

#[repr(C)]
pub struct _ConnectionPoint {
    pub IConnectionPoint_iface: IConnectionPoint,
    pub iid: *const IID,

    pub next: *mut ConnectionPoint,
    pub container: *mut IConnectionPointContainer,
    pub doc: *mut domdoc,

    pub sinks: *mut ConnectionPoint_sinks,
    pub sinks_size: DWORD,
}

#[repr(C)]
pub struct _domdoc {
    pub node: xmlnode,
    pub IXMLDOMDocument3_iface: IXMLDOMDocument3,
    pub IPersistStreamInit_iface: IPersistStreamInit,
    pub IObjectWithSite_iface: IObjectWithSite,
    pub IObjectSafety_iface: IObjectSafety,
    pub IConnectionPointContainer_iface: IConnectionPointContainer,
    pub ref_: LONG,
    pub async_: VARIANT_BOOL,
    pub resolving: VARIANT_BOOL,
    pub properties: *mut domdoc_properties,
    pub error: HRESULT,

    /* IObjectWithSite */
    pub site: *mut IUnknown,
    pub base_uri: *mut IUri,

    /* IObjectSafety */
    pub safeopt: DWORD,

    /* connection list */
    pub cp_list: *mut ConnectionPoint,
    pub cp_domdocevents: ConnectionPoint,
    pub cp_propnotif: ConnectionPoint,
    pub cp_dispatch: ConnectionPoint,

    /* events */
    pub events: [*mut IDispatch; EVENTID_LAST as usize],

    pub namespaces: *mut IXMLDOMSchemaCollection2,
}

#[repr(C)]
pub struct xmldoc_priv {
    pub refs: LONG,
    pub orphans: list,
    pub properties: *mut domdoc_properties,
}

#[repr(C)]
pub struct _orphan_entry {
    pub entry: list,
    pub node: *mut xmlNode,
}
pub type orphan_entry = _orphan_entry;

#[repr(C)]
pub struct _select_ns_entry {
    pub entry: list,
    pub prefix: *const xmlChar,
    pub prefix_end: xmlChar,
    pub href: *const xmlChar,
    pub href_end: xmlChar,
}
pub type select_ns_entry = _select_ns_entry;




#[allow(non_snake_case)]

const Uri_PROPERTY_DISPLAY_URI: i32 = 2;

unsafe extern "C" fn set_doc_event(mut doc: *mut domdoc, mut eid: eventid_t, mut v: *const VARIANT) -> HRESULT {
    let mut disp: *mut IDispatch = core::mem::zeroed();
    let vt = V_VT!(v) as ::core::ffi::c_int;
    match vt {
        x if x == VT_UNKNOWN as ::core::ffi::c_int => {
            if !V_UNKNOWN!(v).is_null() {
                IUnknown_QueryInterface(
                    V_UNKNOWN!(v),
                    core::ptr::addr_of!(IID_IDispatch),
                    core::ptr::addr_of_mut!(disp) as *mut *mut ::core::ffi::c_void,
                );
            } else {
                disp = core::ptr::null_mut::<IDispatch>();
            }
        }
        x if x == VT_DISPATCH as ::core::ffi::c_int => {
            disp = V_DISPATCH!(v);
            if !disp.is_null() {
                IDispatch_AddRef(disp);
            }
        }
        _ => return DISP_E_TYPEMISMATCH,
    }

    if !(*doc).events[eid as usize].is_null() {
        IDispatch_Release((*doc).events[eid as usize]);
    }
    (*doc).events[eid as usize] = disp;

    return S_OK;
}

unsafe extern "C" fn impl_from_IConnectionPoint(mut iface: *mut IConnectionPoint) -> *mut ConnectionPoint {
    return (iface as *mut u8).sub(core::mem::offset_of!(ConnectionPoint, IConnectionPoint_iface)) as *mut ConnectionPoint;
}

unsafe extern "C" fn priv_from_xmlDocPtr(doc: xmlDocPtr) -> *mut xmldoc_priv {
    return (*doc)._private as *mut xmldoc_priv;
}

unsafe extern "C" fn properties_from_xmlDocPtr(doc: xmlDocPtr) -> *mut domdoc_properties {
    return (*priv_from_xmlDocPtr(doc)).properties;
}
#[no_mangle]
pub unsafe extern "C" fn is_xpathmode(doc: xmlDocPtr) -> BOOL {
    return (*properties_from_xmlDocPtr(doc)).XPath;
}
#[no_mangle]
pub unsafe extern "C" fn set_xpathmode(doc: xmlDocPtr, xpath: BOOL) {
    (*properties_from_xmlDocPtr(doc)).XPath = xpath;
}
#[no_mangle]
pub unsafe extern "C" fn registerNamespaces(ctxt: xmlXPathContextPtr) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut ns: *const select_ns_entry = core::ptr::null::<select_ns_entry>();
    let pNsList: *const list = core::ptr::addr_of!(
        (*properties_from_xmlDocPtr((*ctxt).doc)).selectNsList
    );
    WINE_TRACE!("(%p)\n", ctxt);
    ns = ((*pNsList).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(select_ns_entry, entry) as isize),
    ) as *const select_ns_entry;
    while core::ptr::addr_of!((*ns).entry) != pNsList {
        xmlXPathRegisterNs(ctxt, (*ns).prefix, (*ns).href);
        n += 1;
        ns = ((*ns).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(select_ns_entry, entry) as isize),
        ) as *const select_ns_entry;
    }
    return n;
}

unsafe extern "C" fn clear_selectNsList(pNsList: *mut list) {
    let mut ns: *mut select_ns_entry = core::ptr::null_mut::<select_ns_entry>();
    let mut ns2: *mut select_ns_entry = core::ptr::null_mut::<select_ns_entry>();
    ns = ((*pNsList).next as *mut u8).offset(-(core::mem::offset_of!(select_ns_entry, entry) as isize)) as *mut select_ns_entry;
    ns2 = ((*ns).entry.next as *mut u8).offset(-(core::mem::offset_of!(select_ns_entry, entry) as isize)) as *mut select_ns_entry;
    while core::ptr::addr_of_mut!((*ns).entry) != pNsList {
        free(ns as *mut ::core::ffi::c_void);
        ns = ns2;
        ns2 = ((*ns).entry.next as *mut u8).offset(-(core::mem::offset_of!(select_ns_entry, entry) as isize)) as *mut select_ns_entry;
    }
    list_init(pNsList);
}

unsafe extern "C" fn create_priv() -> *mut xmldoc_priv {
    let mut priv_0: *mut xmldoc_priv = malloc(::core::mem::size_of::<xmldoc_priv>() as usize) as *mut xmldoc_priv;

    if !priv_0.is_null() {
        (*priv_0).refs = 0;
        list_init(core::ptr::addr_of_mut!((*priv_0).orphans));
        (*priv_0).properties = core::ptr::null_mut();
    }

    return priv_0;
}

unsafe extern "C" fn create_properties(version: MSXML_VERSION) -> *mut domdoc_properties {
    let properties: *mut domdoc_properties =
        malloc(core::mem::size_of::<domdoc_properties>()) as *mut domdoc_properties;

    (*properties).refs = 1;
    list_init(core::ptr::addr_of_mut!((*properties).selectNsList));
    (*properties).preserving = VARIANT_FALSE;
    (*properties).validating = VARIANT_TRUE;
    (*properties).schemaCache = core::ptr::null_mut();
    (*properties).selectNsStr =
        calloc(1, (core::mem::size_of::<xmlChar>()) as _) as *const xmlChar;
    (*properties).selectNsStr_len = 0;

    /* properties that are dependent on object versions */
    (*properties).version = version;
    (*properties).XPath = ((version == MSXML4) || (version == MSXML6)) as BOOL;

    /* document uri */
    (*properties).uri = core::ptr::null_mut();

    return properties;
}

unsafe extern "C" fn copy_properties(
    mut properties: *const domdoc_properties,
) -> *mut domdoc_properties {
    let mut pcopy: *mut domdoc_properties =
        malloc(::core::mem::size_of::<domdoc_properties>() as size_t) as *mut domdoc_properties;
    let mut ns: *const select_ns_entry = ::core::ptr::null::<select_ns_entry>();
    let mut new_ns: *mut select_ns_entry = ::core::ptr::null_mut::<select_ns_entry>();
    let mut len: ::core::ffi::c_int =
        (((*properties).selectNsStr_len as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<xmlChar>() as usize) as ::core::ffi::c_int;
    let mut offset: ptrdiff_t = 0;
    if !pcopy.is_null() {
        (*pcopy).refs = 1 as LONG;
        (*pcopy).version = (*properties).version;
        (*pcopy).preserving = (*properties).preserving;
        (*pcopy).validating = (*properties).validating;
        (*pcopy).schemaCache = (*properties).schemaCache;
        if !(*pcopy).schemaCache.is_null() {
            IXMLDOMSchemaCollection2_AddRef((*pcopy).schemaCache);
        }
        (*pcopy).XPath = (*properties).XPath;
        (*pcopy).selectNsStr_len = (*properties).selectNsStr_len;
        list_init(&raw mut (*pcopy).selectNsList);
        (*pcopy).selectNsStr = malloc(len as size_t) as *const xmlChar;
        memcpy(
            (*pcopy).selectNsStr as *mut xmlChar as *mut ::core::ffi::c_void,
            (*properties).selectNsStr as *const ::core::ffi::c_void,
            len as size_t,
        );
        offset = (*pcopy).selectNsStr.offset_from((*properties).selectNsStr)
            as ::core::ffi::c_longlong as ptrdiff_t;
        ns = ((*properties).selectNsList.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(select_ns_entry, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut select_ns_entry;
        while &raw const (*ns).entry != &raw const (*properties).selectNsList {
            new_ns = malloc(::core::mem::size_of::<select_ns_entry>() as size_t)
                as *mut select_ns_entry;
            memcpy(
                new_ns as *mut ::core::ffi::c_void,
                ns as *const ::core::ffi::c_void,
                ::core::mem::size_of::<select_ns_entry>() as size_t,
            );
            (*new_ns).href = (*new_ns).href.offset(offset as isize);
            (*new_ns).prefix = (*new_ns).prefix.offset(offset as isize);
            list_add_tail(&raw mut (*pcopy).selectNsList, &raw mut (*new_ns).entry);
            ns = ((*ns).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(select_ns_entry, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut select_ns_entry;
        }
        (*pcopy).uri = (*properties).uri;
        if !(*pcopy).uri.is_null() {
            IUri_AddRef((*pcopy).uri);
        }
    }
    return pcopy;
}

unsafe extern "C" fn properties_add_ref(
    mut properties: *mut domdoc_properties,
) -> *mut domdoc_properties {
    let mut ref_0: LONG = 0;
    if properties.is_null() {
        return ::core::ptr::null_mut::<domdoc_properties>();
    }
    ref_0 = InterlockedIncrement(core::ptr::addr_of_mut!((*properties).refs)) as LONG;
    WINE_TRACE!("%p, %ld.\n", properties, ref_0);
    return properties;
}

unsafe extern "C" fn properties_release(properties: *mut domdoc_properties) {
    let mut ref_: LONG;

    if properties.is_null() {
        return;
    }

    ref_ = InterlockedDecrement(core::ptr::addr_of_mut!((*properties).refs));

    if ref_ < 0 {
        WARN!("negative refcount, expect troubles\n");
    }

    if ref_ == 0 {
        if !(*properties).schemaCache.is_null() {
            IXMLDOMSchemaCollection2_Release((*properties).schemaCache);
        }
        clear_selectNsList(core::ptr::addr_of_mut!((*properties).selectNsList));
        free(((*properties).selectNsStr as *mut xmlChar).cast());
        if !(*properties).uri.is_null() {
            IUri_Release((*properties).uri);
        }
        free(properties as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn release_namespaces(This: *mut domdoc) {
    if !(*This).namespaces.is_null() {
        IXMLDOMSchemaCollection2_Release((*This).namespaces);
        (*This).namespaces = core::ptr::null_mut();
    }
}

#[no_mangle]
pub unsafe extern "C" fn xmldoc_link_xmldecl(doc: xmlDocPtr, node: xmlNodePtr) {
    assert!(!doc.is_null());
    if (*doc).standalone != -1 {
        xmlAddPrevSibling((*doc).children, node);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xmldoc_unlink_xmldecl(doc: xmlDocPtr) -> xmlNodePtr {
    static mut xmlA: [xmlChar; 4] = [b'x', b'm', b'l', 0];
    let mut node: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    let mut first_child: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    assert!(!doc.is_null());
    first_child = (*doc).children as xmlNodePtr;
    if !first_child.is_null()
        && (*first_child).type_ as u32 == XML_PI_NODE as u32
        && xmlStrEqual((*first_child).name, core::ptr::addr_of!(xmlA) as *const xmlChar) != 0
    {
        node = first_child;
        xmlUnlinkNode(node);
    } else {
        node = core::ptr::null_mut::<xmlNode>();
    }
    return node;
}

#[no_mangle]
pub unsafe extern "C" fn xmldoc_version(doc: xmlDocPtr) -> MSXML_VERSION {
    return (*properties_from_xmlDocPtr(doc)).version;
}
#[no_mangle]
pub unsafe extern "C" fn is_preserving_whitespace(node: xmlNodePtr) -> BOOL {
    let mut properties: *mut domdoc_properties = core::ptr::null_mut();
    /* during parsing the xmlDoc._private stuff is not there */
    if !priv_from_xmlDocPtr((*node).doc as xmlDocPtr).is_null() {
        properties = properties_from_xmlDocPtr((*node).doc as xmlDocPtr);
    }
    return ((!properties.is_null()
        && (*properties).preserving as core::ffi::c_int == (VARIANT_TRUE) as _)
        || xmlNodeGetSpacePreserve(node as *const xmlNode) == 1)
        as BOOL;
}

unsafe extern "C" fn strn_isspace(mut str: *const xmlChar, mut len: ::core::ffi::c_int) -> BOOL {
    while !str.is_null() && len > 0 && *str != 0 {
        if isspace(*str as ::core::ffi::c_int) == 0 {
            break;
        }
        str = str.offset(1);
        len -= 1;
    }
    return (len == 0) as BOOL;
}

unsafe extern "C" fn sax_characters(
    mut ctx: *mut ::core::ffi::c_void,
    mut ch: *const xmlChar,
    mut len: ::core::ffi::c_int,
) {
    let mut ctxt: xmlParserCtxtPtr = ::core::ptr::null_mut::<xmlParserCtxt>();
    let mut This: *const domdoc = ::core::ptr::null::<domdoc>();
    ctxt = ctx as xmlParserCtxtPtr;
    This = (*ctxt)._private as *const domdoc;
    if !(*ctxt).node.is_null() {
        let mut cur: xmlChar = *(*(*ctxt).input).cur;
        if (*(*This).properties).preserving == 0
            && is_preserving_whitespace((*ctxt).node) == 0
            && strn_isspace(ch, len) != 0
            && ((*(*ctxt).node).last.is_null()
                || !(*(*ctxt).node).last.is_null()
                    && (cur as ::core::ffi::c_int == '<' as i32
                        || (*(*(*ctxt).node).last).type_ as ::core::ffi::c_uint
                            != XML_TEXT_NODE as ::core::ffi::c_uint))
        {
            if !(*(*ctxt).node).last.is_null() {
                *(&raw mut (*(*(*ctxt).node).last)._private as *mut DWORD) |=
                    NODE_PRIV_TRAILING_IGNORABLE_WS as DWORD;
            } else if (*(*ctxt).node).type_ as ::core::ffi::c_uint
                != XML_DOCUMENT_NODE as ::core::ffi::c_uint
            {
                let ref mut fresh20 = *(&raw mut (*(*ctxt).node)._private as *mut DWORD);
                *fresh20 |= NODE_PRIV_CHILD_IGNORABLE_WS as DWORD;
            }
            return;
        }
    }
    xmlSAX2Characters(ctxt as *mut ::core::ffi::c_void, ch, len);
}

#[no_mangle]
unsafe extern "C" fn sax_error_v(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) {
    let mut ap: va_list = *(ap_list as *mut va_list);

    wineXmlCallbackLog(
        b"doparse\0" as *const u8 as *const ::core::ffi::c_char,
        XML_ERR_ERROR,
        msg,
        ap,
    );
}



#[no_mangle]
unsafe extern "C" fn sax_warning_v(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) {
    let mut ap: va_list = *(ap_list as *mut va_list);

    wineXmlCallbackLog(
        b"doparse\0" as *const u8 as *const ::core::ffi::c_char,
        XML_ERR_WARNING,
        msg,
        ap,
    );
}



unsafe extern "C" fn sax_serror(mut ctx: *mut ::core::ffi::c_void, mut err: *const xmlError) {
    wineXmlCallbackError(b"doparse\0" as *const u8 as *const ::core::ffi::c_char, err);
}

unsafe extern "C" fn doparse(
    mut This: *mut domdoc,
    mut ptr: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
    mut encoding: xmlCharEncoding,
) -> xmlDocPtr {
    let mut ctx_encoding: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut doc: xmlDocPtr = ::core::ptr::null_mut();
    let mut pctx: xmlParserCtxtPtr = ::core::ptr::null_mut();
    static mut sax_handler: xmlSAXHandler = xmlSAXHandler {
        internalSubset: Some(xmlSAX2InternalSubset),
        isStandalone: Some(xmlSAX2IsStandalone),
        hasInternalSubset: Some(xmlSAX2HasInternalSubset),
        hasExternalSubset: Some(xmlSAX2HasExternalSubset),
        resolveEntity: Some(xmlSAX2ResolveEntity),
        getEntity: Some(xmlSAX2GetEntity),
        entityDecl: Some(xmlSAX2EntityDecl),
        notationDecl: Some(xmlSAX2NotationDecl),
        attributeDecl: Some(xmlSAX2AttributeDecl),
        elementDecl: Some(xmlSAX2ElementDecl),
        unparsedEntityDecl: Some(xmlSAX2UnparsedEntityDecl),
        setDocumentLocator: Some(xmlSAX2SetDocumentLocator),
        startDocument: Some(xmlSAX2StartDocument),
        endDocument: Some(xmlSAX2EndDocument),
        startElement: Some(xmlSAX2StartElement),
        endElement: Some(xmlSAX2EndElement),
        reference: Some(xmlSAX2Reference),
        characters: Some(sax_characters),
        ignorableWhitespace: Some(sax_characters),
        processingInstruction: Some(xmlSAX2ProcessingInstruction),
        comment: Some(xmlSAX2Comment),
        warning: Some(sax_warning),
        error: Some(sax_error),
        fatalError: Some(sax_error),
        getParameterEntity: Some(xmlSAX2GetParameterEntity),
        cdataBlock: Some(xmlSAX2CDataBlock),
        externalSubset: Some(xmlSAX2ExternalSubset),
        initialized: 0,
        _private: ::core::ptr::null_mut(),
        startElementNs: Some(xmlSAX2StartElementNs),
        endElementNs: Some(xmlSAX2EndElementNs),
        serror: Some(sax_serror),
    };

    pctx = xmlCreateMemoryParserCtxt(ptr, len);
    if pctx.is_null() {
        ERR!("Failed to create parser context\n");
        return ::core::ptr::null_mut();
    }

    if !(*pctx).sax.is_null() {
        xmlFree((*pctx).sax as *mut ::core::ffi::c_void);
    }
    (*pctx).sax = ::core::ptr::addr_of_mut!(sax_handler) as *mut xmlSAXHandler;
    (*pctx)._private = This as *mut ::core::ffi::c_void;
    (*pctx).recovery = 0;

    if encoding as ::core::ffi::c_int != XML_CHAR_ENCODING_NONE {
        xmlSwitchEncoding(pctx, encoding);
    }

    xmlParseDocument(pctx);

    if (*pctx).wellFormed != 0 {
        doc = (*pctx).myDoc;
    } else {
        xmlFreeDoc((*pctx).myDoc);
        (*pctx).myDoc = ::core::ptr::null_mut();
    }
    (*pctx).sax = ::core::ptr::null_mut();
    ctx_encoding = (*pctx).encoding as *mut ::core::ffi::c_char;
    (*pctx).encoding = ::core::ptr::null();
    xmlFreeParserCtxt(pctx);

    /* TODO: put this in one of the SAX callbacks */
    /* create first child as a <?xml...?> */
    if !doc.is_null() && (*doc).standalone != -1 {
        let mut node: xmlNodePtr = ::core::ptr::null_mut();
        let mut buff: [::core::ffi::c_char; 30] =
            [0 as ::core::ffi::c_char; 30];
        let mut xmlbuff: *mut xmlChar =
            ::core::ptr::addr_of_mut!(buff) as *mut ::core::ffi::c_char as *mut xmlChar;

        node = xmlNewDocPI(
            doc,
            b"xml\0".as_ptr() as *mut xmlChar,
            ::core::ptr::null(),
        );

        /* version attribute can't be omitted */
        sprintf(
            ::core::ptr::addr_of_mut!(buff) as *mut ::core::ffi::c_char,
            b"version=\"%s\"\0".as_ptr() as *const ::core::ffi::c_char,
            if !(*doc).version.is_null() {
                (*doc).version as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
            } else {
                b"1.0\0".as_ptr() as *const ::core::ffi::c_char
            },
        );
        xmlNodeAddContent(node, xmlbuff);

        if !ctx_encoding.is_null() {
            sprintf(
                ::core::ptr::addr_of_mut!(buff) as *mut ::core::ffi::c_char,
                b" encoding=\"%s\"\0".as_ptr() as *const ::core::ffi::c_char,
                ctx_encoding,
            );
            xmlNodeAddContent(node, xmlbuff);
        }

        if (*doc).standalone != -2 {
            sprintf(
                ::core::ptr::addr_of_mut!(buff) as *mut ::core::ffi::c_char,
                b" standalone=\"%s\"\0".as_ptr() as *const ::core::ffi::c_char,
                if (*doc).standalone == 0 {
                    b"no\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"yes\0".as_ptr() as *const ::core::ffi::c_char
                },
            );
            xmlNodeAddContent(node, xmlbuff);
        }

        xmldoc_link_xmldecl(doc, node);
    }

    xmlFree(ctx_encoding as *mut ::core::ffi::c_void);
    return doc;
}
#[no_mangle]
pub unsafe extern "C" fn xmldoc_init(doc: xmlDocPtr, version: MSXML_VERSION) {
    (*doc)._private = create_priv() as *mut core::ffi::c_void;
    (*priv_from_xmlDocPtr(doc)).properties = create_properties(version);
}
#[no_mangle]
pub unsafe extern "C" fn xmldoc_add_refs(doc: xmlDocPtr, refs: LONG) -> LONG {
    let mut ref_0: LONG = InterlockedExchangeAdd!(
        core::ptr::addr_of_mut!((*priv_from_xmlDocPtr(doc)).refs),
        refs,
    ) + refs;
    TRACE!("%p, refcount %ld.\n", doc, ref_0);
    return ref_0;
}
#[no_mangle]
pub unsafe extern "C" fn xmldoc_add_ref(doc: xmlDocPtr) -> LONG {
    return xmldoc_add_refs(doc, 1);
}
#[no_mangle]
pub unsafe extern "C" fn xmldoc_release_refs(doc: xmlDocPtr, refs: LONG) -> LONG {
    let mut priv_: *mut xmldoc_priv = priv_from_xmlDocPtr(doc);
    let mut ref_: LONG = InterlockedExchangeAdd!(&raw mut (*priv_).refs, -refs) - refs;

    if ref_ < 0 {
        WARN!("negative refcount, expect troubles\n");
    }

    if ref_ == 0 {
        let mut orphan: *mut orphan_entry = core::ptr::null_mut::<orphan_entry>();
        let mut orphan2: *mut orphan_entry = core::ptr::null_mut::<orphan_entry>();

        orphan = ((*priv_).orphans.next as *mut u8)
            .sub(core::mem::offset_of!(orphan_entry, entry)) as *mut orphan_entry;
        orphan2 = ((*orphan).entry.next as *mut u8)
            .sub(core::mem::offset_of!(orphan_entry, entry)) as *mut orphan_entry;
        while &raw mut (*orphan).entry != &raw mut (*priv_).orphans {
            xmlFreeNode((*orphan).node as xmlNodePtr);
            free(orphan as *mut core::ffi::c_void);
            orphan = orphan2;
            orphan2 = ((*orphan).entry.next as *mut u8)
                .sub(core::mem::offset_of!(orphan_entry, entry)) as *mut orphan_entry;
        }
        properties_release((*priv_).properties);
        free((*doc)._private);

        xmlFreeDoc(doc);
    }

    return ref_;
}
#[no_mangle]
pub unsafe extern "C" fn xmldoc_release(doc: xmlDocPtr) -> LONG {
    return xmldoc_release_refs(doc, 1);
}
#[no_mangle]
pub unsafe extern "C" fn xmldoc_add_orphan(doc: xmlDocPtr, node: xmlNodePtr) -> HRESULT {
    let priv_: *mut xmldoc_priv = priv_from_xmlDocPtr(doc);
    let mut entry: *mut orphan_entry;

    entry = malloc(core::mem::size_of::<orphan_entry>() as usize) as *mut orphan_entry;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }

    (*entry).node = node;
    list_add_head(core::ptr::addr_of_mut!((*priv_).orphans), core::ptr::addr_of_mut!((*entry).entry));
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn xmldoc_remove_orphan(doc: xmlDocPtr, node: xmlNodePtr) -> HRESULT {
    let priv_ = priv_from_xmlDocPtr(doc);
    let mut entry: *mut orphan_entry;
    let mut entry2: *mut orphan_entry;
    entry = ((*priv_).orphans.next as *mut u8)
        .sub(core::mem::offset_of!(orphan_entry, entry)) as *mut orphan_entry;
    entry2 = ((*entry).entry.next as *mut u8)
        .sub(core::mem::offset_of!(orphan_entry, entry)) as *mut orphan_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*priv_).orphans) {
        if (*entry).node == node {
            list_remove(core::ptr::addr_of_mut!((*entry).entry));
            free(entry as *mut core::ffi::c_void);
            return S_OK;
        }
        entry = entry2;
        entry2 = ((*entry).entry.next as *mut u8)
            .sub(core::mem::offset_of!(orphan_entry, entry)) as *mut orphan_entry;
    }
    return S_FALSE;
}

unsafe extern "C" fn get_doc(This: *mut domdoc) -> xmlDocPtr {
    return (*(*This).node.node).doc as xmlDocPtr;
}

unsafe extern "C" fn attach_xmldoc(mut This: *mut domdoc, mut xml: xmlDocPtr) -> HRESULT {
    release_namespaces(This);

    if !(*This).node.node.is_null() {
        properties_release(properties_from_xmlDocPtr(get_doc(This)));
        (*priv_from_xmlDocPtr(get_doc(This))).properties = core::ptr::null_mut();
        if xmldoc_release(get_doc(This)) != 0 {
            /* The xmlDocPtr object can no longer use the properties of this
             * domdoc object. So give it its own copy.
             */
            (*priv_from_xmlDocPtr(get_doc(This))).properties =
                copy_properties((*This).properties);
        }
    }

    (*This).node.node = xml as xmlNodePtr;

    if !(*This).node.node.is_null() {
        xmldoc_add_ref(get_doc(This));
        /* Only attach new xmlDocPtr objects, i.e. ones for which properties
         * is still NULL.
         */
        (*priv_from_xmlDocPtr(get_doc(This))).properties = properties_add_ref((*This).properties);
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IXMLDOMDocument3(iface: *mut IXMLDOMDocument3) -> *mut domdoc {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(domdoc, IXMLDOMDocument3_iface)) as *mut domdoc;
}

unsafe extern "C" fn impl_from_IPersistStreamInit(iface: *mut IPersistStreamInit) -> *mut domdoc {
    return (iface as *mut u8).sub(core::mem::offset_of!(domdoc, IPersistStreamInit_iface)) as *mut domdoc;
}

unsafe extern "C" fn impl_from_IObjectWithSite(iface: *mut IObjectWithSite) -> *mut domdoc {
    return (iface as *mut u8).sub(core::mem::offset_of!(domdoc, IObjectWithSite_iface)) as *mut domdoc;
}

unsafe extern "C" fn impl_from_IObjectSafety(iface: *mut IObjectSafety) -> *mut domdoc {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(domdoc, IObjectSafety_iface)) as *mut domdoc;
}

unsafe extern "C" fn impl_from_IConnectionPointContainer(
    iface: *mut IConnectionPointContainer,
) -> *mut domdoc {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(domdoc, IConnectionPointContainer_iface),
    ) as *mut domdoc;
}

unsafe extern "system" fn PersistStreamInit_QueryInterface(
    iface: *mut IPersistStreamInit,
    riid: *const IID,
    ppvObj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IPersistStreamInit(iface);
    return IXMLDOMDocument3_QueryInterface(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface), riid, ppvObj);
}

unsafe extern "system" fn PersistStreamInit_AddRef(iface: *mut IPersistStreamInit) -> ULONG {
    let mut This: *mut domdoc = impl_from_IPersistStreamInit(iface);
    return IXMLDOMDocument3_AddRef(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface));
}

unsafe extern "system" fn PersistStreamInit_Release(iface: *mut IPersistStreamInit) -> ULONG {
    let mut This: *mut domdoc = impl_from_IPersistStreamInit(iface);
    return IXMLDOMDocument3_Release(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface));
}

unsafe extern "system" fn PersistStreamInit_GetClassID(iface: *mut IPersistStreamInit, classid: *mut CLSID) -> HRESULT {
    let This: *mut domdoc = impl_from_IPersistStreamInit(iface);

    if classid.is_null() {
        return E_POINTER;
    }

    *classid = *DOMDocument_version((*(*This).properties).version);

    return S_OK;
}

unsafe extern "system" fn PersistStreamInit_IsDirty(iface: *mut IPersistStreamInit) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IPersistStreamInit(iface);
    WINE_FIXME!("(%p): stub!\n", This);
    return S_FALSE;
}

unsafe extern "C" fn domdoc_load_from_stream(doc: *mut domdoc, stream: *mut ISequentialStream) -> HRESULT {
    let mut read: DWORD = 0;
    let mut written: DWORD = 0;
    let mut len: DWORD;
    let mut xmldoc: xmlDocPtr = core::ptr::null_mut();
    let mut hstream: *mut IStream;
    let mut hglobal: HGLOBAL = core::ptr::null_mut();
    let mut buf: [BYTE; 4096] = [0; 4096];
    let mut hr: HRESULT;
    let mut ptr: *mut core::ffi::c_char;

    hstream = core::ptr::null_mut();
    hr = CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, core::ptr::addr_of_mut!(hstream));
    if hr < 0 {
        return hr;
    }

    loop {
        ISequentialStream_Read(
            stream,
            core::ptr::addr_of_mut!(buf) as *mut BYTE as *mut core::ffi::c_void,
            core::mem::size_of::<[BYTE; 4096]>() as ULONG,
            core::ptr::addr_of_mut!(read),
        );
        hr = IStream_Write(
            hstream,
            core::ptr::addr_of_mut!(buf) as *mut BYTE as *const core::ffi::c_void,
            read as ULONG,
            core::ptr::addr_of_mut!(written),
        );
        if !(hr >= 0 && written != 0 && read != 0) {
            break;
        }
    }

    if hr < 0 {
        ERR!("failed to copy stream, hr %#lx.\n", hr);
        IStream_Release(hstream);
        return hr;
    }

    hr = GetHGlobalFromStream(hstream, core::ptr::addr_of_mut!(hglobal));
    if hr < 0 {
        IStream_Release(hstream);
        return hr;
    }

    len = GlobalSize(hglobal) as DWORD;
    ptr = GlobalLock(hglobal) as *mut core::ffi::c_char;
    if len != 0 {
        xmldoc = doparse(doc, ptr, len as core::ffi::c_int, XML_CHAR_ENCODING_NONE);
    }
    GlobalUnlock(hglobal);
    IStream_Release(hstream);

    if xmldoc.is_null() {
        ERR!("Failed to parse xml\n");
        return E_FAIL;
    }

    (*xmldoc)._private = create_priv() as *mut core::ffi::c_void;

    return attach_xmldoc(doc, xmldoc);
}

unsafe extern "system" fn PersistStreamInit_Load(iface: *mut IPersistStreamInit, stream: *mut IStream) -> HRESULT {
    let This: *mut domdoc = impl_from_IPersistStreamInit(iface);

    if stream.is_null() {
        return E_INVALIDARG;
    }

    (*This).error = domdoc_load_from_stream(This, stream as *mut ISequentialStream);
    return (*This).error;
}

unsafe extern "system" fn PersistStreamInit_Save(
    iface: *mut IPersistStreamInit,
    stream: *mut IStream,
    clr_dirty: BOOL,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IPersistStreamInit(iface);
    let mut xmlString: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("(%p)->(%p %d)\n", This, stream, clr_dirty);

    hr = IXMLDOMDocument3_get_xml(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface), core::ptr::addr_of_mut!(xmlString));
    if hr == S_OK {
        let len: DWORD = (SysStringLen(xmlString) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;

        hr = IStream_Write(stream, xmlString as *const core::ffi::c_void, len as ULONG, core::ptr::null_mut());
        SysFreeString(xmlString);
    }

    TRACE!("hr %#lx.\n", hr);

    return hr;
}

unsafe extern "system" fn PersistStreamInit_GetSizeMax(
    iface: *mut IPersistStreamInit,
    pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IPersistStreamInit(iface);
    TRACE!("(%p)->(%p)\n", This, pcbSize);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistStreamInit_InitNew(iface: *mut IPersistStreamInit) -> HRESULT {
    let This: *mut domdoc = impl_from_IPersistStreamInit(iface);
    TRACE!("(%p)\n", This);
    return S_OK;
}

unsafe extern "system" fn domdoc_QueryInterface(iface: *mut IXMLDOMDocument3, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    *ppvObject = core::ptr::null_mut();

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMNode)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMDocument)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMDocument2)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMDocument3)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IPersistStream, riid)
        || IsEqualGUID!(&raw const IID_IPersistStreamInit, riid)
    {
        *ppvObject = &raw mut (*This).IPersistStreamInit_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IObjectWithSite, riid) {
        *ppvObject = &raw mut (*This).IObjectWithSite_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IObjectSafety, riid) {
        *ppvObject = &raw mut (*This).IObjectSafety_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_ISupportErrorInfo) {
        return node_create_supporterrorinfo(&raw const domdoc_se_tids as *const tid_t, ppvObject);
    } else if node_query_interface(&raw mut (*This).node, riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, &raw const IID_IConnectionPointContainer) {
        *ppvObject = &raw mut (*This).IConnectionPointContainer_iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppvObject as *mut IUnknown);

    return S_OK;
}

unsafe extern "system" fn domdoc_AddRef(iface: *mut IXMLDOMDocument3) -> ULONG {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*doc).ref_) as *mut core::ffi::c_long) as ULONG;
    return ref_0;
}

unsafe extern "system" fn domdoc_Release(iface: *mut IXMLDOMDocument3) -> ULONG {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        let mut eid: i32;

        if !(*This).site.is_null() {
            IUnknown_Release((*This).site);
        }
        if !(*This).base_uri.is_null() {
            IUri_Release((*This).base_uri);
        }
        destroy_xmlnode(core::ptr::addr_of_mut!((*This).node));

        eid = 0;
        while eid < EVENTID_LAST {
            if !(*This).events[eid as usize].is_null() {
                IDispatch_Release((*This).events[eid as usize]);
            }
            eid += 1;
        }

        properties_release((*This).properties);
        release_namespaces(This);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn domdoc_GetTypeInfoCount(
    iface: *mut IXMLDOMDocument3,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn domdoc_GetTypeInfo(
    iface: *mut IXMLDOMDocument3,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn domdoc_GetIDsOfNames(
    iface: *mut IXMLDOMDocument3,
    riid: *const IID,
    rgszNames: *mut LPWSTR,
    cNames: u32,
    lcid: LCID,
    rgDispId: *mut i32,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn domdoc_Invoke(
    iface: *mut IXMLDOMDocument3,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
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

unsafe extern "system" fn domdoc_get_nodeName(
    iface: *mut IXMLDOMDocument3,
    name: *mut BSTR,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    static mut documentW: [u16; 10] = [0x0023u16, 0x0064, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];

    WINE_TRACE!("(%p)->(%p)\n", This, name);

    return return_bstr(core::ptr::addr_of!(documentW) as *const WCHAR, name);
}

unsafe extern "system" fn domdoc_get_nodeValue(
    iface: *mut IXMLDOMDocument3,
    value: *mut VARIANT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    TRACE!("(%p)->(%p)\n", This, value);

    if value.is_null() {
        return E_INVALIDARG;
    }

    (*value).n1.n2.vt = VT_NULL as VARTYPE;
    (*value).n1.n2.n3.bstrVal = core::ptr::null_mut();
    return S_FALSE;
}

unsafe extern "system" fn domdoc_put_nodeValue(
    iface: *mut IXMLDOMDocument3,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(value)));
    return E_FAIL;
}

unsafe extern "system" fn domdoc_get_nodeType(
    iface: *mut IXMLDOMDocument3,
    type_0: *mut DOMNodeType,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, type_0);
    *type_0 = NODE_DOCUMENT;
    return S_OK;
}

unsafe extern "system" fn domdoc_get_parentNode(
    iface: *mut IXMLDOMDocument3,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_get_parent(core::ptr::addr_of_mut!((*This).node), parent);
}
unsafe extern "system" fn domdoc_get_childNodes(
    iface: *mut IXMLDOMDocument3,
    childList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, childList);
    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), childList);
}

unsafe extern "system" fn domdoc_get_firstChild(
    iface: *mut IXMLDOMDocument3,
    firstChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    TRACE!("(%p)->(%p)\n", This, firstChild);

    return node_get_first_child(core::ptr::addr_of_mut!((*This).node), firstChild);
}
unsafe extern "system" fn domdoc_get_lastChild(
    mut iface: *mut IXMLDOMDocument3,
    mut lastChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, lastChild);
    return node_get_last_child(core::ptr::addr_of_mut!((*This).node), lastChild);
}

unsafe extern "system" fn domdoc_get_previousSibling(
    iface: *mut IXMLDOMDocument3,
    previousSibling: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return return_null_node(previousSibling);
}

unsafe extern "system" fn domdoc_get_nextSibling(
    iface: *mut IXMLDOMDocument3,
    nextSibling: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    TRACE!("(%p)->(%p)\n", This, nextSibling);

    return return_null_node(nextSibling);
}

unsafe extern "system" fn domdoc_get_attributes(
    iface: *mut IXMLDOMDocument3,
    attributeMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, attributeMap);
    return return_null_ptr(attributeMap as *mut *mut ::core::ffi::c_void);
}

unsafe extern "system" fn domdoc_insertBefore(
    iface: *mut IXMLDOMDocument3,
    newChild: *mut IXMLDOMNode,
    refChild: VARIANT,
    outNewChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut refChild = refChild;
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut type_0: DOMNodeType = NODE_INVALID;
    let mut hr: HRESULT;

    if newChild.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMNode_get_nodeType(newChild, &raw mut type_0);
    if hr != S_OK {
        return hr;
    }

    match type_0 as ::core::ffi::c_uint {
        NODE_ATTRIBUTE | NODE_DOCUMENT | NODE_CDATA_SECTION => {
            if !outNewChild.is_null() {
                *outNewChild = ::core::ptr::null_mut::<IXMLDOMNode>();
            }
            return E_FAIL;
        }
        _ => {
            return node_insert_before(
                &raw mut (*This).node,
                newChild,
                &raw mut refChild,
                outNewChild,
            );
        }
    }
}

unsafe extern "system" fn domdoc_replaceChild(
    iface: *mut IXMLDOMDocument3,
    newChild: *mut IXMLDOMNode,
    oldChild: *mut IXMLDOMNode,
    outOldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_replace_child(core::ptr::addr_of_mut!((*This).node), newChild, oldChild, outOldChild);
}

unsafe extern "system" fn domdoc_removeChild(
    iface: *mut IXMLDOMDocument3,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, oldChild);
    return node_remove_child(&raw mut (*This).node, child, oldChild);
}

unsafe extern "system" fn domdoc_appendChild(
    iface: *mut IXMLDOMDocument3,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    TRACE!("(%p)->(%p %p)\n", This, child, outChild);
    return node_append_child(core::ptr::addr_of_mut!((*This).node), child, outChild);
}

unsafe extern "system" fn domdoc_hasChildNodes(
    iface: *mut IXMLDOMDocument3,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ret);
    return node_has_childnodes(core::ptr::addr_of_mut!((*This).node), ret);
}

unsafe extern "system" fn domdoc_get_ownerDocument(
    iface: *mut IXMLDOMDocument3,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, doc);
    return node_get_owner_doc(core::ptr::addr_of_mut!((*This).node), doc);
}

unsafe extern "system" fn domdoc_cloneNode(
    iface: *mut IXMLDOMDocument3,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut clone: xmlNodePtr = core::ptr::null_mut();
    WINE_TRACE!("(%p)->(%d %p)\n", This, deep as core::ffi::c_int, outNode);

    if outNode.is_null() {
        return E_INVALIDARG;
    }

    *outNode = core::ptr::null_mut::<IXMLDOMNode>();

    clone = xmlCopyNode(
        get_doc(This) as xmlNodePtr,
        if deep as core::ffi::c_int != 0 {
            1
        } else {
            2
        },
    );
    if clone.is_null() {
        return E_FAIL;
    }

    (*(*clone).doc)._private = create_priv() as *mut core::ffi::c_void;
    xmldoc_add_orphan((*clone).doc as xmlDocPtr, clone);
    xmldoc_add_ref((*clone).doc as xmlDocPtr);

    (*priv_from_xmlDocPtr((*clone).doc as xmlDocPtr)).properties =
        copy_properties((*This).properties);

    *outNode = create_domdoc(clone) as *mut IXMLDOMNode;
    if (*outNode).is_null() {
        xmldoc_release((*clone).doc as xmlDocPtr);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn domdoc_get_nodeTypeString(
    iface: *mut IXMLDOMDocument3,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    static mut documentW: [u16; 9] = [0x0064u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];

    return return_bstr(core::ptr::addr_of!(documentW) as *const WCHAR, p);
}

unsafe extern "system" fn domdoc_get_text(
    iface: *mut IXMLDOMDocument3,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_text(&raw mut (*This).node, p);
}

unsafe extern "system" fn domdoc_put_text(iface: *mut IXMLDOMDocument3, text: BSTR) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(text as *const WCHAR));
    return E_FAIL;
}

unsafe extern "system" fn domdoc_get_specified(
    iface: *mut IXMLDOMDocument3,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domdoc_get_definition(
    iface: *mut IXMLDOMDocument3,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    FIXME!("(%p)->(%p)\n", This, definitionNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoc_get_nodeTypedValue(
    mut iface: *mut IXMLDOMDocument3,
    mut v: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    TRACE!("(%p)->(%p)\n", This, v);
    return return_null_var(v);
}

unsafe extern "system" fn domdoc_put_nodeTypedValue(
    iface: *mut IXMLDOMDocument3,
    mut typedValue: VARIANT,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(typedValue)));
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoc_get_dataType(
    iface: *mut IXMLDOMDocument3,
    typename: *mut VARIANT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, typename);
    return return_null_var(typename);
}

unsafe extern "system" fn domdoc_put_dataType(
    iface: *mut IXMLDOMDocument3,
    dataTypeName: BSTR,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    if !dataTypeName.is_null() {
        TRACE!("(%p)->(%s)\n", This, debugstr_w(dataTypeName as *const WCHAR));
    }
    if dataTypeName.is_null() {
        return E_INVALIDARG;
    }
    return E_FAIL;
}

unsafe extern "C" fn domdoc_get_xml_writecallback(ctx: *mut ::core::ffi::c_void, data: *const ::core::ffi::c_char, len: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if xmlBufferAdd(ctx as xmlBufferPtr, data as *mut xmlChar, len) == 0 { len } else { 0 };
}

unsafe extern "system" fn domdoc_get_xml(iface: *mut IXMLDOMDocument3, p: *mut BSTR) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut ctxt: xmlSaveCtxtPtr = core::ptr::null_mut();
    let mut buf: xmlBufferPtr = core::ptr::null_mut();
    let mut options: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_long = 0;

    TRACE!("(%p)->(%p)\n", This, p);

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();

    buf = xmlBufferCreate();
    if buf.is_null() {
        return E_OUTOFMEMORY;
    }

    options = (XML_SAVE_FORMAT | XML_SAVE_NO_DECL) as i32;
    ctxt = xmlSaveToIO(
        Some(
            domdoc_get_xml_writecallback
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        None,
        buf as *mut ::core::ffi::c_void,
        b"UTF-8\0".as_ptr() as *const ::core::ffi::c_char,
        options,
    );

    if ctxt.is_null() {
        xmlBufferFree(buf);
        return E_OUTOFMEMORY;
    }

    ret = xmlSaveDoc(ctxt, get_doc(This));
    /* flushes on close */
    xmlSaveClose(ctxt);

    TRACE!("%ld, len=%d\n", ret, xmlBufferLength(buf as *const xmlBuffer));

    if ret != (-(1)) as ::core::ffi::c_long
        && xmlBufferLength(buf as *const xmlBuffer) > 0
    {
        let mut content: BSTR = core::ptr::null_mut();

        content = bstr_from_xmlChar(xmlBufferContent(buf as *const xmlBuffer));
        content = EnsureCorrectEOL(content);

        *p = content;
    } else {
        *p = SysAllocStringLen(core::ptr::null(), 0);
    }

    xmlBufferFree(buf);

    return if !(*p).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "system" fn domdoc_transformNode(
    iface: *mut IXMLDOMDocument3,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return node_transform_node(core::ptr::addr_of_mut!((*This).node), node, p);
}

unsafe extern "system" fn domdoc_selectNodes(
    iface: *mut IXMLDOMDocument3,
    p: BSTR,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outList);
    return node_select_nodes(core::ptr::addr_of_mut!((*This).node), p, outList);
}

unsafe extern "system" fn domdoc_selectSingleNode(
    iface: *mut IXMLDOMDocument3,
    p: BSTR,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outNode);
    return node_select_singlenode(core::ptr::addr_of_mut!((*This).node), p, outNode);
}

unsafe extern "system" fn domdoc_get_parsed(
    iface: *mut IXMLDOMDocument3,
    isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isParsed);
    *isParsed = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domdoc_get_namespaceURI(
    mut iface: *mut IXMLDOMDocument3,
    mut namespaceURI: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, namespaceURI);
    return return_null_bstr(namespaceURI);
}

unsafe extern "system" fn domdoc_get_prefix(
    iface: *mut IXMLDOMDocument3,
    prefix: *mut BSTR,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return return_null_bstr(prefix);
}
unsafe extern "system" fn domdoc_get_baseName(
    mut iface: *mut IXMLDOMDocument3,
    mut name: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, name);
    return return_null_bstr(name);
}

unsafe extern "system" fn domdoc_transformNodeToObject(
    iface: *mut IXMLDOMDocument3,
    stylesheet: *mut IXMLDOMNode,
    mut output: VARIANT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    match (V_VT!(&raw mut output)) as i32 {
        VT_UNKNOWN | VT_DISPATCH => {
            let mut stream: *mut ISequentialStream = core::ptr::null_mut::<ISequentialStream>();
            let mut doc: *mut IXMLDOMDocument = core::ptr::null_mut::<IXMLDOMDocument>();
            let mut hr: HRESULT;
            let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();

            if V_UNKNOWN!(&raw mut output).is_null() {
                return E_INVALIDARG;
            }

            if IUnknown_QueryInterface(
                V_UNKNOWN!(&raw mut output),
                &raw const IID_IXMLDOMDocument,
                &raw mut doc as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                let mut b: VARIANT_BOOL = 0;

                hr = node_transform_node(&raw mut (*This).node, stylesheet, &raw mut str);
                if hr < 0 {
                    return hr;
                }

                hr = IXMLDOMDocument_loadXML(doc, str, &raw mut b);
                SysFreeString(str);
                return hr;
            } else if IUnknown_QueryInterface(
                V_UNKNOWN!(&raw mut output),
                &raw const IID_ISequentialStream,
                &raw mut stream as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                hr = node_transform_node_params(
                    &raw mut (*This).node,
                    stylesheet,
                    core::ptr::null_mut::<BSTR>(),
                    stream,
                    core::ptr::null::<xslprocessor_params>(),
                );
                ISequentialStream_Release(stream);
                return hr;
            } else {
                return E_INVALIDARG;
            }
        }
        _ => {
            FIXME!("Output type %d not handled.\n", V_VT!(&raw mut output) as c_int);
            return E_NOTIMPL;
        }
    }

    #[allow(unreachable_code)]
    return E_NOTIMPL;
}
unsafe extern "system" fn domdoc_get_doctype(
    mut iface: *mut IXMLDOMDocument3,
    mut doctype: *mut *mut IXMLDOMDocumentType,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
    let mut dtd: xmlDtdPtr = core::ptr::null_mut::<xmlDtd>();
    let mut hr: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", This, doctype);

    if doctype.is_null() {
        return E_INVALIDARG;
    }

    *doctype = core::ptr::null_mut::<IXMLDOMDocumentType>();

    dtd = xmlGetIntSubset(get_doc(This) as *const xmlDoc);
    if dtd.is_null() {
        return S_FALSE;
    }

    node = create_node(dtd as xmlNodePtr);
    if node.is_null() {
        return S_FALSE;
    }

    hr = IXMLDOMNode_QueryInterface(
        node,
        &raw const IID_IXMLDOMDocumentType,
        doctype as *mut *mut core::ffi::c_void,
    );
    IXMLDOMNode_Release(node);

    return hr;
}

unsafe extern "system" fn domdoc_get_implementation(
    iface: *mut IXMLDOMDocument3,
    impl_0: *mut *mut IXMLDOMImplementation,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    TRACE!("(%p)->(%p)\n", This, impl_0);

    if impl_0.is_null() {
        return E_INVALIDARG;
    }

    return create_dom_implementation(impl_0);
}
unsafe extern "system" fn domdoc_get_documentElement(
    iface: *mut IXMLDOMDocument3,
    DOMElement: *mut *mut IXMLDOMElement,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut element_node: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
    let mut root: xmlNodePtr = core::ptr::null_mut::<xmlNode>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, DOMElement);
    if DOMElement.is_null() {
        return E_INVALIDARG;
    }
    *DOMElement = core::ptr::null_mut::<IXMLDOMElement>();
    root = xmlDocGetRootElement(get_doc(This) as *const xmlDoc);
    if root.is_null() {
        return S_FALSE;
    }
    element_node = create_node(root);
    if element_node.is_null() {
        return S_FALSE;
    }
    hr = IXMLDOMNode_QueryInterface(
        element_node,
        core::ptr::addr_of!(IID_IXMLDOMElement),
        DOMElement as *mut *mut core::ffi::c_void,
    );
    IXMLDOMNode_Release(element_node);
    return hr;
}

unsafe extern "system" fn domdoc_put_documentElement(
    iface: *mut IXMLDOMDocument3,
    DOMElement: *mut IXMLDOMElement,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut elementNode: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut oldRoot: xmlNodePtr = core::ptr::null_mut();
    let mut old_doc: xmlDocPtr = core::ptr::null_mut();
    let mut xmlNode: *mut xmlnode = core::ptr::null_mut();
    let mut refcount: ::core::ffi::c_int = 0;
    let mut hr: HRESULT;

    TRACE!("(%p)->(%p)\n", This, DOMElement);

    hr = IXMLDOMElement_QueryInterface(
        DOMElement,
        &raw const IID_IXMLDOMNode,
        &raw mut elementNode as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    xmlNode = get_node_obj(elementNode);
    if xmlNode.is_null() {
        return E_FAIL;
    }

    if (*(*xmlNode).node).parent.is_null() {
        if xmldoc_remove_orphan((*(*xmlNode).node).doc as xmlDocPtr, (*xmlNode).node) != S_OK {
            WARN!(
                "%p is not an orphan of %p\n",
                (*(*xmlNode).node).doc,
                (*xmlNode).node
            );
        }
    }

    old_doc = (*(*xmlNode).node).doc as xmlDocPtr;
    if old_doc != get_doc(This) {
        refcount = xmlnode_get_inst_cnt(xmlNode);
    }

    /* old root is still orphaned by its document, update refcount from new root */
    if refcount != 0 {
        xmldoc_add_refs(get_doc(This), refcount as LONG);
    }
    oldRoot = xmlDocSetRootElement(get_doc(This), (*xmlNode).node);
    if refcount != 0 {
        xmldoc_release_refs(old_doc, refcount as LONG);
    }
    IXMLDOMNode_Release(elementNode);

    if !oldRoot.is_null() {
        xmldoc_add_orphan((*oldRoot).doc as xmlDocPtr, oldRoot);
    }

    return S_OK;
}
unsafe extern "system" fn domdoc_createElement(
    mut iface: *mut IXMLDOMDocument3,
    mut tagname: BSTR,
    mut element: *mut *mut IXMLDOMElement,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node: *mut IXMLDOMNode = ::core::ptr::null_mut::<IXMLDOMNode>();
    let mut type_0: VARIANT = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(tagname as *const WCHAR), element);
    if element.is_null() || tagname.is_null() {
        return E_INVALIDARG as HRESULT;
    }
    type_0.n1.n2.vt = VT_I1 as ::core::ffi::c_int as VARTYPE;
    type_0.n1.n2.n3.cVal = NODE_ELEMENT as ::core::ffi::c_int as ::core::ffi::c_schar;
    hr = IXMLDOMDocument3_createNode(
        iface,
        type_0,
        tagname,
        ::core::ptr::null_mut::<OLECHAR>(),
        &raw mut node,
    );
    if hr == S_OK as HRESULT {
        IXMLDOMNode_QueryInterface(
            node,
            &raw const IID_IXMLDOMElement,
            element as *mut *mut ::core::ffi::c_void,
        );
        IXMLDOMNode_Release(node);
    }
    return hr;
}

unsafe extern "system" fn domdoc_createDocumentFragment(
    iface: *mut IXMLDOMDocument3,
    frag: *mut *mut IXMLDOMDocumentFragment,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
    let mut type_0: VARIANT = core::mem::zeroed::<VARIANT>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, frag);
    if frag.is_null() {
        return E_INVALIDARG;
    }
    *frag = core::ptr::null_mut::<IXMLDOMDocumentFragment>();
    V_VT!(core::ptr::addr_of_mut!(type_0)) = VT_I1 as VARTYPE;
    V_I1!(core::ptr::addr_of_mut!(type_0)) = NODE_DOCUMENT_FRAGMENT as core::ffi::c_schar;
    hr = IXMLDOMDocument3_createNode(
        iface,
        type_0,
        core::ptr::null_mut::<OLECHAR>(),
        core::ptr::null_mut::<OLECHAR>(),
        core::ptr::addr_of_mut!(node),
    );
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(
            node,
            core::ptr::addr_of!(IID_IXMLDOMDocumentFragment),
            frag as *mut *mut core::ffi::c_void,
        );
        IXMLDOMNode_Release(node);
    }
    return hr;
}

unsafe extern "system" fn domdoc_createTextNode(
    mut iface: *mut IXMLDOMDocument3,
    mut data: BSTR,
    mut text: *mut *mut IXMLDOMText,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node: *mut IXMLDOMNode = ::core::ptr::null_mut::<IXMLDOMNode>();
    let mut type_0: VARIANT = core::mem::zeroed::<VARIANT>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(data as *const WCHAR), text);
    if text.is_null() {
        return E_INVALIDARG;
    }
    *text = ::core::ptr::null_mut::<IXMLDOMText>();
    V_VT!(core::ptr::addr_of_mut!(type_0)) = VT_I1 as VARTYPE;
    V_I1!(core::ptr::addr_of_mut!(type_0)) = NODE_TEXT as ::core::ffi::c_schar;
    hr = IXMLDOMDocument3_createNode(
        iface,
        type_0,
        ::core::ptr::null_mut::<OLECHAR>(),
        ::core::ptr::null_mut::<OLECHAR>(),
        &raw mut node,
    );
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(
            node,
            &raw const IID_IXMLDOMText,
            text as *mut *mut ::core::ffi::c_void,
        );
        IXMLDOMNode_Release(node);
        hr = IXMLDOMText_put_data(*text, data);
    }
    return hr;
}
unsafe extern "system" fn domdoc_createComment(
    mut iface: *mut IXMLDOMDocument3,
    mut data: BSTR,
    mut comment: *mut *mut IXMLDOMComment,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut type_0: VARIANT = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    let mut hr: HRESULT = 0;
    let mut node: *mut IXMLDOMNode = ::core::ptr::null_mut::<IXMLDOMNode>();
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(data as *const WCHAR), comment);
    if comment.is_null() {
        return E_INVALIDARG;
    }
    *comment = ::core::ptr::null_mut::<IXMLDOMComment>();
    type_0.n1.n2.vt = VT_I1 as VARTYPE;
    type_0.n1.n2.n3.cVal = NODE_COMMENT as ::core::ffi::c_schar;
    hr = IXMLDOMDocument3_createNode(
        iface,
        type_0,
        ::core::ptr::null_mut::<OLECHAR>(),
        ::core::ptr::null_mut::<OLECHAR>(),
        &raw mut node,
    );
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(
            node,
            &raw const IID_IXMLDOMComment,
            comment as *mut *mut ::core::ffi::c_void,
        );
        IXMLDOMNode_Release(node);
        hr = IXMLDOMComment_put_data(*comment, data);
    }
    return hr;
}
unsafe extern "system" fn domdoc_createCDATASection(
    mut iface: *mut IXMLDOMDocument3,
    mut data: BSTR,
    mut cdata: *mut *mut IXMLDOMCDATASection,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
    let mut type_0: VARIANT = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(data as *const WCHAR), cdata);
    if cdata.is_null() {
        return E_INVALIDARG;
    }
    *cdata = core::ptr::null_mut::<IXMLDOMCDATASection>();
    type_0.n1.n2.vt = VT_I1 as VARTYPE;
    type_0.n1.n2.n3.cVal = NODE_CDATA_SECTION as core::ffi::c_schar;
    hr = IXMLDOMDocument3_createNode(
        iface,
        type_0,
        core::ptr::null_mut::<OLECHAR>(),
        core::ptr::null_mut::<OLECHAR>(),
        core::ptr::addr_of_mut!(node),
    );
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(
            node,
            core::ptr::addr_of!(IID_IXMLDOMCDATASection),
            cdata as *mut *mut core::ffi::c_void,
        );
        IXMLDOMNode_Release(node);
        hr = IXMLDOMCDATASection_put_data(*cdata, data);
    }
    return hr;
}

unsafe extern "system" fn domdoc_createProcessingInstruction(
    mut iface: *mut IXMLDOMDocument3,
    mut target: BSTR,
    mut data: BSTR,
    mut pi: *mut *mut IXMLDOMProcessingInstruction,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node: *mut IXMLDOMNode = ::core::ptr::null_mut::<IXMLDOMNode>();
    let mut type_0: VARIANT = ::core::mem::zeroed::<VARIANT>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_w(target as *const WCHAR), debugstr_w(data as *const WCHAR), pi);
    if pi.is_null() {
        return E_INVALIDARG;
    }
    *pi = ::core::ptr::null_mut::<IXMLDOMProcessingInstruction>();
    type_0.n1.n2.vt = VT_I1 as VARTYPE;
    type_0.n1.n2.n3.cVal = NODE_PROCESSING_INSTRUCTION as ::core::ffi::c_schar;
    hr = IXMLDOMDocument3_createNode(
        iface,
        type_0,
        target,
        ::core::ptr::null_mut::<OLECHAR>(),
        &raw mut node,
    );
    if hr == S_OK {
        hr = dom_pi_put_xml_decl(node, data);
        if hr >= 0 {
            hr = IXMLDOMNode_QueryInterface(
                node,
                &raw const IID_IXMLDOMProcessingInstruction,
                pi as *mut *mut ::core::ffi::c_void,
            );
        }
        IXMLDOMNode_Release(node);
    }
    return hr;
}
unsafe extern "system" fn domdoc_createAttribute(
    mut iface: *mut IXMLDOMDocument3,
    mut name: BSTR,
    mut attribute: *mut *mut IXMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node: *mut IXMLDOMNode = ::core::ptr::null_mut::<IXMLDOMNode>();
    let mut type_0: VARIANT = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(name as *const WCHAR), attribute);
    if attribute.is_null() || name.is_null() {
        return E_INVALIDARG;
    }
    type_0.n1.n2.vt = VT_I1 as ::core::ffi::c_int as VARTYPE;
    type_0.n1.n2.n3.cVal = NODE_ATTRIBUTE as ::core::ffi::c_int as ::core::ffi::c_schar;
    hr = IXMLDOMDocument3_createNode(
        iface,
        type_0,
        name,
        ::core::ptr::null_mut::<OLECHAR>(),
        &raw mut node,
    );
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(
            node,
            &raw const IID_IXMLDOMAttribute,
            attribute as *mut *mut ::core::ffi::c_void,
        );
        IXMLDOMNode_Release(node);
    }
    return hr;
}

unsafe extern "system" fn domdoc_createEntityReference(
    iface: *mut IXMLDOMDocument3,
    name: BSTR,
    entityref: *mut *mut IXMLDOMEntityReference,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
    let mut type_: VARIANT = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    let mut hr: HRESULT;

    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(name as *const WCHAR), entityref);

    if entityref.is_null() {
        return E_INVALIDARG;
    }

    *entityref = core::ptr::null_mut::<IXMLDOMEntityReference>();

    V_VT!(core::ptr::addr_of_mut!(type_)) = VT_I1 as VARTYPE;
    V_I1!(core::ptr::addr_of_mut!(type_)) = NODE_ENTITY_REFERENCE as core::ffi::c_schar;

    hr = IXMLDOMDocument3_createNode(
        iface,
        type_,
        name,
        core::ptr::null_mut::<OLECHAR>(),
        core::ptr::addr_of_mut!(node),
    );
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(
            node,
            core::ptr::addr_of!(IID_IXMLDOMEntityReference),
            entityref as *mut *mut core::ffi::c_void,
        );
        IXMLDOMNode_Release(node);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn tagName_to_XPath(tagName: BSTR) -> *mut xmlChar {
    let mut query: *mut xmlChar = core::ptr::null_mut();
    let mut tmp: *mut xmlChar = core::ptr::null_mut();
    let everything: *const xmlChar = b"/descendant::node()\0".as_ptr() as *const xmlChar;
    let mod_pre: *const xmlChar = b"*[local-name()='\0".as_ptr() as *const xmlChar;
    let mod_post: *const xmlChar = b"']\0".as_ptr() as *const xmlChar;
    let prefix: *const xmlChar = b"descendant::\0".as_ptr() as *const xmlChar;
    let mut tokBegin: *const WCHAR = core::ptr::null();
    let mut tokEnd: *const WCHAR = core::ptr::null();
    let mut len: core::ffi::c_int = 0;

    /* Special case - empty tagname - means select all nodes,
       except document itself. */
    if *tagName == 0 {
        return xmlStrdup(everything);
    }

    query = xmlStrdup(prefix);

    tokBegin = tagName as *const WCHAR;
    while !tokBegin.is_null() && *tokBegin as core::ffi::c_int != 0 {
        match *tokBegin as core::ffi::c_int {
            47 => {
                query = xmlStrcat(
                    query,
                    b"/\0".as_ptr() as *const xmlChar,
                );
                tokBegin = tokBegin.offset(1);
            }
            42 => {
                query = xmlStrcat(
                    query,
                    b"*\0".as_ptr() as *const xmlChar,
                );
                tokBegin = tokBegin.offset(1);
            }
            _ => {
                query = xmlStrcat(query, mod_pre);
                tokEnd = tokBegin;
                while *tokEnd as core::ffi::c_int != 0
                    && *tokEnd as core::ffi::c_int != '/' as core::ffi::c_int
                {
                    tokEnd = tokEnd.offset(1);
                }
                len = WideCharToMultiByte(
                    CP_UTF8,
                    0,
                    tokBegin as LPCWSTR,
                    tokEnd.offset_from(tokBegin) as core::ffi::c_int,
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                );
                tmp = xmlMalloc(len as size_t) as *mut xmlChar;
                WideCharToMultiByte(
                    CP_UTF8,
                    0,
                    tokBegin as LPCWSTR,
                    tokEnd.offset_from(tokBegin) as core::ffi::c_int,
                    tmp as LPSTR,
                    len,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                );
                query = xmlStrncat(query, tmp, len);
                xmlFree(tmp as *mut core::ffi::c_void);
                tokBegin = tokEnd;
                query = xmlStrcat(query, mod_post);
            }
        }
    }

    return query;
}

unsafe extern "system" fn domdoc_getElementsByTagName(
    iface: *mut IXMLDOMDocument3,
    tagName: BSTR,
    resultList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut query: *mut xmlChar = core::ptr::null_mut::<xmlChar>();
    let mut hr: HRESULT = 0;
    let mut XPath: BOOL = 0;
    WINE_TRACE!("(%p)->(%s, %p)\n", This, debugstr_w(tagName as *const WCHAR), resultList);
    if tagName.is_null() || resultList.is_null() {
        return E_INVALIDARG;
    }
    XPath = (*(*This).properties).XPath;
    (*(*This).properties).XPath = (TRUE as i32);
    query = tagName_to_XPath(tagName);
    hr = create_selection(
        get_doc(This) as xmlNodePtr,
        query,
        resultList,
    );
    xmlFree(query as *mut ::core::ffi::c_void);
    (*(*This).properties).XPath = XPath;
    return hr;
}

unsafe extern "C" fn get_node_type(mut Type: VARIANT, mut type_0: *mut DOMNodeType) -> HRESULT {
    let mut tmp: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    VariantInit(&raw mut tmp);
    hr = VariantChangeType(&raw mut tmp, &raw mut Type, 0, (VT_I4 as u16));
    if hr < 0 {
        return E_INVALIDARG;
    }
    *type_0 = V_I4!(&raw mut tmp) as DOMNodeType;
    return S_OK;
}

unsafe extern "system" fn domdoc_createNode(
    iface: *mut IXMLDOMDocument3,
    mut Type: VARIANT,
    name: BSTR,
    namespaceURI: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node_type: DOMNodeType = core::mem::zeroed();
    let mut xmlnode: xmlNodePtr = core::ptr::null_mut();
    let mut xml_name: *mut xmlChar = core::ptr::null_mut();
    let mut href: *mut xmlChar = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "(%p)->(%s %s %s %p)\n",
        This,
        debugstr_variant(core::ptr::addr_of_mut!(Type)),
        debugstr_w(name as *const WCHAR),
        debugstr_w(namespaceURI as *const WCHAR),
        node
    );

    if node.is_null() {
        return E_INVALIDARG;
    }

    hr = get_node_type(Type, core::ptr::addr_of_mut!(node_type));
    if hr < 0 {
        return hr;
    }

    TRACE!("node_type %d\n", node_type as ::core::ffi::c_uint);

    /* exit earlier for types that need name */
    match node_type as ::core::ffi::c_uint {
        NODE_ELEMENT | NODE_ATTRIBUTE | NODE_ENTITY_REFERENCE | NODE_PROCESSING_INSTRUCTION => {
            if name.is_null() || *name == 0 {
                return E_FAIL;
            }
        }
        _ => {}
    }

    xml_name = xmlchar_from_wchar(name as *const WCHAR);
    /* prevent empty href from being allocated */
    href = if !namespaceURI.is_null() {
        xmlchar_from_wchar(namespaceURI as *const WCHAR)
    } else {
        core::ptr::null_mut()
    };

    match node_type as ::core::ffi::c_uint {
        NODE_ELEMENT => {
            let mut local: *mut xmlChar = core::ptr::null_mut();
            let mut prefix: *mut xmlChar = core::ptr::null_mut();

            local = xmlSplitQName2(xml_name, core::ptr::addr_of_mut!(prefix));

            xmlnode = xmlNewDocNode(
                get_doc(This),
                core::ptr::null_mut(),
                if !local.is_null() { local } else { xml_name },
                core::ptr::null(),
            );

            /* allow creating the default namespace xmlns= */
            if !local.is_null() || (!href.is_null() && *href != 0) {
                let ns: xmlNsPtr = xmlNewNs(xmlnode, href, prefix);
                xmlSetNs(xmlnode, ns);
            }

            xmlFree(local as *mut core::ffi::c_void);
            xmlFree(prefix as *mut core::ffi::c_void);

            // break;
        }
        NODE_ATTRIBUTE => {
            let mut local_0: *mut xmlChar = core::ptr::null_mut();
            let mut prefix_0: *mut xmlChar = core::ptr::null_mut();

            local_0 = xmlSplitQName2(xml_name, core::ptr::addr_of_mut!(prefix_0));

            xmlnode = xmlNewDocProp(
                get_doc(This),
                if !local_0.is_null() { local_0 } else { xml_name },
                core::ptr::null(),
            ) as xmlNodePtr;

            if !local_0.is_null() || (!href.is_null() && *href != 0) {
                /* we need a floating namespace here, it can't be created linked to attribute from
                   a start */
                let ns_0: xmlNsPtr = xmlNewNs(core::ptr::null_mut(), href, prefix_0);
                xmlSetNs(xmlnode, ns_0);
            }

            xmlFree(local_0 as *mut core::ffi::c_void);
            xmlFree(prefix_0 as *mut core::ffi::c_void);

            // break;
        }
        NODE_TEXT => {
            xmlnode = xmlNewDocText(
                get_doc(This) as *const xmlDoc,
                core::ptr::null(),
            ) as xmlNodePtr;
        }
        NODE_CDATA_SECTION => {
            xmlnode = xmlNewCDataBlock(
                get_doc(This),
                core::ptr::null(),
                0,
            );
        }
        NODE_ENTITY_REFERENCE => {
            xmlnode = xmlNewReference(
                get_doc(This) as *const xmlDoc,
                xml_name,
            );
        }
        NODE_PROCESSING_INSTRUCTION => {
            xmlnode = xmlNewDocPI(
                get_doc(This),
                xml_name,
                core::ptr::null(),
            );
        }
        NODE_COMMENT => {
            xmlnode = xmlNewDocComment(
                get_doc(This),
                core::ptr::null(),
            );
        }
        NODE_DOCUMENT_FRAGMENT => {
            xmlnode = xmlNewDocFragment(get_doc(This));
        }
        /* unsupported types */
        NODE_DOCUMENT | NODE_DOCUMENT_TYPE | NODE_ENTITY | NODE_NOTATION => {
            free(xml_name as *mut core::ffi::c_void);
            return E_INVALIDARG;
        }
        _ => {
            FIXME!("unhandled node type %d\n", node_type as ::core::ffi::c_uint);
            xmlnode = core::ptr::null_mut();
        }
    }

    *node = create_node(xmlnode);
    free(xml_name as *mut core::ffi::c_void);
    free(href as *mut core::ffi::c_void);

    if !(*node).is_null() {
        TRACE!(
            "created node (%d, %p, %p)\n",
            node_type as ::core::ffi::c_uint,
            *node,
            xmlnode
        );
        xmldoc_add_orphan((*xmlnode).doc, xmlnode);
        return S_OK;
    }

    return E_FAIL;
}

unsafe extern "system" fn domdoc_nodeFromID(
    iface: *mut IXMLDOMDocument3,
    idString: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_w(idString as *const WCHAR), node);
    return E_NOTIMPL;
}

unsafe extern "C" fn domdoc_onDataAvailable(mut obj: *mut ::core::ffi::c_void, mut ptr: *mut ::core::ffi::c_char, mut len: DWORD) -> HRESULT {
    let mut This: *mut domdoc = obj as *mut domdoc;
    let mut xmldoc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    xmldoc = doparse(This, ptr, len as ::core::ffi::c_int, XML_CHAR_ENCODING_NONE);
    if !xmldoc.is_null() {
        (*xmldoc)._private = create_priv() as *mut ::core::ffi::c_void;
        return attach_xmldoc(This, xmldoc);
    }
    return E_FAIL;
}

unsafe extern "C" fn domdoc_load_moniker(This: *mut domdoc, mon: *mut IMoniker) -> HRESULT {
    let mut bsc: *mut bsc_t = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = bind_url(
        mon,
        Some(domdoc_onDataAvailable as unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_char, DWORD) -> HRESULT),
        This as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(bsc),
    );
    if hr < 0 {
        return hr;
    }

    return detach_bsc(bsc);
}

unsafe extern "system" fn domdoc_load(
    iface: *mut IXMLDOMDocument3,
    mut source: VARIANT,
    isSuccessful: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut filename: LPWSTR = core::ptr::null_mut();
    let mut hr: HRESULT = S_FALSE;
    let mut xmldoc: xmlDocPtr = core::ptr::null_mut();

    TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut source));

    if isSuccessful.is_null() {
        return E_POINTER;
    }
    *isSuccessful = VARIANT_FALSE;

    ASSERT!(!core::ptr::addr_of_mut!((*This).node).is_null());

    match source.n1.n2.vt as ::core::ffi::c_int {
        VT_BSTR => {
            filename = source.n1.n2.n3.bstrVal as LPWSTR;
        }
        x if x == VT_BSTR | VT_BYREF => {
            if source.n1.n2.n3.pbstrVal.is_null() {
                return E_INVALIDARG;
            }
            filename = *source.n1.n2.n3.pbstrVal as LPWSTR;
        }
        x if x == VT_ARRAY | VT_UI1 => {
            let psa: *mut SAFEARRAY = source.n1.n2.n3.parray;
            let mut str: *mut ::core::ffi::c_char = core::ptr::null_mut();
            let mut len: LONG = 0;
            let dim: UINT = SafeArrayGetDim(psa);

            match dim {
                0 => {
                    ERR!("SAFEARRAY == NULL\n");
                    (*This).error = E_INVALIDARG;
                    hr = (*This).error;
                }
                1 => {
                    /* Only takes UTF-8 strings.
                     * NOT NULL-terminated. */
                    hr = SafeArrayAccessData(psa, &raw mut str as *mut *mut ::core::ffi::c_void);
                    if hr < 0 {
                        (*This).error = hr;
                        WARN!("failed to access array data, hr %#lx.\n", hr);
                    } else {
                        SafeArrayGetUBound(psa, 1, &raw mut len);
                        len += 1;

                        xmldoc = doparse(This, str, len, XML_CHAR_ENCODING_UTF8);
                        if !xmldoc.is_null() {
                            (*This).error = S_OK;
                            hr = (*This).error;
                            *isSuccessful = VARIANT_TRUE;
                            TRACE!("parsed document %p\n", xmldoc);
                        } else {
                            (*This).error = E_FAIL;
                            TRACE!("failed to parse document\n");
                        }

                        SafeArrayUnaccessData(psa);

                        if !xmldoc.is_null() {
                            (*xmldoc)._private = create_priv() as *mut ::core::ffi::c_void;
                            return attach_xmldoc(This, xmldoc);
                        }
                    }
                }
                _ => {
                    FIXME!("unhandled SAFEARRAY dim: %d\n", dim);
                    (*This).error = E_NOTIMPL;
                    hr = (*This).error;
                }
            }
        }
        VT_UNKNOWN => {
            let mut stream: *mut ISequentialStream = core::ptr::null_mut();
            let mut newdoc: *mut IXMLDOMDocument3 = core::ptr::null_mut();

            if source.n1.n2.n3.punkVal.is_null() {
                return E_INVALIDARG;
            }

            hr = IUnknown_QueryInterface(
                source.n1.n2.n3.punkVal,
                &raw const IID_IXMLDOMDocument3,
                &raw mut newdoc as *mut *mut ::core::ffi::c_void,
            );
            if hr == S_OK {
                if !newdoc.is_null() {
                    let newDoc: *mut domdoc = impl_from_IXMLDOMDocument3(newdoc);

                    xmldoc = xmlCopyDoc(
                        get_doc(newDoc),
                        1,
                    );
                    (*xmldoc)._private = create_priv() as *mut ::core::ffi::c_void;
                    hr = attach_xmldoc(This, xmldoc);

                    if hr >= 0 {
                        *isSuccessful = VARIANT_TRUE;
                    }

                    return hr;
                }
            }

            hr = IUnknown_QueryInterface(
                source.n1.n2.n3.punkVal,
                &raw const IID_IStream,
                &raw mut stream as *mut *mut ::core::ffi::c_void,
            );
            if hr < 0 {
                hr = IUnknown_QueryInterface(
                    source.n1.n2.n3.punkVal,
                    &raw const IID_ISequentialStream,
                    &raw mut stream as *mut *mut ::core::ffi::c_void,
                );
            }

            if hr == S_OK {
                (*This).error = domdoc_load_from_stream(This, stream);
                hr = (*This).error;
                if hr == S_OK {
                    *isSuccessful = VARIANT_TRUE;
                }
                ISequentialStream_Release(stream);
                return hr;
            }

            FIXME!(
                "unsupported IUnknown type (%#lx) (%p)\n",
                hr,
                (*source.n1.n2.n3.punkVal).lpVtbl
            );
        }
        _ => {
            FIXME!("VT type not supported (%d)\n", source.n1.n2.vt as ::core::ffi::c_int);
        }
    }

    if !filename.is_null() {
        let mut uri: *mut IUri = core::ptr::null_mut();
        let mut mon: *mut IMoniker = core::ptr::null_mut();

        if !(*(*This).properties).uri.is_null() {
            IUri_Release((*(*This).properties).uri);
            (*(*This).properties).uri = core::ptr::null_mut();
        }

        hr = create_uri((*This).base_uri, filename as *const WCHAR, &raw mut uri);
        if hr >= 0 {
            hr = CreateURLMonikerEx2(
                core::ptr::null_mut(),
                uri,
                &raw mut mon,
                0,
            );
        }
        if hr >= 0 {
            hr = domdoc_load_moniker(This, mon);
            IMoniker_Release(mon);
        }

        if hr >= 0 {
            (*get_doc(This)).name = xmlchar_from_wcharn(
                filename as *const WCHAR,
                -1,
                (TRUE) as BOOL,
            ) as *mut ::core::ffi::c_char;
            (*(*This).properties).uri = uri;
            (*This).error = S_OK;
            hr = (*This).error;
            *isSuccessful = VARIANT_TRUE;
        } else {
            if !uri.is_null() {
                IUri_Release(uri);
            }
            (*This).error = E_FAIL;
        }
    }

    if filename.is_null() || hr < 0 {
        xmldoc = xmlNewDoc(core::ptr::null());
        (*xmldoc)._private = create_priv() as *mut ::core::ffi::c_void;
        hr = attach_xmldoc(This, xmldoc);
        if hr >= 0 {
            hr = S_FALSE;
        }
    }

    TRACE!("hr %#lx.\n", hr);
    return hr;
}

unsafe extern "system" fn domdoc_get_readyState(
    iface: *mut IXMLDOMDocument3,
    value: *mut LONG,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    if value.is_null() {
        return E_INVALIDARG;
    }

    *value = (READYSTATE_COMPLETE) as i32;
    return S_OK;
}

unsafe extern "system" fn domdoc_get_parseError(
    iface: *mut IXMLDOMDocument3,
    errorObj: *mut *mut IXMLDOMParseError,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    static mut err: [WCHAR; 6] = [0x0065u16, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
    let mut error_string: BSTR = core::ptr::null_mut::<OLECHAR>();

    WINE_FIXME!("(%p)->(%p): creating a dummy parseError\n", iface, errorObj);

    if (*This).error != 0 {
        error_string = SysAllocString(&raw const err as *const OLECHAR);
    }

    *errorObj = create_parseError(
        (*This).error as LONG,
        core::ptr::null_mut::<OLECHAR>(),
        error_string,
        core::ptr::null_mut::<OLECHAR>(),
        0 as LONG,
        0 as LONG,
        0 as LONG,
    );
    if (*errorObj).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}
unsafe extern "system" fn domdoc_get_url(
    mut iface: *mut IXMLDOMDocument3,
    mut url: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, url);
    if url.is_null() {
        return E_INVALIDARG;
    }
    if (*(*This).properties).uri.is_null() {
        return return_null_bstr(url);
    }
    return IUri_GetPropertyBSTR(
        (*(*This).properties).uri,
        (Uri_PROPERTY_DISPLAY_URI) as Uri_PROPERTY,
        url,
        0 as DWORD,
    );
}

unsafe extern "system" fn domdoc_get_async(
    iface: *mut IXMLDOMDocument3,
    isAsync: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    *isAsync = (*This).async_;
    return S_OK;
}

unsafe extern "system" fn domdoc_put_async(
    iface: *mut IXMLDOMDocument3,
    isAsync: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    TRACE!("(%p)->(%d)\n", This, isAsync as i32);
    (*This).async_ = isAsync;
    return S_OK;
}

unsafe extern "system" fn domdoc_abort(iface: *mut IXMLDOMDocument3) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoc_loadXML(
    iface: *mut IXMLDOMDocument3,
    data: BSTR,
    isSuccessful: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut xmldoc: xmlDocPtr = core::ptr::null_mut();
    let mut hr: HRESULT = S_FALSE;
    let mut hr2: HRESULT;

    assert!(!core::ptr::addr_of_mut!((*This).node).is_null());

    if !isSuccessful.is_null() {
        *isSuccessful = VARIANT_FALSE;

        if !data.is_null() {
            let mut ptr: *mut WCHAR = data as *mut WCHAR;

            /* skip leading spaces if needed */
            if (*(*This).properties).version == MSXML_DEFAULT
                || (*(*This).properties).version == MSXML26
            {
                while *ptr != 0 && iswspace(*ptr) != 0 {
                    ptr = ptr.offset(1);
                }
            }

            xmldoc = doparse(
                This,
                ptr as *mut core::ffi::c_char,
                (lstrlenW(ptr as LPCWSTR) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()) as core::ffi::c_int,
                XML_CHAR_ENCODING_UTF16LE,
            );
            if xmldoc.is_null() {
                (*This).error = E_FAIL;
            } else {
                hr = S_OK;
                (*This).error = hr;
                *isSuccessful = VARIANT_TRUE;
            }
        }
    }

    if xmldoc.is_null() {
        xmldoc = xmlNewDoc(core::ptr::null());
    }
    (*xmldoc)._private = create_priv() as *mut core::ffi::c_void;
    hr2 = attach_xmldoc(This, xmldoc);
    if hr2 < 0 {
        hr = hr2;
    }

    return hr;
}

unsafe extern "C" fn domdoc_save_writecallback(ctx: *mut core::ffi::c_void, buffer: *const core::ffi::c_char, len: core::ffi::c_int) -> core::ffi::c_int {
    let mut written: DWORD = (-(1 as core::ffi::c_int)) as DWORD;

    if WriteFile(ctx as HANDLE, buffer as LPCVOID, len as DWORD, core::ptr::addr_of_mut!(written), core::ptr::null_mut()) == 0
    {
        WARN!("write error\n");
        return -(1 as core::ffi::c_int);
    }
    else
    {
        return written as core::ffi::c_int;
    }
}

unsafe extern "C" fn domdoc_save_closecallback(mut ctx: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    return if CloseHandle(ctx as HANDLE) != 0 { 0 } else { -1 };
}

unsafe extern "C" fn domdoc_stream_save_writecallback(ctx: *mut core::ffi::c_void, buffer: *const core::ffi::c_char, len: core::ffi::c_int) -> core::ffi::c_int {
    let mut written: ULONG = 0;
    let mut hr: HRESULT;

    hr = IStream_Write(ctx as *mut IStream, buffer as *const core::ffi::c_void, len as ULONG, core::ptr::addr_of_mut!(written));

    if hr != S_OK {
        WARN!("stream write error, hr %#lx.\n", hr);
        return -1;
    } else {
        return len;
    }
}

unsafe extern "C" fn domdoc_stream_save_closecallback(ctx: *mut core::ffi::c_void) -> i32 {
    IStream_Release(ctx as *mut IStream);
    return 0;
}

unsafe extern "C" fn xmldoc_encoding(doc: *mut IXMLDOMDocument3) -> *mut ::core::ffi::c_char {
    let mut hr: HRESULT = 0;
    let mut node: *mut IXMLDOMNode = ::core::ptr::null_mut::<IXMLDOMNode>();
    let mut encoding: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();

    hr = IXMLDOMDocument3_get_firstChild(doc, core::ptr::addr_of_mut!(node));
    if hr == S_OK {
        let mut type_0: DOMNodeType = core::mem::zeroed();
        hr = IXMLDOMNode_get_nodeType(node, core::ptr::addr_of_mut!(type_0));
        if hr == S_OK
            && type_0 as ::core::ffi::c_uint == NODE_PROCESSING_INSTRUCTION as ::core::ffi::c_uint
        {
            let mut pi: *mut IXMLDOMProcessingInstruction =
                ::core::ptr::null_mut::<IXMLDOMProcessingInstruction>();
            let mut item: *mut IXMLDOMNode = ::core::ptr::null_mut::<IXMLDOMNode>();
            let mut node_map: *mut IXMLDOMNamedNodeMap =
                ::core::ptr::null_mut::<IXMLDOMNamedNodeMap>();

            hr = IXMLDOMNode_QueryInterface(
                node,
                core::ptr::addr_of!(IID_IXMLDOMProcessingInstruction),
                core::ptr::addr_of_mut!(pi) as *mut *mut ::core::ffi::c_void,
            );
            if hr == S_OK {
                hr = IXMLDOMNode_get_attributes(node, core::ptr::addr_of_mut!(node_map));
                if hr == S_OK {
                    static mut encodingW: [WCHAR; 9] = [0x0065u16, 0x006E, 0x0063, 0x006F, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000];
                    let mut bstr: BSTR = ::core::ptr::null_mut::<OLECHAR>();

                    bstr = SysAllocString(core::ptr::addr_of!(encodingW) as *const OLECHAR);
                    hr = IXMLDOMNamedNodeMap_getNamedItem(node_map, bstr, core::ptr::addr_of_mut!(item));
                    SysFreeString(bstr);
                    if hr == S_OK {
                        let mut var: VARIANT = core::mem::zeroed();

                        hr = IXMLDOMNode_get_nodeValue(item, core::ptr::addr_of_mut!(var));
                        if hr == S_OK {
                            if V_VT!(core::ptr::addr_of_mut!(var)) as ::core::ffi::c_int
                                == VT_BSTR as ::core::ffi::c_int
                            {
                                encoding = xmlchar_from_wchar(
                                    V_BSTR!(core::ptr::addr_of_mut!(var)) as *const WCHAR,
                                ) as *mut ::core::ffi::c_char;
                            }

                            VariantClear(core::ptr::addr_of_mut!(var));
                        }
                    }

                    IXMLDOMNamedNodeMap_Release(node_map);
                }

                IXMLDOMProcessingInstruction_Release(pi);
            }
        }

        IXMLDOMNode_Release(node);
    }

    if encoding.is_null() {
        encoding = malloc(
            core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
        ) as *mut ::core::ffi::c_char;
        if !encoding.is_null() {
            strcpy(
                encoding,
                b"UTF-8\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    }

    return encoding;
}

unsafe extern "system" fn domdoc_save(
    iface: *mut IXMLDOMDocument3,
    destination: VARIANT,
) -> HRESULT {
    let mut destination = destination;
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut ctx: xmlSaveCtxtPtr = core::ptr::null_mut();
    let mut ret: HRESULT = S_OK;

    let __vt: i32 = V_VT!(core::ptr::addr_of_mut!(destination)) as i32;
    match __vt {
        VT_UNKNOWN => {
            let pUnk: *mut IUnknown = V_UNKNOWN!(core::ptr::addr_of_mut!(destination));
            let mut document: *mut IXMLDOMDocument3 = core::ptr::null_mut();
            let mut stream: *mut IStream = core::ptr::null_mut();

            ret = IUnknown_QueryInterface(
                pUnk,
                &raw const IID_IXMLDOMDocument3,
                &raw mut document as *mut *mut ::core::ffi::c_void,
            );
            if ret == S_OK {
                let mut success: VARIANT_BOOL = 0;
                let mut xml: BSTR = core::ptr::null_mut();

                ret = IXMLDOMDocument3_get_xml(iface, &raw mut xml);
                if ret == S_OK {
                    ret = IXMLDOMDocument3_loadXML(document, xml, &raw mut success);
                    SysFreeString(xml);
                }

                IXMLDOMDocument3_Release(document);
                return ret;
            }

            ret = IUnknown_QueryInterface(
                pUnk,
                &raw const IID_IStream,
                &raw mut stream as *mut *mut ::core::ffi::c_void,
            );
            if ret == S_OK {
                let encoding: *mut ::core::ffi::c_char = xmldoc_encoding(iface);

                ctx = xmlSaveToIO(
                    Some(
                        domdoc_stream_save_writecallback
                            as unsafe extern "C" fn(
                                *mut ::core::ffi::c_void,
                                *const ::core::ffi::c_char,
                                ::core::ffi::c_int,
                            ) -> ::core::ffi::c_int,
                    ),
                    Some(
                        domdoc_stream_save_closecallback
                            as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
                    ),
                    stream as *mut ::core::ffi::c_void,
                    encoding,
                    (XML_SAVE_NO_DECL) as i32,
                );
                free(encoding as *mut ::core::ffi::c_void);

                if ctx.is_null() {
                    IStream_Release(stream);
                    return E_FAIL;
                }
            }
        }
        __vt2 if __vt2 == VT_BSTR
            || __vt2 == (VT_BSTR | VT_BYREF) =>
        {
            let mut encoding: *mut ::core::ffi::c_char;
            /* save with file path */
            let handle: HANDLE = CreateFileW(
                (if (V_VT!(core::ptr::addr_of_mut!(destination)) as i32 & VT_BYREF) != 0 {
                    *V_BSTRREF!(core::ptr::addr_of_mut!(destination))
                } else {
                    V_BSTR!(core::ptr::addr_of_mut!(destination))
                }) as LPCWSTR,
                GENERIC_WRITE as DWORD,
                0 as DWORD,
                core::ptr::null_mut(),
                CREATE_ALWAYS as DWORD,
                FILE_ATTRIBUTE_NORMAL as DWORD,
                core::ptr::null_mut(),
            );
            if handle == INVALID_HANDLE_VALUE {
                WARN!("failed to create file\n");
                return E_FAIL;
            }

            encoding = xmldoc_encoding(iface);

            ctx = xmlSaveToIO(
                Some(
                    domdoc_save_writecallback
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *const ::core::ffi::c_char,
                            ::core::ffi::c_int,
                        ) -> ::core::ffi::c_int,
                ),
                Some(
                    domdoc_save_closecallback
                        as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
                ),
                handle as *mut ::core::ffi::c_void,
                encoding,
                (XML_SAVE_NO_DECL) as i32,
            );
            free(encoding as *mut ::core::ffi::c_void);

            if ctx.is_null() {
                CloseHandle(handle);
                return E_FAIL;
            }
        }
        _ => {
            FIXME!(
                "Unhandled VARIANT: %s\n",
                debugstr_variant(core::ptr::addr_of_mut!(destination))
            );
            return S_FALSE;
        }
    }

    if xmlSaveDoc(ctx, get_doc(This))
        == -(1 as ::core::ffi::c_long)
    {
        ret = S_FALSE;
    }

    /* will release resources through close callback */
    xmlSaveClose(ctx);

    return ret;
}

unsafe extern "system" fn domdoc_get_validateOnParse(
    iface: *mut IXMLDOMDocument3,
    isValidating: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    *isValidating = (*(*This).properties).validating;
    return S_OK;
}

unsafe extern "system" fn domdoc_put_validateOnParse(
    mut iface: *mut IXMLDOMDocument3,
    mut isValidating: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    (*(*This).properties).validating = isValidating;
    return S_OK;
}

unsafe extern "system" fn domdoc_get_resolveExternals(
    iface: *mut IXMLDOMDocument3,
    isResolving: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    *isResolving = (*This).resolving;
    return S_OK;
}

unsafe extern "system" fn domdoc_put_resolveExternals(
    iface: *mut IXMLDOMDocument3,
    isResolving: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%d)\n", This, isResolving as i32);
    (*This).resolving = isResolving;
    return S_OK;
}

unsafe extern "system" fn domdoc_get_preserveWhiteSpace(
    iface: *mut IXMLDOMDocument3,
    isPreserving: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    *isPreserving = (*(*This).properties).preserving;
    return S_OK;
}

unsafe extern "system" fn domdoc_put_preserveWhiteSpace(
    iface: *mut IXMLDOMDocument3,
    isPreserving: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    (*(*This).properties).preserving = isPreserving;
    return S_OK;
}

unsafe extern "system" fn domdoc_put_onreadystatechange(
    iface: *mut IXMLDOMDocument3,
    mut event: VARIANT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return set_doc_event(This, EVENTID_READYSTATECHANGE, core::ptr::addr_of_mut!(event));
}

unsafe extern "system" fn domdoc_put_onDataAvailable(iface: *mut IXMLDOMDocument3, sink: VARIANT) -> HRESULT {
    let mut sink = sink;
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_variant(&raw mut sink));
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoc_put_onTransformNode(
    mut iface: *mut IXMLDOMDocument3,
    mut sink: VARIANT,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_variant(core::ptr::addr_of_mut!(sink)));
    return E_NOTIMPL;
}
unsafe extern "system" fn domdoc_get_namespaces(
    iface: *mut IXMLDOMDocument3,
    collection: *mut *mut IXMLDOMSchemaCollection,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut hr: HRESULT = 0;
    WINE_FIXME!("(%p)->(%p): semi-stub\n", This, collection);
    if collection.is_null() {
        return E_POINTER;
    }
    if (*This).namespaces.is_null() {
        hr = SchemaCache_create(
            (*(*This).properties).version,
            &raw mut (*This).namespaces as *mut *mut ::core::ffi::c_void,
        );
        if hr != S_OK {
            return hr;
        }
        hr = cache_from_doc_ns((*This).namespaces, &raw mut (*This).node);
        if hr != S_OK {
            release_namespaces(This);
        }
    }
    if !(*This).namespaces.is_null() {
        return IXMLDOMSchemaCollection2_QueryInterface(
            (*This).namespaces,
            &raw const IID_IXMLDOMSchemaCollection,
            collection as *mut *mut ::core::ffi::c_void,
        );
    }
    return hr;
}

unsafe extern "system" fn domdoc_get_schemas(
    iface: *mut IXMLDOMDocument3,
    schema: *mut VARIANT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let cur_schema: *mut IXMLDOMSchemaCollection2 = (*(*This).properties).schemaCache;
    let mut hr: HRESULT = S_FALSE;

    (*schema).n1.n2.vt = VT_NULL as VARTYPE;
    /* just to reset pointer part, cause that's what application is expected to use */
    (*schema).n1.n2.n3.pdispVal = core::ptr::null_mut();

    if !cur_schema.is_null() {
        hr = IXMLDOMSchemaCollection2_QueryInterface(
            cur_schema,
            core::ptr::addr_of!(IID_IDispatch),
            core::ptr::addr_of_mut!((*schema).n1.n2.n3.pdispVal) as *mut *mut core::ffi::c_void,
        );
        if hr >= 0 {
            (*schema).n1.n2.vt = VT_DISPATCH as VARTYPE;
        }
    }
    return hr;
}
unsafe extern "system" fn domdoc_putref_schemas(
    iface: *mut IXMLDOMDocument3,
    mut schema: VARIANT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut hr: HRESULT = E_FAIL;
    let mut new_schema: *mut IXMLDOMSchemaCollection2 = core::ptr::null_mut();

    // switch(V_VT(&schema)) dispatch: 1 = VT_UNKNOWN arm, 2 = VT_DISPATCH arm,
    // 3 = VT_EMPTY/VT_NULL arm, 4 = default arm.
    let mut at: u8;
    match (V_VT!(&raw mut schema)) as i32 {
        VT_UNKNOWN => {
            at = 1;
        }
        VT_DISPATCH => {
            at = 2;
        }
        VT_NULL | VT_EMPTY => {
            at = 3;
        }
        _ => {
            WARN!("Can't get schema from vt %x\n", V_VT!(&raw mut schema) as c_uint);
            at = 4;
        }
    }

    loop {
        match at {
            1 => {
                if !V_UNKNOWN!(&raw mut schema).is_null() {
                    hr = IUnknown_QueryInterface(
                        V_UNKNOWN!(&raw mut schema),
                        &raw const IID_IXMLDOMSchemaCollection,
                        &raw mut new_schema as *mut *mut core::ffi::c_void,
                    );
                    break;
                }
                // fallthrough
                at = 2;
                continue;
            }
            2 => {
                if !V_DISPATCH!(&raw mut schema).is_null() {
                    hr = IDispatch_QueryInterface(
                        V_DISPATCH!(&raw mut schema),
                        &raw const IID_IXMLDOMSchemaCollection,
                        &raw mut new_schema as *mut *mut core::ffi::c_void,
                    );
                    break;
                }
                // fallthrough
                at = 3;
                continue;
            }
            3 => {
                hr = S_OK;
                break;
            }
            _ => break,
        }
    }

    if hr >= 0 {
        let old_schema: *mut IXMLDOMSchemaCollection2 = InterlockedExchangePointer(
            &raw mut (*(*This).properties).schemaCache as *mut *mut core::ffi::c_void,
            new_schema as *mut core::ffi::c_void,
        ) as *mut IXMLDOMSchemaCollection2;
        if !old_schema.is_null() {
            IXMLDOMSchemaCollection2_Release(old_schema);
        }
    }

    hr
}

unsafe extern "C" fn is_wellformed(mut doc: xmlDocPtr) -> BOOL {
    return (*doc).properties as BOOL & XML_DOC_WELLFORMED as ::core::ffi::c_int as BOOL;
}

#[no_mangle]
unsafe extern "C" fn domdoc__validate_error_v(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) {
    let mut ap: va_list = *(ap_list as *mut va_list);

    wineXmlCallbackLog(
        b"domdoc_validateNode\0".as_ptr() as *const ::core::ffi::c_char,
        XML_ERR_ERROR,
        msg,
        ap,
    );
}



#[no_mangle]
unsafe extern "C" fn domdoc__validate_warning_v(
    mut ctx: *mut ::core::ffi::c_void,
    mut msg: *const ::core::ffi::c_char,
    ap_list: *mut ::core::ffi::c_void,
) {
    let mut ap: va_list = *(ap_list as *mut va_list);

    wineXmlCallbackLog(
        b"domdoc_validateNode\0" as *const u8 as *const ::core::ffi::c_char,
        XML_ERR_WARNING,
        msg,
        ap,
    );
}



unsafe extern "system" fn domdoc_validateNode(
    iface: *mut IXMLDOMDocument3,
    node: *mut IXMLDOMNode,
    err: *mut *mut IXMLDOMParseError,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut state: LONG = 0;
    let mut err_code: LONG = 0;
    let mut hr: HRESULT = S_OK;
    let mut validated: core::ffi::c_int = 0;

    TRACE!("(%p)->(%p, %p)\n", This, node, err);
    IXMLDOMDocument3_get_readyState(iface, core::ptr::addr_of_mut!(state));
    if (state) as u32 != READYSTATE_COMPLETE {
        if !err.is_null() {
            *err = create_parseError(
                err_code,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                0,
                0,
                0,
            );
        }
        return E_PENDING;
    }

    if node.is_null() {
        if !err.is_null() {
            *err = create_parseError(
                err_code,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                0,
                0,
                0,
            );
        }
        return E_POINTER;
    }

    if (*get_node_obj(node)).node.is_null()
        || (*(*get_node_obj(node)).node).doc != get_doc(This)
    {
        if !err.is_null() {
            *err = create_parseError(
                err_code,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                0,
                0,
                0,
            );
        }
        return E_FAIL;
    }

    if is_wellformed(get_doc(This)) == 0 {
        ERR!("doc not well-formed\n");
        if !err.is_null() {
            *err = create_parseError(
                (E_XML_NOTWF) as LONG,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                0,
                0,
                0,
            );
        }
        return S_FALSE;
    }

    /* DTD validation */
    if !(*get_doc(This)).intSubset.is_null()
        || !(*get_doc(This)).extSubset.is_null()
    {
        let vctx: xmlValidCtxtPtr = xmlNewValidCtxt();
        (*vctx).error = Some(domdoc__validate_error);
        (*vctx).warning = Some(domdoc__validate_warning);
        validated += 1;

        if (if node == iface as *mut IXMLDOMNode {
            xmlValidateDocument(vctx, get_doc(This))
        } else {
            xmlValidateElement(
                vctx,
                get_doc(This),
                (*get_node_obj(node)).node,
            )
        }) == 0
        {
            /* TODO: get a real error code here */
            TRACE!("DTD validation failed\n");
            err_code = (E_XML_INVALID) as i32;
            hr = S_FALSE;
        }
        xmlFreeValidCtxt(vctx);
    }

    /* Schema validation */
    if hr == S_OK && !(*(*This).properties).schemaCache.is_null() {
        hr = SchemaCache_validate_tree(
            (*(*This).properties).schemaCache,
            (*get_node_obj(node)).node,
        );
        if hr >= 0 {
            validated += 1;
            /* TODO: get a real error code here */
            if hr == S_OK {
                TRACE!("schema validation succeeded\n");
            } else {
                ERR!("schema validation failed\n");
                err_code = (E_XML_INVALID) as i32;
            }
        } else {
            /* not really OK, just didn't find a schema for the ns */
            hr = S_OK;
        }
    }

    if validated == 0 {
        ERR!("no DTD or schema found\n");
        err_code = (E_XML_NODTD) as i32;
        hr = S_FALSE;
    }

    if !err.is_null() {
        *err = create_parseError(
            err_code,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
            0,
            0,
        );
    }

    return hr;
}

unsafe extern "system" fn domdoc_validate(
    iface: *mut IXMLDOMDocument3,
    err: *mut *mut IXMLDOMParseError,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return IXMLDOMDocument3_validateNode(iface, iface as *mut IXMLDOMNode, err);
}

unsafe extern "system" fn domdoc_setProperty(
    iface: *mut IXMLDOMDocument3,
    p: BSTR,
    mut value: VARIANT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    DPRINT1!(
        "(%p)->(%s %s)\n",
        This,
        debugstr_w(p as *const WCHAR),
        debugstr_variant(core::ptr::addr_of_mut!(value))
    );

    if lstrcmpiW(
        p as LPCWSTR,
        core::ptr::addr_of!(PropertySelectionLanguageW) as LPCWSTR,
    ) == (0 as i32)
    {
        let mut varStr: VARIANT = core::mem::zeroed();
        let mut hr: HRESULT = 0;
        let mut bstr: BSTR = core::ptr::null_mut();

        varStr.n1.n2.vt = VT_EMPTY as VARTYPE;
        if value.n1.n2.vt as i32 != (VT_BSTR as i32) {
            hr = VariantChangeType(
                core::ptr::addr_of_mut!(varStr),
                core::ptr::addr_of_mut!(value),
                0 as USHORT,
                VT_BSTR as VARTYPE,
            );
            if hr < (0 as HRESULT) {
                return hr;
            }
            bstr = varStr.n1.n2.n3.bstrVal;
        } else {
            bstr = value.n1.n2.n3.bstrVal;
        }

        hr = S_OK as HRESULT;
        if lstrcmpiW(
            bstr as LPCWSTR,
            core::ptr::addr_of!(PropValueXPathW) as LPCWSTR,
        ) == (0 as i32)
        {
            (*(*This).properties).XPath = TRUE as BOOL;
        } else if lstrcmpiW(
            bstr as LPCWSTR,
            core::ptr::addr_of!(PropValueXSLPatternW) as LPCWSTR,
        ) == (0 as i32)
        {
            (*(*This).properties).XPath = FALSE as BOOL;
        } else {
            hr = E_FAIL as HRESULT;
        }

        VariantClear(core::ptr::addr_of_mut!(varStr));
        return hr;
    } else if lstrcmpiW(
        p as LPCWSTR,
        core::ptr::addr_of!(PropertySelectionNamespacesW) as LPCWSTR,
    ) == (0 as i32)
    {
        let mut nsStr: *mut xmlChar = (*(*This).properties).selectNsStr as *mut xmlChar;
        let mut pNsList: *mut list = core::ptr::null_mut();
        let mut varStr: VARIANT = core::mem::zeroed();
        let mut hr: HRESULT = 0;
        let mut bstr: BSTR = core::ptr::null_mut();

        varStr.n1.n2.vt = VT_EMPTY as VARTYPE;
        if value.n1.n2.vt as i32 != (VT_BSTR as i32) {
            hr = VariantChangeType(
                core::ptr::addr_of_mut!(varStr),
                core::ptr::addr_of_mut!(value),
                0 as USHORT,
                VT_BSTR as VARTYPE,
            );
            if hr < (0 as HRESULT) {
                return hr;
            }
            bstr = varStr.n1.n2.n3.bstrVal;
        } else {
            bstr = value.n1.n2.n3.bstrVal;
        }

        hr = S_OK as HRESULT;

        pNsList = core::ptr::addr_of_mut!((*(*This).properties).selectNsList);
        clear_selectNsList(pNsList);
        free(nsStr as *mut core::ffi::c_void);
        nsStr = xmlchar_from_wchar(bstr as *const WCHAR);

        TRACE!(
            "property value: \"%s\"\n",
            debugstr_w(bstr as *const WCHAR)
        );

        (*(*This).properties).selectNsStr = nsStr;
        (*(*This).properties).selectNsStr_len = xmlStrlen(nsStr) as LONG;
        if !bstr.is_null() && *bstr as i32 != 0 {
            let mut pTokBegin: *mut xmlChar = core::ptr::null_mut();
            let mut pTokEnd: *mut xmlChar = core::ptr::null_mut();
            let mut pTokInner: *mut xmlChar = core::ptr::null_mut();
            let mut ns_entry: *mut select_ns_entry = core::ptr::null_mut();
            let mut ctx: xmlXPathContextPtr = core::ptr::null_mut();

            ctx = xmlXPathNewContext((*(*This).node.node).doc as xmlDocPtr);
            pTokBegin = nsStr;

            /* skip leading spaces */
            while *pTokBegin as i32 == ' ' as i32
                || *pTokBegin as i32 == '\n' as i32
                || *pTokBegin as i32 == '\t' as i32
                || *pTokBegin as i32 == '\r' as i32
            {
                pTokBegin = pTokBegin.offset(1);
            }

            'tok: while *pTokBegin != 0 {
                'iter: {
                    if !ns_entry.is_null() {
                        memset(
                            ns_entry as *mut core::ffi::c_void,
                            0 as i32,
                            core::mem::size_of::<select_ns_entry>() as size_t,
                        );
                    } else {
                        ns_entry = calloc(
                            (1 as size_t) as _,
                            (core::mem::size_of::<select_ns_entry>() as size_t) as _,
                        ) as *mut select_ns_entry;
                    }

                    while *pTokBegin as i32 == ' ' as i32 {
                        pTokBegin = pTokBegin.offset(1);
                    }
                    pTokEnd = pTokBegin;
                    while *pTokEnd as i32 != ' ' as i32
                        && *pTokEnd as i32 != (0 as i32)
                    {
                        pTokEnd = pTokEnd.offset(1);
                    }

                    /* so it failed to advance which means we've got some trailing spaces */
                    if pTokEnd == pTokBegin {
                        break 'tok;
                    }

                    if xmlStrncmp(
                        pTokBegin,
                        b"xmlns\0".as_ptr() as *const xmlChar,
                        5 as i32,
                    ) != (0 as i32)
                    {
                        hr = E_FAIL as HRESULT;
                        WARN!(
                            "Syntax error in xmlns string: %s\n\tat token: %s\n",
                            debugstr_w(bstr as *const WCHAR),
                            debugstr_an(
                                pTokBegin as *const i8,
                                pTokEnd.offset_from(pTokBegin) as i32
                            )
                        );
                        break 'iter;
                    }

                    pTokBegin = pTokBegin.offset(5 as isize);
                    if *pTokBegin as i32 == '=' as i32 {
                        /*valid for XSLPattern?*/
                        FIXME!("Setting default xmlns not supported - skipping.\n");
                        break 'iter;
                    } else if *pTokBegin as i32 == ':' as i32 {
                        pTokBegin = pTokBegin.offset(1);
                        (*ns_entry).prefix = pTokBegin;
                        pTokInner = pTokBegin;
                        while pTokInner != pTokEnd && *pTokInner as i32 != '=' as i32 {
                            pTokInner = pTokInner.offset(1);
                        }

                        if pTokInner == pTokEnd {
                            hr = E_FAIL as HRESULT;
                            WARN!(
                                "Syntax error in xmlns string: %s\n\tat token: %s\n",
                                debugstr_w(bstr as *const WCHAR),
                                debugstr_an(
                                    pTokBegin as *const i8,
                                    pTokEnd.offset_from(pTokBegin) as i32
                                )
                            );
                            break 'iter;
                        }

                        (*ns_entry).prefix_end = *pTokInner;
                        *pTokInner = 0 as xmlChar;
                        pTokInner = pTokInner.offset(1);

                        if (pTokEnd.offset_from(pTokInner) as i64) > (1 as i64)
                            && ((*pTokInner as i32 == '\'' as i32
                                && *pTokEnd.offset(-(1 as isize)) as i32
                                    == '\'' as i32)
                                || (*pTokInner as i32 == '"' as i32
                                    && *pTokEnd.offset(-(1 as isize)) as i32
                                        == '"' as i32))
                        {
                            pTokInner = pTokInner.offset(1);
                            (*ns_entry).href = pTokInner;
                            (*ns_entry).href_end = *pTokEnd.offset(-(1 as isize));
                            *pTokEnd.offset(-(1 as isize)) =
                                0 as xmlChar;
                            list_add_tail(pNsList, core::ptr::addr_of_mut!((*ns_entry).entry));
                            /*let libxml figure out if they're valid from here ;)*/
                            if xmlXPathRegisterNs(
                                ctx,
                                (*ns_entry).prefix,
                                (*ns_entry).href,
                            ) != (0 as i32)
                            {
                                hr = E_FAIL as HRESULT;
                            }
                            ns_entry = core::ptr::null_mut();
                            break 'iter;
                        } else {
                            WARN!(
                                "Syntax error in xmlns string: %s\n\tat token: %s\n",
                                debugstr_w(bstr as *const WCHAR),
                                debugstr_an(
                                    pTokInner as *const i8,
                                    pTokEnd.offset_from(pTokInner) as i32
                                )
                            );
                            list_add_tail(pNsList, core::ptr::addr_of_mut!((*ns_entry).entry));

                            ns_entry = core::ptr::null_mut();
                            hr = E_FAIL as HRESULT;
                            break 'iter;
                        }
                    } else {
                        hr = E_FAIL as HRESULT;
                        break 'iter;
                    }
                }
                pTokBegin = pTokEnd;
            }
            free(ns_entry as *mut core::ffi::c_void);
            xmlXPathFreeContext(ctx);
        }

        VariantClear(core::ptr::addr_of_mut!(varStr));
        return hr;
    } else if lstrcmpiW(
        p as LPCWSTR,
        core::ptr::addr_of!(PropertyValidateOnParse) as LPCWSTR,
    ) == (0 as i32)
    {
        if ((*(*This).properties).version as u32) < (MSXML4 as u32) {
            return E_FAIL as HRESULT;
        } else {
            (*(*This).properties).validating = value.n1.n2.n3.boolVal;
            return S_OK as HRESULT;
        }
    } else if lstrcmpiW(
        p as LPCWSTR,
        core::ptr::addr_of!(PropertyProhibitDTDW) as LPCWSTR,
    ) == (0 as i32)
        || lstrcmpiW(
            p as LPCWSTR,
            core::ptr::addr_of!(PropertyNewParserW) as LPCWSTR,
        ) == (0 as i32)
        || lstrcmpiW(
            p as LPCWSTR,
            core::ptr::addr_of!(PropertyResolveExternalsW) as LPCWSTR,
        ) == (0 as i32)
        || lstrcmpiW(
            p as LPCWSTR,
            core::ptr::addr_of!(PropertyAllowXsltScriptW) as LPCWSTR,
        ) == (0 as i32)
        || lstrcmpiW(
            p as LPCWSTR,
            core::ptr::addr_of!(PropertyNormalizeAttributeValuesW) as LPCWSTR,
        ) == (0 as i32)
        || lstrcmpiW(
            p as LPCWSTR,
            core::ptr::addr_of!(PropertyAllowDocumentFunctionW) as LPCWSTR,
        ) == (0 as i32)
        || lstrcmpiW(
            p as LPCWSTR,
            core::ptr::addr_of!(PropertyMaxElementDepth) as LPCWSTR,
        ) == (0 as i32)
    {
        /* Ignore */
        FIXME!(
            "Ignoring property %s, value %s\n",
            debugstr_w(p as *const WCHAR),
            debugstr_variant(core::ptr::addr_of_mut!(value))
        );
        return S_OK as HRESULT;
    }

    FIXME!(
        "Unknown property %s\n",
        debugstr_w(p as *const WCHAR)
    );
    return E_FAIL as HRESULT;
}

unsafe extern "system" fn domdoc_getProperty(
    iface: *mut IXMLDOMDocument3,
    p: BSTR,
    var: *mut VARIANT,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));

    if var.is_null() {
        return E_INVALIDARG;
    }

    if lstrcmpiW(p as LPCWSTR, &raw const PropertySelectionLanguageW as LPCWSTR)
        == 0
    {
        (*var).n1.n2.vt = VT_BSTR as VARTYPE;
        (*var).n1.n2.n3.bstrVal = if (*(*This).properties).XPath != 0 {
            SysAllocString(&raw const PropValueXPathW as *const OLECHAR)
        } else {
            SysAllocString(&raw const PropValueXSLPatternW as *const OLECHAR)
        };
        return if !(*var).n1.n2.n3.bstrVal.is_null() {
            S_OK
        } else {
            E_OUTOFMEMORY
        };
    } else if lstrcmpiW(p as LPCWSTR, &raw const PropertySelectionNamespacesW as LPCWSTR)
        == 0
    {
        let mut lenA: i32 = 0;
        let mut lenW: i32 = 0;
        let mut rebuiltStr: BSTR = core::ptr::null_mut::<OLECHAR>();
        let mut cur: BSTR = core::ptr::null_mut::<OLECHAR>();
        let mut nsStr: *const xmlChar = core::ptr::null::<xmlChar>();
        let mut pNsList: *mut list = core::ptr::null_mut::<list>();
        let mut pNsEntry: *mut select_ns_entry = core::ptr::null_mut::<select_ns_entry>();

        (*var).n1.n2.vt = VT_BSTR as VARTYPE;
        nsStr = (*(*This).properties).selectNsStr;
        pNsList = &raw mut (*(*This).properties).selectNsList;
        lenA = (*(*This).properties).selectNsStr_len as i32;
        lenW = MultiByteToWideChar(
            CP_UTF8 as UINT,
            0 as DWORD,
            nsStr as LPCSTR,
            lenA + 1,
            core::ptr::null_mut::<WCHAR>(),
            0,
        );
        rebuiltStr = malloc(
            (lenW as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as BSTR;
        MultiByteToWideChar(
            CP_UTF8 as UINT,
            0 as DWORD,
            nsStr as LPCSTR,
            lenA + 1,
            rebuiltStr as LPWSTR,
            lenW,
        );
        cur = rebuiltStr;
        /* this is fine because all of the chars that end tokens are ASCII*/
        pNsEntry = ((*pNsList).next as *mut i8).offset(
            -(core::mem::offset_of!(select_ns_entry, entry) as usize as isize),
        ) as *mut select_ns_entry;
        while &raw mut (*pNsEntry).entry != pNsList {
            while *cur != 0 {
                cur = cur.offset(1);
            }
            if (*pNsEntry).prefix_end != 0 {
                *cur = (*pNsEntry).prefix_end as OLECHAR;
                while *cur != 0 {
                    cur = cur.offset(1);
                }
            }
            if (*pNsEntry).href_end != 0 {
                *cur = (*pNsEntry).href_end as OLECHAR;
            }
            pNsEntry = ((*pNsEntry).entry.next as *mut i8).offset(
                -(core::mem::offset_of!(select_ns_entry, entry) as usize as isize),
            ) as *mut select_ns_entry;
        }
        (*var).n1.n2.n3.bstrVal = SysAllocString(rebuiltStr as *const OLECHAR);
        free(rebuiltStr as *mut core::ffi::c_void);
        return S_OK;
    } else if lstrcmpiW(p as LPCWSTR, &raw const PropertyValidateOnParse as LPCWSTR)
        == 0
    {
        if ((*(*This).properties).version as u32) < (MSXML4 as u32) {
            return E_FAIL;
        } else {
            (*var).n1.n2.vt = VT_BOOL as VARTYPE;
            (*var).n1.n2.n3.boolVal = (*(*This).properties).validating;
            return S_OK;
        }
    }

    WINE_FIXME!("Unknown property %s\n", debugstr_w(p as *const WCHAR));

    return E_FAIL;
}

unsafe extern "system" fn domdoc_importNode(
    iface: *mut IXMLDOMDocument3,
    node: *mut IXMLDOMNode,
    deep: VARIANT_BOOL,
    clone: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    WINE_FIXME!("(%p)->(%p %d %p): stub\n", This, node, deep as i32, clone);
    return E_NOTIMPL;
}

unsafe extern "system" fn ConnectionPointContainer_QueryInterface(iface: *mut IConnectionPointContainer, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IConnectionPointContainer(iface);
    return IXMLDOMDocument3_QueryInterface(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface), riid, ppv);
}

unsafe extern "system" fn ConnectionPointContainer_AddRef(iface: *mut IConnectionPointContainer) -> ULONG {
    let mut This: *mut domdoc = impl_from_IConnectionPointContainer(iface);
    return IXMLDOMDocument3_AddRef(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface));
}

unsafe extern "system" fn ConnectionPointContainer_Release(iface: *mut IConnectionPointContainer) -> ULONG {
    let mut This: *mut domdoc = impl_from_IConnectionPointContainer(iface);
    return IXMLDOMDocument3_Release(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface));
}

unsafe extern "system" fn ConnectionPointContainer_EnumConnectionPoints(
    iface: *mut IConnectionPointContainer,
    ppEnum: *mut *mut IEnumConnectionPoints,
) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IConnectionPointContainer(iface);
    FIXME!("(%p)->(%p): stub\n", This, ppEnum);
    return E_NOTIMPL;
}

unsafe extern "system" fn ConnectionPointContainer_FindConnectionPoint(
    iface: *mut IConnectionPointContainer,
    riid: REFIID,
    cp: *mut *mut IConnectionPoint,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IConnectionPointContainer(iface);
    let mut iter: *mut ConnectionPoint;

    *cp = core::ptr::null_mut();

    iter = (*This).cp_list;
    while !iter.is_null() {
        if IsEqualGUID!((*iter).iid, riid) != false {
            *cp = core::ptr::addr_of_mut!((*iter).IConnectionPoint_iface);
        }
        iter = (*iter).next;
    }

    if !(*cp).is_null() {
        IConnectionPoint_AddRef(*cp);
        return S_OK;
    }

    return CONNECT_E_NOCONNECTION;
}

unsafe extern "system" fn ConnectionPoint_QueryInterface(
    iface: *mut IConnectionPoint,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false
        || IsEqualGUID!(core::ptr::addr_of!(IID_IConnectionPoint), riid) != false
    {
        *ppv = iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IConnectionPoint_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s\n", debugstr_guid(riid));
    return E_NOINTERFACE;
}

unsafe extern "system" fn ConnectionPoint_AddRef(iface: *mut IConnectionPoint) -> ULONG {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    return IConnectionPointContainer_AddRef((*This).container);
}

unsafe extern "system" fn ConnectionPoint_Release(iface: *mut IConnectionPoint) -> ULONG {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    return IConnectionPointContainer_Release((*This).container);
}

unsafe extern "system" fn ConnectionPoint_GetConnectionInterface(mut iface: *mut IConnectionPoint, mut iid: *mut IID) -> HRESULT {
    let mut This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    if iid.is_null() {
        return E_POINTER;
    }
    *iid = *(*This).iid;
    return S_OK;
}
unsafe extern "system" fn ConnectionPoint_GetConnectionPointContainer(iface: *mut IConnectionPoint, container: *mut *mut IConnectionPointContainer) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);

    if container.is_null() {
        return E_POINTER;
    }

    *container = (*This).container;
    IConnectionPointContainer_AddRef(*container);
    return S_OK;
}

unsafe extern "system" fn ConnectionPoint_Advise(iface: *mut IConnectionPoint, unk_sink: *mut IUnknown, cookie: *mut DWORD) -> HRESULT {
    let mut This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    let mut sink: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: DWORD;

    hr = IUnknown_QueryInterface(unk_sink, (*This).iid, core::ptr::addr_of_mut!(sink) as *mut *mut core::ffi::c_void);
    if hr < 0 && IsEqualGUID!(core::ptr::addr_of!(IID_IPropertyNotifySink), (*This).iid) == false {
        hr = IUnknown_QueryInterface(unk_sink, core::ptr::addr_of!(IID_IDispatch), core::ptr::addr_of_mut!(sink) as *mut *mut core::ffi::c_void);
    }
    if hr < 0 {
        return CONNECT_E_CANNOTCONNECT;
    }

    if !(*This).sinks.is_null() {
        i = 0;
        while i < (*This).sinks_size {
            if (*(*This).sinks.offset(i as isize)).unk.is_null() {
                break;
            }
            i = i.wrapping_add(1);
        }

        if i == (*This).sinks_size {
            (*This).sinks_size = (*This).sinks_size.wrapping_add(1);
            (*This).sinks = realloc(
                (*This).sinks as *mut core::ffi::c_void,
                ((*This).sinks_size as usize).wrapping_mul(core::mem::size_of::<ConnectionPoint_sinks>()),
            ) as *mut ConnectionPoint_sinks;
        }
    } else {
        (*This).sinks = malloc(core::mem::size_of::<ConnectionPoint_sinks>()) as *mut ConnectionPoint_sinks;
        (*This).sinks_size = 1;
        i = 0;
    }

    (*(*This).sinks.offset(i as isize)).unk = sink;
    if !cookie.is_null() {
        *cookie = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "system" fn ConnectionPoint_Unadvise(iface: *mut IConnectionPoint, cookie: DWORD) -> HRESULT {
    let This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);

    if cookie == 0 || cookie > (*This).sinks_size || (*(*This).sinks.offset(cookie.wrapping_sub(1) as isize)).unk.is_null() {
        return CONNECT_E_NOCONNECTION;
    }

    IUnknown_Release((*(*This).sinks.offset(cookie.wrapping_sub(1) as isize)).unk);
    (*(*This).sinks.offset(cookie.wrapping_sub(1) as isize)).unk = core::ptr::null_mut();

    return S_OK;
}

unsafe extern "system" fn ConnectionPoint_EnumConnections(
    mut iface: *mut IConnectionPoint,
    mut ppEnum: *mut *mut IEnumConnections,
) -> HRESULT {
    let mut This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "C" fn ConnectionPoint_Init(cp: *mut ConnectionPoint, doc: *mut domdoc, riid: REFIID) {
    (*cp).IConnectionPoint_iface.lpVtbl = core::ptr::addr_of!(ConnectionPointVtbl) as _;
    (*cp).doc = doc;
    (*cp).iid = riid;
    (*cp).sinks = core::ptr::null_mut();
    (*cp).sinks_size = 0;

    (*cp).next = (*doc).cp_list;
    (*doc).cp_list = cp;

    (*cp).container = core::ptr::addr_of_mut!((*doc).IConnectionPointContainer_iface) as _;
}

unsafe extern "system" fn domdoc_ObjectWithSite_QueryInterface(iface: *mut IObjectWithSite, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let This: *mut domdoc = impl_from_IObjectWithSite(iface);
    return IXMLDOMDocument3_QueryInterface(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface), riid, ppvObject);
}

unsafe extern "system" fn domdoc_ObjectWithSite_AddRef(iface: *mut IObjectWithSite) -> ULONG {
    let mut This: *mut domdoc = impl_from_IObjectWithSite(iface);
    return IXMLDOMDocument3_AddRef(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface));
}

unsafe extern "system" fn domdoc_ObjectWithSite_Release(iface: *mut IObjectWithSite) -> ULONG {
    let This: *mut domdoc = impl_from_IObjectWithSite(iface);
    return IXMLDOMDocument3_Release(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface));
}
unsafe extern "system" fn domdoc_ObjectWithSite_GetSite(iface: *mut IObjectWithSite, iid: *const IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut domdoc = impl_from_IObjectWithSite(iface);

    if (*This).site.is_null() {
        return E_FAIL;
    }

    return IUnknown_QueryInterface((*This).site, iid, ppvSite);
}

unsafe extern "system" fn domdoc_ObjectWithSite_SetSite(iface: *mut IObjectWithSite, punk: *mut IUnknown) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IObjectWithSite(iface);

    if punk.is_null() {
        if !(*This).site.is_null() {
            IUnknown_Release((*This).site);
            (*This).site = core::ptr::null_mut();
        }

        if !(*This).base_uri.is_null() {
            IUri_Release((*This).base_uri);
            (*This).base_uri = core::ptr::null_mut();
        }

        return S_OK;
    }

    IUnknown_AddRef(punk);

    if !(*This).site.is_null() {
        IUnknown_Release((*This).site);
    }

    (*This).site = punk;
    (*This).base_uri = get_base_uri((*This).site);

    return S_OK;
}

unsafe extern "system" fn domdoc_Safety_QueryInterface(iface: *mut IObjectSafety, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut domdoc = impl_from_IObjectSafety(iface);
    return IXMLDOMDocument3_QueryInterface(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface), riid, ppv);
}
unsafe extern "system" fn domdoc_Safety_AddRef(iface: *mut IObjectSafety) -> ULONG {
    let mut This: *mut domdoc = impl_from_IObjectSafety(iface);
    return IXMLDOMDocument3_AddRef(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface));
}

unsafe extern "system" fn domdoc_Safety_Release(iface: *mut IObjectSafety) -> ULONG {
    let This: *mut domdoc = impl_from_IObjectSafety(iface);
    return IXMLDOMDocument3_Release(core::ptr::addr_of_mut!((*This).IXMLDOMDocument3_iface));
}

// domdoc.c: #define SAFETY_SUPPORTED_OPTIONS (..UNTRUSTED_CALLER|..UNTRUSTED_DATA|..USES_SECURITY_MANAGER)
const SAFETY_SUPPORTED_OPTIONS: DWORD = (INTERFACESAFE_FOR_UNTRUSTED_CALLER | INTERFACESAFE_FOR_UNTRUSTED_DATA | INTERFACE_USES_SECURITY_MANAGER) as DWORD;

unsafe extern "system" fn domdoc_Safety_GetInterfaceSafetyOptions(
    iface: *mut IObjectSafety,
    riid: REFIID,
    supported: *mut DWORD,
    enabled: *mut DWORD,
) -> HRESULT {
    let This: *mut domdoc = impl_from_IObjectSafety(iface);

    if supported.is_null() || enabled.is_null() {
        return E_POINTER as HRESULT;
    }

    *supported = SAFETY_SUPPORTED_OPTIONS as DWORD;
    *enabled = (*This).safeopt;

    return S_OK as HRESULT;
}
unsafe extern "system" fn domdoc_Safety_SetInterfaceSafetyOptions(iface: *mut IObjectSafety, riid: *const IID, mask: DWORD, enabled: DWORD) -> HRESULT {
    let doc: *mut domdoc = impl_from_IObjectSafety(iface);

    if (mask & !(SAFETY_SUPPORTED_OPTIONS as DWORD)) != (0 as DWORD) {
        return E_FAIL;
    }

    (*doc).safeopt = ((*doc).safeopt & !mask) | (mask & enabled);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_domdoc_from_xmldoc(mut xmldoc: xmlDocPtr, mut document: *mut *mut IXMLDOMDocument3) -> HRESULT {
    let mut doc: *mut domdoc = ::core::ptr::null_mut::<domdoc>();
    doc = malloc(::core::mem::size_of::<domdoc>() as size_t) as *mut domdoc;
    if doc.is_null() {
        return E_OUTOFMEMORY;
    }
    (*doc).IXMLDOMDocument3_iface.lpVtbl =
        &raw const XMLDOMDocument3Vtbl as *const IXMLDOMDocument3Vtbl;
    (*doc).IPersistStreamInit_iface.lpVtbl = &raw const xmldoc_IPersistStreamInit_VTable;
    (*doc).IObjectWithSite_iface.lpVtbl = &raw const domdocObjectSite;
    (*doc).IObjectSafety_iface.lpVtbl = &raw const domdocObjectSafetyVtbl;
    (*doc).IConnectionPointContainer_iface.lpVtbl =
        &raw const ConnectionPointContainerVtbl as *const IConnectionPointContainerVtbl;
    (*doc).ref_ = 1;
    (*doc).async_ = VARIANT_TRUE;
    (*doc).resolving = 0;
    (*doc).properties = properties_add_ref(properties_from_xmlDocPtr(xmldoc));
    (*doc).error = S_OK;
    (*doc).site = ::core::ptr::null_mut::<IUnknown>();
    (*doc).base_uri = ::core::ptr::null_mut::<IUri>();
    (*doc).safeopt = 0;
    (*doc).cp_list = ::core::ptr::null_mut::<ConnectionPoint>();
    (*doc).namespaces = ::core::ptr::null_mut::<IXMLDOMSchemaCollection2>();
    memset(
        &raw mut (*doc).events as *mut *mut IDispatch as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut IDispatch; 3]>() as size_t,
    );
    ConnectionPoint_Init(
        &raw mut (*doc).cp_dispatch,
        doc as *mut domdoc,
        &raw const IID_IDispatch,
    );
    ConnectionPoint_Init(
        &raw mut (*doc).cp_propnotif,
        doc as *mut domdoc,
        &raw const IID_IPropertyNotifySink,
    );
    ConnectionPoint_Init(
        &raw mut (*doc).cp_domdocevents,
        doc as *mut domdoc,
        &raw const DIID_XMLDOMDocumentEvents,
    );
    init_xmlnode(
        &raw mut (*doc).node,
        xmldoc as xmlNodePtr,
        &raw mut (*doc).IXMLDOMDocument3_iface as *mut IXMLDOMNode,
        &raw mut domdoc_dispex,
    );
    *document = &raw mut (*doc).IXMLDOMDocument3_iface;
    WINE_TRACE!("returning iface %p\n", *document);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn dom_document_create(mut version: MSXML_VERSION, mut ppObj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut xmldoc: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%d, %p)\n", version as ::core::ffi::c_uint, ppObj);
    xmldoc = xmlNewDoc(::core::ptr::null::<xmlChar>());
    if xmldoc.is_null() {
        return E_OUTOFMEMORY;
    }
    xmldoc_init(xmldoc, version);
    hr = get_domdoc_from_xmldoc(xmldoc, ppObj as *mut *mut IXMLDOMDocument3);
    if hr < 0 {
        properties_release(properties_from_xmlDocPtr(xmldoc));
        free((*xmldoc)._private);
        xmlFreeDoc(xmldoc);
        return hr;
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_domdoc(mut document: xmlNodePtr) -> *mut IUnknown {
    let mut obj: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT = 0;
    hr = get_domdoc_from_xmldoc(
        document as xmlDocPtr,
        core::ptr::addr_of_mut!(obj) as *mut *mut IXMLDOMDocument3,
    );
    if hr < 0 {
        return core::ptr::null_mut::<IUnknown>();
    }
    return obj;
}

// COM vtable tables — generated from domdoc.c by vtbl_gen.py
/// domdoc.c:902 `static const IPersistStreamInitVtbl xmldoc_IPersistStreamInit_VTable`  (slot order: com-sys/bindgen_i386.rs)
pub static xmldoc_IPersistStreamInit_VTable: IPersistStreamInitVtbl = IPersistStreamInitVtbl {
    QueryInterface: Some(PersistStreamInit_QueryInterface),
    AddRef: Some(PersistStreamInit_AddRef),
    Release: Some(PersistStreamInit_Release),
    GetClassID: Some(PersistStreamInit_GetClassID),
    IsDirty: Some(PersistStreamInit_IsDirty),
    Load: Some(PersistStreamInit_Load),
    Save: Some(PersistStreamInit_Save),
    GetSizeMax: Some(PersistStreamInit_GetSizeMax),
    InitNew: Some(PersistStreamInit_InitNew),
};

/// domdoc.c:3298 `static const IXMLDOMDocument3Vtbl XMLDOMDocument3Vtbl`  (slot order: rust:types_amd64.rs)
pub static XMLDOMDocument3Vtbl: IXMLDOMDocument3Vtbl = IXMLDOMDocument3Vtbl {
    QueryInterface: Some(domdoc_QueryInterface),
    AddRef: Some(domdoc_AddRef),
    Release: Some(domdoc_Release),
    GetTypeInfoCount: Some(domdoc_GetTypeInfoCount),
    GetTypeInfo: Some(domdoc_GetTypeInfo),
    GetIDsOfNames: Some(domdoc_GetIDsOfNames),
    Invoke: Some(domdoc_Invoke),
    get_nodeName: Some(domdoc_get_nodeName),
    get_nodeValue: Some(domdoc_get_nodeValue),
    put_nodeValue: Some(domdoc_put_nodeValue),
    get_nodeType: Some(domdoc_get_nodeType),
    get_parentNode: Some(domdoc_get_parentNode),
    get_childNodes: Some(domdoc_get_childNodes),
    get_firstChild: Some(domdoc_get_firstChild),
    get_lastChild: Some(domdoc_get_lastChild),
    get_previousSibling: Some(domdoc_get_previousSibling),
    get_nextSibling: Some(domdoc_get_nextSibling),
    get_attributes: Some(domdoc_get_attributes),
    insertBefore: Some(domdoc_insertBefore),
    replaceChild: Some(domdoc_replaceChild),
    removeChild: Some(domdoc_removeChild),
    appendChild: Some(domdoc_appendChild),
    hasChildNodes: Some(domdoc_hasChildNodes),
    get_ownerDocument: Some(domdoc_get_ownerDocument),
    cloneNode: Some(domdoc_cloneNode),
    get_nodeTypeString: Some(domdoc_get_nodeTypeString),
    get_text: Some(domdoc_get_text),
    put_text: Some(domdoc_put_text),
    get_specified: Some(domdoc_get_specified),
    get_definition: Some(domdoc_get_definition),
    get_nodeTypedValue: Some(domdoc_get_nodeTypedValue),
    put_nodeTypedValue: Some(domdoc_put_nodeTypedValue),
    get_dataType: Some(domdoc_get_dataType),
    put_dataType: Some(domdoc_put_dataType),
    get_xml: Some(domdoc_get_xml),
    transformNode: Some(domdoc_transformNode),
    selectNodes: Some(domdoc_selectNodes),
    selectSingleNode: Some(domdoc_selectSingleNode),
    get_parsed: Some(domdoc_get_parsed),
    get_namespaceURI: Some(domdoc_get_namespaceURI),
    get_prefix: Some(domdoc_get_prefix),
    get_baseName: Some(domdoc_get_baseName),
    transformNodeToObject: Some(domdoc_transformNodeToObject),
    get_doctype: Some(domdoc_get_doctype),
    get_implementation: Some(domdoc_get_implementation),
    get_documentElement: Some(domdoc_get_documentElement),
    putref_documentElement: Some(domdoc_put_documentElement),
    createElement: Some(domdoc_createElement),
    createDocumentFragment: Some(domdoc_createDocumentFragment),
    createTextNode: Some(domdoc_createTextNode),
    createComment: Some(domdoc_createComment),
    createCDATASection: Some(domdoc_createCDATASection),
    createProcessingInstruction: Some(domdoc_createProcessingInstruction),
    createAttribute: Some(domdoc_createAttribute),
    createEntityReference: Some(domdoc_createEntityReference),
    getElementsByTagName: Some(domdoc_getElementsByTagName),
    createNode: Some(domdoc_createNode),
    nodeFromID: Some(domdoc_nodeFromID),
    load: Some(domdoc_load),
    get_readyState: Some(domdoc_get_readyState),
    get_parseError: Some(domdoc_get_parseError),
    get_url: Some(domdoc_get_url),
    get_async: Some(domdoc_get_async),
    put_async: Some(domdoc_put_async),
    abort: Some(domdoc_abort),
    loadXML: Some(domdoc_loadXML),
    save: Some(domdoc_save),
    get_validateOnParse: Some(domdoc_get_validateOnParse),
    put_validateOnParse: Some(domdoc_put_validateOnParse),
    get_resolveExternals: Some(domdoc_get_resolveExternals),
    put_resolveExternals: Some(domdoc_put_resolveExternals),
    get_preserveWhiteSpace: Some(domdoc_get_preserveWhiteSpace),
    put_preserveWhiteSpace: Some(domdoc_put_preserveWhiteSpace),
    put_onreadystatechange: Some(domdoc_put_onreadystatechange),
    put_ondataavailable: Some(domdoc_put_onDataAvailable),
    put_ontransformnode: Some(domdoc_put_onTransformNode),
    get_namespaces: Some(domdoc_get_namespaces),
    get_schemas: Some(domdoc_get_schemas),
    putref_schemas: Some(domdoc_putref_schemas),
    validate: Some(domdoc_validate),
    setProperty: Some(domdoc_setProperty),
    getProperty: Some(domdoc_getProperty),
    validateNode: Some(domdoc_validateNode),
    importNode: Some(domdoc_importNode),
};

/// domdoc.c:3441 `static const IConnectionPointContainerVtbl ConnectionPointContainerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ConnectionPointContainerVtbl: IConnectionPointContainerVtbl = IConnectionPointContainerVtbl {
    QueryInterface: Some(ConnectionPointContainer_QueryInterface),
    AddRef: Some(ConnectionPointContainer_AddRef),
    Release: Some(ConnectionPointContainer_Release),
    EnumConnectionPoints: Some(ConnectionPointContainer_EnumConnectionPoints),
    FindConnectionPoint: Some(ConnectionPointContainer_FindConnectionPoint),
};

/// domdoc.c:3576 `static const IConnectionPointVtbl ConnectionPointVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ConnectionPointVtbl: IConnectionPointVtbl = IConnectionPointVtbl {
    QueryInterface: Some(ConnectionPoint_QueryInterface),
    AddRef: Some(ConnectionPoint_AddRef),
    Release: Some(ConnectionPoint_Release),
    GetConnectionInterface: Some(ConnectionPoint_GetConnectionInterface),
    GetConnectionPointContainer: Some(ConnectionPoint_GetConnectionPointContainer),
    Advise: Some(ConnectionPoint_Advise),
    Unadvise: Some(ConnectionPoint_Unadvise),
    EnumConnections: Some(ConnectionPoint_EnumConnections),
};

/// domdoc.c:3668 `static const IObjectWithSiteVtbl domdocObjectSite`  (slot order: com-sys/bindgen_i386.rs)
pub static domdocObjectSite: IObjectWithSiteVtbl = IObjectWithSiteVtbl {
    QueryInterface: Some(domdoc_ObjectWithSite_QueryInterface),
    AddRef: Some(domdoc_ObjectWithSite_AddRef),
    Release: Some(domdoc_ObjectWithSite_Release),
    SetSite: Some(domdoc_ObjectWithSite_SetSite),
    GetSite: Some(domdoc_ObjectWithSite_GetSite),
};

/// domdoc.c:3729 `static const IObjectSafetyVtbl domdocObjectSafetyVtbl`  (slot order: rust:types_amd64.rs)
pub static domdocObjectSafetyVtbl: IObjectSafetyVtbl = IObjectSafetyVtbl {
    QueryInterface: Some(domdoc_Safety_QueryInterface),
    AddRef: Some(domdoc_Safety_AddRef),
    Release: Some(domdoc_Safety_Release),
    GetInterfaceSafetyOptions: Some(domdoc_Safety_GetInterfaceSafetyOptions),
    SetInterfaceSafetyOptions: Some(domdoc_Safety_SetInterfaceSafetyOptions),
};
