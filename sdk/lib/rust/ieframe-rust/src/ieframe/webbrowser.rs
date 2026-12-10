use crate::ieframe::dochost::DocHost_Init;
use crate::ieframe::dochost::DocHost_Release;
use crate::ieframe::navigate::HlinkFrame_Init;
use crate::ieframe::navigate::HlinkFrame_QI;
use crate::ieframe::classinfo::WebBrowser_ClassInfo_Init;
use crate::ieframe::oleobject::WebBrowser_OleObject_Destroy;
use crate::ieframe::oleobject::WebBrowser_OleObject_Init;
use crate::ieframe::persist::WebBrowser_Persist_Init;
use crate::ieframe::view::WebBrowser_ViewObject_Init;
use crate::ieframe::events::call_sink;
use crate::ieframe::navigate::get_location_url;
use crate::ieframe::ieframe_main::get_typeinfo;
use crate::ieframe::navigate::go_back;
use crate::ieframe::navigate::go_forward;
use crate::ieframe::navigate::go_home;
use crate::ieframe::navigate::navigate_url;
use crate::ieframe::dochost::refresh_document;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;
unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut WebBrowser {
    return CONTAINING_RECORD!(iface, WebBrowser, IUnknown_inner);
}
unsafe extern "system" fn WebBrowser_QueryInterface(iface: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IUnknown(iface);

    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IUnknown_inner as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatch, riid) {
        *ppv = &raw mut (*This).IWebBrowser2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWebBrowser, riid) {
        *ppv = &raw mut (*This).IWebBrowser2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWebBrowserApp, riid) {
        *ppv = &raw mut (*This).IWebBrowser2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IWebBrowser2, riid) {
        *ppv = &raw mut (*This).IWebBrowser2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IOleObject, riid) {
        *ppv = &raw mut (*This).IOleObject_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IOleWindow, riid) {
        *ppv = &raw mut (*This).IOleInPlaceObject_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IOleInPlaceObject, riid) {
        *ppv = &raw mut (*This).IOleInPlaceObject_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IOleControl, riid) {
        *ppv = &raw mut (*This).IOleControl_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IPersist, riid) {
        *ppv = &raw mut (*This).IPersistStorage_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IPersistStorage, riid) {
        *ppv = &raw mut (*This).IPersistStorage_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IPersistMemory, riid) {
        *ppv = &raw mut (*This).IPersistMemory_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IPersistStreamInit, riid) {
        *ppv = &raw mut (*This).IPersistStreamInit_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IProvideClassInfo, riid) {
        *ppv = &raw mut (*This).IProvideClassInfo2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IProvideClassInfo2, riid) {
        *ppv = &raw mut (*This).IProvideClassInfo2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IConnectionPointContainer, riid) {
        *ppv = &raw mut (*This).doc_host.cps.IConnectionPointContainer_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IViewObject, riid) {
        *ppv = &raw mut (*This).IViewObject2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IViewObject2, riid) {
        *ppv = &raw mut (*This).IViewObject2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IOleInPlaceActiveObject, riid) {
        *ppv = &raw mut (*This).IOleInPlaceActiveObject_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IOleCommandTarget, riid) {
        *ppv = &raw mut (*This).IOleCommandTarget_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IServiceProvider, riid) {
        *ppv = &raw mut (*This).IServiceProvider_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDataObject, riid) {
        *ppv = &raw mut (*This).IDataObject_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IQuickActivate, riid) {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IRunnableObject, riid) {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IPerPropertyBrowsing, riid) {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IOleCache, riid) {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IOleInPlaceSite, riid) {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IObjectWithSite, riid) {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IViewObjectEx, riid) {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IOleLink, riid) {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IMarshal, riid) {
        return E_NOINTERFACE;
    } else if IsEqualGUID!(&raw const IID_IStdMarshalInfo, riid) {
        /* This is implemented since IE10 */
        WARN!("(%p)->(IID_IStdMarshalInfo %p) returning NULL\n", This, ppv);
        return E_NOINTERFACE;
    } else if HlinkFrame_QI(&raw mut (*This).hlink_frame, riid, ppv) != 0 {
        return S_OK;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn WebBrowser_AddRef(iface: *mut IUnknown) -> ULONG {
    let This: *mut WebBrowser = impl_from_IUnknown(iface);
    let ref_: LONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as LONG;
    return ref_ as ULONG;
}

unsafe extern "system" fn WebBrowser_Release(iface: *mut IUnknown) -> ULONG {
    let This: *mut WebBrowser = impl_from_IUnknown(iface);
    let mut ref_: LONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as LONG;

    if ref_ == 0 {
        if !(*This).sink.is_null() {
            IAdviseSink_Release((*This).sink);
        }

        if !(*This).advise_holder.is_null() {
            IOleAdviseHolder_Release((*This).advise_holder);
        }

        if !(*This).doc_host.document.is_null() {
            IUnknown_Release((*This).doc_host.document);
        }

        DocHost_Release(&raw mut (*This).doc_host);

        WebBrowser_OleObject_Destroy(This);

        free(This as *mut ::core::ffi::c_void);
        unlock_module();
    }

    return ref_ as ULONG;
}

unsafe extern "C" fn impl_from_IWebBrowser2(iface: *mut IWebBrowser2) -> *mut WebBrowser {
    CONTAINING_RECORD!(iface, WebBrowser, IWebBrowser2_iface)
}

unsafe extern "system" fn WebBrowser2_QueryInterface(iface: *mut IWebBrowser2, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);

    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppv);
}

