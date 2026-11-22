use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut domcomment_se_tids: [tid_t; 3] = [IXMLDOMNode_tid, IXMLDOMComment_tid, NULL_tid];

static mut domcomment_iface_tids: [tid_t; 2] = [IXMLDOMComment_tid, NULL_tid];

static mut domcomment_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMComment_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const domcomment_iface_tids as *const tid_t,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug channel declaration, no Rust equivalent emitted here.

#[repr(C)]
pub struct domcomment {
    pub node: xmlnode,
    pub IXMLDOMComment_iface: IXMLDOMComment,
    pub ref_: LONG,
}

pub type PDOMCOMMENT = *mut domcomment;

unsafe extern "C" fn impl_from_IXMLDOMComment(iface: *mut IXMLDOMComment) -> *mut domcomment {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(domcomment, IXMLDOMComment_iface)) as *mut domcomment;
}

unsafe extern "system" fn domcomment_QueryInterface(
    iface: *mut IXMLDOMComment,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);

    if IsEqualGUID!(riid, &raw const IID_IXMLDOMComment) != false
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMCharacterData) != false
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMNode) != false
        || IsEqualGUID!(riid, &raw const IID_IDispatch) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if node_query_interface(&raw mut (*This).node, riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, &raw const IID_ISupportErrorInfo) != false {
        return node_create_supporterrorinfo(&raw const domcomment_se_tids as *const tid_t, ppvObject);
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMComment_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn domcomment_AddRef(iface: *mut IXMLDOMComment) -> ULONG {
    let comment: *mut domcomment = impl_from_IXMLDOMComment(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*comment).ref_) as *mut LONG) as ULONG;
    return ref_;
}

unsafe extern "system" fn domcomment_Release(iface: *mut IXMLDOMComment) -> ULONG {
    let comment: *mut domcomment = impl_from_IXMLDOMComment(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*comment).ref_)) as ULONG;

    if ref_0 == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*comment).node));
        free(comment as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn domcomment_GetTypeInfoCount(
    iface: *mut IXMLDOMComment,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn domcomment_GetTypeInfo(
    iface: *mut IXMLDOMComment,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn domcomment_GetIDsOfNames(
    iface: *mut IXMLDOMComment,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn domcomment_Invoke(
    iface: *mut IXMLDOMComment,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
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

unsafe extern "system" fn domcomment_get_nodeName(
    iface: *mut IXMLDOMComment,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);

    static mut commentW: [u16; 9] = [0x0023u16, 0x0063, 0x006F, 0x006D, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];

    return return_bstr(core::ptr::addr_of!(commentW) as *const WCHAR, p);
}

unsafe extern "system" fn domcomment_get_nodeValue(
    iface: *mut IXMLDOMComment,
    value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, value);
    return node_get_content(core::ptr::addr_of_mut!((*This).node), value);
}

unsafe extern "system" fn domcomment_put_nodeValue(
    iface: *mut IXMLDOMComment,
    mut value: VARIANT,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut value));
    return node_put_value(&raw mut (*This).node, &raw mut value);
}
unsafe extern "system" fn domcomment_get_nodeType(
    mut iface: *mut IXMLDOMComment,
    mut domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNodeType);
    *domNodeType = NODE_COMMENT;
    return S_OK;
}

unsafe extern "system" fn domcomment_get_parentNode(
    mut iface: *mut IXMLDOMComment,
    mut parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, parent);
    return node_get_parent(&raw mut (*This).node, parent);
}

unsafe extern "system" fn domcomment_get_childNodes(
    iface: *mut IXMLDOMComment,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);

    TRACE!("(%p)->(%p)\n", This, outList);

    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), outList);
}
unsafe extern "system" fn domcomment_get_firstChild(
    iface: *mut IXMLDOMComment,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);

    return return_null_node(domNode);
}
unsafe extern "system" fn domcomment_get_lastChild(
    mut iface: *mut IXMLDOMComment,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return return_null_node(domNode);
}

