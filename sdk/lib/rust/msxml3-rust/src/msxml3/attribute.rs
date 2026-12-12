use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_C8EDD75B0565: [u16; 6] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_CD845AB7758B: [u16; 10] = [0x0061u16, 0x0074, 0x0074, 0x0072, 0x0069, 0x0062, 0x0075, 0x0074, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut domattr_se_tids: [tid_t; 3] = [IXMLDOMNode_tid, IXMLDOMAttribute_tid, NULL_tid];

static mut domattr_iface_tids: [tid_t; 2] = [IXMLDOMAttribute_tid, NULL_tid];

static mut domattr_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMAttribute_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domattr_iface_tids as *const tid_t,
    }
};

// `#define COBJMACROS` has no value and only gates header macros, so there is nothing to emit.
// `WINE_DEFAULT_DEBUG_CHANNEL(msxml)` is a debug-channel declaration macro; the crate's DPRINT macros replace it.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct domattr {
    pub dispex: DispatchEx,
    pub IXMLDOMAttribute_iface: IXMLDOMAttribute,
    pub refcount: LONG,
    pub node: *mut domnode,
}

unsafe extern "C" fn impl_from_IXMLDOMAttribute(iface: *mut IXMLDOMAttribute) -> *mut domattr {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(domattr, IXMLDOMAttribute_iface)) as *mut domattr;
}

unsafe extern "system" fn domattr_QueryInterface(iface: *mut IXMLDOMAttribute, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    if IsEqualGUID!(riid, &IID_IXMLDOMAttribute)
        || IsEqualGUID!(riid, &IID_IXMLDOMNode)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*attr).dispex), riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if node_query_interface((*attr).node, riid, obj) != false {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if IsEqualGUID!(riid, &IID_ISupportErrorInfo) {
        return node_create_supporterrorinfo(core::ptr::addr_of!(domattr_se_tids) as *const tid_t, obj);
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMAttribute_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn domattr_AddRef(iface: *mut IXMLDOMAttribute) -> ULONG {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*attr).refcount as *mut ::core::ffi::c_long) as ULONG;

    return refcount;
}
unsafe extern "system" fn domattr_Release(iface: *mut IXMLDOMAttribute) -> ULONG {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*attr).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        domnode_release((*attr).node);
        free(attr as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn domattr_GetTypeInfoCount(
    iface: *mut IXMLDOMAttribute,
    count: *mut UINT,
) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*attr).dispex.IDispatchEx_iface), count);
}

unsafe extern "system" fn domattr_GetTypeInfo(
    iface: *mut IXMLDOMAttribute,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*attr).dispex.IDispatchEx_iface), index, lcid, ti);
}
unsafe extern "system" fn domattr_GetIDsOfNames(
    iface: *mut IXMLDOMAttribute,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return IDispatchEx_GetIDsOfNames(
        &raw mut (*attr).dispex.IDispatchEx_iface,
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn domattr_Invoke(
    iface: *mut IXMLDOMAttribute,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return IDispatchEx_Invoke(
        &raw mut (*attr).dispex.IDispatchEx_iface,
        dispIdMember,
        riid,
        lcid,
        flags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}
unsafe extern "system" fn domattr_get_nodeName(iface: *mut IXMLDOMAttribute, p: *mut BSTR) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("%p, %p.\n", iface, p);
    node_get_name((*attr).node, p)
}
unsafe extern "system" fn domattr_get_nodeValue(iface: *mut IXMLDOMAttribute, value: *mut VARIANT) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_value((*attr).node, value);
}
unsafe extern "system" fn domattr_put_nodeValue(iface: *mut IXMLDOMAttribute, mut value: VARIANT) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_put_value((*attr).node, &raw mut value);
}
unsafe extern "system" fn domattr_get_nodeType(
    iface: *mut IXMLDOMAttribute,
    type_: *mut DOMNodeType,
) -> HRESULT {
    *type_ = NODE_ATTRIBUTE;
    return S_OK;
}

