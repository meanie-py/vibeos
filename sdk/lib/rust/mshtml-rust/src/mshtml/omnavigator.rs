use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLDOMImplementation_iface_tids: [tid_t; 2] = [IHTMLDOMImplementation_tid, NULL_tid];

static mut HTMLDOMImplementation_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IHTMLDOMImplementation_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLDOMImplementation_iface_tids as *const tid_t,
    }
};

static mut OmHistory_iface_tids: [tid_t; 2] = [IOmHistory_tid, NULL_tid];

static mut OmHistory_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLHistory_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const OmHistory_iface_tids as *const tid_t,
    }
};

static mut HTMLPluginsCollection_iface_tids: [tid_t; 2] = [IHTMLPluginsCollection_tid, NULL_tid];

static mut HTMLPluginsCollection_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispCPlugins_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLPluginsCollection_iface_tids as *const tid_t,
    }
};

static mut HTMLMimeTypesCollection_iface_tids: [tid_t; 2] =
    [IHTMLMimeTypesCollection_tid, NULL_tid];

static mut HTMLMimeTypesCollection_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IHTMLMimeTypesCollection_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLMimeTypesCollection_iface_tids as *const tid_t,
    }
};

static mut OmNavigator_iface_tids: [tid_t; 2] = [IOmNavigator_tid, NULL_tid];

static mut OmNavigator_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLNavigator_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const OmNavigator_iface_tids as *const tid_t,
    }
};

unsafe extern "system" fn LCIDToLocaleName_(lcid: LCID, name: LPWSTR, count: INT, flags: DWORD) -> INT {
    if flags != 0 {
        FIXME!("unsupported flags %x\n", flags);
    }
    return GetLocaleInfoW(lcid, LOCALE_SNAME | LOCALE_NOUSEROVERRIDE, name, count);
}

