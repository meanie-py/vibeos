use crate::prelude::*;
use atl_rust::shellutils::{SHELL_GetDisplayNameOf, SHILCombine};
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_42A469BB0711: [WCHAR; 7] = [0x0072, 0x0065, 0x006E, 0x0061, 0x006D, 0x0065, 0x0000];
pub static CPP_COM_WSTR_9B349295E8D5: [WCHAR; 11] = [0x0070, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0069, 0x0065, 0x0073, 0x0000];
pub static CPP_COM_WSTR_AF0DA409AE40: [WCHAR; 5] = [0x006C, 0x0069, 0x006E, 0x006B, 0x0000];
pub static CPP_COM_WSTR_FE706C396A0C: [WCHAR; 5] = [0x002E, 0x006C, 0x006E, 0x006B, 0x0000];

use core::ffi::c_void;

// TVM_GETNEXTITEM = TV_FIRST + 10 (0x1100 + 10)
// TVGN_CHILD = 4, TVGN_NEXT = 1








































































































#[no_mangle]
pub unsafe extern "C" fn SHDOCVW_GetPathOfShortcut(hWnd: HWND, pszLnkFile: LPCWSTR, pszPath: LPWSTR) -> HRESULT {
    let _ = hWnd;
    *pszPath = UNICODE_NULL;
    let mut pShellLink: CComPtr<IShellLink> = CComPtr::new();
    let mut hr: HRESULT = CoCreateInstance(&CLSID_ShellLink, core::ptr::null_mut(), CLSCTX_INPROC_SERVER, &IID_IShellLink, pShellLink.GetAddressOf() as *mut *mut core::ffi::c_void);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    let mut pPersistFile: CComPtr<IPersistFile> = CComPtr::new();
    hr = (*pShellLink.Get()).QueryInterface(&IID_IPersistFile, pPersistFile.GetAddressOf() as *mut *mut core::ffi::c_void);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = (*pPersistFile.Get()).Load(pszLnkFile, STGM_READ);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    let mut find: WIN32_FIND_DATA = core::mem::zeroed();
    hr = (*pShellLink.Get()).GetPath(pszPath, (MAX_PATH as i32), core::ptr::addr_of_mut!(find), 0);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    return S_OK;
}

unsafe extern "C" fn GetImageListIndex(pSF: *mut IShellFolder, pidlItem: LPCITEMIDLIST, tvi: *mut TVITEMW) -> bool {
    (*tvi).iImage = SHMapPIDLToSystemImageListIndex(pSF, pidlItem, core::ptr::addr_of_mut!((*tvi).iSelectedImage));
    (*tvi).iSelectedImage = if (*tvi).iSelectedImage >= 0 { (*tvi).iSelectedImage } else { (*tvi).iImage };
    return (*tvi).iImage >= 0;
}

unsafe extern "C" fn SHDOCVW_GetCurrentLocationFromView(View: *mut IShellView, ppidl: *mut PIDLIST_ABSOLUTE) -> HRESULT {
    let mut pfv: CComPtr<IFolderView> = CComPtr::new();
    let mut psf: CComPtr<IShellFolder> = CComPtr::new();
    let mut hr: HRESULT = (*View).QueryInterface(core::ptr::addr_of!(IID_IFolderView), pfv.GetAddressOf() as *mut *mut core::ffi::c_void);
    if (hr >= 0) && ({
        hr = (*pfv.Get()).GetFolder(core::ptr::addr_of!(IID_IShellFolder), psf.GetAddressOf() as *mut *mut core::ffi::c_void);
        hr
    } >= 0) {
        hr = SHELL_GetIDListFromObject((psf.Get()).cast(), ppidl);
    }
    return hr;
}

unsafe extern "C" fn AddItemToFavorites(hWnd: HWND, psf: *mut IShellFolder, pidlLast: LPCITEMIDLIST) -> HRESULT {
    let mut pszURL: CComHeapPtr<u16> = CComHeapPtr::new();
    let mut pszTitle: CComHeapPtr<u16> = CComHeapPtr::new();
    let hr: HRESULT = SHELL_GetDisplayNameOf(psf, pidlLast, SHGDN_FORPARSING, pszURL.GetAddressOf());
    if FAILED_UNEXPECTEDLY!(hr) != false {
        return hr;
    }

    SHELL_GetDisplayNameOf(psf, pidlLast, SHGDN_NORMAL | SHGDN_INFOLDER, pszTitle.GetAddressOf());
    return AddUrlToFavorites(
        hWnd,
        pszURL.as_ptr(),
        if !pszTitle.is_null() {
            pszTitle.as_ptr()
        } else {
            PathFindFileNameW(pszURL.as_ptr())
        },
        (FALSE) as BOOL /* Not silent */
    );
}

unsafe extern "system" fn MenuMessageForwarderWndProc(hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut ret: LRESULT = 0;
    let pCM: *mut IContextMenu = GetWindowLongPtrW(hWnd, 0) as *mut IContextMenu;
    if uMsg == WM_DESTROY {
        SetWindowLongPtrW(hWnd, 0, 0);
    } else if !pCM.is_null() && SHForwardContextMenuMsg((pCM).cast(), uMsg, wParam, lParam, core::ptr::addr_of_mut!(ret), (TRUE) as BOOL) == S_OK {
        return ret;
    }
    return DefWindowProcW(hWnd, uMsg, wParam, lParam);
}

