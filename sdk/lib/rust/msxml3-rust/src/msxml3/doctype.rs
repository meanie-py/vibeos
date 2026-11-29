use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut domdoctype_iface_tids: [tid_t; 2] = [IXMLDOMDocumentType_tid, NULL_tid];

static mut domdoctype_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMDocumentType_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domdoctype_iface_tids as *const tid_t,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msxml)
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &[u8] = b"msxml";

#[repr(C)]
pub struct _domdoctype {
    pub node: xmlnode,
    pub IXMLDOMDocumentType_iface: IXMLDOMDocumentType,
    pub ref_: LONG,
}

pub type domdoctype = _domdoctype;
pub type Pdomdoctype = *mut _domdoctype;

const __WINE_DBCL_FIXME: __wine_debug_class = 0; // __WINE_DBCL_FIXME

unsafe extern "C" fn impl_from_IXMLDOMDocumentType(
    mut iface: *mut IXMLDOMDocumentType,
) -> *mut domdoctype {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(domdoctype, IXMLDOMDocumentType_iface),
    ) as *mut domdoctype;
}
unsafe extern "system" fn domdoctype_QueryInterface(
    iface: *mut IXMLDOMDocumentType,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMDocumentType)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMNode)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = core::ptr::addr_of_mut!((*This).IXMLDOMDocumentType_iface) as *mut core::ffi::c_void;
    }
    else if node_query_interface(core::ptr::addr_of_mut!((*This).node), riid, ppvObject) != 0
    {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    }
    else
    {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppvObject as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn domdoctype_AddRef(iface: *mut IXMLDOMDocumentType) -> ULONG {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*doctype).ref_)) as LONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, ref_0 as ::core::ffi::c_long);
    return ref_0 as ULONG;
}

