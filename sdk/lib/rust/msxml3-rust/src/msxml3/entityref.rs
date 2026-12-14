use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_275F8C26314B: [u16; 16] = [
    0x0065u16, 0x006E, 0x0074, 0x0069, 0x0074, 0x0079, 0x0072, 0x0065, 0x0066, 0x0065,
    0x0072, 0x0065, 0x006E, 0x0063, 0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut domentityref_se_tids: [tid_t; 3] =
    [IXMLDOMNode_tid, IXMLDOMEntityReference_tid, NULL_tid];

static mut domentityref_iface_tids: [tid_t; 2] = [IXMLDOMEntityReference_tid, NULL_tid];

static mut domentityref_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMEntityReference_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domentityref_iface_tids as *const tid_t,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct entityref {
    pub dispex: DispatchEx,
    pub IXMLDOMEntityReference_iface: IXMLDOMEntityReference,
    pub refcount: LONG,
    pub node: *mut domnode,
}

unsafe extern "C" fn impl_from_IXMLDOMEntityReference(iface: *mut IXMLDOMEntityReference) -> *mut entityref {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(entityref, IXMLDOMEntityReference_iface)) as *mut entityref;
}
unsafe extern "system" fn entityref_QueryInterface(iface: *mut IXMLDOMEntityReference, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    if IsEqualGUID!(riid, &IID_IXMLDOMEntityReference)
        || IsEqualGUID!(riid, &IID_IXMLDOMNode)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*ref_).dispex), riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if node_query_interface((*ref_).node, riid, obj) != false {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if IsEqualGUID!(riid, &IID_ISupportErrorInfo) {
        return node_create_supporterrorinfo(core::ptr::addr_of!(domentityref_se_tids) as *const tid_t, obj);
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn entityref_AddRef(iface: *mut IXMLDOMEntityReference) -> ULONG {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*ref_).refcount)) as ULONG;

    return refcount;
}
unsafe extern "system" fn entityref_Release(iface: *mut IXMLDOMEntityReference) -> ULONG {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*ref_0).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        domnode_release((*ref_0).node);
        free(ref_0 as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn entityref_GetTypeInfoCount(iface: *mut IXMLDOMEntityReference, count: *mut UINT) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*ref_0).dispex.IDispatchEx_iface, count);
}

unsafe extern "system" fn entityref_GetTypeInfo(
    iface: *mut IXMLDOMEntityReference,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*ref_0).dispex.IDispatchEx_iface), index, lcid, ti);
}

unsafe extern "system" fn entityref_GetIDsOfNames(iface: *mut IXMLDOMEntityReference, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*ref_).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn entityref_Invoke(
    iface: *mut IXMLDOMEntityReference,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    ei: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*ref_0).dispex.IDispatchEx_iface),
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
unsafe extern "system" fn entityref_get_nodeName(iface: *mut IXMLDOMEntityReference, p: *mut BSTR) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_name((*ref_).node, p);
}

unsafe extern "system" fn entityref_get_nodeValue(iface: *mut IXMLDOMEntityReference, value: *mut VARIANT) -> HRESULT {
    return return_null_var(value);
}
unsafe extern "system" fn entityref_put_nodeValue(
    iface: *mut IXMLDOMEntityReference,
    value: VARIANT,
) -> HRESULT {
    TRACE!("%p, %s.\n", iface, debugstr_variant(&value));
    E_FAIL
}
unsafe extern "system" fn entityref_get_nodeType(
    iface: *mut IXMLDOMEntityReference,
    type_: *mut DOMNodeType,
) -> HRESULT {
    *type_ = NODE_ENTITY_REFERENCE;
    return S_OK;
}

unsafe extern "system" fn entityref_get_parentNode(
    iface: *mut IXMLDOMEntityReference,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_parent((*ref_0).node, parent);
}

unsafe extern "system" fn entityref_get_childNodes(
    iface: *mut IXMLDOMEntityReference,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_child_nodes((*ref_0).node, list);
}
unsafe extern "system" fn entityref_get_firstChild(iface: *mut IXMLDOMEntityReference, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_first_child((*ref_0).node, node);
}

unsafe extern "system" fn entityref_get_lastChild(iface: *mut IXMLDOMEntityReference, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_last_child((*ref_0).node, node);
}
unsafe extern "system" fn entityref_get_previousSibling(iface: *mut IXMLDOMEntityReference, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_previous_sibling((*ref_).node, node);
}
unsafe extern "system" fn entityref_get_nextSibling(iface: *mut IXMLDOMEntityReference, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_next_sibling((*ref_0).node, node);
}

