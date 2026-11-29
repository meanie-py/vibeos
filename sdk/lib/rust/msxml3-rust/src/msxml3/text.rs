use crate::msxml3::node::destroy_xmlnode;
use crate::msxml3::node::init_xmlnode;
use crate::msxml3::node::node_append_child;
use crate::msxml3::node::node_clone;
use crate::msxml3::node::node_get_child_nodes;
use crate::msxml3::node::node_get_content;
use crate::msxml3::node::node_get_namespaceURI;
use crate::msxml3::node::node_get_next_sibling;
use crate::msxml3::node::node_get_owner_doc;
use crate::msxml3::node::node_get_parent;
use crate::msxml3::node::node_get_previous_sibling;
use crate::msxml3::node::node_get_text;
use crate::msxml3::node::node_get_xml;
use crate::msxml3::node::node_insert_before;
use crate::msxml3::node::node_put_text;
use crate::msxml3::node::node_put_value;
use crate::msxml3::node::node_query_interface;
use crate::msxml3::node::node_remove_child;
use crate::msxml3::node::node_replace_child;
use crate::msxml3::node::node_select_nodes;
use crate::msxml3::node::node_select_singlenode;
use crate::msxml3::node::node_set_content;
use crate::msxml3::node::node_transform_node;
use crate::prelude::*;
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

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug channel is provided by the crate's DPRINT macros.

#[repr(C)]
pub struct domtext {
    pub node: xmlnode,
    pub IXMLDOMText_iface: IXMLDOMText,
    pub ref_: LONG,
}

unsafe extern "C" fn impl_from_IXMLDOMText(iface: *mut IXMLDOMText) -> *mut domtext {
    return (iface as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(domtext, IXMLDOMText_iface) as ULONG_PTR)
        as *mut domtext;
}

unsafe extern "C" fn domtext_reset_noenc(This: *mut domtext) {
    (*(*This).node.node).name = core::ptr::null_mut();
}

unsafe extern "system" fn domtext_QueryInterface(
    iface: *mut IXMLDOMText,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMText)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMCharacterData)) != false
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
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMText_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn domtext_AddRef(iface: *mut IXMLDOMText) -> ULONG {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    let mut ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));
    let ref_: ULONG = ref_ as ULONG;
    return ref_;
}

unsafe extern "system" fn domtext_Release(iface: *mut IXMLDOMText) -> ULONG {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_0 == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*This).node));
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn domtext_GetTypeInfoCount(
    iface: *mut IXMLDOMText,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn domtext_GetTypeInfo(
    iface: *mut IXMLDOMText,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn domtext_GetIDsOfNames(
    iface: *mut IXMLDOMText,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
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
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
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

unsafe extern "system" fn domtext_get_nodeName(
    iface: *mut IXMLDOMText,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);

    static textW: [WCHAR; 6] = [0x0023u16, 0x0074, 0x0065, 0x0078, 0x0074, 0x0000];

    return return_bstr(textW.as_ptr(), p);
}

unsafe extern "system" fn domtext_get_nodeValue(
    iface: *mut IXMLDOMText,
    value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, value);
    return node_get_content(core::ptr::addr_of_mut!((*This).node), value);
}

unsafe extern "system" fn domtext_put_nodeValue(
    iface: *mut IXMLDOMText,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(value)));
    domtext_reset_noenc(This);
    return node_put_value(core::ptr::addr_of_mut!((*This).node), core::ptr::addr_of_mut!(value));
}

unsafe extern "system" fn domtext_get_nodeType(
    iface: *mut IXMLDOMText,
    domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);

    *domNodeType = NODE_TEXT;
    return S_OK;
}

unsafe extern "system" fn domtext_get_parentNode(
    iface: *mut IXMLDOMText,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, parent);
    return node_get_parent(core::ptr::addr_of_mut!((*This).node), parent);
}

unsafe extern "system" fn domtext_get_childNodes(
    iface: *mut IXMLDOMText,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), outList);
}

unsafe extern "system" fn domtext_get_firstChild(
    iface: *mut IXMLDOMText,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch = __wine_dbch___default;
        let __dbcl = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/msxml3/text.c\0".as_ptr() as *const i8,
            b"domtext_get_firstChild\0".as_ptr() as *const i8,
            229i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            domNode,
        );
    }
    return return_null_node(domNode);
}