unsafe extern "system" fn WebBrowser2_AddRef(iface: *mut IWebBrowser2) -> ULONG {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);

    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn WebBrowser2_Release(iface: *mut IWebBrowser2) -> ULONG {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);

    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "system" fn WebBrowser_GetTypeInfoCount(iface: *mut IWebBrowser2, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pctinfo);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn WebBrowser_GetTypeInfo(iface: *mut IWebBrowser2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut LPTYPEINFO) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%d %ld %p)\n", This, iTInfo, lcid, ppTInfo);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_typeinfo(IWebBrowser2_tid, &mut typeinfo);
    if ((hres) < 0) {
        return hres;
    }

    ITypeInfo_AddRef(typeinfo);
    *ppTInfo = typeinfo;
    return S_OK;
}

unsafe extern "system" fn WebBrowser_GetIDsOfNames(iface: *mut IWebBrowser2, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%s %p %d %ld %p)\n", This, debugstr_guid(riid), rgszNames, cNames, lcid, rgDispId);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_typeinfo(IWebBrowser2_tid, &mut typeinfo);
    if hres < 0 {
        return hres;
    }

    return ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
}

unsafe extern "system" fn WebBrowser_Invoke(iface: *mut IWebBrowser2, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%ld %s %ld %08x %p %p %p %p)\n", This, dispIdMember, debugstr_guid(riid), lcid, wFlags as i32, pDispParams, pVarResult, pExepInfo, puArgErr);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_typeinfo(IWebBrowser2_tid, &mut typeinfo);
    if hres < 0 {
        return hres;
    }

    return ITypeInfo_Invoke(typeinfo, (&raw mut (*This).IWebBrowser2_iface).cast(), dispIdMember, wFlags, pDispParams,
            pVarResult, pExepInfo, puArgErr);
}
unsafe extern "system" fn WebBrowser_GoBack(mut iface: *mut IWebBrowser2) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)\n", This);
    return go_back(&raw mut (*This).doc_host);
}

unsafe extern "system" fn WebBrowser_GoForward(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)\n", This);
    return go_forward(core::ptr::addr_of_mut!((*This).doc_host));
}

unsafe extern "system" fn WebBrowser_GoHome(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)\n", This);
    return go_home(core::ptr::addr_of_mut!((*This).doc_host));
}

unsafe extern "system" fn WebBrowser_GoSearch(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)\n", This);
    E_NOTIMPL
}
unsafe extern "system" fn WebBrowser_Navigate(
    iface: *mut IWebBrowser2,
    szUrl: BSTR,
    Flags: *mut VARIANT,
    TargetFrameName: *mut VARIANT,
    PostData: *mut VARIANT,
    Headers: *mut VARIANT,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%s %s %s %s %s)\n", This, debugstr_w(szUrl), debugstr_variant(Flags), debugstr_variant(TargetFrameName), debugstr_variant(PostData), debugstr_variant(Headers));

    return navigate_url(
        &raw mut (*This).doc_host,
        szUrl,
        Flags,
        TargetFrameName,
        PostData,
        Headers,
    );
}

unsafe extern "system" fn WebBrowser_Refresh(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)\n", This);

    return refresh_document(core::ptr::addr_of_mut!((*This).doc_host), core::ptr::null_mut());
}

unsafe extern "system" fn WebBrowser_Refresh2(iface: *mut IWebBrowser2, Level: *mut VARIANT) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_variant(Level));

    return refresh_document(core::ptr::addr_of_mut!((*This).doc_host), Level);
}
unsafe extern "system" fn WebBrowser_Stop(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)\n", This);
    return S_OK;
}
unsafe extern "system" fn WebBrowser_get_Application(iface: *mut IWebBrowser2, ppDisp: *mut *mut IDispatch) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, ppDisp);

    if ppDisp.is_null() {
        return E_POINTER;
    }

    *ppDisp = &raw mut (*This).IWebBrowser2_iface as *mut IDispatch;
    IDispatch_AddRef(*ppDisp);
    return S_OK;
}
unsafe extern "system" fn WebBrowser_get_Parent(
    iface: *mut IWebBrowser2,
    ppDisp: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p)\n", This, ppDisp);
    return E_NOTIMPL;
}

unsafe extern "system" fn WebBrowser_get_Container(iface: *mut IWebBrowser2, ppDisp: *mut *mut IDispatch) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p)\n", This, ppDisp);
    return E_NOTIMPL;
}

