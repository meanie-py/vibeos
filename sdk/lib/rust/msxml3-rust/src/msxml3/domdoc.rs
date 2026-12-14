use crate::msxml3::bsc::bind_url;
use crate::msxml3::parseerror::create_parse_error;
use crate::msxml3::bsc::create_uri;
use crate::msxml3::bsc::detach_bsc;
use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::entityref::entityref;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::xpath::xpath_parse_selection_namespaces;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0AFA460B790F: [u16; 16] = [
    0x0041u16, 0x006C, 0x006C, 0x006F, 0x0077, 0x0058, 0x0073, 0x006C, 0x0074, 0x0053,
    0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_0CE55BCD5FCB: [u16; 16] = [
    0x004Du16, 0x0061, 0x0078, 0x0045, 0x006C, 0x0065, 0x006D, 0x0065, 0x006E, 0x0074,
    0x0044, 0x0065, 0x0070, 0x0074, 0x0068, 0x0000,
];
pub static RUSTCONV_WSTR_15007734CE46: [u16; 13] = [
    0x0063u16, 0x0064, 0x0061, 0x0074, 0x0061, 0x0073, 0x0065, 0x0063, 0x0074, 0x0069,
    0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_250AF90B37AB: [u16; 11] = [
    0x004Du16, 0x0061, 0x0078, 0x0058, 0x004D, 0x004C, 0x0053, 0x0069, 0x007A, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_275F8C26314B: [u16; 16] = [
    0x0065u16, 0x006E, 0x0074, 0x0069, 0x0074, 0x0079, 0x0072, 0x0065, 0x0066, 0x0065,
    0x0072, 0x0065, 0x006E, 0x0063, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_37FE58A909A1: [u16; 6] = [0x0065u16, 0x0072, 0x0072, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_3B3BB3AACB4B: [u16; 16] = [
    0x0055u16, 0x0073, 0x0065, 0x0049, 0x006E, 0x006C, 0x0069, 0x006E, 0x0065, 0x0053,
    0x0063, 0x0068, 0x0065, 0x006D, 0x0061, 0x0000,
];
pub static RUSTCONV_WSTR_4352B9496A43: [u16; 17] = [
    0x0064u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0066, 0x0072,
    0x0061, 0x0067, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_4BF8200322C9: [u16; 9] = [0x0064u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_6A2D5E981111: [u16; 11] = [
    0x0058u16, 0x0053, 0x004C, 0x0050, 0x0061, 0x0074, 0x0074, 0x0065, 0x0072, 0x006E,
    0x0000,
];
pub static RUSTCONV_WSTR_77EA83B99B95: [u16; 13] = [
    0x0064u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0074, 0x0079,
    0x0070, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_7932150022FB: [u16; 9] = [0x006Eu16, 0x006F, 0x0074, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_7F8358217CC3: [u16; 6] = [0x0058u16, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_8C3BD38FEEF8: [u16; 20] = [
    0x0053u16, 0x0065, 0x006C, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x004E,
    0x0061, 0x006D, 0x0065, 0x0073, 0x0070, 0x0061, 0x0063, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_943D618B831B: [u16; 12] = [
    0x0050u16, 0x0072, 0x006F, 0x0068, 0x0069, 0x0062, 0x0069, 0x0074, 0x0044, 0x0054,
    0x0044, 0x0000,
];
pub static RUSTCONV_WSTR_9673FFED05EC: [u16; 18] = [
    0x0053u16, 0x0065, 0x006C, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x004C,
    0x0061, 0x006E, 0x0067, 0x0075, 0x0061, 0x0067, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_A5205A6529FF: [u16; 10] = [0x0023u16, 0x0064, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_A8A5494B9F0E: [u16; 7] = [0x0065u16, 0x006E, 0x0074, 0x0069, 0x0074, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_ACE171ABF32A: [u16; 8] = [0x0063u16, 0x006F, 0x006D, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_B248ADEA4FC3: [u16; 22] = [
    0x0070u16, 0x0072, 0x006F, 0x0063, 0x0065, 0x0073, 0x0073, 0x0069, 0x006E, 0x0067,
    0x0069, 0x006E, 0x0073, 0x0074, 0x0072, 0x0075, 0x0063, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_BC3B7FC17916: [u16; 22] = [
    0x0041u16, 0x006C, 0x006C, 0x006F, 0x0077, 0x0044, 0x006F, 0x0063, 0x0075, 0x006D,
    0x0065, 0x006E, 0x0074, 0x0046, 0x0075, 0x006E, 0x0063, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_CD4AF32DF88A: [u16; 17] = [
    0x0052u16, 0x0065, 0x0073, 0x006F, 0x006C, 0x0076, 0x0065, 0x0045, 0x0078, 0x0074,
    0x0065, 0x0072, 0x006E, 0x0061, 0x006C, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_CD845AB7758B: [u16; 10] = [0x0061u16, 0x0074, 0x0074, 0x0072, 0x0069, 0x0062, 0x0075, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_D4DB961D65CA: [u16; 8] = [0x0065u16, 0x006C, 0x0065, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_E2B44273047F: [u16; 5] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_E6574CD2F0AD: [u16; 10] = [0x004Eu16, 0x0065, 0x0077, 0x0050, 0x0061, 0x0072, 0x0073, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_FBE0FE859543: [u16; 16] = [
    0x0056u16, 0x0061, 0x006C, 0x0069, 0x0064, 0x0061, 0x0074, 0x0065, 0x004F, 0x006E,
    0x0050, 0x0061, 0x0072, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_FEB394045B2F: [u16; 25] = [
    0x004Eu16, 0x006F, 0x0072, 0x006D, 0x0061, 0x006C, 0x0069, 0x007A, 0x0065, 0x0041,
    0x0074, 0x0074, 0x0072, 0x0069, 0x0062, 0x0075, 0x0074, 0x0065, 0x0056, 0x0061,
    0x006C, 0x0075, 0x0065, 0x0073, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

// domdoc.c: #define SAFETY_SUPPORTED_OPTIONS (..UNTRUSTED_CALLER|..UNTRUSTED_DATA|..USES_SECURITY_MANAGER)
const SAFETY_SUPPORTED_OPTIONS: DWORD = (INTERFACESAFE_FOR_UNTRUSTED_CALLER | INTERFACESAFE_FOR_UNTRUSTED_DATA | INTERFACE_USES_SECURITY_MANAGER) as DWORD;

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

pub static __wine_dbch_default: [u8; 6] = *b"msxml\0"; // WINE_DEFAULT_DEBUG_CHANNEL(msxml)

pub type eventid_t = i32;
pub const EVENTID_READYSTATECHANGE: eventid_t = 0;
pub const EVENTID_DATAAVAILABLE: eventid_t = 1;
pub const EVENTID_TRANSFORMNODE: eventid_t = 2;
pub const EVENTID_LAST: eventid_t = 3;

pub type docstream_state = i32;
pub const DOCSTREAM_STATE_INITIAL: docstream_state = 0;
pub const DOCSTREAM_STATE_READING: docstream_state = 1;
pub const DOCSTREAM_STATE_WRITING: docstream_state = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConnectionPoint {
    pub IConnectionPoint_iface: IConnectionPoint,
    pub iid: *const IID,
    pub next: *mut ConnectionPoint,
    pub container: *mut IConnectionPointContainer,
    pub doc: *mut domdoc,
    pub sinks: *mut *mut IUnknown,
    pub count: usize,
    pub capacity: usize,
}
pub type PConnectionPoint = *mut ConnectionPoint;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct docstream {
    pub IStream_iface: IStream,
    pub refcount: LONG,
    pub state: docstream_state,
    pub stream: *mut IStream,
    pub doc: *mut domdoc,
    pub id: GUID,
}
pub type Pdocstream = *mut docstream;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct domdoc {
    pub dispex: DispatchEx,
    pub IXMLDOMDocument3_iface: IXMLDOMDocument3,
    pub IPersistStreamInit_iface: IPersistStreamInit,
    pub IObjectWithSite_iface: IObjectWithSite,
    pub IObjectSafety_iface: IObjectSafety,
    pub IConnectionPointContainer_iface: IConnectionPointContainer,
    pub refcount: LONG,
    pub async_: VARIANT_BOOL,
    pub resolving: VARIANT_BOOL,
    pub error: HRESULT,
    pub node: *mut domnode,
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
    pub events: [*mut IDispatch; 3], // EVENTID_LAST
    pub stream_id: GUID,
    pub namespaces: *mut IXMLDOMSchemaCollection2,
}
pub type Pdomdoc = *mut domdoc;

unsafe extern "C" fn impl_from_IStream(iface: *mut IStream) -> *mut docstream {
    return CONTAINING_RECORD!(iface, docstream, IStream_iface);
}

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
#[no_mangle]
pub unsafe extern "C" fn domdoc_properties_clear_selection_namespaces(properties: *mut domdoc_properties) {
    let mut ns: *mut xpath_namespace = core::ptr::null_mut();
    let mut next: *mut xpath_namespace = core::ptr::null_mut();

    ns = ((*properties).namespaces.entries.next as *mut u8)
        .offset(-(core::mem::offset_of!(xpath_namespace, entry) as isize))
        as *mut xpath_namespace;
    next = (((*ns).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(xpath_namespace, entry) as isize)))
        as *mut xpath_namespace;
    while core::ptr::addr_of_mut!((*ns).entry) != core::ptr::addr_of_mut!((*properties).namespaces.entries) {
        free((*ns).prefix as *mut core::ffi::c_void);
        free((*ns).uri as *mut core::ffi::c_void);
        free(ns as *mut core::ffi::c_void);
        ns = next;
        next = (((*ns).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(xpath_namespace, entry) as isize)))
            as *mut xpath_namespace;
    }

    list_init(core::ptr::addr_of_mut!((*properties).namespaces.entries));
}

unsafe extern "C" fn release_namespaces(doc: *mut domdoc) {
    if !(*doc).namespaces.is_null() {
        IXMLDOMSchemaCollection2_Release((*doc).namespaces);
        (*doc).namespaces = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "C" fn domdoc_version(doc: *const domnode) -> MSXML_VERSION {
    assert!(
        (*doc).type_ as ::core::ffi::c_uint == NODE_DOCUMENT as ::core::ffi::c_uint
            || {
                _assert(
                    b"doc->type == NODE_DOCUMENT\0".as_ptr() as *const ::core::ffi::c_char,
                    b"dll/win32/msxml3/domdoc.c\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    191 as ::core::ffi::c_uint,
                );
                false
            }
    );
    return (*(*doc).__bindgen_anon_1.properties).version;
}

unsafe extern "C" fn attach_doc_node(doc: *mut domdoc, node: *mut domnode) {
    release_namespaces(doc);

    domnode_addref(node);
    node_move_children((*doc).node, node);
    domnode_release(node);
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
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IPersistStreamInit(iface);
    return IXMLDOMDocument3_QueryInterface(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface), riid, obj);
}
unsafe extern "system" fn PersistStreamInit_AddRef(iface: *mut IPersistStreamInit) -> ULONG {
    let doc: *mut domdoc = impl_from_IPersistStreamInit(iface);
    return IXMLDOMDocument3_AddRef(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface));
}
unsafe extern "system" fn PersistStreamInit_Release(iface: *mut IPersistStreamInit) -> ULONG {
    let doc: *mut domdoc = impl_from_IPersistStreamInit(iface);
    return IXMLDOMDocument3_Release(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface));
}
unsafe extern "system" fn PersistStreamInit_GetClassID(iface: *mut IPersistStreamInit, clsid: *mut CLSID) -> HRESULT {
    let doc: *mut domdoc = impl_from_IPersistStreamInit(iface);

    if clsid.is_null() {
        return E_POINTER;
    }

    *clsid = *DOMDocument_version((*(*(*doc).node).__bindgen_anon_1.properties).version);

    return S_OK;
}
unsafe extern "system" fn PersistStreamInit_IsDirty(
    iface: *mut IPersistStreamInit,
) -> HRESULT {
    FIXME!("%p: stub!\n", iface);
    S_FALSE
}

unsafe extern "C" fn domdoc_load_from_stream(
    doc: *mut domdoc,
    stream: *mut ISequentialStream,
) -> HRESULT {
    let mut zero: LARGE_INTEGER = core::mem::zeroed();
    let mut node: *mut domnode = core::ptr::null_mut();
    let mut read: DWORD = 0;
    let mut written: DWORD = 0;
    let mut hstream: *mut IStream;
    let mut buf: [BYTE; 4096] = [0; 4096];
    let mut hr: HRESULT;

    hstream = core::ptr::null_mut();
    hr = CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, &mut hstream);
    if hr < 0 {
        return hr;
    }

    loop {
        ISequentialStream_Read(
            stream,
            buf.as_mut_ptr() as *mut core::ffi::c_void,
            core::mem::size_of::<[BYTE; 4096]>() as ULONG,
            &mut read,
        );
        hr = IStream_Write(
            hstream,
            buf.as_ptr() as *const core::ffi::c_void,
            read as ULONG,
            &mut written,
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

    hr = IStream_Seek(hstream, zero, STREAM_SEEK_SET, core::ptr::null_mut());
    hr = parse_stream(
        hstream as *mut ISequentialStream,
        ((false as BOOL) != 0),
        (*(*doc).node).__bindgen_anon_1.properties,
        &mut node,
    );
    IStream_Release(hstream);

    if node.is_null() {
        ERR!("Failed to parse xml\n");
        return E_FAIL;
    }

    attach_doc_node(doc, node);
    return S_OK;
}
unsafe extern "system" fn PersistStreamInit_Load(iface: *mut IPersistStreamInit, stream: *mut IStream) -> HRESULT {
    let doc: *mut domdoc = impl_from_IPersistStreamInit(iface);

    if stream.is_null() {
        return E_INVALIDARG;
    }

    (*doc).error = domdoc_load_from_stream(doc, stream as *mut ISequentialStream);
    return (*doc).error;
}
unsafe extern "system" fn PersistStreamInit_Save(iface: *mut IPersistStreamInit, stream: *mut IStream, clr_dirty: BOOL) -> HRESULT {
    let doc: *mut domdoc = impl_from_IPersistStreamInit(iface);

    return node_save((*doc).node, stream as *mut ISequentialStream);
}
unsafe extern "system" fn PersistStreamInit_GetSizeMax(
    iface: *mut IPersistStreamInit,
    size: *mut ULARGE_INTEGER,
) -> HRESULT {
    TRACE!("%p, %p.\n", iface, size);
    E_NOTIMPL
}
unsafe extern "system" fn PersistStreamInit_InitNew(
    iface: *mut IPersistStreamInit,
) -> HRESULT {
    TRACE!("%p.\n", iface);
    S_OK
}
unsafe extern "system" fn domdoc_QueryInterface(iface: *mut IXMLDOMDocument3, riid: REFIID, obj: *mut *mut c_void) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    *obj = core::ptr::null_mut();

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMNode))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMDocument))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMDocument2))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMDocument3))
    {
        *obj = iface as *mut c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IPersistStream), riid)
        || IsEqualGUID!(core::ptr::addr_of!(IID_IPersistStreamInit), riid)
    {
        *obj = core::ptr::addr_of_mut!((*doc).IPersistStreamInit_iface) as *mut c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IStream), riid) {
        return create_docstream(doc, riid, obj);
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IObjectWithSite), riid) {
        *obj = core::ptr::addr_of_mut!((*doc).IObjectWithSite_iface) as *mut c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IObjectSafety), riid) {
        *obj = core::ptr::addr_of_mut!((*doc).IObjectSafety_iface) as *mut c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISupportErrorInfo)) {
        return node_create_supporterrorinfo(core::ptr::addr_of!(domdoc_se_tids) as *const tid_t, obj);
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*doc).dispex), riid, obj) != 0 {
        return if !(*obj).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if node_query_interface((*doc).node, riid, obj) != false {
        return if !(*obj).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IConnectionPointContainer)) {
        *obj = core::ptr::addr_of_mut!((*doc).IConnectionPointContainer_iface) as *mut c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);

    S_OK
}
unsafe extern "system" fn domdoc_AddRef(iface: *mut IXMLDOMDocument3) -> ULONG {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*doc).refcount)) as ULONG;

    return refcount;
}
unsafe extern "system" fn domdoc_Release(iface: *mut IXMLDOMDocument3) -> ULONG {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let refcount: LONG = InterlockedDecrement(&raw mut (*doc).refcount as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long) as LONG;

    if refcount == 0 {
        let mut eid: ::core::ffi::c_int;

        if !(*doc).site.is_null() {
            IUnknown_Release((*doc).site);
        }
        if !(*doc).base_uri.is_null() {
            IUri_Release((*doc).base_uri);
        }

        domnode_release((*doc).node);

        eid = 0;
        while eid < EVENTID_LAST {
            if !(*doc).events[eid as usize].is_null() {
                IDispatch_Release((*doc).events[eid as usize]);
            }
            eid += 1;
        }

        release_namespaces(doc);
        free(doc as *mut ::core::ffi::c_void);
    }

    return refcount as ULONG;
}
unsafe extern "system" fn domdoc_GetTypeInfoCount(iface: *mut IXMLDOMDocument3, count: *mut UINT) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*doc).dispex.IDispatchEx_iface), count);
}

