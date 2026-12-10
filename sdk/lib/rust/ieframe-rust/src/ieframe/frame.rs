use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

unsafe extern "C" fn impl_from_IOleInPlaceFrame(iface: *mut IOleInPlaceFrame) -> *mut DocHost {
    return CONTAINING_RECORD!(iface, DocHost, IOleInPlaceFrame_iface);
}

unsafe extern "system" fn InPlaceFrame_QueryInterface(iface: *mut IOleInPlaceFrame, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);

    if IsEqualGUID(&IID_IUnknown, riid) {
        *ppv = &mut (*This).IOleInPlaceFrame_iface as *mut _ as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IOleWindow, riid) {
        *ppv = &mut (*This).IOleInPlaceFrame_iface as *mut _ as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IOleInPlaceUIWindow, riid) {
        *ppv = &mut (*This).IOleInPlaceFrame_iface as *mut _ as *mut core::ffi::c_void;
    } else if IsEqualGUID(&IID_IOleInPlaceFrame, riid) {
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
    E_NOTIMPL
}

unsafe extern "system" fn InPlaceFrame_ContextSensitiveHelp(iface: *mut IOleInPlaceFrame, fEnterMode: BOOL) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_GetBorder(iface: *mut IOleInPlaceFrame, lprectBorder: LPRECT) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    let _ = lprectBorder;
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_RequestBorderSpace(
    iface: *mut IOleInPlaceFrame,
    pborderwidths: LPCBORDERWIDTHS,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn InPlaceFrame_SetBorderSpace(
    iface: *mut IOleInPlaceFrame,
    pborderwidths: LPCBORDERWIDTHS,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_SetActiveObject(
    iface: *mut IOleInPlaceFrame,
    pActiveObject: *mut IOleInPlaceActiveObject,
    pszObjName: LPCOLESTR,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    E_NOTIMPL
}

unsafe extern "system" fn InPlaceFrame_InsertMenus(
    iface: *mut IOleInPlaceFrame,
    hmenuShared: HMENU,
    lpMenuWidths: LPOLEMENUGROUPWIDTHS,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    E_NOTIMPL
}
unsafe extern "system" fn InPlaceFrame_SetMenu(
    iface: *mut IOleInPlaceFrame,
    hmenuShared: HMENU,
    holemenu: HOLEMENU,
    hwndActiveObject: HWND,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_RemoveMenus(iface: *mut IOleInPlaceFrame, hmenuShared: HMENU) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_SetStatusText(
    iface: *mut IOleInPlaceFrame,
    pszStatusText: LPCOLESTR,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    return ((*(*This).container_vtbl).set_status_text)
        .expect("non-null function pointer")(This, pszStatusText);
}

unsafe extern "system" fn InPlaceFrame_EnableModeless(iface: *mut IOleInPlaceFrame, fEnable: BOOL) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceFrame_TranslateAccelerator(
    iface: *mut IOleInPlaceFrame,
    lpmsg: LPMSG,
    wID: WORD,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleInPlaceFrame(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/ieframe/frame.c\0".as_ptr() as *const i8,
            b"InPlaceFrame_TranslateAccelerator\0".as_ptr() as *const i8,
            158i32,
            b"(%p)->(%p %d)\n\0".as_ptr() as *const i8,
            This,
            lpmsg,
            wID as i32,
        );
    }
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
    TranslateAcceleratorA: Some(InPlaceFrame_TranslateAccelerator),
};