unsafe extern "system" fn WebBrowser_get_Document(
    iface: *mut IWebBrowser2,
    ppDisp: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, ppDisp);
    let mut disp: *mut IDispatch = core::ptr::null_mut();

    if !(*This).doc_host.document.is_null() {
        let mut hres: HRESULT;

        hres = IUnknown_QueryInterface((*This).doc_host.document, &IID_IDispatch, &mut disp as *mut *mut IDispatch as *mut *mut core::ffi::c_void);
        if hres >= 0 {
            let mut html_doc: *mut IDispatch = core::ptr::null_mut();

            /* Some broken apps cast returned IDispatch to IHTMLDocument2
             * without QueryInterface call */
            hres = IDispatch_QueryInterface(disp, &IID_IHTMLDocument2, &mut html_doc as *mut *mut IDispatch as *mut *mut core::ffi::c_void);
            if hres >= 0 {
                IDispatch_Release(disp);
                disp = html_doc;
            }
        }
    }

    *ppDisp = disp;
    if !disp.is_null() { S_OK } else { S_FALSE }
}
unsafe extern "system" fn WebBrowser_get_TopLevelContainer(
    iface: *mut IWebBrowser2,
    pBool: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p)\n", This, pBool);
    return E_NOTIMPL;
}
unsafe extern "system" fn WebBrowser_get_Type(
    iface: *mut IWebBrowser2,
    Type: *mut BSTR,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p)\n", This, Type);
    return E_NOTIMPL;
}

unsafe extern "system" fn WebBrowser_get_Left(iface: *mut IWebBrowser2, pl: *mut LONG) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pl);

    *pl = (*This).pos_rect.left;
    S_OK
}
unsafe extern "system" fn WebBrowser_put_Left(iface: *mut IWebBrowser2, Left: LONG) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%ld)\n", This, Left);
    let mut rect: RECT = core::mem::zeroed();

    if (*This).inplace.is_null() {
        return E_UNEXPECTED;
    }

    rect = (*This).pos_rect;
    rect.left = Left;

    return IOleInPlaceSiteEx_OnPosRectChange((*This).inplace, &raw mut rect as LPCRECT);
}

unsafe extern "system" fn WebBrowser_get_Top(iface: *mut IWebBrowser2, pl: *mut LONG) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pl);

    *pl = (*This).pos_rect.top;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_put_Top(iface: *mut IWebBrowser2, Top: LONG) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%ld)\n", This, Top);
    let mut rect: RECT = core::mem::zeroed();

    if (*This).inplace.is_null() {
        return E_UNEXPECTED;
    }

    rect = (*This).pos_rect;
    rect.top = Top;

    /* We don't really change the window position here.
     * We just notify the embedder that he should do so. */
    return IOleInPlaceSiteEx_OnPosRectChange((*This).inplace, &raw mut rect as LPCRECT);
}

unsafe extern "system" fn WebBrowser_get_Width(iface: *mut IWebBrowser2, pl: *mut LONG) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pl);

    *pl = (*This).pos_rect.right - (*This).pos_rect.left;
    return S_OK;
}

unsafe extern "system" fn WebBrowser_put_Width(iface: *mut IWebBrowser2, Width: LONG) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

    TRACE!("(%p)->(%ld)\n", This, Width);

    if (*This).inplace.is_null() {
        return E_UNEXPECTED;
    }

    rect = (*This).pos_rect;
    rect.right = rect.left + Width;

    /* We don't really change the window size here.
     * We just notify the embedder that he should do so. */
    return IOleInPlaceSiteEx_OnPosRectChange((*This).inplace, &mut rect as *mut RECT as LPCRECT);
}

unsafe extern "system" fn WebBrowser_get_Height(iface: *mut IWebBrowser2, pl: *mut LONG) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pl);

    *pl = (*This).pos_rect.bottom - (*This).pos_rect.top;
    return S_OK;
}

unsafe extern "system" fn WebBrowser_put_Height(iface: *mut IWebBrowser2, Height: LONG) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%ld)\n", This, Height);
    let mut rect: RECT = core::mem::zeroed();

    if (*This).inplace.is_null() {
        return E_UNEXPECTED;
    }

    rect = (*This).pos_rect;
    rect.bottom = rect.top + Height;

    return IOleInPlaceSiteEx_OnPosRectChange((*This).inplace, &mut rect as *mut RECT as LPCRECT);
}

unsafe extern "system" fn WebBrowser_get_LocationName(iface: *mut IWebBrowser2, LocationName: *mut BSTR) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, LocationName);
    let mut doc: *mut IHTMLDocument2 = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !(*This).doc_host.document.is_null()
        && (IUnknown_QueryInterface((*This).doc_host.document, &IID_IHTMLDocument2, &mut doc as *mut *mut IHTMLDocument2 as *mut *mut core::ffi::c_void) >= 0)
    {
        hres = IHTMLDocument2_get_title(doc, LocationName);
        if hres == S_OK && ((SysStringLen(*LocationName)) == 0) {
            SysFreeString(*LocationName);
            hres = get_location_url(&mut (*This).doc_host, LocationName);
        }
        IHTMLDocument2_Release(doc);
    } else {
        *LocationName = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr());
        hres = S_FALSE;
    }

    return hres;
}

unsafe extern "system" fn WebBrowser_get_LocationURL(iface: *mut IWebBrowser2, LocationURL: *mut BSTR) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, LocationURL);
    return get_location_url(core::ptr::addr_of_mut!((*This).doc_host), LocationURL);
}
unsafe extern "system" fn WebBrowser_get_Busy(
    iface: *mut IWebBrowser2,
    pBool: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pBool);

    *pBool = (*This).doc_host.busy;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_Quit(iface: *mut IWebBrowser2) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)\n", This);

    /* It's a InternetExplorer specific method, we have nothing to do here. */
    return E_FAIL;
}