unsafe extern "system" fn domdoc_GetTypeInfo(
    iface: *mut IXMLDOMDocument3,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*doc).dispex.IDispatchEx_iface), index, lcid, ti);
}
unsafe extern "system" fn domdoc_GetIDsOfNames(
    iface: *mut IXMLDOMDocument3,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return IDispatchEx_GetIDsOfNames(
        &raw mut (*doc).dispex.IDispatchEx_iface,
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
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    return IDispatchEx_Invoke(
        &raw mut (*doc).dispex.IDispatchEx_iface,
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

unsafe extern "system" fn domdoc_get_nodeName(iface: *mut IXMLDOMDocument3, name: *mut BSTR) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_A5205A6529FF.as_ptr(), name);
}
unsafe extern "system" fn domdoc_get_nodeValue(
    iface: *mut IXMLDOMDocument3,
    value: *mut VARIANT,
) -> HRESULT {
    WINE_TRACE!("%p, %p.\n", iface, value);
    return return_null_var(value);
}
unsafe extern "system" fn domdoc_put_nodeValue(
    iface: *mut IXMLDOMDocument3,
    value: VARIANT,
) -> HRESULT {
    TRACE!("%p, %s.\n", iface, debugstr_variant(&value));
    E_FAIL
}
unsafe extern "system" fn domdoc_get_nodeType(iface: *mut IXMLDOMDocument3, type_: *mut DOMNodeType) -> HRESULT {
    *type_ = NODE_DOCUMENT;
    return S_OK;
}
unsafe extern "system" fn domdoc_get_parentNode(
    iface: *mut IXMLDOMDocument3,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    WINE_TRACE!("%p, %p.\n", iface, node);
    return_null_node(node)
}
unsafe extern "system" fn domdoc_get_childNodes(iface: *mut IXMLDOMDocument3, list: *mut *mut IXMLDOMNodeList) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_get_child_nodes((*doc).node, list);
}
unsafe extern "system" fn domdoc_get_firstChild(iface: *mut IXMLDOMDocument3, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_get_first_child((*doc).node, node);
}
unsafe extern "system" fn domdoc_get_lastChild(iface: *mut IXMLDOMDocument3, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_get_last_child((*doc).node, node);
}
unsafe extern "system" fn domdoc_get_previousSibling(
    iface: *mut IXMLDOMDocument3,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return_null_node(node)
}
unsafe extern "system" fn domdoc_get_nextSibling(
    iface: *mut IXMLDOMDocument3,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return return_null_node(node);
}

unsafe extern "system" fn domdoc_get_attributes(
    iface: *mut IXMLDOMDocument3,
    map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    return_null_ptr(map as *mut *mut core::ffi::c_void)
}
unsafe extern "system" fn domdoc_insertBefore(iface: *mut IXMLDOMDocument3, newChild: *mut IXMLDOMNode, mut refChild: VARIANT, outNewChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_insert_before((*doc).node, newChild, &raw mut refChild, outNewChild);
}
unsafe extern "system" fn domdoc_replaceChild(iface: *mut IXMLDOMDocument3, newChild: *mut IXMLDOMNode, oldChild: *mut IXMLDOMNode, outOldChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_replace_child((*doc).node, newChild, oldChild, outOldChild);
}

unsafe extern "system" fn domdoc_removeChild(iface: *mut IXMLDOMDocument3, child: *mut IXMLDOMNode, oldChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_remove_child((*doc).node, child, oldChild);
}
unsafe extern "system" fn domdoc_appendChild(iface: *mut IXMLDOMDocument3, child: *mut IXMLDOMNode, outChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_append_child((*doc).node, child, outChild);
}
unsafe extern "system" fn domdoc_hasChildNodes(iface: *mut IXMLDOMDocument3, ret: *mut VARIANT_BOOL) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_has_childnodes((*doc).node, ret);
}

unsafe extern "system" fn domdoc_get_ownerDocument(iface: *mut IXMLDOMDocument3, owner: *mut *mut IXMLDOMDocument) -> HRESULT {
    return_null_node(owner as *mut *mut IXMLDOMNode)
}
unsafe extern "system" fn domdoc_cloneNode(iface: *mut IXMLDOMDocument3, deep: VARIANT_BOOL, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_clone((*doc).node, deep, node);
}
unsafe extern "system" fn domdoc_get_nodeTypeString(iface: *mut IXMLDOMDocument3, p: *mut BSTR) -> HRESULT {
    let _ = iface;
    return return_bstr(RUSTCONV_WSTR_4BF8200322C9.as_ptr() as *const WCHAR, p);
}
unsafe extern "system" fn domdoc_get_text(iface: *mut IXMLDOMDocument3, p: *mut BSTR) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_get_text((*doc).node, p);
}
unsafe extern "system" fn domdoc_put_text(
    iface: *mut IXMLDOMDocument3,
    text: BSTR,
) -> HRESULT {
    TRACE!("%p, %s.\n", iface, debugstr_w(text));
    E_FAIL
}

