use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLStyleSheetRulesCollection_iface_tids: [tid_t; 2] =
    [IHTMLStyleSheetRulesCollection_tid, NULL_tid];

static mut HTMLStyleSheetRulesCollection_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLStyleSheetRulesCollection_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLStyleSheetRulesCollection_iface_tids as *const tid_t,
    }
};

static mut HTMLStyleSheetsCollection_iface_tids: [tid_t; 2] =
    [IHTMLStyleSheetsCollection_tid, NULL_tid];

static mut HTMLStyleSheetsCollection_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLStyleSheetsCollection_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLStyleSheetsCollection_iface_tids as *const tid_t,
    }
};

static mut HTMLStyleSheet_iface_tids: [tid_t; 2] = [IHTMLStyleSheet_tid, NULL_tid];

static mut HTMLStyleSheet_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLStyleSheet_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLStyleSheet_iface_tids as *const tid_t,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct HTMLStyleSheet {
    pub dispex: DispatchEx,
    pub IHTMLStyleSheet_iface: IHTMLStyleSheet,
    pub ref_: LONG,
    pub nsstylesheet: *mut nsIDOMCSSStyleSheet,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct HTMLStyleSheetsCollection {
    pub dispex: DispatchEx,
    pub IHTMLStyleSheetsCollection_iface: IHTMLStyleSheetsCollection,
    pub ref_: LONG,
    pub nslist: *mut nsIDOMStyleSheetList,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct HTMLStyleSheetRulesCollection {
    pub dispex: DispatchEx,
    pub IHTMLStyleSheetRulesCollection_iface: IHTMLStyleSheetRulesCollection,
    pub ref_: LONG,
    pub nslist: *mut nsIDOMCSSRuleList,
}
unsafe extern "system" fn HTMLStyleSheetRulesCollection_QueryInterface(
    iface: *mut IHTMLStyleSheetRulesCollection,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLStyleSheetRulesCollection = impl_from_IHTMLStyleSheetRulesCollection(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).IHTMLStyleSheetRulesCollection_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IHTMLStyleSheetRulesCollection, riid) != false {
        *ppv = &raw mut (*This).IHTMLStyleSheetRulesCollection_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLStyleSheetRulesCollection_AddRef(
    iface: *mut IHTMLStyleSheetRulesCollection,
) -> ULONG {
    let This: *mut HTMLStyleSheetRulesCollection =
        impl_from_IHTMLStyleSheetRulesCollection(iface) as *mut HTMLStyleSheetRulesCollection;
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        TRACE!("(%p) ref=%d\n", This, ref_);
    }
    return ref_ as ULONG;
}
unsafe extern "system" fn HTMLStyleSheetRulesCollection_Release(iface: *mut IHTMLStyleSheetRulesCollection) -> ULONG {
    let This: *mut HTMLStyleSheetRulesCollection = impl_from_IHTMLStyleSheetRulesCollection(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        if !(*This).nslist.is_null() {
            nsIDOMCSSRuleList_Release((*This).nslist);
        }
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLStyleSheetRulesCollection_GetTypeInfoCount(
    iface: *mut IHTMLStyleSheetRulesCollection,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLStyleSheetRulesCollection = impl_from_IHTMLStyleSheetRulesCollection(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLStyleSheetRulesCollection_GetTypeInfo(iface: *mut IHTMLStyleSheetRulesCollection, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLStyleSheetRulesCollection = impl_from_IHTMLStyleSheetRulesCollection(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLStyleSheetRulesCollection_GetIDsOfNames(iface: *mut IHTMLStyleSheetRulesCollection, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLStyleSheetRulesCollection = impl_from_IHTMLStyleSheetRulesCollection(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLStyleSheetRulesCollection_Invoke(
    iface: *mut IHTMLStyleSheetRulesCollection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheetRulesCollection = impl_from_IHTMLStyleSheetRulesCollection(iface);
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

unsafe extern "system" fn HTMLStyleSheetRulesCollection_get_length(iface: *mut IHTMLStyleSheetRulesCollection, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLStyleSheetRulesCollection = impl_from_IHTMLStyleSheetRulesCollection(iface);
    let mut len: UINT32 = 0;

    if !(*This).nslist.is_null() {
        let mut nsres: nsresult = 0;

        nsres = nsIDOMCSSRuleList_GetLength((*This).nslist, core::ptr::addr_of_mut!(len));
        if NS_FAILED!(nsres) {
            ERR!("GetLength failed: %08x\n", nsres);
        }
    }

    *p = len as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLStyleSheetRulesCollection_item(iface: *mut IHTMLStyleSheetRulesCollection, index: LONG, ppHTMLStyleSheetRule: *mut *mut IHTMLStyleSheetRule) -> HRESULT {
    let mut This: *mut HTMLStyleSheetRulesCollection = impl_from_IHTMLStyleSheetRulesCollection(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, index, ppHTMLStyleSheetRule);
    return E_NOTIMPL;
}

unsafe extern "C" fn HTMLStyleSheetRulesCollection_Create(
    mut nslist: *mut nsIDOMCSSRuleList,
) -> *mut IHTMLStyleSheetRulesCollection {
    let mut ret: *mut HTMLStyleSheetRulesCollection = core::ptr::null_mut();
    ret = heap_alloc(core::mem::size_of::<HTMLStyleSheetRulesCollection>() as size_t)
        as *mut HTMLStyleSheetRulesCollection;
    (*ret).IHTMLStyleSheetRulesCollection_iface.lpVtbl = &raw const HTMLStyleSheetRulesCollectionVtbl;
    (*ret).ref_ = 1 as LONG;
    (*ret).nslist = nslist;
    init_dispex(
        &raw mut (*ret).dispex,
        &raw mut (*ret).IHTMLStyleSheetRulesCollection_iface as *mut IUnknown,
        &raw mut HTMLStyleSheetRulesCollection_dispex,
    );
    if !nslist.is_null() {
        nsIDOMCSSRuleList_AddRef(nslist);
    }
    return &raw mut (*ret).IHTMLStyleSheetRulesCollection_iface;
}

unsafe extern "C" fn impl_from_IHTMLStyleSheetsCollection(
    iface: *mut IHTMLStyleSheetsCollection,
) -> *mut HTMLStyleSheetsCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyleSheetsCollection, IHTMLStyleSheetsCollection_iface)) as *mut HTMLStyleSheetsCollection
}

unsafe extern "system" fn HTMLStyleSheetsCollection_QueryInterface(iface: *mut IHTMLStyleSheetsCollection, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyleSheetsCollection_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IDispatch), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyleSheetsCollection_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IHTMLStyleSheetsCollection), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLStyleSheetsCollection_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("unsupported %s\n", debugstr_mshtml_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLStyleSheetsCollection_AddRef(
    mut iface: *mut IHTMLStyleSheetsCollection,
) -> ULONG {
    let mut This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as ULONG;
}
unsafe extern "system" fn HTMLStyleSheetsCollection_Release(iface: *mut IHTMLStyleSheetsCollection) -> ULONG {
    let This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        if !(*This).nslist.is_null() {
            nsIDOMStyleSheetList_Release((*This).nslist);
        }
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn HTMLStyleSheetsCollection_GetTypeInfoCount(
    iface: *mut IHTMLStyleSheetsCollection,
    pctinfo: *mut UINT32,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLStyleSheetsCollection_GetTypeInfo(
    iface: *mut IHTMLStyleSheetsCollection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLStyleSheetsCollection_GetIDsOfNames(
    iface: *mut IHTMLStyleSheetsCollection,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLStyleSheetsCollection_Invoke(
    iface: *mut IHTMLStyleSheetsCollection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);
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

unsafe extern "system" fn HTMLStyleSheetsCollection_get_length(iface: *mut IHTMLStyleSheetsCollection, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);
    let mut len: UINT32 = 0;

    if !(*This).nslist.is_null() {
        nsIDOMStyleSheetList_GetLength((*This).nslist, core::ptr::addr_of_mut!(len));
    }

    *p = len as LONG;
    return S_OK;
}
unsafe extern "system" fn HTMLStyleSheetsCollection_get__newEnum(
    iface: *mut IHTMLStyleSheetsCollection,
    p: *mut *mut IUnknown,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheetsCollection_item(
    iface: *mut IHTMLStyleSheetsCollection,
    pvarIndex: *mut VARIANT,
    pvarResult: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLStyleSheetsCollection = impl_from_IHTMLStyleSheetsCollection(iface);

    match (*pvarIndex).n1.n2.vt as i32 {
        VT_I4 => {
            let mut nsstylesheet: *mut nsIDOMStyleSheet = core::ptr::null_mut();
            let mut nsres: nsresult;

            nsres = nsIDOMStyleSheetList_Item(
                (*This).nslist,
                (*pvarIndex).n1.n2.n3.lVal as UINT32,
                core::ptr::addr_of_mut!(nsstylesheet),
            );
            if NS_FAILED!(nsres) || nsstylesheet.is_null() {
                WARN!("Item failed: %08x\n", nsres);
                (*pvarResult).n1.n2.vt = VT_EMPTY as VARTYPE;
                return E_INVALIDARG;
            }

            (*pvarResult).n1.n2.vt = VT_DISPATCH as VARTYPE;
            (*pvarResult).n1.n2.n3.pdispVal =
                HTMLStyleSheet_Create(nsstylesheet) as *mut IDispatch;

            return S_OK;
        }

        VT_BSTR => {
            FIXME!(
                "id=%s not implemented\n",
                debugstr_w((*pvarResult).n1.n2.n3.bstrVal as *const WCHAR)
            );
            return E_NOTIMPL;
        }

        _ => {
            WARN!("Invalid index %s\n", debugstr_variant(pvarIndex));
        }
    }

    return E_INVALIDARG;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLStyleSheetsCollection_Create(
    mut nslist: *mut nsIDOMStyleSheetList,
) -> *mut IHTMLStyleSheetsCollection {
    let mut ret: *mut HTMLStyleSheetsCollection =
        heap_alloc(core::mem::size_of::<HTMLStyleSheetsCollection>() as _) as *mut HTMLStyleSheetsCollection;

    (*ret).IHTMLStyleSheetsCollection_iface.lpVtbl = core::ptr::addr_of!(HTMLStyleSheetsCollectionVtbl) as *const _;
    (*ret).ref_ = 1 as LONG;

    if !nslist.is_null() {
        nsIDOMStyleSheetList_AddRef(nslist);
    }
    (*ret).nslist = nslist;

    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLStyleSheetsCollection_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLStyleSheetsCollection_dispex),
    );

    return core::ptr::addr_of_mut!((*ret).IHTMLStyleSheetsCollection_iface);
}

unsafe extern "C" fn impl_from_IHTMLStyleSheet(
    iface: *mut IHTMLStyleSheet,
) -> *mut HTMLStyleSheet {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyleSheet, IHTMLStyleSheet_iface)) as *mut HTMLStyleSheet
}

unsafe extern "system" fn HTMLStyleSheet_QueryInterface(
    iface: *mut IHTMLStyleSheet,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).IHTMLStyleSheet_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatch, riid) != false {
        *ppv = &raw mut (*This).IHTMLStyleSheet_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IHTMLStyleSheet, riid) != false {
        *ppv = &raw mut (*This).IHTMLStyleSheet_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("unsupported %s\n", debugstr_mshtml_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLStyleSheet_AddRef(iface: *mut IHTMLStyleSheet) -> ULONG {
    let This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLStyleSheet_Release(iface: *mut IHTMLStyleSheet) -> ULONG {
    let This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    if ref_0 == 0 {
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        if !(*This).nsstylesheet.is_null() {
            nsIDOMCSSStyleSheet_Release((*This).nsstylesheet);
        }
        heap_free(This as *mut ::core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLStyleSheet_GetTypeInfoCount(iface: *mut IHTMLStyleSheet, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLStyleSheet_GetTypeInfo(iface: *mut IHTMLStyleSheet, iTInfo: UINT32, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLStyleSheet_GetIDsOfNames(
    mut iface: *mut IHTMLStyleSheet,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLStyleSheet_Invoke(
    iface: *mut IHTMLStyleSheet,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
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

unsafe extern "system" fn HTMLStyleSheet_put_title(
    mut iface: *mut IHTMLStyleSheet,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_get_title(iface: *mut IHTMLStyleSheet, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_get_parentStyleSheet(
    mut iface: *mut IHTMLStyleSheet,
    mut p: *mut *mut IHTMLStyleSheet,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_get_owningElement(
    mut iface: *mut IHTMLStyleSheet,
    mut p: *mut *mut IHTMLElement,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyleSheet_put_disabled(
    mut iface: *mut IHTMLStyleSheet,
    mut v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, v as ::core::ffi::c_int);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyleSheet_get_disabled(
    mut iface: *mut IHTMLStyleSheet,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_get_readOnly(
    iface: *mut IHTMLStyleSheet,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_get_imports(
    iface: *mut IHTMLStyleSheet,
    p: *mut *mut IHTMLStyleSheetsCollection,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_put_href(iface: *mut IHTMLStyleSheet, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_get_href(iface: *mut IHTMLStyleSheet, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    let mut href_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, p);
    nsAString_Init(core::ptr::addr_of_mut!(href_str), core::ptr::null_mut());
    nsres = nsIDOMCSSStyleSheet_GetHref((*This).nsstylesheet, core::ptr::addr_of_mut!(href_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(href_str), p);
}
unsafe extern "system" fn HTMLStyleSheet_get_type(iface: *mut IHTMLStyleSheet, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_get_id(iface: *mut IHTMLStyleSheet, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_addImport(
    iface: *mut IHTMLStyleSheet,
    bstrURL: BSTR,
    lIndex: LONG,
    plIndex: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%s %d %p)\n", This, debugstr_w(bstrURL as *const WCHAR), lIndex, plIndex);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_addRule(
    iface: *mut IHTMLStyleSheet,
    bstrSelector: BSTR,
    bstrStyle: BSTR,
    lIndex: LONG,
    plIndex: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%s %s %d %p)\n", This, debugstr_w(bstrSelector as *const WCHAR), debugstr_w(bstrStyle as *const WCHAR), lIndex, plIndex);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_removeImport(iface: *mut IHTMLStyleSheet, lIndex: LONG) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_removeRule(
    iface: *mut IHTMLStyleSheet,
    lIndex: LONG,
) -> HRESULT {
    let This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%d)\n", This, lIndex);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyleSheet_put_media(
    mut iface: *mut IHTMLStyleSheet,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyleSheet_get_media(
    mut iface: *mut IHTMLStyleSheet,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleSheet_put_cssText(
    iface: *mut IHTMLStyleSheet,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    let mut nsres: nsresult;

    loop {
        nsres = nsIDOMCSSStyleSheet_DeleteRule((*This).nsstylesheet, 0);
        if !NS_SUCCEEDED!(nsres) {
            break;
        }
    }

    if !v.is_null() && *v != 0 {
        let mut nsstr: nsAString = core::mem::zeroed::<nsAString>();
        let mut idx: UINT32 = 0;

        /* FIXME: This won't work for multiple rules in the string. */
        nsAString_InitDepend(&mut nsstr as *mut nsAString, v as *const PRUnichar);
        nsres = nsIDOMCSSStyleSheet_InsertRule(
            (*This).nsstylesheet,
            &mut nsstr as *mut nsAString,
            0,
            &mut idx as *mut UINT32,
        );
        nsAString_Finish(&mut nsstr as *mut nsAString);
        if NS_FAILED!(nsres) {
            return E_FAIL;
        }
    }

    return S_OK;
}

unsafe extern "system" fn HTMLStyleSheet_get_cssText(iface: *mut IHTMLStyleSheet, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    let mut nslist: *mut nsIDOMCSSRuleList = core::ptr::null_mut();
    let mut nsrule: *mut nsIDOMCSSRule = core::ptr::null_mut();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut len: UINT32 = 0;
    let mut nsres: nsresult;

    nsres = nsIDOMCSSStyleSheet_GetCssRules((*This).nsstylesheet, core::ptr::addr_of_mut!(nslist));
    if NS_FAILED!(nsres) {
        ERR!("GetCssRules failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMCSSRuleList_GetLength(nslist, core::ptr::addr_of_mut!(len));
    assert!(nsres == NS_OK);

    if len != 0 {
        nsres = nsIDOMCSSRuleList_Item(nslist, 0, core::ptr::addr_of_mut!(nsrule));
        if NS_FAILED!(nsres) {
            ERR!("Item failed: %08x\n", nsres);
        }
    }

    nsIDOMCSSRuleList_Release(nslist);
    if NS_FAILED!(nsres) {
        return E_FAIL;
    }

    if len == 0 {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null());
    nsres = nsIDOMCSSRule_GetCssText(nsrule, core::ptr::addr_of_mut!(nsstr));
    nsIDOMCSSRule_Release(nsrule);
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), p);
}

unsafe extern "system" fn HTMLStyleSheet_get_rules(
    iface: *mut IHTMLStyleSheet,
    p: *mut *mut IHTMLStyleSheetRulesCollection,
) -> HRESULT {
    let This: *mut HTMLStyleSheet = impl_from_IHTMLStyleSheet(iface);
    let mut nslist: *mut nsIDOMCSSRuleList = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = nsIDOMCSSStyleSheet_GetCssRules((*This).nsstylesheet, &mut nslist);
    if NS_FAILED!(nsres) {
        ERR!("GetCssRules failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = HTMLStyleSheetRulesCollection_Create(nslist);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLStyleSheet_Create(nsstylesheet: *mut nsIDOMStyleSheet) -> *mut IHTMLStyleSheet {
    let mut ret: *mut HTMLStyleSheet = heap_alloc(core::mem::size_of::<HTMLStyleSheet>() as usize) as *mut HTMLStyleSheet;
    let mut nsres: nsresult = 0;

    (*ret).IHTMLStyleSheet_iface.lpVtbl = core::ptr::addr_of!(HTMLStyleSheetVtbl);
    (*ret).ref_ = 1 as LONG;
    (*ret).nsstylesheet = core::ptr::null_mut();

    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLStyleSheet_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLStyleSheet_dispex),
    );

    if !nsstylesheet.is_null() {
        nsres = nsIDOMStyleSheet_QueryInterface(
            nsstylesheet,
            core::ptr::addr_of!(IID_nsIDOMCSSStyleSheet),
            core::ptr::addr_of_mut!((*ret).nsstylesheet) as *mut *mut core::ffi::c_void,
        );
        if NS_FAILED!(nsres) {
            ERR!("Could not get nsICSSStyleSheet interface: %08x\n", nsres);
        }
    }

    return core::ptr::addr_of_mut!((*ret).IHTMLStyleSheet_iface);
}

// COM vtable tables — generated from htmlstylesheet.c by vtbl_gen.py
/// htmlstylesheet.c:162 `static const IHTMLStyleSheetRulesCollectionVtbl HTMLStyleSheetRulesCollectionVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyleSheetRulesCollectionVtbl: IHTMLStyleSheetRulesCollectionVtbl = IHTMLStyleSheetRulesCollectionVtbl {
    QueryInterface: Some(HTMLStyleSheetRulesCollection_QueryInterface),
    AddRef: Some(HTMLStyleSheetRulesCollection_AddRef),
    Release: Some(HTMLStyleSheetRulesCollection_Release),
    GetTypeInfoCount: Some(HTMLStyleSheetRulesCollection_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyleSheetRulesCollection_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyleSheetRulesCollection_GetIDsOfNames),
    Invoke: Some(HTMLStyleSheetRulesCollection_Invoke),
    get_length: Some(HTMLStyleSheetRulesCollection_get_length),
    item: Some(HTMLStyleSheetRulesCollection_item),
};

/// htmlstylesheet.c:351 `static const IHTMLStyleSheetsCollectionVtbl HTMLStyleSheetsCollectionVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyleSheetsCollectionVtbl: IHTMLStyleSheetsCollectionVtbl = IHTMLStyleSheetsCollectionVtbl {
    QueryInterface: Some(HTMLStyleSheetsCollection_QueryInterface),
    AddRef: Some(HTMLStyleSheetsCollection_AddRef),
    Release: Some(HTMLStyleSheetsCollection_Release),
    GetTypeInfoCount: Some(HTMLStyleSheetsCollection_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyleSheetsCollection_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyleSheetsCollection_GetIDsOfNames),
    Invoke: Some(HTMLStyleSheetsCollection_Invoke),
    get_length: Some(HTMLStyleSheetsCollection_get_length),
    get__newEnum: Some(HTMLStyleSheetsCollection_get__newEnum),
    item: Some(HTMLStyleSheetsCollection_item),
};

/// htmlstylesheet.c:704 `static const IHTMLStyleSheetVtbl HTMLStyleSheetVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyleSheetVtbl: IHTMLStyleSheetVtbl = IHTMLStyleSheetVtbl {
    QueryInterface: Some(HTMLStyleSheet_QueryInterface),
    AddRef: Some(HTMLStyleSheet_AddRef),
    Release: Some(HTMLStyleSheet_Release),
    GetTypeInfoCount: Some(HTMLStyleSheet_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyleSheet_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyleSheet_GetIDsOfNames),
    Invoke: Some(HTMLStyleSheet_Invoke),
    put_title: Some(HTMLStyleSheet_put_title),
    get_title: Some(HTMLStyleSheet_get_title),
    get_parentStyleSheet: Some(HTMLStyleSheet_get_parentStyleSheet),
    get_owningElement: Some(HTMLStyleSheet_get_owningElement),
    put_disabled: Some(HTMLStyleSheet_put_disabled),
    get_disabled: Some(HTMLStyleSheet_get_disabled),
    get_readOnly: Some(HTMLStyleSheet_get_readOnly),
    get_imports: Some(HTMLStyleSheet_get_imports),
    put_href: Some(HTMLStyleSheet_put_href),
    get_href: Some(HTMLStyleSheet_get_href),
    get_type: Some(HTMLStyleSheet_get_type),
    get_id: Some(HTMLStyleSheet_get_id),
    addImport: Some(HTMLStyleSheet_addImport),
    addRule: Some(HTMLStyleSheet_addRule),
    removeImport: Some(HTMLStyleSheet_removeImport),
    removeRule: Some(HTMLStyleSheet_removeRule),
    put_media: Some(HTMLStyleSheet_put_media),
    get_media: Some(HTMLStyleSheet_get_media),
    put_cssText: Some(HTMLStyleSheet_put_cssText),
    get_cssText: Some(HTMLStyleSheet_get_cssText),
    get_rules: Some(HTMLStyleSheet_get_rules),
};

unsafe fn impl_from_IHTMLStyleSheetRulesCollection(iface: *mut IHTMLStyleSheetRulesCollection) -> *mut HTMLStyleSheetRulesCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyleSheetRulesCollection, IHTMLStyleSheetRulesCollection_iface)) as *mut HTMLStyleSheetRulesCollection
}