unsafe extern "system" fn entityref_get_attributes(
    iface: *mut IXMLDOMEntityReference,
    map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    return return_null_ptr(map as *mut *mut core::ffi::c_void);
}
unsafe extern "system" fn entityref_insertBefore(
    iface: *mut IXMLDOMEntityReference,
    newNode: *mut IXMLDOMNode,
    mut refChild: VARIANT,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_insert_before((*ref_).node, newNode, &raw mut refChild, outOldNode);
}
unsafe extern "system" fn entityref_replaceChild(iface: *mut IXMLDOMEntityReference, newNode: *mut IXMLDOMNode, oldNode: *mut IXMLDOMNode, outOldNode: *mut *mut IXMLDOMNode) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_replace_child((*ref_).node, newNode, oldNode, outOldNode);
}
unsafe extern "system" fn entityref_removeChild(
    iface: *mut IXMLDOMEntityReference,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_remove_child((*ref_).node, child, oldChild);
}

unsafe extern "system" fn entityref_appendChild(
    iface: *mut IXMLDOMEntityReference,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_append_child((*ref_0).node, child, outChild);
}
unsafe extern "system" fn entityref_hasChildNodes(iface: *mut IXMLDOMEntityReference, ret: *mut VARIANT_BOOL) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_has_childnodes((*ref_0).node, ret);
}
unsafe extern "system" fn entityref_get_ownerDocument(iface: *mut IXMLDOMEntityReference, doc: *mut *mut IXMLDOMDocument) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return node_get_owner_document((*ref_0).node, doc);
}

unsafe extern "system" fn entityref_cloneNode(iface: *mut IXMLDOMEntityReference, deep: VARIANT_BOOL, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_clone((*ref_0).node, deep, node);
}

unsafe extern "system" fn entityref_get_nodeTypeString(iface: *mut IXMLDOMEntityReference, p: *mut BSTR) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_275F8C26314B.as_ptr(), p);
}
unsafe extern "system" fn entityref_get_text(iface: *mut IXMLDOMEntityReference, p: *mut BSTR) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return node_get_text((*ref_).node, p);
}
unsafe extern "system" fn entityref_put_text(iface: *mut IXMLDOMEntityReference, p: BSTR) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_put_data((*ref_).node, p);
}
unsafe extern "system" fn entityref_get_specified(
    iface: *mut IXMLDOMEntityReference,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn entityref_get_definition(
    iface: *mut IXMLDOMEntityReference,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}

unsafe extern "system" fn entityref_get_nodeTypedValue(iface: *mut IXMLDOMEntityReference, v: *mut VARIANT) -> HRESULT {
    return return_null_var(v);
}
unsafe extern "system" fn entityref_put_nodeTypedValue(
    iface: *mut IXMLDOMEntityReference,
    v: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn entityref_get_dataType(
    iface: *mut IXMLDOMEntityReference,
    v: *mut VARIANT,
) -> HRESULT {
    return_null_var(v)
}
unsafe extern "system" fn entityref_put_dataType(iface: *mut IXMLDOMEntityReference, p: BSTR) -> HRESULT {
    WINE_TRACE!("%p, %s.\n", iface, debugstr_w(p as *const WCHAR));
    if p.is_null() {
        return E_INVALIDARG;
    }
    return E_FAIL;
}
unsafe extern "system" fn entityref_get_xml(iface: *mut IXMLDOMEntityReference, p: *mut BSTR) -> HRESULT {
    let ref_0: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_xml((*ref_0).node, p);
}
unsafe extern "system" fn entityref_transformNode(iface: *mut IXMLDOMEntityReference, node: *mut IXMLDOMNode, p: *mut BSTR) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_transform_node((*ref_).node, node, p);
}

unsafe extern "system" fn entityref_selectNodes(iface: *mut IXMLDOMEntityReference, p: BSTR, list: *mut *mut IXMLDOMNodeList) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_select_nodes((*ref_).node, p, list);
}

