use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const gMediumImageSize: i32 = 26;
pub const gLargeImageSize: i32 = 38;
pub const gTrueColorResourceBase: i32 = 240;
pub const g256ColorResourceBase: i32 = 245;














































#[no_mangle]
pub unsafe extern "C" fn FillSolidRect__0(dc: HDC, bounds: *const RECT) {
    ExtTextOut(dc, 0, 0, ETO_OPAQUE, bounds, core::ptr::null_mut(), 0, core::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "C" fn FillSolidRect__1(dc: HDC, bounds: *const RECT, clr: COLORREF) {
    unsafe {
        SetBkColor(dc, clr);
        ExtTextOut(dc, 0, 0, ETO_OPAQUE, bounds, core::ptr::null_mut(), 0, core::ptr::null_mut());
    }
}

impl CBrandBand {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        {
            (*this_).fProfferCookie = 0;
            (*this_).fCurrentFrame = 0;
            (*this_).fMaxFrameCount = 0;
            (*this_).fImageBitmap = core::ptr::null_mut();
            (*this_).fBitmapSize = 0;
            (*this_).fAdviseCookie = 0;
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        DeleteObject(((*this_).fImageBitmap).cast());
    }
    pub unsafe fn StartAnimation(&mut self) {
        let this_: *mut Self = self;
        (*this_).fCurrentFrame = 0;
        (*this_).__base0.SetTimer(5678, 30, None);
    }
    pub unsafe fn StopAnimation(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.KillTimer(5678);
        (*this_).fCurrentFrame = 0;
        (*this_).__base0.Invalidate((FALSE as i32));
    }
    pub unsafe fn SelectImage(&mut self) {
        let this_: *mut Self = self;
        let mut screenDepth: i32;
        let mut clientRect: RECT = core::mem::zeroed();
        let mut clientWidth: i32;
        let mut clientHeight: i32;
        let mut clientSize: i32;
        let mut bitmapInfo: BITMAP = core::mem::zeroed();
        let mut resourceID: i32;

        screenDepth = (SHGetCurColorRes()) as i32;
        (*this_).__base0.GetClientRect(core::ptr::addr_of_mut!(clientRect));
        clientWidth = clientRect.right - clientRect.left;
        clientHeight = clientRect.bottom - clientRect.top;
        clientSize = min!(clientWidth, clientHeight);
        if screenDepth > 8 {
            resourceID = gTrueColorResourceBase;
        } else {
            resourceID = g256ColorResourceBase;
        }
        if clientSize >= gLargeImageSize {
            resourceID += 2;
        } else if clientSize >= gMediumImageSize {
            resourceID += 1;
        }
        (*this_).fImageBitmap = LoadBitmap(
            _AtlBaseModule.GetResourceInstance(),
            MAKEINTRESOURCE!(resourceID),
        );
        GetObjectW(
            ((*this_).fImageBitmap).cast(),
            core::mem::size_of::<BITMAP>() as i32,
            core::ptr::addr_of_mut!(bitmapInfo) as *mut core::ffi::c_void,
        );
        (*this_).fBitmapSize = bitmapInfo.bmWidth;
        (*this_).fMaxFrameCount = bitmapInfo.bmHeight / (*this_).fBitmapSize;
    }
    pub unsafe fn GetBandInfo(&mut self, dwBandID: DWORD, dwViewMode: DWORD, pdbi: *mut DESKBANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        if (*pdbi).dwMask & DBIM_MINSIZE != 0 {
            (*pdbi).ptMinSize.x = 38;
            (*pdbi).ptMinSize.y = 22;
        }
        if (*pdbi).dwMask & DBIM_MAXSIZE != 0 {
            (*pdbi).ptMaxSize.x = 38;
            (*pdbi).ptMaxSize.y = 38;
        }
        if (*pdbi).dwMask & DBIM_INTEGRAL != 0 {
            (*pdbi).ptIntegral.x = 38;
            (*pdbi).ptIntegral.y = 38;
        }
        if (*pdbi).dwMask & DBIM_ACTUAL != 0 {
            (*pdbi).ptActual.x = 38;
            (*pdbi).ptActual.y = 38;
        }
        if (*pdbi).dwMask & DBIM_TITLE != 0 {
            wcscpy((*pdbi).wszTitle.as_mut_ptr(), CPP_COM_WSTR_96A296D224F2.as_ptr());
        }
        if (*pdbi).dwMask & DBIM_MODEFLAGS != 0 {
            (*pdbi).dwModeFlags = DBIMF_UNDELETEABLE;
        }
        if (*pdbi).dwMask & DBIM_BKCOLOR != 0 {
            (*pdbi).crBkgnd = 0;
        }
        return S_OK;
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut browserService: CComPtr<IBrowserService> = CComPtr::new();
        let mut oleWindow: CComPtr<IOleWindow> = CComPtr::new();
        let mut serviceProvider: CComPtr<IServiceProvider> = CComPtr::new();
        let mut profferService: CComPtr<IProfferService> = CComPtr::new();
        let mut parentWindow: HWND;
        let mut hwnd: HWND;
        let mut hResult: HRESULT;

        (*this_).fSite.Release();
        if pUnkSite.is_null() {
            hResult = AtlUnadvise((*this_).fSite.Get() as *mut IUnknown, &DIID_DWebBrowserEvents, (*this_).fAdviseCookie);
            // TODO: revoke brand band service
            return S_OK;
        }

        // get window handle of parent
        hResult = (*pUnkSite).QueryInterface(&IID_IDockingWindowSite, (*this_).fSite.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        parentWindow = core::ptr::null_mut();
        hResult = (*pUnkSite).QueryInterface(&IID_IOleWindow, oleWindow.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hResult >= 0 {
            hResult = (*oleWindow.Get()).GetWindow(core::ptr::addr_of_mut!(parentWindow));
        }
        if ((IsWindow(parentWindow)) == 0) {
            return E_FAIL;
        }

        // create worker window in parent window
        hwnd = SHCreateWorkerWindowW(
            None,
            parentWindow,
            0,
            WS_VISIBLE | WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
            core::ptr::null_mut(),
            0,
        );
        if hwnd.is_null() {
            return E_FAIL;
        }
        (*this_).SubclassWindow(hwnd);

        // take advice to watch events
        hResult = (*pUnkSite).QueryInterface(&IID_IServiceProvider, serviceProvider.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hResult >= 0 {
            hResult = (*serviceProvider.Get()).QueryService(
                &SID_SBrandBand,
                &IID_IProfferService,
                profferService.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if hResult >= 0 {
                hResult = (*profferService.Get()).ProfferService(
                    &SID_SBrandBand,
                    core::ptr::addr_of_mut!((*this_).__base8) as *mut IServiceProvider,
                    core::ptr::addr_of_mut!((*this_).fProfferCookie),
                );
            }
            hResult = (*serviceProvider.Get()).QueryService(
                &IID_IShellBrowser,
                &IID_IBrowserService,
                browserService.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if hResult >= 0 {
                hResult = AtlAdvise(
                    browserService.Get() as *mut IUnknown,
                    core::ptr::addr_of_mut!((*this_).__base10) as *mut IUnknown,
                    &DIID_DWebBrowserEvents,
                    core::ptr::addr_of_mut!((*this_).fAdviseCookie),
                );
            }
        }

        // ignore any hResult errors up to here - they are nonfatal
        hResult = S_OK;
        (*this_).SelectImage();
        return hResult;
    }
    pub unsafe fn GetSite(&mut self, riid: &IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvSite.is_null() {
            return E_POINTER;
        }
        if (*this_).fSite.is_null() {
            *ppvSite = core::ptr::null_mut();
            return E_FAIL;
        }
        return (*(*this_).fSite.Get()).QueryInterface(riid, ppvSite);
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
    pub unsafe fn CloseDW(&mut self, dwReserved: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).ShowDW((FALSE) as BOOL);

        if (*this_).__base0.IsWindow() != 0 {
            (*this_).__base0.DestroyWindow();
        }

        (*this_).__base0.m_hWnd = core::ptr::null_mut();

        return S_OK;
    }
    pub unsafe fn ResizeBorderDW(&mut self, prcBorder: *const RECT,
        punkToolbarSite: *mut IUnknown,
        fReserved: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn ShowDW(&mut self, fShow: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        if !(*this_).__base0.m_hWnd.is_null() {
            if fShow != 0 {
                (*this_).__base0.ShowWindow((SW_SHOW as i32));
            } else {
                (*this_).__base0.ShowWindow((SW_HIDE as i32));
            }
        }
        return S_OK;
    }
    pub unsafe fn HasFocusIO(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        if GetFocus() == (*this_).__base0.m_hWnd {
            return S_OK;
        }
        return S_FALSE;
    }
    pub unsafe fn TranslateAcceleratorIO(&mut self, lpMsg: LPMSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn UIActivateIO(&mut self, fActivate: BOOL,
        lpMsg: LPMSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        if pClassID.is_null() {
            return E_POINTER;
        }
        *pClassID = CLSID_BrandBand;
        return S_OK;
    }
    pub unsafe fn IsDirty(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        S_FALSE
    }
    pub unsafe fn Load(&mut self, pStm: *mut IStream,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Save(&mut self, pStm: *mut IStream,
        fClearDirty: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetSizeMax(&mut self, pcbSize: *mut ULARGE_INTEGER,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnWinEvent(&mut self, hWnd: HWND,
        uMsg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
        theResult: *mut LRESULT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn IsWindowOwner(&mut self, hWnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        if hWnd == (*this_).__base0.m_hWnd {
            return S_OK;
        }
        return S_FALSE;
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
        if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_PrivCITCommands)) != false {
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_BrandCmdGroup)) != false {
            match nCmdID {
                BBID_STARTANIMATION => {
                    (*this_).StartAnimation();
                    return S_OK;
                }
                BBID_STOPANIMATION => {
                    (*this_).StopAnimation();
                    return S_OK;
                }
                _ => {}
            }
        }
        return E_FAIL;
    }
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut serviceProvider: CComPtr<IServiceProvider> = CComPtr::new();
        let mut hResult: HRESULT;

        if IsEqualIID!(guidService, &SID_SBrandBand) != false {
            return (*this_).QueryInterface(riid, ppvObject);
        }
        hResult = (*(*this_).fSite.Get()).QueryInterface(&IID_IServiceProvider, serviceProvider.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        return (*serviceProvider.Get()).QueryService(guidService, riid, ppvObject);
    }
    pub unsafe fn GetTypeInfoCount(&mut self, pctinfo: *mut UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetTypeInfo(&mut self, iTInfo: UINT,
        lcid: LCID,
        ppTInfo: *mut *mut ITypeInfo,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetIDsOfNames(&mut self, riid: &IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
        let this_: *mut Self = self;
        return E_NOTIMPL;
    }
    pub unsafe fn Invoke(&mut self, dispIdMember: DISPID, riid: &IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        if pDispParams.is_null() {
            return E_INVALIDARG;
        }
        match (dispIdMember) as u32 {
            DISPID_DOWNLOADCOMPLETE => {
                (*this_).StopAnimation();
            }
            DISPID_DOWNLOADBEGIN => {
                (*this_).StartAnimation();
            }
            _ => {}
        }
        return E_INVALIDARG;
    }
    pub unsafe fn OnSize(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).__base0.Invalidate((FALSE as i32));
        return 0;
    }
    pub unsafe fn OnEraseBkgnd(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        return 1;
    }
    pub unsafe fn OnPaint(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut paintInfo: PAINTSTRUCT = core::mem::zeroed();
        let mut dc: HDC = core::mem::zeroed();
        let mut destinationPoint: POINT = core::mem::zeroed();
        let mut sourceDC: HDC = core::mem::zeroed();
        let mut oldBitmap: HBITMAP = core::mem::zeroed();
        let mut clientRect: RECT = core::mem::zeroed();
        let mut tempRect: RECT = core::mem::zeroed();

        dc = (*this_).__base0.BeginPaint(core::ptr::addr_of_mut!(paintInfo));
        (*this_).__base0.GetClientRect(core::ptr::addr_of_mut!(clientRect));

        destinationPoint.x = (clientRect.right - clientRect.left - (*this_).fBitmapSize) / 2;
        destinationPoint.y = (clientRect.bottom - clientRect.top - (*this_).fBitmapSize) / 2;

        SetBkColor(dc, RGB!(255, 255, 255));

        tempRect.left = 0;
        tempRect.top = 0;
        tempRect.right = clientRect.right;
        tempRect.bottom = destinationPoint.y;
        FillSolidRect__1(dc, core::ptr::addr_of!(tempRect), RGB!(255, 255, 255));

        tempRect.left = 0;
        tempRect.top = destinationPoint.y + (*this_).fBitmapSize;
        tempRect.right = clientRect.right;
        tempRect.bottom = clientRect.bottom;
        FillSolidRect__1(dc, (core::ptr::addr_of!(paintInfo.rcPaint)).cast(), RGB!(255, 255, 255));

        tempRect.left = 0;
        tempRect.top = destinationPoint.y;
        tempRect.right = destinationPoint.x;
        tempRect.bottom = destinationPoint.y + (*this_).fBitmapSize;
        FillSolidRect__1(dc, (core::ptr::addr_of!(paintInfo.rcPaint)).cast(), RGB!(255, 255, 255));

        tempRect.left = destinationPoint.x + (*this_).fBitmapSize;
        tempRect.top = destinationPoint.y;
        tempRect.right = clientRect.right;
        tempRect.bottom = destinationPoint.y + (*this_).fBitmapSize;
        FillSolidRect__1(dc, (core::ptr::addr_of!(paintInfo.rcPaint)).cast(), RGB!(255, 255, 255));

        sourceDC = CreateCompatibleDC(dc);
        oldBitmap = SelectObject(sourceDC, ((*this_).fImageBitmap).cast()) as HBITMAP;

        BitBlt(dc, destinationPoint.x, destinationPoint.y, (*this_).fBitmapSize, (*this_).fBitmapSize, sourceDC, 0, (*this_).fCurrentFrame * (*this_).fBitmapSize, SRCCOPY);

        SelectObject(sourceDC, (oldBitmap).cast());
        DeleteDC(sourceDC);

        (*this_).__base0.EndPaint(core::ptr::addr_of_mut!(paintInfo));
        return 0;
    }
    pub unsafe fn OnTimer(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).fCurrentFrame += 1;
        if (*this_).fCurrentFrame >= (*this_).fMaxFrameCount {
            (*this_).fCurrentFrame = 0;
        }
        (*this_).__base0.Invalidate((FALSE as i32));
        return 0;
    }
}
