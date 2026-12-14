use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_3ED85A6D1EE6: [u16; 19] = [
    0x0023u16, 0x0064, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x002D,
    0x0066, 0x0072, 0x0061, 0x0067, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_4352B9496A43: [u16; 17] = [
    0x0064u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0066, 0x0072,
    0x0061, 0x0067, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut docfrag_se_tids: [tid_t; 3] = [IXMLDOMNode_tid, IXMLDOMDocumentFragment_tid, NULL_tid];

static mut docfrag_iface_tids: [tid_t; 2] = [IXMLDOMDocumentFragment_tid, NULL_tid];

static mut docfrag_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMDocumentFragment_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const docfrag_iface_tids as *const tid_t,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug channel name
pub const __WINE_DEFAULT_DEBUG_CHANNEL_NAME: &[u8; 6] = b"msxml\0";

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _docfrag {
    pub dispex: DispatchEx,
    pub IXMLDOMDocumentFragment_iface: IXMLDOMDocumentFragment,
    pub refcount: LONG,
    pub node: *mut domnode,
}
pub type docfrag = _docfrag;
pub type Pdocfrag = *mut docfrag;
unsafe extern "C" fn impl_from_IXMLDOMDocumentFragment(iface: *mut IXMLDOMDocumentFragment) -> *mut docfrag {
    return CONTAINING_RECORD!(iface, docfrag, IXMLDOMDocumentFragment_iface);
}

unsafe extern "system" fn docfrag_QueryInterface(iface: *mut IXMLDOMDocumentFragment, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    if IsEqualGUID!(riid, &IID_IXMLDOMDocumentFragment)
        || IsEqualGUID!(riid, &IID_IXMLDOMNode)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*docfrag).dispex, riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if node_query_interface((*docfrag).node, riid, obj) != false {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if IsEqualGUID!(riid, &IID_ISupportErrorInfo) {
        return node_create_supporterrorinfo(&raw const docfrag_se_tids as *const tid_t, obj);
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMDocumentFragment_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn docfrag_AddRef(iface: *mut IXMLDOMDocumentFragment) -> ULONG {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*docfrag).refcount)) as ULONG;

    return refcount;
}

unsafe extern "system" fn docfrag_Release(iface: *mut IXMLDOMDocumentFragment) -> ULONG {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*docfrag).refcount as *mut LONG) as ULONG;

    if refcount == 0 {
        domnode_release((*docfrag).node);
        free(docfrag as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn docfrag_GetTypeInfoCount(
    iface: *mut IXMLDOMDocumentFragment,
    count: *mut UINT,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*docfrag).dispex.IDispatchEx_iface, count);
}

unsafe extern "system" fn docfrag_GetTypeInfo(
    iface: *mut IXMLDOMDocumentFragment,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return IDispatchEx_GetTypeInfo(&raw mut (*docfrag).dispex.IDispatchEx_iface, index, lcid, ti);
}

unsafe extern "system" fn docfrag_GetIDsOfNames(
    iface: *mut IXMLDOMDocumentFragment,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*docfrag).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn docfrag_Invoke(
    iface: *mut IXMLDOMDocumentFragment,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    ei: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*docfrag).dispex.IDispatchEx_iface),
        dispIdMember,
        riid,
        lcid,
        flags,
        params,
        result,
        ei,
        puArgErr,
    );
}
unsafe extern "system" fn docfrag_get_nodeName(iface: *mut IXMLDOMDocumentFragment, p: *mut BSTR) -> HRESULT {
    return_bstr(RUSTCONV_WSTR_3ED85A6D1EE6.as_ptr() as *const u16, p)
}
unsafe extern "system" fn docfrag_get_nodeValue(iface: *mut IXMLDOMDocumentFragment, value: *mut VARIANT) -> HRESULT {
    return_null_var(value)
}
unsafe extern "system" fn docfrag_put_nodeValue(
    iface: *mut IXMLDOMDocumentFragment,
    value: VARIANT,
) -> HRESULT {
    TRACE!("%p, %s.\n", iface, debugstr_variant(&value));
    E_FAIL
}

unsafe extern "system" fn docfrag_get_nodeType(
    iface: *mut IXMLDOMDocumentFragment,
    type_: *mut DOMNodeType,
) -> HRESULT {
    *type_ = NODE_DOCUMENT_FRAGMENT;
    return S_OK;
}
unsafe extern "system" fn docfrag_get_parentNode(iface: *mut IXMLDOMDocumentFragment, parent: *mut *mut IXMLDOMNode) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_parent((*docfrag).node, parent);
}
unsafe extern "system" fn docfrag_get_childNodes(
    iface: *mut IXMLDOMDocumentFragment,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_child_nodes((*docfrag).node, list);
}

