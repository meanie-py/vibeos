use crate::msxml3::node::create_node;
use crate::msxml3::dispex::dispex_query_interface;
use crate::msxml3::dispex::init_dispex;
use crate::msxml3::domdoc::xmldoc_add_ref;
use crate::msxml3::domdoc::xmldoc_release;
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

#[repr(C)]
pub struct xmlnodelist {
    pub dispex: DispatchEx,
    pub IXMLDOMNodeList_iface: IXMLDOMNodeList,
    pub ref_: LONG,
    pub parent: xmlNodePtr,
    pub current: xmlNodePtr,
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
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);

    if ppvObject.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IXMLDOMNodeList))
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT)) {
        if (*This).enumvariant.is_null() {
            let hr: HRESULT = create_enumvariant(
                iface as *mut IUnknown,
                (FALSE) as BOOL,
                core::ptr::addr_of!(nodelist_enumvariant),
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
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IXMLDOMNodeList_AddRef(iface);

    S_OK
}
unsafe extern "system" fn xmlnodelist_AddRef(mut iface: *mut IXMLDOMNodeList) -> ULONG {
    let mut This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut LONG,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn xmlnodelist_Release(iface: *mut IXMLDOMNodeList) -> ULONG {
    let This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_0 == 0 {
        xmldoc_release((*(*This).parent).doc as xmlDocPtr);
        if !(*This).enumvariant.is_null() {
            IEnumVARIANT_Release((*This).enumvariant);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn xmlnodelist_GetTypeInfoCount(
    mut iface: *mut IXMLDOMNodeList,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    return IDispatchEx_GetTypeInfoCount(&raw mut (*This).dispex.IDispatchEx_iface, pctinfo);
}
unsafe extern "system" fn xmlnodelist_GetTypeInfo(
    mut iface: *mut IXMLDOMNodeList,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn xmlnodelist_GetIDsOfNames(
    iface: *mut IXMLDOMNodeList,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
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
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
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

unsafe extern "system" fn xmlnodelist_get_item(
    iface: *mut IXMLDOMNodeList,
    index: LONG,
    listItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    WINE_TRACE!("%p, %ld, %p.\n", iface, index, listItem);
    let This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    let mut curr: xmlNodePtr = core::ptr::null_mut();
    let mut nodeIndex: LONG = 0;

    if listItem.is_null() {
        return E_INVALIDARG;
    }

    *listItem = core::ptr::null_mut();

    if index < 0 {
        return S_FALSE;
    }

    curr = (*(*This).parent).children as xmlNodePtr;
    while !curr.is_null() {
        let fresh15 = nodeIndex;
        nodeIndex = nodeIndex + 1;
        if fresh15 == index {
            break;
        }
        curr = (*curr).next as xmlNodePtr;
    }
    if curr.is_null() {
        return S_FALSE;
    }

    *listItem = create_node(curr);

    return S_OK;
}

unsafe extern "system" fn xmlnodelist_get_length(
    iface: *mut IXMLDOMNodeList,
    listLength: *mut LONG,
) -> HRESULT {
    let mut curr: xmlNodePtr = core::ptr::null_mut();
    let mut nodeCount: LONG = 0;

    let This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);

    if listLength.is_null() {
        return E_INVALIDARG;
    }

    curr = (*(*This).parent).children as xmlNodePtr;
    while !curr.is_null() {
        nodeCount += 1;
        curr = (*curr).next as xmlNodePtr;
    }

    *listLength = nodeCount;
    return S_OK;
}

unsafe extern "system" fn xmlnodelist_nextNode(
    iface: *mut IXMLDOMNodeList,
    nextItem: *mut *mut IXMLDOMNode,
) -> HRESULT {
    let This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);

    if nextItem.is_null() {
        return E_INVALIDARG;
    }

    *nextItem = core::ptr::null_mut::<IXMLDOMNode>();

    if (*This).current.is_null() {
        return S_FALSE;
    }

    *nextItem = create_node((*This).current);
    (*This).current = (*(*This).current).next;
    return S_OK;
}

unsafe extern "system" fn xmlnodelist_reset(iface: *mut IXMLDOMNodeList) -> HRESULT {
    let This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);

    (*This).current = (*(*This).parent).children;
    return S_OK;
}

unsafe extern "system" fn xmlnodelist__newEnum(
    iface: *mut IXMLDOMNodeList,
    enumv: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface);
    return create_enumvariant(iface as *mut IUnknown, (TRUE) as BOOL, core::ptr::addr_of!(nodelist_enumvariant), enumv as *mut *mut IEnumVARIANT);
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
    *dispid = (DISPID_DOM_COLLECTION_BASE + (idx) as u32) as DISPID;
    WINE_TRACE!("ret %lx\n", *dispid);
    return S_OK;
}

unsafe extern "C" fn xmlnodelist_invoke(
    mut iface: *mut IUnknown,
    mut id: DISPID,
    mut lcid: LCID,
    mut flags: WORD,
    mut params: *mut DISPPARAMS,
    mut res: *mut VARIANT,
    mut ei: *mut EXCEPINFO,
) -> HRESULT {
    let mut This: *mut xmlnodelist = impl_from_IXMLDOMNodeList(iface as *mut IXMLDOMNodeList);
    TRACE!(
        "%p, %ld, %lx, %x, %p, %p, %p.\n",
        iface,
        id,
        lcid,
        flags as c_int,
        params,
        res,
        ei
    );

    if id >= (DISPID_DOM_COLLECTION_BASE as DISPID) && id <= (DISPID_DOM_COLLECTION_MAX as DISPID) {
        match (flags as c_int) as u32 {
            DISPATCH_PROPERTYGET => {
                let mut disp: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();

                (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
                IXMLDOMNodeList_get_item(
                    core::ptr::addr_of_mut!((*This).IXMLDOMNodeList_iface),
                    id - (DISPID_DOM_COLLECTION_BASE as DISPID),
                    core::ptr::addr_of_mut!(disp),
                );
                (*res).n1.n2.n3.pdispVal = disp as *mut IDispatch;
                // break
            }
            _ => {
                // break
            }
        }
    } else if id == (DISPID_VALUE as DISPID) {
        match (flags as c_int) as u32 {
            fl if (fl) as u32 == (DISPATCH_METHOD | DISPATCH_PROPERTYGET)
                || (fl) as u32 == DISPATCH_PROPERTYGET
                || (fl) as u32 == DISPATCH_METHOD =>
            {
                let mut item: *mut IXMLDOMNode = core::ptr::null_mut::<IXMLDOMNode>();
                let mut index: VARIANT = core::mem::zeroed::<VARIANT>();
                let mut hr: HRESULT = 0;

                if (*params).cArgs.wrapping_sub((*params).cNamedArgs) != 1 as UINT {
                    return DISP_E_BADPARAMCOUNT;
                }

                VariantInit(core::ptr::addr_of_mut!(index));
                hr = VariantChangeType(
                    core::ptr::addr_of_mut!(index),
                    (*params).rgvarg,
                    0 as USHORT,
                    VT_I4 as VARTYPE,
                );
                if hr < 0 {
                    FIXME!(
                        "failed to convert arg, %s\n",
                        debugstr_variant((*params).rgvarg)
                    );
                    return hr;
                }

                IXMLDOMNodeList_get_item(
                    core::ptr::addr_of_mut!((*This).IXMLDOMNodeList_iface),
                    index.n1.n2.n3.lVal,
                    core::ptr::addr_of_mut!(item),
                );
                (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
                (*res).n1.n2.n3.pdispVal = item as *mut IDispatch;
                // break
            }
            _ => {
                FIXME!("DISPID_VALUE: unimplemented flags %x\n", flags as c_int);
                // break
            }
        }
    } else {
        return DISP_E_UNKNOWNNAME;
    }

    TRACE!("ret %p\n", (*res).n1.n2.n3.pdispVal);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_children_nodelist(node: xmlNodePtr) -> *mut IXMLDOMNodeList {
    let mut This: *mut xmlnodelist = core::ptr::null_mut::<xmlnodelist>();
    This = malloc(core::mem::size_of::<xmlnodelist>() as size_t) as *mut xmlnodelist;
    if This.is_null() {
        return core::ptr::null_mut::<IXMLDOMNodeList>();
    }
    (*This).IXMLDOMNodeList_iface.lpVtbl = core::ptr::addr_of!(xmlnodelist_vtbl) as *const IXMLDOMNodeListVtbl;
    (*This).ref_ = 1 as LONG;
    (*This).parent = node;
    (*This).current = (*node).children as xmlNodePtr;
    (*This).enumvariant = core::ptr::null_mut::<IEnumVARIANT>();
    xmldoc_add_ref((*node).doc as xmlDocPtr);

    init_dispex(
        core::ptr::addr_of_mut!((*This).dispex),
        core::ptr::addr_of_mut!((*This).IXMLDOMNodeList_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(xmlnodelist_dispex),
    );

    return core::ptr::addr_of_mut!((*This).IXMLDOMNodeList_iface);
}

// COM vtable tables — generated from nodelist.c by vtbl_gen.py
/// nodelist.c:300 `static const IXMLDOMNodeListVtbl xmlnodelist_vtbl`  (slot order: com-sys/bindgen_i386.rs)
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