unsafe extern "system" fn domdoc_get_specified(iface: *mut IXMLDOMDocument3, v: *mut VARIANT_BOOL) -> HRESULT {
    WINE_FIXME!("%p, %p stub!\n", iface, v);
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domdoc_get_definition(
    iface: *mut IXMLDOMDocument3,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domdoc_get_nodeTypedValue(iface: *mut IXMLDOMDocument3, v: *mut VARIANT) -> HRESULT {
    return return_null_var(v);
}
unsafe extern "system" fn domdoc_put_nodeTypedValue(
    iface: *mut IXMLDOMDocument3,
    v: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn domdoc_get_dataType(
    iface: *mut IXMLDOMDocument3,
    v: *mut VARIANT,
) -> HRESULT {
    return return_null_var(v);
}
unsafe extern "system" fn domdoc_put_dataType(mut iface: *mut IXMLDOMDocument3, mut p: BSTR) -> HRESULT {
    WINE_FIXME!("%p, %s.\n", iface, debugstr_w(p as *const WCHAR));
    if p.is_null() {
        return E_INVALIDARG;
    }
    return E_FAIL;
}
unsafe extern "system" fn domdoc_get_xml(iface: *mut IXMLDOMDocument3, p: *mut BSTR) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    return node_get_xml((*doc).node, p);
}
unsafe extern "system" fn domdoc_transformNode(iface: *mut IXMLDOMDocument3, node: *mut IXMLDOMNode, p: *mut BSTR) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_transform_node((*doc).node, node, p);
}

unsafe extern "system" fn domdoc_selectNodes(iface: *mut IXMLDOMDocument3, p: BSTR, list: *mut *mut IXMLDOMNodeList) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_select_nodes((*doc).node, p, list);
}
unsafe extern "system" fn domdoc_selectSingleNode(iface: *mut IXMLDOMDocument3, p: BSTR, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_select_singlenode((*doc).node, p, node);
}
unsafe extern "system" fn domdoc_get_parsed(
    iface: *mut IXMLDOMDocument3,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domdoc_get_namespaceURI(
    iface: *mut IXMLDOMDocument3,
    uri: *mut BSTR,
) -> HRESULT {
    WINE_TRACE!("%p, %p.\n", iface, uri);
    return return_null_bstr(uri);
}
unsafe extern "system" fn domdoc_get_prefix(iface: *mut IXMLDOMDocument3, prefix: *mut BSTR) -> HRESULT {
    return return_null_bstr(prefix);
}
unsafe extern "system" fn domdoc_get_baseName(
    iface: *mut IXMLDOMDocument3,
    name: *mut BSTR,
) -> HRESULT {
    return_null_bstr(name)
}
unsafe extern "system" fn domdoc_transformNodeToObject(iface: *mut IXMLDOMDocument3, stylesheet: *mut IXMLDOMNode, mut output: VARIANT) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_transform_node_to_object((*doc).node, stylesheet, &raw mut output);
}
unsafe extern "system" fn domdoc_get_doctype(
    iface: *mut IXMLDOMDocument3,
    doctype: *mut *mut IXMLDOMDocumentType,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut dtd: *mut domnode;

    if doctype.is_null() {
        return E_INVALIDARG;
    }

    dtd = domnode_get_dtd((*doc).node);
    if !dtd.is_null() {
        return create_node(dtd, doctype as *mut *mut IXMLDOMNode);
    }

    return return_null_node(doctype as *mut *mut IXMLDOMNode);
}

unsafe extern "system" fn domdoc_get_implementation(
    iface: *mut IXMLDOMDocument3,
    impl_0: *mut *mut IXMLDOMImplementation,
) -> HRESULT {
    if impl_0.is_null() {
        return E_INVALIDARG;
    }

    return create_dom_implementation(impl_0);
}
unsafe extern "system" fn domdoc_get_documentElement(iface: *mut IXMLDOMDocument3, ret: *mut *mut IXMLDOMElement) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut element: *mut domnode;
    let mut node: *mut IXMLDOMNode = core::mem::zeroed();
    let mut hr: HRESULT;

    if ret.is_null() {
        return E_INVALIDARG;
    }

    *ret = core::ptr::null_mut();

    element = domnode_get_root_element((*doc).node);
    if !element.is_null() {
        hr = create_node(element, &mut node);
        if hr >= 0 {
            hr = IXMLDOMNode_QueryInterface(node, &IID_IXMLDOMElement, ret as *mut *mut core::ffi::c_void);
            IXMLDOMNode_Release(node);
            return hr;
        }
    }

    return S_FALSE;
}
unsafe extern "system" fn domdoc_putref_documentElement(
    iface: *mut IXMLDOMDocument3,
    element: *mut IXMLDOMElement,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut current: *mut domnode;
    let mut node: *mut IXMLDOMNode = core::mem::zeroed();
    let mut hr: HRESULT;

    current = domnode_get_root_element((*doc).node);
    if !current.is_null() {
        hr = create_node(current, &raw mut node);
        if hr >= 0 {
            hr = node_replace_child(
                (*doc).node,
                element as *mut IXMLDOMNode,
                node,
                ::core::ptr::null_mut::<*mut IXMLDOMNode>(),
            );
            IXMLDOMNode_Release(node);
        }
        return hr;
    } else {
        hr = node_append_child(
            (*doc).node,
            element as *mut IXMLDOMNode,
            ::core::ptr::null_mut::<*mut IXMLDOMNode>(),
        );
    }

    return hr;
}

unsafe extern "system" fn domdoc_createElement(
    iface: *mut IXMLDOMDocument3,
    tagname: BSTR,
    element: *mut *mut IXMLDOMElement,
) -> HRESULT {
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut type_0: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    WINE_TRACE!("%p, %s, %p.\n", iface, debugstr_w(tagname as *const WCHAR), element);

    if element.is_null() || tagname.is_null() {
        return E_INVALIDARG;
    }

    V_VT!(&mut type_0) = (VT_I1 as u16);
    V_I1!(&mut type_0) = (NODE_ELEMENT) as i8;

    hr = IXMLDOMDocument3_createNode(
        iface,
        type_0,
        tagname,
        core::ptr::null_mut::<OLECHAR>(),
        &raw mut node,
    );
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(
            node,
            &raw const IID_IXMLDOMElement,
            element as *mut *mut core::ffi::c_void,
        );
        IXMLDOMNode_Release(node);
    }

    return hr;
}
unsafe extern "system" fn domdoc_createDocumentFragment(
    iface: *mut IXMLDOMDocument3,
    frag: *mut *mut IXMLDOMDocumentFragment,
) -> HRESULT {
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut type_: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if frag.is_null() {
        return E_INVALIDARG;
    }

    *frag = core::ptr::null_mut();

    V_VT!(&mut type_) = (VT_I1 as u16);
    V_I1!(&mut type_) = (NODE_DOCUMENT_FRAGMENT) as i8;

    hr = IXMLDOMDocument3_createNode(iface, type_, core::ptr::null_mut(), core::ptr::null_mut(), &mut node);
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(node, &IID_IXMLDOMDocumentFragment, frag as *mut *mut core::ffi::c_void);
        IXMLDOMNode_Release(node);
    }

    return hr;
}
unsafe extern "system" fn domdoc_createTextNode(
    iface: *mut IXMLDOMDocument3,
    data: BSTR,
    text: *mut *mut IXMLDOMText,
) -> HRESULT {
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut type_: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if text.is_null() {
        return E_INVALIDARG;
    }

    *text = core::ptr::null_mut();

    V_VT!(&mut type_) = (VT_I1 as u16);
    V_I1!(&mut type_) = (NODE_TEXT) as i8;

    hr = IXMLDOMDocument3_createNode(iface, type_, core::ptr::null_mut(), core::ptr::null_mut(), &mut node);
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(node, &IID_IXMLDOMText, text as *mut *mut core::ffi::c_void);
        IXMLDOMNode_Release(node);
        hr = IXMLDOMText_put_data(*text, data);
    }

    hr
}
unsafe extern "system" fn domdoc_createComment(iface: *mut IXMLDOMDocument3, data: BSTR, comment: *mut *mut IXMLDOMComment) -> HRESULT {
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut type_: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if comment.is_null() {
        return E_INVALIDARG;
    }

    *comment = core::ptr::null_mut();

    V_VT!(&mut type_) = (VT_I1 as u16);
    V_I1!(&mut type_) = (NODE_COMMENT) as i8;

    hr = IXMLDOMDocument3_createNode(iface, type_, core::ptr::null_mut(), core::ptr::null_mut(), &mut node);
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(node, &IID_IXMLDOMComment, comment as *mut *mut core::ffi::c_void);
        IXMLDOMNode_Release(node);
        hr = IXMLDOMComment_put_data(*comment, data);
    }

    hr
}
unsafe extern "system" fn domdoc_createCDATASection(iface: *mut IXMLDOMDocument3, data: BSTR, cdata: *mut *mut IXMLDOMCDATASection) -> HRESULT {
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut type_: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if cdata.is_null() {
        return E_INVALIDARG;
    }

    *cdata = core::ptr::null_mut();

    V_VT!(&mut type_) = (VT_I1 as u16);
    V_I1!(&mut type_) = (NODE_CDATA_SECTION) as i8;

    hr = IXMLDOMDocument3_createNode(iface, type_, core::ptr::null_mut(), core::ptr::null_mut(), &mut node);
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(node, &IID_IXMLDOMCDATASection, cdata as *mut *mut core::ffi::c_void);
        IXMLDOMNode_Release(node);
        hr = IXMLDOMCDATASection_put_data(*cdata, data);
    }

    hr
}
unsafe extern "system" fn domdoc_createProcessingInstruction(
    iface: *mut IXMLDOMDocument3,
    target: BSTR,
    data: BSTR,
    pi: *mut *mut IXMLDOMProcessingInstruction,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return create_pi_node((*doc).node, target, data, pi);
}
unsafe extern "system" fn domdoc_createAttribute(iface: *mut IXMLDOMDocument3, name: BSTR, attribute: *mut *mut IXMLDOMAttribute) -> HRESULT {
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut type_: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if attribute.is_null() || name.is_null() {
        return E_INVALIDARG;
    }

    V_VT!(&mut type_) = (VT_I1 as u16);
    V_I1!(&mut type_) = (NODE_ATTRIBUTE) as i8;

    hr = IXMLDOMDocument3_createNode(iface, type_, name, core::ptr::null_mut(), &mut node);
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(node, &IID_IXMLDOMAttribute, attribute as *mut *mut core::ffi::c_void);
        IXMLDOMNode_Release(node);
    }

    hr
}
unsafe extern "system" fn domdoc_createEntityReference(
    iface: *mut IXMLDOMDocument3,
    name: BSTR,
    entityref: *mut *mut IXMLDOMEntityReference,
) -> HRESULT {
    let mut node: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut type_0: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if entityref.is_null() {
        return E_INVALIDARG;
    }

    *entityref = core::ptr::null_mut();

    type_0.n1.n2.vt = VT_I1 as VARTYPE;
    V_I1!(&mut type_0) = (NODE_ENTITY_REFERENCE) as i8;

    hr = IXMLDOMDocument3_createNode(iface, type_0, name, core::ptr::null_mut(), &mut node);
    if hr == S_OK {
        IXMLDOMNode_QueryInterface(node, &IID_IXMLDOMEntityReference, entityref as *mut *mut core::ffi::c_void);
        IXMLDOMNode_Release(node);
    }

    hr
}
unsafe extern "system" fn domdoc_getElementsByTagName(iface: *mut IXMLDOMDocument3, name: BSTR, list: *mut *mut IXMLDOMNodeList) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return node_get_elements_by_tagname((*doc).node, name, list);
}

