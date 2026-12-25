use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_079544FA595D: [WCHAR; 42] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x004D, 0x0061, 0x0069, 0x006E, 0x0000];
pub static CPP_COM_WSTR_33C687909968: [WCHAR; 13] = [0x0053, 0x0068, 0x006F, 0x0077, 0x0047, 0x006F, 0x0042, 0x0075, 0x0074, 0x0074, 0x006F, 0x006E, 0x0000];
pub static CPP_COM_WSTR_6D1618CC9381: [WCHAR; 4] = [0x0079, 0x0065, 0x0073, 0x0000];
pub static CPP_COM_WSTR_833AD7EF6992: [WCHAR; 3] = [0x006E, 0x006F, 0x0000];

use core::ffi::c_void;











































unsafe extern "C" fn GetAccessKeyFromText(mut chAccess: WCHAR, pszText: LPCWSTR) -> WCHAR {
    let mut pch: *const WCHAR = pszText;
    'scan: loop {
        if *pch == UNICODE_NULL {
            break 'scan;
        }
        'body: {
            if *pch == 0x0026u16 && *pch.add(1 as usize) == 0x0026u16 {
                /* Skip the first '&', the second is skipped by the for-loop */
                pch = pch.add(1);
                break 'body;
            }
            if *pch == 0x0026u16 {
                pch = pch.add(1);
                chAccess = *pch;
                break 'scan;
            }
        }
        pch = pch.add(1);
    }

    CharUpperBuffW(core::ptr::addr_of_mut!(chAccess), 1);
    chAccess
}

unsafe extern "C" fn GetAddressBarAccessKey(mut chAccess: WCHAR) -> WCHAR {
    static mut s_chCache: WCHAR = 0;
    static mut s_ThreadLocale: LANGID = 0;
    if s_chCache != 0 && s_ThreadLocale as u32 == GetThreadLocale() {
        return s_chCache;
    }

    let mut szText = [0 as WCHAR; 80];
    if LoadStringW(
        _AtlBaseModule.GetResourceInstance(),
        IDS_ADDRESSBANDLABEL,
        szText.as_mut_ptr(),
        (_countof!(szText)) as i32,
    ) == 0
    {
        return chAccess;
    }

    s_chCache = GetAccessKeyFromText(chAccess, szText.as_ptr());
    s_ThreadLocale = GetThreadLocale() as LANGID;
    return s_chCache;
}

