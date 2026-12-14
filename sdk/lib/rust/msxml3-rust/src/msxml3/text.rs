use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::node::domnode_addref;
use crate::msxml3::node::domnode_release;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::node::node_append_data;
use crate::msxml3::node::node_delete_data;
use crate::msxml3::node::node_get_data;
use crate::msxml3::node::node_get_data_length;
use crate::msxml3::node::node_get_owner_document;
use crate::msxml3::node::node_get_value;
use crate::msxml3::node::node_insert_data;
use crate::msxml3::node::node_put_data;
use crate::msxml3::node::node_replace_data;
use crate::msxml3::node::node_split_text;
use crate::msxml3::node::node_substring_data;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_9CB999D7BCBA: [u16; 6] = [0x0023u16, 0x0074, 0x0065, 0x0078, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_E2B44273047F: [u16; 5] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut domtext_iface_tids: [tid_t; 2] = [IXMLDOMText_tid, NULL_tid];

static mut domtext_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMText_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domtext_iface_tids as *const tid_t,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug-channel registration, handled by the DPRINT macros.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct domtext {
    pub dispex: DispatchEx,
    pub IXMLDOMText_iface: IXMLDOMText,
    pub refcount: LONG,
    pub node: *mut domnode,
}

unsafe extern "C" fn impl_from_IXMLDOMText(iface: *mut IXMLDOMText) -> *mut domtext {
    return (iface as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(domtext, IXMLDOMText_iface) as ULONG_PTR)
        as *mut domtext;
}

unsafe extern "system" fn domtext_QueryInterface(iface: *mut IXMLDOMText, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    if IsEqualGUID!(riid, &IID_IXMLDOMText)
        || IsEqualGUID!(riid, &IID_IXMLDOMCharacterData)
        || IsEqualGUID!(riid, &IID_IXMLDOMNode)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*text).dispex, riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if node_query_interface((*text).node, riid, obj) != false {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMText_AddRef(iface);
    S_OK
}
unsafe extern "system" fn domtext_AddRef(iface: *mut IXMLDOMText) -> ULONG {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*text).refcount)) as ULONG;

    return refcount;
}

unsafe extern "system" fn domtext_Release(iface: *mut IXMLDOMText) -> ULONG {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*text).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        domnode_release((*text).node);
        free(text as *mut ::core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn domtext_GetTypeInfoCount(iface: *mut IXMLDOMText, count: *mut UINT) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*text).dispex.IDispatchEx_iface), count);
}

unsafe extern "system" fn domtext_GetTypeInfo(
    iface: *mut IXMLDOMText,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*text).dispex.IDispatchEx_iface), index, lcid, ti);
}
unsafe extern "system" fn domtext_GetIDsOfNames(
    iface: *mut IXMLDOMText,
    riid: *const IID,
    names: *mut LPOLESTR,
    name_count: UINT,
    lcid: LCID,
    dispid: *mut DISPID,
) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*text).dispex.IDispatchEx_iface),
        riid,
        names,
        name_count,
        lcid,
        dispid,
    );
}

unsafe extern "system" fn domtext_Invoke(
    iface: *mut IXMLDOMText,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);
    return IDispatchEx_Invoke(
        &raw mut (*text).dispex.IDispatchEx_iface,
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
unsafe extern "system" fn domtext_get_nodeName(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    return_bstr(RUSTCONV_WSTR_9CB999D7BCBA.as_ptr() as *const u16, p)
}
unsafe extern "system" fn domtext_get_nodeValue(iface: *mut IXMLDOMText, value: *mut VARIANT) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_value((*text).node, value);
}
unsafe extern "system" fn domtext_put_nodeValue(iface: *mut IXMLDOMText, mut value: VARIANT) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_put_value((*text).node, &raw mut value);
}

