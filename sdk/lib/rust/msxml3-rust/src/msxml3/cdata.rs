use crate::prelude::*;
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

// #define COBJMACROS (no value; compile-time flag only, nothing to emit)

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): per-file debug channel declaration; not reproduced here.

#[repr(C)]
pub struct domcdata {
    pub node: xmlnode,
    pub IXMLDOMCDATASection_iface: IXMLDOMCDATASection,
    pub ref_: LONG,
}

unsafe extern "C" fn impl_from_IXMLDOMCDATASection(
    mut iface: *mut IXMLDOMCDATASection,
) -> *mut domcdata {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(domcdata, IXMLDOMCDATASection_iface),
    ) as *mut domcdata;
}
unsafe extern "system" fn domcdata_QueryInterface(
    iface: *mut IXMLDOMCDATASection,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppvObject);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMCDATASection))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMCharacterData))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMNode))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if node_query_interface(core::ptr::addr_of_mut!((*This).node), riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISupportErrorInfo)) {
        return node_create_supporterrorinfo(core::ptr::addr_of!(domcdata_se_tids) as *const tid_t, ppvObject);
    } else {
        TRACE!("Unsupported interface %s\n", debugstr_guid(riid));
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMCDATASection_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn domcdata_AddRef(iface: *mut IXMLDOMCDATASection) -> ULONG {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*cdata).ref_) as *mut LONG) as ULONG;
    return ref_;
}

unsafe extern "system" fn domcdata_Release(iface: *mut IXMLDOMCDATASection) -> ULONG {
    let cdata: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    let mut ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*cdata).ref_) as *mut LONG) as ULONG;

    if ref_ == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*cdata).node));
        free(cdata as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn domcdata_GetTypeInfoCount(
    iface: *mut IXMLDOMCDATASection,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn domcdata_GetTypeInfo(
    iface: *mut IXMLDOMCDATASection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn domcdata_GetIDsOfNames(
    iface: *mut IXMLDOMCDATASection,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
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
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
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

unsafe extern "system" fn domcdata_get_nodeName(
    iface: *mut IXMLDOMCDATASection,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    static cdata_sectionW: [WCHAR; 15] = [
    0x0023u16, 0x0063, 0x0064, 0x0061, 0x0074, 0x0061, 0x002D, 0x0073, 0x0065, 0x0063,
    0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];

    WINE_TRACE!("(%p)->(%p)\n", This, p);

    return return_bstr(core::ptr::addr_of!(cdata_sectionW) as *const WCHAR, p);
}

unsafe extern "system" fn domcdata_get_nodeValue(
    iface: *mut IXMLDOMCDATASection,
    value: *mut VARIANT,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    WINE_TRACE!("(%p)->(%p)\n", This, value);

    return node_get_content(&raw mut (*This).node, value);
}

unsafe extern "system" fn domcdata_put_nodeValue(
    mut iface: *mut IXMLDOMCDATASection,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut value));
    return node_put_value(&raw mut (*This).node, &raw mut value);
}

unsafe extern "system" fn domcdata_get_nodeType(
    iface: *mut IXMLDOMCDATASection,
    domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    *domNodeType = NODE_CDATA_SECTION;
    return S_OK;
}

unsafe extern "system" fn domcdata_get_parentNode(
    iface: *mut IXMLDOMCDATASection,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_parent(core::ptr::addr_of_mut!((*This).node), parent);
}

unsafe extern "system" fn domcdata_get_childNodes(
    iface: *mut IXMLDOMCDATASection,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), outList);
}

unsafe extern "system" fn domcdata_get_firstChild(iface: *mut IXMLDOMCDATASection, domNode: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return return_null_node(domNode);
}
unsafe extern "system" fn domcdata_get_lastChild(
    mut iface: *mut IXMLDOMCDATASection,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return return_null_node(domNode);
}

unsafe extern "system" fn domcdata_get_previousSibling(
    iface: *mut IXMLDOMCDATASection,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_previous_sibling(&raw mut (*This).node, domNode);
}

