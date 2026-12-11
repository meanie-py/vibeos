use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InPlaceFrame {
    pub IOleInPlaceFrame_iface: IOleInPlaceFrame,
    pub ref_: LONG,
}
pub type PInPlaceFrame = *mut InPlaceFrame;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct InPlaceUIWindow {
    pub IOleInPlaceUIWindow_iface: IOleInPlaceUIWindow,
    pub ref_: LONG,
}
pub type PInPlaceUIWindow = *mut InPlaceUIWindow;
unsafe extern "C" fn impl_from_IOleInPlaceFrame(iface: *mut IOleInPlaceFrame) -> *mut InPlaceFrame {
    (iface as *mut u8).sub(core::mem::offset_of!(InPlaceFrame, IOleInPlaceFrame_iface)) as *mut InPlaceFrame
}

unsafe extern "system" fn InPlaceFrame_QueryInterface(iface: *mut IOleInPlaceFrame, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).IOleInPlaceFrame_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IOleWindow, riid) != false {
        *ppv = &raw mut (*This).IOleInPlaceFrame_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IOleInPlaceUIWindow, riid) != false {
        *ppv = &raw mut (*This).IOleInPlaceFrame_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IOleInPlaceFrame, riid) != false {
        *ppv = &raw mut (*This).IOleInPlaceFrame_iface as *mut core::ffi::c_void;
    } else {
        WARN!(
            b"Unsopported interface %s\n\0".as_ptr() as PCHAR,
            debugstr_mshtml_guid(riid),
        );
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn InPlaceFrame_AddRef(iface: *mut IOleInPlaceFrame) -> ULONG {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn InPlaceFrame_Release(iface: *mut IOleInPlaceFrame) -> ULONG {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    let ref_0: LONG = InterlockedDecrement(&raw mut (*This).ref_);
    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn InPlaceFrame_GetWindow(iface: *mut IOleInPlaceFrame, phwnd: *mut HWND) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    E_NOTIMPL
}

unsafe extern "system" fn InPlaceFrame_ContextSensitiveHelp(iface: *mut IOleInPlaceFrame, fEnterMode: BOOL) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    let _ = This;
    let _ = fEnterMode;
    E_NOTIMPL
}

unsafe extern "system" fn InPlaceFrame_GetBorder(iface: *mut IOleInPlaceFrame, lprectBorder: LPRECT) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    let _ = lprectBorder;
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_RequestBorderSpace(iface: *mut IOleInPlaceFrame, pborderwidths: LPCBORDERWIDTHS) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    let _ = (This, pborderwidths);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_SetBorderSpace(iface: *mut IOleInPlaceFrame, pborderwidths: LPCBORDERWIDTHS) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    let _ = This;
    let _ = pborderwidths;
    E_NOTIMPL
}
unsafe extern "system" fn InPlaceFrame_SetActiveObject(
    iface: *mut IOleInPlaceFrame,
    pActiveObject: *mut IOleInPlaceActiveObject,
    pszObjName: LPCOLESTR,
) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_InsertMenus(iface: *mut IOleInPlaceFrame, hmenuShared: HMENU, lpMenuWidths: LPOLEMENUGROUPWIDTHS) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn InPlaceFrame_SetMenu(iface: *mut IOleInPlaceFrame, hmenuShared: HMENU, holemenu: HOLEMENU, hwndActiveObject: HWND) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn InPlaceFrame_RemoveMenus(iface: *mut IOleInPlaceFrame, hmenuShared: HMENU) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    let _ = (This, hmenuShared);
    E_NOTIMPL
}

unsafe extern "system" fn InPlaceFrame_SetStatusText(iface: *mut IOleInPlaceFrame, pszStatusText: LPCOLESTR) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    let _ = pszStatusText;
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_EnableModeless(iface: *mut IOleInPlaceFrame, fEnable: BOOL) -> HRESULT {
    let This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    let _ = This;
    let _ = fEnable;
    E_NOTIMPL
}

