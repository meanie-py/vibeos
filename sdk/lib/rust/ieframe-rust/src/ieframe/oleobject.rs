use crate::ieframe::dochost::activate_document;
use crate::ieframe::dochost::deactivate_document;
use crate::ieframe::dochost::on_commandstate_change;
use crate::ieframe::dochost::process_dochost_tasks;
use crate::ieframe::dochost::release_dochost_client;
use crate::ieframe::ieframe_main::SetQueryNetSessionCount;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut shell_embedding_atom: ATOM = 0 as ATOM;

pub const WINE_DEFAULT_DEBUG_CHANNEL_IEFRAME: () = ();

#[repr(C)]
#[derive(Copy, Clone)]
pub struct EnumOLEVERB {
    pub IEnumOLEVERB_iface: IEnumOLEVERB,
    pub ref_: LONG,
    pub iter: LONG,
}
pub type PEnumOLEVERB = *mut EnumOLEVERB;
unsafe extern "C" fn resize_window(This: *mut WebBrowser, width: LONG, height: LONG) -> LRESULT {
    if !(*This).doc_host.hwnd.is_null() {
        SetWindowPos(
            (*This).doc_host.hwnd,
            core::ptr::null_mut(),
            0,
            0,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }

    0
}

unsafe extern "C" fn notify_on_focus(This: *mut WebBrowser, got_focus: BOOL) {
    let mut control_site: *mut IOleControlSite = core::ptr::null_mut::<IOleControlSite>();
    let mut hres: HRESULT = 0;

    if (*This).client.is_null() {
        return;
    }

    hres = IOleClientSite_QueryInterface(
        (*This).client,
        core::ptr::addr_of!(IID_IOleControlSite),
        &mut control_site as *mut *mut IOleControlSite as *mut *mut core::ffi::c_void,
    );
    if 0 < 0 {
        return;
    }

    IOleControlSite_OnFocus(control_site, got_focus);
    IOleControlSite_Release(control_site);
}

unsafe extern "system" fn shell_embedding_proc(
    hwnd: HWND,
    msg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> LRESULT {
    let mut This: *mut WebBrowser;

    static wszTHIS: [u16; 5] = [0x0054u16, 0x0048, 0x0049, 0x0053, 0x0000];

    if msg == WM_CREATE {
        This = *(lParam as *mut *mut WebBrowser);
        SetPropW(hwnd, wszTHIS.as_ptr(), This as HANDLE);
    } else {
        This = GetPropW(hwnd, wszTHIS.as_ptr()) as *mut WebBrowser;
    }

    match msg {
        WM_SIZE => {
            return resize_window(
                This,
                LOWORD!(lParam as usize) as LONG,
                HIWORD!(lParam as usize) as LONG,
            );
        }
        WM_DOCHOSTTASK => {
            return process_dochost_tasks(&raw mut (*This).doc_host);
        }
        WM_SETFOCUS => {
            notify_on_focus(This, (TRUE) as BOOL);
        }
        WM_KILLFOCUS => {
            notify_on_focus(This, (FALSE) as BOOL);
        }
        _ => {}
    }

    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

unsafe extern "C" fn create_shell_embedding_hwnd(This: *mut WebBrowser) {
    let mut inplace: *mut IOleInPlaceSite = core::ptr::null_mut::<IOleInPlaceSite>();
    let mut parent: HWND = core::ptr::null_mut::<HWND__>();
    let mut hres: HRESULT = 0;

    static mut wszShellEmbedding: [u16; 16] = [
        0x0053u16, 0x0068, 0x0065, 0x006C, 0x006C, 0x0020, 0x0045, 0x006D, 0x0062, 0x0065, 0x0064,
        0x0064, 0x0069, 0x006E, 0x0067, 0x0000,
    ];

    if shell_embedding_atom == 0 {
        static mut wndclass: WNDCLASSEXW = WNDCLASSEXW {
            cbSize: core::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS as u32,
            lpfnWndProc: Some(shell_embedding_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: core::ptr::null_mut(),
            hIcon: core::ptr::null_mut(),
            hCursor: core::ptr::null_mut(),
            hbrBackground: (COLOR_WINDOW + 1) as HBRUSH,
            lpszMenuName: core::ptr::null(),
            lpszClassName: core::ptr::addr_of!(wszShellEmbedding) as *const u16,
            hIconSm: core::ptr::null_mut(),
        };
        wndclass.hInstance = ieframe_instance;

        RegisterClassExW(core::ptr::addr_of_mut!(wndclass));
    }

    hres = IOleClientSite_QueryInterface(
        (*This).client,
        core::ptr::addr_of!(IID_IOleInPlaceSite),
        &mut inplace as *mut *mut IOleInPlaceSite as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IOleInPlaceSite_GetWindow(inplace, &mut parent);
        IOleInPlaceSite_Release(inplace);
    }

    (*This).shell_embedding_hwnd = CreateWindowExW(
        WS_EX_WINDOWEDGE,
        core::ptr::addr_of!(wszShellEmbedding) as *const u16,
        core::ptr::addr_of!(wszShellEmbedding) as *const u16,
        WS_CLIPSIBLINGS
            | WS_CLIPCHILDREN
            | (if !parent.is_null() {
                WS_CHILD | WS_TABSTOP
            } else {
                WS_POPUP | WS_MAXIMIZEBOX
            }),
        0,
        0,
        0,
        0,
        parent,
        core::ptr::null_mut(),
        ieframe_instance,
        This as LPVOID,
    );
    (*This).doc_host.frame_hwnd = (*This).shell_embedding_hwnd;
}

unsafe extern "C" fn activate_inplace(
    This: *mut WebBrowser,
    active_site: *mut IOleClientSite,
) -> HRESULT {
    let mut parent_hwnd: HWND = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !(*This).inplace.is_null() {
        return S_OK;
    }

    if active_site.is_null() {
        return E_INVALIDARG;
    }

    hres = IOleClientSite_QueryInterface(
        active_site,
        &raw const IID_IOleInPlaceSite,
        &raw mut (*This).inplace as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        WARN!("Could not get IOleInPlaceSite\n");
        return hres;
    }

    hres = IOleInPlaceSiteEx_CanInPlaceActivate((*This).inplace);
    if hres != S_OK {
        WARN!("CanInPlaceActivate returned: %08lx\n", hres);
        IOleInPlaceSiteEx_Release((*This).inplace);
        (*This).inplace = core::ptr::null_mut();
        return E_FAIL;
    }

    hres = IOleInPlaceSiteEx_GetWindow((*This).inplace, &raw mut parent_hwnd);
    if hres >= 0 {
        SHSetParentHwnd((*This).shell_embedding_hwnd, parent_hwnd);
    }

    IOleInPlaceSiteEx_OnInPlaceActivate((*This).inplace);

    (*This).frameinfo.cb = core::mem::size_of::<OLEINPLACEFRAMEINFO>() as u32;
    IOleInPlaceSiteEx_GetWindowContext(
        (*This).inplace,
        &raw mut (*This).doc_host.frame,
        &raw mut (*This).uiwindow,
        &raw mut (*This).pos_rect,
        &raw mut (*This).clip_rect,
        &raw mut (*This).frameinfo,
    );

    SetWindowPos(
        (*This).shell_embedding_hwnd,
        core::ptr::null_mut(),
        (*This).pos_rect.left,
        (*This).pos_rect.top,
        (*This).pos_rect.right - (*This).pos_rect.left,
        (*This).pos_rect.bottom - (*This).pos_rect.top,
        SWP_NOZORDER | SWP_SHOWWINDOW,
    );

    if !(*This).client.is_null() {
        let mut container: *mut IOleContainer = core::ptr::null_mut();

        IOleClientSite_ShowObject((*This).client);

        hres = IOleClientSite_GetContainer((*This).client, &raw mut container);
        if hres >= 0 {
            if !(*This).container.is_null() {
                IOleContainer_Release((*This).container);
            }
            (*This).container = container;
        }
    }

    if !(*This).doc_host.frame.is_null() {
        IOleInPlaceFrame_GetWindow((*This).doc_host.frame, &raw mut (*This).frame_hwnd);
    }

    S_OK
}

unsafe extern "C" fn activate_ui(
    This: *mut WebBrowser,
    active_site: *mut IOleClientSite,
) -> HRESULT {
    let mut hres: HRESULT;
    static mut wszitem: [u16; 5] = [0x0069u16, 0x0074, 0x0065, 0x006D, 0x0000];

    if !(*This).inplace.is_null() {
        if !(*This).shell_embedding_hwnd.is_null() {
            ShowWindow((*This).shell_embedding_hwnd, (SW_SHOW as i32));
        }
        return S_OK;
    }

    hres = activate_inplace(This, active_site);
    if hres < 0 {
        return hres;
    }

    if (*This).ui_activated != 0 {
        return S_OK;
    }

    IOleInPlaceSiteEx_OnUIActivate((*This).inplace);

    if !(*This).doc_host.frame.is_null() {
        IOleInPlaceFrame_SetActiveObject(
            (*This).doc_host.frame,
            &raw mut (*This).IOleInPlaceActiveObject_iface,
            &raw const wszitem as LPCOLESTR,
        );
    }
    if !(*This).uiwindow.is_null() {
        IOleInPlaceUIWindow_SetActiveObject(
            (*This).uiwindow,
            &raw mut (*This).IOleInPlaceActiveObject_iface,
            &raw const wszitem as LPCOLESTR,
        );
    }

    if !(*This).doc_host.frame.is_null() {
        IOleInPlaceFrame_SetMenu(
            (*This).doc_host.frame,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            (*This).shell_embedding_hwnd,
        );
    }

    SetFocus((*This).shell_embedding_hwnd);
    notify_on_focus(This, (TRUE) as BOOL);

    activate_document(&raw mut (*This).doc_host);

    (*This).ui_activated = (TRUE as i32);

    return S_OK;
}

unsafe extern "C" fn get_client_disp_property(
    client: *mut IOleClientSite,
    dispid: DISPID,
    res: *mut VARIANT,
) -> HRESULT {
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut dispparams: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0,
        cNamedArgs: 0,
    };
    let mut hres: HRESULT;

    VariantInit(res);

    if client.is_null() {
        return S_OK;
    }

    hres = IOleClientSite_QueryInterface(
        client,
        core::ptr::addr_of!(IID_IDispatch),
        &mut disp as *mut *mut IDispatch as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        TRACE!("Could not get IDispatch\n");
        return hres;
    }

    hres = IDispatch_Invoke(
        disp,
        dispid,
        core::ptr::addr_of!(IID_NULL),
        LOCALE_SYSTEM_DEFAULT,
        (DISPATCH_PROPERTYGET) as WORD,
        &mut dispparams,
        res,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    IDispatch_Release(disp);

    hres
}

unsafe extern "C" fn on_offlineconnected_change(This: *mut WebBrowser) -> HRESULT {
    let mut offline: VARIANT = core::mem::zeroed();

    get_client_disp_property(
        (*This).client,
        DISPID_AMBIENT_OFFLINEIFNOTCONNECTED,
        &mut offline,
    );

    if V_VT!(&offline) == VT_BOOL {
        IWebBrowser2_put_Offline(
            core::ptr::addr_of_mut!((*This).IWebBrowser2_iface),
            V_BOOL!(&offline),
        );
    } else if V_VT!(&offline) != VT_EMPTY {
        WARN!("wrong V_VT(silent) %d\n", V_VT!(&offline) as i32);
    }

    S_OK
}

unsafe extern "C" fn on_silent_change(This: *mut WebBrowser) -> HRESULT {
    let mut silent: VARIANT = core::mem::zeroed();

    get_client_disp_property((*This).client, DISPID_AMBIENT_SILENT, &mut silent);

    if V_VT!(&mut silent) as i32 == (VT_BOOL as i32) {
        IWebBrowser2_put_Silent(
            core::ptr::addr_of_mut!((*This).IWebBrowser2_iface),
            V_BOOL!(&mut silent),
        );
    } else if V_VT!(&mut silent) as i32 != (VT_EMPTY as i32) {
        WARN!("wrong V_VT(silent) %d\n", V_VT!(&mut silent) as i32);
    }

    S_OK
}

unsafe extern "C" fn release_client_site(This: *mut WebBrowser, destroy_win: BOOL) {
    release_dochost_client(&raw mut (*This).doc_host);

    if !(*This).client.is_null() {
        IOleClientSite_Release((*This).client);
        (*This).client = core::ptr::null_mut();
    }

    if !(*This).client_closed.is_null() {
        IOleClientSite_Release((*This).client_closed);
        (*This).client_closed = core::ptr::null_mut();
    }

    if destroy_win != 0 && !(*This).shell_embedding_hwnd.is_null() {
        DestroyWindow((*This).shell_embedding_hwnd);
        (*This).shell_embedding_hwnd = core::ptr::null_mut();
    }

    if !(*This).inplace.is_null() {
        IOleInPlaceSiteEx_Release((*This).inplace);
        (*This).inplace = core::ptr::null_mut();
    }

    if !(*This).container.is_null() {
        IOleContainer_Release((*This).container);
        (*This).container = core::ptr::null_mut();
    }

    if !(*This).uiwindow.is_null() {
        IOleInPlaceUIWindow_Release((*This).uiwindow);
        (*This).uiwindow = core::ptr::null_mut();
    }
}

unsafe extern "C" fn impl_from_IEnumOLEVERB(iface: *mut IEnumOLEVERB) -> *mut EnumOLEVERB {
    return CONTAINING_RECORD!(iface, EnumOLEVERB, IEnumOLEVERB_iface);
}
unsafe extern "system" fn EnumOLEVERB_QueryInterface(
    iface: *mut IEnumOLEVERB,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut EnumOLEVERB = impl_from_IEnumOLEVERB(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IEnumOLEVERB_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IEnumOLEVERB, riid) {
        *ppv = &raw mut (*This).IEnumOLEVERB_iface as *mut core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn EnumOLEVERB_AddRef(iface: *mut IEnumOLEVERB) -> ULONG {
    let This: *mut EnumOLEVERB = impl_from_IEnumOLEVERB(iface);
    let ref_: LONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn EnumOLEVERB_Release(iface: *mut IEnumOLEVERB) -> ULONG {
    let This: *mut EnumOLEVERB = impl_from_IEnumOLEVERB(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}

unsafe extern "system" fn EnumOLEVERB_Next(
    iface: *mut IEnumOLEVERB,
    celt: ULONG,
    rgelt: *mut OLEVERB,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let This: *mut EnumOLEVERB = impl_from_IEnumOLEVERB(iface);
    TRACE!("(%p)->(%lu %p %p)\n", This, celt, rgelt, pceltFetched);

    static mut verbs: [OLEVERB; 5] = [
        OLEVERB {
            lVerb: (OLEIVERB_PRIMARY as i32),
            lpszVerbName: core::ptr::null_mut(),
            fuFlags: 0,
            grfAttribs: 0,
        },
        OLEVERB {
            lVerb: OLEIVERB_INPLACEACTIVATE,
            lpszVerbName: core::ptr::null_mut(),
            fuFlags: 0,
            grfAttribs: 0,
        },
        OLEVERB {
            lVerb: OLEIVERB_UIACTIVATE,
            lpszVerbName: core::ptr::null_mut(),
            fuFlags: 0,
            grfAttribs: 0,
        },
        OLEVERB {
            lVerb: OLEIVERB_SHOW,
            lpszVerbName: core::ptr::null_mut(),
            fuFlags: 0,
            grfAttribs: 0,
        },
        OLEVERB {
            lVerb: OLEIVERB_HIDE,
            lpszVerbName: core::ptr::null_mut(),
            fuFlags: 0,
            grfAttribs: 0,
        },
    ];

    /* There are a few problems with this implementation, but that's how it seems to work in native. See tests. */
    if !pceltFetched.is_null() {
        *pceltFetched = 0;
    }

    if (*This).iter as usize == ARRAY_SIZE!(verbs) as usize {
        return S_FALSE;
    }

    if celt != 0 {
        let fresh = (*This).iter;
        (*This).iter += 1;
        *rgelt = verbs[fresh as usize];
    }
    return S_OK;
}
unsafe extern "system" fn EnumOLEVERB_Skip(iface: *mut IEnumOLEVERB, celt: ULONG) -> HRESULT {
    let This: *mut EnumOLEVERB = impl_from_IEnumOLEVERB(iface);
    TRACE!("(%p)->(%lu)\n", This, celt);
    let _ = celt;
    return S_OK;
}
unsafe extern "system" fn EnumOLEVERB_Reset(iface: *mut IEnumOLEVERB) -> HRESULT {
    let This: *mut EnumOLEVERB = impl_from_IEnumOLEVERB(iface);
    TRACE!("(%p)\n", This);

    (*This).iter = 0;
    return S_OK;
}

unsafe extern "system" fn EnumOLEVERB_Clone(
    iface: *mut IEnumOLEVERB,
    ppenum: *mut *mut IEnumOLEVERB,
) -> HRESULT {
    let This: *mut EnumOLEVERB = impl_from_IEnumOLEVERB(iface);
    FIXME!("(%p)->(%p)\n", This, ppenum);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleObject(iface: *mut IOleObject) -> *mut WebBrowser {
    return CONTAINING_RECORD!(iface, WebBrowser, IOleObject_iface);
}

unsafe extern "system" fn OleObject_QueryInterface(
    iface: *mut IOleObject,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppv);
}

unsafe extern "system" fn OleObject_AddRef(iface: *mut IOleObject) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn OleObject_Release(iface: *mut IOleObject) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "system" fn OleObject_SetClientSite(
    iface: *mut IOleObject,
    pClientSite: LPOLECLIENTSITE,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%p)\n", This, pClientSite);
    let mut hostui: *mut IDocHostUIHandler = core::ptr::null_mut();
    let mut olecmd: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut get_olecmd: BOOL = (TRUE) as BOOL;
    let mut container: *mut IOleContainer = core::ptr::null_mut();
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !(*This).client_closed.is_null() {
        IOleClientSite_Release((*This).client_closed);
        (*This).client_closed = core::ptr::null_mut();
    }

    if (*This).client == pClientSite {
        return S_OK;
    }

    if !(*This).client.is_null() && !pClientSite.is_null() {
        get_olecmd = (FALSE) as BOOL;
        olecmd = (*This).doc_host.olecmd;
        if !olecmd.is_null() {
            IOleCommandTarget_AddRef(olecmd);
        }
    }

    release_client_site(This, pClientSite.is_null() as BOOL);

    if pClientSite.is_null() {
        on_commandstate_change(&raw mut (*This).doc_host, CSC_NAVIGATEBACK, (FALSE) as BOOL);
        on_commandstate_change(
            &raw mut (*This).doc_host,
            CSC_NAVIGATEFORWARD,
            (FALSE) as BOOL,
        );

        if !(*This).doc_host.document.is_null() {
            deactivate_document(&raw mut (*This).doc_host);
        }
        return S_OK;
    }

    IOleClientSite_AddRef(pClientSite);
    (*This).client = pClientSite;

    hres = IOleClientSite_QueryInterface(
        (*This).client,
        &raw const IID_IDispatch,
        &raw mut disp as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        (*This).doc_host.client_disp = disp;
    }

    hres = IOleClientSite_QueryInterface(
        (*This).client,
        &raw const IID_IDocHostUIHandler,
        &raw mut hostui as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        (*This).doc_host.hostui = hostui;
    }

    if get_olecmd != 0 {
        hres = IOleClientSite_GetContainer((*This).client, &raw mut container);
        if hres >= 0 {
            let mut target_container: *mut ITargetContainer = core::ptr::null_mut();

            hres = IOleContainer_QueryInterface(
                container,
                &raw const IID_ITargetContainer,
                &raw mut target_container as *mut *mut core::ffi::c_void,
            );
            if hres >= 0 {
                ITargetContainer_Release(target_container);
            }

            hres = IOleContainer_QueryInterface(
                container,
                &raw const IID_IOleCommandTarget,
                &raw mut olecmd as *mut *mut core::ffi::c_void,
            );
            if hres < 0 {
                olecmd = core::ptr::null_mut();
            }

            IOleContainer_Release(container);
        } else {
            hres = IOleClientSite_QueryInterface(
                (*This).client,
                &raw const IID_IOleCommandTarget,
                &raw mut olecmd as *mut *mut core::ffi::c_void,
            );
            if hres < 0 {
                olecmd = core::ptr::null_mut();
            }
        }
    }

    (*This).doc_host.olecmd = olecmd;

    if !(*This).shell_embedding_hwnd.is_null() {
        let mut inplace: *mut IOleInPlaceSite = core::ptr::null_mut();
        let mut parent: HWND = core::ptr::null_mut();

        hres = IOleClientSite_QueryInterface(
            (*This).client,
            &raw const IID_IOleInPlaceSite,
            &raw mut inplace as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IOleInPlaceSite_GetWindow(inplace, &raw mut parent);
            IOleInPlaceSite_Release(inplace);
            if hres >= 0 {
                SHSetParentHwnd((*This).shell_embedding_hwnd, parent);
            }
        }
    } else {
        create_shell_embedding_hwnd(This);
    }

    on_offlineconnected_change(This);
    on_silent_change(This);
    SetQueryNetSessionCount(SESSION_INCREMENT);

    return S_OK;
}
unsafe extern "system" fn OleObject_GetClientSite(
    iface: *mut IOleObject,
    ppClientSite: *mut LPOLECLIENTSITE,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%p)\n", This, ppClientSite);

    if ppClientSite.is_null() {
        return E_INVALIDARG;
    }

    if !(*This).client.is_null() {
        IOleClientSite_AddRef((*This).client);
    }
    *ppClientSite = (*This).client as LPOLECLIENTSITE;

    return S_OK;
}
unsafe extern "system" fn OleObject_SetHostNames(
    iface: *mut IOleObject,
    szContainerApp: LPCOLESTR,
    szContainerObj: LPCOLESTR,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!(
        "(%p)->(%s, %s)\n",
        This,
        debugstr_w(szContainerApp),
        debugstr_w(szContainerObj)
    );
    return S_OK;
}

unsafe extern "C" fn deactivate_ui(This: *mut WebBrowser) {
    if (*This).ui_activated != 0 {
        if !(*This).doc_host.frame.is_null() {
            IOleInPlaceFrame_SetActiveObject(
                (*This).doc_host.frame,
                core::ptr::null_mut(),
                core::ptr::null(),
            );
        }

        if !(*This).uiwindow.is_null() {
            IOleInPlaceUIWindow_SetActiveObject(
                (*This).uiwindow,
                core::ptr::null_mut(),
                core::ptr::null(),
            );
        }

        if !(*This).inplace.is_null() {
            IOleInPlaceSiteEx_OnUIDeactivate((*This).inplace, (FALSE) as BOOL);
        }
        notify_on_focus(This, (FALSE) as BOOL);

        (*This).ui_activated = (FALSE as i32);
    }

    if !(*This).inplace.is_null() {
        IOleInPlaceSiteEx_OnInPlaceDeactivate((*This).inplace);
    }
}

unsafe extern "system" fn OleObject_Close(iface: *mut IOleObject, dwSaveOption: DWORD) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%ld)\n", This, dwSaveOption);
    let mut client: *mut IOleClientSite;
    let mut hres: HRESULT;

    if dwSaveOption != OLECLOSE_NOSAVE {
        return E_NOTIMPL;
    }

    deactivate_ui(This);

    client = (*This).client;
    if !(*This).client.is_null() {
        IOleClientSite_AddRef((*This).client);
    }
    hres = IOleObject_SetClientSite(iface, ::core::ptr::null_mut());
    (*This).client_closed = client;

    if !(*This).advise_holder.is_null() {
        IOleAdviseHolder_SendOnClose((*This).advise_holder);
    }

    return hres;
}

unsafe extern "system" fn OleObject_SetMoniker(
    iface: *mut IOleObject,
    dwWhichMoniker: DWORD,
    pmk: *mut IMoniker,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleObject(iface);
    FIXME!("(%p)->(%ld, %p)\n", This, dwWhichMoniker, pmk);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_GetMoniker(
    iface: *mut IOleObject,
    dwAssign: DWORD,
    dwWhichMoniker: DWORD,
    ppmk: *mut LPMONIKER,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleObject(iface);
    FIXME!(
        "(%p)->(%ld, %ld, %p)\n",
        This,
        dwAssign,
        dwWhichMoniker,
        ppmk
    );
    E_NOTIMPL
}
unsafe extern "system" fn OleObject_InitFromData(
    iface: *mut IOleObject,
    pDataObject: LPDATAOBJECT,
    fCreation: BOOL,
    dwReserved: DWORD,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    FIXME!(
        "(%p)->(%p, %d, %ld)\n",
        This,
        pDataObject,
        fCreation,
        dwReserved
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_GetClipboardData(
    iface: *mut IOleObject,
    dwReserved: DWORD,
    ppDataObject: *mut LPDATAOBJECT,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleObject(iface);
    WINE_FIXME!("(%p)->(%ld, %p)\n", This, dwReserved, ppDataObject);
    E_NOTIMPL
}
unsafe extern "system" fn OleObject_DoVerb(
    iface: *mut IOleObject,
    iVerb: LONG,
    lpmsg: *mut tagMSG,
    pActiveSite: LPOLECLIENTSITE,
    lindex: LONG,
    hwndParent: HWND,
    lprcPosRect: LPCRECT,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);

    /* restore closed client site if we have one */
    if (*This).client.is_null() && !(*This).client_closed.is_null() {
        let client: *mut IOleClientSite = (*This).client_closed;
        (*This).client_closed = core::ptr::null_mut();
        IOleObject_SetClientSite(iface, client);
        IOleClientSite_Release(client);
    }

    match iVerb {
        OLEIVERB_SHOW => {
            TRACE!("OLEIVERB_SHOW\n");
            return activate_ui(This, pActiveSite);
        }
        OLEIVERB_UIACTIVATE => {
            TRACE!("OLEIVERB_UIACTIVATE\n");
            return activate_ui(This, pActiveSite);
        }
        OLEIVERB_INPLACEACTIVATE => {
            TRACE!("OLEIVERB_INPLACEACTIVATE\n");
            return activate_inplace(This, pActiveSite);
        }
        OLEIVERB_HIDE => {
            TRACE!("OLEIVERB_HIDE\n");
            if !(*This).inplace.is_null() {
                deactivate_ui(This);
                IOleInPlaceSiteEx_Release((*This).inplace);
                (*This).inplace = core::ptr::null_mut();
            }
            if !(*This).shell_embedding_hwnd.is_null() {
                ShowWindow((*This).shell_embedding_hwnd, (SW_HIDE as i32));
            }
            return S_OK;
        }
        _ => {
            FIXME!("stub for %ld\n", iVerb);
        }
    }

    return E_NOTIMPL;
}
unsafe extern "system" fn OleObject_EnumVerbs(
    iface: *mut IOleObject,
    ppEnumOleVerb: *mut *mut IEnumOLEVERB,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%p)\n", This, ppEnumOleVerb);
    let ret: *mut EnumOLEVERB;

    ret = malloc(core::mem::size_of::<EnumOLEVERB>()) as *mut EnumOLEVERB;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IEnumOLEVERB_iface.lpVtbl = &raw const EnumOLEVERBVtbl;
    (*ret).ref_ = 1;
    (*ret).iter = 0;

    *ppEnumOleVerb = &raw mut (*ret).IEnumOLEVERB_iface;
    return S_OK;
}
unsafe extern "system" fn OleObject_Update(iface: *mut IOleObject) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleObject(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_IsUpToDate(iface: *mut IOleObject) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    FIXME!("(%p)\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn OleObject_GetUserClassID(
    iface: *mut IOleObject,
    pClsid: *mut CLSID,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%p)\n", This, pClsid);
    *pClsid = if (*This).version == 1 {
        CLSID_WebBrowser_V1
    } else {
        CLSID_WebBrowser
    };
    return S_OK;
}

unsafe extern "system" fn OleObject_GetUserType(
    iface: *mut IOleObject,
    dwFormOfType: DWORD,
    pszUserType: *mut LPOLESTR,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p, %ld, %p)\n", This, dwFormOfType, pszUserType);
    return OleRegGetUserType(&raw const CLSID_WebBrowser, dwFormOfType, pszUserType);
}

unsafe extern "system" fn OleObject_SetExtent(
    iface: *mut IOleObject,
    dwDrawAspect: DWORD,
    psizel: *mut SIZEL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%lx %p)\n", This, dwDrawAspect, psizel);

    /* Tests show that dwDrawAspect is ignored */
    (*This).extent = *psizel;
    return S_OK;
}

unsafe extern "system" fn OleObject_GetExtent(
    iface: *mut IOleObject,
    dwDrawAspect: DWORD,
    psizel: *mut SIZEL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%lx, %p)\n", This, dwDrawAspect, psizel);

    /* Tests show that dwDrawAspect is ignored */
    *psizel = (*This).extent;
    return S_OK;
}

unsafe extern "system" fn OleObject_Advise(
    iface: *mut IOleObject,
    pAdvSink: *mut IAdviseSink,
    pdwConnection: *mut DWORD,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%p, %p)\n", This, pAdvSink, pdwConnection);
    let mut hr: HRESULT = S_OK;

    if pdwConnection.is_null() {
        return E_INVALIDARG;
    }

    *pdwConnection = 0;

    if pAdvSink.is_null() {
        return E_INVALIDARG;
    }

    if (*This).advise_holder.is_null() {
        hr = CreateOleAdviseHolder(&raw mut (*This).advise_holder);
    }

    if hr == S_OK {
        hr = IOleAdviseHolder_Advise((*This).advise_holder, pAdvSink, pdwConnection);
    }

    return hr;
}

unsafe extern "system" fn OleObject_Unadvise(
    iface: *mut IOleObject,
    dwConnection: DWORD,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%ld)\n", This, dwConnection);

    if (*This).advise_holder.is_null() {
        return OLE_E_NOCONNECTION;
    }

    return IOleAdviseHolder_Unadvise((*This).advise_holder, dwConnection);
}
unsafe extern "system" fn OleObject_EnumAdvise(
    iface: *mut IOleObject,
    ppenumAdvise: *mut *mut IEnumSTATDATA,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    TRACE!("(%p)->(%p): returning E_NOTIMPL\n", This, ppenumAdvise);

    *ppenumAdvise = core::ptr::null_mut();
    return E_NOTIMPL;
}