unsafe extern "system" fn domtext_get_nodeType(iface: *mut IXMLDOMText, type_: *mut DOMNodeType) -> HRESULT {
    let _ = iface;
    *type_ = NODE_TEXT;
    return S_OK;
}
unsafe extern "system" fn domtext_get_parentNode(
    iface: *mut IXMLDOMText,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_parent((*text).node, parent);
}
unsafe extern "system" fn domtext_get_childNodes(iface: *mut IXMLDOMText, list: *mut *mut IXMLDOMNodeList) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_child_nodes((*text).node, list);
}
unsafe extern "system" fn domtext_get_firstChild(
    iface: *mut IXMLDOMText,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return return_null_node(node);
}
unsafe extern "system" fn domtext_get_lastChild(
    iface: *mut IXMLDOMText,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return_null_node(node)
}
unsafe extern "system" fn domtext_get_previousSibling(iface: *mut IXMLDOMText, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_previous_sibling((*text).node, node);
}
unsafe extern "system" fn domtext_get_nextSibling(iface: *mut IXMLDOMText, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_next_sibling((*text).node, node);
}

unsafe extern "system" fn domtext_get_attributes(
    iface: *mut IXMLDOMText,
    map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    return_null_ptr(map as *mut *mut core::ffi::c_void)
}

unsafe extern "system" fn domtext_insertBefore(iface: *mut IXMLDOMText, newNode: *mut IXMLDOMNode, mut refChild: VARIANT, outOldNode: *mut *mut IXMLDOMNode) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_insert_before((*text).node, newNode, &raw mut refChild, outOldNode);
}
unsafe extern "system" fn domtext_replaceChild(
    iface: *mut IXMLDOMText,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    DPRINT1!(
        "{:p}, {:p}, {:p}, {:p} needs test\n",
        iface,
        newNode,
        oldNode,
        outOldNode
    );

    return node_replace_child((*text).node, newNode, oldNode, outOldNode);
}
unsafe extern "system" fn domtext_removeChild(iface: *mut IXMLDOMText, child: *mut IXMLDOMNode, oldChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_remove_child((*text).node, child, oldChild);
}
unsafe extern "system" fn domtext_appendChild(iface: *mut IXMLDOMText, child: *mut IXMLDOMNode, outChild: *mut *mut IXMLDOMNode) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_append_child((*text).node, child, outChild);
}
unsafe extern "system" fn domtext_hasChildNodes(iface: *mut IXMLDOMText, v: *mut VARIANT_BOOL) -> HRESULT {
    return return_var_false(v);
}
unsafe extern "system" fn domtext_get_ownerDocument(iface: *mut IXMLDOMText, doc: *mut *mut IXMLDOMDocument) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_owner_document((*text).node, doc);
}
unsafe extern "system" fn domtext_cloneNode(iface: *mut IXMLDOMText, deep: VARIANT_BOOL, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_clone((*text).node, deep, node);
}

