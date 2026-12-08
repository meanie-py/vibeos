use crate::mshtml::conpoint::ConnectionPointContainer_Destroy;
use crate::mshtml::conpoint::ConnectionPointContainer_Init;
use crate::mshtml::hlink::HTMLDocument_Hlink_Init;
use crate::mshtml::conpoint::call_property_onchanged;
use crate::mshtml::pluginhost::detach_plugin_host;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::get_htmldoc_classinfo;
use crate::mshtml::task::get_task_target_magic;
use crate::mshtml::task::get_thread_hwnd;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use crate::mshtml::task::remove_target_tasks;
use crate::mshtml::editor::setup_edit_mode;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: core::ffi::c_int, fmt: *const core::ffi::c_char, ... );
    static __wine_dbch___default: *mut __wine_debug_channel;
}
extern "system" {
    fn debugstr_mshtml_guid(riid: *const GUID) -> *const ::core::ffi::c_char;
    fn NS_FAILED(res: nsresult) -> BOOL;
    fn strcmpW(a: LPCWSTR, b: LPCWSTR) -> i32;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub name: *const WCHAR,
    pub id: OLECMDID,
}

static mut copyW: [WCHAR; 5] = [
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut cutW: [WCHAR; 4] = [
    'c' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut fontnameW: [WCHAR; 9] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut fontsizeW: [WCHAR; 9] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut indentW: [WCHAR; 7] = [
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut insertorderedlistW: [WCHAR; 18] = [
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut insertunorderedlistW: [WCHAR; 20] = [
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut outdentW: [WCHAR; 8] = [
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut pasteW: [WCHAR; 6] = [
    'p' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut respectvisibilityindesignW: [WCHAR; 26] = [
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut command_names: [C2RustUnnamed_19; 10] = unsafe {
    [
        C2RustUnnamed_19 {
            name: &raw const copyW as *const WCHAR,
            id: OLECMDID_UNDO,
        },
        C2RustUnnamed_19 {
            name: &raw const cutW as *const WCHAR,
            id: OLECMDID_REDO,
        },
        C2RustUnnamed_19 {
            name: &raw const fontnameW as *const WCHAR,
            id: OLECMDID_CLEARSELECTION,
        },
        C2RustUnnamed_19 {
            name: &raw const fontsizeW as *const WCHAR,
            id: OLECMDID_ZOOM,
        },
        C2RustUnnamed_19 {
            name: &raw const indentW as *const WCHAR,
            id: 2186 as OLECMDID,
        },
        C2RustUnnamed_19 {
            name: &raw const insertorderedlistW as *const WCHAR,
            id: 2184 as OLECMDID,
        },
        C2RustUnnamed_19 {
            name: &raw const insertunorderedlistW as *const WCHAR,
            id: 2185 as OLECMDID,
        },
        C2RustUnnamed_19 {
            name: &raw const outdentW as *const WCHAR,
            id: 2187 as OLECMDID,
        },
        C2RustUnnamed_19 {
            name: &raw const pasteW as *const WCHAR,
            id: OLECMDID_SETPROGRESSPOS,
        },
        C2RustUnnamed_19 {
            name: &raw const respectvisibilityindesignW as *const WCHAR,
            id: 2405 as OLECMDID,
        },
    ]
};

static mut HTMLDocumentEvents_data: cp_static_data_t = unsafe {
    _cp_static_data_t {
        tid: HTMLDocumentEvents_tid,
        on_advise: Some(
            HTMLDocument_on_advise
                as unsafe extern "C" fn(*mut IUnknown, *mut cp_static_data_t) -> (),
        ),
        pass_event_arg: 0,
        id_cnt: 0,
        ids: ::core::ptr::null::<DISPID>() as *mut DISPID,
    }
};

static mut HTMLDocument_cpc: [cpc_entry_t; 5] = unsafe {
    [
        cpc_entry_t {
            riid: &raw const IID_IDispatch,
            desc: &raw const HTMLDocumentEvents_data as *mut cp_static_data_t,
        },
        cpc_entry_t {
            riid: &raw const IID_IPropertyNotifySink,
            desc: ::core::ptr::null::<cp_static_data_t>() as *mut cp_static_data_t,
        },
        cpc_entry_t {
            riid: &raw const DIID_HTMLDocumentEvents,
            desc: &raw const HTMLDocumentEvents_data as *mut cp_static_data_t,
        },
        cpc_entry_t {
            riid: &raw const DIID_HTMLDocumentEvents2,
            desc: ::core::ptr::null::<cp_static_data_t>() as *mut cp_static_data_t,
        },
        cpc_entry_t {
            riid: ::core::ptr::null::<IID>(),
            desc: ::core::ptr::null::<cp_static_data_t>() as *mut cp_static_data_t,
        },
    ]
};

static mut HTMLDocumentNode_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        value: None,
        get_dispid: None,
        invoke: Some(
            HTMLDocumentNode_invoke
                as unsafe extern "C" fn(
                    *mut DispatchEx,
                    DISPID,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                    *mut IServiceProvider,
                ) -> HRESULT,
        ),
        populate_props: None,
        get_event_target_ptr: None,
        bind_event: Some(
            HTMLDocumentNode_bind_event
                as unsafe extern "C" fn(*mut DispatchEx, ::core::ffi::c_int) -> (),
        ),
    }
};

static mut HTMLDocumentNode_iface_tids: [tid_t; 7] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLDocument2_tid,
    IHTMLDocument3_tid,
    IHTMLDocument4_tid,
    IHTMLDocument5_tid,
    NULL_tid,
];

static mut HTMLDocumentNode_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const HTMLDocumentNode_dispex_vtbl,
        disp_tid: DispHTMLDocument_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLDocumentNode_iface_tids as *const tid_t,
    }
};

static mut HTMLDocumentObj_iface_tids: [tid_t; 5] = [
    IHTMLDocument2_tid,
    IHTMLDocument3_tid,
    IHTMLDocument4_tid,
    IHTMLDocument5_tid,
    NULL_tid,
];

static mut HTMLDocumentObj_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLDocument_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLDocumentObj_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct CommandName {
    pub name: *const WCHAR,
    pub id: OLECMDID,
}

unsafe impl Sync for CommandName {}

const __WINE_DBCL_FIXME: __wine_debug_class = 4; // __WINE_DBCL_FIXME

static formatW: [WCHAR; 20] = [
    0x002Au16, 0x005B, 0x0069, 0x0064, 0x003D, 0x0025, 0x0073, 0x005D, 0x002C, 0x002A,
    0x005B, 0x006E, 0x0061, 0x006D, 0x0065, 0x003D, 0x0025, 0x0073, 0x005D, 0x0000,
];

const __WINE_DBCL_FIXME: __wine_debug_class = 1;
#[no_mangle]
pub unsafe extern "C" fn get_doc_elem_by_id(
    doc: *mut HTMLDocumentNode,
    id: *const WCHAR,
    ret: *mut *mut HTMLElement,
) -> HRESULT {
    let mut nsnode_list: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut nselem: *mut nsIDOMElement = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut id_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*doc).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(id_str), id as *const PRUnichar);
    /* get element by id attribute */
    nsres = nsIDOMHTMLDocument_GetElementById((*doc).nsdoc, core::ptr::addr_of_mut!(id_str), core::ptr::addr_of_mut!(nselem));
    if nsres < 0 {
        ERR!("GetElementById failed: %08x\n", nsres);
        nsAString_Finish(core::ptr::addr_of_mut!(id_str));
        return E_FAIL;
    }

    /* get first element by name attribute */
    nsres = nsIDOMHTMLDocument_GetElementsByName((*doc).nsdoc, core::ptr::addr_of_mut!(id_str), core::ptr::addr_of_mut!(nsnode_list));
    nsAString_Finish(core::ptr::addr_of_mut!(id_str));
    if nsres < 0 {
        ERR!("getElementsByName failed: %08x\n", nsres);
        if !nselem.is_null() {
            nsIDOMElement_Release(nselem);
        }
        return E_FAIL;
    }

    nsres = nsIDOMNodeList_Item(nsnode_list, 0, core::ptr::addr_of_mut!(nsnode));
    nsIDOMNodeList_Release(nsnode_list);
    assert!(nsres == NS_OK);

    if !nsnode.is_null() && !nselem.is_null() {
        let mut pos: UINT16 = 0;

        nsres = nsIDOMNode_CompareDocumentPosition(nsnode, nselem as *mut nsIDOMNode, core::ptr::addr_of_mut!(pos));
        if NS_FAILED(nsres) {
            nsIDOMNode_Release(nsnode);
            nsIDOMElement_Release(nselem);
            return E_FAIL;
        }

        if (pos & (DOCUMENT_POSITION_PRECEDING | DOCUMENT_POSITION_CONTAINS)) == 0 {
            nsIDOMElement_Release(nselem);
            nselem = core::ptr::null_mut();
        }
    }

    if !nsnode.is_null() {
        if nselem.is_null() {
            nsres = nsIDOMNode_QueryInterface(
                nsnode,
                core::ptr::addr_of!(IID_nsIDOMElement),
                core::ptr::addr_of_mut!(nselem) as *mut *mut core::ffi::c_void,
            );
            assert!(nsres == NS_OK);
        }
        nsIDOMNode_Release(nsnode);
    }

    if nselem.is_null() {
        *ret = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_elem(doc, nselem, ret);
    nsIDOMElement_Release(nselem);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn get_document_charset(mut doc: *mut HTMLDocumentNode) -> UINT {
    let mut charset_str: nsAString = core::mem::zeroed();
    let mut ret: UINT = 0;
    let mut nsres: nsresult = 0;

    if (*doc).charset != 0 {
        return (*doc).charset;
    }

    nsAString_Init(core::ptr::addr_of_mut!(charset_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLDocument_GetCharacterSet((*doc).nsdoc, core::ptr::addr_of_mut!(charset_str));
    if NS_SUCCEEDED(nsres) {
        let mut charset: *const PRUnichar = core::ptr::null::<PRUnichar>();

        nsAString_GetData(core::ptr::addr_of_mut!(charset_str), core::ptr::addr_of_mut!(charset));

        if *charset != 0 {
            let mut str: BSTR = SysAllocString(charset);
            ret = cp_from_charset_string(str);
            SysFreeString(str);
        }
    } else {
        ERR!("GetCharset failed: %08x\n", nsres);
    }
    nsAString_Finish(core::ptr::addr_of_mut!(charset_str));

    if ret == 0 {
        return CP_UTF8;
    }

    (*doc).charset = ret;
    return (*doc).charset;
}

unsafe extern "C" fn impl_from_IHTMLDocument2(
    iface: *mut IHTMLDocument2,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IHTMLDocument2_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn HTMLDocument_QueryInterface(iface: *mut IHTMLDocument2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn HTMLDocument_AddRef(iface: *mut IHTMLDocument2) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return htmldoc_addref(This);
}

unsafe extern "system" fn HTMLDocument_Release(iface: *mut IHTMLDocument2) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return htmldoc_release(This);
}

unsafe extern "system" fn HTMLDocument_GetTypeInfoCount(iface: *mut IHTMLDocument2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLDocument_GetTypeInfo(
    iface: *mut IHTMLDocument2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLDocument_GetIDsOfNames(iface: *mut IHTMLDocument2, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLDocument_Invoke(iface: *mut IHTMLDocument2, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLDocument_get_Script(iface: *mut IHTMLDocument2, p: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    *p = core::ptr::addr_of_mut!((*(*This).window).base.IHTMLWindow2_iface) as *mut IDispatch;
    IDispatch_AddRef(*p);
    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_all(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLElementCollection) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nselem: *mut nsIDOMElement = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetDocumentElement((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nselem));
    if NS_FAILED(nsres) {
        ERR!("GetDocumentElement failed: %08x\n", nsres);
        return E_FAIL;
    }

    if nselem.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_node(
        (*This).doc_node,
        nselem as *mut nsIDOMNode,
        TRUE,
        core::ptr::addr_of_mut!(node),
    );
    nsIDOMElement_Release(nselem);
    if hres < 0 {
        return hres;
    }

    *p = create_all_collection(node, TRUE);
    node_release(node);
    return hres;
}

unsafe extern "system" fn HTMLDocument_get_body(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nsbody: *mut nsIDOMHTMLElement = core::ptr::null_mut::<nsIDOMHTMLElement>();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut::<HTMLDOMNode>();
    let mut hres: HRESULT = 0;
    TRACE!("(%p)->(%p)\n", This, p);
    if !(*(*This).doc_node).nsdoc.is_null() {
        let mut nsres: nsresult = 0;
        nsres = nsIDOMHTMLDocument_GetBody(
            (*(*This).doc_node).nsdoc,
            core::ptr::addr_of_mut!(nsbody),
        );
        if NS_FAILED(nsres) {
            TRACE!("Could not get body: %08x\n", nsres);
            return E_UNEXPECTED;
        }
    }
    if nsbody.is_null() {
        *p = core::ptr::null_mut::<IHTMLElement>();
        return S_OK;
    }
    hres = get_node(
        (*This).doc_node,
        nsbody as *mut nsIDOMNode,
        TRUE,
        core::ptr::addr_of_mut!(node),
    );
    nsIDOMHTMLElement_Release(nsbody);
    if hres < 0 {
        return hres;
    }
    hres = IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface),
        core::ptr::addr_of!(IID_IHTMLElement),
        p as *mut *mut core::ffi::c_void,
    );
    node_release(node);
    return hres;
}

unsafe extern "system" fn HTMLDocument_get_activeElement(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLElement) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nselem: *mut nsIDOMElement = core::ptr::null_mut();
    let mut elem: *mut HTMLElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*(*This).doc_node).nsdoc.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    /*
     * NOTE: Gecko may return an active element even if the document is not visible.
     * IE returns NULL in this case.
     */
    nsres = nsIDOMHTMLDocument_GetActiveElement((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nselem));
    if NS_FAILED(nsres) {
        ERR!("GetActiveElement failed: %08x\n", nsres);
        return E_FAIL;
    }

    if nselem.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_elem((*This).doc_node, nselem, core::ptr::addr_of_mut!(elem));
    nsIDOMElement_Release(nselem);
    if hres < 0 {
        return hres;
    }

    *p = core::ptr::addr_of_mut!((*elem).IHTMLElement_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_images(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLElementCollection) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nscoll: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsres: nsresult;

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetImages((*(*This).doc_node).nsdoc, &mut nscoll);
    if NS_FAILED(nsres) {
        ERR!("GetImages failed: %08x\n", nsres);
        return E_FAIL;
    }

    if !nscoll.is_null() {
        *p = create_collection_from_htmlcol((*This).doc_node, nscoll);
        nsIDOMHTMLCollection_Release(nscoll);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_applets(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLElementCollection) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nscoll: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetApplets((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nscoll));
    if NS_FAILED(nsres) {
        ERR!("GetApplets failed: %08x\n", nsres);
        return E_FAIL;
    }

    if !nscoll.is_null() {
        *p = create_collection_from_htmlcol((*This).doc_node, nscoll);
        nsIDOMHTMLCollection_Release(nscoll);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_links(
    iface: *mut IHTMLDocument2,
    p: *mut *mut IHTMLElementCollection,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nscoll: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%p)\n", This, p);

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetLinks(
        (*(*This).doc_node).nsdoc,
        core::ptr::addr_of_mut!(nscoll),
    );
    if NS_FAILED(nsres) {
        ERR!("GetLinks failed: %08x\n", nsres);
        return E_FAIL;
    }

    if !nscoll.is_null() {
        *p = create_collection_from_htmlcol((*This).doc_node, nscoll);
        nsIDOMHTMLCollection_Release(nscoll);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_forms(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLElementCollection) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nscoll: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetForms((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nscoll));
    if NS_FAILED(nsres) {
        ERR!("GetForms failed: %08x\n", nsres);
        return E_FAIL;
    }

    if !nscoll.is_null() {
        *p = create_collection_from_htmlcol((*This).doc_node, nscoll);
        nsIDOMHTMLCollection_Release(nscoll);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_anchors(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLElementCollection) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nscoll: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsres: nsresult;

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetAnchors((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nscoll));
    if NS_FAILED(nsres) {
        ERR!("GetAnchors failed: %08x\n", nsres);
        return E_FAIL;
    }

    if !nscoll.is_null() {
        *p = create_collection_from_htmlcol((*This).doc_node, nscoll);
        nsIDOMHTMLCollection_Release(nscoll);
    }

    return S_OK;
}
unsafe extern "system" fn HTMLDocument_put_title(iface: *mut IHTMLDocument2, v: BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v);
    nsres = nsIDOMHTMLDocument_SetTitle((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    if NS_FAILED(nsres) {
        ERR!("SetTitle failed: %08x\n", nsres);
    }

    return S_OK;
}
unsafe extern "system" fn HTMLDocument_get_title(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut ret: *const PRUnichar = core::ptr::null();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null());
    nsres = nsIDOMHTMLDocument_GetTitle((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nsstr));
    if NS_SUCCEEDED(nsres) {
        nsAString_GetData(core::ptr::addr_of_mut!(nsstr), core::ptr::addr_of_mut!(ret));
        *p = SysAllocString(ret as *const OLECHAR);
    }
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));

    if NS_FAILED(nsres) {
        ERR!("GetTitle failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_scripts(
    iface: *mut IHTMLDocument2,
    p: *mut *mut IHTMLElementCollection,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nscoll: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetScripts((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nscoll));
    if NS_FAILED(nsres) {
        ERR!("GetImages failed: %08x\n", nsres);
        return E_FAIL;
    }

    if !nscoll.is_null() {
        *p = create_collection_from_htmlcol((*This).doc_node, nscoll);
        nsIDOMHTMLCollection_Release(nscoll);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDocument_put_designMode(iface: *mut IHTMLDocument2, v: BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut hres: HRESULT;

    static onW: [u16; 3] = [0x006Fu16, 0x006E, 0x0000];

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_designMode\0" as *const u8 as *const ::core::ffi::c_char,
            561 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }

    if strcmpiW(v, core::ptr::addr_of!(onW) as *const u16) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLDocument_put_designMode\0" as *const u8 as *const ::core::ffi::c_char,
                564 as ::core::ffi::c_int,
                b"Unsupported arg %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                debugstr_w(v as *const WCHAR),
            );
        }
        return E_NOTIMPL;
    }

    hres = setup_edit_mode((*This).doc_obj);
    if hres < 0 {
        return hres;
    }

    call_property_onchanged(
        &raw mut (*This).cp_container,
        DISPID_IHTMLDOCUMENT2_DESIGNMODE,
    );
    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_designMode(
    iface: *mut IHTMLDocument2,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    static mut szOff: [u16; 4] = [0x004Fu16, 0x0066, 0x0066, 0x0000];

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_get_designMode\0" as *const u8 as *const ::core::ffi::c_char,
            580 as ::core::ffi::c_int,
            b"(%p)->(%p) always returning Off\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if p.is_null() {
        return E_INVALIDARG;
    }
    *p = SysAllocString(core::ptr::addr_of!(szOff) as *const OLECHAR);
    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_selection(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLSelectionObject) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nsselection: *mut nsISelection = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    nsres = nsIDOMWindow_GetSelection((*(*This).window).nswindow, core::ptr::addr_of_mut!(nsselection));
    if NS_FAILED(nsres) {
        ERR!("GetSelection failed: %08x\n", nsres);
        return E_FAIL;
    }

    return HTMLSelectionObject_Create((*This).doc_node, nsselection, p);
}

unsafe extern "system" fn HTMLDocument_get_readyState(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_get_readyState\0" as *const u8 as *const ::core::ffi::c_char,
            612 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            p,
        );
    }
    if p.is_null() {
        return E_POINTER;
    }
    return get_readystate_string((*(*This).window).readystate, p);
}

unsafe extern "system" fn HTMLDocument_get_frames(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLFramesCollection2) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return IHTMLWindow2_get_frames(core::ptr::addr_of_mut!((*(*This).window).base.IHTMLWindow2_iface), p);
}

unsafe extern "system" fn HTMLDocument_get_embeds(
    iface: *mut IHTMLDocument2,
    p: *mut *mut IHTMLElementCollection,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if ((*__wine_dbch___default).flags as i32)
        & ((1 as i32) << (__WINE_DBCL_FIXME as i32))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument_get_embeds\0" as *const u8 as *const i8,
            632 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_plugins(
    iface: *mut IHTMLDocument2,
    p: *mut *mut IHTMLElementCollection,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    DPRINT1!("FIXME: (%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_put_alinkColor(iface: *mut IHTMLDocument2, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_alinkColor\0" as *const u8 as *const ::core::ffi::c_char,
            646 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_alinkColor(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_get_alinkColor\0" as *const u8 as *const ::core::ffi::c_char,
            653 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_put_bgColor(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_bgColor\0" as *const u8 as *const ::core::ffi::c_char,
            660 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    #[cfg(feature = "reactos")]
    return S_OK;
    #[cfg(not(feature = "reactos"))]
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_get_bgColor(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_get_bgColor\0" as *const u8 as *const ::core::ffi::c_char,
            671 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_put_fgColor(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_fgColor\0" as *const u8 as *const ::core::ffi::c_char,
            678 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_fgColor(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_put_linkColor(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_linkColor\0" as *const u8 as *const ::core::ffi::c_char,
            692 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_linkColor(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_put_vlinkColor(iface: *mut IHTMLDocument2, v: VARIANT) -> HRESULT {
    let mut v = v;
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_vlinkColor\0" as *const u8 as *const ::core::ffi::c_char,
            706 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_vlinkColor(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_referrer(
    iface: *mut IHTMLDocument2,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLDocument_get_referrer\0" as *const u8 as *const core::ffi::c_char,
            721 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    *p = core::ptr::null_mut::<OLECHAR>();
    return S_OK;
}
unsafe extern "system" fn HTMLDocument_get_location(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLLocation) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    TRACE!("(%p)->(%p)\n", This, p);

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    return IHTMLWindow2_get_location(core::ptr::addr_of_mut!((*(*This).window).base.IHTMLWindow2_iface), p);
}

unsafe extern "system" fn HTMLDocument_get_lastModified(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_put_URL(iface: *mut IHTMLDocument2, v: BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    if (*This).window.is_null() {
        return E_FAIL;
    }

    return navigate_url((*This).window, v, (*(*This).window).uri, BINDING_NAVIGATED);
}

unsafe extern "system" fn HTMLDocument_get_URL(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    static mut about_blank_url: [WCHAR; 12] = [
    0x0061u16, 0x0062, 0x006F, 0x0075, 0x0074, 0x003A, 0x0062, 0x006C, 0x0061, 0x006E,
    0x006B, 0x0000,
];
    *p = SysAllocString(if !(*(*This).window).url.is_null() {
        (*(*This).window).url as *const OLECHAR
    } else {
        core::ptr::addr_of!(about_blank_url) as *const OLECHAR
    });
    return if !(*p).is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "system" fn HTMLDocument_put_domain(iface: *mut IHTMLDocument2, v: BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_domain(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut hres: HRESULT;

    if (*This).window.is_null() || (*(*This).window).uri.is_null() {
        return E_FAIL;
    }

    hres = IUri_GetHost((*(*This).window).uri, p);
    return if hres < 0 { hres } else { S_OK };
}

unsafe extern "system" fn HTMLDocument_put_cookie(iface: *mut IHTMLDocument2, v: BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut bret: BOOL = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_cookie\0" as *const u8 as *const ::core::ffi::c_char,
            803 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    bret = InternetSetCookieExW(
        (*(*This).window).url as LPCWSTR,
        core::ptr::null::<WCHAR>(),
        v as LPCWSTR,
        0 as DWORD,
        0 as DWORD_PTR,
    ) as BOOL;
    if bret == 0 {
        let err: DWORD = GetLastError();
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLDocument_put_cookie\0" as *const u8 as *const ::core::ffi::c_char,
                807 as ::core::ffi::c_int,
                b"InternetSetCookieExW failed: %u\n\0" as *const u8 as *const ::core::ffi::c_char,
                err,
            );
        }
        return HRESULT_FROM_WIN32(err as ::core::ffi::c_ulong) as HRESULT;
    }
    return S_OK as HRESULT;
}

unsafe extern "system" fn HTMLDocument_get_cookie(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut size: DWORD;
    let mut bret: BOOL;

    size = 0;
    bret = InternetGetCookieExW(
        (*(*This).window).url,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(size),
        0,
        core::ptr::null_mut(),
    );
    if bret == 0 {
        match GetLastError() {
            ERROR_INSUFFICIENT_BUFFER => {}
            ERROR_NO_MORE_ITEMS => {
                *p = core::ptr::null_mut();
                return S_OK;
            }
            _ => {
                FIXME!("InternetGetCookieExW failed: %u\n", GetLastError());
                return HRESULT_FROM_WIN32(GetLastError());
            }
        }
    }

    if size == 0 {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    *p = SysAllocStringLen(
        core::ptr::null_mut(),
        (size / (core::mem::size_of::<WCHAR>() as DWORD) - 1) as UINT,
    );
    if (*p).is_null() {
        return E_OUTOFMEMORY;
    }

    bret = InternetGetCookieExW(
        (*(*This).window).url,
        core::ptr::null_mut(),
        *p,
        core::ptr::addr_of_mut!(size),
        0,
        core::ptr::null_mut(),
    );
    if bret == 0 {
        ERR!("InternetGetCookieExW failed: %u\n", GetLastError());
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDocument_put_expando(iface: *mut IHTMLDocument2, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    FIXME!("(%p)->(%x)\n", This, v as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_expando(iface: *mut IHTMLDocument2, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_put_charset(
    iface: *mut IHTMLDocument2,
    v: BSTR,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_charset\0" as *const u8 as *const ::core::ffi::c_char,
            872 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_charset(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut charset_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if (*(*This).doc_node).nsdoc.is_null() {
        return E_FAIL;
    }

    nsAString_Init(core::ptr::addr_of_mut!(charset_str), core::ptr::null_mut());
    nsres = nsIDOMHTMLDocument_GetCharacterSet((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(charset_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(charset_str), p);
}

unsafe extern "system" fn HTMLDocument_put_defaultCharset(
    iface: *mut IHTMLDocument2,
    v: BSTR,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_defaultCharset\0" as *const u8 as *const ::core::ffi::c_char,
            897 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_defaultCharset(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0".as_ptr() as *const i8,
            b"HTMLDocument_get_defaultCharset\0".as_ptr() as *const i8,
            904i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_mimeType(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_get_mimeType\0" as *const u8 as *const ::core::ffi::c_char,
            911 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_fileSize(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_get_fileCreatedDate(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_get_fileCreatedDate\0" as *const u8 as *const ::core::ffi::c_char,
            925 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_fileModifiedDate(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let _ = This;
    let _ = p;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_get_fileUpdatedDate(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_get_fileUpdatedDate\0" as *const u8 as *const ::core::ffi::c_char,
            939 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_security(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_protocol(iface: *mut IHTMLDocument2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_nameProp(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_get_nameProp\0" as *const u8 as *const ::core::ffi::c_char,
            960 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn document_write(This: *mut HTMLDocument, psarray: *mut SAFEARRAY, ln: BOOL) -> HRESULT {
    let mut var: *mut VARIANT = core::ptr::null_mut();
    let mut tmp: VARIANT = core::mem::zeroed();
    let mut jsctx: *mut JSContext = core::ptr::null_mut();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut i: ULONG = 0;
    let mut argc: ULONG = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED as HRESULT;
    }

    if psarray.is_null() {
        return S_OK as HRESULT;
    }

    if (*psarray).cDims as i32 != 1 as i32 {
        return E_INVALIDARG as HRESULT;
    }

    hres = SafeArrayAccessData(psarray, &raw mut var as *mut *mut core::ffi::c_void);
    if hres < 0 as HRESULT {
        WARN!("SafeArrayAccessData failed: %08x\n", hres);
        return hres;
    }

    V_VT(&raw mut tmp) = VT_EMPTY as VARTYPE;

    jsctx = get_context_from_document((*(*This).doc_node).nsdoc);
    argc = (*psarray).rgsabound[0 as usize].cElements;
    i = 0 as ULONG;
    while i < argc {
        if V_VT(var.offset(i as isize)) as i32 == VT_BSTR as i32 {
            nsAString_InitDepend(&raw mut nsstr, V_BSTR(var.offset(i as isize)));
        } else {
            hres = VariantChangeTypeEx(
                &raw mut tmp,
                var.offset(i as isize),
                MAKELCID(MAKELANGID(LANG_ENGLISH, SUBLANG_ENGLISH_US), SORT_DEFAULT),
                0 as USHORT,
                VT_BSTR as VARTYPE,
            );
            if hres < 0 as HRESULT {
                WARN!("Could not convert %s to string\n", debugstr_variant(var.offset(i as isize)));
                break;
            }
            nsAString_InitDepend(&raw mut nsstr, V_BSTR(&raw mut tmp));
        }

        if ln == 0 || i != argc.wrapping_sub(1 as ULONG) {
            nsres = nsIDOMHTMLDocument_Write((*(*This).doc_node).nsdoc, &raw mut nsstr, jsctx);
        } else {
            nsres = nsIDOMHTMLDocument_Writeln((*(*This).doc_node).nsdoc, &raw mut nsstr, jsctx);
        }
        nsAString_Finish(&raw mut nsstr);
        if V_VT(var.offset(i as isize)) != VT_BSTR as VARTYPE {
            VariantClear(&raw mut tmp);
        }
        if NS_FAILED(nsres) {
            ERR!("Write failed: %08x\n", nsres);
            hres = E_FAIL as HRESULT;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }

    SafeArrayUnaccessData(psarray);

    return hres;
}
unsafe extern "system" fn HTMLDocument_write(iface: *mut IHTMLDocument2, psarray: *mut SAFEARRAY) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0".as_ptr() as *const i8,
            b"HTMLDocument_write\0".as_ptr() as *const i8,
            1031i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            iface,
            psarray,
        );
    }
    return document_write(This, psarray, FALSE);
}

unsafe extern "system" fn HTMLDocument_writeln(iface: *mut IHTMLDocument2, psarray: *mut SAFEARRAY) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return document_write(This, psarray, TRUE);
}

unsafe extern "system" fn HTMLDocument_open(iface: *mut IHTMLDocument2, url: BSTR, mut name: VARIANT, mut features: VARIANT, mut replace: VARIANT, pomWindowResult: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut tmp: *mut nsISupports = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    static text_htmlW: [WCHAR; 10] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x002F, 0x0068, 0x0074, 0x006D, 0x006C, 0x0000];

    if (*(*This).doc_node).nsdoc.is_null() {
        ERR!("!nsdoc\n");
        return E_NOTIMPL;
    }

    if url.is_null()
        || strcmpW(url as *const WCHAR, core::ptr::addr_of!(text_htmlW) as *const WCHAR) != 0
        || V_VT(core::ptr::addr_of_mut!(name)) != VT_ERROR
        || V_VT(core::ptr::addr_of_mut!(features)) != VT_ERROR
        || V_VT(core::ptr::addr_of_mut!(replace)) != VT_ERROR
    {
        FIXME!("unsupported args\n");
    }

    nsres = nsIDOMHTMLDocument_Open(
        (*(*This).doc_node).nsdoc,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::null(),
        get_context_from_document((*(*This).doc_node).nsdoc),
        0,
        core::ptr::addr_of_mut!(tmp),
    );
    if NS_FAILED(nsres) {
        ERR!("Open failed: %08x\n", nsres);
        return E_FAIL;
    }

    if !tmp.is_null() {
        nsISupports_Release(tmp);
    }

    *pomWindowResult = core::ptr::addr_of_mut!((*(*This).window).base.IHTMLWindow2_iface) as *mut IDispatch;
    IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*(*This).window).base.IHTMLWindow2_iface));
    return S_OK;
}

unsafe extern "system" fn HTMLDocument_close(iface: *mut IHTMLDocument2) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nsres: nsresult = 0;

    if (*(*This).doc_node).nsdoc.is_null() {
        ERR!("!nsdoc\n");
        return E_NOTIMPL;
    }

    nsres = nsIDOMHTMLDocument_Close((*(*This).doc_node).nsdoc);
    if NS_FAILED(nsres) {
        ERR!("Close failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDocument_clear(iface: *mut IHTMLDocument2) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLDocument_Clear((*(*This).doc_node).nsdoc);
    if NS_FAILED(nsres) {
        ERR!("Clear failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn cmdid_from_string(str: *const WCHAR, cmdid: *mut OLECMDID) -> BOOL {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_19; 10]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_19>() as usize)
    {
        if strcmpiW(command_names[i as usize].name, str) == 0 {
            *cmdid = command_names[i as usize].id;
            return TRUE;
        }
        i += 1;
    }
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"cmdid_from_string\0" as *const u8 as *const ::core::ffi::c_char,
            1166 as ::core::ffi::c_int,
            b"Unknown command %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            debugstr_w(str),
        );
    }
    return FALSE;
}

unsafe extern "system" fn HTMLDocument_queryCommandSupported(
    iface: *mut IHTMLDocument2,
    cmdID: BSTR,
    pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let _ = (This, cmdID, pfRet);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_queryCommandEnabled(
    iface: *mut IHTMLDocument2,
    cmdID: BSTR,
    pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_queryCommandEnabled\0" as *const u8 as *const ::core::ffi::c_char,
            1182 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(cmdID as *const WCHAR),
            pfRet,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_queryCommandState(
    mut iface: *mut IHTMLDocument2,
    mut cmdID: BSTR,
    mut pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_queryCommandState\0" as *const u8 as *const ::core::ffi::c_char,
            1190 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(cmdID as *const WCHAR),
            pfRet,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_queryCommandIndeterm(iface: *mut IHTMLDocument2, cmdID: BSTR, pfRet: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_queryCommandText(
    iface: *mut IHTMLDocument2,
    cmdID: BSTR,
    pfRet: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0".as_ptr() as *const i8,
            b"HTMLDocument_queryCommandText\0".as_ptr() as *const i8,
            1206i32,
            b"(%p)->(%s %p)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(cmdID as *const WCHAR),
            pfRet,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_queryCommandValue(
    mut iface: *mut IHTMLDocument2,
    mut cmdID: BSTR,
    mut pfRet: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_queryCommandValue\0" as *const u8 as *const ::core::ffi::c_char,
            1214 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(cmdID as *const WCHAR),
            pfRet,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_execCommand(iface: *mut IHTMLDocument2, cmdID: BSTR, showUI: VARIANT_BOOL, value: VARIANT, pfRet: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut cmdid: OLECMDID = 0 as OLECMDID;
    let mut ret: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT = 0;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_execCommand\0" as *const u8 as *const ::core::ffi::c_char,
            1226 as ::core::ffi::c_int,
            b"(%p)->(%s %x %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(cmdID as *const WCHAR),
            showUI as ::core::ffi::c_int,
            debugstr_variant(core::ptr::addr_of_mut!(value)),
            pfRet,
        );
    }

    if cmdid_from_string(cmdID as *const WCHAR, core::ptr::addr_of_mut!(cmdid)) == 0 {
        return OLECMDERR_E_NOTSUPPORTED;
    }

    ret.n1.n2.vt = VT_EMPTY as VARTYPE;
    hres = IOleCommandTarget_Exec(
        core::ptr::addr_of_mut!((*This).IOleCommandTarget_iface),
        CGID_MSHTML as *const GUID,
        cmdid as DWORD,
        (if showUI != 0 {
            0
        } else {
            OLECMDEXECOPT_DONTPROMPTUSER
        }) as DWORD,
        core::ptr::addr_of_mut!(value),
        core::ptr::addr_of_mut!(ret),
    );
    if hres < 0 {
        return hres;
    }

    if ret.n1.n2.vt != VT_EMPTY as VARTYPE {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLDocument_execCommand\0" as *const u8 as *const ::core::ffi::c_char,
                1238 as ::core::ffi::c_int,
                b"Handle ret %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                debugstr_variant(core::ptr::addr_of_mut!(ret)),
            );
        }
        VariantClear(core::ptr::addr_of_mut!(ret));
    }

    *pfRet = VARIANT_TRUE as VARIANT_BOOL;
    return S_OK;
}
unsafe extern "system" fn HTMLDocument_execCommandShowHelp(
    iface: *mut IHTMLDocument2,
    cmdID: BSTR,
    pfRet: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_execCommandShowHelp\0" as *const u8 as *const ::core::ffi::c_char,
            1250 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(cmdID as *const WCHAR),
            pfRet,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_createElement(
    iface: *mut IHTMLDocument2,
    eTag: BSTR,
    newElem: *mut *mut IHTMLElement,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut elem: *mut HTMLElement = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!("(%p)->(%s %p)\n", This, debugstr_w(eTag as *const WCHAR), newElem);

    hres = create_element((*This).doc_node, eTag, core::ptr::addr_of_mut!(elem));
    if hres < 0 {
        return hres;
    }

    *newElem = core::ptr::addr_of_mut!((*elem).IHTMLElement_iface);
    return S_OK;
}
unsafe extern "system" fn HTMLDocument_put_onhelp(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onhelp\0" as *const u8 as *const ::core::ffi::c_char,
            1274 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_get_onhelp(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument_get_onhelp\0" as *const u8 as *const i8,
            1281 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_put_onclick(iface: *mut IHTMLDocument2, v: VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return set_doc_event(This, EVENTID_CLICK, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLDocument_get_onclick(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_get_onclick\0" as *const u8 as *const ::core::ffi::c_char,
            1298 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_doc_event(This, EVENTID_CLICK, p);
}

unsafe extern "system" fn HTMLDocument_put_ondblclick(iface: *mut IHTMLDocument2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_ondblclick\0" as *const u8 as *const ::core::ffi::c_char,
            1307 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_doc_event(This, EVENTID_DBLCLICK, &raw mut v);
}

unsafe extern "system" fn HTMLDocument_get_ondblclick(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return get_doc_event(This, EVENTID_DBLCLICK, p);
}
unsafe extern "system" fn HTMLDocument_put_onkeyup(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onkeyup\0" as *const u8 as *const ::core::ffi::c_char,
            1325 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_doc_event(This, EVENTID_KEYUP, &raw mut v);
}

unsafe extern "system" fn HTMLDocument_get_onkeyup(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return get_doc_event(This, EVENTID_KEYUP, p);
}
unsafe extern "system" fn HTMLDocument_put_onkeydown(mut iface: *mut IHTMLDocument2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut v));
    return set_doc_event(This, EVENTID_KEYDOWN, &raw mut v);
}

unsafe extern "system" fn HTMLDocument_get_onkeydown(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return get_doc_event(This, EVENTID_KEYDOWN, p);
}

unsafe extern "system" fn HTMLDocument_put_onkeypress(iface: *mut IHTMLDocument2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onkeypress\0" as *const u8 as *const ::core::ffi::c_char,
            1361 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_doc_event(This, EVENTID_KEYPRESS, &raw mut v);
}

unsafe extern "system" fn HTMLDocument_get_onkeypress(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return get_doc_event(This, EVENTID_KEYPRESS, p);
}

unsafe extern "system" fn HTMLDocument_put_onmouseup(iface: *mut IHTMLDocument2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onmouseup\0" as *const u8 as *const ::core::ffi::c_char,
            1379 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_doc_event(This, EVENTID_MOUSEUP, &raw mut v);
}

unsafe extern "system" fn HTMLDocument_get_onmouseup(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return get_doc_event(This, EVENTID_MOUSEUP, p);
}

unsafe extern "system" fn HTMLDocument_put_onmousedown(iface: *mut IHTMLDocument2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(v)));
    return set_doc_event(This, EVENTID_MOUSEDOWN, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLDocument_get_onmousedown(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return get_doc_event(This, EVENTID_MOUSEDOWN, p);
}

unsafe extern "system" fn HTMLDocument_put_onmousemove(iface: *mut IHTMLDocument2, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return set_doc_event(This, EVENTID_MOUSEMOVE, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLDocument_get_onmousemove(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument_get_onmousemove\0" as *const u8 as *const i8,
            1424 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_doc_event(This, EVENTID_MOUSEMOVE, p);
}

unsafe extern "system" fn HTMLDocument_put_onmouseout(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onmouseout\0" as *const u8 as *const ::core::ffi::c_char,
            1433 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_doc_event(This, EVENTID_MOUSEOUT, &raw mut v);
}

unsafe extern "system" fn HTMLDocument_get_onmouseout(
    iface: *mut IHTMLDocument2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument_get_onmouseout\0" as *const u8 as *const i8,
            1442i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_doc_event(This, EVENTID_MOUSEOUT, p);
}

unsafe extern "system" fn HTMLDocument_put_onmouseover(iface: *mut IHTMLDocument2, mut v: VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return set_doc_event(This, EVENTID_MOUSEOVER, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLDocument_get_onmouseover(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return get_doc_event(This, EVENTID_MOUSEOVER, p);
}

unsafe extern "system" fn HTMLDocument_put_onreadystatechange(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onreadystatechange\0" as *const u8 as *const ::core::ffi::c_char,
            1469 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_doc_event(This, EVENTID_READYSTATECHANGE, core::ptr::addr_of_mut!(v));
}
unsafe extern "system" fn HTMLDocument_get_onreadystatechange(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument_get_onreadystatechange\0" as *const u8 as *const i8,
            1478 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return get_doc_event(This, EVENTID_READYSTATECHANGE, p);
}

unsafe extern "system" fn HTMLDocument_put_onafterupdate(iface: *mut IHTMLDocument2, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    DPRINT1!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(v)));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_onafterupdate(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_put_onrowexit(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onrowexit\0" as *const u8 as *const ::core::ffi::c_char,
            1500 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_onrowexit(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument_get_onrowexit\0" as *const u8 as *const i8,
            1507i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_put_onrowenter(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (((*__wine_dbch___default).flags as ::core::ffi::c_int)
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_FIXME as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onrowenter\0" as *const u8 as *const ::core::ffi::c_char,
            1514 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_get_onrowenter(
    mut iface: *mut IHTMLDocument2,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if ((*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument_get_onrowenter\0" as *const u8 as *const i8,
            1521 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_put_ondragstart(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_ondragstart\0" as *const u8 as *const ::core::ffi::c_char,
            1529 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_doc_event(This, EVENTID_DRAGSTART, &raw mut v);
}

unsafe extern "system" fn HTMLDocument_get_ondragstart(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_doc_event(This, EVENTID_DRAGSTART, p);
}

unsafe extern "system" fn HTMLDocument_put_onselectstart(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onselectstart\0" as *const u8 as *const ::core::ffi::c_char,
            1547 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return set_doc_event(This, EVENTID_SELECTSTART, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLDocument_get_onselectstart(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    return get_doc_event(This, EVENTID_SELECTSTART, p);
}
unsafe extern "system" fn HTMLDocument_elementFromPoint(
    mut iface: *mut IHTMLDocument2,
    mut x: LONG,
    mut y: LONG,
    mut elementHit: *mut *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nselem: *mut nsIDOMElement = core::ptr::null_mut::<nsIDOMElement>();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut::<HTMLDOMNode>();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIDOMHTMLDocument_ElementFromPoint(
        (*(*This).doc_node).nsdoc,
        x as f32,
        y as f32,
        core::ptr::addr_of_mut!(nselem),
    );
    if NS_FAILED(nsres) {
        ERR!("ElementFromPoint failed: %08x\n", nsres);
        return E_FAIL;
    }

    if nselem.is_null() {
        *elementHit = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_node(
        (*This).doc_node,
        nselem as *mut nsIDOMNode,
        TRUE,
        core::ptr::addr_of_mut!(node),
    );
    nsIDOMElement_Release(nselem);
    if hres < 0 {
        return hres;
    }

    hres = IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface),
        core::ptr::addr_of!(IID_IHTMLElement),
        elementHit as *mut *mut core::ffi::c_void,
    );
    node_release(node);
    return hres;
}

unsafe extern "system" fn HTMLDocument_get_parentWindow(iface: *mut IHTMLDocument2, p: *mut *mut IHTMLWindow2) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    *p = core::ptr::addr_of_mut!((*(*This).window).base.IHTMLWindow2_iface);
    IHTMLWindow2_AddRef(*p);
    return S_OK;
}

unsafe extern "system" fn HTMLDocument_get_styleSheets(
    iface: *mut IHTMLDocument2,
    p: *mut *mut IHTMLStyleSheetsCollection,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut nsstylelist: *mut nsIDOMStyleSheetList = core::ptr::null_mut();
    let mut nsres: nsresult;

    *p = core::ptr::null_mut();

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetStyleSheets((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nsstylelist));
    if NS_FAILED(nsres) {
        ERR!("GetStyleSheets failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = HTMLStyleSheetsCollection_Create(nsstylelist);
    nsIDOMStyleSheetList_Release(nsstylelist);

    return S_OK;
}
unsafe extern "system" fn HTMLDocument_put_onbeforeupdate(iface: *mut IHTMLDocument2, v: VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_get_onbeforeupdate(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    #[allow(unused_variables)]
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    #[allow(unused_variables)]
    let _ = p;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_put_onerrorupdate(
    mut iface: *mut IHTMLDocument2,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument_put_onerrorupdate\0" as *const u8 as *const ::core::ffi::c_char,
            1649 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument_get_onerrorupdate(iface: *mut IHTMLDocument2, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument_toString(iface: *mut IHTMLDocument2, String: *mut BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);

    static mut objectW: [u16; 9] = [0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x005D, 0x0000];

    if String.is_null() {
        return E_INVALIDARG;
    }

    *String = SysAllocString(core::ptr::addr_of!(objectW) as *const u16);
    return if !(*String).is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "system" fn HTMLDocument_createStyleSheet(
    iface: *mut IHTMLDocument2,
    bstrHref: BSTR,
    lIndex: LONG,
    ppnewStyleSheet: *mut *mut IHTMLStyleSheet,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface);
    let mut head_elem: *mut nsIDOMHTMLHeadElement = core::ptr::null_mut();
    let mut style_elem: *mut IHTMLStyleElement = core::ptr::null_mut();
    let mut elem: *mut HTMLElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    static styleW: [u16; 6] = [0x0073u16, 0x0074, 0x0079, 0x006C, 0x0065, 0x0000];

    if (*(*This).doc_node).nsdoc.is_null() {
        return E_NOTIMPL;
    }

    if lIndex != -1 {
        FIXME!("Unsupported lIndex %d\n", lIndex);
    }

    if !bstrHref.is_null() && *bstrHref != 0 {
        FIXME!("semi-stub for href %s\n", debugstr_w(bstrHref as *const u16));
        *ppnewStyleSheet = HTMLStyleSheet_Create(core::ptr::null_mut());
        return S_OK;
    }

    hres = create_element(
        (*This).doc_node,
        core::ptr::addr_of!(styleW) as *const u16,
        core::ptr::addr_of_mut!(elem),
    );
    if hres < 0 {
        return hres;
    }

    nsres = nsIDOMHTMLDocument_GetHead(
        (*(*This).doc_node).nsdoc,
        core::ptr::addr_of_mut!(head_elem),
    );
    if NS_SUCCEEDED(nsres) != 0 {
        let mut head_node: *mut nsIDOMNode = core::ptr::null_mut();
        let mut tmp_node: *mut nsIDOMNode = core::ptr::null_mut();

        nsres = nsIDOMHTMLHeadElement_QueryInterface(
            head_elem,
            core::ptr::addr_of!(IID_nsIDOMNode),
            core::ptr::addr_of_mut!(head_node) as *mut *mut core::ffi::c_void,
        );
        nsIDOMHTMLHeadElement_Release(head_elem);
        assert(nsres == NS_OK);

        nsres = nsIDOMNode_AppendChild(
            head_node,
            (*elem).node.nsnode,
            core::ptr::addr_of_mut!(tmp_node),
        );
        nsIDOMNode_Release(head_node);
        if NS_SUCCEEDED(nsres) != 0 && !tmp_node.is_null() {
            nsIDOMNode_Release(tmp_node);
        }
    }
    if NS_FAILED(nsres) != 0 {
        IHTMLElement_Release(core::ptr::addr_of_mut!((*elem).IHTMLElement_iface));
        return E_FAIL;
    }

    hres = IHTMLElement_QueryInterface(
        core::ptr::addr_of_mut!((*elem).IHTMLElement_iface),
        core::ptr::addr_of!(IID_IHTMLStyleElement),
        core::ptr::addr_of_mut!(style_elem) as *mut *mut core::ffi::c_void,
    );
    assert(hres == S_OK);
    IHTMLElement_Release(core::ptr::addr_of_mut!((*elem).IHTMLElement_iface));

    hres = IHTMLStyleElement_get_styleSheet(style_elem, ppnewStyleSheet);
    IHTMLStyleElement_Release(style_elem);
    return hres;
}

unsafe extern "C" fn impl_from_IHTMLDocument3(
    iface: *mut IHTMLDocument3,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IHTMLDocument3_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn HTMLDocument3_QueryInterface(iface: *mut IHTMLDocument3, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn HTMLDocument3_AddRef(iface: *mut IHTMLDocument3) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn HTMLDocument3_Release(iface: *mut IHTMLDocument3) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn HTMLDocument3_GetTypeInfoCount(
    mut iface: *mut IHTMLDocument3,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*This).IDispatchEx_iface, pctinfo);
}

unsafe extern "system" fn HTMLDocument3_GetTypeInfo(iface: *mut IHTMLDocument3, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLDocument3_GetIDsOfNames(iface: *mut IHTMLDocument3, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn HTMLDocument3_Invoke(iface: *mut IHTMLDocument3, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLDocument3_releaseCapture(iface: *mut IHTMLDocument3) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument3_releaseCapture\0" as *const u8 as *const i8,
            1912i32,
            b"(%p)\n\0" as *const u8 as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_recalc(iface: *mut IHTMLDocument3, fForce: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);

    WARN!("(%p)->(%x)\n", This, fForce);

    /* Doing nothing here should be fine for us. */
    return S_OK;
}

unsafe extern "system" fn HTMLDocument3_createTextNode(
    iface: *mut IHTMLDocument3,
    text: BSTR,
    newTextNode: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    let mut nstext: *mut nsIDOMText = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut text_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(text_str), text as *const PRUnichar);
    nsres = nsIDOMHTMLDocument_CreateTextNode(
        (*(*This).doc_node).nsdoc,
        core::ptr::addr_of_mut!(text_str),
        core::ptr::addr_of_mut!(nstext),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(text_str));
    if NS_FAILED(nsres) {
        ERR!("CreateTextNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    hres = HTMLDOMTextNode_Create(
        (*This).doc_node,
        nstext as *mut nsIDOMNode,
        core::ptr::addr_of_mut!(node),
    );
    nsIDOMText_Release(nstext);
    if hres < 0 {
        return hres;
    }

    *newTextNode = core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDocument3_get_documentElement(iface: *mut IHTMLDocument3, p: *mut *mut IHTMLElement) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    let mut nselem: *mut nsIDOMElement = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode;
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    if (*(*This).window).readystate as ::core::ffi::c_uint == READYSTATE_UNINITIALIZED as ::core::ffi::c_uint {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_GetDocumentElement((*(*This).doc_node).nsdoc, &mut nselem);
    if NS_FAILED(nsres) {
        ERR!("GetDocumentElement failed: %08x\n", nsres);
        return E_FAIL;
    }

    if nselem.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    hres = get_node((*This).doc_node, nselem as *mut nsIDOMNode, TRUE, &mut node);
    nsIDOMElement_Release(nselem);
    if hres < 0 {
        return hres;
    }

    hres = IHTMLDOMNode_QueryInterface(&mut (*node).IHTMLDOMNode_iface, &IID_IHTMLElement, p as *mut *mut ::core::ffi::c_void);
    node_release(node);
    return hres;
}

unsafe extern "system" fn HTMLDocument3_uniqueID(
    iface: *mut IHTMLDocument3,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_uniqueID\0" as *const u8 as *const ::core::ffi::c_char,
            2004 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_attachEvent(
    iface: *mut IHTMLDocument3,
    event: BSTR,
    pDisp: *mut IDispatch,
    pfResult: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_attachEvent\0" as *const u8 as *const ::core::ffi::c_char,
            2013 as ::core::ffi::c_int,
            b"(%p)->(%s %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(event as *const WCHAR),
            pDisp,
            pfResult,
        );
    }
    return attach_event(
        core::ptr::addr_of_mut!((*(*This).doc_node).node.event_target),
        event,
        pDisp,
        pfResult,
    );
}

unsafe extern "system" fn HTMLDocument3_detachEvent(
    iface: *mut IHTMLDocument3,
    event: BSTR,
    pDisp: *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLDocument3_detachEvent\0" as *const u8 as *const core::ffi::c_char,
            2023 as i32,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            debugstr_w(event as *const WCHAR),
            pDisp,
        );
    }
    return detach_event(
        core::ptr::addr_of_mut!((*(*This).doc_node).node.event_target),
        event,
        pDisp,
    );
}

unsafe extern "system" fn HTMLDocument3_put_onrowsdelete(
    mut iface: *mut IHTMLDocument3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_onrowsdelete\0" as *const u8 as *const ::core::ffi::c_char,
            2031 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_get_onrowsdelete(iface: *mut IHTMLDocument3, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_put_onrowsinserted(iface: *mut IHTMLDocument3, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_onrowsinserted\0" as *const u8 as *const ::core::ffi::c_char,
            2045 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_onrowsinserted(iface: *mut IHTMLDocument3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_put_oncellchange(
    mut iface: *mut IHTMLDocument3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_oncellchange\0" as *const u8 as *const ::core::ffi::c_char,
            2059 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_oncellchange(iface: *mut IHTMLDocument3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    let _ = (This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_put_ondatasetchanged(iface: *mut IHTMLDocument3, v: VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_ondatasetchanged(mut iface: *mut IHTMLDocument3, mut p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_put_ondataavailable(
    mut iface: *mut IHTMLDocument3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_ondataavailable\0" as *const u8 as *const ::core::ffi::c_char,
            2087 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_ondataavailable(iface: *mut IHTMLDocument3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_put_ondatasetcomplete(iface: *mut IHTMLDocument3, v: VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    DPRINT1!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_ondatasetcomplete(
    iface: *mut IHTMLDocument3,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_get_ondatasetcomplete\0" as *const u8 as *const ::core::ffi::c_char,
            2108 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_put_onpropertychange(
    mut iface: *mut IHTMLDocument3,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_onpropertychange\0" as *const u8 as *const ::core::ffi::c_char,
            2115 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_onpropertychange(
    mut iface: *mut IHTMLDocument3,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_get_onpropertychange\0" as *const u8 as *const ::core::ffi::c_char,
            2122 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_put_dir(mut iface: *mut IHTMLDocument3, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_dir\0" as *const u8 as *const ::core::ffi::c_char,
            2129 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_get_dir(
    iface: *mut IHTMLDocument3,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument3_get_dir\0" as *const u8 as *const i8,
            2136i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_put_oncontextmenu(iface: *mut IHTMLDocument3, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_oncontextmenu\0" as *const u8 as *const ::core::ffi::c_char,
            2144 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return set_doc_event(This, EVENTID_CONTEXTMENU, core::ptr::addr_of_mut!(v));
}

unsafe extern "system" fn HTMLDocument3_get_oncontextmenu(iface: *mut IHTMLDocument3, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);

    return get_doc_event(This, EVENTID_CONTEXTMENU, p);
}

unsafe extern "system" fn HTMLDocument3_put_onstop(iface: *mut IHTMLDocument3, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_onstop\0" as *const u8 as *const ::core::ffi::c_char,
            2161 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_onstop(
    mut iface: *mut IHTMLDocument3,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_get_onstop\0" as *const u8 as *const ::core::ffi::c_char,
            2168 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_createDocumentFragment(
    iface: *mut IHTMLDocument3,
    ppNewDoc: *mut *mut IHTMLDocument2,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    let mut doc_frag: *mut nsIDOMDocumentFragment = core::ptr::null_mut();
    let mut docnode: *mut HTMLDocumentNode = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    if (*(*This).doc_node).nsdoc.is_null() {
        return E_NOTIMPL;
    }

    nsres = nsIDOMHTMLDocument_CreateDocumentFragment(
        (*(*This).doc_node).nsdoc,
        core::ptr::addr_of_mut!(doc_frag),
    );
    if NS_FAILED(nsres) {
        ERR!("CreateDocumentFragment failed: %08x\n", nsres);
        return E_FAIL;
    }

    hres = create_document_fragment(
        doc_frag as *mut nsIDOMNode,
        (*This).doc_node,
        core::ptr::addr_of_mut!(docnode),
    );
    nsIDOMDocumentFragment_Release(doc_frag);
    if hres < 0 {
        return hres;
    }

    *ppNewDoc = core::ptr::addr_of_mut!((*docnode).basedoc.IHTMLDocument2_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDocument3_get_parentDocument(iface: *mut IHTMLDocument3, p: *mut *mut IHTMLDocument2) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_put_enableDownload(iface: *mut IHTMLDocument3, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    let _ = v;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_enableDownload(iface: *mut IHTMLDocument3, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_put_baseUrl(
    mut iface: *mut IHTMLDocument3,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument3_put_baseUrl\0" as *const u8 as *const i8,
            2230 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_baseUrl(iface: *mut IHTMLDocument3, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_childNodes(
    iface: *mut IHTMLDocument3,
    p: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument3_get_childNodes\0" as *const u8 as *const i8,
            2245 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return IHTMLDOMNode_get_childNodes(&raw mut (*(*This).doc_node).node.IHTMLDOMNode_iface, p);
}
unsafe extern "system" fn HTMLDocument3_put_inheritStyleSheets(
    iface: *mut IHTMLDocument3,
    v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_inheritStyleSheets\0" as *const u8 as *const ::core::ffi::c_char,
            2254 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_inheritStyleSheets(
    iface: *mut IHTMLDocument3,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_put_onbeforeeditfocus(iface: *mut IHTMLDocument3, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument3_put_onbeforeeditfocus\0" as *const u8 as *const ::core::ffi::c_char,
            2269 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument3_get_onbeforeeditfocus(iface: *mut IHTMLDocument3, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument3_getElementsByName(iface: *mut IHTMLDocument3, v: BSTR, ppelColl: *mut *mut IHTMLElementCollection) -> HRESULT {
    unsafe {
        let mut This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
        let mut node_list: *mut nsIDOMNodeList = core::ptr::null_mut();
        let mut selector_str: nsAString = core::mem::zeroed::<nsAString>();
        let mut selector: *mut WCHAR = core::ptr::null_mut();
        let mut nsres: nsresult = 0;

        if (*This).doc_node.is_null() || (*(*This).doc_node).nsdoc.is_null() {
            /* We should probably return an empty collection. */
            return E_NOTIMPL;
        }

        selector = heap_alloc(
            ((2 as usize)
                .wrapping_mul(SysStringLen(v) as usize))
                .wrapping_mul(core::mem::size_of::<WCHAR>())
                .wrapping_add(core::mem::size_of::<[WCHAR; 20]>())
        ) as *mut WCHAR;
        if selector.is_null() {
            return E_OUTOFMEMORY;
        }
        sprintfW(
            selector,
            core::ptr::addr_of!(formatW) as *const WCHAR,
            v,
            v,
        );

        /*
         * NOTE: IE getElementsByName implementation differs from Gecko. It searches both name and id attributes.
         * That's why we use CSS selector instead. We should also use name only when it applies to given element
         * types and search should be case insensitive. Those are currently not supported properly.
         */
        nsAString_InitDepend(core::ptr::addr_of_mut!(selector_str), selector);
        nsres = nsIDOMHTMLDocument_QuerySelectorAll(
            (*(*This).doc_node).nsdoc,
            core::ptr::addr_of_mut!(selector_str),
            core::ptr::addr_of_mut!(node_list),
        );
        nsAString_Finish(core::ptr::addr_of_mut!(selector_str));
        heap_free(selector as *mut core::ffi::c_void);
        if NS_FAILED(nsres) {
            ERR!("QuerySelectorAll failed: %08x\n", nsres);
            return E_FAIL;
        }

        *ppelColl = create_collection_from_nodelist((*This).doc_node, node_list);
        nsIDOMNodeList_Release(node_list);
        return S_OK;
    }
}

unsafe extern "system" fn HTMLDocument3_getElementById(
    iface: *mut IHTMLDocument3,
    v: BSTR,
    pel: *mut *mut IHTMLElement,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    let mut elem: *mut HTMLElement = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_doc_elem_by_id((*This).doc_node, v as *const WCHAR, core::ptr::addr_of_mut!(elem));
    if (hres < 0) || elem.is_null() {
        *pel = core::ptr::null_mut();
        return hres;
    }

    *pel = core::ptr::addr_of_mut!((*elem).IHTMLElement_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDocument3_getElementsByTagName(iface: *mut IHTMLDocument3, v: BSTR, pelColl: *mut *mut IHTMLElementCollection) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument3(iface);
    let mut nslist: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut id_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(id_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLDocument_GetElementsByTagName((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(id_str), core::ptr::addr_of_mut!(nslist));
    nsAString_Finish(core::ptr::addr_of_mut!(id_str));
    if nsres < 0 {
        ERR!("GetElementByName failed: %08x\n", nsres);
        return E_FAIL;
    }

    *pelColl = create_collection_from_nodelist((*This).doc_node, nslist);
    nsIDOMNodeList_Release(nslist);

    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLDocument4(
    iface: *mut IHTMLDocument4,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IHTMLDocument4_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn HTMLDocument4_QueryInterface(iface: *mut IHTMLDocument4, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn HTMLDocument4_AddRef(iface: *mut IHTMLDocument4) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn HTMLDocument4_Release(iface: *mut IHTMLDocument4) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn HTMLDocument4_GetTypeInfoCount(iface: *mut IHTMLDocument4, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLDocument4_GetTypeInfo(iface: *mut IHTMLDocument4, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLDocument4_GetIDsOfNames(
    iface: *mut IHTMLDocument4,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLDocument4_Invoke(iface: *mut IHTMLDocument4, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLDocument4_focus(iface: *mut IHTMLDocument4) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    let mut nsbody: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->()\n", This);

    nsres = nsIDOMHTMLDocument_GetBody((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(nsbody));
    if NS_FAILED(nsres) || nsbody.is_null() {
        ERR!("GetBody failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMHTMLElement_Focus(nsbody);
    nsIDOMHTMLElement_Release(nsbody);
    if NS_FAILED(nsres) {
        ERR!("Focus failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLDocument4_hasFocus(iface: *mut IHTMLDocument4, pfFocus: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument4_put_onselectionchange(
    mut iface: *mut IHTMLDocument4,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument4_put_onselectionchange\0" as *const u8 as *const ::core::ffi::c_char,
            2513 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument4_get_onselectionchange(iface: *mut IHTMLDocument4, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0" as *const u8 as *const i8,
            b"HTMLDocument4_get_onselectionchange\0" as *const u8 as *const i8,
            2520 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument4_get_namespace(iface: *mut IHTMLDocument4, p: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    let _ = This;
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument4_createDocumentFromUrl(iface: *mut IHTMLDocument4, bstrUrl: BSTR, bstrOptions: BSTR, newDoc: *mut *mut IHTMLDocument2) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    let _ = (This, bstrUrl, bstrOptions, newDoc);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument4_put_media(iface: *mut IHTMLDocument4, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument4_put_media\0" as *const u8 as *const i8,
            2542i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument4_get_media(iface: *mut IHTMLDocument4, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument4_get_media\0" as *const u8 as *const i8,
            2549i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument4_createEventObject(
    mut iface: *mut IHTMLDocument4,
    mut pvarEventObject: *mut VARIANT,
    mut ppEventObj: *mut *mut IHTMLEventObj,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument4_createEventObject\0" as *const u8 as *const i8,
            2558 as i32,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(pvarEventObject),
            ppEventObj,
        );
    }
    if !pvarEventObject.is_null()
        && V_VT(pvarEventObject) != VT_ERROR
        && V_VT(pvarEventObject) != VT_EMPTY
    {
        if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const i8,
                b"HTMLDocument4_createEventObject\0" as *const u8 as *const i8,
                2561 as i32,
                b"unsupported pvarEventObject %s\n\0" as *const u8 as *const i8,
                debugstr_variant(pvarEventObject),
            );
        }
        return E_NOTIMPL;
    }
    return create_event_obj(ppEventObj);
}

unsafe extern "system" fn HTMLDocument4_fireEvent(
    iface: *mut IHTMLDocument4,
    bstrEventName: BSTR,
    pvarEventObject: *mut VARIANT,
    pfCanceled: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument4_fireEvent\0" as *const u8 as *const ::core::ffi::c_char,
            2573 as ::core::ffi::c_int,
            b"(%p)->(%s %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrEventName as *const WCHAR),
            pvarEventObject,
            pfCanceled,
        );
    }
    return dispatch_event(
        &raw mut (*(*This).doc_node).node,
        bstrEventName as *const WCHAR,
        pvarEventObject,
        pfCanceled,
    );
}

unsafe extern "system" fn HTMLDocument4_createRenderStyle(
    iface: *mut IHTMLDocument4,
    v: BSTR,
    ppIHTMLRenderStyle: *mut *mut IHTMLRenderStyle,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument4_createRenderStyle\0" as *const u8 as *const ::core::ffi::c_char,
            2582 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
            ppIHTMLRenderStyle,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument4_put_oncontrolselect(iface: *mut IHTMLDocument4, v: VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument4_get_oncontrolselect(iface: *mut IHTMLDocument4, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument4_get_URLEncoded(
    iface: *mut IHTMLDocument4,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument4(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument4_get_URLEncoded\0" as *const u8 as *const i8,
            2603i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLDocument5(
    iface: *mut IHTMLDocument5,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IHTMLDocument5_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn HTMLDocument5_QueryInterface(iface: *mut IHTMLDocument5, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn HTMLDocument5_AddRef(iface: *mut IHTMLDocument5) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn HTMLDocument5_Release(iface: *mut IHTMLDocument5) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn HTMLDocument5_GetTypeInfoCount(
    mut iface: *mut IHTMLDocument5,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*This).IDispatchEx_iface, pctinfo);
}

unsafe extern "system" fn HTMLDocument5_GetTypeInfo(iface: *mut IHTMLDocument5, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLDocument5_GetIDsOfNames(iface: *mut IHTMLDocument5, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn HTMLDocument5_Invoke(iface: *mut IHTMLDocument5, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    return IDispatchEx_Invoke(&raw mut (*This).IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLDocument5_put_onmousewheel(iface: *mut IHTMLDocument5, v: VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument5_get_onmousewheel(iface: *mut IHTMLDocument5, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0".as_ptr() as *const i8,
            b"HTMLDocument5_get_onmousewheel\0".as_ptr() as *const i8,
            2695i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument5_get_doctype(iface: *mut IHTMLDocument5, p: *mut *mut IHTMLDOMNode) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument5_get_implementation(iface: *mut IHTMLDocument5, p: *mut *mut IHTMLDOMImplementation) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    let doc_node: *mut HTMLDocumentNode = (*This).doc_node;

    if (*doc_node).dom_implementation.is_null() {
        let mut hres: HRESULT = 0;

        hres = create_dom_implementation(core::ptr::addr_of_mut!((*doc_node).dom_implementation));
        if hres < 0 {
            return hres;
        }
    }

    IHTMLDOMImplementation_AddRef((*doc_node).dom_implementation);
    *p = (*doc_node).dom_implementation;
    return S_OK;
}

unsafe extern "system" fn HTMLDocument5_createAttribute(iface: *mut IHTMLDocument5, bstrattrName: BSTR, ppattribute: *mut *mut IHTMLDOMAttribute) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    let mut attr: *mut HTMLDOMAttribute = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = HTMLDOMAttribute_Create(bstrattrName, core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(attr));
    if hres < 0 {
        return hres;
    }

    *ppattribute = core::ptr::addr_of_mut!((*attr).IHTMLDOMAttribute_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDocument5_createComment(
    iface: *mut IHTMLDocument5,
    bstrdata: BSTR,
    ppRetNode: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    let mut nscomment: *mut nsIDOMComment = core::ptr::null_mut();
    let mut elem: *mut HTMLElement = core::ptr::null_mut();
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(str), bstrdata as *const PRUnichar);
    nsres = nsIDOMHTMLDocument_CreateComment(
        (*(*This).doc_node).nsdoc,
        core::ptr::addr_of_mut!(str),
        core::ptr::addr_of_mut!(nscomment),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(str));
    if NS_FAILED(nsres) {
        ERR!("CreateTextNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    hres = HTMLCommentElement_Create(
        (*This).doc_node,
        nscomment as *mut nsIDOMNode,
        core::ptr::addr_of_mut!(elem),
    );
    nsIDOMComment_Release(nscomment);
    if hres < 0 {
        return hres;
    }

    *ppRetNode = core::ptr::addr_of_mut!((*elem).node.IHTMLDOMNode_iface);
    return S_OK;
}

unsafe extern "system" fn HTMLDocument5_put_onfocusin(
    mut iface: *mut IHTMLDocument5,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument5_put_onfocusin\0" as *const u8 as *const ::core::ffi::c_char,
            2780 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument5_get_onfocusin(
    mut iface: *mut IHTMLDocument5,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument5_get_onfocusin\0" as *const u8 as *const i8,
            2787i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument5_put_onfocusout(iface: *mut IHTMLDocument5, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0".as_ptr() as *const i8,
            b"HTMLDocument5_put_onfocusout\0".as_ptr() as *const i8,
            2794i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument5_get_onfocusout(
    iface: *mut IHTMLDocument5,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument5_get_onfocusout\0" as *const u8 as *const ::core::ffi::c_char,
            2801 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument5_put_onactivate(
    mut iface: *mut IHTMLDocument5,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument5_put_onactivate\0" as *const u8 as *const ::core::ffi::c_char,
            2808 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument5_get_onactivate(iface: *mut IHTMLDocument5, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0" as *const u8 as *const i8,
            b"HTMLDocument5_get_onactivate\0" as *const u8 as *const i8,
            2815 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument5_put_ondeactivate(
    mut iface: *mut IHTMLDocument5,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument5_put_ondeactivate\0" as *const u8 as *const ::core::ffi::c_char,
            2822 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument5_get_ondeactivate(
    mut iface: *mut IHTMLDocument5,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument5_get_ondeactivate\0" as *const u8 as *const i8,
            2829 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument5_put_onbeforeactivate(
    mut iface: *mut IHTMLDocument5,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument5_put_onbeforeactivate\0" as *const u8 as *const ::core::ffi::c_char,
            2836 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument5_get_onbeforeactivate(iface: *mut IHTMLDocument5, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0".as_ptr() as *const i8,
            b"HTMLDocument5_get_onbeforeactivate\0".as_ptr() as *const i8,
            2843i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument5_put_onbeforedeactivate(iface: *mut IHTMLDocument5, v: VARIANT) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument5_put_onbeforedeactivate\0" as *const u8 as *const ::core::ffi::c_char,
            2850 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument5_get_onbeforedeactivate(
    mut iface: *mut IHTMLDocument5,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument5_get_onbeforedeactivate\0" as *const u8 as *const ::core::ffi::c_char,
            2857 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument5_get_compatMode(iface: *mut IHTMLDocument5, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument5(iface);
    let mut mode_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsAString_Init(core::ptr::addr_of_mut!(mode_str), core::ptr::null());
    nsres = nsIDOMHTMLDocument_GetCompatMode((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(mode_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(mode_str), p);
}

unsafe extern "C" fn impl_from_IHTMLDocument6(
    iface: *mut IHTMLDocument6,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IHTMLDocument6_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn HTMLDocument6_QueryInterface(
    iface: *mut IHTMLDocument6,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    return htmldoc_query_interface(This, riid, ppv);
}
unsafe extern "system" fn HTMLDocument6_AddRef(iface: *mut IHTMLDocument6) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn HTMLDocument6_Release(iface: *mut IHTMLDocument6) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn HTMLDocument6_GetTypeInfoCount(iface: *mut IHTMLDocument6, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLDocument6_GetTypeInfo(
    mut iface: *mut IHTMLDocument6,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    return IDispatchEx_GetTypeInfo(&raw mut (*This).IDispatchEx_iface, iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLDocument6_GetIDsOfNames(
    iface: *mut IHTMLDocument6,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLDocument6_Invoke(iface: *mut IHTMLDocument6, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLDocument6_get_compatible(
    iface: *mut IHTMLDocument6,
    p: *mut *mut IHTMLDocumentCompatibleInfoCollection,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument6_get_compatible\0" as *const u8 as *const ::core::ffi::c_char,
            2966 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument6_get_documentMode(
    iface: *mut IHTMLDocument6,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument6_get_documentMode\0" as *const u8 as *const ::core::ffi::c_char,
            2974 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument6_get_onstorage(iface: *mut IHTMLDocument6, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument6_put_onstorage(
    mut iface: *mut IHTMLDocument6,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument6_put_onstorage\0" as *const u8 as *const ::core::ffi::c_char,
            2989 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument6_get_onstoragecommit(
    mut iface: *mut IHTMLDocument6,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument6_get_onstoragecommit\0" as *const u8 as *const ::core::ffi::c_char,
            2997 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument6_put_onstoragecommit(iface: *mut IHTMLDocument6, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument6_put_onstoragecommit\0" as *const u8 as *const ::core::ffi::c_char,
            3004 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument6_getElementById(
    mut iface: *mut IHTMLDocument6,
    mut bstrId: BSTR,
    mut p: *mut *mut IHTMLElement2,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument6_getElementById\0" as *const u8 as *const ::core::ffi::c_char,
            3012 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrId as *const WCHAR),
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument6_updateSettings(iface: *mut IHTMLDocument6) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument6(iface);
    TRACE!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLDocument7(
    iface: *mut IHTMLDocument7,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IHTMLDocument7_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn HTMLDocument7_QueryInterface(iface: *mut IHTMLDocument7, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn HTMLDocument7_AddRef(iface: *mut IHTMLDocument7) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return htmldoc_addref(This);
}
unsafe extern "system" fn HTMLDocument7_Release(iface: *mut IHTMLDocument7) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn HTMLDocument7_GetTypeInfoCount(iface: *mut IHTMLDocument7, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLDocument7_GetTypeInfo(iface: *mut IHTMLDocument7, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLDocument7_GetIDsOfNames(iface: *mut IHTMLDocument7, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn HTMLDocument7_Invoke(
    iface: *mut IHTMLDocument7,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).IDispatchEx_iface),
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

unsafe extern "system" fn HTMLDocument7_get_defaultView(iface: *mut IHTMLDocument7, p: *mut *mut IHTMLWindow2) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_createCDATASection(
    mut iface: *mut IHTMLDocument7,
    mut text: BSTR,
    mut newCDATASectionNode: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_createCDATASection\0" as *const u8 as *const ::core::ffi::c_char,
            3104 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            newCDATASectionNode,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_getSelection(
    iface: *mut IHTMLDocument7,
    ppIHTMLSelection: *mut *mut IHTMLSelection,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_getSelection\0" as *const u8 as *const i8,
            3111i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            ppIHTMLSelection,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_getElementsByTagNameNS(
    iface: *mut IHTMLDocument7,
    pvarNS: *mut VARIANT,
    bstrLocalName: BSTR,
    pelColl: *mut *mut IHTMLElementCollection,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_getElementsByTagNameNS\0" as *const u8 as *const ::core::ffi::c_char,
            3119 as ::core::ffi::c_int,
            b"(%p)->(%s %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(pvarNS),
            debugstr_w(bstrLocalName as *const WCHAR),
            pelColl,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_createElementNS(
    mut iface: *mut IHTMLDocument7,
    mut pvarNS: *mut VARIANT,
    mut bstrTag: BSTR,
    mut newElem: *mut *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_createElementNS\0" as *const u8 as *const ::core::ffi::c_char,
            3126 as ::core::ffi::c_int,
            b"(%p)->(%s %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(pvarNS),
            debugstr_w(bstrTag as *const WCHAR),
            newElem,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_createAttributeNS(
    mut iface: *mut IHTMLDocument7,
    mut pvarNS: *mut VARIANT,
    mut bstrAttrName: BSTR,
    mut ppAttribute: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_createAttributeNS\0" as *const u8 as *const ::core::ffi::c_char,
            3134 as ::core::ffi::c_int,
            b"(%p)->(%s %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(pvarNS),
            debugstr_w(bstrAttrName as *const WCHAR),
            ppAttribute,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onmsthumbnailclick(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onmsthumbnailclick\0" as *const u8 as *const ::core::ffi::c_char,
            3141 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_onmsthumbnailclick(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_characterSet(iface: *mut IHTMLDocument7, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_characterSet\0" as *const u8 as *const ::core::ffi::c_char,
            3155 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_createElement(
    mut iface: *mut IHTMLDocument7,
    mut bstrTag: BSTR,
    mut newElem: *mut *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_createElement\0" as *const u8 as *const ::core::ffi::c_char,
            3162 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrTag as *const WCHAR),
            newElem,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_createAttribute(
    mut iface: *mut IHTMLDocument7,
    mut bstrAttrName: BSTR,
    mut ppAttribute: *mut *mut IHTMLDOMAttribute,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_createAttribute\0" as *const u8 as *const ::core::ffi::c_char,
            3169 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(bstrAttrName as *const WCHAR),
            ppAttribute,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_getElementByClassName(
    mut iface: *mut IHTMLDocument7,
    mut v: BSTR,
    mut pel: *mut *mut IHTMLElementCollection,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_FIXME as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_getElementByClassName\0" as *const u8 as *const ::core::ffi::c_char,
            3176 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
            pel,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_createProcessingInstruction(iface: *mut IHTMLDocument7, target: BSTR, data: BSTR, newProcessingInstruction: *mut *mut IDOMProcessingInstruction) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_createProcessingInstruction\0" as *const u8
                as *const ::core::ffi::c_char,
            3184 as ::core::ffi::c_int,
            b"(%p)->(%s %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(target as *const WCHAR),
            debugstr_w(data as *const WCHAR),
            newProcessingInstruction,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_adoptNode(
    iface: *mut IHTMLDocument7,
    pNodeSource: *mut IHTMLDOMNode,
    ppNodeDest: *mut *mut IHTMLDOMNode3,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_adoptNode\0" as *const u8 as *const ::core::ffi::c_char,
            3191 as ::core::ffi::c_int,
            b"(%p)->(%p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pNodeSource,
            ppNodeDest,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onmssitemodejumplistitemremoved(iface: *mut IHTMLDocument7, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onmssitemodejumplistitemremoved(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_all(
    iface: *mut IHTMLDocument7,
    p: *mut *mut IHTMLElementCollection,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_all\0" as *const u8 as *const ::core::ffi::c_char,
            3212 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_inputEncoding(
    iface: *mut IHTMLDocument7,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_inputEncoding\0" as *const u8 as *const ::core::ffi::c_char,
            3219 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_xmlEncoding(iface: *mut IHTMLDocument7, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_xmlEncoding\0" as *const u8 as *const ::core::ffi::c_char,
            3226 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_xmlStandalone(iface: *mut IHTMLDocument7, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_xmlStandalone\0" as *const u8 as *const ::core::ffi::c_char,
            3233 as ::core::ffi::c_int,
            b"(%p)->(%x)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v as ::core::ffi::c_int,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_xmlStandalone(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_xmlStandalone\0" as *const u8 as *const ::core::ffi::c_char,
            3240 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_xmlVersion(iface: *mut IHTMLDocument7, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_xmlVersion\0" as *const u8 as *const ::core::ffi::c_char,
            3247 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_xmlVersion(
    iface: *mut IHTMLDocument7,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_get_xmlVersion\0" as *const u8 as *const i8,
            3254i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_hasAttributes(
    iface: *mut IHTMLDocument7,
    pfHasAttributes: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onabort(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onabort\0" as *const u8 as *const ::core::ffi::c_char,
            3268 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onabort(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onblur(iface: *mut IHTMLDocument7, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0".as_ptr() as *const i8,
            b"HTMLDocument7_put_onblur\0".as_ptr() as *const i8,
            3282 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onblur(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_oncanplay(iface: *mut IHTMLDocument7, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0".as_ptr() as *const i8,
            b"HTMLDocument7_put_oncanplay\0".as_ptr() as *const i8,
            3296 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_oncanplay(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_oncanplay\0" as *const u8 as *const ::core::ffi::c_char,
            3303 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_oncanplaythrough(iface: *mut IHTMLDocument7, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0" as *const u8 as *const i8,
            b"HTMLDocument7_put_oncanplaythrough\0" as *const u8 as *const i8,
            3310i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_oncanplaythrough(
    iface: *mut IHTMLDocument7,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_get_oncanplaythrough\0" as *const u8 as *const i8,
            3317i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onchange(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_put_onchange\0" as *const u8 as *const i8,
            3324 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_onchange(
    iface: *mut IHTMLDocument7,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_ondrag(mut iface: *mut IHTMLDocument7, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0" as *const u8 as *const i8,
            b"HTMLDocument7_put_ondrag\0" as *const u8 as *const i8,
            3338i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_ondrag(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_ondragend(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_ondragend\0" as *const u8 as *const ::core::ffi::c_char,
            3352 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_ondragend(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_ondragend\0" as *const u8 as *const ::core::ffi::c_char,
            3359 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_ondragenter(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_ondragenter\0" as *const u8 as *const ::core::ffi::c_char,
            3366 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_ondragenter(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_ondragleave(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_ondragleave\0" as *const u8 as *const ::core::ffi::c_char,
            3380 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_ondragleave(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_ondragleave\0" as *const u8 as *const ::core::ffi::c_char,
            3387 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_ondragover(iface: *mut IHTMLDocument7, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_ondragover\0" as *const u8 as *const ::core::ffi::c_char,
            3394 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_ondragover(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_get_ondragover\0" as *const u8 as *const i8,
            3401 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_ondrop(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_ondrop\0" as *const u8 as *const ::core::ffi::c_char,
            3408 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_ondrop(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_ondurationchange(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_ondurationchange\0" as *const u8 as *const ::core::ffi::c_char,
            3422 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_ondurationchange(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onemptied(iface: *mut IHTMLDocument7, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_put_onemptied\0" as *const u8 as *const i8,
            3436 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onemptied(
    iface: *mut IHTMLDocument7,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                .as_ptr() as *const i8,
            b"HTMLDocument7_get_onemptied\0".as_ptr() as *const i8,
            3443i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onended(mut iface: *mut IHTMLDocument7, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onended\0" as *const u8 as *const ::core::ffi::c_char,
            3450 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onended(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onended\0" as *const u8 as *const ::core::ffi::c_char,
            3457 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onerror(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_put_onerror\0" as *const u8 as *const i8,
            3464 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onerror(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_get_onerror\0" as *const u8 as *const i8,
            3471 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onfocus(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onfocus\0" as *const u8 as *const ::core::ffi::c_char,
            3478 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_onfocus(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onfocus\0" as *const u8 as *const ::core::ffi::c_char,
            3485 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_oninput(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_oninput\0" as *const u8 as *const ::core::ffi::c_char,
            3492 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_oninput(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_oninput\0" as *const u8 as *const ::core::ffi::c_char,
            3499 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onload(iface: *mut IHTMLDocument7, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0" as *const u8 as *const i8,
            b"HTMLDocument7_put_onload\0" as *const u8 as *const i8,
            3506 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onload(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onload\0" as *const u8 as *const ::core::ffi::c_char,
            3513 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onloadeddata(iface: *mut IHTMLDocument7, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onloadeddata\0" as *const u8 as *const ::core::ffi::c_char,
            3520 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onloadeddata(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onloadedmetadata(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onloadedmetadata\0" as *const u8 as *const ::core::ffi::c_char,
            3534 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_onloadedmetadata(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0".as_ptr() as *const i8,
            b"HTMLDocument7_get_onloadedmetadata\0".as_ptr() as *const i8,
            3541 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onloadstart(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onloadstart\0" as *const u8 as *const ::core::ffi::c_char,
            3548 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_onloadstart(
    iface: *mut IHTMLDocument7,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onloadstart\0" as *const u8 as *const ::core::ffi::c_char,
            3555 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onpause(iface: *mut IHTMLDocument7, v: VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onpause(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onpause\0" as *const u8 as *const ::core::ffi::c_char,
            3569 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onplay(iface: *mut IHTMLDocument7, v: VARIANT) -> HRESULT {
    let mut v = v;
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_put_onplay\0" as *const u8 as *const i8,
            3576i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onplay(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0" as *const u8 as *const i8,
            b"HTMLDocument7_get_onplay\0" as *const u8 as *const i8,
            3583 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onplaying(iface: *mut IHTMLDocument7, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onplaying\0" as *const u8 as *const ::core::ffi::c_char,
            3590 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onplaying(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onprogress(iface: *mut IHTMLDocument7, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_put_onprogress\0" as *const u8 as *const i8,
            3604 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onprogress(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    let _ = (This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onratechange(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onratechange\0" as *const u8 as *const ::core::ffi::c_char,
            3618 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onratechange(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onreset(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onreset\0" as *const u8 as *const ::core::ffi::c_char,
            3632 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onreset(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onreset\0" as *const u8 as *const ::core::ffi::c_char,
            3639 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onscroll(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onscroll\0" as *const u8 as *const ::core::ffi::c_char,
            3646 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_onscroll(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    let _ = p;
    let _ = This;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onseekend(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onseekend\0" as *const u8 as *const ::core::ffi::c_char,
            3660 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_onseekend(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onseekend\0" as *const u8 as *const ::core::ffi::c_char,
            3667 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onseeking(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onseeking\0" as *const u8 as *const ::core::ffi::c_char,
            3674 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_onseeking(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onseeking\0" as *const u8 as *const ::core::ffi::c_char,
            3681 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onselect(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onselect\0" as *const u8 as *const ::core::ffi::c_char,
            3688 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onselect(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onstalled(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onstalled\0" as *const u8 as *const ::core::ffi::c_char,
            3702 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onstalled(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onsubmit(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onsubmit\0" as *const u8 as *const ::core::ffi::c_char,
            3716 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onsubmit(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    let _ = p;
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onsuspend(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_onsuspend\0" as *const u8 as *const ::core::ffi::c_char,
            3730 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_get_onsuspend(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onsuspend\0" as *const u8 as *const ::core::ffi::c_char,
            3737 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_ontimeupdate(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_ontimeupdate\0" as *const u8 as *const ::core::ffi::c_char,
            3744 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_ontimeupdate(iface: *mut IHTMLDocument7, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_put_onvolumechange(
    iface: *mut IHTMLDocument7,
    v: VARIANT,
) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if ((*__wine_dbch___default).flags as i32)
        & ((1 as i32) << (__WINE_DBCL_FIXME as i32))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                .as_ptr() as *const i8,
            b"HTMLDocument7_put_onvolumechange\0".as_ptr() as *const i8,
            3758 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onvolumechange(
    iface: *mut IHTMLDocument7,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_onwaiting(
    mut iface: *mut IHTMLDocument7,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const i8,
            b"HTMLDocument7_put_onwaiting\0" as *const u8 as *const i8,
            3772 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_onwaiting(
    mut iface: *mut IHTMLDocument7,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_onwaiting\0" as *const u8 as *const ::core::ffi::c_char,
            3779 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_normalize(iface: *mut IHTMLDocument7) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_importNode(iface: *mut IHTMLDocument7, pNodeSource: *mut IHTMLDOMNode, fDeep: VARIANT_BOOL, ppNodeDest: *mut *mut IHTMLDOMNode3) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_parentWindow(iface: *mut IHTMLDocument7, p: *mut *mut IHTMLWindow2) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0" as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_parentWindow\0" as *const u8 as *const ::core::ffi::c_char,
            3801 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDocument7_put_body(
    mut iface: *mut IHTMLDocument7,
    mut v: *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_put_body\0" as *const u8 as *const ::core::ffi::c_char,
            3808 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_body(iface: *mut IHTMLDocument7, p: *mut *mut IHTMLElement) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDocument7_get_head(iface: *mut IHTMLDocument7, p: *mut *mut IHTMLElement) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument7(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocument7_get_head\0" as *const u8 as *const ::core::ffi::c_char,
            3822 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn HTMLDocument_on_advise(iface: *mut IUnknown, cp: *mut cp_static_data_t) {
    let mut This: *mut HTMLDocument = impl_from_IHTMLDocument2(iface as *mut IHTMLDocument2);

    if !(*This).window.is_null() {
        update_doc_cp_events((*This).doc_node, cp);
    }
}

unsafe extern "C" fn impl_from_ISupportErrorInfo(
    iface: *mut ISupportErrorInfo,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, ISupportErrorInfo_iface)) as *mut HTMLDocument
}
unsafe extern "system" fn SupportErrorInfo_QueryInterface(
    iface: *mut ISupportErrorInfo,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_ISupportErrorInfo(iface);
    return htmldoc_query_interface(This, riid, ppv);
}
unsafe extern "system" fn SupportErrorInfo_AddRef(mut iface: *mut ISupportErrorInfo) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_ISupportErrorInfo(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn SupportErrorInfo_Release(iface: *mut ISupportErrorInfo) -> ULONG {
    let This: *mut HTMLDocument = impl_from_ISupportErrorInfo(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn SupportErrorInfo_InterfaceSupportsErrorInfo(
    mut iface: *mut ISupportErrorInfo,
    riid: REFIID,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"SupportErrorInfo_InterfaceSupportsErrorInfo\0" as *const u8
                as *const ::core::ffi::c_char,
            3973 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
            debugstr_mshtml_guid(riid as *const GUID),
        );
    }
    return S_FALSE;
}

unsafe extern "C" fn impl_from_IDispatchEx(
    iface: *mut IDispatchEx,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IDispatchEx_iface)) as *mut HTMLDocument
}

unsafe extern "C" fn dispid_from_elem_name(
    mut This: *mut HTMLDocumentNode,
    mut name: BSTR,
    mut dispid: *mut DISPID,
) -> HRESULT {
    let mut node_list: *mut nsIDOMNodeList = core::ptr::null_mut::<nsIDOMNodeList>();
    let mut name_str: nsAString = core::mem::zeroed();
    let mut len: UINT32 = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut nsres: nsresult = 0;

    if (*This).nsdoc.is_null() {
        return DISP_E_UNKNOWNNAME as HRESULT;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(name_str), name as *const PRUnichar);
    nsres = nsIDOMHTMLDocument_GetElementsByName(
        (*This).nsdoc,
        core::ptr::addr_of_mut!(name_str),
        core::ptr::addr_of_mut!(node_list),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(name_str));
    if NS_FAILED(nsres) != 0 {
        return E_FAIL as HRESULT;
    }

    nsres = nsIDOMNodeList_GetLength(node_list, core::ptr::addr_of_mut!(len));
    nsIDOMNodeList_Release(node_list);
    if NS_FAILED(nsres) != 0 {
        return E_FAIL as HRESULT;
    }

    if len == 0 {
        return DISP_E_UNKNOWNNAME as HRESULT;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*This).elem_vars_cnt {
        if strcmpW(name as LPCWSTR, *(*This).elem_vars.offset(i as isize) as LPCWSTR) == 0 {
            *dispid = (MSHTML_DISPID_CUSTOM_MIN as ::core::ffi::c_uint).wrapping_add(i) as DISPID;
            return S_OK as HRESULT;
        }
        i = i.wrapping_add(1);
    }

    if (*This).elem_vars_cnt == (*This).elem_vars_size {
        let mut new_vars: *mut *mut WCHAR = core::ptr::null_mut::<*mut WCHAR>();

        if (*This).elem_vars_size != 0 {
            new_vars = heap_realloc(
                (*This).elem_vars as *mut ::core::ffi::c_void,
                ((*This)
                    .elem_vars_size
                    .wrapping_mul(2 as UINT32) as size_t)
                    .wrapping_mul(core::mem::size_of::<*mut WCHAR>() as size_t),
            ) as *mut *mut WCHAR;
            if new_vars.is_null() {
                return E_OUTOFMEMORY as HRESULT;
            }
            (*This).elem_vars_size = (*This)
                .elem_vars_size
                .wrapping_mul(2 as UINT32);
        } else {
            new_vars = heap_alloc(
                (16 as size_t)
                    .wrapping_mul(core::mem::size_of::<*mut WCHAR>() as size_t),
            ) as *mut *mut WCHAR;
            if new_vars.is_null() {
                return E_OUTOFMEMORY as HRESULT;
            }
            (*This).elem_vars_size = 16 as UINT32;
        }

        (*This).elem_vars = new_vars;
    }

    *(*This).elem_vars.offset((*This).elem_vars_cnt as isize) =
        heap_strdupW(name as LPCWSTR) as *mut WCHAR;
    if (*(*This).elem_vars.offset((*This).elem_vars_cnt as isize)).is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    let fresh16 = (*This).elem_vars_cnt;
    (*This).elem_vars_cnt = (*This).elem_vars_cnt.wrapping_add(1);
    *dispid = (MSHTML_DISPID_CUSTOM_MIN as ::core::ffi::c_uint).wrapping_add(fresh16) as DISPID;
    return S_OK as HRESULT;
}
unsafe extern "system" fn DocDispatchEx_QueryInterface(iface: *mut IDispatchEx, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn DocDispatchEx_AddRef(iface: *mut IDispatchEx) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return htmldoc_addref(This);
}

unsafe extern "system" fn DocDispatchEx_Release(iface: *mut IDispatchEx) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return htmldoc_release(This);
}

unsafe extern "system" fn DocDispatchEx_GetTypeInfoCount(
    iface: *mut IDispatchEx,
    pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetTypeInfoCount((*This).dispex, pctinfo);
}

unsafe extern "system" fn DocDispatchEx_GetTypeInfo(iface: *mut IDispatchEx, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetTypeInfo((*This).dispex, iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn DocDispatchEx_GetIDsOfNames(iface: *mut IDispatchEx, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetIDsOfNames((*This).dispex, riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn DocDispatchEx_Invoke(
    mut iface: *mut IDispatchEx,
    mut dispIdMember: DISPID,
    riid: *const IID,
    mut lcid: LCID,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"DocDispatchEx_Invoke\0" as *const u8 as *const ::core::ffi::c_char,
            4099 as ::core::ffi::c_int,
            b"(%p)->(%d %s %d %d %p %p %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            dispIdMember,
            debugstr_guid(riid as *const _GUID),
            lcid,
            wFlags as ::core::ffi::c_int,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
    }
    match dispIdMember {
        DISPID_READYSTATE => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/htmldoc.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"DocDispatchEx_Invoke\0" as *const u8 as *const ::core::ffi::c_char,
                    4103 as ::core::ffi::c_int,
                    b"DISPID_READYSTATE\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if wFlags as ::core::ffi::c_int & DISPATCH_PROPERTYGET == 0 {
                return E_INVALIDARG;
            }
            *V_VT(pVarResult) = VT_I4 as ::core::ffi::c_int as VARTYPE;
            *V_I4(pVarResult) = (*(*This).window).readystate as LONG;
            return S_OK;
        }
        _ => {}
    }
    return IDispatchEx_Invoke(
        (*This).dispex,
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
unsafe extern "system" fn DocDispatchEx_GetDispID(
    iface: *mut IDispatchEx,
    bstrName: BSTR,
    grfdex: DWORD,
    pid: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IDispatchEx(iface);
    let mut hres: HRESULT;

    hres = IDispatchEx_GetDispID((*This).dispex, bstrName, grfdex, pid);
    if hres != DISP_E_UNKNOWNNAME {
        return hres;
    }

    return dispid_from_elem_name((*This).doc_node, bstrName, pid);
}

unsafe extern "system" fn DocDispatchEx_InvokeEx(
    iface: *mut IDispatchEx,
    id: DISPID,
    lcid: LCID,
    wFlags: WORD,
    pdp: *mut DISPPARAMS,
    pvarRes: *mut VARIANT,
    pei: *mut EXCEPINFO,
    pspCaller: *mut IServiceProvider,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    if !(*This).window.is_null()
        && id == DISPID_IHTMLDOCUMENT2_LOCATION
        && ((wFlags as ::core::ffi::c_int & DISPATCH_PROPERTYPUT) != 0)
    {
        return IDispatchEx_InvokeEx(
            &raw mut (*(*This).window).base.IDispatchEx_iface,
            DISPID_IHTMLWINDOW2_LOCATION,
            lcid,
            wFlags,
            pdp,
            pvarRes,
            pei,
            pspCaller,
        );
    }

    return IDispatchEx_InvokeEx(
        (*This).dispex,
        id,
        lcid,
        wFlags,
        pdp,
        pvarRes,
        pei,
        pspCaller,
    );
}

unsafe extern "system" fn DocDispatchEx_DeleteMemberByName(
    iface: *mut IDispatchEx,
    bstrName: BSTR,
    grfdex: DWORD,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return IDispatchEx_DeleteMemberByName((*This).dispex, bstrName, grfdex);
}

unsafe extern "system" fn DocDispatchEx_DeleteMemberByDispID(
    iface: *mut IDispatchEx,
    id: DISPID,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return IDispatchEx_DeleteMemberByDispID((*This).dispex, id);
}

unsafe extern "system" fn DocDispatchEx_GetMemberProperties(
    mut iface: *mut IDispatchEx,
    mut id: DISPID,
    mut grfdexFetch: DWORD,
    mut pgrfdex: *mut DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetMemberProperties((*This).dispex, id, grfdexFetch, pgrfdex);
}

unsafe extern "system" fn DocDispatchEx_GetMemberName(
    iface: *mut IDispatchEx,
    id: DISPID,
    pbstrName: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetMemberName((*This).dispex, id, pbstrName);
}

unsafe extern "system" fn DocDispatchEx_GetNextDispID(iface: *mut IDispatchEx, grfdex: DWORD, id: DISPID, pid: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetNextDispID((*This).dispex, grfdex, id, pid);
}

unsafe extern "system" fn DocDispatchEx_GetNameSpaceParent(iface: *mut IDispatchEx, ppunk: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IDispatchEx(iface);

    return IDispatchEx_GetNameSpaceParent((*This).dispex, ppunk);
}

unsafe extern "C" fn impl_from_IProvideClassInfo(
    iface: *mut IProvideClassInfo,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IProvideClassInfo_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn ProvideClassInfo_QueryInterface(
    iface: *mut IProvideClassInfo,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IProvideClassInfo(iface);
    return htmldoc_query_interface(This, riid, ppv);
}
unsafe extern "system" fn ProvideClassInfo_AddRef(iface: *mut IProvideClassInfo) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IProvideClassInfo(iface);
    return htmldoc_addref(This);
}
unsafe extern "system" fn ProvideClassInfo_Release(iface: *mut IProvideClassInfo) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IProvideClassInfo(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn ProvideClassInfo_GetClassInfo(iface: *mut IProvideClassInfo, ppTI: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IProvideClassInfo(iface);
    return get_htmldoc_classinfo(ppTI);
}

unsafe extern "C" fn htmldoc_qi(
    mut This: *mut HTMLDocument,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> BOOL {
    *ppv = core::ptr::null_mut();
    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDocument2_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IDispatch, riid) != 0 {
        *ppv = &raw mut (*This).IDispatchEx_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IDispatchEx, riid) != 0 {
        *ppv = &raw mut (*This).IDispatchEx_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDocument, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDocument2_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDocument2, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDocument2_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDocument3, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDocument3_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDocument4, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDocument4_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDocument5, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDocument5_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDocument6, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDocument6_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDocument7, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDocument7_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IPersist, riid) != 0 {
        *ppv = &raw mut (*This).IPersistFile_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IPersistMoniker, riid) != 0 {
        *ppv = &raw mut (*This).IPersistMoniker_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IPersistFile, riid) != 0 {
        *ppv = &raw mut (*This).IPersistFile_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IMonikerProp, riid) != 0 {
        *ppv = &raw mut (*This).IMonikerProp_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleObject, riid) != 0 {
        *ppv = &raw mut (*This).IOleObject_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleDocument, riid) != 0 {
        *ppv = &raw mut (*This).IOleDocument_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleDocumentView, riid) != 0 {
        *ppv = &raw mut (*This).IOleDocumentView_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleInPlaceActiveObject, riid) != 0 {
        *ppv = &raw mut (*This).IOleInPlaceActiveObject_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IViewObject, riid) != 0 {
        *ppv = &raw mut (*This).IViewObjectEx_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IViewObject2, riid) != 0 {
        *ppv = &raw mut (*This).IViewObjectEx_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IViewObjectEx, riid) != 0 {
        *ppv = &raw mut (*This).IViewObjectEx_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleWindow, riid) != 0 {
        *ppv = &raw mut (*This).IOleInPlaceActiveObject_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleInPlaceObject, riid) != 0 {
        *ppv = &raw mut (*This).IOleInPlaceObjectWindowless_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleInPlaceObjectWindowless, riid) != 0 {
        *ppv = &raw mut (*This).IOleInPlaceObjectWindowless_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IServiceProvider, riid) != 0 {
        *ppv = &raw mut (*This).IServiceProvider_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleCommandTarget, riid) != 0 {
        *ppv = &raw mut (*This).IOleCommandTarget_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleControl, riid) != 0 {
        *ppv = &raw mut (*This).IOleControl_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHlinkTarget, riid) != 0 {
        *ppv = &raw mut (*This).IHlinkTarget_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IConnectionPointContainer, riid) != 0 {
        *ppv = &raw mut (*This).cp_container.IConnectionPointContainer_iface
            as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IPersistStreamInit, riid) != 0 {
        *ppv = &raw mut (*This).IPersistStreamInit_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const DIID_DispHTMLDocument, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLDocument2_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_ISupportErrorInfo, riid) != 0 {
        *ppv = &raw mut (*This).ISupportErrorInfo_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IPersistHistory, riid) != 0 {
        *ppv = &raw mut (*This).IPersistHistory_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IObjectWithSite, riid) != 0 {
        *ppv = &raw mut (*This).IObjectWithSite_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IOleContainer, riid) != 0 {
        *ppv = &raw mut (*This).IOleContainer_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IObjectSafety, riid) != 0 {
        *ppv = &raw mut (*This).IObjectSafety_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IProvideClassInfo, riid) != 0 {
        *ppv = &raw mut (*This).IProvideClassInfo_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const CLSID_CMarkup, riid) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"htmldoc_qi\0" as *const u8 as *const ::core::ffi::c_char,
                4320 as ::core::ffi::c_int,
                b"(%p)->(CLSID_CMarkup %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::null_mut();
    } else if IsEqualGUID(&raw const IID_IRunnableObject, riid) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"htmldoc_qi\0" as *const u8 as *const ::core::ffi::c_char,
                4323 as ::core::ffi::c_int,
                b"(%p)->(IID_IRunnableObject %p) returning NULL\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::null_mut();
    } else if IsEqualGUID(&raw const IID_IPersistPropertyBag, riid) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"htmldoc_qi\0" as *const u8 as *const ::core::ffi::c_char,
                4326 as ::core::ffi::c_int,
                b"(%p)->(IID_IPersistPropertyBag %p) returning NULL\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::null_mut();
    } else if IsEqualGUID(&raw const IID_IMarshal, riid) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_2: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_2: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_2,
                __dbch_2,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"htmldoc_qi\0" as *const u8 as *const ::core::ffi::c_char,
                4329 as ::core::ffi::c_int,
                b"(%p)->(IID_IMarshal %p) returning NULL\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::null_mut();
    } else if IsEqualGUID(&raw const IID_IExternalConnection, riid) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_3: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_3: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_3,
                __dbch_3,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"htmldoc_qi\0" as *const u8 as *const ::core::ffi::c_char,
                4332 as ::core::ffi::c_int,
                b"(%p)->(IID_IExternalConnection %p) returning NULL\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::null_mut();
    } else if IsEqualGUID(&raw const IID_IStdMarshalInfo, riid) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
            != 0
        {
            let __dbch_4: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_4: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_4,
                __dbch_4,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"htmldoc_qi\0" as *const u8 as *const ::core::ffi::c_char,
                4335 as ::core::ffi::c_int,
                b"(%p)->(IID_IStdMarshalInfo %p) returning NULL\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::null_mut();
    } else {
        return FALSE;
    }
    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
    }
    return TRUE;
}

unsafe extern "C" fn init_doc(
    doc: *mut HTMLDocument,
    unk_impl: *mut IUnknown,
    dispex: *mut IDispatchEx,
) {
    (*doc).IHTMLDocument2_iface.lpVtbl = &raw const HTMLDocumentVtbl;
    (*doc).IHTMLDocument3_iface.lpVtbl = &raw const HTMLDocument3Vtbl;
    (*doc).IHTMLDocument4_iface.lpVtbl = &raw const HTMLDocument4Vtbl;
    (*doc).IHTMLDocument5_iface.lpVtbl = &raw const HTMLDocument5Vtbl;
    (*doc).IHTMLDocument6_iface.lpVtbl = &raw const HTMLDocument6Vtbl;
    (*doc).IHTMLDocument7_iface.lpVtbl = &raw const HTMLDocument7Vtbl;
    (*doc).IDispatchEx_iface.lpVtbl = &raw const DocDispatchExVtbl;
    (*doc).ISupportErrorInfo_iface.lpVtbl = &raw const SupportErrorInfoVtbl;
    (*doc).IProvideClassInfo_iface.lpVtbl = &raw const ProvideClassInfoVtbl;

    (*doc).unk_impl = unk_impl;
    (*doc).dispex = dispex;
    (*doc).task_magic = get_task_target_magic();

    HTMLDocument_Persist_Init(doc);
    HTMLDocument_OleCmd_Init(doc);
    HTMLDocument_OleObj_Init(doc);
    HTMLDocument_View_Init(doc);
    HTMLDocument_Window_Init(doc);
    HTMLDocument_Service_Init(doc);
    HTMLDocument_Hlink_Init(doc);

    ConnectionPointContainer_Init(
        &raw mut (*doc).cp_container,
        &raw mut (*doc).IHTMLDocument2_iface as *mut IUnknown,
        &raw const HTMLDocument_cpc as *const cpc_entry_t,
    );
}

unsafe extern "C" fn destroy_htmldoc(This: *mut HTMLDocument) {
    remove_target_tasks((*This).task_magic);

    ConnectionPointContainer_Destroy(core::ptr::addr_of_mut!((*This).cp_container));
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLDocumentNode {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocumentNode, node)) as *mut HTMLDocumentNode
}

unsafe extern "C" fn HTMLDocumentNode_QI(
    mut iface: *mut HTMLDOMNode,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLDocumentNode = impl_from_HTMLDOMNode(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocumentNode_QI\0" as *const u8 as *const ::core::ffi::c_char,
            4399 as ::core::ffi::c_int,
            b"(%p)->(%s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_mshtml_guid(riid as *const GUID),
            ppv,
        );
    }
    if htmldoc_qi(&raw mut (*This).basedoc, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    }
    if IsEqualGUID(&raw const IID_IInternetHostSecurityManager, riid) != 0 {
        *ppv = &raw mut (*This).IInternetHostSecurityManager_iface as *mut ::core::ffi::c_void;
    } else {
        return HTMLDOMNode_QI(&raw mut (*This).node, riid, ppv);
    }
    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLDocumentNode_destructor(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLDocumentNode = impl_from_HTMLDOMNode(iface);
    let mut i: u32;

    i = 0;
    while i < (*This).elem_vars_cnt {
        heap_free(*(*This).elem_vars.offset(i as isize) as *mut core::ffi::c_void);
        i += 1;
    }
    heap_free((*This).elem_vars as *mut core::ffi::c_void);

    detach_events(This);
    if !(*This).body_event_target.is_null() {
        release_event_target((*This).body_event_target);
    }
    if !(*This).catmgr.is_null() {
        ICatInformation_Release((*This).catmgr);
    }

    detach_selection(This);
    detach_ranges(This);

    while list_empty(core::ptr::addr_of_mut!((*This).plugin_hosts)) == 0 {
        detach_plugin_host(LIST_ENTRY(
            list_head(core::ptr::addr_of_mut!((*This).plugin_hosts)),
            PluginHost,
            entry
        ));
    }

    if (*This).nsdoc.is_null() && !(*This).window.is_null() {
        /* document fragments own reference to inner window */
        IHTMLWindow2_Release(core::ptr::addr_of_mut!((*(*This).window).base.IHTMLWindow2_iface));
        (*This).window = core::ptr::null_mut();
    }

    heap_free((*This).event_vector as *mut core::ffi::c_void);
    destroy_htmldoc(core::ptr::addr_of_mut!((*This).basedoc));
}

unsafe extern "C" fn HTMLDocumentNode_clone(
    iface: *mut HTMLDOMNode,
    nsnode: *mut nsIDOMNode,
    ret: *mut *mut HTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDocumentNode = impl_from_HTMLDOMNode(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDocumentNode_clone\0" as *const u8 as *const ::core::ffi::c_char,
            4447 as ::core::ffi::c_int,
            b"%p\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn HTMLDocumentNode_traverse(
    iface: *mut HTMLDOMNode,
    cb: *mut nsCycleCollectionTraversalCallback,
) {
    let This: *mut HTMLDocumentNode = impl_from_HTMLDOMNode(iface);

    if !(*This).nsdoc.is_null() {
        note_cc_edge(
            (*This).nsdoc as *mut nsISupports,
            b"This->nsdoc\0".as_ptr() as *const ::core::ffi::c_char,
            cb,
        );
    }
}

unsafe extern "C" fn HTMLDocumentNode_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLDocumentNode = impl_from_HTMLDOMNode(iface);

    if !(*This).nsdoc.is_null() {
        let nsdoc: *mut nsIDOMHTMLDocument = (*This).nsdoc;

        release_document_mutation(This);
        (*This).nsdoc = core::ptr::null_mut();
        nsIDOMHTMLDocument_Release(nsdoc);
        (*This).window = core::ptr::null_mut();
    }
}

unsafe extern "C" fn HTMLDocumentFragment_clone(iface: *mut HTMLDOMNode, nsnode: *mut nsIDOMNode, ret: *mut *mut HTMLDOMNode) -> HRESULT {
    let This: *mut HTMLDocumentNode = impl_from_HTMLDOMNode(iface);
    let mut new_node: *mut HTMLDocumentNode = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = create_document_fragment(nsnode, (*This).node.doc, core::ptr::addr_of_mut!(new_node));
    if hres < 0 {
        return hres;
    }

    *ret = core::ptr::addr_of_mut!((*new_node).node);
    return S_OK;
}

unsafe extern "C" fn impl_from_DispatchEx(
    iface: *mut DispatchEx,
) -> *mut HTMLDocumentNode {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocumentNode, node.event_target.dispex)) as *mut HTMLDocumentNode
}

unsafe extern "C" fn HTMLDocumentNode_invoke(
    mut dispex: *mut DispatchEx,
    mut id: DISPID,
    mut lcid: LCID,
    mut flags: WORD,
    mut params: *mut DISPPARAMS,
    mut res: *mut VARIANT,
    mut ei: *mut EXCEPINFO,
    mut caller: *mut IServiceProvider,
) -> HRESULT {
    let mut This: *mut HTMLDocumentNode = impl_from_DispatchEx(dispex);
    let mut node_list: *mut nsIDOMNodeList = ::core::ptr::null_mut::<nsIDOMNodeList>();
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsnode: *mut nsIDOMNode = ::core::ptr::null_mut::<nsIDOMNode>();
    let mut node: *mut HTMLDOMNode = ::core::ptr::null_mut::<HTMLDOMNode>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if flags as ::core::ffi::c_int != DISPATCH_PROPERTYGET as ::core::ffi::c_int
        && flags as ::core::ffi::c_int
            != (DISPATCH_METHOD as ::core::ffi::c_int
                | DISPATCH_PROPERTYGET as ::core::ffi::c_int)
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLDocumentNode_invoke\0" as *const u8 as *const ::core::ffi::c_char,
                4525 as ::core::ffi::c_int,
                b"unsupported flags %x\n\0" as *const u8 as *const ::core::ffi::c_char,
                flags as ::core::ffi::c_int,
            );
        }
        return E_NOTIMPL as HRESULT;
    }

    i = (id as ::core::ffi::c_int - MSHTML_DISPID_CUSTOM_MIN as ::core::ffi::c_int)
        as ::core::ffi::c_uint;

    if (*This).nsdoc.is_null() || i >= (*This).elem_vars_cnt {
        return DISP_E_UNKNOWNNAME as HRESULT;
    }

    nsAString_InitDepend(
        core::ptr::addr_of_mut!(name_str),
        *(*This).elem_vars.offset(i as isize),
    );
    nsres = nsIDOMHTMLDocument_GetElementsByName(
        (*This).nsdoc,
        core::ptr::addr_of_mut!(name_str),
        core::ptr::addr_of_mut!(node_list),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(name_str));
    if nsres as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 {
        return E_FAIL as HRESULT;
    }

    nsres = nsIDOMNodeList_Item(
        node_list,
        0 as UINT32,
        core::ptr::addr_of_mut!(nsnode),
    );
    nsIDOMNodeList_Release(node_list);
    if nsres as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 || nsnode.is_null() {
        return DISP_E_UNKNOWNNAME as HRESULT;
    }

    hres = get_node(
        This,
        nsnode,
        TRUE as ::core::ffi::c_int,
        core::ptr::addr_of_mut!(node),
    );
    if hres < 0 as HRESULT {
        return hres;
    }

    (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*res).n1.n2.n3.pdispVal = core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface) as *mut IDispatch;
    return S_OK as HRESULT;
}

unsafe extern "C" fn HTMLDocumentNode_bind_event(mut dispex: *mut DispatchEx, mut eid: ::core::ffi::c_int) {
    let mut This: *mut HTMLDocumentNode = impl_from_DispatchEx(dispex);
    ensure_doc_nsevent_handler(This, eid as eventid_t);
}

unsafe extern "C" fn alloc_doc_node(doc_obj: *mut HTMLDocumentObj, window: *mut HTMLInnerWindow) -> *mut HTMLDocumentNode {
    let mut doc: *mut HTMLDocumentNode;

    doc = heap_alloc_zero(core::mem::size_of::<HTMLDocumentNode>() as size_t) as *mut HTMLDocumentNode;
    if doc.is_null() {
        return core::ptr::null_mut();
    }

    (*doc).ref_ = 1 as LONG;
    (*doc).basedoc.doc_node = doc;
    (*doc).basedoc.doc_obj = doc_obj;
    (*doc).basedoc.window = (*window).base.outer_window;
    (*doc).window = window;

    init_dispex(
        core::ptr::addr_of_mut!((*doc).node.event_target.dispex),
        core::ptr::addr_of_mut!((*doc).node.IHTMLDOMNode_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLDocumentNode_dispex),
    );
    init_doc(
        core::ptr::addr_of_mut!((*doc).basedoc),
        core::ptr::addr_of_mut!((*doc).node.IHTMLDOMNode_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*doc).node.event_target.dispex.IDispatchEx_iface),
    );
    HTMLDocumentNode_SecMgr_Init(doc);

    list_init(core::ptr::addr_of_mut!((*doc).selection_list));
    list_init(core::ptr::addr_of_mut!((*doc).range_list));
    list_init(core::ptr::addr_of_mut!((*doc).plugin_hosts));

    return doc;
}
#[no_mangle]
pub unsafe extern "C" fn create_doc_from_nsdoc(nsdoc: *mut nsIDOMHTMLDocument, doc_obj: *mut HTMLDocumentObj, window: *mut HTMLInnerWindow, ret: *mut *mut HTMLDocumentNode) -> HRESULT {
    let mut doc: *mut HTMLDocumentNode;

    doc = alloc_doc_node(doc_obj, window);
    if doc.is_null() {
        return E_OUTOFMEMORY;
    }

    if (*doc_obj).basedoc.window.is_null() || (*window).base.outer_window == (*doc_obj).basedoc.window {
        (*doc).basedoc.cp_container.forward_container = core::ptr::addr_of_mut!((*doc_obj).basedoc.cp_container) as *mut ConnectionPointContainer;
    }

    HTMLDOMNode_Init(doc, core::ptr::addr_of_mut!((*doc).node), nsdoc as *mut nsIDOMNode);

    nsIDOMHTMLDocument_AddRef(nsdoc);
    (*doc).nsdoc = nsdoc;

    init_document_mutation(doc);
    doc_init_events(doc);

    (*doc).node.vtbl = core::ptr::addr_of!(HTMLDocumentNodeImplVtbl);
    (*doc).node.cp_container = core::ptr::addr_of_mut!((*doc).basedoc.cp_container);

    *ret = doc;
    return S_OK;
}

unsafe extern "C" fn create_document_fragment(nsnode: *mut nsIDOMNode, doc_node: *mut HTMLDocumentNode, ret: *mut *mut HTMLDocumentNode) -> HRESULT {
    let mut doc_frag: *mut HTMLDocumentNode = core::ptr::null_mut();

    doc_frag = alloc_doc_node((*doc_node).basedoc.doc_obj, (*doc_node).window);
    if doc_frag.is_null() {
        return E_OUTOFMEMORY;
    }

    IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*(*doc_frag).window).base.IHTMLWindow2_iface));

    HTMLDOMNode_Init(doc_node, core::ptr::addr_of_mut!((*doc_frag).node), nsnode);
    (*doc_frag).node.vtbl = core::ptr::addr_of!(HTMLDocumentFragmentImplVtbl);
    (*doc_frag).node.cp_container = core::ptr::addr_of_mut!((*doc_frag).basedoc.cp_container);

    *ret = doc_frag;
    return S_OK;
}

unsafe extern "C" fn impl_from_ICustomDoc(
    iface: *mut ICustomDoc,
) -> *mut HTMLDocumentObj {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocumentObj, ICustomDoc_iface)) as *mut HTMLDocumentObj
}

unsafe extern "system" fn CustomDoc_QueryInterface(iface: *mut ICustomDoc, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocumentObj = impl_from_ICustomDoc(iface);

    if htmldoc_qi(&raw mut (*This).basedoc, riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    }

    if IsEqualGUID(&raw const IID_ICustomDoc, riid) != 0 {
        *ppv = &raw mut (*This).ICustomDoc_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_ITargetContainer, riid) != 0 {
        *ppv = &raw mut (*This).ITargetContainer_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn CustomDoc_AddRef(iface: *mut ICustomDoc) -> ULONG {
    let This: *mut HTMLDocumentObj = impl_from_ICustomDoc(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    return ref_0;
}

unsafe extern "system" fn CustomDoc_Release(iface: *mut ICustomDoc) -> ULONG {
    let mut This: *mut HTMLDocumentObj = impl_from_ICustomDoc(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        &raw mut (*This).ref_ as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as ULONG;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"CustomDoc_Release\0" as *const u8 as *const ::core::ffi::c_char,
            4713 as ::core::ffi::c_int,
            b"(%p) ref = %u\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    if ref_0 == 0 {
        let mut window_utils: *mut nsIDOMWindowUtils = ::core::ptr::null_mut::<nsIDOMWindowUtils>();
        if !(*This).basedoc.window.is_null() && !(*(*This).basedoc.window).nswindow.is_null() {
            get_nsinterface(
                (*(*This).basedoc.window).nswindow as *mut nsISupports,
                &raw const IID_nsIDOMWindowUtils,
                &raw mut window_utils as *mut *mut ::core::ffi::c_void,
            );
        }
        if !(*This).basedoc.doc_node.is_null() {
            (*(*This).basedoc.doc_node).basedoc.doc_obj =
                ::core::ptr::null_mut::<HTMLDocumentObj>();
            htmldoc_release(&raw mut (*(*This).basedoc.doc_node).basedoc);
        }
        if !(*This).basedoc.window.is_null() {
            (*(*This).basedoc.window).doc_obj = ::core::ptr::null_mut::<HTMLDocumentObj>();
            IHTMLWindow2_Release(&raw mut (*(*This).basedoc.window).base.IHTMLWindow2_iface);
        }
        if !(*This).basedoc.advise_holder.is_null() {
            IOleAdviseHolder_Release((*This).basedoc.advise_holder);
        }
        if !(*This).view_sink.is_null() {
            IAdviseSink_Release((*This).view_sink);
        }
        if !(*This).client.is_null() {
            IOleObject_SetClientSite(
                &raw mut (*This).basedoc.IOleObject_iface,
                ::core::ptr::null_mut::<IOleClientSite>(),
            );
        }
        if !(*This).hostui.is_null() {
            ICustomDoc_SetUIHandler(
                &raw mut (*This).ICustomDoc_iface,
                ::core::ptr::null_mut::<IDocHostUIHandler>(),
            );
        }
        if (*This).in_place_active != 0 {
            IOleInPlaceObjectWindowless_InPlaceDeactivate(
                &raw mut (*This).basedoc.IOleInPlaceObjectWindowless_iface,
            );
        }
        if !(*This).ipsite.is_null() {
            IOleDocumentView_SetInPlaceSite(
                &raw mut (*This).basedoc.IOleDocumentView_iface,
                ::core::ptr::null_mut::<IOleInPlaceSite>(),
            );
        }
        if !(*This).undomgr.is_null() {
            IOleUndoManager_Release((*This).undomgr);
        }
        if !(*This).editsvcs.is_null() {
            IHTMLEditServices_Release((*This).editsvcs);
        }
        if !(*This).tooltips_hwnd.is_null() {
            DestroyWindow((*This).tooltips_hwnd);
        }
        if !(*This).hwnd.is_null() {
            DestroyWindow((*This).hwnd);
        }
        heap_free((*This).mime as *mut ::core::ffi::c_void);
        destroy_htmldoc(&raw mut (*This).basedoc);
        release_dispex(&raw mut (*This).dispex);
        if !(*This).nscontainer.is_null() {
            NSContainer_Release((*This).nscontainer);
        }
        heap_free(This as *mut ::core::ffi::c_void);

        /* Force cycle collection */
        if !window_utils.is_null() {
            nsIDOMWindowUtils_CycleCollect(
                window_utils,
                ::core::ptr::null_mut::<nsICycleCollectorListener>(),
                0 as LONG,
            );
            nsIDOMWindowUtils_Release(window_utils);
        }
    }
    return ref_0;
}

unsafe extern "system" fn CustomDoc_SetUIHandler(
    iface: *mut ICustomDoc,
    pUIHandler: *mut IDocHostUIHandler,
) -> HRESULT {
    let mut This: *mut HTMLDocumentObj = impl_from_ICustomDoc(iface);
    let mut cmdtrg: *mut IOleCommandTarget = ::core::ptr::null_mut::<IOleCommandTarget>();
    let mut hres: HRESULT = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmldoc.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"CustomDoc_SetUIHandler\0" as *const u8 as *const ::core::ffi::c_char,
            4776 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pUIHandler,
        );
    }
    if (*This).custom_hostui != 0 && (*This).hostui == pUIHandler {
        return S_OK;
    }
    (*This).custom_hostui = TRUE as BOOL;
    if !(*This).hostui.is_null() {
        IDocHostUIHandler_Release((*This).hostui);
    }
    if !pUIHandler.is_null() {
        IDocHostUIHandler_AddRef(pUIHandler);
    }
    (*This).hostui = pUIHandler;
    if pUIHandler.is_null() {
        return S_OK;
    }
    hres = IDocHostUIHandler_QueryInterface(
        pUIHandler,
        &raw const IID_IOleCommandTarget,
        &raw mut cmdtrg as *mut *mut ::core::ffi::c_void,
    );
    if hres >= 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmldoc.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"CustomDoc_SetUIHandler\0" as *const u8 as *const ::core::ffi::c_char,
                4793 as ::core::ffi::c_int,
                b"custom UI handler supports IOleCommandTarget\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        IOleCommandTarget_Release(cmdtrg);
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDocument_Create(
    mut pUnkOuter: *mut IUnknown,
    riid: *const IID,
    mut ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut doc: *mut HTMLDocumentObj = core::ptr::null_mut::<HTMLDocumentObj>();
    let mut nswindow: *mut nsIDOMWindow = core::ptr::null_mut::<nsIDOMWindow>();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    doc = heap_alloc_zero(core::mem::size_of::<HTMLDocumentObj>() as usize) as *mut HTMLDocumentObj;
    if doc.is_null() {
        return E_OUTOFMEMORY;
    }

    init_dispex(
        core::ptr::addr_of_mut!((*doc).dispex),
        core::ptr::addr_of_mut!((*doc).ICustomDoc_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLDocumentObj_dispex),
    );
    init_doc(
        core::ptr::addr_of_mut!((*doc).basedoc),
        core::ptr::addr_of_mut!((*doc).ICustomDoc_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*doc).dispex.IDispatchEx_iface),
    );
    TargetContainer_Init(doc);

    (*doc).ICustomDoc_iface.lpVtbl = core::ptr::addr_of!(CustomDocVtbl);
    (*doc).ref_ = 1;
    (*doc).basedoc.doc_obj = doc;

    (*doc).usermode = UNKNOWN_USERMODE;

    init_binding_ui(doc);

    hres = create_nscontainer(doc, core::ptr::addr_of_mut!((*doc).nscontainer));
    if hres < 0 {
        ERR!("Failed to init Gecko, returning CLASS_E_CLASSNOTAVAILABLE\n");
        htmldoc_release(core::ptr::addr_of_mut!((*doc).basedoc));
        return hres;
    }

    hres = htmldoc_query_interface(core::ptr::addr_of_mut!((*doc).basedoc), riid, ppvObject);
    htmldoc_release(core::ptr::addr_of_mut!((*doc).basedoc));
    if hres < 0 {
        return hres;
    }

    nsres = nsIWebBrowser_GetContentDOMWindow((*(*doc).nscontainer).webbrowser, core::ptr::addr_of_mut!(nswindow));
    if NS_FAILED(nsres) {
        ERR!("GetContentDOMWindow failed: %08x\n", nsres);
    }

    hres = HTMLOuterWindow_Create(
        doc,
        nswindow,
        core::ptr::null_mut(), /* FIXME */
        core::ptr::addr_of_mut!((*doc).basedoc.window),
    );
    if !nswindow.is_null() {
        nsIDOMWindow_Release(nswindow);
    }
    if hres < 0 {
        htmldoc_release(core::ptr::addr_of_mut!((*doc).basedoc));
        return hres;
    }

    if (*doc).basedoc.doc_node.is_null()
        && !(*(*(*doc).basedoc.window).base.inner_window).doc.is_null()
    {
        (*doc).basedoc.doc_node = (*(*(*doc).basedoc.window).base.inner_window).doc;
        htmldoc_addref(core::ptr::addr_of_mut!((*(*doc).basedoc.doc_node).basedoc));
    }

    get_thread_hwnd();

    return S_OK;
}

// COM vtable tables — generated from htmldoc.c by vtbl_gen.py
/// htmldoc.c:1735 `static const IHTMLDocument2Vtbl HTMLDocumentVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDocumentVtbl: IHTMLDocument2Vtbl = IHTMLDocument2Vtbl {
    QueryInterface: Some(HTMLDocument_QueryInterface),
    AddRef: Some(HTMLDocument_AddRef),
    Release: Some(HTMLDocument_Release),
    GetTypeInfoCount: Some(HTMLDocument_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDocument_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDocument_GetIDsOfNames),
    Invoke: Some(HTMLDocument_Invoke),
    get_Script: Some(HTMLDocument_get_Script),
    get_all: Some(HTMLDocument_get_all),
    get_body: Some(HTMLDocument_get_body),
    get_activeElement: Some(HTMLDocument_get_activeElement),
    get_images: Some(HTMLDocument_get_images),
    get_applets: Some(HTMLDocument_get_applets),
    get_links: Some(HTMLDocument_get_links),
    get_forms: Some(HTMLDocument_get_forms),
    get_anchors: Some(HTMLDocument_get_anchors),
    put_title: Some(HTMLDocument_put_title),
    get_title: Some(HTMLDocument_get_title),
    get_scripts: Some(HTMLDocument_get_scripts),
    put_designMode: Some(HTMLDocument_put_designMode),
    get_designMode: Some(HTMLDocument_get_designMode),
    get_selection: Some(HTMLDocument_get_selection),
    get_readyState: Some(HTMLDocument_get_readyState),
    get_frames: Some(HTMLDocument_get_frames),
    get_embeds: Some(HTMLDocument_get_embeds),
    get_plugins: Some(HTMLDocument_get_plugins),
    put_alinkColor: Some(HTMLDocument_put_alinkColor),
    get_alinkColor: Some(HTMLDocument_get_alinkColor),
    put_bgColor: Some(HTMLDocument_put_bgColor),
    get_bgColor: Some(HTMLDocument_get_bgColor),
    put_fgColor: Some(HTMLDocument_put_fgColor),
    get_fgColor: Some(HTMLDocument_get_fgColor),
    put_linkColor: Some(HTMLDocument_put_linkColor),
    get_linkColor: Some(HTMLDocument_get_linkColor),
    put_vlinkColor: Some(HTMLDocument_put_vlinkColor),
    get_vlinkColor: Some(HTMLDocument_get_vlinkColor),
    get_referrer: Some(HTMLDocument_get_referrer),
    get_location: Some(HTMLDocument_get_location),
    get_lastModified: Some(HTMLDocument_get_lastModified),
    put_URL: Some(HTMLDocument_put_URL),
    get_URL: Some(HTMLDocument_get_URL),
    put_domain: Some(HTMLDocument_put_domain),
    get_domain: Some(HTMLDocument_get_domain),
    put_cookie: Some(HTMLDocument_put_cookie),
    get_cookie: Some(HTMLDocument_get_cookie),
    put_expando: Some(HTMLDocument_put_expando),
    get_expando: Some(HTMLDocument_get_expando),
    put_charset: Some(HTMLDocument_put_charset),
    get_charset: Some(HTMLDocument_get_charset),
    put_defaultCharset: Some(HTMLDocument_put_defaultCharset),
    get_defaultCharset: Some(HTMLDocument_get_defaultCharset),
    get_mimeType: Some(HTMLDocument_get_mimeType),
    get_fileSize: Some(HTMLDocument_get_fileSize),
    get_fileCreatedDate: Some(HTMLDocument_get_fileCreatedDate),
    get_fileModifiedDate: Some(HTMLDocument_get_fileModifiedDate),
    get_fileUpdatedDate: Some(HTMLDocument_get_fileUpdatedDate),
    get_security: Some(HTMLDocument_get_security),
    get_protocol: Some(HTMLDocument_get_protocol),
    get_nameProp: Some(HTMLDocument_get_nameProp),
    write: Some(HTMLDocument_write),
    writeln: Some(HTMLDocument_writeln),
    open: Some(HTMLDocument_open),
    close: Some(HTMLDocument_close),
    clear: Some(HTMLDocument_clear),
    queryCommandSupported: Some(HTMLDocument_queryCommandSupported),
    queryCommandEnabled: Some(HTMLDocument_queryCommandEnabled),
    queryCommandState: Some(HTMLDocument_queryCommandState),
    queryCommandIndeterm: Some(HTMLDocument_queryCommandIndeterm),
    queryCommandText: Some(HTMLDocument_queryCommandText),
    queryCommandValue: Some(HTMLDocument_queryCommandValue),
    execCommand: Some(HTMLDocument_execCommand),
    execCommandShowHelp: Some(HTMLDocument_execCommandShowHelp),
    createElement: Some(HTMLDocument_createElement),
    put_onhelp: Some(HTMLDocument_put_onhelp),
    get_onhelp: Some(HTMLDocument_get_onhelp),
    put_onclick: Some(HTMLDocument_put_onclick),
    get_onclick: Some(HTMLDocument_get_onclick),
    put_ondblclick: Some(HTMLDocument_put_ondblclick),
    get_ondblclick: Some(HTMLDocument_get_ondblclick),
    put_onkeyup: Some(HTMLDocument_put_onkeyup),
    get_onkeyup: Some(HTMLDocument_get_onkeyup),
    put_onkeydown: Some(HTMLDocument_put_onkeydown),
    get_onkeydown: Some(HTMLDocument_get_onkeydown),
    put_onkeypress: Some(HTMLDocument_put_onkeypress),
    get_onkeypress: Some(HTMLDocument_get_onkeypress),
    put_onmouseup: Some(HTMLDocument_put_onmouseup),
    get_onmouseup: Some(HTMLDocument_get_onmouseup),
    put_onmousedown: Some(HTMLDocument_put_onmousedown),
    get_onmousedown: Some(HTMLDocument_get_onmousedown),
    put_onmousemove: Some(HTMLDocument_put_onmousemove),
    get_onmousemove: Some(HTMLDocument_get_onmousemove),
    put_onmouseout: Some(HTMLDocument_put_onmouseout),
    get_onmouseout: Some(HTMLDocument_get_onmouseout),
    put_onmouseover: Some(HTMLDocument_put_onmouseover),
    get_onmouseover: Some(HTMLDocument_get_onmouseover),
    put_onreadystatechange: Some(HTMLDocument_put_onreadystatechange),
    get_onreadystatechange: Some(HTMLDocument_get_onreadystatechange),
    put_onafterupdate: Some(HTMLDocument_put_onafterupdate),
    get_onafterupdate: Some(HTMLDocument_get_onafterupdate),
    put_onrowexit: Some(HTMLDocument_put_onrowexit),
    get_onrowexit: Some(HTMLDocument_get_onrowexit),
    put_onrowenter: Some(HTMLDocument_put_onrowenter),
    get_onrowenter: Some(HTMLDocument_get_onrowenter),
    put_ondragstart: Some(HTMLDocument_put_ondragstart),
    get_ondragstart: Some(HTMLDocument_get_ondragstart),
    put_onselectstart: Some(HTMLDocument_put_onselectstart),
    get_onselectstart: Some(HTMLDocument_get_onselectstart),
    elementFromPoint: Some(HTMLDocument_elementFromPoint),
    get_parentWindow: Some(HTMLDocument_get_parentWindow),
    get_styleSheets: Some(HTMLDocument_get_styleSheets),
    put_onbeforeupdate: Some(HTMLDocument_put_onbeforeupdate),
    get_onbeforeupdate: Some(HTMLDocument_get_onbeforeupdate),
    put_onerrorupdate: Some(HTMLDocument_put_onerrorupdate),
    get_onerrorupdate: Some(HTMLDocument_get_onerrorupdate),
    toString: Some(HTMLDocument_toString),
    createStyleSheet: Some(HTMLDocument_createStyleSheet),
};

/// htmldoc.c:2373 `static const IHTMLDocument3Vtbl HTMLDocument3Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDocument3Vtbl: IHTMLDocument3Vtbl = IHTMLDocument3Vtbl {
    QueryInterface: Some(HTMLDocument3_QueryInterface),
    AddRef: Some(HTMLDocument3_AddRef),
    Release: Some(HTMLDocument3_Release),
    GetTypeInfoCount: Some(HTMLDocument3_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDocument3_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDocument3_GetIDsOfNames),
    Invoke: Some(HTMLDocument3_Invoke),
    releaseCapture: Some(HTMLDocument3_releaseCapture),
    recalc: Some(HTMLDocument3_recalc),
    createTextNode: Some(HTMLDocument3_createTextNode),
    get_documentElement: Some(HTMLDocument3_get_documentElement),
    get_uniqueID: Some(HTMLDocument3_uniqueID),
    attachEvent: Some(HTMLDocument3_attachEvent),
    detachEvent: Some(HTMLDocument3_detachEvent),
    put_onrowsdelete: Some(HTMLDocument3_put_onrowsdelete),
    get_onrowsdelete: Some(HTMLDocument3_get_onrowsdelete),
    put_onrowsinserted: Some(HTMLDocument3_put_onrowsinserted),
    get_onrowsinserted: Some(HTMLDocument3_get_onrowsinserted),
    put_oncellchange: Some(HTMLDocument3_put_oncellchange),
    get_oncellchange: Some(HTMLDocument3_get_oncellchange),
    put_ondatasetchanged: Some(HTMLDocument3_put_ondatasetchanged),
    get_ondatasetchanged: Some(HTMLDocument3_get_ondatasetchanged),
    put_ondataavailable: Some(HTMLDocument3_put_ondataavailable),
    get_ondataavailable: Some(HTMLDocument3_get_ondataavailable),
    put_ondatasetcomplete: Some(HTMLDocument3_put_ondatasetcomplete),
    get_ondatasetcomplete: Some(HTMLDocument3_get_ondatasetcomplete),
    put_onpropertychange: Some(HTMLDocument3_put_onpropertychange),
    get_onpropertychange: Some(HTMLDocument3_get_onpropertychange),
    put_dir: Some(HTMLDocument3_put_dir),
    get_dir: Some(HTMLDocument3_get_dir),
    put_oncontextmenu: Some(HTMLDocument3_put_oncontextmenu),
    get_oncontextmenu: Some(HTMLDocument3_get_oncontextmenu),
    put_onstop: Some(HTMLDocument3_put_onstop),
    get_onstop: Some(HTMLDocument3_get_onstop),
    createDocumentFragment: Some(HTMLDocument3_createDocumentFragment),
    get_parentDocument: Some(HTMLDocument3_get_parentDocument),
    put_enableDownload: Some(HTMLDocument3_put_enableDownload),
    get_enableDownload: Some(HTMLDocument3_get_enableDownload),
    put_baseUrl: Some(HTMLDocument3_put_baseUrl),
    get_baseUrl: Some(HTMLDocument3_get_baseUrl),
    get_childNodes: Some(HTMLDocument3_get_childNodes),
    put_inheritStyleSheets: Some(HTMLDocument3_put_inheritStyleSheets),
    get_inheritStyleSheets: Some(HTMLDocument3_get_inheritStyleSheets),
    put_onbeforeeditfocus: Some(HTMLDocument3_put_onbeforeeditfocus),
    get_onbeforeeditfocus: Some(HTMLDocument3_get_onbeforeeditfocus),
    getElementsByName: Some(HTMLDocument3_getElementsByName),
    getElementById: Some(HTMLDocument3_getElementById),
    getElementsByTagName: Some(HTMLDocument3_getElementsByTagName),
};

/// htmldoc.c:2607 `static const IHTMLDocument4Vtbl HTMLDocument4Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDocument4Vtbl: IHTMLDocument4Vtbl = IHTMLDocument4Vtbl {
    QueryInterface: Some(HTMLDocument4_QueryInterface),
    AddRef: Some(HTMLDocument4_AddRef),
    Release: Some(HTMLDocument4_Release),
    GetTypeInfoCount: Some(HTMLDocument4_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDocument4_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDocument4_GetIDsOfNames),
    Invoke: Some(HTMLDocument4_Invoke),
    focus: Some(HTMLDocument4_focus),
    hasFocus: Some(HTMLDocument4_hasFocus),
    put_onselectionchange: Some(HTMLDocument4_put_onselectionchange),
    get_onselectionchange: Some(HTMLDocument4_get_onselectionchange),
    get_namespaces: Some(HTMLDocument4_get_namespace),
    createDocumentFromUrl: Some(HTMLDocument4_createDocumentFromUrl),
    put_media: Some(HTMLDocument4_put_media),
    get_media: Some(HTMLDocument4_get_media),
    createEventObject: Some(HTMLDocument4_createEventObject),
    fireEvent: Some(HTMLDocument4_fireEvent),
    createRenderStyle: Some(HTMLDocument4_createRenderStyle),
    put_oncontrolselect: Some(HTMLDocument4_put_oncontrolselect),
    get_oncontrolselect: Some(HTMLDocument4_get_oncontrolselect),
    get_URLUnencoded: Some(HTMLDocument4_get_URLEncoded),
};

/// htmldoc.c:2879 `static const IHTMLDocument5Vtbl HTMLDocument5Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDocument5Vtbl: IHTMLDocument5Vtbl = IHTMLDocument5Vtbl {
    QueryInterface: Some(HTMLDocument5_QueryInterface),
    AddRef: Some(HTMLDocument5_AddRef),
    Release: Some(HTMLDocument5_Release),
    GetTypeInfoCount: Some(HTMLDocument5_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDocument5_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDocument5_GetIDsOfNames),
    Invoke: Some(HTMLDocument5_Invoke),
    put_onmousewheel: Some(HTMLDocument5_put_onmousewheel),
    get_onmousewheel: Some(HTMLDocument5_get_onmousewheel),
    get_doctype: Some(HTMLDocument5_get_doctype),
    get_implementation: Some(HTMLDocument5_get_implementation),
    createAttribute: Some(HTMLDocument5_createAttribute),
    createComment: Some(HTMLDocument5_createComment),
    put_onfocusin: Some(HTMLDocument5_put_onfocusin),
    get_onfocusin: Some(HTMLDocument5_get_onfocusin),
    put_onfocusout: Some(HTMLDocument5_put_onfocusout),
    get_onfocusout: Some(HTMLDocument5_get_onfocusout),
    put_onactivate: Some(HTMLDocument5_put_onactivate),
    get_onactivate: Some(HTMLDocument5_get_onactivate),
    put_ondeactivate: Some(HTMLDocument5_put_ondeactivate),
    get_ondeactivate: Some(HTMLDocument5_get_ondeactivate),
    put_onbeforeactivate: Some(HTMLDocument5_put_onbeforeactivate),
    get_onbeforeactivate: Some(HTMLDocument5_get_onbeforeactivate),
    put_onbeforedeactivate: Some(HTMLDocument5_put_onbeforedeactivate),
    get_onbeforedeactivate: Some(HTMLDocument5_get_onbeforedeactivate),
    get_compatMode: Some(HTMLDocument5_get_compatMode),
};

/// htmldoc.c:3023 `static const IHTMLDocument6Vtbl HTMLDocument6Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDocument6Vtbl: IHTMLDocument6Vtbl = IHTMLDocument6Vtbl {
    QueryInterface: Some(HTMLDocument6_QueryInterface),
    AddRef: Some(HTMLDocument6_AddRef),
    Release: Some(HTMLDocument6_Release),
    GetTypeInfoCount: Some(HTMLDocument6_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDocument6_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDocument6_GetIDsOfNames),
    Invoke: Some(HTMLDocument6_Invoke),
    get_compatible: Some(HTMLDocument6_get_compatible),
    get_documentMode: Some(HTMLDocument6_get_documentMode),
    put_onstorage: Some(HTMLDocument6_put_onstorage),
    get_onstorage: Some(HTMLDocument6_get_onstorage),
    put_onstoragecommit: Some(HTMLDocument6_put_onstoragecommit),
    get_onstoragecommit: Some(HTMLDocument6_get_onstoragecommit),
    getElementById: Some(HTMLDocument6_getElementById),
    updateSettings: Some(HTMLDocument6_updateSettings),
};

/// htmldoc.c:3826 `static const IHTMLDocument7Vtbl HTMLDocument7Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDocument7Vtbl: IHTMLDocument7Vtbl = IHTMLDocument7Vtbl {
    QueryInterface: Some(HTMLDocument7_QueryInterface),
    AddRef: Some(HTMLDocument7_AddRef),
    Release: Some(HTMLDocument7_Release),
    GetTypeInfoCount: Some(HTMLDocument7_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDocument7_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDocument7_GetIDsOfNames),
    Invoke: Some(HTMLDocument7_Invoke),
    get_defaultView: Some(HTMLDocument7_get_defaultView),
    createCDATASection: Some(HTMLDocument7_createCDATASection),
    getSelection: Some(HTMLDocument7_getSelection),
    getElementsByTagNameNS: Some(HTMLDocument7_getElementsByTagNameNS),
    createElementNS: Some(HTMLDocument7_createElementNS),
    createAttributeNS: Some(HTMLDocument7_createAttributeNS),
    put_onmsthumbnailclick: Some(HTMLDocument7_put_onmsthumbnailclick),
    get_onmsthumbnailclick: Some(HTMLDocument7_get_onmsthumbnailclick),
    get_characterSet: Some(HTMLDocument7_get_characterSet),
    createElement: Some(HTMLDocument7_createElement),
    createAttribute: Some(HTMLDocument7_createAttribute),
    getElementsByClassName: Some(HTMLDocument7_getElementByClassName),
    createProcessingInstruction: Some(HTMLDocument7_createProcessingInstruction),
    adoptNode: Some(HTMLDocument7_adoptNode),
    put_onmssitemodejumplistitemremoved: Some(HTMLDocument7_put_onmssitemodejumplistitemremoved),
    get_onmssitemodejumplistitemremoved: Some(HTMLDocument7_get_onmssitemodejumplistitemremoved),
    get_all: Some(HTMLDocument7_get_all),
    get_inputEncoding: Some(HTMLDocument7_get_inputEncoding),
    get_xmlEncoding: Some(HTMLDocument7_get_xmlEncoding),
    put_xmlStandalone: Some(HTMLDocument7_put_xmlStandalone),
    get_xmlStandalone: Some(HTMLDocument7_get_xmlStandalone),
    put_xmlVersion: Some(HTMLDocument7_put_xmlVersion),
    get_xmlVersion: Some(HTMLDocument7_get_xmlVersion),
    hasAttributes: Some(HTMLDocument7_hasAttributes),
    put_onabort: Some(HTMLDocument7_put_onabort),
    get_onabort: Some(HTMLDocument7_get_onabort),
    put_onblur: Some(HTMLDocument7_put_onblur),
    get_onblur: Some(HTMLDocument7_get_onblur),
    put_oncanplay: Some(HTMLDocument7_put_oncanplay),
    get_oncanplay: Some(HTMLDocument7_get_oncanplay),
    put_oncanplaythrough: Some(HTMLDocument7_put_oncanplaythrough),
    get_oncanplaythrough: Some(HTMLDocument7_get_oncanplaythrough),
    put_onchange: Some(HTMLDocument7_put_onchange),
    get_onchange: Some(HTMLDocument7_get_onchange),
    put_ondrag: Some(HTMLDocument7_put_ondrag),
    get_ondrag: Some(HTMLDocument7_get_ondrag),
    put_ondragend: Some(HTMLDocument7_put_ondragend),
    get_ondragend: Some(HTMLDocument7_get_ondragend),
    put_ondragenter: Some(HTMLDocument7_put_ondragenter),
    get_ondragenter: Some(HTMLDocument7_get_ondragenter),
    put_ondragleave: Some(HTMLDocument7_put_ondragleave),
    get_ondragleave: Some(HTMLDocument7_get_ondragleave),
    put_ondragover: Some(HTMLDocument7_put_ondragover),
    get_ondragover: Some(HTMLDocument7_get_ondragover),
    put_ondrop: Some(HTMLDocument7_put_ondrop),
    get_ondrop: Some(HTMLDocument7_get_ondrop),
    put_ondurationchange: Some(HTMLDocument7_put_ondurationchange),
    get_ondurationchange: Some(HTMLDocument7_get_ondurationchange),
    put_onemptied: Some(HTMLDocument7_put_onemptied),
    get_onemptied: Some(HTMLDocument7_get_onemptied),
    put_onended: Some(HTMLDocument7_put_onended),
    get_onended: Some(HTMLDocument7_get_onended),
    put_onerror: Some(HTMLDocument7_put_onerror),
    get_onerror: Some(HTMLDocument7_get_onerror),
    put_onfocus: Some(HTMLDocument7_put_onfocus),
    get_onfocus: Some(HTMLDocument7_get_onfocus),
    put_oninput: Some(HTMLDocument7_put_oninput),
    get_oninput: Some(HTMLDocument7_get_oninput),
    put_onload: Some(HTMLDocument7_put_onload),
    get_onload: Some(HTMLDocument7_get_onload),
    put_onloadeddata: Some(HTMLDocument7_put_onloadeddata),
    get_onloadeddata: Some(HTMLDocument7_get_onloadeddata),
    put_onloadedmetadata: Some(HTMLDocument7_put_onloadedmetadata),
    get_onloadedmetadata: Some(HTMLDocument7_get_onloadedmetadata),
    put_onloadstart: Some(HTMLDocument7_put_onloadstart),
    get_onloadstart: Some(HTMLDocument7_get_onloadstart),
    put_onpause: Some(HTMLDocument7_put_onpause),
    get_onpause: Some(HTMLDocument7_get_onpause),
    put_onplay: Some(HTMLDocument7_put_onplay),
    get_onplay: Some(HTMLDocument7_get_onplay),
    put_onplaying: Some(HTMLDocument7_put_onplaying),
    get_onplaying: Some(HTMLDocument7_get_onplaying),
    put_onprogress: Some(HTMLDocument7_put_onprogress),
    get_onprogress: Some(HTMLDocument7_get_onprogress),
    put_onratechange: Some(HTMLDocument7_put_onratechange),
    get_onratechange: Some(HTMLDocument7_get_onratechange),
    put_onreset: Some(HTMLDocument7_put_onreset),
    get_onreset: Some(HTMLDocument7_get_onreset),
    put_onscroll: Some(HTMLDocument7_put_onscroll),
    get_onscroll: Some(HTMLDocument7_get_onscroll),
    put_onseeked: Some(HTMLDocument7_put_onseekend),
    get_onseeked: Some(HTMLDocument7_get_onseekend),
    put_onseeking: Some(HTMLDocument7_put_onseeking),
    get_onseeking: Some(HTMLDocument7_get_onseeking),
    put_onselect: Some(HTMLDocument7_put_onselect),
    get_onselect: Some(HTMLDocument7_get_onselect),
    put_onstalled: Some(HTMLDocument7_put_onstalled),
    get_onstalled: Some(HTMLDocument7_get_onstalled),
    put_onsubmit: Some(HTMLDocument7_put_onsubmit),
    get_onsubmit: Some(HTMLDocument7_get_onsubmit),
    put_onsuspend: Some(HTMLDocument7_put_onsuspend),
    get_onsuspend: Some(HTMLDocument7_get_onsuspend),
    put_ontimeupdate: Some(HTMLDocument7_put_ontimeupdate),
    get_ontimeupdate: Some(HTMLDocument7_get_ontimeupdate),
    put_onvolumechange: Some(HTMLDocument7_put_onvolumechange),
    get_onvolumechange: Some(HTMLDocument7_get_onvolumechange),
    put_onwaiting: Some(HTMLDocument7_put_onwaiting),
    get_onwaiting: Some(HTMLDocument7_get_onwaiting),
    normalize: Some(HTMLDocument7_normalize),
    importNode: Some(HTMLDocument7_importNode),
    get_parentWindow: Some(HTMLDocument7_get_parentWindow),
    putref_body: Some(HTMLDocument7_put_body),
    get_body: Some(HTMLDocument7_get_body),
    get_head: Some(HTMLDocument7_get_head),
};

/// htmldoc.c:3977 `static const ISupportErrorInfoVtbl SupportErrorInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static SupportErrorInfoVtbl: ISupportErrorInfoVtbl = ISupportErrorInfoVtbl {
    QueryInterface: Some(SupportErrorInfo_QueryInterface),
    AddRef: Some(SupportErrorInfo_AddRef),
    Release: Some(SupportErrorInfo_Release),
    InterfaceSupportsErrorInfo: Some(SupportErrorInfo_InterfaceSupportsErrorInfo),
};

/// htmldoc.c:4184 `static const IDispatchExVtbl DocDispatchExVtbl`  (slot order: rust:types_amd64.rs)
pub static DocDispatchExVtbl: IDispatchExVtbl = IDispatchExVtbl {
    QueryInterface: Some(DocDispatchEx_QueryInterface),
    AddRef: Some(DocDispatchEx_AddRef),
    Release: Some(DocDispatchEx_Release),
    GetTypeInfoCount: Some(DocDispatchEx_GetTypeInfoCount),
    GetTypeInfo: Some(DocDispatchEx_GetTypeInfo),
    GetIDsOfNames: Some(DocDispatchEx_GetIDsOfNames),
    Invoke: Some(DocDispatchEx_Invoke),
    GetDispID: Some(DocDispatchEx_GetDispID),
    InvokeEx: Some(DocDispatchEx_InvokeEx),
    DeleteMemberByName: Some(DocDispatchEx_DeleteMemberByName),
    DeleteMemberByDispID: Some(DocDispatchEx_DeleteMemberByDispID),
    GetMemberProperties: Some(DocDispatchEx_GetMemberProperties),
    GetMemberName: Some(DocDispatchEx_GetMemberName),
    GetNextDispID: Some(DocDispatchEx_GetNextDispID),
    GetNameSpaceParent: Some(DocDispatchEx_GetNameSpaceParent),
};

/// htmldoc.c:4234 `static const IProvideClassInfoVtbl ProvideClassInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ProvideClassInfoVtbl: IProvideClassInfoVtbl = IProvideClassInfoVtbl {
    QueryInterface: Some(ProvideClassInfo_QueryInterface),
    AddRef: Some(ProvideClassInfo_AddRef),
    Release: Some(ProvideClassInfo_Release),
    GetClassInfoA: Some(ProvideClassInfo_GetClassInfo),
};

/// htmldoc.c:4473 `static const NodeImplVtbl HTMLDocumentNodeImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDocumentNodeImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLDocumentNode_QI),
    destructor: Some(HTMLDocumentNode_destructor),
    cpc_entries: HTMLDocument_cpc,
    clone: Some(HTMLDocumentNode_clone),
    handle_event: None,
    get_attr_col: None,
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: Some(HTMLDocumentNode_traverse),
    unlink: Some(HTMLDocumentNode_unlink),
    is_text_edit: None,
};

/// htmldoc.c:4569 `static const NodeImplVtbl HTMLDocumentFragmentImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDocumentFragmentImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLDocumentNode_QI),
    destructor: Some(HTMLDocumentNode_destructor),
    cpc_entries: HTMLDocument_cpc,
    clone: Some(HTMLDocumentFragment_clone),
    handle_event: None,
    get_attr_col: None,
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: None,
    unlink: None,
    is_text_edit: None,
};

/// htmldoc.c:4800 `static const ICustomDocVtbl CustomDocVtbl`  (slot order: rust:types_amd64.rs)
pub static CustomDocVtbl: ICustomDocVtbl = ICustomDocVtbl {
    QueryInterface: Some(CustomDoc_QueryInterface),
    AddRef: Some(CustomDoc_AddRef),
    Release: Some(CustomDoc_Release),
    SetUIHandler: Some(CustomDoc_SetUIHandler),
};