unsafe extern "C" fn impl_from_IHTMLDOMImplementation(
    iface: *mut IHTMLDOMImplementation,
) -> *mut HTMLDOMImplementation {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMImplementation, IHTMLDOMImplementation_iface)) as *mut HTMLDOMImplementation
}
unsafe extern "system" fn HTMLDOMImplementation_QueryInterface(iface: *mut IHTMLDOMImplementation, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDOMImplementation = impl_from_IHTMLDOMImplementation(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 || IsEqualGUID(core::ptr::addr_of!(IID_IHTMLDOMImplementation), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLDOMImplementation_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        WARN!("Unsupported interface %s\n", debugstr_mshtml_guid(riid));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMImplementation_AddRef(iface: *mut IHTMLDOMImplementation) -> ULONG {
    let This: *mut HTMLDOMImplementation = impl_from_IHTMLDOMImplementation(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLDOMImplementation_Release(
    iface: *mut IHTMLDOMImplementation,
) -> ULONG {
    let This: *mut HTMLDOMImplementation = impl_from_IHTMLDOMImplementation(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/omnavigator.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLDOMImplementation_Release\0" as *const u8 as *const core::ffi::c_char,
            92 as core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            ref_0,
        );
    }
    if ref_0 == 0 {
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLDOMImplementation_GetTypeInfoCount(iface: *mut IHTMLDOMImplementation, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDOMImplementation = impl_from_IHTMLDOMImplementation(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLDOMImplementation_GetTypeInfo(iface: *mut IHTMLDOMImplementation, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLDOMImplementation = impl_from_IHTMLDOMImplementation(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLDOMImplementation_GetIDsOfNames(
    iface: *mut IHTMLDOMImplementation,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLDOMImplementation = impl_from_IHTMLDOMImplementation(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLDOMImplementation_Invoke(iface: *mut IHTMLDOMImplementation, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLDOMImplementation = impl_from_IHTMLDOMImplementation(iface);

    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLDOMImplementation_hasFeature(iface: *mut IHTMLDOMImplementation, feature: BSTR, version: VARIANT, pfHasFeature: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLDOMImplementation = impl_from_IHTMLDOMImplementation(iface);

    *pfHasFeature = VARIANT_FALSE;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_dom_implementation(ret: *mut *mut IHTMLDOMImplementation) -> HRESULT {
    let mut dom_implementation: *mut HTMLDOMImplementation = core::ptr::null_mut();

    dom_implementation = heap_alloc_zero(core::mem::size_of::<HTMLDOMImplementation>() as size_t) as *mut HTMLDOMImplementation;
    if dom_implementation.is_null() {
        return E_OUTOFMEMORY;
    }

    (*dom_implementation).IHTMLDOMImplementation_iface.lpVtbl = core::ptr::addr_of!(HTMLDOMImplementationVtbl);
    (*dom_implementation).ref_ = 1;

    init_dispex(
        core::ptr::addr_of_mut!((*dom_implementation).dispex),
        core::ptr::addr_of_mut!((*dom_implementation).IHTMLDOMImplementation_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLDOMImplementation_dispex),
    );

    *ret = core::ptr::addr_of_mut!((*dom_implementation).IHTMLDOMImplementation_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IOmHistory(iface: *mut IOmHistory) -> *mut OmHistory {
    (iface as *mut u8).sub(core::mem::offset_of!(OmHistory, IOmHistory_iface)) as *mut OmHistory
}
unsafe extern "system" fn OmHistory_QueryInterface(iface: *mut IOmHistory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut OmHistory = impl_from_IOmHistory(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOmHistory_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IOmHistory), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOmHistory_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        WARN!("Unsupported interface %s\n", debugstr_mshtml_guid(riid));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn OmHistory_AddRef(iface: *mut IOmHistory) -> ULONG {
    let mut This: *mut OmHistory = impl_from_IOmHistory(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/omnavigator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"OmHistory_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            219 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn OmHistory_Release(iface: *mut IOmHistory) -> ULONG {
    let This: *mut OmHistory = impl_from_IOmHistory(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn OmHistory_GetTypeInfoCount(iface: *mut IOmHistory, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut OmHistory = impl_from_IOmHistory(iface);
    FIXME!("(%p)->(%p)\n", This, pctinfo);
    return E_NOTIMPL;
}
unsafe extern "system" fn OmHistory_GetTypeInfo(iface: *mut IOmHistory, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut OmHistory = impl_from_IOmHistory(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn OmHistory_GetIDsOfNames(
    iface: *mut IOmHistory,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut OmHistory = impl_from_IOmHistory(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn OmHistory_Invoke(
    iface: *mut IOmHistory,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut OmHistory = impl_from_IOmHistory(iface);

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
unsafe extern "system" fn OmHistory_get_length(
    mut iface: *mut IOmHistory,
    mut p: *mut ::core::ffi::c_short,
) -> HRESULT {
    let mut This: *mut OmHistory = impl_from_IOmHistory(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/omnavigator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"OmHistory_get_length\0" as *const u8 as *const ::core::ffi::c_char,
            276 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if (*This).window.is_null()
        || (*(*(*This).window).base.outer_window).doc_obj.is_null()
        || (*(*(*(*This).window).base.outer_window).doc_obj)
            .travel_log
            .is_null()
    {
        *p = 0;
    } else {
        *p = ITravelLog_CountEntries(
            (*(*(*(*This).window).base.outer_window).doc_obj).travel_log,
            (*(*(*(*This).window).base.outer_window).doc_obj).browser_service,
        ) as ::core::ffi::c_short;
    }
    return S_OK;
}

unsafe extern "system" fn OmHistory_back(iface: *mut IOmHistory, pvargdistance: *mut VARIANT) -> HRESULT {
    let This: *mut OmHistory = impl_from_IOmHistory(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_variant(pvargdistance));
    return E_NOTIMPL;
}
unsafe extern "system" fn OmHistory_forward(iface: *mut IOmHistory, pvargdistance: *mut VARIANT) -> HRESULT {
    let mut This: *mut OmHistory = impl_from_IOmHistory(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/omnavigator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"OmHistory_forward\0" as *const u8 as *const ::core::ffi::c_char,
            298 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(pvargdistance),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn OmHistory_go(iface: *mut IOmHistory, pvargdistance: *mut VARIANT) -> HRESULT {
    let This: *mut OmHistory = impl_from_IOmHistory(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_variant(pvargdistance));
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_history(
    mut window: *mut HTMLInnerWindow,
    mut ret: *mut *mut OmHistory,
) -> HRESULT {
    let mut history: *mut OmHistory = ::core::ptr::null_mut::<OmHistory>();
    history = heap_alloc_zero(::core::mem::size_of::<OmHistory>() as usize) as *mut OmHistory;
    if history.is_null() {
        return E_OUTOFMEMORY;
    }
    init_dispex(
        &raw mut (*history).dispex,
        &raw mut (*history).IOmHistory_iface as *mut IUnknown,
        &raw mut OmHistory_dispex,
    );
    (*history).IOmHistory_iface.lpVtbl = &raw const OmHistoryVtbl;
    (*history).ref_ = 1 as LONG;
    (*history).window = window;
    *ret = history;
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLPluginsCollection(
    iface: *mut IHTMLPluginsCollection,
) -> *mut HTMLPluginsCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLPluginsCollection, IHTMLPluginsCollection_iface)) as *mut HTMLPluginsCollection
}

unsafe extern "system" fn HTMLPluginsCollection_QueryInterface(iface: *mut IHTMLPluginsCollection, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLPluginsCollection = impl_from_IHTMLPluginsCollection(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLPluginsCollection_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLPluginsCollection), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLPluginsCollection_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() { S_OK } else { E_NOINTERFACE };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("Unsupported interface %s\n", debugstr_mshtml_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLPluginsCollection_AddRef(mut iface: *mut IHTMLPluginsCollection) -> ULONG {
    let mut This: *mut HTMLPluginsCollection = impl_from_IHTMLPluginsCollection(iface);
    let mut ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));
    TRACE!("(%p) ref=%d\n", This, ref_);
    return ref_ as ULONG;
}
unsafe extern "system" fn HTMLPluginsCollection_Release(iface: *mut IHTMLPluginsCollection) -> ULONG {
    let This: *mut HTMLPluginsCollection = impl_from_IHTMLPluginsCollection(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    if ref_ == 0 {
        if !(*This).navigator.is_null() {
            (*(*This).navigator).plugins = core::ptr::null_mut();
        }
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLPluginsCollection_GetTypeInfoCount(iface: *mut IHTMLPluginsCollection, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLPluginsCollection = impl_from_IHTMLPluginsCollection(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLPluginsCollection_GetTypeInfo(
    iface: *mut IHTMLPluginsCollection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLPluginsCollection = impl_from_IHTMLPluginsCollection(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLPluginsCollection_GetIDsOfNames(
    mut iface: *mut IHTMLPluginsCollection,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLPluginsCollection = impl_from_IHTMLPluginsCollection(iface);
    return IDispatchEx_GetIDsOfNames(
        &raw mut (*This).dispex.IDispatchEx_iface,
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLPluginsCollection_Invoke(
    iface: *mut IHTMLPluginsCollection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLPluginsCollection = impl_from_IHTMLPluginsCollection(iface);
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

unsafe extern "system" fn HTMLPluginsCollection_get_length(iface: *mut IHTMLPluginsCollection, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLPluginsCollection = impl_from_IHTMLPluginsCollection(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    /* IE always returns 0 here */
    *p = 0;
    return S_OK;
}

unsafe extern "system" fn HTMLPluginsCollection_refresh(iface: *mut IHTMLPluginsCollection, reload: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLPluginsCollection = impl_from_IHTMLPluginsCollection(iface);

    let _ = reload;

    /* Nothing to do here. */
    return S_OK;
}

unsafe extern "C" fn create_plugins_collection(
    mut navigator: *mut OmNavigator,
    mut ret: *mut *mut HTMLPluginsCollection,
) -> HRESULT {
    let mut col: *mut HTMLPluginsCollection = core::ptr::null_mut::<HTMLPluginsCollection>();
    col = heap_alloc_zero(core::mem::size_of::<HTMLPluginsCollection>() as size_t)
        as *mut HTMLPluginsCollection;
    if col.is_null() {
        return E_OUTOFMEMORY;
    }
    (*col).IHTMLPluginsCollection_iface.lpVtbl = core::ptr::addr_of!(HTMLPluginsCollectionVtbl);
    (*col).ref_ = 1 as LONG;
    (*col).navigator = navigator;
    init_dispex(
        core::ptr::addr_of_mut!((*col).dispex),
        core::ptr::addr_of_mut!((*col).IHTMLPluginsCollection_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLPluginsCollection_dispex),
    );
    *ret = col;
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLMimeTypesCollection(
    iface: *mut IHTMLMimeTypesCollection,
) -> *mut HTMLMimeTypesCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLMimeTypesCollection, IHTMLMimeTypesCollection_iface)) as *mut HTMLMimeTypesCollection
}
unsafe extern "system" fn HTMLMimeTypesCollection_QueryInterface(iface: *mut IHTMLMimeTypesCollection, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLMimeTypesCollection = impl_from_IHTMLMimeTypesCollection(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLMimeTypesCollection_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLMimeTypesCollection, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLMimeTypesCollection_iface as *mut core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        WARN!("Unsupported interface %s\n", debugstr_mshtml_guid(riid));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLMimeTypesCollection_AddRef(iface: *mut IHTMLMimeTypesCollection) -> ULONG {
    let This: *mut HTMLMimeTypesCollection = impl_from_IHTMLMimeTypesCollection(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLMimeTypesCollection_Release(iface: *mut IHTMLMimeTypesCollection) -> ULONG {
    let mut This: *mut HTMLMimeTypesCollection = impl_from_IHTMLMimeTypesCollection(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        if !(*This).navigator.is_null() {
            (*(*This).navigator).mime_types = core::ptr::null_mut();
        }
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}
unsafe extern "system" fn HTMLMimeTypesCollection_GetTypeInfoCount(iface: *mut IHTMLMimeTypesCollection, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLMimeTypesCollection = impl_from_IHTMLMimeTypesCollection(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLMimeTypesCollection_GetTypeInfo(
    iface: *mut IHTMLMimeTypesCollection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLMimeTypesCollection = impl_from_IHTMLMimeTypesCollection(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLMimeTypesCollection_GetIDsOfNames(iface: *mut IHTMLMimeTypesCollection, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLMimeTypesCollection = impl_from_IHTMLMimeTypesCollection(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn HTMLMimeTypesCollection_Invoke(
    iface: *mut IHTMLMimeTypesCollection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLMimeTypesCollection = impl_from_IHTMLMimeTypesCollection(iface);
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

unsafe extern "system" fn HTMLMimeTypesCollection_get_length(
    iface: *mut IHTMLMimeTypesCollection,
    p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLMimeTypesCollection = impl_from_IHTMLMimeTypesCollection(iface);
    *p = 0;
    return S_OK;
}

unsafe extern "C" fn create_mime_types_collection(
    navigator: *mut OmNavigator,
    ret: *mut *mut HTMLMimeTypesCollection,
) -> HRESULT {
    let mut col: *mut HTMLMimeTypesCollection = core::ptr::null_mut();
    col = heap_alloc_zero(core::mem::size_of::<HTMLMimeTypesCollection>()) as *mut HTMLMimeTypesCollection;
    if col.is_null() {
        return E_OUTOFMEMORY;
    }
    (*col).IHTMLMimeTypesCollection_iface.lpVtbl = core::ptr::addr_of!(HTMLMimeTypesCollectionVtbl);
    (*col).ref_ = 1;
    (*col).navigator = navigator;

    init_dispex(
        core::ptr::addr_of_mut!((*col).dispex),
        core::ptr::addr_of_mut!((*col).IHTMLMimeTypesCollection_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLMimeTypesCollection_dispex),
    );

    *ret = col;
    return S_OK;
}

unsafe extern "C" fn impl_from_IOmNavigator(
    iface: *mut IOmNavigator,
) -> *mut OmNavigator {
    (iface as *mut u8).sub(core::mem::offset_of!(OmNavigator, IOmNavigator_iface)) as *mut OmNavigator
}

unsafe extern "system" fn OmNavigator_QueryInterface(iface: *mut IOmNavigator, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOmNavigator_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IOmNavigator), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IOmNavigator_iface) as *mut core::ffi::c_void;
    } else if dispex_query_interface(core::ptr::addr_of_mut!((*This).dispex), riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        WARN!("Unsupported interface %s\n", debugstr_mshtml_guid(riid));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn OmNavigator_AddRef(iface: *mut IOmNavigator) -> ULONG {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    return ref_ as ULONG;
}
unsafe extern "system" fn OmNavigator_Release(iface: *mut IOmNavigator) -> ULONG {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        if !(*This).plugins.is_null() {
            (*(*This).plugins).navigator = core::ptr::null_mut();
        }
        if !(*This).mime_types.is_null() {
            (*(*This).mime_types).navigator = core::ptr::null_mut();
        }
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn OmNavigator_GetTypeInfoCount(iface: *mut IOmNavigator, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    let _ = pctinfo;
    return E_NOTIMPL;
}
unsafe extern "system" fn OmNavigator_GetTypeInfo(
    mut iface: *mut IOmNavigator,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    return IDispatchEx_GetTypeInfo(
        &raw mut (*This).dispex.IDispatchEx_iface,
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn OmNavigator_GetIDsOfNames(
    iface: *mut IOmNavigator,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn OmNavigator_Invoke(
    iface: *mut IOmNavigator,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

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
unsafe extern "system" fn OmNavigator_get_appCodeName(iface: *mut IOmNavigator, p: *mut BSTR) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    static mozillaW: [WCHAR; 8] = [0x004Du16, 0x006F, 0x007A, 0x0069, 0x006C, 0x006C, 0x0061, 0x0000];

    TRACE!("(%p)->(%p)\n", This, p);

    *p = SysAllocString(core::ptr::addr_of!(mozillaW) as *const WCHAR);
    return S_OK;
}
unsafe extern "system" fn OmNavigator_get_appName(iface: *mut IOmNavigator, p: *mut BSTR) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    static app_nameW: [u16; 28] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x0020,
    0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045,
    0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x0000,
];

    *p = SysAllocString(core::ptr::addr_of!(app_nameW) as *const OLECHAR);
    if (*p).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "system" fn OmNavigator_get_appVersion(iface: *mut IOmNavigator, p: *mut BSTR) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    let mut user_agent: [i8; 512] = [0; 512];
    let mut size: DWORD;
    let mut hres: HRESULT;

    size = core::mem::size_of::<[i8; 512]>() as DWORD;
    hres = ObtainUserAgentString(0, user_agent.as_mut_ptr() as *mut i8, core::ptr::addr_of_mut!(size));
    if hres < 0 {
        return hres;
    }

    if strncmp(user_agent.as_mut_ptr() as *const i8, b"Mozilla/\0".as_ptr() as *const i8, 8) != 0 {
        return E_FAIL;
    }

    size = MultiByteToWideChar(
        CP_ACP,
        0,
        user_agent.as_mut_ptr().offset(8 as isize) as *const i8,
        -1,
        core::ptr::null_mut(),
        0,
    ) as DWORD;
    *p = SysAllocStringLen(core::ptr::null(), (size as UINT).wrapping_sub(1 as UINT));
    if (*p).is_null() {
        return E_OUTOFMEMORY;
    }

    MultiByteToWideChar(
        CP_ACP,
        0,
        user_agent.as_mut_ptr().offset(8 as isize) as *const i8,
        -1,
        *p,
        size as i32,
    );
    return S_OK;
}

unsafe extern "system" fn OmNavigator_get_userAgent(
    iface: *mut IOmNavigator,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    let mut user_agent: [::core::ffi::c_char; 512] =
        [0 as ::core::ffi::c_char; 512];
    let mut size: DWORD = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", This, p);

    size = ::core::mem::size_of::<[::core::ffi::c_char; 512]>() as DWORD;
    hres = ObtainUserAgentString(
        0,
        core::ptr::addr_of_mut!(user_agent) as LPSTR,
        core::ptr::addr_of_mut!(size),
    );
    if hres < 0 {
        return hres;
    }

    size = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!(user_agent) as *mut ::core::ffi::c_char as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    *p = SysAllocStringLen(
        ::core::ptr::null::<OLECHAR>(),
        (size as UINT).wrapping_sub(1 as UINT),
    );
    if (*p).is_null() {
        return E_OUTOFMEMORY;
    }

    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!(user_agent) as *mut ::core::ffi::c_char as LPCSTR,
        -(1 as ::core::ffi::c_int),
        *p,
        size as ::core::ffi::c_int,
    );
    return S_OK;
}

unsafe extern "system" fn OmNavigator_javaEnabled(iface: *mut IOmNavigator, enabled: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    FIXME!("(%p)->(%p) semi-stub\n", This, enabled);

    *enabled = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn OmNavigator_taintEnabled(iface: *mut IOmNavigator, enabled: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    FIXME!("(%p)->(%p)\n", This, enabled);
    return E_NOTIMPL;
}

unsafe extern "system" fn OmNavigator_get_mimeTypes(iface: *mut IOmNavigator, p: *mut *mut IHTMLMimeTypesCollection) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    if (*This).mime_types.is_null() {
        let mut hres: HRESULT = 0;

        hres = create_mime_types_collection(This, core::ptr::addr_of_mut!((*This).mime_types));
        if hres < 0 {
            return hres;
        }
    } else {
        IHTMLMimeTypesCollection_AddRef(core::ptr::addr_of_mut!((*(*This).mime_types).IHTMLMimeTypesCollection_iface));
    }

    *p = core::ptr::addr_of_mut!((*(*This).mime_types).IHTMLMimeTypesCollection_iface);
    return S_OK;
}

unsafe extern "system" fn OmNavigator_get_plugins(
    iface: *mut IOmNavigator,
    p: *mut *mut IHTMLPluginsCollection,
) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    if (*This).plugins.is_null() {
        let mut hres: HRESULT = 0;

        hres = create_plugins_collection(This, &raw mut (*This).plugins);
        if hres < 0 {
            return hres;
        }
    } else {
        IHTMLPluginsCollection_AddRef(&raw mut (*(*This).plugins).IHTMLPluginsCollection_iface);
    }

    *p = &raw mut (*(*This).plugins).IHTMLPluginsCollection_iface;
    return S_OK;
}
unsafe extern "system" fn OmNavigator_get_cookieEnabled(iface: *mut IOmNavigator, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    WARN!("(%p)->(%p) semi-stub\n", This, p);

    *p = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn OmNavigator_get_opsProfile(iface: *mut IOmNavigator, p: *mut *mut IHTMLOpsProfile) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn OmNavigator_toString(iface: *mut IOmNavigator, String: *mut BSTR) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    static objectW: [u16; 9] = [0x005Bu16, 0x006F, 0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x005D, 0x0000];

    if String.is_null() {
        return E_INVALIDARG;
    }

    *String = SysAllocString(objectW.as_ptr());
    return if !(*String).is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "C" fn get_language_string(lcid: LCID, p: *mut BSTR) -> HRESULT {
    let mut ret: BSTR;
    let mut len: i32;

    len = LCIDToLocaleName(lcid, core::ptr::null_mut(), 0, 0);
    if len == 0 {
        WARN!("LCIDToLocaleName failed: %u\n", GetLastError());
        return E_FAIL;
    }

    ret = SysAllocStringLen(core::ptr::null(), (len - 1) as UINT);
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    len = LCIDToLocaleName(lcid, ret, len, 0);
    if len == 0 {
        WARN!("LCIDToLocaleName failed: %u\n", GetLastError());
        SysFreeString(ret);
        return E_FAIL;
    }

    *p = ret;
    return S_OK;
}
unsafe extern "system" fn OmNavigator_get_systemLanguage(iface: *mut IOmNavigator, p: *mut BSTR) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    return get_language_string(LOCALE_SYSTEM_DEFAULT, p);
}

unsafe extern "system" fn OmNavigator_get_browserLanguage(iface: *mut IOmNavigator, p: *mut BSTR) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    return get_language_string(GetUserDefaultUILanguage() as LCID, p);
}

unsafe extern "system" fn OmNavigator_get_userLanguage(iface: *mut IOmNavigator, p: *mut BSTR) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    TRACE!("(%p)->(%p)\n", This, p);

    return get_language_string(LOCALE_USER_DEFAULT, p);
}
unsafe extern "system" fn OmNavigator_get_platform(iface: *mut IOmNavigator, p: *mut BSTR) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    #[cfg(target_pointer_width = "64")]
    static mut platformW: [u16; 6] = [0x0057u16, 0x0069, 0x006E, 0x0036, 0x0034, 0x0000];
    #[cfg(not(target_pointer_width = "64"))]
    static mut platformW: [u16; 6] = [0x0057u16, 0x0069, 0x006E, 0x0033, 0x0032, 0x0000];

    TRACE!("(%p)->(%p)\n", This, p);

    *p = SysAllocString(core::ptr::addr_of!(platformW) as *const OLECHAR);
    return S_OK;
}

unsafe extern "system" fn OmNavigator_get_appMinorVersion(iface: *mut IOmNavigator, p: *mut BSTR) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    static mut zeroW: [WCHAR; 2] = [0x0030u16, 0x0000];

    /* NOTE: MSIE returns "0" or values like ";SP2;". Returning "0" should be enough. */
    *p = SysAllocString(core::ptr::addr_of!(zeroW) as *const WCHAR);
    return S_OK;
}

unsafe extern "system" fn OmNavigator_get_connectionSpeed(iface: *mut IOmNavigator, p: *mut LONG) -> HRESULT {
    let This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn OmNavigator_get_onLine(iface: *mut IOmNavigator, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);

    WARN!("(%p)->(%p) semi-stub, returning true\n", This, p);

    *p = VARIANT_TRUE;
    return S_OK;
}

unsafe extern "system" fn OmNavigator_get_userProfile(iface: *mut IOmNavigator, p: *mut *mut IHTMLOpsProfile) -> HRESULT {
    let mut This: *mut OmNavigator = impl_from_IOmNavigator(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "C" fn OmNavigator_Create() -> *mut IOmNavigator {
    let mut ret: *mut OmNavigator = core::ptr::null_mut();

    ret = heap_alloc_zero(core::mem::size_of::<OmNavigator>() as size_t) as *mut OmNavigator;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).IOmNavigator_iface.lpVtbl = core::ptr::addr_of!(OmNavigatorVtbl);
    (*ret).ref_ = 1 as LONG;

    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IOmNavigator_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(OmNavigator_dispex),
    );

    return core::ptr::addr_of_mut!((*ret).IOmNavigator_iface);
}

// COM vtable tables — generated from omnavigator.c by vtbl_gen.py
/// omnavigator.c:147 `static const IHTMLDOMImplementationVtbl HTMLDOMImplementationVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMImplementationVtbl: IHTMLDOMImplementationVtbl = IHTMLDOMImplementationVtbl {
    QueryInterface: Some(HTMLDOMImplementation_QueryInterface),
    AddRef: Some(HTMLDOMImplementation_AddRef),
    Release: Some(HTMLDOMImplementation_Release),
    GetTypeInfoCount: Some(HTMLDOMImplementation_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDOMImplementation_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDOMImplementation_GetIDsOfNames),
    Invoke: Some(HTMLDOMImplementation_Invoke),
    hasFeature: Some(HTMLDOMImplementation_hasFeature),
};

/// omnavigator.c:309 `static const IOmHistoryVtbl OmHistoryVtbl`  (slot order: rust:types_amd64.rs)
pub static OmHistoryVtbl: IOmHistoryVtbl = IOmHistoryVtbl {
    QueryInterface: Some(OmHistory_QueryInterface),
    AddRef: Some(OmHistory_AddRef),
    Release: Some(OmHistory_Release),
    GetTypeInfoCount: Some(OmHistory_GetTypeInfoCount),
    GetTypeInfo: Some(OmHistory_GetTypeInfo),
    GetIDsOfNames: Some(OmHistory_GetIDsOfNames),
    Invoke: Some(OmHistory_Invoke),
    get_length: Some(OmHistory_get_length),
    back: Some(OmHistory_back),
    forward: Some(OmHistory_forward),
    go: Some(OmHistory_go),
};

/// omnavigator.c:467 `static const IHTMLPluginsCollectionVtbl HTMLPluginsCollectionVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLPluginsCollectionVtbl: IHTMLPluginsCollectionVtbl = IHTMLPluginsCollectionVtbl {
    QueryInterface: Some(HTMLPluginsCollection_QueryInterface),
    AddRef: Some(HTMLPluginsCollection_AddRef),
    Release: Some(HTMLPluginsCollection_Release),
    GetTypeInfoCount: Some(HTMLPluginsCollection_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLPluginsCollection_GetTypeInfo),
    GetIDsOfNames: Some(HTMLPluginsCollection_GetIDsOfNames),
    Invoke: Some(HTMLPluginsCollection_Invoke),
    get_length: Some(HTMLPluginsCollection_get_length),
    refresh: Some(HTMLPluginsCollection_refresh),
};

/// omnavigator.c:613 `static const IHTMLMimeTypesCollectionVtbl HTMLMimeTypesCollectionVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLMimeTypesCollectionVtbl: IHTMLMimeTypesCollectionVtbl = IHTMLMimeTypesCollectionVtbl {
    QueryInterface: Some(HTMLMimeTypesCollection_QueryInterface),
    AddRef: Some(HTMLMimeTypesCollection_AddRef),
    Release: Some(HTMLMimeTypesCollection_Release),
    GetTypeInfoCount: Some(HTMLMimeTypesCollection_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLMimeTypesCollection_GetTypeInfo),
    GetIDsOfNames: Some(HTMLMimeTypesCollection_GetIDsOfNames),
    Invoke: Some(HTMLMimeTypesCollection_Invoke),
    get_length: Some(HTMLMimeTypesCollection_get_length),
};
