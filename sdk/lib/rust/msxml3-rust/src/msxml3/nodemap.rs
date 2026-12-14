use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::node::domnode_addref;
use crate::msxml3::node::domnode_release;
use crate::msxml3::selection::enumvariant;
use crate::msxml3::dispex::init_dispex;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut nodemap_enumvariant: enumvariant_funcs = unsafe {
    enumvariant_funcs {
        get_item: Some(
            nodemap_get_item as unsafe extern "C" fn(*mut IUnknown, LONG, *mut VARIANT) -> HRESULT,
        ),
        next: None,
    }
};

static mut xmlnodemap_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        get_dispid: Some(
            xmlnodemap_get_dispid
                as unsafe extern "C" fn(*mut IUnknown, BSTR, DWORD, *mut DISPID) -> HRESULT,
        ),
        invoke: Some(
            xmlnodemap_invoke
                as unsafe extern "C" fn(
                    *mut IUnknown,
                    DISPID,
                    LCID,
                    WORD,
                    *mut DISPPARAMS,
                    *mut VARIANT,
                    *mut EXCEPINFO,
                ) -> HRESULT,
        ),
    }
};

static mut xmlnodemap_iface_tids: [tid_t; 2] = [IXMLDOMNamedNodeMap_tid, NULL_tid];

static mut xmlnodemap_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const xmlnodemap_dispex_vtbl,
        disp_tid: IXMLDOMNamedNodeMap_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const xmlnodemap_iface_tids as *const tid_t,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlnodemap {
    pub dispex: DispatchEx,
    pub IXMLDOMNamedNodeMap_iface: IXMLDOMNamedNodeMap,
    pub ISupportErrorInfo_iface: ISupportErrorInfo,
    pub refcount: LONG,
    pub node: *mut domnode,
    pub iterator: LONG,
    pub enumvariant: *mut IEnumVARIANT,
    pub funcs: *const nodemap_funcs,
}

pub type Pxmlnodemap = *mut xmlnodemap;

// WINE_DEFAULT_DEBUG_CHANNEL(msxml)
unsafe extern "C" fn nodemap_get_item(iface: *mut IUnknown, index: LONG, item: *mut VARIANT) -> HRESULT {
    V_VT!(item) = VT_DISPATCH as VARTYPE;
    return IXMLDOMNamedNodeMap_get_item(iface as *mut IXMLDOMNamedNodeMap, index, &raw mut V_DISPATCH!(item) as *mut *mut IXMLDOMNode);
}

unsafe extern "C" fn impl_from_IXMLDOMNamedNodeMap(
    iface: *mut IXMLDOMNamedNodeMap,
) -> *mut xmlnodemap {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(xmlnodemap, IXMLDOMNamedNodeMap_iface),
    ) as *mut xmlnodemap;
}

unsafe extern "C" fn impl_from_ISupportErrorInfo(
    iface: *mut ISupportErrorInfo,
) -> *mut xmlnodemap {
    return CONTAINING_RECORD!(iface, xmlnodemap, ISupportErrorInfo_iface);
}
unsafe extern "system" fn xmlnodemap_QueryInterface(
    iface: *mut IXMLDOMNamedNodeMap,
    riid: *const IID,
    obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    if IsEqualGUID!(riid, &IID_IUnknown)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IXMLDOMNamedNodeMap)
    {
        *obj = iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, &IID_IEnumVARIANT) {
        if (*map).enumvariant.is_null() {
            let hr: HRESULT = create_enumvariant(
                iface as *mut IUnknown,
                (FALSE) as BOOL,
                &nodemap_enumvariant,
                &mut (*map).enumvariant,
            );
            if ((hr) < 0) {
                return hr;
            }
        }

        return IEnumVARIANT_QueryInterface((*map).enumvariant, &IID_IEnumVARIANT, obj);
    } else if dispex_query_interface(&mut (*map).dispex, riid, obj) != 0 {
        return if !(*obj).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, &IID_ISupportErrorInfo) {
        *obj = &mut (*map).ISupportErrorInfo_iface as *mut _ as *mut ::core::ffi::c_void;
    } else {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMNamedNodeMap_AddRef(iface);

    S_OK
}
unsafe extern "system" fn xmlnodemap_AddRef(iface: *mut IXMLDOMNamedNodeMap) -> ULONG {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*map).refcount)) as ULONG;

    return refcount;
}

unsafe extern "system" fn xmlnodemap_Release(iface: *mut IXMLDOMNamedNodeMap) -> ULONG {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*map).refcount)) as ULONG;

    if refcount == 0 {
        domnode_release((*map).node);
        if !(*map).enumvariant.is_null() {
            IEnumVARIANT_Release((*map).enumvariant);
        }
        free(map as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn xmlnodemap_GetTypeInfoCount(
    iface: *mut IXMLDOMNamedNodeMap,
    count: *mut UINT,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*map).dispex.IDispatchEx_iface), count);
}
unsafe extern "system" fn xmlnodemap_GetTypeInfo(
    iface: *mut IXMLDOMNamedNodeMap,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*map).dispex.IDispatchEx_iface), index, lcid, ti);
}
unsafe extern "system" fn xmlnodemap_GetIDsOfNames(
    iface: *mut IXMLDOMNamedNodeMap,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*map).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn xmlnodemap_Invoke(
    iface: *mut IXMLDOMNamedNodeMap,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    ei: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*map).dispex.IDispatchEx_iface),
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

