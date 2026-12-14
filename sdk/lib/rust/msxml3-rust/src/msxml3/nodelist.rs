use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::node::domnode_addref;
use crate::msxml3::node::domnode_get_first_child;
use crate::msxml3::node::domnode_get_next_sibling;
use crate::msxml3::node::domnode_release;
use crate::msxml3::selection::enumvariant;
use crate::msxml3::dispex::init_dispex;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut nodelist_enumvariant: enumvariant_funcs = unsafe {
    enumvariant_funcs {
        get_item: Some(
            nodelist_get_item as unsafe extern "C" fn(*mut IUnknown, LONG, *mut VARIANT) -> HRESULT,
        ),
        next: None,
    }
};

static mut xmlnodelist_dispex_vtbl: dispex_static_data_vtbl_t = unsafe {
    dispex_static_data_vtbl_t {
        get_dispid: Some(
            xmlnodelist_get_dispid
                as unsafe extern "C" fn(*mut IUnknown, BSTR, DWORD, *mut DISPID) -> HRESULT,
        ),
        invoke: Some(
            xmlnodelist_invoke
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

static mut xmlnodelist_iface_tids: [tid_t; 2] = [IXMLDOMNodeList_tid, NULL_tid];

static mut xmlnodelist_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: &raw const xmlnodelist_dispex_vtbl,
        disp_tid: IXMLDOMNodeList_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const xmlnodelist_iface_tids as *const tid_t,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msxml): debug channel registration, no Rust declaration emitted.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlnodelist {
    pub dispex: DispatchEx,
    pub IXMLDOMNodeList_iface: IXMLDOMNodeList,
    pub refcount: LONG,
    pub parent: *mut domnode,
    pub current: *mut domnode,
    pub enumvariant: *mut IEnumVARIANT,
}

unsafe extern "C" fn nodelist_get_item(iface: *mut IUnknown, index: LONG, item: *mut VARIANT) -> HRESULT {
    (*item).n1.n2.vt = VT_DISPATCH as VARTYPE;
    return IXMLDOMNodeList_get_item(
        iface as *mut IXMLDOMNodeList,
        index,
        &raw mut (*item).n1.n2.n3.pdispVal as *mut *mut IXMLDOMNode,
    );
}

unsafe extern "C" fn impl_from_IXMLDOMNodeList(
    iface: *mut IXMLDOMNodeList,
) -> *mut xmlnodelist {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(xmlnodelist, IXMLDOMNodeList_iface) as ULONG_PTR,
    ) as *mut xmlnodelist;
}
unsafe extern "system" fn xmlnodelist_QueryInterface(
    iface: *mut IXMLDOMNodeList,
    riid: *const IID,
    ppvObject: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);

    if ppvObject.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IXMLDOMNodeList)
    {
        *ppvObject = iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IEnumVARIANT) {
        if (*list).enumvariant.is_null() {
            let hr: HRESULT = create_enumvariant(
                iface as *mut IUnknown,
                (FALSE) as BOOL,
                &raw const nodelist_enumvariant,
                &raw mut (*list).enumvariant,
            );
            if hr < 0 {
                return hr;
            }
        }

        return IEnumVARIANT_QueryInterface(
            (*list).enumvariant,
            &raw const IID_IEnumVARIANT,
            ppvObject,
        );
    } else if dispex_query_interface(&raw mut (*list).dispex, riid, ppvObject) != 0 {
        return if !(*ppvObject).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppvObject = NULL;
        return E_NOINTERFACE;
    }

    IXMLDOMNodeList_AddRef(iface);

    S_OK
}

unsafe extern "system" fn xmlnodelist_AddRef(iface: *mut IXMLDOMNodeList) -> ULONG {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*list).refcount)) as ULONG;

    return refcount;
}

unsafe extern "C" fn xmlnode_list_release_current(list: *mut xmlnodelist) {
    if !(*list).current.is_null() && (*list).current != (*list).parent {
        domnode_release((*list).current);
    }
    (*list).current = core::ptr::null_mut();
}
unsafe extern "system" fn xmlnodelist_Release(iface: *mut IXMLDOMNodeList) -> ULONG {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*list).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        xmlnode_list_release_current(list);
        domnode_release((*list).parent);
        if !(*list).enumvariant.is_null() {
            IEnumVARIANT_Release((*list).enumvariant);
        }
        free(list as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn xmlnodelist_GetTypeInfoCount(
    iface: *mut IXMLDOMNodeList,
    count: *mut UINT,
) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*list).dispex.IDispatchEx_iface, count);
}

