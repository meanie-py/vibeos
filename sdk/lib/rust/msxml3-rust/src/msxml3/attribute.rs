// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_7759365BDB6C: [u16; 30] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0077, 0x0077, 0x0077,
    0x002E, 0x0077, 0x0033, 0x002E, 0x006F, 0x0072, 0x0067, 0x002F, 0x0032, 0x0030,
    0x0030, 0x0030, 0x002F, 0x0078, 0x006D, 0x006C, 0x006E, 0x0073, 0x002F, 0x0000,
];
pub static RUSTCONV_WSTR_C8EDD75B0565: [u16; 6] = [0x0078u16, 0x006D, 0x006C, 0x006E, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut xmlns: [xmlChar; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [xmlChar; 6]>(*b"xmlns\0") };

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

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug channel name "msxml" (NUL-terminated)

#[repr(C)]
pub struct _domattr {
    pub node: xmlnode,
    pub IXMLDOMAttribute_iface: IXMLDOMAttribute,
    pub ref_: LONG,
    pub floating: BOOL,
}

pub type domattr = _domattr;
unsafe extern "C" fn impl_from_IXMLDOMAttribute(iface: *mut IXMLDOMAttribute) -> *mut domattr {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(domattr, IXMLDOMAttribute_iface)) as *mut domattr;
}

unsafe extern "system" fn domattr_QueryInterface(
    iface: *mut IXMLDOMAttribute,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMAttribute)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMNode)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false ||
         IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    }
    else if node_query_interface(core::ptr::addr_of_mut!((*This).node), riid, ppvObject) != 0
    {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    }
    else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISupportErrorInfo)) != false
    {
        return node_create_supporterrorinfo(core::ptr::addr_of!(domattr_se_tids) as *const tid_t, ppvObject);
    }
    else
    {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMAttribute_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn domattr_AddRef(mut iface: *mut IXMLDOMAttribute) -> ULONG {
    let mut attr: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*attr).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn domattr_Release(iface: *mut IXMLDOMAttribute) -> ULONG {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let mut ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    TRACE!("%p, refcount %lu.\n", iface, ref_);

    if ref_ == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*This).node));
        if (*This).floating != 0 {
            xmlFreeNs((*(*This).node.node).ns as xmlNsPtr);
            xmlFreeNode((*This).node.node);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn domattr_GetTypeInfoCount(
    iface: *mut IXMLDOMAttribute,
    pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn domattr_GetTypeInfo(
    iface: *mut IXMLDOMAttribute,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn domattr_GetIDsOfNames(
    iface: *mut IXMLDOMAttribute,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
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
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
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
unsafe extern "system" fn domattr_get_nodeName(
    iface: *mut IXMLDOMAttribute,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_nodeName(core::ptr::addr_of_mut!((*This).node), p);
}
unsafe extern "system" fn domattr_get_nodeValue(
    iface: *mut IXMLDOMAttribute,
    value: *mut VARIANT,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    TRACE!("(%p)->(%p)\n", This, value);
    return node_get_content(core::ptr::addr_of_mut!((*This).node), value);
}

unsafe extern "system" fn domattr_put_nodeValue(
    iface: *mut IXMLDOMAttribute,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut value));
    return node_put_value_escaped(&raw mut (*This).node, &raw mut value);
}

unsafe extern "system" fn domattr_get_nodeType(
    iface: *mut IXMLDOMAttribute,
    domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    *domNodeType = NODE_ATTRIBUTE;
    return S_OK;
}

unsafe extern "system" fn domattr_get_parentNode(
    iface: *mut IXMLDOMAttribute,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    if parent.is_null() {
        return E_INVALIDARG;
    }
    *parent = core::ptr::null_mut::<IXMLDOMNode>();
    return S_FALSE;
}

unsafe extern "system" fn domattr_get_childNodes(
    iface: *mut IXMLDOMAttribute,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, outList);
    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), outList);
}