impl CNSCBand {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).m_dwTVStyle = 0;
        (*this_).m_dwTVExStyle = 0;
        (*this_).m_dwEnumFlags = 0;
        (*this_).m_fVisible = (FALSE as i32);
        (*this_).m_bFocused = (FALSE as i32);
        (*this_).m_dwBandID = 0;
        (*this_).m_hToolbarImageList = core::ptr::null_mut();
        (*this_).m_hwndToolbar.__ctor_0();
        (*this_).m_hwndTreeView.__ctor_0();
        (*this_).m_mtxBlockNavigate = 0;
        (*this_).m_isEditing = (FALSE as i32);
        (*this_).m_hRoot = core::ptr::null_mut();
        (*this_).m_oldSelected = core::ptr::null_mut();
        (*this_).m_adviseCookie = 0;
        (*this_).m_shellRegID = 0;
        (*this_).m_OriginalRename = core::ptr::null_mut();
        (*this_).m_childTargetNode = core::ptr::null_mut();
        {
            SHDOCVW_LockModule();

            let mut iccx: INITCOMMONCONTROLSEX = INITCOMMONCONTROLSEX {
                dwSize: core::mem::size_of::<INITCOMMONCONTROLSEX>() as DWORD,
                dwICC: ICC_TREEVIEW_CLASSES | ICC_BAR_CLASSES,
            };
            InitCommonControlsEx(core::ptr::addr_of_mut!(iccx));
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_hToolbarImageList.is_null() {
            ImageList_Destroy((*this_).m_hToolbarImageList);
            (*this_).m_hToolbarImageList = core::ptr::null_mut();
        }
        SHFree(((*this_).m_OriginalRename).cast());
        SHDOCVW_UnlockModule();
    }
    pub unsafe fn _GetItemData__0(&mut self, hItem: HTREEITEM) -> *mut CItemData {
        let this_: *mut Self = self;
        if hItem == TVI_ROOT {
            return core::ptr::null_mut();
        }

        let mut tvItem: TVITEMW = core::mem::zeroed();
        tvItem.mask = TVIF_PARAM;
        tvItem.hItem = hItem;
        if SendMessageW(
            (*this_).m_hwndTreeView.op_to_HWND(),
            TVM_GETITEMW,
            0,
            core::ptr::addr_of_mut!(tvItem) as LPARAM,
        ) == 0
        {
            return core::ptr::null_mut();
        }

        tvItem.lParam as *mut CItemData
    }
    pub unsafe fn _GetItemData__1(&mut self, ItemSpec: UINT) -> *mut CItemData {
        let this_: *mut Self = self;
        let hItem: HTREEITEM = (*this_).m_hwndTreeView.GetNextItem(core::ptr::null_mut(), (ItemSpec) as u16);
        if !hItem.is_null() { (*this_)._GetItemData__0(hItem) } else { core::ptr::null_mut() }
    }
    pub unsafe fn _GetAttributesOfItem(&mut self, pData: *mut CItemData, Query: SFGAOF) -> SFGAOF {
        let this_: *mut Self = self;
        if pData.is_null() {
            return 0;
        }
        let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlChild: LPCITEMIDLIST = core::ptr::null();
        let mut hr: HRESULT = SHBindToParent(
            (*pData).absolutePidl.Get() as PCIDLIST_ABSOLUTE,
            &IID_IShellFolder,
            pFolder.GetAddressOf() as *mut *mut core::ffi::c_void,
            &mut pidlChild as *mut LPCITEMIDLIST as *mut PCUITEMID_CHILD,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }
        let mut Attributes: SFGAOF = Query;
        hr = (*pFolder.Get()).GetAttributesOf(
            1,
            core::ptr::addr_of!(pidlChild) as *const LPCITEMIDLIST,
            core::ptr::addr_of_mut!(Attributes),
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }
        return Attributes & Query;
    }
    pub unsafe fn _GetNameOfItem__0(&mut self, pSF: *mut IShellFolder, pidl: PCUITEMID_CHILD, Flags: UINT, Name: PWSTR) -> HRESULT {
        let this_: *mut Self = self;
        let mut strret: STRRET = core::mem::zeroed();
        let mut hr: HRESULT = (*pSF).GetDisplayNameOf(pidl, Flags, core::ptr::addr_of_mut!(strret));
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        hr = StrRetToBufW(core::ptr::addr_of_mut!(strret), pidl, Name, MAX_PATH);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        return hr;
    }
    pub unsafe fn _GetNameOfItem__1(&mut self, pSF: *mut IShellFolder, pidl: PCUITEMID_CHILD, Name: PWSTR) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_)._GetNameOfItem__0(pSF, pidl, SHGDN_NORMAL | SHGDN_INFOLDER, Name);
    }
    pub unsafe fn GetWindow(&mut self, lphwnd: *mut HWND) -> HRESULT {
        let this_: *mut Self = self;
        if lphwnd.is_null() {
            return E_INVALIDARG;
        }
        *lphwnd = (*this_).__base0.m_hWnd;
        return S_OK;
    }
    pub unsafe fn ContextSensitiveHelp(&mut self, fEnterMode: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn CloseDW(&mut self, dwReserved: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        TRACE!("CloseDW called\n");
        S_OK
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
        (*this_).m_fVisible = fShow;
        (*this_).__base0.ShowWindow(if fShow != 0 { (SW_SHOW as i32) } else { (SW_HIDE as i32) });
        return S_OK;
    }
    pub unsafe fn GetBandInfo(&mut self, dwBandID: DWORD, dwViewMode: DWORD, pdbi: *mut DESKBANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        if pdbi.is_null() {
            return E_INVALIDARG;
        }

        (*this_).m_dwBandID = dwBandID;

        if (*pdbi).dwMask & DBIM_MINSIZE != 0 {
            (*pdbi).ptMinSize.x = 200;
            (*pdbi).ptMinSize.y = 30;
        }

        if (*pdbi).dwMask & DBIM_MAXSIZE != 0 {
            (*pdbi).ptMaxSize.y = -1;
        }

        if (*pdbi).dwMask & DBIM_INTEGRAL != 0 {
            (*pdbi).ptIntegral.y = 1;
        }

        if (*pdbi).dwMask & DBIM_ACTUAL != 0 {
            (*pdbi).ptActual.x = 200;
            (*pdbi).ptActual.y = 30;
        }

        if (*pdbi).dwMask & DBIM_TITLE != 0 {
            (*this_)._GetTitle((*pdbi).wszTitle.as_mut_ptr(), _countof!((*pdbi).wszTitle) as INT);
        }

        if (*pdbi).dwMask & DBIM_MODEFLAGS != 0 {
            (*pdbi).dwModeFlags = DBIMF_NORMAL | DBIMF_VARIABLEHEIGHT;
        }

        if (*pdbi).dwMask & DBIM_BKCOLOR != 0 {
            (*pdbi).dwMask &= !DBIM_BKCOLOR;
        }

        return S_OK;
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;

        if pUnkSite == (*this_).m_pSite.Get() {
            return S_OK;
        }

        if pUnkSite.is_null() {
            (*this_).__base0.DestroyWindow();
            (*this_).__base0.m_hWnd = core::ptr::null_mut();
        }

        if pUnkSite != (*this_).m_pSite.Get() {
            (*this_).m_pSite = CComPtr::null();
        }

        if pUnkSite.is_null() {
            return S_OK;
        }

        let mut hwndParent: HWND = core::mem::zeroed();
        hr = IUnknown_GetWindow(pUnkSite, core::ptr::addr_of_mut!(hwndParent));
        if FAILED_UNEXPECTEDLY!(hr) {
            return E_INVALIDARG;
        }

        (*this_).m_pSite.assign(pUnkSite);

        if !(*this_).__base0.m_hWnd.is_null() {
            (*this_).__base0.SetParent(hwndParent); // Change its parent
        } else {
            let style: i32 = ((WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN) as i32);
            (*this_).Create(
                hwndParent,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (style) as DWORD,
                0,
                0u32,
            );
        }

        (*this_)._RegisterChangeNotify();

        return S_OK;
    }
    pub unsafe fn GetSite(&mut self, riid: &IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvSite.is_null() {
            return E_POINTER;
        }
        *ppvSite = (*this_).m_pSite.Get() as *mut core::ffi::c_void;
        return S_OK;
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
    pub unsafe fn Exec(&mut self, pguidCmdGroup: *const GUID,
        nCmdID: DWORD,
        nCmdexecopt: DWORD,
        pvaIn: *mut VARIANT,
        pvaOut: *mut VARIANT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        return IUnknown_QueryService(((*this_).m_pSite.as_ptr() as *mut core::ffi::c_void).cast(), guidService as *const GUID, riid as *const IID, ppvObject);
    }
    pub unsafe fn QueryContextMenu(&mut self, hmenu: HMENU,
        indexMenu: UINT,
        idCmdFirst: UINT,
        idCmdLast: UINT,
        uFlags: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn InvokeCommand(&mut self, lpici: LPCMINVOKECOMMANDINFO,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetCommandString(&mut self, idCmd: UINT_PTR,
        uType: UINT,
        pwReserved: *mut UINT,
        pszName: LPSTR,
        cchMax: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn UIActivateIO(&mut self, fActivate: BOOL, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        if fActivate != 0 {
            (*this_).m_hwndTreeView.__base0.SetFocus();
        }

        if !lpMsg.is_null() {
            TranslateMessage(lpMsg);
            DispatchMessage(lpMsg);
        }

        return S_OK;
    }
    pub unsafe fn HasFocusIO(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        return if (*this_).m_bFocused != 0 { S_OK } else { S_FALSE };
    }
    pub unsafe fn TranslateAcceleratorIO(&mut self, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        let SkipAccelerators: bool = (*this_).m_isEditing != 0
            || ((*this_).__base0.IsChild((*lpMsg).hwnd) == 0
                && (*lpMsg).hwnd != (*this_).__base0.m_hWnd);
        if (*lpMsg).message == WM_KEYDOWN && !SkipAccelerators {
            let hItem = (*this_).m_hwndTreeView.GetNextItem(core::ptr::null_mut(), (TVGN_CARET as u16));
            if hItem as usize != 0 {
                let pItem: *mut CItemData = (*this_)._GetItemData__0(hItem);
                if (*lpMsg).wParam == (VK_F2 as WPARAM)
                    && (*this_)._GetAttributesOfItem(pItem, SFGAO_CANRENAME) != 0
                {
                    (*this_).m_hwndTreeView.__base0.SetFocus();
                    (*this_).m_hwndTreeView.EditLabel(hItem);
                    return S_OK;
                }
                if (*lpMsg).wParam == (VK_DELETE as WPARAM)
                    && (*this_)._GetAttributesOfItem(pItem, SFGAO_CANDELETE) != 0
                {
                    let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
                    let mut pidlChild: LPCITEMIDLIST = core::ptr::null();
                    if SHBindToParent(
                        (*pItem).absolutePidl.Get(),
                        core::ptr::addr_of!(IID_IShellFolder),
                        pFolder.GetAddressOf() as *mut *mut core::ffi::c_void,
                        core::ptr::addr_of_mut!(pidlChild),
                    ) < 0
                    {
                        return S_FALSE;
                    }
                    return SHInvokeCommand(
                        (*this_).__base0.m_hWnd,
                        pFolder.Get(),
                        pidlChild,
                        b"delete\0".as_ptr() as *const i8,
                    );
                }
            }
        }

        if (*lpMsg).message == WM_SYSKEYDOWN
            && (*lpMsg).wParam == (VK_RETURN as WPARAM)
            && !SkipAccelerators
        {
            let pItem: *mut CItemData = (*this_)._GetItemData__1(TVGN_CARET);
            if !pItem.is_null() && (*this_)._GetAttributesOfItem(pItem, SFGAO_HASPROPSHEET) != 0 {
                let mut sei: SHELLEXECUTEINFOW = core::mem::zeroed();
                sei.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
                sei.fMask = SEE_MASK_INVOKEIDLIST;
                sei.hwnd = (*this_).m_hwndTreeView.op_to_HWND();
                sei.lpVerb = CPP_COM_WSTR_9B349295E8D5.as_ptr();
                sei.lpIDList = (*pItem).absolutePidl.Get() as *mut _;
                sei.nShow = (SW_SHOW as i32);
                ShellExecuteExW(core::ptr::addr_of_mut!(sei));
                return S_OK;
            } else {
                MessageBeep(0xFFFFFFFF);
            }
        }

        if (*lpMsg).hwnd == (*this_).__base0.m_hWnd
            || ((*this_).m_isEditing != 0 && (*this_).__base0.IsChild((*lpMsg).hwnd) != 0)
        {
            // TODO: Why is it doing this for m_hWnd for all messages?!
            TranslateMessage(lpMsg);
            DispatchMessage(lpMsg);
            return S_OK;
        }
        return S_FALSE;
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn IsDirty(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn Load(&mut self, pStm: *mut IStream) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn Save(&mut self, pStm: *mut IStream,
        fClearDirty: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetSizeMax(&mut self, pcbSize: *mut ULARGE_INTEGER,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn OnWinEvent(&mut self, hWnd: HWND,
        uMsg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
        theResult: *mut LRESULT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        S_OK
    }
    pub unsafe fn IsWindowOwner(&mut self, hWnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        return SHIsChildOrSelf((*this_).__base0.m_hWnd, hWnd);
    }
    pub unsafe fn Select(&mut self, pidl: LPCITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_)._UpdateBrowser(pidl, (TRUE) as BOOL, 0);
    }
    pub unsafe fn GetNavigateTarget(&mut self, pidl: PCIDLIST_ABSOLUTE, ppidlTarget: *mut PIDLIST_ABSOLUTE, pulAttrib: *mut ULONG) -> HRESULT {
        let this_: *mut Self = self;
        *pulAttrib = 0;
        let mut szPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        if SHGetPathFromIDListW(pidl, szPath.as_mut_ptr()) == 0 {
            return E_FAIL;
        }

        if lstrcmpiW(PathFindExtensionW(szPath.as_mut_ptr()), CPP_COM_WSTR_FE706C396A0C.as_ptr()) == 0 { // shortcut file?
            let mut szTarget: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            let hr: HRESULT = SHDOCVW_GetPathOfShortcut((*this_).__base0.m_hWnd, szPath.as_mut_ptr(), szTarget.as_mut_ptr());
            if (hr) >= 0 {
                lstrcpynW(szPath.as_mut_ptr(), szTarget.as_mut_ptr(), (_countof!(szPath)) as i32);
                *pulAttrib |= SFGAO_LINK;
            }
        }

        if PathIsDirectoryW(szPath.as_mut_ptr()) != 0 || PathIsRootW(szPath.as_mut_ptr()) != 0 {
            *pulAttrib |= SFGAO_FOLDER;
        }

        *ppidlTarget = ILCreateFromPathW(szPath.as_mut_ptr());
        return S_OK;
    }
    pub unsafe fn Invoke(&mut self, pidl: PCIDLIST_ABSOLUTE,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn OnSelectionChanged(&mut self, pidl: PCIDLIST_ABSOLUTE,
    ) -> HRESULT {
        let this_: *mut Self = self;
        S_OK
    }
    pub unsafe fn RefreshFlags(&mut self, pdwStyle: *mut DWORD, pdwExStyle: *mut DWORD, dwEnum: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        *pdwStyle = (*this_)._GetTVStyle();
        *pdwExStyle = (*this_)._GetTVExStyle();
        *dwEnum = (*this_)._GetEnumFlags();
        return S_OK;
    }
    pub unsafe fn CacheItem(&mut self, pidl: PCIDLIST_ABSOLUTE,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn DragEnter(&mut self, pObj: *mut IDataObject, glfKeyState: DWORD, pt: POINTL, pdwEffect: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_pCurObject.assign(pObj);
        // TreeView_GetSelection(hwnd) => SendMessage(hwnd, TVM_GETNEXTITEM, TVGN_CARET, 0)
        let hwndTreeView: HWND = (*this_).m_hwndTreeView.op_to_HWND();
        (*this_).m_oldSelected = SendMessageW(hwndTreeView, 0x110A, 9, 0) as HTREEITEM;
        return (*this_).DragOver(glfKeyState, pt, pdwEffect);
    }
    pub unsafe fn DragOver(&mut self, glfKeyState: DWORD, pt: POINTL, pdwEffect: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut info: TVHITTESTINFO = core::mem::zeroed();
        info.pt.x = pt.x;
        info.pt.y = pt.y;
        info.flags = (TVHT_ONITEM as u32);
        info.hItem = 0 as HTREEITEM;
        (*this_).__base0.ScreenToClient(core::ptr::addr_of_mut!(info.pt));

        // Move to the item selected by the treeview (don't change right pane)
        TreeView_HitTest!((*this_).m_hwndTreeView.op_to_HWND(), core::ptr::addr_of_mut!(info));

        let mut hr: HRESULT = 0;
        if (info.hItem as usize) == 0 {
            (*this_).m_childTargetNode = 0 as HTREEITEM;
            (*this_).m_pDropTarget = CComPtr::null();
            *pdwEffect = DROPEFFECT_NONE;
            return S_OK;
        }

        (*this_).m_mtxBlockNavigate += 1;
        TreeView_SelectItem!((*this_).m_hwndTreeView.op_to_HWND(), info.hItem);
        (*this_).m_mtxBlockNavigate -= 1;

        // Delegate to shell folder
        if !(*this_).m_pDropTarget.is_null() && info.hItem != (*this_).m_childTargetNode {
            (*this_).m_pDropTarget = CComPtr::null();
        }

        if info.hItem != (*this_).m_childTargetNode {
            let pItemData: *mut CItemData = (*this_)._GetItemData__0(info.hItem);
            if pItemData.is_null() {
                return E_FAIL;
            }

            let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
            if _ILIsDesktop((*pItemData).absolutePidl.Get()) != 0 {
                pFolder = CComPtr::from_addref((*this_).m_pDesktop.Get());
            } else {
                hr = (*(*this_).m_pDesktop.Get()).BindToObject(
                    (*pItemData).absolutePidl.Get(),
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(IID_IShellFolder),
                    pFolder.GetAddressOf() as *mut *mut core::ffi::c_void,
                );
                if !(hr >= 0) {
                    /* Don't allow dnd since we couldn't get our folder object */

                    *pdwEffect = DROPEFFECT_NONE;
                    return E_FAIL;
                }
            }

            hr = (*pFolder.Get()).CreateViewObject(
                (*this_).__base0.m_hWnd,
                core::ptr::addr_of!(IID_IDropTarget),
                (*this_).m_pDropTarget.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if !(hr >= 0) {
                /* Don't allow dnd since we couldn't get our drop target */

                *pdwEffect = DROPEFFECT_NONE;
                return E_FAIL;
            }

            hr = (*(*this_).m_pDropTarget.Get()).DragEnter(
                (*this_).m_pCurObject.Get(),
                glfKeyState,
                pt,
                pdwEffect,
            );
            (*this_).m_childTargetNode = info.hItem;
        }

        if !(*this_).m_pDropTarget.is_null() {
            hr = (*(*this_).m_pDropTarget.Get()).DragOver(glfKeyState, pt, pdwEffect);
        }

        return S_OK;
    }
    pub unsafe fn DragLeave(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_mtxBlockNavigate += 1;
        // TreeView_SelectItem(hwnd, hitem) expands to SendMessage(hwnd, TVM_SELECTITEM, TVGN_CARET, hitem)
        SendMessageW(
            (*this_).m_hwndTreeView.op_to_HWND(),
            0x110B, // TVM_SELECTITEM
            9,      // TVGN_CARET
            (*this_).m_oldSelected as LPARAM,
        );
        (*this_).m_mtxBlockNavigate -= 1;
        (*this_).m_childTargetNode = core::ptr::null_mut();
        if !(*this_).m_pCurObject.is_null() {
            (*this_).m_pCurObject = CComPtr::null();
        }
        return S_OK;
    }
    pub unsafe fn Drop(&mut self, pObj: *mut IDataObject, glfKeyState: DWORD, pt: POINTL, pdwEffect: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_pDropTarget.is_null() {
            return E_FAIL;
        }
        (*(*this_).m_pDropTarget.Get()).Drop(pObj, glfKeyState, pt, pdwEffect);
        (*this_).DragLeave();
        return S_OK;
    }
    pub unsafe fn QueryContinueDrag(&mut self, fEscapePressed: BOOL, grfKeyState: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if fEscapePressed != 0 {
            return DRAGDROP_S_CANCEL;
        }
        if (grfKeyState & MK_LBUTTON) != 0 || (grfKeyState & MK_RBUTTON) != 0 {
            return S_OK;
        }
        return DRAGDROP_S_DROP;
    }
    pub unsafe fn GiveFeedback(&mut self, dwEffect: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        DRAGDROP_S_USEDEFAULTCURSORS
    }
    pub unsafe fn OnFinalMessage(&mut self, arg0: HWND) {
        let this_: *mut Self = self;}
    pub unsafe fn _CreateTreeView__body(&mut self, hwndParent: HWND) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).RefreshFlags(
            core::ptr::addr_of_mut!((*this_).m_dwTVStyle),
            core::ptr::addr_of_mut!((*this_).m_dwTVExStyle),
            core::ptr::addr_of_mut!((*this_).m_dwEnumFlags),
        );
        let hwndTV: HWND = CreateWindowExW(
            (*this_).m_dwTVExStyle,
            (WC_TREEVIEWW).as_ptr(),
            core::ptr::null_mut(),
            (*this_).m_dwTVStyle,
            0,
            0,
            0,
            0,
            hwndParent,
            UlongToHandle!(IDW_TREEVIEW) as HMENU,
            instance,
            core::ptr::null_mut(),
        );
        ATLASSERT!(hwndTV);
        if hwndTV.is_null() {
            return E_FAIL;
        }

        (*this_).m_hwndTreeView.__base0.Attach(hwndTV);
        RegisterDragDrop(
            (*this_).m_hwndTreeView.op_to_HWND(),
            core::ptr::addr_of_mut!((*this_).__base11) as *mut IDropTarget,
        );

        // Init the treeview here
        let mut hr: HRESULT = SHGetDesktopFolder((*this_).m_pDesktop.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        (*this_).m_pidlRoot.Free();
        hr = SHGetFolderLocation(
            (*this_).__base0.m_hWnd,
            (*this_)._GetRootCsidl(),
            core::ptr::null_mut(),
            0,
            (*this_).m_pidlRoot.GetAddressOf(),
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        // Create image list and set
        let mut piml: *mut IImageList = core::ptr::null_mut();
        hr = SHGetImageList(
            (SHIL_SMALL as i32),
            core::ptr::addr_of!(IID_IImageList),
            core::ptr::addr_of_mut!(piml) as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        TreeView_SetImageList!(
            (*this_).m_hwndTreeView.op_to_HWND(),
            piml as HIMAGELIST,
            TVSIL_NORMAL,
        );
        return S_OK;
    }
    pub unsafe fn _DestroyTreeView__body(&mut self) {
        let this_: *mut Self = self;
        /* Remove all items of the treeview */
        RevokeDragDrop((*this_).m_hwndTreeView.op_to_HWND());
        TreeView_DeleteAllItems!((*this_).m_hwndTreeView.op_to_HWND());
        (*this_).m_hwndTreeView.__base0.DestroyWindow();
        (*this_).m_pDesktop = CComPtr::null();
        (*this_).m_hRoot = core::ptr::null_mut();
    }
    pub unsafe fn _DestroyToolbar__body(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_hwndToolbar.__base0.DestroyWindow();
    }
    pub unsafe fn _RegisterChangeNotify(&mut self) {
        let this_: *mut Self = self;
        // Register shell notification
        let mut shcne = SHChangeNotifyEntry {
            pidl: (*this_).m_pidlRoot.Get() as _,
            fRecursive: (TRUE as i32),
        };
        (*this_).m_shellRegID = SHChangeNotifyRegister(
            (*this_).__base0.m_hWnd,
            ((SHCNRF_NewDelivery | SHCNRF_ShellLevel) as i32),
            TARGET_EVENTS,
            WM_USER_SHELLEVENT,
            1,
            core::ptr::addr_of_mut!(shcne),
        );
        if (*this_).m_shellRegID == 0 {
        }
    }
    pub unsafe fn _UnregisterChangeNotify(&mut self) {
        let this_: *mut Self = self;
        SHChangeNotifyDeregister((*this_).m_shellRegID);
        (*this_).m_shellRegID = 0;
    }
    pub unsafe fn OnTreeItemExpanding(&mut self, pnmtv: LPNMTREEVIEWW) -> BOOL {
        let this_: *mut Self = self;
        let mut pItemData: *mut CItemData = core::ptr::null_mut();

        if (*pnmtv).action == TVE_COLLAPSE
        {
            if (*pnmtv).itemNew.hItem == (*this_).m_hRoot
            {
                // Prenvent root from collapsing
                (*pnmtv).itemNew.mask |= TVIF_STATE;
                (*pnmtv).itemNew.stateMask |= TVIS_EXPANDED;
                (*pnmtv).itemNew.state &= !TVIS_EXPANDED;
                (*pnmtv).action = TVE_EXPAND;
                return (TRUE) as BOOL;
            }
        }

        if (*pnmtv).action == TVE_EXPAND
        {
            // Grab our directory PIDL
            pItemData = (*this_)._GetItemData__0((*pnmtv).itemNew.hItem);
            // We have it, let's try
            if !pItemData.is_null() && (*pItemData).expanded == 0
            {
                if (*this_)._InsertSubitems((*pnmtv).itemNew.hItem, (*pItemData).absolutePidl.as_ptr()) != 0
                {
                    (*pItemData).expanded = (TRUE as i32);
                }
                else
                {
                    // remove subitem "+" since we failed to add subitems
                    let mut tvItem: TVITEMW = TVITEMW {
                        mask: TVIF_CHILDREN,
                        hItem: (*pnmtv).itemNew.hItem,
                        ..core::mem::zeroed()
                    };
                    tvItem.cChildren = 0;
                    TreeView_SetItem!((*this_).m_hwndTreeView.op_to_HWND(), core::ptr::addr_of_mut!(tvItem));
                }
            }
        }
        return (FALSE) as BOOL;
    }
    pub unsafe fn OnTreeItemDeleted(&mut self, pnmtv: LPNMTREEVIEWW) -> BOOL {
        let this_: *mut Self = self;
        // Navigate to parent when deleting selected item
        let hItem: HTREEITEM = (*pnmtv).itemOld.hItem;
        // TreeView_GetParent(m_hwndTreeView, hItem): TVM_GETNEXTITEM (0x110A) with TVGN_PARENT (3)
        let hParent: HTREEITEM = (SendMessageW((*this_).m_hwndTreeView.op_to_HWND(), 0x110A, 3, hItem as LPARAM) as HTREEITEM);
        if !hParent.is_null() && ((SendMessageW((*this_).m_hwndTreeView.op_to_HWND(), 0x110A, 9, 0) as HTREEITEM) == hItem) {
            // TreeView_SelectItem(m_hwndTreeView, hParent): TVM_SELECTITEM (0x110B) with TVGN_CARET (9)
            SendMessageW((*this_).m_hwndTreeView.op_to_HWND(), 0x110B, 9, hParent as LPARAM);
        }

        /* Destroy memory associated to our node */
        let pItemData: *mut CItemData = (*this_)._GetItemData__0(hItem);
        if pItemData.is_null() {
            return (FALSE) as BOOL;
        }

        CItemData__delete(pItemData);

        return (TRUE) as BOOL;
    }
    pub unsafe fn _OnSelectionChanged(&mut self, pnmtv: LPNMTREEVIEWW) {
        let this_: *mut Self = self;
        let hItem: HTREEITEM = (*pnmtv).itemNew.hItem;
        if hItem == core::mem::zeroed::<HTREEITEM>() {
            return;
        }
        let pItemData: *mut CItemData = (*this_)._GetItemData__0(hItem);
        if !pItemData.is_null() {
            (*this_).OnSelectionChanged((*pItemData).absolutePidl.as_ptr());
        }
    }
    pub unsafe fn OnTreeItemDragging(&mut self, pnmtv: LPNMTREEVIEWW, isRightClick: BOOL) {
        let this_: *mut Self = self;
        let pItemData: *mut CItemData = (*this_)._GetItemData__0((*pnmtv).itemNew.hItem);
        if pItemData.is_null() {
            return;
        }

        let mut hr: HRESULT;
        let mut pSrcFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut pLast: LPCITEMIDLIST = core::ptr::null();
        hr = SHBindToParent(
            (*pItemData).absolutePidl.Get(),
            &IID_IShellFolder,
            pSrcFolder.GetAddressOf() as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(pLast),
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return;
        }

        let mut attrs: SFGAOF = SFGAO_CANCOPY | SFGAO_CANMOVE | SFGAO_CANLINK;
        (*pSrcFolder.Get()).GetAttributesOf(
            1,
            core::ptr::addr_of_mut!(pLast),
            core::ptr::addr_of_mut!(attrs),
        );

        let mut dwEffect: DWORD = 0;
        if attrs & SFGAO_CANCOPY != 0 {
            dwEffect |= DROPEFFECT_COPY;
        }
        if attrs & SFGAO_CANMOVE != 0 {
            dwEffect |= DROPEFFECT_MOVE;
        }
        if attrs & SFGAO_CANLINK != 0 {
            dwEffect |= DROPEFFECT_LINK;
        }

        let mut pObj: CComPtr<IDataObject> = CComPtr::new();
        hr = (*pSrcFolder.Get()).GetUIObjectOf(
            (*this_).__base0.m_hWnd,
            1,
            core::ptr::addr_of_mut!(pLast),
            &IID_IDataObject,
            core::ptr::null_mut(),
            pObj.GetAddressOf() as *mut LPVOID,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return;
        }

        DoDragDrop(
            pObj.Get(),
            (core::ptr::addr_of_mut!((*this_).__base3)).cast(),
            dwEffect,
            core::ptr::addr_of_mut!(dwEffect),
        );
    }
    pub unsafe fn OnBeginLabelEdit(&mut self, dispInfo: LPNMTVDISPINFOW) -> LRESULT {
        let this_: *mut Self = self;
        let mut dwAttr: DWORD = SFGAO_CANRENAME;
        let mut pParent: CComPtr<IShellFolder> = CComPtr::new();
        let mut pChild: LPCITEMIDLIST = core::ptr::null();
        let mut hr: HRESULT = 0;
        let hWndEdit: HWND = TreeView_GetEditControl!((*dispInfo).hdr.hwndFrom);

        SHFree(((*this_).m_OriginalRename).cast());
        (*this_).m_OriginalRename = core::ptr::null_mut();
        let info: *mut CItemData = (*this_)._GetItemData__0((*dispInfo).item.hItem);
        if info.is_null() || (hWndEdit as usize) == 0 {
            return (TRUE) as LRESULT;
        }

        hr = SHBindToParent(
            (*info).absolutePidl.Get(),
            core::ptr::addr_of!(IID_IShellFolder),
            pParent.GetAddressOf() as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(pChild),
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return (TRUE) as LRESULT;
        }

        hr = (*pParent.Get()).GetAttributesOf(
            1,
            core::ptr::addr_of_mut!(pChild) as *const _,
            core::ptr::addr_of_mut!(dwAttr),
        );
        if (hr >= 0) && (dwAttr & SFGAO_CANRENAME) != 0 {
            let mut szName: [u16; MAX_PATH as usize] = [0u16; MAX_PATH as usize];
            if (*this_)._GetNameOfItem__0(
                pParent.Get(),
                pChild,
                SHGDN_FOREDITING | SHGDN_INFOLDER,
                szName.as_mut_ptr(),
            ) >= 0
            {
                let mut cchLimit: i32 = (MAX_PATH as i32);
                let mut pINL: CComPtr<IItemNameLimits> = CComPtr::new();
                if (*pParent.Get()).QueryInterface(
                    core::ptr::addr_of!(IID_IItemNameLimits),
                    pINL.GetAddressOf() as *mut *mut core::ffi::c_void,
                ) >= 0
                {
                    (*pINL.Get()).GetMaxLength(szName.as_mut_ptr(), core::ptr::addr_of_mut!(cchLimit));
                }
                CWindow::SendMessageW__1(
                    hWndEdit,
                    EM_LIMITTEXT,
                    cchLimit as WPARAM,
                    0,
                );
                SHLimitInputEdit(hWndEdit, pParent.Get());
                SetWindowTextW(hWndEdit, szName.as_mut_ptr());
                SHStrDupW(szName.as_mut_ptr(), core::ptr::addr_of_mut!((*this_).m_OriginalRename));
            }
            (*this_).m_isEditing = (TRUE as i32);
            (*this_).m_oldSelected = core::ptr::null_mut();
            return (FALSE) as LRESULT;
        }
        return (TRUE) as LRESULT;
    }
    pub unsafe fn OnEndLabelEdit(&mut self, dispInfo: LPNMTVDISPINFOW) -> LRESULT {
        let this_: *mut Self = self;
        let info: *mut CItemData = (*this_)._GetItemData__0((*dispInfo).item.hItem);
        let mut hr: HRESULT;
        let mut AllowTreeSetNewName: BOOL = (TRUE) as BOOL;

        (*this_).m_isEditing = (FALSE as i32);
        if (*this_).m_oldSelected as usize != 0 {
            (*this_).m_mtxBlockNavigate += 1;
            // TreeView_SelectItem(m_hwndTreeView, m_oldSelected) == TVM_SELECTITEM / TVGN_CARET
            SendMessageW(
                (*this_).m_hwndTreeView.op_to_HWND(),
                0x110B,
                9,
                (*this_).m_oldSelected as LPARAM,
            );
            (*this_).m_mtxBlockNavigate -= 1;
        }

        if (*dispInfo).item.pszText.is_null() {
            return (FALSE) as LRESULT;
        }

        if !(*this_).m_OriginalRename.is_null() {
            // Case-sensitive
            let same: BOOL = (lstrcmpW((*this_).m_OriginalRename, (*dispInfo).item.pszText) == 0) as BOOL;
            SHFree((*this_).m_OriginalRename as LPVOID);
            (*this_).m_OriginalRename = core::ptr::null_mut();
            if same != 0 {
                return (FALSE) as LRESULT;
            }
        }

        let mut pParent: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlChild: *const ITEMIDLIST = core::ptr::null();
        let RenamedCurrent: BOOL = (((*this_)._IsCurrentLocation((*info).absolutePidl.Get())) == S_OK) as BOOL;

        hr = SHBindToParent(
            (*info).absolutePidl.Get(),
            core::ptr::addr_of!(IID_IShellFolder),
            pParent.GetAddressOf() as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(pidlChild),
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return (FALSE) as LRESULT;
        }

        let mut pidlNew: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        hr = (*pParent.Get()).SetNameOf(
            (*this_).__base0.m_hWnd,
            pidlChild,
            (*dispInfo).item.pszText,
            SHGDN_INFOLDER,
            pidlNew.GetAddressOf(),
        );
        if ((hr) >= 0) && !pidlNew.is_null() {
            let mut pPersist: CComPtr<IPersistFolder2> = CComPtr::new();
            hr = (*pParent.Get()).QueryInterface(
                core::ptr::addr_of!(IID_IPersistFolder2),
                pPersist.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if FAILED_UNEXPECTEDLY!(hr) {
                return (FALSE) as LRESULT;
            }

            let mut pidlParent: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
            hr = (*pPersist.Get()).GetCurFolder(pidlParent.GetAddressOf());
            if FAILED_UNEXPECTEDLY!(hr) {
                return (FALSE) as LRESULT;
            }

            let mut pidlNewAbs: CComHeapPtr<ITEMIDLIST> =
                CComHeapPtr::from_raw(ILCombine(pidlParent.Get(), pidlNew.Get()));

            // RegItems can be renamed to their default name (not the string we have in NMTVDISPINFO) by IShellFolder.
            // We should therefore try to manually update the name instead of letting the treeview do it for us.
            AllowTreeSetNewName = (((*this_)._UpdateItem(
                (*dispInfo).item.hItem,
                info,
                pidlNewAbs.Get(),
                UIF_ALL,
            )) < 0) as BOOL;
            if RenamedCurrent != 0 {
                (*this_)._UpdateBrowser(pidlNewAbs.Get(), (TRUE) as BOOL, SBSP_ACTIVATE_NOFOCUS); // The PIDL changed, the view needs to update
            } else {
                // Tell everyone if SetNameOf forgot, this causes IShellView to update itself when we rename a child
                SHChangeNotify(
                    (SHCNE_RENAMEFOLDER) as LONG,
                    SHCNF_IDLIST,
                    ((*info).absolutePidl.Get()).cast_const().cast(),
                    (pidlNewAbs.Get()).cast_const().cast(),
                );
            }
            return AllowTreeSetNewName as LRESULT;
        }
        return (FALSE) as LRESULT;
    }
    pub unsafe fn OnChangeNotify(&mut self, pidl0: LPCITEMIDLIST, mut pidl1: LPCITEMIDLIST, lEvent: LONG) {
        let this_: *mut Self = self;
        let mut hItem: HTREEITEM = core::ptr::null_mut();
        let mut pID: *mut CItemData = core::ptr::null_mut();
        // First switch: handle events without doing a full refresh
        if lEvent == (SHCNE_UPDATEITEM as LONG) || lEvent == (SHCNE_UPDATEDIR as LONG) {
            pidl1 = pidl0;
        }
        if lEvent == (SHCNE_UPDATEITEM as LONG) || lEvent == (SHCNE_UPDATEDIR as LONG) || lEvent == (SHCNE_RENAMEFOLDER as LONG) {
            hItem = (*this_)._FindItem(pidl0, core::ptr::addr_of_mut!(pID), core::ptr::null_mut());
            if hItem != core::ptr::null_mut() && ((*this_)._UpdateItem(hItem, pID, pidl1, (CNSCBand_UPDATEITEMFLAGS_UIF_ALL | CNSCBand_UPDATEITEMFLAGS_UIF_GETREAL)) >= 0) {
                return;
            }
        } else if lEvent == (SHCNE_DRIVEREMOVED as LONG) || lEvent == (SHCNE_RMDIR as LONG) {
            hItem = (*this_)._FindItem(pidl0, core::ptr::addr_of_mut!(pID), core::ptr::null_mut());
            if hItem != core::ptr::null_mut() && TreeView_DeleteItem!((*this_).m_hwndTreeView.op_to_HWND(), hItem) != 0 {
                return;
            }
        }
        // Second switch
        if lEvent == (SHCNE_DRIVEADD as LONG)
            || lEvent == (SHCNE_MKDIR as LONG)
            || lEvent == (SHCNE_CREATE as LONG)
            || lEvent == (SHCNE_DRIVEREMOVED as LONG)
            || lEvent == (SHCNE_RMDIR as LONG)
            || lEvent == (SHCNE_DELETE as LONG)
            || lEvent == (SHCNE_RENAMEFOLDER as LONG)
            || lEvent == (SHCNE_RENAMEITEM as LONG)
            || lEvent == (SHCNE_UPDATEDIR as LONG)
            || lEvent == (SHCNE_UPDATEITEM as LONG)
            || lEvent == (SHCNE_ASSOCCHANGED as LONG)
        {
            (*this_).__base0.KillTimer(TIMER_ID_REFRESH as UINT_PTR);
            (*this_).__base0.SetTimer(TIMER_ID_REFRESH as UINT_PTR, 500, None);
        } else {
            // default: nothing
        }
    }
    pub unsafe fn _ExecuteCommand(&mut self, menu: &mut CComPtr<IContextMenu>, nCmd: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut pBrowserOleWnd: CComPtr<IOleWindow> = CComPtr::new();
        let mut hr: HRESULT = IUnknown_QueryService((*this_).m_pSite.Get(), &IID_IShellBrowser, &IID_IOleWindow, pBrowserOleWnd.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut browserWnd: HWND = core::mem::zeroed();
        hr = (*pBrowserOleWnd.Get()).GetWindow(core::ptr::addr_of_mut!(browserWnd));
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut cmi: CMINVOKECOMMANDINFO = core::mem::zeroed();
        cmi.cbSize = core::mem::size_of::<CMINVOKECOMMANDINFO>() as DWORD;
        cmi.lpVerb = MAKEINTRESOURCEA!(nCmd) as *const i8;
        cmi.hwnd = browserWnd;
        cmi.nShow = (SW_SHOW as i32);
        if GetKeyState((VK_SHIFT as i32)) < 0 {
            cmi.fMask |= CMIC_MASK_SHIFT_DOWN;
        }
        if GetKeyState((VK_CONTROL as i32)) < 0 {
            cmi.fMask |= CMIC_MASK_CONTROL_DOWN;
        }

        return (*menu.Get()).InvokeCommand(core::ptr::addr_of_mut!(cmi));
    }
    pub unsafe fn _InsertItem__0(&mut self, hParent: HTREEITEM, psfParent: *mut IShellFolder, pElt: LPCITEMIDLIST, mut pEltRelative: LPCITEMIDLIST, bSort: BOOL) -> HTREEITEM {
        let this_: *mut Self = self;
        /* Get the attributes of the node */
        let mut attrs: SFGAOF = (SFGAO_STREAM) | (SFGAO_HASSUBFOLDER);
        let mut hr: HRESULT = (*psfParent).GetAttributesOf(1, &mut pEltRelative as *mut LPCITEMIDLIST, &mut attrs as *mut SFGAOF);
        if FAILED_UNEXPECTEDLY!(hr) {
            return core::ptr::null_mut();
        }

        let mut wszDisplayName: [WCHAR; (MAX_PATH) as usize] = [0 as WCHAR; (MAX_PATH) as usize];
        hr = (*this_)._GetNameOfItem__1(psfParent, pEltRelative, wszDisplayName.as_mut_ptr());
        if FAILED_UNEXPECTEDLY!(hr) {
            return core::ptr::null_mut();
        }

        let mut iSelIcon: INT = -(1);
        let iIcon: INT = SHMapPIDLToSystemImageListIndex(psfParent, pEltRelative, &mut iSelIcon as *mut INT);

        let pChildInfo: *mut CItemData = CItemData__new_0();
        if pChildInfo.is_null() {

            return core::ptr::null_mut();
        }
        (*pChildInfo).expanded = (FALSE as i32);
        if ((*pChildInfo).Set(pElt)) < 0 { // TODO: Optimize this by taking ownership of pElt and call Attach
            CItemData__delete(pChildInfo);
            return core::ptr::null_mut();
        }

        // Set up our treeview template
        let mut tvInsert: TV_INSERTSTRUCT = core::mem::zeroed();
        tvInsert.hParent = hParent;
        tvInsert.hInsertAfter = TVI_LAST;
        tvInsert.__bindgen_anon_1.item.mask = (TVIF_PARAM) | (TVIF_TEXT) | (TVIF_IMAGE) | (TVIF_SELECTEDIMAGE) | (TVIF_CHILDREN);
        tvInsert.__bindgen_anon_1.item.cchTextMax = (MAX_PATH as i32);
        tvInsert.__bindgen_anon_1.item.pszText = wszDisplayName.as_mut_ptr();
        tvInsert.__bindgen_anon_1.item.iImage = iIcon;
        tvInsert.__bindgen_anon_1.item.iSelectedImage = if iSelIcon >= 0 { iSelIcon } else { iIcon };
        tvInsert.__bindgen_anon_1.item.lParam = pChildInfo as LPARAM;

        if (attrs & (SFGAO_STREAM)) == 0 && (attrs & (SFGAO_HASSUBFOLDER)) != 0 {
            tvInsert.__bindgen_anon_1.item.cChildren = 1;
        }

        let htiCreated: HTREEITEM = TreeView_InsertItem!((*this_).m_hwndTreeView.op_to_HWND(), &mut tvInsert as *mut TV_INSERTSTRUCT);

        if bSort != 0 {
            (*this_)._SortItems(hParent);
        }

        return htiCreated;
    }
    pub unsafe fn _InsertItem__1(&mut self, hParent: HTREEITEM, pElt: LPCITEMIDLIST, pEltRelative: LPCITEMIDLIST, bSort: BOOL) -> HTREEITEM {
        let this_: *mut Self = self;
        let mut psfFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut hr: HRESULT = SHBindToParent(pElt, &IID_IShellFolder, psfFolder.GetAddressOf() as *mut *mut core::ffi::c_void, core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hr) {
            return core::ptr::null_mut();
        }

        return (*this_)._InsertItem__0(hParent, psfFolder.Get(), pElt, pEltRelative, bSort);
    }
    pub unsafe fn _InsertSubitems(&mut self, hItem: HTREEITEM, entry: LPCITEMIDLIST) -> BOOL {
        let this_: *mut Self = self;
        let mut fetched: ULONG = 1;
        let mut uItemCount: ULONG = 0;

        let mut pEnum: CComPtr<IEnumIDList> = CComPtr::new();
        let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut hr: HRESULT = (*this_)._GetItemEnum(&mut pEnum, hItem, pFolder.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) {
            return (FALSE) as BOOL;
        }

        /* Don't redraw while we add stuff into the tree */
        (*this_).m_hwndTreeView.__base0.SendMessageW__0(WM_SETREDRAW, (FALSE) as WPARAM, 0);

        let mut pidlSub: LPITEMIDLIST = core::ptr::null_mut();
        while (((*pEnum.Get()).Next(1, core::ptr::addr_of_mut!(pidlSub), core::ptr::addr_of_mut!(fetched))) >= 0)
            && !pidlSub.is_null()
            && fetched != 0
        {
            let mut pidlSubComplete: LPITEMIDLIST = core::ptr::null_mut();
            pidlSubComplete = ILCombine(entry, pidlSub);

            if !(*this_)._InsertItem__0(hItem, pFolder.Get(), pidlSubComplete, pidlSub, FALSE as BOOL).is_null() {
                uItemCount += 1;
            }

            ILFree(pidlSubComplete);
            ILFree(pidlSub);
        }

        /* Let's do sorting */
        (*this_)._SortItems(hItem);

        /* Now we can redraw */
        (*this_).m_hwndTreeView.__base0.SendMessageW__0(WM_SETREDRAW, (TRUE) as WPARAM, 0);

        return (uItemCount > 0) as BOOL;
    }
    pub unsafe fn _UpdateBrowser(&mut self, pidlGoto: LPCITEMIDLIST, IgnoreSelfNavigation: BOOL, SBSP: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut pBrowserService: CComPtr<IShellBrowser> = CComPtr::new();
        let mut hr: HRESULT = IUnknown_QueryService(
            (*this_).m_pSite.Get(),
            core::ptr::addr_of!(SID_STopLevelBrowser),
            core::ptr::addr_of!(IID_IShellBrowser),
            pBrowserService.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        if (*this_)._IsCurrentLocation(pidlGoto) == S_OK { // Don't add duplicates to the travel log
            if IgnoreSelfNavigation != 0 {
                return S_FALSE;
            }

            let mut psv: CComPtr<IShellView> = CComPtr::new();
            hr = (*pBrowserService.Get()).QueryActiveShellView(psv.GetAddressOf());
            if hr >= 0 {
                hr = (*psv.Get()).Refresh();
            }
            if hr >= 0 {
                return hr;
            }
        }
        hr = (*pBrowserService.Get()).BrowseObject(pidlGoto, SBSP_SAMEBROWSER | SBSP_ABSOLUTE | SBSP);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        return S_OK;
    }
    pub unsafe fn _GetCurrentLocation(&mut self, ppidl: *mut PIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        *ppidl = core::ptr::null_mut();
        let mut psb: CComPtr<IShellBrowser> = CComPtr::new();
        let mut hr: HRESULT = IUnknown_QueryService(
            (*this_).m_pSite.Get(),
            &SID_STopLevelBrowser,
            &IID_IShellBrowser,
            psb.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut pbs: CComPtr<IBrowserService> = CComPtr::new();
        if ({
            hr = (*psb.Get()).QueryInterface(
                &IID_IBrowserService,
                pbs.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            hr
        } >= 0)
        {
            if ({
                hr = (*pbs.Get()).GetPidl(ppidl);
                hr
            } >= 0)
                && !(*ppidl).is_null()
            {
                return hr;
            }
        }

        let mut psv: CComPtr<IShellView> = CComPtr::new();
        if !FAILED_UNEXPECTEDLY!({
            hr = (*psb.Get()).QueryActiveShellView(psv.GetAddressOf());
            hr
        }) {
            if ({
                hr = if !psv.as_ptr().is_null() {
                    SHDOCVW_GetCurrentLocationFromView(&mut *psv.as_ptr(), ppidl)
                } else {
                    E_FAIL
                };
                hr
            } >= 0)
            {
                return hr;
            }
        }
        return hr;
    }
    pub unsafe fn _IsCurrentLocation(&mut self, pidl: PCIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        if pidl.is_null() {
            return E_INVALIDARG;
        }
        let mut hr: HRESULT = E_FAIL;
        let mut location: PIDLIST_ABSOLUTE = core::ptr::null_mut();
        hr = (*this_)._GetCurrentLocation(core::ptr::addr_of_mut!(location));
        if hr >= 0 {
            hr = if SHELL_IsEqualAbsoluteID(location, pidl) != 0 {
                S_OK
            } else {
                S_FALSE
            };
        }
        ILFree(location);
        return hr;
    }
    pub unsafe fn _Refresh(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_hwndTreeView.__base0.SendMessageW__0(WM_SETREDRAW, (FALSE) as WPARAM, 0);
        (*this_)._RefreshRecurse(if (*this_)._WantsRootItem() != 0 { (*this_).m_hRoot } else { TVI_ROOT });
        (*this_).m_hwndTreeView.__base0.SendMessageW__0(WM_SETREDRAW, (TRUE) as WPARAM, 0);
    }
    pub unsafe fn _RefreshRecurse(&mut self, hTarget: HTREEITEM) {
        let this_: *mut Self = self;
        let mut pEnum: CComPtr<IEnumIDList> = CComPtr::new();
        let mut hrEnum: HRESULT = (*this_)._GetItemEnum(&mut pEnum, hTarget, core::ptr::null_mut());

        // Delete zombie items
        let mut hItem: HTREEITEM = core::mem::zeroed();
        let mut hNextItem: HTREEITEM = core::mem::zeroed();
        hItem = TreeView_GetChild!((*this_).m_hwndTreeView.op_to_HWND(), hTarget);
        while hItem != core::mem::zeroed() {
            hNextItem = TreeView_GetNextSibling!((*this_).m_hwndTreeView.op_to_HWND(), hItem);

            if (hrEnum >= 0) && (*this_)._IsTreeItemInEnum(hItem, pEnum.Get()) == 0 {
                TreeView_DeleteItem!((*this_).m_hwndTreeView.op_to_HWND(), hItem);
            }
            hItem = hNextItem;
        }

        pEnum.assign(core::ptr::null_mut());
        hrEnum = (*this_)._GetItemEnum(&mut pEnum, hTarget, core::ptr::null_mut());

        let mut pItemData: *mut CItemData = if hTarget == TVI_ROOT {
            core::ptr::null_mut()
        } else {
            (*this_)._GetItemData__0(hTarget)
        };

        // Insert new items and update items
        if hrEnum >= 0 {
            let mut pidlTemp: CComHeapPtr<ITEMIDLIST_RELATIVE> = CComHeapPtr::new();
            while (*pEnum.Get()).Next(1, pidlTemp.GetAddressOf(), core::ptr::null_mut())
                == S_OK
            {
                if (*this_)._TreeItemHasThisChild(hTarget, pidlTemp.Get()) == 0 {
                    if !pItemData.is_null() {
                        let mut pidlAbsolute: CComHeapPtr<ITEMIDLIST> =
                            CComHeapPtr::from_raw(ILCombine(
                                (*pItemData).absolutePidl.Get(),
                                pidlTemp.Get(),
                            ));
                        (*this_)._InsertItem__1(
                            hTarget,
                            pidlAbsolute.Get(),
                            pidlTemp.Get(),
                            TRUE as BOOL,
                        );
                    } else {
                        let mut pidlAbsolute: CComHeapPtr<ITEMIDLIST> =
                            CComHeapPtr::from_raw(ILCombine(
                                (*this_).m_pidlRoot.Get(),
                                pidlTemp.Get(),
                            ));
                        (*this_)._InsertItem__1(
                            hTarget,
                            pidlAbsolute.Get(),
                            pidlTemp.Get(),
                            TRUE as BOOL,
                        );
                    }
                }
                pidlTemp.Free();
            }
        }

        // Update children and recurse
        hItem = TreeView_GetChild!((*this_).m_hwndTreeView.op_to_HWND(), hTarget);
        while hItem != core::mem::zeroed() {
            hNextItem = TreeView_GetNextSibling!((*this_).m_hwndTreeView.op_to_HWND(), hItem);

            let mut item: TV_ITEMW = core::mem::zeroed();
            item.mask = TVIF_HANDLE | TVIF_CHILDREN;
            item.hItem = hItem;
            item.cChildren = (*this_)._ItemHasAnyChild(hItem);
            TreeView_SetItem!((*this_).m_hwndTreeView.op_to_HWND(), core::ptr::addr_of_mut!(item));

            if (TreeView_GetItemState!((*this_).m_hwndTreeView.op_to_HWND(), hItem, TVIS_EXPANDEDONCE)
                & TVIS_EXPANDEDONCE)
                != 0
            {
                (*this_)._RefreshRecurse(hItem);
            }
            hItem = hNextItem;
        }
    }
    pub unsafe fn _IsTreeItemInEnum(&mut self, hItem: HTREEITEM, pEnum: *mut IEnumIDList) -> BOOL {
        let this_: *mut Self = self;
        let mut pItemData: *mut CItemData = (*this_)._GetItemData__0(hItem);
        if pItemData.is_null() {
            return (FALSE) as BOOL;
        }

        (*pEnum).Reset();

        let mut pidlTemp: CComHeapPtr<ITEMIDLIST_RELATIVE> = CComHeapPtr::new();
        while (*pEnum).Next(1, pidlTemp.GetAddressOf(), core::ptr::null_mut()) == S_OK {
            if ILIsEqual(pidlTemp.Get() as *const _, (*pItemData).GetLeaf() as *const _) != 0 {
                return (TRUE) as BOOL;
            }

            pidlTemp.Free();
        }

        return (FALSE) as BOOL;
    }
    pub unsafe fn _TreeItemHasThisChild(&mut self, mut hItem: HTREEITEM, pidlChild: PCITEMID_CHILD) -> BOOL {
        let this_: *mut Self = self;
        hItem = SendMessageW((*this_).m_hwndTreeView.op_to_HWND(), 0x110A, 4, hItem as LPARAM) as HTREEITEM; // TreeView_GetChild
        while !hItem.is_null() {
            let pItemData: *mut CItemData = (*this_)._GetItemData__0(hItem);
            if ((ILIsEqual((*pItemData).GetLeaf(), pidlChild)) != 0) {
                return (TRUE) as BOOL;
            }
            hItem = SendMessageW((*this_).m_hwndTreeView.op_to_HWND(), 0x110A, 1, hItem as LPARAM) as HTREEITEM; // TreeView_GetNextSibling
        }

        return (FALSE) as BOOL;
    }
    pub unsafe fn _FindItem(&mut self, pidl: PCIDLIST_ABSOLUTE, ppData: *mut *mut CItemData, hBase: HTREEITEM) -> HTREEITEM {
        let this_: *mut Self = self;
        let mut hItem: HTREEITEM = if !hBase.is_null() { hBase } else { TreeView_GetRoot!((*this_).m_hwndTreeView.op_to_HWND()) };
        while !hItem.is_null() {
            let pData: *mut CItemData = (*this_)._GetItemData__0(hItem);
            if ILIsEqual((*pData).absolutePidl.as_ptr(), pidl) != 0 {
                if !ppData.is_null() {
                    *ppData = pData;
                }
                return hItem;
            }
            let mut hChild: HTREEITEM = TreeView_GetChild!((*this_).m_hwndTreeView.op_to_HWND(), hItem);
            if !hChild.is_null() {
                hChild = (*this_)._FindItem(pidl, ppData, hChild);
                if !hChild.is_null() {
                    return hChild;
                }
            }
            hItem = TreeView_GetNextSibling!((*this_).m_hwndTreeView.op_to_HWND(), hItem);
        }
        core::ptr::null_mut()
    }
    pub unsafe fn _UpdateItem(&mut self, hItem: HTREEITEM, pData: *mut CItemData, pidl: PCIDLIST_ABSOLUTE, UIF: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = S_OK;
        let mut pSF: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlItem: PCUITEMID_CHILD = core::ptr::null();
        let mut absolutePidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        let mut childPidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        let mut tempPidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        hr = SHILClone(pidl, absolutePidl.put());
        if hr < 0 {
            return hr;
        }
        if (UIF & (CNSCBand_UPDATEITEMFLAGS_UIF_TEXT | CNSCBand_UPDATEITEMFLAGS_UIF_IMAGE | CNSCBand_UPDATEITEMFLAGS_UIF_GETREAL)) != 0 {
            hr = SHBindToParent(
                pidl,
                &IID_IShellFolder,
                pSF.GetAddressOf() as *mut *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(pidlItem),
            );
        }
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        if (UIF & CNSCBand_UPDATEITEMFLAGS_UIF_GETREAL) != 0 {
            hr = SHGetRealIDL(pSF.Get(), pidlItem, childPidl.put());
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
            ILRemoveLastID(absolutePidl.Get());
            hr = SHILCombine(absolutePidl.Get(), childPidl.Get(), tempPidl.put());
            if hr < 0 {
                return hr;
            }
            absolutePidl.Attach(tempPidl.Detach());
            pidlItem = childPidl.Get() as PCUITEMID_CHILD;
        }

        let mut szName: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        if (UIF & CNSCBand_UPDATEITEMFLAGS_UIF_TEXT) != 0 {
            hr = (*this_)._GetNameOfItem__1(pSF.Get(), pidlItem, szName.as_mut_ptr());
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
        }
        let mut tvi: TVITEM = core::mem::zeroed();
        tvi.hItem = hItem;
        tvi.mask = TVIF_HANDLE | (UIF & (TVIF_TEXT));
        tvi.pszText = szName.as_mut_ptr();
        if (UIF & CNSCBand_UPDATEITEMFLAGS_UIF_IMAGE) != 0
            && GetImageListIndex(pSF.Get(), pidlItem, core::ptr::addr_of_mut!(tvi))
        {
            tvi.mask |= TVIF_IMAGE | TVIF_SELECTEDIMAGE;
        }
        if ((TreeView_SetItem!((*this_).m_hwndTreeView.op_to_HWND(), core::ptr::addr_of_mut!(tvi))) == 0) {
            return E_FAIL;
        }
        (*pData).Attach(absolutePidl.Detach());
        (*this_)._SortItems(TreeView_GetParent!((*this_).m_hwndTreeView.op_to_HWND(), hItem));
        return S_OK;
    }
    pub unsafe fn _GetItemEnum(&mut self, pEnum: &mut CComPtr<IEnumIDList>, hItem: HTREEITEM, mut ppFolder: *mut *mut IShellFolder) -> HRESULT {
        let this_: *mut Self = self;
        let mut psfDesktop: CComPtr<IShellFolder> = CComPtr::new();
        let mut hr: HRESULT = SHGetDesktopFolder(psfDesktop.GetAddressOf() as *mut *mut IShellFolder);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
        if ppFolder.is_null() {
            ppFolder = pFolder.GetAddressOf();
        }

        if hItem == (*this_).m_hRoot && hItem != core::ptr::null_mut() {
            *ppFolder = psfDesktop.Get();
            (**ppFolder).AddRef();
        } else {
            let pItemData: *mut CItemData = (*this_)._GetItemData__0(hItem);
            if pItemData.is_null() && hItem == TVI_ROOT && (*this_)._WantsRootItem() == 0 {
                hr = (*psfDesktop.Get()).BindToObject((*this_).m_pidlRoot.as_ptr(), core::ptr::null_mut(), &IID_IShellFolder, ppFolder as *mut *mut core::ffi::c_void);
            } else {
                hr = (*psfDesktop.Get()).BindToObject((*pItemData).absolutePidl.as_ptr(), core::ptr::null_mut(), &IID_IShellFolder, ppFolder as *mut *mut core::ffi::c_void);
            }
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
        }

        return (**ppFolder).EnumObjects(core::ptr::null_mut(), (*this_)._GetEnumFlags(), pEnum.GetAddressOf());
    }
    pub unsafe fn _ItemHasAnyChild(&mut self, hItem: HTREEITEM) -> BOOL {
        let this_: *mut Self = self;
        let mut pEnum: CComPtr<IEnumIDList> = CComPtr::new();
        let mut hr: HRESULT = (*this_)._GetItemEnum(&mut pEnum, hItem, core::ptr::null_mut());
        if hr < 0 {
            return (FALSE) as BOOL;
        }

        let mut pidlTemp: CComHeapPtr<ITEMIDLIST_RELATIVE> = CComHeapPtr::new();
        hr = (*pEnum.Get()).Next(1, pidlTemp.GetAddressOf(), core::ptr::null_mut());
        return (hr >= 0) as BOOL;
    }
    pub unsafe fn _AddFavorite(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut pidlCurrent: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        (*this_)._GetCurrentLocation(pidlCurrent.GetAddressOf());

        let mut pParent: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlLast: LPCITEMIDLIST = core::ptr::null();
        let hr: HRESULT = SHBindToParent(
            pidlCurrent.as_ptr(),
            core::ptr::addr_of!(IID_IShellFolder),
            pParent.GetAddressOf() as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(pidlLast),
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        return AddItemToFavorites((*this_).__base0.m_hWnd, pParent.Get(), pidlLast);
    }
    pub unsafe fn OnContextMenu(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let hwndTarget: HWND = wParam as HWND;
        if !hwndTarget.is_null() && (hwndTarget == (*this_).m_hwndToolbar.op_to_HWND() || hwndTarget == (*this_).__base0.m_hWnd) {
            return 0;
        }

        let hItem: HTREEITEM = TreeView_GetSelection!((*this_).m_hwndTreeView.op_to_HWND());
        if hItem.is_null() {
            return 0;
        }

        let mut pt: POINT = POINT { x: (LOWORD!(lParam) as SHORT) as _, y: (HIWORD!(lParam) as SHORT) as _ };
        if (lParam as UINT) == (1 as UINT).wrapping_neg() {
            let mut rc: RECT = core::mem::zeroed::<RECT>();
            if TreeView_GetItemRect!((*this_).m_hwndTreeView.op_to_HWND(), hItem, core::ptr::addr_of_mut!(rc), TRUE) != 0 {
                // Center of item rectangle
                pt.x = (rc.left + rc.right) / 2;
                pt.y = (rc.top + rc.bottom) / 2;
            }
            (*this_).__base0.ClientToScreen__0(core::ptr::addr_of_mut!(pt));
        }

        let info: *mut CItemData = (*this_)._GetItemData__0(hItem);
        if info.is_null() {
            return 0;
        }

        let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlChild: *const ITEMIDLIST = core::ptr::null();
        let mut hr: HRESULT = SHBindToParent((*info).absolutePidl.as_ptr(), &IID_IShellFolder, pFolder.GetAddressOf() as *mut *mut core::ffi::c_void, core::ptr::addr_of_mut!(pidlChild));
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }

        let mut contextMenu: CComPtr<IContextMenu> = CComPtr::new();
        hr = (*pFolder.Get()).GetUIObjectOf((*this_).__base0.m_hWnd, 1, core::ptr::addr_of_mut!(pidlChild), &IID_IContextMenu, core::ptr::null_mut(), contextMenu.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }

        IUnknown_SetSite(contextMenu.as_ptr() as *mut IUnknown, (core::ptr::addr_of_mut!((*this_).__base1) as *mut IDeskBand).cast());

        let mut cmf: UINT = CMF_EXPLORE;
        let mut attr: SFGAOF = SFGAO_CANRENAME;
        hr = (*pFolder.Get()).GetAttributesOf(1, core::ptr::addr_of_mut!(pidlChild), core::ptr::addr_of_mut!(attr));
        if (hr >= 0) && ((attr & SFGAO_CANRENAME) != 0) {
            cmf |= CMF_CANRENAME;
        }

        let mut menuTemp: CMenuTemp = CMenuTemp__make_0(CreatePopupMenu());
        let idCmdFirst: UINT = max!(FCIDM_SHVIEWFIRST, 1);
        hr = (*contextMenu.Get()).QueryContextMenu(menuTemp.op_to_HMENU(), 0, idCmdFirst, FCIDM_SHVIEWLAST, cmf);
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }
        SHELL_RemoveVerb((contextMenu.as_ptr() as *mut IUnknown).cast(), idCmdFirst, menuTemp.op_to_HMENU(), CPP_COM_WSTR_AF0DA409AE40.as_ptr());

        let hWndWorker: HWND = SHCreateWorkerWindowW(Some(MenuMessageForwarderWndProc), (*this_).__base0.m_hWnd, 0,
                                                WS_CHILD | WS_VISIBLE, core::ptr::null_mut(),
                                                contextMenu.Get() as LONG_PTR);
        let hWndMenuOwner: HWND = if !hWndWorker.is_null() { hWndWorker } else { (*this_).__base0.m_hWnd };

        let flags: i32 = ((TPM_LEFTALIGN | TPM_RETURNCMD | TPM_LEFTBUTTON | TPM_RIGHTBUTTON) as i32);
        let mut uCommand: UINT = (TrackPopupMenu(menuTemp.op_to_HMENU(), (flags) as UINT, pt.x, pt.y, 0, hWndMenuOwner, core::ptr::null_mut())) as UINT;
        if uCommand != 0 {
            uCommand -= idCmdFirst;

            // Do DFM_CMD_RENAME in the treeview
            if ((cmf & CMF_CANRENAME) != 0) && (SHELL_IsVerb((contextMenu.as_ptr() as *mut IUnknown).cast(), (uCommand) as UINT_PTR, CPP_COM_WSTR_42A469BB0711.as_ptr()) != 0) {
                (*this_).m_hwndTreeView.__base0.SetFocus();
                if TreeView_EditLabel!((*this_).m_hwndTreeView.op_to_HWND(), hItem) != core::ptr::null_mut() {
                    (*this_).m_oldSelected = hItem;
                }
                return 0;
            }

            hr = (*this_)._ExecuteCommand(&mut contextMenu, uCommand);
        }
        if !hWndWorker.is_null() {
            DestroyWindow(hWndWorker);
        }

        return (TRUE) as LRESULT;
    }
    pub unsafe fn OnCreate(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if FAILED_UNEXPECTEDLY!((*this_)._CreateToolbar((*this_).__base0.m_hWnd)) {
            return -1;
        }
        if FAILED_UNEXPECTEDLY!((*this_)._CreateTreeView((*this_).__base0.m_hWnd)) {
            return -1;
        }
        return 0;
    }
    pub unsafe fn OnDestroy(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: *mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_)._DestroyTreeView();
        (*this_)._DestroyToolbar();
        (*this_)._UnregisterChangeNotify();
        return 0;
    }
    pub unsafe fn OnSize(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if (*this_).m_hwndTreeView.op_to_HWND().is_null() {
            return 0;
        }

        let mut rc: RECT = core::mem::zeroed();
        (*this_).__base0.GetClientRect(core::ptr::addr_of_mut!(rc));
        let mut cx: LONG = rc.right;
        let mut cy: LONG = rc.bottom;

        let mut rcTB: RECT = core::mem::zeroed();
        let mut cyTB: LONG = 0;
        if !(*this_).m_hwndToolbar.op_to_HWND().is_null() {
            (*this_).m_hwndToolbar.__base0.SendMessageW__0(TB_AUTOSIZE, 0, 0);
            (*this_).m_hwndToolbar.__base0.GetWindowRect(core::ptr::addr_of_mut!(rcTB));
            cyTB = rcTB.bottom - rcTB.top;
        }

        (*this_).m_hwndTreeView.__base0.MoveWindow(0, cyTB, cx, cy - cyTB, (TRUE as i32));
        return 0;
    }
    pub unsafe fn OnSetFocus(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).m_bFocused = (TRUE as i32);
        IUnknown_OnFocusChangeIS((*this_).m_pSite.Get(), this_ as *mut IUnknown, (TRUE) as BOOL);
        *bHandled = (FALSE as i32);
        return 0;
    }
    pub unsafe fn OnKillFocus(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        IUnknown_OnFocusChangeIS((*this_).m_pSite.Get(), this_ as *mut IUnknown, (FALSE) as BOOL);
        (*this_).m_bFocused = (FALSE as i32);
        return 0;
    }
    pub unsafe fn OnCommand(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        match (LOWORD!(wParam)) as u32 {
            ID_ADD => {
                (*this_)._AddFavorite();
                ();
            }
            ID_ORGANIZE => {
                let mut sei: SHELLEXECUTEINFOW = core::mem::zeroed();
                sei.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as DWORD;
                sei.fMask = SEE_MASK_INVOKEIDLIST;
                sei.hwnd = (*this_).__base0.m_hWnd;
                sei.nShow = (SW_SHOWNORMAL as i32);
                sei.lpIDList = (*this_).m_pidlRoot.Get() as LPVOID;
                ShellExecuteExW(core::ptr::addr_of_mut!(sei));
                ();
            }
            _ => {}
        }
        return 0;
    }
    pub unsafe fn OnNotify(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let pnmhdr: *mut NMHDR = lParam as *mut NMHDR;
        'sw: {
            match (*pnmhdr).code {
                TVN_ITEMEXPANDING => {
                    return (*this_).OnTreeItemExpanding(lParam as LPNMTREEVIEW) as LRESULT;
                }
                //case TVN_SINGLEEXPAND:
                TVN_SELCHANGED => {
                    if (*pnmhdr).hwndFrom == (*this_).m_hwndTreeView.op_to_HWND() {
                        (*this_)._OnSelectionChanged(lParam as LPNMTREEVIEW);
                    }
                    break 'sw;
                }
                TVN_DELETEITEM => {
                    (*this_).OnTreeItemDeleted(lParam as LPNMTREEVIEW);
                    break 'sw;
                }
                NM_CLICK | NM_RCLICK => {
                    if (*pnmhdr).hwndFrom == (*this_).m_hwndTreeView.op_to_HWND() {
                        let mut HitTest: TVHITTESTINFO = core::mem::zeroed();
                        GetCursorPos(core::ptr::addr_of_mut!(HitTest.pt));
                        ScreenToClient((*this_).m_hwndTreeView.op_to_HWND(), core::ptr::addr_of_mut!(HitTest.pt));
                        TreeView_HitTest!((*this_).m_hwndTreeView.op_to_HWND(), core::ptr::addr_of_mut!(HitTest));

                        if (HitTest.flags & (TVHT_ABOVE | TVHT_BELOW | TVHT_NOWHERE)) != 0 {
                            return (TRUE) as LRESULT; // Prevents click processing
                        }

                        if (HitTest.flags & TVHT_ONITEMBUTTON) != 0 { // [+] / [-]
                            break 'sw; // Do default processing
                        }

                        let hCurrent: HTREEITEM = TreeView_GetSelection!((*this_).m_hwndTreeView.op_to_HWND());
                        // Generate selection notification even if same item
                        (*this_).m_hwndTreeView.__base0.SendMessageW__0(WM_SETREDRAW, (FALSE) as WPARAM, 0);
                        // FIXME: This is incorrect, it's legal to right-click another item without causing a navigation
                        TreeView_SelectItem!((*this_).m_hwndTreeView.op_to_HWND(), core::ptr::null_mut::<_TREEITEM>());
                        TreeView_SelectItem!((*this_).m_hwndTreeView.op_to_HWND(), HitTest.hItem);
                        (*this_).m_hwndTreeView.__base0.SendMessageW__0(WM_SETREDRAW, (TRUE) as WPARAM, 0);

                        if (*pnmhdr).code == NM_CLICK && HitTest.hItem != hCurrent {
                            return (TRUE) as LRESULT; // Prevents click processing
                        }
                    }
                    break 'sw;
                }
                TVN_BEGINDRAG | TVN_BEGINRDRAG => {
                    (*this_).OnTreeItemDragging(lParam as LPNMTREEVIEW, ((*pnmhdr).code == TVN_BEGINRDRAG) as BOOL);
                    break 'sw;
                }
                c if c == TVN_BEGINLABELEDITW as u32 => {
                    return (*this_).OnBeginLabelEdit(lParam as LPNMTVDISPINFO);
                }
                c if c == TVN_ENDLABELEDITW as u32 => {
                    return (*this_).OnEndLabelEdit(lParam as LPNMTVDISPINFO);
                }
                _ => {
                    break 'sw;
                }
            }
        }

        return 0;
    }
    pub unsafe fn OnTimer(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: *mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).__base0.KillTimer(wParam);

        if wParam == (TIMER_ID_REFRESH as WPARAM) {
            (*this_)._Refresh();
        }

        return 0;
    }
    pub unsafe fn OnShellEvent(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        // We use SHCNRF_NewDelivery method
        let hChange: HANDLE = wParam as HANDLE;
        let dwProcID: DWORD = lParam as DWORD;

        let mut ppidl: *mut PIDLIST_ABSOLUTE = core::ptr::null_mut();
        let mut lEvent: LONG = 0;
        let hLock: HANDLE = SHChangeNotification_Lock(hChange, dwProcID, core::ptr::addr_of_mut!(ppidl), core::ptr::addr_of_mut!(lEvent));
        if hLock.is_null()
        {
            return 0 as LRESULT;
        }

        (*this_).OnChangeNotify(*ppidl.add(0 as usize), *ppidl.add(1 as usize), (lEvent & !(SHCNE_INTERRUPT as LONG)));

        SHChangeNotification_Unlock(hLock);
        return 0 as LRESULT;
    }
}

impl CMenuTemp {
    pub unsafe fn __ctor_0(&mut self, hMenu: HMENU) {
        let this_: *mut Self = self;
        (*this_).m_hMenu = hMenu;
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_hMenu.is_null() {
            DestroyMenu((*this_).m_hMenu);
        }
    }
    pub unsafe fn op_to_HMENU(&mut self) -> HMENU {
        let this_: *mut Self = self;
        return (*this_).m_hMenu;
    }
}