unsafe extern "system" fn OleObject_GetMiscStatus(
    iface: *mut IOleObject,
    dwAspect: DWORD,
    pdwStatus: *mut DWORD,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleObject(iface);
    WINE_TRACE!("(%p)->(%lx, %p)\n", This, dwAspect, pdwStatus);
    *pdwStatus = (OLEMISC_SETCLIENTSITEFIRST
        | OLEMISC_ACTIVATEWHENVISIBLE
        | OLEMISC_INSIDEOUT
        | OLEMISC_CANTLINKINSIDE
        | OLEMISC_RECOMPOSEONRESIZE) as DWORD;
    return S_OK;
}
unsafe extern "system" fn OleObject_SetColorScheme(
    iface: *mut IOleObject,
    pLogpal: *mut LOGPALETTE,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleObject(iface);
    FIXME!("(%p)->(%p)\n", This, pLogpal);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IOleInPlaceObject(iface: *mut IOleInPlaceObject) -> *mut WebBrowser {
    CONTAINING_RECORD!(iface, WebBrowser, IOleInPlaceObject_iface)
}

unsafe extern "system" fn OleInPlaceObject_QueryInterface(
    iface: *mut IOleInPlaceObject,
    riid: *const IID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceObject(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppobj);
}
unsafe extern "system" fn OleInPlaceObject_AddRef(iface: *mut IOleInPlaceObject) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleInPlaceObject(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn OleInPlaceObject_Release(iface: *mut IOleInPlaceObject) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleInPlaceObject(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "system" fn OleInPlaceObject_GetWindow(
    iface: *mut IOleInPlaceObject,
    phwnd: *mut HWND,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleInPlaceObject(iface);
    TRACE!("(%p)->(%p)\n", This, phwnd);
    *phwnd = (*This).shell_embedding_hwnd;
    return S_OK;
}

unsafe extern "system" fn OleInPlaceObject_ContextSensitiveHelp(
    iface: *mut IOleInPlaceObject,
    fEnterMode: BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceObject(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, fEnterMode);
    E_NOTIMPL
}

unsafe extern "system" fn OleInPlaceObject_InPlaceDeactivate(
    iface: *mut IOleInPlaceObject,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleInPlaceObject(iface);
    FIXME!("(%p)\n", This);

    if !(*This).inplace.is_null() {
        IOleInPlaceSiteEx_Release((*This).inplace);
        (*This).inplace = core::ptr::null_mut();
    }

    S_OK
}

unsafe extern "system" fn OleInPlaceObject_UIDeactivate(iface: *mut IOleInPlaceObject) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceObject(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleInPlaceObject_SetObjectRects(
    iface: *mut IOleInPlaceObject,
    lprcPosRect: LPCRECT,
    lprcClipRect: LPCRECT,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceObject(iface);
    TRACE!(
        "(%p)->(%s %s)\n",
        This,
        wine_dbgstr_rect(lprcPosRect),
        wine_dbgstr_rect(lprcClipRect)
    );

    (*This).pos_rect = *lprcPosRect;

    if !lprcClipRect.is_null() {
        (*This).clip_rect = *lprcClipRect;
    }

    if !(*This).shell_embedding_hwnd.is_null() {
        SetWindowPos(
            (*This).shell_embedding_hwnd,
            core::ptr::null_mut(),
            (*lprcPosRect).left,
            (*lprcPosRect).top,
            (*lprcPosRect).right - (*lprcPosRect).left,
            (*lprcPosRect).bottom - (*lprcPosRect).top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }

    return S_OK;
}
unsafe extern "system" fn OleInPlaceObject_ReactivateAndUndo(
    iface: *mut IOleInPlaceObject,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceObject(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}
unsafe extern "C" fn impl_from_IOleControl(iface: *mut IOleControl) -> *mut WebBrowser {
    CONTAINING_RECORD!(iface, WebBrowser, IOleControl_iface)
}

unsafe extern "system" fn OleControl_QueryInterface(
    iface: *mut IOleControl,
    riid: REFIID,
    ppobj: *mut LPVOID,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleControl(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppobj);
}

unsafe extern "system" fn OleControl_AddRef(iface: *mut IOleControl) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleControl(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn OleControl_Release(iface: *mut IOleControl) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleControl(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "system" fn OleControl_GetControlInfo(
    iface: *mut IOleControl,
    pCI: LPCONTROLINFO,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleControl(iface);
    TRACE!("(%p)->(%p)\n", This, pCI);

    /* Tests show that this function should be not implemented */
    return E_NOTIMPL;
}
unsafe extern "system" fn OleControl_OnMnemonic(
    iface: *mut IOleControl,
    pMsg: *mut tagMSG,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleControl(iface);
    FIXME!("(%p)->(%p)\n", This, pMsg);
    let _ = pMsg;
    return E_NOTIMPL;
}

unsafe extern "system" fn OleControl_OnAmbientPropertyChange(
    iface: *mut IOleControl,
    dispID: DISPID,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleControl(iface);
    TRACE!("(%p)->(%ld)\n", This, dispID);

    match dispID {
        DISPID_UNKNOWN => {
            return S_OK;
        }
        DISPID_AMBIENT_DLCONTROL => {
            return S_OK;
        }
        DISPID_AMBIENT_OFFLINEIFNOTCONNECTED => {
            return on_offlineconnected_change(This);
        }
        DISPID_AMBIENT_SILENT => {
            return on_silent_change(This);
        }
        _ => {}
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn OleControl_FreezeEvents(
    iface: *mut IOleControl,
    bFreeze: BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleControl(iface);
    FIXME!("(%p)->(%x)\n", This, bFreeze);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleInPlaceActiveObject(
    iface: *mut IOleInPlaceActiveObject,
) -> *mut WebBrowser {
    CONTAINING_RECORD!(iface, WebBrowser, IOleInPlaceActiveObject_iface)
}

unsafe extern "system" fn InPlaceActiveObject_QueryInterface(
    iface: *mut IOleInPlaceActiveObject,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppv);
}

unsafe extern "system" fn InPlaceActiveObject_AddRef(iface: *mut IOleInPlaceActiveObject) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn InPlaceActiveObject_Release(
    iface: *mut IOleInPlaceActiveObject,
) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "system" fn InPlaceActiveObject_GetWindow(
    iface: *mut IOleInPlaceActiveObject,
    phwnd: *mut HWND,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    return IOleInPlaceObject_GetWindow(
        core::ptr::addr_of_mut!((*This).IOleInPlaceObject_iface),
        phwnd,
    );
}

unsafe extern "system" fn InPlaceActiveObject_ContextSensitiveHelp(
    iface: *mut IOleInPlaceActiveObject,
    fEnterMode: BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    return IOleInPlaceObject_ContextSensitiveHelp(
        &raw mut (*This).IOleInPlaceObject_iface,
        fEnterMode,
    );
}

unsafe extern "system" fn InPlaceActiveObject_TranslateAccelerator(
    iface: *mut IOleInPlaceActiveObject,
    lpmsg: LPMSG,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    TRACE!("(%p)->(%p)\n", This, lpmsg);
    let mut activeobj: *mut IOleInPlaceActiveObject = core::ptr::null_mut();
    let mut hr: HRESULT = S_FALSE;

    if !(*This).doc_host.document.is_null() {
        if (IUnknown_QueryInterface(
            (*This).doc_host.document,
            &raw const IID_IOleInPlaceActiveObject,
            &raw mut activeobj as *mut *mut core::ffi::c_void,
        )) >= 0
        {
            hr = IOleInPlaceActiveObject_TranslateAccelerator(activeobj, lpmsg);
            IOleInPlaceActiveObject_Release(activeobj);
        }
    }

    if hr >= 0 {
        return hr;
    } else {
        return S_FALSE;
    }
}
unsafe extern "system" fn InPlaceActiveObject_OnFrameWindowActivate(
    iface: *mut IOleInPlaceActiveObject,
    fActivate: BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    FIXME!("(%p)->(%x)\n", This, fActivate);
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceActiveObject_OnDocWindowActivate(
    iface: *mut IOleInPlaceActiveObject,
    fActivate: BOOL,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    FIXME!("(%p)->(%x)\n", This, fActivate);
    return E_NOTIMPL;
}
unsafe extern "system" fn InPlaceActiveObject_ResizeBorder(
    iface: *mut IOleInPlaceActiveObject,
    lprcBorder: LPCRECT,
    pUIWindow: *mut IOleInPlaceUIWindow,
    fFrameWindow: BOOL,
) -> HRESULT {
    let mut This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    WINE_FIXME!(
        "(%p)->(%p %p %x)\n",
        This,
        lprcBorder,
        pUIWindow,
        fFrameWindow
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn InPlaceActiveObject_EnableModeless(
    iface: *mut IOleInPlaceActiveObject,
    fEnable: BOOL,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleInPlaceActiveObject(iface);
    FIXME!("(%p)->(%x)\n", This, fEnable);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IOleCommandTarget(iface: *mut IOleCommandTarget) -> *mut WebBrowser {
    return CONTAINING_RECORD!(iface, WebBrowser, IOleCommandTarget_iface);
}

unsafe extern "system" fn WBOleCommandTarget_QueryInterface(
    iface: *mut IOleCommandTarget,
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleCommandTarget(iface);
    return IUnknown_QueryInterface((*This).hlink_frame.outer, riid, ppv);
}

unsafe extern "system" fn WBOleCommandTarget_AddRef(iface: *mut IOleCommandTarget) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleCommandTarget(iface);
    return IUnknown_AddRef((*This).hlink_frame.outer);
}

unsafe extern "system" fn WBOleCommandTarget_Release(iface: *mut IOleCommandTarget) -> ULONG {
    let This: *mut WebBrowser = impl_from_IOleCommandTarget(iface);
    return IUnknown_Release((*This).hlink_frame.outer);
}

unsafe extern "system" fn WBOleCommandTarget_QueryStatus(
    iface: *mut IOleCommandTarget,
    pguidCmdGroup: *const GUID,
    cCmds: ULONG,
    prgCmds: *mut OLECMD,
    pCmdText: *mut OLECMDTEXT,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleCommandTarget(iface);
    TRACE!(
        "(%p)->(%s %lu %p %p)\n",
        This,
        debugstr_guid(pguidCmdGroup),
        cCmds,
        prgCmds,
        pCmdText
    );
    let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*This).doc_host.document.is_null() {
        return 0x80040104u32 as HRESULT;
    }

    hres = IUnknown_QueryInterface(
        (*This).doc_host.document,
        &IID_IOleCommandTarget,
        &mut cmdtrg as *mut *mut IOleCommandTarget as *mut LPVOID,
    );
    if ((hres) < 0) {
        return hres;
    }

    hres = IOleCommandTarget_QueryStatus(cmdtrg, pguidCmdGroup, cCmds, prgCmds, pCmdText);
    IOleCommandTarget_Release(cmdtrg);

    return hres;
}
unsafe extern "system" fn WBOleCommandTarget_Exec(
    iface: *mut IOleCommandTarget,
    pguidCmdGroup: *const GUID,
    nCmdID: DWORD,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    let This: *mut WebBrowser = impl_from_IOleCommandTarget(iface);
    FIXME!(
        "(%p)->(%s %ld %ld %s %p)\n",
        This,
        debugstr_guid(pguidCmdGroup),
        nCmdID,
        nCmdexecopt,
        debugstr_variant(pvaIn),
        pvaOut
    );
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn WebBrowser_OleObject_Init(This: *mut WebBrowser) {
    let mut dpi_x: DWORD = 0;
    let mut dpi_y: DWORD = 0;
    let mut hdc: HDC = core::ptr::null_mut();

    /* default aspect ratio is 96dpi / 96dpi */
    hdc = GetDC(core::ptr::null_mut());
    dpi_x = GetDeviceCaps(hdc, (LOGPIXELSX as i32)) as DWORD;
    dpi_y = GetDeviceCaps(hdc, (LOGPIXELSY as i32)) as DWORD;
    ReleaseDC(core::ptr::null_mut(), hdc);

    (*This).IOleObject_iface.lpVtbl = &raw const OleObjectVtbl;
    (*This).IOleInPlaceObject_iface.lpVtbl = &raw const OleInPlaceObjectVtbl;
    (*This).IOleControl_iface.lpVtbl = &raw const OleControlVtbl;
    (*This).IOleInPlaceActiveObject_iface.lpVtbl = &raw const OleInPlaceActiveObjectVtbl;
    (*This).IOleCommandTarget_iface.lpVtbl = &raw const OleCommandTargetVtbl;

    /* Default size is 50x20 pixels, in himetric units */
    (*This).extent.cx = MulDiv(50, 2540, dpi_x as core::ffi::c_int) as LONG;
    (*This).extent.cy = MulDiv(20, 2540, dpi_y as core::ffi::c_int) as LONG;
}

#[no_mangle]
pub unsafe extern "C" fn WebBrowser_OleObject_Destroy(This: *mut WebBrowser) {
    release_client_site(This, (TRUE) as BOOL);
}

// COM vtable tables — generated from oleobject.c by vtbl_gen.py
/// oleobject.c:427 `static const IEnumOLEVERBVtbl EnumOLEVERBVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static EnumOLEVERBVtbl: IEnumOLEVERBVtbl = IEnumOLEVERBVtbl {
    QueryInterface: Some(EnumOLEVERB_QueryInterface),
    AddRef: Some(EnumOLEVERB_AddRef),
    Release: Some(EnumOLEVERB_Release),
    Next: Some(EnumOLEVERB_Next),
    Skip: Some(EnumOLEVERB_Skip),
    Reset: Some(EnumOLEVERB_Reset),
    Clone: Some(EnumOLEVERB_Clone),
};

/// oleobject.c:853 `static const IOleObjectVtbl OleObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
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

/// oleobject.c:977 `static const IOleInPlaceObjectVtbl OleInPlaceObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceObjectVtbl: IOleInPlaceObjectVtbl = IOleInPlaceObjectVtbl {
    QueryInterface: Some(OleInPlaceObject_QueryInterface),
    AddRef: Some(OleInPlaceObject_AddRef),
    Release: Some(OleInPlaceObject_Release),
    GetWindow: Some(OleInPlaceObject_GetWindow),
    ContextSensitiveHelp: Some(OleInPlaceObject_ContextSensitiveHelp),
    InPlaceDeactivate: Some(OleInPlaceObject_InPlaceDeactivate),
    UIDeactivate: Some(OleInPlaceObject_UIDeactivate),
    SetObjectRects: Some(OleInPlaceObject_SetObjectRects),
    ReactivateAndUndo: Some(OleInPlaceObject_ReactivateAndUndo),
};

/// oleobject.c:1066 `static const IOleControlVtbl OleControlVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleControlVtbl: IOleControlVtbl = IOleControlVtbl {
    QueryInterface: Some(OleControl_QueryInterface),
    AddRef: Some(OleControl_AddRef),
    Release: Some(OleControl_Release),
    GetControlInfo: Some(OleControl_GetControlInfo),
    OnMnemonic: Some(OleControl_OnMnemonic),
    OnAmbientPropertyChange: Some(OleControl_OnAmbientPropertyChange),
    FreezeEvents: Some(OleControl_FreezeEvents),
};

/// oleobject.c:1171 `static const IOleInPlaceActiveObjectVtbl OleInPlaceActiveObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static OleInPlaceActiveObjectVtbl: IOleInPlaceActiveObjectVtbl = IOleInPlaceActiveObjectVtbl {
    QueryInterface: Some(InPlaceActiveObject_QueryInterface),
    AddRef: Some(InPlaceActiveObject_AddRef),
    Release: Some(InPlaceActiveObject_Release),
    GetWindow: Some(InPlaceActiveObject_GetWindow),
    ContextSensitiveHelp: Some(InPlaceActiveObject_ContextSensitiveHelp),
    TranslateAccelerator: Some(InPlaceActiveObject_TranslateAccelerator),
    OnFrameWindowActivate: Some(InPlaceActiveObject_OnFrameWindowActivate),
    OnDocWindowActivate: Some(InPlaceActiveObject_OnDocWindowActivate),
    ResizeBorder: Some(InPlaceActiveObject_ResizeBorder),
    EnableModeless: Some(InPlaceActiveObject_EnableModeless),
};

/// oleobject.c:1244 `static const IOleCommandTargetVtbl OleCommandTargetVtbl`  (slot order: rust:types_amd64.rs)
pub static OleCommandTargetVtbl: IOleCommandTargetVtbl = IOleCommandTargetVtbl {
    QueryInterface: Some(WBOleCommandTarget_QueryInterface),
    AddRef: Some(WBOleCommandTarget_AddRef),
    Release: Some(WBOleCommandTarget_Release),
    QueryStatus: Some(WBOleCommandTarget_QueryStatus),
    Exec: Some(WBOleCommandTarget_Exec),
};