unsafe extern "system" fn domcdata_get_nextSibling(
    iface: *mut IXMLDOMCDATASection,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_next_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domcdata_get_attributes(
    iface: *mut IXMLDOMCDATASection,
    attributeMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    TRACE!("(%p)->(%p)\n", This, attributeMap);

    return return_null_ptr(attributeMap as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn domcdata_insertBefore(
    iface: *mut IXMLDOMCDATASection,
    newNode: *mut IXMLDOMNode,
    refChild: VARIANT,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut refChild = refChild;
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%p %s %p)\n", This, newNode, debugstr_variant(&raw mut refChild), outOldNode);
    if !outOldNode.is_null() {
        *outOldNode = ::core::ptr::null_mut::<IXMLDOMNode>();
    }
    return E_FAIL;
}

unsafe extern "system" fn domcdata_replaceChild(
    iface: *mut IXMLDOMCDATASection,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    TRACE!(
        "(%p)->(%p %p %p)\n",
        This,
        newNode,
        oldNode,
        outOldNode
    );
    if !outOldNode.is_null() {
        *outOldNode = core::ptr::null_mut::<IXMLDOMNode>();
    }
    return E_FAIL;
}

unsafe extern "system" fn domcdata_removeChild(
    iface: *mut IXMLDOMCDATASection,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, oldChild);
    if !oldChild.is_null() {
        *oldChild = core::ptr::null_mut::<IXMLDOMNode>();
    }
    return E_FAIL;
}

unsafe extern "system" fn domcdata_appendChild(
    iface: *mut IXMLDOMCDATASection,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    let _ = This;
    let _ = child;
    if !outChild.is_null() {
        *outChild = core::ptr::null_mut::<IXMLDOMNode>();
    }
    return E_FAIL;
}

unsafe extern "system" fn domcdata_hasChildNodes(
    iface: *mut IXMLDOMCDATASection,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ret);
    return return_var_false(ret);
}

unsafe extern "system" fn domcdata_get_ownerDocument(
    iface: *mut IXMLDOMCDATASection,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, doc);
    return node_get_owner_doc(core::ptr::addr_of_mut!((*This).node), doc);
}

unsafe extern "system" fn domcdata_cloneNode(
    iface: *mut IXMLDOMCDATASection,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%d %p)\n", This, deep as i32, outNode);
    return node_clone(core::ptr::addr_of_mut!((*This).node), deep, outNode);
}
unsafe extern "system" fn domcdata_get_nodeTypeString(
    mut iface: *mut IXMLDOMCDATASection,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    static mut cdatasectionW: [WCHAR; 13] = [
    0x0063u16, 0x0064, 0x0061, 0x0074, 0x0061, 0x0073, 0x0065, 0x0063, 0x0074, 0x0069,
    0x006F, 0x006E, 0x0000,
];
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return return_bstr(core::ptr::addr_of!(cdatasectionW) as *const WCHAR, p);
}

unsafe extern "system" fn domcdata_get_text(
    iface: *mut IXMLDOMCDATASection,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return node_get_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domcdata_put_text(
    mut iface: *mut IXMLDOMCDATASection,
    mut p: BSTR,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return node_put_text(&raw mut (*This).node, p);
}

unsafe extern "system" fn domcdata_get_specified(
    iface: *mut IXMLDOMCDATASection,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domcdata_get_definition(
    iface: *mut IXMLDOMCDATASection,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, definitionNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domcdata_get_nodeTypedValue(
    iface: *mut IXMLDOMCDATASection,
    v: *mut VARIANT,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return node_get_content(core::ptr::addr_of_mut!((*This).node), v);
}

unsafe extern "system" fn domcdata_put_nodeTypedValue(
    mut iface: *mut IXMLDOMCDATASection,
    mut typedValue: VARIANT,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(&raw mut typedValue));
    return E_NOTIMPL;
}

unsafe extern "system" fn domcdata_get_dataType(
    iface: *mut IXMLDOMCDATASection,
    typename: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    TRACE!("(%p)->(%p)\n", This, typename);
    return return_null_var(typename);
}

unsafe extern "system" fn domcdata_put_dataType(
    iface: *mut IXMLDOMCDATASection,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    if p.is_null() {
        return E_INVALIDARG;
    }
    return E_FAIL;
}

unsafe extern "system" fn domcdata_get_xml(
    iface: *mut IXMLDOMCDATASection,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);

    return node_get_xml(core::ptr::addr_of_mut!((*This).node), (FALSE) as BOOL, p);
}

unsafe extern "system" fn domcdata_transformNode(
    iface: *mut IXMLDOMCDATASection,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, node, p);
    return node_transform_node(core::ptr::addr_of_mut!((*This).node), node, p);
}

