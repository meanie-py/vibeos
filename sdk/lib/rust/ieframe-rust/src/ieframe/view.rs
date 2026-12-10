use crate::prelude::*;
use core::ffi::c_void;
unsafe extern "C" fn impl_from_IViewObject2(iface: *mut IViewObject2) -> *mut WebBrowser {
    return CONTAINING_RECORD!(iface, WebBrowser, IViewObject2_iface);
}
unsafe extern "system" fn ViewObject_QueryInterface(
    iface: *mut IViewObject2,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IViewObject2(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppv);
}

unsafe extern "system" fn ViewObject_AddRef(iface: *mut IViewObject2) -> ULONG {
    let This: *mut WebBrowser = impl_from_IViewObject2(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn ViewObject_Release(iface: *mut IViewObject2) -> ULONG {
    let This: *mut WebBrowser = impl_from_IViewObject2(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "system" fn ViewObject_Draw(
    iface: *mut IViewObject2,
    dwDrawAspect: DWORD,
    lindex: LONG,
    pvAspect: *mut core::ffi::c_void,
    ptd: *mut DVTARGETDEVICE,
    hdcTargetDev: HDC,
    hdcDraw: HDC,
    lprcBounds: LPCRECTL,
    lprcWBounds: LPCRECTL,
    pfnContinue: Option<unsafe extern "system" fn(ULONG_PTR) -> BOOL>,
    dwContinue: ULONG_PTR,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IViewObject2(iface);
    return S_OK;
}

unsafe extern "system" fn ViewObject_GetColorSet(
    iface: *mut IViewObject2,
    dwAspect: DWORD,
    lindex: LONG,
    pvAspect: LPVOID,
    ptd: *mut DVTARGETDEVICE,
    hicTargetDev: HDC,
    ppColorSet: *mut *mut LOGPALETTE,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IViewObject2(iface);
    FIXME!(
        "(%p)->(%ld %ld %p %p %p %p)\n",
        This,
        dwAspect,
        lindex,
        pvAspect,
        ptd,
        hicTargetDev,
        ppColorSet
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_Freeze(
    iface: *mut IViewObject2,
    dwDrawAspect: DWORD,
    lindex: LONG,
    pvAspect: LPVOID,
    pdwFreeze: *mut DWORD,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IViewObject2(iface);
    FIXME!(
        "(%p)->(%ld %ld %p %p)\n",
        This,
        dwDrawAspect,
        lindex,
        pvAspect,
        pdwFreeze
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_Unfreeze(
    iface: *mut IViewObject2,
    dwFreeze: DWORD,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IViewObject2(iface);
    FIXME!("(%p)->(%ld)\n", This, dwFreeze);
    return E_NOTIMPL;
}
unsafe extern "system" fn ViewObject_SetAdvise(
    iface: *mut IViewObject2,
    aspects: DWORD,
    advf: DWORD,
    pAdvSink: *mut IAdviseSink,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IViewObject2(iface);
    TRACE!("(%p)->(%ld %08lx %p)\n", This, aspects, advf, pAdvSink);

    if aspects != 0 || advf != 0 {
        FIXME!("aspects and/or flags not supported yet\n");
    }

    (*This).sink_aspects = aspects;
    (*This).sink_flags = advf;
    if !(*This).sink.is_null() {
        IAdviseSink_Release((*This).sink);
    }
    (*This).sink = pAdvSink;
    if !(*This).sink.is_null() {
        IAdviseSink_AddRef((*This).sink);
    }

    S_OK
}

unsafe extern "system" fn ViewObject_GetAdvise(
    iface: *mut IViewObject2,
    pAspects: *mut DWORD,
    pAdvf: *mut DWORD,
    ppAdvSink: *mut *mut IAdviseSink,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IViewObject2(iface);
    TRACE!("(%p)->(%p %p %p)\n", This, pAspects, pAdvf, ppAdvSink);

    if !pAspects.is_null() {
        *pAspects = (*This).sink_aspects;
    }
    if !pAdvf.is_null() {
        *pAdvf = (*This).sink_flags;
    }
    if !ppAdvSink.is_null() {
        *ppAdvSink = (*This).sink;
        if !(*ppAdvSink).is_null() {
            IAdviseSink_AddRef(*ppAdvSink);
        }
    }

    return S_OK;
}

unsafe extern "system" fn ViewObject_GetExtent(
    iface: *mut IViewObject2,
    dwAspect: DWORD,
    lindex: LONG,
    ptd: *mut DVTARGETDEVICE,
    lpsizel: LPSIZEL,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IViewObject2(iface);
    FIXME!(
        "(%p)->(%ld %ld %p %p)\n",
        This,
        dwAspect,
        lindex,
        ptd,
        lpsizel
    );
    return E_NOTIMPL;
}
unsafe extern "C" fn impl_from_IDataObject(iface: *mut IDataObject) -> *mut WebBrowser {
    CONTAINING_RECORD!(iface, WebBrowser, IDataObject_iface)
}
unsafe extern "system" fn DataObject_QueryInterface(
    iface: LPDATAOBJECT,
    riid: *const IID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppvObj);
}

unsafe extern "system" fn DataObject_AddRef(iface: LPDATAOBJECT) -> ULONG {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}
unsafe extern "system" fn DataObject_Release(iface: LPDATAOBJECT) -> ULONG {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "system" fn DataObject_GetData(
    iface: LPDATAOBJECT,
    pformatetcIn: LPFORMATETC,
    pmedium: *mut STGMEDIUM,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    FIXME!("(%p)->()\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn DataObject_GetDataHere(
    iface: LPDATAOBJECT,
    pformatetc: LPFORMATETC,
    pmedium: *mut STGMEDIUM,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DataObject_QueryGetData(
    iface: LPDATAOBJECT,
    pformatetc: LPFORMATETC,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    FIXME!("(%p)->()\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn DataObject_GetCanonicalFormatEtc(
    iface: LPDATAOBJECT,
    pformatectIn: LPFORMATETC,
    pformatetcOut: LPFORMATETC,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DataObject_SetData(
    iface: LPDATAOBJECT,
    pformatetc: LPFORMATETC,
    pmedium: *mut STGMEDIUM,
    fRelease: BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DataObject_EnumFormatEtc(
    iface: LPDATAOBJECT,
    dwDirection: DWORD,
    ppenumFormatEtc: *mut *mut IEnumFORMATETC,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    WINE_FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DataObject_DAdvise(
    iface: LPDATAOBJECT,
    pformatetc: *mut FORMATETC,
    advf: DWORD,
    pAdvSink: *mut IAdviseSink,
    pdwConnection: *mut DWORD,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DataObject_DUnadvise(
    iface: LPDATAOBJECT,
    dwConnection: DWORD,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DataObject_EnumDAdvise(
    iface: LPDATAOBJECT,
    ppenumAdvise: *mut *mut IEnumSTATDATA,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IDataObject(iface as *mut IDataObject);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn WebBrowser_ViewObject_Init(This: *mut WebBrowser) {
    (*This).IViewObject2_iface.lpVtbl = core::ptr::addr_of!(ViewObjectVtbl) as *mut _;
    (*This).IDataObject_iface.lpVtbl = core::ptr::addr_of!(DataObjectVtbl) as *mut _;
}

// COM vtable tables — generated from view.c by vtbl_gen.py
/// view.c:135 `static const IViewObject2Vtbl ViewObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ViewObjectVtbl: IViewObject2Vtbl = IViewObject2Vtbl {
    QueryInterface: Some(ViewObject_QueryInterface),
    AddRef: Some(ViewObject_AddRef),
    Release: Some(ViewObject_Release),
    Draw: Some(ViewObject_Draw),
    GetColorSet: Some(ViewObject_GetColorSet),
    Freeze: Some(ViewObject_Freeze),
    Unfreeze: Some(ViewObject_Unfreeze),
    SetAdvise: Some(ViewObject_SetAdvise),
    GetAdvise: Some(ViewObject_GetAdvise),
    GetExtent: Some(ViewObject_GetExtent),
};

/// view.c:238 `static const IDataObjectVtbl DataObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static DataObjectVtbl: IDataObjectVtbl = IDataObjectVtbl {
    QueryInterface: Some(DataObject_QueryInterface),
    AddRef: Some(DataObject_AddRef),
    Release: Some(DataObject_Release),
    GetData: Some(DataObject_GetData),
    GetDataHere: Some(DataObject_GetDataHere),
    QueryGetData: Some(DataObject_QueryGetData),
    GetCanonicalFormatEtc: Some(DataObject_GetCanonicalFormatEtc),
    SetData: Some(DataObject_SetData),
    EnumFormatEtc: Some(DataObject_EnumFormatEtc),
    DAdvise: Some(DataObject_DAdvise),
    DUnadvise: Some(DataObject_DUnadvise),
    EnumDAdvise: Some(DataObject_EnumDAdvise),
};
