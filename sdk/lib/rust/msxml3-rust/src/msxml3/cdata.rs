use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_15007734CE46: [u16; 13] = [
    0x0063u16, 0x0064, 0x0061, 0x0074, 0x0061, 0x0073, 0x0065, 0x0063, 0x0074, 0x0069,
    0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_6E766428ED8A: [u16; 15] = [
    0x0023u16, 0x0063, 0x0064, 0x0061, 0x0074, 0x0061, 0x002D, 0x0073, 0x0065, 0x0063,
    0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut domcdata_se_tids: [tid_t; 3] = [IXMLDOMNode_tid, IXMLDOMCDATASection_tid, NULL_tid];

static mut domcdata_iface_tids: [tid_t; 2] = [IXMLDOMCDATASection_tid, NULL_tid];

static mut domcdata_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMCDATASection_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domcdata_iface_tids as *const tid_t,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug-channel macro, no Rust declaration emitted here.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct domcdata {
    pub dispex: DispatchEx,
    pub IXMLDOMCDATASection_iface: IXMLDOMCDATASection,
    pub refcount: i32,
    pub node: *mut domnode,
}

unsafe extern "C" fn impl_from_IXMLDOMCDATASection(
    mut iface: *mut IXMLDOMCDATASection,
) -> *mut domcdata {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(domcdata, IXMLDOMCDATASection_iface),
    ) as *mut domcdata;
}
unsafe extern "system" fn domcdata_QueryInterface(iface: *mut IXMLDOMCDATASection, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    if IsEqualGUID!(riid, &IID_IXMLDOMCDATASection)
        || IsEqualGUID!(riid, &IID_IXMLDOMCharacterData)
        || IsEqualGUID!(riid, &IID_IXMLDOMNode)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*cdata).dispex), riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if node_query_interface((*cdata).node, riid, obj) != false {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if IsEqualGUID!(riid, &IID_ISupportErrorInfo) {
        return node_create_supporterrorinfo(core::ptr::addr_of!(domcdata_se_tids) as *const tid_t, obj);
    } else {
        WARN!("Unsupported interface %s\n", debugstr_guid(riid));
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMCDATASection_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn domcdata_AddRef(iface: *mut IXMLDOMCDATASection) -> ULONG {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*cdata).refcount)) as ULONG;
    return ref_;
}

unsafe extern "system" fn domcdata_Release(iface: *mut IXMLDOMCDATASection) -> ULONG {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    let mut ref_: ULONG = InterlockedDecrement(&raw mut (*cdata).refcount as *mut ::core::ffi::c_long) as ULONG;

    if ref_ == 0 {
        domnode_release((*cdata).node);
        free(cdata as *mut ::core::ffi::c_void);
    }

    return ref_;
}
unsafe extern "system" fn domcdata_GetTypeInfoCount(
    mut iface: *mut IXMLDOMCDATASection,
    mut count: *mut UINT,
) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*cdata).dispex.IDispatchEx_iface, count);
}

unsafe extern "system" fn domcdata_GetTypeInfo(
    iface: *mut IXMLDOMCDATASection,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return IDispatchEx_GetTypeInfo(&raw mut (*cdata).dispex.IDispatchEx_iface, index, lcid, ti);
}
unsafe extern "system" fn domcdata_GetIDsOfNames(
    mut iface: *mut IXMLDOMCDATASection,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return IDispatchEx_GetIDsOfNames(
        &raw mut (*cdata).dispex.IDispatchEx_iface,
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn domcdata_Invoke(
    iface: *mut IXMLDOMCDATASection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    ei: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*cdata).dispex.IDispatchEx_iface),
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

unsafe extern "system" fn domcdata_get_nodeName(_iface: *mut IXMLDOMCDATASection, p: *mut BSTR) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_6E766428ED8A.as_ptr(), p);
}
unsafe extern "system" fn domcdata_get_nodeValue(iface: *mut IXMLDOMCDATASection, value: *mut VARIANT) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_value((*cdata).node, value);
}
unsafe extern "system" fn domcdata_put_nodeValue(iface: *mut IXMLDOMCDATASection, mut value: VARIANT) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_put_value((*cdata).node, &raw mut value as *mut VARIANT);
}