unsafe extern "system" fn domcdata_selectNodes(
    iface: *mut IXMLDOMCDATASection,
    p: BSTR,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const u16), outList);
    return node_select_nodes(core::ptr::addr_of_mut!((*This).node), p, outList);
}
unsafe extern "system" fn domcdata_selectSingleNode(
    iface: *mut IXMLDOMCDATASection,
    p: BSTR,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return node_select_singlenode(core::ptr::addr_of_mut!((*This).node), p, outNode);
}

unsafe extern "system" fn domcdata_get_parsed(
    iface: *mut IXMLDOMCDATASection,
    isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isParsed);
    *isParsed = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domcdata_get_namespaceURI(
    mut iface: *mut IXMLDOMCDATASection,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_namespaceURI(core::ptr::addr_of_mut!((*This).node), p);
}
unsafe extern "system" fn domcdata_get_prefix(
    iface: *mut IXMLDOMCDATASection,
    prefix: *mut BSTR,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    return return_null_bstr(prefix);
}

unsafe extern "system" fn domcdata_get_baseName(
    iface: *mut IXMLDOMCDATASection,
    name: *mut BSTR,
) -> HRESULT {
    let This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_FIXME!("(%p)->(%p): needs test\n", This, name);
    return return_null_bstr(name);
}

unsafe extern "system" fn domcdata_transformNodeToObject(
    iface: *mut IXMLDOMCDATASection,
    domNode: *mut IXMLDOMNode,
    mut var1: VARIANT,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_FIXME!("(%p)->(%p %s)\n", This, domNode, debugstr_variant(&raw mut var1));
    return E_NOTIMPL;
}

unsafe extern "system" fn domcdata_get_data(
    iface: *mut IXMLDOMCDATASection,
    p: *mut BSTR,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut vRet: VARIANT = core::mem::zeroed();

    if p.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMCDATASection_get_nodeValue(iface, core::ptr::addr_of_mut!(vRet));
    if hr == S_OK {
        *p = V_BSTR!(core::ptr::addr_of_mut!(vRet));
    }

    return hr;
}
unsafe extern "system" fn domcdata_put_data(
    mut iface: *mut IXMLDOMCDATASection,
    mut data: BSTR,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(data as *const WCHAR));
    return node_set_content(core::ptr::addr_of_mut!((*This).node), data as LPCWSTR);
}

unsafe extern "system" fn domcdata_get_length(
    mut iface: *mut IXMLDOMCDATASection,
    mut len: *mut LONG,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    let mut hr: HRESULT = 0;
    let mut data: BSTR = core::ptr::null_mut::<OLECHAR>();
    WINE_TRACE!("(%p)->(%p)\n", This, len);
    if len.is_null() {
        return E_INVALIDARG;
    }
    hr = IXMLDOMCDATASection_get_data(iface, core::ptr::addr_of_mut!(data));
    if hr == S_OK {
        *len = SysStringLen(data) as LONG;
        SysFreeString(data);
    }
    return S_OK;
}

