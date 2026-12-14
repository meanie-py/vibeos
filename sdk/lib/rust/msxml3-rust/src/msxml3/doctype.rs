use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_77EA83B99B95: [u16; 13] = [
    0x0064u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0074, 0x0079,
    0x0070, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut doctype_se_tids: [tid_t; 3] = [IXMLDOMNode_tid, IXMLDOMDocumentType_tid, NULL_tid];

static mut domdoctype_entities_map: nodemap_funcs = unsafe {
    nodemap_funcs {
        get_named_item: Some(
            domdoctype_entities_get_named_item
                as unsafe extern "C" fn(*const domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        set_named_item: Some(
            domdoctype_entities_set_named_item
                as unsafe extern "C" fn(
                    *mut domnode,
                    *mut IXMLDOMNode,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_named_item: Some(
            domdoctype_entities_remove_named_item
                as unsafe extern "C" fn(*mut domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_item: Some(
            domdoctype_entities_get_item
                as unsafe extern "C" fn(*mut domnode, LONG, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_length: Some(
            domdoctype_entities_get_length
                as unsafe extern "C" fn(*mut domnode, *mut LONG) -> HRESULT,
        ),
        get_qualified_item: Some(
            domdoctype_entities_get_qualified_item
                as unsafe extern "C" fn(
                    *const domnode,
                    BSTR,
                    BSTR,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_qualified_item: Some(
            domdoctype_entities_remove_qualified_item
                as unsafe extern "C" fn(*mut domnode, BSTR, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        next_node: Some(
            domdoctype_entities_next_node
                as unsafe extern "C" fn(
                    *const domnode,
                    *mut LONG,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
    }
};

static mut domdoctype_notations_map: nodemap_funcs = unsafe {
    nodemap_funcs {
        get_named_item: Some(
            domdoctype_notations_get_named_item
                as unsafe extern "C" fn(*const domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        set_named_item: Some(
            domdoctype_notations_set_named_item
                as unsafe extern "C" fn(
                    *mut domnode,
                    *mut IXMLDOMNode,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_named_item: Some(
            domdoctype_notations_remove_named_item
                as unsafe extern "C" fn(*mut domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_item: Some(
            domdoctype_notations_get_item
                as unsafe extern "C" fn(*mut domnode, LONG, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_length: Some(
            domdoctype_notations_get_length
                as unsafe extern "C" fn(*mut domnode, *mut LONG) -> HRESULT,
        ),
        get_qualified_item: Some(
            domdoctype_notations_get_qualified_item
                as unsafe extern "C" fn(
                    *const domnode,
                    BSTR,
                    BSTR,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_qualified_item: Some(
            domdoctype_notations_remove_qualified_item
                as unsafe extern "C" fn(*mut domnode, BSTR, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        next_node: Some(
            domdoctype_notations_next_node
                as unsafe extern "C" fn(
                    *const domnode,
                    *mut LONG,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
    }
};

static mut domdoctype_iface_tids: [tid_t; 2] = [IXMLDOMDocumentType_tid, NULL_tid];

static mut domdoctype_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMDocumentType_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domdoctype_iface_tids as *const tid_t,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct domdoctype {
    pub dispex: DispatchEx,
    pub IXMLDOMDocumentType_iface: IXMLDOMDocumentType,
    pub refcount: LONG,
    pub node: *mut domnode,
}

unsafe extern "C" fn impl_from_IXMLDOMDocumentType(
    mut iface: *mut IXMLDOMDocumentType,
) -> *mut domdoctype {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(domdoctype, IXMLDOMDocumentType_iface),
    ) as *mut domdoctype;
}

unsafe extern "system" fn domdoctype_QueryInterface(iface: *mut IXMLDOMDocumentType, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    if IsEqualGUID!(riid, &IID_IXMLDOMDocumentType)
        || IsEqualGUID!(riid, &IID_IXMLDOMNode)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *obj = &mut (*doctype).IXMLDOMDocumentType_iface as *mut _ as *mut core::ffi::c_void;
    } else if dispex_query_interface(&mut (*doctype).dispex, riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if node_query_interface((*doctype).node, riid, obj) != false {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if IsEqualGUID!(riid, &IID_ISupportErrorInfo) {
        return node_create_supporterrorinfo(&doctype_se_tids as *const _ as *const tid_t, obj);
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn domdoctype_AddRef(iface: *mut IXMLDOMDocumentType) -> ULONG {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    let refcount: LONG = InterlockedIncrement(&raw mut (*doctype).refcount) as LONG;

    return refcount as ULONG;
}
unsafe extern "system" fn domdoctype_Release(mut iface: *mut IXMLDOMDocumentType) -> ULONG {
    let mut doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    let mut refcount: ULONG = InterlockedDecrement(&raw mut (*doctype).refcount as *mut ::core::ffi::c_long) as ULONG;
    if refcount == 0 {
        domnode_release((*doctype).node);
        free(doctype as *mut ::core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn domdoctype_GetTypeInfoCount(
    iface: *mut IXMLDOMDocumentType,
    count: *mut UINT,
) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*doctype).dispex.IDispatchEx_iface), count);
}
unsafe extern "system" fn domdoctype_GetTypeInfo(
    mut iface: *mut IXMLDOMDocumentType,
    mut index: UINT,
    mut lcid: LCID,
    mut ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return IDispatchEx_GetTypeInfo(
        &raw mut (*doctype).dispex.IDispatchEx_iface,
        index,
        lcid,
        ti,
    );
}
unsafe extern "system" fn domdoctype_GetIDsOfNames(
    mut iface: *mut IXMLDOMDocumentType,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return IDispatchEx_GetIDsOfNames(
        &raw mut (*doctype).dispex.IDispatchEx_iface,
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn domdoctype_Invoke(
    iface: *mut IXMLDOMDocumentType,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    ei: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*doctype).dispex.IDispatchEx_iface),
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

unsafe extern "system" fn domdoctype_get_nodeName(
    iface: *mut IXMLDOMDocumentType,
    p: *mut BSTR,
) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_get_name((*doctype).node, p);
}
unsafe extern "system" fn domdoctype_get_nodeValue(iface: *mut IXMLDOMDocumentType, v: *mut VARIANT) -> HRESULT {
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        TRACE!(
            "%p, %p.\n",
            iface,
            v
        );
    }
    return_null_var(v)
}
unsafe extern "system" fn domdoctype_put_nodeValue(
    iface: *mut IXMLDOMDocumentType,
    v: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s: stub\n", iface, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_nodeType(iface: *mut IXMLDOMDocumentType, type_: *mut DOMNodeType) -> HRESULT {
    *type_ = NODE_DOCUMENT_TYPE;
    return S_OK;
}
unsafe extern "system" fn domdoctype_get_parentNode(
    mut iface: *mut IXMLDOMDocumentType,
    mut parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_get_parent((*doctype).node, parent);
}
unsafe extern "system" fn domdoctype_get_childNodes(
    mut iface: *mut IXMLDOMDocumentType,
    mut list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return node_get_child_nodes((*doctype).node, list);
}
unsafe extern "system" fn domdoctype_get_firstChild(
    iface: *mut IXMLDOMDocumentType,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_get_first_child((*doctype).node, node);
}
unsafe extern "system" fn domdoctype_get_lastChild(iface: *mut IXMLDOMDocumentType, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_get_last_child((*doctype).node, node);
}
unsafe extern "system" fn domdoctype_get_previousSibling(iface: *mut IXMLDOMDocumentType, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_get_previous_sibling((*doctype).node, node);
}
unsafe extern "system" fn domdoctype_get_nextSibling(
    iface: *mut IXMLDOMDocumentType,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_get_next_sibling((*doctype).node, node);
}
unsafe extern "system" fn domdoctype_get_attributes(
    iface: *mut IXMLDOMDocumentType,
    map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    FIXME!("%p, %p: stub\n", iface, map);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_insertBefore(
    iface: *mut IXMLDOMDocumentType,
    node: *mut IXMLDOMNode,
    refChild: VARIANT,
    out_node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p, %s, %p: stub\n", iface, node, debugstr_variant(&refChild), out_node);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_replaceChild(
    iface: *mut IXMLDOMDocumentType,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p, %p, %p: stub\n", iface, newNode, oldNode, outOldNode);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_removeChild(
    iface: *mut IXMLDOMDocumentType,
    node: *mut IXMLDOMNode,
    oldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p, %p: stub\n", iface, node, oldNode);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_appendChild(
    iface: *mut IXMLDOMDocumentType,
    newNode: *mut IXMLDOMNode,
    outNewNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p, %p: stub\n", iface, newNode, outNewNode);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_hasChildNodes(iface: *mut IXMLDOMDocumentType, v: *mut VARIANT_BOOL) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_has_childnodes((*doctype).node, v);
}
unsafe extern "system" fn domdoctype_get_ownerDocument(
    iface: *mut IXMLDOMDocumentType,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_get_owner_document((*doctype).node, doc);
}
unsafe extern "system" fn domdoctype_cloneNode(
    iface: *mut IXMLDOMDocumentType,
    deep: VARIANT_BOOL,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %d, %p: stub\n", iface, deep, node);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_nodeTypeString(mut iface: *mut IXMLDOMDocumentType, mut p: *mut BSTR) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_77EA83B99B95.as_ptr(), p);
}

unsafe extern "system" fn domdoctype_get_text(iface: *mut IXMLDOMDocumentType, p: *mut BSTR) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_96A296D224F2.as_ptr() as *const u16, p);
}
unsafe extern "system" fn domdoctype_put_text(
    iface: *mut IXMLDOMDocumentType,
    p: BSTR,
) -> HRESULT {
    FIXME!("%p, %s: stub\n", iface, debugstr_w(p));
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_specified(
    iface: *mut IXMLDOMDocumentType,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_definition(
    iface: *mut IXMLDOMDocumentType,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p\n", iface, node);
    E_NOTIMPL
}

unsafe extern "system" fn domdoctype_get_nodeTypedValue(
    iface: *mut IXMLDOMDocumentType,
    v: *mut VARIANT,
) -> HRESULT {
    return return_null_var(v);
}
unsafe extern "system" fn domdoctype_put_nodeTypedValue(
    iface: *mut IXMLDOMDocumentType,
    value: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s: stub\n", iface, debugstr_variant(&value));
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_dataType(
    iface: *mut IXMLDOMDocumentType,
    v: *mut VARIANT,
) -> HRESULT {
    FIXME!("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_put_dataType(
    iface: *mut IXMLDOMDocumentType,
    p: BSTR,
) -> HRESULT {
    FIXME!("%p, %s: stub\n", iface, debugstr_w(p));
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_xml(iface: *mut IXMLDOMDocumentType, p: *mut BSTR) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_get_xml((*doctype).node, p);
}
unsafe extern "system" fn domdoctype_transformNode(
    iface: *mut IXMLDOMDocumentType,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    FIXME!("%p, %p, %p: stub\n", iface, node, p);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_selectNodes(
    iface: *mut IXMLDOMDocumentType,
    p: BSTR,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    FIXME!("%p, %s, %p: stub\n", iface, debugstr_w(p), list);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_selectSingleNode(
    iface: *mut IXMLDOMDocumentType,
    p: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %s, %p: stub\n", iface, debugstr_w(p), node);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_parsed(
    iface: *mut IXMLDOMDocumentType,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    FIXME!("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_namespaceURI(
    iface: *mut IXMLDOMDocumentType,
    p: *mut BSTR,
) -> HRESULT {
    FIXME!("%p, %p: stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_prefix(
    iface: *mut IXMLDOMDocumentType,
    prefix: *mut BSTR,
) -> HRESULT {
    FIXME!("%p, %p: stub\n", iface, prefix);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_baseName(
    iface: *mut IXMLDOMDocumentType,
    name: *mut BSTR,
) -> HRESULT {
    FIXME!("%p, %p: stub\n", iface, name);
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_transformNodeToObject(
    iface: *mut IXMLDOMDocumentType,
    node: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    FIXME!("%p, %p, %s: stub\n", iface, node, debugstr_variant(&var1));
    E_NOTIMPL
}
unsafe extern "system" fn domdoctype_get_name(iface: *mut IXMLDOMDocumentType, p: *mut BSTR) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return node_get_name((*doctype).node, p);
}
unsafe extern "system" fn domdoctype_get_entities(
    mut iface: *mut IXMLDOMDocumentType,
    mut map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return create_nodemap((*doctype).node, &raw const domdoctype_entities_map, map);
}
unsafe extern "system" fn domdoctype_get_notations(iface: *mut IXMLDOMDocumentType, map: *mut *mut IXMLDOMNamedNodeMap) -> HRESULT {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return create_nodemap((*doctype).node, core::ptr::addr_of!(domdoctype_notations_map), map);
}

unsafe extern "C" fn domnode_get_children_count_for_type(node: *const domnode, type_: DOMNodeType, length: *mut LONG) -> HRESULT {
    let mut child: *mut domnode;

    if length.is_null() {
        return E_INVALIDARG;
    }

    *length = 0;

    child = ((*node).children.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    while core::ptr::addr_of_mut!((*child).entry) != core::ptr::addr_of!((*node).children) as *mut list {
        if (*child).type_ as u32 == type_ as u32 {
            *length = *length + 1;
        }
        child = ((*child).entry.next as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    }

    return S_OK;
}

unsafe extern "C" fn domnode_get_named_child_for_type(node: *const domnode, name: BSTR, type_: DOMNodeType, item: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut child: *mut domnode;

    if name.is_null() || item.is_null() {
        return E_INVALIDARG;
    }

    *item = core::ptr::null_mut();

    // LIST_FOR_EACH_ENTRY(child, &node->children, struct domnode, entry)
    child = ((*node).children.next as *mut u8).sub(core::mem::offset_of!(domnode, entry)) as *mut domnode;
    while &raw mut (*child).entry != &raw const (*node).children as *mut list {
        if (*child).type_ == type_ && wcscmp((*child).name, name) == 0 {
            return create_node(child, item);
        }
        child = ((*child).entry.next as *mut u8).sub(core::mem::offset_of!(domnode, entry)) as *mut domnode;
    }

    S_FALSE
}

unsafe extern "C" fn domnode_get_child_for_type(
    node: *const domnode,
    index: LONG,
    type_: DOMNodeType,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut index = index;
    let mut child: *mut domnode = core::ptr::null_mut();
    let mut curr: *mut domnode = core::ptr::null_mut();

    *item = core::ptr::null_mut();

    if index < 0 {
        return S_FALSE;
    }

    // LIST_FOR_EACH_ENTRY(child, &node->children, struct domnode, entry)
    child = ((*node).children.next as *mut core::ffi::c_char)
        .offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    'walk: while core::ptr::addr_of_mut!((*child).entry) != core::ptr::addr_of!((*node).children) as *mut list {
        'body: {
            if (*child).type_ != type_ {
                break 'body;
            }

            curr = child;
            let fresh = index;
            index -= 1;
            if fresh == 0 {
                break 'walk;
            }
            curr = core::ptr::null_mut();
        }
        child = ((*child).entry.next as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode;
    }

    if curr.is_null() {
        return S_FALSE;
    }

    return create_node(curr, item);
}

unsafe extern "C" fn domdoctype_entities_get_qualified_item(
    node: *const domnode,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p.\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_NOTIMPL
}

unsafe extern "C" fn domdoctype_entities_get_named_item(node: *const domnode, name: BSTR, item: *mut *mut IXMLDOMNode) -> HRESULT {
    return domnode_get_named_child_for_type(node, name, NODE_ENTITY, item);
}

unsafe extern "C" fn domdoctype_entities_set_named_item(
    node: *mut domnode,
    newItem: *mut IXMLDOMNode,
    namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %p, %p.\n", node, newItem, namedItem );
    E_INVALIDARG
}

unsafe extern "C" fn domdoctype_entities_remove_qualified_item(
    node: *mut domnode,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %s, %s, %p.\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_INVALIDARG
}

unsafe extern "C" fn domdoctype_entities_remove_named_item(
    node: *mut domnode,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %s, %p.\n", node, debugstr_w(name), item);
    E_INVALIDARG
}

unsafe extern "C" fn domdoctype_entities_get_item(
    node: *mut domnode,
    index: LONG,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return domnode_get_child_for_type(node, index, NODE_ENTITY, item);
}

unsafe extern "C" fn domdoctype_entities_get_length(
    node: *mut domnode,
    length: *mut LONG,
) -> HRESULT {
    domnode_get_children_count_for_type(node, NODE_ENTITY, length)
}

unsafe extern "C" fn domdoctype_entities_next_node(
    node: *const domnode,
    iter: *mut LONG,
    nextNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %ld, %p.\n", node, *iter, nextNode);
    E_NOTIMPL
}

unsafe extern "C" fn domdoctype_notations_get_qualified_item(
    node: *const domnode,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p.\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_NOTIMPL
}
unsafe extern "C" fn domdoctype_notations_get_named_item(
    node: *const domnode,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return domnode_get_named_child_for_type(node, name, NODE_NOTATION, item);
}

unsafe extern "C" fn domdoctype_notations_set_named_item(
    node: *mut domnode,
    newItem: *mut IXMLDOMNode,
    namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %p, %p.\n", node, newItem, namedItem );
    E_INVALIDARG
}

unsafe extern "C" fn domdoctype_notations_remove_qualified_item(
    node: *mut domnode,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %s, %s, %p.\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_INVALIDARG
}

unsafe extern "C" fn domdoctype_notations_remove_named_item(
    node: *mut domnode,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %s, %p.\n", node, debugstr_w(name), item);
    E_INVALIDARG
}
unsafe extern "C" fn domdoctype_notations_get_item(
    node: *mut domnode,
    index: LONG,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    domnode_get_child_for_type(node, index, NODE_NOTATION, item)
}

unsafe extern "C" fn domdoctype_notations_get_length(
    node: *mut domnode,
    length: *mut LONG,
) -> HRESULT {
    WINE_TRACE!("%p, %p.\n", node, length);
    return domnode_get_children_count_for_type(node, NODE_NOTATION, length);
}

unsafe extern "C" fn domdoctype_notations_next_node(
    node: *const domnode,
    iter: *mut LONG,
    nextNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %ld, %p.\n", node, *iter, nextNode);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn create_doc_type(node: *mut domnode, obj: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut domdoctype = core::ptr::null_mut();

    *obj = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<domdoctype>()) as _) as *mut domdoctype;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMDocumentType_iface.lpVtbl = &raw const domdoctype_vtbl as *const IXMLDOMDocumentTypeVtbl;
    (*object).refcount = 1;
    (*object).node = domnode_addref(node);

    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMDocumentType_iface as *mut IUnknown,
        &raw mut domdoctype_dispex,
    );

    *obj = &raw mut (*object).IXMLDOMDocumentType_iface as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from doctype.c by vtbl_gen.py
/// doctype.c:455 `static const IXMLDOMDocumentTypeVtbl domdoctype_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domdoctype_vtbl: IXMLDOMDocumentTypeVtbl = IXMLDOMDocumentTypeVtbl {
    QueryInterface: Some(domdoctype_QueryInterface),
    AddRef: Some(domdoctype_AddRef),
    Release: Some(domdoctype_Release),
    GetTypeInfoCount: Some(domdoctype_GetTypeInfoCount),
    GetTypeInfo: Some(domdoctype_GetTypeInfo),
    GetIDsOfNames: Some(domdoctype_GetIDsOfNames),
    Invoke: Some(domdoctype_Invoke),
    get_nodeName: Some(domdoctype_get_nodeName),
    get_nodeValue: Some(domdoctype_get_nodeValue),
    put_nodeValue: Some(domdoctype_put_nodeValue),
    get_nodeType: Some(domdoctype_get_nodeType),
    get_parentNode: Some(domdoctype_get_parentNode),
    get_childNodes: Some(domdoctype_get_childNodes),
    get_firstChild: Some(domdoctype_get_firstChild),
    get_lastChild: Some(domdoctype_get_lastChild),
    get_previousSibling: Some(domdoctype_get_previousSibling),
    get_nextSibling: Some(domdoctype_get_nextSibling),
    get_attributes: Some(domdoctype_get_attributes),
    insertBefore: Some(domdoctype_insertBefore),
    replaceChild: Some(domdoctype_replaceChild),
    removeChild: Some(domdoctype_removeChild),
    appendChild: Some(domdoctype_appendChild),
    hasChildNodes: Some(domdoctype_hasChildNodes),
    get_ownerDocument: Some(domdoctype_get_ownerDocument),
    cloneNode: Some(domdoctype_cloneNode),
    get_nodeTypeString: Some(domdoctype_get_nodeTypeString),
    get_text: Some(domdoctype_get_text),
    put_text: Some(domdoctype_put_text),
    get_specified: Some(domdoctype_get_specified),
    get_definition: Some(domdoctype_get_definition),
    get_nodeTypedValue: Some(domdoctype_get_nodeTypedValue),
    put_nodeTypedValue: Some(domdoctype_put_nodeTypedValue),
    get_dataType: Some(domdoctype_get_dataType),
    put_dataType: Some(domdoctype_put_dataType),
    get_xml: Some(domdoctype_get_xml),
    transformNode: Some(domdoctype_transformNode),
    selectNodes: Some(domdoctype_selectNodes),
    selectSingleNode: Some(domdoctype_selectSingleNode),
    get_parsed: Some(domdoctype_get_parsed),
    get_namespaceURI: Some(domdoctype_get_namespaceURI),
    get_prefix: Some(domdoctype_get_prefix),
    get_baseName: Some(domdoctype_get_baseName),
    transformNodeToObject: Some(domdoctype_transformNodeToObject),
    get_name: Some(domdoctype_get_name),
    get_entities: Some(domdoctype_get_entities),
    get_notations: Some(domdoctype_get_notations),
};