unsafe extern "system" fn xmlnodemap_getNamedItem(
    iface: *mut IXMLDOMNamedNodeMap,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    WINE_TRACE!("%p, %s, %p.\n", iface, debugstr_w(name), item);
    return (*(*map).funcs).get_named_item.unwrap_unchecked()((*map).node, name, item);
}

unsafe extern "system" fn xmlnodemap_setNamedItem(
    iface: *mut IXMLDOMNamedNodeMap,
    newItem: *mut IXMLDOMNode,
    namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    return (((*(*map).funcs).set_named_item).unwrap_unchecked())((*map).node, newItem, namedItem);
}
unsafe extern "system" fn xmlnodemap_removeNamedItem(
    iface: *mut IXMLDOMNamedNodeMap,
    name: BSTR,
    namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    return ((*(*map).funcs).remove_named_item)
        .unwrap_unchecked()((*map).node, name, namedItem);
}
unsafe extern "system" fn xmlnodemap_get_item(
    iface: *mut IXMLDOMNamedNodeMap,
    index: LONG,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    return ((*(*map).funcs).get_item.unwrap_unchecked())((*map).node, index, item);
}
unsafe extern "system" fn xmlnodemap_get_length(iface: *mut IXMLDOMNamedNodeMap, length: *mut LONG) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    return (((*(*map).funcs).get_length).unwrap_unchecked())((*map).node, length);
}

unsafe extern "system" fn xmlnodemap_getQualifiedItem(
    iface: *mut IXMLDOMNamedNodeMap,
    baseName: BSTR,
    namespaceURI: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    return ((*(*map).funcs).get_qualified_item)
        .unwrap_unchecked()((*map).node, baseName, namespaceURI, item);
}
unsafe extern "system" fn xmlnodemap_removeQualifiedItem(
    iface: *mut IXMLDOMNamedNodeMap,
    baseName: BSTR,
    namespaceURI: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    return ((*(*map).funcs).remove_qualified_item)
        .unwrap_unchecked()((*map).node, baseName, namespaceURI, item);
}
unsafe extern "system" fn xmlnodemap_nextNode(iface: *mut IXMLDOMNamedNodeMap, nextItem: *mut *mut IXMLDOMNode) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    if nextItem.is_null() {
        return E_INVALIDARG;
    }

    return (*(*map).funcs).next_node.unwrap_unchecked()((*map).node, &raw mut (*map).iterator, nextItem);
}
unsafe extern "system" fn xmlnodemap_reset(iface: *mut IXMLDOMNamedNodeMap) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    (*map).iterator = 0;

    return S_OK;
}

unsafe extern "system" fn xmlnodemap__newEnum(iface: *mut IXMLDOMNamedNodeMap, enumv: *mut *mut IUnknown) -> HRESULT {
    return create_enumvariant(iface as *mut IUnknown, (TRUE) as BOOL, &raw const nodemap_enumvariant, enumv as *mut *mut IEnumVARIANT);
}
unsafe extern "system" fn support_error_QueryInterface(iface: *mut ISupportErrorInfo, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_ISupportErrorInfo(iface);
    return IXMLDOMNamedNodeMap_QueryInterface(core::ptr::addr_of_mut!((*This).IXMLDOMNamedNodeMap_iface), riid, ppvObject);
}

unsafe extern "system" fn support_error_AddRef(iface: *mut ISupportErrorInfo) -> ULONG {
    let This: *mut xmlnodemap = impl_from_ISupportErrorInfo(iface);
    return IXMLDOMNamedNodeMap_AddRef(core::ptr::addr_of_mut!((*This).IXMLDOMNamedNodeMap_iface));
}

unsafe extern "system" fn support_error_Release(iface: *mut ISupportErrorInfo) -> ULONG {
    let mut This: *mut xmlnodemap = impl_from_ISupportErrorInfo(iface);
    return IXMLDOMNamedNodeMap_Release(core::ptr::addr_of_mut!((*This).IXMLDOMNamedNodeMap_iface));
}