unsafe extern "system" fn domcdata_substringData(
    iface: *mut IXMLDOMCDATASection,
    offset: LONG,
    count: LONG,
    p: *mut BSTR,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut data: BSTR = core::ptr::null_mut();

    TRACE!(
        "%p, %ld, %ld, %p.\n",
        iface,
        offset,
        count,
        p
    );

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = core::ptr::null_mut();
    if offset < 0 || count < 0 {
        return E_INVALIDARG;
    }

    if count == 0 {
        return S_FALSE;
    }

    hr = IXMLDOMCDATASection_get_data(iface, core::ptr::addr_of_mut!(data));
    if hr == S_OK {
        let mut len: LONG = SysStringLen(data) as LONG;

        if offset < len {
            if offset + count > len {
                *p = SysAllocString(data.offset(offset as isize));
            } else {
                *p = SysAllocStringLen(data.offset(offset as isize), count as UINT);
            }
        } else {
            hr = S_FALSE;
        }

        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domcdata_appendData(
    iface: *mut IXMLDOMCDATASection,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut domcdata = impl_from_IXMLDOMCDATASection(iface);
    let mut hr: HRESULT = 0;
    let mut data: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut p_len: LONG = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));

    /* Nothing to do if NULL or an Empty string passed in. */
    p_len = SysStringLen(p) as LONG;
    if p_len == 0 {
        return S_OK;
    }

    hr = IXMLDOMCDATASection_get_data(iface, core::ptr::addr_of_mut!(data));
    if hr == S_OK {
        let mut len: LONG = SysStringLen(data) as LONG;
        let mut str: BSTR = SysAllocStringLen(
            core::ptr::null::<OLECHAR>(),
            (p_len + len) as UINT,
        );

        memcpy(
            str as *mut core::ffi::c_void,
            data as *const core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        memcpy(
            str.offset(len as isize) as *mut OLECHAR as *mut core::ffi::c_void,
            p as *const core::ffi::c_void,
            (p_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        *str.offset((len + p_len) as isize) = 0 as OLECHAR;

        hr = IXMLDOMCDATASection_put_data(iface, str);

        SysFreeString(str);
        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domcdata_insertData(
    iface: *mut IXMLDOMCDATASection,
    offset: LONG,
    p: BSTR,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut data: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut p_len: LONG;

    WINE_TRACE!("%p, %ld, %s.\n", iface, offset, debugstr_w(p as *const WCHAR));

    /* If have a NULL or empty string, don't do anything. */
    p_len = SysStringLen(p) as LONG;
    if p_len == 0 {
        return S_OK;
    }

    if offset < 0 {
        return E_INVALIDARG;
    }

    hr = IXMLDOMCDATASection_get_data(iface, core::ptr::addr_of_mut!(data));
    if hr == S_OK {
        let len: LONG = SysStringLen(data) as LONG;
        let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();

        if len < offset {
            SysFreeString(data);
            return E_INVALIDARG;
        }

        str = SysAllocStringLen(core::ptr::null::<OLECHAR>(), (len + p_len) as UINT);
        /* start part, supplied string and end part */
        memcpy(
            str as *mut ::core::ffi::c_void,
            data as *const ::core::ffi::c_void,
            (offset as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        memcpy(
            str.offset(offset as isize) as *mut OLECHAR as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            (p_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        memcpy(
            str.offset((offset + p_len) as isize) as *mut OLECHAR as *mut ::core::ffi::c_void,
            data.offset(offset as isize) as *mut OLECHAR as *const ::core::ffi::c_void,
            ((len - offset) as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        *str.offset((len + p_len) as isize) = 0 as OLECHAR;

        hr = IXMLDOMCDATASection_put_data(iface, str);

        SysFreeString(str);
        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domcdata_deleteData(
    iface: *mut IXMLDOMCDATASection,
    offset: LONG,
    count: LONG,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut len: LONG = -1;
    let mut str: BSTR = core::ptr::null_mut();

    hr = IXMLDOMCDATASection_get_length(iface, &mut len);
    if hr != S_OK {
        return hr;
    }

    if (offset < 0) || (offset > len) || (count < 0) {
        return E_INVALIDARG;
    }

    if len == 0 {
        return S_OK;
    }

    /* cutting start or end */
    if (offset == 0) || ((count + offset) >= len) {
        if offset == 0 {
            IXMLDOMCDATASection_substringData(iface, count, len - count, &mut str);
        } else {
            IXMLDOMCDATASection_substringData(iface, 0, offset, &mut str);
        }
        hr = IXMLDOMCDATASection_put_data(iface, str);
    } else {
        /* cutting from the inside */
        let mut str_end: BSTR = core::ptr::null_mut();

        IXMLDOMCDATASection_substringData(iface, 0, offset, &mut str);
        IXMLDOMCDATASection_substringData(iface, offset + count, len - count, &mut str_end);

        hr = IXMLDOMCDATASection_put_data(iface, str);
        if hr == S_OK {
            hr = IXMLDOMCDATASection_appendData(iface, str_end);
        }

        SysFreeString(str_end);
    }

    SysFreeString(str);

    return hr;
}

unsafe extern "system" fn domcdata_replaceData(
    iface: *mut IXMLDOMCDATASection,
    offset: LONG,
    count: LONG,
    p: BSTR,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = IXMLDOMCDATASection_deleteData(iface, offset, count);

    if hr == S_OK {
        hr = IXMLDOMCDATASection_insertData(iface, offset, p);
    }

    return hr;
}

unsafe extern "system" fn domcdata_splitText(
    iface: *mut IXMLDOMCDATASection,
    offset: LONG,
    txtNode: *mut *mut IXMLDOMText,
) -> HRESULT {
    let mut doc: *mut IXMLDOMDocument = core::ptr::null_mut();
    let mut length: LONG = 0;
    let mut hr: HRESULT = 0;

    if txtNode.is_null() || offset < 0 {
        return E_INVALIDARG;
    }

    *txtNode = core::ptr::null_mut();

    IXMLDOMCDATASection_get_length(iface, core::ptr::addr_of_mut!(length));

    if offset > length {
        return E_INVALIDARG;
    }
    if offset == length {
        return S_FALSE;
    }

    hr = IXMLDOMCDATASection_get_ownerDocument(iface, core::ptr::addr_of_mut!(doc));
    if hr == S_OK {
        let mut data: BSTR = core::ptr::null_mut();

        hr = IXMLDOMCDATASection_substringData(
            iface,
            offset,
            length - offset,
            core::ptr::addr_of_mut!(data),
        );
        if hr == S_OK {
            hr = IXMLDOMDocument_createTextNode(doc, data, txtNode);
            if hr == S_OK {
                let mut parent: *mut IXMLDOMNode = core::ptr::null_mut();

                hr = IXMLDOMCDATASection_get_parentNode(iface, core::ptr::addr_of_mut!(parent));
                if hr == S_OK {
                    IXMLDOMCDATASection_deleteData(iface, 0, offset);
                    hr = IXMLDOMNode_appendChild(
                        parent,
                        *txtNode as *mut IXMLDOMNode,
                        core::ptr::null_mut(),
                    );
                    IXMLDOMNode_Release(parent);
                }
            }
            SysFreeString(data);
        }
        IXMLDOMDocument_Release(doc);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_cdata(mut text: xmlNodePtr) -> *mut IUnknown {
    let mut This: *mut domcdata = core::ptr::null_mut::<domcdata>();
    This = malloc(core::mem::size_of::<domcdata>() as size_t) as *mut domcdata;
    if This.is_null() {
        return core::ptr::null_mut::<IUnknown>();
    }
    (*This).IXMLDOMCDATASection_iface.lpVtbl =
        &raw const domcdata_vtbl as *const IXMLDOMCDATASectionVtbl;
    (*This).ref_ = 1 as LONG;
    init_xmlnode(
        &raw mut (*This).node,
        text,
        &raw mut (*This).IXMLDOMCDATASection_iface as *mut IXMLDOMNode,
        &raw mut domcdata_dispex,
    );
    return &raw mut (*This).IXMLDOMCDATASection_iface as *mut IUnknown;
}

// COM vtable tables — generated from cdata.c by vtbl_gen.py
/// cdata.c:806 `static const IXMLDOMCDATASectionVtbl domcdata_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