unsafe extern "system" fn domcomment_get_previousSibling(
    iface: *mut IXMLDOMComment,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    TRACE!("(%p)->(%p)\n", This, domNode);

    return node_get_previous_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domcomment_get_nextSibling(
    iface: *mut IXMLDOMComment,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);

    return node_get_next_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domcomment_get_attributes(
    iface: *mut IXMLDOMComment,
    attributeMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    TRACE!("(%p)->(%p)\n", This, attributeMap);
    return return_null_ptr(attributeMap as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn domcomment_insertBefore(
    iface: *mut IXMLDOMComment,
    newNode: *mut IXMLDOMNode,
    mut refChild: VARIANT,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_FIXME!("(%p)->(%p %s %p) needs test\n", This, newNode, debugstr_variant(core::ptr::addr_of_mut!(refChild)), outOldNode);
    return node_insert_before(
        core::ptr::addr_of_mut!((*This).node),
        newNode,
        core::ptr::addr_of_mut!(refChild),
        outOldNode,
    );
}
unsafe extern "system" fn domcomment_replaceChild(
    mut iface: *mut IXMLDOMComment,
    mut newNode: *mut IXMLDOMNode,
    mut oldNode: *mut IXMLDOMNode,
    mut outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_FIXME!("(%p)->(%p %p %p) needs tests\n", This, newNode, oldNode, outOldNode);
    return node_replace_child(&raw mut (*This).node, newNode, oldNode, outOldNode);
}

unsafe extern "system" fn domcomment_removeChild(
    iface: *mut IXMLDOMComment,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, oldChild);
    return node_remove_child(
        core::ptr::addr_of_mut!((*This).node),
        child,
        oldChild,
    );
}
unsafe extern "system" fn domcomment_appendChild(
    mut iface: *mut IXMLDOMComment,
    mut child: *mut IXMLDOMNode,
    mut outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, outChild);
    return node_append_child(&raw mut (*This).node, child, outChild);
}

unsafe extern "system" fn domcomment_hasChildNodes(
    iface: *mut IXMLDOMComment,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ret);
    return return_var_false(ret);
}

unsafe extern "system" fn domcomment_get_ownerDocument(
    iface: *mut IXMLDOMComment,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, doc);
    return node_get_owner_doc(core::ptr::addr_of_mut!((*This).node), doc);
}
unsafe extern "system" fn domcomment_cloneNode(
    iface: *mut IXMLDOMComment,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%d %p)\n", This, deep as i32, outNode);
    return node_clone(core::ptr::addr_of_mut!((*This).node), deep, outNode);
}

unsafe extern "system" fn domcomment_get_nodeTypeString(
    iface: *mut IXMLDOMComment,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    static mut commentW: [WCHAR; 8] = [0x0063u16, 0x006F, 0x006D, 0x006D, 0x0065, 0x006E, 0x0074, 0x0000];
    TRACE!("(%p)->(%p)\n", This, p);
    return return_bstr(core::ptr::addr_of!(commentW) as *const WCHAR, p);
}
unsafe extern "system" fn domcomment_get_text(
    mut iface: *mut IXMLDOMComment,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_text(&raw mut (*This).node, p);
}

unsafe extern "system" fn domcomment_put_text(
    iface: *mut IXMLDOMComment,
    p: BSTR,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    return node_put_text(core::ptr::addr_of_mut!((*This).node), p);
}
unsafe extern "system" fn domcomment_get_specified(
    iface: *mut IXMLDOMComment,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isSpecified);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domcomment_get_definition(
    iface: *mut IXMLDOMComment,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, definitionNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domcomment_get_nodeTypedValue(
    iface: *mut IXMLDOMComment,
    v: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, v);
    return node_get_content(core::ptr::addr_of_mut!((*This).node), v);
}

unsafe extern "system" fn domcomment_put_nodeTypedValue(
    mut iface: *mut IXMLDOMComment,
    mut typedValue: VARIANT,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(typedValue)));
    return E_NOTIMPL;
}

unsafe extern "system" fn domcomment_get_dataType(
    iface: *mut IXMLDOMComment,
    typename: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, typename);
    return return_null_var(typename);
}

unsafe extern "system" fn domcomment_put_dataType(
    iface: *mut IXMLDOMComment,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);

    TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));

    if p.is_null() {
        return E_INVALIDARG;
    }

    return E_FAIL;
}