unsafe extern "system" fn support_error_InterfaceSupportsErrorInfo(
    iface: *mut ISupportErrorInfo,
    riid: REFIID,
) -> HRESULT {
    let mut This: *mut xmlnodemap = impl_from_ISupportErrorInfo(iface);
    return if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMNamedNodeMap)) != false {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "C" fn xmlnodemap_get_dispid(
    mut iface: *mut IUnknown,
    mut name: BSTR,
    mut flags: DWORD,
    mut dispid: *mut DISPID,
) -> HRESULT {
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut idx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    ptr = name as *mut WCHAR;
    while *ptr as ::core::ffi::c_int >= '0' as i32 && *ptr as ::core::ffi::c_int <= '9' as i32 {
        idx = idx * (10 as ::core::ffi::c_int)
            + (*ptr as ::core::ffi::c_int - '0' as i32);
        ptr = ptr.offset(1);
    }
    if *ptr != 0 {
        return DISP_E_UNKNOWNNAME;
    }
    *dispid = (DISPID_DOM_COLLECTION_BASE + (idx as u32)) as DISPID;
    WINE_TRACE!("ret %lx\n", *dispid);
    return S_OK;
}

unsafe extern "C" fn xmlnodemap_invoke(
    iface: *mut IUnknown,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
) -> HRESULT {
    let map: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface as *mut IXMLDOMNamedNodeMap);

    (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*res).n1.n2.n3.pdispVal = core::ptr::null_mut::<IDispatch>();

    if id < (DISPID_DOM_COLLECTION_BASE as DISPID) || id > (DISPID_DOM_COLLECTION_MAX as DISPID) {
        return DISP_E_UNKNOWNNAME;
    }

    match (flags as i32) as u32 {
        INVOKE_PROPERTYGET => {
            let mut disp: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();

            IXMLDOMNamedNodeMap_get_item(
                core::ptr::addr_of_mut!((*map).IXMLDOMNamedNodeMap_iface),
                id as LONG - (DISPID_DOM_COLLECTION_BASE as LONG),
                core::ptr::addr_of_mut!(disp),
            );
            (*res).n1.n2.n3.pdispVal = disp as *mut IDispatch;
        }
        _ => {}
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_nodemap(
    node: *mut domnode,
    funcs: *const nodemap_funcs,
    map: *mut *mut IXMLDOMNamedNodeMap,
) -> HRESULT {
    let mut object: *mut xmlnodemap = core::ptr::null_mut::<xmlnodemap>();

    *map = core::ptr::null_mut::<IXMLDOMNamedNodeMap>();

    object = calloc(1, (core::mem::size_of::<xmlnodemap>()) as _) as *mut xmlnodemap;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IXMLDOMNamedNodeMap_iface.lpVtbl =
        core::ptr::addr_of!(XMLDOMNamedNodeMapVtbl) as *const IXMLDOMNamedNodeMapVtbl;
    (*object).ISupportErrorInfo_iface.lpVtbl =
        core::ptr::addr_of!(SupportErrorInfoVtbl) as *const ISupportErrorInfoVtbl;
    (*object).refcount = 1;
    (*object).funcs = funcs;
    (*object).node = domnode_addref(node);

    init_dispex(
        core::ptr::addr_of_mut!((*object).dispex),
        core::ptr::addr_of_mut!((*object).IXMLDOMNamedNodeMap_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(xmlnodemap_dispex),
    );

    *map = core::ptr::addr_of_mut!((*object).IXMLDOMNamedNodeMap_iface);

    return S_OK;
}

// COM vtable tables — generated from nodemap.c by vtbl_gen.py
/// nodemap.c:265 `static const IXMLDOMNamedNodeMapVtbl XMLDOMNamedNodeMapVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static XMLDOMNamedNodeMapVtbl: IXMLDOMNamedNodeMapVtbl = IXMLDOMNamedNodeMapVtbl {
    QueryInterface: Some(xmlnodemap_QueryInterface),
    AddRef: Some(xmlnodemap_AddRef),
    Release: Some(xmlnodemap_Release),
    GetTypeInfoCount: Some(xmlnodemap_GetTypeInfoCount),
    GetTypeInfo: Some(xmlnodemap_GetTypeInfo),
    GetIDsOfNames: Some(xmlnodemap_GetIDsOfNames),
    Invoke: Some(xmlnodemap_Invoke),
    getNamedItem: Some(xmlnodemap_getNamedItem),
    setNamedItem: Some(xmlnodemap_setNamedItem),
    removeNamedItem: Some(xmlnodemap_removeNamedItem),
    get_item: Some(xmlnodemap_get_item),
    get_length: Some(xmlnodemap_get_length),
    getQualifiedItem: Some(xmlnodemap_getQualifiedItem),
    removeQualifiedItem: Some(xmlnodemap_removeQualifiedItem),
    nextNode: Some(xmlnodemap_nextNode),
    reset: Some(xmlnodemap_reset),
    _newEnum: Some(xmlnodemap__newEnum),
};

/// nodemap.c:316 `static const ISupportErrorInfoVtbl SupportErrorInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static SupportErrorInfoVtbl: ISupportErrorInfoVtbl = ISupportErrorInfoVtbl {
    QueryInterface: Some(support_error_QueryInterface),
    AddRef: Some(support_error_AddRef),
    Release: Some(support_error_Release),
    InterfaceSupportsErrorInfo: Some(support_error_InterfaceSupportsErrorInfo),
};
