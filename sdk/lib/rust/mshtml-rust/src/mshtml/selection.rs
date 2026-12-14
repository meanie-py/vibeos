use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLSelectionObject_iface_tids: [tid_t; 3] = [
    IHTMLSelectionObject_tid,
    IHTMLSelectionObject2_tid,
    NULL_tid,
];

static mut HTMLSelectionObject_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IHTMLSelectionObject_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLSelectionObject_iface_tids as *const tid_t,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct HTMLSelectionObject {
    pub dispex: DispatchEx,
    pub IHTMLSelectionObject_iface: IHTMLSelectionObject,
    pub IHTMLSelectionObject2_iface: IHTMLSelectionObject2,

    pub ref_: LONG,

    pub nsselection: *mut nsISelection,
    pub doc: *mut HTMLDocumentNode,

    pub entry: list,
}

// TRACE block elided: the C source has no trace statement at this point (blank line).

unsafe extern "system" fn HTMLSelectionObject_QueryInterface(
    iface: *mut IHTMLSelectionObject,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).IHTMLSelectionObject_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatch, riid) != false {
        *ppv = &raw mut (*This).IHTMLSelectionObject_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IHTMLSelectionObject, riid) != false {
        *ppv = &raw mut (*This).IHTMLSelectionObject_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IHTMLSelectionObject2, riid) != false {
        *ppv = &raw mut (*This).IHTMLSelectionObject2_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!(
            "(%p)->(%s %p)\n",
            This,
            debugstr_guid(riid),
            ppv
        );
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLSelectionObject_AddRef(mut iface: *mut IHTMLSelectionObject) -> ULONG {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLSelectionObject_Release(mut iface: *mut IHTMLSelectionObject) -> ULONG {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    if ref_0 == 0 {
        if !(*This).nsselection.is_null() {
            nsISelection_Release((*This).nsselection);
        }
        if !(*This).doc.is_null() {
            list_remove(core::ptr::addr_of_mut!((*This).entry));
        }
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLSelectionObject_GetTypeInfoCount(iface: *mut IHTMLSelectionObject, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLSelectionObject_GetTypeInfo(iface: *mut IHTMLSelectionObject, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLSelectionObject_GetIDsOfNames(
    iface: *mut IHTMLSelectionObject,
    riid: REFIID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLSelectionObject_Invoke(
    iface: *mut IHTMLSelectionObject,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);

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

unsafe extern "system" fn HTMLSelectionObject_createRange(iface: *mut IHTMLSelectionObject, range: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);
    let mut range_obj: *mut IHTMLTxtRange = core::ptr::null_mut();
    let mut nsrange: *mut nsIDOMRange = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if !(*This).nsselection.is_null() {
        let mut nsrange_cnt: LONG = 0;
        let mut nsres: nsresult;

        nsISelection_GetRangeCount((*This).nsselection, core::ptr::addr_of_mut!(nsrange_cnt));
        if nsrange_cnt == 0 {
            let mut nsbody: *mut nsIDOMHTMLElement = core::ptr::null_mut();

            if (*(*This).doc).nsdoc.is_null() {
                WARN!("nsdoc is NULL\n");
                return E_UNEXPECTED;
            }

            nsres = nsIDOMHTMLDocument_GetBody((*(*This).doc).nsdoc, core::ptr::addr_of_mut!(nsbody));
            if NS_FAILED!(nsres) || nsbody.is_null() {
                ERR!("Could not get body: %08x\n", nsres);
                return E_FAIL;
            }

            nsres = nsISelection_Collapse((*This).nsselection, nsbody as *mut nsIDOMNode, 0);
            nsIDOMHTMLElement_Release(nsbody);
            if NS_FAILED!(nsres) {
                ERR!("Collapse failed: %08x\n", nsres);
            }
        } else if nsrange_cnt > 1 {
            // empty body (FIXME in C source)
        }

        nsres = nsISelection_GetRangeAt((*This).nsselection, 0, core::ptr::addr_of_mut!(nsrange));
        if NS_FAILED!(nsres) {
            ERR!("GetRangeAt failed: %08x\n", nsres);
        }
    }

    hres = HTMLTxtRange_Create((*This).doc, nsrange, core::ptr::addr_of_mut!(range_obj));

    if !nsrange.is_null() {
        nsIDOMRange_Release(nsrange);
    }
    *range = range_obj as *mut IDispatch;
    return hres;
}

unsafe extern "system" fn HTMLSelectionObject_empty(iface: *mut IHTMLSelectionObject) -> HRESULT {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLSelectionObject_clear(iface: *mut IHTMLSelectionObject) -> HRESULT {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);
    WINE_FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLSelectionObject_get_type(iface: *mut IHTMLSelectionObject, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject(iface);
    let mut collapsed: cpp_bool = (TRUE) as cpp_bool;

    static wszNone: [u16; 5] = [0x004Eu16, 0x006F, 0x006E, 0x0065, 0x0000];
    static wszText: [u16; 5] = [0x0054u16, 0x0065, 0x0078, 0x0074, 0x0000];

    if !(*This).nsselection.is_null() {
        nsISelection_GetIsCollapsed((*This).nsselection, core::ptr::addr_of_mut!(collapsed));
    }

    *p = SysAllocString(if collapsed as i32 != 0 {
        core::ptr::addr_of!(wszNone) as *const u16
    } else {
        core::ptr::addr_of!(wszText) as *const u16
    });

    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLSelectionObject2(
    iface: *mut IHTMLSelectionObject2,
) -> *mut HTMLSelectionObject {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLSelectionObject, IHTMLSelectionObject2_iface)) as *mut HTMLSelectionObject
}
unsafe extern "system" fn HTMLSelectionObject2_QueryInterface(iface: *mut IHTMLSelectionObject2, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject2(iface);

    return IHTMLSelectionObject_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLSelectionObject_iface), riid, ppv);
}
unsafe extern "system" fn HTMLSelectionObject2_AddRef(iface: *mut IHTMLSelectionObject2) -> ULONG {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject2(iface);

    return IHTMLSelectionObject_AddRef(core::ptr::addr_of_mut!((*This).IHTMLSelectionObject_iface));
}

unsafe extern "system" fn HTMLSelectionObject2_Release(iface: *mut IHTMLSelectionObject2) -> ULONG {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject2(iface);

    return IHTMLSelectionObject_Release(core::ptr::addr_of_mut!((*This).IHTMLSelectionObject_iface));
}
unsafe extern "system" fn HTMLSelectionObject2_GetTypeInfoCount(
    mut iface: *mut IHTMLSelectionObject2,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject2(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLSelectionObject2_GetTypeInfo(iface: *mut IHTMLSelectionObject2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject2(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLSelectionObject2_GetIDsOfNames(
    iface: *mut IHTMLSelectionObject2,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject2(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLSelectionObject2_Invoke(
    iface: *mut IHTMLSelectionObject2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject2(iface);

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

unsafe extern "system" fn HTMLSelectionObject2_createRangeCollection(
    iface: *mut IHTMLSelectionObject2,
    rangeCollection: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject2(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, rangeCollection);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLSelectionObject2_get_typeDetail(iface: *mut IHTMLSelectionObject2, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLSelectionObject = impl_from_IHTMLSelectionObject2(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLSelectionObject_Create(
    doc: *mut HTMLDocumentNode,
    nsselection: *mut nsISelection,
    ret: *mut *mut IHTMLSelectionObject,
) -> HRESULT {
    let mut selection: *mut HTMLSelectionObject = core::ptr::null_mut::<HTMLSelectionObject>();

    selection = heap_alloc(core::mem::size_of::<HTMLSelectionObject>() as size_t) as *mut HTMLSelectionObject;
    if selection.is_null() {
        return E_OUTOFMEMORY;
    }

    init_dispex(
        core::ptr::addr_of_mut!((*selection).dispex),
        core::ptr::addr_of_mut!((*selection).IHTMLSelectionObject_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLSelectionObject_dispex),
    );

    (*selection).IHTMLSelectionObject_iface.lpVtbl = core::ptr::addr_of!(HTMLSelectionObjectVtbl);
    (*selection).IHTMLSelectionObject2_iface.lpVtbl = core::ptr::addr_of!(HTMLSelectionObject2Vtbl);
    (*selection).ref_ = 1;
    (*selection).nsselection = nsselection;

    (*selection).doc = doc;
    list_add_head(
        core::ptr::addr_of_mut!((*doc).selection_list),
        core::ptr::addr_of_mut!((*selection).entry),
    );

    *ret = core::ptr::addr_of_mut!((*selection).IHTMLSelectionObject_iface);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn detach_selection(This: *mut HTMLDocumentNode) {
    let mut iter: *mut HTMLSelectionObject = ::core::ptr::null_mut::<HTMLSelectionObject>();
    iter = ((*This).selection_list.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(HTMLSelectionObject, entry) as isize),
    ) as *mut HTMLSelectionObject;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!((*This).selection_list) {
        (*iter).doc = core::ptr::null_mut::<HTMLDocumentNode>();
        iter = ((*iter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(HTMLSelectionObject, entry) as isize),
        ) as *mut HTMLSelectionObject;
    }
}

// COM vtable tables — generated from selection.c by vtbl_gen.py
/// selection.c:213 `static const IHTMLSelectionObjectVtbl HTMLSelectionObjectVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLSelectionObjectVtbl: IHTMLSelectionObjectVtbl = IHTMLSelectionObjectVtbl {
    QueryInterface: Some(HTMLSelectionObject_QueryInterface),
    AddRef: Some(HTMLSelectionObject_AddRef),
    Release: Some(HTMLSelectionObject_Release),
    GetTypeInfoCount: Some(HTMLSelectionObject_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLSelectionObject_GetTypeInfo),
    GetIDsOfNames: Some(HTMLSelectionObject_GetIDsOfNames),
    Invoke: Some(HTMLSelectionObject_Invoke),
    createRange: Some(HTMLSelectionObject_createRange),
    empty: Some(HTMLSelectionObject_empty),
    clear: Some(HTMLSelectionObject_clear),
    get_type: Some(HTMLSelectionObject_get_type),
};

/// selection.c:301 `static const IHTMLSelectionObject2Vtbl HTMLSelectionObject2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLSelectionObject2Vtbl: IHTMLSelectionObject2Vtbl = IHTMLSelectionObject2Vtbl {
    QueryInterface: Some(HTMLSelectionObject2_QueryInterface),
    AddRef: Some(HTMLSelectionObject2_AddRef),
    Release: Some(HTMLSelectionObject2_Release),
    GetTypeInfoCount: Some(HTMLSelectionObject2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLSelectionObject2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLSelectionObject2_GetIDsOfNames),
    Invoke: Some(HTMLSelectionObject2_Invoke),
    createRangeCollection: Some(HTMLSelectionObject2_createRangeCollection),
    get_typeDetail: Some(HTMLSelectionObject2_get_typeDetail),
};

unsafe fn impl_from_IHTMLSelectionObject(iface: *mut IHTMLSelectionObject) -> *mut HTMLSelectionObject {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLSelectionObject, IHTMLSelectionObject_iface)) as *mut HTMLSelectionObject
}