unsafe extern "C" fn get_node_type_from_typestring(name: *const WCHAR, type_: *mut DOMNodeType) -> bool {
    if wcsicmp(name, RUSTCONV_WSTR_CD845AB7758B.as_ptr()) == 0 {
        *type_ = NODE_ATTRIBUTE;
    } else if wcsicmp(name, RUSTCONV_WSTR_15007734CE46.as_ptr()) == 0 {
        *type_ = NODE_CDATA_SECTION;
    } else if wcsicmp(name, RUSTCONV_WSTR_ACE171ABF32A.as_ptr()) == 0 {
        *type_ = NODE_COMMENT;
    } else if wcsicmp(name, RUSTCONV_WSTR_4BF8200322C9.as_ptr()) == 0 {
        *type_ = NODE_DOCUMENT;
    } else if wcsicmp(name, RUSTCONV_WSTR_4352B9496A43.as_ptr()) == 0 {
        *type_ = NODE_DOCUMENT_FRAGMENT;
    } else if wcsicmp(name, RUSTCONV_WSTR_77EA83B99B95.as_ptr()) == 0 {
        *type_ = NODE_DOCUMENT_TYPE;
    } else if wcsicmp(name, RUSTCONV_WSTR_D4DB961D65CA.as_ptr()) == 0 {
        *type_ = NODE_ELEMENT;
    } else if wcsicmp(name, RUSTCONV_WSTR_A8A5494B9F0E.as_ptr()) == 0 {
        *type_ = NODE_ENTITY;
    } else if wcsicmp(name, RUSTCONV_WSTR_275F8C26314B.as_ptr()) == 0 {
        *type_ = NODE_ENTITY_REFERENCE;
    } else if wcsicmp(name, RUSTCONV_WSTR_7932150022FB.as_ptr()) == 0 {
        *type_ = NODE_NOTATION;
    } else if wcsicmp(name, RUSTCONV_WSTR_B248ADEA4FC3.as_ptr()) == 0 {
        *type_ = NODE_PROCESSING_INSTRUCTION;
    } else if wcsicmp(name, RUSTCONV_WSTR_E2B44273047F.as_ptr()) == 0 {
        *type_ = NODE_TEXT;
    } else {
        return false;
    }

    true
}

unsafe extern "C" fn get_node_type(v: *const VARIANT, type_: *mut DOMNodeType) -> HRESULT {
    let mut tmp: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    if V_VT!(v) == (VT_BSTR as u16) {
        if get_node_type_from_typestring(V_BSTR!(v), type_) {
            return S_OK;
        }
    }

    VariantInit(&mut tmp);
    hr = VariantChangeType(&mut tmp, v, 0, (VT_I4 as u16));
    if ((hr) < 0) {
        return E_INVALIDARG;
    }

    *type_ = V_I4!(&mut tmp) as DOMNodeType;

    return S_OK;
}
unsafe extern "system" fn domdoc_createNode(
    iface: *mut IXMLDOMDocument3,
    mut type_: VARIANT,
    name: BSTR,
    uri: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut domnode: *mut domnode = core::ptr::null_mut();
    let mut node_type: DOMNodeType = NODE_INVALID;
    let mut hr: HRESULT;

    if node.is_null() {
        return E_INVALIDARG;
    }

    hr = get_node_type(&raw mut type_, &raw mut node_type);
    if hr < 0 {
        return hr;
    }

    match node_type as u32 {
        NODE_ELEMENT | NODE_ATTRIBUTE | NODE_PROCESSING_INSTRUCTION => {
            if name.is_null() || *name == 0 {
                return E_FAIL;
            }
        }
        NODE_DOCUMENT | NODE_DOCUMENT_TYPE | NODE_ENTITY | NODE_NOTATION => {
            return E_INVALIDARG;
        }
        _ => {}
    }

    let mut name = name;
    let mut uri = uri;

    if node_type as u32 == NODE_ENTITY_REFERENCE as u32 {
        if name.is_null()
            || !parser_is_valid_qualified_name(name as *const WCHAR)
            || !wcschr(name as *const wchar_t, ':' as wchar_t).is_null()
        {
            return E_FAIL;
        }
        if !uri.is_null() && *uri != 0 {
            return E_FAIL;
        }
    } else if node_type as u32 == NODE_DOCUMENT_FRAGMENT as u32 {
        uri = core::ptr::null_mut();
        name = core::ptr::null_mut();
    }

    *node = core::ptr::null_mut();

    hr = domnode_create(
        node_type,
        name as *const WCHAR,
        if !name.is_null() {
            wcslen(name as *const wchar_t) as i32
        } else {
            0
        },
        uri as *const WCHAR,
        if !uri.is_null() {
            wcslen(uri as *const wchar_t) as i32
        } else {
            0
        },
        (*doc).node,
        &raw mut domnode,
    );
    if hr < 0 {
        return hr;
    }

    if node_type as u32 == NODE_ELEMENT as u32 {
        (*domnode).flags |= DOMNODE_USE_EMPTY_TAG;
    }

    create_node(domnode, node)
}
unsafe extern "system" fn domdoc_nodeFromID(
    iface: *mut IXMLDOMDocument3,
    id: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %s, %p.\n", iface, debugstr_w(id), node);
    E_NOTIMPL
}

unsafe extern "C" fn domdoc_onDataAvailable(obj: *mut core::ffi::c_void, ptr: *mut core::ffi::c_char, len: DWORD) -> HRESULT {
    let mut node: *mut domnode = core::ptr::null_mut();
    let mut stream: *mut ISequentialStream = core::ptr::null_mut();
    let doc: *mut domdoc = obj as *mut domdoc;
    let mut hr: HRESULT;

    stream_wrapper_create(ptr as *const core::ffi::c_void, len, &mut stream);
    hr = parse_stream(stream, 0 != 0, (*(*doc).node).__bindgen_anon_1.properties, &mut node);
    ISequentialStream_Release(stream);

    if hr == S_OK {
        attach_doc_node(doc, node);
    }

    hr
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

// nolint: constant-placement (C `hr = doc->error = S_OK;` is split into two statements here, both kept)
unsafe extern "system" fn domdoc_load(
    iface: *mut IXMLDOMDocument3,
    source: VARIANT,
    result: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut source = source;
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut stream: *mut ISequentialStream = core::ptr::null_mut();
    let mut filename: LPWSTR = core::ptr::null_mut();
    let mut hr: HRESULT = S_FALSE;
    let mut node: *mut domnode = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();

    if result.is_null() {
        return E_POINTER;
    }

    *result = VARIANT_FALSE;

    match (V_VT!(&mut source)) as i32 {
        VT_BSTR => {
            filename = V_BSTR!(&mut source);
        }
        x if (x) as i32 == (VT_BSTR | VT_BYREF) => {
            if V_BSTRREF!(&mut source).is_null() {
                return E_INVALIDARG;
            }
            filename = *V_BSTRREF!(&mut source);
        }
        x if (x) as i32 == (VT_ARRAY | VT_UI1) => {
            let psa: *mut SAFEARRAY = V_ARRAY!(&mut source);
            let mut str_: *mut core::ffi::c_char = core::ptr::null_mut();
            let mut len: LONG = 0;
            let dim: UINT;

            dim = SafeArrayGetDim(psa);
            match dim {
                0 => {
                    ERR!("SAFEARRAY == NULL\n");
                    (*doc).error = E_INVALIDARG;
                    hr = (*doc).error;
                }
                1 => {
                    // Only takes UTF-8 strings.
                    // NOT NULL-terminated.
                    hr = SafeArrayAccessData(psa, &mut str_ as *mut _ as *mut *mut core::ffi::c_void);
                    if hr < 0 {
                        (*doc).error = hr;
                        WARN!("failed to access array data, hr %#lx.\n", hr);
                        // break out of inner match
                    } else {
                        SafeArrayGetUBound(psa, 1, &mut len);

                        hr = stream_wrapper_create((str_).cast_const().cast(), (len + 1) as DWORD, &mut stream);
                        if hr >= 0 {
                            hr = domdoc_load_from_stream(doc, stream);
                            (*doc).error = hr;
                            ISequentialStream_Release(stream);
                        }
                        SafeArrayUnaccessData(psa);

                        if hr == S_OK {
                            hr = S_OK;
                            (*doc).error = hr;
                            *result = VARIANT_TRUE;
                        } else {
                            (*doc).error = E_FAIL;
                        }

                        return if (*doc).error == S_OK {
                            S_OK
                        } else {
                            S_FALSE
                        };
                    }
                }
                _ => {
                    FIXME!("unhandled SAFEARRAY dim: %d\n", dim);
                    (*doc).error = E_NOTIMPL;
                    hr = (*doc).error;
                }
            }
        }
        VT_UNKNOWN => {
            if V_UNKNOWN!(&mut source).is_null() {
                return E_INVALIDARG;
            }

            if IUnknown_QueryInterface(
                V_UNKNOWN!(&mut source),
                &IID_IStream,
                &mut stream as *mut _ as *mut *mut core::ffi::c_void,
            ) == S_OK
                || IUnknown_QueryInterface(
                    V_UNKNOWN!(&mut source),
                    &IID_ISequentialStream,
                    &mut stream as *mut _ as *mut *mut core::ffi::c_void,
                ) == S_OK
            {
                hr = domdoc_load_from_stream(doc, stream);
                (*doc).error = hr;
                if hr >= 0 {
                    *result = VARIANT_TRUE;
                }
                ISequentialStream_Release(stream);
                return hr;
            } else if IUnknown_QueryInterface(
                V_UNKNOWN!(&mut source),
                &IID_IPersistStream,
                &mut unk as *mut _ as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                // Release the interface
                IUnknown_Release(unk);
                hr = E_NOTIMPL;
            } else if IUnknown_QueryInterface(
                V_UNKNOWN!(&mut source),
                &IID_IPersistStreamInit,
                &mut unk as *mut _ as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                // Release the interface
                IUnknown_Release(unk);
                hr = E_NOTIMPL;
            } else if IUnknown_QueryInterface(
                V_UNKNOWN!(&mut source),
                &IID_IRequest,
                &mut unk as *mut _ as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                // Release the interface
                IUnknown_Release(unk);
                hr = E_NOTIMPL;
            } else {
                WARN!("Unsupported destination type.\n");
                hr = E_INVALIDARG;
            }
        }

        _ => {
            FIXME!("VT type not supported (%d)\n", V_VT!(&mut source));
        }
    }

    if !filename.is_null() {
        let mut uri: *mut IUri = core::ptr::null_mut();
        let mut mon: *mut IMoniker = core::mem::zeroed();

        if !(*(*(*doc).node).__bindgen_anon_1.properties).uri.is_null() {
            IUri_Release((*(*(*doc).node).__bindgen_anon_1.properties).uri);
            (*(*(*doc).node).__bindgen_anon_1.properties).uri = core::ptr::null_mut();
        }

        hr = create_uri((*doc).base_uri, filename, &mut uri);
        if hr >= 0 {
            mon = core::ptr::null_mut();
            hr = CreateURLMonikerEx2(core::ptr::null_mut(), uri, &mut mon, 0);
        }
        if hr >= 0 {
            hr = domdoc_load_moniker(doc, mon);
            IMoniker_Release(mon);
        }

        if hr >= 0 {
            (*(*(*doc).node).__bindgen_anon_1.properties).uri = uri;
            hr = S_OK;
            (*doc).error = hr;
            *result = VARIANT_TRUE;
        } else {
            if !uri.is_null() {
                IUri_Release(uri);
            }
            (*doc).error = E_FAIL;
        }
    }

    if filename.is_null() || hr < 0 {
        hr = domnode_create(
            NODE_DOCUMENT,
            core::ptr::null(),
            0,
            core::ptr::null(),
            0,
            core::ptr::null_mut(),
            &mut node,
        );
        if !node.is_null() {
            (*node).__bindgen_anon_1.properties =
                domdoc_create_properties((*(*(*doc).node).__bindgen_anon_1.properties).version);
            attach_doc_node(doc, node);
        }
        if hr >= 0 {
            hr = S_FALSE;
        }
    }

    hr
}

unsafe extern "system" fn domdoc_get_readyState(iface: *mut IXMLDOMDocument3, value: *mut LONG) -> HRESULT {
    if value.is_null() {
        return E_INVALIDARG;
    }

    *value = (READYSTATE_COMPLETE) as i32;
    return S_OK;
}

unsafe extern "system" fn domdoc_get_parseError(iface: *mut IXMLDOMDocument3, obj: *mut *mut IXMLDOMParseError) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut error_string: BSTR = core::ptr::null_mut();

    if (*doc).error != 0 {
        error_string = SysAllocString(RUSTCONV_WSTR_37FE58A909A1.as_ptr() as *const OLECHAR);
    }

    return create_parse_error((*doc).error, error_string, obj);
}
unsafe extern "system" fn domdoc_get_url(iface: *mut IXMLDOMDocument3, url: *mut BSTR) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    if url.is_null() {
        return E_INVALIDARG;
    }

    if (*(*(*doc).node).__bindgen_anon_1.properties).uri.is_null() {
        return return_null_bstr(url);
    }

    return IUri_GetPropertyBSTR((*(*(*doc).node).__bindgen_anon_1.properties).uri, Uri_PROPERTY_DISPLAY_URI, url, 0);
}

