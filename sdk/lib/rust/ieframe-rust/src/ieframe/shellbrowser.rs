use crate::ieframe::dochost::update_navigation_commands;
use crate::ieframe::events::call_sink;
use crate::ieframe::navigate::set_dochost_url;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_291F0B32B3DB: [u16; 23] = [
    0x005Cu16, 0x0073, 0x0068, 0x0064, 0x006F, 0x0063, 0x006C, 0x0063, 0x002E, 0x0064, 0x006C,
    0x006C, 0x002F, 0x0045, 0x0052, 0x0052, 0x004F, 0x0052, 0x002E, 0x0048, 0x0054, 0x004D, 0x0000,
];
pub static RUSTCONV_WSTR_A3572B0761E5: [u16; 7] =
    [0x0072u16, 0x0065, 0x0073, 0x003A, 0x002F, 0x002F, 0x0000];

use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn error_url_frag(mut url: *const WCHAR) -> *const WCHAR {
    if wcsncmp(
        url,
        RUSTCONV_WSTR_A3572B0761E5.as_ptr(),
        (ARRAY_SIZE!(RUSTCONV_WSTR_A3572B0761E5) - 1) as usize,
    ) == 0
    {
        let mut buf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut len: UINT = GetSystemDirectoryW(buf.as_mut_ptr(), ARRAY_SIZE!(buf) as UINT);

        if len != 0
            && wcsncmp(
                url.offset((ARRAY_SIZE!(RUSTCONV_WSTR_A3572B0761E5) - 1) as isize),
                buf.as_ptr(),
                len as usize,
            ) == 0
        {
            len += (ARRAY_SIZE!(RUSTCONV_WSTR_A3572B0761E5) - 1) as UINT;
            if wcsncmp(
                url.offset(len as isize),
                RUSTCONV_WSTR_291F0B32B3DB.as_ptr(),
                (ARRAY_SIZE!(RUSTCONV_WSTR_291F0B32B3DB) - 1) as usize,
            ) == 0
            {
                len += (ARRAY_SIZE!(RUSTCONV_WSTR_291F0B32B3DB) - 1) as UINT;
                url = wcschr(url.offset(len as isize), '#' as WCHAR);
                return if !url.is_null() {
                    url.offset(1 as isize)
                } else {
                    core::ptr::null()
                };
            }
        }
    }
    core::ptr::null()
}
unsafe extern "C" fn impl_from_IShellBrowser(iface: *mut IShellBrowser) -> *mut ShellBrowser {
    CONTAINING_RECORD!(iface, ShellBrowser, IShellBrowser_iface)
}