unsafe extern "system" fn xmlnodelist_GetTypeInfo(
    iface: *mut IXMLDOMNodeList,
    index: UINT,
    lcid: LCID,
    ti: *mut *mut ITypeInfo,
) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*list).dispex.IDispatchEx_iface), index, lcid, ti);
}
unsafe extern "system" fn xmlnodelist_GetIDsOfNames(
    iface: *mut IXMLDOMNodeList,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*list).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn xmlnodelist_Invoke(
    iface: *mut IXMLDOMNodeList,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    result: *mut VARIANT,
    ei: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    return IDispatchEx_Invoke(
        &raw mut (*list).dispex.IDispatchEx_iface,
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
unsafe extern "system" fn xmlnodelist_get_item(
    iface: *mut IXMLDOMNodeList,
    index: LONG,
    node: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    let mut p: *mut list = core::ptr::null_mut();
    let mut i: LONG = 0;

    if node.is_null() {
        return E_INVALIDARG;
    }

    *node = core::ptr::null_mut();

    if index < 0 {
        return S_FALSE;
    }

    p = list_head(core::ptr::addr_of_mut!((*(*list).parent).children));
    while !p.is_null() {
        let fresh = i;
        i = i + 1;
        if fresh == index {
            break;
        }
        p = list_next(core::ptr::addr_of_mut!((*(*list).parent).children), p);
    }
    if p.is_null() {
        return S_FALSE;
    }

    return create_node(
        (p as *mut u8).offset(-(core::mem::offset_of!(domnode, entry) as isize)) as *mut domnode,
        node,
    );
}
unsafe extern "system" fn xmlnodelist_get_length(
    iface: *mut IXMLDOMNodeList,
    length: *mut LONG,
) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);

    if length.is_null() {
        return E_INVALIDARG;
    }

    *length = list_count(&raw mut (*(*list).parent).children) as LONG;
    return S_OK;
}
unsafe extern "system" fn xmlnodelist_nextNode(iface: *mut IXMLDOMNodeList, node: *mut *mut IXMLDOMNode) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    let mut hr: HRESULT;

    if node.is_null() {
        return E_INVALIDARG;
    }

    *node = core::ptr::null_mut();

    /* First iteration */
    if (*list).current == (*list).parent {
        (*list).current = domnode_get_first_child((*list).parent);
        if !(*list).current.is_null() {
            domnode_addref((*list).current);
        }
    }

    if (*list).current.is_null() {
        return S_FALSE;
    }

    hr = create_node((*list).current, node);
    domnode_release((*list).current);
    (*list).current = domnode_get_next_sibling((*list).current);
    if !(*list).current.is_null() {
        domnode_addref((*list).current);
    }

    return hr;
}
unsafe extern "system" fn xmlnodelist_reset(iface: *mut IXMLDOMNodeList) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    xmlnode_list_release_current(list);
    (*list).current = (*list).parent;
    S_OK
}
unsafe extern "system" fn xmlnodelist__newEnum(iface: *mut IXMLDOMNodeList, enumv: *mut *mut IUnknown) -> HRESULT {
    return create_enumvariant(iface as *mut IUnknown, (TRUE) as BOOL, &raw const nodelist_enumvariant, enumv as *mut *mut IEnumVARIANT);
}

unsafe extern "C" fn xmlnodelist_get_dispid(iface: *mut IUnknown, name: BSTR, flags: DWORD, dispid: *mut DISPID) -> HRESULT {
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut idx: core::ffi::c_int = 0;
    ptr = name as *mut WCHAR;
    while *ptr as core::ffi::c_int >= '0' as i32 && *ptr as core::ffi::c_int <= '9' as i32 {
        idx = idx * 10 + (*ptr as core::ffi::c_int - '0' as i32);
        ptr = ptr.offset(1);
    }
    if *ptr != 0 {
        return DISP_E_UNKNOWNNAME;
    }
    *dispid = (DISPID_DOM_COLLECTION_BASE + (idx as u32)) as DISPID;
    WINE_TRACE!("ret %lx\n", *dispid);
    return S_OK;
}