unsafe extern "system" fn docfrag_get_firstChild(
    iface: *mut IXMLDOMDocumentFragment,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_first_child((*docfrag).node, node);
}

unsafe extern "system" fn docfrag_get_lastChild(
    iface: *mut IXMLDOMDocumentFragment,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_last_child((*docfrag).node, node);
}
unsafe extern "system" fn docfrag_get_previousSibling(
    iface: *mut IXMLDOMDocumentFragment,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return return_null_node(node);
}
unsafe extern "system" fn docfrag_get_nextSibling(
    iface: *mut IXMLDOMDocumentFragment,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return return_null_node(node);
}

unsafe extern "system" fn docfrag_get_attributes(iface: *mut IXMLDOMDocumentFragment, map: *mut *mut IXMLDOMNamedNodeMap) -> HRESULT {
    return return_null_ptr(map as *mut *mut core::ffi::c_void);
}
unsafe extern "system" fn docfrag_insertBefore(iface: *mut IXMLDOMDocumentFragment, newNode: *mut IXMLDOMNode, refChild: VARIANT, outOldNode: *mut *mut IXMLDOMNode) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    let mut refChild = refChild;
    return node_insert_before((*docfrag).node, newNode, &mut refChild as *mut VARIANT, outOldNode);
}
unsafe extern "system" fn docfrag_replaceChild(
    iface: *mut IXMLDOMDocumentFragment,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    /* TODO: test */
    return node_replace_child((*docfrag).node, newNode, oldNode, outOldNode);
}

unsafe extern "system" fn docfrag_removeChild(iface: *mut IXMLDOMDocumentFragment, child: *mut IXMLDOMNode, oldChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_remove_child((*docfrag).node, child, oldChild);
}

unsafe extern "system" fn docfrag_appendChild(iface: *mut IXMLDOMDocumentFragment, child: *mut IXMLDOMNode, outChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_append_child((*docfrag).node, child, outChild);
}

unsafe extern "system" fn docfrag_hasChildNodes(
    iface: *mut IXMLDOMDocumentFragment,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_has_childnodes((*docfrag).node, ret);
}
unsafe extern "system" fn docfrag_get_ownerDocument(
    iface: *mut IXMLDOMDocumentFragment,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_owner_document((*docfrag).node, doc);
}

unsafe extern "system" fn docfrag_cloneNode(iface: *mut IXMLDOMDocumentFragment, deep: VARIANT_BOOL, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_clone((*docfrag).node, deep, node);
}
unsafe extern "system" fn docfrag_get_nodeTypeString(
    iface: *mut IXMLDOMDocumentFragment,
    p: *mut BSTR,
) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_4352B9496A43.as_ptr() as *const WCHAR, p);
}
unsafe extern "system" fn docfrag_get_text(
    iface: *mut IXMLDOMDocumentFragment,
    p: *mut BSTR,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_text((*docfrag).node, p);
}

