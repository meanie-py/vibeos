use crate::prelude::*;
use crate::shellbars::CBandSite_h_h::_ILIsDesktop;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_270E4598E104: [WCHAR; 13] = [0x0062, 0x0072, 0x006F, 0x0077, 0x0073, 0x0065, 0x0075, 0x0069, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static CPP_COM_WSTR_82DB442E7A60: [WCHAR; 5] = [0x006F, 0x0070, 0x0065, 0x006E, 0x0000];

use core::ffi::c_void;














































#[no_mangle]
pub unsafe extern "system" fn RSHELL_CISFBand_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorIid!(CISFBand, riid, ppv);
}

impl CISFBand {
    pub unsafe fn RegisterChangeNotify(&mut self, bRegister: BOOL) -> BOOL {
        let this_: *mut Self = self;
        if bRegister != 0 {
            if (*this_).m_pidl.is_null() {
                return (FALSE) as BOOL;
            }
            let mut entry = SHChangeNotifyEntry { pidl: (*this_).m_pidl.Get() as *const ITEMIDLIST, fRecursive: (FALSE as i32) };
            (*this_).m_uChangeNotify = SHChangeNotifyRegister((*this_).__base0.m_hWnd, (SHCNRF_ShellLevel | SHCNRF_NewDelivery) as i32,
                                                     SHCNE_WATCH, WM_ISFBAND_CHANGE_NOTIFY,
                                                     1, &mut entry as *mut SHChangeNotifyEntry);
            return ((*this_).m_uChangeNotify != 0) as BOOL;
        } else {
            if (*this_).m_uChangeNotify != 0 {
                SHChangeNotifyDeregister((*this_).m_uChangeNotify);
                (*this_).m_uChangeNotify = 0;
                return (TRUE) as BOOL;
            }
            return (FALSE) as BOOL;
        }
    }
    pub unsafe fn AddToolbarButtons(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut pEnum: CComPtr<IEnumIDList> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_pISF.Get()).EnumObjects(0 as HWND, SHCONTF_FOLDERS | SHCONTF_NONFOLDERS, pEnum.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
        let mut iItem: INT = 0;
        while (*pEnum.Get()).Next(1, core::ptr::addr_of_mut!(pidl), core::ptr::null_mut()) == S_OK {
            let mut strret: STRRET = core::mem::zeroed();
            hr = (*(*this_).m_pISF.Get()).GetDisplayNameOf(pidl, SHGDN_NORMAL, core::ptr::addr_of_mut!(strret));

            let mut szText: [u16; MAX_PATH as usize] = [0u16; MAX_PATH as usize];
            if FAILED_UNEXPECTEDLY!(hr) {
                szText[0 as usize] = UNICODE_NULL as u16;
            } else {
                StrRetToBufW(core::ptr::addr_of_mut!(strret), pidl, szText.as_mut_ptr(), _countof!(szText) as UINT);
            }

            let iImage: INT = SHMapPIDLToSystemImageListIndex((*this_).m_pISF.Get(), pidl, core::ptr::null_mut());
            let tb = TBBUTTON {
                iBitmap: iImage,
                idCommand: iItem,
                fsState: TBSTATE_ENABLED as BYTE,
                fsStyle: BTNS_AUTOSIZE as BYTE,
                bReserved: unsafe { ::core::mem::zeroed() },
                dwData: pidl as DWORD_PTR,
                iString: szText.as_ptr() as INT_PTR,
            };
            (*this_).__base0.SendMessageW__0(TB_INSERTBUTTONW, iItem as WPARAM, core::ptr::addr_of!(tb) as LPARAM);
            iItem += 1;
        }

        (*this_).__base0.SendMessageW__0(TB_AUTOSIZE, 0, 0);
        (*this_).BandInfoChanged()
    }
    pub unsafe fn DeleteToolbarButtons(&mut self) {
        let this_: *mut Self = self;
        // Assumption: Deleting a button causes the remaining buttons to shift,
        // so the next button always appears at index 0. This ensures the loop
        // progresses and avoids infinite loops.
        let mut tb: TBBUTTON = core::mem::zeroed();
        while (*this_).__base0.SendMessageW__0(TB_GETBUTTON, 0, core::ptr::addr_of_mut!(tb) as LPARAM) != 0
        {
            CoTaskMemFree((tb.dwData as LPITEMIDLIST).cast());
            (*this_).__base0.SendMessageW__0(TB_DELETEBUTTON, 0, 0);
        }
    }
    pub unsafe fn RefreshToolbar(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).DeleteToolbarButtons();
        return (*this_).AddToolbarButtons();
    }
    pub unsafe fn SetImageListIconSize(&mut self, bSmall: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_bSmallIcon = bSmall;

        let mut piml: CComPtr<IImageList> = CComPtr::new();
        let mut hr: HRESULT = SHGetImageList(
            (if bSmall != 0 { (SHIL_SMALL as i32) } else { (SHIL_LARGE as i32) }),
            &IID_IImageList,
            piml.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return hr;
        }

        (*this_).__base0.SendMessageW__0(
            TB_SETIMAGELIST,
            0,
            piml.Detach() as LPARAM,
        );
        return S_OK;
    }
    pub unsafe fn BandInfoChanged(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_Site.is_null() {
            return S_OK;
        }
        let hr: HRESULT = IUnknown_Exec((*this_).m_Site.Get(), &IID_IDeskBand, DBID_BANDINFOCHANGED, 0, core::ptr::null_mut(), core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        return S_OK;
    }
    pub unsafe fn ShowHideText(&mut self, bShow: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        // NOTE: TBSTYLE_EX_MIXEDBUTTONS hides non-BTNS_SHOWTEXT buttons' text.
        (*this_).m_bShowText = bShow;
        (*this_).__base0.SendMessageW__0(TB_SETEXTENDEDSTYLE, 0, (if bShow != 0 { 0 } else { TBSTYLE_EX_MIXEDBUTTONS }) as LPARAM);
        return S_OK;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).m_BandID = 0;
        (*this_).m_uChangeNotify = 0;
        (*this_).m_bShowText = (TRUE as i32);
        (*this_).m_bSmallIcon = (TRUE as i32);
        (*this_).m_QLaunch = (FALSE as i32);
        {
        }
    }
    pub unsafe fn CreateSimpleToolbar(&mut self, hWndParent: HWND) -> HRESULT {
        let this_: *mut Self = self;
        // Create the toolbar.
        let style: DWORD = WS_CHILD | TBSTYLE_FLAT | TBSTYLE_LIST | CCS_NORESIZE | CCS_NODIVIDER;
        let hwndToolbar: HWND = CreateWindowExW(0, (TOOLBARCLASSNAMEW).as_ptr(), core::ptr::null_mut(), style, 0, 0, 0, 0,
                                             hWndParent, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
        if hwndToolbar.is_null() {
            return E_FAIL;
        }

        (*this_).SubclassWindow(hwndToolbar);
        ATLASSERT!((*this_).__base0.m_hWnd);

        (*this_).ShowHideText((*this_).m_bShowText);
        (*this_).SetImageListIconSize((*this_).m_bSmallIcon);

        return (*this_).AddToolbarButtons();
    }
    pub unsafe fn ContainsWindow__body(&mut self, hWnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        if hWnd == (*this_).__base0.m_hWnd || (((*this_).__base0.IsChild(hWnd)) != 0) {
            return S_OK;
        }

        return S_FALSE;
    }
    pub unsafe fn GetSite(&mut self, riid: &IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let hr: HRESULT;
        if !(*this_).m_Site.is_null() {
            hr = (*(*this_).m_Site.Get()).QueryInterface(riid, ppvSite);
            if hr < 0 { return hr; }
        }

        *ppvSite = core::ptr::null_mut();
        return E_FAIL;
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        let mut hwndParent: HWND = core::mem::zeroed();

        hr = IUnknown_GetWindow(pUnkSite, core::ptr::addr_of_mut!(hwndParent));
        if hr < 0 {
            return hr;
        }
        (*this_).m_Site.assign(pUnkSite);

        hr = (*this_).CreateSimpleToolbar(hwndParent);
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return hr;
        }

        (*this_).RegisterChangeNotify((TRUE) as BOOL);
        return S_OK;
    }
    pub unsafe fn GetWindow(&mut self, phwnd: *mut HWND) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).__base0.m_hWnd.is_null() {
            return E_FAIL;
        }
        if phwnd.is_null() {
            return E_POINTER;
        }
        *phwnd = (*this_).__base0.m_hWnd;

        return S_OK;
    }
    pub unsafe fn ContextSensitiveHelp(&mut self, fEnterMode: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn ShowDW(&mut self, bShow: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        if !(*this_).__base0.m_hWnd.is_null() {
            (*this_).__base0.ShowWindow(if bShow != 0 { (SW_SHOW as i32) } else { (SW_HIDE as i32) });
            return S_OK;
        }

        return E_FAIL;
    }
    pub unsafe fn CloseDW(&mut self, dwReserved: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if !(*this_).__base0.m_hWnd.is_null() {
            (*this_).__base0.DestroyWindow();
            return S_OK;
        }

        return E_FAIL;
    }
    pub unsafe fn ResizeBorderDW(&mut self, prcBorder: LPCRECT,
        punkToolbarSite: *mut IUnknown,
        fReserved: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetBandInfo(&mut self, dwBandID: DWORD, dwViewMode: DWORD, pdbi: *mut DESKBANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        if !(*this_).__base0.m_hWnd.is_null() && !pdbi.is_null() {
            (*this_).m_BandID = dwBandID;

            let mut actualRect: RECT = core::mem::zeroed();
            let mut actualSize: POINTL = core::mem::zeroed();
            let mut idealSize: POINTL = core::mem::zeroed();
            let mut maxSize: POINTL = core::mem::zeroed();
            let mut itemSize: POINTL = core::mem::zeroed();

            (*this_).__base0.GetWindowRect(core::ptr::addr_of_mut!(actualRect));
            actualSize.x = actualRect.right - actualRect.left;
            actualSize.y = actualRect.bottom - actualRect.top;

            // Obtain the ideal size, to be used as min and max
            CWindow::SendMessageW__1((*this_).__base0.m_hWnd, TB_AUTOSIZE, 0, 0);
            CWindow::SendMessageW__1((*this_).__base0.m_hWnd, TB_GETMAXSIZE, 0, core::ptr::addr_of_mut!(maxSize) as LPARAM);

            idealSize = maxSize;
            CWindow::SendMessageW__1((*this_).__base0.m_hWnd, TB_GETIDEALSIZE, (FALSE) as WPARAM, core::ptr::addr_of_mut!(idealSize) as LPARAM);

            // Obtain the button size, to be used as the integral size
            let size: DWORD = (CWindow::SendMessageW__1((*this_).__base0.m_hWnd, TB_GETBUTTONSIZE, 0, 0)) as DWORD;
            itemSize.x = GET_X_LPARAM!(size as LPARAM);
            itemSize.y = GET_Y_LPARAM!(size as LPARAM);

            if (*pdbi).dwMask & DBIM_MINSIZE != 0 {
                if (*this_).m_QLaunch != 0 {
                    (*pdbi).ptMinSize.x = idealSize.x;
                } else {
                    (*pdbi).ptMinSize.x = -1;
                }
                (*pdbi).ptMinSize.y = idealSize.y;
            }
            if (*pdbi).dwMask & DBIM_MAXSIZE != 0 {
                (*pdbi).ptMaxSize = maxSize;
            }
            if (*pdbi).dwMask & DBIM_INTEGRAL != 0 {
                (*pdbi).ptIntegral = itemSize;
            }
            if (*pdbi).dwMask & DBIM_ACTUAL != 0 {
                (*pdbi).ptActual = actualSize;
            }
            if (*pdbi).dwMask & DBIM_TITLE != 0 {
                if (*this_).m_QLaunch != 0
                    || !(ILGetDisplayNameEx(core::ptr::null_mut(), (*this_).m_pidl.Get(), ((*pdbi).wszTitle.as_mut_ptr()).cast(), ILGDN_INFOLDER) != 0)
                {
                    (*pdbi).dwMask &= !DBIM_TITLE;
                }
            }
            if (*pdbi).dwMask & DBIM_MODEFLAGS != 0 {
                (*pdbi).dwModeFlags = DBIMF_NORMAL | DBIMF_VARIABLEHEIGHT | DBIMF_USECHEVRON | DBIMF_NOMARGINS | DBIMF_BKCOLOR;
                if (*this_).m_QLaunch != 0 {
                    (*pdbi).dwModeFlags |= DBIMF_ADDTOFRONT;
                }
            }
            if (*pdbi).dwMask & DBIM_BKCOLOR != 0 {
                (*pdbi).dwMask &= !DBIM_BKCOLOR;
            }

            return S_OK;
        }

        return E_FAIL;
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        *pClassID = CLSID_ISFBand;
        return S_OK;
    }
    pub unsafe fn GetSizeMax(&mut self, pcbSize: *mut ULARGE_INTEGER,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("CISFBand::GetSizeMax called\n");
        S_OK
    }
    pub unsafe fn IsDirty(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        S_FALSE
    }
    pub unsafe fn Load(&mut self, pStm: *mut IStream) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("CISFBand::Load called\n");
        S_OK
    }
    pub unsafe fn Save(&mut self, pStm: *mut IStream,
        fClearDirty: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        S_OK
    }
    pub unsafe fn OnWinEvent(&mut self, hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, theResult: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        match uMsg {
            WM_COMMAND => {
                let mut tb: TBBUTTON = core::mem::zeroed();
                let chk: bool = (*this_).__base0.SendMessageW__0(TB_GETBUTTON, LOWORD!(wParam) as WPARAM, core::ptr::addr_of_mut!(tb) as LPARAM) != 0;
                if chk {
                    SHInvokeDefaultCommand((*this_).__base0.m_hWnd, (*this_).m_pISF.Get(), tb.dwData as LPITEMIDLIST);
                }

                if !theResult.is_null() {
                    *theResult = TRUE as LRESULT;
                }
                // break;
            }
            WM_NOTIFY => {
                match (*(lParam as LPNMHDR)).code {
                    NM_RCLICK => {
                        let mut hr: HRESULT = 0;
                        let mut pt: POINT = (*(lParam as LPNMMOUSE)).pt; // Already in screen coordinates
                        let mut picm: CComPtr<IContextMenu> = CComPtr::new();
                        let fmenu: HMENU = CreatePopupMenu();
                        let mut tb: TBBUTTON = core::mem::zeroed();

                        let chk: bool = CWindow::SendMessageW__1((*this_).__base0.m_hWnd, TB_GETBUTTON, (*(lParam as LPNMMOUSE)).dwItemSpec, core::ptr::addr_of_mut!(tb) as LPARAM) != 0;
                        let mut pidl: LPITEMIDLIST = tb.dwData as LPITEMIDLIST;

                        if chk {
                            hr = (*(*this_).m_pISF.Get()).GetUIObjectOf((*this_).__base0.m_hWnd, 1, core::ptr::addr_of_mut!(pidl) as _, core::ptr::addr_of!(IID_IContextMenu), core::ptr::null_mut(), picm.GetAddressOf() as *mut *mut core::ffi::c_void);
                            if FAILED_UNEXPECTEDLY!(hr) {
                                return hr;
                            }

                            hr = (*picm.Get()).QueryContextMenu(fmenu, 0, 1, 0x7FFF, CMF_DEFAULTONLY);
                            if FAILED_UNEXPECTEDLY!(hr) {
                                return hr;
                            }

                            let id: i32 = TrackPopupMenuEx(fmenu, TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD, pt.x, pt.y, (*this_).__base0.m_hWnd, core::ptr::null_mut());
                            if id > 0 {
                                let mut info: CMINVOKECOMMANDINFOEX = core::mem::zeroed();
                                info.cbSize = core::mem::size_of::<CMINVOKECOMMANDINFOEX>() as _;
                                info.fMask = CMIC_MASK_PTINVOKE;
                                if GetKeyState((VK_CONTROL as i32)) < 0 {
                                    info.fMask |= CMIC_MASK_CONTROL_DOWN;
                                }
                                if GetKeyState((VK_SHIFT as i32)) < 0 {
                                    info.fMask |= CMIC_MASK_SHIFT_DOWN;
                                }
                                info.hwnd = (*this_).__base0.m_hWnd;
                                info.lpVerb = MAKEINTRESOURCEA!(id - 1);
                                info.nShow = (SW_SHOWNORMAL as i32);
                                info.ptInvoke = pt;
                                (*picm.Get()).InvokeCommand(core::ptr::addr_of_mut!(info) as LPCMINVOKECOMMANDINFO);
                            }
                        }
                        DestroyMenu(fmenu);

                        if !theResult.is_null() {
                            *theResult = TRUE as LRESULT;
                        }
                        // break;
                    }
                    _ => {
                        if !theResult.is_null() {
                            *theResult = FALSE as LRESULT;
                        }
                    }
                }

                // break;
            }
            _ => {
                if !theResult.is_null() {
                    *theResult = FALSE as LRESULT;
                }
            }
        }

        return S_OK;
    }
    pub unsafe fn IsWindowOwner(&mut self, hWnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        return if hWnd == (*this_).__base0.m_hWnd { S_OK } else { S_FALSE };
    }
    pub unsafe fn Exec(&mut self, pguidCmdGroup: *const GUID, nCmdID: DWORD, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(IID_IBandSite)) != false {
            return S_OK;
        }

        if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(IID_IDeskBand)) != false {
            if nCmdID == DBID_SETWINDOWTHEME {
                if !pvaIn.is_null() && V_VT!(pvaIn) == (VT_BSTR as u16) && !V_BSTR!(pvaIn).is_null() {
                    SetWindowTheme((*this_).__base0.m_hWnd, V_BSTR!(pvaIn), core::ptr::null_mut());
                }
            }
            return S_OK;
        }

        UNIMPLEMENTED!();

        return E_NOTIMPL;
    }
    pub unsafe fn QueryStatus(&mut self, pguidCmdGroup: *const GUID,
        cCmds: ULONG,
        prgCmds: *mut OLECMD,
        pCmdText: *mut OLECMDTEXT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetBandInfoSFB(&mut self, pbi: PBANDINFOSFB) -> HRESULT {
        let this_: *mut Self = self;
        if (*pbi).dwMask == ISFB_MASK_IDLIST {
            (*pbi).pidl = ILClone((*this_).m_pidl.Get() as _) as _;
            if (*pbi).pidl.is_null() {
                return E_OUTOFMEMORY;
            }
            return S_OK;
        }

        return E_NOTIMPL;
    }
    pub unsafe fn InitializeSFB(&mut self, psf: *mut IShellFolder, pidl: PCIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = 0;

        if psf.is_null() && pidl.is_null() {
            return E_INVALIDARG;
        }

        if !psf.is_null() && !pidl.is_null() {
            return E_INVALIDARG;
        }

        (*this_).m_pidl.Free();

        if !pidl.is_null() {
            let mut psfDesktop: CComPtr<IShellFolder> = CComPtr::new();
            hr = SHGetDesktopFolder(psfDesktop.GetAddressOf());
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }

            if _ILIsDesktop(pidl) != 0 {
                (*this_).m_pISF.assign(psfDesktop.Get());
            } else {
                hr = (*psfDesktop.Get()).BindToObject(
                    pidl,
                    core::ptr::null_mut(),
                    &IID_IShellFolder,
                    (*this_).m_pISF.GetAddressOf() as *mut *mut core::ffi::c_void,
                );
                if FAILED_UNEXPECTEDLY!(hr) {
                    return hr;
                }
            }

            (*this_).m_pidl.Attach(ILClone(pidl));
            if (*this_).m_pidl.is_null() {
                ERR!("Out of memory\n");
            }
        }

        if !psf.is_null() {
            let mut ppf2: CComPtr<IPersistFolder2> = CComPtr::new();
            hr = (*psf).QueryInterface(
                &IID_IPersistFolder2,
                ppf2.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }

            hr = (*ppf2.Get()).GetCurFolder((*this_).m_pidl.GetAddressOf());
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }

            ATLASSERT!(!(*this_).m_pidl.is_null());
            (*this_).m_pISF.assign(psf);
        }

        return S_OK;
    }
    pub unsafe fn SetBandInfoSFB(&mut self, pbi: PBANDINFOSFB) -> HRESULT {
        let this_: *mut Self = self;
        if ((*pbi).dwMask & ISFB_MASK_STATE) != 0 &&
            ((*pbi).dwState & ISFB_STATE_QLINKSMODE) != 0 &&
            ((*pbi).dwStateMask & ISFB_STATE_QLINKSMODE) != 0
        {
            (*this_).m_QLaunch = (TRUE as i32);
            (*this_).ShowHideText((FALSE) as BOOL);
            return (*this_).BandInfoChanged();
        }

        return E_NOTIMPL;
    }
    pub unsafe fn GetCommandString(&mut self, idCmd: UINT_PTR,
        uFlags: UINT,
        pwReserved: *mut UINT,
        pszName: LPSTR,
        cchMax: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        S_OK
    }
    pub unsafe fn InvokeCommand(&mut self, pici: LPCMINVOKECOMMANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        if HIWORD!((*pici).lpVerb as usize as DWORD) == 0 {
            match (LOWORD!((*pici).lpVerb as usize as DWORD)) as u32 {
                IDM_LARGE_ICONS => {
                    let mut hr: HRESULT = (*this_).SetImageListIconSize((FALSE) as BOOL);
                    if hr < 0 {
                        return hr;
                    }
                    return (*this_).BandInfoChanged();
                }
                IDM_SMALL_ICONS => {
                    let mut hr: HRESULT = (*this_).SetImageListIconSize((TRUE) as BOOL);
                    if hr < 0 {
                        return hr;
                    }
                    return (*this_).BandInfoChanged();
                }
                IDM_OPEN_FOLDER => {
                    let mut shexinfo: SHELLEXECUTEINFOW = core::mem::zeroed();
                    shexinfo.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as DWORD;
                    shexinfo.fMask = SEE_MASK_IDLIST;
                    shexinfo.lpVerb = CPP_COM_WSTR_82DB442E7A60.as_ptr();
                    shexinfo.lpIDList = ((*this_).m_pidl.Get()).cast();
                    shexinfo.nShow = (SW_SHOW as i32);
                    if ShellExecuteExW(core::ptr::addr_of_mut!(shexinfo)) == 0 {
                        return E_FAIL;
                    }
                }
                IDM_SHOW_TEXT => {
                    (*this_).ShowHideText(((*this_).m_bShowText == 0) as BOOL);
                    return (*this_).BandInfoChanged();
                }
                _ => {
                    return E_FAIL;
                }
            }
        }

        return S_OK;
    }
    pub unsafe fn QueryContextMenu(&mut self, hmenu: HMENU, indexMenu: UINT, idCmdFirst: UINT, idCmdLast: UINT, uFlags: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let qMenu: HMENU = LoadMenu(GetModuleHandleW(CPP_COM_WSTR_270E4598E104.as_ptr()), MAKEINTRESOURCE!(IDM_POPUPMENU));

        CheckMenuItem(qMenu, IDM_SHOW_TEXT, if (*this_).m_bShowText != 0 { MF_CHECKED } else { MF_UNCHECKED });

        if (*this_).m_bSmallIcon != 0 {
            CheckMenuItem(qMenu, IDM_SMALL_ICONS, MF_CHECKED);
            CheckMenuItem(qMenu, IDM_LARGE_ICONS, MF_UNCHECKED);
        } else {
            CheckMenuItem(qMenu, IDM_LARGE_ICONS, MF_CHECKED);
            CheckMenuItem(qMenu, IDM_SMALL_ICONS, MF_UNCHECKED);
        }

        if _ILIsDesktop((*this_).m_pidl.Get()) != 0 {
            DeleteMenu(qMenu, IDM_OPEN_FOLDER, MF_BYCOMMAND);
        }

        let idMax: UINT = Shell_MergeMenus(hmenu, GetSubMenu(qMenu, 0), indexMenu, idCmdFirst, idCmdLast, MM_SUBMENUSHAVEIDS);
        DestroyMenu(qMenu);
        return MAKE_HRESULT!(SEVERITY_SUCCESS, 0, ((idMax.wrapping_sub(idCmdFirst).wrapping_add(1)) as u16));
    }
    pub unsafe fn OnChangeNotify(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        // This code reduces the redrawing cost by coalescing multiple change events
        (*this_).__base0.KillTimer((TIMERID_DELAYED_REFRESH as _));
        (*this_).__base0.SetTimer((TIMERID_DELAYED_REFRESH as _), (TIMER_REFRESH_DELAY as u32), None);
        return 0;
    }
    pub unsafe fn OnTimer(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if wParam == (TIMERID_DELAYED_REFRESH as WPARAM) {
            (*this_).__base0.KillTimer(wParam);
            (*this_).RefreshToolbar();
        }
        return 0;
    }
    pub unsafe fn OnDestroy(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).RegisterChangeNotify((FALSE) as BOOL);
        (*this_).__base0.KillTimer((TIMERID_DELAYED_REFRESH as _));
        (*this_).__base0.ShowWindow((SW_HIDE as i32));
        (*this_).DeleteToolbarButtons();
        (*this_).UnsubclassWindow();
        *bHandled = (FALSE as i32);
        return 0;
    }
}
