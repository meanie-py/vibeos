use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use ntdll_sys::nt::*;
pub static RUSTCONV_WSTR_7932150022FB: [u16; 9] = [0x006Eu16, 0x006F, 0x0074, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut notation_se_tids: [tid_t; 3] = [IXMLDOMNode_tid, IXMLDOMNotation_tid, NULL_tid];

static mut domnotation_attr_map: nodemap_funcs = unsafe {
    nodemap_funcs {
        get_named_item: Some(
            domnotation_get_named_item
                as unsafe extern "C" fn(*const domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        set_named_item: Some(
            domnotation_set_named_item
                as unsafe extern "C" fn(
                    *mut domnode,
                    *mut IXMLDOMNode,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_named_item: Some(
            domnotation_remove_named_item
                as unsafe extern "C" fn(*mut domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_item: Some(
            domnotation_get_item
                as unsafe extern "C" fn(*mut domnode, LONG, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_length: Some(
            domnotation_get_length as unsafe extern "C" fn(*mut domnode, *mut LONG) -> HRESULT,
        ),
        get_qualified_item: Some(
            domnotation_get_qualified_item
                as unsafe extern "C" fn(
                    *const domnode,
                    BSTR,
                    BSTR,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_qualified_item: Some(
            domnotation_remove_qualified_item
                as unsafe extern "C" fn(*mut domnode, BSTR, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        next_node: Some(
            domnotation_next_node
                as unsafe extern "C" fn(
                    *const domnode,
                    *mut LONG,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
    }
};

static mut domnotation_iface_tids: [tid_t; 2] = [IXMLDOMNotation_tid, NULL_tid];

static mut domnotation_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMNotation_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domnotation_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct domnotation {
    pub dispex: DispatchEx,
    pub IXMLDOMNotation_iface: IXMLDOMNotation,
    pub refcount: LONG,
    pub node: *mut domnode,
}

unsafe extern "C" fn impl_from_IXMLDOMNotation(iface: *mut IXMLDOMNotation) -> *mut domnotation {
    return CONTAINING_RECORD!(iface, domnotation, IXMLDOMNotation_iface);
}
unsafe extern "system" fn domnotation_QueryInterface(iface: *mut IXMLDOMNotation, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);

    if IsEqualGUID(riid, &raw const IID_IXMLDOMNotation)
        || IsEqualGUID(riid, &raw const IID_IXMLDOMNode)
        || IsEqualGUID(riid, &raw const IID_IDispatch)
        || IsEqualGUID(riid, &raw const IID_IUnknown)
    {
        *obj = &raw mut (*notation).IXMLDOMNotation_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*notation).dispex, riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if node_query_interface((*notation).node, riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if IsEqualGUID(riid, &raw const IID_ISupportErrorInfo) {
        return node_create_supporterrorinfo(&raw const notation_se_tids as *const tid_t, obj);
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn domnotation_AddRef(iface: *mut IXMLDOMNotation) -> ULONG {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);
    let refcount: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*notation).refcount));

    return refcount as ULONG;
}

unsafe extern "system" fn domnotation_Release(iface: *mut IXMLDOMNotation) -> ULONG {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*notation).refcount as *mut LONG) as ULONG;

    if refcount == 0 {
        domnode_release((*notation).node);
        free(notation as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn domnotation_GetTypeInfoCount(iface: *mut IXMLDOMNotation, count: *mut UINT) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*notation).dispex.IDispatchEx_iface, count);
}
unsafe extern "system" fn domnotation_GetTypeInfo(
    iface: *mut IXMLDOMNotation,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*notation).dispex.IDispatchEx_iface),
        index,
        lcid,
        ti,
    );
}

unsafe extern "system" fn domnotation_GetIDsOfNames(
    iface: *mut IXMLDOMNotation,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*notation).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn domnotation_Invoke(
    iface: *mut IXMLDOMNotation,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    ei: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);
    return IDispatchEx_Invoke(
        &raw mut (*notation).dispex.IDispatchEx_iface,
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
unsafe extern "system" fn domnotation_get_nodeName(
    iface: *mut IXMLDOMNotation,
    p: *mut BSTR,
) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);

    return node_get_name((*notation).node, p);
}
unsafe extern "system" fn domnotation_get_nodeValue(
    iface: *mut IXMLDOMNotation,
    v: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_put_nodeValue(
    iface: *mut IXMLDOMNotation,
    v: VARIANT,
) -> HRESULT {
    // FIXME("%p, %s: stub\n", iface, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_nodeType(
    iface: *mut IXMLDOMNotation,
    type_: *mut DOMNodeType,
) -> HRESULT {
    if (*__wine_dbch___default).flags as u32 & (1u32 << __WINE_DBCL_TRACE as u32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/msxml3/notation.c\0".as_ptr() as *const i8,
            b"domnotation_get_nodeType\0".as_ptr() as *const i8,
            172,
            b"%p, %p.\n\0".as_ptr() as *const i8,
            iface,
            type_,
        );
    }
    *type_ = NODE_NOTATION;
    return S_OK;
}

unsafe extern "system" fn domnotation_get_parentNode(iface: *mut IXMLDOMNotation, parent: *mut *mut IXMLDOMNode) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);

    return node_get_parent((*notation).node, parent);
}
unsafe extern "system" fn domnotation_get_childNodes(
    iface: *mut IXMLDOMNotation,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, list);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_firstChild(iface: *mut IXMLDOMNotation, node: *mut *mut IXMLDOMNode) -> HRESULT {
    return return_null_node(node);
}

unsafe extern "system" fn domnotation_get_lastChild(iface: *mut IXMLDOMNotation, node: *mut *mut IXMLDOMNode) -> HRESULT {
    return return_null_node(node);
}

unsafe extern "system" fn domnotation_get_previousSibling(iface: *mut IXMLDOMNotation, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);

    return node_get_previous_sibling((*notation).node, node);
}

unsafe extern "system" fn domnotation_get_nextSibling(iface: *mut IXMLDOMNotation, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);

    return node_get_next_sibling((*notation).node, node);
}

unsafe extern "system" fn domnotation_get_attributes(iface: *mut IXMLDOMNotation, map: *mut *mut IXMLDOMNamedNodeMap) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);

    return create_nodemap((*notation).node, core::ptr::addr_of!(domnotation_attr_map), map);
}
unsafe extern "system" fn domnotation_insertBefore(
    iface: *mut IXMLDOMNotation,
    node: *mut IXMLDOMNode,
    refChild: VARIANT,
    out_node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p, %s, %p: stub\n", iface, node, debugstr_variant(&refChild), out_node);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_replaceChild(
    iface: *mut IXMLDOMNotation,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p, %p, %p: stub\n", iface, newNode, oldNode, outOldNode);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_removeChild(
    iface: *mut IXMLDOMNotation,
    node: *mut IXMLDOMNode,
    oldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, node, oldNode);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_appendChild(
    iface: *mut IXMLDOMNotation,
    newNode: *mut IXMLDOMNode,
    outNewNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, newNode, outNewNode);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_hasChildNodes(iface: *mut IXMLDOMNotation, v: *mut VARIANT_BOOL) -> HRESULT {
    return return_var_false(v);
}
unsafe extern "system" fn domnotation_get_ownerDocument(
    iface: *mut IXMLDOMNotation,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);

    return node_get_owner_document((*notation).node, doc);
}
unsafe extern "system" fn domnotation_cloneNode(
    iface: *mut IXMLDOMNotation,
    deep: VARIANT_BOOL,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %d, %p: stub\n", iface, deep, node);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_nodeTypeString(iface: *mut IXMLDOMNotation, p: *mut BSTR) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_7932150022FB.as_ptr() as *const u16, p);
}

