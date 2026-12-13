use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_02D6E0183021: [WCHAR; 6] = [0x0043, 0x006C, 0x006F, 0x0073, 0x0065, 0x0000];

use core::ffi::c_void;






















































#[no_mangle]
pub unsafe extern "C" fn CBaseBarSite_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void, bVertical: BOOL) -> HRESULT {
    return ShellObjectCreatorInit!(CBaseBarSite, [bVertical, riid], riid, ppv);
}

impl CBaseBarSite {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).fVertical = (TRUE as i32);
        {
            (*this_).fCurrentActiveBar = core::ptr::null_mut();
            (*this_).fNextBandID = 1;
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        // TRACE("CBaseBarSite deleted\n");
    }
    pub unsafe fn Initialize(&mut self, vert: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).fVertical = vert;
        return S_OK;
    }
    pub unsafe fn InsertBar(&mut self, newBar: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut persist: CComPtr<IPersist> = CComPtr::new();
        let mut site: CComPtr<IObjectWithSite> = CComPtr::new();
        let mut oleWindow: CComPtr<IOleWindow> = CComPtr::new();
        let mut deskBand: CComPtr<IDeskBand> = CComPtr::new();
        let mut newInfo: *mut CBarInfo = core::ptr::null_mut();
        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();
        let mut deskBandInfo: DESKBANDINFO = core::mem::zeroed();
        let mut thisBandID: DWORD = 0;
        let mut hResult: HRESULT = 0;
        let mut tmp: CLSID = core::mem::zeroed();

        hResult = (*newBar).QueryInterface(&IID_IPersist, persist.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        hResult = (*newBar).QueryInterface(&IID_IObjectWithSite, site.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        hResult = (*newBar).QueryInterface(&IID_IOleWindow, oleWindow.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        hResult = (*newBar).QueryInterface(&IID_IDeskBand, deskBand.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }

        // Check if the GUID already exists
        hResult = (*persist.Get()).GetClassID(core::ptr::addr_of_mut!(tmp));
        if !(hResult >= 0) {
            return E_INVALIDARG;
        }
        if (*this_).FindBandByGUID(&tmp, core::ptr::addr_of_mut!(thisBandID)) == S_OK {
            return (*this_).ShowBand(thisBandID);
        }

        hResult = (*site.Get()).SetSite((core::ptr::addr_of_mut!((*this_).__base2) as *mut IOleWindow).cast());
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }

        ATLTRY(newInfo = CBarInfo__new_0());
        if newInfo.is_null() {
            return E_OUTOFMEMORY;
        }

        // set new bar info
        thisBandID = (*this_).fNextBandID;
        (*this_).fNextBandID += 1;
        (*newInfo).fTheBar.assign(newBar);
        (*newInfo).fBandID = thisBandID;
        (*newInfo).fBarClass = tmp;

        // get band info
        deskBandInfo.dwMask = DBIM_MINSIZE | DBIM_ACTUAL | DBIM_TITLE | DBIM_BKCOLOR;
        deskBandInfo.wszTitle[0 as usize] = 0;
        hResult = (*deskBand.Get()).GetBandInfo(
            0,
            if (*this_).fVertical != 0 { DBIF_VIEWMODE_VERTICAL } else { DBIF_VIEWMODE_NORMAL },
            core::ptr::addr_of_mut!(deskBandInfo),
        );

        // insert band
        memset(
            core::ptr::addr_of_mut!(bandInfo) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<REBARBANDINFOW>(),
        );
        bandInfo.cbSize = core::mem::size_of::<REBARBANDINFOW>() as UINT;
        bandInfo.fMask = RBBIM_STYLE | RBBIM_CHILD | RBBIM_CHILDSIZE | RBBIM_IDEALSIZE | RBBIM_TEXT |
            RBBIM_LPARAM | RBBIM_ID;
        bandInfo.fStyle = RBBS_TOPALIGN | RBBS_VARIABLEHEIGHT | RBBS_NOGRIPPER;
        bandInfo.lpText = deskBandInfo.wszTitle.as_mut_ptr();
        hResult = (*oleWindow.Get()).GetWindow(core::ptr::addr_of_mut!(bandInfo.hwndChild));
        /* It seems Windows XP doesn't take account of band minsize */
        bandInfo.cx = 0;
        bandInfo.wID = thisBandID;
        bandInfo.cyChild = (1 as u32).wrapping_neg(); //deskBandInfo.ptActual.y;
        bandInfo.cyMaxChild = 32000;
        bandInfo.cyIntegral = 1;
        bandInfo.cxIdeal = 0; //deskBandInfo.ptActual.x;
        bandInfo.lParam = newInfo as LPARAM;
        (*this_).__base0.SendMessageW__0(RB_INSERTBANDW, -1, core::ptr::addr_of_mut!(bandInfo) as LPARAM);
        hResult = (*this_).ShowBand((*newInfo).fBandID);
        //fCurrentActiveBar = newInfo;
        return hResult;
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
    pub unsafe fn UIActivateIO(&mut self, fActivate: BOOL, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).fCurrentActiveBar.is_null() {
            return S_OK;
        }

        return IUnknown_UIActivateIO((*(*this_).fCurrentActiveBar).fTheBar, fActivate, lpMsg);
    }
    pub unsafe fn HasFocusIO(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).fCurrentActiveBar.is_null() {
            return S_FALSE;
        }

        return IUnknown_HasFocusIO((*(*this_).fCurrentActiveBar).fTheBar);
    }
    pub unsafe fn TranslateAcceleratorIO(&mut self, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).fCurrentActiveBar.is_null() {
            if !lpMsg.is_null() {
                TranslateMessage(lpMsg);
                DispatchMessage(lpMsg);
            }
            return S_OK;
        }

        return IUnknown_TranslateAcceleratorIO((*(*this_).fCurrentActiveBar).fTheBar, lpMsg);
    }
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let IID_IServiceProvider: GUID = GUID { Data1: 0x6d5140c1, Data2: 0x7436, Data3: 0x11ce, Data4: [0x80, 0x34, 0x00, 0xaa, 0x00, 0x60, 0x09, 0xfa] }; // IID_IServiceProvider
        let mut serviceProvider: CComPtr<IServiceProvider> = CComPtr::new();
        let mut hResult: HRESULT = 0;

        if (*this_).fDeskBarSite.is_null() {
            return E_FAIL;
        }
        hResult = (*(*this_).fDeskBarSite.Get()).QueryInterface(&IID_IServiceProvider_local, serviceProvider.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        // called for SID_STopLevelBrowser, IID_IBrowserService to find top level browser
        // called for SID_IWebBrowserApp, IID_IConnectionPointContainer
        // connection point called for DIID_DWebBrowserEvents2 to establish connection
        return (*serviceProvider.Get()).QueryService(guidService, riid, ppvObject);
    }
    pub unsafe fn OnWinEvent(&mut self, hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, theResult: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        let mut deskBar: CComPtr<IDeskBar> = CComPtr::new();
        let mut winEventHandler: CComPtr<IWinEventHandler> = CComPtr::new();
        let mut notifyHeader: *mut NMHDR = core::ptr::null_mut();
        // RECT                                    newBounds;
        let mut hResult: HRESULT = S_OK;
        let mut result: LRESULT = 0;

        if uMsg == WM_NOTIFY {
            notifyHeader = lParam as *mut NMHDR;
            if (*notifyHeader).hwndFrom == ((*this_).__base0.m_hWnd).cast() {
                match ((*notifyHeader).code) as i32 {
                    RBN_AUTOSIZE => {
                        // For now, don't notify basebar we tried to resize ourselves, we don't
                        // get correct values at the moment.
                    }
                    NM_CUSTOMDRAW => {
                        result = (*this_).OnCustomDraw(lParam as LPNMCUSTOMDRAW);
                        if !theResult.is_null() {
                            *theResult = result;
                        }
                        return S_OK;
                    }
                    _ => {}
                }
            }
        }
        if !(*this_).fCurrentActiveBar.is_null() {
            hResult = (*(*(*this_).fCurrentActiveBar).fTheBar).QueryInterface(
                &IID_IWinEventHandler,
                winEventHandler.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if (hResult >= 0) && !winEventHandler.is_null() {
                hResult = (*winEventHandler.Get()).OnWinEvent(hWnd, uMsg, wParam, lParam, theResult);
            }
        }
        return hResult;
    }
    pub unsafe fn IsWindowOwner(&mut self, hWnd: HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnFocusChangeIS(&mut self, punkObj: *mut IUnknown, fSetFocus: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        return IUnknown_OnFocusChangeIS((*this_).fDeskBarSite, punkObj, fSetFocus);
    }
    pub unsafe fn SetDeskBarSite(&mut self, punkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut oleWindow: CComPtr<IOleWindow> = CComPtr::new();
        let mut ownerWindow: HWND = core::ptr::null_mut();
        let mut hResult: HRESULT = 0;
        let mut dwBandID: DWORD = 0;

        if punkSite.is_null() {
            /* Cleanup our bands */
            let mut i: UINT = (*this_).EnumBands((1 as u32).wrapping_neg(), core::ptr::null_mut()) as UINT;
            while i != 0 {
                i -= 1;
                hResult = (*this_).EnumBands(i, core::ptr::addr_of_mut!(dwBandID));
                if !FAILED_UNEXPECTEDLY!(hResult) {
                    (*this_).RemoveBand(dwBandID);
                }
            }
            (*this_).fDeskBarSite = CComPtr::null();
        } else {
            let mut closeBtn: TBBUTTON = core::mem::zeroed();
            let mut hBmp: HBITMAP;

            hResult = (*punkSite).QueryInterface(&IID_IOleWindow, oleWindow.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            hResult = (*punkSite).QueryInterface(&IID_IUnknown, (*this_).fDeskBarSite.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            hResult = (*oleWindow.Get()).GetWindow(core::ptr::addr_of_mut!(ownerWindow));
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }

            let mut dwStyle: DWORD = WS_VISIBLE | WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN | WS_BORDER |
                 RBS_VARHEIGHT | RBS_REGISTERDROP | RBS_AUTOSIZE | RBS_VERTICALGRIPPER | RBS_DBLCLKTOGGLE |
                 CCS_NODIVIDER | CCS_NOPARENTALIGN | CCS_NORESIZE;
            if (*this_).fVertical != 0 {
                dwStyle |= CCS_VERT;
            }

            /* Create site window */
            let tmp: HWND = CreateWindowW!(REBARCLASSNAMEW, core::ptr::null_mut(), dwStyle, 0, 0, 0, 0, ownerWindow, core::ptr::null_mut(),
                        _AtlBaseModule.GetModuleInstance(), core::ptr::null_mut());

            /* Give window management to ATL */
            (*this_).SubclassWindow(tmp);

            (*this_).__base0.SendMessageW__0(RB_SETTEXTCOLOR, 0, (CLR_DEFAULT) as LPARAM);
            (*this_).__base0.SendMessageW__0(RB_SETBKCOLOR, 0, (CLR_DEFAULT) as LPARAM);

            /* Create close toolbar and imagelist */
            (*this_).toolbarWnd = CreateWindowW!(TOOLBARCLASSNAMEW, core::ptr::null_mut(),
                WS_VISIBLE | WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN |
                TBSTYLE_FLAT | TBSTYLE_TRANSPARENT | TBSTYLE_TOOLTIPS |
                CCS_NOMOVEY | CCS_NORESIZE | CCS_NOPARENTALIGN | CCS_NODIVIDER
                , 0, 0, 0, 0, (*this_).__base0.m_hWnd, core::ptr::null_mut(), _AtlBaseModule.GetModuleInstance(), core::ptr::null_mut());

            (*this_).toolImageList = ImageList_Create(13, 11, ILC_COLOR24 | ILC_MASK, 3, 0);

            hBmp = LoadImage(_AtlBaseModule.GetModuleInstance(),
                MAKEINTRESOURCE!(IDB_BANDBUTTONS), IMAGE_BITMAP, 0, 0,
                LR_LOADTRANSPARENT) as HBITMAP;

            ImageList_AddMasked((*this_).toolImageList, hBmp, RGB!(192, 192, 192));
            DeleteObject((hBmp).cast());

            CWindow::SendMessageW__1((*this_).toolbarWnd, TB_SETIMAGELIST, 0, (*this_).toolImageList as LPARAM);

            /* Add button to toolbar */
            closeBtn.iBitmap = MAKELONG!(1, 0);
            closeBtn.idCommand = (IDM_BASEBAR_CLOSE as i32);
            closeBtn.fsState = (TBSTATE_ENABLED as u8);
            closeBtn.fsStyle = (BTNS_BUTTON as u8);
            ZeroMemory!(core::ptr::addr_of_mut!(closeBtn.bReserved) as *mut core::ffi::c_void, core::mem::size_of_val(&closeBtn.bReserved));
            closeBtn.dwData = 0;
            closeBtn.iString = CPP_COM_WSTR_02D6E0183021.as_ptr() as INT_PTR;

            CWindow::SendMessageW__1((*this_).toolbarWnd, (TB_INSERTBUTTON) as UINT, 0, core::ptr::addr_of_mut!(closeBtn) as LPARAM);
            CWindow::SendMessageW__1((*this_).toolbarWnd, TB_SETMAXTEXTROWS, 0, 0);
            //SendMessage(toolbarWnd, TB_AUTOSIZE, 0, 0);
        }
        return S_OK;
    }
    pub unsafe fn SetModeDBC(&mut self, dwMode: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn UIActivateDBC(&mut self, dwState: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetSize(&mut self, dwWhich: DWORD,
        prc: LPRECT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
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
        if IsEqualIID!(core::ptr::addr_of!(*pguidCmdGroup), core::ptr::addr_of!(IID_IDeskBand)) != false {
            // switch (nCmdID) lowered to ordered comparisons; case 0 falls through into case 1
            if nCmdID == 0 || nCmdID == 1 {
                // update band info ? / insert a new band
                if V_VT!(pvaIn) != VT_UNKNOWN {
                    return E_INVALIDARG;
                }
                return (*this_).InsertBar(V_UNKNOWN!(pvaIn));
            }
            if nCmdID == 0x17 {
                // redim band
            }
        }
        return E_FAIL;
    }
    pub unsafe fn AddBand(&mut self, punk: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_).InsertBar(punk);
    }
    pub unsafe fn EnumBands(&mut self, uBand: UINT, pdwBandID: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();

        if uBand == UINT_MAX {
            return (*this_).__base0.SendMessageW__0(RB_GETBANDCOUNT, 0, 0) as HRESULT;
        }
        if pdwBandID.is_null() {
            return E_INVALIDARG;
        }

        if !(((*this_).GetInternalBandInfo__0(uBand, core::ptr::addr_of_mut!(bandInfo))) >= 0) {
            return E_INVALIDARG;
        }
        *pdwBandID = bandInfo.wID;
        return S_OK;
    }
    pub unsafe fn QueryBand(&mut self, dwBandID: DWORD,
        ppstb: *mut *mut IDeskBand,
        pdwState: *mut DWORD,
        pszName: LPWSTR,
        cchName: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetBandState(&mut self, dwBandID: DWORD,
        dwMask: DWORD,
        dwState: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn RemoveBand(&mut self, dwBandID: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();
        let mut hr: HRESULT;
        let mut pInfo: *mut CBarInfo = core::ptr::null_mut();
        let mut pSite: CComPtr<IObjectWithSite> = CComPtr::new();
        let mut pDockWnd: CComPtr<IDockingWindow> = CComPtr::new();
        let mut index: DWORD;

        // Retrieve the right index of the coolbar knowing the id
        index = ((*this_).__base0.SendMessageW__0(RB_IDTOINDEX, (dwBandID) as WPARAM, 0)) as DWORD;
        if index == 0xffffffff {
            return E_INVALIDARG;
        }

        if FAILED_UNEXPECTEDLY!((*this_).GetInternalBandInfo__0(index, core::ptr::addr_of_mut!(bandInfo))) {
            return E_INVALIDARG;
        }

        pInfo = bandInfo.lParam as *mut CBarInfo;
        if pInfo.is_null() {
            return E_INVALIDARG;
        }

        /* Windows sends a CloseDW before setting site to NULL */
        hr = (*(*pInfo).fTheBar.Get()).QueryInterface(&IID_IDockingWindow, pDockWnd.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr >= 0 {
            (*pDockWnd.Get()).CloseDW(0);
        }

        hr = (*(*pInfo).fTheBar.Get()).QueryInterface(&IID_IObjectWithSite, pSite.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr >= 0 {
            (*pSite.Get()).SetSite(core::ptr::null_mut());
        }

        // Delete the band from rebar
        if (*this_).__base0.SendMessageW__0(RB_DELETEBAND, (index) as WPARAM, 0) == 0 {
            return E_INVALIDARG;
        }
        if pInfo == (*this_).fCurrentActiveBar {
            // FIXME: what to do when we are deleting active bar ? Let's assume we remove it for now
            (*this_).fCurrentActiveBar = core::ptr::null_mut();
        }
        CBarInfo__delete(pInfo);
        return S_OK;
    }
    pub unsafe fn GetBandObject(&mut self, dwBandID: DWORD, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();
        let mut hr: HRESULT;
        let mut pInfo: *mut CBarInfo;
        let mut index: DWORD;

        if ppv.is_null() {
            return E_POINTER;
        }

        // Retrieve the right index of the coolbar knowing the id
        index = ((*this_).__base0.SendMessageW__0(RB_IDTOINDEX, (dwBandID) as WPARAM, 0)) as DWORD;
        if index == 0xffffffff {
            return E_INVALIDARG;
        }

        if FAILED_UNEXPECTEDLY!((*this_).GetInternalBandInfo__0(index, core::ptr::addr_of_mut!(bandInfo))) {
            return E_INVALIDARG;
        }

        pInfo = bandInfo.lParam as *mut CBarInfo;
        hr = (*(*pInfo).fTheBar.Get()).QueryInterface(riid, ppv);
        if !((hr) >= 0) {
            return E_NOINTERFACE;
        }
        return S_OK;
    }
    pub unsafe fn SetBandSiteInfo(&mut self, pbsinfo: *const BANDSITEINFO) -> HRESULT {
        let this_: *mut Self = self;
        if pbsinfo.is_null() {
            return E_POINTER;
        }
        return E_NOTIMPL;
    }
    pub unsafe fn GetBandSiteInfo(&mut self, pbsinfo: *mut BANDSITEINFO) -> HRESULT {
        let this_: *mut Self = self;
        if pbsinfo.is_null() {
            return E_POINTER;
        }
        return E_NOTIMPL;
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
    pub unsafe fn GetSizeMax(&mut self, pcbSize: *mut ULARGE_INTEGER) -> HRESULT {
        let this_: *mut Self = self;
        if pcbSize.is_null() {
            return E_POINTER;
        }
        return E_NOTIMPL;
    }
    pub unsafe fn OnNotify(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut notifyHeader: *mut NMHDR;

        notifyHeader = lParam as *mut NMHDR;
        if (*notifyHeader).hwndFrom == ((*this_).__base0.m_hWnd).cast()
        {
        }
        *bHandled = (FALSE as i32); /* forward notification to parent */
        return 0;
    }
    pub unsafe fn OnCommand(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if HIWORD!(wParam) == (BN_CLICKED as u16) && LOWORD!(wParam) == (IDM_BASEBAR_CLOSE as u16)
        {
            /* Tell the base bar to hide */
            IUnknown_Exec((*this_).fDeskBarSite.Get(), core::ptr::addr_of!(IID_IDeskBarClient), 0, 0, core::ptr::null_mut(), core::ptr::null_mut());
            *bHandled = (TRUE as i32);
        }
        return 0;
    }
    pub unsafe fn OnCustomDraw(&mut self, pnmcd: LPNMCUSTOMDRAW) -> LRESULT {
        let this_: *mut Self = self;
        match (*pnmcd).dwDrawStage {
            CDDS_PREPAINT | CDDS_PREERASE => {
                return (CDRF_NOTIFYITEMDRAW) as LRESULT;
            }
            CDDS_ITEMPREPAINT => {
                if (*this_).fVertical != 0 {
                    let mut info: REBARBANDINFO = core::mem::zeroed();
                    let mut wszTitle: [u16; (MAX_PATH) as _] = core::mem::zeroed();
                    let mut index: DWORD = 0;
                    let mut pad: UINT = GetSystemMetrics((SM_CXEDGE as i32)) as UINT;
                    let mut leftpad: UINT = max!(pad * 2, 4);
                    let mut btnw: UINT = 20;
                    let mut btnh: UINT = 18;
                    let mut btnarea: UINT = 1 + btnw + 1;
                    let mut newFont: HFONT = core::ptr::null_mut();
                    let mut oldFont: HFONT = core::ptr::null_mut();

                    index = ((*this_).__base0.SendMessageW__0(
                        RB_IDTOINDEX,
                        ((*(*this_).fCurrentActiveBar).fBandID) as WPARAM,
                        0,
                    )) as DWORD;
                    ZeroMemory!(
                        core::ptr::addr_of_mut!(info) as *mut core::ffi::c_void,
                        core::mem::size_of::<REBARBANDINFO>(),
                    );
                    ZeroMemory!(
                        core::ptr::addr_of_mut!(wszTitle) as *mut core::ffi::c_void,
                        core::mem::size_of::<[u16; (MAX_PATH) as _]>(),
                    );
                    DrawEdge(
                        (*pnmcd).hdc,
                        core::ptr::addr_of_mut!((*pnmcd).rc),
                        EDGE_ETCHED,
                        BF_BOTTOM,
                    );
                    // We also resize our close button
                    SetWindowPos(
                        (*this_).toolbarWnd,
                        HWND_TOP,
                        (*pnmcd).rc.right.wrapping_sub(btnarea as i32),
                        0 as i32,
                        btnw as i32,
                        btnh as i32,
                        SWP_SHOWWINDOW,
                    );
                    // Draw the text
                    info.cch = MAX_PATH;
                    info.lpText = wszTitle.as_mut_ptr();
                    let mut rt: RECT = (*pnmcd).rc;
                    rt.right -= btnarea as i32;
                    rt.left += leftpad as i32;
                    rt.bottom -= 1;
                    if FAILED_UNEXPECTEDLY!((*this_).GetInternalBandInfo__1(
                        index,
                        core::ptr::addr_of_mut!(info),
                        RBBIM_TEXT,
                    )) {
                        return (CDRF_SKIPDEFAULT) as LRESULT;
                    }
                    newFont = (*this_).GetTitleFont();
                    if !newFont.is_null() {
                        oldFont = SelectObject((*pnmcd).hdc, (newFont).cast()) as HFONT;
                    }
                    let orgclrtxt: COLORREF = SetTextColor(
                        (*pnmcd).hdc,
                        GetSysColor((COLOR_BTNTEXT as i32)),
                    );
                    DrawText(
                        (*pnmcd).hdc,
                        info.lpText,
                        -1,
                        core::ptr::addr_of_mut!(rt),
                        DT_SINGLELINE | DT_LEFT | DT_VCENTER,
                    );
                    SetTextColor((*pnmcd).hdc, orgclrtxt);
                    SelectObject((*pnmcd).hdc, (oldFont).cast());
                    DeleteObject((newFont).cast());
                    return (CDRF_SKIPDEFAULT) as LRESULT;
                } else {
                    DrawEdge(
                        (*pnmcd).hdc,
                        core::ptr::addr_of_mut!((*pnmcd).rc),
                        EDGE_ETCHED,
                        BF_BOTTOM,
                    );
                    // We also resize our close button
                    SetWindowPos(
                        (*this_).toolbarWnd,
                        HWND_TOP,
                        0 as i32,
                        2 as i32,
                        20 as i32,
                        18 as i32,
                        SWP_SHOWWINDOW,
                    );
                }
                return (CDRF_SKIPDEFAULT) as LRESULT;
            }
            _ => {}
        }
        return (CDRF_DODEFAULT) as LRESULT;
    }
    pub unsafe fn GetTitleFont(&mut self) -> HFONT {
        let this_: *mut Self = self;
        let mut mt: NONCLIENTMETRICS = core::mem::zeroed();
        mt.cbSize = core::mem::size_of::<NONCLIENTMETRICS>() as UINT;
        if SystemParametersInfo(
            SPI_GETNONCLIENTMETRICS,
            core::mem::size_of::<NONCLIENTMETRICS>() as UINT,
            core::ptr::addr_of_mut!(mt) as *mut core::ffi::c_void,
            0,
        ) == 0
        {
            return core::ptr::null_mut();
        }
        return CreateFontIndirect(core::ptr::addr_of_mut!(mt.lfMenuFont));
    }
    pub unsafe fn FindBandByGUID(&mut self, pGuid: &IID, pdwBandID: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut numBands: DWORD;
        let mut i: DWORD;
        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();
        let mut realInfo: *mut CBarInfo;

        numBands = ((*this_).EnumBands((-(1 as i32)) as UINT, core::ptr::null_mut())) as DWORD;
        i = 0;
        while i < numBands {
            if FAILED_UNEXPECTEDLY!((*this_).GetInternalBandInfo__0(i, core::ptr::addr_of_mut!(bandInfo))) {
                return E_FAIL;
            }
            realInfo = bandInfo.lParam as *mut CBarInfo;
            if IsEqualGUID!(pGuid as *const IID, core::ptr::addr_of!((*realInfo).fBarClass)) != false {
                *pdwBandID = (*realInfo).fBandID;
                return S_OK;
            }
            i += 1;
        }
        return S_FALSE;
    }
    pub unsafe fn ShowBand(&mut self, dwBandID: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut index: UINT = 0;
        let mut dockingWindow: CComPtr<IDeskBand> = CComPtr::new();
        let mut hResult: HRESULT = 0;
        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();

        // show our band
        hResult = (*this_).GetBandObject(
            dwBandID,
            &IID_IDeskBand,
            dockingWindow.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return E_FAIL;
        }

        hResult = (*dockingWindow.Get()).ShowDW((TRUE) as BOOL);

        // Hide old band while adding new one
        if !(*this_).fCurrentActiveBar.is_null()
            && (*(*this_).fCurrentActiveBar).fBandID != dwBandID
        {
            let mut index: DWORD = 0;
            index = ((*this_).__base0.SendMessageW__0(
                RB_IDTOINDEX,
                ((*(*this_).fCurrentActiveBar).fBandID) as WPARAM,
                0,
            )) as DWORD;
            if index != 0xffffffff {
                (*this_).__base0.SendMessageW__0(
                    RB_SHOWBAND,
                    (index) as WPARAM,
                    0,
                );
            }
        }
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        // Display the current band
        index = ((*this_).__base0.SendMessageW__0(RB_IDTOINDEX, (dwBandID) as WPARAM, 0)) as DWORD;
        if index != 0xffffffff {
            (*this_).__base0.SendMessageW__0(RB_SHOWBAND, (index) as WPARAM, 1);
        }
        if FAILED_UNEXPECTEDLY!((*this_).GetInternalBandInfo__0(index, core::ptr::addr_of_mut!(bandInfo))) {
            return E_FAIL;
        }
        (*this_).fCurrentActiveBar = bandInfo.lParam as *mut CBarInfo;
        return S_OK;
    }
    pub unsafe fn GetInternalBandInfo__0(&mut self, uBand: UINT, pBandInfo: *mut REBARBANDINFOW) -> HRESULT {
        let this_: *mut Self = self;
        if pBandInfo.is_null() {
            return E_INVALIDARG;
        }
        memset(pBandInfo as *mut core::ffi::c_void, 0 as i32, core::mem::size_of::<REBARBANDINFO>());
        (*pBandInfo).cbSize = core::mem::size_of::<REBARBANDINFO>() as UINT;
        (*pBandInfo).fMask = RBBIM_LPARAM | RBBIM_ID;

        // Grab our bandinfo from rebar control
        if (*this_).__base0.SendMessageW__0((RB_GETBANDINFO) as UINT, uBand as WPARAM, pBandInfo as LPARAM) == 0 {
            return E_INVALIDARG;
        }
        return S_OK;
    }
    pub unsafe fn GetInternalBandInfo__1(&mut self, uBand: UINT, pBandInfo: *mut REBARBANDINFOW, fMask: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if pBandInfo.is_null() {
            return E_INVALIDARG;
        }
        (*pBandInfo).cbSize = core::mem::size_of::<REBARBANDINFO>() as _;
        (*pBandInfo).fMask = fMask;

        // Grab our bandinfo from rebar control
        if (*this_).__base0.SendMessageW__0((RB_GETBANDINFO) as UINT, uBand as WPARAM, pBandInfo as LPARAM) == 0 {
            return E_INVALIDARG;
        }
        return S_OK;
    }
}

impl CBarInfo {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
