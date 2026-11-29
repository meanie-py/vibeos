use crate::prelude::*;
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
pub struct entityref {
    pub node: xmlnode,
    pub IXMLDOMEntityReference_iface: IXMLDOMEntityReference,
    pub ref_: LONG,
}

// WINE_DEFAULT_DEBUG_CHANNEL(msxml)

const __WINE_DBCL_TRACE: i32 = 3; // wine debug class TRACE

unsafe extern "C" fn impl_from_IXMLDOMEntityReference(iface: *mut IXMLDOMEntityReference) -> *mut entityref {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(entityref, IXMLDOMEntityReference_iface)) as *mut entityref;
}

unsafe extern "system" fn entityref_QueryInterface(
    iface: *mut IXMLDOMEntityReference,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMEntityReference)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMNode)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if node_query_interface(core::ptr::addr_of_mut!((*This).node), riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISupportErrorInfo)) != false {
        return node_create_supporterrorinfo(
            core::ptr::addr_of!(domentityref_se_tids) as *const tid_t,
            ppvObject,
        );
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppvObject as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn entityref_AddRef(iface: *mut IXMLDOMEntityReference) -> ULONG {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn entityref_Release(iface: *mut IXMLDOMEntityReference) -> ULONG {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    if ref_0 == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*This).node));
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn entityref_GetTypeInfoCount(
    iface: *mut IXMLDOMEntityReference,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn entityref_GetTypeInfo(
    iface: *mut IXMLDOMEntityReference,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn entityref_GetIDsOfNames(
    iface: *mut IXMLDOMEntityReference,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn entityref_Invoke(
    iface: *mut IXMLDOMEntityReference,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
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
unsafe extern "system" fn entityref_get_nodeName(
    iface: *mut IXMLDOMEntityReference,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_nodeName(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn entityref_get_nodeValue(
    iface: *mut IXMLDOMEntityReference,
    value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, value);
    return return_null_var(value);
}
unsafe extern "system" fn entityref_put_nodeValue(
    mut iface: *mut IXMLDOMEntityReference,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(value)));
    return E_FAIL;
}

unsafe extern "system" fn entityref_get_nodeType(
    iface: *mut IXMLDOMEntityReference,
    domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    *domNodeType = NODE_ENTITY_REFERENCE;
    return S_OK;
}

unsafe extern "system" fn entityref_get_parentNode(
    iface: *mut IXMLDOMEntityReference,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, parent);
    return node_get_parent(core::ptr::addr_of_mut!((*This).node), parent);
}

unsafe extern "system" fn entityref_get_childNodes(
    iface: *mut IXMLDOMEntityReference,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, outList);
    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), outList);
}

unsafe extern "system" fn entityref_get_firstChild(
    iface: *mut IXMLDOMEntityReference,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_first_child(&raw mut (*This).node, domNode);
}

unsafe extern "system" fn entityref_get_lastChild(
    iface: *mut IXMLDOMEntityReference,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);

    return node_get_last_child(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn entityref_get_previousSibling(
    iface: *mut IXMLDOMEntityReference,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_previous_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}
unsafe extern "system" fn entityref_get_nextSibling(
    iface: *mut IXMLDOMEntityReference,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_next_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn entityref_get_attributes(
    iface: *mut IXMLDOMEntityReference,
    attributeMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, attributeMap);
    return return_null_ptr(attributeMap as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn entityref_insertBefore(
    iface: *mut IXMLDOMEntityReference,
    newNode: *mut IXMLDOMNode,
    mut refChild: VARIANT,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_FIXME!("(%p)->(%p %s %p) needs test\n", This, newNode, debugstr_variant(core::ptr::addr_of_mut!(refChild)), outOldNode);
    return node_insert_before(
        core::ptr::addr_of_mut!((*This).node),
        newNode,
        core::ptr::addr_of_mut!(refChild),
        outOldNode,
    );
}

unsafe extern "system" fn entityref_replaceChild(
    iface: *mut IXMLDOMEntityReference,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    FIXME!(
        "(%p)->(%p %p %p) needs test\n",
        This,
        newNode,
        oldNode,
        outOldNode
    );
    return node_replace_child(core::ptr::addr_of_mut!((*This).node), newNode, oldNode, outOldNode);
}

unsafe extern "system" fn entityref_removeChild(
    iface: *mut IXMLDOMEntityReference,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, oldChild);
    return node_remove_child(core::ptr::addr_of_mut!((*This).node), child, oldChild);
}
unsafe extern "system" fn entityref_appendChild(
    iface: *mut IXMLDOMEntityReference,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    if ((*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/msxml3/entityref.c\0"
                .as_ptr() as *const i8,
            b"entityref_appendChild\0".as_ptr() as *const i8,
            313,
            b"(%p)->(%p %p)\n\0".as_ptr() as *const i8,
            This,
            child,
            outChild,
        );
    }
    return node_append_child(core::ptr::addr_of_mut!((*This).node), child, outChild);
}

unsafe extern "system" fn entityref_hasChildNodes(
    iface: *mut IXMLDOMEntityReference,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ret);
    return node_has_childnodes(core::ptr::addr_of_mut!((*This).node), ret);
}

unsafe extern "system" fn entityref_get_ownerDocument(
    iface: *mut IXMLDOMEntityReference,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, doc);
    return node_get_owner_doc(&raw mut (*This).node, doc);
}