unsafe extern "system" fn domtext_get_lastChild(
    iface: *mut IXMLDOMText,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return return_null_node(domNode);
}
unsafe extern "system" fn domtext_get_previousSibling(
    iface: *mut IXMLDOMText,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);

    return node_get_previous_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domtext_get_nextSibling(
    iface: *mut IXMLDOMText,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_next_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "system" fn domtext_get_attributes(
    iface: *mut IXMLDOMText,
    attributeMap: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, attributeMap);
    return return_null_ptr(attributeMap as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn domtext_insertBefore(
    iface: *mut IXMLDOMText,
    newNode: *mut IXMLDOMNode,
    refChild: VARIANT,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut refChild = refChild;
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_FIXME!("(%p)->(%p %s %p) needs test\n", This, newNode, debugstr_variant(core::ptr::addr_of_mut!(refChild)), outOldNode);
    return node_insert_before(
        core::ptr::addr_of_mut!((*This).node),
        newNode,
        core::ptr::addr_of_mut!(refChild),
        outOldNode,
    );
}

unsafe extern "system" fn domtext_replaceChild(
    iface: *mut IXMLDOMText,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_FIXME!("(%p)->(%p %p %p) needs test\n", This, newNode, oldNode, outOldNode);
    return node_replace_child(core::ptr::addr_of_mut!((*This).node), newNode, oldNode, outOldNode);
}

unsafe extern "system" fn domtext_removeChild(
    iface: *mut IXMLDOMText,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, oldChild);
    return node_remove_child(core::ptr::addr_of_mut!((*This).node), child, oldChild);
}

unsafe extern "system" fn domtext_appendChild(
    iface: *mut IXMLDOMText,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, outChild);
    return node_append_child(core::ptr::addr_of_mut!((*This).node), child, outChild);
}

unsafe extern "system" fn domtext_hasChildNodes(
    iface: *mut IXMLDOMText,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    return return_var_false(ret);
}

unsafe extern "system" fn domtext_get_ownerDocument(
    iface: *mut IXMLDOMText,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, doc);
    return node_get_owner_doc(core::ptr::addr_of_mut!((*This).node), doc);
}
unsafe extern "system" fn domtext_cloneNode(
    iface: *mut IXMLDOMText,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%d %p)\n", This, deep as i32, outNode);
    return node_clone(core::ptr::addr_of_mut!((*This).node), deep, outNode);
}

unsafe extern "system" fn domtext_get_nodeTypeString(
    iface: *mut IXMLDOMText,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    static textW: [u16; 5] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x0000];

    return return_bstr(textW.as_ptr(), p);
}

unsafe extern "system" fn domtext_get_text(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    return node_get_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domtext_put_text(iface: *mut IXMLDOMText, p: BSTR) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    domtext_reset_noenc(This);
    return node_put_text(core::ptr::addr_of_mut!((*This).node), p);
}
unsafe extern "system" fn domtext_get_specified(
    iface: *mut IXMLDOMText,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domtext_get_definition(
    iface: *mut IXMLDOMText,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    let _ = (This, definitionNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn domtext_get_nodeTypedValue(
    iface: *mut IXMLDOMText,
    var1: *mut VARIANT,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    let mut parent: *mut IXMLDOMNode = ::core::ptr::null_mut::<IXMLDOMNode>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, var1);
    if var1.is_null() {
        return E_INVALIDARG;
    }
    hr = IXMLDOMText_get_parentNode(iface, &raw mut parent);
    if hr == S_OK {
        hr = IXMLDOMNode_get_nodeTypedValue(parent, var1);
        IXMLDOMNode_Release(parent);
    } else {
        (*var1).n1.n2.vt = VT_NULL as VARTYPE;
        (*var1).n1.n2.n3.bstrVal = ::core::ptr::null_mut::<OLECHAR>();
        hr = S_FALSE;
    }
    return hr;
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
        *V_BSTR!(dtName) = core::ptr::null_mut();
        hr = S_FALSE;
    }
    return hr;
}

unsafe extern "system" fn domtext_put_dataType(
    mut iface: *mut IXMLDOMText,
    mut dtName: BSTR,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    let mut parent: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, dtName);
    if dtName.is_null() {
        return E_INVALIDARG;
    }
    hr = IXMLDOMText_get_parentNode(iface, core::ptr::addr_of_mut!(parent));
    if hr == S_OK {
        hr = IXMLDOMNode_put_dataType(parent, dtName);
        IXMLDOMNode_Release(parent);
    } else {
        hr = S_FALSE;
    }
    return hr;
}

unsafe extern "system" fn domtext_get_xml(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_xml(core::ptr::addr_of_mut!((*This).node), (TRUE) as BOOL, p);
}

unsafe extern "system" fn domtext_transformNode(
    iface: *mut IXMLDOMText,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, node, p);
    return node_transform_node(core::ptr::addr_of_mut!((*This).node), node, p);
}

