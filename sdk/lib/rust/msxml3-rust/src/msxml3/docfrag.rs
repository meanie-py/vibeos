use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut domfrag_se_tids: [tid_t; 3] = [IXMLDOMNode_tid, IXMLDOMDocumentFragment_tid, NULL_tid];

static mut domfrag_iface_tids: [tid_t; 2] = [IXMLDOMDocumentFragment_tid, NULL_tid];

static mut domfrag_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMDocumentFragment_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domfrag_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct domfrag {
    pub node: xmlnode,
    pub IXMLDOMDocumentFragment_iface: IXMLDOMDocumentFragment,
    pub ref_: LONG,
}

const __WINE_DBCL_TRACE: u32 = 3; // enum position in Wine's __wine_debug_class

static DOMFRAG_LASTCHILD_TRACE_FILE: &[u8] =
    b"dll/win32/msxml3/docfrag.c\0";
static DOMFRAG_LASTCHILD_TRACE_FUNC: &[u8] = b"domfrag_get_lastChild\0";
static DOMFRAG_LASTCHILD_TRACE_FMT: &[u8] = b"(%p)->(%p)\n\0";



unsafe extern "C" fn impl_from_IXMLDOMDocumentFragment(iface: *mut IXMLDOMDocumentFragment) -> *mut domfrag {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(domfrag, IXMLDOMDocumentFragment_iface)) as *mut domfrag;
}

unsafe extern "system" fn domfrag_QueryInterface(
    iface: *mut IXMLDOMDocumentFragment,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);

    if IsEqualGUID!(riid, &raw const IID_IXMLDOMDocumentFragment) != false
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMNode) != false
        || IsEqualGUID!(riid, &raw const IID_IDispatch) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if node_query_interface(&raw mut (*This).node, riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, &raw const IID_ISupportErrorInfo) != false {
        return node_create_supporterrorinfo(&raw const domfrag_se_tids as *const tid_t, ppvObject);
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMDocumentFragment_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn domfrag_AddRef(iface: *mut IXMLDOMDocumentFragment) -> ULONG {
    let domfrag: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*domfrag).ref_)) as ULONG;
    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}
unsafe extern "system" fn domfrag_Release(iface: *mut IXMLDOMDocumentFragment) -> ULONG {
    let domfrag: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*domfrag).ref_)) as ULONG;

    if ref_ == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*domfrag).node));
        free((domfrag).cast());
    }

    return ref_;
}

unsafe extern "system" fn domfrag_GetTypeInfoCount(
    iface: *mut IXMLDOMDocumentFragment,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn domfrag_GetTypeInfo(
    iface: *mut IXMLDOMDocumentFragment,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn domfrag_GetIDsOfNames(
    iface: *mut IXMLDOMDocumentFragment,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn domfrag_Invoke(
    iface: *mut IXMLDOMDocumentFragment,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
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

unsafe extern "system" fn domfrag_get_nodeName(
    iface: *mut IXMLDOMDocumentFragment,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);

    static document_fragmentW: [WCHAR; 19] = [
    0x0023u16, 0x0064, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x002D,
    0x0066, 0x0072, 0x0061, 0x0067, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000,
];

    WINE_TRACE!("(%p)->(%p)\n", This, p);

    return return_bstr(core::ptr::addr_of!(document_fragmentW) as *const WCHAR, p);
}
unsafe extern "system" fn domfrag_get_nodeValue(
    iface: *mut IXMLDOMDocumentFragment,
    value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, value);
    return return_null_var(value);
}

unsafe extern "system" fn domfrag_put_nodeValue(
    iface: *mut IXMLDOMDocumentFragment,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(value)));
    return E_FAIL;
}

unsafe extern "system" fn domfrag_get_nodeType(
    iface: *mut IXMLDOMDocumentFragment,
    domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    let _ = This;

    *domNodeType = NODE_DOCUMENT_FRAGMENT;
    return S_OK;
}

unsafe extern "system" fn domfrag_get_parentNode(
    iface: *mut IXMLDOMDocumentFragment,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_parent(core::ptr::addr_of_mut!((*This).node), parent);
}

unsafe extern "system" fn domfrag_get_childNodes(
    iface: *mut IXMLDOMDocumentFragment,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), outList);
}

unsafe extern "system" fn domfrag_get_firstChild(
    iface: *mut IXMLDOMDocumentFragment,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_first_child(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domfrag_get_lastChild(
    iface: *mut IXMLDOMDocumentFragment,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            DOMFRAG_LASTCHILD_TRACE_FILE.as_ptr() as *const i8,
            DOMFRAG_LASTCHILD_TRACE_FUNC.as_ptr() as *const i8,
            237,
            DOMFRAG_LASTCHILD_TRACE_FMT.as_ptr() as *const i8,
            This,
            domNode,
        );
    }
    return node_get_last_child(core::ptr::addr_of_mut!((*This).node), domNode);
}
unsafe extern "system" fn domfrag_get_previousSibling(
    mut iface: *mut IXMLDOMDocumentFragment,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    DPRINT1!("(%p)->(%p)\n", This, domNode);
    return return_null_node(domNode);
}