unsafe extern "system" fn entityref_cloneNode(
    iface: *mut IXMLDOMEntityReference,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%d %p)\n", This, deep as ::core::ffi::c_int, outNode);
    return node_clone(core::ptr::addr_of_mut!((*This).node), deep, outNode);
}

unsafe extern "system" fn entityref_get_nodeTypeString(
    iface: *mut IXMLDOMEntityReference,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    static entityreferenceW: [WCHAR; 16] = [
    0x0065u16, 0x006E, 0x0074, 0x0069, 0x0074, 0x0079, 0x0072, 0x0065, 0x0066, 0x0065,
    0x0072, 0x0065, 0x006E, 0x0063, 0x0065, 0x0000,
];

    return return_bstr(core::ptr::addr_of!(entityreferenceW) as *const WCHAR, p);
}

unsafe extern "system" fn entityref_get_text(
    iface: *mut IXMLDOMEntityReference,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn entityref_put_text(
    iface: *mut IXMLDOMEntityReference,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    return node_put_text(&raw mut (*This).node, p);
}

unsafe extern "system" fn entityref_get_specified(
    iface: *mut IXMLDOMEntityReference,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isSpecified);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn entityref_get_definition(
    iface: *mut IXMLDOMEntityReference,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, definitionNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn entityref_get_nodeTypedValue(
    iface: *mut IXMLDOMEntityReference,
    var1: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            (__dbch as *mut core::ffi::c_void).cast(),
            b"dll/win32/msxml3/entityref.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"entityref_get_nodeTypedValue\0" as *const u8 as *const core::ffi::c_char,
            398 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            var1,
        );
    }
    return return_null_var(var1);
}

unsafe extern "system" fn entityref_put_nodeTypedValue(
    mut iface: *mut IXMLDOMEntityReference,
    mut typedValue: VARIANT,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(&raw mut typedValue));
    return E_NOTIMPL;
}

unsafe extern "system" fn entityref_get_dataType(
    iface: *mut IXMLDOMEntityReference,
    typename: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_FIXME!("(%p)->(%p): should return a valid value\n", This, typename);
    return return_null_var(typename);
}
unsafe extern "system" fn entityref_put_dataType(
    iface: *mut IXMLDOMEntityReference,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    if p.is_null() {
        return E_INVALIDARG;
    }
    return E_FAIL;
}

unsafe extern "system" fn entityref_get_xml(
    iface: *mut IXMLDOMEntityReference,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_xml(core::ptr::addr_of_mut!((*This).node), (FALSE) as BOOL, p);
}

unsafe extern "system" fn entityref_transformNode(
    iface: *mut IXMLDOMEntityReference,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    return node_transform_node(core::ptr::addr_of_mut!((*This).node), node, p);
}
unsafe extern "system" fn entityref_selectNodes(
    mut iface: *mut IXMLDOMEntityReference,
    mut p: BSTR,
    mut outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outList);
    return node_select_nodes(&raw mut (*This).node, p, outList);
}

unsafe extern "system" fn entityref_selectSingleNode(
    iface: *mut IXMLDOMEntityReference,
    p: BSTR,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const u16), outNode);
    return node_select_singlenode(core::ptr::addr_of_mut!((*This).node), p, outNode);
}

unsafe extern "system" fn entityref_get_parsed(
    iface: *mut IXMLDOMEntityReference,
    isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    *isParsed = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn entityref_get_namespaceURI(
    iface: *mut IXMLDOMEntityReference,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_namespaceURI(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn entityref_get_prefix(
    iface: *mut IXMLDOMEntityReference,
    prefix: *mut BSTR,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, prefix);
    return return_null_bstr(prefix);
}
unsafe extern "system" fn entityref_get_baseName(
    mut iface: *mut IXMLDOMEntityReference,
    mut name: *mut BSTR,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_FIXME!("(%p)->(%p): needs test\n", This, name);
    return return_null_bstr(name);
}

unsafe extern "system" fn entityref_transformNodeToObject(
    iface: *mut IXMLDOMEntityReference,
    domNode: *mut IXMLDOMNode,
    mut var1: VARIANT,
) -> HRESULT {
    let mut This: *mut entityref = impl_from_IXMLDOMEntityReference(iface);
    WINE_FIXME!("(%p)->(%p %s)\n", This, domNode, debugstr_variant(core::ptr::addr_of_mut!(var1)));
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_doc_entity_ref(mut entity: xmlNodePtr) -> *mut IUnknown {
    let mut This: *mut entityref = core::ptr::null_mut::<entityref>();
    This = malloc(core::mem::size_of::<entityref>() as size_t) as *mut entityref;
    if This.is_null() {
        return core::ptr::null_mut::<IUnknown>();
    }
    (*This).IXMLDOMEntityReference_iface.lpVtbl =
        &raw const entityref_vtbl as *const IXMLDOMEntityReferenceVtbl;
    (*This).ref_ = 1 as LONG;
    init_xmlnode(
        &raw mut (*This).node,
        entity,
        &raw mut (*This).IXMLDOMEntityReference_iface as *mut IXMLDOMNode,
        &raw mut domentityref_dispex,
    );
    return &raw mut (*This).IXMLDOMEntityReference_iface as *mut IUnknown;
}

// COM vtable tables — generated from entityref.c by vtbl_gen.py
/// entityref.c:518 `static const IXMLDOMEntityReferenceVtbl entityref_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
