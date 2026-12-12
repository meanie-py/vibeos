use crate::mshtml::oleobj::HTMLDocument_LockContainer;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static TOOLTIPS_CLASSW: [::core::ffi::c_ushort; 17] = unsafe {
    ::core::mem::transmute::<[u8; 34], [::core::ffi::c_ushort; 17]>(
        *b"t\0o\0o\0l\0t\0i\0p\0s\0_\0c\0l\0a\0s\0s\x003\x002\0\0\0",
    )
};

static mut wszInternetExplorer_Server: [WCHAR; 25] = [
    'I' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut wszTooltipData: [WCHAR; 13] = [
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    '_' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut serverwnd_class: ATOM = 0 as ATOM;

const TIMER_ID: i32 = 0x1000; // view.c: file-local

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tooltip_data {
    pub doc: *mut HTMLDocumentObj,
    pub proc_: WNDPROC,
}
pub type Ptooltip_data = *mut tooltip_data;

unsafe extern "C" fn paint_document(This: *mut HTMLDocumentObj) {
    let mut ps: PAINTSTRUCT = core::mem::zeroed();
    let mut rect: RECT = core::mem::zeroed();
    let mut hdc: HDC = core::ptr::null_mut();

    GetClientRect((*This).hwnd, core::ptr::addr_of_mut!(rect));

    hdc = BeginPaint((*This).hwnd, core::ptr::addr_of_mut!(ps));

    if ((*This).hostinfo.dwFlags & ((DOCHOSTUIFLAG_NO3DOUTERBORDER as DWORD) | (DOCHOSTUIFLAG_NO3DBORDER as DWORD))) == 0 {
        DrawEdge(hdc, core::ptr::addr_of_mut!(rect), EDGE_SUNKEN as UINT, (BF_RECT | BF_ADJUST) as UINT);
    }

    EndPaint((*This).hwnd, core::ptr::addr_of_mut!(ps));
}

unsafe extern "C" fn activate_gecko(This: *mut NSContainer) {
    SetParent((*This).hwnd, (*(*This).doc).hwnd);
    ShowWindow((*This).hwnd, (SW_SHOW as i32));

    nsIBaseWindow_SetVisibility((*This).window, (TRUE) as cpp_bool);
    nsIBaseWindow_SetEnabled((*This).window, (TRUE) as cpp_bool);
}
#[no_mangle]
pub unsafe extern "C" fn update_doc(This: *mut HTMLDocument, flags: DWORD) {
    if (*(*This).doc_obj).update == 0 && !(*(*This).doc_obj).hwnd.is_null() {
        SetTimer(
            (*(*This).doc_obj).hwnd,
            TIMER_ID as UINT_PTR,
            100 as UINT,
            None,
        );
    }
    (*(*This).doc_obj).update |= flags;
}
#[no_mangle]
pub unsafe extern "C" fn update_title(mut This: *mut HTMLDocumentObj) {
    let mut olecmd: *mut IOleCommandTarget = ::core::ptr::null_mut::<IOleCommandTarget>();
    let mut hres: HRESULT = 0;
    if ((*This).update & (UPDATE_TITLE as DWORD)) == 0 {
        return;
    }
    (*This).update &= !(UPDATE_TITLE as DWORD);
    if (*This).client.is_null() {
        return;
    }
    hres = IOleClientSite_QueryInterface(
        (*This).client,
        &raw const IID_IOleCommandTarget,
        &raw mut olecmd as *mut *mut ::core::ffi::c_void,
    );
    if hres >= (0 as HRESULT) {
        let mut title: VARIANT = core::mem::zeroed();
        let mut empty: [WCHAR; 1] = [0 as WCHAR];
        V_VT!(&raw mut title) = (VT_BSTR as VARTYPE);
        V_BSTR!(&raw mut title) = SysAllocString(&raw mut empty as *mut WCHAR);
        IOleCommandTarget_Exec(
            olecmd,
            ::core::ptr::null::<GUID>(),
            (OLECMDID_SETTITLE as DWORD),
            (OLECMDEXECOPT_DONTPROMPTUSER as DWORD),
            &raw mut title,
            ::core::ptr::null_mut::<VARIANT>(),
        );
        SysFreeString(*V_BSTR!(&raw mut title));

        IOleCommandTarget_Release(olecmd);
    }
}

unsafe extern "C" fn on_timer(This: *mut HTMLDocumentObj) -> LRESULT {
    KillTimer((*This).hwnd, (TIMER_ID) as UINT_PTR);

    if (*This).update == 0 {
        return 0;
    }

    if (*This).update & UPDATE_UI != 0 {
        if !(*This).hostui.is_null() {
            IDocHostUIHandler_UpdateUI((*This).hostui);
        }

        if !(*This).client.is_null() {
            let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut::<IOleCommandTarget>();
            let mut hres: HRESULT;

            hres = IOleClientSite_QueryInterface(
                (*This).client,
                core::ptr::addr_of!(IID_IOleCommandTarget),
                core::ptr::addr_of_mut!(cmdtrg) as *mut *mut core::ffi::c_void,
            );
            if hres >= 0 {
                IOleCommandTarget_Exec(
                    cmdtrg,
                    core::ptr::null::<GUID>(),
                    OLECMDID_UPDATECOMMANDS,
                    OLECMDEXECOPT_DONTPROMPTUSER,
                    core::ptr::null_mut::<VARIANT>(),
                    core::ptr::null_mut::<VARIANT>(),
                );
                IOleCommandTarget_Release(cmdtrg);
            }
        }
    }

    update_title(This);
    (*This).update = 0;
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn notif_focus(This: *mut HTMLDocumentObj) {
    let mut site: *mut IOleControlSite = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if (*This).client.is_null() {
        return;
    }

    hres = IOleClientSite_QueryInterface(
        (*This).client,
        core::ptr::addr_of!(IID_IOleControlSite),
        core::ptr::addr_of_mut!(site) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return;
    }

    IOleControlSite_OnFocus(site, (*This).focus);
    IOleControlSite_Release(site);
}

unsafe extern "system" fn serverwnd_proc(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut This: *mut HTMLDocumentObj;

    static wszTHIS: [u16; 5] = [0x0054u16, 0x0048, 0x0049, 0x0053, 0x0000];

    if msg == WM_CREATE as UINT {
        This = *(lParam as *mut *mut HTMLDocumentObj);
        SetPropW(hwnd, core::ptr::addr_of!(wszTHIS) as LPCWSTR, This as HANDLE);
    } else {
        This = GetPropW(hwnd, core::ptr::addr_of!(wszTHIS) as LPCWSTR) as *mut HTMLDocumentObj;
    }

    match msg {
        WM_CREATE => {
            (*This).hwnd = hwnd;
        }
        WM_PAINT => {
            paint_document(This);
        }
        WM_SIZE => {
            TRACE!("(%p)->(WM_SIZE)\n", This);
            if !(*This).nscontainer.is_null() {
                let mut ew: INT = 0 as INT;
                let mut eh: INT = 0 as INT;

                if ((*This).hostinfo.dwFlags & (DOCHOSTUIFLAG_NO3DOUTERBORDER | DOCHOSTUIFLAG_NO3DBORDER) as DWORD) == 0 {
                    ew = GetSystemMetrics((SM_CXEDGE as i32)) as INT;
                    eh = GetSystemMetrics((SM_CYEDGE as i32)) as INT;
                }

                SetWindowPos(
                    (*(*This).nscontainer).hwnd,
                    core::ptr::null_mut(),
                    ew,
                    eh,
                    LOWORD!(lParam) as INT - 2 * ew,
                    HIWORD!(lParam) as INT - 2 * eh,
                    (SWP_NOZORDER | SWP_NOACTIVATE) as UINT,
                );
            }
        }
        WM_TIMER => {
            return on_timer(This);
        }
        WM_SETFOCUS => {
            TRACE!("(%p) WM_SETFOCUS\n", This);
            nsIWebBrowserFocus_Activate((*(*This).nscontainer).focus);
        }
        WM_MOUSEACTIVATE => {
            return MA_ACTIVATE as LRESULT;
        }
        _ => {}
    }

    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

unsafe extern "C" fn register_serverwnd_class() {
    static mut wndclass: WNDCLASSEXW = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as UINT,
        style: CS_DBLCLKS as UINT,
        lpfnWndProc: Some(
            serverwnd_proc,
        ),
        cbClsExtra: 0 as ::core::ffi::c_int,
        cbWndExtra: 0 as ::core::ffi::c_int,
        hInstance: core::ptr::null_mut(),
        hIcon: core::ptr::null_mut(),
        hCursor: core::ptr::null_mut(),
        hbrBackground: core::ptr::null_mut(),
        lpszMenuName: core::ptr::null(),
        lpszClassName: core::ptr::addr_of!(wszInternetExplorer_Server) as LPCWSTR,
        hIconSm: core::ptr::null_mut(),
    };
    (*core::ptr::addr_of_mut!(wndclass)).hInstance = hInst;
    serverwnd_class = RegisterClassExW(core::ptr::addr_of_mut!(wndclass));
}

unsafe extern "C" fn activate_window(This: *mut HTMLDocumentObj) -> HRESULT {
    let mut pIPFrame: *mut IOleInPlaceFrame = core::ptr::null_mut();
    let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut ipsiteex: *mut IOleInPlaceSiteEx = core::ptr::null_mut();
    let mut posrect: RECT = core::mem::zeroed();
    let mut cliprect: RECT = core::mem::zeroed();
    let mut frameinfo: OLEINPLACEFRAMEINFO = core::mem::zeroed();
    let mut parent_hwnd: HWND = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if serverwnd_class == 0 {
        register_serverwnd_class();
    }

    hres = IOleInPlaceSite_CanInPlaceActivate((*This).ipsite);
    if hres != S_OK {
        WARN!("CanInPlaceActivate returned: %08x\n", hres);
        return if hres < 0 { hres } else { E_FAIL };
    }

    frameinfo.cb = core::mem::size_of::<OLEINPLACEFRAMEINFO>() as UINT;
    hres = IOleInPlaceSite_GetWindowContext(
        (*This).ipsite,
        &raw mut pIPFrame,
        &raw mut (*This).ip_window,
        &raw mut posrect,
        &raw mut cliprect,
        &raw mut frameinfo,
    );
    if hres < 0 {
        WARN!("GetWindowContext failed: %08x\n", hres);
        return hres;
    }

    hres = IOleInPlaceSite_GetWindow((*This).ipsite, &raw mut parent_hwnd);
    if hres < 0 {
        WARN!("GetWindow failed: %08x\n", hres);
        return hres;
    }

    if !(*This).hwnd.is_null() {
        if GetParent((*This).hwnd) != parent_hwnd {
            SetParent((*This).hwnd, parent_hwnd);
        }
        SetWindowPos(
            (*This).hwnd,
            HWND_TOP,
            posrect.left,
            posrect.top,
            posrect.right - posrect.left,
            posrect.bottom - posrect.top,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    } else {
        CreateWindowExW(
            0,
            &raw const wszInternetExplorer_Server as LPCWSTR,
            core::ptr::null(),
            WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
            posrect.left,
            posrect.top,
            posrect.right - posrect.left,
            posrect.bottom - posrect.top,
            parent_hwnd,
            core::ptr::null_mut(),
            hInst,
            This as LPVOID,
        );

        SetWindowPos(
            (*This).hwnd,
            core::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOSIZE | SWP_NOMOVE | SWP_NOZORDER | SWP_NOREDRAW | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        RedrawWindow(
            (*This).hwnd,
            core::ptr::null(),
            core::ptr::null_mut(),
            RDW_INVALIDATE | RDW_NOERASE | RDW_ALLCHILDREN,
        );

        /* NOTE:
         * Windows implementation calls:
         * RegisterWindowMessage("MSWHEEL_ROLLMSG");
         */
        SetTimer(
            (*This).hwnd,
            TIMER_ID as UINT_PTR,
            100 as UINT,
            None,
        );
    }

    if !(*This).nscontainer.is_null() {
        activate_gecko((*This).nscontainer);
    }

    (*This).in_place_active = (TRUE as i32);
    hres = IOleInPlaceSite_QueryInterface(
        (*This).ipsite,
        &raw const IID_IOleInPlaceSiteEx,
        &raw mut ipsiteex as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        let mut redraw: BOOL = (FALSE) as BOOL;

        hres = IOleInPlaceSiteEx_OnInPlaceActivateEx(ipsiteex, &raw mut redraw, 0 as DWORD);
        IOleInPlaceSiteEx_Release(ipsiteex);
        if redraw != 0 {
            FIXME!("unsupported redraw\n");
        }
    } else {
        hres = IOleInPlaceSite_OnInPlaceActivate((*This).ipsite);
    }
    if hres < 0 {
        WARN!("OnInPlaceActivate failed: %08x\n", hres);
        (*This).in_place_active = (FALSE as i32);
        return hres;
    }

    hres = IOleClientSite_QueryInterface(
        (*This).client,
        &raw const IID_IOleCommandTarget,
        &raw mut cmdtrg as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        let mut var: VARIANT = core::mem::zeroed();

        IOleInPlaceFrame_SetStatusText(pIPFrame, core::ptr::null());

        var.n1.n2.vt = VT_I4 as VARTYPE;
        var.n1.n2.n3.lVal = 0 as LONG;
        IOleCommandTarget_Exec(
            cmdtrg,
            core::ptr::null(),
            OLECMDID_SETPROGRESSMAX as DWORD,
            OLECMDEXECOPT_DONTPROMPTUSER as DWORD,
            &raw mut var,
            core::ptr::null_mut(),
        );
        IOleCommandTarget_Exec(
            cmdtrg,
            core::ptr::null(),
            OLECMDID_SETPROGRESSPOS as DWORD,
            OLECMDEXECOPT_DONTPROMPTUSER as DWORD,
            &raw mut var,
            core::ptr::null_mut(),
        );

        IOleCommandTarget_Release(cmdtrg);
    }

    if !(*This).frame.is_null() {
        IOleInPlaceFrame_Release((*This).frame);
    }
    (*This).frame = pIPFrame;

    if (*This).request_uiactivate == 0 {
        hres = IOleInPlaceSite_QueryInterface(
            (*This).ipsite,
            &raw const IID_IOleInPlaceSiteEx,
            &raw mut ipsiteex as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            IOleInPlaceSiteEx_RequestUIActivate(ipsiteex);
            IOleInPlaceSiteEx_Release(ipsiteex);
        }
    }

    (*This).window_active = (TRUE as i32);

    return S_OK;
}

unsafe extern "system" fn tooltips_proc(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let data: *mut tooltip_data = GetPropW(hwnd, core::ptr::addr_of!(wszTooltipData) as LPCWSTR) as *mut tooltip_data;

    if msg == TTM_WINDOWFROMPOINT as UINT {
        let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let pt: *mut POINT = lParam as *mut POINT;

        GetWindowRect((*(*data).doc).hwnd, core::ptr::addr_of_mut!(rect));

        if rect.left <= (*pt).x
            && (*pt).x <= rect.right
            && rect.top <= (*pt).y
            && (*pt).y <= rect.bottom
        {
            return (*(*data).doc).hwnd as LRESULT;
        }
    }

    return CallWindowProcW((*data).proc_, hwnd, msg, wParam, lParam);
}

unsafe extern "C" fn create_tooltips_window(This: *mut HTMLDocumentObj) {
    let mut data: *mut tooltip_data =
        heap_alloc(core::mem::size_of::<tooltip_data>()) as *mut tooltip_data;

    (*This).tooltips_hwnd = CreateWindowExW(
        0 as DWORD,
        (TOOLTIPS_CLASSW).as_ptr() as LPCWSTR,
        core::ptr::null::<WCHAR>(),
        (TTS_NOPREFIX | WS_POPUP) as DWORD,
        CW_USEDEFAULT as ::core::ffi::c_int,
        CW_USEDEFAULT as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        (*This).hwnd,
        core::ptr::null_mut(),
        hInst,
        core::ptr::null_mut(),
    );

    (*data).doc = This;
    (*data).proc_ = core::mem::transmute::<LONG_PTR, WNDPROC>(
        GetWindowLongPtrW((*This).tooltips_hwnd, GWLP_WNDPROC as ::core::ffi::c_int)
            as LONG_PTR,
    );

    SetPropW(
        (*This).tooltips_hwnd,
        core::ptr::addr_of!(wszTooltipData) as LPCWSTR,
        data as HANDLE,
    );

    SetWindowLongPtrW(
        (*This).tooltips_hwnd,
        GWLP_WNDPROC as ::core::ffi::c_int,
        (tooltips_proc as usize) as LONG_PTR,
    );

    SetWindowPos(
        (*This).tooltips_hwnd,
        HWND_TOPMOST as HWND,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        (SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) as UINT,
    );
}
#[no_mangle]
pub unsafe extern "C" fn show_tooltip(
    mut This: *mut HTMLDocumentObj,
    mut x: DWORD,
    mut y: DWORD,
    mut text: LPCWSTR,
) {
    let mut toolinfo: TTTOOLINFOW = TTTOOLINFOW {
        cbSize: core::mem::size_of::<TTTOOLINFOW>() as UINT,
        uFlags: 0 as UINT,
        hwnd: (*This).hwnd,
        uId: 0xdeadbeef as UINT_PTR,
        rect: RECT {
            left: (if x > 2 as DWORD {
                x.wrapping_sub(2 as DWORD)
            } else {
                0 as DWORD
            }) as LONG,
            top: (if y > 0 as DWORD {
                y.wrapping_sub(2 as DWORD)
            } else {
                0 as DWORD
            }) as LONG,
            right: x.wrapping_add(2 as DWORD) as LONG,
            bottom: y.wrapping_add(2 as DWORD) as LONG,
        },
        hinst: core::ptr::null_mut(),
        lpszText: text as LPWSTR,
        lParam: 0 as LPARAM,
        lpReserved: core::ptr::null_mut(),
    };
    let mut msg: MSG = MSG {
        hwnd: (*This).hwnd,
        message: WM_MOUSEMOVE as UINT,
        wParam: 0 as WPARAM,
        lParam: MAKELPARAM!(x, y) as LPARAM,
        time: 0 as DWORD,
        pt: POINT {
            x: x as LONG,
            y: y as LONG,
        },
    };

    if (*This).tooltips_hwnd.is_null() {
        create_tooltips_window(This);
    }

    SendMessageW(
        (*This).tooltips_hwnd,
        TTM_ADDTOOLW as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(toolinfo) as LPARAM,
    );
    SendMessageW(
        (*This).tooltips_hwnd,
        TTM_ACTIVATE as UINT,
        TRUE as WPARAM,
        0 as LPARAM,
    );
    SendMessageW(
        (*This).tooltips_hwnd,
        TTM_RELAYEVENT as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(msg) as LPARAM,
    );
}
#[no_mangle]
pub unsafe extern "C" fn hide_tooltip(This: *mut HTMLDocumentObj) {
    let mut toolinfo: TTTOOLINFOW = TTTOOLINFOW {
        cbSize: core::mem::size_of::<TTTOOLINFOW>() as UINT,
        uFlags: 0 as UINT,
        hwnd: (*This).hwnd,
        uId: 0xdeadbeef as UINT_PTR,
        rect: RECT {
            left: 0 as LONG,
            top: 0 as LONG,
            right: 0 as LONG,
            bottom: 0 as LONG,
        },
        hinst: core::ptr::null_mut(),
        lpszText: core::ptr::null_mut(),
        lParam: 0 as LPARAM,
        lpReserved: core::ptr::null_mut(),
    };
    WINE_TRACE!("(%p)\n", This);
    SendMessageW(
        (*This).tooltips_hwnd,
        TTM_DELTOOLW as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(toolinfo) as LPARAM,
    );
    SendMessageW(
        (*This).tooltips_hwnd,
        TTM_ACTIVATE as UINT,
        FALSE as WPARAM,
        0 as LPARAM,
    );
}
#[no_mangle]
pub unsafe extern "C" fn call_set_active_object(
    window: *mut IOleInPlaceUIWindow,
    act_obj: *mut IOleInPlaceActiveObject,
) -> HRESULT {
    static mut html_documentW: [WCHAR; 30] = [0; 30];

    if !act_obj.is_null() && html_documentW[0 as usize] == 0 {
        LoadStringW(
            hInst,
            IDS_HTMLDOCUMENT as UINT,
            core::ptr::addr_of_mut!(html_documentW) as LPWSTR,
            ((core::mem::size_of::<[WCHAR; 30]>())
                / core::mem::size_of::<WCHAR>()) as core::ffi::c_int,
        );
    }

    return IOleInPlaceUIWindow_SetActiveObject(
        window,
        act_obj,
        (if !act_obj.is_null() {
            core::ptr::addr_of_mut!(html_documentW) as *mut WCHAR
        } else {
            core::ptr::null_mut::<WCHAR>()
        }) as LPCOLESTR,
    );
}

unsafe extern "C" fn impl_from_IOleDocumentView(
    iface: *mut IOleDocumentView,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IOleDocumentView_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn OleDocumentView_QueryInterface(iface: *mut IOleDocumentView, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    return htmldoc_query_interface(This, riid, ppvObject);
}
unsafe extern "system" fn OleDocumentView_AddRef(iface: *mut IOleDocumentView) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    return htmldoc_addref(This);
}
unsafe extern "system" fn OleDocumentView_Release(iface: *mut IOleDocumentView) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn OleDocumentView_SetInPlaceSite(
    mut iface: *mut IOleDocumentView,
    mut pIPSite: *mut IOleInPlaceSite,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pIPSite);
    if !pIPSite.is_null() {
        IOleInPlaceSite_AddRef(pIPSite);
    }
    if !(*(*This).doc_obj).ipsite.is_null() {
        IOleInPlaceSite_Release((*(*This).doc_obj).ipsite);
    }
    (*(*This).doc_obj).ipsite = pIPSite;
    (*(*This).doc_obj).request_uiactivate = (TRUE as i32);
    return S_OK;
}

unsafe extern "system" fn OleDocumentView_GetInPlaceSite(iface: *mut IOleDocumentView, ppIPSite: *mut *mut IOleInPlaceSite) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);

    if ppIPSite.is_null() {
        return E_INVALIDARG;
    }

    if !(*(*This).doc_obj).ipsite.is_null() {
        IOleInPlaceSite_AddRef((*(*This).doc_obj).ipsite);
    }

    *ppIPSite = (*(*This).doc_obj).ipsite;
    return S_OK;
}

unsafe extern "system" fn OleDocumentView_GetDocument(iface: *mut IOleDocumentView, ppunk: *mut *mut IUnknown) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);

    if ppunk.is_null() {
        return E_INVALIDARG;
    }

    htmldoc_addref(This);
    *ppunk = core::ptr::addr_of_mut!((*This).IHTMLDocument2_iface) as *mut IUnknown;
    return S_OK;
}