unsafe extern "system" fn domattr_get_parentNode(
    iface: *mut IXMLDOMAttribute,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return return_null_node(parent);
}
unsafe extern "system" fn domattr_get_childNodes(iface: *mut IXMLDOMAttribute, list: *mut *mut IXMLDOMNodeList) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_child_nodes((*attr).node, list);
}
unsafe extern "system" fn domattr_get_firstChild(
    iface: *mut IXMLDOMAttribute,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_first_child((*attr).node, node);
}
unsafe extern "system" fn domattr_get_lastChild(iface: *mut IXMLDOMAttribute, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_last_child((*attr).node, node);
}
unsafe extern "system" fn domattr_get_previousSibling(
    iface: *mut IXMLDOMAttribute,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return return_null_node(node);
}
unsafe extern "system" fn domattr_get_nextSibling(iface: *mut IXMLDOMAttribute, node: *mut *mut IXMLDOMNode) -> HRESULT {
    return return_null_node(node);
}

unsafe extern "system" fn domattr_get_attributes(
    iface: *mut IXMLDOMAttribute,
    map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let _ = iface;
    return_null_ptr(map as *mut *mut core::ffi::c_void)
}
unsafe extern "system" fn domattr_insertBefore(iface: *mut IXMLDOMAttribute, newNode: *mut IXMLDOMNode, mut refChild: VARIANT, old_node: *mut *mut IXMLDOMNode) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_insert_before((*attr).node, newNode, &raw mut refChild, old_node);
}
unsafe extern "system" fn domattr_replaceChild(iface: *mut IXMLDOMAttribute, newNode: *mut IXMLDOMNode, oldNode: *mut IXMLDOMNode, outOldNode: *mut *mut IXMLDOMNode) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_replace_child((*attr).node, newNode, oldNode, outOldNode);
}
unsafe extern "system" fn domattr_removeChild(iface: *mut IXMLDOMAttribute, child: *mut IXMLDOMNode, oldChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_remove_child((*attr).node, child, oldChild);
}
unsafe extern "system" fn domattr_appendChild(iface: *mut IXMLDOMAttribute, child: *mut IXMLDOMNode, outChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_append_child((*attr).node, child, outChild);
}
unsafe extern "system" fn domattr_hasChildNodes(iface: *mut IXMLDOMAttribute, ret: *mut VARIANT_BOOL) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_has_childnodes((*attr).node, ret);
}
unsafe extern "system" fn domattr_get_ownerDocument(iface: *mut IXMLDOMAttribute, doc: *mut *mut IXMLDOMDocument) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_owner_document((*attr).node, doc);
}
unsafe extern "system" fn domattr_cloneNode(iface: *mut IXMLDOMAttribute, deep: VARIANT_BOOL, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_clone((*attr).node, deep, node);
}
unsafe extern "system" fn domattr_get_nodeTypeString(iface: *mut IXMLDOMAttribute, p: *mut BSTR) -> HRESULT {
    return_bstr(RUSTCONV_WSTR_CD845AB7758B.as_ptr(), p)
}
unsafe extern "system" fn domattr_get_text(iface: *mut IXMLDOMAttribute, p: *mut BSTR) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_text((*attr).node, p);
}
unsafe extern "system" fn domattr_put_text(iface: *mut IXMLDOMAttribute, p: BSTR) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_put_data((*attr).node, p);
}
unsafe extern "system" fn domattr_get_specified(
    iface: *mut IXMLDOMAttribute,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    WINE_FIXME!("%p, %p stub!\n", iface, v);
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domattr_get_definition(
    iface: *mut IXMLDOMAttribute,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p\n", iface, node);
    E_NOTIMPL
}

unsafe extern "system" fn domattr_get_nodeTypedValue(iface: *mut IXMLDOMAttribute, value: *mut VARIANT) -> HRESULT {
    let mut doc: *mut IXMLDOMDocument = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("%p, %p.\n", iface, value);

    hr = IXMLDOMAttribute_get_ownerDocument(iface, &mut doc);
    if hr == S_OK {
        let mut doc3: *mut IXMLDOMDocument3 = core::ptr::null_mut();

        hr = IXMLDOMDocument_QueryInterface(doc, &IID_IXMLDOMDocument3, (&mut doc3 as *mut _ as *mut core::ffi::c_void).cast());
        IXMLDOMDocument_Release(doc);

        if hr == S_OK {
            let mut schemas: VARIANT = core::mem::zeroed();

            hr = IXMLDOMDocument3_get_schemas(doc3, &mut schemas);
            IXMLDOMDocument3_Release(doc3);

            if hr != S_OK {
                return IXMLDOMAttribute_get_value(iface, value);
            } else {
                FIXME!("need to query schema for attribute type\n");
                VariantClear(&mut schemas);
            }
        }
    }

    return_null_var(value)
}
unsafe extern "system" fn domattr_put_nodeTypedValue(
    iface: *mut IXMLDOMAttribute,
    v: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s\n", iface, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn domattr_get_dataType(
    iface: *mut IXMLDOMAttribute,
    v: *mut VARIANT,
) -> HRESULT {
    return return_null_var(v);
}
unsafe extern "system" fn domattr_put_dataType(iface: *mut IXMLDOMAttribute, p: BSTR) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_w(p));
    if p.is_null() {
        return E_INVALIDARG;
    }
    E_FAIL
}
unsafe extern "system" fn domattr_get_xml(iface: *mut IXMLDOMAttribute, p: *mut BSTR) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_xml((*attr).node, p);
}
unsafe extern "system" fn domattr_transformNode(
    iface: *mut IXMLDOMAttribute,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_transform_node((*attr).node, node, p);
}
unsafe extern "system" fn domattr_selectNodes(iface: *mut IXMLDOMAttribute, p: BSTR, list: *mut *mut IXMLDOMNodeList) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_select_nodes((*attr).node, p, list);
}