unsafe extern "system" fn docfrag_put_text(iface: *mut IXMLDOMDocumentFragment, p: BSTR) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_put_data((*docfrag).node, p as *const WCHAR);
}
unsafe extern "system" fn docfrag_get_specified(
    iface: *mut IXMLDOMDocumentFragment,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    WINE_FIXME!("%p, %p stub!\n", iface, v);
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn docfrag_get_definition(
    iface: *mut IXMLDOMDocumentFragment,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn docfrag_get_nodeTypedValue(
    iface: *mut IXMLDOMDocumentFragment,
    v: *mut VARIANT,
) -> HRESULT {
    return return_null_var(v);
}
unsafe extern "system" fn docfrag_put_nodeTypedValue(
    iface: *mut IXMLDOMDocumentFragment,
    v: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn docfrag_get_dataType(
    iface: *mut IXMLDOMDocumentFragment,
    v: *mut VARIANT,
) -> HRESULT {
    return_null_var(v)
}
unsafe extern "system" fn docfrag_put_dataType(
    iface: *mut IXMLDOMDocumentFragment,
    p: BSTR,
) -> HRESULT {
    if p.is_null() {
        return E_INVALIDARG;
    }
    return E_FAIL;
}
unsafe extern "system" fn docfrag_get_xml(iface: *mut IXMLDOMDocumentFragment, p: *mut BSTR) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_get_xml((*docfrag).node, p);
}

unsafe extern "system" fn docfrag_transformNode(
    iface: *mut IXMLDOMDocumentFragment,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_transform_node((*docfrag).node, node, p);
}

unsafe extern "system" fn docfrag_selectNodes(
    iface: *mut IXMLDOMDocumentFragment,
    p: BSTR,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_select_nodes((*docfrag).node, p, list);
}

unsafe extern "system" fn docfrag_selectSingleNode(
    iface: *mut IXMLDOMDocumentFragment,
    p: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let docfrag: *mut docfrag = impl_from_IXMLDOMDocumentFragment(iface);

    return node_select_singlenode((*docfrag).node, p, node);
}
unsafe extern "system" fn docfrag_get_parsed(
    iface: *mut IXMLDOMDocumentFragment,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn docfrag_get_namespaceURI(
    iface: *mut IXMLDOMDocumentFragment,
    p: *mut BSTR,
) -> HRESULT {
    WINE_TRACE!("%p, %p.\n", iface, p);
    return return_null_bstr(p);
}
unsafe extern "system" fn docfrag_get_prefix(
    iface: *mut IXMLDOMDocumentFragment,
    prefix: *mut BSTR,
) -> HRESULT {
    TRACE!("%p, %p.
", iface, prefix);
    return_null_bstr(prefix)
}
unsafe extern "system" fn docfrag_get_baseName(
    iface: *mut IXMLDOMDocumentFragment,
    name: *mut BSTR,
) -> HRESULT {
    return return_null_bstr(name);
}
unsafe extern "system" fn docfrag_transformNodeToObject(
    iface: *mut IXMLDOMDocumentFragment,
    node: *mut IXMLDOMNode,
    var: VARIANT,
) -> HRESULT {
    FIXME!("%p, %p, %s.\n", iface, node, debugstr_variant(&var));
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn create_doc_fragment(node: *mut domnode, obj: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut docfrag = core::ptr::null_mut::<docfrag>();

    *obj = core::ptr::null_mut::<IUnknown>();

    object = calloc(1, (core::mem::size_of::<docfrag>()) as _) as *mut docfrag;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMDocumentFragment_iface.lpVtbl = &raw const docfrag_vtbl as *const IXMLDOMDocumentFragmentVtbl;
    (*object).refcount = 1;
    (*object).node = domnode_addref(node);

    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMDocumentFragment_iface as *mut IUnknown,
        &raw mut docfrag_dispex,
    );

    *obj = &raw mut (*object).IXMLDOMDocumentFragment_iface as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from docfrag.c by vtbl_gen.py
/// docfrag.c:443 `static const IXMLDOMDocumentFragmentVtbl docfrag_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static docfrag_vtbl: IXMLDOMDocumentFragmentVtbl = IXMLDOMDocumentFragmentVtbl {
    QueryInterface: Some(docfrag_QueryInterface),
    AddRef: Some(docfrag_AddRef),
    Release: Some(docfrag_Release),
    GetTypeInfoCount: Some(docfrag_GetTypeInfoCount),
    GetTypeInfo: Some(docfrag_GetTypeInfo),
    GetIDsOfNames: Some(docfrag_GetIDsOfNames),
    Invoke: Some(docfrag_Invoke),
    get_nodeName: Some(docfrag_get_nodeName),
    get_nodeValue: Some(docfrag_get_nodeValue),
    put_nodeValue: Some(docfrag_put_nodeValue),
    get_nodeType: Some(docfrag_get_nodeType),
    get_parentNode: Some(docfrag_get_parentNode),
    get_childNodes: Some(docfrag_get_childNodes),
    get_firstChild: Some(docfrag_get_firstChild),
    get_lastChild: Some(docfrag_get_lastChild),
    get_previousSibling: Some(docfrag_get_previousSibling),
    get_nextSibling: Some(docfrag_get_nextSibling),
    get_attributes: Some(docfrag_get_attributes),
    insertBefore: Some(docfrag_insertBefore),
    replaceChild: Some(docfrag_replaceChild),
    removeChild: Some(docfrag_removeChild),
    appendChild: Some(docfrag_appendChild),
    hasChildNodes: Some(docfrag_hasChildNodes),
    get_ownerDocument: Some(docfrag_get_ownerDocument),
    cloneNode: Some(docfrag_cloneNode),
    get_nodeTypeString: Some(docfrag_get_nodeTypeString),
    get_text: Some(docfrag_get_text),
    put_text: Some(docfrag_put_text),
    get_specified: Some(docfrag_get_specified),
    get_definition: Some(docfrag_get_definition),
    get_nodeTypedValue: Some(docfrag_get_nodeTypedValue),
    put_nodeTypedValue: Some(docfrag_put_nodeTypedValue),
    get_dataType: Some(docfrag_get_dataType),
    put_dataType: Some(docfrag_put_dataType),
    get_xml: Some(docfrag_get_xml),
    transformNode: Some(docfrag_transformNode),
    selectNodes: Some(docfrag_selectNodes),
    selectSingleNode: Some(docfrag_selectSingleNode),
    get_parsed: Some(docfrag_get_parsed),
    get_namespaceURI: Some(docfrag_get_namespaceURI),
    get_prefix: Some(docfrag_get_prefix),
    get_baseName: Some(docfrag_get_baseName),
    transformNodeToObject: Some(docfrag_transformNodeToObject),
};