unsafe extern "system" fn domdoctype_Release(iface: *mut IXMLDOMDocumentType) -> ULONG {
    let doctype: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*doctype).ref_)) as ULONG;

    if ref_0 == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*doctype).node));
        free(doctype as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn domdoctype_GetTypeInfoCount(
    iface: *mut IXMLDOMDocumentType,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn domdoctype_GetTypeInfo(
    iface: *mut IXMLDOMDocumentType,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn domdoctype_GetIDsOfNames(
    mut iface: *mut IXMLDOMDocumentType,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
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
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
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
unsafe extern "system" fn domdoctype_get_nodeName(
    iface: *mut IXMLDOMDocumentType,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_nodeName(core::ptr::addr_of_mut!((*This).node), p);
}
unsafe extern "system" fn domdoctype_get_nodeValue(
    iface: *mut IXMLDOMDocumentType,
    value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_put_nodeValue(
    mut iface: *mut IXMLDOMDocumentType,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_variant(&raw mut value));
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_nodeType(
    iface: *mut IXMLDOMDocumentType,
    domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    TRACE!("(%p)->(%p)\n", This, domNodeType);

    *domNodeType = NODE_DOCUMENT_TYPE;
    return S_OK;
}

unsafe extern "system" fn domdoctype_get_parentNode(
    iface: *mut IXMLDOMDocumentType,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%p): stub\n", This, parent);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_childNodes(
    iface: *mut IXMLDOMDocumentType,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%p): stub\n", This, outList);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_firstChild(
    mut iface: *mut IXMLDOMDocumentType,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, domNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_lastChild(
    iface: *mut IXMLDOMDocumentType,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, domNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_previousSibling(
    iface: *mut IXMLDOMDocumentType,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, domNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_nextSibling(
    mut iface: *mut IXMLDOMDocumentType,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    DPRINT1!(
        "dll/win32/msxml3/doctype.c:235 domdoctype_get_nextSibling (%p)->(%p): stub\n",
        This,
        domNode
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_attributes(
    iface: *mut IXMLDOMDocumentType,
    attributeMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, attributeMap);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_insertBefore(
    iface: *mut IXMLDOMDocumentType,
    newNode: *mut IXMLDOMNode,
    mut refChild: VARIANT,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p %s %p): stub\n", This, newNode, debugstr_variant(core::ptr::addr_of_mut!(refChild)), outOldNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_replaceChild(
    iface: *mut IXMLDOMDocumentType,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p %p %p): stub\n", This, newNode, oldNode, outOldNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_removeChild(
    iface: *mut IXMLDOMDocumentType,
    domNode: *mut IXMLDOMNode,
    oldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_appendChild(
    iface: *mut IXMLDOMDocumentType,
    newNode: *mut IXMLDOMNode,
    outNewNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p %p): stub\n", This, newNode, outNewNode);
    return E_NOTIMPL;
}
unsafe extern "system" fn domdoctype_hasChildNodes(
    iface: *mut IXMLDOMDocumentType,
    pbool: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, pbool);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_ownerDocument(
    mut iface: *mut IXMLDOMDocumentType,
    mut domDocument: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, domDocument);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_cloneNode(
    iface: *mut IXMLDOMDocumentType,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%d %p): stub\n", This, deep as i32, outNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_nodeTypeString(
    iface: *mut IXMLDOMDocumentType,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%p): stub\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_text(
    iface: *mut IXMLDOMDocumentType,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_put_text(
    iface: *mut IXMLDOMDocumentType,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_w(p as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_specified(
    iface: *mut IXMLDOMDocumentType,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_definition(
    iface: *mut IXMLDOMDocumentType,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_nodeTypedValue(
    iface: *mut IXMLDOMDocumentType,
    v: *mut VARIANT,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, v);
    return return_null_var(v);
}
unsafe extern "system" fn domdoctype_put_nodeTypedValue(
    mut iface: *mut IXMLDOMDocumentType,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_variant(&raw mut value));
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_dataType(
    iface: *mut IXMLDOMDocumentType,
    typename: *mut VARIANT,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%p): stub\n", This, typename);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_put_dataType(
    iface: *mut IXMLDOMDocumentType,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_w(p as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_xml(
    iface: *mut IXMLDOMDocumentType,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%p): stub\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn domdoctype_transformNode(
    mut iface: *mut IXMLDOMDocumentType,
    mut domNode: *mut IXMLDOMNode,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p %p): stub\n", This, domNode, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_selectNodes(
    iface: *mut IXMLDOMDocumentType,
    p: BSTR,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%s %p): stub\n", This, debugstr_w(p as *const WCHAR), outList);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_selectSingleNode(
    iface: *mut IXMLDOMDocumentType,
    p: BSTR,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!(
        "(%p)->(%s %p): stub\n",
        This,
        debugstr_w(p as *const WCHAR),
        outNode
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_parsed(
    iface: *mut IXMLDOMDocumentType,
    isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%p): stub\n", This, isParsed);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_namespaceURI(
    iface: *mut IXMLDOMDocumentType,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn domdoctype_get_prefix(
    mut iface: *mut IXMLDOMDocumentType,
    mut prefix: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, prefix);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_baseName(
    iface: *mut IXMLDOMDocumentType,
    name: *mut BSTR,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%p): stub\n", This, name);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_transformNodeToObject(
    iface: *mut IXMLDOMDocumentType,
    domNode: *mut IXMLDOMNode,
    mut var1: VARIANT,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!(
        "(%p)->(%p %s): stub\n",
        This,
        domNode,
        debugstr_variant(core::ptr::addr_of_mut!(var1))
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_name(
    iface: *mut IXMLDOMDocumentType,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_nodeName(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domdoctype_get_entities(
    iface: *mut IXMLDOMDocumentType,
    entityMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%p): stub\n", This, entityMap);
    return E_NOTIMPL;
}

unsafe extern "system" fn domdoctype_get_notations(
    iface: *mut IXMLDOMDocumentType,
    notationMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let This: *mut domdoctype = impl_from_IXMLDOMDocumentType(iface);
    FIXME!("(%p)->(%p): stub\n", This, notationMap);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_doc_type(doctype: xmlNodePtr) -> *mut IUnknown {
    let mut This: *mut domdoctype = malloc(core::mem::size_of::<domdoctype>()) as *mut domdoctype;
    if This.is_null() {
        return core::ptr::null_mut();
    }

    (*This).IXMLDOMDocumentType_iface.lpVtbl = core::ptr::addr_of!(domdoctype_vtbl) as *const IXMLDOMDocumentTypeVtbl;
    (*This).ref_ = 1;

    init_xmlnode(
        core::ptr::addr_of_mut!((*This).node),
        doctype,
        core::ptr::addr_of_mut!((*This).IXMLDOMDocumentType_iface) as *mut IXMLDOMNode,
        core::ptr::addr_of_mut!(domdoctype_dispex),
    );

    core::ptr::addr_of_mut!((*This).IXMLDOMDocumentType_iface) as *mut IUnknown
}

// COM vtable tables — generated from doctype.c by vtbl_gen.py
/// doctype.c:507 `static const IXMLDOMDocumentTypeVtbl domdoctype_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