unsafe extern "system" fn WebBrowser_ClientToWindow(iface: *mut IWebBrowser2, pcx: *mut i32, pcy: *mut i32) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p %p)\n", This, pcx, pcy);
    E_NOTIMPL
}

unsafe extern "system" fn WebBrowser_PutProperty(iface: *mut IWebBrowser2, szProperty: BSTR, vtValue: VARIANT) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn WebBrowser_GetProperty(iface: *mut IWebBrowser2, szProperty: BSTR, pvtValue: *mut VARIANT) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%s %s)\n", This, debugstr_w(szProperty as *const WCHAR), debugstr_variant(pvtValue));
    return E_NOTIMPL;
}
unsafe extern "system" fn WebBrowser_get_Name(iface: *mut IWebBrowser2, Name: *mut BSTR) -> HRESULT {
    static mut sName: [u16; 30] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x0020,
    0x0057, 0x0065, 0x0062, 0x0020, 0x0042, 0x0072, 0x006F, 0x0077, 0x0073, 0x0065,
    0x0072, 0x0020, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0000,
];
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);

    *Name = SysAllocString(&raw const sName as *const OLECHAR);

    return S_OK;
}
unsafe extern "system" fn WebBrowser_get_HWND(iface: *mut IWebBrowser2, pHWND: *mut SHANDLE_PTR) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pHWND);

    *pHWND = 0;
    return E_FAIL;
}
unsafe extern "system" fn WebBrowser_get_FullName(
    iface: *mut IWebBrowser2,
    FullName: *mut BSTR,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p)\n", This, FullName);
    return E_NOTIMPL;
}

unsafe extern "system" fn WebBrowser_get_Path(iface: *mut IWebBrowser2, Path: *mut BSTR) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p)\n", This, Path);
    let _ = Path;
    E_NOTIMPL
}
unsafe extern "system" fn WebBrowser_get_Visible(iface: *mut IWebBrowser2, pBool: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pBool);

    *pBool = (*This).visible;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_put_Visible(
    iface: *mut IWebBrowser2,
    Value: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, Value as i32);
    let mut arg: VARIANTARG = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::addr_of_mut!(arg),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 1,
        cNamedArgs: 0,
    };

    (*This).visible = Value;

    arg.n1.n2.vt = VT_BOOL;
    arg.n1.n2.n3.boolVal = Value;
    call_sink((*This).doc_host.cps.wbe2, (DISPID_ONVISIBLE) as DISPID, core::ptr::addr_of_mut!(dispparams));

    return S_OK;
}
unsafe extern "system" fn WebBrowser_get_StatusBar(
    iface: *mut IWebBrowser2,
    pBool: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pBool);

    *pBool = (*This).status_bar;
    return S_OK;
}

unsafe extern "system" fn WebBrowser_put_StatusBar(iface: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, Value as i32);
    let mut arg: VARIANTARG = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::addr_of_mut!(arg),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 1,
        cNamedArgs: 0,
    };

    (*This).status_bar = if Value != 0 { VARIANT_TRUE } else { VARIANT_FALSE };

    /* In opposition to InternetExplorer, all we should do here is
     * inform the embedder about the status bar change. */

    V_VT!(&mut arg) = VT_BOOL;
    V_BOOL!(&mut arg) = Value;
    call_sink((*This).doc_host.cps.wbe2, (DISPID_ONSTATUSBAR) as DISPID, core::ptr::addr_of_mut!(dispparams));

    S_OK
}

unsafe extern "system" fn WebBrowser_get_StatusText(iface: *mut IWebBrowser2, StatusText: *mut BSTR) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p)\n", This, StatusText);
    E_NOTIMPL
}

unsafe extern "system" fn WebBrowser_put_StatusText(iface: *mut IWebBrowser2, StatusText: BSTR) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_w(StatusText));
    E_NOTIMPL
}

unsafe extern "system" fn WebBrowser_get_ToolBar(iface: *mut IWebBrowser2, Value: *mut i32) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, Value);

    *Value = ((*This).tool_bar) as _;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_put_ToolBar(iface: *mut IWebBrowser2, Value: i32) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, Value);
    let mut arg: VARIANTARG = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::addr_of_mut!(arg),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 1,
        cNamedArgs: 0,
    };

    (*This).tool_bar = if Value != 0 { VARIANT_TRUE } else { VARIANT_FALSE };

    /* In opposition to InternetExplorer, all we should do here is
     * inform the embedder about the tool bar change. */

    V_VT!(&mut arg) = VT_BOOL;
    V_BOOL!(&mut arg) = (*This).tool_bar;
    call_sink((*This).doc_host.cps.wbe2, (DISPID_ONTOOLBAR) as DISPID, &mut dispparams);

    return S_OK;
}

unsafe extern "system" fn WebBrowser_get_MenuBar(iface: *mut IWebBrowser2, Value: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, Value);

    *Value = (*This).menu_bar;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_put_MenuBar(iface: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, Value as i32);
    let mut arg: VARIANTARG = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::addr_of_mut!(arg),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 1,
        cNamedArgs: 0,
    };

    (*This).menu_bar = if Value != 0 { VARIANT_TRUE } else { VARIANT_FALSE };

    // In opposition to InternetExplorer, all we should do here is
    // inform the embedder about the menu bar change.

    V_VT!(&mut arg) = VT_BOOL;
    V_BOOL!(&mut arg) = Value;
    call_sink((*This).doc_host.cps.wbe2, (DISPID_ONMENUBAR) as DISPID, &mut dispparams);

    S_OK
}