unsafe extern "system" fn OleDocumentView_SetRect(
    iface: *mut IOleDocumentView,
    prcView: LPRECT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    WINE_TRACE!("(%p)->(%p)\n", This, prcView);
    if prcView.is_null() {
        return E_INVALIDARG;
    }
    if !(*(*This).doc_obj).hwnd.is_null() {
        GetClientRect((*(*This).doc_obj).hwnd, core::ptr::addr_of_mut!(rect));
        if memcmp(
            prcView as *const ::core::ffi::c_void,
            core::ptr::addr_of_mut!(rect) as *const ::core::ffi::c_void,
            core::mem::size_of::<RECT>() as size_t,
        ) != 0
        {
            InvalidateRect(
                (*(*This).doc_obj).hwnd,
                core::ptr::null::<RECT>(),
                (TRUE) as BOOL,
            );
            SetWindowPos(
                (*(*This).doc_obj).hwnd,
                core::ptr::null_mut::<HWND__>(),
                (*prcView).left as ::core::ffi::c_int,
                (*prcView).top as ::core::ffi::c_int,
                (*prcView).right as ::core::ffi::c_int,
                (*prcView).bottom as ::core::ffi::c_int,
                (SWP_NOZORDER | SWP_NOACTIVATE) as UINT,
            );
        }
    }
    return S_OK;
}

