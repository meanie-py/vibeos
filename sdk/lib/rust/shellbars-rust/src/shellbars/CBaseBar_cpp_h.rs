use crate::prelude::*;
use core::ffi::c_void;













































#[no_mangle]
pub unsafe extern "C" fn CBaseBar_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void, vertical: BOOL) -> HRESULT {
    return ShellObjectCreatorInit!(CBaseBar, [vertical], riid, ppv);
}

impl CBaseBar {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        {
            (*this_).fClientWindow = core::ptr::null_mut();
            (*this_).fVertical = true;
            (*this_).fVisible = false;
            (*this_).fNeededSize = 200;
            (*this_).fTracking = false;
        }
    }
    pub unsafe fn Initialize(&mut self, vert: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).fVertical = (vert == (TRUE as BOOL));
        return S_OK;
    }
    pub unsafe fn ReserveBorderSpace(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut dockingWindowSite: CComPtr<IDockingWindowSite> = CComPtr::new();
        let mut availableBorderSpace: RECT = core::mem::zeroed();
        let mut neededBorderSpace: RECT = core::mem::zeroed();
        let mut hResult: HRESULT = 0;

        hResult = (*(*this_).fSite.Get()).QueryInterface(
            &IID_IDockingWindowSite,
            dockingWindowSite.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*dockingWindowSite.Get()).GetBorderDW(
            core::ptr::addr_of_mut!((*this_).__base6) as *mut IDeskBar as *mut IUnknown,
            &mut availableBorderSpace,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        memset(
            core::ptr::addr_of_mut!(neededBorderSpace) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<RECT>(),
        );
        if (*this_).fVisible {
            if (*this_).fVertical {
                neededBorderSpace.left = (*this_).fNeededSize + GetSystemMetrics((SM_CXFRAME as i32));
            } else {
                neededBorderSpace.bottom = (*this_).fNeededSize + GetSystemMetrics((SM_CXFRAME as i32));
            }
        }
        hResult = (*dockingWindowSite.Get()).SetBorderSpaceDW(
            core::ptr::addr_of_mut!((*this_).__base6) as *mut IDeskBar as *mut IUnknown,
            &mut neededBorderSpace,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        return S_OK;
    }
    pub unsafe fn GetWindow(&mut self, lphwnd: *mut HWND) -> HRESULT {
        let this_: *mut Self = self;
        if lphwnd.is_null() {
            return E_POINTER;
        }
        *lphwnd = (*this_).__base0.m_hWnd;
        return S_OK;
    }
    pub unsafe fn ContextSensitiveHelp(&mut self, fEnterMode: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnFocusChangeIS(&mut self, punkObj: *mut IUnknown, fSetFocus: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        return IUnknown_OnFocusChangeIS((*this_).fSite.Get(), punkObj, fSetFocus);
    }
    pub unsafe fn QueryStatus(&mut self, pguidCmdGroup: *const GUID,
        cCmds: ULONG,
        prgCmds: *mut OLECMD,
        pCmdText: *mut OLECMDTEXT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Exec(&mut self, pguidCmdGroup: *const GUID, nCmdID: DWORD, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_Explorer)) {
            // pass through to the explorer ?
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(IID_IDeskBarClient)) {
            match nCmdID {
                0 => {
                    // hide current band
                    (*this_).ShowDW(0);

                    // Inform our site that we closed
                    let mut var: VARIANT = core::mem::zeroed(); // C++: uninitialized, then vt and punkVal set
                    V_VT!(core::ptr::addr_of_mut!(var)) = VT_UNKNOWN as VARTYPE;
                    V_UNKNOWN!(core::ptr::addr_of_mut!(var)) = core::ptr::addr_of_mut!((*this_).__base6) as *mut IDeskBar as *mut IUnknown;
                    IUnknown_Exec(
                        (*this_).fSite.Get(),
                        core::ptr::addr_of!(CGID_Explorer),
                        0x22,
                        0,
                        core::ptr::addr_of_mut!(var),
                        core::ptr::null_mut(),
                    );
                }
                2 => {
                    // switch bands
                }
                3 => {}
                _ => {}
            }
        }
        return E_NOTIMPL;
    }
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut serviceProvider: CComPtr<IServiceProvider> = CComPtr::new();
        let mut hResult: HRESULT = 0;

        if (*this_).fSite.is_null() {
            return E_FAIL;
        }
        hResult = (*(*this_).fSite.Get()).QueryInterface(&IID_IServiceProvider, serviceProvider.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        // called for SID_STopLevelBrowser, IID_IBrowserService to find top level browser
        // called for SID_IWebBrowserApp, IID_IConnectionPointContainer
        // connection point called for DIID_DWebBrowserEvents2 to establish connection
        return (*serviceProvider.Get()).QueryService(guidService, riid, ppvObject);
    }
    pub unsafe fn UIActivateIO(&mut self, fActivate: BOOL, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        return IUnknown_UIActivateIO((*this_).fClient.as_ptr(), fActivate, lpMsg);
    }
    pub unsafe fn HasFocusIO(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        return IUnknown_HasFocusIO((*this_).fClient.Get());
    }
    pub unsafe fn TranslateAcceleratorIO(&mut self, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        return IUnknown_TranslateAcceleratorIO((*this_).fClient.Get() as *mut IUnknown, lpMsg);
    }
    pub unsafe fn SetClient(&mut self, punkClient: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut oleWindow: CComPtr<IOleWindow> = CComPtr::new();
        let mut ownerWindow: HWND = core::mem::zeroed();
        let mut hResult: HRESULT;

        /* Clean up old client */
        (*this_).fClient = CComPtr::null();

        if !punkClient.is_null() {
            hResult = (*punkClient).QueryInterface(&IID_IUnknown, (*this_).fClient.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            hResult = (*(*this_).fSite.Get()).QueryInterface(&IID_IOleWindow, oleWindow.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            hResult = (*oleWindow.Get()).GetWindow(core::ptr::addr_of_mut!(ownerWindow));
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            (*this_).Create(ownerWindow, core::ptr::null_mut(), core::ptr::null_mut(), // _U_RECT(0): no rect
                WS_VISIBLE | WS_CHILDWINDOW | WS_CLIPSIBLINGS | WS_CLIPCHILDREN, WS_EX_TOOLWINDOW, 0);
            (*this_).ReserveBorderSpace();
        } else {
            (*this_).__base0.DestroyWindow();
        }
        return S_OK;
    }
    pub unsafe fn GetClient(&mut self, ppunkClient: *mut *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        if ppunkClient.is_null() {
            return E_POINTER;
        }
        *ppunkClient = (*this_).fClient.Get();
        if !(*this_).fClient.is_null() {
            (*(*this_).fClient.Get()).AddRef();
        }
        return S_OK;
    }
    pub unsafe fn OnPosRectChangeDB(&mut self, prc: LPRECT) -> HRESULT {
        let this_: *mut Self = self;
        if prc.is_null() {
            return E_POINTER;
        }
        if (*this_).fVertical {
            (*this_).fNeededSize = (*prc).right - (*prc).left;
        } else {
            (*this_).fNeededSize = (*prc).bottom - (*prc).top;
        }
        (*this_).ReserveBorderSpace();
        return S_OK;
    }
    pub unsafe fn ShowDW(&mut self, fShow: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).fVisible = if fShow != 0 { true } else { false };
        (*this_).__base0.ShowWindow(fShow);
        (*this_).ReserveBorderSpace();
        S_OK
    }
    pub unsafe fn CloseDW(&mut self, dwReserved: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).ShowDW(0);
        // Detach from our client
        (*this_).SetClient(core::ptr::null_mut());
        // Destroy our site
        (*this_).SetSite(core::ptr::null_mut());
        return S_OK;
    }
    pub unsafe fn ResizeBorderDW(&mut self, prcBorder: LPCRECT, punkToolbarSite: *mut IUnknown, fReserved: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).ReserveBorderSpace();
        return S_OK;
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).fSite.assign(pUnkSite);
        return S_OK;
    }
    pub unsafe fn GetSite(&mut self, riid: &IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvSite.is_null() {
            return E_POINTER;
        }
        *ppvSite = (*this_).fSite.Get() as *mut core::ffi::c_void;
        if !(*this_).fSite.is_null() {
            (*(*this_).fSite.Get()).AddRef();
        }
        return S_OK;
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        if pClassID.is_null() {
            return E_POINTER;
        }
        // TODO: what class to return here?
        return E_NOTIMPL;
    }
    pub unsafe fn IsDirty(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Load__0(&mut self, pStm: *mut IStream,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Save__0(&mut self, pStm: *mut IStream,
        fClearDirty: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetSizeMax(&mut self, pcbSize: *mut ULARGE_INTEGER) -> HRESULT {
        let this_: *mut Self = self;
        if pcbSize.is_null() {
            return E_POINTER;
        }
        return E_NOTIMPL;
    }
    pub unsafe fn InitNew(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Load__1(&mut self, pPropBag: *mut IPropertyBag,
        pErrorLog: *mut IErrorLog,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Save__1(&mut self, pPropBag: *mut IPropertyBag,
        fClearDirty: BOOL,
        fSaveAllProperties: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnSize(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut dwWidth: DWORD;
        let mut dwHeight: DWORD;
        let mut pClient: CComPtr<IOleWindow> = CComPtr::new();
        let mut clientHwnd: HWND = core::ptr::null_mut();
        let mut hr: HRESULT;

        if (*this_).fVisible {
            dwWidth = (LOWORD!(lParam)) as u32;
            dwHeight = (HIWORD!(lParam)) as u32;

            // substract resizing grips to child's window size
            if (*this_).fVertical {
                dwWidth -= (GetSystemMetrics((SM_CXFRAME as i32)) as DWORD);
            } else {
                dwHeight -= (GetSystemMetrics((SM_CXFRAME as i32)) as DWORD);
            }
            hr = (*(*this_).fClient.Get()).QueryInterface(&IID_IOleWindow, pClient.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hr) {
                return 0;
            }
            hr = (*pClient.Get()).GetWindow(core::ptr::addr_of_mut!(clientHwnd));
            if FAILED_UNEXPECTEDLY!(hr) {
                return 0;
            }
            SetWindowPos(clientHwnd, core::ptr::null_mut(), 0, if (*this_).fVertical { 0 } else { GetSystemMetrics((SM_CXFRAME as i32)) }, dwWidth as i32, dwHeight as i32, 0); // uFlags: the C++ passes NULL
            *bHandled = (TRUE as i32);
        }
        return 0;
    }
    pub unsafe fn OnSetCursor(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if (lParam as i16) != (HTCLIENT as i16) || (wParam as HWND) != (*this_).__base0.m_hWnd {
            *bHandled = (FALSE as i32);
            return 0;
        }
        if (*this_).fVertical {
            SetCursor(LoadCursor(core::ptr::null_mut(), IDC_SIZEWE));
        } else {
            SetCursor(LoadCursor(core::ptr::null_mut(), IDC_SIZENS));
        }
        return 1;
    }
    pub unsafe fn OnNotify(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut winEventHandler: CComPtr<IWinEventHandler> = CComPtr::new();
        let mut result: LRESULT;
        let mut hResult: HRESULT;

        result = 0;
        if !(*this_).fClient.is_null() {
            hResult = (*(*this_).fClient.Get()).QueryInterface(&IID_IWinEventHandler, winEventHandler.GetAddressOf() as *mut *mut core::ffi::c_void);
            if ((hResult) >= 0) && !winEventHandler.is_null() {
                hResult = (*winEventHandler.Get()).OnWinEvent(core::ptr::null_mut(), uMsg, wParam, lParam, core::ptr::addr_of_mut!(result));
            }
        }
        return result;
    }
    pub unsafe fn OnLButtonDown(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).__base0.SetCapture();
        (*this_).fTracking = true;
        (*this_).fLastLocation.x = LOWORD!(lParam) as i16 as i32;
        (*this_).fLastLocation.y = HIWORD!(lParam) as i16 as i32;
        return 0;
    }
    pub unsafe fn OnLButtonUp(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        ReleaseCapture();
        (*this_).fTracking = false;
        return 0;
    }
    pub unsafe fn OnMouseMove(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut newLocation: POINT = core::mem::zeroed();
        let mut delta: i32;

        if (*this_).fTracking {
            newLocation.x = (LOWORD!(lParam) as i16) as i32;
            newLocation.y = (HIWORD!(lParam) as i16) as i32;
            if (*this_).fVertical {
                delta = newLocation.x - (*this_).fLastLocation.x;
            } else {
                delta = (*this_).fLastLocation.y - newLocation.y;
            }
            if (*this_).fNeededSize + delta < 0 {
                return 0;
            }
            (*this_).fNeededSize += delta;
            (*this_).fLastLocation = newLocation;
            (*this_).ReserveBorderSpace();
        }
        return 0;
    }
    pub unsafe fn OnCancelMode(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).fTracking = false;
        return 0;
    }
    pub unsafe fn OnCaptureChanged(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).fTracking = false;
        return 0;
    }
}