unsafe extern "system" fn WebBrowser_get_FullScreen(iface: *mut IWebBrowser2, pbFullScreen: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pbFullScreen);
    *pbFullScreen = (*This).full_screen;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_put_FullScreen(iface: *mut IWebBrowser2, bFullScreen: VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, bFullScreen as i32);
    let mut arg: VARIANTARG = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: &raw mut arg,
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 1,
        cNamedArgs: 0,
    };

    (*This).full_screen = if bFullScreen != 0 { VARIANT_TRUE } else { VARIANT_FALSE };

    V_VT!(&mut arg) = VT_BOOL;
    V_BOOL!(&mut arg) = bFullScreen;
    call_sink((*This).doc_host.cps.wbe2, (DISPID_ONFULLSCREEN) as DISPID, &mut dispparams);

    S_OK
}
unsafe extern "system" fn WebBrowser_Navigate2(iface: *mut IWebBrowser2, URL: *mut VARIANT, Flags: *mut VARIANT, TargetFrameName: *mut VARIANT, PostData: *mut VARIANT, Headers: *mut VARIANT) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%s %s %s %s %s)\n", This, debugstr_variant(URL), debugstr_variant(Flags), debugstr_variant(TargetFrameName), debugstr_variant(PostData), debugstr_variant(Headers));
    let mut url: LPCWSTR;

    if (*This).client.is_null() {
        return E_FAIL;
    }

    if (URL).is_null() {
        return S_OK;
    }

    match (V_VT!(URL)) as i32 {
        x if (x) as i32 == VT_BSTR => {
            url = V_BSTR!(URL);
        }
        x if (x) as i32 == VT_BSTR | VT_BYREF => {
            url = *V_BSTRREF!(URL);
        }
        _ => {
            FIXME!("Unsupported V_VT(URL) %d\n", V_VT!(URL) as i32);
            return E_INVALIDARG;
        }
    }

    return navigate_url(&raw mut (*This).doc_host, url, Flags, TargetFrameName, PostData, Headers);
}
unsafe extern "system" fn WebBrowser_QueryStatusWB(
    iface: *mut IWebBrowser2,
    cmdID: OLECMDID,
    pcmdf: *mut OLECMDF,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%d %p)\n", This, cmdID, pcmdf);
    let mut target: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut ole_command: [OLECMD; 1] = [OLECMD { cmdID: 0, cmdf: 0 }; 1];
    let mut hres: HRESULT;

    if pcmdf.is_null() {
        return E_POINTER;
    }
    ole_command[0].cmdID = cmdID;
    ole_command[0].cmdf = *pcmdf;

    if !(*This).container.is_null() {
        hres = IOleContainer_QueryInterface(
            (*This).container,
            &raw const IID_IOleCommandTarget,
            &raw mut target as *mut LPVOID,
        );
        if ((hres) < 0) {
            target = core::ptr::null_mut();
        }
    }
    if target.is_null() && !(*This).doc_host.document.is_null() {
        hres = IUnknown_QueryInterface(
            (*This).doc_host.document,
            &raw const IID_IOleCommandTarget,
            &raw mut target as *mut LPVOID,
        );
        if ((hres) < 0) {
            target = core::ptr::null_mut();
        }
    }

    if target.is_null() {
        return E_UNEXPECTED;
    }

    hres = IOleCommandTarget_QueryStatus(
        target,
        core::ptr::null(),
        1,
        ole_command.as_mut_ptr(),
        core::ptr::null_mut(),
    );
    if ((hres) >= 0) {
        *pcmdf = ole_command[0].cmdf;
    }
    if hres == OLECMDERR_E_NOTSUPPORTED {
        *pcmdf = 0;
        hres = S_OK;
    }
    IOleCommandTarget_Release(target);

    return hres;
}

unsafe extern "system" fn WebBrowser_ExecWB(iface: *mut IWebBrowser2, cmdID: OLECMDID, cmdexecopt: OLECMDEXECOPT, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%d %d %s %p)\n", This, cmdID, cmdexecopt, debugstr_variant(pvaIn), pvaOut);
    let mut target: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !(*This).container.is_null() {
        hres = IOleContainer_QueryInterface((*This).container, &raw const IID_IOleCommandTarget, &raw mut target as *mut LPVOID);
        if hres < 0 {
            target = core::ptr::null_mut();
        }
    }
    if target.is_null() && !(*This).doc_host.document.is_null() {
        hres = IUnknown_QueryInterface((*This).doc_host.document, &raw const IID_IOleCommandTarget, &raw mut target as *mut LPVOID);
        if hres < 0 {
            target = core::ptr::null_mut();
        }
    }

    if target.is_null() {
        return E_UNEXPECTED;
    }

    hres = IOleCommandTarget_Exec(target, core::ptr::null(), cmdID, cmdexecopt, pvaIn, pvaOut);
    IOleCommandTarget_Release(target);

    return hres;
}

