use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn impl_from_IOleInPlaceFrame(iface: *mut IOleInPlaceFrame) -> *mut DocHost {
    return CONTAINING_RECORD!(iface, DocHost, IOleInPlaceFrame_iface);
}

unsafe extern "system" fn InPlaceFrame_QueryInterface(iface: *mut IOleInPlaceFrame, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) {
        *ppv = &mut (*This).IOleInPlaceFrame_iface as *mut _ as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IOleWindow, riid) {
        *ppv = &mut (*This).IOleInPlaceFrame_iface as *mut _ as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IOleInPlaceUIWindow, riid) {
        *ppv = &mut (*This).IOleInPlaceFrame_iface as *mut _ as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IOleInPlaceFrame, riid) {
        *ppv = &mut (*This).IOleInPlaceFrame_iface as *mut _ as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        WARN!("Unsopported interface %s\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn InPlaceFrame_AddRef(iface: *mut IOleInPlaceFrame) -> ULONG {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn InPlaceFrame_Release(iface: *mut IOleInPlaceFrame) -> ULONG {
    let mut This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn InPlaceFrame_GetWindow(iface: *mut IOleInPlaceFrame, phwnd: *mut HWND) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%p)\n", This, phwnd);
    E_NOTIMPL
}

unsafe extern "system" fn InPlaceFrame_ContextSensitiveHelp(iface: *mut IOleInPlaceFrame, fEnterMode: BOOL) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%x)\n", This, fEnterMode);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_GetBorder(iface: *mut IOleInPlaceFrame, lprectBorder: LPRECT) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%p)\n", This, lprectBorder);
    let _ = lprectBorder;
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_RequestBorderSpace(
    iface: *mut IOleInPlaceFrame,
    pborderwidths: LPCBORDERWIDTHS,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%p)\n", This, pborderwidths);
    return E_NOTIMPL;
}
unsafe extern "system" fn InPlaceFrame_SetBorderSpace(
    iface: *mut IOleInPlaceFrame,
    pborderwidths: LPCBORDERWIDTHS,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%p)\n", This, pborderwidths);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_SetActiveObject(
    iface: *mut IOleInPlaceFrame,
    pActiveObject: *mut IOleInPlaceActiveObject,
    pszObjName: LPCOLESTR,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%p %s)\n", This, pActiveObject, debugstr_w(pszObjName));
    E_NOTIMPL
}

unsafe extern "system" fn InPlaceFrame_InsertMenus(
    iface: *mut IOleInPlaceFrame,
    hmenuShared: HMENU,
    lpMenuWidths: LPOLEMENUGROUPWIDTHS,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%p %p)\n", This, hmenuShared, lpMenuWidths);
    E_NOTIMPL
}
unsafe extern "system" fn InPlaceFrame_SetMenu(
    iface: *mut IOleInPlaceFrame,
    hmenuShared: HMENU,
    holemenu: HOLEMENU,
    hwndActiveObject: HWND,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%p %p %p)\n", This, hmenuShared, holemenu, hwndActiveObject);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_RemoveMenus(iface: *mut IOleInPlaceFrame, hmenuShared: HMENU) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%p)\n", This, hmenuShared);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_SetStatusText(
    iface: *mut IOleInPlaceFrame,
    pszStatusText: LPCOLESTR,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_w(pszStatusText));
    return ((*(*This).container_vtbl).set_status_text)
        .unwrap_unchecked()(This, pszStatusText);
}

unsafe extern "system" fn InPlaceFrame_EnableModeless(iface: *mut IOleInPlaceFrame, fEnable: BOOL) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    FIXME!("(%p)->(%x)\n", This, fEnable);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_TranslateAccelerator(
    iface: *mut IOleInPlaceFrame,
    lpmsg: LPMSG,
    wID: WORD,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    WINE_FIXME!("(%p)->(%p %d)\n", This, lpmsg, wID as i32);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn DocHost_Frame_Init(This: *mut DocHost) {
    (*This).IOleInPlaceFrame_iface.lpVtbl = core::ptr::addr_of!(OleInPlaceFrameVtbl);
}

// COM vtable tables — generated from frame.c by vtbl_gen.py
/// frame.c:164 `static const IOleInPlaceFrameVtbl OleInPlaceFrameVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceFrameVtbl: IOleInPlaceFrameVtbl = IOleInPlaceFrameVtbl {
    QueryInterface: Some(InPlaceFrame_QueryInterface),
    AddRef: Some(InPlaceFrame_AddRef),
    Release: Some(InPlaceFrame_Release),
    GetWindow: Some(InPlaceFrame_GetWindow),
    ContextSensitiveHelp: Some(InPlaceFrame_ContextSensitiveHelp),
    GetBorder: Some(InPlaceFrame_GetBorder),
    RequestBorderSpace: Some(InPlaceFrame_RequestBorderSpace),
    SetBorderSpace: Some(InPlaceFrame_SetBorderSpace),
    SetActiveObject: Some(InPlaceFrame_SetActiveObject),
    InsertMenus: Some(InPlaceFrame_InsertMenus),
    SetMenu: Some(InPlaceFrame_SetMenu),
    RemoveMenus: Some(InPlaceFrame_RemoveMenus),
    SetStatusText: Some(InPlaceFrame_SetStatusText),
    EnableModeless: Some(InPlaceFrame_EnableModeless),
    TranslateAccelerator: Some(InPlaceFrame_TranslateAccelerator),
};