unsafe extern "system" fn domcomment_get_xml(
    iface: *mut IXMLDOMComment,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    return node_get_xml(core::ptr::addr_of_mut!((*This).node), (FALSE) as BOOL, p);
}

unsafe extern "system" fn domcomment_transformNode(
    iface: *mut IXMLDOMComment,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    return node_transform_node(core::ptr::addr_of_mut!((*This).node), node, p);
}
unsafe extern "system" fn domcomment_selectNodes(
    mut iface: *mut IXMLDOMComment,
    mut p: BSTR,
    mut outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outList);
    return node_select_nodes(core::ptr::addr_of_mut!((*This).node), p, outList);
}

unsafe extern "system" fn domcomment_selectSingleNode(
    iface: *mut IXMLDOMComment,
    p: BSTR,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outNode);
    return node_select_singlenode(&raw mut (*This).node, p, outNode);
}

unsafe extern "system" fn domcomment_get_parsed(
    iface: *mut IXMLDOMComment,
    isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    *isParsed = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn domcomment_get_namespaceURI(
    iface: *mut IXMLDOMComment,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_namespaceURI(&raw mut (*This).node, p);
}

unsafe extern "system" fn domcomment_get_prefix(
    iface: *mut IXMLDOMComment,
    prefix: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, prefix);
    return return_null_bstr(prefix);
}
unsafe extern "system" fn domcomment_get_baseName(
    iface: *mut IXMLDOMComment,
    name: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, name);
    return return_null_bstr(name);
}

unsafe extern "system" fn domcomment_transformNodeToObject(
    iface: *mut IXMLDOMComment,
    domNode: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    let mut var1 = var1;
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_FIXME!("(%p)->(%p %s)\n", This, domNode, debugstr_variant(&raw mut var1));
    return E_NOTIMPL;
}
unsafe extern "system" fn domcomment_get_data(
    mut iface: *mut IXMLDOMComment,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    let mut hr: HRESULT = 0;
    let mut vRet: VARIANT = tagVARIANT {
        n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                vt: 0,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
            },
        },
    };
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    if p.is_null() {
        return E_INVALIDARG;
    }
    hr = IXMLDOMComment_get_nodeValue(iface, core::ptr::addr_of_mut!(vRet));
    if hr == S_OK {
        *p = V_BSTR!(core::ptr::addr_of_mut!(vRet));
    }
    return hr;
}

unsafe extern "system" fn domcomment_put_data(
    iface: *mut IXMLDOMComment,
    data: BSTR,
) -> HRESULT {
    let mut This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(data as *const WCHAR));
    return node_set_content(&raw mut (*This).node, data as LPCWSTR);
}