unsafe extern "system" fn WebBrowser_ShowBrowserBar(iface: *mut IWebBrowser2, pvaClsid: *mut VARIANT, pvarShow: *mut VARIANT, pvarSize: *mut VARIANT) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    WINE_FIXME!("(%p)->(%s %s %s)\n", This, debugstr_variant(pvaClsid), debugstr_variant(pvarShow), debugstr_variant(pvarSize));
    E_NOTIMPL
}

unsafe extern "system" fn WebBrowser_get_ReadyState(iface: *mut IWebBrowser2, lpReadyState: *mut READYSTATE) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, lpReadyState);
    *lpReadyState = (*This).doc_host.ready_state;
    return S_OK;
}

unsafe extern "system" fn WebBrowser_get_Offline(iface: *mut IWebBrowser2, pbOffline: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pbOffline);

    *pbOffline = (*This).doc_host.offline;
    return S_OK;
}

unsafe extern "system" fn WebBrowser_put_Offline(iface: *mut IWebBrowser2, bOffline: VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, bOffline as i32);

    (*This).doc_host.offline = if bOffline != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn WebBrowser_get_Silent(iface: *mut IWebBrowser2, pbSilent: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pbSilent);

    *pbSilent = (*This).doc_host.silent;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_put_Silent(iface: *mut IWebBrowser2, bSilent: VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, bSilent as i32);

    (*This).doc_host.silent = if bSilent != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn WebBrowser_get_RegisterAsBrowser(iface: *mut IWebBrowser2, pbRegister: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p)\n", This, pbRegister);
    *pbRegister = (*This).register_browser;
    S_OK
}

unsafe extern "system" fn WebBrowser_put_RegisterAsBrowser(iface: *mut IWebBrowser2, bRegister: VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%x)\n", This, bRegister as i32);

    (*This).register_browser = if bRegister != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn WebBrowser_get_RegisterAsDropTarget(iface: *mut IWebBrowser2, pbRegister: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%p)\n", This, pbRegister);

    if pbRegister.is_null() {
        return E_INVALIDARG;
    }

    *pbRegister = 0;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_put_RegisterAsDropTarget(iface: *mut IWebBrowser2, bRegister: VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    FIXME!("(%p)->(%x)\n", This, bRegister as i32);
    return S_OK;
}

unsafe extern "system" fn WebBrowser_get_TheaterMode(iface: *mut IWebBrowser2, pbRegister: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, pbRegister);

    *pbRegister = (*This).theater_mode;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_put_TheaterMode(iface: *mut IWebBrowser2, bRegister: VARIANT_BOOL) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, bRegister as i32);
    let mut arg: VARIANTARG = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::addr_of_mut!(arg),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 1,
        cNamedArgs: 0,
    };

    (*This).theater_mode = if bRegister != 0 { VARIANT_TRUE } else { VARIANT_FALSE };

    /* In opposition to InternetExplorer, all we should do here is
     * inform the embedder about the theater mode change. */

    V_VT!(core::ptr::addr_of_mut!(arg)) = VT_BOOL;
    V_BOOL!(core::ptr::addr_of_mut!(arg)) = bRegister;
    call_sink((*This).doc_host.cps.wbe2, (DISPID_ONTHEATERMODE) as DISPID, core::ptr::addr_of_mut!(dispparams));

    S_OK
}

unsafe extern "system" fn WebBrowser_get_AddressBar(iface: *mut IWebBrowser2, Value: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, Value);

    *Value = (*This).address_bar;
    return S_OK;
}
unsafe extern "system" fn WebBrowser_put_AddressBar(
    iface: *mut IWebBrowser2,
    Value: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, Value as i32);
    let mut arg: VARIANTARG = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: &raw mut arg,
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 1,
        cNamedArgs: 0,
    };

    (*This).address_bar = if Value != 0 {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };

    /* In opposition to InternetExplorer, all we should do here is
     * inform the embedder about the address bar change. */

    V_VT!(&mut arg) = VT_BOOL;
    V_BOOL!(&mut arg) = Value;
    call_sink((*This).doc_host.cps.wbe2, (DISPID_ONADDRESSBAR) as DISPID, &raw mut dispparams);

    return S_OK;
}

unsafe extern "system" fn WebBrowser_get_Resizable(
    iface: *mut IWebBrowser2,
    Value: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%p)\n", This, Value);

    /* It's InternetExplorer object's method. We have nothing to do here. */
    return E_NOTIMPL;
}
unsafe extern "system" fn WebBrowser_put_Resizable(iface: *mut IWebBrowser2, Value: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IWebBrowser2(iface);
    TRACE!("(%p)->(%x)\n", This, Value as i32);
    let mut arg: VARIANTARG = core::mem::zeroed();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::addr_of_mut!(arg),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 1,
        cNamedArgs: 0,
    };

    /* In opposition to InternetExplorer, all we should do here is
     * inform the embedder about the resizable change. */

    V_VT!(&mut arg) = VT_BOOL;
    V_BOOL!(&mut arg) = Value;
    call_sink((*This).doc_host.cps.wbe2, (DISPID_WINDOWSETRESIZABLE) as DISPID, core::ptr::addr_of_mut!(dispparams));

    return S_OK;
}

unsafe extern "C" fn impl_from_IServiceProvider(iface: *mut IServiceProvider) -> *mut WebBrowser {
    return CONTAINING_RECORD!(iface, WebBrowser, IServiceProvider_iface);
}