unsafe extern "system" fn domnotation_get_text(iface: *mut IXMLDOMNotation, p: *mut BSTR) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_96A296D224F2.as_ptr() as *const WCHAR, p);
}
unsafe extern "system" fn domnotation_put_text(
    iface: *mut IXMLDOMNotation,
    p: BSTR,
) -> HRESULT {
    // TRACE("%p, %s.\n", iface, debugstr_w(p));
    E_FAIL
}
unsafe extern "system" fn domnotation_get_specified(
    iface: *mut IXMLDOMNotation,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_definition(
    iface: *mut IXMLDOMNotation,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_nodeTypedValue(
    iface: *mut IXMLDOMNotation,
    v: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_put_nodeTypedValue(
    iface: *mut IXMLDOMNotation,
    value: VARIANT,
) -> HRESULT {
    // FIXME("%p, %s: stub\n", iface, debugstr_variant(&value));
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_dataType(
    iface: *mut IXMLDOMNotation,
    v: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_put_dataType(
    iface: *mut IXMLDOMNotation,
    p: BSTR,
) -> HRESULT {
    // FIXME("%p, %s: stub\n", iface, debugstr_w(p));
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_xml(iface: *mut IXMLDOMNotation, p: *mut BSTR) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);

    return node_get_xml((*notation).node, p);
}
unsafe extern "system" fn domnotation_transformNode(
    iface: *mut IXMLDOMNotation,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p, %p: stub\n", iface, node, p);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_selectNodes(
    iface: *mut IXMLDOMNotation,
    p: BSTR,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    // FIXME("%p, %s, %p: stub\n", iface, debugstr_w(p), list);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_selectSingleNode(
    iface: *mut IXMLDOMNotation,
    p: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %s, %p: stub\n", iface, debugstr_w(p), node);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_parsed(
    iface: *mut IXMLDOMNotation,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, v);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_namespaceURI(
    iface: *mut IXMLDOMNotation,
    p: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, p);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_prefix(
    iface: *mut IXMLDOMNotation,
    prefix: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, prefix);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_baseName(iface: *mut IXMLDOMNotation, name: *mut BSTR) -> HRESULT {
    let notation: *mut domnotation = impl_from_IXMLDOMNotation(iface);

    return node_get_name((*notation).node, name);
}
unsafe extern "system" fn domnotation_transformNodeToObject(
    iface: *mut IXMLDOMNotation,
    node: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    // FIXME("%p, %p, %s: stub\n", iface, node, debugstr_variant(&var1));
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_publicId(
    iface: *mut IXMLDOMNotation,
    id: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, id);
    E_NOTIMPL
}
unsafe extern "system" fn domnotation_get_systemId(
    iface: *mut IXMLDOMNotation,
    id: *mut VARIANT,
) -> HRESULT {
    // FIXME("%p, %p: stub\n", iface, id);
    E_NOTIMPL
}

unsafe extern "C" fn domnotation_get_qualified_item(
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

unsafe extern "C" fn domnotation_get_named_item(
    node: *const domnode,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/msxml3/notation.c\0"
                as *const u8 as *const i8,
            b"domnotation_get_named_item\0" as *const u8 as *const i8,
            496i32,
            b"%p, %s, %p.\n\0" as *const u8 as *const i8,
            node,
            debugstr_w(name as *const WCHAR),
            item,
        );
    }
    if name.is_null() || item.is_null() {
        return E_INVALIDARG;
    }
    return node_get_attribute(
        node,
        name as *const WCHAR,
        item as *mut *mut IXMLDOMAttribute,
    );
}

unsafe extern "C" fn domnotation_set_named_item(
    node: *mut domnode,
    newItem: *mut IXMLDOMNode,
    namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // TRACE("%p, %p, %p.\n", node, newItem, namedItem );
    E_INVALIDARG
}

unsafe extern "C" fn domnotation_remove_qualified_item(
    node: *mut domnode,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // TRACE("%p, %s, %s, %p.\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_INVALIDARG
}

unsafe extern "C" fn domnotation_remove_named_item(
    node: *mut domnode,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // TRACE("%p, %s, %p.\n", node, debugstr_w(name), item);
    E_INVALIDARG
}

unsafe extern "C" fn domnotation_get_item(
    node: *mut domnode,
    index: LONG,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // TRACE("%p, %ld, %p.\n", node, index, item);
    node_get_attribute_by_index(node, index, item)
}

unsafe extern "C" fn domnotation_get_length(node: *mut domnode, length: *mut LONG) -> HRESULT {
    // TRACE("%p, %p.\n", node, length);
    node_get_attribute_count(node, length)
}

unsafe extern "C" fn domnotation_next_node(
    node: *const domnode,
    iter: *mut LONG,
    nextNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %ld, %p.\n", node, *iter, nextNode);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn create_notation(
    node: *mut domnode,
    obj: *mut *mut IUnknown,
) -> HRESULT {
    let mut object: *mut domnotation = core::ptr::null_mut::<domnotation>();
    *obj = core::ptr::null_mut::<IUnknown>();
    object = calloc(1, core::mem::size_of::<domnotation>()) as *mut domnotation;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).IXMLDOMNotation_iface.lpVtbl = core::ptr::addr_of!(domnotation_vtbl) as *const IXMLDOMNotationVtbl;
    (*object).refcount = 1 as LONG;
    (*object).node = domnode_addref(node);
    init_dispex(
        core::ptr::addr_of_mut!((*object).dispex),
        core::ptr::addr_of_mut!((*object).IXMLDOMNotation_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(domnotation_dispex),
    );
    *obj = core::ptr::addr_of_mut!((*object).IXMLDOMNotation_iface) as *mut IUnknown;
    return S_OK;
}

// COM vtable tables — generated from notation.c by vtbl_gen.py
/// notation.c:434 `static const IXMLDOMNotationVtbl domnotation_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domnotation_vtbl: IXMLDOMNotationVtbl = IXMLDOMNotationVtbl {
    QueryInterface: Some(domnotation_QueryInterface),
    AddRef: Some(domnotation_AddRef),
    Release: Some(domnotation_Release),
    GetTypeInfoCount: Some(domnotation_GetTypeInfoCount),
    GetTypeInfo: Some(domnotation_GetTypeInfo),
    GetIDsOfNames: Some(domnotation_GetIDsOfNames),
    Invoke: Some(domnotation_Invoke),
    get_nodeName: Some(domnotation_get_nodeName),
    get_nodeValue: Some(domnotation_get_nodeValue),
    put_nodeValue: Some(domnotation_put_nodeValue),
    get_nodeType: Some(domnotation_get_nodeType),
    get_parentNode: Some(domnotation_get_parentNode),
    get_childNodes: Some(domnotation_get_childNodes),
    get_firstChild: Some(domnotation_get_firstChild),
    get_lastChild: Some(domnotation_get_lastChild),
    get_previousSibling: Some(domnotation_get_previousSibling),
    get_nextSibling: Some(domnotation_get_nextSibling),
    get_attributes: Some(domnotation_get_attributes),
    insertBefore: Some(domnotation_insertBefore),
    replaceChild: Some(domnotation_replaceChild),
    removeChild: Some(domnotation_removeChild),
    appendChild: Some(domnotation_appendChild),
    hasChildNodes: Some(domnotation_hasChildNodes),
    get_ownerDocument: Some(domnotation_get_ownerDocument),
    cloneNode: Some(domnotation_cloneNode),
    get_nodeTypeString: Some(domnotation_get_nodeTypeString),
    get_text: Some(domnotation_get_text),
    put_text: Some(domnotation_put_text),
    get_specified: Some(domnotation_get_specified),
    get_definition: Some(domnotation_get_definition),
    get_nodeTypedValue: Some(domnotation_get_nodeTypedValue),
    put_nodeTypedValue: Some(domnotation_put_nodeTypedValue),
    get_dataType: Some(domnotation_get_dataType),
    put_dataType: Some(domnotation_put_dataType),
    get_xml: Some(domnotation_get_xml),
    transformNode: Some(domnotation_transformNode),
    selectNodes: Some(domnotation_selectNodes),
    selectSingleNode: Some(domnotation_selectSingleNode),
    get_parsed: Some(domnotation_get_parsed),
    get_namespaceURI: Some(domnotation_get_namespaceURI),
    get_prefix: Some(domnotation_get_prefix),
    get_baseName: Some(domnotation_get_baseName),
    transformNodeToObject: Some(domnotation_transformNodeToObject),
    get_publicId: Some(domnotation_get_publicId),
    get_systemId: Some(domnotation_get_systemId),
};