unsafe extern "system" fn domtext_get_nodeTypeString(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_E2B44273047F.as_ptr() as *const WCHAR, p);
}
unsafe extern "system" fn domtext_get_text(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_text((*text).node, p);
}
unsafe extern "system" fn domtext_put_text(iface: *mut IXMLDOMText, p: BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_put_data((*text).node, p);
}
unsafe extern "system" fn domtext_get_specified(iface: *mut IXMLDOMText, v: *mut VARIANT_BOOL) -> HRESULT {
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domtext_get_definition(
    iface: *mut IXMLDOMText,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}

unsafe extern "system" fn domtext_get_nodeTypedValue(iface: *mut IXMLDOMText, var1: *mut VARIANT) -> HRESULT {
    let mut parent: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut hr: HRESULT;

    if var1.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMText_get_parentNode(iface, &mut parent);

    if hr == S_OK {
        hr = IXMLDOMNode_get_nodeTypedValue(parent, var1);
        IXMLDOMNode_Release(parent);
    } else {
        (*var1).n1.n2.vt = VT_NULL as VARTYPE;
        (*var1).n1.n2.n3.bstrVal = core::ptr::null_mut();
        hr = S_FALSE;
    }

    hr
}

unsafe extern "system" fn domtext_put_nodeTypedValue(
    iface: *mut IXMLDOMText,
    value: VARIANT,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    let mut parent: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IXMLDOMText_get_parentNode(iface, core::ptr::addr_of_mut!(parent));

    if hr == S_OK {
        hr = IXMLDOMNode_put_nodeTypedValue(parent, value);
        IXMLDOMNode_Release(parent);
    } else {
        hr = S_FALSE;
    }

    return hr;
}

unsafe extern "system" fn domtext_get_dataType(
    iface: *mut IXMLDOMText,
    dtName: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    let mut parent: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("(%p)->(%p)\n", This, dtName);
    if dtName.is_null() {
        return E_INVALIDARG;
    }
    hr = IXMLDOMText_get_parentNode(iface, core::ptr::addr_of_mut!(parent));
    if hr == S_OK {
        hr = IXMLDOMNode_get_dataType(parent, dtName);
        IXMLDOMNode_Release(parent);
    } else {
        V_VT!(dtName) = VT_NULL as VARTYPE;
        V_BSTR!(dtName) = core::ptr::null_mut();
        hr = S_FALSE;
    }
    return hr;
}

unsafe extern "system" fn domtext_put_dataType(iface: *mut IXMLDOMText, dtName: BSTR) -> HRESULT {
    let mut parent: *mut IXMLDOMNode = core::ptr::null_mut();
    let mut hr: HRESULT;

    if dtName.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMText_get_parentNode(iface, &mut parent);

    if hr == S_OK {
        hr = IXMLDOMNode_put_dataType(parent, dtName);
        IXMLDOMNode_Release(parent);
    } else {
        hr = S_FALSE;
    }

    return hr;
}
unsafe extern "system" fn domtext_get_xml(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_xml((*text).node, p);
}
unsafe extern "system" fn domtext_transformNode(iface: *mut IXMLDOMText, node: *mut IXMLDOMNode, p: *mut BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_transform_node((*text).node, node, p);
}
unsafe extern "system" fn domtext_selectNodes(iface: *mut IXMLDOMText, p: BSTR, list: *mut *mut IXMLDOMNodeList) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_select_nodes((*text).node, p, list);
}

unsafe extern "system" fn domtext_selectSingleNode(iface: *mut IXMLDOMText, p: BSTR, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_select_singlenode((*text).node, p, node);
}
unsafe extern "system" fn domtext_get_parsed(
    mut iface: *mut IXMLDOMText,
    mut v: *mut VARIANT_BOOL,
) -> HRESULT {
    WINE_FIXME!("%p, %p stub!\n", iface, v);
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domtext_get_namespaceURI(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_namespaceURI((*text).node, p);
}
unsafe extern "system" fn domtext_get_prefix(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    return return_null_bstr(p);
}
unsafe extern "system" fn domtext_get_baseName(
    iface: *mut IXMLDOMText,
    name: *mut BSTR,
) -> HRESULT {
    return return_null_bstr(name);
}
unsafe extern "system" fn domtext_transformNodeToObject(
    iface: *mut IXMLDOMText,
    node: *mut IXMLDOMNode,
    v: VARIANT,
) -> HRESULT {
    FIXME!("%p, %p, %s.\n", iface, node, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn domtext_get_data(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_data((*text).node, p);
}
unsafe extern "system" fn domtext_put_data(iface: *mut IXMLDOMText, data: BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_put_data((*text).node, data);
}
unsafe extern "system" fn domtext_get_length(iface: *mut IXMLDOMText, length: *mut LONG) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_data_length((*text).node, length);
}
unsafe extern "system" fn domtext_substringData(iface: *mut IXMLDOMText, offset: LONG, count: LONG, p: *mut BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_substring_data((*text).node, offset, count, p);
}
unsafe extern "system" fn domtext_appendData(iface: *mut IXMLDOMText, p: BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_append_data((*text).node, p);
}
unsafe extern "system" fn domtext_insertData(iface: *mut IXMLDOMText, offset: LONG, p: BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_insert_data((*text).node, offset, p);
}
unsafe extern "system" fn domtext_deleteData(iface: *mut IXMLDOMText, offset: LONG, count: LONG) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_delete_data((*text).node, offset, count);
}
unsafe extern "system" fn domtext_replaceData(iface: *mut IXMLDOMText, offset: LONG, count: LONG, p: BSTR) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_replace_data((*text).node, offset, count, p);
}
unsafe extern "system" fn domtext_splitText(iface: *mut IXMLDOMText, offset: LONG, node: *mut *mut IXMLDOMText) -> HRESULT {
    let text: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_split_text((*text).node, offset, node);
}
#[no_mangle]
pub unsafe extern "C" fn create_text(node: *mut domnode, obj: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut domtext = core::ptr::null_mut();

    *obj = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<domtext>()) as _) as *mut domtext;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMText_iface.lpVtbl = &raw const domtext_vtbl as *const IXMLDOMTextVtbl;
    (*object).refcount = 1;
    (*object).node = domnode_addref(node);

    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMText_iface as *mut IUnknown,
        &raw mut domtext_dispex,
    );

    *obj = &raw mut (*object).IXMLDOMText_iface as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from text.c by vtbl_gen.py