unsafe extern "system" fn InPlaceFrame_TranslateAccelerator(iface: *mut IOleInPlaceFrame, lpmsg: LPMSG, wID: WORD) -> HRESULT {
    let _This: *mut InPlaceFrame = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_ip_frame(ret: *mut *mut IOleInPlaceFrame) -> HRESULT {
    let mut frame: *mut InPlaceFrame = heap_alloc_zero(core::mem::size_of::<InPlaceFrame>() as size_t) as *mut InPlaceFrame;
    if frame.is_null() {
        return E_OUTOFMEMORY;
    }

    (*frame).IOleInPlaceFrame_iface.lpVtbl = &raw const OleInPlaceFrameVtbl;
    (*frame).ref_ = 1;

    *ret = &raw mut (*frame).IOleInPlaceFrame_iface;
    return S_OK;
}
unsafe extern "C" fn impl_from_IOleInPlaceUIWindow(iface: *mut IOleInPlaceUIWindow) -> *mut InPlaceUIWindow {
    CONTAINING_RECORD!(iface, InPlaceUIWindow, IOleInPlaceUIWindow_iface)
}

unsafe extern "system" fn InPlaceUIWindow_QueryInterface(iface: *mut IOleInPlaceUIWindow, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut InPlaceUIWindow = impl_from_IOleInPlaceUIWindow(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IOleInPlaceUIWindow_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IOleWindow, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IOleInPlaceUIWindow_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IOleInPlaceUIWindow, riid) {
        *ppv = core::ptr::addr_of_mut!((*This).IOleInPlaceUIWindow_iface) as *mut core::ffi::c_void;
    } else {
        WARN!(b"Unsopported interface %s\n\0".as_ptr() as PCHAR, debugstr_mshtml_guid(riid));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn InPlaceUIWindow_AddRef(iface: *mut IOleInPlaceUIWindow) -> ULONG {
    let This: *mut InPlaceUIWindow = impl_from_IOleInPlaceUIWindow(iface);
    let ref_ = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn InPlaceUIWindow_Release(iface: *mut IOleInPlaceUIWindow) -> ULONG {
    let This: *mut InPlaceUIWindow = impl_from_IOleInPlaceUIWindow(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn InPlaceUIWindow_GetWindow(iface: *mut IOleInPlaceUIWindow, phwnd: *mut HWND) -> HRESULT {
    let _This: *mut InPlaceUIWindow = impl_from_IOleInPlaceUIWindow(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceUIWindow_ContextSensitiveHelp(iface: *mut IOleInPlaceUIWindow, fEnterMode: BOOL) -> HRESULT {
    let This: *mut InPlaceUIWindow = impl_from_IOleInPlaceUIWindow(iface);
    let _ = (This, fEnterMode);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceUIWindow_GetBorder(iface: *mut IOleInPlaceUIWindow, lprectBorder: LPRECT) -> HRESULT {
    let _This: *mut InPlaceUIWindow = impl_from_IOleInPlaceUIWindow(iface);
    let _ = lprectBorder;
    E_NOTIMPL
}

unsafe extern "system" fn InPlaceUIWindow_RequestBorderSpace(
    iface: *mut IOleInPlaceUIWindow,
    _pborderwidths: LPCBORDERWIDTHS,
) -> HRESULT {
    let _This: *mut InPlaceUIWindow = impl_from_IOleInPlaceUIWindow(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceUIWindow_SetBorderSpace(iface: *mut IOleInPlaceUIWindow, pborderwidths: LPCBORDERWIDTHS) -> HRESULT {
    let _ = pborderwidths;
    let This: *mut InPlaceUIWindow = impl_from_IOleInPlaceUIWindow(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceUIWindow_SetActiveObject(iface: *mut IOleInPlaceUIWindow, pActiveObject: *mut IOleInPlaceActiveObject, pszObjName: LPCOLESTR) -> HRESULT {
    let This: *mut InPlaceUIWindow = impl_from_IOleInPlaceUIWindow(iface);
    let _ = (pActiveObject, pszObjName);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn create_ip_window(ret: *mut *mut IOleInPlaceUIWindow) -> HRESULT {
    let mut uiwindow: *mut InPlaceUIWindow = core::ptr::null_mut();
    uiwindow = heap_alloc_zero(core::mem::size_of::<InPlaceUIWindow>() as size_t) as *mut InPlaceUIWindow;
    if uiwindow.is_null() {
        return E_OUTOFMEMORY;
    }

    (*uiwindow).IOleInPlaceUIWindow_iface.lpVtbl = core::ptr::addr_of!(OleInPlaceUIWindowVtbl);
    (*uiwindow).ref_ = 1;

    *ret = core::ptr::addr_of_mut!((*uiwindow).IOleInPlaceUIWindow_iface);
    return S_OK;
}

// COM vtable tables — generated from ipwindow.c by vtbl_gen.py
/// ipwindow.c:171 `static const IOleInPlaceFrameVtbl OleInPlaceFrameVtbl`  (slot order: com-sys/bindgen_i386.rs)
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
    TranslateAcceleratorA: Some(InPlaceFrame_TranslateAccelerator),
};

/// ipwindow.c:305 `static const IOleInPlaceUIWindowVtbl OleInPlaceUIWindowVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceUIWindowVtbl: IOleInPlaceUIWindowVtbl = IOleInPlaceUIWindowVtbl {
    QueryInterface: Some(InPlaceUIWindow_QueryInterface),
    AddRef: Some(InPlaceUIWindow_AddRef),
    Release: Some(InPlaceUIWindow_Release),
    GetWindow: Some(InPlaceUIWindow_GetWindow),
    ContextSensitiveHelp: Some(InPlaceUIWindow_ContextSensitiveHelp),
    GetBorder: Some(InPlaceUIWindow_GetBorder),
    RequestBorderSpace: Some(InPlaceUIWindow_RequestBorderSpace),
    SetBorderSpace: Some(InPlaceUIWindow_SetBorderSpace),
    SetActiveObject: Some(InPlaceUIWindow_SetActiveObject),
};