unsafe extern "system" fn domdoc_get_async(iface: *mut IXMLDOMDocument3, v: *mut VARIANT_BOOL) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    *v = (*doc).async_;
    return S_OK;
}
unsafe extern "system" fn domdoc_put_async(iface: *mut IXMLDOMDocument3, v: VARIANT_BOOL) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    (*doc).async_ = v;
    return S_OK;
}
unsafe extern "system" fn domdoc_abort(iface: *mut IXMLDOMDocument3) -> HRESULT {
    FIXME!("%p\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn domdoc_loadXML(
    iface: *mut IXMLDOMDocument3,
    data: BSTR,
    result: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut result = result;
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut node: *mut domnode = core::ptr::null_mut();
    let mut hr: HRESULT = E_FAIL;
    let mut b: VARIANT_BOOL = 0;

    if result.is_null() {
        result = core::ptr::addr_of_mut!(b);
    }

    *result = VARIANT_FALSE;

    if !data.is_null() && *data != 0 {
        let mut stream: *mut ISequentialStream = core::ptr::null_mut();
        let mut ptr: *mut WCHAR = data as *mut WCHAR;

        /* Skip leading spaces. */
        if (*(*(*doc).node).__bindgen_anon_1.properties).version == MSXML_DEFAULT
            || (*(*(*doc).node).__bindgen_anon_1.properties).version == MSXML26
        {
            while *ptr != 0 && iswspace((*ptr as i32) as u16) != 0 {
                ptr = ptr.offset(1);
            }
        }

        hr = stream_wrapper_create(
            ptr as *const core::ffi::c_void,
            (lstrlenW(ptr) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
            &mut stream,
        );
        if hr >= 0 {
            hr = parse_stream(stream, true, (*(*doc).node).__bindgen_anon_1.properties, &mut node);
            ISequentialStream_Release(stream);
        }

        if hr == S_OK {
            attach_doc_node(doc, node);
            *result = VARIANT_TRUE;
        }

        (*doc).error = hr;

        if hr < 0 {
            hr = S_FALSE;
        }
    } else {
        domnode_create(
            NODE_DOCUMENT,
            core::ptr::null(),
            0,
            core::ptr::null(),
            0,
            core::ptr::null_mut(),
            &mut node,
        );
        (*node).__bindgen_anon_1.properties = domdoc_create_properties((*(*(*doc).node).__bindgen_anon_1.properties).version);
        attach_doc_node(doc, node);

        hr = S_FALSE;
    }

    hr
}

unsafe extern "system" fn domdoc_save(iface: *mut IXMLDOMDocument3, mut dest: VARIANT) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut sequential_stream: *mut ISequentialStream = core::ptr::null_mut();
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    match V_VT!(&raw mut dest) as i32 {
        VT_UNKNOWN => {
            if V_UNKNOWN!(&raw mut dest).is_null() {
                return E_INVALIDARG;
            }

            if IUnknown_QueryInterface(
                V_UNKNOWN!(&raw mut dest),
                core::ptr::addr_of!(IID_IStream),
                core::ptr::addr_of_mut!(stream) as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                hr = node_save((*doc).node, stream as *mut ISequentialStream);
                IStream_Release(stream);
            } else if IUnknown_QueryInterface(
                V_UNKNOWN!(&raw mut dest),
                core::ptr::addr_of!(IID_ISequentialStream),
                core::ptr::addr_of_mut!(sequential_stream) as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                hr = node_save((*doc).node, sequential_stream);
                ISequentialStream_Release(sequential_stream);
            } else if IUnknown_QueryInterface(
                V_UNKNOWN!(&raw mut dest),
                core::ptr::addr_of!(IID_IPersistStream),
                core::ptr::addr_of_mut!(unk) as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                FIXME!("Saving to IPersistStream is not implemented.\n");
                IUnknown_Release(unk);
                hr = E_NOTIMPL;
            } else if IUnknown_QueryInterface(
                V_UNKNOWN!(&raw mut dest),
                core::ptr::addr_of!(IID_IPersistStreamInit),
                core::ptr::addr_of_mut!(unk) as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                FIXME!("Saving to IPersistStreamInit is not implemented.\n");
                IUnknown_Release(unk);
                hr = E_NOTIMPL;
            } else if IUnknown_QueryInterface(
                V_UNKNOWN!(&raw mut dest),
                core::ptr::addr_of!(IID_IResponse),
                core::ptr::addr_of_mut!(unk) as *mut *mut core::ffi::c_void,
            ) == S_OK
            {
                FIXME!("Saving to IResponse is not implemented.\n");
                IUnknown_Release(unk);
                hr = E_NOTIMPL;
            } else {
                WARN!("Unsupported destination type.\n");
                hr = E_INVALIDARG;
            }
        }
        vt if vt == VT_BSTR || vt == (VT_BSTR | VT_BYREF) => {
            let mut path: *const WCHAR = core::ptr::null();

            path = (if (V_VT!(&raw mut dest) as i32) & VT_BYREF != 0 {
                *V_BSTRREF!(&raw mut dest)
            } else {
                V_BSTR!(&raw mut dest)
            }) as *const WCHAR;

            hr = SHCreateStreamOnFileEx(
                path as LPCWSTR,
                (STGM_CREATE | STGM_WRITE) as DWORD,
                FILE_ATTRIBUTE_NORMAL as DWORD,
                (TRUE) as BOOL,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(stream),
            );
            if hr < 0 {
                WARN!("Failed to create a file stream, hr %#lx.\n", hr);
                return hr;
            }

            hr = node_save((*doc).node, stream as *mut ISequentialStream);
            IStream_Release(stream);
        }
        _ => {
            FIXME!(
                "Unhandled destination type %s.\n",
                debugstr_variant(&raw mut dest)
            );
            return S_FALSE;
        }
    }

    return hr;
}
unsafe extern "system" fn domdoc_get_validateOnParse(
    iface: *mut IXMLDOMDocument3,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let node: *mut domnode = (*doc).node;

    *v = (*(*node).__bindgen_anon_1.properties).validating;
    return S_OK;
}
unsafe extern "system" fn domdoc_put_validateOnParse(iface: *mut IXMLDOMDocument3, v: VARIANT_BOOL) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let node: *mut domnode = (*doc).node;

    (*(*node).__bindgen_anon_1.properties).validating = v;
    return S_OK;
}
unsafe extern "system" fn domdoc_get_resolveExternals(iface: *mut IXMLDOMDocument3, v: *mut VARIANT_BOOL) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    *v = (*doc).resolving;
    return S_OK;
}
unsafe extern "system" fn domdoc_put_resolveExternals(iface: *mut IXMLDOMDocument3, v: VARIANT_BOOL) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    (*doc).resolving = v;
    return S_OK;
}
unsafe extern "system" fn domdoc_get_preserveWhiteSpace(iface: *mut IXMLDOMDocument3, v: *mut VARIANT_BOOL) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let node: *mut domnode = (*doc).node;

    *v = (*(*node).__bindgen_anon_1.properties).preserving;
    return S_OK;
}
unsafe extern "system" fn domdoc_put_preserveWhiteSpace(iface: *mut IXMLDOMDocument3, v: VARIANT_BOOL) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let node: *mut domnode = (*doc).node;

    (*(*node).__bindgen_anon_1.properties).preserving = v;
    return S_OK;
}
unsafe extern "system" fn domdoc_put_onreadystatechange(iface: *mut IXMLDOMDocument3, event: VARIANT) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    return set_doc_event(doc, EVENTID_READYSTATECHANGE, &event);
}
unsafe extern "system" fn domdoc_put_onDataAvailable(
    iface: *mut IXMLDOMDocument3,
    sink: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s: stub\n", iface, debugstr_variant(&sink));
    E_NOTIMPL
}
unsafe extern "system" fn domdoc_put_onTransformNode(
    iface: *mut IXMLDOMDocument3,
    sink: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s: stub\n", iface, debugstr_variant(&sink));
    E_NOTIMPL
}
unsafe extern "system" fn domdoc_get_namespaces(
    iface: *mut IXMLDOMDocument3,
    collection: *mut *mut IXMLDOMSchemaCollection,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let node: *mut domnode = (*doc).node;
    let mut hr: HRESULT = 0;

    if collection.is_null() {
        return E_POINTER;
    }

    if (*doc).namespaces.is_null() {
        hr = SchemaCache_create(
            (*(*node).__bindgen_anon_1.properties).version,
            &raw mut (*doc).namespaces as *mut *mut ::core::ffi::c_void,
        );
        if hr != S_OK {
            return hr;
        }

        hr = cache_from_doc_ns((*doc).namespaces, (*doc).node);
        if hr != S_OK {
            release_namespaces(doc);
        }
    }

    if !(*doc).namespaces.is_null() {
        return IXMLDOMSchemaCollection2_QueryInterface(
            (*doc).namespaces,
            &raw const IID_IXMLDOMSchemaCollection,
            collection as *mut *mut ::core::ffi::c_void,
        );
    }

    return hr;
}

