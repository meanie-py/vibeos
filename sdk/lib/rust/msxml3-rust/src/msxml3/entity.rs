use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use ntdll_sys::nt::*;
pub static RUSTCONV_WSTR_A8A5494B9F0E: [u16; 7] = [0x0065u16, 0x006E, 0x0074, 0x0069, 0x0074, 0x0079, 0x0000];

use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut entity_se_tids: [tid_t; 3] = [IXMLDOMNode_tid, IXMLDOMEntity_tid, NULL_tid];

static mut domentity_attr_map: nodemap_funcs = unsafe {
    nodemap_funcs {
        get_named_item: Some(
            domentity_get_named_item
                as unsafe extern "C" fn(*const domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        set_named_item: Some(
            domentity_set_named_item
                as unsafe extern "C" fn(
                    *mut domnode,
                    *mut IXMLDOMNode,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_named_item: Some(
            domentity_remove_named_item
                as unsafe extern "C" fn(*mut domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_item: Some(
            domentity_get_item
                as unsafe extern "C" fn(*mut domnode, LONG, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_length: Some(
            domentity_get_length as unsafe extern "C" fn(*mut domnode, *mut LONG) -> HRESULT,
        ),
        get_qualified_item: Some(
            domentity_get_qualified_item
                as unsafe extern "C" fn(
                    *const domnode,
                    BSTR,
                    BSTR,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_qualified_item: Some(
            domentity_remove_qualified_item
                as unsafe extern "C" fn(*mut domnode, BSTR, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        next_node: Some(
            domentity_next_node
                as unsafe extern "C" fn(
                    *const domnode,
                    *mut LONG,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
    }
};

static mut domentity_iface_tids: [tid_t; 2] = [IXMLDOMEntity_tid, NULL_tid];

static mut domentity_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMEntity_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domentity_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct domentity {
    pub dispex: DispatchEx,
    pub IXMLDOMEntity_iface: IXMLDOMEntity,
    pub refcount: LONG,
    pub node: *mut domnode,
}
pub type Pdomentity = *mut domentity;

unsafe extern "C" fn impl_from_IXMLDOMEntity(iface: *mut IXMLDOMEntity) -> *mut domentity {
    return CONTAINING_RECORD!(iface, domentity, IXMLDOMEntity_iface);
}

unsafe extern "system" fn domentity_QueryInterface(iface: *mut IXMLDOMEntity, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let entity: *mut struct_domentity = impl_from_IXMLDOMEntity(iface);

    if IsEqualGUID(riid, &raw const IID_IXMLDOMEntity)
        || IsEqualGUID(riid, &raw const IID_IXMLDOMNode)
        || IsEqualGUID(riid, &raw const IID_IDispatch)
        || IsEqualGUID(riid, &raw const IID_IUnknown)
    {
        *obj = &raw mut (*entity).IXMLDOMEntity_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*entity).dispex, riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if node_query_interface((*entity).node, riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if IsEqualGUID(riid, &raw const IID_ISupportErrorInfo) {
        return node_create_supporterrorinfo(&raw const entity_se_tids as *const tid_t, obj);
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn domentity_AddRef(iface: *mut IXMLDOMEntity) -> ULONG {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);
    let refcount: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*entity).refcount));

    return refcount as ULONG;
}

unsafe extern "system" fn domentity_Release(iface: *mut IXMLDOMEntity) -> ULONG {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*entity).refcount) as ULONG;

    if refcount == 0 {
        domnode_release((*entity).node);
        free(entity as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn domentity_GetTypeInfoCount(iface: *mut IXMLDOMEntity, count: *mut UINT) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*entity).dispex.IDispatchEx_iface, count);
}

unsafe extern "system" fn domentity_GetTypeInfo(
    iface: *mut IXMLDOMEntity,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);
    return IDispatchEx_GetTypeInfo(&raw mut (*entity).dispex.IDispatchEx_iface, index, lcid, ti);
}

unsafe extern "system" fn domentity_GetIDsOfNames(iface: *mut IXMLDOMEntity, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let entity: *mut struct_domentity = impl_from_IXMLDOMEntity(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*entity).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn domentity_Invoke(
    iface: *mut IXMLDOMEntity,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    ei: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*entity).dispex.IDispatchEx_iface),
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
unsafe extern "system" fn domentity_get_nodeName(
    iface: *mut IXMLDOMEntity,
    p: *mut BSTR,
) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);

    return node_get_name((*entity).node, p);
}
unsafe extern "system" fn domentity_get_nodeValue(
    iface: *mut IXMLDOMEntity,
    v: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_put_nodeValue(
    iface: *mut IXMLDOMEntity,
    v: VARIANT,
) -> HRESULT {
    // FIXME("%p, %s: stub\n", iface, debugstr_variant(&v));
    E_NOTIMPL
}

unsafe extern "system" fn domentity_get_nodeType(iface: *mut IXMLDOMEntity, type_: *mut DOMNodeType) -> HRESULT {
    *type_ = NODE_ENTITY;
    return S_OK;
}
unsafe extern "system" fn domentity_get_parentNode(
    iface: *mut IXMLDOMEntity,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);

    return node_get_parent((*entity).node, parent);
}
unsafe extern "system" fn domentity_get_childNodes(
    iface: *mut IXMLDOMEntity,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, list);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_firstChild(
    iface: *mut IXMLDOMEntity,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_lastChild(
    iface: *mut IXMLDOMEntity,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, node);
    E_NOTIMPL
}

unsafe extern "system" fn domentity_get_previousSibling(iface: *mut IXMLDOMEntity, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);

    return node_get_previous_sibling((*entity).node, node);
}
unsafe extern "system" fn domentity_get_nextSibling(
    iface: *mut IXMLDOMEntity,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);

    return node_get_next_sibling((*entity).node, node);
}

unsafe extern "system" fn domentity_get_attributes(
    iface: *mut IXMLDOMEntity,
    map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);

    return create_nodemap((*entity).node, core::ptr::addr_of!(domentity_attr_map), map);
}
unsafe extern "system" fn domentity_insertBefore(
    iface: *mut IXMLDOMEntity,
    node: *mut IXMLDOMNode,
    refChild: VARIANT,
    out_node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p, %s, %p: stub\n", iface, node, debugstr_variant(&refChild), out_node);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_replaceChild(
    iface: *mut IXMLDOMEntity,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, newNode, oldNode, outOldNode);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_removeChild(
    iface: *mut IXMLDOMEntity,
    node: *mut IXMLDOMNode,
    oldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, node, oldNode);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_appendChild(
    iface: *mut IXMLDOMEntity,
    newNode: *mut IXMLDOMNode,
    outNewNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, newNode, outNewNode);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_hasChildNodes(
    iface: *mut IXMLDOMEntity,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}

unsafe extern "system" fn domentity_get_ownerDocument(iface: *mut IXMLDOMEntity, doc: *mut *mut IXMLDOMDocument) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);

    return node_get_owner_document((*entity).node, doc);
}
unsafe extern "system" fn domentity_cloneNode(
    iface: *mut IXMLDOMEntity,
    deep: VARIANT_BOOL,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %d, %p: stub\n", iface, deep, node);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_nodeTypeString(iface: *mut IXMLDOMEntity, p: *mut BSTR) -> HRESULT {
    return_bstr(RUSTCONV_WSTR_A8A5494B9F0E.as_ptr() as *const u16, p)
}

unsafe extern "system" fn domentity_get_text(iface: *mut IXMLDOMEntity, p: *mut BSTR) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);

    return node_get_text((*entity).node, p);
}
unsafe extern "system" fn domentity_put_text(iface: *mut IXMLDOMEntity, p: BSTR) -> HRESULT {
    // TRACE("%p, %s.\n", iface, debugstr_w(p));
    E_FAIL
}
unsafe extern "system" fn domentity_get_specified(
    iface: *mut IXMLDOMEntity,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_definition(
    iface: *mut IXMLDOMEntity,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_nodeTypedValue(
    iface: *mut IXMLDOMEntity,
    v: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_put_nodeTypedValue(
    iface: *mut IXMLDOMEntity,
    value: VARIANT,
) -> HRESULT {
    // FIXME("%p, %s: stub\n", iface, debugstr_variant(&value));
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_dataType(
    iface: *mut IXMLDOMEntity,
    v: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_put_dataType(
    iface: *mut IXMLDOMEntity,
    p: BSTR,
) -> HRESULT {
    // FIXME("%p, %s: stub\n", iface, debugstr_w(p));
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_xml(
    iface: *mut IXMLDOMEntity,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_transformNode(
    iface: *mut IXMLDOMEntity,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, node, p);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_selectNodes(
    iface: *mut IXMLDOMEntity,
    p: BSTR,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    // FIXME("%p, %s, %p: stub\n", iface, debugstr_w(p), list);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_selectSingleNode(
    iface: *mut IXMLDOMEntity,
    p: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %s, %p: stub\n", iface, debugstr_w(p), node);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_parsed(
    iface: *mut IXMLDOMEntity,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_namespaceURI(
    iface: *mut IXMLDOMEntity,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_prefix(
    iface: *mut IXMLDOMEntity,
    prefix: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, prefix);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_baseName(iface: *mut IXMLDOMEntity, p: *mut BSTR) -> HRESULT {
    let entity: *mut domentity = impl_from_IXMLDOMEntity(iface);

    return node_get_name((*entity).node, p);
}
unsafe extern "system" fn domentity_transformNodeToObject(
    iface: *mut IXMLDOMEntity,
    node: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    // FIXME("%p, %p, %s: stub\n", iface, node, debugstr_variant(&var1));
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_publicId(
    iface: *mut IXMLDOMEntity,
    id: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_systemId(
    iface: *mut IXMLDOMEntity,
    id: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn domentity_get_notationName(
    iface: *mut IXMLDOMEntity,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, p);
    E_NOTIMPL
}

unsafe extern "C" fn domentity_get_qualified_item(
    node: *const domnode,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    if name.is_null() || item.is_null() {
        return E_INVALIDARG;
    }

    return node_get_qualified_attribute(node, name, uri, item);
}

unsafe extern "C" fn domentity_get_named_item(
    node: *const domnode,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    if name.is_null() || item.is_null() {
        return E_INVALIDARG;
    }

    return node_get_attribute(node, name, item as *mut *mut IXMLDOMAttribute);
}

unsafe extern "C" fn domentity_set_named_item(
    node: *mut domnode,
    newItem: *mut IXMLDOMNode,
    namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // TRACE("%p, %p, %p.\n", node, newItem, namedItem );
    E_INVALIDARG
}

unsafe extern "C" fn domentity_remove_qualified_item(
    node: *mut domnode,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // TRACE("%p, %s, %s, %p.\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_INVALIDARG
}

unsafe extern "C" fn domentity_remove_named_item(
    node: *mut domnode,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // TRACE("%p, %s, %p.\n", node, debugstr_w(name), item);
    E_INVALIDARG
}

unsafe extern "C" fn domentity_get_item(
    node: *mut domnode,
    index: LONG,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // TRACE("%p, %ld, %p.\n", node, index, item);
    node_get_attribute_by_index(node, index, item)
}

unsafe extern "C" fn domentity_get_length(node: *mut domnode, length: *mut LONG) -> HRESULT {
    // TRACE("%p, %p.\n", node, length);
    node_get_attribute_count(node, length)
}

unsafe extern "C" fn domentity_next_node(
    node: *const domnode,
    iter: *mut LONG,
    nextNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %ld, %p.\n", node, *iter, nextNode);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn create_entity(node: *mut domnode, obj: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut domentity = core::ptr::null_mut();
    *obj = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<domentity>()) as *mut domentity;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMEntity_iface.lpVtbl = &raw const domentity_vtbl as *const IXMLDOMEntityVtbl;
    (*object).refcount = 1;
    (*object).node = domnode_addref(node);

    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMEntity_iface as *mut IUnknown,
        &raw mut domentity_dispex,
    );

    *obj = &raw mut (*object).IXMLDOMEntity_iface as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from entity.c by vtbl_gen.py
/// entity.c:441 `static const IXMLDOMEntityVtbl domentity_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domentity_vtbl: IXMLDOMEntityVtbl = IXMLDOMEntityVtbl {
    QueryInterface: Some(domentity_QueryInterface),
    AddRef: Some(domentity_AddRef),
    Release: Some(domentity_Release),
    GetTypeInfoCount: Some(domentity_GetTypeInfoCount),
    GetTypeInfo: Some(domentity_GetTypeInfo),
    GetIDsOfNames: Some(domentity_GetIDsOfNames),
    Invoke: Some(domentity_Invoke),
    get_nodeName: Some(domentity_get_nodeName),
    get_nodeValue: Some(domentity_get_nodeValue),
    put_nodeValue: Some(domentity_put_nodeValue),
    get_nodeType: Some(domentity_get_nodeType),
    get_parentNode: Some(domentity_get_parentNode),
    get_childNodes: Some(domentity_get_childNodes),
    get_firstChild: Some(domentity_get_firstChild),
    get_lastChild: Some(domentity_get_lastChild),
    get_previousSibling: Some(domentity_get_previousSibling),
    get_nextSibling: Some(domentity_get_nextSibling),
    get_attributes: Some(domentity_get_attributes),
    insertBefore: Some(domentity_insertBefore),
    replaceChild: Some(domentity_replaceChild),
    removeChild: Some(domentity_removeChild),
    appendChild: Some(domentity_appendChild),
    hasChildNodes: Some(domentity_hasChildNodes),
    get_ownerDocument: Some(domentity_get_ownerDocument),
    cloneNode: Some(domentity_cloneNode),
    get_nodeTypeString: Some(domentity_get_nodeTypeString),
    get_text: Some(domentity_get_text),
    put_text: Some(domentity_put_text),
    get_specified: Some(domentity_get_specified),
    get_definition: Some(domentity_get_definition),
    get_nodeTypedValue: Some(domentity_get_nodeTypedValue),
    put_nodeTypedValue: Some(domentity_put_nodeTypedValue),
    get_dataType: Some(domentity_get_dataType),
    put_dataType: Some(domentity_put_dataType),
    get_xml: Some(domentity_get_xml),
    transformNode: Some(domentity_transformNode),
    selectNodes: Some(domentity_selectNodes),
    selectSingleNode: Some(domentity_selectSingleNode),
    get_parsed: Some(domentity_get_parsed),
    get_namespaceURI: Some(domentity_get_namespaceURI),
    get_prefix: Some(domentity_get_prefix),
    get_baseName: Some(domentity_get_baseName),
    transformNodeToObject: Some(domentity_transformNodeToObject),
    get_publicId: Some(domentity_get_publicId),
    get_systemId: Some(domentity_get_systemId),
    get_notationName: Some(domentity_get_notationName),
};