unsafe extern "system" fn domattr_get_firstChild(
    iface: *mut IXMLDOMAttribute,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_first_child(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domattr_get_lastChild(
    iface: *mut IXMLDOMAttribute,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return node_get_last_child(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domattr_get_previousSibling(
    mut iface: *mut IXMLDOMAttribute,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    return return_null_node(domNode);
}
unsafe extern "system" fn domattr_get_nextSibling(
    mut iface: *mut IXMLDOMAttribute,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return return_null_node(domNode);
}

unsafe extern "system" fn domattr_get_attributes(
    iface: *mut IXMLDOMAttribute,
    attributeMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    TRACE!("(%p)->(%p)\n", This, attributeMap);

    return return_null_ptr(attributeMap as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn domattr_insertBefore(
    iface: *mut IXMLDOMAttribute,
    newNode: *mut IXMLDOMNode,
    mut refChild: VARIANT,
    old_node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let mut type_: DOMNodeType = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if newNode.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMNode_get_nodeType(newNode, &raw mut type_);
    if hr != S_OK {
        return hr;
    }

    match type_ as u32 {
        NODE_ATTRIBUTE | NODE_CDATA_SECTION | NODE_COMMENT | NODE_ELEMENT | NODE_PROCESSING_INSTRUCTION => {
            if !old_node.is_null() {
                *old_node = core::ptr::null_mut();
            }
            return E_FAIL;
        }
        _ => {
            return node_insert_before(&raw mut (*This).node, newNode, &raw mut refChild, old_node);
        }
    }
}

unsafe extern "system" fn domattr_replaceChild(
    iface: *mut IXMLDOMAttribute,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_FIXME!("(%p)->(%p %p %p) needs tests\n", This, newNode, oldNode, outOldNode);
    return node_replace_child(
        core::ptr::addr_of_mut!((*This).node),
        newNode,
        oldNode,
        outOldNode,
    );
}

unsafe extern "system" fn domattr_removeChild(
    mut iface: *mut IXMLDOMAttribute,
    mut child: *mut IXMLDOMNode,
    mut oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, oldChild);
    return node_remove_child(core::ptr::addr_of_mut!((*This).node), child, oldChild);
}

unsafe extern "system" fn domattr_appendChild(
    iface: *mut IXMLDOMAttribute,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return node_append_child(core::ptr::addr_of_mut!((*This).node), child, outChild);
}

unsafe extern "system" fn domattr_hasChildNodes(
    iface: *mut IXMLDOMAttribute,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return node_has_childnodes(core::ptr::addr_of_mut!((*This).node), ret);
}
unsafe extern "system" fn domattr_get_ownerDocument(
    mut iface: *mut IXMLDOMAttribute,
    mut doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    TRACE!("(%p)->(%p)\n", This, doc);
    return node_get_owner_doc(core::ptr::addr_of_mut!((*This).node), doc);
}

unsafe extern "system" fn domattr_cloneNode(
    iface: *mut IXMLDOMAttribute,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%d %p)\n", This, deep as ::core::ffi::c_int, outNode);
    return node_clone(core::ptr::addr_of_mut!((*This).node), deep, outNode);
}

unsafe extern "system" fn domattr_get_nodeTypeString(
    iface: *mut IXMLDOMAttribute,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    static mut attributeW: [WCHAR; 10] = [0x0061u16, 0x0074, 0x0074, 0x0072, 0x0069, 0x0062, 0x0075, 0x0074, 0x0065, 0x0000];

    TRACE!("(%p)->(%p)\n", This, p);

    return return_bstr(core::ptr::addr_of!(attributeW) as *const WCHAR, p);
}

unsafe extern "system" fn domattr_get_text(
    iface: *mut IXMLDOMAttribute,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    return node_get_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domattr_put_text(iface: *mut IXMLDOMAttribute, p: BSTR) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    return node_put_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domattr_get_specified(
    mut iface: *mut IXMLDOMAttribute,
    mut isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isSpecified);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domattr_get_definition(
    iface: *mut IXMLDOMAttribute,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    DPRINT1!("(%p)->(%p)\n", This, definitionNode);
    return E_NOTIMPL;
}
unsafe extern "system" fn domattr_get_nodeTypedValue(
    mut iface: *mut IXMLDOMAttribute,
    mut value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let mut doc: *mut IXMLDOMDocument = core::ptr::null_mut::<IXMLDOMDocument>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, value);
    hr = IXMLDOMAttribute_get_ownerDocument(iface, core::ptr::addr_of_mut!(doc));
    if hr == S_OK {
        let mut doc3: *mut IXMLDOMDocument3 = core::ptr::null_mut::<IXMLDOMDocument3>();
        hr = IXMLDOMDocument_QueryInterface(
            doc,
            core::ptr::addr_of!(IID_IXMLDOMDocument3),
            core::ptr::addr_of_mut!(doc3) as *mut *mut core::ffi::c_void,
        );
        IXMLDOMDocument_Release(doc);
        if hr == S_OK {
            let mut schemas: VARIANT = core::mem::zeroed();
            hr = IXMLDOMDocument3_get_schemas(doc3, core::ptr::addr_of_mut!(schemas));
            IXMLDOMDocument3_Release(doc3);
            if hr != S_OK {
                return IXMLDOMAttribute_get_value(iface, value);
            } else {
                WINE_FIXME!("need to query schema for attribute type\n");
                VariantClear(core::ptr::addr_of_mut!(schemas));
            }
        }
    }
    return return_null_var(value);
}

unsafe extern "system" fn domattr_put_nodeTypedValue(
    mut iface: *mut IXMLDOMAttribute,
    mut typedValue: VARIANT,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(typedValue)));
    return E_NOTIMPL;
}

unsafe extern "system" fn domattr_get_dataType(
    iface: *mut IXMLDOMAttribute,
    typename: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, typename);
    return return_null_var(typename);
}

unsafe extern "system" fn domattr_put_dataType(
    iface: *mut IXMLDOMAttribute,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    if p.is_null() {
        return E_INVALIDARG;
    }
    return E_FAIL;
}

unsafe extern "system" fn domattr_get_xml(
    iface: *mut IXMLDOMAttribute,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    return node_get_xml(core::ptr::addr_of_mut!((*This).node), (FALSE) as BOOL, p);
}

unsafe extern "system" fn domattr_transformNode(
    iface: *mut IXMLDOMAttribute,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, node, p);
    return node_transform_node(addr_of_mut!((*This).node), node, p);
}