unsafe extern "system" fn domdoc_get_schemas(iface: *mut IXMLDOMDocument3, schema: *mut VARIANT) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut cur_schema: *mut IXMLDOMSchemaCollection2;
    let node: *mut domnode = (*doc).node;
    let mut hr: HRESULT = S_FALSE;

    (*schema).n1.n2.vt = (VT_NULL as u16);
    /* just to reset pointer part, cause that's what application is expected to use */
    (*schema).n1.n2.n3.pdispVal = core::ptr::null_mut();

    cur_schema = (*(*node).__bindgen_anon_1.properties).schemaCache;
    if !cur_schema.is_null() {
        hr = IXMLDOMSchemaCollection2_QueryInterface(cur_schema, &IID_IDispatch, &mut (*schema).n1.n2.n3.pdispVal as *mut *mut IDispatch as *mut *mut core::ffi::c_void);
        if ((hr) >= 0) {
            (*schema).n1.n2.vt = (VT_DISPATCH as u16);
        }
    }
    hr
}
unsafe extern "system" fn domdoc_putref_schemas(iface: *mut IXMLDOMDocument3, schema: VARIANT) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let mut new_schema: *mut IXMLDOMSchemaCollection2 = core::ptr::null_mut();
    let node: *mut domnode = (*doc).node;
    let mut hr: HRESULT = E_FAIL;

    let mut schema = schema;
    let mut at: u8 = 0;
    loop {
        match at {
            0 => {
                match (V_VT!(&mut schema)) as i32 {
                    VT_UNKNOWN => {
                        if !V_UNKNOWN!(&mut schema).is_null() {
                            hr = IUnknown_QueryInterface(
                                V_UNKNOWN!(&mut schema),
                                &IID_IXMLDOMSchemaCollection,
                                &mut new_schema as *mut *mut IXMLDOMSchemaCollection2 as *mut *mut core::ffi::c_void,
                            );
                            break;
                        }
                        at = 1;
                        continue;
                    }
                    VT_DISPATCH => {
                        at = 1;
                        continue;
                    }
                    VT_NULL | VT_EMPTY => {
                        hr = S_OK;
                        break; // nolint: match-arm-break (the loop IS the C switch; leaving it is the C break)
                    }
                    _ => {
                        WARN!("Can't get schema from vt %x\n", V_VT!(&mut schema));
                        break; // nolint: match-arm-break (the loop IS the C switch; leaving it is the C break)
                    }
                }
            }
            1 => {
                if !V_DISPATCH!(&mut schema).is_null() {
                    hr = IDispatch_QueryInterface(
                        V_DISPATCH!(&mut schema),
                        &IID_IXMLDOMSchemaCollection,
                        &mut new_schema as *mut *mut IXMLDOMSchemaCollection2 as *mut *mut core::ffi::c_void,
                    );
                    break;
                }
                at = 2;
                continue;
            }
            2 => {
                hr = S_OK;
                break;
            }
            _ => break,
        }
    }

    if hr >= 0 {
        let old_schema: *mut IXMLDOMSchemaCollection2 = (InterlockedExchangePointer(
            &mut (*(*node).__bindgen_anon_1.properties).schemaCache as *mut *mut IXMLDOMSchemaCollection2 as *mut *mut core::ffi::c_void,
            (new_schema).cast(),
        )).cast();
        if !old_schema.is_null() {
            IXMLDOMSchemaCollection2_Release(old_schema);
        }
    }

    hr
}

unsafe extern "system" fn domdoc_validate(iface: *mut IXMLDOMDocument3, err: *mut *mut IXMLDOMParseError) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    /* TODO: check ready state */

    return node_validate((*doc).node, core::ptr::null_mut(), err);
}

unsafe extern "C" fn variant_get_bool_property(v: *const VARIANT, ret: *mut VARIANT_BOOL) -> HRESULT {
    let mut dest: VARIANT = core::mem::zeroed();

    VariantInit(&mut dest);
    if (VariantChangeType(&mut dest, v as *const VARIANTARG, 0 as USHORT, VT_BOOL as VARTYPE)) < 0 {
        return E_FAIL;
    }

    *ret = V_BOOL!(&mut dest);
    return S_OK;
}
unsafe extern "system" fn domdoc_setProperty(iface: *mut IXMLDOMDocument3, p: BSTR, value: VARIANT) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let properties: *mut domdoc_properties = (*(*doc).node).__bindgen_anon_1.properties;
    let mut b: VARIANT_BOOL = 0;
    let mut hr: HRESULT = 0;

    if wcsicmp(p, RUSTCONV_WSTR_9673FFED05EC.as_ptr()) == 0 {
        let mut varStr: VARIANT = core::mem::zeroed();
        let mut bstr: BSTR;

        V_VT!(&mut varStr) = (VT_EMPTY as u16);
        if V_VT!(&value as *const VARIANT as *mut VARIANT) != (VT_BSTR as u16) {
            hr = VariantChangeType(&mut varStr, &value as *const VARIANT as *mut VARIANT, 0, (VT_BSTR as u16));
            if hr < 0 {
                return hr;
            }
            bstr = V_BSTR!(&mut varStr);
        } else {
            bstr = V_BSTR!(&value as *const VARIANT as *mut VARIANT);
        }

        hr = S_OK;
        if wcsicmp(bstr, RUSTCONV_WSTR_7F8358217CC3.as_ptr()) == 0 {
            (*properties).XPath = ((TRUE) != 0);
        } else if wcsicmp(bstr, RUSTCONV_WSTR_6A2D5E981111.as_ptr()) == 0 {
            (*properties).XPath = ((FALSE) != 0);
        } else {
            hr = E_FAIL;
        }

        VariantClear(&mut varStr);
        return hr;
    }

    if ((wcscmp(p, RUSTCONV_WSTR_8C3BD38FEEF8.as_ptr())) == 0) {
        if V_VT!(&value as *const VARIANT as *mut VARIANT) != (VT_BSTR as u16) {
            return E_FAIL;
        }

        domdoc_properties_clear_selection_namespaces(properties);
        SysFreeString((*properties).namespaces.value);
        (*properties).namespaces.value = SysAllocString(V_BSTR!(&value as *const VARIANT as *mut VARIANT));
        return xpath_parse_selection_namespaces((*properties).namespaces.value, properties);
    }

    if wcsicmp(p, RUSTCONV_WSTR_FBE0FE859543.as_ptr()) == 0 {
        if (*properties).version < MSXML4 {
            return E_FAIL;
        } else {
            (*properties).validating = V_BOOL!(&value as *const VARIANT as *mut VARIANT);
            return S_OK;
        }
    } else if wcsicmp(p, RUSTCONV_WSTR_E6574CD2F0AD.as_ptr()) == 0
        || wcsicmp(p, RUSTCONV_WSTR_CD4AF32DF88A.as_ptr()) == 0
        || wcsicmp(p, RUSTCONV_WSTR_0AFA460B790F.as_ptr()) == 0
        || wcsicmp(p, RUSTCONV_WSTR_BC3B7FC17916.as_ptr()) == 0
        || wcsicmp(p, RUSTCONV_WSTR_3B3BB3AACB4B.as_ptr()) == 0
        || wcscmp(p, RUSTCONV_WSTR_250AF90B37AB.as_ptr()) == 0
    {
        /* Ignore */
        return S_OK;
    }

    if ((wcscmp(p, RUSTCONV_WSTR_943D618B831B.as_ptr())) == 0) {
        hr = variant_get_bool_property(&value as *const VARIANT as *mut VARIANT, &mut b);
        if hr < 0 {
            return hr;
        }

        (*properties).prohibit_dtd = (b == VARIANT_TRUE) as _;
        return S_OK;
    }

    if ((wcscmp(p, RUSTCONV_WSTR_FEB394045B2F.as_ptr())) == 0) {
        if (*properties).version < MSXML6 {
            return E_FAIL;
        }

        hr = variant_get_bool_property(&value as *const VARIANT as *mut VARIANT, &mut b);
        if hr < 0 {
            return hr;
        }

        (*properties).normalize_attribute_values = (b == VARIANT_TRUE) as _;
        return S_OK;
    }

    if ((wcscmp(p, RUSTCONV_WSTR_0CE55BCD5FCB.as_ptr())) == 0) {
        let mut depth: i32 = 0;

        if variant_get_int_property(&value as *const VARIANT as *mut VARIANT, &mut depth) < 0 {
            return E_FAIL;
        }

        if depth < 0 {
            return E_INVALIDARG;
        }

        (*properties).max_element_depth = depth;
        return S_OK;
    }

    return E_FAIL;
}