unsafe extern "system" fn domtext_selectNodes(
    iface: *mut IXMLDOMText,
    p: BSTR,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outList);
    return node_select_nodes(core::ptr::addr_of_mut!((*This).node), p, outList);
}

unsafe extern "system" fn domtext_selectSingleNode(
    iface: *mut IXMLDOMText,
    p: BSTR,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    return node_select_singlenode(core::ptr::addr_of_mut!((*This).node), p, outNode);
}

unsafe extern "system" fn domtext_get_parsed(
    iface: *mut IXMLDOMText,
    isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    FIXME!("(%p)->(%p) stub!\n", This, isParsed);
    *isParsed = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn domtext_get_namespaceURI(
    iface: *mut IXMLDOMText,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return node_get_namespaceURI(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn domtext_get_prefix(
    iface: *mut IXMLDOMText,
    prefix: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, prefix);
    return return_null_bstr(prefix);
}
unsafe extern "system" fn domtext_get_baseName(
    iface: *mut IXMLDOMText,
    name: *mut BSTR,
) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, name);
    return return_null_bstr(name);
}

unsafe extern "system" fn domtext_transformNodeToObject(
    iface: *mut IXMLDOMText,
    domNode: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    let mut var1 = var1;
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    WINE_FIXME!("(%p)->(%p %s)\n", This, domNode, debugstr_variant(&raw mut var1));
    return E_NOTIMPL;
}

unsafe extern "system" fn domtext_get_data(iface: *mut IXMLDOMText, p: *mut BSTR) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = bstr_from_xmlChar((*(*This).node.node).content);
    return S_OK;
}