unsafe extern "system" fn domcomment_get_length(
    iface: *mut IXMLDOMComment,
    len: *mut LONG,
) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    let mut hr: HRESULT;
    let mut data: BSTR = core::ptr::null_mut();

    if len.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMComment_get_data(iface, core::ptr::addr_of_mut!(data));
    if hr == S_OK {
        *len = SysStringLen(data) as LONG;
        SysFreeString(data);
    }

    return hr;
}
unsafe extern "system" fn domcomment_substringData(iface: *mut IXMLDOMComment, offset: LONG, count: LONG, p: *mut BSTR) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut data: BSTR = core::ptr::null_mut();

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

    hr = IXMLDOMComment_get_data(iface, core::ptr::addr_of_mut!(data));
    if hr == S_OK {
        let mut len: LONG = SysStringLen(data) as LONG;

        if offset < len {
            if offset + count > len {
                *p = SysAllocString(data.offset(offset as isize));
            } else {
                *p = SysAllocStringLen(data.offset(offset as isize), count as u32);
            }
        } else {
            hr = S_FALSE;
        }

        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domcomment_appendData(iface: *mut IXMLDOMComment, p: BSTR) -> HRESULT {
    let This: *mut domcomment = impl_from_IXMLDOMComment(iface);
    let mut hr: HRESULT;
    let mut data: BSTR = core::ptr::null_mut();
    let mut p_len: LONG;

    /* Nothing to do if NULL or an Empty string passed in. */
    p_len = SysStringLen(p) as LONG;
    if p_len == 0 {
        return S_OK;
    }

    hr = IXMLDOMComment_get_data(iface, &mut data as *mut BSTR);
    if hr == S_OK {
        let len: LONG = SysStringLen(data) as LONG;
        let str: BSTR = SysAllocStringLen(core::ptr::null(), (p_len + len) as u32);

        memcpy(
            str as *mut core::ffi::c_void,
            data as *const core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        memcpy(
            str.offset(len as isize) as *mut core::ffi::c_void,
            p as *const core::ffi::c_void,
            (p_len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        *str.offset((len + p_len) as isize) = 0 as OLECHAR;

        hr = IXMLDOMComment_put_data(iface, str);

        SysFreeString(str);
        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domcomment_insertData(
    iface: *mut IXMLDOMComment,
    offset: LONG,
    p: BSTR,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut data: BSTR = core::ptr::null_mut();
    let mut p_len: LONG = 0;

    TRACE!(
        "%p, %ld, %s.\n",
        iface,
        offset,
        debugstr_w(p as *const WCHAR)
    );

    /* If have a NULL or empty string, don't do anything. */
    p_len = SysStringLen(p) as LONG;
    if p_len == 0 {
        return S_OK;
    }

    if offset < 0 {
        return E_INVALIDARG;
    }

    hr = IXMLDOMComment_get_data(iface, &mut data);
    if hr == S_OK {
        let len: LONG = SysStringLen(data) as LONG;
        let mut str: BSTR = core::ptr::null_mut();

        if len < offset {
            SysFreeString(data);
            return E_INVALIDARG;
        }

        str = SysAllocStringLen(core::ptr::null(), (len + p_len) as UINT);
        /* start part, supplied string and end part */
        memcpy(
            str as *mut core::ffi::c_void,
            data as *const core::ffi::c_void,
            (offset as usize) * core::mem::size_of::<WCHAR>(),
        );
        memcpy(
            str.offset(offset as isize) as *mut core::ffi::c_void,
            p as *const core::ffi::c_void,
            (p_len as usize) * core::mem::size_of::<WCHAR>(),
        );
        memcpy(
            str.offset((offset + p_len) as isize) as *mut core::ffi::c_void,
            data.offset(offset as isize) as *const core::ffi::c_void,
            ((len - offset) as usize) * core::mem::size_of::<WCHAR>(),
        );
        *str.offset((len + p_len) as isize) = 0 as OLECHAR;

        hr = IXMLDOMComment_put_data(iface, str);

        SysFreeString(str);
        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domcomment_deleteData(
    iface: *mut IXMLDOMComment,
    offset: LONG,
    count: LONG,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut len: LONG = -1;
    let mut str: BSTR = core::ptr::null_mut();

    hr = IXMLDOMComment_get_length(iface, core::ptr::addr_of_mut!(len));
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
            IXMLDOMComment_substringData(iface, count, len - count, core::ptr::addr_of_mut!(str));
        } else {
            IXMLDOMComment_substringData(
                iface,
                0,
                offset,
                core::ptr::addr_of_mut!(str),
            );
        }
        hr = IXMLDOMComment_put_data(iface, str);
    } else {
        /* cutting from the inside */
        let mut str_end: BSTR = core::ptr::null_mut();

        IXMLDOMComment_substringData(
            iface,
            0,
            offset,
            core::ptr::addr_of_mut!(str),
        );
        IXMLDOMComment_substringData(
            iface,
            offset + count,
            len - count,
            core::ptr::addr_of_mut!(str_end),
        );

        hr = IXMLDOMComment_put_data(iface, str);
        if hr == S_OK {
            hr = IXMLDOMComment_appendData(iface, str_end);
        }

        SysFreeString(str_end);
    }

    SysFreeString(str);

    return hr;
}

unsafe extern "system" fn domcomment_replaceData(
    iface: *mut IXMLDOMComment,
    offset: LONG,
    count: LONG,
    p: BSTR,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = IXMLDOMComment_deleteData(iface, offset, count);

    if hr == S_OK {
        hr = IXMLDOMComment_insertData(iface, offset, p);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_comment(comment: xmlNodePtr) -> *mut IUnknown {
    let This: *mut domcomment;

    This = malloc(core::mem::size_of::<domcomment>()) as *mut domcomment;
    if This.is_null() {
        return core::ptr::null_mut();
    }

    (*This).IXMLDOMComment_iface.lpVtbl = core::ptr::addr_of!(domcomment_vtbl) as *const IXMLDOMCommentVtbl;
    (*This).ref_ = 1;

    init_xmlnode(
        core::ptr::addr_of_mut!((*This).node),
        comment,
        core::ptr::addr_of_mut!((*This).IXMLDOMComment_iface) as *mut IXMLDOMNode,
        core::ptr::addr_of_mut!(domcomment_dispex),
    );

    return core::ptr::addr_of_mut!((*This).IXMLDOMComment_iface) as *mut IUnknown;
}

// COM vtable tables — generated from comment.c by vtbl_gen.py
/// comment.c:758 `static const IXMLDOMCommentVtbl domcomment_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static domcomment_vtbl: IXMLDOMCommentVtbl = IXMLDOMCommentVtbl {
    QueryInterface: Some(domcomment_QueryInterface),
    AddRef: Some(domcomment_AddRef),
    Release: Some(domcomment_Release),
    GetTypeInfoCount: Some(domcomment_GetTypeInfoCount),
    GetTypeInfo: Some(domcomment_GetTypeInfo),
    GetIDsOfNames: Some(domcomment_GetIDsOfNames),
    Invoke: Some(domcomment_Invoke),
    get_nodeName: Some(domcomment_get_nodeName),
    get_nodeValue: Some(domcomment_get_nodeValue),
    put_nodeValue: Some(domcomment_put_nodeValue),
    get_nodeType: Some(domcomment_get_nodeType),
    get_parentNode: Some(domcomment_get_parentNode),
    get_childNodes: Some(domcomment_get_childNodes),
    get_firstChild: Some(domcomment_get_firstChild),
    get_lastChild: Some(domcomment_get_lastChild),
    get_previousSibling: Some(domcomment_get_previousSibling),
    get_nextSibling: Some(domcomment_get_nextSibling),
    get_attributes: Some(domcomment_get_attributes),
    insertBefore: Some(domcomment_insertBefore),
    replaceChild: Some(domcomment_replaceChild),
    removeChild: Some(domcomment_removeChild),
    appendChild: Some(domcomment_appendChild),
    hasChildNodes: Some(domcomment_hasChildNodes),
    get_ownerDocument: Some(domcomment_get_ownerDocument),
    cloneNode: Some(domcomment_cloneNode),
    get_nodeTypeString: Some(domcomment_get_nodeTypeString),
    get_text: Some(domcomment_get_text),
    put_text: Some(domcomment_put_text),
    get_specified: Some(domcomment_get_specified),
    get_definition: Some(domcomment_get_definition),
    get_nodeTypedValue: Some(domcomment_get_nodeTypedValue),
    put_nodeTypedValue: Some(domcomment_put_nodeTypedValue),
    get_dataType: Some(domcomment_get_dataType),
    put_dataType: Some(domcomment_put_dataType),
    get_xml: Some(domcomment_get_xml),
    transformNode: Some(domcomment_transformNode),
    selectNodes: Some(domcomment_selectNodes),
    selectSingleNode: Some(domcomment_selectSingleNode),
    get_parsed: Some(domcomment_get_parsed),
    get_namespaceURI: Some(domcomment_get_namespaceURI),
    get_prefix: Some(domcomment_get_prefix),
    get_baseName: Some(domcomment_get_baseName),
    transformNodeToObject: Some(domcomment_transformNodeToObject),
    get_data: Some(domcomment_get_data),
    put_data: Some(domcomment_put_data),
    get_length: Some(domcomment_get_length),
    substringData: Some(domcomment_substringData),
    appendData: Some(domcomment_appendData),
    insertData: Some(domcomment_insertData),
    deleteData: Some(domcomment_deleteData),
    replaceData: Some(domcomment_replaceData),
};
