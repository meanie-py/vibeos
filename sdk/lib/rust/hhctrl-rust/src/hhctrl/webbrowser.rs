use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut MyIStorage: IStorage = unsafe {
    IStorage {
        lpVtbl: &raw const MyIStorageTable,
    }
};

unsafe extern "C" fn impl_from_IOleClientSite(iface: *mut IOleClientSite) -> *mut WebBrowserContainer {
    CONTAINING_RECORD!(iface, WebBrowserContainer, IOleClientSite_iface)
}

unsafe extern "system" fn Site_QueryInterface(iface: *mut IOleClientSite, riid: *const IID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut WebBrowserContainer = impl_from_IOleClientSite(iface);

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ppvObj = core::ptr::addr_of_mut!((*This).IOleClientSite_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IOleClientSite)) != 0 {
        *ppvObj = core::ptr::addr_of_mut!((*This).IOleClientSite_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IOleInPlaceSite)) != 0 {
        *ppvObj = core::ptr::addr_of_mut!((*This).IOleInPlaceSite_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IOleInPlaceFrame)) != 0 {
        *ppvObj = core::ptr::addr_of_mut!((*This).IOleInPlaceSite_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDocHostUIHandler)) != 0 {
        *ppvObj = core::ptr::addr_of_mut!((*This).IDocHostUIHandler_iface) as *mut core::ffi::c_void;
    } else {
        *ppvObj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef((*ppvObj) as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn Site_AddRef(iface: *mut IOleClientSite) -> ULONG {
    let This: *mut WebBrowserContainer = impl_from_IOleClientSite(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_0 as ULONG;
}
unsafe extern "system" fn Site_Release(mut iface: *mut IOleClientSite) -> ULONG {
    let mut This: *mut WebBrowserContainer = impl_from_IOleClientSite(iface);
    let mut ref_0: LONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    WINE_TRACE!("(%p) ref=%ld\n", This, ref_0);
    if ref_0 == 0 {
        if !(*This).ole_obj.is_null() {
            IOleObject_Release((*This).ole_obj);
        }
        if !(*This).web_browser.is_null() {
            IWebBrowser2_Release((*This).web_browser);
        }
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0 as ULONG;
}
unsafe extern "system" fn Site_SaveObject(iface: *mut IOleClientSite) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Site_GetMoniker(
    iface: *mut IOleClientSite,
    dwAssign: DWORD,
    dwWhichMoniker: DWORD,
    ppmk: *mut *mut IMoniker,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn Site_GetContainer(iface: *mut IOleClientSite, ppContainer: *mut LPOLECONTAINER) -> HRESULT {
    *ppContainer = core::ptr::null_mut();

    return E_NOINTERFACE;
}
unsafe extern "system" fn Site_ShowObject(iface: *mut IOleClientSite) -> HRESULT {
    NOERROR
}
unsafe extern "system" fn Site_OnShowWindow(
    iface: *mut IOleClientSite,
    fShow: BOOL,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Site_RequestNewObjectLayout(iface: *mut IOleClientSite) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IDocHostUIHandler(
    mut iface: *mut IDocHostUIHandler,
) -> *mut WebBrowserContainer {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(WebBrowserContainer, IDocHostUIHandler_iface),
    ) as *mut WebBrowserContainer;
}

unsafe extern "system" fn UI_QueryInterface(
    iface: *mut IDocHostUIHandler,
    riid: *const IID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    let This: *mut WebBrowserContainer = impl_from_IDocHostUIHandler(iface);

    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppvObj);
}

unsafe extern "system" fn UI_AddRef(iface: *mut IDocHostUIHandler) -> ULONG {
    let mut This: *mut WebBrowserContainer = impl_from_IDocHostUIHandler(iface);

    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn UI_Release(iface: *mut IDocHostUIHandler) -> ULONG {
    let mut This: *mut WebBrowserContainer = impl_from_IDocHostUIHandler(iface);

    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn UI_ShowContextMenu(iface: *mut IDocHostUIHandler, dwID: DWORD, ppt: *mut POINT, pcmdtReserved: *mut IUnknown, pdispReserved: *mut IDispatch) -> HRESULT {
    let This: *mut WebBrowserContainer = impl_from_IDocHostUIHandler(iface);
    let mut cmdid: DWORD;
    let mut menu_id: DWORD = 0;
    let menu: HMENU;
    let submenu: HMENU;

    TRACE!("(%p)->(%ld %s)\n", This, dwID, wine_dbgstr_point(ppt));

    menu = LoadMenuW(hhctrl_hinstance, MAKEINTRESOURCEW!(MENU_WEBBROWSER) as LPCWSTR);
    if menu.is_null() {
        return S_OK;
    }

    /* FIXME: Support more menu types. */
    if dwID == CONTEXT_MENU_TEXTSELECT {
        menu_id = 1;
    }

    submenu = GetSubMenu(menu, (menu_id) as i32);

    cmdid = TrackPopupMenu(submenu, TPM_LEFTALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
            (*ppt).x, (*ppt).y, 0, (*This).hwndWindow, core::ptr::null_mut()) as DWORD;
    DestroyMenu(menu);

    match cmdid {
        IDTB_BACK => {
            DoPageAction(This, WB_GOBACK);
        }
        IDTB_FORWARD => {
            DoPageAction(This, WB_GOFORWARD);
        }
        MIID_SELECTALL => {
            IWebBrowser2_ExecWB((*This).web_browser, OLECMDID_SELECTALL, 0, core::ptr::null_mut(), core::ptr::null_mut());
        }
        MIID_VIEWSOURCE => {
            FIXME!("View source\n");
        }
        IDTB_PRINT => {
            DoPageAction(This, WB_PRINT);
        }
        IDTB_REFRESH => {
            DoPageAction(This, WB_REFRESH);
        }
        MIID_PROPERTIES => {
            FIXME!("Properties\n");
        }
        MIID_COPY => {
            IWebBrowser2_ExecWB((*This).web_browser, OLECMDID_COPY, 0, core::ptr::null_mut(), core::ptr::null_mut());
        }
        MIID_PASTE => {
            IWebBrowser2_ExecWB((*This).web_browser, OLECMDID_PASTE, 0, core::ptr::null_mut(), core::ptr::null_mut());
        }
        MIID_CUT => {
            IWebBrowser2_ExecWB((*This).web_browser, OLECMDID_CUT, 0, core::ptr::null_mut(), core::ptr::null_mut());
        }
        _ => {}
    }

    return S_OK;
}
unsafe extern "system" fn UI_GetHostInfo(iface: *mut IDocHostUIHandler, pInfo: *mut DOCHOSTUIINFO) -> HRESULT {
    (*pInfo).cbSize = ::core::mem::size_of::<DOCHOSTUIINFO>() as ULONG;
    (*pInfo).dwFlags = DOCHOSTUIFLAG_NO3DBORDER as ::core::ffi::c_int as DWORD;
    (*pInfo).dwDoubleClick = DOCHOSTUIDBLCLK_DEFAULT as ::core::ffi::c_int as DWORD;

    return S_OK;
}
unsafe extern "system" fn UI_ShowUI(
    iface: *mut IDocHostUIHandler,
    dwID: DWORD,
    pActiveObject: *mut IOleInPlaceActiveObject,
    pCommandTarget: *mut IOleCommandTarget,
    pFrame: *mut IOleInPlaceFrame,
    pDoc: *mut IOleInPlaceUIWindow,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn UI_HideUI(iface: *mut IDocHostUIHandler) -> HRESULT {
    S_OK
}
unsafe extern "system" fn UI_UpdateUI(iface: *mut IDocHostUIHandler) -> HRESULT {
    S_OK
}
unsafe extern "system" fn UI_EnableModeless(
    iface: *mut IDocHostUIHandler,
    fEnable: BOOL,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn UI_OnDocWindowActivate(
    iface: *mut IDocHostUIHandler,
    fActivate: BOOL,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn UI_OnFrameWindowActivate(
    iface: *mut IDocHostUIHandler,
    fActivate: BOOL,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn UI_ResizeBorder(
    iface: *mut IDocHostUIHandler,
    prcBorder: LPCRECT,
    pUIWindow: *mut IOleInPlaceUIWindow,
    fRameWindow: BOOL,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn UI_TranslateAccelerator(
    iface: *mut IDocHostUIHandler,
    lpMsg: LPMSG,
    pguidCmdGroup: *const GUID,
    nCmdID: DWORD,
) -> HRESULT {
    S_FALSE
}
unsafe extern "system" fn UI_GetOptionKeyPath(
    iface: *mut IDocHostUIHandler,
    pchKey: *mut LPOLESTR,
    dw: DWORD,
) -> HRESULT {
    S_FALSE
}
unsafe extern "system" fn UI_GetDropTarget(
    iface: *mut IDocHostUIHandler,
    pDropTarget: *mut IDropTarget,
    ppDropTarget: *mut *mut IDropTarget,
) -> HRESULT {
    S_FALSE
}

unsafe extern "system" fn UI_GetExternal(iface: *mut IDocHostUIHandler, ppDispatch: *mut *mut IDispatch) -> HRESULT {
    *ppDispatch = core::ptr::null_mut();
    return S_FALSE;
}

unsafe extern "system" fn UI_TranslateUrl(iface: *mut IDocHostUIHandler, dwTranslate: DWORD, pchURLIn: *mut OLECHAR, ppchURLOut: *mut *mut OLECHAR) -> HRESULT {
    *ppchURLOut = core::ptr::null_mut();
    return S_FALSE;
}
unsafe extern "system" fn UI_FilterDataObject(iface: *mut IDocHostUIHandler, pDO: *mut IDataObject, ppDORet: *mut *mut IDataObject) -> HRESULT {
    *ppDORet = core::ptr::null_mut();
    return S_FALSE;
}

unsafe extern "C" fn impl_from_IOleInPlaceSite(iface: *mut IOleInPlaceSite) -> *mut WebBrowserContainer {
    return CONTAINING_RECORD!(iface, WebBrowserContainer, IOleInPlaceSite_iface);
}

unsafe extern "system" fn InPlace_QueryInterface(iface: *mut IOleInPlaceSite, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT {
    let mut This: *mut WebBrowserContainer = impl_from_IOleInPlaceSite(iface);

    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppvObj);
}

unsafe extern "system" fn InPlace_AddRef(iface: *mut IOleInPlaceSite) -> ULONG {
    let mut This: *mut WebBrowserContainer = impl_from_IOleInPlaceSite(iface);

    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn InPlace_Release(iface: *mut IOleInPlaceSite) -> ULONG {
    let mut This: *mut WebBrowserContainer = impl_from_IOleInPlaceSite(iface);

    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn InPlace_GetWindow(iface: *mut IOleInPlaceSite, lphwnd: *mut HWND) -> HRESULT {
    let mut This: *mut WebBrowserContainer = impl_from_IOleInPlaceSite(iface);

    *lphwnd = (*This).hwndWindow;
    return S_OK;
}
unsafe extern "system" fn InPlace_ContextSensitiveHelp(
    iface: *mut IOleInPlaceSite,
    fEnterMode: BOOL,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn InPlace_CanInPlaceActivate(iface: *mut IOleInPlaceSite) -> HRESULT {
    S_OK
}
unsafe extern "system" fn InPlace_OnInPlaceActivate(iface: *mut IOleInPlaceSite) -> HRESULT {
    S_OK
}
unsafe extern "system" fn InPlace_OnUIActivate(iface: *mut IOleInPlaceSite) -> HRESULT {
    S_OK
}
unsafe extern "system" fn InPlace_GetWindowContext(iface: *mut IOleInPlaceSite, lplpFrame: *mut LPOLEINPLACEFRAME, lplpDoc: *mut LPOLEINPLACEUIWINDOW, lprcPosRect: LPRECT, lprcClipRect: LPRECT, lpFrameInfo: LPOLEINPLACEFRAMEINFO) -> HRESULT {
    let mut This: *mut WebBrowserContainer = impl_from_IOleInPlaceSite(iface);

    *lplpFrame = &raw mut (*This).IOleInPlaceFrame_iface as LPOLEINPLACEFRAME;
    IOleInPlaceFrame_AddRef(&raw mut (*This).IOleInPlaceFrame_iface);

    *lplpDoc = core::ptr::null_mut();

    (*lpFrameInfo).fMDIApp = (FALSE as i32);
    (*lpFrameInfo).hwndFrame = (*This).hwndWindow;
    (*lpFrameInfo).haccel = core::ptr::null_mut();
    (*lpFrameInfo).cAccelEntries = 0;

    return S_OK;
}
unsafe extern "system" fn InPlace_Scroll(
    iface: *mut IOleInPlaceSite,
    scrollExtent: SIZE,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn InPlace_OnUIDeactivate(
    iface: *mut IOleInPlaceSite,
    fUndoable: BOOL,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn InPlace_OnInPlaceDeactivate(iface: *mut IOleInPlaceSite) -> HRESULT {
    S_OK
}
unsafe extern "system" fn InPlace_DiscardUndoState(iface: *mut IOleInPlaceSite) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn InPlace_DeactivateAndUndo(iface: *mut IOleInPlaceSite) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn InPlace_OnPosRectChange(iface: *mut IOleInPlaceSite, lprcPosRect: LPCRECT) -> HRESULT {
    let This: *mut WebBrowserContainer = impl_from_IOleInPlaceSite(iface);
    let mut inplace: *mut IOleInPlaceObject = core::ptr::null_mut();

    if IOleObject_QueryInterface(
        (*This).ole_obj,
        core::ptr::addr_of!(IID_IOleInPlaceObject),
        core::ptr::addr_of_mut!(inplace) as *mut *mut core::ffi::c_void,
    ) == S_OK
    {
        IOleInPlaceObject_SetObjectRects(inplace, lprcPosRect, lprcPosRect);
        IOleInPlaceObject_Release(inplace);
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IOleInPlaceFrame(
    iface: *mut IOleInPlaceFrame,
) -> *mut WebBrowserContainer {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(WebBrowserContainer, IOleInPlaceFrame_iface) as ULONG_PTR,
    ) as *mut WebBrowserContainer;
}
unsafe extern "system" fn Frame_QueryInterface(iface: *mut IOleInPlaceFrame, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT {
    let mut This: *mut WebBrowserContainer = impl_from_IOleInPlaceFrame(iface);

    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppvObj);
}
unsafe extern "system" fn Frame_AddRef(iface: *mut IOleInPlaceFrame) -> ULONG {
    let mut This: *mut WebBrowserContainer = impl_from_IOleInPlaceFrame(iface);

    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn Frame_Release(iface: *mut IOleInPlaceFrame) -> ULONG {
    let This: *mut WebBrowserContainer = impl_from_IOleInPlaceFrame(iface);

    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn Frame_GetWindow(iface: *mut IOleInPlaceFrame, lphwnd: *mut HWND) -> HRESULT {
    let This: *mut WebBrowserContainer = impl_from_IOleInPlaceFrame(iface);

    *lphwnd = (*This).hwndWindow;
    return S_OK;
}
unsafe extern "system" fn Frame_ContextSensitiveHelp(
    iface: *mut IOleInPlaceFrame,
    fEnterMode: BOOL,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Frame_GetBorder(
    iface: *mut IOleInPlaceFrame,
    lprectBorder: LPRECT,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Frame_RequestBorderSpace(
    iface: *mut IOleInPlaceFrame,
    pborderwidths: LPCBORDERWIDTHS,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Frame_SetBorderSpace(
    iface: *mut IOleInPlaceFrame,
    pborderwidths: LPCBORDERWIDTHS,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Frame_SetActiveObject(
    iface: *mut IOleInPlaceFrame,
    pActiveObject: *mut IOleInPlaceActiveObject,
    pszObjName: LPCOLESTR,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn Frame_InsertMenus(
    iface: *mut IOleInPlaceFrame,
    hmenuShared: HMENU,
    lpMenuWidths: LPOLEMENUGROUPWIDTHS,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Frame_SetMenu(
    iface: *mut IOleInPlaceFrame,
    hmenuShared: HMENU,
    holemenu: HOLEMENU,
    hwndActiveObject: HWND,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn Frame_RemoveMenus(
    iface: *mut IOleInPlaceFrame,
    hmenuShared: HMENU,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Frame_SetStatusText(
    iface: *mut IOleInPlaceFrame,
    pszStatusText: LPCOLESTR,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn Frame_EnableModeless(
    iface: *mut IOleInPlaceFrame,
    fEnable: BOOL,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn Frame_TranslateAccelerator(
    iface: *mut IOleInPlaceFrame,
    lpmsg: LPMSG,
    wID: WORD,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_QueryInterface(
    This: *mut IStorage,
    riid: REFIID,
    ppvObj: *mut LPVOID,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_AddRef(This: *mut IStorage) -> ULONG {
    1
}
unsafe extern "system" fn Storage_Release(This: *mut IStorage) -> ULONG {
    2
}
unsafe extern "system" fn Storage_CreateStream(
    This: *mut IStorage,
    pwcsName: *const WCHAR,
    grfMode: DWORD,
    reserved1: DWORD,
    reserved2: DWORD,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_OpenStream(
    This: *mut IStorage,
    pwcsName: *const WCHAR,
    reserved1: *mut core::ffi::c_void,
    grfMode: DWORD,
    reserved2: DWORD,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_CreateStorage(
    This: *mut IStorage,
    pwcsName: *const WCHAR,
    grfMode: DWORD,
    reserved1: DWORD,
    reserved2: DWORD,
    ppstg: *mut *mut IStorage,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_OpenStorage(
    This: *mut IStorage,
    pwcsName: *const WCHAR,
    pstgPriority: *mut IStorage,
    grfMode: DWORD,
    snbExclude: SNB,
    reserved: DWORD,
    ppstg: *mut *mut IStorage,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_CopyTo(
    This: *mut IStorage,
    ciidExclude: DWORD,
    rgiidExclude: *const IID,
    snbExclude: SNB,
    pstgDest: *mut IStorage,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_MoveElementTo(
    This: *mut IStorage,
    pwcsName: *const OLECHAR,
    pstgDest: *mut IStorage,
    pwcsNewName: *const OLECHAR,
    grfFlags: DWORD,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_Commit(
    This: *mut IStorage,
    grfCommitFlags: DWORD,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_Revert(This: *mut IStorage) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_EnumElements(
    This: *mut IStorage,
    reserved1: DWORD,
    reserved2: *mut core::ffi::c_void,
    reserved3: DWORD,
    ppenum: *mut *mut IEnumSTATSTG,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_DestroyElement(
    This: *mut IStorage,
    pwcsName: *const OLECHAR,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_RenameElement(
    This: *mut IStorage,
    pwcsOldName: *const WCHAR,
    pwcsNewName: *const WCHAR,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_SetElementTimes(
    This: *mut IStorage,
    pwcsName: *const WCHAR,
    pctime: *const FILETIME,
    patime: *const FILETIME,
    pmtime: *const FILETIME,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_SetClass(This: *mut IStorage, clsid: REFCLSID) -> HRESULT {
    S_OK
}
unsafe extern "system" fn Storage_SetStateBits(
    This: *mut IStorage,
    grfStateBits: DWORD,
    grfMask: DWORD,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn Storage_Stat(
    This: *mut IStorage,
    pstatstg: *mut STATSTG,
    grfStatFlag: DWORD,
) -> HRESULT {
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn InitWebBrowser(info: *mut HHInfo, hwndParent: HWND) -> BOOL {
    let mut container: *mut WebBrowserContainer = core::ptr::null_mut();
    let mut inplace: *mut IOleInPlaceObject = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    container = calloc(1, core::mem::size_of::<WebBrowserContainer>()) as *mut WebBrowserContainer;
    if container.is_null() {
        return (FALSE) as BOOL;
    }

    (*container).IOleClientSite_iface.lpVtbl = core::ptr::addr_of!(OleClientSiteVtbl);
    (*container).IOleInPlaceSite_iface.lpVtbl = core::ptr::addr_of!(OleInPlaceSiteVtbl);
    (*container).IOleInPlaceFrame_iface.lpVtbl = core::ptr::addr_of!(OleInPlaceFrameVtbl);
    (*container).IDocHostUIHandler_iface.lpVtbl = core::ptr::addr_of!(DocHostUIHandlerVtbl);
    (*container).ref_ = 1;
    (*container).hwndWindow = hwndParent;

    (*info).web_browser = container;

    'error: {
        hr = OleCreate(
            core::ptr::addr_of!(CLSID_WebBrowser),
            core::ptr::addr_of!(IID_IOleObject),
            OLERENDER_DRAW,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*container).IOleClientSite_iface),
            core::ptr::addr_of_mut!(MyIStorage),
            core::ptr::addr_of_mut!((*container).ole_obj) as *mut LPVOID,
        );

        if hr < 0 {
            break 'error;
        }

        GetClientRect(hwndParent, core::ptr::addr_of_mut!(rc));

        hr = OleSetContainedObject((*container).ole_obj as LPUNKNOWN, (TRUE) as BOOL);
        if hr < 0 {
            break 'error;
        }

        hr = IOleObject_DoVerb(
            (*container).ole_obj,
            OLEIVERB_SHOW,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*container).IOleClientSite_iface),
            -1,
            hwndParent,
            core::ptr::addr_of_mut!(rc) as LPCRECT,
        );
        if hr < 0 {
            break 'error;
        }

        hr = IOleObject_QueryInterface(
            (*container).ole_obj,
            core::ptr::addr_of!(IID_IOleInPlaceObject),
            core::ptr::addr_of_mut!(inplace) as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            break 'error;
        }

        IOleInPlaceObject_SetObjectRects(
            inplace,
            core::ptr::addr_of_mut!(rc) as LPCRECT,
            core::ptr::addr_of_mut!(rc) as LPCRECT,
        );
        IOleInPlaceObject_Release(inplace);

        hr = IOleObject_QueryInterface(
            (*container).ole_obj,
            core::ptr::addr_of!(IID_IWebBrowser2),
            core::ptr::addr_of_mut!((*container).web_browser) as *mut *mut core::ffi::c_void,
        );
        if hr >= 0 {
            return (TRUE) as BOOL;
        }
    }

    ReleaseWebBrowser(info);
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ReleaseWebBrowser(info: *mut HHInfo) {
    let container: *mut WebBrowserContainer = (*info).web_browser;
    let mut hres: HRESULT;

    if container.is_null() {
        return;
    }

    if !(*container).ole_obj.is_null() {
        let mut inplace: *mut IOleInPlaceSite = core::ptr::null_mut();

        hres = IOleObject_QueryInterface(
            (*container).ole_obj,
            core::ptr::addr_of!(IID_IOleInPlaceSite),
            core::ptr::addr_of_mut!(inplace) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            IOleInPlaceSite_OnInPlaceDeactivate(inplace);
            IOleInPlaceSite_Release(inplace);
        }

        IOleObject_SetClientSite((*container).ole_obj, core::ptr::null_mut());
    }

    (*info).web_browser = core::ptr::null_mut();
    IOleClientSite_Release(core::ptr::addr_of_mut!((*container).IOleClientSite_iface));
}
#[no_mangle]
pub unsafe extern "C" fn ResizeWebBrowser(info: *mut HHInfo, dwWidth: DWORD, dwHeight: DWORD) {
    if (*info).web_browser.is_null() {
        return;
    }
    IWebBrowser2_put_Width((*(*info).web_browser).web_browser, dwWidth as LONG);
    IWebBrowser2_put_Height((*(*info).web_browser).web_browser, dwHeight as LONG);
}
#[no_mangle]
pub unsafe extern "C" fn DoPageAction(container: *mut WebBrowserContainer, dwAction: DWORD) {
    if container.is_null() || (*container).web_browser.is_null() {
        return;
    }

    match dwAction {
        WB_GOBACK => {
            IWebBrowser2_GoBack((*container).web_browser);
        }
        WB_GOFORWARD => {
            IWebBrowser2_GoForward((*container).web_browser);
        }
        WB_GOHOME => {
            IWebBrowser2_GoHome((*container).web_browser);
        }
        WB_SEARCH => {
            IWebBrowser2_GoSearch((*container).web_browser);
        }
        WB_REFRESH => {
            IWebBrowser2_Refresh((*container).web_browser);
        }
        WB_STOP => {
            IWebBrowser2_Stop((*container).web_browser);
        }
        WB_PRINT => {
            IWebBrowser2_ExecWB(
                (*container).web_browser,
                OLECMDID_PRINT,
                OLECMDEXECOPT_DONTPROMPTUSER,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
        }
        _ => {}
    }
}

// COM vtable tables — generated from webbrowser.c by vtbl_gen.py
/// webbrowser.c:122 `static const IOleClientSiteVtbl OleClientSiteVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleClientSiteVtbl: IOleClientSiteVtbl = IOleClientSiteVtbl {
    QueryInterface: Some(Site_QueryInterface),
    AddRef: Some(Site_AddRef),
    Release: Some(Site_Release),
    SaveObject: Some(Site_SaveObject),
    GetMoniker: Some(Site_GetMoniker),
    GetContainer: Some(Site_GetContainer),
    ShowObject: Some(Site_ShowObject),
    OnShowWindow: Some(Site_OnShowWindow),
    RequestNewObjectLayout: Some(Site_RequestNewObjectLayout),
};

/// webbrowser.c:296 `static const IDocHostUIHandlerVtbl DocHostUIHandlerVtbl`  (slot order: rust:types_amd64.rs)
pub static DocHostUIHandlerVtbl: IDocHostUIHandlerVtbl = IDocHostUIHandlerVtbl {
    QueryInterface: Some(UI_QueryInterface),
    AddRef: Some(UI_AddRef),
    Release: Some(UI_Release),
    ShowContextMenu: Some(UI_ShowContextMenu),
    GetHostInfo: Some(UI_GetHostInfo),
    ShowUI: Some(UI_ShowUI),
    HideUI: Some(UI_HideUI),
    UpdateUI: Some(UI_UpdateUI),
    EnableModeless: Some(UI_EnableModeless),
    OnDocWindowActivate: Some(UI_OnDocWindowActivate),
    OnFrameWindowActivate: Some(UI_OnFrameWindowActivate),
    ResizeBorder: Some(UI_ResizeBorder),
    TranslateAccelerator: Some(UI_TranslateAccelerator),
    GetOptionKeyPath: Some(UI_GetOptionKeyPath),
    GetDropTarget: Some(UI_GetDropTarget),
    GetExternal: Some(UI_GetExternal),
    TranslateUrl: Some(UI_TranslateUrl),
    FilterDataObject: Some(UI_FilterDataObject),
};

/// webbrowser.c:429 `static const IOleInPlaceSiteVtbl OleInPlaceSiteVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceSiteVtbl: IOleInPlaceSiteVtbl = IOleInPlaceSiteVtbl {
    QueryInterface: Some(InPlace_QueryInterface),
    AddRef: Some(InPlace_AddRef),
    Release: Some(InPlace_Release),
    GetWindow: Some(InPlace_GetWindow),
    ContextSensitiveHelp: Some(InPlace_ContextSensitiveHelp),
    CanInPlaceActivate: Some(InPlace_CanInPlaceActivate),
    OnInPlaceActivate: Some(InPlace_OnInPlaceActivate),
    OnUIActivate: Some(InPlace_OnUIActivate),
    GetWindowContext: Some(InPlace_GetWindowContext),
    Scroll: Some(InPlace_Scroll),
    OnUIDeactivate: Some(InPlace_OnUIDeactivate),
    OnInPlaceDeactivate: Some(InPlace_OnInPlaceDeactivate),
    DiscardUndoState: Some(InPlace_DiscardUndoState),
    DeactivateAndUndo: Some(InPlace_DeactivateAndUndo),
    OnPosRectChange: Some(InPlace_OnPosRectChange),
};

/// webbrowser.c:537 `static const IOleInPlaceFrameVtbl OleInPlaceFrameVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceFrameVtbl: IOleInPlaceFrameVtbl = IOleInPlaceFrameVtbl {
    QueryInterface: Some(Frame_QueryInterface),
    AddRef: Some(Frame_AddRef),
    Release: Some(Frame_Release),
    GetWindow: Some(Frame_GetWindow),
    ContextSensitiveHelp: Some(Frame_ContextSensitiveHelp),
    GetBorder: Some(Frame_GetBorder),
    RequestBorderSpace: Some(Frame_RequestBorderSpace),
    SetBorderSpace: Some(Frame_SetBorderSpace),
    SetActiveObject: Some(Frame_SetActiveObject),
    InsertMenus: Some(Frame_InsertMenus),
    SetMenu: Some(Frame_SetMenu),
    RemoveMenus: Some(Frame_RemoveMenus),
    SetStatusText: Some(Frame_SetStatusText),
    EnableModeless: Some(Frame_EnableModeless),
    TranslateAccelerator: Some(Frame_TranslateAccelerator),
};

/// webbrowser.c:646 `static const IStorageVtbl MyIStorageTable`  (slot order: com-sys/bindgen_i386.rs)
pub static MyIStorageTable: IStorageVtbl = IStorageVtbl {
    QueryInterface: Some(Storage_QueryInterface),
    AddRef: Some(Storage_AddRef),
    Release: Some(Storage_Release),
    CreateStream: Some(Storage_CreateStream),
    OpenStream: Some(Storage_OpenStream),
    CreateStorage: Some(Storage_CreateStorage),
    OpenStorage: Some(Storage_OpenStorage),
    CopyTo: Some(Storage_CopyTo),
    MoveElementTo: Some(Storage_MoveElementTo),
    Commit: Some(Storage_Commit),
    Revert: Some(Storage_Revert),
    EnumElements: Some(Storage_EnumElements),
    DestroyElement: Some(Storage_DestroyElement),
    RenameElement: Some(Storage_RenameElement),
    SetElementTimes: Some(Storage_SetElementTimes),
    SetClass: Some(Storage_SetClass),
    SetStateBits: Some(Storage_SetStateBits),
    Stat: Some(Storage_Stat),
};