unsafe extern "system" fn domfrag_get_nextSibling(
    mut iface: *mut IXMLDOMDocumentFragment,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return return_null_node(domNode);
}

unsafe extern "system" fn domfrag_get_attributes(
    mut iface: *mut IXMLDOMDocumentFragment,
    mut attributeMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, attributeMap);
    return return_null_ptr(attributeMap as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn domfrag_insertBefore(
    iface: *mut IXMLDOMDocumentFragment,
    newNode: *mut IXMLDOMNode,
    mut refChild: VARIANT,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p %s %p)\n", This, newNode, debugstr_variant(core::ptr::addr_of_mut!(refChild)), outOldNode);
    return node_insert_before(
        core::ptr::addr_of_mut!((*This).node),
        newNode,
        core::ptr::addr_of_mut!(refChild),
        outOldNode,
    );
}

unsafe extern "system" fn domfrag_replaceChild(
    iface: *mut IXMLDOMDocumentFragment,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p %p %p)\n", This, newNode, oldNode, outOldNode);
    return node_replace_child(core::ptr::addr_of_mut!((*This).node), newNode, oldNode, outOldNode);
}

unsafe extern "system" fn domfrag_removeChild(
    iface: *mut IXMLDOMDocumentFragment,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, oldChild);
    return node_remove_child(core::ptr::addr_of_mut!((*This).node), child, oldChild);
}
unsafe extern "system" fn domfrag_appendChild(
    iface: *mut IXMLDOMDocumentFragment,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, outChild);
    return node_append_child(core::ptr::addr_of_mut!((*This).node), child, outChild);
}

unsafe extern "system" fn domfrag_hasChildNodes(
    iface: *mut IXMLDOMDocumentFragment,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return node_has_childnodes(core::ptr::addr_of_mut!((*This).node), ret);
}

unsafe extern "system" fn domfrag_get_ownerDocument(
    iface: *mut IXMLDOMDocumentFragment,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, doc);
    return node_get_owner_doc(core::ptr::addr_of_mut!((*This).node), doc);
}

unsafe extern "system" fn domfrag_cloneNode(
    iface: *mut IXMLDOMDocumentFragment,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return node_clone(core::ptr::addr_of_mut!((*This).node), deep, outNode);
}

unsafe extern "system" fn domfrag_get_nodeTypeString(
    iface: *mut IXMLDOMDocumentFragment,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    static documentfragmentW: [WCHAR; 17] = [
    0x0064u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0066, 0x0072,
    0x0061, 0x0067, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000,
];
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return return_bstr(core::ptr::addr_of!(documentfragmentW) as *const WCHAR, p);
}

unsafe extern "system" fn domfrag_get_text(
    iface: *mut IXMLDOMDocumentFragment,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domfrag_put_text(
    iface: *mut IXMLDOMDocumentFragment,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    return node_put_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domfrag_get_specified(
    iface: *mut IXMLDOMDocumentFragment,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isSpecified);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domfrag_get_definition(
    iface: *mut IXMLDOMDocumentFragment,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, definitionNode);
    return E_NOTIMPL;
}
unsafe extern "system" fn domfrag_get_nodeTypedValue(
    mut iface: *mut IXMLDOMDocumentFragment,
    mut v: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, v);
    return return_null_var(v);
}

unsafe extern "system" fn domfrag_put_nodeTypedValue(
    iface: *mut IXMLDOMDocumentFragment,
    typedValue: VARIANT,
) -> HRESULT {
    let mut typedValue = typedValue;
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(&raw mut typedValue));
    return E_NOTIMPL;
}

unsafe extern "system" fn domfrag_get_dataType(
    iface: *mut IXMLDOMDocumentFragment,
    typename: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    TRACE!("(%p)->(%p)\n", This, typename);
    return return_null_var(typename);
}

unsafe extern "system" fn domfrag_put_dataType(
    iface: *mut IXMLDOMDocumentFragment,
    p: BSTR,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const u16));

    if p.is_null() {
        return E_INVALIDARG;
    }

    return E_FAIL;
}

unsafe extern "system" fn domfrag_get_xml(
    iface: *mut IXMLDOMDocumentFragment,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_xml(
        core::ptr::addr_of_mut!((*This).node),
        (FALSE) as BOOL,
        p,
    );
}
unsafe extern "system" fn domfrag_transformNode(
    iface: *mut IXMLDOMDocumentFragment,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, node, p);
    return node_transform_node(core::ptr::addr_of_mut!((*This).node), node, p);
}

unsafe extern "system" fn domfrag_selectNodes(
    iface: *mut IXMLDOMDocumentFragment,
    p: BSTR,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outList);
    return node_select_nodes(core::ptr::addr_of_mut!((*This).node), p, outList);
}

unsafe extern "system" fn domfrag_selectSingleNode(
    iface: *mut IXMLDOMDocumentFragment,
    p: BSTR,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const u16), outNode);
    return node_select_singlenode(core::ptr::addr_of_mut!((*This).node), p, outNode);
}

