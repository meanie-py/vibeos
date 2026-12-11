use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_270E4598E104: [WCHAR; 13] = [0x0062, 0x0072, 0x006F, 0x0077, 0x0073, 0x0065, 0x0075, 0x0069, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];

use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn RSHELL_CBandSite_CreateInstance(pUnkOuter: LPUNKNOWN, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return atl_rust::dll::agg_creator::<CBandSite>(pUnkOuter as _, riid as _, ppv as _);
}

impl CBandSiteBase {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_cBands = 0;
        (*this_).m_cBandsAllocated = 0;
        (*this_).m_bands = core::ptr::null_mut();
        (*this_).m_hwndRebar = core::ptr::null_mut();
        (*this_).m_dwState = 0;
        (*this_).m_dwStyle = 0;
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if (*this_).m_hwndRebar != core::ptr::null_mut() {
            DestroyWindow((*this_).m_hwndRebar);
            (*this_).m_hwndRebar = core::ptr::null_mut();
        }

        if (*this_).m_bands != core::ptr::null_mut() {
            let mut i: INT = 0;
            while i < (*this_).m_cBandsAllocated {
                if (*(*this_).m_bands.offset(i as isize)).DeskBand != core::ptr::null_mut() {
                    (*this_)._FreeBand((*this_).m_bands.offset(i as isize));
                }
                i += 1;
            }
            CoTaskMemFree((*this_).m_bands as *mut core::ffi::c_void);
            (*this_).m_bands = core::ptr::null_mut();
        }
    }
    pub unsafe fn AddBand(&mut self, punk: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut NewAllocated: LONG = 0;
        let mut NewBand: *mut BandObject = core::ptr::null_mut();
        let mut DeskBand: CComPtr<IDeskBand> = CComPtr::new();
        let mut ObjWithSite: CComPtr<IObjectWithSite> = CComPtr::new();
        let mut OleWindow: CComPtr<IOleWindow> = CComPtr::new();
        let mut WndEvtHandler: CComPtr<IWinEventHandler> = CComPtr::new();
        let mut rbi: REBARBANDINFOW = core::mem::zeroed();
        let mut hRet: HRESULT = 0;
        let mut uBand: UINT = 0;

        if punk.is_null() || (*this_).m_hwndRebar.is_null() {
            return E_FAIL;
        }

        hRet = (*punk).QueryInterface(&IID_IDeskBand, DeskBand.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hRet) != false {
            return hRet;
        }

        hRet = (*punk).QueryInterface(&IID_IObjectWithSite, ObjWithSite.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hRet) != false {
            return hRet;
        }

        hRet = (*punk).QueryInterface(&IID_IOleWindow, OleWindow.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hRet) != false {
            return hRet;
        }

        hRet = (*punk).QueryInterface(&IID_IWinEventHandler, WndEvtHandler.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hRet) != false {
            return hRet;
        }

        if (*this_).m_cBandsAllocated > (*this_).m_cBands {
            /* Search for a free band object */
            let mut i: INT = 0;
            while i < (*this_).m_cBandsAllocated {
                if (*(*this_).m_bands.offset(i as isize)).DeskBand.is_null() {
                    NewBand = (*this_).m_bands.offset(i as isize);
                    break;
                }
                i += 1;
            }
        } else if (*this_).m_cBandsAllocated > 0 {

            /* Reallocate the band object array */
            NewAllocated = (*this_).m_cBandsAllocated + 8;
            if NewAllocated > 0xFFFF {
                NewAllocated = 0xFFFF;
            }
            if NewAllocated == (*this_).m_cBandsAllocated {
                return E_OUTOFMEMORY;
            }

            NewBand = CoTaskMemAlloc(((NewAllocated as usize) * core::mem::size_of::<BandObject>()) as SIZE_T) as *mut BandObject;
            if NewBand.is_null() {
                return E_OUTOFMEMORY;
            }

            /* Copy the old array */
            memcpy(
                NewBand as *mut core::ffi::c_void,
                (*this_).m_bands as *const core::ffi::c_void,
                ((*this_).m_cBandsAllocated as usize) * core::mem::size_of::<BandObject>(),
            );

            /* Initialize the added bands */
            memset(
                NewBand.offset((*this_).m_cBandsAllocated as isize) as *mut core::ffi::c_void,
                0,
                ((NewAllocated - (*this_).m_cBandsAllocated) as usize) * core::mem::size_of::<BandObject>(),
            );

            (*this_).m_cBandsAllocated = NewAllocated;
            CoTaskMemFree((*this_).m_bands as *mut core::ffi::c_void);
            (*this_).m_bands = NewBand;
        } else {

            /* Allocate new array */
            (*this_).m_bands = CoTaskMemAlloc(((8 as usize) * core::mem::size_of::<BandObject>()) as SIZE_T) as *mut BandObject;
            if (*this_).m_bands.is_null() {
                return E_OUTOFMEMORY;
            }

            /* Initialize the added bands */
            memset(
                (*this_).m_bands as *mut core::ffi::c_void,
                0,
                (8 as usize) * core::mem::size_of::<BandObject>(),
            );

            (*this_).m_cBandsAllocated += 8;
            NewBand = (*this_).m_bands.offset(0 as isize);
        }

        (*this_).m_cBands += 1;
        (*NewBand).DeskBand = DeskBand.Detach();
        (*NewBand).OleWindow = OleWindow.Detach();
        (*NewBand).WndEvtHandler = WndEvtHandler.Detach();

        /* Create the ReBar band */
        hRet = (*ObjWithSite.Get()).SetSite((core::ptr::addr_of_mut!((*this_).__base4) as *mut IOleWindow).cast()); // static_cast<IOleWindow *>: through IDeskBarClient, the one IOleWindow base
        if hRet >= 0 {
            uBand = 0xffffffff;
            if (*this_)._UpdateBand__0(NewBand) >= 0 {
                if ((*NewBand).dbi.dwMask & DBIM_MODEFLAGS) != 0 {
                    if ((*NewBand).dbi.dwModeFlags & DBIMF_ADDTOFRONT) != 0 {
                        uBand = 0;
                    }
                }
            }

            (*this_)._BuildBandInfo(NewBand, core::ptr::addr_of_mut!(rbi));

            if ((*(*NewBand).OleWindow).GetWindow(core::ptr::addr_of_mut!(rbi.hwndChild)) >= 0)
                && !rbi.hwndChild.is_null()
            {
                rbi.fMask |= RBBIM_CHILD;
                /* (diagnostic-free; kept for structure) */
            }

            if SendMessageW(
                (*this_).m_hwndRebar,
                RB_INSERTBANDW,
                uBand as WPARAM,
                core::ptr::addr_of_mut!(rbi) as LPARAM,
            ) == 0
            {
                return E_FAIL;
            }

            hRet = ((*this_)._GetBandID(NewBand) as USHORT) as HRESULT;

            (*this_)._UpdateAllBands();
        } else {

            /* Remove the band from the ReBar control */
            (*this_)._BuildBandInfo(NewBand, core::ptr::addr_of_mut!(rbi));
            uBand = SendMessageW(
                (*this_).m_hwndRebar,
                RB_IDTOINDEX,
                rbi.wID as WPARAM,
                0,
            ) as UINT;
            if uBand != ((1 as u32).wrapping_neg() as UINT) {
                if SendMessageW(
                    (*this_).m_hwndRebar,
                    RB_DELETEBAND,
                    uBand as WPARAM,
                    0,
                ) == 0
                {
                    /* (no action) */
                }
            } else {
                ERR!("Failed to map band id to index!\n");
            }

            (*this_)._FreeBand(NewBand);

            hRet = E_FAIL;
        }

        return hRet;
    }
    pub unsafe fn EnumBands(&mut self, mut uBand: UINT, pdwBandID: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut i: DWORD = 0;

        if uBand == 0xffffffff {
            return (*this_).m_cBands as UINT as HRESULT;
        }

        if uBand >= (*this_).m_cBands as UINT {
            return E_FAIL;
        }

        while i < (*this_).m_cBandsAllocated as DWORD {
            if !(*(*this_).m_bands.add(i as usize)).DeskBand.is_null() {
                if uBand == 0 {
                    *pdwBandID = i;
                    return S_OK;
                }

                uBand -= 1;
            }
            i += 1;
        }

        return E_FAIL;
    }
    pub unsafe fn QueryBand(&mut self, dwBandID: DWORD, ppstb: *mut *mut IDeskBand, pdwState: *mut DWORD, pszName: LPWSTR, cchName: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut Band: *mut BandObject;

        Band = (*this_)._GetBandByID(dwBandID);
        if Band.is_null() {
            return E_FAIL;
        }

        if !ppstb.is_null() {
            (*(*Band).DeskBand).AddRef();
            *ppstb = (*Band).DeskBand;
        }

        if !pdwState.is_null() {
            *pdwState = 0;
        }

        if !pszName.is_null() && cchName > 0 {
            *pszName.offset(0 as isize) = 0;
        }
        return S_OK;
    }
    pub unsafe fn SetBandState(&mut self, dwBandID: DWORD, dwMask: DWORD, dwState: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut Band: *mut BandObject;

        Band = (*this_)._GetBandByID(dwBandID);
        if Band.is_null() {
            return E_FAIL;
        }

        return E_NOTIMPL;
    }
    pub unsafe fn RemoveBand(&mut self, dwBandID: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut Band: *mut BandObject;
        let mut uBand: UINT;

        if (*this_).m_hwndRebar.is_null() {
            return E_FAIL;
        }

        Band = (*this_)._GetBandByID(dwBandID);
        if Band.is_null() {
            return E_FAIL;
        }

        uBand = SendMessageW((*this_).m_hwndRebar, RB_IDTOINDEX, (*this_)._GetBandID(Band) as WPARAM, 0) as UINT;
        if uBand != (-(1 as i32)) as UINT {
            if SendMessageW((*this_).m_hwndRebar, RB_DELETEBAND, uBand as WPARAM, 0) == 0 {
            }
        } else {
            ERR!("Could not map band id to index!\n");
        }

        (*this_)._FreeBand(Band);
        return S_OK;
    }
    pub unsafe fn GetBandObject(&mut self, dwBandID: DWORD, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut Band: *mut BandObject;

        Band = (*this_)._GetBandByID(dwBandID);
        if Band.is_null()
        {
            *ppv = core::ptr::null_mut();
            return E_FAIL;
        }

        return (*(*Band).DeskBand).QueryInterface(riid, ppv);
    }
    pub unsafe fn SetBandSiteInfo(&mut self, pbsinfo: *const BANDSITEINFO) -> HRESULT {
        let this_: *mut Self = self;
        if pbsinfo.is_null() {
            return E_INVALIDARG;
        }

        if ((*pbsinfo).dwMask & BSIM_STATE) != 0 {
            (*this_).m_dwState = (*pbsinfo).dwState;
        }
        if ((*pbsinfo).dwMask & BSIM_STYLE) != 0 {
            (*this_).m_dwStyle = (*pbsinfo).dwStyle;
        }

        (*this_)._UpdateAllBands();
        return S_OK;
    }
    pub unsafe fn GetBandSiteInfo(&mut self, pbsinfo: *mut BANDSITEINFO) -> HRESULT {
        let this_: *mut Self = self;
        if pbsinfo.is_null() {
            return E_INVALIDARG;
        }

        if (*pbsinfo).dwMask & BSIM_STATE != 0 {
            (*pbsinfo).dwState = (*this_).m_dwState;
        }
        if (*pbsinfo).dwMask & BSIM_STYLE != 0 {
            (*pbsinfo).dwStyle = (*this_).m_dwStyle;
        }

        return S_OK;
    }
    pub unsafe fn OnWinEvent(&mut self, mut hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, plrResult: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        let mut Band: *mut BandObject;

        if !plrResult.is_null() {
            *plrResult = 0;
        }
        if (*this_).m_hwndRebar == core::ptr::null_mut() {
            return E_FAIL;
        }

        if uMsg == WM_CONTEXTMENU {
            let hr: HRESULT = (*this_)._OnContextMenu(hWnd, uMsg, wParam, lParam, plrResult);
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }

            return S_OK;
        } else if uMsg == WM_COMMAND && lParam != 0 {
            hWnd = lParam as HWND;
        } else if uMsg == WM_NOTIFY {
            let pnmhdr: *mut NMHDR = lParam as *mut NMHDR;
            if (*pnmhdr).hwndFrom != (*this_).m_hwndRebar {
                hWnd = (*pnmhdr).hwndFrom;
            } else {
                let mut i: i32 = 0;
                while i < (*this_).m_cBandsAllocated {
                    if (*(*this_).m_bands.offset(i as isize)).WndEvtHandler != core::ptr::null_mut()
                        && (*(*this_).m_bands.offset(i as isize)).OleWindow != core::ptr::null_mut()
                    {
                        let mut hwndBand: HWND = core::mem::zeroed();
                        if ((*(*(*this_).m_bands.offset(i as isize)).OleWindow).GetWindow(core::ptr::addr_of_mut!(hwndBand))) >= 0 {
                            (*(*(*this_).m_bands.offset(i as isize)).WndEvtHandler).OnWinEvent(hwndBand, uMsg, wParam, lParam, plrResult);
                        }
                    }
                    i += 1;
                }
                return S_OK;
            }
        }

        Band = (*this_)._GetBandFromHwnd(hWnd);
        if Band != core::ptr::null_mut() {
            return (*(*Band).WndEvtHandler).OnWinEvent(hWnd, uMsg, wParam, lParam, plrResult);
        }

        return E_FAIL;
    }
    pub unsafe fn IsWindowOwner(&mut self, hWnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        let mut Band: *mut BandObject;

        if (*this_).m_hwndRebar.is_null() {
            return E_FAIL;
        }

        Band = (*this_)._GetBandFromHwnd(hWnd);
        if !Band.is_null() {
            return S_OK;
        }

        return S_FALSE;
    }
    pub unsafe fn GetWindow(&mut self, phWnd: *mut HWND) -> HRESULT {
        let this_: *mut Self = self;
        *phWnd = (*this_).m_hwndRebar;
        if (*this_).m_hwndRebar != core::ptr::null_mut() {
            return S_OK;
        }

        return E_FAIL;
    }
    pub unsafe fn ContextSensitiveHelp(&mut self, fEnterMode: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // FIXME("(%p, %d)\n", this_, fEnterMode);
        E_NOTIMPL
    }
    pub unsafe fn SetDeskBarSite(&mut self, pUnk: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut hWndParent: HWND = core::mem::zeroed();
        let mut hRet: HRESULT = 0;
        let mut style: DWORD = 0;

        (*this_).m_site = CComPtr::null();

        hRet = (*pUnk).QueryInterface(&IID_IOleWindow, (*this_).m_site.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hRet) {
            return E_FAIL;
        }

        hRet = (*(*this_).m_site.Get()).GetWindow(core::ptr::addr_of_mut!(hWndParent));
        if FAILED_UNEXPECTEDLY!(hRet) {
            return E_FAIL;
        }

        style = WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN | RBS_VARHEIGHT | RBS_AUTOSIZE |
            RBS_BANDBORDERS | CCS_NODIVIDER | /*CCS_NORESIZE |*/ CCS_NOPARENTALIGN;

        (*this_).m_hwndRebar = CreateWindowExW(WS_EX_TOOLWINDOW,
                                       (REBARCLASSNAMEW).as_ptr(),
                                       core::ptr::null_mut(),
                                       style,
                                       0, 0, 0, 0,
                                       hWndParent,
                                       core::ptr::null_mut(),
                                       _AtlBaseModule.GetModuleInstance(),
                                       core::ptr::null_mut());
        if (*this_).m_hwndRebar.is_null() {
            (*this_).m_site = CComPtr::null();

            return E_FAIL;
        }

        return S_OK;
    }
    pub unsafe fn SetModeDBC(&mut self, dwMode: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut dwStyle: LONG;
        let mut dwPrevStyle: LONG;

        if (*this_).m_hwndRebar == core::ptr::null_mut() {
            return E_FAIL;
        }

        dwPrevStyle = GetWindowLongPtr((*this_).m_hwndRebar, GWL_STYLE) as LONG;
        dwStyle = dwPrevStyle;
        if dwMode & DBIF_VIEWMODE_VERTICAL != 0 {
            dwStyle |= (CCS_VERT as i32);
        }

        if dwMode & !DBIF_VIEWMODE_VERTICAL != 0 {
            FIXME!("IDeskBarClient::SetModeDBC() unhandled modes: %x\n", dwStyle & (!DBIF_VIEWMODE_VERTICAL) as i32);
        }

        if dwStyle != dwPrevStyle {
            SetWindowLongPtr((*this_).m_hwndRebar, GWL_STYLE, (dwPrevStyle) as LONG_PTR);
        }

        return S_OK;
    }
    pub unsafe fn UIActivateDBC(&mut self, dwState: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_hwndRebar.is_null() {
            return E_FAIL;
        }

        ShowWindow((*this_).m_hwndRebar, if (dwState & DBC_SHOW) != 0 { (SW_SHOW as i32) } else { (SW_HIDE as i32) });
        //FIXME: Properly notify bands?
        return S_OK;
    }
    pub unsafe fn GetSize(&mut self, unknown1: DWORD,
        unknown2: LPRECT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // FIXME("(%p, %x, %p)\n", this_, unknown1, unknown2);
        E_NOTIMPL
    }
    pub unsafe fn QueryStatus(&mut self, pguidCmdGroup: *const GUID,
        cCmds: ULONG,
        prgCmds: *mut OLECMD,
        pCmdText: *mut OLECMDTEXT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // FIXME("(%p, %p, %u, %p, %p)\n", this_, pguidCmdGroup, cCmds, prgCmds, pCmdText);
        E_NOTIMPL
    }
    pub unsafe fn Exec(&mut self, pguidCmdGroup: *const GUID, nCmdID: DWORD, nCmdExecOpt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut hRet: HRESULT = S_OK;

        if (*this_).m_hwndRebar == core::ptr::null_mut() {
            return E_FAIL;
        }

        if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(IID_IDeskBand)) != false {
            match nCmdID {
                DBID_BANDINFOCHANGED => {
                    if pvaIn == core::ptr::null_mut() {
                        hRet = (*this_)._UpdateAllBands();
                    } else {
                        /* Update a single band */
                        if (*pvaIn).n1.n2.vt == (VT_I4 as u16) {
                            hRet = (*this_)._UpdateBand__1(((*pvaIn).n1.n2.n3.lVal) as DWORD);
                        } else {
                            hRet = E_FAIL;
                        }
                    }
                }

                DBID_SHOWONLY | DBID_MAXIMIZEBAND | DBID_PUSHCHEVRON => {
                    FIXME!("IOleCommandTarget::Exec(): Unsupported command ID %d\n", nCmdID);
                    return E_NOTIMPL;
                }
                _ => {
                    return E_FAIL;
                }
            }
            return hRet;
        } else {
            WARN!("IOleCommandTarget::Exec(): Unsupported command group GUID\n");
        }

        return E_NOTIMPL;
    }
    pub unsafe fn UIActivateIO(&mut self, fActivate: BOOL,
        lpMsg: LPMSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn HasFocusIO(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn TranslateAcceleratorIO(&mut self, lpMsg: LPMSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnFocusChangeIS(&mut self, paramC: *mut IUnknown,
        param10: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        return E_NOTIMPL;
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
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
    pub unsafe fn DragEnter(&mut self, pDataObj: *mut IDataObject,
        grfKeyState: DWORD,
        pt: POINTL,
        pdwEffect: *mut DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn DragOver(&mut self, grfKeyState: DWORD,
        pt: POINTL,
        pdwEffect: *mut DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn DragLeave(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Drop(&mut self, pDataObj: *mut IDataObject,
        grfKeyState: DWORD,
        pt: POINTL,
        pdwEffect: *mut DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn LoadFromStreamBS(&mut self, arg0: *mut IStream, arg1: &GUID, arg2: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        return E_NOTIMPL;
    }
    pub unsafe fn SaveToStreamBS(&mut self, arg0: *mut IUnknown,
        arg1: *mut IStream,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _GetBandID(&mut self, Band: *mut BandObject) -> UINT {
        let this_: *mut Self = self;
        return Band.offset_from((*this_).m_bands) as UINT;
    }
    pub unsafe fn _GetBandByID(&mut self, dwBandID: DWORD) -> *mut BandObject {
        let this_: *mut Self = self;
        if (dwBandID as LONG) >= (*this_).m_cBandsAllocated {
            return core::ptr::null_mut();
        }

        if (*(*this_).m_bands.add(dwBandID as usize)).DeskBand.is_null() {
            return core::ptr::null_mut();
        }

        return (*this_).m_bands.add(dwBandID as usize);
    }
    pub unsafe fn _FreeBand(&mut self, Band: *mut BandObject) {
        let this_: *mut Self = self;
        ATLASSERT!(!(*Band).DeskBand.is_null());
        ATLASSERT!(!(*Band).OleWindow.is_null());
        ATLASSERT!(!(*Band).WndEvtHandler.is_null());
        (*(*Band).DeskBand).Release();
        (*(*Band).OleWindow).Release();
        (*(*Band).WndEvtHandler).Release();
        memset(Band as *mut core::ffi::c_void, 0, core::mem::size_of::<BandObject>());
        (*this_).m_cBands -= 1;
    }
    pub unsafe fn _GetViewMode(&mut self) -> DWORD {
        let this_: *mut Self = self;
        let mut dwStyle: DWORD;

        /* FIXME: What about DBIF_VIEWMODE_FLOATING and DBIF_VIEWMODE_TRANSPARENT? */
        dwStyle = (GetWindowLongPtr((*this_).m_hwndRebar, GWL_STYLE)) as DWORD;

        if dwStyle & CCS_VERT != 0 {
            return DBIF_VIEWMODE_VERTICAL;
        } else {
            return DBIF_VIEWMODE_NORMAL;
        }
    }
    pub unsafe fn _BuildBandInfo(&mut self, Band: *mut BandObject, prbi: *mut REBARBANDINFOW) {
        let this_: *mut Self = self;
        ZeroMemory!(prbi as *mut core::ffi::c_void, core::mem::size_of::<REBARBANDINFOW>());
        (*prbi).cbSize = core::mem::size_of::<REBARBANDINFOW>() as UINT;

        (*prbi).fMask = RBBIM_ID;
        (*prbi).wID = (*this_)._GetBandID(Band);

        if (*Band).dbi.dwMask & DBIM_MINSIZE != 0
        {
            (*prbi).fMask |= RBBIM_CHILDSIZE;
            (*prbi).cxMinChild = (*Band).dbi.ptMinSize.x as _;
            (*prbi).cyMinChild = (*Band).dbi.ptMinSize.y as _;
        }

        if (*Band).dbi.dwMask & DBIM_MAXSIZE != 0
        {
            (*prbi).fMask |= RBBIM_CHILDSIZE;
            (*prbi).cyMaxChild = (*Band).dbi.ptMaxSize.y as _;
        }

        if ((*Band).dbi.dwMask & (DBIM_INTEGRAL | DBIM_MODEFLAGS)) == (DBIM_INTEGRAL | DBIM_MODEFLAGS) &&
            ((*Band).dbi.dwModeFlags & DBIMF_VARIABLEHEIGHT != 0)
        {
            (*prbi).fMask |= RBBIM_CHILDSIZE;
            (*prbi).cyIntegral = (*Band).dbi.ptIntegral.y as _;
        }

        if (*Band).dbi.dwMask & DBIM_ACTUAL != 0
        {
            (*prbi).fMask |= RBBIM_IDEALSIZE | RBBIM_SIZE | RBBIM_CHILDSIZE;
            (*prbi).cxIdeal = (*Band).dbi.ptActual.x as _;
            (*prbi).cx = (*Band).dbi.ptActual.x as _;
            (*prbi).cyChild = (*Band).dbi.ptActual.y as _;
        }

        if (*Band).dbi.dwMask & DBIM_TITLE != 0
        {
            (*prbi).fMask |= RBBIM_TEXT;
            (*prbi).lpText = (*Band).dbi.wszTitle.as_mut_ptr();
            (*prbi).cch = wcslen((*Band).dbi.wszTitle.as_ptr()) as UINT;
        }

        if (*Band).dbi.dwMask & DBIM_MODEFLAGS != 0
        {
            (*prbi).fMask |= RBBIM_STYLE;

            if (*Band).dbi.dwModeFlags & DBIMF_FIXED != 0
                { (*prbi).fStyle |= RBBS_FIXEDSIZE | RBBS_NOGRIPPER; }
            if (*Band).dbi.dwModeFlags & DBIMF_FIXEDBMP != 0
                { (*prbi).fStyle |= RBBS_FIXEDBMP; }
            if (*Band).dbi.dwModeFlags & DBIMF_VARIABLEHEIGHT != 0
                { (*prbi).fStyle |= RBBS_VARIABLEHEIGHT; }
            if (*Band).dbi.dwModeFlags & DBIMF_DEBOSSED != 0
                { (*prbi).fStyle |= RBBS_CHILDEDGE; }
            if (*Band).dbi.dwModeFlags & DBIMF_USECHEVRON != 0
                { (*prbi).fStyle |= RBBS_USECHEVRON; }
            if (*Band).dbi.dwModeFlags & DBIMF_BREAK != 0
                { (*prbi).fStyle |= RBBS_BREAK; }
            if (*Band).dbi.dwModeFlags & DBIMF_TOPALIGN != 0
                { (*prbi).fStyle |= RBBS_TOPALIGN; }
            if ((*Band).dbi.dwModeFlags & DBIMF_NOGRIPPER != 0) || ((*this_).m_dwStyle & BSIS_NOGRIPPER != 0)
                { (*prbi).fStyle |= RBBS_NOGRIPPER; }
            if ((*Band).dbi.dwModeFlags & DBIMF_ALWAYSGRIPPER != 0) || ((*this_).m_dwStyle & BSIS_ALWAYSGRIPPER != 0)
                { (*prbi).fStyle |= RBBS_GRIPPERALWAYS; }
        }

        if (*Band).bHiddenTitle != 0 || ((*this_).m_dwStyle & BSIS_NOCAPTION != 0)
        {
            (*prbi).fMask |= RBBIM_STYLE;
            (*prbi).fStyle |= RBBS_HIDETITLE;
        }

        if ((*Band).dbi.dwMask & (DBIM_BKCOLOR | DBIM_MODEFLAGS)) == (DBIM_BKCOLOR | DBIM_MODEFLAGS) &&
            ((*Band).dbi.dwModeFlags & DBIMF_BKCOLOR != 0)
        {
            (*prbi).fMask |= RBBIM_COLORS;
            (*prbi).clrFore = (COLOR_WINDOWTEXT + 1) as COLORREF;
            (*prbi).clrBack = (*Band).dbi.crBkgnd as _;
        }
    }
    pub unsafe fn _UpdateBand__0(&mut self, Band: *mut BandObject) -> HRESULT {
        let this_: *mut Self = self;
        let mut rbi: REBARBANDINFOW = core::mem::zeroed();
        let mut dwViewMode: DWORD;
        let mut uBand: UINT;
        let mut hRet: HRESULT;

        ZeroMemory!(
            core::ptr::addr_of_mut!((*Band).dbi) as *mut core::ffi::c_void,
            core::mem::size_of::<DESKBANDINFO>(),
        );
        (*Band).dbi.dwMask = DBIM_MINSIZE | DBIM_MAXSIZE | DBIM_INTEGRAL |
            DBIM_ACTUAL | DBIM_TITLE | DBIM_MODEFLAGS | DBIM_BKCOLOR;

        dwViewMode = (*this_)._GetViewMode();

        hRet = (*(*Band).DeskBand).GetBandInfo(
            ((*this_)._GetBandID(Band)) as DWORD,
            dwViewMode,
            core::ptr::addr_of_mut!((*Band).dbi),
        );
        if hRet >= 0 {
            (*this_)._BuildBandInfo(Band, core::ptr::addr_of_mut!(rbi));
            if ((*(*Band).OleWindow).GetWindow(core::ptr::addr_of_mut!(rbi.hwndChild)) >= 0)
                && !rbi.hwndChild.is_null()
            {
                rbi.fMask |= RBBIM_CHILD;
            }

            uBand = SendMessageW(
                (*this_).m_hwndRebar,
                RB_IDTOINDEX,
                rbi.wID as WPARAM,
                0,
            ) as UINT;
            if uBand != (1 as UINT).wrapping_neg() {
                if SendMessageW(
                    (*this_).m_hwndRebar,
                    RB_SETBANDINFOW,
                    uBand as WPARAM,
                    core::ptr::addr_of_mut!(rbi) as LPARAM,
                ) == 0
                {
                    // empty
                }
            } else {
                WARN!("Failed to map rebar band id to index!\n");
            }
        }

        return hRet;
    }
    pub unsafe fn _UpdateAllBands(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut i: LONG;
        let mut hRet: HRESULT;

        i = 0;
        while i < (*this_).m_cBandsAllocated {
            if !(*(*this_).m_bands.offset(i as isize)).DeskBand.is_null() {
                hRet = (*this_)._UpdateBand__0((*this_).m_bands.offset(i as isize));
                if FAILED_UNEXPECTEDLY!(hRet) {
                    return hRet;
                }
            }
            i += 1;
        }

        return S_OK;
    }
    pub unsafe fn _UpdateBand__1(&mut self, dwBandID: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut Band: *mut BandObject;

        Band = (*this_)._GetBandByID(dwBandID);
        if Band.is_null() {
            return E_FAIL;
        }

        return (*this_)._UpdateBand__0(Band);
    }
    pub unsafe fn _GetBandFromHwnd(&mut self, hwnd: HWND) -> *mut BandObject {
        let this_: *mut Self = self;
        let mut hRet: HRESULT = 0;
        let mut hWndBand: HWND = core::ptr::null_mut();
        let mut i: LONG = 0;

        i = 0;
        while i < (*this_).m_cBandsAllocated {
            if !(*(*this_).m_bands.offset(i as isize)).DeskBand.is_null() {

                hWndBand = core::ptr::null_mut();
                hRet = (*(*(*this_).m_bands.offset(i as isize)).OleWindow).GetWindow(core::ptr::addr_of_mut!(hWndBand));
                if ((hRet) >= 0) && hWndBand == hwnd {
                    return (*this_).m_bands.offset(i as isize);
                }
            }
            i += 1;
        }

        core::ptr::null_mut()
    }
    pub unsafe fn _IsBandDeletable(&mut self, dwBandID: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut pbs: CComPtr<IBandSite> = CComPtr::new();

        /* Use QueryInterface so that we get the outer object in case we have one */
        let mut hr: HRESULT = (*this_).QueryInterface(&IID_IBandSite, pbs.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return hr;
        }

        let mut dwState: DWORD = 0;
        hr = (*pbs.Get()).QueryBand(
            dwBandID,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(dwState),
            core::ptr::null_mut(),
            0,
        );
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return hr;
        }

        if (dwState & BSSF_UNDELETEABLE) != 0 {
            return S_FALSE;
        } else {
            return S_OK;
        }
    }
    pub unsafe fn _OnContextMenu(&mut self, hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, plrResult: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        /* Find the index fo the band that was clicked */
        let mut x: i32 = GET_X_LPARAM!(lParam);
        let mut y: i32 = GET_Y_LPARAM!(lParam);

        let mut htInfo: RBHITTESTINFO = core::mem::zeroed();
        htInfo.pt.x = x;
        htInfo.pt.y = y;
        ScreenToClient((*this_).m_hwndRebar, core::ptr::addr_of_mut!(htInfo.pt));
        let mut iBand: i32 = (SendMessageW((*this_).m_hwndRebar, RB_HITTEST, 0, core::ptr::addr_of_mut!(htInfo) as LPARAM)) as i32;
        if iBand < 0 {
            /* FIXME: what to do here? */
            return S_OK;
        }

        /* Now get the id of the band that was clicked */
        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();
        bandInfo.cbSize = core::mem::size_of::<REBARBANDINFOW>() as UINT;
        bandInfo.fMask = RBBIM_ID;
        SendMessageW((*this_).m_hwndRebar, RB_GETBANDINFOW, (htInfo.iBand) as WPARAM, core::ptr::addr_of_mut!(bandInfo) as LPARAM);

        /* Finally get the band */
        let mut dwBandID: DWORD = bandInfo.wID;
        let mut Band: *mut BandObject = (*this_)._GetBandByID(dwBandID);
        if Band == core::ptr::null_mut() {
            return E_FAIL;
        }

        let mut hMenu: HMENU = CreatePopupMenu();
        if hMenu == core::ptr::null_mut() {
            return E_OUTOFMEMORY;
        }

        /* Try to load the menu of the band */
        let mut idBandLast: UINT = 0;
        let mut pcm: CComPtr<IContextMenu> = CComPtr::new();
        let mut hr: HRESULT = (*(*Band).DeskBand).QueryInterface(&IID_IContextMenu, pcm.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr >= 0 {
            hr = (*pcm.Get()).QueryContextMenu(hMenu, 0, 0, UINT_MAX, CMF_NORMAL);
            if hr >= 0 {
                idBandLast = HRESULT_CODE!(hr) as UINT;
            }
        }

        if ((*this_).m_dwStyle & BSIS_LOCKED) == 0 {
            /* Load the static part of the menu */
            let mut hMenuStatic: HMENU = LoadMenuW(GetModuleHandleW(CPP_COM_WSTR_270E4598E104.as_ptr()), MAKEINTRESOURCEW!(IDM_BAND_MENU));

            if hMenuStatic != core::ptr::null_mut() {
                Shell_MergeMenus(hMenu, hMenuStatic, UINT_MAX, 0, UINT_MAX, MM_DONTREMOVESEPS | MM_SUBMENUSHAVEIDS);

                DestroyMenu(hMenuStatic);

                hr = (*this_)._IsBandDeletable(dwBandID);
                if FAILED_UNEXPECTEDLY!(hr) {
                    return hr;
                }

                /* Remove the close item if it is not deletable */
                if hr == S_FALSE || ((*Band).dbi.dwModeFlags & DBIMF_UNDELETEABLE) != 0 {
                    DeleteMenu(hMenu, IDM_BAND_CLOSE, MF_BYCOMMAND);
                }

                if ((*Band).dbi.dwMask & DBIM_TITLE) == 0 {
                    DeleteMenu(hMenu, IDM_BAND_TITLE, MF_BYCOMMAND);
                } else {
                    CheckMenuItem(hMenu, IDM_BAND_TITLE, if (*Band).bHiddenTitle != 0 { MF_UNCHECKED } else { MF_CHECKED });
                }
            }
        }

        /* TODO: Query the menu of our site */

        let mut uCommand: UINT = (TrackPopupMenuEx(hMenu, TPM_RETURNCMD, x, y, (*this_).m_hwndRebar, core::ptr::null_mut())) as UINT;
        if uCommand < idBandLast {
            let mut cmi: CMINVOKECOMMANDINFO = core::mem::zeroed();
            cmi.cbSize = core::mem::size_of::<CMINVOKECOMMANDINFO>() as UINT;
            cmi.fMask = 0;
            cmi.hwnd = (*this_).m_hwndRebar;
            cmi.lpVerb = MAKEINTRESOURCEA!(uCommand);
            hr = (*pcm.Get()).InvokeCommand(core::ptr::addr_of_mut!(cmi));
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
        } else {
            if uCommand == IDM_BAND_TITLE {
                (*Band).bHiddenTitle = if (*Band).bHiddenTitle != 0 { 0 } else { 1 };

                hr = (*this_)._UpdateBand__1(dwBandID);
                if FAILED_UNEXPECTEDLY!(hr) {
                    return hr;
                }
            } else if uCommand == IDM_BAND_CLOSE {
                hr = (*this_).RemoveBand(dwBandID);
                if FAILED_UNEXPECTEDLY!(hr) {
                    return hr;
                }
            }
        }

        return S_OK;
    }
}