unsafe extern "system" fn domcdata_get_nodeType(
    iface: *mut IXMLDOMCDATASection,
    type_: *mut DOMNodeType,
) -> HRESULT {
    *type_ = NODE_CDATA_SECTION;
    return S_OK;
}
unsafe extern "system" fn domcdata_get_parentNode(
    mut iface: *mut IXMLDOMCDATASection,
    mut parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_parent((*cdata).node, parent);
}
unsafe extern "system" fn domcdata_get_childNodes(
    mut iface: *mut IXMLDOMCDATASection,
    mut list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_child_nodes((*cdata).node, list);
}
unsafe extern "system" fn domcdata_get_firstChild(
    iface: *mut IXMLDOMCDATASection,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return return_null_node(node);
}
unsafe extern "system" fn domcdata_get_lastChild(iface: *mut IXMLDOMCDATASection, node: *mut *mut IXMLDOMNode) -> HRESULT {
    return return_null_node(node);
}
unsafe extern "system" fn domcdata_get_previousSibling(
    mut iface: *mut IXMLDOMCDATASection,
    mut node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return node_get_previous_sibling((*cdata).node, node);
}
unsafe extern "system" fn domcdata_get_nextSibling(
    iface: *mut IXMLDOMCDATASection,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_next_sibling((*cdata).node, node);
}

unsafe extern "system" fn domcdata_get_attributes(iface: *mut IXMLDOMCDATASection, map: *mut *mut IXMLDOMNamedNodeMap) -> HRESULT {
    return return_null_ptr(map as *mut *mut core::ffi::c_void);
}
unsafe extern "system" fn domcdata_insertBefore(iface: *mut IXMLDOMCDATASection, node: *mut IXMLDOMNode, refChild: VARIANT, oldnode: *mut *mut IXMLDOMNode) -> HRESULT {
    TRACE!("%p, %p, %s, %p.\n", iface, node, debugstr_variant(core::ptr::addr_of!(refChild)), oldnode);
    if !oldnode.is_null() {
        *oldnode = core::ptr::null_mut();
    }
    E_FAIL
}
unsafe extern "system" fn domcdata_replaceChild(
    iface: *mut IXMLDOMCDATASection,
    node: *mut IXMLDOMNode,
    oldnode: *mut IXMLDOMNode,
    out_oldnode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    if !out_oldnode.is_null() {
        *out_oldnode = core::ptr::null_mut();
    }
    return E_FAIL;
}

unsafe extern "system" fn domcdata_removeChild(iface: *mut IXMLDOMCDATASection, child: *mut IXMLDOMNode, oldChild: *mut *mut IXMLDOMNode) -> HRESULT {
    if !oldChild.is_null() { *oldChild = core::ptr::null_mut(); }
    return E_FAIL;
}

unsafe extern "system" fn domcdata_appendChild(
    iface: *mut IXMLDOMCDATASection,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    if !outChild.is_null() {
        *outChild = core::ptr::null_mut::<IXMLDOMNode>();
    }
    E_FAIL
}
unsafe extern "system" fn domcdata_hasChildNodes(iface: *mut IXMLDOMCDATASection, ret: *mut VARIANT_BOOL) -> HRESULT {
    return return_var_false(ret);
}
unsafe extern "system" fn domcdata_get_ownerDocument(
    mut iface: *mut IXMLDOMCDATASection,
    mut doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_owner_document((*cdata).node, doc);
}

