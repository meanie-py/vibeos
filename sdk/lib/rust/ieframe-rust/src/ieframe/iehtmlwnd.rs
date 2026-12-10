use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn get_window(
    doc_host: *mut DocHost,
    ret: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let mut doc_obj: *mut IHTMLDocument2 = core::ptr::null_mut::<IHTMLDocument2>();
    let mut hres: HRESULT = 0;

    if (*doc_host).document.is_null() {
        *ret = core::ptr::null_mut::<IHTMLWindow2>();
        return S_OK;
    }

    hres = IUnknown_QueryInterface(
        (*doc_host).document,
        core::ptr::addr_of!(IID_IHTMLDocument2),
        &mut doc_obj as *mut *mut IHTMLDocument2 as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    hres = IHTMLDocument2_get_parentWindow(doc_obj, ret);
    IHTMLDocument2_Release(doc_obj);
    return hres;
}

unsafe extern "C" fn impl_from_IHTMLWindow2(iface: *mut IHTMLWindow2) -> *mut IEHTMLWindow {
    return CONTAINING_RECORD!(iface, IEHTMLWindow, IHTMLWindow2_iface);
}
unsafe extern "system" fn IEHTMLWindow2_QueryInterface(
    iface: *mut IHTMLWindow2,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).IHTMLWindow2_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatch, riid) != false {
        *ppv = &raw mut (*This).IHTMLWindow2_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IHTMLFramesCollection2, riid) != false {
        *ppv = &raw mut (*This).IHTMLWindow2_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IHTMLWindow2, riid) != false {
        *ppv = &raw mut (*This).IHTMLWindow2_iface as *mut ::core::ffi::c_void;
    } else {
        WARN!(
            "(%p)->(%s %p)\n",
            This,
            debugstr_guid(riid as *const _GUID),
            ppv
        );
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn IEHTMLWindow2_AddRef(iface: *mut IHTMLWindow2) -> ULONG {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    TRACE!("(%p)\n", This);

    return IOleClientSite_AddRef(&raw mut (*(*This).doc_host).IOleClientSite_iface);
}

unsafe extern "system" fn IEHTMLWindow2_Release(iface: *mut IHTMLWindow2) -> ULONG {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    TRACE!("(%p)\n", This);

    return IOleClientSite_Release(&raw mut (*(*This).doc_host).IOleClientSite_iface);
}
unsafe extern "system" fn IEHTMLWindow2_GetTypeInfoCount(
    iface: *mut IHTMLWindow2,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_GetTypeInfo(
    iface: *mut IHTMLWindow2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_GetIDsOfNames(
    iface: *mut IHTMLWindow2,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_Invoke(
    iface: *mut IHTMLWindow2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_item(
    iface: *mut IHTMLWindow2,
    pvarIndex: *mut VARIANT,
    pvarResult: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!(
        "(%p)->(%s %p)\n",
        This,
        debugstr_variant(pvarIndex),
        pvarResult
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_length(
    iface: *mut IHTMLWindow2,
    p: *mut LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_frames(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLFramesCollection2,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_put_defaultStatus(
    iface: *mut IHTMLWindow2,
    v: BSTR,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_w(v));
    let _ = (This, v);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_get_defaultStatus(
    iface: *mut IHTMLWindow2,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_put_status(iface: *mut IHTMLWindow2, v: BSTR) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_w(v));
    impl_from_IHTMLWindow2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_status(
    iface: *mut IHTMLWindow2,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_setTimeout(
    iface: *mut IHTMLWindow2,
    expression: BSTR,
    msec: LONG,
    language: *mut VARIANT,
    timerID: *mut LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    WINE_FIXME!(
        "(%p)->(%s %ld %s %p)\n",
        This,
        debugstr_w(expression),
        msec,
        debugstr_variant(language),
        timerID
    );
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_clearTimeout(
    iface: *mut IHTMLWindow2,
    timerID: LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%ld)\n", This, timerID);
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_alert(iface: *mut IHTMLWindow2, message: BSTR) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_w(message));
    let _ = message;
    let _ = This;
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_confirm(
    iface: *mut IHTMLWindow2,
    message: BSTR,
    confirmed: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%s %p)\n", This, debugstr_w(message), confirmed);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_prompt(
    iface: *mut IHTMLWindow2,
    message: BSTR,
    dststr: BSTR,
    textdata: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!(
        "(%p)->(%s %s %p)\n",
        This,
        debugstr_w(message),
        debugstr_w(dststr),
        textdata
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_Image(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLImageElementFactory,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_get_location(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLLocation,
) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_get_history(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IOmHistory,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_close(iface: *mut IHTMLWindow2) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p) semi-stub\n", This);

    if (*(*This).doc_host).wb.is_null() {
        return E_UNEXPECTED;
    }

    return IWebBrowser2_put_Visible((*(*This).doc_host).wb, VARIANT_FALSE);
}
unsafe extern "system" fn IEHTMLWindow2_put_opener(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(&raw const v));
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_get_opener(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_navigator(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IOmNavigator,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_put_name(iface: *mut IHTMLWindow2, v: BSTR) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_w(v));
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_get_name(
    iface: *mut IHTMLWindow2,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_get_parent(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_open(
    iface: *mut IHTMLWindow2,
    url: BSTR,
    name: BSTR,
    features: BSTR,
    replace: VARIANT_BOOL,
    pomWindowResult: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!(
        "(%p)->(%s %s %s %x %p)\n",
        This,
        debugstr_w(url),
        debugstr_w(name),
        debugstr_w(features),
        replace as i32,
        pomWindowResult
    );
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_get_self(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_get_top(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_window(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLWindow2,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_navigate(iface: *mut IHTMLWindow2, url: BSTR) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_w(url));
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_put_onfocus(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_get_onfocus(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_put_onblur(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    let _ = (This, v);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_get_onblur(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_put_onload(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_get_onload(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_put_onbeforeunload(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_get_onbeforeunload(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_put_onunload(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_get_onunload(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_put_onhelp(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_variant(&raw const v));
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_onhelp(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_put_onerror(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    let _ = (This, v, E_NOTIMPL);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_onerror(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_put_onresize(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    let _ = &v;
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_get_onresize(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_put_onscroll(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_get_onscroll(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_get_document(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLDocument2,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    let mut window: *mut IHTMLWindow2 = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = get_window((*This).doc_host, &raw mut window);
    if hres < 0 as HRESULT {
        return hres;
    }

    if window.is_null() {
        *p = core::ptr::null_mut();
    } else {
        hres = IHTMLWindow2_get_document(window, p);
        IHTMLWindow2_Release(window);
    }
    return hres;
}

unsafe extern "system" fn IEHTMLWindow2_get_event(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLEventObj,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get__newEnum(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    let _ = p;
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_showModalDialog(
    iface: *mut IHTMLWindow2,
    dialog: BSTR,
    varArgIn: *mut VARIANT,
    varOptions: *mut VARIANT,
    varArgOut: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!(
        "(%p)->(%s %s %s %p)\n",
        This,
        debugstr_w(dialog),
        debugstr_variant(varArgIn),
        debugstr_variant(varOptions),
        varArgOut
    );
    impl_from_IHTMLWindow2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_showHelp(
    iface: *mut IHTMLWindow2,
    helpURL: BSTR,
    mut helpArg: VARIANT,
    features: BSTR,
) -> HRESULT {
    let mut This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    WINE_FIXME!(
        "(%p)->(%s %s %s)\n",
        This,
        debugstr_w(helpURL as *const u16),
        debugstr_variant(&raw mut helpArg),
        debugstr_w(features as *const u16)
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_screen(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLScreen,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_Option(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IHTMLOptionElementFactory,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_focus(iface: *mut IHTMLWindow2) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_get_closed(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_blur(iface: *mut IHTMLWindow2) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_scroll(
    iface: *mut IHTMLWindow2,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%ld %ld)\n", This, x, y);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_get_clientInformation(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IOmNavigator,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_setInterval(
    iface: *mut IHTMLWindow2,
    expression: BSTR,
    msec: LONG,
    language: *mut VARIANT,
    timerID: *mut LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!(
        "(%p)->(%s %ld %s %p)\n",
        This,
        debugstr_w(expression),
        msec,
        debugstr_variant(language),
        timerID
    );
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_clearInterval(
    iface: *mut IHTMLWindow2,
    timerID: LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%ld)\n", This, timerID);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_put_offscreenBuffering(
    iface: *mut IHTMLWindow2,
    v: VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    let _ = This;
    let _ = &v;
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_get_offscreenBuffering(
    iface: *mut IHTMLWindow2,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_execScript(
    iface: *mut IHTMLWindow2,
    scode: BSTR,
    language: BSTR,
    pvarRet: *mut VARIANT,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!(
        "(%p)->(%s %s %p)\n",
        This,
        debugstr_w(scode),
        debugstr_w(language as *const WCHAR),
        pvarRet
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_toString(
    iface: *mut IHTMLWindow2,
    String: *mut BSTR,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%p)\n", This, String);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_scrollBy(
    iface: *mut IHTMLWindow2,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%ld %ld)\n", This, x, y);
    return E_NOTIMPL;
}

unsafe extern "system" fn IEHTMLWindow2_scrollTo(
    iface: *mut IHTMLWindow2,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%ld %ld)\n", This, x, y);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_moveTo(
    iface: *mut IHTMLWindow2,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%ld %ld)\n", This, x, y);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_moveBy(
    iface: *mut IHTMLWindow2,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%ld %ld)\n", This, x, y);
    E_NOTIMPL
}

unsafe extern "system" fn IEHTMLWindow2_resizeTo(
    iface: *mut IHTMLWindow2,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%ld %ld)\n", This, x, y);
    return E_NOTIMPL;
}
unsafe extern "system" fn IEHTMLWindow2_resizeBy(
    iface: *mut IHTMLWindow2,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    FIXME!("(%p)->(%ld %ld)\n", This, x, y);
    E_NOTIMPL
}
unsafe extern "system" fn IEHTMLWindow2_get_external(
    iface: *mut IHTMLWindow2,
    p: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut IEHTMLWindow = impl_from_IHTMLWindow2(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn IEHTMLWindow_Init(doc_host: *mut DocHost) {
    (*doc_host).html_window.IHTMLWindow2_iface.lpVtbl = core::ptr::addr_of!(IEHTMLWindow2Vtbl);
    (*doc_host).html_window.doc_host = doc_host;
}

// COM vtable tables — generated from iehtmlwnd.c by vtbl_gen.py
/// iehtmlwnd.c:645 `static const IHTMLWindow2Vtbl IEHTMLWindow2Vtbl`  (slot order: rust:types_amd64.rs)
pub static IEHTMLWindow2Vtbl: IHTMLWindow2Vtbl = IHTMLWindow2Vtbl {
    QueryInterface: Some(IEHTMLWindow2_QueryInterface),
    AddRef: Some(IEHTMLWindow2_AddRef),
    Release: Some(IEHTMLWindow2_Release),
    GetTypeInfoCount: Some(IEHTMLWindow2_GetTypeInfoCount),
    GetTypeInfo: Some(IEHTMLWindow2_GetTypeInfo),
    GetIDsOfNames: Some(IEHTMLWindow2_GetIDsOfNames),
    Invoke: Some(IEHTMLWindow2_Invoke),
    item: Some(IEHTMLWindow2_item),
    get_length: Some(IEHTMLWindow2_get_length),
    get_frames: Some(IEHTMLWindow2_get_frames),
    put_defaultStatus: Some(IEHTMLWindow2_put_defaultStatus),
    get_defaultStatus: Some(IEHTMLWindow2_get_defaultStatus),
    put_status: Some(IEHTMLWindow2_put_status),
    get_status: Some(IEHTMLWindow2_get_status),
    setTimeout: Some(IEHTMLWindow2_setTimeout),
    clearTimeout: Some(IEHTMLWindow2_clearTimeout),
    alert: Some(IEHTMLWindow2_alert),
    confirm: Some(IEHTMLWindow2_confirm),
    prompt: Some(IEHTMLWindow2_prompt),
    get_Image: Some(IEHTMLWindow2_get_Image),
    get_location: Some(IEHTMLWindow2_get_location),
    get_history: Some(IEHTMLWindow2_get_history),
    close: Some(IEHTMLWindow2_close),
    put_opener: Some(IEHTMLWindow2_put_opener),
    get_opener: Some(IEHTMLWindow2_get_opener),
    get_navigator: Some(IEHTMLWindow2_get_navigator),
    put_name: Some(IEHTMLWindow2_put_name),
    get_name: Some(IEHTMLWindow2_get_name),
    get_parent: Some(IEHTMLWindow2_get_parent),
    open: Some(IEHTMLWindow2_open),
    get_self: Some(IEHTMLWindow2_get_self),
    get_top: Some(IEHTMLWindow2_get_top),
    get_window: Some(IEHTMLWindow2_get_window),
    navigate: Some(IEHTMLWindow2_navigate),
    put_onfocus: Some(IEHTMLWindow2_put_onfocus),
    get_onfocus: Some(IEHTMLWindow2_get_onfocus),
    put_onblur: Some(IEHTMLWindow2_put_onblur),
    get_onblur: Some(IEHTMLWindow2_get_onblur),
    put_onload: Some(IEHTMLWindow2_put_onload),
    get_onload: Some(IEHTMLWindow2_get_onload),
    put_onbeforeunload: Some(IEHTMLWindow2_put_onbeforeunload),
    get_onbeforeunload: Some(IEHTMLWindow2_get_onbeforeunload),
    put_onunload: Some(IEHTMLWindow2_put_onunload),
    get_onunload: Some(IEHTMLWindow2_get_onunload),
    put_onhelp: Some(IEHTMLWindow2_put_onhelp),
    get_onhelp: Some(IEHTMLWindow2_get_onhelp),
    put_onerror: Some(IEHTMLWindow2_put_onerror),
    get_onerror: Some(IEHTMLWindow2_get_onerror),
    put_onresize: Some(IEHTMLWindow2_put_onresize),
    get_onresize: Some(IEHTMLWindow2_get_onresize),
    put_onscroll: Some(IEHTMLWindow2_put_onscroll),
    get_onscroll: Some(IEHTMLWindow2_get_onscroll),
    get_document: Some(IEHTMLWindow2_get_document),
    get_event: Some(IEHTMLWindow2_get_event),
    get__newEnum: Some(IEHTMLWindow2_get__newEnum),
    showModalDialog: Some(IEHTMLWindow2_showModalDialog),
    showHelp: Some(IEHTMLWindow2_showHelp),
    get_screen: Some(IEHTMLWindow2_get_screen),
    get_Option: Some(IEHTMLWindow2_get_Option),
    focus: Some(IEHTMLWindow2_focus),
    get_closed: Some(IEHTMLWindow2_get_closed),
    blur: Some(IEHTMLWindow2_blur),
    scroll: Some(IEHTMLWindow2_scroll),
    get_clientInformation: Some(IEHTMLWindow2_get_clientInformation),
    setInterval: Some(IEHTMLWindow2_setInterval),
    clearInterval: Some(IEHTMLWindow2_clearInterval),
    put_offscreenBuffering: Some(IEHTMLWindow2_put_offscreenBuffering),
    get_offscreenBuffering: Some(IEHTMLWindow2_get_offscreenBuffering),
    execScript: Some(IEHTMLWindow2_execScript),
    toString: Some(IEHTMLWindow2_toString),
    scrollBy: Some(IEHTMLWindow2_scrollBy),
    scrollTo: Some(IEHTMLWindow2_scrollTo),
    moveTo: Some(IEHTMLWindow2_moveTo),
    moveBy: Some(IEHTMLWindow2_moveBy),
    resizeTo: Some(IEHTMLWindow2_resizeTo),
    resizeBy: Some(IEHTMLWindow2_resizeBy),
    get_external: Some(IEHTMLWindow2_get_external),
};
