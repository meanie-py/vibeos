use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// No file-scope declarations to emit: both `static const` items are COM vtable tables (`OleInPlaceActiveObjectVtbl`, `OleInPlaceObjectWindowlessVtbl`), which are generated from the bindgen structs and skipped per the rules.

unsafe extern "C" fn impl_from_IOleInPlaceActiveObject(
    iface: *mut IOleInPlaceActiveObject,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IOleInPlaceActiveObject_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn OleInPlaceActiveObject_QueryInterface(iface: *mut IOleInPlaceActiveObject, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn OleInPlaceActiveObject_AddRef(iface: *mut IOleInPlaceActiveObject) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);
    htmldoc_addref(This)
}

unsafe extern "system" fn OleInPlaceActiveObject_Release(iface: *mut IOleInPlaceActiveObject) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn OleInPlaceActiveObject_GetWindow(iface: *mut IOleInPlaceActiveObject, phwnd: *mut HWND) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);

    if phwnd.is_null() {
        return E_INVALIDARG;
    }

    if (*(*This).doc_obj).in_place_active == 0 {
        *phwnd = core::ptr::null_mut();
        return E_FAIL;
    }

    *phwnd = (*(*This).doc_obj).hwnd;
    return S_OK;
}

unsafe extern "system" fn OleInPlaceActiveObject_ContextSensitiveHelp(iface: *mut IOleInPlaceActiveObject, fEnterMode: BOOL) -> HRESULT {
    let _This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleInPlaceActiveObject_TranslateAccelerator(iface: *mut IOleInPlaceActiveObject, lpmsg: LPMSG) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);
    let _ = (This, lpmsg);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleInPlaceActiveObject_OnFrameWindowActivate(iface: *mut IOleInPlaceActiveObject, fActivate: BOOL) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);
    if !(*(*This).doc_obj).hostui.is_null() {
        IDocHostUIHandler_OnFrameWindowActivate((*(*This).doc_obj).hostui, fActivate);
    }
    return S_OK;
}

unsafe extern "system" fn OleInPlaceActiveObject_OnDocWindowActivate(iface: *mut IOleInPlaceActiveObject, fActivate: BOOL) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);
    E_NOTIMPL
}

unsafe extern "system" fn OleInPlaceActiveObject_ResizeBorder(iface: *mut IOleInPlaceActiveObject, prcBorder: LPCRECT, pUIWindow: *mut IOleInPlaceUIWindow, fFrameWindow: BOOL) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);
    let _ = (This, prcBorder, pUIWindow, fFrameWindow);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleInPlaceActiveObject_EnableModeless(iface: *mut IOleInPlaceActiveObject, fEnable: BOOL) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceActiveObject(iface);
    let _ = This;
    let _ = fEnable;
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IOleInPlaceObjectWindowless(
    iface: *mut IOleInPlaceObjectWindowless,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IOleInPlaceObjectWindowless_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn OleInPlaceObjectWindowless_QueryInterface(iface: *mut IOleInPlaceObjectWindowless, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    htmldoc_query_interface(This, riid, ppv)
}

unsafe extern "system" fn OleInPlaceObjectWindowless_AddRef(iface: *mut IOleInPlaceObjectWindowless) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn OleInPlaceObjectWindowless_Release(iface: *mut IOleInPlaceObjectWindowless) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn OleInPlaceObjectWindowless_GetWindow(iface: *mut IOleInPlaceObjectWindowless, phwnd: *mut HWND) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    IOleInPlaceActiveObject_GetWindow(core::ptr::addr_of_mut!((*This).IOleInPlaceActiveObject_iface), phwnd)
}
unsafe extern "system" fn OleInPlaceObjectWindowless_ContextSensitiveHelp(iface: *mut IOleInPlaceObjectWindowless, fEnterMode: BOOL) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    IOleInPlaceActiveObject_ContextSensitiveHelp(core::ptr::addr_of_mut!((*This).IOleInPlaceActiveObject_iface), fEnterMode)
}

unsafe extern "system" fn OleInPlaceObjectWindowless_InPlaceDeactivate(iface: *mut IOleInPlaceObjectWindowless) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    if (*(*This).doc_obj).ui_active != 0 {
        IOleDocumentView_UIActivate(&raw mut (*This).IOleDocumentView_iface, FALSE);
    }
    (*(*This).doc_obj).window_active = FALSE;
    if (*(*This).doc_obj).in_place_active == 0 {
        return S_OK;
    }
    if !(*(*This).doc_obj).frame.is_null() {
        IOleInPlaceFrame_Release((*(*This).doc_obj).frame);
        (*(*This).doc_obj).frame = core::ptr::null_mut();
    }
    if !(*(*This).doc_obj).hwnd.is_null() {
        ShowWindow((*(*This).doc_obj).hwnd, SW_HIDE);
        SetWindowPos(
            (*(*This).doc_obj).hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
        );
    }
    (*(*This).doc_obj).focus = FALSE;
    notif_focus((*This).doc_obj);
    (*(*This).doc_obj).in_place_active = FALSE;
    if !(*(*This).doc_obj).ipsite.is_null() {
        let mut ipsiteex: *mut IOleInPlaceSiteEx = core::ptr::null_mut();
        let mut hres: HRESULT = 0;
        hres = IOleInPlaceSite_QueryInterface(
            (*(*This).doc_obj).ipsite,
            &raw const IID_IOleInPlaceSiteEx,
            &raw mut ipsiteex as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            IOleInPlaceSiteEx_OnInPlaceDeactivateEx(ipsiteex, TRUE);
            IOleInPlaceSiteEx_Release(ipsiteex);
        } else {
            IOleInPlaceSite_OnInPlaceDeactivate((*(*This).doc_obj).ipsite);
        }
    }
    return S_OK;
}