unsafe extern "system" fn domcdata_cloneNode(iface: *mut IXMLDOMCDATASection, deep: VARIANT_BOOL, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_clone((*cdata).node, deep, node);
}
unsafe extern "system" fn domcdata_get_nodeTypeString(
    iface: *mut IXMLDOMCDATASection,
    p: *mut BSTR,
) -> HRESULT {
    return_bstr(RUSTCONV_WSTR_15007734CE46.as_ptr() as *const WCHAR, p)
}
unsafe extern "system" fn domcdata_get_text(
    mut iface: *mut IXMLDOMCDATASection,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return node_get_text((*cdata).node, p);
}
unsafe extern "system" fn domcdata_put_text(mut iface: *mut IXMLDOMCDATASection, mut p: BSTR) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_put_data((*cdata).node, p as *const WCHAR);
}
unsafe extern "system" fn domcdata_get_specified(
    iface: *mut IXMLDOMCDATASection,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domcdata_get_definition(
    iface: *mut IXMLDOMCDATASection,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn domcdata_get_nodeTypedValue(iface: *mut IXMLDOMCDATASection, v: *mut VARIANT) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_value((*cdata).node, v);
}
unsafe extern "system" fn domcdata_put_nodeTypedValue(
    iface: *mut IXMLDOMCDATASection,
    v: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn domcdata_get_dataType(
    iface: *mut IXMLDOMCDATASection,
    v: *mut VARIANT,
) -> HRESULT {
    TRACE!(
        "%p, %p.\n",
        iface,
        v
    );
    return return_null_var(v);
}
unsafe extern "system" fn domcdata_put_dataType(iface: *mut IXMLDOMCDATASection, p: BSTR) -> HRESULT {
    WINE_TRACE!("%p, %s.\n", iface, debugstr_w(p as *const WCHAR));
    if p.is_null() {
        return E_INVALIDARG;
    }
    return E_FAIL;
}
unsafe extern "system" fn domcdata_get_xml(
    mut iface: *mut IXMLDOMCDATASection,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_xml((*cdata).node, p);
}

unsafe extern "system" fn domcdata_transformNode(
    iface: *mut IXMLDOMCDATASection,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_transform_node((*cdata).node, node, p);
}
unsafe extern "system" fn domcdata_selectNodes(
    mut iface: *mut IXMLDOMCDATASection,
    mut p: BSTR,
    mut list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_select_nodes((*cdata).node, p, list);
}

unsafe extern "system" fn domcdata_selectSingleNode(
    iface: *mut IXMLDOMCDATASection,
    p: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_select_singlenode((*cdata).node, p, node);
}
unsafe extern "system" fn domcdata_get_parsed(
    iface: *mut IXMLDOMCDATASection,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    WINE_FIXME!("%p, %p stub!\n", iface, v);
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domcdata_get_namespaceURI(
    iface: *mut IXMLDOMCDATASection,
    p: *mut BSTR,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_namespaceURI((*cdata).node, p);
}
unsafe extern "system" fn domcdata_get_prefix(iface: *mut IXMLDOMCDATASection, prefix: *mut BSTR) -> HRESULT {
    TRACE!("%p, %p.\n", iface, prefix);
    return return_null_bstr(prefix);
}
unsafe extern "system" fn domcdata_get_baseName(
    iface: *mut IXMLDOMCDATASection,
    name: *mut BSTR,
) -> HRESULT {
    return return_null_bstr(name);
}
unsafe extern "system" fn domcdata_transformNodeToObject(
    iface: *mut IXMLDOMCDATASection,
    node: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    FIXME!("%p, %p, %s.\n", iface, node, debugstr_variant(&var1));
    E_NOTIMPL
}
unsafe extern "system" fn domcdata_get_data(iface: *mut IXMLDOMCDATASection, p: *mut BSTR) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_data((*cdata).node, p);
}
unsafe extern "system" fn domcdata_put_data(
    iface: *mut IXMLDOMCDATASection,
    data: BSTR,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_put_data((*cdata).node, data);
}

unsafe extern "system" fn domcdata_get_length(
    iface: *mut IXMLDOMCDATASection,
    length: *mut LONG,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_data_length((*cdata).node, length);
}
unsafe extern "system" fn domcdata_substringData(
    iface: *mut IXMLDOMCDATASection,
    offset: LONG,
    count: LONG,
    p: *mut BSTR,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_substring_data((*cdata).node, offset, count, p);
}
unsafe extern "system" fn domcdata_appendData(mut iface: *mut IXMLDOMCDATASection, mut p: BSTR) -> HRESULT {
    let mut cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_append_data((*cdata).node, p);
}
unsafe extern "system" fn domcdata_insertData(
    iface: *mut IXMLDOMCDATASection,
    offset: LONG,
    p: BSTR,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_insert_data((*cdata).node, offset, p);
}
unsafe extern "system" fn domcdata_deleteData(
    iface: *mut IXMLDOMCDATASection,
    offset: LONG,
    count: LONG,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_delete_data((*cdata).node, offset, count);
}

unsafe extern "system" fn domcdata_replaceData(
    iface: *mut IXMLDOMCDATASection,
    offset: LONG,
    count: LONG,
    p: BSTR,
) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_replace_data((*cdata).node, offset, count, p);
}
unsafe extern "system" fn domcdata_splitText(iface: *mut IXMLDOMCDATASection, offset: LONG, node: *mut *mut IXMLDOMText) -> HRESULT {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_split_text((*cdata).node, offset, node);
}
#[no_mangle]
pub unsafe extern "C" fn create_cdata(node: *mut domnode, obj: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut domcdata = core::ptr::null_mut();
    *obj = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<domcdata>()) as _) as *mut domcdata;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMCDATASection_iface.lpVtbl = &raw const domcdata_vtbl as *const IXMLDOMCDATASectionVtbl;
    (*object).refcount = 1 as LONG;
    (*object).node = domnode_addref(node);

    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMCDATASection_iface as *mut IUnknown,
        &raw mut domcdata_dispex,
    );

    *obj = &raw mut (*object).IXMLDOMCDATASection_iface as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from cdata.c by vtbl_gen.py
