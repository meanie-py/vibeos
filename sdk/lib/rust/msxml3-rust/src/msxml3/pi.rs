use crate::msxml3::node::create_node;
use crate::msxml3::nodemap::create_nodemap;
use crate::msxml3::node::destroy_xmlnode;
use crate::msxml3::node::get_node_obj;
use crate::msxml3::node::init_xmlnode;
use crate::msxml3::node::node_append_child;
use crate::msxml3::node::node_clone;
use crate::msxml3::node::node_create_supporterrorinfo;
use crate::msxml3::node::node_get_base_name;
use crate::msxml3::node::node_get_child_nodes;
use crate::msxml3::node::node_get_content;
use crate::msxml3::node::node_get_namespaceURI;
use crate::msxml3::node::node_get_next_sibling;
use crate::msxml3::node::node_get_nodeName;
use crate::msxml3::node::node_get_owner_doc;
use crate::msxml3::node::node_get_parent;
use crate::msxml3::node::node_get_previous_sibling;
use crate::msxml3::node::node_get_text;
use crate::msxml3::node::node_get_xml;
use crate::msxml3::node::node_has_childnodes;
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
static mut dompi_se_tids: [tid_t; 3] =
    [IXMLDOMNode_tid, IXMLDOMProcessingInstruction_tid, NULL_tid];