impl CAddressBand {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        {
            (*this_).fEditControl = core::ptr::null_mut();
            (*this_).fGoButton = core::ptr::null_mut();
            (*this_).fComboBox = core::ptr::null_mut();
            (*this_).fGoButtonShown = false;
        }
    }
    pub unsafe fn FocusChange(&mut self, bFocus: BOOL) {
        let this_: *mut Self = self;
        //    m_bFocus = bFocus;

        //Inform the input object site that the focus has changed.
        if !(*this_).fSite.is_null() {
        }
    }
    pub unsafe fn CreateGoButton(&mut self) {
        let this_: *mut Self = self;
        let buttonInfo: [TBBUTTON; 1] = [TBBUTTON {
            iBitmap: 0,
            idCommand: 1,
            fsState: (TBSTATE_ENABLED as u8),
            fsStyle: 0,
            ..core::mem::zeroed()
        }];
        let shellInstance: HINSTANCE;

        shellInstance = _AtlBaseModule.GetResourceInstance();
        (*this_).m_himlNormal = ImageList_LoadImageW(shellInstance, MAKEINTRESOURCEW!(IDB_GOBUTTON_NORMAL),
                                            20, 0, RGB!(255, 0, 255), IMAGE_BITMAP, LR_CREATEDIBSECTION);
        (*this_).m_himlHot = ImageList_LoadImageW(shellInstance, MAKEINTRESOURCEW!(IDB_GOBUTTON_HOT),
                                         20, 0, RGB!(255, 0, 255), IMAGE_BITMAP, LR_CREATEDIBSECTION);

        (*this_).fGoButton = CreateWindowEx(WS_EX_TOOLWINDOW, (TOOLBARCLASSNAMEW).as_ptr(), core::ptr::null(), WS_CHILD | WS_CLIPSIBLINGS |
                                   WS_CLIPCHILDREN | TBSTYLE_LIST | TBSTYLE_FLAT | TBSTYLE_TOOLTIPS | CCS_NODIVIDER |
                                   CCS_NOPARENTALIGN | CCS_NORESIZE,
                                   0, 0, 0, 0, (*this_).__base0.m_hWnd, core::ptr::null_mut(), _AtlBaseModule.GetModuleInstance(), core::ptr::null_mut());
        CWindow::SendMessageW__1((*this_).fGoButton, TB_BUTTONSTRUCTSIZE, (core::mem::size_of::<TBBUTTON>()) as WPARAM, 0);
        CWindow::SendMessageW__1((*this_).fGoButton, TB_SETMAXTEXTROWS, 1, 0);
        if (*this_).m_himlNormal as usize != 0 {
            CWindow::SendMessageW__1((*this_).fGoButton, TB_SETIMAGELIST, 0, (*this_).m_himlNormal as LPARAM);
        }
        if (*this_).m_himlHot as usize != 0 {
            CWindow::SendMessageW__1((*this_).fGoButton, TB_SETHOTIMAGELIST, 0, (*this_).m_himlHot as LPARAM);
        }
        CWindow::SendMessageW__1((*this_).fGoButton, TB_ADDSTRINGW,
                    _AtlBaseModule.GetResourceInstance::<u8>() as WPARAM, (IDS_GOBUTTONLABEL) as LPARAM);
        CWindow::SendMessageW__1((*this_).fGoButton, TB_ADDBUTTONSW, 1, core::ptr::addr_of!(buttonInfo) as LPARAM);
    }
    pub unsafe fn ShouldShowGoButton() -> BOOL {
        return SHRegGetBoolUSValueW(CPP_COM_WSTR_079544FA595D.as_ptr(), CPP_COM_WSTR_33C687909968.as_ptr(), (FALSE) as BOOL, (TRUE) as BOOL);
    }
    pub unsafe fn IsGoButtonVisible(pUnkBand: *mut IUnknown) -> i32 {
        let mut pAB: CComPtr<IAddressBand> = CComPtr::new();
        IUnknown_QueryService(pUnkBand, &(THISMODULE_GUID), &IID_IAddressBand, pAB.GetAddressOf() as *mut *mut core::ffi::c_void);
        if !pAB.is_null() {
            return (*(pAB.Get() as *mut CAddressBand)).fGoButtonShown as i32;
        }
        return CAddressBand::ShouldShowGoButton(); // We don't know, return the global state
    }
    pub unsafe fn GetBandInfo(&mut self, dwBandID: DWORD, dwViewMode: DWORD, pdbi: *mut DESKBANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).__base0.m_hWnd.is_null() || pdbi.is_null() {
            return E_FAIL;
        }
        if (*pdbi).dwMask & DBIM_MINSIZE != 0 {
            if (*this_).fGoButtonShown {
                (*pdbi).ptMinSize.x = 100;
            } else {
                (*pdbi).ptMinSize.x = 150;
            }
            (*pdbi).ptMinSize.y = 22;
        }
        if (*pdbi).dwMask & DBIM_MAXSIZE != 0 {
            (*pdbi).ptMaxSize.x = 0;
            (*pdbi).ptMaxSize.y = 0;
        }
        if (*pdbi).dwMask & DBIM_INTEGRAL != 0 {
            (*pdbi).ptIntegral.x = 0;
            (*pdbi).ptIntegral.y = 0;
        }
        if (*pdbi).dwMask & DBIM_ACTUAL != 0 {
            if (*this_).fGoButtonShown {
                (*pdbi).ptActual.x = 100;
            } else {
                (*pdbi).ptActual.x = 150;
            }
            (*pdbi).ptActual.y = 22;
        }
        if (*pdbi).dwMask & DBIM_TITLE != 0 {
            if LoadStringW(
                _AtlBaseModule.GetResourceInstance(),
                IDS_ADDRESSBANDLABEL,
                core::ptr::addr_of_mut!((*pdbi).wszTitle) as *mut u16,
                (_countof!((*pdbi).wszTitle)) as i32,
            ) == 0
            {
                return HRESULT_FROM_WIN32!(GetLastError());
            }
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
        let mut shellService: CComPtr<IShellService> = CComPtr::new();
        let mut parentWindow: HWND;
        let mut combobox: HWND;
        let mut hResult: HRESULT;
        let mut piml: *mut IImageList = core::ptr::null_mut();

        if pUnkSite.is_null() {
            (*this_).fSite.Release();
            return S_OK;
        }

        (*this_).fSite.Release();

        hResult = (*pUnkSite).QueryInterface(&IID_IDockingWindowSite, (*this_).fSite.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        // get window handle of parent
        parentWindow = core::ptr::null_mut();
        hResult = IUnknown_GetWindow((*this_).fSite.Get() as *mut IUnknown, core::ptr::addr_of_mut!(parentWindow));

        if ((IsWindow(parentWindow)) == 0) {
            return E_FAIL;
        }

        // create combo box ex
        combobox = CreateWindowEx(WS_EX_TOOLWINDOW, (WC_COMBOBOXEXW).as_ptr(), core::ptr::null_mut(), WS_CHILD | WS_VISIBLE |
            WS_CLIPCHILDREN | WS_TABSTOP | CCS_NODIVIDER | CCS_NOMOVEY | CBS_OWNERDRAWFIXED,
                        0, 0, 500, 250, parentWindow, IDM_TOOLBARS_ADDRESSBAR as HMENU, _AtlBaseModule.GetModuleInstance(), core::ptr::null_mut());
        if combobox.is_null() {
            return E_FAIL;
        }
        (*this_).SubclassWindow(combobox);

        let hr: HRESULT = SHGetImageList((SHIL_SMALL as i32), &IID_IImageList, core::ptr::addr_of_mut!(piml) as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            CWindow::SendMessageW__1(combobox, CBEM_SETIMAGELIST, 0, 0);
        } else {
            CWindow::SendMessageW__1(combobox, CBEM_SETIMAGELIST, 0, piml as LPARAM);
        }

        (*this_).__base0.SendMessageW__0(CBEM_SETEXTENDEDSTYLE,
            (CBES_EX_CASESENSITIVE | CBES_EX_NOSIZELIMIT) as WPARAM, (CBES_EX_CASESENSITIVE | CBES_EX_NOSIZELIMIT) as LPARAM);

        (*this_).fEditControl = (*this_).__base0.SendMessageW__0(CBEM_GETEDITCONTROL, 0, 0) as HWND;
        (*this_).fComboBox = (*this_).__base0.SendMessageW__0(CBEM_GETCOMBOCONTROL, 0, 0) as HWND;
        hResult = CAddressEditBox_CreateInstance(&IID_IAddressEditBox, (*this_).fAddressEditBox.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = (*(*this_).fAddressEditBox.Get()).QueryInterface(&IID_IShellService, shellService.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*(*this_).fAddressEditBox.Get()).Init(combobox, (*this_).fEditControl, 8, (*this_).fSite.Get() as *mut IUnknown);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*shellService.Get()).SetOwner((*this_).fSite.Get() as *mut IUnknown);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        (*this_).fGoButtonShown = ((CAddressBand::ShouldShowGoButton()) != 0);
        if (*this_).fGoButtonShown {
            (*this_).CreateGoButton();
        }

        return hResult;
    }
    pub unsafe fn GetSite(&mut self, riid: &IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).fSite.is_null() {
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

        let mut pservice: CComPtr<IShellService> = CComPtr::new();
        let hres: HRESULT = (*(*this_).fAddressEditBox.Get()).QueryInterface(
            &IID_IShellService,
            pservice.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            (*pservice.Get()).SetOwner(core::ptr::null_mut());
        }

        if !(*this_).fAddressEditBox.is_null() {
            (*this_).fAddressEditBox.Release();
        }
        if !(*this_).fSite.is_null() {
            (*this_).fSite.Release();
        }

        if (*this_).m_himlNormal as usize != 0 {
            ImageList_Destroy((*this_).m_himlNormal);
        }

        if (*this_).m_himlHot as usize != 0 {
            ImageList_Destroy((*this_).m_himlHot);
        }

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
    pub unsafe fn QueryStatus(&mut self, pguidCmdGroup: *const GUID, cCmds: ULONG, prgCmds: *mut OLECMD, pCmdText: *mut OLECMDTEXT) -> HRESULT {
        let this_: *mut Self = self;
        return IUnknown_QueryStatus((*this_).fAddressEditBox.Get() as *mut IUnknown, pguidCmdGroup, cCmds, prgCmds, pCmdText);
    }
    pub unsafe fn Exec(&mut self, pguidCmdGroup: *const GUID,
        nCmdID: DWORD,
        nCmdexecopt: DWORD,
        pvaIn: *mut VARIANT,
        pvaOut: *mut VARIANT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn UIActivateIO(&mut self, fActivate: BOOL, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        if fActivate != 0 {
            IUnknown_OnFocusChangeIS((*this_).fSite.Get() as *mut IUnknown, core::ptr::addr_of_mut!((*this_).__base3) as *mut IUnknown, fActivate);
            (*this_).__base0.SetFocus();
        }
        return S_OK;
    }
    pub unsafe fn HasFocusIO(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        if GetFocus() == (*this_).fEditControl || (*this_).__base0.SendMessageW__0(CB_GETDROPPEDSTATE, 0, 0) != 0 {
            return S_OK;
        }
        return S_FALSE;
    }
    pub unsafe fn TranslateAcceleratorIO(&mut self, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        // Enable Address bar access key (Alt+D)
        match (*lpMsg).message {
            WM_SYSKEYDOWN | WM_SYSCHAR => {
                let chAccess: WCHAR = GetAddressBarAccessKey(0x0044u16);
                if (*lpMsg).wParam == chAccess as WPARAM {
                    PostMessageW((*this_).fEditControl, EM_SETSEL, 0, -1);
                    SetFocus((*this_).fEditControl);
                    return S_FALSE;
                }
            }
            _ => {}
        }

        if (*lpMsg).hwnd == (*this_).fEditControl {
            match (*lpMsg).message {
                WM_SYSKEYDOWN | WM_SYSKEYUP | WM_SYSCOMMAND | WM_SYSDEADCHAR | WM_SYSCHAR => {
                    return S_FALSE;
                }
                _ => {}
            }

            TranslateMessage(lpMsg);
            DispatchMessage(lpMsg);
            return S_OK;
        }
        return S_FALSE;
    }
    pub unsafe fn OnWinEvent(&mut self, hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, theResult: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        let mut winEventHandler: CComPtr<IWinEventHandler> = CComPtr::new();
        let mut hResult: HRESULT;
        let mut rect: RECT = core::mem::zeroed();

        if !theResult.is_null() {
            *theResult = 0;
        }

        if uMsg == WM_WININICHANGE {
            // break
        } else if uMsg == WM_COMMAND {
            if wParam == (IDM_TOOLBARS_GOBUTTON as WPARAM) {
                (*this_).fGoButtonShown = (CAddressBand::IsGoButtonVisible((core::ptr::addr_of_mut!((*this_).__base10) as *mut IAddressBand).cast()) == 0);
                SHRegSetUSValueW(
                    CPP_COM_WSTR_079544FA595D.as_ptr(),
                    CPP_COM_WSTR_33C687909968.as_ptr(),
                    REG_SZ,
                    if (*this_).fGoButtonShown { CPP_COM_WSTR_6D1618CC9381.as_ptr() as LPVOID } else { CPP_COM_WSTR_833AD7EF6992.as_ptr() as LPVOID },
                    if (*this_).fGoButtonShown { 8 } else { 6 },
                    SHREGSET_FORCE_HKCU,
                );
                if (*this_).fGoButton.is_null() {
                    (*this_).CreateGoButton();
                }
                ShowWindow(
                    (*this_).fGoButton,
                    if (*this_).fGoButtonShown { (SW_HIDE as i32) } else { (SW_SHOW as i32) },
                );
                (*this_).__base0.GetWindowRect(core::ptr::addr_of_mut!(rect));
                CWindow::SendMessageW__1(
                    (*this_).__base0.m_hWnd,
                    WM_SIZE,
                    0,
                    MAKELPARAM!(rect.right - rect.left, rect.bottom - rect.top),
                );
                // broadcast change notification to all explorer windows
            }
        }

        hResult = (*(*this_).fAddressEditBox.Get()).QueryInterface(
            &IID_IWinEventHandler,
            winEventHandler.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        return (*winEventHandler.Get()).OnWinEvent(hWnd, uMsg, wParam, lParam, theResult);
    }
    pub unsafe fn IsWindowOwner(&mut self, hWnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        let mut winEventHandler: CComPtr<IWinEventHandler> = CComPtr::new();
        let mut hResult: HRESULT;

        if !(*this_).fAddressEditBox.is_null() {
            hResult = (*(*this_).fAddressEditBox.Get()).QueryInterface(
                &IID_IWinEventHandler,
                winEventHandler.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            return (*winEventHandler.Get()).IsWindowOwner(hWnd);
        }
        return S_FALSE;
    }
    pub unsafe fn FileSysChange(&mut self, param8: i32, paramC: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut addressBand: CComPtr<IAddressBand> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = (*(*this_).fAddressEditBox.Get()).QueryInterface(&IID_IAddressBand, addressBand.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        return (*addressBand.Get()).FileSysChange(param8, paramC);
    }
    pub unsafe fn Refresh(&mut self, param8: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut addressBand: CComPtr<IAddressBand> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = (*(*this_).fAddressEditBox.Get()).QueryInterface(
            &IID_IAddressBand,
            addressBand.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        return (*addressBand.Get()).Refresh(param8);
    }
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualGUID!(guidService, &THISMODULE_GUID) {
            return (*this_).QueryInterface(riid, ppvObject);
        }
        return E_NOTIMPL;
    }
    pub unsafe fn OnFocusChangeIS(&mut self, punkObj: *mut IUnknown,
        fSetFocus: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        if pClassID.is_null() {
            return E_POINTER;
        }
        *pClassID = CLSID_SH_AddressBand;
        return S_OK;
    }
    pub unsafe fn IsDirty(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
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
    pub unsafe fn OnNotifyClick(&mut self, wParam: WPARAM, notifyHeader: *mut NMHDR, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if (*notifyHeader).hwndFrom == ((*this_).fGoButton).cast() {
            (*(*this_).fAddressEditBox.Get()).Execute(0);
        }
        return 0;
    }
    pub unsafe fn OnTipText(&mut self, idControl: UINT, notifyHeader: *mut NMHDR, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if (*notifyHeader).hwndFrom == ((*this_).fGoButton).cast() {
            let mut szText: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            let mut szFormat: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            let mut pGIT: LPNMTBGETINFOTIP = notifyHeader as LPNMTBGETINFOTIP;

            if GetWindowTextW((*this_).fEditControl, szText.as_mut_ptr(), _countof!(szText) as i32) != 0 {
                LoadStringW(_AtlBaseModule.GetResourceInstance(), IDS_GOBUTTONTIPTEMPLATE, szFormat.as_mut_ptr(), _countof!(szFormat) as i32);
                wnsprintf((*pGIT).pszText, (*pGIT).cchTextMax, szFormat.as_mut_ptr(), szText.as_mut_ptr());
            } else {
                *(*pGIT).pszText = 0;
            }
        }
        return 0;
    }
    pub unsafe fn OnEraseBackground(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut pt: POINT = core::mem::zeroed();
        let mut ptOrig: POINT = core::mem::zeroed();
        let mut parentWindow: HWND;
        let mut result: LRESULT;

        if (*this_).fGoButtonShown == false {
            *bHandled = (FALSE as i32);
            return 0;
        }
        pt.x = 0;
        pt.y = 0;
        parentWindow = ((*this_).__base0.GetParent()).op_to_HWND();
        MapWindowPoints((*this_).__base0.m_hWnd, parentWindow, (core::ptr::addr_of_mut!(pt)).cast(), 1);
        OffsetWindowOrgEx(wParam as HDC, pt.x, pt.y, (core::ptr::addr_of_mut!(ptOrig)).cast());
        result = CWindow::SendMessageW__1(parentWindow, WM_ERASEBKGND, wParam, 0);
        SetWindowOrgEx(wParam as HDC, ptOrig.x, ptOrig.y, core::ptr::null_mut());
        if result == 0 {
            *bHandled = (FALSE as i32);
            return 0;
        }
        return result;
    }
    pub unsafe fn OnSize(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut goButtonBounds: RECT = core::mem::zeroed();
        let mut buttonBounds: RECT = core::mem::zeroed();
        let mut buttonWidth: i32;
        let mut buttonHeight: i32;
        let mut comboBoxBounds: RECT = core::mem::zeroed();
        let mut newHeight: i32;
        let mut newWidth: i32;

        if (*this_).fGoButtonShown == false {
            *bHandled = (FALSE as i32);
            return 0;
        }

        newHeight = HIWORD!(lParam) as i32;
        newWidth = LOWORD!(lParam) as i32;

        if (*this_).fGoButton.is_null() {
            (*this_).CreateGoButton();
        }

        CWindow::SendMessageW__1((*this_).fGoButton, TB_GETITEMRECT, 0, core::ptr::addr_of_mut!(buttonBounds) as LPARAM);
        buttonWidth = buttonBounds.right - buttonBounds.left;
        buttonHeight = buttonBounds.bottom - buttonBounds.top;

        (*this_).DefWindowProc(WM_SIZE, wParam, MAKELONG!(newWidth - buttonWidth - 2, newHeight) as LPARAM);
        GetWindowRect((*this_).fComboBox, core::ptr::addr_of_mut!(comboBoxBounds));
        SetWindowPos((*this_).fGoButton, core::ptr::null_mut(), newWidth - buttonWidth, (comboBoxBounds.bottom - comboBoxBounds.top - buttonHeight) / 2,
                        buttonWidth, buttonHeight, SWP_NOOWNERZORDER | SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_NOZORDER);

        goButtonBounds.left = newWidth - buttonWidth;
        goButtonBounds.top = 0;
        goButtonBounds.right = newWidth - buttonWidth;
        goButtonBounds.bottom = newHeight;
        (*this_).__base0.InvalidateRect(core::ptr::addr_of!(goButtonBounds), (TRUE as i32));

        CWindow::SendMessageW__1((*this_).fComboBox, CB_SETDROPPEDWIDTH, 200, 0);
        return 0;
    }
    pub unsafe fn OnWindowPosChanging(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut goButtonBounds: RECT = core::mem::zeroed();
        let mut buttonBounds: RECT = core::mem::zeroed();
        let mut buttonWidth: i32;
        let mut buttonHeight: i32;
        let mut comboBoxBounds: RECT = core::mem::zeroed();
        let mut positionInfoCopy: WINDOWPOS = core::mem::zeroed();
        let mut newHeight: i32;
        let mut newWidth: i32;

        if !(*this_).fGoButtonShown {
            *bHandled = (FALSE as i32);
            return 0;
        }

        if (*this_).fGoButton.is_null() {
            (*this_).CreateGoButton();
        }

        positionInfoCopy = *(lParam as *mut WINDOWPOS);
        newHeight = positionInfoCopy.cy;
        newWidth = positionInfoCopy.cx;

        CWindow::SendMessageW__1((*this_).fGoButton, TB_GETITEMRECT, 0, core::ptr::addr_of_mut!(buttonBounds) as LPARAM);

        buttonWidth = buttonBounds.right - buttonBounds.left;
        buttonHeight = buttonBounds.bottom - buttonBounds.top;
        positionInfoCopy.cx = newWidth - 2 - buttonWidth;
        (*this_).DefWindowProc(WM_WINDOWPOSCHANGING, wParam, core::ptr::addr_of_mut!(positionInfoCopy) as LPARAM);
        GetWindowRect((*this_).fComboBox, core::ptr::addr_of_mut!(comboBoxBounds));
        SetWindowPos((*this_).fGoButton, core::ptr::null_mut(), newWidth - buttonWidth, (comboBoxBounds.bottom - comboBoxBounds.top - buttonHeight) / 2,
                        buttonWidth, buttonHeight, SWP_NOOWNERZORDER | SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_NOZORDER);

        goButtonBounds.left = newWidth - buttonWidth;
        goButtonBounds.top = 0;
        goButtonBounds.right = newWidth - buttonWidth;
        goButtonBounds.bottom = newHeight;
        (*this_).__base0.InvalidateRect(core::ptr::addr_of_mut!(goButtonBounds), (TRUE as i32));

        CWindow::SendMessageW__1((*this_).fComboBox, CB_SETDROPPEDWIDTH, 200, 0);
        return 0;
    }
}