/// cdata.c:521 `static const IXMLDOMCDATASectionVtbl domcdata_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domcdata_vtbl: IXMLDOMCDATASectionVtbl = IXMLDOMCDATASectionVtbl {
    QueryInterface: Some(domcdata_QueryInterface),
    AddRef: Some(domcdata_AddRef),
    Release: Some(domcdata_Release),
    GetTypeInfoCount: Some(domcdata_GetTypeInfoCount),
    GetTypeInfo: Some(domcdata_GetTypeInfo),
    GetIDsOfNames: Some(domcdata_GetIDsOfNames),
    Invoke: Some(domcdata_Invoke),
    get_nodeName: Some(domcdata_get_nodeName),
    get_nodeValue: Some(domcdata_get_nodeValue),
    put_nodeValue: Some(domcdata_put_nodeValue),
    get_nodeType: Some(domcdata_get_nodeType),
    get_parentNode: Some(domcdata_get_parentNode),
    get_childNodes: Some(domcdata_get_childNodes),
    get_firstChild: Some(domcdata_get_firstChild),
    get_lastChild: Some(domcdata_get_lastChild),
    get_previousSibling: Some(domcdata_get_previousSibling),
    get_nextSibling: Some(domcdata_get_nextSibling),
    get_attributes: Some(domcdata_get_attributes),
    insertBefore: Some(domcdata_insertBefore),
    replaceChild: Some(domcdata_replaceChild),
    removeChild: Some(domcdata_removeChild),
    appendChild: Some(domcdata_appendChild),
    hasChildNodes: Some(domcdata_hasChildNodes),
    get_ownerDocument: Some(domcdata_get_ownerDocument),
    cloneNode: Some(domcdata_cloneNode),
    get_nodeTypeString: Some(domcdata_get_nodeTypeString),
    get_text: Some(domcdata_get_text),
    put_text: Some(domcdata_put_text),
    get_specified: Some(domcdata_get_specified),
    get_definition: Some(domcdata_get_definition),
    get_nodeTypedValue: Some(domcdata_get_nodeTypedValue),
    put_nodeTypedValue: Some(domcdata_put_nodeTypedValue),
    get_dataType: Some(domcdata_get_dataType),
    put_dataType: Some(domcdata_put_dataType),
    get_xml: Some(domcdata_get_xml),
    transformNode: Some(domcdata_transformNode),
    selectNodes: Some(domcdata_selectNodes),
    selectSingleNode: Some(domcdata_selectSingleNode),
    get_parsed: Some(domcdata_get_parsed),
    get_namespaceURI: Some(domcdata_get_namespaceURI),
    get_prefix: Some(domcdata_get_prefix),
    get_baseName: Some(domcdata_get_baseName),
    transformNodeToObject: Some(domcdata_transformNodeToObject),
    get_data: Some(domcdata_get_data),
    put_data: Some(domcdata_put_data),
    get_length: Some(domcdata_get_length),
    substringData: Some(domcdata_substringData),
    appendData: Some(domcdata_appendData),
    insertData: Some(domcdata_insertData),
    deleteData: Some(domcdata_deleteData),
    replaceData: Some(domcdata_replaceData),
    splitText: Some(domcdata_splitText),
};