static mut dom_pi_attr_map: nodemap_funcs = unsafe {
    nodemap_funcs {
        get_named_item: Some(
            dom_pi_get_named_item
                as unsafe extern "C" fn(xmlNodePtr, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        set_named_item: Some(
            dom_pi_set_named_item
                as unsafe extern "C" fn(
                    xmlNodePtr,
                    *mut IXMLDOMNode,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_named_item: Some(
            dom_pi_remove_named_item
                as unsafe extern "C" fn(xmlNodePtr, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_item: Some(
            dom_pi_get_item
                as unsafe extern "C" fn(xmlNodePtr, LONG, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_length: Some(
            dom_pi_get_length as unsafe extern "C" fn(xmlNodePtr, *mut LONG) -> HRESULT,
        ),
        get_qualified_item: Some(
            dom_pi_get_qualified_item
                as unsafe extern "C" fn(xmlNodePtr, BSTR, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        remove_qualified_item: Some(
            dom_pi_remove_qualified_item
                as unsafe extern "C" fn(xmlNodePtr, BSTR, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        next_node: Some(
            dom_pi_next_node
                as unsafe extern "C" fn(xmlNodePtr, *mut LONG, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
    }
};

static mut dompi_iface_tids: [tid_t; 2] = [IXMLDOMProcessingInstruction_tid, NULL_tid];

static mut dompi_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IXMLDOMProcessingInstruction_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const dompi_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct dom_pi {
    pub node: xmlnode,
    pub IXMLDOMProcessingInstruction_iface: IXMLDOMProcessingInstruction,
    pub ref_: LONG,
}

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug channel object for this file.
// Approximated as the channel name bytes; the ERR!/WARN!/DPRINT1! macros supply the logging.
unsafe extern "C" fn impl_from_IXMLDOMProcessingInstruction(
    mut iface: *mut IXMLDOMProcessingInstruction,
) -> *mut dom_pi {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(dom_pi, IXMLDOMProcessingInstruction_iface),
    ) as *mut dom_pi;
}

unsafe extern "system" fn dom_pi_QueryInterface(
    iface: *mut IXMLDOMProcessingInstruction,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    if IsEqualGUID!(riid, &raw const IID_IXMLDOMProcessingInstruction) != false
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
        return node_create_supporterrorinfo(&raw const dompi_se_tids as *const tid_t, ppvObject);
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppvObject as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn dom_pi_AddRef(mut iface: *mut IXMLDOMProcessingInstruction) -> ULONG {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}
unsafe extern "system" fn dom_pi_Release(iface: *mut IXMLDOMProcessingInstruction) -> ULONG {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    if ref_0 == 0 {
        destroy_xmlnode(core::ptr::addr_of_mut!((*This).node));
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn dom_pi_GetTypeInfoCount(
    iface: *mut IXMLDOMProcessingInstruction,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn dom_pi_GetTypeInfo(
    iface: *mut IXMLDOMProcessingInstruction,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn dom_pi_GetIDsOfNames(
    iface: *mut IXMLDOMProcessingInstruction,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).node.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn dom_pi_Invoke(
    iface: *mut IXMLDOMProcessingInstruction,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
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
unsafe extern "system" fn dom_pi_get_nodeName(
    iface: *mut IXMLDOMProcessingInstruction,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_nodeName(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn dom_pi_get_nodeValue(
    iface: *mut IXMLDOMProcessingInstruction,
    value: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    TRACE!("(%p)->(%p)\n", This, value);

    return node_get_content(core::ptr::addr_of_mut!((*This).node), value);
}

unsafe extern "system" fn dom_pi_put_nodeValue(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut value: VARIANT,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    let mut target: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_variant(&raw mut value));
    /* Cannot set data to a PI node whose target is 'xml' */
    hr = IXMLDOMProcessingInstruction_get_nodeName(iface, &raw mut target);
    if hr == S_OK {
        static mut xmlW: [WCHAR; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];
        if wcscmp(
            target as *const WCHAR,
            core::ptr::addr_of!(xmlW) as *const WCHAR,
        ) == 0
        {
            SysFreeString(target);
            return E_FAIL;
        }

        SysFreeString(target);
    }

    return node_put_value(&raw mut (*This).node, &raw mut value);
}

unsafe extern "system" fn dom_pi_get_nodeType(
    iface: *mut IXMLDOMProcessingInstruction,
    domNodeType: *mut DOMNodeType,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    *domNodeType = NODE_PROCESSING_INSTRUCTION;
    return S_OK;
}
unsafe extern "system" fn dom_pi_get_parentNode(
    iface: *mut IXMLDOMProcessingInstruction,
    parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_parent(core::ptr::addr_of_mut!((*This).node), parent);
}

unsafe extern "system" fn dom_pi_get_childNodes(
    iface: *mut IXMLDOMProcessingInstruction,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_child_nodes(core::ptr::addr_of_mut!((*This).node), outList);
}

unsafe extern "system" fn dom_pi_get_firstChild(
    iface: *mut IXMLDOMProcessingInstruction,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return return_null_node(domNode);
}

unsafe extern "system" fn dom_pi_get_lastChild(
    iface: *mut IXMLDOMProcessingInstruction,
    domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return return_null_node(domNode);
}

unsafe extern "system" fn dom_pi_get_previousSibling(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_previous_sibling(&raw mut (*This).node, domNode);
}
unsafe extern "system" fn dom_pi_get_nextSibling(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut domNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, domNode);
    return node_get_next_sibling(core::ptr::addr_of_mut!((*This).node), domNode);
}

unsafe extern "C" fn xml_get_value(mut p: *mut *mut xmlChar, mut value: *mut *mut xmlChar) -> HRESULT {
    let mut v: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut q: xmlChar = 0;
    let mut len: ::core::ffi::c_int = 0;
    while isspace(**p as ::core::ffi::c_int) != 0 {
        *p = (*p).offset(1 as isize);
    }
    if **p as ::core::ffi::c_int != '=' as i32 {
        return (XML_E_MISSINGEQUALS) as HRESULT;
    }
    *p = (*p).offset(1 as isize);
    while isspace(**p as ::core::ffi::c_int) != 0 {
        *p = (*p).offset(1 as isize);
    }
    if **p as ::core::ffi::c_int != '"' as i32 && **p as ::core::ffi::c_int != '\'' as i32 {
        return (XML_E_MISSINGQUOTE) as HRESULT;
    }
    q = **p;
    *p = (*p).offset(1 as isize);
    v = *p;
    while **p as ::core::ffi::c_int != 0 && **p as ::core::ffi::c_int != q as ::core::ffi::c_int {
        *p = (*p).offset(1 as isize);
    }
    if **p == 0 {
        return (XML_E_BADCHARINSTRING) as HRESULT;
    }
    len = (*p).offset_from(v) as ::core::ffi::c_int;
    if len == 0 {
        return (XML_E_MISSINGNAME) as HRESULT;
    }
    *p = (*p).offset(1 as isize);
    *value = malloc((len + 1) as size_t) as *mut xmlChar;
    if (*value).is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        *value as *mut ::core::ffi::c_void,
        v as *const ::core::ffi::c_void,
        len as size_t,
    );
    *(*value).offset(len as isize) = 0 as xmlChar;
    return S_OK;
}

unsafe extern "C" fn set_prop(node: xmlNodePtr, attr: xmlAttrPtr) {
    let mut prop: xmlAttrPtr;

    if (*node).properties.is_null() {
        (*node).properties = attr;
        return;
    }

    prop = (*node).properties;
    while !(*prop).next.is_null() {
        prop = (*prop).next;
    }

    (*prop).next = attr;
}

unsafe extern "C" fn parse_xml_decl(node: xmlNodePtr) -> HRESULT {
    let mut version: *mut xmlChar = core::ptr::null_mut();
    let mut encoding: *mut xmlChar = core::ptr::null_mut();
    let mut standalone: *mut xmlChar = core::ptr::null_mut();
    let mut p: *mut xmlChar = core::ptr::null_mut();
    let mut attr: xmlAttrPtr = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    if (*node).content.is_null() {
        return S_OK;
    }

    version = core::ptr::null_mut();
    encoding = core::ptr::null_mut();
    standalone = core::ptr::null_mut();

    p = (*node).content;

    'fail: {
        while *p != 0 {
            while isspace(*p as i32) != 0 {
                p = p.offset(1);
            }
            if *p == 0 {
                break;
            }

            if strncmp(
                p as *const i8,
                b"version\0".as_ptr() as *const i8,
                7 as usize,
            ) == 0
            {
                p = p.offset(7 as isize);
                hr = xml_get_value(
                    core::ptr::addr_of_mut!(p),
                    core::ptr::addr_of_mut!(version),
                );
                if hr != S_OK {
                    break 'fail;
                }
            } else if strncmp(
                p as *const i8,
                b"encoding\0".as_ptr() as *const i8,
                8 as usize,
            ) == 0
            {
                p = p.offset(8 as isize);
                hr = xml_get_value(
                    core::ptr::addr_of_mut!(p),
                    core::ptr::addr_of_mut!(encoding),
                );
                if hr != S_OK {
                    break 'fail;
                }
            } else if strncmp(
                p as *const i8,
                b"standalone\0".as_ptr() as *const i8,
                10 as usize,
            ) == 0
            {
                p = p.offset(10 as isize);
                hr = xml_get_value(
                    core::ptr::addr_of_mut!(p),
                    core::ptr::addr_of_mut!(standalone),
                );
                if hr != S_OK {
                    break 'fail;
                }
            } else {
                WARN!("unexpected XML attribute %s\n", debugstr_a(p as *const i8));
                hr = (XML_E_UNEXPECTED_ATTRIBUTE) as i32;
                break 'fail;
            }
        }

        /* xmlSetProp/xmlSetNsProp accept only nodes of type XML_ELEMENT_NODE,
         * so we have to create and assign attributes to a node by hand.
         */

        if !version.is_null() {
            attr = xmlSetNsProp(
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                b"version\0".as_ptr() as *const xmlChar,
                version,
            );
            if !attr.is_null() {
                (*attr).doc = (*node).doc;
                set_prop(node, attr);
            } else {
                hr = E_OUTOFMEMORY;
            }
        }
        if !encoding.is_null() {
            attr = xmlSetNsProp(
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                b"encoding\0".as_ptr() as *const xmlChar,
                encoding,
            );
            if !attr.is_null() {
                (*attr).doc = (*node).doc;
                set_prop(node, attr);
            } else {
                hr = E_OUTOFMEMORY;
            }
        }
        if !standalone.is_null() {
            attr = xmlSetNsProp(
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                b"standalone\0".as_ptr() as *const xmlChar,
                standalone,
            );
            if !attr.is_null() {
                (*attr).doc = (*node).doc;
                set_prop(node, attr);
            } else {
                hr = E_OUTOFMEMORY;
            }
        }
    }

    // fail:
    if hr != S_OK {
        xmlFreePropList((*node).properties as xmlAttrPtr);
        (*node).properties = core::ptr::null_mut();
    }

    free(version as *mut core::ffi::c_void);
    free(encoding as *mut core::ffi::c_void);
    free(standalone as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn dom_pi_get_attributes(
    iface: *mut IXMLDOMProcessingInstruction,
    map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    static xmlW: [WCHAR; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];
    let mut hr: HRESULT;
    let mut name: BSTR = core::mem::zeroed();

    if map.is_null() {
        return E_INVALIDARG;
    }

    *map = core::ptr::null_mut();

    hr = node_get_nodeName(core::ptr::addr_of_mut!((*This).node), core::ptr::addr_of_mut!(name));
    if hr != S_OK {
        return hr;
    }

    if wcscmp(name as *const WCHAR, core::ptr::addr_of!(xmlW) as *const WCHAR) == 0 {
        *map = create_nodemap((*This).node.node, core::ptr::addr_of!(dom_pi_attr_map));
    }

    SysFreeString(name);

    return if !(*map).is_null() {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn dom_pi_insertBefore(
    iface: *mut IXMLDOMProcessingInstruction,
    newNode: *mut IXMLDOMNode,
    mut refChild: VARIANT,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_FIXME!("(%p)->(%p %s %p) needs test\n", This, newNode, debugstr_variant(core::ptr::addr_of_mut!(refChild)), outOldNode);
    return node_insert_before(
        core::ptr::addr_of_mut!((*This).node),
        newNode,
        core::ptr::addr_of_mut!(refChild),
        outOldNode,
    );
}

unsafe extern "system" fn dom_pi_replaceChild(
    iface: *mut IXMLDOMProcessingInstruction,
    newNode: *mut IXMLDOMNode,
    oldNode: *mut IXMLDOMNode,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_FIXME!("(%p)->(%p %p %p) needs test\n", This, newNode, oldNode, outOldNode);
    return node_replace_child(core::ptr::addr_of_mut!((*This).node), newNode, oldNode, outOldNode);
}

unsafe extern "system" fn dom_pi_removeChild(
    iface: *mut IXMLDOMProcessingInstruction,
    child: *mut IXMLDOMNode,
    oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, child, oldChild);
    return node_remove_child(core::ptr::addr_of_mut!((*This).node), child, oldChild);
}

unsafe extern "system" fn dom_pi_appendChild(
    iface: *mut IXMLDOMProcessingInstruction,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    TRACE!("(%p)->(%p %p)\n", This, child, outChild);
    return node_append_child(core::ptr::addr_of_mut!((*This).node), child, outChild);
}

unsafe extern "system" fn dom_pi_hasChildNodes(
    iface: *mut IXMLDOMProcessingInstruction,
    ret: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ret);
    return node_has_childnodes(core::ptr::addr_of_mut!((*This).node), ret);
}

unsafe extern "system" fn dom_pi_get_ownerDocument(
    iface: *mut IXMLDOMProcessingInstruction,
    doc: *mut *mut IXMLDOMDocument,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, doc);
    return node_get_owner_doc(core::ptr::addr_of_mut!((*This).node), doc);
}

unsafe extern "system" fn dom_pi_cloneNode(
    iface: *mut IXMLDOMProcessingInstruction,
    deep: VARIANT_BOOL,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%d %p)\n", This, deep as i32, outNode);
    return node_clone(core::ptr::addr_of_mut!((*This).node), deep, outNode);
}
unsafe extern "system" fn dom_pi_get_nodeTypeString(
    iface: *mut IXMLDOMProcessingInstruction,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    static processinginstructionW: [WCHAR; 22] = [
    0x0070u16, 0x0072, 0x006F, 0x0063, 0x0065, 0x0073, 0x0073, 0x0069, 0x006E, 0x0067,
    0x0069, 0x006E, 0x0073, 0x0074, 0x0072, 0x0075, 0x0063, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return return_bstr(
        core::ptr::addr_of!(processinginstructionW) as *const WCHAR,
        p,
    );
}

unsafe extern "system" fn dom_pi_get_text(
    iface: *mut IXMLDOMProcessingInstruction,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_get_text(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn dom_pi_put_text(
    iface: *mut IXMLDOMProcessingInstruction,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));
    return node_put_text(&raw mut (*This).node, p);
}

unsafe extern "system" fn dom_pi_get_specified(
    iface: *mut IXMLDOMProcessingInstruction,
    isSpecified: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isSpecified);
    *isSpecified = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn dom_pi_get_definition(
    iface: *mut IXMLDOMProcessingInstruction,
    definitionNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, definitionNode);
    return E_NOTIMPL;
}

unsafe extern "system" fn dom_pi_get_nodeTypedValue(
    iface: *mut IXMLDOMProcessingInstruction,
    v: *mut VARIANT,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_get_content(core::ptr::addr_of_mut!((*This).node), v);
}
unsafe extern "system" fn dom_pi_put_nodeTypedValue(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut typedValue: VARIANT,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(&raw mut typedValue));
    return E_NOTIMPL;
}

unsafe extern "system" fn dom_pi_get_dataType(
    iface: *mut IXMLDOMProcessingInstruction,
    typename: *mut VARIANT,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    TRACE!("(%p)->(%p)\n", This, typename);
    return return_null_var(typename);
}

unsafe extern "system" fn dom_pi_put_dataType(
    iface: *mut IXMLDOMProcessingInstruction,
    p: BSTR,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_w(p as *const WCHAR));

    if p.is_null() {
        return E_INVALIDARG;
    }

    return E_FAIL;
}

unsafe extern "system" fn dom_pi_get_xml(
    iface: *mut IXMLDOMProcessingInstruction,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    return node_get_xml(&raw mut (*This).node, (FALSE) as BOOL, p);
}

unsafe extern "system" fn dom_pi_transformNode(
    iface: *mut IXMLDOMProcessingInstruction,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_transform_node(core::ptr::addr_of_mut!((*This).node), node, p);
}

unsafe extern "system" fn dom_pi_selectNodes(
    iface: *mut IXMLDOMProcessingInstruction,
    p: BSTR,
    outList: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outList);
    return node_select_nodes(core::ptr::addr_of_mut!((*This).node), p, outList);
}
unsafe extern "system" fn dom_pi_selectSingleNode(
    iface: *mut IXMLDOMProcessingInstruction,
    p: BSTR,
    outNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(p as *const WCHAR), outNode);
    return node_select_singlenode(core::ptr::addr_of_mut!((*This).node), p, outNode);
}
unsafe extern "system" fn dom_pi_get_parsed(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut isParsed: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_FIXME!("(%p)->(%p) stub!\n", This, isParsed);
    *isParsed = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn dom_pi_get_namespaceURI(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_get_namespaceURI(&raw mut (*This).node, p);
}

unsafe extern "system" fn dom_pi_get_prefix(
    iface: *mut IXMLDOMProcessingInstruction,
    prefix: *mut BSTR,
) -> HRESULT {
    let mut This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, prefix);
    return return_null_bstr(prefix);
}
unsafe extern "system" fn dom_pi_get_baseName(
    iface: *mut IXMLDOMProcessingInstruction,
    name: *mut BSTR,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_get_base_name(core::ptr::addr_of_mut!((*This).node), name);
}

unsafe extern "system" fn dom_pi_transformNodeToObject(
    iface: *mut IXMLDOMProcessingInstruction,
    domNode: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    let mut var1 = var1;
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    WINE_FIXME!("(%p)->(%p %s)\n", This, domNode, debugstr_variant(&raw mut var1));
    return E_NOTIMPL;
}
unsafe extern "system" fn dom_pi_get_target(
    iface: *mut IXMLDOMProcessingInstruction,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    /* target returns the same value as nodeName property */
    return node_get_nodeName(core::ptr::addr_of_mut!((*This).node), p);
}

unsafe extern "system" fn dom_pi_get_data(
    iface: *mut IXMLDOMProcessingInstruction,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    let mut hr: HRESULT;
    let mut ret: VARIANT = core::mem::zeroed();

    if p.is_null() {
        return E_INVALIDARG;
    }

    hr = IXMLDOMProcessingInstruction_get_nodeValue(iface, &raw mut ret);
    if hr == S_OK {
        *p = V_BSTR!(&raw mut ret);
    }

    return hr;
}

unsafe extern "system" fn dom_pi_put_data(
    iface: *mut IXMLDOMProcessingInstruction,
    data: BSTR,
) -> HRESULT {
    let This: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    let mut target: BSTR = core::ptr::null_mut();
    let mut hr: HRESULT;

    /* cannot set data to a PI node whose target is 'xml' */
    hr = IXMLDOMProcessingInstruction_get_nodeName(iface, core::ptr::addr_of_mut!(target));
    if hr == S_OK {
        static xmlW: [u16; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];
        if wcscmp(target as *const u16, core::ptr::addr_of!(xmlW) as *const u16) == 0 {
            SysFreeString(target);
            return E_FAIL;
        }

        SysFreeString(target);
    }

    return node_set_content(core::ptr::addr_of_mut!((*This).node), data);
}
#[no_mangle]
pub unsafe extern "C" fn dom_pi_put_xml_decl(mut node: *mut IXMLDOMNode, mut data: BSTR) -> HRESULT {
    static mut xmlW: [u16; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];
    let mut node_obj: *mut xmlnode = core::ptr::null_mut::<xmlnode>();
    let mut hr: HRESULT = 0;
    let mut name: BSTR = core::ptr::null_mut::<OLECHAR>();
    if data.is_null() {
        return (XML_E_XMLDECLSYNTAX) as HRESULT;
    }
    node_obj = get_node_obj(node);
    hr = node_set_content(node_obj, data as LPCWSTR);
    if hr < 0 {
        return hr;
    }
    hr = node_get_nodeName(node_obj, &raw mut name);
    if hr < 0 {
        return hr;
    }
    if lstrcmpW(name as LPCWSTR, core::ptr::addr_of!(xmlW) as LPCWSTR) == 0
        && (*(*node_obj).node).properties.is_null()
    {
        hr = parse_xml_decl((*node_obj).node);
    } else {
        hr = S_OK;
    }
    SysFreeString(name);
    return hr;
}

unsafe extern "C" fn node_has_prop(
    mut node: *const xmlNode,
    mut name: *const xmlChar,
) -> xmlAttrPtr {
    let mut prop: xmlAttrPtr;

    prop = (*node).properties as xmlAttrPtr;

    while !prop.is_null() {
        if xmlStrEqual((*prop).name, name) != 0 {
            return prop;
        }

        prop = (*prop).next as xmlAttrPtr;
    }

    return core::ptr::null_mut();
}

unsafe extern "C" fn dom_pi_get_qualified_item(
    node: xmlNodePtr,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("(%p)->(%s %s %p): stub\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_NOTIMPL
}

unsafe extern "C" fn dom_pi_get_named_item(node: xmlNodePtr, name: BSTR, item: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut nameA: *mut xmlChar = ::core::ptr::null_mut::<xmlChar>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    WINE_TRACE!("(%p)->(%s %p)\n", node, debugstr_w(name as *const WCHAR), item);
    if item.is_null() {
        return E_POINTER;
    }
    nameA = xmlchar_from_wchar(name);
    if nameA.is_null() {
        return E_OUTOFMEMORY;
    }
    attr = node_has_prop(node as *const xmlNode, nameA);
    free(nameA as *mut ::core::ffi::c_void);
    if attr.is_null() {
        *item = ::core::ptr::null_mut::<IXMLDOMNode>();
        return S_FALSE;
    }
    *item = create_node(attr as xmlNodePtr);
    return S_OK;
}

unsafe extern "C" fn dom_pi_set_named_item(
    node: xmlNodePtr,
    newItem: *mut IXMLDOMNode,
    namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("(%p)->(%p %p): stub\n", node, newItem, namedItem );
    E_NOTIMPL
}

unsafe extern "C" fn dom_pi_remove_qualified_item(
    node: xmlNodePtr,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("(%p)->(%s %s %p): stub\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_NOTIMPL
}

unsafe extern "C" fn dom_pi_remove_named_item(
    node: xmlNodePtr,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("(%p)->(%s %p): stub\n", node, debugstr_w(name), item);
    E_NOTIMPL
}

unsafe extern "C" fn dom_pi_get_item(
    node: xmlNodePtr,
    index: LONG,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %ld, %p: stub\n", node, index, item);
    E_NOTIMPL
}

unsafe extern "C" fn dom_pi_get_length(node: xmlNodePtr, length: *mut LONG) -> HRESULT {
    *length = 0;
    return S_OK;
}

unsafe extern "C" fn dom_pi_next_node(
    node: xmlNodePtr,
    iter: *mut LONG,
    nextNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    // FIXME("%p, %ld, %p: stub\n", node, *iter, nextNode);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn create_pi(pi: xmlNodePtr) -> *mut IUnknown {
    let mut This: *mut dom_pi = core::ptr::null_mut::<dom_pi>();

    This = malloc(core::mem::size_of::<dom_pi>() as usize) as *mut dom_pi;
    if This.is_null() {
        return core::ptr::null_mut::<IUnknown>();
    }

    (*This).IXMLDOMProcessingInstruction_iface.lpVtbl =
        core::ptr::addr_of!(dom_pi_vtbl) as *const IXMLDOMProcessingInstructionVtbl;
    (*This).ref_ = 1 as LONG;

    init_xmlnode(
        core::ptr::addr_of_mut!((*This).node),
        pi,
        core::ptr::addr_of_mut!((*This).IXMLDOMProcessingInstruction_iface) as *mut IXMLDOMNode,
        core::ptr::addr_of_mut!(dompi_dispex),
    );

    return core::ptr::addr_of_mut!((*This).IXMLDOMProcessingInstruction_iface) as *mut IUnknown;
}

// COM vtable tables — generated from pi.c by vtbl_gen.py
/// pi.c:778 `static const IXMLDOMProcessingInstructionVtbl dom_pi_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static dom_pi_vtbl: IXMLDOMProcessingInstructionVtbl = IXMLDOMProcessingInstructionVtbl {
    QueryInterface: Some(dom_pi_QueryInterface),
    AddRef: Some(dom_pi_AddRef),
    Release: Some(dom_pi_Release),
    GetTypeInfoCount: Some(dom_pi_GetTypeInfoCount),
    GetTypeInfo: Some(dom_pi_GetTypeInfo),
    GetIDsOfNames: Some(dom_pi_GetIDsOfNames),
    Invoke: Some(dom_pi_Invoke),
    get_nodeName: Some(dom_pi_get_nodeName),
    get_nodeValue: Some(dom_pi_get_nodeValue),
    put_nodeValue: Some(dom_pi_put_nodeValue),
    get_nodeType: Some(dom_pi_get_nodeType),
    get_parentNode: Some(dom_pi_get_parentNode),
    get_childNodes: Some(dom_pi_get_childNodes),
    get_firstChild: Some(dom_pi_get_firstChild),
    get_lastChild: Some(dom_pi_get_lastChild),
    get_previousSibling: Some(dom_pi_get_previousSibling),
    get_nextSibling: Some(dom_pi_get_nextSibling),
    get_attributes: Some(dom_pi_get_attributes),
    insertBefore: Some(dom_pi_insertBefore),
    replaceChild: Some(dom_pi_replaceChild),
    removeChild: Some(dom_pi_removeChild),
    appendChild: Some(dom_pi_appendChild),
    hasChildNodes: Some(dom_pi_hasChildNodes),
    get_ownerDocument: Some(dom_pi_get_ownerDocument),
    cloneNode: Some(dom_pi_cloneNode),
    get_nodeTypeString: Some(dom_pi_get_nodeTypeString),
    get_text: Some(dom_pi_get_text),
    put_text: Some(dom_pi_put_text),
    get_specified: Some(dom_pi_get_specified),
    get_definition: Some(dom_pi_get_definition),
    get_nodeTypedValue: Some(dom_pi_get_nodeTypedValue),
    put_nodeTypedValue: Some(dom_pi_put_nodeTypedValue),
    get_dataType: Some(dom_pi_get_dataType),
    put_dataType: Some(dom_pi_put_dataType),
    get_xml: Some(dom_pi_get_xml),
    transformNode: Some(dom_pi_transformNode),
    selectNodes: Some(dom_pi_selectNodes),
    selectSingleNode: Some(dom_pi_selectSingleNode),
    get_parsed: Some(dom_pi_get_parsed),
    get_namespaceURI: Some(dom_pi_get_namespaceURI),
    get_prefix: Some(dom_pi_get_prefix),
    get_baseName: Some(dom_pi_get_baseName),
    transformNodeToObject: Some(dom_pi_transformNodeToObject),
    get_target: Some(dom_pi_get_target),
    get_data: Some(dom_pi_get_data),
    put_data: Some(dom_pi_put_data),
};