unsafe extern "system" fn WBServiceProvider_QueryInterface(iface: *mut IServiceProvider, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IServiceProvider(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppv);
}

unsafe extern "system" fn WBServiceProvider_AddRef(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut WebBrowser = impl_from_IServiceProvider(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn WBServiceProvider_Release(iface: *mut IServiceProvider) -> ULONG {
    let This: *mut WebBrowser = impl_from_IServiceProvider(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}
unsafe extern "system" fn WBServiceProvider_QueryService(iface: *mut IServiceProvider, guidService: REFGUID, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IServiceProvider(iface);

    if IsEqualGUID!(&SID_SHTMLWindow, riid) {
        return IHTMLWindow2_QueryInterface(&mut (*This).doc_host.html_window.IHTMLWindow2_iface, riid, ppv);
    }

    if IsEqualGUID!(&IID_IBrowserService2, riid) {
        *ppv = core::ptr::null_mut();
        return E_FAIL;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "C" fn impl_from_DocHost(iface: *mut DocHost) -> *mut WebBrowser {
    return CONTAINING_RECORD!(iface, WebBrowser, doc_host);
}

unsafe extern "C" fn WebBrowser_addref(iface: *mut DocHost) -> ULONG {
    let This: *mut WebBrowser = impl_from_DocHost(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "C" fn WebBrowser_release(iface: *mut DocHost) -> ULONG {
    let This: *mut WebBrowser = impl_from_DocHost(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "C" fn DocHostContainer_get_docobj_rect(This: *mut DocHost, rc: *mut RECT) {
    GetClientRect((*This).frame_hwnd, rc);
}

unsafe extern "C" fn DocHostContainer_set_status_text(
    This: *mut DocHost,
    text: *const WCHAR,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "C" fn DocHostContainer_on_command_state_change(
    This: *mut DocHost,
    command: LONG,
    enable: BOOL,
) {}

unsafe extern "C" fn DocHostContainer_set_url(This: *mut DocHost, url: *const WCHAR) {}

unsafe extern "C" fn create_webbrowser(
    version: i32,
    outer: *mut IUnknown,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!("(%p %s %p) version=%d\n", outer, debugstr_guid(riid), ppv, version);
    let mut ret: *mut WebBrowser;
    let mut hres: HRESULT;

    if !outer.is_null() && ((IsEqualIID!(riid, &raw const IID_IUnknown)) == 0) {
        return CLASS_E_NOAGGREGATION;
    }

    ret = calloc(1, core::mem::size_of::<WebBrowser>()) as *mut WebBrowser;

    (*ret).IUnknown_inner.lpVtbl = &raw const internal_unk_vtbl;
    (*ret).IWebBrowser2_iface.lpVtbl = &raw const WebBrowser2Vtbl;
    (*ret).IServiceProvider_iface.lpVtbl = &raw const ServiceProviderVtbl;
    (*ret).ref_ = 1;
    (*ret).version = version;

    HlinkFrame_Init(
        &raw mut (*ret).hlink_frame,
        if !outer.is_null() { outer } else { &raw mut (*ret).IUnknown_inner },
        &raw mut (*ret).doc_host,
    );
    DocHost_Init(
        &raw mut (*ret).doc_host,
        &raw mut (*ret).IWebBrowser2_iface,
        &raw const DocHostContainerVtbl,
    );

    (*ret).visible = VARIANT_TRUE;
    (*ret).menu_bar = VARIANT_TRUE;
    (*ret).address_bar = VARIANT_TRUE;
    (*ret).status_bar = VARIANT_TRUE;
    (*ret).tool_bar = VARIANT_TRUE;

    WebBrowser_OleObject_Init(ret);
    WebBrowser_ViewObject_Init(ret);
    WebBrowser_Persist_Init(ret);
    WebBrowser_ClassInfo_Init(ret);

    lock_module();

    hres = IUnknown_QueryInterface(&raw mut (*ret).IUnknown_inner, riid, ppv);

    IUnknown_Release(&raw mut (*ret).IUnknown_inner);
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn WebBrowserV1_Create(iface: *mut IClassFactory, pOuter: *mut IUnknown, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return create_webbrowser(1, pOuter, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn WebBrowser_Create(iface: *mut IClassFactory, pOuter: *mut IUnknown, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return create_webbrowser(2, pOuter, riid, ppv);
}

// COM vtable tables — generated from webbrowser.c by vtbl_gen.py
/// webbrowser.c:190 `static const IUnknownVtbl internal_unk_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static internal_unk_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(WebBrowser_QueryInterface),
    AddRef: Some(WebBrowser_AddRef),
    Release: Some(WebBrowser_Release),
};

/// webbrowser.c:1108 `static const IWebBrowser2Vtbl WebBrowser2Vtbl`  (slot order: rust:types_amd64.rs)
pub static WebBrowser2Vtbl: IWebBrowser2Vtbl = IWebBrowser2Vtbl {
    QueryInterface: Some(WebBrowser2_QueryInterface),
    AddRef: Some(WebBrowser2_AddRef),
    Release: Some(WebBrowser2_Release),
    GetTypeInfoCount: Some(WebBrowser_GetTypeInfoCount),
    GetTypeInfo: Some(WebBrowser_GetTypeInfo),
    GetIDsOfNames: Some(WebBrowser_GetIDsOfNames),
    Invoke: Some(WebBrowser_Invoke),
    GoBack: Some(WebBrowser_GoBack),
    GoForward: Some(WebBrowser_GoForward),
    GoHome: Some(WebBrowser_GoHome),
    GoSearch: Some(WebBrowser_GoSearch),
    Navigate: Some(WebBrowser_Navigate),
    Refresh: Some(WebBrowser_Refresh),
    Refresh2: Some(WebBrowser_Refresh2),
    Stop: Some(WebBrowser_Stop),
    get_Application: Some(WebBrowser_get_Application),
    get_Parent: Some(WebBrowser_get_Parent),
    get_Container: Some(WebBrowser_get_Container),
    get_Document: Some(WebBrowser_get_Document),
    get_TopLevelContainer: Some(WebBrowser_get_TopLevelContainer),
    get_Type: Some(WebBrowser_get_Type),
    get_Left: Some(WebBrowser_get_Left),
    put_Left: Some(WebBrowser_put_Left),
    get_Top: Some(WebBrowser_get_Top),
    put_Top: Some(WebBrowser_put_Top),
    get_Width: Some(WebBrowser_get_Width),
    put_Width: Some(WebBrowser_put_Width),
    get_Height: Some(WebBrowser_get_Height),
    put_Height: Some(WebBrowser_put_Height),
    get_LocationName: Some(WebBrowser_get_LocationName),
    get_LocationURL: Some(WebBrowser_get_LocationURL),
    get_Busy: Some(WebBrowser_get_Busy),
    Quit: Some(WebBrowser_Quit),
    ClientToWindow: Some(WebBrowser_ClientToWindow),
    PutProperty: Some(WebBrowser_PutProperty),
    GetProperty: Some(WebBrowser_GetProperty),
    get_Name: Some(WebBrowser_get_Name),
    get_HWND: Some(WebBrowser_get_HWND),
    get_FullName: Some(WebBrowser_get_FullName),
    get_Path: Some(WebBrowser_get_Path),
    get_Visible: Some(WebBrowser_get_Visible),
    put_Visible: Some(WebBrowser_put_Visible),
    get_StatusBar: Some(WebBrowser_get_StatusBar),
    put_StatusBar: Some(WebBrowser_put_StatusBar),
    get_StatusText: Some(WebBrowser_get_StatusText),
    put_StatusText: Some(WebBrowser_put_StatusText),
    get_ToolBar: Some(WebBrowser_get_ToolBar),
    put_ToolBar: Some(WebBrowser_put_ToolBar),
    get_MenuBar: Some(WebBrowser_get_MenuBar),
    put_MenuBar: Some(WebBrowser_put_MenuBar),
    get_FullScreen: Some(WebBrowser_get_FullScreen),
    put_FullScreen: Some(WebBrowser_put_FullScreen),
    Navigate2: Some(WebBrowser_Navigate2),
    QueryStatusWB: Some(WebBrowser_QueryStatusWB),
    ExecWB: Some(WebBrowser_ExecWB),
    ShowBrowserBar: Some(WebBrowser_ShowBrowserBar),
    get_ReadyState: Some(WebBrowser_get_ReadyState),
    get_Offline: Some(WebBrowser_get_Offline),
    put_Offline: Some(WebBrowser_put_Offline),
    get_Silent: Some(WebBrowser_get_Silent),
    put_Silent: Some(WebBrowser_put_Silent),
    get_RegisterAsBrowser: Some(WebBrowser_get_RegisterAsBrowser),
    put_RegisterAsBrowser: Some(WebBrowser_put_RegisterAsBrowser),
    get_RegisterAsDropTarget: Some(WebBrowser_get_RegisterAsDropTarget),
    put_RegisterAsDropTarget: Some(WebBrowser_put_RegisterAsDropTarget),
    get_TheaterMode: Some(WebBrowser_get_TheaterMode),
    put_TheaterMode: Some(WebBrowser_put_TheaterMode),
    get_AddressBar: Some(WebBrowser_get_AddressBar),
    put_AddressBar: Some(WebBrowser_put_AddressBar),
    get_Resizable: Some(WebBrowser_get_Resizable),
    put_Resizable: Some(WebBrowser_put_Resizable),
};

/// webbrowser.c:1228 `static const IServiceProviderVtbl ServiceProviderVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ServiceProviderVtbl: IServiceProviderVtbl = IServiceProviderVtbl {
    QueryInterface: Some(WBServiceProvider_QueryInterface),
    AddRef: Some(WBServiceProvider_AddRef),
    Release: Some(WBServiceProvider_Release),
    QueryService: Some(WBServiceProvider_QueryService),
};

/// webbrowser.c:1271 `static const IDocHostContainerVtbl DocHostContainerVtbl`  (slot order: rust:types_amd64.rs)
pub static DocHostContainerVtbl: IDocHostContainerVtbl = IDocHostContainerVtbl {
    addref: Some(WebBrowser_addref),
    release: Some(WebBrowser_release),
    get_docobj_rect: Some(DocHostContainer_get_docobj_rect),
    set_status_text: Some(DocHostContainer_set_status_text),
    on_command_state_change: Some(DocHostContainer_on_command_state_change),
    set_url: Some(DocHostContainer_set_url),
};