unsafe extern "system" fn ShellBrowser_QueryInterface(
    iface: *mut IShellBrowser,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);

    if IsEqualGUID!(&IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IShellBrowser_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IOleWindow, riid) {
        *ppv = &raw mut (*This).IShellBrowser_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IShellBrowser, riid) {
        *ppv = &raw mut (*This).IShellBrowser_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IBrowserService, riid) {
        *ppv = &raw mut (*This).IBrowserService_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IDocObjectService, riid) {
        *ppv = &raw mut (*This).IDocObjectService_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn ShellBrowser_AddRef(iface: *mut IShellBrowser) -> ULONG {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    let ref_: LONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn ShellBrowser_Release(iface: *mut IShellBrowser) -> ULONG {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    if ref_ == 0 {
        assert!(!(*This).doc_host.is_null());
        free(This as *mut core::ffi::c_void);
    }

    ref_ as ULONG
}

unsafe extern "system" fn ShellBrowser_GetWindow(
    iface: *mut IShellBrowser,
    phwnd: *mut HWND,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %p\n", This, phwnd);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellBrowser_ContextSensitiveHelp(
    iface: *mut IShellBrowser,
    fEnterMode: BOOL,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %d\n", This, fEnterMode);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellBrowser_InsertMenusSB(
    iface: *mut IShellBrowser,
    hmenuShared: HMENU,
    lpMenuWidths: LPOLEMENUGROUPWIDTHS,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %p %p\n", This, hmenuShared, lpMenuWidths);
    E_NOTIMPL
}
unsafe extern "system" fn ShellBrowser_SetMenuSB(
    mut iface: *mut IShellBrowser,
    mut hmenuShared: HMENU,
    mut holemenuReserved: HOLEMENU,
    mut hwndActiveObject: HWND,
) -> HRESULT {
    let mut This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!(
        "%p %p %p %p\n",
        This,
        hmenuShared,
        holemenuReserved,
        hwndActiveObject
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellBrowser_RemoveMenusSB(
    iface: *mut IShellBrowser,
    hmenuShared: HMENU,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %p\n", This, hmenuShared);
    E_NOTIMPL
}
unsafe extern "system" fn ShellBrowser_SetStatusTextSB(
    iface: *mut IShellBrowser,
    pszStatusText: LPCOLESTR,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    WINE_FIXME!("%p %s\n", This, debugstr_w(pszStatusText));
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellBrowser_EnableModelessSB(
    iface: *mut IShellBrowser,
    fEnable: BOOL,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %d\n", This, fEnable);
    E_NOTIMPL
}

unsafe extern "system" fn ShellBrowser_TranslateAcceleratorSB(
    iface: *mut IShellBrowser,
    pmsg: *mut MSG,
    wID: WORD,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellBrowser_BrowseObject(
    iface: *mut IShellBrowser,
    pidl: LPCITEMIDLIST,
    wFlags: UINT,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %p %u\n", This, pidl, wFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellBrowser_GetViewStateStream(
    iface: *mut IShellBrowser,
    grfMode: DWORD,
    ppStrm: *mut *mut IStream,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %lx %p\n", This, grfMode, ppStrm);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellBrowser_GetControlWindow(
    iface: *mut IShellBrowser,
    id: UINT,
    phwnd: *mut HWND,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %u %p\n", This, id, phwnd);
    return E_NOTIMPL;
}
unsafe extern "system" fn ShellBrowser_SendControlMsg(
    iface: *mut IShellBrowser,
    id: UINT,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
    pret: *mut LRESULT,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %u %u %p\n", This, id, uMsg, pret);
    FIXME!("%p %u %u %p\n", This, id, uMsg, pret);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellBrowser_QueryActiveShellView(
    iface: *mut IShellBrowser,
    ppshv: *mut *mut IShellView,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %p\n", This, ppshv);
    E_NOTIMPL
}
unsafe extern "system" fn ShellBrowser_OnViewWindowActive(
    iface: *mut IShellBrowser,
    pshv: *mut IShellView,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %p\n", This, pshv);
    return E_NOTIMPL;
}

unsafe extern "system" fn ShellBrowser_SetToolbarItems(
    iface: *mut IShellBrowser,
    lpButtons: LPTBBUTTONSB,
    nButtons: UINT,
    uFlags: UINT,
) -> HRESULT {
    let mut This: *mut ShellBrowser = impl_from_IShellBrowser(iface);
    FIXME!("%p %p %u %u\n", This, lpButtons, nButtons, uFlags);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IBrowserService(iface: *mut IBrowserService) -> *mut ShellBrowser {
    return CONTAINING_RECORD!(iface, ShellBrowser, IBrowserService_iface);
}

unsafe extern "system" fn BrowserService_QueryInterface(
    iface: *mut IBrowserService,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    return IShellBrowser_QueryInterface(
        core::ptr::addr_of_mut!((*This).IShellBrowser_iface),
        riid,
        ppvObject,
    );
}

unsafe extern "system" fn BrowserService_AddRef(iface: *mut IBrowserService) -> ULONG {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    return IShellBrowser_AddRef(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));
}

unsafe extern "system" fn BrowserService_Release(iface: *mut IBrowserService) -> ULONG {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    return IShellBrowser_Release(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));
}

unsafe extern "system" fn BrowserService_GetParentSite(
    iface: *mut IBrowserService,
    ppipsite: *mut *mut IOleInPlaceSite,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p\n", This, ppipsite);
    return E_NOTIMPL;
}
unsafe extern "system" fn BrowserService_SetTitle(
    mut iface: *mut IBrowserService,
    mut psv: *mut IShellView,
    mut pszName: LPCWSTR,
) -> HRESULT {
    let mut This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    WINE_FIXME!("%p %p %s\n", This, psv, debugstr_w(pszName));
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_GetTitle(
    iface: *mut IBrowserService,
    psv: *mut IShellView,
    pszName: LPWSTR,
    cchName: DWORD,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p %p %ld\n", This, psv, pszName, cchName);
    let _ = (psv, pszName, cchName);
    E_NOTIMPL
}

unsafe extern "system" fn BrowserService_GetOleObject(
    iface: *mut IBrowserService,
    ppobjv: *mut *mut IOleObject,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p\n", This, ppobjv);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_GetTravelLog(
    iface: *mut IBrowserService,
    pptl: *mut *mut ITravelLog,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p\n", This, pptl);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_ShowControlWindow(
    iface: *mut IBrowserService,
    id: UINT,
    fShow: BOOL,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %u %d\n", This, id, fShow);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_IsControlWindowShown(
    iface: *mut IBrowserService,
    id: UINT,
    pfShown: *mut BOOL,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %u %p\n", This, id, pfShown);
    return E_NOTIMPL;
}
unsafe extern "system" fn BrowserService_IEGetDisplayName(
    iface: *mut IBrowserService,
    pidl: PCIDLIST_ABSOLUTE,
    pwszName: LPWSTR,
    uFlags: UINT,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p %p %u\n", This, pidl, pwszName, uFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_IEParseDisplayName(
    iface: *mut IBrowserService,
    uiCP: UINT,
    pwszPath: LPCWSTR,
    ppidlOut: *mut PIDLIST_ABSOLUTE,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %u %s %p\n", This, uiCP, debugstr_w(pwszPath), ppidlOut);
    E_NOTIMPL
}

unsafe extern "system" fn BrowserService_DisplayParseError(
    iface: *mut IBrowserService,
    hres: HRESULT,
    pwszPath: LPCWSTR,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %lx %s\n", This, hres, debugstr_w(pwszPath));
    return E_NOTIMPL;
}
unsafe extern "system" fn BrowserService_NavigateToPidl(
    iface: *mut IBrowserService,
    pidl: PCIDLIST_ABSOLUTE,
    grfHLNF: DWORD,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p %ld\n", This, pidl, grfHLNF);
    return E_NOTIMPL;
}
unsafe extern "system" fn BrowserService_SetNavigateState(
    iface: *mut IBrowserService,
    bnstate: BNSTATE,
) -> HRESULT {
    let mut This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %d\n", This, bnstate);
    E_NOTIMPL
}
unsafe extern "system" fn BrowserService_GetNavigateState(
    iface: *mut IBrowserService,
    pbnstate: *mut BNSTATE,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p\n", This, pbnstate);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_NotifyRedirect(
    iface: *mut IBrowserService,
    psv: *mut IShellView,
    pidl: PCIDLIST_ABSOLUTE,
    pfDidBrowse: *mut BOOL,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p %p %p\n", This, psv, pidl, pfDidBrowse);
    E_NOTIMPL
}

unsafe extern "system" fn BrowserService_UpdateWindowList(iface: *mut IBrowserService) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_UpdateBackForwardState(
    iface: *mut IBrowserService,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p\n", This);
    E_NOTIMPL
}
unsafe extern "system" fn BrowserService_SetFlags(
    iface: *mut IBrowserService,
    dwFlags: DWORD,
    dwFlagMask: DWORD,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %lx %lx\n", This, dwFlags, dwFlagMask);
    return E_NOTIMPL;
}
unsafe extern "system" fn BrowserService_GetFlags(
    iface: *mut IBrowserService,
    pdwFlags: *mut DWORD,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p\n", This, pdwFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_CanNavigateNow(iface: *mut IBrowserService) -> HRESULT {
    let mut This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p\n", This);
    FIXME!("%p\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn BrowserService_GetPidl(
    iface: *mut IBrowserService,
    ppidl: *mut PIDLIST_ABSOLUTE,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p\n", This, ppidl);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_SetReferrer(
    iface: *mut IBrowserService,
    pidl: PCIDLIST_ABSOLUTE,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p\n", This, pidl);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_GetBrowserIndex(iface: *mut IBrowserService) -> DWORD {
    let mut This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p\n", This);
    return (E_NOTIMPL) as DWORD;
}

unsafe extern "system" fn BrowserService_GetBrowserByIndex(
    iface: *mut IBrowserService,
    dwID: DWORD,
    ppunk: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %lx %p\n", This, dwID, ppunk);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_GetHistoryObject(
    iface: *mut IBrowserService,
    ppole: *mut *mut IOleObject,
    pstm: *mut *mut IStream,
    ppbc: *mut *mut IBindCtx,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p %p %p\n", This, ppole, pstm, ppbc);
    return E_NOTIMPL;
}
unsafe extern "system" fn BrowserService_SetHistoryObject(
    iface: *mut IBrowserService,
    pole: *mut IOleObject,
    fIsLocalAnchor: BOOL,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p %d\n", This, pole, fIsLocalAnchor);
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_CacheOLEServer(
    iface: *mut IBrowserService,
    pole: *mut IOleObject,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p\n", This, pole);
    E_NOTIMPL
}
unsafe extern "system" fn BrowserService_GetSetCodePage(
    iface: *mut IBrowserService,
    pvarIn: *mut VARIANT,
    pvarOut: *mut VARIANT,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %s %p\n", This, debugstr_variant(pvarIn), pvarOut);
    E_NOTIMPL
}
unsafe extern "system" fn BrowserService_OnHttpEquiv(
    iface: *mut IBrowserService,
    psv: *mut IShellView,
    fDone: BOOL,
    pvarargIn: *mut VARIANT,
    pvarargOut: *mut VARIANT,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!(
        "%p %p %d %s %p\n",
        This,
        psv,
        fDone,
        debugstr_variant(pvarargIn),
        pvarargOut
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn BrowserService_GetPalette(
    iface: *mut IBrowserService,
    hpal: *mut HPALETTE,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %p\n", This, hpal);
    E_NOTIMPL
}

unsafe extern "system" fn BrowserService_RegisterWindow(
    iface: *mut IBrowserService,
    fForceRegister: BOOL,
    swc: i32,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IBrowserService(iface);
    FIXME!("%p %d %d\n", This, fForceRegister, swc);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IDocObjectService(
    iface: *mut IDocObjectService,
) -> *mut ShellBrowser {
    return CONTAINING_RECORD!(iface, ShellBrowser, IDocObjectService_iface);
}

unsafe extern "system" fn DocObjectService_QueryInterface(
    iface: *mut IDocObjectService,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    return IShellBrowser_QueryInterface(&raw mut (*This).IShellBrowser_iface, riid, ppvObject);
}

unsafe extern "system" fn DocObjectService_AddRef(iface: *mut IDocObjectService) -> ULONG {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    return IShellBrowser_AddRef(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));
}

unsafe extern "system" fn DocObjectService_Release(iface: *mut IDocObjectService) -> ULONG {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    return IShellBrowser_Release(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));
}
unsafe extern "system" fn DocObjectService_FireBeforeNavigate2(
    iface: *mut IDocObjectService,
    pDispatch: *mut IDispatch,
    lpszUrl: LPCWSTR,
    dwFlags: DWORD,
    lpszFrameName: LPCWSTR,
    pPostData: *mut BYTE,
    cbPostData: DWORD,
    lpszHeaders: LPCWSTR,
    fPlayNavSound: BOOL,
    pfCancel: *mut BOOL,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    let mut var_url: VARIANT = core::mem::zeroed();
    let mut var_flags: VARIANT = core::mem::zeroed();
    let mut var_frame_name: VARIANT = core::mem::zeroed();
    let mut var_post_data: VARIANT = core::mem::zeroed();
    let mut var_post_data2: VARIANT = core::mem::zeroed();
    let mut var_headers: VARIANT = core::mem::zeroed();
    let mut params: [VARIANTARG; 7] = core::mem::zeroed();
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: params.as_mut_ptr(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 7,
        cNamedArgs: 0,
    };
    let mut cancel: VARIANT_BOOL = VARIANT_FALSE;
    let mut post_data: *mut SAFEARRAY;
    let mut file_path: [WCHAR; (MAX_PATH) as _] = core::mem::zeroed();
    let mut file_path_len: DWORD = ARRAY_SIZE!(file_path);

    if cbPostData != 0 {
        post_data = SafeArrayCreateVector((VT_UI1 as u16), 0, cbPostData);
        if post_data.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            (*post_data).pvData,
            pPostData as *const _,
            cbPostData as usize,
        );
    } else {
        post_data = core::ptr::null_mut();
    }

    V_VT!(params.as_mut_ptr()) = (VT_BOOL | (VT_BYREF as u16)) as _;
    V_BOOLREF!(params.as_mut_ptr()) = &mut cancel;

    V_VT!(params.as_mut_ptr().add(1)) = (VT_BYREF | (VT_VARIANT as i32)) as _;
    V_VARIANTREF!(params.as_mut_ptr().add(1)) = &mut var_headers;
    V_VT!(&mut var_headers) = VT_BSTR as _;
    V_BSTR!(&mut var_headers) = if !lpszHeaders.is_null() {
        SysAllocString(lpszHeaders)
    } else {
        core::ptr::null_mut()
    };

    V_VT!(params.as_mut_ptr().add(2)) = (VT_BYREF | (VT_VARIANT as i32)) as _;
    V_VARIANTREF!(params.as_mut_ptr().add(2)) = &mut var_post_data2;
    V_VT!(&mut var_post_data2) = (VT_BYREF | (VT_VARIANT as i32)) as _;
    V_VARIANTREF!(&mut var_post_data2) = &mut var_post_data;

    if !post_data.is_null() {
        V_VT!(&mut var_post_data) = (VT_UI1 | (VT_ARRAY as i32)) as _;
        V_ARRAY!(&mut var_post_data) = post_data;
    } else {
        V_VT!(&mut var_post_data) = VT_EMPTY as _;
    }

    V_VT!(params.as_mut_ptr().add(3)) = (VT_BYREF | (VT_VARIANT as i32)) as _;
    V_VARIANTREF!(params.as_mut_ptr().add(3)) = &mut var_frame_name;
    V_VT!(&mut var_frame_name) = VT_BSTR as _;
    V_BSTR!(&mut var_frame_name) = if !lpszFrameName.is_null() {
        SysAllocString(lpszFrameName)
    } else {
        core::ptr::null_mut()
    };

    V_VT!(params.as_mut_ptr().add(4)) = (VT_BYREF | (VT_VARIANT as i32)) as _;
    V_VARIANTREF!(params.as_mut_ptr().add(4)) = &mut var_flags;
    V_VT!(&mut var_flags) = VT_I4 as _;
    V_I4!(&mut var_flags) = 0;

    V_VT!(params.as_mut_ptr().add(5)) = (VT_BYREF | (VT_VARIANT as i32)) as _;
    V_VARIANTREF!(params.as_mut_ptr().add(5)) = &mut var_url;
    V_VT!(&mut var_url) = VT_BSTR as _;
    if PathCreateFromUrlW(lpszUrl, file_path.as_mut_ptr(), &mut file_path_len, 0) == S_OK {
        V_BSTR!(&mut var_url) = SysAllocString(file_path.as_mut_ptr());
    } else {
        V_BSTR!(&mut var_url) = SysAllocString(lpszUrl);
    }

    V_VT!(params.as_mut_ptr().add(6)) = (VT_DISPATCH) as _;
    V_DISPATCH!(params.as_mut_ptr().add(6)) = (*(*This).doc_host).wb as *mut IDispatch;

    /* Keep reference to This. It may be released in event handler. */
    IShellBrowser_AddRef(&mut (*This).IShellBrowser_iface);

    call_sink(
        (*(*This).doc_host).cps.wbe2,
        (DISPID_BEFORENAVIGATE2) as DISPID,
        &mut dp,
    );

    IShellBrowser_Release(&mut (*This).IShellBrowser_iface);

    SysFreeString(V_BSTR!(&mut var_url));
    SysFreeString(V_BSTR!(&mut var_headers));
    SysFreeString(V_BSTR!(&mut var_frame_name));
    SafeArrayDestroy(post_data);

    *pfCancel = (cancel != 0) as BOOL;
    return S_OK;
}

unsafe extern "system" fn DocObjectService_FireNavigateComplete2(
    iface: *mut IDocObjectService,
    pHTMLWindow2: *mut IHTMLWindow2,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    TRACE!("%p %p %lx\n", This, pHTMLWindow2, dwFlags);
    let doc_host: *mut DocHost = (*This).doc_host;
    let mut priv_window: *mut IHTMLPrivateWindow = core::ptr::null_mut();
    let mut orig_url: *const WCHAR = core::ptr::null();
    let mut params: [VARIANTARG; 2] = core::mem::zeroed();
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: params.as_mut_ptr(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 2,
        cNamedArgs: 0,
    };
    let mut url_var: VARIANT = core::mem::zeroed();
    let mut url: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    update_navigation_commands((*This).doc_host);

    if (*doc_host).travellog.loading_pos != -1 {
        WARN!("histupdate not notified\n");
        (*doc_host).travellog.position = ((*doc_host).travellog.loading_pos) as u32;
        (*doc_host).travellog.loading_pos = -1;
    }

    hres = IHTMLWindow2_QueryInterface(
        pHTMLWindow2,
        &IID_IHTMLPrivateWindow,
        &mut priv_window as *mut *mut IHTMLPrivateWindow as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    hres = IHTMLPrivateWindow_GetAddressBarUrl(priv_window, &mut url);
    IHTMLPrivateWindow_Release(priv_window);
    if hres < 0 {
        return hres;
    }

    set_dochost_url((*This).doc_host, url);

    orig_url = error_url_frag(url);
    if !orig_url.is_null() {
        let tmp: BSTR = SysAllocString(orig_url);
        SysFreeString(url);
        url = tmp;
    }

    V_VT!(&raw mut params[0]) = (VT_BYREF | (VT_VARIANT as i32)) as VARTYPE;
    V_VARIANTREF!(&raw mut params[0]) = &mut url_var;

    V_VT!(&raw mut params[1]) = VT_DISPATCH as VARTYPE;
    V_DISPATCH!(&raw mut params[1]) = (*doc_host).wb as *mut IDispatch;

    V_VT!(&raw mut url_var) = VT_BSTR as VARTYPE;
    V_BSTR!(&raw mut url_var) = url;

    /* Keep reference to This. It may be released in event handler. */
    IShellBrowser_AddRef(&mut (*This).IShellBrowser_iface);

    call_sink(
        (*(*This).doc_host).cps.wbe2,
        (DISPID_NAVIGATECOMPLETE2) as DISPID,
        &mut dp,
    );

    SysFreeString(url);

    IShellBrowser_Release(&mut (*This).IShellBrowser_iface);
    S_OK
}

unsafe extern "system" fn DocObjectService_FireDownloadBegin(
    iface: *mut IDocObjectService,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    FIXME!("%p\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DocObjectService_FireDownloadComplete(
    iface: *mut IDocObjectService,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    FIXME!("%p\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn DocObjectService_FireDocumentComplete(
    iface: *mut IDocObjectService,
    pHTMLWindow: *mut IHTMLWindow2,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    TRACE!("%p %p %lx\n", This, pHTMLWindow, dwFlags);
    let mut priv_window: *mut IHTMLPrivateWindow = core::ptr::null_mut();
    let mut orig_url: *const WCHAR = core::ptr::null();
    let mut params: [VARIANTARG; 2] = core::mem::zeroed();
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: params.as_mut_ptr(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 2,
        cNamedArgs: 0,
    };
    let mut url_var: VARIANT = core::mem::zeroed();
    let mut url: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IHTMLWindow2_QueryInterface(
        pHTMLWindow,
        &IID_IHTMLPrivateWindow,
        &mut priv_window as *mut _ as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return hres;
    }

    hres = IHTMLPrivateWindow_GetAddressBarUrl(priv_window, &mut url);
    IHTMLPrivateWindow_Release(priv_window);
    if hres < 0 {
        return hres;
    }

    orig_url = error_url_frag(url);
    if !orig_url.is_null() {
        let tmp: BSTR = SysAllocString(orig_url);
        SysFreeString(url);
        url = tmp;
    }

    V_VT!(params.as_mut_ptr()) = (VT_BYREF | (VT_VARIANT as i32)) as VARTYPE;
    V_VARIANTREF!(params.as_mut_ptr()) = &mut url_var;

    V_VT!(params.as_mut_ptr().add(1)) = VT_DISPATCH as VARTYPE;
    V_DISPATCH!(params.as_mut_ptr().add(1)) = (*(*This).doc_host).wb as *mut IDispatch;

    V_VT!(&mut url_var) = VT_BSTR as VARTYPE;
    V_BSTR!(&mut url_var) = url;

    /* Keep reference to This. It may be released in event handler. */
    IShellBrowser_AddRef(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));

    call_sink(
        (*(*This).doc_host).cps.wbe2,
        (DISPID_DOCUMENTCOMPLETE) as DISPID,
        &mut dp,
    );

    SysFreeString(url);

    IShellBrowser_Release(core::ptr::addr_of_mut!((*This).IShellBrowser_iface));
    return S_OK;
}

unsafe extern "system" fn DocObjectService_UpdateDesktopComponent(
    iface: *mut IDocObjectService,
    pHTMLWindow: *mut IHTMLWindow2,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    FIXME!("%p %p\n", This, pHTMLWindow);
    E_NOTIMPL
}

unsafe extern "system" fn DocObjectService_GetPendingUrl(
    iface: *mut IDocObjectService,
    pbstrPendingUrl: *mut BSTR,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    FIXME!("%p %p\n", This, pbstrPendingUrl);
    E_NOTIMPL
}
unsafe extern "system" fn DocObjectService_ActiveElementChanged(
    iface: *mut IDocObjectService,
    pHTMLElement: *mut IHTMLElement,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    FIXME!("%p %p\n", This, pHTMLElement);
    return E_NOTIMPL;
}
unsafe extern "system" fn DocObjectService_GetUrlSearchComponent(
    iface: *mut IDocObjectService,
    pbstrSearch: *mut BSTR,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    FIXME!("%p %p\n", This, pbstrSearch);
    return E_NOTIMPL;
}

unsafe extern "system" fn DocObjectService_IsErrorUrl(
    iface: *mut IDocObjectService,
    lpszUrl: LPCWSTR,
    pfIsError: *mut BOOL,
) -> HRESULT {
    let This: *mut ShellBrowser = impl_from_IDocObjectService(iface);
    TRACE!("(%p)->(%s %p)\n", This, debugstr_w(lpszUrl), pfIsError);

    *pfIsError = !error_url_frag(lpszUrl).is_null() as BOOL;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_browser_service(
    doc_host: *mut DocHost,
    ret: *mut *mut ShellBrowser,
) -> HRESULT {
    let mut sb: *mut ShellBrowser =
        malloc(core::mem::size_of::<ShellBrowser>()) as *mut ShellBrowser;
    if sb.is_null() {
        return E_OUTOFMEMORY;
    }

    (*sb).IShellBrowser_iface.lpVtbl = core::ptr::addr_of!(ShellBrowserVtbl);
    (*sb).IBrowserService_iface.lpVtbl = core::ptr::addr_of!(BrowserServiceVtbl);
    (*sb).IDocObjectService_iface.lpVtbl = core::ptr::addr_of!(DocObjectServiceVtbl);

    (*sb).ref_ = 1;
    (*sb).doc_host = doc_host;

    *ret = sb;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn detach_browser_service(sb: *mut ShellBrowser) {
    (*sb).doc_host = core::ptr::null_mut();
    IShellBrowser_Release(core::ptr::addr_of_mut!((*sb).IShellBrowser_iface));
}
unsafe extern "C" fn impl_from_INewWindowManager(
    iface: *mut INewWindowManager,
) -> *mut NewWindowManager {
    CONTAINING_RECORD!(iface, NewWindowManager, INewWindowManager_iface)
}
unsafe extern "system" fn NewWindowManager_QueryInterface(
    iface: *mut INewWindowManager,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut NewWindowManager = impl_from_INewWindowManager(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) != false {
        *ppv = &raw mut (*This).INewWindowManager_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_INewWindowManager, riid) != false {
        *ppv = &raw mut (*This).INewWindowManager_iface as *mut ::core::ffi::c_void;
    } else {
        WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn NewWindowManager_AddRef(iface: *mut INewWindowManager) -> ULONG {
    let This: *mut NewWindowManager = impl_from_INewWindowManager(iface);
    TRACE!("(%p)\n", This);

    return IOleClientSite_AddRef(&raw mut (*(*This).doc_host).IOleClientSite_iface);
}

unsafe extern "system" fn NewWindowManager_Release(iface: *mut INewWindowManager) -> ULONG {
    let This: *mut NewWindowManager = impl_from_INewWindowManager(iface);
    TRACE!("(%p)\n", This);

    return IOleClientSite_Release(core::ptr::addr_of_mut!(
        (*(*This).doc_host).IOleClientSite_iface
    ));
}

unsafe extern "system" fn NewWindowManager_EvaluateNewWindow(
    iface: *mut INewWindowManager,
    pszUrl: LPCWSTR,
    pszName: LPCWSTR,
    pszUrlContext: LPCWSTR,
    pszFeatures: LPCWSTR,
    fReplace: BOOL,
    dwFlags: DWORD,
    dwUserActionTime: DWORD,
) -> HRESULT {
    let This: *mut NewWindowManager = impl_from_INewWindowManager(iface);
    FIXME!(
        "(%p)->(%s %s %s %s %x %lx %ld)\n",
        This,
        debugstr_w(pszUrl),
        debugstr_w(pszName),
        debugstr_w(pszUrlContext),
        debugstr_w(pszFeatures),
        fReplace,
        dwFlags,
        dwUserActionTime
    );
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn NewWindowManager_Init(doc_host: *mut DocHost) {
    (*doc_host).nwm.INewWindowManager_iface.lpVtbl = core::ptr::addr_of!(NewWindowManagerVtbl);
    (*doc_host).nwm.doc_host = doc_host;
}

// COM vtable tables — generated from shellbrowser.c by vtbl_gen.py
/// shellbrowser.c:258 `static const IShellBrowserVtbl ShellBrowserVtbl`  (slot order: rust:types_amd64.rs)
pub static ShellBrowserVtbl: IShellBrowserVtbl = IShellBrowserVtbl {
    QueryInterface: Some(ShellBrowser_QueryInterface),
    AddRef: Some(ShellBrowser_AddRef),
    Release: Some(ShellBrowser_Release),
    GetWindow: Some(ShellBrowser_GetWindow),
    ContextSensitiveHelp: Some(ShellBrowser_ContextSensitiveHelp),
    InsertMenusSB: Some(ShellBrowser_InsertMenusSB),
    SetMenuSB: Some(ShellBrowser_SetMenuSB),
    RemoveMenusSB: Some(ShellBrowser_RemoveMenusSB),
    SetStatusTextSB: Some(ShellBrowser_SetStatusTextSB),
    EnableModelessSB: Some(ShellBrowser_EnableModelessSB),
    TranslateAcceleratorSB: Some(ShellBrowser_TranslateAcceleratorSB),
    BrowseObject: Some(ShellBrowser_BrowseObject),
    GetViewStateStream: Some(ShellBrowser_GetViewStateStream),
    GetControlWindow: Some(ShellBrowser_GetControlWindow),
    SendControlMsg: Some(ShellBrowser_SendControlMsg),
    QueryActiveShellView: Some(ShellBrowser_QueryActiveShellView),
    OnViewWindowActive: Some(ShellBrowser_OnViewWindowActive),
    SetToolbarItems: Some(ShellBrowser_SetToolbarItems),
};

/// shellbrowser.c:596 `static const IBrowserServiceVtbl BrowserServiceVtbl`  (slot order: rust:types_amd64.rs)
pub static BrowserServiceVtbl: IBrowserServiceVtbl = IBrowserServiceVtbl {
    QueryInterface: Some(BrowserService_QueryInterface),
    AddRef: Some(BrowserService_AddRef),
    Release: Some(BrowserService_Release),
    GetParentSite: Some(BrowserService_GetParentSite),
    SetTitle: Some(BrowserService_SetTitle),
    GetTitle: Some(BrowserService_GetTitle),
    GetOleObject: Some(BrowserService_GetOleObject),
    GetTravelLog: Some(BrowserService_GetTravelLog),
    ShowControlWindow: Some(BrowserService_ShowControlWindow),
    IsControlWindowShown: Some(BrowserService_IsControlWindowShown),
    IEGetDisplayName: Some(BrowserService_IEGetDisplayName),
    IEParseDisplayName: Some(BrowserService_IEParseDisplayName),
    DisplayParseError: Some(BrowserService_DisplayParseError),
    NavigateToPidl: Some(BrowserService_NavigateToPidl),
    SetNavigateState: Some(BrowserService_SetNavigateState),
    GetNavigateState: Some(BrowserService_GetNavigateState),
    NotifyRedirect: Some(BrowserService_NotifyRedirect),
    UpdateWindowList: Some(BrowserService_UpdateWindowList),
    UpdateBackForwardState: Some(BrowserService_UpdateBackForwardState),
    SetFlags: Some(BrowserService_SetFlags),
    GetFlags: Some(BrowserService_GetFlags),
    CanNavigateNow: Some(BrowserService_CanNavigateNow),
    GetPidl: Some(BrowserService_GetPidl),
    SetReferrer: Some(BrowserService_SetReferrer),
    GetBrowserIndex: Some(BrowserService_GetBrowserIndex),
    GetBrowserByIndex: Some(BrowserService_GetBrowserByIndex),
    GetHistoryObject: Some(BrowserService_GetHistoryObject),
    SetHistoryObject: Some(BrowserService_SetHistoryObject),
    CacheOLEServer: Some(BrowserService_CacheOLEServer),
    GetSetCodePage: Some(BrowserService_GetSetCodePage),
    OnHttpEquiv: Some(BrowserService_OnHttpEquiv),
    GetPalette: Some(BrowserService_GetPalette),
    RegisterWindow: Some(BrowserService_RegisterWindow),
};

/// shellbrowser.c:940 `static const IDocObjectServiceVtbl DocObjectServiceVtbl`  (slot order: rust:types_amd64.rs)
pub static DocObjectServiceVtbl: IDocObjectServiceVtbl = IDocObjectServiceVtbl {
    QueryInterface: Some(DocObjectService_QueryInterface),
    AddRef: Some(DocObjectService_AddRef),
    Release: Some(DocObjectService_Release),
    FireBeforeNavigate2: Some(DocObjectService_FireBeforeNavigate2),
    FireNavigateComplete2: Some(DocObjectService_FireNavigateComplete2),
    FireDownloadBegin: Some(DocObjectService_FireDownloadBegin),
    FireDownloadComplete: Some(DocObjectService_FireDownloadComplete),
    FireDocumentComplete: Some(DocObjectService_FireDocumentComplete),
    UpdateDesktopComponent: Some(DocObjectService_UpdateDesktopComponent),
    GetPendingUrl: Some(DocObjectService_GetPendingUrl),
    ActiveElementChanged: Some(DocObjectService_ActiveElementChanged),
    GetUrlSearchComponent: Some(DocObjectService_GetUrlSearchComponent),
    IsErrorUrl: Some(DocObjectService_IsErrorUrl),
};

/// shellbrowser.c:1034 `static const INewWindowManagerVtbl NewWindowManagerVtbl`  (slot order: rust:types_amd64.rs)
pub static NewWindowManagerVtbl: INewWindowManagerVtbl = INewWindowManagerVtbl {
    QueryInterface: Some(NewWindowManager_QueryInterface),
    AddRef: Some(NewWindowManager_AddRef),
    Release: Some(NewWindowManager_Release),
    EvaluateNewWindow: Some(NewWindowManager_EvaluateNewWindow),
};
