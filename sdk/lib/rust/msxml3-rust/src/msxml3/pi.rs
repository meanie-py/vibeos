use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::node::domnode_addref;
use crate::msxml3::node::domnode_release;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::node::node_get_attribute;
use crate::msxml3::node::node_get_attribute_by_index;
use crate::msxml3::node::node_get_attribute_count;
use crate::msxml3::node::node_get_data;
use crate::msxml3::node::node_get_name;
use crate::msxml3::node::node_get_next_attribute;
use crate::msxml3::node::node_get_owner_document;
use crate::msxml3::node::node_get_value;
use crate::msxml3::node::node_put_data;
use crate::msxml3::node::node_remove_attribute;
use crate::msxml3::node::node_set_named_attribute;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_415A7A584334: [u16; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_B248ADEA4FC3: [u16; 22] = [
    0x0070u16, 0x0072, 0x006F, 0x0063, 0x0065, 0x0073, 0x0073, 0x0069, 0x006E, 0x0067,
    0x0069, 0x006E, 0x0073, 0x0074, 0x0072, 0x0075, 0x0063, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut dompi_se_tids: [tid_t; 3] =
    [IXMLDOMNode_tid, IXMLDOMProcessingInstruction_tid, NULL_tid];

static mut dom_pi_attr_map: nodemap_funcs = unsafe {
    nodemap_funcs {
        get_named_item: Some(
            dom_pi_get_named_item
                as unsafe extern "C" fn(*const domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        set_named_item: Some(
            dom_pi_set_named_item
                as unsafe extern "C" fn(
                    *mut domnode,
                    *mut IXMLDOMNode,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_named_item: Some(
            dom_pi_remove_named_item
                as unsafe extern "C" fn(*mut domnode, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_item: Some(
            dom_pi_get_item
                as unsafe extern "C" fn(*mut domnode, LONG, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        get_length: Some(
            dom_pi_get_length as unsafe extern "C" fn(*mut domnode, *mut LONG) -> HRESULT,
        ),
        get_qualified_item: Some(
            dom_pi_get_qualified_item
                as unsafe extern "C" fn(
                    *const domnode,
                    BSTR,
                    BSTR,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
        ),
        remove_qualified_item: Some(
            dom_pi_remove_qualified_item
                as unsafe extern "C" fn(*mut domnode, BSTR, BSTR, *mut *mut IXMLDOMNode) -> HRESULT,
        ),
        next_node: Some(
            dom_pi_next_node
                as unsafe extern "C" fn(
                    *const domnode,
                    *mut LONG,
                    *mut *mut IXMLDOMNode,
                ) -> HRESULT,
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

// WINE_DEFAULT_DEBUG_CHANNEL(msxml)

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dom_pi {
    pub dispex: DispatchEx,
    pub IXMLDOMProcessingInstruction_iface: IXMLDOMProcessingInstruction,
    pub refcount: LONG,
    pub node: *mut domnode,
}
pub type Pdom_pi = *mut dom_pi;

unsafe extern "C" fn impl_from_IXMLDOMProcessingInstruction(
    mut iface: *mut IXMLDOMProcessingInstruction,
) -> *mut dom_pi {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(dom_pi, IXMLDOMProcessingInstruction_iface),
    ) as *mut dom_pi;
}

unsafe extern "system" fn dom_pi_QueryInterface(iface: *mut IXMLDOMProcessingInstruction, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    if IsEqualGUID!(riid, &raw const IID_IXMLDOMProcessingInstruction)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMNode)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*pi).dispex, riid, obj) != 0 {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if node_query_interface((*pi).node, riid, obj) != false {
        return if !(*obj).is_null() { S_OK } else { E_NOINTERFACE };
    } else if IsEqualGUID!(riid, &raw const IID_ISupportErrorInfo) {
        return node_create_supporterrorinfo(&raw const dompi_se_tids as *const tid_t, obj);
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn dom_pi_AddRef(mut iface: *mut IXMLDOMProcessingInstruction) -> ULONG {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    let mut refcount: ULONG = InterlockedIncrement(&raw mut (*pi).refcount as *mut ::core::ffi::c_long) as ULONG;

    return refcount;
}
unsafe extern "system" fn dom_pi_Release(iface: *mut IXMLDOMProcessingInstruction) -> ULONG {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*pi).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        domnode_release((*pi).node);
        free(pi as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn dom_pi_GetTypeInfoCount(
    iface: *mut IXMLDOMProcessingInstruction,
    count: *mut UINT,
) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*pi).dispex.IDispatchEx_iface, count);
}

unsafe extern "system" fn dom_pi_GetTypeInfo(
    iface: *mut IXMLDOMProcessingInstruction,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*pi).dispex.IDispatchEx_iface), index, lcid, ti);
}

unsafe extern "system" fn dom_pi_GetIDsOfNames(
    iface: *mut IXMLDOMProcessingInstruction,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return IDispatchEx_GetIDsOfNames(
        &raw mut (*pi).dispex.IDispatchEx_iface,
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn dom_pi_Invoke(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut dispIdMember: DISPID,
    riid: *const IID,
    mut lcid: LCID,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return IDispatchEx_Invoke(
        &raw mut (*pi).dispex.IDispatchEx_iface,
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
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_name((*pi).node, p);
}
unsafe extern "system" fn dom_pi_get_nodeValue(iface: *mut IXMLDOMProcessingInstruction, value: *mut VARIANT) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_value((*pi).node, value);
}
unsafe extern "system" fn dom_pi_put_nodeValue(iface: *mut IXMLDOMProcessingInstruction, mut value: VARIANT) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_put_value((*pi).node, &raw mut value);
}
unsafe extern "system" fn dom_pi_get_nodeType(
    iface: *mut IXMLDOMProcessingInstruction,
    type_: *mut DOMNodeType,
) -> HRESULT {
    *type_ = NODE_PROCESSING_INSTRUCTION;
    return S_OK;
}
unsafe extern "system" fn dom_pi_get_parentNode(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut parent: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_parent((*pi).node, parent);
}
unsafe extern "system" fn dom_pi_get_childNodes(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_child_nodes((*pi).node, list);
}
unsafe extern "system" fn dom_pi_get_firstChild(
    iface: *mut IXMLDOMProcessingInstruction,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return_null_node(node)
}

unsafe extern "system" fn dom_pi_get_lastChild(
    iface: *mut IXMLDOMProcessingInstruction,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    return_null_node(node)
}
unsafe extern "system" fn dom_pi_get_previousSibling(
    iface: *mut IXMLDOMProcessingInstruction,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_previous_sibling((*pi).node, node);
}
unsafe extern "system" fn dom_pi_get_nextSibling(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_next_sibling((*pi).node, node);
}
unsafe extern "system" fn dom_pi_get_attributes(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    if map.is_null() {
        return E_INVALIDARG;
    }

    if wcscmp((*(*pi).node).name as *const u16, RUSTCONV_WSTR_415A7A584334.as_ptr()) == 0 {
        return create_nodemap((*pi).node, &raw const dom_pi_attr_map, map);
    } else {
        *map = core::ptr::null_mut::<IXMLDOMNamedNodeMap>();
        return S_FALSE;
    }
}
unsafe extern "system" fn dom_pi_insertBefore(
    iface: *mut IXMLDOMProcessingInstruction,
    newNode: *mut IXMLDOMNode,
    mut refChild: VARIANT,
    outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_insert_before((*pi).node, newNode, &raw mut refChild, outOldNode);
}
unsafe extern "system" fn dom_pi_replaceChild(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut newNode: *mut IXMLDOMNode,
    mut oldNode: *mut IXMLDOMNode,
    mut outOldNode: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_replace_child((*pi).node, newNode, oldNode, outOldNode);
}
unsafe extern "system" fn dom_pi_removeChild(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut child: *mut IXMLDOMNode,
    mut oldChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_remove_child((*pi).node, child, oldChild);
}
unsafe extern "system" fn dom_pi_appendChild(
    iface: *mut IXMLDOMProcessingInstruction,
    child: *mut IXMLDOMNode,
    outChild: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_append_child((*pi).node, child, outChild);
}
unsafe extern "system" fn dom_pi_hasChildNodes(iface: *mut IXMLDOMProcessingInstruction, ret: *mut VARIANT_BOOL) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_has_childnodes((*pi).node, ret);
}
unsafe extern "system" fn dom_pi_get_ownerDocument(iface: *mut IXMLDOMProcessingInstruction, doc: *mut *mut IXMLDOMDocument) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_owner_document((*pi).node, doc);
}
unsafe extern "system" fn dom_pi_cloneNode(mut iface: *mut IXMLDOMProcessingInstruction, mut deep: VARIANT_BOOL, mut node: *mut *mut IXMLDOMNode) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_clone((*pi).node, deep, node);
}

unsafe extern "system" fn dom_pi_get_nodeTypeString(iface: *mut IXMLDOMProcessingInstruction, p: *mut BSTR) -> HRESULT {
    return return_bstr(RUSTCONV_WSTR_B248ADEA4FC3.as_ptr(), p);
}
unsafe extern "system" fn dom_pi_get_text(iface: *mut IXMLDOMProcessingInstruction, p: *mut BSTR) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_text((*pi).node, p);
}
unsafe extern "system" fn dom_pi_put_text(mut iface: *mut IXMLDOMProcessingInstruction, mut p: BSTR) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_put_data((*pi).node, p);
}
unsafe extern "system" fn dom_pi_get_specified(
    iface: *mut IXMLDOMProcessingInstruction,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    if (*__wine_dbch___default).flags & (1 << __WINE_DBCL_FIXME) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        FIXME!(
            "%p, %p stub!\n",
            iface,
            v
        );
    }
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn dom_pi_get_definition(
    iface: *mut IXMLDOMProcessingInstruction,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %p.\n", iface, node);
    E_NOTIMPL
}
unsafe extern "system" fn dom_pi_get_nodeTypedValue(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut v: *mut VARIANT,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_get_value((*pi).node, v);
}
unsafe extern "system" fn dom_pi_put_nodeTypedValue(
    iface: *mut IXMLDOMProcessingInstruction,
    v: VARIANT,
) -> HRESULT {
    FIXME!("%p, %s.\n", iface, debugstr_variant(&v));
    E_NOTIMPL
}
unsafe extern "system" fn dom_pi_get_dataType(
    iface: *mut IXMLDOMProcessingInstruction,
    v: *mut VARIANT,
) -> HRESULT {
    return return_null_var(v);
}
unsafe extern "system" fn dom_pi_put_dataType(
    iface: *mut IXMLDOMProcessingInstruction,
    p: BSTR,
) -> HRESULT {
    if !p.is_null() {
        return E_FAIL;
    }
    E_INVALIDARG
}
unsafe extern "system" fn dom_pi_get_xml(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_get_xml((*pi).node, p);
}
unsafe extern "system" fn dom_pi_transformNode(
    iface: *mut IXMLDOMProcessingInstruction,
    node: *mut IXMLDOMNode,
    p: *mut BSTR,
) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_transform_node((*pi).node, node, p);
}
unsafe extern "system" fn dom_pi_selectNodes(
    iface: *mut IXMLDOMProcessingInstruction,
    p: BSTR,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_select_nodes((*pi).node, p, list);
}
unsafe extern "system" fn dom_pi_selectSingleNode(
    iface: *mut IXMLDOMProcessingInstruction,
    p: BSTR,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_select_singlenode((*pi).node, p, node);
}
unsafe extern "system" fn dom_pi_get_parsed(
    iface: *mut IXMLDOMProcessingInstruction,
    v: *mut VARIANT_BOOL,
) -> HRESULT {
    *v = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn dom_pi_get_namespaceURI(iface: *mut IXMLDOMProcessingInstruction, p: *mut BSTR) -> HRESULT {
    let pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_namespaceURI((*pi).node, p);
}
unsafe extern "system" fn dom_pi_get_prefix(
    iface: *mut IXMLDOMProcessingInstruction,
    prefix: *mut BSTR,
) -> HRESULT {
    WINE_TRACE!("%p, %p.\n", iface, prefix);
    return return_null_bstr(prefix);
}
unsafe extern "system" fn dom_pi_get_baseName(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut name: *mut BSTR,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);
    return node_get_base_name((*pi).node, name);
}
unsafe extern "system" fn dom_pi_transformNodeToObject(
    iface: *mut IXMLDOMProcessingInstruction,
    node: *mut IXMLDOMNode,
    var1: VARIANT,
) -> HRESULT {
    FIXME!("%p, %p, %s.\n", iface, node, debugstr_variant(&var1));
    E_NOTIMPL
}
unsafe extern "system" fn dom_pi_get_target(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_name((*pi).node, p);
}
unsafe extern "system" fn dom_pi_get_data(
    mut iface: *mut IXMLDOMProcessingInstruction,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_get_data((*pi).node, p);
}
unsafe extern "system" fn dom_pi_put_data(mut iface: *mut IXMLDOMProcessingInstruction, mut data: BSTR) -> HRESULT {
    let mut pi: *mut dom_pi = impl_from_IXMLDOMProcessingInstruction(iface);

    return node_put_data((*pi).node, data as *const WCHAR);
}

unsafe extern "C" fn dom_pi_get_qualified_item(
    node: *const domnode,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p: stub\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_NOTIMPL
}

unsafe extern "C" fn dom_pi_get_named_item(
    node: *const domnode,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    WINE_TRACE!("%p, %s, %p.\n", node, debugstr_w(name as *const WCHAR), item);
    if item.is_null() {
        return E_POINTER;
    }
    return node_get_attribute(
        node,
        name as *const WCHAR,
        item as *mut *mut IXMLDOMAttribute,
    );
}

unsafe extern "C" fn dom_pi_set_named_item(
    node: *mut domnode,
    newItem: *mut IXMLDOMNode,
    namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %p, %p.\n", node, newItem, namedItem);
    node_set_named_attribute(node, newItem, namedItem)
}

unsafe extern "C" fn dom_pi_remove_qualified_item(
    node: *mut domnode,
    name: BSTR,
    uri: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    FIXME!("%p, %s, %s, %p: stub\n", node, debugstr_w(name), debugstr_w(uri), item);
    E_NOTIMPL
}

unsafe extern "C" fn dom_pi_remove_named_item(
    node: *mut domnode,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %s, %p.\n", node, debugstr_w(name), item);
    node_remove_attribute(node, name, item)
}

unsafe extern "C" fn dom_pi_get_item(
    node: *mut domnode,
    index: LONG,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %ld, %p.\n", node, index, item);
    node_get_attribute_by_index(node, index, item)
}

unsafe extern "C" fn dom_pi_get_length(node: *mut domnode, length: *mut LONG) -> HRESULT {
    TRACE!("%p, %p.\n", node, length);
    node_get_attribute_count(node, length)
}

unsafe extern "C" fn dom_pi_next_node(
    node: *const domnode,
    iter: *mut LONG,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    TRACE!("%p, %ld, %p.\n", node, *iter, item);
    node_get_next_attribute(node, iter, item)
}
#[no_mangle]
pub unsafe extern "C" fn create_pi(node: *mut domnode, obj: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut dom_pi = core::ptr::null_mut();

    *obj = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<dom_pi>()) as _) as *mut dom_pi;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMProcessingInstruction_iface.lpVtbl =
        core::ptr::addr_of!(dom_pi_vtbl) as *const IXMLDOMProcessingInstructionVtbl;
    (*object).refcount = 1;
    (*object).node = domnode_addref(node);

    init_dispex(
        core::ptr::addr_of_mut!((*object).dispex),
        core::ptr::addr_of_mut!((*object).IXMLDOMProcessingInstruction_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(dompi_dispex),
    );

    *obj = core::ptr::addr_of_mut!((*object).IXMLDOMProcessingInstruction_iface) as *mut IUnknown;

    return S_OK;
}

// COM vtable tables — generated from pi.c by vtbl_gen.py
/// pi.c:500 `static const IXMLDOMProcessingInstructionVtbl dom_pi_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