unsafe extern "system" fn domattr_selectSingleNode(iface: *mut IXMLDOMAttribute, p: BSTR, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_select_singlenode((*attr).node, p, node);
}

unsafe extern "system" fn domattr_get_parsed(iface: *mut IXMLDOMAttribute, v: *mut VARIANT_BOOL) -> HRESULT {
    FIXME!("{:p}, {:p} stub!\n", iface, v);
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domattr_get_namespaceURI(iface: *mut IXMLDOMAttribute, p: *mut BSTR) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_attribute_get_namespace_uri((*attr).node, p);
}
unsafe extern "system" fn domattr_get_prefix(iface: *mut IXMLDOMAttribute, prefix: *mut BSTR) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let node: *mut domnode = (*attr).node;

    if domdoc_version((*node).owner) != MSXML6 && wcscmp((*node).name as *const u16, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0 {
        return return_bstr(RUSTCONV_WSTR_C8EDD75B0565.as_ptr() as *const WCHAR, prefix);
    }

    return node_get_prefix(node, prefix);
}
unsafe extern "system" fn domattr_get_baseName(iface: *mut IXMLDOMAttribute, name: *mut BSTR) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let node: *mut domnode = (*attr).node;

    if domdoc_version((*node).owner) != MSXML6 && wcscmp((*node).name, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0 {
        return return_bstr(RUSTCONV_WSTR_96A296D224F2.as_ptr(), name);
    }

    return node_get_base_name((*attr).node, name);
}
unsafe extern "system" fn domattr_transformNodeToObject(
    iface: *mut IXMLDOMAttribute,
    node: *mut IXMLDOMNode,
    v: VARIANT,
) -> HRESULT {
    FIXME!("%p, %p, %s.\n", iface, node, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn domattr_get_name(iface: *mut IXMLDOMAttribute, p: *mut BSTR) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_name((*attr).node, p);
}

unsafe extern "system" fn domattr_get_value(iface: *mut IXMLDOMAttribute, value: *mut VARIANT) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_value((*attr).node, value);
}
unsafe extern "system" fn domattr_put_value(iface: *mut IXMLDOMAttribute, mut value: VARIANT) -> HRESULT {
    let attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return node_put_value((*attr).node, &raw mut value);
}
#[no_mangle]
pub unsafe extern "C" fn create_attribute(node: *mut domnode, obj: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut domattr = core::ptr::null_mut();

    *obj = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<domattr>()) as _) as *mut domattr;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMAttribute_iface.lpVtbl = core::ptr::addr_of!(domattr_vtbl) as *const IXMLDOMAttributeVtbl;
    (*object).refcount = 1;
    (*object).node = domnode_addref(node);

    init_dispex(
        core::ptr::addr_of_mut!((*object).dispex),
        core::ptr::addr_of_mut!((*object).IXMLDOMAttribute_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(domattr_dispex),
    );

    *obj = core::ptr::addr_of_mut!((*object).IXMLDOMAttribute_iface) as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from attribute.c by vtbl_gen.py
/// attribute.c:515 `static const IXMLDOMAttributeVtbl domattr_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domattr_vtbl: IXMLDOMAttributeVtbl = IXMLDOMAttributeVtbl {
    QueryInterface: Some(domattr_QueryInterface),
    AddRef: Some(domattr_AddRef),
    Release: Some(domattr_Release),
    GetTypeInfoCount: Some(domattr_GetTypeInfoCount),
    GetTypeInfo: Some(domattr_GetTypeInfo),
    GetIDsOfNames: Some(domattr_GetIDsOfNames),
    Invoke: Some(domattr_Invoke),
    get_nodeName: Some(domattr_get_nodeName),
    get_nodeValue: Some(domattr_get_nodeValue),
    put_nodeValue: Some(domattr_put_nodeValue),
    get_nodeType: Some(domattr_get_nodeType),
    get_parentNode: Some(domattr_get_parentNode),
    get_childNodes: Some(domattr_get_childNodes),
    get_firstChild: Some(domattr_get_firstChild),
    get_lastChild: Some(domattr_get_lastChild),
    get_previousSibling: Some(domattr_get_previousSibling),
    get_nextSibling: Some(domattr_get_nextSibling),
    get_attributes: Some(domattr_get_attributes),
    insertBefore: Some(domattr_insertBefore),
    replaceChild: Some(domattr_replaceChild),
    removeChild: Some(domattr_removeChild),
    appendChild: Some(domattr_appendChild),
    hasChildNodes: Some(domattr_hasChildNodes),
    get_ownerDocument: Some(domattr_get_ownerDocument),
    cloneNode: Some(domattr_cloneNode),
    get_nodeTypeString: Some(domattr_get_nodeTypeString),
    get_text: Some(domattr_get_text),
    put_text: Some(domattr_put_text),
    get_specified: Some(domattr_get_specified),
    get_definition: Some(domattr_get_definition),
    get_nodeTypedValue: Some(domattr_get_nodeTypedValue),
    put_nodeTypedValue: Some(domattr_put_nodeTypedValue),
    get_dataType: Some(domattr_get_dataType),
    put_dataType: Some(domattr_put_dataType),
    get_xml: Some(domattr_get_xml),
    transformNode: Some(domattr_transformNode),
    selectNodes: Some(domattr_selectNodes),
    selectSingleNode: Some(domattr_selectSingleNode),
    get_parsed: Some(domattr_get_parsed),
    get_namespaceURI: Some(domattr_get_namespaceURI),
    get_prefix: Some(domattr_get_prefix),
    get_baseName: Some(domattr_get_baseName),
    transformNodeToObject: Some(domattr_transformNodeToObject),
    get_name: Some(domattr_get_name),
    get_value: Some(domattr_get_value),
    put_value: Some(domattr_put_value),
};