unsafe extern "system" fn domattr_selectNodes(
    iface: *mut IXMLDOMAttribute,
    p: BSTR,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outList);
    return node_select_nodes(&raw mut (*This).node, p, outList);
}

unsafe extern "system" fn domattr_selectSingleNode(
    iface: *mut IXMLDOMAttribute,
    p: BSTR,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outNode);
    return node_select_singlenode(core::ptr::addr_of_mut!((*This).node), p, outNode);
}

unsafe extern "system" fn domattr_get_parsed(
    mut iface: *mut IXMLDOMAttribute,
    mut isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isParsed);
    *isParsed = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domattr_get_namespaceURI(
    iface: *mut IXMLDOMAttribute,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let mut ns: xmlNsPtr = (*(*This).node.node).ns as xmlNsPtr;
    let mut nodename: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut pfx: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut is6: BOOL = 0;
    let mut isdefault: BOOL = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    if p.is_null() {
        return E_INVALIDARG;
    }
    *p = core::ptr::null_mut::<OLECHAR>();
    nodename = core::ptr::null_mut::<OLECHAR>();
    hr = IXMLDOMAttribute_get_nodeName(iface, core::ptr::addr_of_mut!(nodename));
    if hr < 0 {
        return hr;
    }
    pfx = core::ptr::null_mut::<OLECHAR>();
    hr = IXMLDOMAttribute_get_prefix(iface, core::ptr::addr_of_mut!(pfx));
    if hr < 0 {
        SysFreeString(nodename);
        return hr;
    }
    is6 = (xmldoc_version((*(*This).node.node).doc as xmlDocPtr) as core::ffi::c_uint
        == MSXML6 as core::ffi::c_uint) as core::ffi::c_int as BOOL;
    isdefault = (wcscmp(nodename as *const u16, RUSTCONV_WSTR_C8EDD75B0565.as_ptr()) == 0)
        as core::ffi::c_int as BOOL;
    if isdefault != 0
        || (!pfx.is_null()
            && wcscmp(RUSTCONV_WSTR_C8EDD75B0565.as_ptr(), pfx as *const u16) == 0)
    {
        if is6 != 0 {
            *p = SysAllocString(RUSTCONV_WSTR_7759365BDB6C.as_ptr());
        } else if ns.is_null() || isdefault == 0 {
            *p = SysAllocStringLen(core::ptr::null::<OLECHAR>(), 0 as UINT);
        } else {
            *p = SysAllocString(RUSTCONV_WSTR_C8EDD75B0565.as_ptr());
        }
    } else if !ns.is_null() && !(*ns).href.is_null() {
        *p = bstr_from_xmlChar((*ns).href);
    }
    SysFreeString(nodename);
    SysFreeString(pfx);
    WINE_TRACE!("uri: %s\n", debugstr_w(*p as *const WCHAR));
    return if !(*p).is_null() {
        S_OK
    } else {
        S_FALSE
    };
}
unsafe extern "system" fn domattr_get_prefix(
    mut iface: *mut IXMLDOMAttribute,
    mut prefix: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    let mut ns: xmlNsPtr = (*(*This).node.node).ns as xmlNsPtr;
    WINE_TRACE!("(%p)->(%p)\n", This, prefix);
    if prefix.is_null() {
        return E_INVALIDARG;
    }
    *prefix = ::core::ptr::null_mut::<OLECHAR>();
    if xmldoc_version((*(*This).node.node).doc as xmlDocPtr) as ::core::ffi::c_uint
        != MSXML6 as ::core::ffi::c_uint
        && xmlStrEqual(
            (*(*This).node.node).name,
            &raw const xmlns as *const xmlChar,
        ) != 0
    {
        *prefix = bstr_from_xmlChar(&raw const xmlns as *const xmlChar);
    } else if !ns.is_null() && !(*ns).prefix.is_null() {
        *prefix = bstr_from_xmlChar((*ns).prefix);
    }
    WINE_TRACE!("prefix: %s\n", debugstr_w(*prefix as *const WCHAR));
    return if !(*prefix).is_null() {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn domattr_get_baseName(
    iface: *mut IXMLDOMAttribute,
    name: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, name);
    return node_get_base_name(core::ptr::addr_of_mut!((*This).node), name);
}

unsafe extern "system" fn domattr_transformNodeToObject(
    iface: *mut IXMLDOMAttribute,
    domNode: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    let mut var1 = var1;
    let This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_FIXME!("(%p)->(%p %s)\n", This, domNode, debugstr_variant(&raw mut var1));
    return E_NOTIMPL;
}

unsafe extern "system" fn domattr_get_name(
    mut iface: *mut IXMLDOMAttribute,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return node_get_nodeName(core::ptr::addr_of_mut!((*This).node), p);
}
unsafe extern "system" fn domattr_get_value(
    mut iface: *mut IXMLDOMAttribute,
    mut value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    TRACE!("(%p)->(%p)\n", This, value);
    return node_get_content(core::ptr::addr_of_mut!((*This).node), value);
}
unsafe extern "system" fn domattr_put_value(
    mut iface: *mut IXMLDOMAttribute,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domattr = impl_from_IXMLDOMAttribute(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(value)));
    return node_put_value_escaped(core::ptr::addr_of_mut!((*This).node), core::ptr::addr_of_mut!(value));
}
#[no_mangle]
pub unsafe extern "C" fn create_attribute(attribute: xmlNodePtr, floating: BOOL) -> *mut IUnknown {
    let mut This: *mut domattr;

    This = malloc(core::mem::size_of::<domattr>() as size_t) as *mut domattr;
    if This.is_null() {
        return core::ptr::null_mut();
    }

    (*This).IXMLDOMAttribute_iface.lpVtbl = core::ptr::addr_of!(domattr_vtbl) as *const IXMLDOMAttributeVtbl;
    (*This).ref_ = 1 as LONG;
    (*This).floating = floating;

    init_xmlnode(
        core::ptr::addr_of_mut!((*This).node),
        attribute,
        core::ptr::addr_of_mut!((*This).IXMLDOMAttribute_iface) as *mut IXMLDOMNode,
        core::ptr::addr_of_mut!(domattr_dispex),
    );

    return core::ptr::addr_of_mut!((*This).IXMLDOMAttribute_iface) as *mut IUnknown;
}

// COM vtable tables — generated from attribute.c by vtbl_gen.py
/// attribute.c:668 `static const IXMLDOMAttributeVtbl domattr_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