unsafe extern "system" fn domtext_put_data(iface: *mut IXMLDOMText, data: BSTR) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    let mut normalized_data: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut i: usize = 0;
    let mut j: usize = 0;

    if !data.is_null() {
        /* normalize line endings */
        normalized_data = SysAllocStringLen(core::ptr::null(), SysStringLen(data));
        if normalized_data.is_null() {
            return E_OUTOFMEMORY;
        }
        i = 0 as usize;
        j = 0 as usize;
        while *data.add(i) != 0 {
            if *data.add(i) == '\r' as u16 {
                if *data.add(i.wrapping_add(1 as usize)) == '\n' as u16 {
                    i = i.wrapping_add(1);
                }
                *normalized_data.add(j) = '\n' as u16;
                j = j.wrapping_add(1);
            } else {
                *normalized_data.add(j) = *data.add(i);
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        *normalized_data.add(j) = 0 as u16;
    }

    domtext_reset_noenc(This);
    hr = node_set_content(core::ptr::addr_of_mut!((*This).node), normalized_data as LPCWSTR);

    SysFreeString(normalized_data);
    return hr;
}

unsafe extern "system" fn domtext_get_length(
    iface: *mut IXMLDOMText,
    len: *mut LONG,
) -> HRESULT {
    let This: *mut domtext = impl_from_IXMLDOMText(iface);
    let mut hr: HRESULT;
    let mut data: BSTR = core::ptr::null_mut();

    if len.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMText_get_data(iface, core::ptr::addr_of_mut!(data));
    if hr == S_OK {
        *len = SysStringLen(data) as LONG;
        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domtext_substringData(
    iface: *mut IXMLDOMText,
    offset: LONG,
    count: LONG,
    p: *mut BSTR,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut data: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    WINE_TRACE!("%p, %ld, %ld, %p.\n", iface, offset, count, p);

    if p.is_null() {
        return E_INVALIDARG;
    }

    *p = ::core::ptr::null_mut::<OLECHAR>();
    if offset < 0 || count < 0 {
        return E_INVALIDARG;
    }

    if count == 0 {
        return S_FALSE;
    }

    hr = IXMLDOMText_get_data(iface, core::ptr::addr_of_mut!(data));
    if hr == S_OK {
        let mut len: LONG = SysStringLen(data) as LONG;

        if offset < len {
            if offset + count > len {
                *p = SysAllocString(data.offset(offset as isize) as *mut OLECHAR);
            } else {
                *p = SysAllocStringLen(
                    data.offset(offset as isize) as *mut OLECHAR,
                    count as UINT,
                );
            }
        } else {
            hr = S_FALSE;
        }

        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domtext_appendData(iface: *mut IXMLDOMText, p: BSTR) -> HRESULT {
    let mut This: *mut domtext = impl_from_IXMLDOMText(iface);
    let mut hr: HRESULT = 0;
    let mut data: BSTR = core::ptr::null_mut();
    let mut p_len: LONG = 0;

    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));

    /* Nothing to do if NULL or an Empty string passed in. */
    p_len = SysStringLen(p) as LONG;
    if p_len == 0 {
        return S_OK;
    }

    hr = IXMLDOMText_get_data(iface, core::ptr::addr_of_mut!(data));
    if hr == S_OK {
        let len: LONG = SysStringLen(data) as LONG;
        let mut str: BSTR =
            SysAllocStringLen(core::ptr::null_mut(), (p_len + len) as UINT);

        memcpy(
            str as *mut core::ffi::c_void,
            data as *const core::ffi::c_void,
            (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        memcpy(
            str.offset(len as isize) as *mut OLECHAR as *mut core::ffi::c_void,
            p as *const core::ffi::c_void,
            (p_len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
        *str.offset((len + p_len) as isize) = 0 as OLECHAR;

        hr = IXMLDOMText_put_data(iface, str);

        SysFreeString(str);
        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domtext_insertData(
    iface: *mut IXMLDOMText,
    offset: LONG,
    p: BSTR,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut data: BSTR;
    let mut p_len: LONG;

    /* If have a NULL or empty string, don't do anything. */
    p_len = (SysStringLen(p)) as i32;
    if p_len == 0 {
        return S_OK;
    }

    if offset < 0 {
        return E_INVALIDARG;
    }

    data = core::ptr::null_mut();
    hr = IXMLDOMText_get_data(iface, core::ptr::addr_of_mut!(data));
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

        hr = IXMLDOMText_put_data(iface, str);

        SysFreeString(str);
        SysFreeString(data);
    }

    return hr;
}

unsafe extern "system" fn domtext_deleteData(
    iface: *mut IXMLDOMText,
    offset: LONG,
    count: LONG,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut len: LONG = -(1 as LONG);
    let mut str: BSTR = core::ptr::null_mut();

    hr = IXMLDOMText_get_length(iface, core::ptr::addr_of_mut!(len));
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
            IXMLDOMText_substringData(iface, count, len - count, core::ptr::addr_of_mut!(str));
        } else {
            IXMLDOMText_substringData(
                iface,
                0,
                offset,
                core::ptr::addr_of_mut!(str),
            );
        }
        hr = IXMLDOMText_put_data(iface, str);
    } else {
        /* cutting from the inside */
        let mut str_end: BSTR = core::ptr::null_mut();

        IXMLDOMText_substringData(
            iface,
            0,
            offset,
            core::ptr::addr_of_mut!(str),
        );
        IXMLDOMText_substringData(
            iface,
            offset + count,
            len - count,
            core::ptr::addr_of_mut!(str_end),
        );

        hr = IXMLDOMText_put_data(iface, str);
        if hr == S_OK {
            hr = IXMLDOMText_appendData(iface, str_end);
        }

        SysFreeString(str_end);
    }

    SysFreeString(str);

    return hr;
}

unsafe extern "system" fn domtext_replaceData(
    iface: *mut IXMLDOMText,
    offset: LONG,
    count: LONG,
    p: BSTR,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = IXMLDOMText_deleteData(iface, offset, count);

    if hr == S_OK {
        hr = IXMLDOMText_insertData(iface, offset, p);
    }

    return hr;
}

unsafe extern "system" fn domtext_splitText(
    iface: *mut IXMLDOMText,
    offset: LONG,
    txtNode: *mut *mut IXMLDOMText,
) -> HRESULT {
    let mut length: LONG = 0;

    if txtNode.is_null() || offset < 0 {
        return E_INVALIDARG;
    }

    *txtNode = core::ptr::null_mut();

    IXMLDOMText_get_length(iface, core::ptr::addr_of_mut!(length));

    if offset > length {
        return E_INVALIDARG;
    }
    if offset == length {
        return S_FALSE;
    }

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_text(text: xmlNodePtr) -> *mut IUnknown {
    let mut This: *mut domtext = core::ptr::null_mut::<domtext>();
    This = malloc(core::mem::size_of::<domtext>() as usize) as *mut domtext;
    if This.is_null() {
        return core::ptr::null_mut::<IUnknown>();
    }
    (*This).IXMLDOMText_iface.lpVtbl = core::ptr::addr_of!(domtext_vtbl) as *const IXMLDOMTextVtbl;
    (*This).ref_ = 1 as LONG;

    init_xmlnode(
        core::ptr::addr_of_mut!((*This).node),
        text,
        core::ptr::addr_of_mut!((*This).IXMLDOMText_iface) as *mut IXMLDOMNode,
        core::ptr::addr_of_mut!(domtext_dispex),
    );

    return core::ptr::addr_of_mut!((*This).IXMLDOMText_iface) as *mut IUnknown;
}

// COM vtable tables — generated from text.c by vtbl_gen.py
/// text.c:872 `static const IXMLDOMTextVtbl domtext_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
