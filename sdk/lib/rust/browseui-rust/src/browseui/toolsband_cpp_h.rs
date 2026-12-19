use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_270E4598E104: [WCHAR; 13] = [0x0062, 0x0072, 0x006F, 0x0077, 0x0073, 0x0065, 0x0075, 0x0069, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const backImageIndex: i32 = 0;
pub const forwardImageIndex: i32 = 1;
pub const favoritesImageIndex: i32 = 2;
pub const cutImageIndex: i32 = 5;
pub const copyImageIndex: i32 = 6;
pub const pasteImageIndex: i32 = 7;
pub const undoImageIndex: i32 = 8;
pub const deleteImageIndex: i32 = 10;
pub const propertiesImageIndex: i32 = 15;
pub const searchImageIndex: i32 = 17;
pub const viewsImageIndex: i32 = 22;
pub const upImageIndex: i32 = 28;
pub const mapDriveImageIndex: i32 = 29;
pub const disconnectImageIndex: i32 = 30;
pub const foldersImageIndex: i32 = 43;
pub const moveToImageIndex: i32 = 44;
pub const copyToImageIndex: i32 = 45;
pub const folderOptionsImageIndex: i32 = 46;
pub const numShownButtons: i32 = 13;
pub const numHiddenButtons: i32 = 13;

pub static mut tbButtonsAdd: [TBBUTTON; 26] = [
    TBBUTTON { iBitmap: backImageIndex, idCommand: IDM_GOTO_BACK as _, fsState: TBSTATE_ENABLED as _, fsStyle: (BTNS_DROPDOWN | BTNS_SHOWTEXT) as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Back as _ },
    TBBUTTON { iBitmap: forwardImageIndex, idCommand: IDM_GOTO_FORWARD as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_DROPDOWN as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Forward as _ },
    TBBUTTON { iBitmap: upImageIndex, idCommand: IDM_GOTO_UPONELEVEL as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Up as _ },
    TBBUTTON { iBitmap: 6, idCommand: -1, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_SEP as _, bReserved: [0; _], dwData: 0, iString: 0 },
    TBBUTTON { iBitmap: searchImageIndex, idCommand: gSearchCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: (BTNS_BUTTON | BTNS_SHOWTEXT) as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Search as _ },
    TBBUTTON { iBitmap: foldersImageIndex, idCommand: gFoldersCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: (BTNS_BUTTON | BTNS_SHOWTEXT) as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Folders as _ },
    TBBUTTON { iBitmap: 6, idCommand: -1, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_SEP as _, bReserved: [0; _], dwData: 0, iString: 0 },
    TBBUTTON { iBitmap: moveToImageIndex, idCommand: gMoveToCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_MoveTo as _ },
    TBBUTTON { iBitmap: copyToImageIndex, idCommand: gCopyToCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_CopyTo as _ },
    TBBUTTON { iBitmap: deleteImageIndex, idCommand: gDeleteCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Delete as _ },
    TBBUTTON { iBitmap: undoImageIndex, idCommand: gUndoCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Undo as _ },
    TBBUTTON { iBitmap: 6, idCommand: -1, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_SEP as _, bReserved: [0; _], dwData: 0, iString: 0 },
    TBBUTTON { iBitmap: viewsImageIndex, idCommand: gViewsCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_WHOLEDROPDOWN as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Views as _ },
    TBBUTTON { iBitmap: 0, idCommand: gStopCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Stop as _ },
    TBBUTTON { iBitmap: 0, idCommand: IDM_VIEW_REFRESH as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Refresh as _ },
    TBBUTTON { iBitmap: 0, idCommand: gHomeCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Home as _ },
    TBBUTTON { iBitmap: mapDriveImageIndex, idCommand: IDM_TOOLS_MAPNETWORKDRIVE as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_MapDrive as _ },
    TBBUTTON { iBitmap: disconnectImageIndex, idCommand: IDM_TOOLS_DISCONNECTNETWORKDRIVE as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Disconnect as _ },
    TBBUTTON { iBitmap: favoritesImageIndex, idCommand: gFavoritesCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: (BTNS_BUTTON | BTNS_SHOWTEXT) as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Favorites as _ },
    TBBUTTON { iBitmap: 0, idCommand: gHistoryCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_History as _ },
    TBBUTTON { iBitmap: 0, idCommand: gFullScreenCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_FullScreen as _ },
    TBBUTTON { iBitmap: propertiesImageIndex, idCommand: gPropertiesCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Properties as _ },
    TBBUTTON { iBitmap: cutImageIndex, idCommand: gCutCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Cut as _ },
    TBBUTTON { iBitmap: copyImageIndex, idCommand: gCopyCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Copy as _ },
    TBBUTTON { iBitmap: pasteImageIndex, idCommand: gPasteCommandID as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_Paste as _ },
    TBBUTTON { iBitmap: folderOptionsImageIndex, idCommand: IDM_TOOLS_FOLDEROPTIONS as _, fsState: TBSTATE_ENABLED as _, fsStyle: BTNS_BUTTON as _, bReserved: [0; _], dwData: 0, iString: BtnIdx_FolderOptions as _ },
];




























#[no_mangle]
pub unsafe extern "C" fn CToolsBand_CreateInstance(riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorIid!(CToolsBand, riid, ppv);
}

impl CToolsBand {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).fDockSite = CComPtr::null();
        {
        }
    }
    pub unsafe fn GetBandInfo(&mut self, dwBandID: DWORD, dwViewMode: DWORD, pdbi: *mut DESKBANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        let mut actualRect: RECT = core::mem::zeroed();
        let mut actualSize: POINTL = core::mem::zeroed();
        let mut idealSize: POINTL = core::mem::zeroed();
        let mut maxSize: POINTL = core::mem::zeroed();
        let mut itemSize: POINTL = core::mem::zeroed();

        GetWindowRect((*this_).__base0.m_hWnd, core::ptr::addr_of_mut!(actualRect));
        actualSize.x = actualRect.right - actualRect.left;
        actualSize.y = actualRect.bottom - actualRect.top;

        /* Obtain the ideal size, to be used as min and max */
        CWindow::SendMessageW__1((*this_).__base0.m_hWnd, TB_AUTOSIZE, 0, 0);
        CWindow::SendMessageW__1((*this_).__base0.m_hWnd, TB_GETMAXSIZE, 0, core::ptr::addr_of_mut!(maxSize) as LPARAM);

        idealSize = maxSize;
        CWindow::SendMessageW__1((*this_).__base0.m_hWnd, TB_GETIDEALSIZE, (FALSE) as WPARAM, core::ptr::addr_of_mut!(idealSize) as LPARAM);

        /* Obtain the button size, to be used as the integral size */
        let size: DWORD = (CWindow::SendMessageW__1((*this_).__base0.m_hWnd, TB_GETBUTTONSIZE, 0, 0)) as DWORD;
        itemSize.x = GET_X_LPARAM!(size);
        itemSize.y = GET_Y_LPARAM!(size);

        if (*pdbi).dwMask & DBIM_MINSIZE != 0
        {
            (*pdbi).ptMinSize = idealSize;
        }
        if (*pdbi).dwMask & DBIM_MAXSIZE != 0
        {
            (*pdbi).ptMaxSize = maxSize;
        }
        if (*pdbi).dwMask & DBIM_INTEGRAL != 0
        {
            (*pdbi).ptIntegral = itemSize;
        }
        if (*pdbi).dwMask & DBIM_ACTUAL != 0
        {
            (*pdbi).ptActual = actualSize;
        }
        if (*pdbi).dwMask & DBIM_TITLE != 0
        {
            wcscpy((*pdbi).wszTitle.as_mut_ptr(), CPP_COM_WSTR_96A296D224F2.as_ptr());
        }
        if (*pdbi).dwMask & DBIM_MODEFLAGS != 0
        {
            (*pdbi).dwModeFlags = DBIMF_UNDELETEABLE;
        }
        if (*pdbi).dwMask & DBIM_BKCOLOR != 0
        {
            (*pdbi).crBkgnd = 0;
        }
        return S_OK;
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut parentWindow: HWND = core::ptr::null_mut();
        let mut toolbar: HWND;
        let mut hResult: HRESULT;

        if !(*this_).fDockSite.is_null() {
            (*this_).fDockSite.Release();
        }

        if pUnkSite.is_null() {
            return S_OK;
        }
        hResult = (*pUnkSite).QueryInterface(
            &IID_IDockingWindowSite,
            (*this_).fDockSite.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        parentWindow = core::ptr::null_mut();
        hResult = IUnknown_GetWindow(pUnkSite, core::ptr::addr_of_mut!(parentWindow));
        if (hResult < 0) || (IsWindow(parentWindow) == 0) {
            return E_FAIL;
        }

        toolbar = CreateWindowEx(
            TBSTYLE_EX_DOUBLEBUFFER,
            (TOOLBARCLASSNAMEW).as_ptr(),
            core::ptr::null_mut(),
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN |
            TBSTYLE_TOOLTIPS | TBSTYLE_TRANSPARENT | TBSTYLE_REGISTERDROP | TBSTYLE_LIST | TBSTYLE_FLAT |
            CCS_NODIVIDER | CCS_NOPARENTALIGN | CCS_NORESIZE | CCS_TOP,
            0,
            0,
            500,
            20,
            parentWindow,
            core::ptr::null_mut(),
            _AtlBaseModule.GetModuleInstance(),
            core::ptr::null_mut(),
        );
        if toolbar.is_null() {
            return E_FAIL;
        }
        (*this_).SubclassWindow(toolbar);
        (*this_).__base0.SendMessageW__0(
            TB_ADDSTRINGW,
            GetModuleHandle(CPP_COM_WSTR_270E4598E104.as_ptr()) as WPARAM,
            (IDS_STANDARD_TOOLBAR) as LPARAM,
        );

        (*this_).__base0.SendMessageW__0(
            WM_USER + 100,
            (GetSystemMetrics((SM_CXEDGE as i32)) / 2) as WPARAM,
            0,
        );
        (*this_).__base0.SendMessageW__0(
            TB_BUTTONSTRUCTSIZE,
            core::mem::size_of::<TBBUTTON>() as WPARAM,
            0,
        );
        (*this_).__base0.SendMessageW__0(
            TB_SETMAXTEXTROWS,
            1,
            0,
        );
        (*this_).__base0.SendMessageW__0(
            TB_SETEXTENDEDSTYLE,
            0,
            (TBSTYLE_EX_HIDECLIPPEDBUTTONS | TBSTYLE_EX_MIXEDBUTTONS | TBSTYLE_EX_DRAWDDARROWS) as LPARAM,
        );

        (*this_).m_himlNormal = ImageList_LoadImageW(
            _AtlBaseModule.GetResourceInstance(),
            MAKEINTRESOURCEW!(IDB_SHELL_EXPLORER_LG),
            0,
            0,
            RGB!(255, 0, 255),
            IMAGE_BITMAP,
            LR_DEFAULTSIZE | LR_CREATEDIBSECTION,
        );

        (*this_).m_himlHot = ImageList_LoadImageW(
            _AtlBaseModule.GetResourceInstance(),
            MAKEINTRESOURCEW!(IDB_SHELL_EXPLORER_LG_HOT),
            0,
            0,
            RGB!(255, 0, 255),
            IMAGE_BITMAP,
            LR_DEFAULTSIZE | LR_CREATEDIBSECTION,
        );

        (*this_).__base0.SendMessageW__0(
            TB_SETIMAGELIST,
            0,
            (*this_).m_himlNormal as LPARAM,
        );
        (*this_).__base0.SendMessageW__0(
            TB_SETHOTIMAGELIST,
            0,
            (*this_).m_himlHot as LPARAM,
        );
        (*this_).__base0.SendMessageW__0(
            TB_ADDBUTTONSW,
            numShownButtons as WPARAM,
            core::ptr::addr_of_mut!(tbButtonsAdd) as LPARAM,
        );

        return hResult;
    }
    pub unsafe fn GetSite(&mut self, riid: &IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).fDockSite.is_null() {
            return E_FAIL;
        }
        return (*(*this_).fDockSite.Get()).QueryInterface(riid, ppvSite);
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

        if !(*this_).fDockSite.is_null() {
            (*this_).fDockSite.Release();
        }

        if !(*this_).m_himlNormal.is_null() {
            ImageList_Destroy((*this_).m_himlNormal);
        }

        if !(*this_).m_himlHot.is_null() {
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
    pub unsafe fn HasFocusIO(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        S_FALSE
    }
    pub unsafe fn TranslateAcceleratorIO(&mut self, lpMsg: LPMSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        S_FALSE
    }
    pub unsafe fn UIActivateIO(&mut self, fActivate: BOOL,
        lpMsg: LPMSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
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
    pub unsafe fn OnGetButtonInfo(&mut self, idControl: UINT, pNMHDR: *mut NMHDR, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let pTBntf: *mut TBNOTIFYW = pNMHDR as *mut TBNOTIFYW;

        if (*pTBntf).iItem >= 0 && (*pTBntf).iItem < (numShownButtons + numHiddenButtons) {
            (*pTBntf).tbButton = tbButtonsAdd[(*pTBntf).iItem as usize];
            return (TRUE) as LRESULT;
        } else {
            return (FALSE) as LRESULT;
        }
        return 0;
    }
}