unsafe extern "system" fn OleDocumentView_GetRect(iface: *mut IOleDocumentView, prcView: LPRECT) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, prcView);
    if prcView.is_null() {
        return E_INVALIDARG;
    }
    GetClientRect((*(*This).doc_obj).hwnd, prcView);
    return S_OK;
}

unsafe extern "system" fn OleDocumentView_SetRectComplex(
    iface: *mut IOleDocumentView,
    prcView: LPRECT,
    prcHScroll: LPRECT,
    prcVScroll: LPRECT,
    prcSizeBox: LPRECT,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    WINE_FIXME!("(%p)->(%p %p %p %p)\n", This, prcView, prcHScroll, prcVScroll, prcSizeBox);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleDocumentView_Show(
    iface: *mut IOleDocumentView,
    fShow: BOOL,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    let mut hres: HRESULT;

    WINE_TRACE!("(%p)->(%x)\n", This, fShow);

    if fShow != 0 {
        if (*(*This).doc_obj).ui_active == 0 {
            hres = activate_window((*This).doc_obj);
            if hres < 0 {
                return hres;
            }
        }
        update_doc(This, UPDATE_UI as DWORD);
        ShowWindow((*(*This).doc_obj).hwnd, (SW_SHOW as i32));
    } else {
        ShowWindow((*(*This).doc_obj).hwnd, (SW_HIDE as i32));

        if (*(*This).doc_obj).in_place_active != 0 {
            IOleInPlaceObjectWindowless_InPlaceDeactivate(
                &raw mut (*This).IOleInPlaceObjectWindowless_iface,
            );
        }

        if !(*(*This).doc_obj).ip_window.is_null() {
            IOleInPlaceUIWindow_Release((*(*This).doc_obj).ip_window);
            (*(*This).doc_obj).ip_window = ::core::ptr::null_mut::<IOleInPlaceUIWindow>();
        }
    }

    return S_OK;
}

unsafe extern "system" fn OleDocumentView_UIActivate(
    mut iface: *mut IOleDocumentView,
    mut fUIActivate: BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    let mut hres: HRESULT = 0;
    TRACE!("(%p)->(%x)\n", This, fUIActivate);
    if (*(*This).doc_obj).ipsite.is_null() {
        let mut cs: *mut IOleClientSite = (*(*This).doc_obj).client;
        let mut ips: *mut IOleInPlaceSite = core::ptr::null_mut::<IOleInPlaceSite>();
        if cs.is_null() {
            WARN!("this->ipsite = NULL\n");
            return E_UNEXPECTED;
        }
        hres = IOleClientSite_QueryInterface(
            cs,
            core::ptr::addr_of!(IID_IOleInPlaceSiteWindowless),
            core::ptr::addr_of_mut!(ips) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            (*(*This).doc_obj).ipsite = ips;
        } else {
            hres = IOleClientSite_QueryInterface(
                cs,
                core::ptr::addr_of!(IID_IOleInPlaceSiteEx),
                core::ptr::addr_of_mut!(ips) as *mut *mut core::ffi::c_void,
            );
            if hres >= 0 {
                (*(*This).doc_obj).ipsite = ips;
            } else {
                hres = IOleClientSite_QueryInterface(
                    cs,
                    core::ptr::addr_of!(IID_IOleInPlaceSite),
                    core::ptr::addr_of_mut!(ips) as *mut *mut core::ffi::c_void,
                );
                if hres >= 0 {
                    (*(*This).doc_obj).ipsite = ips;
                } else {
                    WARN!("this->ipsite = NULL\n");
                    return E_NOINTERFACE;
                }
            }
        }
        IOleInPlaceSite_AddRef((*(*This).doc_obj).ipsite);
        (*(*This).doc_obj).request_uiactivate = (FALSE as i32);
        HTMLDocument_LockContainer((*This).doc_obj, (TRUE) as BOOL);
    }

    if fUIActivate != 0 {
        let mut rcBorderWidths: RECT = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };

        if (*(*This).doc_obj).ui_active != 0 {
            return S_OK;
        }

        if (*(*This).doc_obj).window_active == 0 {
            hres = activate_window((*This).doc_obj);
            if hres < 0 {
                return hres;
            }
        }

        (*(*This).doc_obj).focus = (TRUE as i32);
        if !(*(*This).doc_obj).nscontainer.is_null() {
            nsIWebBrowserFocus_Activate((*(*(*This).doc_obj).nscontainer).focus);
        }
        notif_focus((*This).doc_obj);

        update_doc(This, UPDATE_UI);

        hres = IOleInPlaceSite_OnUIActivate((*(*This).doc_obj).ipsite);
        if hres >= 0 {
            call_set_active_object(
                (*(*This).doc_obj).frame as *mut IOleInPlaceUIWindow,
                core::ptr::addr_of_mut!((*This).IOleInPlaceActiveObject_iface),
            );
        } else {
            FIXME!("OnUIActivate failed: %08x\n", hres);
            IOleInPlaceFrame_Release((*(*This).doc_obj).frame);
            (*(*This).doc_obj).frame = core::ptr::null_mut::<IOleInPlaceFrame>();
            (*(*This).doc_obj).ui_active = (FALSE as i32);
            return hres;
        }

        if !(*(*This).doc_obj).hostui.is_null() {
            hres = IDocHostUIHandler_ShowUI(
                (*(*This).doc_obj).hostui,
                (if (*(*This).doc_obj).usermode as core::ffi::c_uint
                    == EDITMODE as core::ffi::c_uint
                {
                    DOCHOSTUITYPE_AUTHOR
                } else {
                    DOCHOSTUITYPE_BROWSE
                }) as DWORD,
                core::ptr::addr_of_mut!((*This).IOleInPlaceActiveObject_iface),
                core::ptr::addr_of_mut!((*This).IOleCommandTarget_iface),
                (*(*This).doc_obj).frame,
                (*(*This).doc_obj).ip_window,
            );
            if hres < 0 {
                IDocHostUIHandler_HideUI((*(*This).doc_obj).hostui);
            }
        }

        if !(*(*This).doc_obj).ip_window.is_null() {
            call_set_active_object(
                (*(*This).doc_obj).ip_window,
                core::ptr::addr_of_mut!((*This).IOleInPlaceActiveObject_iface),
            );
        }

        memset(
            core::ptr::addr_of_mut!(rcBorderWidths) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<RECT>() as size_t,
        );
        IOleInPlaceFrame_SetBorderSpace(
            (*(*This).doc_obj).frame,
            core::ptr::addr_of_mut!(rcBorderWidths) as LPCBORDERWIDTHS,
        );

        (*(*This).doc_obj).ui_active = (TRUE as i32);
    } else {
        (*(*This).doc_obj).focus = (FALSE as i32);
        nsIWebBrowserFocus_Deactivate((*(*(*This).doc_obj).nscontainer).focus);
        if (*(*This).doc_obj).ui_active != 0 {
            (*(*This).doc_obj).ui_active = (FALSE as i32);
            if !(*(*This).doc_obj).ip_window.is_null() {
                call_set_active_object(
                    (*(*This).doc_obj).ip_window,
                    core::ptr::null_mut::<IOleInPlaceActiveObject>(),
                );
            }
            if !(*(*This).doc_obj).frame.is_null() {
                call_set_active_object(
                    (*(*This).doc_obj).frame as *mut IOleInPlaceUIWindow,
                    core::ptr::null_mut::<IOleInPlaceActiveObject>(),
                );
            }
            if !(*(*This).doc_obj).hostui.is_null() {
                IDocHostUIHandler_HideUI((*(*This).doc_obj).hostui);
            }
            if !(*(*This).doc_obj).ipsite.is_null() {
                IOleInPlaceSite_OnUIDeactivate((*(*This).doc_obj).ipsite, (FALSE) as BOOL);
            }
        }
    }
    return S_OK;
}

