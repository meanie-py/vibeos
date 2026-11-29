use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::domdoc::xmldoc_add_ref;
use crate::msxml3::domdoc::xmldoc_release;
use crate::msxml3::node::xmlnode_add_ref;
use crate::msxml3::node::xmlnode_release;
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
#[allow(non_snake_case)]
pub struct xmlnodemap {
    pub dispex: DispatchEx,
    pub IXMLDOMNamedNodeMap_iface: IXMLDOMNamedNodeMap,
    pub ISupportErrorInfo_iface: ISupportErrorInfo,
    pub ref_: LONG,
    pub node: xmlNodePtr,
    pub iterator: LONG,
    pub enumvariant: *mut IEnumVARIANT,
    pub funcs: *const nodemap_funcs,
}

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
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMNamedNodeMap)) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT)) != false {
        if (*This).enumvariant.is_null() {
            let hr: HRESULT = create_enumvariant(
                iface as *mut IUnknown,
                (FALSE) as BOOL,
                core::ptr::addr_of!(nodemap_enumvariant),
                core::ptr::addr_of_mut!((*This).enumvariant),
            );
            if hr < 0 {
                return hr;
            }
        }

        return IEnumVARIANT_QueryInterface(
            (*This).enumvariant,
            core::ptr::addr_of!(IID_IEnumVARIANT),
            ppvObject,
        );
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISupportErrorInfo)) != false {
        *ppvObject = core::ptr::addr_of_mut!((*This).ISupportErrorInfo_iface) as *mut core::ffi::c_void;
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMNamedNodeMap_AddRef(iface);

    return S_OK;
}

unsafe extern "system" fn xmlnodemap_AddRef(iface: *mut IXMLDOMNamedNodeMap) -> ULONG {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
    return ref_0;
}
unsafe extern "system" fn xmlnodemap_Release(iface: *mut IXMLDOMNamedNodeMap) -> ULONG {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    let ref_: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut LONG,
    ) as ULONG;

    if ref_ == 0 {
        xmlnode_release((*This).node);
        xmldoc_release((*(*This).node).doc);
        if !(*This).enumvariant.is_null() {
            IEnumVARIANT_Release((*This).enumvariant);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn xmlnodemap_GetTypeInfoCount(
    iface: *mut IXMLDOMNamedNodeMap,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn xmlnodemap_GetTypeInfo(
    iface: *mut IXMLDOMNamedNodeMap,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn xmlnodemap_GetIDsOfNames(
    iface: *mut IXMLDOMNamedNodeMap,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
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
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    return IDispatchEx_Invoke(
        &raw mut (*This).dispex.IDispatchEx_iface,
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

unsafe extern "system" fn xmlnodemap_getNamedItem(
    iface: *mut IXMLDOMNamedNodeMap,
    name: BSTR,
    item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(name as *const WCHAR), item);
    return (*(*This).funcs)
        .get_named_item
        .unwrap_unchecked()((*This).node, name, item);
}

unsafe extern "system" fn xmlnodemap_setNamedItem(
    mut iface: *mut IXMLDOMNamedNodeMap,
    mut newItem: *mut IXMLDOMNode,
    mut namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    WINE_TRACE!("(%p)->(%p %p)\n", This, newItem, namedItem);
    return (*(*This).funcs)
        .set_named_item
        .unwrap_unchecked()((*This).node, newItem, namedItem);
}

unsafe extern "system" fn xmlnodemap_removeNamedItem(
    iface: *mut IXMLDOMNamedNodeMap,
    name: BSTR,
    namedItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);

    return (*(*This).funcs)
        .remove_named_item
        .unwrap_unchecked()((*This).node, name, namedItem);
}

unsafe extern "system" fn xmlnodemap_get_item(
    mut iface: *mut IXMLDOMNamedNodeMap,
    mut index: LONG,
    mut item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    WINE_TRACE!("%p, %ld, %p.\n", iface, index, item);
    return (*(*This).funcs)
        .get_item
        .unwrap_unchecked()((*This).node, index, item);
}
unsafe extern "system" fn xmlnodemap_get_length(
    mut iface: *mut IXMLDOMNamedNodeMap,
    mut length: *mut LONG,
) -> HRESULT {
    let mut This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, length);
    return (*(*This).funcs)
        .get_length
        .unwrap_unchecked()((*This).node, length);
}
unsafe extern "system" fn xmlnodemap_getQualifiedItem(
    mut iface: *mut IXMLDOMNamedNodeMap,
    mut baseName: BSTR,
    mut namespaceURI: BSTR,
    mut item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_w(baseName as *const WCHAR), debugstr_w(namespaceURI as *const WCHAR), item);
    return (*(*This).funcs)
        .get_qualified_item
        .unwrap_unchecked()((*This).node, baseName, namespaceURI, item);
}
unsafe extern "system" fn xmlnodemap_removeQualifiedItem(
    mut iface: *mut IXMLDOMNamedNodeMap,
    mut baseName: BSTR,
    mut namespaceURI: BSTR,
    mut item: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let mut This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    WINE_TRACE!("(%p)->(%s %s %p)\n", This, debugstr_w(baseName as *const WCHAR), debugstr_w(namespaceURI as *const WCHAR), item);
    return (*(*This).funcs)
        .remove_qualified_item
        .unwrap_unchecked()((*This).node, baseName, namespaceURI, item);
}
unsafe extern "system" fn xmlnodemap_nextNode(
    iface: *mut IXMLDOMNamedNodeMap,
    nextItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    WINE_TRACE!("%p, %p, %ld.\n", iface, nextItem, (*This).iterator);
    return (*(*This).funcs)
        .next_node
        .unwrap_unchecked()(
        (*This).node,
        core::ptr::addr_of_mut!((*This).iterator),
        nextItem,
    );
}
unsafe extern "system" fn xmlnodemap_reset(iface: *mut IXMLDOMNamedNodeMap) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    TRACE!("%p, %ld.\n", iface, (*This).iterator);
    (*This).iterator = 0;
    return S_OK;
}

unsafe extern "system" fn xmlnodemap__newEnum(
    iface: *mut IXMLDOMNamedNodeMap,
    enumv: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, enumv);
    return create_enumvariant(
        iface as *mut IUnknown,
        (TRUE) as BOOL,
        core::ptr::addr_of!(nodemap_enumvariant),
        enumv as *mut *mut IEnumVARIANT,
    );
}