unsafe extern "system" fn domfrag_get_parsed(
    iface: *mut IXMLDOMDocumentFragment,
    isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);

    *isParsed = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domfrag_get_namespaceURI(
    iface: *mut IXMLDOMDocumentFragment,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return node_get_namespaceURI(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domfrag_get_prefix(
    iface: *mut IXMLDOMDocumentFragment,
    prefix: *mut BSTR,
) -> HRESULT {
    let This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, prefix);
    return return_null_bstr(prefix);
}

unsafe extern "system" fn domfrag_get_baseName(
    iface: *mut IXMLDOMDocumentFragment,
    name: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    FIXME!("(%p)->(%p): needs test\n", This, name);
    return return_null_bstr(name);
}

unsafe extern "system" fn domfrag_transformNodeToObject(
    mut iface: *mut IXMLDOMDocumentFragment,
    mut domNode: *mut IXMLDOMNode,
    mut var1: VARIANT,
) -> HRESULT {
    let mut This: *mut domfrag = impl_from_IXMLDOMDocumentFragment(iface);
    WINE_FIXME!("(%p)->(%p %s)\n", This, domNode, debugstr_variant(core::ptr::addr_of_mut!(var1)));
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_doc_fragment(fragment: xmlNodePtr) -> *mut IUnknown {
    let mut This: *mut domfrag = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<domfrag>()) as *mut domfrag;
    if This.is_null() {
        return core::ptr::null_mut();
    }

    (*This).IXMLDOMDocumentFragment_iface.lpVtbl =
        core::ptr::addr_of!(domfrag_vtbl) as *const IXMLDOMDocumentFragmentVtbl;
    (*This).ref_ = 1;

    init_xmlnode(
        core::ptr::addr_of_mut!((*This).node),
        fragment,
        core::ptr::addr_of_mut!((*This).IXMLDOMDocumentFragment_iface) as *mut IXMLDOMNode,
        core::ptr::addr_of_mut!(domfrag_dispex),
    );

    return core::ptr::addr_of_mut!((*This).IXMLDOMDocumentFragment_iface) as *mut IUnknown;
}

// COM vtable tables — generated from docfrag.c by vtbl_gen.py
/// docfrag.c:521 `static const IXMLDOMDocumentFragmentVtbl domfrag_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domfrag_vtbl: IXMLDOMDocumentFragmentVtbl = IXMLDOMDocumentFragmentVtbl {
    QueryInterface: Some(domfrag_QueryInterface),
    AddRef: Some(domfrag_AddRef),
    Release: Some(domfrag_Release),
    GetTypeInfoCount: Some(domfrag_GetTypeInfoCount),
    GetTypeInfo: Some(domfrag_GetTypeInfo),
    GetIDsOfNames: Some(domfrag_GetIDsOfNames),
    Invoke: Some(domfrag_Invoke),
    get_nodeName: Some(domfrag_get_nodeName),
    get_nodeValue: Some(domfrag_get_nodeValue),
    put_nodeValue: Some(domfrag_put_nodeValue),
    get_nodeType: Some(domfrag_get_nodeType),
    get_parentNode: Some(domfrag_get_parentNode),
    get_childNodes: Some(domfrag_get_childNodes),
    get_firstChild: Some(domfrag_get_firstChild),
    get_lastChild: Some(domfrag_get_lastChild),
    get_previousSibling: Some(domfrag_get_previousSibling),
    get_nextSibling: Some(domfrag_get_nextSibling),
    get_attributes: Some(domfrag_get_attributes),
    insertBefore: Some(domfrag_insertBefore),
    replaceChild: Some(domfrag_replaceChild),
    removeChild: Some(domfrag_removeChild),
    appendChild: Some(domfrag_appendChild),
    hasChildNodes: Some(domfrag_hasChildNodes),
    get_ownerDocument: Some(domfrag_get_ownerDocument),
    cloneNode: Some(domfrag_cloneNode),
    get_nodeTypeString: Some(domfrag_get_nodeTypeString),
    get_text: Some(domfrag_get_text),
    put_text: Some(domfrag_put_text),
    get_specified: Some(domfrag_get_specified),
    get_definition: Some(domfrag_get_definition),
    get_nodeTypedValue: Some(domfrag_get_nodeTypedValue),
    put_nodeTypedValue: Some(domfrag_put_nodeTypedValue),
    get_dataType: Some(domfrag_get_dataType),
    put_dataType: Some(domfrag_put_dataType),
    get_xml: Some(domfrag_get_xml),
    transformNode: Some(domfrag_transformNode),
    selectNodes: Some(domfrag_selectNodes),
    selectSingleNode: Some(domfrag_selectSingleNode),
    get_parsed: Some(domfrag_get_parsed),
    get_namespaceURI: Some(domfrag_get_namespaceURI),
    get_prefix: Some(domfrag_get_prefix),
    get_baseName: Some(domfrag_get_baseName),
    transformNodeToObject: Some(domfrag_transformNodeToObject),
};