unsafe extern "system" fn OleDocumentView_Open(iface: *mut IOleDocumentView) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    TRACE!("(%p)\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn OleDocumentView_CloseView(iface: *mut IOleDocumentView, dwReserved: DWORD) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);

    if dwReserved != 0 {
        WARN!("dwReserved = %d\n", dwReserved);
    }

    /* NOTE:
     * Windows implementation calls QueryInterface(IID_IOleCommandTarget),
     * QueryInterface(IID_IOleControlSite) and KillTimer
     */

    IOleDocumentView_Show(iface, (FALSE) as BOOL);

    return S_OK;
}

unsafe extern "system" fn OleDocumentView_SaveViewState(iface: *mut IOleDocumentView, pstm: LPSTREAM) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pstm);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleDocumentView_ApplyViewState(iface: *mut IOleDocumentView, pstm: LPSTREAM) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    FIXME!("(%p)->(%p)\n", This, pstm);
    return E_NOTIMPL;
}

unsafe extern "system" fn OleDocumentView_Clone(
    iface: *mut IOleDocumentView,
    pIPSiteNew: *mut IOleInPlaceSite,
    ppViewNew: *mut *mut IOleDocumentView,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleDocumentView(iface);
    WINE_FIXME!("(%p)->(%p %p)\n", This, pIPSiteNew, ppViewNew);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IViewObjectEx(
    iface: *mut IViewObjectEx,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IViewObjectEx_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn ViewObject_QueryInterface(iface: *mut IViewObjectEx, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn ViewObject_AddRef(iface: *mut IViewObjectEx) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn ViewObject_Release(iface: *mut IViewObjectEx) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn ViewObject_Draw(
    iface: *mut IViewObjectEx,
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
    let This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    WINE_FIXME!("(%p)->(%d %d %p %p %p %p %p %p %p %ld)\n", This, dwDrawAspect, lindex, pvAspect, ptd, hdcTargetDev, hdcDraw, lprcBounds, lprcWBounds, pfnContinue, dwContinue);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_GetColorSet(iface: *mut IViewObjectEx, dwDrawAspect: DWORD, lindex: LONG, pvAspect: *mut core::ffi::c_void, ptd: *mut DVTARGETDEVICE, hicTargetDev: HDC, ppColorSet: *mut *mut LOGPALETTE) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    WINE_FIXME!("(%p)->(%d %d %p %p %p %p)\n", This, dwDrawAspect, lindex, pvAspect, ptd, hicTargetDev, ppColorSet);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_Freeze(iface: *mut IViewObjectEx, dwDrawAspect: DWORD, lindex: LONG, pvAspect: *mut core::ffi::c_void, pdwFreeze: *mut DWORD) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_Unfreeze(
    iface: *mut IViewObjectEx,
    dwFreeze: DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    WINE_FIXME!("(%p)->(%d)\n", This, dwFreeze);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_SetAdvise(iface: *mut IViewObjectEx, aspects: DWORD, advf: DWORD, pAdvSink: *mut IAdviseSink) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);

    if aspects != DVASPECT_CONTENT || advf != ADVF_PRIMEFIRST {
        FIXME!("unsupported arguments\n");
    }

    if !(*(*This).doc_obj).view_sink.is_null() {
        IAdviseSink_Release((*(*This).doc_obj).view_sink);
    }
    if !pAdvSink.is_null() {
        IAdviseSink_AddRef(pAdvSink);
    }

    (*(*This).doc_obj).view_sink = pAdvSink;
    return S_OK;
}
unsafe extern "system" fn ViewObject_GetAdvise(iface: *mut IViewObjectEx, pAspects: *mut DWORD, pAdvf: *mut DWORD, ppAdvSink: *mut *mut IAdviseSink) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    TRACE!("(%p)->(%p %p %p)\n", This, pAspects, pAdvf, ppAdvSink);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_GetExtent(iface: *mut IViewObjectEx, dwDrawAspect: DWORD, lindex: LONG, ptd: *mut DVTARGETDEVICE, lpsizel: LPSIZEL) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_GetRect(
    iface: *mut IViewObjectEx,
    dwAspect: DWORD,
    pRect: LPRECTL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_GetViewStatus(iface: *mut IViewObjectEx, pdwStatus: *mut DWORD) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_QueryHitPoint(iface: *mut IViewObjectEx, dwAspect: DWORD, pRectBounds: LPCRECT, ptlLoc: POINT, lCloseHint: LONG, pHitResult: *mut DWORD) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_QueryHitRect(
    iface: *mut IViewObjectEx,
    dwAspect: DWORD,
    pRectBounds: LPCRECT,
    pRectLoc: LPCRECT,
    lCloseHint: LONG,
    pHitResult: *mut DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    WINE_FIXME!("(%p)->(%d %p %p %d %p)\n", This, dwAspect, pRectBounds, pRectLoc, lCloseHint, pHitResult);
    return E_NOTIMPL;
}

unsafe extern "system" fn ViewObject_GetNaturalExtent(
    mut iface: *mut IViewObjectEx,
    mut dwAspect: DWORD,
    mut lindex: LONG,
    mut ptd: *mut DVTARGETDEVICE,
    mut hicTargetDev: HDC,
    mut pExtentInfo: *mut DVEXTENTINFO,
    mut pSizel: LPSIZEL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IViewObjectEx(iface);
    WINE_FIXME!("(%p)->(%d %d %p %p %p %p\n", This, dwAspect, lindex, ptd, hicTargetDev, pExtentInfo, pSizel);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDocument_View_Init(This: *mut HTMLDocument) {
    (*This).IOleDocumentView_iface.lpVtbl = core::ptr::addr_of!(OleDocumentViewVtbl);
    (*This).IViewObjectEx_iface.lpVtbl = core::ptr::addr_of!(ViewObjectVtbl);
}

unsafe extern "C" fn impl_from_IWindowForBindingUI(
    iface: *mut IWindowForBindingUI,
) -> *mut HTMLDocumentObj {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocumentObj, IWindowForBindingUI_iface)) as *mut HTMLDocumentObj
}

unsafe extern "system" fn WindowForBindingUI_QueryInterface(iface: *mut IWindowForBindingUI, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocumentObj = impl_from_IWindowForBindingUI(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IWindowForBindingUI_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IWindowForBindingUI), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IWindowForBindingUI_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn WindowForBindingUI_AddRef(iface: *mut IWindowForBindingUI) -> ULONG {
    let mut This: *mut HTMLDocumentObj = impl_from_IWindowForBindingUI(iface);
    return htmldoc_addref(core::ptr::addr_of_mut!((*This).basedoc));
}
unsafe extern "system" fn WindowForBindingUI_Release(iface: *mut IWindowForBindingUI) -> ULONG {
    let mut This: *mut HTMLDocumentObj = impl_from_IWindowForBindingUI(iface);
    return htmldoc_release(core::ptr::addr_of_mut!((*This).basedoc));
}

unsafe extern "system" fn WindowForBindingUI_GetWindow(
    iface: *mut IWindowForBindingUI,
    rguidReason: *const GUID,
    phwnd: *mut HWND,
) -> HRESULT {
    let mut This: *mut HTMLDocumentObj = impl_from_IWindowForBindingUI(iface);

    *phwnd = (*This).hwnd;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn init_binding_ui(doc: *mut HTMLDocumentObj) {
    (*doc).IWindowForBindingUI_iface.lpVtbl = core::ptr::addr_of!(WindowForBindingUIVtbl);
}

// COM vtable tables — generated from view.c by vtbl_gen.py
/// view.c:705 `static const IOleDocumentViewVtbl OleDocumentViewVtbl`  (slot order: rust:types_amd64.rs)
pub static OleDocumentViewVtbl: IOleDocumentViewVtbl = IOleDocumentViewVtbl {
    QueryInterface: Some(OleDocumentView_QueryInterface),
    AddRef: Some(OleDocumentView_AddRef),
    Release: Some(OleDocumentView_Release),
    SetInPlaceSite: Some(OleDocumentView_SetInPlaceSite),
    GetInPlaceSite: Some(OleDocumentView_GetInPlaceSite),
    GetDocument: Some(OleDocumentView_GetDocument),
    SetRect: Some(OleDocumentView_SetRect),
    GetRect: Some(OleDocumentView_GetRect),
    SetRectComplex: Some(OleDocumentView_SetRectComplex),
    Show: Some(OleDocumentView_Show),
    UIActivate: Some(OleDocumentView_UIActivate),
    Open: Some(OleDocumentView_Open),
    CloseView: Some(OleDocumentView_CloseView),
    SaveViewState: Some(OleDocumentView_SaveViewState),
    ApplyViewState: Some(OleDocumentView_ApplyViewState),
    Clone: Some(OleDocumentView_Clone),
};

/// view.c:857 `static const IViewObjectExVtbl ViewObjectVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ViewObjectVtbl: IViewObjectExVtbl = IViewObjectExVtbl {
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
    GetRect: Some(ViewObject_GetRect),
    GetViewStatus: Some(ViewObject_GetViewStatus),
    QueryHitPoint: Some(ViewObject_QueryHitPoint),
    QueryHitRect: Some(ViewObject_QueryHitRect),
    GetNaturalExtent: Some(ViewObject_GetNaturalExtent),
};

/// view.c:928 `static const IWindowForBindingUIVtbl WindowForBindingUIVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static WindowForBindingUIVtbl: IWindowForBindingUIVtbl = IWindowForBindingUIVtbl {
    QueryInterface: Some(WindowForBindingUI_QueryInterface),
    AddRef: Some(WindowForBindingUI_AddRef),
    Release: Some(WindowForBindingUI_Release),
    GetWindow: Some(WindowForBindingUI_GetWindow),
};