unsafe extern "C" fn xmlnodelist_invoke(
    iface: *mut IUnknown,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
) -> HRESULT {
    let list: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface as *mut IXMLDOMNodeList);

    if id >= (DISPID_DOM_COLLECTION_BASE as DISPID) && id <= (DISPID_DOM_COLLECTION_MAX as DISPID) {
        match (flags) as u32 {
            DISPATCH_PROPERTYGET => {
                let mut disp: *mut IXMLDOMNode = core::ptr::null_mut();

                (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
                IXMLDOMNodeList_get_item(
                    core::ptr::addr_of_mut!((*list).IXMLDOMNodeList_iface),
                    id - (DISPID_DOM_COLLECTION_BASE as DISPID),
                    &mut disp,
                );
                (*res).n1.n2.n3.pdispVal = disp as *mut IDispatch;
            }
            _ => {}
        }
    } else if id == (DISPID_VALUE as DISPID) {
        match flags {
            x if x == (DISPATCH_METHOD | DISPATCH_PROPERTYGET) as WORD
                || x == DISPATCH_PROPERTYGET as WORD
                || x == DISPATCH_METHOD as WORD =>
            {
                let mut item: *mut IXMLDOMNode = core::ptr::null_mut();
                let mut index: VARIANT = core::mem::zeroed();
                let mut hr: HRESULT;

                if (*params).cArgs - (*params).cNamedArgs != 1 {
                    return DISP_E_BADPARAMCOUNT;
                }

                VariantInit(&mut index);
                hr = VariantChangeType(
                    &mut index,
                    (*params).rgvarg,
                    0,
                    (VT_I4 as u16),
                );
                if hr < 0 {
                    return hr;
                }

                IXMLDOMNodeList_get_item(
                    core::ptr::addr_of_mut!((*list).IXMLDOMNodeList_iface),
                    index.n1.n2.n3.lVal,
                    &mut item,
                );
                (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
                (*res).n1.n2.n3.pdispVal = item as *mut IDispatch;
            }
            _ => {}
        }
    } else {
        return DISP_E_UNKNOWNNAME;
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn create_children_nodelist(
    node: *mut domnode,
    list: *mut *mut IXMLDOMNodeList,
) -> HRESULT {
    let mut object: *mut xmlnodelist = core::ptr::null_mut::<xmlnodelist>();
    object = calloc(1, (core::mem::size_of::<xmlnodelist>()) as _) as *mut xmlnodelist;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).IXMLDOMNodeList_iface.lpVtbl = &raw const xmlnodelist_vtbl as *const IXMLDOMNodeListVtbl;
    (*object).refcount = 1;
    (*object).parent = domnode_addref(node);
    (*object).current = (*object).parent;
    init_dispex(
        &raw mut (*object).dispex,
        &raw mut (*object).IXMLDOMNodeList_iface as *mut IUnknown,
        &raw mut xmlnodelist_dispex,
    );
    *list = &raw mut (*object).IXMLDOMNodeList_iface;
    return S_OK;
}

// COM vtable tables — generated from nodelist.c by vtbl_gen.py
/// nodelist.c:275 `static const IXMLDOMNodeListVtbl xmlnodelist_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static xmlnodelist_vtbl: IXMLDOMNodeListVtbl = IXMLDOMNodeListVtbl {
    QueryInterface: Some(xmlnodelist_QueryInterface),
    AddRef: Some(xmlnodelist_AddRef),
    Release: Some(xmlnodelist_Release),
    GetTypeInfoCount: Some(xmlnodelist_GetTypeInfoCount),
    GetTypeInfo: Some(xmlnodelist_GetTypeInfo),
    GetIDsOfNames: Some(xmlnodelist_GetIDsOfNames),
    Invoke: Some(xmlnodelist_Invoke),
    get_item: Some(xmlnodelist_get_item),
    get_length: Some(xmlnodelist_get_length),
    nextNode: Some(xmlnodelist_nextNode),
    reset: Some(xmlnodelist_reset),
    _newEnum: Some(xmlnodelist__newEnum),
};