unsafe extern "system" fn OleInPlaceObjectWindowless_UIDeactivate(iface: *mut IOleInPlaceObjectWindowless) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    let _ = This;
    E_NOTIMPL
}

unsafe extern "system" fn OleInPlaceObjectWindowless_SetObjectRects(iface: *mut IOleInPlaceObjectWindowless, lprcPosRect: LPCRECT, lprcClipRect: LPCRECT) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    let _ = This;
    let _ = (lprcPosRect, lprcClipRect);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleInPlaceObjectWindowless_ReactivateAndUndo(iface: *mut IOleInPlaceObjectWindowless) -> HRESULT {
    let _This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleInPlaceObjectWindowless_OnWindowMessage(iface: *mut IOleInPlaceObjectWindowless, msg: UINT, wParam: WPARAM, lParam: LPARAM, lpResult: *mut LRESULT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/olewnd.c\0".as_ptr() as *const ::core::ffi::c_char,
            b"OleInPlaceObjectWindowless_OnWindowMessage\0".as_ptr() as *const ::core::ffi::c_char,
            239 as ::core::ffi::c_int,
            b"(%p)->(%u %lu %lu %p)\n\0".as_ptr() as *const ::core::ffi::c_char,
            This,
            msg,
            wParam,
            lParam,
            lpResult,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn OleInPlaceObjectWindowless_GetDropTarget(iface: *mut IOleInPlaceObjectWindowless, ppDropTarget: *mut *mut IDropTarget) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleInPlaceObjectWindowless(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDocument_Window_Init(This: *mut HTMLDocument) {
    (*This).IOleInPlaceActiveObject_iface.lpVtbl = &raw const OleInPlaceActiveObjectVtbl;
    (*This).IOleInPlaceObjectWindowless_iface.lpVtbl = &raw const OleInPlaceObjectWindowlessVtbl;
}

// COM vtable tables — generated from olewnd.c by vtbl_gen.py
/// olewnd.c:115 `static const IOleInPlaceActiveObjectVtbl OleInPlaceActiveObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceActiveObjectVtbl: IOleInPlaceActiveObjectVtbl = IOleInPlaceActiveObjectVtbl {
    QueryInterface: Some(OleInPlaceActiveObject_QueryInterface),
    AddRef: Some(OleInPlaceActiveObject_AddRef),
    Release: Some(OleInPlaceActiveObject_Release),
    GetWindow: Some(OleInPlaceActiveObject_GetWindow),
    ContextSensitiveHelp: Some(OleInPlaceActiveObject_ContextSensitiveHelp),
    TranslateAcceleratorA: Some(OleInPlaceActiveObject_TranslateAccelerator),
    OnFrameWindowActivate: Some(OleInPlaceActiveObject_OnFrameWindowActivate),
    OnDocWindowActivate: Some(OleInPlaceActiveObject_OnDocWindowActivate),
    ResizeBorder: Some(OleInPlaceActiveObject_ResizeBorder),
    EnableModeless: Some(OleInPlaceActiveObject_EnableModeless),
};

/// olewnd.c:251 `static const IOleInPlaceObjectWindowlessVtbl OleInPlaceObjectWindowlessVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceObjectWindowlessVtbl: IOleInPlaceObjectWindowlessVtbl = IOleInPlaceObjectWindowlessVtbl {
    QueryInterface: Some(OleInPlaceObjectWindowless_QueryInterface),
    AddRef: Some(OleInPlaceObjectWindowless_AddRef),
    Release: Some(OleInPlaceObjectWindowless_Release),
    GetWindow: Some(OleInPlaceObjectWindowless_GetWindow),
    ContextSensitiveHelp: Some(OleInPlaceObjectWindowless_ContextSensitiveHelp),
    InPlaceDeactivate: Some(OleInPlaceObjectWindowless_InPlaceDeactivate),
    UIDeactivate: Some(OleInPlaceObjectWindowless_UIDeactivate),
    SetObjectRects: Some(OleInPlaceObjectWindowless_SetObjectRects),
    ReactivateAndUndo: Some(OleInPlaceObjectWindowless_ReactivateAndUndo),
    OnWindowMessage: Some(OleInPlaceObjectWindowless_OnWindowMessage),
    GetDropTarget: Some(OleInPlaceObjectWindowless_GetDropTarget),
};