unsafe extern "system" fn support_error_QueryInterface(
    iface: *mut ISupportErrorInfo,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut xmlnodemap = impl_from_ISupportErrorInfo(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), ppvObject);
    return IXMLDOMNamedNodeMap_QueryInterface(
        core::ptr::addr_of_mut!((*This).IXMLDOMNamedNodeMap_iface),
        riid,
        ppvObject,
    );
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
    *dispid = (DISPID_DOM_COLLECTION_BASE + (idx) as u32) as DISPID;
    WINE_TRACE!("ret %lx\n", *dispid);
    return S_OK;
}

unsafe extern "C" fn xmlnodemap_invoke(
    mut iface: *mut IUnknown,
    mut id: DISPID,
    mut lcid: LCID,
    mut flags: WORD,
    mut params: *mut DISPPARAMS,
    mut res: *mut VARIANT,
    mut ei: *mut EXCEPINFO,
) -> HRESULT {
    let mut This: *mut xmlnodemap = impl_from_IXMLDOMNamedNodeMap(iface as *mut IXMLDOMNamedNodeMap);
    WINE_TRACE!("%p, %ld, %lx, %x, %p, %p, %p.\n", iface, id, lcid, flags as ::core::ffi::c_int, params, res, ei);
    (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
    (*res).n1.n2.n3.pdispVal = ::core::ptr::null_mut::<IDispatch>();
    if id < (DISPID_DOM_COLLECTION_BASE as DISPID) || id > (DISPID_DOM_COLLECTION_MAX as DISPID) {
        return DISP_E_UNKNOWNNAME;
    }
    match (flags as ::core::ffi::c_int) as u32 {
        INVOKE_PROPERTYGET => {
            let mut disp: *mut IXMLDOMNode = ::core::ptr::null_mut::<IXMLDOMNode>();
            IXMLDOMNamedNodeMap_get_item(
                &raw mut (*This).IXMLDOMNamedNodeMap_iface,
                id as LONG - (DISPID_DOM_COLLECTION_BASE as i32),
                &raw mut disp,
            );
            (*res).n1.n2.n3.pdispVal = disp as *mut IDispatch;
        }
        _ => {
            WINE_FIXME!("unimplemented flags %x\n", flags as ::core::ffi::c_int);
        }
    }
    WINE_TRACE!("ret %p\n", (*res).n1.n2.n3.pdispVal);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_nodemap(node: xmlNodePtr, funcs: *const nodemap_funcs) -> *mut IXMLDOMNamedNodeMap {
    let mut This: *mut xmlnodemap = malloc(core::mem::size_of::<xmlnodemap>()) as *mut xmlnodemap;
    if This.is_null() {
        return core::ptr::null_mut();
    }

    (*This).IXMLDOMNamedNodeMap_iface.lpVtbl = core::ptr::addr_of!(XMLDOMNamedNodeMapVtbl) as *const IXMLDOMNamedNodeMapVtbl;
    (*This).ISupportErrorInfo_iface.lpVtbl = core::ptr::addr_of!(SupportErrorInfoVtbl) as *const ISupportErrorInfoVtbl;
    (*This).node = node;
    (*This).ref_ = 1;
    (*This).iterator = 0;
    (*This).enumvariant = core::ptr::null_mut();
    (*This).funcs = funcs;

    init_dispex(
        core::ptr::addr_of_mut!((*This).dispex),
        core::ptr::addr_of_mut!((*This).IXMLDOMNamedNodeMap_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(xmlnodemap_dispex),
    );

    xmlnode_add_ref(node);
    xmldoc_add_ref((*node).doc as xmlDocPtr);

    return core::ptr::addr_of_mut!((*This).IXMLDOMNamedNodeMap_iface);
}

// COM vtable tables — generated from nodemap.c by vtbl_gen.py
/// nodemap.c:303 `static const IXMLDOMNamedNodeMapVtbl XMLDOMNamedNodeMapVtbl`  (slot order: com-sys/bindgen_i386.rs)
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

/// nodemap.c:356 `static const ISupportErrorInfoVtbl SupportErrorInfoVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static SupportErrorInfoVtbl: ISupportErrorInfoVtbl = ISupportErrorInfoVtbl {
    QueryInterface: Some(support_error_QueryInterface),
    AddRef: Some(support_error_AddRef),
    Release: Some(support_error_Release),
    InterfaceSupportsErrorInfo: Some(support_error_InterfaceSupportsErrorInfo),
};