/// text.c:595 `static const IXMLDOMTextVtbl domtext_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domtext_vtbl: IXMLDOMTextVtbl = IXMLDOMTextVtbl {
    QueryInterface: Some(domtext_QueryInterface),
    AddRef: Some(domtext_AddRef),
    Release: Some(domtext_Release),
    GetTypeInfoCount: Some(domtext_GetTypeInfoCount),
    GetTypeInfo: Some(domtext_GetTypeInfo),
    GetIDsOfNames: Some(domtext_GetIDsOfNames),
    Invoke: Some(domtext_Invoke),
    get_nodeName: Some(domtext_get_nodeName),
    get_nodeValue: Some(domtext_get_nodeValue),
    put_nodeValue: Some(domtext_put_nodeValue),
    get_nodeType: Some(domtext_get_nodeType),
    get_parentNode: Some(domtext_get_parentNode),
    get_childNodes: Some(domtext_get_childNodes),
    get_firstChild: Some(domtext_get_firstChild),
    get_lastChild: Some(domtext_get_lastChild),
    get_previousSibling: Some(domtext_get_previousSibling),
    get_nextSibling: Some(domtext_get_nextSibling),
    get_attributes: Some(domtext_get_attributes),
    insertBefore: Some(domtext_insertBefore),
    replaceChild: Some(domtext_replaceChild),
    removeChild: Some(domtext_removeChild),
    appendChild: Some(domtext_appendChild),
    hasChildNodes: Some(domtext_hasChildNodes),
    get_ownerDocument: Some(domtext_get_ownerDocument),
    cloneNode: Some(domtext_cloneNode),
    get_nodeTypeString: Some(domtext_get_nodeTypeString),
    get_text: Some(domtext_get_text),
    put_text: Some(domtext_put_text),
    get_specified: Some(domtext_get_specified),
    get_definition: Some(domtext_get_definition),
    get_nodeTypedValue: Some(domtext_get_nodeTypedValue),
    put_nodeTypedValue: Some(domtext_put_nodeTypedValue),
    get_dataType: Some(domtext_get_dataType),
    put_dataType: Some(domtext_put_dataType),
    get_xml: Some(domtext_get_xml),
    transformNode: Some(domtext_transformNode),
    selectNodes: Some(domtext_selectNodes),
    selectSingleNode: Some(domtext_selectSingleNode),
    get_parsed: Some(domtext_get_parsed),
    get_namespaceURI: Some(domtext_get_namespaceURI),
    get_prefix: Some(domtext_get_prefix),
    get_baseName: Some(domtext_get_baseName),
    transformNodeToObject: Some(domtext_transformNodeToObject),
    get_data: Some(domtext_get_data),
    put_data: Some(domtext_put_data),
    get_length: Some(domtext_get_length),
    substringData: Some(domtext_substringData),
    appendData: Some(domtext_appendData),
    insertData: Some(domtext_insertData),
    deleteData: Some(domtext_deleteData),
    replaceData: Some(domtext_replaceData),
    splitText: Some(domtext_splitText),
};