unsafe extern "system" fn domdoc_getProperty(iface: *mut IXMLDOMDocument3, p: BSTR, var: *mut VARIANT) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);
    let properties: *mut domdoc_properties = (*(*doc).node).__bindgen_anon_1.properties;

    if var.is_null() {
        return E_INVALIDARG;
    }

    if ((wcsicmp(p, RUSTCONV_WSTR_9673FFED05EC.as_ptr())) == 0) {
        (*var).n1.n2.vt = VT_BSTR as VARTYPE;
        (*var).n1.n2.n3.bstrVal = SysAllocString(if (*properties).XPath != false { RUSTCONV_WSTR_7F8358217CC3.as_ptr() } else { RUSTCONV_WSTR_6A2D5E981111.as_ptr() });
        return if !(*var).n1.n2.n3.bstrVal.is_null() { S_OK } else { E_OUTOFMEMORY };
    } else if ((wcsicmp(p, RUSTCONV_WSTR_FBE0FE859543.as_ptr())) == 0) {
        if (*properties).version < MSXML4 {
            return E_FAIL;
        } else {
            (*var).n1.n2.vt = VT_BOOL;
            (*var).n1.n2.n3.boolVal = (*properties).validating;
            return S_OK;
        }
    }

    if ((wcscmp(p, RUSTCONV_WSTR_8C3BD38FEEF8.as_ptr())) == 0) {
        (*var).n1.n2.vt = VT_BSTR as VARTYPE;
        (*var).n1.n2.n3.bstrVal = SysAllocString(if !(*properties).namespaces.value.is_null() {
            (*properties).namespaces.value
        } else {
            RUSTCONV_WSTR_96A296D224F2.as_ptr()
        });
        return if !(*var).n1.n2.n3.bstrVal.is_null() { S_OK } else { E_OUTOFMEMORY };
    }

    if ((wcscmp(p, RUSTCONV_WSTR_943D618B831B.as_ptr())) == 0) {
        (*var).n1.n2.vt = VT_BOOL;
        (*var).n1.n2.n3.boolVal = if (*properties).prohibit_dtd != false { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }

    if ((wcscmp(p, RUSTCONV_WSTR_0CE55BCD5FCB.as_ptr())) == 0) {
        (*var).n1.n2.vt = VT_I4 as VARTYPE;
        (*var).n1.n2.n3.lVal = (*properties).max_element_depth;
        return S_OK;
    }

    if ((wcscmp(p, RUSTCONV_WSTR_FEB394045B2F.as_ptr())) == 0) {
        if (*properties).version < MSXML6 {
            return E_FAIL;
        }

        (*var).n1.n2.vt = VT_BOOL;
        (*var).n1.n2.n3.boolVal = if (*properties).normalize_attribute_values != false { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }

    return E_FAIL;
}

unsafe extern "system" fn domdoc_validateNode(iface: *mut IXMLDOMDocument3, node: *mut IXMLDOMNode, err: *mut *mut IXMLDOMParseError) -> HRESULT {
    let doc: *mut domdoc = impl_from_IXMLDOMDocument3(iface);

    /* TODO: check ready state */

    if node.is_null() || err.is_null() {
        return E_INVALIDARG;
    }

    return node_validate((*doc).node, node, err);
}
unsafe extern "system" fn domdoc_importNode(
    iface: *mut IXMLDOMDocument3,
    node: *mut IXMLDOMNode,
    deep: VARIANT_BOOL,
    clone: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p, %d, %p: stub\n", iface, node, deep, clone);
    E_NOTIMPL
}

unsafe extern "system" fn ConnectionPointContainer_QueryInterface(
    iface: *mut IConnectionPointContainer,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IConnectionPointContainer(iface);
    return IXMLDOMDocument3_QueryInterface(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface), riid, ppv);
}
unsafe extern "system" fn ConnectionPointContainer_AddRef(iface: *mut IConnectionPointContainer) -> ULONG {
    let doc: *mut domdoc = impl_from_IConnectionPointContainer(iface);
    return IXMLDOMDocument3_AddRef(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface));
}
unsafe extern "system" fn ConnectionPointContainer_Release(iface: *mut IConnectionPointContainer) -> ULONG {
    let doc: *mut domdoc = impl_from_IConnectionPointContainer(iface);
    return IXMLDOMDocument3_Release(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface));
}
unsafe extern "system" fn ConnectionPointContainer_EnumConnectionPoints(
    iface: *mut IConnectionPointContainer,
    ppEnum: *mut *mut IEnumConnectionPoints,
) -> HRESULT {
    FIXME!("%p, %p: stub\n", iface, ppEnum);
    E_NOTIMPL
}
unsafe extern "system" fn ConnectionPointContainer_FindConnectionPoint(
    iface: *mut IConnectionPointContainer,
    riid: *const IID,
    cp: *mut *mut IConnectionPoint,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IConnectionPointContainer(iface);
    let mut iter: *mut ConnectionPoint;

    *cp = core::ptr::null_mut();

    iter = (*doc).cp_list;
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

    CONNECT_E_NOCONNECTION
}
unsafe extern "system" fn ConnectionPoint_QueryInterface(
    iface: *mut IConnectionPoint,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false
        || IsEqualGUID!(&raw const IID_IConnectionPoint, riid) != false
    {
        *ppv = iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IConnectionPoint_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s\n", debugstr_guid(riid));
    E_NOINTERFACE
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
    let cp: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    let mut sink: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: usize;

    hr = IUnknown_QueryInterface(unk_sink, (*cp).iid, &mut sink as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    if (hr < 0) && !IsEqualGUID!(&IID_IPropertyNotifySink, (*cp).iid) {
        hr = IUnknown_QueryInterface(unk_sink, &IID_IDispatch, &mut sink as *mut *mut IUnknown as *mut *mut core::ffi::c_void);
    }
    if hr < 0 {
        return CONNECT_E_CANNOTCONNECT;
    }

    i = 0;
    while i < (*cp).count {
        if (*(*cp).sinks.add(i)).is_null() {
            break;
        }
        i += 1;
    }

    if i == (*cp).count {
        if array_reserve(
            &mut (*cp).sinks as *mut *mut *mut IUnknown as *mut *mut core::ffi::c_void,
            &mut (*cp).capacity,
            (*cp).count + 1,
            core::mem::size_of::<*mut IUnknown>(),
        ) == false
        {
            return E_OUTOFMEMORY;
        }
        (*cp).count += 1;
    }

    *(*cp).sinks.add(i) = sink;
    if !cookie.is_null() {
        *cookie = (i + 1) as DWORD;
    }

    S_OK
}

unsafe extern "system" fn ConnectionPoint_Unadvise(iface: *mut IConnectionPoint, cookie: DWORD) -> HRESULT {
    let cp: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);

    if cookie == 0 || cookie as size_t > (*cp).count || (*(*cp).sinks.offset(cookie.wrapping_sub(1) as isize)).is_null() {
        return CONNECT_E_NOCONNECTION;
    }

    IUnknown_Release(*(*cp).sinks.offset(cookie.wrapping_sub(1) as isize));
    *(*cp).sinks.offset(cookie.wrapping_sub(1) as isize) = core::ptr::null_mut();

    S_OK
}

unsafe extern "system" fn ConnectionPoint_EnumConnections(
    mut iface: *mut IConnectionPoint,
    mut ppEnum: *mut *mut IEnumConnections,
) -> HRESULT {
    let mut This: *mut ConnectionPoint = impl_from_IConnectionPoint(iface);
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "C" fn ConnectionPoint_Init(cp: *mut ConnectionPoint, doc: *mut domdoc, riid: *const IID) {
    (*cp).IConnectionPoint_iface.lpVtbl = &raw const ConnectionPointVtbl;
    (*cp).doc = doc;
    (*cp).iid = riid;
    (*cp).sinks = core::ptr::null_mut();
    (*cp).capacity = 0;
    (*cp).count = (*cp).capacity;

    (*cp).next = (*doc).cp_list;
    (*doc).cp_list = cp;

    (*cp).container = &raw mut (*doc).IConnectionPointContainer_iface;
}
unsafe extern "system" fn domdoc_ObjectWithSite_QueryInterface(iface: *mut IObjectWithSite, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let doc: *mut domdoc = impl_from_IObjectWithSite(iface);
    return IXMLDOMDocument3_QueryInterface(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface), riid, obj);
}
unsafe extern "system" fn domdoc_ObjectWithSite_AddRef(iface: *mut IObjectWithSite) -> ULONG {
    let doc: *mut domdoc = impl_from_IObjectWithSite(iface);
    return IXMLDOMDocument3_AddRef(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface));
}
unsafe extern "system" fn domdoc_ObjectWithSite_Release(iface: *mut IObjectWithSite) -> ULONG {
    let doc: *mut domdoc = impl_from_IObjectWithSite(iface);
    return IXMLDOMDocument3_Release(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface));
}
unsafe extern "system" fn domdoc_ObjectWithSite_GetSite(iface: *mut IObjectWithSite, iid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let doc: *mut domdoc = impl_from_IObjectWithSite(iface);

    if (*doc).site.is_null() {
        return E_FAIL;
    }

    IUnknown_QueryInterface((*doc).site, iid, obj)
}
unsafe extern "system" fn domdoc_ObjectWithSite_SetSite(iface: *mut IObjectWithSite, punk: *mut IUnknown) -> HRESULT {
    let doc: *mut domdoc = impl_from_IObjectWithSite(iface);

    if punk.is_null() {
        if !(*doc).site.is_null() {
            IUnknown_Release((*doc).site);
            (*doc).site = core::ptr::null_mut();
        }

        if !(*doc).base_uri.is_null() {
            IUri_Release((*doc).base_uri);
            (*doc).base_uri = core::ptr::null_mut();
        }

        return S_OK;
    }

    IUnknown_AddRef(punk);

    if !(*doc).site.is_null() {
        IUnknown_Release((*doc).site);
    }

    (*doc).site = punk;
    (*doc).base_uri = get_base_uri((*doc).site);

    return S_OK;
}

unsafe extern "system" fn domdoc_Safety_QueryInterface(
    iface: *mut IObjectSafety,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let doc: *mut domdoc = impl_from_IObjectSafety(iface);
    return IXMLDOMDocument3_QueryInterface(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface), riid, ppv);
}
unsafe extern "system" fn domdoc_Safety_AddRef(iface: *mut IObjectSafety) -> ULONG {
    let doc: *mut domdoc = impl_from_IObjectSafety(iface);
    return IXMLDOMDocument3_AddRef(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface));
}
unsafe extern "system" fn domdoc_Safety_Release(iface: *mut IObjectSafety) -> ULONG {
    let doc: *mut domdoc = impl_from_IObjectSafety(iface);
    return IXMLDOMDocument3_Release(core::ptr::addr_of_mut!((*doc).IXMLDOMDocument3_iface));
}

unsafe extern "system" fn domdoc_Safety_GetInterfaceSafetyOptions(iface: *mut IObjectSafety, riid: *const IID, supported: *mut DWORD, enabled: *mut DWORD) -> HRESULT {
    let doc: *mut domdoc = impl_from_IObjectSafety(iface);

    WINE_TRACE!("%p, %s, %p, %p.\n", iface, debugstr_guid(riid as *const _GUID), supported, enabled);

    if supported.is_null() || enabled.is_null() {
        return E_POINTER;
    }

    *supported = SAFETY_SUPPORTED_OPTIONS as DWORD;
    *enabled = (*doc).safeopt;

    return S_OK;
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
pub unsafe extern "C" fn dom_document_create(version: MSXML_VERSION, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut node: *mut domnode = core::ptr::null_mut::<domnode>();
    let mut hr: HRESULT = 0;

    *obj = core::ptr::null_mut();

    hr = domnode_create(NODE_DOCUMENT, core::ptr::null::<WCHAR>(), 0, core::ptr::null::<WCHAR>(), 0, core::ptr::null_mut::<domnode>(), &raw mut node);
    if hr < 0 {
        return hr;
    }
    (*node).__bindgen_anon_1.properties = domdoc_create_properties(version);

    hr = create_domdoc(node, obj as *mut *mut IUnknown);
    if hr < 0 {
        domnode_destroy_tree(node);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_domdoc(node: *mut domnode, obj: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut domdoc;

    *obj = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<domdoc>()) as _) as *mut domdoc;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMDocument3_iface.lpVtbl = &XMLDOMDocument3Vtbl as *const _ as *const IXMLDOMDocument3Vtbl;
    (*object).IPersistStreamInit_iface.lpVtbl = &xmldoc_IPersistStreamInit_VTable as *const _ as *const IPersistStreamInitVtbl;
    (*object).IObjectWithSite_iface.lpVtbl = &domdocObjectSite as *const _ as *const IObjectWithSiteVtbl;
    (*object).IObjectSafety_iface.lpVtbl = &domdocObjectSafetyVtbl as *const _ as *const IObjectSafetyVtbl;
    (*object).IConnectionPointContainer_iface.lpVtbl = &ConnectionPointContainerVtbl as *const _ as *const IConnectionPointContainerVtbl;
    (*object).refcount = 1 as LONG;
    (*object).async_ = VARIANT_TRUE;
    (*object).node = domnode_addref(node);

    ConnectionPoint_Init(&raw mut (*object).cp_dispatch, object as *mut domdoc, &raw const IID_IDispatch);
    ConnectionPoint_Init(&raw mut (*object).cp_propnotif, object as *mut domdoc, &raw const IID_IPropertyNotifySink);
    ConnectionPoint_Init(&raw mut (*object).cp_domdocevents, object as *mut domdoc, &raw const DIID_XMLDOMDocumentEvents);

    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMDocument3_iface as *mut IUnknown,
        &raw mut domdoc_dispex,
    );

    *obj = &raw mut (*object).IXMLDOMDocument3_iface as *mut IUnknown;

    return S_OK;
}