unsafe extern "system" fn entityref_selectSingleNode(iface: *mut IXMLDOMEntityReference, p: BSTR, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_select_singlenode((*ref_).node, p, node);
}
unsafe extern "system" fn entityref_get_parsed(
    iface: *mut IXMLDOMEntityReference,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    WINE_FIXME!("%p, %p: stub!\n", iface, v);
    *v = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn entityref_get_namespaceURI(
    iface: *mut IXMLDOMEntityReference,
    p: *mut BSTR,
) -> HRESULT {
    return_null_bstr(p)
}
unsafe extern "system" fn entityref_get_prefix(
    iface: *mut IXMLDOMEntityReference,
    prefix: *mut BSTR,
) -> HRESULT {
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        TRACE!(
            "%p, %p.\n",
            iface,
            prefix
        );
    }
    return return_null_bstr(prefix);
}
unsafe extern "system" fn entityref_get_baseName(iface: *mut IXMLDOMEntityReference, name: *mut BSTR) -> HRESULT {
    let ref_: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_name((*ref_).node, name);
}
unsafe extern "system" fn entityref_transformNodeToObject(
    iface: *mut IXMLDOMEntityReference,
    node: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    FIXME!("%p, %p, %s.\n", iface, node, debugstr_variant(&var1));
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn create_entity_ref(node: *mut domnode, obj: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut entityref = core::ptr::null_mut();

    *obj = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<entityref>()) as _) as *mut entityref;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMEntityReference_iface.lpVtbl = &raw const entityref_vtbl as *const IXMLDOMEntityReferenceVtbl;
    (*object).refcount = 1;
    (*object).node = domnode_addref(node);

    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMEntityReference_iface as *mut IUnknown,
        &raw mut domentityref_dispex,
    );

    *obj = &raw mut (*object).IXMLDOMEntityReference_iface as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from entityref.c by vtbl_gen.py
/// entityref.c:449 `static const IXMLDOMEntityReferenceVtbl entityref_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static entityref_vtbl: IXMLDOMEntityReferenceVtbl = IXMLDOMEntityReferenceVtbl {
    QueryInterface: Some(entityref_QueryInterface),
    AddRef: Some(entityref_AddRef),
    Release: Some(entityref_Release),
    GetTypeInfoCount: Some(entityref_GetTypeInfoCount),
    GetTypeInfo: Some(entityref_GetTypeInfo),
    GetIDsOfNames: Some(entityref_GetIDsOfNames),
    Invoke: Some(entityref_Invoke),
    get_nodeName: Some(entityref_get_nodeName),
    get_nodeValue: Some(entityref_get_nodeValue),
    put_nodeValue: Some(entityref_put_nodeValue),
    get_nodeType: Some(entityref_get_nodeType),
    get_parentNode: Some(entityref_get_parentNode),
    get_childNodes: Some(entityref_get_childNodes),
    get_firstChild: Some(entityref_get_firstChild),
    get_lastChild: Some(entityref_get_lastChild),
    get_previousSibling: Some(entityref_get_previousSibling),
    get_nextSibling: Some(entityref_get_nextSibling),
    get_attributes: Some(entityref_get_attributes),
    insertBefore: Some(entityref_insertBefore),
    replaceChild: Some(entityref_replaceChild),
    removeChild: Some(entityref_removeChild),
    appendChild: Some(entityref_appendChild),
    hasChildNodes: Some(entityref_hasChildNodes),
    get_ownerDocument: Some(entityref_get_ownerDocument),
    cloneNode: Some(entityref_cloneNode),
    get_nodeTypeString: Some(entityref_get_nodeTypeString),
    get_text: Some(entityref_get_text),
    put_text: Some(entityref_put_text),
    get_specified: Some(entityref_get_specified),
    get_definition: Some(entityref_get_definition),
    get_nodeTypedValue: Some(entityref_get_nodeTypedValue),
    put_nodeTypedValue: Some(entityref_put_nodeTypedValue),
    get_dataType: Some(entityref_get_dataType),
    put_dataType: Some(entityref_put_dataType),
    get_xml: Some(entityref_get_xml),
    transformNode: Some(entityref_transformNode),
    selectNodes: Some(entityref_selectNodes),
    selectSingleNode: Some(entityref_selectSingleNode),
    get_parsed: Some(entityref_get_parsed),
    get_namespaceURI: Some(entityref_get_namespaceURI),
    get_prefix: Some(entityref_get_prefix),
    get_baseName: Some(entityref_get_baseName),
    transformNodeToObject: Some(entityref_transformNodeToObject),
};
