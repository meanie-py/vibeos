use crate::prelude::*;
use core::ffi::c_void;






















































































































































































































































impl CCommonBrowser {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
        }
    }
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        return E_NOTIMPL;
    }
    pub unsafe fn QueryStatus(&mut self, pguidCmdGroup: *const GUID,
        cCmds: ULONG,
        prgCmds: *mut OLECMD,
        pCmdText: *mut OLECMDTEXT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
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
    pub unsafe fn GetParentSite(&mut self, ppipsite: *mut *mut IOleInPlaceSite,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetTitle(&mut self, psv: *mut IShellView,
        pszName: LPCWSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetTitle(&mut self, psv: *mut IShellView,
        pszName: LPWSTR,
        cchName: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetOleObject(&mut self, ppobjv: *mut *mut IOleObject,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetTravelLog(&mut self, pptl: *mut *mut ITravelLog,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn ShowControlWindow(&mut self, id: UINT,
        fShow: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn IsControlWindowShown(&mut self, id: UINT,
        pfShown: *mut BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn IEGetDisplayName(&mut self, pidl: LPCITEMIDLIST,
        pwszName: LPWSTR,
        uFlags: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn IEParseDisplayName(&mut self, uiCP: UINT,
        pwszPath: LPCWSTR,
        ppidlOut: *mut LPITEMIDLIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn DisplayParseError(&mut self, hres: HRESULT,
        pwszPath: LPCWSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn NavigateToPidl(&mut self, pidl: LPCITEMIDLIST,
        grfHLNF: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetNavigateState(&mut self, bnstate: BNSTATE,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetNavigateState(&mut self, pbnstate: *mut BNSTATE,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn NotifyRedirect(&mut self, psv: *mut IShellView,
        pidl: LPCITEMIDLIST,
        pfDidBrowse: *mut BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn UpdateWindowList(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn UpdateBackForwardState(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetFlags(&mut self, dwFlags: DWORD,
        dwFlagMask: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetFlags(&mut self, pdwFlags: *mut DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn CanNavigateNow(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetPidl(&mut self, ppidl: *mut LPITEMIDLIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetReferrer(&mut self, pidl: LPCITEMIDLIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetBrowserIndex(&mut self) -> DWORD {
        let this_: *mut Self = self;
        0
    }
    pub unsafe fn GetBrowserByIndex(&mut self, dwID: DWORD,
        ppunk: *mut *mut IUnknown,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetHistoryObject(&mut self, ppole: *mut *mut IOleObject,
        pstm: *mut *mut IStream,
        ppbc: *mut *mut IBindCtx,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetHistoryObject(&mut self, pole: *mut IOleObject,
        fIsLocalAnchor: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn CacheOLEServer(&mut self, pole: *mut IOleObject,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetSetCodePage(&mut self, pvarIn: *mut VARIANT,
        pvarOut: *mut VARIANT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnHttpEquiv(&mut self, psv: *mut IShellView,
        fDone: BOOL,
        pvarargIn: *mut VARIANT,
        pvarargOut: *mut VARIANT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetPalette(&mut self, hpal: *mut HPALETTE,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn RegisterWindow(&mut self, fForceRegister: BOOL,
        swc: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn WndProcBS(&mut self, hwnd: HWND,
        uMsg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
    ) -> LRESULT {
        let this_: *mut Self = self;
        0
    }
    pub unsafe fn SetAsDefFolderSettings(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetViewRect(&mut self, prc: *mut RECT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnSize(&mut self, wParam: WPARAM,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnCreate(&mut self, pcs: *mut tagCREATESTRUCTW,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnCommand(&mut self, wParam: WPARAM,
        lParam: LPARAM,
    ) -> LRESULT {
        let this_: *mut Self = self;
        0
    }
    pub unsafe fn OnDestroy(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnNotify(&mut self, pnm: *mut tagNMHDR,
    ) -> LRESULT {
        let this_: *mut Self = self;
        (E_NOTIMPL) as _
    }
    pub unsafe fn OnSetFocus(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnFrameWindowActivateBS(&mut self, fActive: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn ReleaseShellView(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn ActivatePendingView(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn CreateViewWindow(&mut self, psvNew: *mut IShellView,
        psvOld: *mut IShellView,
        prcView: LPRECT,
        phwnd: *mut HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn CreateBrowserPropSheetExt(&mut self, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        return E_NOTIMPL;
    }
    pub unsafe fn GetViewWindow(&mut self, phwndView: *mut HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetBaseBrowserData(&mut self, pbbd: *mut LPCBASEBROWSERDATA,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn PutBaseBrowserData(&mut self) -> LPBASEBROWSERDATA {
        let this_: *mut Self = self;
        (NULL).cast()
    }
    pub unsafe fn InitializeTravelLog(&mut self, ptl: *mut ITravelLog,
        dw: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetTopBrowser(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Offline(&mut self, iCmd: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn AllowViewResize(&mut self, f: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetActivateState(&mut self, u: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn UpdateSecureLockIcon(&mut self, eSecureLock: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn InitializeDownloadManager(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn InitializeTransitionSite(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _Initialize(&mut self, hwnd: HWND,
        pauto: *mut IUnknown,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _CancelPendingNavigationAsync(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _CancelPendingView(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _MaySaveChanges(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _PauseOrResumeView(&mut self, fPaused: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _DisableModeless(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _NavigateToPidl(&mut self, pidl: LPCITEMIDLIST,
        grfHLNF: DWORD,
        dwFlags: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _TryShell2Rename(&mut self, psv: *mut IShellView,
        pidlNew: LPCITEMIDLIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _SwitchActivationNow(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _ExecChildren(&mut self, punkBar: *mut IUnknown,
        fBroadcast: BOOL,
        pguidCmdGroup: *const GUID,
        nCmdID: DWORD,
        nCmdexecopt: DWORD,
        pvarargIn: *mut VARIANTARG,
        pvarargOut: *mut VARIANTARG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _SendChildren(&mut self, hwndBar: HWND,
        fBroadcast: BOOL,
        uMsg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetFolderSetData(&mut self, pfsd: *mut tagFolderSetData,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _OnFocusChange(&mut self, itb: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn v_ShowHideChildWindows(&mut self, fChildOnly: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _get_itbLastFocus(&mut self) -> UINT {
        let this_: *mut Self = self;
        (E_NOTIMPL) as u32
    }
    pub unsafe fn _put_itbLastFocus(&mut self, itbLastFocus: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _UIActivateView(&mut self, uState: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _GetViewBorderRect(&mut self, prc: *mut RECT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _UpdateViewRectSize(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _ResizeNextBorder(&mut self, itb: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _ResizeView(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _GetEffectiveClientArea(&mut self, lprectBorder: LPRECT,
        hmon: HMONITOR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn v_GetViewStream(&mut self, pidl: LPCITEMIDLIST,
        grfMode: DWORD,
        pwszName: LPCWSTR,
    ) -> *mut IStream {
        let this_: *mut Self = self;
        (NULL).cast()
    }
    pub unsafe fn ForwardViewMsg(&mut self, uMsg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
    ) -> LRESULT {
        let this_: *mut Self = self;
        (E_NOTIMPL) as _
    }
    pub unsafe fn SetAcceleratorMenu(&mut self, hacc: HACCEL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _GetToolbarCount(&mut self) -> i32 {
        let this_: *mut Self = self;
        0
    }
    pub unsafe fn _GetToolbarItem(&mut self, itb: i32,
    ) -> LPTOOLBARITEM {
        let this_: *mut Self = self;
        (NULL).cast()
    }
    pub unsafe fn _SaveToolbars(&mut self, pstm: *mut IStream,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _LoadToolbars(&mut self, pstm: *mut IStream,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _CloseAndReleaseToolbars(&mut self, fClose: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn v_MayGetNextToolbarFocus(&mut self, lpMsg: LPMSG,
        itbNext: UINT,
        citb: i32,
        pptbi: *mut LPTOOLBARITEM,
        phwnd: *mut HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _ResizeNextBorderHelper(&mut self, itb: UINT,
        bUseHmonitor: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _FindTBar(&mut self, punkSrc: *mut IUnknown,
    ) -> UINT {
        let this_: *mut Self = self;
        (E_NOTIMPL) as u32
    }
    pub unsafe fn _SetFocus(&mut self, ptbi: LPTOOLBARITEM,
        hwnd: HWND,
        lpMsg: LPMSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn v_MayTranslateAccelerator(&mut self, pmsg: *mut MSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _GetBorderDWHelper(&mut self, punkSrc: *mut IUnknown,
        lprectBorder: LPRECT,
        bUseHmonitor: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn v_CheckZoneCrossing(&mut self, pidl: LPCITEMIDLIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn _PositionViewWindow(&mut self, arg0: HWND,
        arg1: *mut RECT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn IEParseDisplayNameEx(&mut self, arg0: UINT,
        arg1: PCWSTR,
        arg2: DWORD,
        arg3: *mut LPITEMIDLIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn InsertMenusSB(&mut self, hmenuShared: HMENU,
        lpMenuWidths: LPOLEMENUGROUPWIDTHS,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetMenuSB(&mut self, hmenuShared: HMENU,
        holemenuRes: HOLEMENU,
        hwndActiveObject: HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn RemoveMenusSB(&mut self, hmenuShared: HMENU,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetStatusTextSB(&mut self, pszStatusText: LPCOLESTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn EnableModelessSB(&mut self, fEnable: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn TranslateAcceleratorSB(&mut self, pmsg: *mut MSG,
        wID: WORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn BrowseObject(&mut self, pidl: LPCITEMIDLIST,
        wFlags: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetViewStateStream(&mut self, grfMode: DWORD,
        ppStrm: *mut *mut IStream,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetControlWindow(&mut self, id: UINT,
        lphwnd: *mut HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SendControlMsg(&mut self, id: UINT,
        uMsg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
        pret: *mut LRESULT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn QueryActiveShellView(&mut self, ppshv: *mut *mut IShellView,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnViewWindowActive(&mut self, ppshv: *mut IShellView,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetToolbarItems(&mut self, lpButtons: LPTBBUTTON,
        nButtons: UINT,
        uFlags: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetPropertyBag(&mut self, flags: i32, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        return E_NOTIMPL;
    }
    pub unsafe fn GetWindow(&mut self, lphwnd: *mut HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn ContextSensitiveHelp(&mut self, fEnterMode: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetBorderDW(&mut self, punkObj: *mut IUnknown,
        prcBorder: LPRECT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn RequestBorderSpaceDW(&mut self, punkObj: *mut IUnknown,
        pbw: LPCBORDERWIDTHS,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetBorderSpaceDW(&mut self, punkObj: *mut IUnknown,
        pbw: LPCBORDERWIDTHS,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn AddToolbar(&mut self, punkSrc: *mut IUnknown,
        pwszItem: LPCWSTR,
        dwAddFlags: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn RemoveToolbar(&mut self, punkSrc: *mut IUnknown,
        dwRemoveFlags: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn FindToolbar(&mut self, pwszItem: LPCWSTR, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        return E_NOTIMPL;
    }
    pub unsafe fn OnFocusChangeIS(&mut self, punkObj: *mut IUnknown,
        fSetFocus: BOOL,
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
}