unsafe extern "system" fn docstream_QueryInterface(iface: *mut IStream, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let stream: *mut docstream = impl_from_IStream(iface);

    *obj = core::ptr::null_mut();

    if IsEqualGUID!(riid, &raw const IID_ISequentialStream) != false ||
            IsEqualGUID!(riid, &raw const IID_IStream) != false
    {
        *obj = iface as *mut core::ffi::c_void;
    }
    else if IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        return IXMLDOMDocument3_QueryInterface(&raw mut (*(*stream).doc).IXMLDOMDocument3_iface, riid, obj);
    }
    else
    {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);

    return S_OK;
}
unsafe extern "system" fn docstream_AddRef(iface: *mut IStream) -> ULONG {
    let stream: *mut docstream = impl_from_IStream(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*stream).refcount as *mut ::core::ffi::c_long) as ULONG;

    return refcount;
}
unsafe extern "system" fn docstream_Release(iface: *mut IStream) -> ULONG {
    let stream: *mut docstream = impl_from_IStream(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*stream).refcount as *mut ::core::ffi::c_long) as ULONG;
    let mut offset: LARGE_INTEGER = LARGE_INTEGER {
        QuadPart: 0,
    };
    let mut hr: HRESULT;

    if refcount == 0 {
        if (*stream).state == DOCSTREAM_STATE_WRITING as _
            && IsEqualGUID!(&raw mut (*stream).id, &raw mut (*(*stream).doc).stream_id) != false
        {
            offset.QuadPart = 0 as _;
            IStream_Seek((*stream).stream, offset, STREAM_SEEK_SET as _, core::ptr::null_mut());
            hr = domdoc_load_from_stream((*stream).doc, (*stream).stream as *mut ISequentialStream);
            if hr < 0 as _ {
                WARN!("Failed to parse stream, hr %#lx.\n", hr);
            }
        }

        IXMLDOMDocument3_Release(&raw mut (*(*stream).doc).IXMLDOMDocument3_iface);
        IStream_Release((*stream).stream);
        free(stream as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "C" fn docstream_save(stream: *mut docstream) -> HRESULT {
    let mut offset: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;

    /* Capture document contents once, and rewind. */
    if (*stream).state == DOCSTREAM_STATE_INITIAL
        && list_empty(&raw mut (*(*(*stream).doc).node).children) == 0
    {
        hr = node_save((*(*stream).doc).node, (*stream).stream as *mut ISequentialStream);

        offset.QuadPart = 0;
        IStream_Seek((*stream).stream, offset, STREAM_SEEK_SET, core::ptr::null_mut());

        (*stream).state = DOCSTREAM_STATE_READING;
    }

    hr
}

unsafe extern "system" fn docstream_Read(iface: *mut IStream, buffer: *mut core::ffi::c_void, size: ULONG, read_size: *mut ULONG) -> HRESULT {
    let stream: *mut docstream = impl_from_IStream(iface);
    let mut hr: HRESULT;

    hr = docstream_save(stream);
    if hr == S_OK && (*stream).state == DOCSTREAM_STATE_READING {
        return IStream_Read((*stream).stream, buffer, size, read_size);
    }

    return E_FAIL;
}
unsafe extern "system" fn docstream_Write(iface: *mut IStream, data: *const core::ffi::c_void, size: ULONG, written: *mut ULONG) -> HRESULT {
    let stream: *mut docstream = impl_from_IStream(iface);

    if (*stream).state == DOCSTREAM_STATE_INITIAL {
        node_unlink_children((*(*stream).doc).node);
        (*stream).state = DOCSTREAM_STATE_WRITING;
    }

    if (*stream).state == DOCSTREAM_STATE_WRITING {
        return IStream_Write((*stream).stream, data, size, written);
    }

    return S_OK;
}

unsafe extern "system" fn docstream_Seek(iface: *mut IStream, offset: LARGE_INTEGER, origin: DWORD, pos: *mut ULARGE_INTEGER) -> HRESULT {
    let stream: *mut docstream = impl_from_IStream(iface);

    if (*stream).state == DOCSTREAM_STATE_WRITING {
        if offset.QuadPart != 0 && origin == STREAM_SEEK_SET {
            return E_NOTIMPL;
        }
        return S_OK;
    }

    return IStream_Seek((*stream).stream, offset, origin, pos);
}
unsafe extern "system" fn docstream_SetSize(
    iface: *mut IStream,
    size: ULARGE_INTEGER,
) -> HRESULT {
    TRACE!("%p, %s.\n", iface, wine_dbgstr_longlong(size.QuadPart));
    E_NOTIMPL
}
unsafe extern "system" fn docstream_CopyTo(
    iface: *mut IStream,
    dest: *mut IStream,
    size: ULARGE_INTEGER,
    count: *mut ULARGE_INTEGER,
    written: *mut ULARGE_INTEGER,
) -> HRESULT {
    FIXME!("%p, %p, %s, %p, %p stub\n", iface, dest, wine_dbgstr_longlong(size.QuadPart), count, written);
    E_NOTIMPL
}
unsafe extern "system" fn docstream_Commit(iface: *mut IStream, flags: DWORD) -> HRESULT {
    FIXME!("%p, %#lx stub\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn docstream_Revert(iface: *mut IStream) -> HRESULT {
    FIXME!("%p stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn docstream_LockRegion(
    iface: *mut IStream,
    offset: ULARGE_INTEGER,
    size: ULARGE_INTEGER,
    lock_type: DWORD,
) -> HRESULT {
    FIXME!("%p, %s, %s, %#lx stub\n", iface, wine_dbgstr_longlong(offset.QuadPart), wine_dbgstr_longlong(size.QuadPart), lock_type);
    E_NOTIMPL
}
unsafe extern "system" fn docstream_UnlockRegion(
    iface: *mut IStream,
    offset: ULARGE_INTEGER,
    size: ULARGE_INTEGER,
    lock_type: DWORD,
) -> HRESULT {
    FIXME!("%p, %s, %s, %#lx stub\n", iface, wine_dbgstr_longlong(offset.QuadPart), wine_dbgstr_longlong(size.QuadPart), lock_type);
    E_NOTIMPL
}
unsafe extern "system" fn docstream_Stat(iface: *mut IStream, stat: *mut STATSTG, flags: DWORD) -> HRESULT {
    let stream: *mut docstream = impl_from_IStream(iface);
    let mut hr: HRESULT;

    if stat.is_null() {
        return STG_E_INVALIDPOINTER;
    }

    hr = docstream_save(stream);
    if hr == S_OK && (*stream).state == DOCSTREAM_STATE_READING {
        return IStream_Stat((*stream).stream, stat, flags);
    }

    memset(stat as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<STATSTG>());
    (*stat).type_ = STGTY_STREAM;
    return hr;
}
unsafe extern "system" fn docstream_Clone(
    iface: *mut IStream,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    TRACE!("%p, %p.\n", iface, ppstm);
    E_NOTIMPL
}

unsafe extern "C" fn create_docstream(
    doc: *mut domdoc,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut object: *mut docstream = core::ptr::null_mut::<docstream>();
    let mut hr: HRESULT = 0;

    *obj = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<docstream>()) as _) as *mut docstream;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IStream_iface.lpVtbl = &raw const docstream_vtbl;
    (*object).refcount = 1;
    hr = CreateStreamOnHGlobal(
        core::ptr::null_mut::<core::ffi::c_void>(),
        (TRUE) as BOOL,
        &raw mut (*object).stream,
    );
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    (*object).doc = doc;
    IXMLDOMDocument3_AddRef(&raw mut (*doc).IXMLDOMDocument3_iface);
    CoCreateGuid(&raw mut (*object).id);
    (*doc).stream_id = (*object).id;

    hr = IStream_QueryInterface(&raw mut (*object).IStream_iface, riid, obj);
    IStream_Release(&raw mut (*object).IStream_iface);

    hr
}

// COM vtable tables — generated from domdoc.c by vtbl_gen.py
/// domdoc.c:344 `static const IPersistStreamInitVtbl xmldoc_IPersistStreamInit_VTable`  (slot order: com-sys/bindgen_i386.rs)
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

/// domdoc.c:1966 `static const IXMLDOMDocument3Vtbl XMLDOMDocument3Vtbl`  (slot order: rust:types_amd64.rs)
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
    putref_documentElement: Some(domdoc_putref_documentElement),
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

/// domdoc.c:2108 `static const IConnectionPointContainerVtbl ConnectionPointContainerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ConnectionPointContainerVtbl: IConnectionPointContainerVtbl = IConnectionPointContainerVtbl {
    QueryInterface: Some(ConnectionPointContainer_QueryInterface),
    AddRef: Some(ConnectionPointContainer_AddRef),
    Release: Some(ConnectionPointContainer_Release),
    EnumConnectionPoints: Some(ConnectionPointContainer_EnumConnectionPoints),
    FindConnectionPoint: Some(ConnectionPointContainer_FindConnectionPoint),
};

/// domdoc.c:2236 `static const IConnectionPointVtbl ConnectionPointVtbl`  (slot order: com-sys/bindgen_i386.rs)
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

/// domdoc.c:2326 `static const IObjectWithSiteVtbl domdocObjectSite`  (slot order: com-sys/bindgen_i386.rs)
pub static domdocObjectSite: IObjectWithSiteVtbl = IObjectWithSiteVtbl {
    QueryInterface: Some(domdoc_ObjectWithSite_QueryInterface),
    AddRef: Some(domdoc_ObjectWithSite_AddRef),
    Release: Some(domdoc_ObjectWithSite_Release),
    SetSite: Some(domdoc_ObjectWithSite_SetSite),
    GetSite: Some(domdoc_ObjectWithSite_GetSite),
};

/// domdoc.c:2388 `static const IObjectSafetyVtbl domdocObjectSafetyVtbl`  (slot order: rust:types_amd64.rs)
pub static domdocObjectSafetyVtbl: IObjectSafetyVtbl = IObjectSafetyVtbl {
    QueryInterface: Some(domdoc_Safety_QueryInterface),
    AddRef: Some(domdoc_Safety_AddRef),
    Release: Some(domdoc_Safety_Release),
    GetInterfaceSafetyOptions: Some(domdoc_Safety_GetInterfaceSafetyOptions),
    SetInterfaceSafetyOptions: Some(domdoc_Safety_SetInterfaceSafetyOptions),
};

/// domdoc.c:2662 `static const IStreamVtbl docstream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static docstream_vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(docstream_QueryInterface),
    AddRef: Some(docstream_AddRef),
    Release: Some(docstream_Release),
    Read: Some(docstream_Read),
    Write: Some(docstream_Write),
    Seek: Some(docstream_Seek),
    SetSize: Some(docstream_SetSize),
    CopyTo: Some(docstream_CopyTo),
    Commit: Some(docstream_Commit),
    Revert: Some(docstream_Revert),
    LockRegion: Some(docstream_LockRegion),
    UnlockRegion: Some(docstream_UnlockRegion),
    Stat: Some(docstream_Stat),
    Clone: Some(docstream_Clone),
};
