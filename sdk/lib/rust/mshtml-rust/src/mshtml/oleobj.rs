use crate::mshtml::nsembed::set_viewer_zoom;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
pub const DOCHOST_DOCCANNAVIGATE: i32 = 0;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct EnumUnknown {
    pub IEnumUnknown_iface: IEnumUnknown,
    pub ref_: LONG,
}

pub type PEnumUnknown = *mut EnumUnknown;

unsafe extern "system" fn EnumUnknown_QueryInterface(iface: *mut IEnumUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut EnumUnknown = impl_from_IEnumUnknown(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IEnumUnknown_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IEnumUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IEnumUnknown_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn EnumUnknown_AddRef(iface: *mut IEnumUnknown) -> ULONG {
    let This: *mut EnumUnknown = impl_from_IEnumUnknown(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn EnumUnknown_Release(iface: *mut IEnumUnknown) -> ULONG {
    let This: *mut EnumUnknown = impl_from_IEnumUnknown(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    TRACE!("(%p) ref=%d\n", This, ref_0);

    if ref_0 == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn EnumUnknown_Next(iface: *mut IEnumUnknown, celt: ULONG, rgelt: *mut *mut IUnknown, pceltFetched: *mut ULONG) -> HRESULT {
    let This: *mut EnumUnknown = impl_from_IEnumUnknown(iface);

    /* FIXME: It's not clear if we should ever return something here */
    if !pceltFetched.is_null() {
        *pceltFetched = 0;
    }
    return S_FALSE;
}

unsafe extern "system" fn EnumUnknown_Skip(iface: *mut IEnumUnknown, celt: ULONG) -> HRESULT {
    let mut This: *mut EnumUnknown = impl_from_IEnumUnknown(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn EnumUnknown_Reset(iface: *mut IEnumUnknown) -> HRESULT {
    let mut This: *mut EnumUnknown = impl_from_IEnumUnknown(iface);
    WINE_FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn EnumUnknown_Clone(
    mut iface: *mut IEnumUnknown,
    mut ppenum: *mut *mut IEnumUnknown,
) -> HRESULT {
    let mut This: *mut EnumUnknown = impl_from_IEnumUnknown(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, ppenum);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleObject(
    iface: *mut IOleObject,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IOleObject_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn OleObject_QueryInterface(iface: *mut IOleObject, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleObject(iface);
    return htmldoc_query_interface(This, riid, ppv);
}
unsafe extern "system" fn OleObject_AddRef(iface: *mut IOleObject) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IOleObject(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn OleObject_Release(iface: *mut IOleObject) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    return htmldoc_release(This);
}

unsafe extern "C" fn update_hostinfo(This: *mut HTMLDocumentObj, hostinfo: *mut DOCHOSTUIINFO) {
    let mut scrollable: *mut nsIScrollable = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if (*This).nscontainer.is_null() {
        return;
    }

    nsres = nsIWebBrowser_QueryInterface(
        (*(*This).nscontainer).webbrowser,
        core::ptr::addr_of!(IID_nsIScrollable),
        core::ptr::addr_of_mut!(scrollable) as *mut *mut core::ffi::c_void,
    );
    if NS_SUCCEEDED!(nsres) {
        nsres = nsIScrollable_SetDefaultScrollbarPreferences(
            scrollable,
            ScrollOrientation_Y as LONG,
            if ((*hostinfo).dwFlags & (DOCHOSTUIFLAG_SCROLL_NO as DWORD)) != 0 {
                Scrollbar_Never as LONG
            } else {
                Scrollbar_Always as LONG
            },
        );
        if NS_FAILED!(nsres) {
            ERR!("Could not set default Y scrollbar prefs: %08x\n", nsres);
        }

        nsres = nsIScrollable_SetDefaultScrollbarPreferences(
            scrollable,
            ScrollOrientation_X as LONG,
            if ((*hostinfo).dwFlags & (DOCHOSTUIFLAG_SCROLL_NO as DWORD)) != 0 {
                Scrollbar_Never as LONG
            } else {
                Scrollbar_Auto as LONG
            },
        );
        if NS_FAILED!(nsres) {
            ERR!("Could not set default X scrollbar prefs: %08x\n", nsres);
        }

        nsIScrollable_Release(scrollable);
    } else {
        ERR!("Could not get nsIScrollable: %08x\n", nsres);
    }
}
#[no_mangle]
pub unsafe extern "C" fn call_docview_84(doc: *mut HTMLDocumentObj) {
    let mut olecmd: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut var: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    if (*doc).client.is_null() {
        return;
    }

    hres = IOleClientSite_QueryInterface(
        (*doc).client,
        &raw const IID_IOleCommandTarget,
        &raw mut olecmd as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return;
    }

    VariantInit(&raw mut var);
    hres = IOleCommandTarget_Exec(
        olecmd,
        &raw const CGID_ShellDocView,
        84,
        0,
        core::ptr::null_mut(),
        &raw mut var,
    );
    IOleCommandTarget_Release(olecmd);
    if hres >= 0 && V_VT!(&raw mut var) != (VT_NULL as u16) {
        FIXME!("handle result\n");
    }
}
#[no_mangle]
pub unsafe extern "C" fn set_document_navigation(mut doc: *mut HTMLDocumentObj, mut doc_can_navigate: BOOL) {
    let mut var: VARIANT = core::mem::zeroed();
    if (*doc).client_cmdtrg.is_null() {
        return;
    }
    if doc_can_navigate != 0 {
        var.n1.n2.vt = VT_UNKNOWN as VARTYPE;
        var.n1.n2.n3.punkVal = &raw mut (*(*doc).basedoc.window).base.IHTMLWindow2_iface as *mut IUnknown;
    }
    IOleCommandTarget_Exec(
        (*doc).client_cmdtrg,
        &raw const CGID_DocHostCmdPriv,
        DOCHOST_DOCCANNAVIGATE as DWORD,
        0 as DWORD,
        if doc_can_navigate != 0 {
            &raw mut var
        } else {
            core::ptr::null_mut::<VARIANT>()
        },
        core::ptr::null_mut::<VARIANT>(),
    );
}

unsafe extern "C" fn load_settings(doc: *mut HTMLDocumentObj) {
    let mut settings_key: HKEY = core::ptr::null_mut();
    let mut val: DWORD = 0;
    let mut size: DWORD = 0;
    let mut res: LONG = 0;

    static ie_keyW: [u16; 37] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078,
    0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x0000,
];
    static zoomW: [u16; 5] = [0x005Au16, 0x006F, 0x006F, 0x006D, 0x0000];
    static zoom_factorW: [u16; 11] = [
    0x005Au16, 0x006F, 0x006F, 0x006D, 0x0046, 0x0061, 0x0063, 0x0074, 0x006F, 0x0072,
    0x0000,
];

    res = RegOpenKeyW(
        HKEY_CURRENT_USER,
        &raw const ie_keyW as LPCWSTR,
        &raw mut settings_key,
    ) as LONG;
    if res != (ERROR_SUCCESS as LONG) {
        return;
    }

    size = core::mem::size_of::<DWORD>() as DWORD;
    res = RegGetValueW(
        settings_key,
        &raw const zoomW as LPCWSTR,
        &raw const zoom_factorW as LPCWSTR,
        RRF_RT_REG_DWORD as DWORD,
        core::ptr::null_mut::<DWORD>(),
        &raw mut val as PVOID,
        &raw mut size,
    ) as LONG;
    RegCloseKey(settings_key);
    if res == (ERROR_SUCCESS as LONG) {
        set_viewer_zoom(
            (*doc).nscontainer,
            val as f32 / 100000 as f32,
        );
    }
}
unsafe extern "system" fn OleObject_SetClientSite(iface: *mut IOleObject, pClientSite: *mut IOleClientSite) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut ole_window: *mut IOleWindow = core::ptr::null_mut();
    let mut browser_service: *mut IBrowserService = core::ptr::null_mut();
    let mut hostui_setup: BOOL = 0;
    let mut silent: VARIANT = core::mem::zeroed();
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if pClientSite == (*(*This).doc_obj).client {
        return S_OK;
    }

    if !(*(*This).doc_obj).client.is_null() {
        IOleClientSite_Release((*(*This).doc_obj).client);
        (*(*This).doc_obj).client = core::ptr::null_mut();
        (*(*This).doc_obj).usermode = UNKNOWN_USERMODE;
    }

    if !(*(*This).doc_obj).client_cmdtrg.is_null() {
        IOleCommandTarget_Release((*(*This).doc_obj).client_cmdtrg);
        (*(*This).doc_obj).client_cmdtrg = core::ptr::null_mut();
    }

    if !(*(*This).doc_obj).hostui.is_null() && (*(*This).doc_obj).custom_hostui == 0 {
        IDocHostUIHandler_Release((*(*This).doc_obj).hostui);
        (*(*This).doc_obj).hostui = core::ptr::null_mut();
    }

    if !(*(*This).doc_obj).doc_object_service.is_null() {
        IDocObjectService_Release((*(*This).doc_obj).doc_object_service);
        (*(*This).doc_obj).doc_object_service = core::ptr::null_mut();
    }

    if !(*(*This).doc_obj).webbrowser.is_null() {
        IUnknown_Release((*(*This).doc_obj).webbrowser);
        (*(*This).doc_obj).webbrowser = core::ptr::null_mut();
    }

    if !(*(*This).doc_obj).browser_service.is_null() {
        IUnknown_Release((*(*This).doc_obj).browser_service);
        (*(*This).doc_obj).browser_service = core::ptr::null_mut();
    }

    if !(*(*This).doc_obj).travel_log.is_null() {
        ITravelLog_Release((*(*This).doc_obj).travel_log);
        (*(*This).doc_obj).travel_log = core::ptr::null_mut();
    }

    memset(
        &raw mut (*(*This).doc_obj).hostinfo as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<DOCHOSTUIINFO>() as size_t,
    );

    if pClientSite.is_null() {
        return S_OK;
    }

    IOleClientSite_AddRef(pClientSite);
    (*(*This).doc_obj).client = pClientSite;

    hostui_setup = (*(*This).doc_obj).hostui_setup;

    if (*(*This).doc_obj).hostui.is_null() {
        let mut uihandler: *mut IDocHostUIHandler = core::ptr::null_mut();

        (*(*This).doc_obj).custom_hostui = (FALSE as i32);

        hres = IOleClientSite_QueryInterface(
            pClientSite,
            &raw const IID_IDocHostUIHandler,
            &raw mut uihandler as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            (*(*This).doc_obj).hostui = uihandler;
        }
    }

    if !(*(*This).doc_obj).hostui.is_null() {
        let mut hostinfo: DOCHOSTUIINFO = core::mem::zeroed();
        let mut key_path: LPOLESTR = core::ptr::null_mut();
        let mut override_key_path: LPOLESTR = core::ptr::null_mut();
        let mut uihandler2: *mut IDocHostUIHandler2 = core::ptr::null_mut();

        memset(
            &raw mut hostinfo as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<DOCHOSTUIINFO>() as size_t,
        );
        hostinfo.cbSize = core::mem::size_of::<DOCHOSTUIINFO>() as ULONG;
        hres = IDocHostUIHandler_GetHostInfo((*(*This).doc_obj).hostui, &raw mut hostinfo);
        if hres >= 0 {
            update_hostinfo((*This).doc_obj, &raw mut hostinfo);
            (*(*This).doc_obj).hostinfo = hostinfo;
        }

        if hostui_setup == 0 {
            hres = IDocHostUIHandler_GetOptionKeyPath(
                (*(*This).doc_obj).hostui,
                &raw mut key_path,
                0 as DWORD,
            );
            if hres == S_OK && !key_path.is_null() {
                if *key_path.offset(0 as isize) != 0 {
                    /* FIXME: use key_path */
                }
                CoTaskMemFree(key_path as LPVOID);
            }

            hres = IDocHostUIHandler_QueryInterface(
                (*(*This).doc_obj).hostui,
                &raw const IID_IDocHostUIHandler2,
                &raw mut uihandler2 as *mut *mut core::ffi::c_void,
            );
            if hres >= 0 {
                hres = IDocHostUIHandler2_GetOverrideKeyPath(
                    uihandler2,
                    &raw mut override_key_path,
                    0 as DWORD,
                );
                if hres == S_OK && !override_key_path.is_null() {
                    if *override_key_path.offset(0 as isize) != 0 {
                        /*FIXME: use override_key_path */
                    }
                    CoTaskMemFree(override_key_path as LPVOID);
                }
                IDocHostUIHandler2_Release(uihandler2);
            }

            (*(*This).doc_obj).hostui_setup = (TRUE as i32);
        }
    }

    load_settings((*This).doc_obj);

    /* Native calls here GetWindow. What is it for?
     * We don't have anything to do with it here (yet). */
    hres = IOleClientSite_QueryInterface(
        pClientSite,
        &raw const IID_IOleWindow,
        &raw mut ole_window as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IOleWindow_GetWindow(ole_window, &raw mut hwnd);
        IOleWindow_Release(ole_window);
    }

    hres = do_query_service(
        pClientSite as *mut IUnknown,
        &raw const IID_IShellBrowser,
        &raw const IID_IBrowserService,
        &raw mut browser_service as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        let mut travel_log: *mut ITravelLog = core::ptr::null_mut();

        (*(*This).doc_obj).browser_service = browser_service as *mut IUnknown;

        hres = IBrowserService_GetTravelLog(browser_service, &raw mut travel_log);
        if hres >= 0 {
            (*(*This).doc_obj).travel_log = travel_log;
        }
    } else {
        browser_service = core::ptr::null_mut();
    }

    hres = IOleClientSite_QueryInterface(
        pClientSite,
        &raw const IID_IOleCommandTarget,
        &raw mut cmdtrg as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        let mut var: VARIANT = core::mem::zeroed();
        let mut cmd: OLECMD = OLECMD {
            cmdID: OLECMDID_SETPROGRESSTEXT as ULONG,
            cmdf: 0 as DWORD,
        };

        (*(*This).doc_obj).client_cmdtrg = cmdtrg;

        if hostui_setup == 0 {
            let mut doc_object_service: *mut IDocObjectService = core::ptr::null_mut();
            let mut wb: *mut IWebBrowser2 = core::ptr::null_mut();

            set_document_navigation((*This).doc_obj, (TRUE) as BOOL);

            if !browser_service.is_null() {
                hres = IBrowserService_QueryInterface(
                    browser_service,
                    &raw const IID_IDocObjectService,
                    &raw mut doc_object_service as *mut *mut core::ffi::c_void,
                );
                if hres >= 0 {
                    (*(*This).doc_obj).doc_object_service = doc_object_service;

                    hres = do_query_service(
                        pClientSite as *mut IUnknown,
                        &raw const IID_IWebBrowserApp,
                        &raw const IID_IWebBrowser2,
                        &raw mut wb as *mut *mut core::ffi::c_void,
                    );
                    if hres >= 0 {
                        (*(*This).doc_obj).webbrowser = wb as *mut IUnknown;
                    }
                }
            }
        }

        call_docview_84((*This).doc_obj);

        IOleCommandTarget_QueryStatus(
            cmdtrg,
            core::ptr::null::<GUID>(),
            1 as ULONG,
            &raw mut cmd,
            core::ptr::null_mut::<OLECMDTEXT>(),
        );

        var.n1.n2.vt = VT_I4 as VARTYPE;
        var.n1.n2.n3.lVal = 0 as LONG;
        IOleCommandTarget_Exec(
            cmdtrg,
            core::ptr::null::<GUID>(),
            OLECMDID_SETPROGRESSMAX as DWORD,
            OLECMDEXECOPT_DONTPROMPTUSER as DWORD,
            &raw mut var,
            core::ptr::null_mut::<VARIANT>(),
        );
        IOleCommandTarget_Exec(
            cmdtrg,
            core::ptr::null::<GUID>(),
            OLECMDID_SETPROGRESSPOS as DWORD,
            OLECMDEXECOPT_DONTPROMPTUSER as DWORD,
            &raw mut var,
            core::ptr::null_mut::<VARIANT>(),
        );
    }

    if (*(*This).doc_obj).usermode as core::ffi::c_uint == UNKNOWN_USERMODE as core::ffi::c_uint {
        IOleControl_OnAmbientPropertyChange(
            &raw mut (*This).IOleControl_iface,
            DISPID_AMBIENT_USERMODE,
        );
    }

    IOleControl_OnAmbientPropertyChange(
        &raw mut (*This).IOleControl_iface,
        DISPID_AMBIENT_OFFLINEIFNOTCONNECTED,
    );

    hres = get_client_disp_property(
        (*(*This).doc_obj).client,
        DISPID_AMBIENT_SILENT,
        &raw mut silent,
    );
    if hres >= 0 {
        if V_VT!(&raw mut silent) != VT_BOOL as VARTYPE {
            WARN!("silent = %s\n", debugstr_variant(&raw mut silent));
        } else if V_BOOL!(&raw mut silent) != 0 {
            FIXME!("silent == true\n");
        }
    }

    IOleControl_OnAmbientPropertyChange(
        &raw mut (*This).IOleControl_iface,
        DISPID_AMBIENT_USERAGENT,
    );
    IOleControl_OnAmbientPropertyChange(
        &raw mut (*This).IOleControl_iface,
        DISPID_AMBIENT_PALETTE,
    );

    return S_OK;
}

unsafe extern "system" fn OleObject_GetClientSite(
    iface: *mut IOleObject,
    ppClientSite: *mut *mut IOleClientSite,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleObject(iface);

    if ppClientSite.is_null() {
        return E_INVALIDARG;
    }

    if !(*(*This).doc_obj).client.is_null() {
        IOleClientSite_AddRef((*(*This).doc_obj).client);
    }
    *ppClientSite = (*(*This).doc_obj).client;

    return S_OK;
}

unsafe extern "system" fn OleObject_SetHostNames(
    mut iface: *mut IOleObject,
    mut szContainerApp: LPCOLESTR,
    mut szContainerObj: LPCOLESTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    WINE_FIXME!("(%p)->(%s %s)\n", This, debugstr_w(szContainerApp as *const WCHAR), debugstr_w(szContainerObj as *const WCHAR));
    return E_NOTIMPL;
}
unsafe extern "system" fn OleObject_Close(
    mut iface: *mut IOleObject,
    mut dwSaveOption: DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);

    if dwSaveOption == OLECLOSE_PROMPTSAVE {
        FIXME!("OLECLOSE_PROMPTSAVE not implemented\n");
    }

    if (*(*This).doc_obj).in_place_active != 0 {
        IOleInPlaceObjectWindowless_InPlaceDeactivate(
            &raw mut (*This).IOleInPlaceObjectWindowless_iface,
        );
    }

    HTMLDocument_LockContainer((*This).doc_obj, (FALSE) as BOOL);

    if !(*This).advise_holder.is_null() {
        IOleAdviseHolder_SendOnClose((*This).advise_holder);
    }

    return S_OK;
}
unsafe extern "system" fn OleObject_SetMoniker(
    iface: *mut IOleObject,
    dwWhichMoniker: DWORD,
    pmk: *mut IMoniker,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    WINE_FIXME!("(%p %d %p)->()\n", This, dwWhichMoniker, pmk);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_GetMoniker(iface: *mut IOleObject, dwAssign: DWORD, dwWhichMoniker: DWORD, ppmk: *mut *mut IMoniker) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleObject_InitFromData(
    mut iface: *mut IOleObject,
    mut pDataObject: *mut IDataObject,
    mut fCreation: BOOL,
    mut dwReserved: DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    WINE_FIXME!("(%p)->(%p %x %d)\n", This, pDataObject, fCreation, dwReserved);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_GetClipboardData(iface: *mut IOleObject, dwReserved: DWORD, ppDataObject: *mut *mut IDataObject) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleObject_DoVerb(
    mut iface: *mut IOleObject,
    mut iVerb: LONG,
    mut lpmsg: LPMSG,
    mut pActiveSite: *mut IOleClientSite,
    mut lindex: LONG,
    mut hwndParent: HWND,
    mut lprcPosRect: LPCRECT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    let mut pDocSite: *mut IOleDocumentSite = core::ptr::null_mut::<IOleDocumentSite>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%d %p %p %d %p %p)\n", This, iVerb, lpmsg, pActiveSite, lindex, hwndParent, lprcPosRect);
    if iVerb != OLEIVERB_SHOW
        && iVerb != OLEIVERB_UIACTIVATE
        && iVerb != OLEIVERB_INPLACEACTIVATE
    {
        WINE_FIXME!("iVerb = %d not supported\n", iVerb);
        return E_NOTIMPL;
    }
    if pActiveSite.is_null() {
        pActiveSite = (*(*This).doc_obj).client;
    }
    hres = IOleClientSite_QueryInterface(
        pActiveSite,
        &raw const IID_IOleDocumentSite,
        &raw mut pDocSite as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        HTMLDocument_LockContainer((*This).doc_obj, (TRUE) as BOOL);
        hres = IOleDocumentSite_ActivateMe(pDocSite, &raw mut (*This).IOleDocumentView_iface);
        IOleDocumentSite_Release(pDocSite);
    } else {
        hres = IOleDocumentView_UIActivate(&raw mut (*This).IOleDocumentView_iface, (TRUE) as BOOL);
        if hres >= 0 {
            if !lprcPosRect.is_null() {
                let mut rect: RECT = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                rect = *lprcPosRect;
                IOleDocumentView_SetRect(&raw mut (*This).IOleDocumentView_iface, &raw mut rect);
            }
            IOleDocumentView_Show(&raw mut (*This).IOleDocumentView_iface, (TRUE) as BOOL);
        }
    }
    return hres;
}

unsafe extern "system" fn OleObject_EnumVerbs(iface: *mut IOleObject, ppEnumOleVerb: *mut *mut IEnumOLEVERB) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_Update(iface: *mut IOleObject) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleObject(iface);
    WINE_FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_IsUpToDate(iface: *mut IOleObject) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleObject(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_GetUserClassID(iface: *mut IOleObject, pClsid: *mut CLSID) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleObject(iface);

    if pClsid.is_null() {
        return E_INVALIDARG;
    }

    *pClsid = CLSID_HTMLDocument as CLSID;
    return S_OK;
}

unsafe extern "system" fn OleObject_GetUserType(
    iface: *mut IOleObject,
    dwFormOfType: DWORD,
    pszUserType: *mut LPOLESTR,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, dwFormOfType, pszUserType);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleObject_SetExtent(
    iface: *mut IOleObject,
    dwDrawAspect: DWORD,
    psizel: *mut SIZEL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, dwDrawAspect, psizel);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_GetExtent(iface: *mut IOleObject, dwDrawAspect: DWORD, psizel: *mut SIZEL) -> HRESULT {
    #[allow(unused_variables)]
    let This: *mut HTMLDocument = impl_from_IOleObject(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_Advise(
    iface: *mut IOleObject,
    pAdvSink: *mut IAdviseSink,
    pdwConnection: *mut DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);

    if pdwConnection.is_null() {
        return E_INVALIDARG;
    }

    if pAdvSink.is_null() {
        *pdwConnection = 0;
        return E_INVALIDARG;
    }

    if (*This).advise_holder.is_null() {
        CreateOleAdviseHolder(core::ptr::addr_of_mut!((*This).advise_holder));
        if (*This).advise_holder.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    return IOleAdviseHolder_Advise((*This).advise_holder, pAdvSink, pdwConnection);
}

unsafe extern "system" fn OleObject_Unadvise(iface: *mut IOleObject, dwConnection: DWORD) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleObject(iface);

    if (*This).advise_holder.is_null() {
        return OLE_E_NOCONNECTION;
    }

    return IOleAdviseHolder_Unadvise((*This).advise_holder, dwConnection);
}
unsafe extern "system" fn OleObject_EnumAdvise(
    mut iface: *mut IOleObject,
    mut ppenumAdvise: *mut *mut IEnumSTATDATA,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    if (*This).advise_holder.is_null() {
        *ppenumAdvise = core::ptr::null_mut::<IEnumSTATDATA>();
        return S_OK;
    }
    return IOleAdviseHolder_EnumAdvise((*This).advise_holder, ppenumAdvise);
}

unsafe extern "system" fn OleObject_GetMiscStatus(iface: *mut IOleObject, dwAspect: DWORD, pdwStatus: *mut DWORD) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    WINE_FIXME!("(%p)->(%d %p)\n", This, dwAspect, pdwStatus);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_SetColorScheme(iface: *mut IOleObject, pLogpal: *mut LOGPALETTE) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleObject(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleDocument(
    iface: *mut IOleDocument,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IOleDocument_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn OleDocument_QueryInterface(iface: *mut IOleDocument, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleDocument(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn OleDocument_AddRef(iface: *mut IOleDocument) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IOleDocument(iface);
    return htmldoc_addref(This);
}
unsafe extern "system" fn OleDocument_Release(iface: *mut IOleDocument) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IOleDocument(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn OleDocument_CreateView(iface: *mut IOleDocument, pIPSite: *mut IOleInPlaceSite, pstm: *mut IStream, dwReserved: DWORD, ppView: *mut *mut IOleDocumentView) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleDocument(iface);
    let mut hres: HRESULT;

    if ppView.is_null() {
        return E_INVALIDARG;
    }

    if !pIPSite.is_null() {
        hres = IOleDocumentView_SetInPlaceSite(core::ptr::addr_of_mut!((*This).IOleDocumentView_iface), pIPSite);
        if hres < 0 {
            return hres;
        }
    }

    if !pstm.is_null() {
        FIXME!("pstm is not supported\n");
    }

    IOleDocumentView_AddRef(core::ptr::addr_of_mut!((*This).IOleDocumentView_iface));
    *ppView = core::ptr::addr_of_mut!((*This).IOleDocumentView_iface);
    return S_OK;
}

unsafe extern "system" fn OleDocument_GetDocMiscStatus(iface: *mut IOleDocument, pdwStatus: *mut DWORD) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocument(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleDocument_EnumViews(
    iface: *mut IOleDocument,
    ppEnum: *mut *mut IEnumOleDocumentViews,
    ppView: *mut *mut IOleDocumentView,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocument(iface);
    WINE_FIXME!("(%p)->(%p %p)\n", This, ppEnum, ppView);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleControl(
    iface: *mut IOleControl,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IOleControl_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn OleControl_QueryInterface(iface: *mut IOleControl, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleControl(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn OleControl_AddRef(iface: *mut IOleControl) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IOleControl(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn OleControl_Release(iface: *mut IOleControl) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IOleControl(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn OleControl_GetControlInfo(iface: *mut IOleControl, pCI: *mut CONTROLINFO) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleControl(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleControl_OnMnemonic(
    iface: *mut IOleControl,
    pMsg: *mut MSG,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleControl(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pMsg);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn get_client_disp_property(mut client: *mut IOleClientSite, mut dispid: DISPID, mut res: *mut VARIANT) -> HRESULT {
    let mut disp: *mut IDispatch = ::core::ptr::null_mut::<IDispatch>();
    let mut dispparams: DISPPARAMS = tagDISPPARAMS {
        rgvarg: ::core::ptr::null_mut::<VARIANTARG>(),
        rgdispidNamedArgs: ::core::ptr::null_mut::<DISPID>(),
        cArgs: 0,
        cNamedArgs: 0,
    };
    let mut err: UINT = 0;
    let mut hres: HRESULT = 0;
    hres = IOleClientSite_QueryInterface(
        client,
        &raw const IID_IDispatch,
        &raw mut disp as *mut *mut ::core::ffi::c_void,
    );
    if hres < 0 {
        WINE_TRACE!("Could not get IDispatch\n");
        return hres;
    }
    VariantInit(res);
    hres = IDispatch_Invoke(
        disp,
        dispid,
        &raw const IID_NULL,
        LOCALE_SYSTEM_DEFAULT,
        DISPATCH_PROPERTYGET as WORD,
        &raw mut dispparams,
        res,
        ::core::ptr::null_mut::<EXCEPINFO>(),
        &raw mut err,
    );
    IDispatch_Release(disp);
    return hres;
}

unsafe extern "C" fn on_change_dlcontrol(This: *mut HTMLDocument) -> HRESULT {
    let mut res: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;
    hres = get_client_disp_property(
        (*(*This).doc_obj).client,
        DISPID_AMBIENT_DLCONTROL,
        core::ptr::addr_of_mut!(res),
    );
    if (hres >= 0) {
        FIXME!("unsupported dlcontrol %08x\n", V_I4!(core::ptr::addr_of_mut!(res)));
    }

    return S_OK;
}

unsafe extern "system" fn OleControl_OnAmbientPropertyChange(iface: *mut IOleControl, dispID: DISPID) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleControl(iface);
    let mut client: *mut IOleClientSite = core::ptr::null_mut();
    let mut res: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    client = (*(*This).doc_obj).client;
    if client.is_null() {
        return S_OK;
    }

    match dispID {
        DISPID_AMBIENT_USERMODE => {
            TRACE!("(%p)->(DISPID_AMBIENT_USERMODE)\n", This);
            hres = get_client_disp_property(client, DISPID_AMBIENT_USERMODE, core::ptr::addr_of_mut!(res));
            if hres < 0 {
                return S_OK;
            }

            if V_VT!(core::ptr::addr_of_mut!(res)) == (VT_BOOL as u16) {
                if V_BOOL!(core::ptr::addr_of_mut!(res)) != 0 {
                    (*(*This).doc_obj).usermode = BROWSEMODE;
                } else {
                    FIXME!("edit mode is not supported\n");
                    (*(*This).doc_obj).usermode = EDITMODE;
                }
            } else {
            }
            return S_OK;
        }
        DISPID_AMBIENT_DLCONTROL => {
            TRACE!("(%p)->(DISPID_AMBIENT_DLCONTROL)\n", This);
            return on_change_dlcontrol(This);
        }
        DISPID_AMBIENT_OFFLINEIFNOTCONNECTED => {
            TRACE!("(%p)->(DISPID_AMBIENT_OFFLINEIFNOTCONNECTED)\n", This);
            on_change_dlcontrol(This);
            hres = get_client_disp_property(client, DISPID_AMBIENT_OFFLINEIFNOTCONNECTED, core::ptr::addr_of_mut!(res));
            if hres < 0 {
                return S_OK;
            }

            if V_VT!(core::ptr::addr_of_mut!(res)) == (VT_BOOL as u16) {
                if V_BOOL!(core::ptr::addr_of_mut!(res)) != 0 {
                    FIXME!("offline connection is not supported\n");
                    hres = E_FAIL;
                }
            } else {
            }
            return S_OK;
        }
        DISPID_AMBIENT_SILENT => {
            TRACE!("(%p)->(DISPID_AMBIENT_SILENT)\n", This);
            on_change_dlcontrol(This);
            hres = get_client_disp_property(client, DISPID_AMBIENT_SILENT, core::ptr::addr_of_mut!(res));
            if hres < 0 {
                return S_OK;
            }

            if V_VT!(core::ptr::addr_of_mut!(res)) == (VT_BOOL as u16) {
                if V_BOOL!(core::ptr::addr_of_mut!(res)) != 0 {
                    FIXME!("silent mode is not supported\n");
                    hres = E_FAIL;
                }
            } else {
            }
            return S_OK;
        }
        DISPID_AMBIENT_USERAGENT => {
            TRACE!("(%p)->(DISPID_AMBIENT_USERAGENT)\n", This);
            hres = get_client_disp_property(client, DISPID_AMBIENT_USERAGENT, core::ptr::addr_of_mut!(res));
            if hres < 0 {
                return S_OK;
            }

            FIXME!("not supported AMBIENT_USERAGENT\n");
            hres = E_FAIL;
            return S_OK;
        }
        DISPID_AMBIENT_PALETTE => {
            TRACE!("(%p)->(DISPID_AMBIENT_PALETTE)\n", This);
            hres = get_client_disp_property(client, DISPID_AMBIENT_PALETTE, core::ptr::addr_of_mut!(res));
            if hres < 0 {
                return S_OK;
            }

            FIXME!("not supported AMBIENT_PALETTE\n");
            hres = E_FAIL;
            return S_OK;
        }
        _ => {}
    }

    FIXME!("(%p) unsupported dispID=%d\n", This, dispID);
    return E_FAIL;
}

unsafe extern "system" fn OleControl_FreezeEvents(iface: *mut IOleControl, bFreeze: BOOL) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleControl(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, bFreeze);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IObjectWithSite(
    iface: *mut IObjectWithSite,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IObjectWithSite_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn ObjectWithSite_QueryInterface(iface: *mut IObjectWithSite, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IObjectWithSite(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn ObjectWithSite_AddRef(iface: *mut IObjectWithSite) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IObjectWithSite(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn ObjectWithSite_Release(iface: *mut IObjectWithSite) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IObjectWithSite(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn ObjectWithSite_SetSite(iface: *mut IObjectWithSite, pUnkSite: *mut IUnknown) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IObjectWithSite(iface);
    let _ = pUnkSite;
    return E_NOTIMPL;
}

unsafe extern "system" fn ObjectWithSite_GetSite(iface: *mut IObjectWithSite, riid: *const IID, ppvSite: *mut PVOID) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IObjectWithSite(iface);
    FIXME!("(%p)->(%p)\n", This, ppvSite);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleContainer(
    iface: *mut IOleContainer,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IOleContainer_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn OleContainer_QueryInterface(iface: *mut IOleContainer, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleContainer(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn OleContainer_AddRef(iface: *mut IOleContainer) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IOleContainer(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn OleContainer_Release(iface: *mut IOleContainer) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IOleContainer(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn OleContainer_ParseDisplayName(
    mut iface: *mut IOleContainer,
    mut pbc: *mut IBindCtx,
    mut pszDisplayName: LPOLESTR,
    mut pchEaten: *mut ULONG,
    mut ppmkOut: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleContainer(iface);
    WINE_FIXME!("(%p)->(%p %s %p %p)\n", This, pbc, debugstr_w(pszDisplayName as *const WCHAR), pchEaten, ppmkOut);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleContainer_EnumObjects(iface: *mut IOleContainer, grfFlags: DWORD, ppenum: *mut *mut IEnumUnknown) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleContainer(iface);
    let mut ret: *mut EnumUnknown = core::ptr::null_mut();

    ret = heap_alloc(core::mem::size_of::<EnumUnknown>() as usize) as *mut EnumUnknown;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IEnumUnknown_iface.lpVtbl = core::ptr::addr_of!(EnumUnknownVtbl);
    (*ret).ref_ = 1 as LONG;

    *ppenum = core::ptr::addr_of_mut!((*ret).IEnumUnknown_iface);
    return S_OK;
}

unsafe extern "system" fn OleContainer_LockContainer(
    mut iface: *mut IOleContainer,
    mut fLock: BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleContainer(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, fLock);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_ITargetContainer(
    iface: *mut ITargetContainer,
) -> *mut HTMLDocumentObj {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocumentObj, ITargetContainer_iface)) as *mut HTMLDocumentObj
}

unsafe extern "system" fn TargetContainer_QueryInterface(iface: *mut ITargetContainer, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocumentObj = impl_from_ITargetContainer(iface);
    return ICustomDoc_QueryInterface(core::ptr::addr_of_mut!((*This).ICustomDoc_iface), riid, ppv);
}
unsafe extern "system" fn TargetContainer_AddRef(iface: *mut ITargetContainer) -> ULONG {
    let This: *mut HTMLDocumentObj = impl_from_ITargetContainer(iface);
    return ICustomDoc_AddRef(core::ptr::addr_of_mut!((*This).ICustomDoc_iface));
}

unsafe extern "system" fn TargetContainer_Release(iface: *mut ITargetContainer) -> ULONG {
    let This: *mut HTMLDocumentObj = impl_from_ITargetContainer(iface);
    return ICustomDoc_Release(core::ptr::addr_of_mut!((*This).ICustomDoc_iface));
}

unsafe extern "system" fn TargetContainer_GetFrameUrl(iface: *mut ITargetContainer, ppszFrameSrc: *mut *mut u16) -> HRESULT {
    let mut This: *mut HTMLDocumentObj = impl_from_ITargetContainer(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn TargetContainer_GetFramesContainer(iface: *mut ITargetContainer, ppContainer: *mut *mut IOleContainer) -> HRESULT {
    let This: *mut HTMLDocumentObj = impl_from_ITargetContainer(iface);

    IOleContainer_AddRef(core::ptr::addr_of_mut!((*This).basedoc.IOleContainer_iface));
    *ppContainer = core::ptr::addr_of_mut!((*This).basedoc.IOleContainer_iface);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn TargetContainer_Init(This: *mut HTMLDocumentObj) {
    (*This).ITargetContainer_iface.lpVtbl = &raw const TargetContainerVtbl;
}

unsafe extern "C" fn impl_from_IObjectSafety(
    iface: *mut IObjectSafety,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IObjectSafety_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn ObjectSafety_QueryInterface(iface: *mut IObjectSafety, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IObjectSafety(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn ObjectSafety_AddRef(iface: *mut IObjectSafety) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IObjectSafety(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn ObjectSafety_Release(iface: *mut IObjectSafety) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IObjectSafety(iface);
    return htmldoc_release(This);
}
unsafe extern "system" fn ObjectSafety_GetInterfaceSafetyOptions(
    iface: *mut IObjectSafety,
    riid: *const IID,
    pdwSupportedOptions: *mut DWORD,
    pdwEnabledOptions: *mut DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IObjectSafety(iface);
    WINE_FIXME!("(%p)->(%s %p %p)\n", This, debugstr_guid(riid as *const _GUID), pdwSupportedOptions, pdwEnabledOptions);
    return E_NOTIMPL;
}
unsafe extern "system" fn ObjectSafety_SetInterfaceSafetyOptions(
    iface: *mut IObjectSafety,
    riid: *const IID,
    dwOptionSetMask: DWORD,
    dwEnabledOptions: DWORD,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IObjectSafety(iface);
    WINE_FIXME!("(%p)->(%s %x %x)\n", This, debugstr_guid(riid as *const _GUID), dwOptionSetMask, dwEnabledOptions);
    if IsEqualGUID!(&raw const IID_IPersistMoniker, riid)
        && dwOptionSetMask == INTERFACESAFE_FOR_UNTRUSTED_DATA
        && dwEnabledOptions == INTERFACESAFE_FOR_UNTRUSTED_DATA
    {
        return S_OK;
    }

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDocument_LockContainer(This: *mut HTMLDocumentObj, fLock: BOOL) {
    let mut container: *mut IOleContainer = core::ptr::null_mut();
    let mut hres: HRESULT;
    if (*This).client.is_null() || (*This).container_locked == fLock {
        return;
    }
    hres = IOleClientSite_GetContainer((*This).client, core::ptr::addr_of_mut!(container));
    if hres >= 0 {
        IOleContainer_LockContainer(container, fLock);
        (*This).container_locked = fLock;
        IOleContainer_Release(container);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDocument_OleObj_Init(This: *mut HTMLDocument) {
    (*This).IOleObject_iface.lpVtbl = core::ptr::addr_of!(OleObjectVtbl);
    (*This).IOleDocument_iface.lpVtbl = core::ptr::addr_of!(OleDocumentVtbl);
    (*This).IOleControl_iface.lpVtbl = core::ptr::addr_of!(OleControlVtbl);
    (*This).IObjectWithSite_iface.lpVtbl = core::ptr::addr_of!(ObjectWithSiteVtbl);
    (*This).IOleContainer_iface.lpVtbl = core::ptr::addr_of!(OleContainerVtbl);
    (*This).IObjectSafety_iface.lpVtbl = core::ptr::addr_of!(ObjectSafetyVtbl);
}

// COM vtable tables — generated from oleobj.c by vtbl_gen.py
/// oleobj.c:109 `static const IEnumUnknownVtbl EnumUnknownVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static EnumUnknownVtbl: IEnumUnknownVtbl = IEnumUnknownVtbl {
    QueryInterface: Some(EnumUnknown_QueryInterface),
    AddRef: Some(EnumUnknown_AddRef),
    Release: Some(EnumUnknown_Release),
    Next: Some(EnumUnknown_Next),
    Skip: Some(EnumUnknown_Skip),
    Reset: Some(EnumUnknown_Reset),
    Clone: Some(EnumUnknown_Clone),
};

/// oleobj.c:660 `static const IOleObjectVtbl OleObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleObjectVtbl: IOleObjectVtbl = IOleObjectVtbl {
    QueryInterface: Some(OleObject_QueryInterface),
    AddRef: Some(OleObject_AddRef),
    Release: Some(OleObject_Release),
    SetClientSite: Some(OleObject_SetClientSite),
    GetClientSite: Some(OleObject_GetClientSite),
    SetHostNames: Some(OleObject_SetHostNames),
    Close: Some(OleObject_Close),
    SetMoniker: Some(OleObject_SetMoniker),
    GetMoniker: Some(OleObject_GetMoniker),
    InitFromData: Some(OleObject_InitFromData),
    GetClipboardData: Some(OleObject_GetClipboardData),
    DoVerb: Some(OleObject_DoVerb),
    EnumVerbs: Some(OleObject_EnumVerbs),
    Update: Some(OleObject_Update),
    IsUpToDate: Some(OleObject_IsUpToDate),
    GetUserClassID: Some(OleObject_GetUserClassID),
    GetUserType: Some(OleObject_GetUserType),
    SetExtent: Some(OleObject_SetExtent),
    GetExtent: Some(OleObject_GetExtent),
    Advise: Some(OleObject_Advise),
    Unadvise: Some(OleObject_Unadvise),
    EnumAdvise: Some(OleObject_EnumAdvise),
    GetMiscStatus: Some(OleObject_GetMiscStatus),
    SetColorScheme: Some(OleObject_SetColorScheme),
};

/// oleobj.c:761 `static const IOleDocumentVtbl OleDocumentVtbl`  (slot order: rust:types_amd64.rs)
pub static OleDocumentVtbl: IOleDocumentVtbl = IOleDocumentVtbl {
    QueryInterface: Some(OleDocument_QueryInterface),
    AddRef: Some(OleDocument_AddRef),
    Release: Some(OleDocument_Release),
    CreateView: Some(OleDocument_CreateView),
    GetDocMiscStatus: Some(OleDocument_GetDocMiscStatus),
    EnumViews: Some(OleDocument_EnumViews),
};

/// oleobj.c:943 `static const IOleControlVtbl OleControlVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleControlVtbl: IOleControlVtbl = IOleControlVtbl {
    QueryInterface: Some(OleControl_QueryInterface),
    AddRef: Some(OleControl_AddRef),
    Release: Some(OleControl_Release),
    GetControlInfo: Some(OleControl_GetControlInfo),
    OnMnemonic: Some(OleControl_OnMnemonic),
    OnAmbientPropertyChange: Some(OleControl_OnAmbientPropertyChange),
    FreezeEvents: Some(OleControl_FreezeEvents),
};

/// oleobj.c:994 `static const IObjectWithSiteVtbl ObjectWithSiteVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ObjectWithSiteVtbl: IObjectWithSiteVtbl = IObjectWithSiteVtbl {
    QueryInterface: Some(ObjectWithSite_QueryInterface),
    AddRef: Some(ObjectWithSite_AddRef),
    Release: Some(ObjectWithSite_Release),
    SetSite: Some(ObjectWithSite_SetSite),
    GetSite: Some(ObjectWithSite_GetSite),
};

/// oleobj.c:1062 `static const IOleContainerVtbl OleContainerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleContainerVtbl: IOleContainerVtbl = IOleContainerVtbl {
    QueryInterface: Some(OleContainer_QueryInterface),
    AddRef: Some(OleContainer_AddRef),
    Release: Some(OleContainer_Release),
    ParseDisplayName: Some(OleContainer_ParseDisplayName),
    EnumObjects: Some(OleContainer_EnumObjects),
    LockContainer: Some(OleContainer_LockContainer),
};

/// oleobj.c:1113 `static const ITargetContainerVtbl TargetContainerVtbl`  (slot order: rust:types_amd64.rs)
pub static TargetContainerVtbl: ITargetContainerVtbl = ITargetContainerVtbl {
    QueryInterface: Some(TargetContainer_QueryInterface),
    AddRef: Some(TargetContainer_AddRef),
    Release: Some(TargetContainer_Release),
    GetFrameUrl: Some(TargetContainer_GetFrameUrl),
    GetFramesContainer: Some(TargetContainer_GetFramesContainer),
};

/// oleobj.c:1175 `static const IObjectSafetyVtbl ObjectSafetyVtbl`  (slot order: rust:types_amd64.rs)
pub static ObjectSafetyVtbl: IObjectSafetyVtbl = IObjectSafetyVtbl {
    QueryInterface: Some(ObjectSafety_QueryInterface),
    AddRef: Some(ObjectSafety_AddRef),
    Release: Some(ObjectSafety_Release),
    GetInterfaceSafetyOptions: Some(ObjectSafety_GetInterfaceSafetyOptions),
    SetInterfaceSafetyOptions: Some(ObjectSafety_SetInterfaceSafetyOptions),
};

unsafe fn impl_from_IEnumUnknown(iface: *mut IEnumUnknown) -> *mut EnumUnknown {
    (iface as *mut u8).sub(core::mem::offset_of!(EnumUnknown, IEnumUnknown_iface)) as *mut EnumUnknown
}
