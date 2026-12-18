use crate::prelude::*;

// ITBARSTATE (internettoolbar.cpp) is what Save/Load persist, `sizeof(state)` bytes: cbSize,
// Signature and ONE UINT of five 1-bit flags, 12 bytes on every target.
const _: () = core::assert!(core::mem::size_of::<ITBARSTATE>() == 12);
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_3CE858EC7924: [WCHAR; 11] = [0x0057, 0x0065, 0x0062, 0x0042, 0x0072, 0x006F, 0x0077, 0x0073, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_60865B253AEF: [WCHAR; 48] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0054, 0x006F, 0x006F, 0x006C, 0x0062, 0x0061, 0x0072, 0x005C, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];
pub static CPP_COM_WSTR_A86DFBEF8E9A: [WCHAR; 9] = [0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_BBC635287DE3: [WCHAR; 16] = [0x0026, 0x0048, 0x0069, 0x0073, 0x0074, 0x006F, 0x0072, 0x0079, 0x0009, 0x0043, 0x0074, 0x0072, 0x006C, 0x002B, 0x0048, 0x0000];
pub static CPP_COM_WSTR_CBD6EBFA04A0: [WCHAR; 13] = [0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x0042, 0x0072, 0x006F, 0x0077, 0x0073, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_EBAC9E5CDDAE: [WCHAR; 15] = [0x0052, 0x006F, 0x0073, 0x0049, 0x0054, 0x0042, 0x0061, 0x0072, 0x004C, 0x0061, 0x0079, 0x006F, 0x0075, 0x0074, 0x0000];
pub static CPP_COM_WSTR_F5877C8A3AA9: [WCHAR; 71] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x004D, 0x0065, 0x006E, 0x0075, 0x004F, 0x0072, 0x0064, 0x0065, 0x0072, 0x005C, 0x0046, 0x0061, 0x0076, 0x006F, 0x0072, 0x0069, 0x0074, 0x0065, 0x0073, 0x0000];

use core::ffi::c_void;

extern "system" {
    fn SendMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
}
































































































































unsafe extern "C" fn SHELL_LoadShellLink(pidl: PCIDLIST_ABSOLUTE, ppsl: *mut *mut IShellLink, stgm: DWORD) -> HRESULT {
    let mut buf: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    if SHGetPathFromIDListW(pidl, buf.as_mut_ptr()) == 0 {
        return E_FAIL;
    }
    let mut ppf: CComPtr<IPersistFile> = CComPtr::new();
    let mut hr: HRESULT = CoCreateInstance(
        core::ptr::addr_of!(CLSID_ShellLink),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IPersistFile),
        ppf.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        hr = (*ppf.Get()).Load(buf.as_ptr(), stgm);
    }
    return if hr >= 0 {
        (*ppf.Get()).QueryInterface(core::ptr::addr_of!(IID_IShellLink), ppsl as *mut *mut core::ffi::c_void)
    } else {
        hr
    };
}

unsafe extern "C" fn SHELL_GetAbsolutePidlTryLinkTarget(psf: *mut IShellFolder, pidlChild: *const ITEMIDLIST, ppidl: *mut *mut ITEMIDLIST) -> HRESULT {
    let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
    let hr: HRESULT = SHELL_GetAbsolutePidl(psf, pidlChild, pidl.GetAddressOf());
    if hr < 0 {
        return hr;
    }
    // TODO: Use BHID_LinkTargetItem instead when it's implemented
    if (SHELL_GetAttributesOf(psf, pidlChild, SFGAO_LINK) & SFGAO_LINK) != 0 {
        let mut pidlTarget: *mut ITEMIDLIST = core::ptr::null_mut();
        let mut psl: CComPtr<IShellLink> = CComPtr::new();
        if (SHELL_LoadShellLink(pidl.Get(), psl.GetAddressOf(), STGM_READ) >= 0)
            && ((*psl.Get()).GetIDList(core::ptr::addr_of_mut!(pidlTarget)) >= 0)
        {
            pidl.Attach(pidlTarget);
        }
    }
    *ppidl = pidl.Detach();
    return S_OK;
}

unsafe extern "C" fn SHELL_BrowseObject(psb: *mut IShellBrowser, psf: *mut IShellFolder, pidlChild: LPCITEMIDLIST, BrowseFlags: UINT) -> HRESULT {
    let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
    let hr: HRESULT = SHELL_GetAbsolutePidlTryLinkTarget(psf, pidlChild, pidl.GetAddressOf());
    if hr < 0 {
        return hr;
    }
    if (SHELL_GetAttributesOfAbsolute(pidl.Get(), SFGAO_BROWSABLE | SFGAO_FOLDER) & (SFGAO_BROWSABLE | SFGAO_FOLDER)) != 0 {
        return (*psb).BrowseObject(pidl.Get(), SBSP_ABSOLUTE | (BrowseFlags & !SBSP_RELATIVE));
    }
    return HRESULT_FROM_WIN32!(ERROR_DIR_NOT_ROOT);
}

unsafe extern "C" fn BrowseInplaceOrExecute(hWnd: HWND, psf: *mut IShellFolder, pidlChild: LPCITEMIDLIST, pSite: *mut IUnknown) -> HRESULT {
    let mut psb: CComPtr<IShellBrowser> = CComPtr::new();
    let mut hr: HRESULT = IUnknown_QueryService(pSite, core::ptr::addr_of!(IID_IShellBrowser) /* SID_IShellBrowser */, core::ptr::addr_of!(IID_IShellBrowser), psb.GetAddressOf() as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        hr = SHELL_BrowseObject(psb.Get(), psf, pidlChild, SBSP_SAMEBROWSER);
    }
    if hr < 0 {
        hr = SHInvokeDefaultCommand(hWnd, psf, pidlChild);
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn IUnknown_RelayWinEvent(punk: *mut IUnknown, hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, theResult: *mut LRESULT) -> HRESULT {
    let mut menuWinEventHandler: CComPtr<IWinEventHandler> = CComPtr::new();
    let mut hResult: HRESULT = (*punk).QueryInterface(&IID_IWinEventHandler, menuWinEventHandler.GetAddressOf() as *mut *mut core::ffi::c_void);
    if FAILED_UNEXPECTEDLY!(hResult) {
        return hResult;
    }
    hResult = (*menuWinEventHandler.Get()).IsWindowOwner(hWnd);
    if FAILED_UNEXPECTEDLY!(hResult) {
        return hResult;
    }
    if hResult == S_OK {
        return (*menuWinEventHandler.Get()).OnWinEvent(hWnd, uMsg, wParam, lParam, theResult);
    }
    return S_FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn IUnknown_ShowDW(punk: *mut IUnknown, fShow: BOOL) -> HRESULT {
    let mut dockingWindow: CComPtr<IDockingWindow> = CComPtr::new();
    let mut hResult: HRESULT = (*punk).QueryInterface(
        core::ptr::addr_of!(IID_IDockingWindow),
        dockingWindow.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if FAILED_UNEXPECTEDLY!(hResult) {
        return hResult;
    }
    hResult = (*dockingWindow.Get()).ShowDW(fShow);
    if FAILED_UNEXPECTEDLY!(hResult) {
        return hResult;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn IUnknown_CloseDW(punk: *mut IUnknown, dwReserved: DWORD) -> HRESULT {
    let mut dockingWindow: CComPtr<IDockingWindow> = CComPtr::new();
    let mut hResult: HRESULT = (*punk).QueryInterface(
        core::ptr::addr_of!(IID_IDockingWindow),
        dockingWindow.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if FAILED_UNEXPECTEDLY!(hResult) {
        return hResult;
    }
    hResult = (*dockingWindow.Get()).CloseDW(dwReserved);
    if FAILED_UNEXPECTEDLY!(hResult) {
        return hResult;
    }
    return S_OK;
}

unsafe extern "C" fn BindToDesktop(pidl: LPCITEMIDLIST, ppsfResult: *mut *mut IShellFolder) -> HRESULT {
    let mut hr: HRESULT;
    let mut psfDesktop: CComPtr<IShellFolder> = CComPtr::new();

    *ppsfResult = core::ptr::null_mut();

    hr = SHGetDesktopFolder(psfDesktop.GetAddressOf());
    if hr < 0 {
        return hr;
    }

    hr = (*psfDesktop.Get()).BindToObject(
        pidl,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IShellFolder),
        ppsfResult as *mut *mut core::ffi::c_void,
    );

    return hr;
}

unsafe extern "C" fn GetFavoritesFolder(ppsfFavorites: *mut *mut IShellFolder, ppidl: *mut LPITEMIDLIST) -> HRESULT {
    let mut hr: HRESULT;
    let mut pidlUserFavorites: LPITEMIDLIST = core::ptr::null_mut();
    let mut pidlCommonFavorites: LPITEMIDLIST = core::ptr::null_mut();
    let mut psfUserFavorites: CComPtr<IShellFolder> = CComPtr::new();
    let mut psfCommonFavorites: CComPtr<IShellFolder> = CComPtr::new();
    let mut pasf: CComPtr<IAugmentedShellFolder> = CComPtr::new();

    if !ppsfFavorites.is_null() {
        *ppsfFavorites = core::ptr::null_mut();
    }

    if !ppidl.is_null() {
        *ppidl = core::ptr::null_mut();
    }

    hr = SHGetSpecialFolderLocation(core::ptr::null_mut(), (CSIDL_FAVORITES as i32), core::ptr::addr_of_mut!(pidlUserFavorites));
    if hr < 0 {

        hr = SHGetSpecialFolderLocation(core::ptr::null_mut(), (CSIDL_COMMON_FAVORITES as i32), core::ptr::addr_of_mut!(pidlCommonFavorites));
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        *ppidl = pidlCommonFavorites;
        hr = BindToDesktop(pidlCommonFavorites, ppsfFavorites);
        return hr;
    }

    hr = SHGetSpecialFolderLocation(core::ptr::null_mut(), (CSIDL_COMMON_FAVORITES as i32), core::ptr::addr_of_mut!(pidlCommonFavorites));
    if FAILED_UNEXPECTEDLY!(hr) {
        *ppidl = pidlCommonFavorites;
        hr = BindToDesktop(pidlUserFavorites, ppsfFavorites);
        return hr;
    }

    hr = BindToDesktop(pidlUserFavorites, psfUserFavorites.GetAddressOf());
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = BindToDesktop(pidlCommonFavorites, psfCommonFavorites.GetAddressOf());
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = CMergedFolder_CreateInstance(&IID_IAugmentedShellFolder, pasf.GetAddressOf() as *mut *mut core::ffi::c_void);
    if FAILED_UNEXPECTEDLY!(hr) {
        *ppsfFavorites = psfUserFavorites.Detach();
        *ppidl = pidlUserFavorites;
        ILFree(pidlCommonFavorites);
        return hr;
    }

    hr = (*pasf.Get()).AddNameSpace(core::ptr::null_mut(), psfUserFavorites.Get(), pidlUserFavorites, 0xFF00);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = (*pasf.Get()).AddNameSpace(core::ptr::null_mut(), psfCommonFavorites.Get(), pidlCommonFavorites, 0);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    hr = (*pasf.Get()).QueryInterface(&IID_IShellFolder, ppsfFavorites as *mut *mut core::ffi::c_void);
    pasf.Release();

    // TODO: obtain the folder's PIDL

    ILFree(pidlCommonFavorites);
    ILFree(pidlUserFavorites);

    return hr;
}

impl CMenuCallback {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).pSite = core::ptr::null_mut();
        {
        }
    }
    pub unsafe fn GetObjectW(&mut self, psmd: LPSMDATA, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut parentMenu: CComPtr<IShellMenu> = CComPtr::new();
        let mut newMenu: CComPtr<IShellMenu> = CComPtr::new();
        let mut favoritesFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut favoritesPIDL: LPITEMIDLIST = core::ptr::null_mut();
        let mut ownerWindow: HWND = core::ptr::null_mut();
        let mut parentHMenu: HMENU = core::ptr::null_mut();
        let mut favoritesHMenu: HMENU = core::ptr::null_mut();
        let mut orderRegKey: HKEY = core::ptr::null_mut();
        let mut disposition: DWORD = 0;
        let mut hResult: HRESULT = 0;
        let szFavoritesKey: LPCTSTR = CPP_COM_WSTR_F5877C8A3AA9.as_ptr();

        if IsEqualIID!(riid, &IID_IShellMenu) == false {
            return E_FAIL;
        }
        if (*psmd).uId != FCIDM_MENU_FAVORITES {
            return E_FAIL;
        }

        // create favorites menu
        hResult = (*(*psmd).punk).QueryInterface(&IID_IShellMenu, parentMenu.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*parentMenu.Get()).GetMenu(core::ptr::addr_of_mut!(parentHMenu), core::ptr::addr_of_mut!(ownerWindow), core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        favoritesHMenu = GetSubMenu(parentHMenu, 3);
        if favoritesHMenu == core::ptr::null_mut() {
            return E_FAIL;
        }

        if (*this_).fFavoritesMenu.is_null() {
            hResult = CMenuBand_CreateInstance(&IID_IShellMenu, newMenu.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            hResult = (*newMenu.Get()).Initialize(core::ptr::addr_of_mut!((*this_).__base1), FCIDM_MENU_FAVORITES, (1 as u32).wrapping_neg(), SMINIT_VERTICAL | SMINIT_CACHED);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }

            RegCreateKeyEx(HKEY_CURRENT_USER, szFavoritesKey,
                    0, core::ptr::null_mut(), 0, KEY_READ | KEY_WRITE, core::ptr::null_mut(), (core::ptr::addr_of_mut!(orderRegKey)).cast(), core::ptr::addr_of_mut!(disposition));

            hResult = GetFavoritesFolder(favoritesFolder.GetAddressOf(), core::ptr::addr_of_mut!(favoritesPIDL));
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }

            hResult = (*newMenu.Get()).SetShellFolder(favoritesFolder.Get(), favoritesPIDL, orderRegKey, SMSET_BOTTOM | SMSET_USEBKICONEXTRACTION | SMSET_HASEXPANDABLEFOLDERS);
            if !favoritesPIDL.is_null() {
                ILFree(favoritesPIDL);
            }

            if hResult < 0 {
                return hResult;
            }

            (*this_).fFavoritesMenu.assign(newMenu.Get());
        }

        hResult = (*(*this_).fFavoritesMenu.Get()).SetMenu(favoritesHMenu, ownerWindow, SMSET_TOP | SMSET_DONTOWN);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        return (*(*this_).fFavoritesMenu.Get()).QueryInterface(riid, ppvObject);
    }
    pub unsafe fn CallbackSM(&mut self, psmd: LPSMDATA, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> HRESULT {
        let this_: *mut Self = self;
        match uMsg {
            SMC_INITMENU => {}
            SMC_CREATE => {}
            SMC_EXITMENU => {}
            SMC_GETINFO => {
                let infoPtr: *mut SMINFO = lParam as *mut SMINFO;
                if ((*infoPtr).dwMask & SMIM_FLAGS) != 0 {
                    if (*psmd).uId == FCIDM_MENU_FAVORITES {
                        (*infoPtr).dwFlags |= SMIF_DROPCASCADE;
                    } else {
                        (*infoPtr).dwFlags |= SMIF_TRACKPOPUP;
                    }
                }
                if ((*infoPtr).dwMask & SMIM_ICON) != 0 {
                    (*infoPtr).iIcon = -(1);
                }
                return S_OK;
            }
            SMC_GETSFINFO => {}
            SMC_GETOBJECT => {
                return (*this_).GetObjectW(
                    psmd,
                    &*(wParam as *const IID),
                    lParam as *mut *mut core::ffi::c_void,
                );
            }
            SMC_GETSFOBJECT => {}
            SMC_EXEC => {
                PostMessageW((*psmd).hwnd, WM_COMMAND, ((*psmd).uId) as _, 0);
            }
            SMC_SFEXEC => {
                BrowseInplaceOrExecute((*psmd).hwnd, (*psmd).psf, (*psmd).pidlItem, (*this_).pSite);
            }
            SMC_SFSELECTITEM => {}
            13 => {
                // return tooltip
            }
            SMC_REFRESH => {}
            SMC_DEMOTE => {}
            SMC_PROMOTE => {}
            0x13 => {}
            SMC_DEFAULTICON => {}
            SMC_NEWITEM => {}
            SMC_CHEVRONEXPAND => {}
            SMC_DISPLAYCHEVRONTIP => {}
            SMC_SETSFOBJECT => {}
            SMC_SHCHANGENOTIFY => {}
            SMC_CHEVRONGETTIP => {}
            SMC_SFDDRESTRICTED => {}
            0x35 => {}
            49 => {}
            0x10000000 => {}
            _ => {}
        }
        return S_FALSE;
    }
}

impl CInternetToolbar {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        {
            (*this_).fMainReBar = core::ptr::null_mut();
            (*this_).fMenuBandWindow = core::ptr::null_mut();
            (*this_).fNavigationWindow = core::ptr::null_mut();
            (*this_).fMenuCallback.assign(CMenuCallback__new_0());
            (*this_).fToolbarWindow = core::ptr::null_mut();
            (*this_).fAdviseCookie = 0;
            (*this_).pSettings = core::ptr::null_mut();
            (*this_).fIgnoreChanges = (FALSE as i32);
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        (*(*this_).fMenuCallback.Get()).SetSite(core::ptr::null_mut());
    }
    pub unsafe fn AddDockItem(&mut self, newItem: *mut IUnknown, bandID: i32, flags: i32) {
        let this_: *mut Self = self;
        let mut newSite: CComPtr<CDockSite> = CComPtr::new();

        newSite.assign(CDockSite__new_0());
        (*newSite.Get()).Initialize(newItem, this_, (*this_).fMainReBar, bandID, flags);
    }
    pub unsafe fn EnumBands__0(&mut self, Index: UINT, pBandId: *mut i32, ppUnkBand: *mut *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut rbbi: REBARBANDINFOW = core::mem::zeroed();
        rbbi.cbSize = core::mem::size_of::<REBARBANDINFOW>() as UINT;
        rbbi.fMask = RBBIM_ID | RBBIM_LPARAM;
        rbbi.cch = 0;
        if SendMessageW((*this_).fMainReBar, RB_GETBANDINFOW, Index as WPARAM, core::ptr::addr_of_mut!(rbbi) as LPARAM) == 0 {
            return HRESULT_FROM_WIN32!(ERROR_NO_MORE_ITEMS);
        }
        *pBandId = rbbi.wID as i32;
        if rbbi.lParam == 0 {
            return E_UNEXPECTED;
        }
        *ppUnkBand = (*(rbbi.lParam as *mut CDockSite)).GetContainedBand(); // Not ref. counted
        return if !(*ppUnkBand).is_null() { S_OK } else { S_FALSE };
    }
    pub unsafe fn QIBand(&mut self, BandID: i32, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut pUnk: *mut IUnknown = core::ptr::null_mut(); // Not ref. counted
        let mut temp: i32 = CWindow::SendMessageW__1((*this_).fMainReBar, RB_IDTOINDEX, BandID as WPARAM, 0) as UINT as i32;
        if (*this_).EnumBands__0(temp as UINT, core::ptr::addr_of_mut!(temp), core::ptr::addr_of_mut!(pUnk)) == S_OK {
            return (*pUnk).QueryInterface(riid, ppv);
        }
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }
    pub unsafe fn ReserveBorderSpace(&mut self, maxHeight: LONG) -> HRESULT {
        let this_: *mut Self = self;
        let mut dockingWindowSite: CComPtr<IDockingWindowSite> = CComPtr::new();
        let mut availableBorderSpace: RECT = core::mem::zeroed();

        let mut hResult: HRESULT = (*(*this_).fSite.Get()).QueryInterface(
            &IID_IDockingWindowSite,
            dockingWindowSite.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*dockingWindowSite.Get()).GetBorderDW(
            core::ptr::addr_of_mut!((*this_).__base4) as *mut IUnknown,
            core::ptr::addr_of_mut!(availableBorderSpace),
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        if maxHeight != 0 && availableBorderSpace.bottom - availableBorderSpace.top > maxHeight {
            availableBorderSpace.bottom = availableBorderSpace.top + maxHeight;
        }

        return (*this_).ResizeBorderDW(
            core::ptr::addr_of_mut!(availableBorderSpace),
            (*this_).fSite.Get(),
            (FALSE as i32),
        );
    }
    pub unsafe fn CreateMenuBar(&mut self, pMenuBar: *mut *mut IShellMenu) -> HRESULT {
        let this_: *mut Self = self;
        let mut menubar: CComPtr<IShellMenu> = CComPtr::new();
        let mut callback: CComPtr<IShellMenuCallback> = CComPtr::new();
        let mut menuOut: VARIANT = core::mem::zeroed();
        let mut ownerWindow: HWND = core::mem::zeroed();
        let mut hResult: HRESULT = 0;

        if pMenuBar.is_null() {
            return E_POINTER;
        }

        *pMenuBar = core::ptr::null_mut();

        hResult = CMenuBand_CreateInstance(&IID_IShellMenu, menubar.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        (*(*this_).fMenuCallback.Get()).SetSite((core::ptr::addr_of_mut!((*this_).__base10) as *mut IObjectWithSite).cast());
        hResult = (*(*this_).fMenuCallback.Get()).QueryInterface(&IID_IShellMenuCallback, callback.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = (*menubar.Get()).Initialize(callback.Get(), (1 as u32).wrapping_neg(), ANCESTORDEFAULT, SMINIT_HORIZONTAL | SMINIT_TOPLEVEL);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        // Set Menu
        {
            hResult = IUnknown_Exec((*this_).fSite.Get(), &CGID_Explorer, 0x35, 0, core::ptr::null_mut(), core::ptr::addr_of_mut!(menuOut));
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }

            if V_VT!(core::ptr::addr_of_mut!(menuOut)) != VT_INT_PTR || V_INTREF!(core::ptr::addr_of_mut!(menuOut)).is_null() {
                return E_FAIL;
            }

            hResult = IUnknown_GetWindow((*this_).fSite.Get(), core::ptr::addr_of_mut!(ownerWindow));
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }

            let mut hMenuBar: HMENU = V_INTREF!(core::ptr::addr_of_mut!(menuOut)) as HMENU;

            // FIXME: Figure out the proper way to do this.
            let mut hMenuFavs: HMENU = GetSubMenu(hMenuBar, 3);
            if !hMenuFavs.is_null() {
                DeleteMenu(hMenuFavs, IDM_FAVORITES_EMPTY, MF_BYCOMMAND);
            }

            hResult = (*menubar.Get()).SetMenu(hMenuBar, ownerWindow, SMSET_DONTOWN);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
        }

        hResult = IUnknown_Exec(menubar.Get() as *mut IUnknown, &CLSID_MenuBand, 3, 1, core::ptr::null_mut(), core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        *pMenuBar = menubar.Detach();

        return S_OK;
    }
    pub unsafe fn LockUnlockToolbars(&mut self, locked: bool) -> HRESULT {
        let this_: *mut Self = self;
        if locked != ((*(*this_).pSettings).fLocked != 0) {
            (*(*this_).pSettings).fLocked = locked as BOOL;
            (*(*this_).pSettings).Save();
            (*this_).RefreshLockedToolbarState();
        }
        return S_OK;
    }
    pub unsafe fn CommandStateChanged(&mut self, newValue: bool, commandID: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT = S_OK;
        match commandID {
            -1 => {
                // loop through buttons
                //for buttons in CLSID_CommonButtons
                //    if up, QueryStatus for up state and update it
                //
                //for buttons in fCommandCategory, update with QueryStatus of fCommandTarget

                let mut commandList: [OLECMD; 4] = core::mem::zeroed();
                commandList[0].cmdID = 0x1c;
                commandList[1].cmdID = 0x1d;
                commandList[2].cmdID = 0x1e;
                commandList[3].cmdID = 0x23;
                IUnknown_QueryStatus(
                    (*this_).fSite.Get(),
                    core::ptr::addr_of!(CGID_Explorer),
                    4,
                    commandList.as_mut_ptr(),
                    core::ptr::null_mut(),
                );
                (*this_).SetState__0(
                    core::ptr::addr_of!(CLSID_CommonButtons),
                    gSearchCommandID,
                    core::ptr::addr_of_mut!(commandList[0]),
                );
                (*this_).SetState__0(
                    core::ptr::addr_of!(CLSID_CommonButtons),
                    gFoldersCommandID,
                    core::ptr::addr_of_mut!(commandList[3]),
                );
                //SetState(&CLSID_CommonButtons, gFavoritesCommandID, &commandList[2]);
                //SetState(&CLSID_CommonButtons, gHistoryCommandID, &commandList[1]);

            }
            1 => {
                // forward
                hResult = (*this_).SetState__1(
                    core::ptr::addr_of!(CLSID_CommonButtons),
                    (IDM_GOTO_FORWARD as i32),
                    if newValue { (TBSTATE_ENABLED as i32) } else { 0 },
                );
            }
            2 => {
                // back
                hResult = (*this_).SetState__1(
                    core::ptr::addr_of!(CLSID_CommonButtons),
                    (IDM_GOTO_BACK as i32),
                    if newValue { (TBSTATE_ENABLED as i32) } else { 0 },
                );
            }
            3 => {
                // up
                hResult = (*this_).SetState__1(
                    core::ptr::addr_of!(CLSID_CommonButtons),
                    (IDM_GOTO_UPONELEVEL as i32),
                    if newValue { (TBSTATE_ENABLED as i32) } else { 0 },
                );
            }
            _ => {}
        }
        hResult
    }
    pub unsafe fn CreateAndInitBandProxy(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut serviceProvider: CComPtr<IServiceProvider> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = (*(*this_).fSite.Get()).QueryInterface(&IID_IServiceProvider, serviceProvider.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*serviceProvider.Get()).QueryService(&SID_IBandProxy, &IID_IBandProxy, (*this_).fBandProxy.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            hResult = CBandProxy_CreateInstance(&IID_IBandProxy, (*this_).fBandProxy.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            hResult = (*(*this_).fBandProxy.Get()).SetSite((*this_).fSite.Get());
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
        }
        return S_OK;
    }
    pub unsafe fn IsBandVisible(&mut self, BandID: i32) -> HRESULT {
        let this_: *mut Self = self;
        let index: i32 = CWindow::SendMessageW__1((*this_).fMainReBar, RB_IDTOINDEX, BandID as WPARAM, 0) as i32;

        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();
        bandInfo.cbSize = core::mem::size_of::<REBARBANDINFOW>() as UINT;
        bandInfo.fMask = RBBIM_STYLE;
        CWindow::SendMessageW__1((*this_).fMainReBar, RB_GETBANDINFOW, index as WPARAM, core::ptr::addr_of_mut!(bandInfo) as LPARAM);

        if (bandInfo.fStyle & RBBS_HIDDEN) != 0 {
            S_FALSE
        } else {
            S_OK
        }
    }
    pub unsafe fn SetBandVisibility(&mut self, BandID: i32, Show: i32) -> HRESULT {
        let this_: *mut Self = self;
        let index: i32 = CWindow::SendMessageW__1((*this_).fMainReBar, RB_IDTOINDEX, BandID as WPARAM, 0) as i32;
        let mut bandInfo: REBARBANDINFOW = REBARBANDINFOW {
            cbSize: core::mem::size_of::<REBARBANDINFOW>() as UINT,
            fMask: (RBBIM_STYLE | RBBIM_CHILD) as UINT,
            ..core::mem::zeroed()
        };
        if CWindow::SendMessageW__1((*this_).fMainReBar, RB_GETBANDINFOW, index as WPARAM, core::ptr::addr_of_mut!(bandInfo) as LPARAM) == 0 {
            return E_FAIL;
        }

        if Show < 0 {
            bandInfo.fStyle ^= RBBS_HIDDEN; // Toggle
        } else if Show != 0 {
            bandInfo.fStyle &= !RBBS_HIDDEN;
        } else {
            bandInfo.fStyle |= RBBS_HIDDEN;
        }

        bandInfo.fMask &= !RBBIM_CHILD;
        ShowWindow(bandInfo.hwndChild, if (bandInfo.fStyle & RBBS_HIDDEN) != 0 { (SW_HIDE as i32) } else { (SW_SHOW as i32) }); // CORE-17236
        CWindow::SendMessageW__1((*this_).fMainReBar, RB_SETBANDINFOW, index as WPARAM, core::ptr::addr_of_mut!(bandInfo) as LPARAM);

        (*this_).ReserveBorderSpace(0);
        (*this_).SetDirty();
        return S_OK;
    }
    pub unsafe fn ToggleBandVisibility(&mut self, BandID: i32) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_).SetBandVisibility(BandID, -1);
    }
    pub unsafe fn SetState__0(&mut self, pguidCmdGroup: *const GUID, commandID: i32, pcmd: *mut OLECMD) -> HRESULT {
        let this_: *mut Self = self;
        let mut state: i32 = 0;
        if (*pcmd).cmdf & OLECMDF_ENABLED != 0 {
            state |= (TBSTATE_ENABLED as i32);
        }
        if (*pcmd).cmdf & OLECMDF_LATCHED != 0 {
            state |= (TBSTATE_CHECKED as i32);
        }
        return (*this_).SetState__1(pguidCmdGroup, commandID, state);
    }
    pub unsafe fn RefreshLockedToolbarState(&mut self) {
        let this_: *mut Self = self;
        let mut rebarBandInfo: REBARBANDINFOW = core::mem::zeroed();
        let mut bandCount: i32;
        let mut dockSite: *mut CDockSite;

        rebarBandInfo.cbSize = core::mem::size_of::<REBARBANDINFOW>() as u32;
        rebarBandInfo.fMask = RBBIM_STYLE | RBBIM_LPARAM;
        bandCount = CWindow::SendMessageW__1((*this_).fMainReBar, RB_GETBANDCOUNT, 0, 0) as i32;
        let mut x: i32 = 0;
        while x < bandCount {
            CWindow::SendMessageW__1((*this_).fMainReBar, RB_GETBANDINFOW, x as WPARAM, core::ptr::addr_of_mut!(rebarBandInfo) as LPARAM);
            dockSite = rebarBandInfo.lParam as *mut CDockSite;
            if !dockSite.is_null() {
                rebarBandInfo.fStyle &= !(RBBS_NOGRIPPER | RBBS_GRIPPERALWAYS);
                if ((*dockSite).fFlags & CDockSite::ITF_NOGRIPPER) != 0 || (*(*this_).pSettings).fLocked != 0 {
                    rebarBandInfo.fStyle |= RBBS_NOGRIPPER;
                }
                if ((*dockSite).fFlags & CDockSite::ITF_GRIPPERALWAYS) != 0 && !((*(*this_).pSettings).fLocked != 0) {
                    rebarBandInfo.fStyle |= RBBS_GRIPPERALWAYS;
                }
                CWindow::SendMessageW__1((*this_).fMainReBar, RB_SETBANDINFOW, x as WPARAM, core::ptr::addr_of_mut!(rebarBandInfo) as LPARAM);
            }
            x += 1;
        }
        (*this_).ReserveBorderSpace(0);
    }
    pub unsafe fn SetDirty(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).fIgnoreChanges != 0 {
            return S_OK;
        }
        IUnknown_Exec((*this_).fSite.Get() as *mut IUnknown, &CGID_ShellBrowser as *const GUID, IDM_NOTIFYITBARDIRTY, 0, core::ptr::null_mut(), core::ptr::null_mut());
        return S_OK;
    }
    pub unsafe fn GetStream(StreamFor: UINT, Stgm: DWORD, ppS: *mut *mut IStream) -> HRESULT {
        let mut path = [0u16; (MAX_PATH) as _];
        let mut subkey: LPCWSTR = core::ptr::null();
        if StreamFor == ITBARSTREAM_SHELLBROWSER {
            subkey = CPP_COM_WSTR_CBD6EBFA04A0.as_ptr();
        } else if StreamFor == ITBARSTREAM_WEBBROWSER {
            subkey = CPP_COM_WSTR_3CE858EC7924.as_ptr();
        } else if StreamFor == ITBARSTREAM_EXPLORER {
            subkey = CPP_COM_WSTR_A86DFBEF8E9A.as_ptr();
        } else {
            return E_INVALIDARG;
        }
        wsprintfW(path.as_mut_ptr(), CPP_COM_WSTR_60865B253AEF.as_ptr(), subkey);
        *ppS = SHOpenRegStream2W(HKEY_CURRENT_USER, path.as_ptr(), CPP_COM_WSTR_EBAC9E5CDDAE.as_ptr(), Stgm); // ROS prefix until we figure out the correct format
        return if !(*ppS).is_null() { S_OK } else { E_FAIL };
    }
    pub unsafe fn UIActivateIO(&mut self, fActivate: BOOL,
        lpMsg: LPMSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn HasFocusIO(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = S_FALSE;

        if !(*this_).fMenuBar.is_null() {
            hr = IUnknown_HasFocusIO((*this_).fMenuBar.Get() as *mut IUnknown);
        }
        if hr != S_FALSE {
            return hr;
        }

        if !(*this_).fControlsBar.is_null() {
            hr = IUnknown_HasFocusIO((*this_).fControlsBar.Get());
        }
        if hr != S_FALSE {
            return hr;
        }

        if !(*this_).fNavigationBar.is_null() {
            hr = IUnknown_HasFocusIO((*this_).fNavigationBar.Get());
        }
        if hr != S_FALSE {
            return hr;
        }

        return S_FALSE;
    }
    pub unsafe fn TranslateAcceleratorIO(&mut self, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = S_FALSE;

        if !(*this_).fMenuBar.is_null() {
            hr = IUnknown_TranslateAcceleratorIO((*this_).fMenuBar.Get() as *mut IUnknown, lpMsg);
        }
        if hr == S_OK {
            return hr;
        }

        if !(*this_).fControlsBar.is_null() {
            hr = IUnknown_TranslateAcceleratorIO((*this_).fControlsBar.Get(), lpMsg);
        }
        if hr == S_OK {
            return hr;
        }

        if !(*this_).fNavigationBar.is_null() {
            hr = IUnknown_TranslateAcceleratorIO((*this_).fNavigationBar.Get(), lpMsg);
        }
        if hr == S_OK {
            return hr;
        }

        return S_FALSE;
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
    pub unsafe fn ShowDW(&mut self, fShow: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT = 0;

        // show the bar here
        if fShow != 0 {
            hResult = (*this_).ReserveBorderSpace(-1);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
        }

        // TODO: Why should showing the IDockingWindow change all bands? Related to CORE-17236 and CORE-19659.
        let mut id: i32 = 0;
        let mut pUnk: *mut IUnknown = core::ptr::null_mut();
        let mut i: UINT = 0;
        while (*this_).EnumBands__0(i, core::ptr::addr_of_mut!(id), core::ptr::addr_of_mut!(pUnk)) >= 0 {
            'body: {
                if pUnk.is_null() {
                    break 'body;
                }
                let visible: BOOL = (fShow != 0 && (*this_).IsBandVisible(id) != S_FALSE) as BOOL;
                hResult = IUnknown_ShowDW(pUnk, visible);
                FAILED_UNEXPECTEDLY!(hResult);
            }
            i += 1;
        }
        return S_OK;
    }
    pub unsafe fn CloseDW(&mut self, dwReserved: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;

        if !(*this_).fMenuBar.is_null() {
            hResult = IUnknown_CloseDW((*this_).fMenuBar.Get() as *mut IUnknown, dwReserved);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            ReleaseCComPtrExpectZero(core::ptr::addr_of_mut!((*this_).fMenuBar));
        }
        if !(*this_).fControlsBar.is_null() {
            hResult = IUnknown_CloseDW((*this_).fControlsBar.Get(), dwReserved);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            ReleaseCComPtrExpectZero(core::ptr::addr_of_mut!((*this_).fControlsBar));
        }
        if !(*this_).fNavigationBar.is_null() {
            hResult = IUnknown_CloseDW((*this_).fNavigationBar.Get(), dwReserved);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            ReleaseCComPtrExpectZero(core::ptr::addr_of_mut!((*this_).fNavigationBar));
        }
        if !(*this_).fLogoBar.is_null() {
            hResult = IUnknown_CloseDW((*this_).fLogoBar.Get(), dwReserved);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            ReleaseCComPtrExpectZero(core::ptr::addr_of_mut!((*this_).fLogoBar));
        }

        (*this_).SetSite(core::ptr::null_mut());
        return S_OK;
    }
    pub unsafe fn ResizeBorderDW(&mut self, prcBorder: LPCRECT, punkToolbarSite: *mut IUnknown, fReserved: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut neededBorderSpace: RECT = core::mem::zeroed();
        let mut availableBorderSpace: RECT = *prcBorder;

        CWindow::SendMessageW__1((*this_).fMainReBar, RB_SIZETORECT, (RBSTR_CHANGERECT) as WPARAM, core::ptr::addr_of_mut!(availableBorderSpace) as LPARAM);

        // RBSTR_CHANGERECT does not seem to set the proper size in the rect.
        // Let's make sure we fetch the actual size properly.
        GetWindowRect((*this_).fMainReBar, core::ptr::addr_of_mut!(availableBorderSpace));
        neededBorderSpace.left = 0;
        neededBorderSpace.top = availableBorderSpace.bottom - availableBorderSpace.top;
        if (((*(*this_).pSettings).fLocked) == 0) {
            neededBorderSpace.top += 3;
        }
        neededBorderSpace.right = 0;
        neededBorderSpace.bottom = 0;

        let mut dockingWindowSite: CComPtr<IDockingWindowSite> = CComPtr::new();

        let mut hResult: HRESULT = (*(*this_).fSite.Get()).QueryInterface(&IID_IDockingWindowSite, dockingWindowSite.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = (*dockingWindowSite.Get()).RequestBorderSpaceDW(core::ptr::addr_of_mut!((*this_).__base4) as *mut IUnknown, core::ptr::addr_of_mut!(neededBorderSpace) as LPCBORDERWIDTHS);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = (*dockingWindowSite.Get()).SetBorderSpaceDW(core::ptr::addr_of_mut!((*this_).__base4) as *mut IUnknown, core::ptr::addr_of_mut!(neededBorderSpace) as LPCBORDERWIDTHS);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        return S_OK;
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        if pClassID.is_null() {
            return E_POINTER;
        }
        *pClassID = CLSID_InternetToolbar;
        return S_OK;
    }
    pub unsafe fn IsDirty(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Load(&mut self, pStm: *mut IStream) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).fIgnoreChanges = (TRUE as i32);
        let mut hr: HRESULT = (*this_).InitNew();
        let mut state: ITBARSTATE = ITBARSTATE__make_0();
        if hr >= 0 {
            hr = S_FALSE;
            let mut cb: ULONG = core::mem::size_of::<ITBARSTATE>() as ULONG;
            if (*pStm).Read(
                core::ptr::addr_of_mut!(state) as *mut core::ffi::c_void,
                cb,
                core::ptr::addr_of_mut!(cb),
            ) == S_OK
                && state.Signature == ITBARSTATE__SIG
            {
                (*this_).SetBandVisibility((ITBBID_MENUBAND as i32), state.Menubar() as i32);
                (*this_).SetBandVisibility((ITBBID_TOOLSBAND as i32), state.StdToolbar() as i32);
                (*this_).SetBandVisibility((ITBBID_ADDRESSBAND as i32), state.Addressbar() as i32);
                //SetBandVisibility(ITBBID_?, state.Linksbar);
                //SetBandVisibility(ITBBID_?, state.Throbber);
                hr = S_OK;
            }
        }
        (*this_).fIgnoreChanges = (FALSE as i32);
        return hr;
    }
    pub unsafe fn Save(&mut self, pStm: *mut IStream, fClearDirty: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let _ = fClearDirty;
        let mut state: ITBARSTATE = ITBARSTATE {
            cbSize: core::mem::size_of::<ITBARSTATE>() as UINT,
            Signature: ITBARSTATE__SIG,
            _bitfield_1: 0, // StdToolbar..Menubar: the C++'s `= {..}` zeroes the bits
        };
        state.set_Menubar(((*this_).IsBandVisible((ITBBID_MENUBAND as i32)) == S_OK) as UINT);
        state.set_StdToolbar(((*this_).IsBandVisible((ITBBID_TOOLSBAND as i32)) == S_OK) as UINT);
        state.set_Addressbar(((*this_).IsBandVisible((ITBBID_ADDRESSBAND as i32)) == S_OK) as UINT);
        state.set_Linksbar(FALSE as UINT);
        return (*pStm).Write(
            core::ptr::addr_of_mut!(state) as *mut core::ffi::c_void,
            core::mem::size_of::<ITBARSTATE>() as u32,
            core::ptr::null_mut(),
        );
    }
    pub unsafe fn GetSizeMax(&mut self, pcbSize: *mut ULARGE_INTEGER,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn InitNew(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut menuBar: CComPtr<IShellMenu> = CComPtr::new();
        let mut logoBar: CComPtr<IUnknown> = CComPtr::new();
        let mut toolsBar: CComPtr<IUnknown> = CComPtr::new();
        let mut navigationBar: CComPtr<IUnknown> = CComPtr::new();
        let mut hResult: HRESULT;

        /* Create and attach the menubar to the rebar */
        hResult = (*this_).CreateMenuBar(menuBar.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        (*this_).AddDockItem(
            menuBar.as_ptr() as *mut IUnknown,
            (ITBBID_MENUBAND as i32),
            CDockSite::ITF_NOTITLE | CDockSite::ITF_NEWBANDALWAYS | CDockSite::ITF_GRIPPERALWAYS,
        );

        hResult = IUnknown_GetWindow(
            menuBar.as_ptr() as *mut IUnknown,
            core::ptr::addr_of_mut!((*this_).fMenuBandWindow),
        );
        (*this_).fMenuBar.Attach(menuBar.Detach()); // transfer the ref count

        // FIXME: The ROS Rebar does not properly support fixed-size items such as the brandband,
        // and it will put them in their own row, sized to take up the whole row.

        /* Create and attach the standard toolbar to the rebar */
        hResult = CToolsBand_CreateInstance(
            &IID_IUnknown, // IID_PPV_ARG(IUnknown, &toolsBar)
            toolsBar.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        (*this_).AddDockItem(
            toolsBar.as_ptr() as *mut IUnknown,
            (ITBBID_TOOLSBAND as i32),
            CDockSite::ITF_NOTITLE | CDockSite::ITF_NEWBANDALWAYS | CDockSite::ITF_GRIPPERALWAYS,
        );
        (*this_).fControlsBar.Attach(toolsBar.Detach()); // transfer the ref count
        hResult = IUnknown_GetWindow(
            (*this_).fControlsBar.as_ptr() as *mut IUnknown,
            core::ptr::addr_of_mut!((*this_).fToolbarWindow),
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        /* Create and attach the address/navigation toolbar to the rebar */
        hResult = CAddressBand_CreateInstance(
            &IID_IUnknown, // IID_PPV_ARG(IUnknown, &navigationBar)
            navigationBar.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        (*this_).AddDockItem(
            navigationBar.as_ptr() as *mut IUnknown,
            (ITBBID_ADDRESSBAND as i32),
            CDockSite::ITF_NEWBANDALWAYS | CDockSite::ITF_GRIPPERALWAYS,
        );
        (*this_).fNavigationBar.Attach(navigationBar.Detach());
        hResult = IUnknown_GetWindow(
            (*this_).fNavigationBar.as_ptr() as *mut IUnknown,
            core::ptr::addr_of_mut!((*this_).fNavigationWindow),
        );

        return S_OK;
    }
    pub unsafe fn QueryStatus(&mut self, pguidCmdGroup: *const GUID, mut cCmds: ULONG, mut prgCmds: *mut OLECMD, pCmdText: *mut OLECMDTEXT) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualIID!(&(*pguidCmdGroup), &(CGID_PrivCITCommands)) != false {
            while cCmds != 0 {
                match (*prgCmds).cmdID {
                    ITID_TEXTLABELS => {
                        // Text Labels state
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED;
                    }
                    ITID_TOOLBARBANDSHOWN => {
                        // toolbar visibility
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED | OLECMDF_ENABLED;
                        if (*this_).IsBandVisible((ITBBID_TOOLSBAND as i32)) == S_OK {
                            (*prgCmds).cmdf |= OLECMDF_LATCHED;
                        }
                    }
                    ITID_ADDRESSBANDSHOWN => {
                        // address bar visibility
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED | OLECMDF_ENABLED;
                        if (*this_).IsBandVisible((ITBBID_ADDRESSBAND as i32)) == S_OK {
                            (*prgCmds).cmdf |= OLECMDF_LATCHED;
                        }
                    }
                    ITID_LINKSBANDSHOWN => {
                        // links bar visibility
                        (*prgCmds).cmdf = 0;
                    }
                    ITID_MENUBANDSHOWN => {
                        // Menubar band visibility
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED;
                        if (*this_).IsBandVisible((ITBBID_MENUBAND as i32)) == S_OK {
                            (*prgCmds).cmdf |= OLECMDF_LATCHED;
                        }
                    }
                    ITID_AUTOHIDEENABLED => {
                        // Auto hide enabled/disabled
                        (*prgCmds).cmdf = 0;
                    }
                    ITID_CUSTOMIZEENABLED => {
                        // customize enabled
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED;
                    }
                    ITID_TOOLBARLOCKED => {
                        // lock toolbars
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED | OLECMDF_ENABLED;
                        if (((*(*this_).pSettings).fLocked) != 0) {
                            (*prgCmds).cmdf |= OLECMDF_LATCHED;
                        }
                    }
                    _ => {
                        (*prgCmds).cmdf = 0;
                    }
                }
                prgCmds = prgCmds.add(1);
                cCmds -= 1;
            }
            return S_OK;
        }
        return E_FAIL;
    }
    pub unsafe fn Exec(&mut self, pguidCmdGroup: *const GUID, nCmdID: DWORD, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualIID!(&(*pguidCmdGroup), &(CGID_PrivCITCommands)) != false {
            match nCmdID {
                1 => {
                    // what do I do here?
                    return S_OK;
                }
                ITID_TEXTLABELS => {
                    // toggle text labels
                    return S_OK;
                }
                ITID_TOOLBARBANDSHOWN => {
                    return (*this_).ToggleBandVisibility((ITBBID_TOOLSBAND as i32));
                }
                ITID_MENUBANDSHOWN => {
                    return (*this_).ToggleBandVisibility((ITBBID_MENUBAND as i32));
                }
                ITID_ADDRESSBANDSHOWN => {
                    return (*this_).ToggleBandVisibility((ITBBID_ADDRESSBAND as i32));
                }
                ITID_LINKSBANDSHOWN => {
                    // toggle links band visibility
                    return S_OK;
                }
                ITID_CUSTOMIZEENABLED => {
                    // run customize
                    return S_OK;
                }
                ITID_TOOLBARLOCKED => {
                    return (*this_).LockUnlockToolbars((((*(*this_).pSettings).fLocked) == 0));
                }
                _ => {}
            }
        }
        return E_FAIL;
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
        let mut hResult: HRESULT;

        match (dispIdMember) as u32 {
            DISPID_BEFORENAVIGATE => {
                hResult = S_OK;
            }
            DISPID_DOWNLOADCOMPLETE => {
                hResult = S_OK;
            }
            DISPID_COMMANDSTATECHANGE => {
                if (*pDispParams).cArgs != 2 {
                    return E_INVALIDARG;
                }
                if V_VT!(core::ptr::addr_of_mut!(*(*pDispParams).rgvarg.add(0))) != VT_BOOL
                    || V_VT!(core::ptr::addr_of_mut!(*(*pDispParams).rgvarg.add(1))) != (VT_I4 as u16)
                {
                    return E_INVALIDARG;
                }
                return (*this_).CommandStateChanged(
                    V_BOOL!(core::ptr::addr_of_mut!(*(*pDispParams).rgvarg.add(0))) != VARIANT_FALSE,
                    V_I4!(core::ptr::addr_of_mut!(*(*pDispParams).rgvarg.add(1))),
                );
            }
            DISPID_DOWNLOADBEGIN => {
                hResult = S_OK;
            }
            DISPID_NAVIGATECOMPLETE2 => {
                hResult = S_OK;
            }
            DISPID_DOCUMENTCOMPLETE => {
                hResult = S_OK;
            }
            _ => {}
        }
        return S_OK;
    }
    pub unsafe fn SetCommandTarget(&mut self, theTarget: *mut IUnknown, category: *mut GUID, param14: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;

        const IID_IOleCommandTarget: IID = IID {
            Data1: 0xB722BCCB,
            Data2: 0x4E68,
            Data3: 0x101B,
            Data4: [0xA2, 0xBC, 0x00, 0xAA, 0x00, 0x40, 0x47, 0x70],
        };

        (*this_).fCommandTarget.Release();
        hResult = (*theTarget).QueryInterface(&IID_IOleCommandTarget, (*this_).fCommandTarget.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        (*this_).fCommandCategory = *category;
        return S_OK;
    }
    pub unsafe fn Unknown1(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn AddButtons(&mut self, pguidCmdGroup: *const GUID,
        buttonCount: i32,
        buttons: *mut TBBUTTON,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn AddString(&mut self, pguidCmdGroup: *const GUID, param10: HINSTANCE, param14: LPCTSTR, param18: *mut i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut result: i32;

        result = SendMessage((*this_).fToolbarWindow, TB_ADDSTRINGW as u32, param10 as WPARAM, param14 as LPARAM) as i32;
        *param18 = result;
        if result == -(1 as i32) {
            return E_FAIL as HRESULT;
        }
        return S_OK as HRESULT;
    }
    pub unsafe fn GetButton(&mut self, pguidCmdGroup: *const GUID,
        param10: i32,
        param14: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetState(&mut self, pguidCmdGroup: *const GUID, commandID: i32, theState: *mut i32) -> HRESULT {
        let this_: *mut Self = self;
        if theState.is_null() {
            return E_POINTER;
        }
        // map the command id
        *theState = SendMessage((*this_).fToolbarWindow, TB_GETSTATE, commandID as WPARAM, 0) as i32;
        return S_OK;
    }
    pub unsafe fn SetState__1(&mut self, pguidCmdGroup: *const GUID, commandID: i32, theState: i32) -> HRESULT {
        let this_: *mut Self = self;
        // map the command id
        SendMessage((*this_).fToolbarWindow, (TB_SETSTATE as WPARAM) as u32, commandID as WPARAM, MAKELONG!(theState as WORD, 0 as WORD) as LPARAM);
        return S_OK;
    }
    pub unsafe fn AddBitmap(&mut self, pguidCmdGroup: *const GUID,
        param10: i32,
        buttonCount: i32,
        lParam: *mut TBADDBITMAP,
        newIndex: *mut i32,
        param20: COLORREF,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetBitmapSize(&mut self, paramC: *mut i32) -> HRESULT {
        let this_: *mut Self = self;
        if paramC.is_null() {
            return E_POINTER;
        }
        *paramC = MAKELONG!(24, 24);
        return S_OK;
    }
    pub unsafe fn SendToolbarMsg(&mut self, pguidCmdGroup: *const GUID, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, result: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        if !(*this_).fToolbarWindow.is_null() {
            let res: LRESULT = SendMessageW((*this_).fToolbarWindow, uMsg, wParam, lParam);
            if !result.is_null() {
                *result = res;
            }
            return S_OK;
        }
        return E_NOTIMPL;
    }
    pub unsafe fn SetImageList(&mut self, pguidCmdGroup: *const GUID,
        param10: HIMAGELIST,
        param14: HIMAGELIST,
        param18: HIMAGELIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn ModifyButton(&mut self, pguidCmdGroup: *const GUID,
        param10: i32,
        param14: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnChange(&mut self, lEvent: LONG,
        pidl1: LPCITEMIDLIST,
        pidl2: LPCITEMIDLIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut browserService: CComPtr<IBrowserService> = CComPtr::new();
        let mut ownerWindow: HWND = core::ptr::null_mut();
        let mut dockContainer: HWND = core::ptr::null_mut();
        let mut hResult: HRESULT;

        if pUnkSite == core::ptr::null_mut() {
            hResult = AtlUnadvise((*this_).fSite.Get(), &DIID_DWebBrowserEvents, (*this_).fAdviseCookie);
            DestroyWindow((*this_).fMainReBar);
            (*this_).__base0.DestroyWindow();
            (*this_).fSite.Release();
        } else {
            // get window handle of owner
            hResult = IUnknown_GetWindow(pUnkSite, core::ptr::addr_of_mut!(ownerWindow));
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            if ownerWindow == core::ptr::null_mut() {
                return E_FAIL;
            }

            // Get settings from owner window
            SendMessageW(ownerWindow, BWM_GETSETTINGSPTR, 0, core::ptr::addr_of_mut!((*this_).pSettings) as LPARAM);

            // create dock container
            (*this_).fSite.assign(pUnkSite);
            dockContainer = SHCreateWorkerWindowW(None, ownerWindow, 0,
                WS_VISIBLE | WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN, core::ptr::null_mut(), 0);
            if dockContainer == core::ptr::null_mut() {
                return E_FAIL;
            }
            (*this_).SubclassWindow(dockContainer);

            // create rebar in dock container
            let style: DWORD = WS_VISIBLE | WS_BORDER | WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN |
                          RBS_VARHEIGHT | RBS_BANDBORDERS | RBS_REGISTERDROP | RBS_AUTOSIZE | RBS_DBLCLKTOGGLE |
                          CCS_NODIVIDER | CCS_NOPARENTALIGN | CCS_TOP;
            let exStyle: DWORD = WS_EX_LEFT | WS_EX_LTRREADING | WS_EX_RIGHTSCROLLBAR | WS_EX_TOOLWINDOW;
            (*this_).fMainReBar = CreateWindowEx(exStyle, (REBARCLASSNAMEW).as_ptr(), core::ptr::null_mut(), style,
                                0, 0, 700, 60, dockContainer, core::ptr::null_mut(), _AtlBaseModule.GetModuleInstance(), core::ptr::null_mut());
            if (*this_).fMainReBar == core::ptr::null_mut() {
                return E_FAIL;
            }

            // take advice to watch events
            hResult = IUnknown_QueryService(pUnkSite, &IID_IShellBrowser, &IID_IBrowserService, browserService.GetAddressOf() as *mut *mut core::ffi::c_void);
            hResult = AtlAdvise(browserService.Get() as *mut IUnknown, core::ptr::addr_of_mut!((*this_).__base7) as *mut IDispatch as *mut IUnknown, &DIID_DWebBrowserEvents, core::ptr::addr_of_mut!((*this_).fAdviseCookie));
        }
        return S_OK;
    }
    pub unsafe fn GetSite(&mut self, riid: &IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvSite.is_null() {
            return E_POINTER;
        }
        if !(*this_).fSite.is_null() {
            return (*(*this_).fSite.Get()).QueryInterface(riid, ppvSite);
        }
        *ppvSite = core::ptr::null_mut();
        return S_OK;
    }
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;
        if IsEqualIID!(guidService as *const GUID, core::ptr::addr_of!(IID_IBandSite)) != false {
            return (*this_).QueryInterface(riid, ppvObject);
        }
        if IsEqualIID!(guidService as *const GUID, core::ptr::addr_of!(SID_IBandProxy)) != false {
            if (*this_).fBandProxy.is_null() {
                hResult = (*this_).CreateAndInitBandProxy();
                if FAILED_UNEXPECTEDLY!(hResult) != false {
                    return hResult;
                }
            }
            return (*(*this_).fBandProxy.Get()).QueryInterface(riid, ppvObject);
        }
        return IUnknown_QueryService((*this_).fSite.Get(), guidService as *const GUID, riid as *const IID, ppvObject);
    }
    pub unsafe fn OnWinEvent(&mut self, hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, theResult: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT = 0;

        if !(*this_).fMenuBar.is_null() {
            hResult = IUnknown_RelayWinEvent((*this_).fMenuBar.Get() as *mut IUnknown, hWnd, uMsg, wParam, lParam, theResult);
            if hResult != S_FALSE {
                return hResult;
            }
        }

        if !(*this_).fNavigationBar.is_null() {
            hResult = IUnknown_RelayWinEvent((*this_).fNavigationBar.Get(), hWnd, uMsg, wParam, lParam, theResult);
            if hResult != S_FALSE {
                return hResult;
            }
        }

        if !(*this_).fLogoBar.is_null() {
            hResult = IUnknown_RelayWinEvent((*this_).fLogoBar.Get(), hWnd, uMsg, wParam, lParam, theResult);
            if hResult != S_FALSE {
                return hResult;
            }
        }

        return S_FALSE;
    }
    pub unsafe fn IsWindowOwner(&mut self, hWnd: HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn AddBand(&mut self, punk: *mut IUnknown,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn EnumBands__1(&mut self, uBand: UINT, pdwBandID: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if uBand == !0 {
            return (SendMessage((*this_).fMainReBar, RB_GETBANDCOUNT, 0, 0)) as HRESULT;
        }
        let mut id: i32 = 0;
        let mut pUnkUnused: *mut IUnknown = core::ptr::null_mut();
        let hr: HRESULT = (*this_).EnumBands__0(uBand, core::ptr::addr_of_mut!(id), core::ptr::addr_of_mut!(pUnkUnused));
        if hr >= 0 {
            *pdwBandID = id as DWORD;
        }
        return hr;
    }
    pub unsafe fn QueryBand(&mut self, dwBandID: DWORD, ppstb: *mut *mut IDeskBand, pdwState: *mut DWORD, pszName: LPWSTR, cchName: i32) -> HRESULT {
        let this_: *mut Self = self;
        if ppstb.is_null() {
            return E_POINTER;
        }
        if dwBandID == ITBBID_MENUBAND && !(*this_).fMenuBar.is_null() {
            return (*(*this_).fMenuBar.Get()).QueryInterface(&IID_IDeskBand, ppstb as *mut *mut core::ffi::c_void);
        }
        //if (dwBandID == ITBBID_BRANDBAND && fLogoBar.p != NULL)
        //    return fLogoBar->QueryInterface(&IID_IDeskBand, (void**)(ppstb));
        *ppstb = core::ptr::null_mut();
        return E_FAIL;
    }
    pub unsafe fn SetBandState(&mut self, dwBandID: DWORD,
        dwMask: DWORD,
        dwState: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn RemoveBand(&mut self, dwBandID: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetBandObject(&mut self, dwBandID: DWORD, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        UNIMPLEMENTED!();
        return E_NOTIMPL;
    }
    pub unsafe fn SetBandSiteInfo(&mut self, pbsinfo: *const BANDSITEINFO,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetBandSiteInfo(&mut self, pbsinfo: *mut BANDSITEINFO,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn OnTravelBack(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut webBrowser: CComPtr<IWebBrowser> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = IUnknown_QueryService((*this_).fSite.Get(), &SID_SShellBrowser, &IID_IWebBrowser, webBrowser.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return 0;
        }
        hResult = (*webBrowser.Get()).GoBack();
        return 1;
    }
    pub unsafe fn OnTravelForward(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut webBrowser: CComPtr<IWebBrowser> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = IUnknown_QueryService((*this_).fSite.Get(), &IID_IShellBrowser, &IID_IWebBrowser, webBrowser.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return 0;
        }
        hResult = (*webBrowser.Get()).GoForward();
        return 1;
    }
    pub unsafe fn OnUpLevel(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        IUnknown_Exec((*this_).fSite.Get(), core::ptr::addr_of!(CGID_ShellBrowser), IDM_GOTO_UPONELEVEL, 0, core::ptr::null_mut(), core::ptr::null_mut());
        return 1;
    }
    pub unsafe fn OnSearch(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        IUnknown_Exec((*this_).fSite.Get(), core::ptr::addr_of!(CGID_Explorer), 0x1c, 1, core::ptr::null_mut(), core::ptr::null_mut());
        return 1;
    }
    pub unsafe fn OnFolders(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        IUnknown_Exec((*this_).fSite.Get(), core::ptr::addr_of!(CGID_Explorer) as *const GUID, 0x23, 0, core::ptr::null_mut(), core::ptr::null_mut());
        return 1;
    }
    pub unsafe fn OnForwardToCommandTarget(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let hResult: HRESULT;

        if !(*this_).fCommandTarget.is_null() {
            hResult = (*(*this_).fCommandTarget.Get()).Exec(core::ptr::addr_of!((*this_).fCommandCategory), wID as DWORD, 0, core::ptr::null_mut(), core::ptr::null_mut());
            if ((hResult) < 0) {
                SendMessageW(GetParent((*this_).__base0.m_hWnd), WM_COMMAND, wID as WPARAM, 0);
            }
        }
        return 1;
    }
    pub unsafe fn OnMenuDropDown(&mut self, idControl: UINT, pNMHDR: *mut NMHDR, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut browserService: CComPtr<IBrowserService> = CComPtr::new();
        let mut commandTarget: CComPtr<IOleCommandTarget> = CComPtr::new();
        let mut travelLog: CComPtr<ITravelLog> = CComPtr::new();
        let mut notifyInfo: *mut NMTOOLBARW = core::ptr::null_mut();
        let mut bounds: RECT = core::mem::zeroed();
        let mut newMenu: HMENU = core::mem::zeroed();
        let mut params: TPMPARAMS = core::mem::zeroed();
        let mut selectedItem: i32 = 0;
        let mut parmIn: VARIANT = core::mem::zeroed();
        let mut commandInfo: OLECMD = core::mem::zeroed();
        let mut hResult: HRESULT = 0;
        let mut templateString: [wchar_t; 200] = core::mem::zeroed();

        notifyInfo = pNMHDR as *mut NMTOOLBARW;
        if (*notifyInfo).hdr.hwndFrom != ((*this_).fToolbarWindow).cast()
        {
            // not from the toolbar, keep looking for a message handler
            *bHandled = (FALSE as i32);
            return 0;
        }
        CWindow::SendMessageW__1((*this_).fToolbarWindow, TB_GETRECT, (*notifyInfo).iItem as WPARAM, core::ptr::addr_of_mut!(bounds) as LPARAM);
        MapWindowPoints((*this_).fToolbarWindow, core::ptr::null_mut(), (core::ptr::addr_of_mut!(bounds) as *mut POINT).cast(), 2);
        let sw = (*notifyInfo).iItem;
        match (sw) as u32 {
            _ if (sw) as u32 == IDM_GOTO_BACK => {
                newMenu = CreatePopupMenu();
                hResult = IUnknown_QueryService((*this_).fSite.Get(), &SID_SShellBrowser, &IID_IBrowserService, browserService.GetAddressOf() as *mut *mut core::ffi::c_void);
                hResult = (*browserService.Get()).GetTravelLog(travelLog.GetAddressOf());
                hResult = (*travelLog.Get()).InsertMenuEntries((browserService.Get()).cast(), newMenu, 0, 1, 9, TLMENUF_BACK);
                commandInfo.cmdID = 0x1d;
                hResult = IUnknown_QueryStatus(browserService.Get() as *mut IUnknown, &CGID_Explorer as *const GUID, 1, core::ptr::addr_of_mut!(commandInfo), core::ptr::null_mut());
                if (commandInfo.cmdf & (OLECMDF_ENABLED | OLECMDF_LATCHED)) == OLECMDF_ENABLED &&
                    (*travelLog.Get()).CountEntries((browserService.Get()).cast()) > 1
                {
                    AppendMenuW(newMenu, MF_SEPARATOR, (-1isize) as UINT_PTR, CPP_COM_WSTR_96A296D224F2.as_ptr());

                    if LoadStringW(_AtlBaseModule.GetResourceInstance(),
                                    IDS_HISTORYTEXT, templateString.as_mut_ptr(), (core::mem::size_of::<[wchar_t; 200]>() / core::mem::size_of::<wchar_t>()) as i32) == 0
                    {
                        StringCbCopyW(templateString.as_mut_ptr(), (core::mem::size_of::<[wchar_t; 200]>() as i32) as usize, CPP_COM_WSTR_BBC635287DE3.as_ptr());
                    }

                    AppendMenuW(newMenu, MF_STRING /* | MF_OWNERDRAW */, (IDM_EXPLORERBAR_HISTORY as _), templateString.as_ptr());
                }
                params.cbSize = core::mem::size_of::<TPMPARAMS>() as UINT;
                params.rcExclude = core::mem::transmute(bounds);
                selectedItem = TrackPopupMenuEx(newMenu, TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                                        bounds.left, bounds.bottom, (*this_).__base0.m_hWnd, core::ptr::addr_of_mut!(params));
                if selectedItem == (IDM_EXPLORERBAR_HISTORY as i32)
                {
                    V_VT!(core::ptr::addr_of_mut!(parmIn)) = (VT_I4 as u16);
                    V_I4!(core::ptr::addr_of_mut!(parmIn)) = 1;
                    (*this_).Exec(&CGID_Explorer as *const GUID, 0x1d, 2, core::ptr::addr_of_mut!(parmIn), core::ptr::null_mut());
                }
                else if selectedItem != 0
                {
                    hResult = (*travelLog.Get()).Travel((browserService.Get()).cast(), -selectedItem);
                }
                DestroyMenu(newMenu);
            }
            _ if (sw) as u32 == IDM_GOTO_FORWARD => {
                newMenu = CreatePopupMenu();
                hResult = IUnknown_QueryService((*this_).fSite.Get(), &SID_SShellBrowser, &IID_IBrowserService, browserService.GetAddressOf() as *mut *mut core::ffi::c_void);
                hResult = (*browserService.Get()).GetTravelLog(travelLog.GetAddressOf());
                hResult = (*travelLog.Get()).InsertMenuEntries((browserService.Get()).cast(), newMenu, 0, 1, 9, TLMENUF_FORE);
                commandInfo.cmdID = 0x1d;
                hResult = IUnknown_QueryStatus(browserService.Get() as *mut IUnknown, &CGID_Explorer as *const GUID, 1, core::ptr::addr_of_mut!(commandInfo), core::ptr::null_mut());
                if (commandInfo.cmdf & (OLECMDF_ENABLED | OLECMDF_LATCHED)) == OLECMDF_ENABLED &&
                    (*travelLog.Get()).CountEntries((browserService.Get()).cast()) > 1
                {
                    AppendMenuW(newMenu, MF_SEPARATOR, (-1isize) as UINT_PTR, CPP_COM_WSTR_96A296D224F2.as_ptr());

                    if LoadStringW(_AtlBaseModule.GetResourceInstance(),
                                    IDS_HISTORYTEXT, templateString.as_mut_ptr(), (core::mem::size_of::<[wchar_t; 200]>() / core::mem::size_of::<wchar_t>()) as i32) == 0
                    {
                        StringCbCopyW(templateString.as_mut_ptr(), (core::mem::size_of::<[wchar_t; 200]>() as i32) as usize, CPP_COM_WSTR_BBC635287DE3.as_ptr());
                    }

                    AppendMenuW(newMenu, MF_STRING /* | MF_OWNERDRAW */, (IDM_EXPLORERBAR_HISTORY as _), templateString.as_ptr());
                }
                params.cbSize = core::mem::size_of::<TPMPARAMS>() as UINT;
                params.rcExclude = core::mem::transmute(bounds);
                selectedItem = TrackPopupMenuEx(newMenu, TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                                        bounds.left, bounds.bottom, (*this_).__base0.m_hWnd, core::ptr::addr_of_mut!(params));
                if selectedItem == (IDM_EXPLORERBAR_HISTORY as i32)
                {
                    V_VT!(core::ptr::addr_of_mut!(parmIn)) = (VT_I4 as u16);
                    V_I4!(core::ptr::addr_of_mut!(parmIn)) = 1;
                    (*this_).Exec(&CGID_Explorer as *const GUID, 0x1d, 2, core::ptr::addr_of_mut!(parmIn), core::ptr::null_mut());
                }
                else if selectedItem != 0
                {
                    hResult = (*travelLog.Get()).Travel((browserService.Get()).cast(), selectedItem);
                }
                DestroyMenu(newMenu);
            }
            _ if sw == gViewsCommandID => {
                let mut inValue: VARIANT = core::mem::zeroed();
                let mut outValue: CComVariant = CComVariant::new();
                let mut hResult: HRESULT = 0;

                V_VT!(core::ptr::addr_of_mut!(inValue)) = VT_INT_PTR;
                V_INTREF!(core::ptr::addr_of_mut!(inValue)) = core::ptr::addr_of_mut!(bounds) as *mut INT;

                if !(*this_).fCommandTarget.is_null()
                {
                    hResult = (*(*this_).fCommandTarget.Get()).Exec(core::ptr::addr_of!((*this_).fCommandCategory), FCIDM_SHVIEW_AUTOARRANGE, 1, core::ptr::addr_of_mut!(inValue), core::ptr::addr_of_mut!(outValue) as *mut VARIANT);
                }
                // pvaOut is VT_I4 with value 0x403
            }
            _ => {}
        }
        return (TBDDRET_DEFAULT) as LRESULT;
    }
    pub unsafe fn OnQueryInsert(&mut self, idControl: UINT, pNMHDR: *mut NMHDR, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        return 1;
    }
    pub unsafe fn OnQueryDelete(&mut self, idControl: UINT, pNMHDR: *mut NMHDR, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        return 1;
    }
    pub unsafe fn OnContextMenu(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut contextMenuBar: HMENU;
        let mut contextMenu: HMENU;
        let mut clickLocation: POINT = core::mem::zeroed();
        let mut command: i32;
        let mut hitTestInfo: RBHITTESTINFO = core::mem::zeroed();
        let mut rebarBandInfo: REBARBANDINFOW = core::mem::zeroed();
        let mut bandID: i32;
        let mut pAddress: CComPtr<IAddressBand> = CComPtr::new();

        clickLocation.x = LOWORD!(lParam) as _;
        clickLocation.y = HIWORD!(lParam) as _;
        hitTestInfo.pt = clickLocation;
        (*this_).__base0.ScreenToClient((core::ptr::addr_of_mut!(hitTestInfo.pt)).cast());
        CWindow::SendMessageW__1((*this_).fMainReBar, RB_HITTEST, 0, core::ptr::addr_of_mut!(hitTestInfo) as LPARAM);
        if hitTestInfo.iBand == -1 {
            return 0;
        }

        rebarBandInfo.cbSize = core::mem::size_of::<REBARBANDINFOW>() as u32;
        rebarBandInfo.fMask = RBBIM_ID;
        CWindow::SendMessageW__1((*this_).fMainReBar, RB_GETBANDINFOW, hitTestInfo.iBand as _, core::ptr::addr_of_mut!(rebarBandInfo) as LPARAM);
        bandID = rebarBandInfo.wID as i32;
        contextMenuBar = LoadMenu(_AtlBaseModule.GetResourceInstance(), MAKEINTRESOURCE!(IDM_CABINET_CONTEXTMENU));
        contextMenu = GetSubMenu(contextMenuBar, 0);
        if bandID == (ITBBID_MENUBAND as i32) {
            // menu band
            DeleteMenu(contextMenu, IDM_TOOLBARS_CUSTOMIZE, MF_BYCOMMAND);
            DeleteMenu(contextMenu, IDM_TOOLBARS_TEXTLABELS, MF_BYCOMMAND);
            DeleteMenu(contextMenu, IDM_TOOLBARS_GOBUTTON, MF_BYCOMMAND);
        } else if bandID == (ITBBID_BRANDBAND as i32) {
            // brand band
            DeleteMenu(contextMenu, IDM_TOOLBARS_CUSTOMIZE, MF_BYCOMMAND);
            DeleteMenu(contextMenu, IDM_TOOLBARS_TEXTLABELS, MF_BYCOMMAND);
            DeleteMenu(contextMenu, IDM_TOOLBARS_GOBUTTON, MF_BYCOMMAND);
        } else if bandID == (ITBBID_TOOLSBAND as i32) {
            // tools band
            DeleteMenu(contextMenu, IDM_TOOLBARS_TEXTLABELS, MF_BYCOMMAND);
            DeleteMenu(contextMenu, IDM_TOOLBARS_GOBUTTON, MF_BYCOMMAND);
        } else if bandID == (ITBBID_ADDRESSBAND as i32) {
            // navigation band
            DeleteMenu(contextMenu, IDM_TOOLBARS_CUSTOMIZE, MF_BYCOMMAND);
            DeleteMenu(contextMenu, IDM_TOOLBARS_TEXTLABELS, MF_BYCOMMAND);
            (*this_).QIBand((ITBBID_ADDRESSBAND as i32), &IID_IAddressBand, pAddress.GetAddressOf() as *mut *mut core::ffi::c_void);
            (*(*this_).pSettings).fShowGoButton = CAddressBand::IsGoButtonVisible((pAddress.Get()).cast());
        } else {
            // default: break
        }

        SHEnableMenuItem(contextMenu, IDM_TOOLBARS_LINKSBAR, (FALSE) as BOOL);

        SHCheckMenuItem(contextMenu, IDM_TOOLBARS_STANDARDBUTTONS, ((*this_).IsBandVisible((ITBBID_TOOLSBAND as i32)) == S_OK) as _);
        SHCheckMenuItem(contextMenu, IDM_TOOLBARS_ADDRESSBAR, ((*this_).IsBandVisible((ITBBID_ADDRESSBAND as i32)) == S_OK) as _);
        SHCheckMenuItem(contextMenu, IDM_TOOLBARS_LINKSBAR, (FALSE) as BOOL);
        SHCheckMenuItem(contextMenu, IDM_TOOLBARS_CUSTOMIZE, (FALSE) as BOOL);
        SHCheckMenuItem(contextMenu, IDM_TOOLBARS_LOCKTOOLBARS, (*(*this_).pSettings).fLocked as _);
        SHCheckMenuItem(contextMenu, IDM_TOOLBARS_GOBUTTON, (*(*this_).pSettings).fShowGoButton as _);

        // TODO: use GetSystemMetrics(SM_MENUDROPALIGNMENT) to determine menu alignment
        command = TrackPopupMenu(contextMenu, TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
                    clickLocation.x, clickLocation.y, 0, (*this_).__base0.m_hWnd, core::ptr::null_mut());
        if command == (IDM_TOOLBARS_STANDARDBUTTONS as i32) {
            // standard buttons
            (*this_).ToggleBandVisibility((ITBBID_TOOLSBAND as i32));
        } else if command == (IDM_TOOLBARS_ADDRESSBAR as i32) {
            // address bar
            (*this_).ToggleBandVisibility((ITBBID_ADDRESSBAND as i32));
        } else if command == (IDM_TOOLBARS_LINKSBAR as i32) {
            // links
        } else if command == (IDM_TOOLBARS_LOCKTOOLBARS as i32) {
            // lock the toolbars
            (*this_).LockUnlockToolbars((((*(*this_).pSettings).fLocked) == 0));
        } else if command == (IDM_TOOLBARS_CUSTOMIZE as i32) {
            // customize
            CWindow::SendMessageW__1((*this_).fToolbarWindow, TB_CUSTOMIZE, 0, 0);
        } else if command == (IDM_TOOLBARS_GOBUTTON as i32) {
            CWindow::SendMessageW__1((*this_).fNavigationWindow, WM_COMMAND, (IDM_TOOLBARS_GOBUTTON) as WPARAM, 0);
        }

        DestroyMenu(contextMenuBar);
        return 1;
    }
    pub unsafe fn OnSize(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if wParam != (SIZE_MINIMIZED as WPARAM) {
            SetWindowPos((*this_).fMainReBar, core::ptr::null_mut(), 0, 0, (LOWORD!(lParam)) as _, (HIWORD!(lParam)) as _,
                SWP_NOOWNERZORDER | SWP_NOZORDER | SWP_NOMOVE);
        }
        return 1;
    }
    pub unsafe fn OnSetCursor(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if (lParam as i16) != (HTCLIENT as i16) || (wParam as HWND) != (*this_).__base0.m_hWnd {
            *bHandled = (FALSE as i32);
            return 0;
        }
        SetCursor(LoadCursor(core::ptr::null_mut(), IDC_SIZENS));
        return 1;
    }
    pub unsafe fn OnTipText(&mut self, idControl: UINT, pNMHDR: *mut NMHDR, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut browserService: CComPtr<IBrowserService> = CComPtr::new();
        let mut travelLog: CComPtr<ITravelLog> = CComPtr::new();
        let mut pTTTW: *mut TOOLTIPTEXTW;
        let mut nID: UINT;
        let mut hResult: HRESULT = 0;
        let mut tempString: [wchar_t; 300] = [0; 300];

        pTTTW = pNMHDR as *mut TOOLTIPTEXTW;
        if ((*pTTTW).uFlags & TTF_IDISHWND) != 0 {
            nID = GetDlgCtrlID((*pNMHDR).idFrom as HWND) as UINT;
        } else {
            nID = (*pNMHDR).idFrom as UINT;
        }

        if nID != 0 {
            if nID == (IDM_GOTO_BACK as UINT) || nID == (IDM_GOTO_FORWARD as UINT) {
                // TODO: Should this call QueryService?
                hResult = (*(*this_).fSite.Get()).QueryInterface(
                    core::ptr::addr_of!(IID_IBrowserService),
                    browserService.GetAddressOf() as *mut *mut core::ffi::c_void,
                );
                hResult = (*browserService.Get()).GetTravelLog(travelLog.GetAddressOf());
                hResult = (*travelLog.Get()).GetToolTipText(
                    (browserService.Get()).cast(),
                    if nID == (IDM_GOTO_BACK as UINT) { TLOG_BACK } else { (TLOG_FORE as i32) },
                    0,
                    tempString.as_mut_ptr(),
                    299,
                );
                if FAILED_UNEXPECTEDLY!(hResult) {
                    *bHandled = (FALSE as i32);
                    return 0 as LRESULT;
                }
            } else {
                tempString[0 as usize] = 0 as wchar_t;
            }
            wcsncpy(
                core::ptr::addr_of_mut!((*pTTTW).szText) as *mut wchar_t,
                tempString.as_mut_ptr(),
                core::mem::size_of_val(&(*pTTTW).szText) / core::mem::size_of::<wchar_t>(),
            );
            SetWindowPos(
                ((*pNMHDR).hwndFrom).cast(),
                HWND_TOP,
                0,
                0,
                0,
                0,
                SWP_NOOWNERZORDER | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
            );
            return 0 as LRESULT;
        }
        return 0 as LRESULT;
    }
    pub unsafe fn OnCommand(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut theResult: LRESULT = 0;
        let hResult: HRESULT;

        hResult = (*this_).OnWinEvent(lParam as HWND, uMsg, wParam, lParam, core::ptr::addr_of_mut!(theResult));

        *bHandled = (hResult == S_OK) as BOOL;

        return if FAILED_UNEXPECTEDLY!(hResult) != false { 0 } else { theResult };
    }
    pub unsafe fn OnNotify(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut notifyHeader: *mut NMHDR;
        let mut theResult: LRESULT = 0;
        let mut hResult: HRESULT;

        notifyHeader = lParam as *mut NMHDR;

        hResult = (*this_).OnWinEvent(((*notifyHeader).hwndFrom).cast(), uMsg, wParam, lParam, core::ptr::addr_of_mut!(theResult));

        *bHandled = if hResult == S_OK { 1 } else { 0 };

        return if FAILED_UNEXPECTEDLY!(hResult) { 0 } else { theResult };
    }
    pub unsafe fn OnLDown(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: *mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*bHandled) = (FALSE as i32);
        if (((*(*this_).pSettings).fLocked) != 0) {
            return 0;
        }

        if wParam & (MK_CONTROL as WPARAM) != 0 {
            return 0;
        }

        (*this_).fSizing = (TRUE as i32);

        let msgp: DWORD = GetMessagePos();

        (*this_).fStartPosition.x = GET_X_LPARAM!(msgp);
        (*this_).fStartPosition.y = GET_Y_LPARAM!(msgp);

        let mut rc: RECT = core::mem::zeroed();
        (*this_).__base0.GetWindowRect(&mut rc);

        (*this_).fStartHeight = rc.bottom - rc.top;

        (*this_).__base0.SetCapture();

        (*bHandled) = (TRUE as i32);
        return 0;
    }
    pub unsafe fn OnLUp(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        *bHandled = (FALSE as i32);
        if !((*this_).fSizing != 0) {
            return 0;
        }

        (*this_).OnMouseMove(uMsg, wParam, lParam, bHandled);

        (*this_).fSizing = (FALSE as i32);

        ReleaseCapture();

        return 0;
    }
    pub unsafe fn OnMouseMove(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        *bHandled = (FALSE as i32);
        if ((*this_).fSizing) == 0 {
            return 0;
        }

        let msgp: DWORD = GetMessagePos();

        let mut pt: POINT = core::mem::zeroed();
        pt.x = GET_X_LPARAM!(msgp);
        pt.y = GET_Y_LPARAM!(msgp);

        (*this_).ReserveBorderSpace((*this_).fStartHeight - (*this_).fStartPosition.y + pt.y);

        *bHandled = (TRUE as i32);
        return 0;
    }
    pub unsafe fn OnWinIniChange(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = 0;
        let mut hwndMenu: HWND = core::mem::zeroed();

        hr = IUnknown_GetWindow((*this_).fMenuBar.Get() as *mut IUnknown, core::ptr::addr_of_mut!(hwndMenu));
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }

        let mut menuWinEventHandler: CComPtr<IWinEventHandler> = CComPtr::new();
        hr = (*(*this_).fMenuBar.Get()).QueryInterface(&IID_IWinEventHandler, menuWinEventHandler.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }

        let mut lres: LRESULT = 0;
        hr = (*menuWinEventHandler.Get()).OnWinEvent(hwndMenu, uMsg, wParam, lParam, core::ptr::addr_of_mut!(lres));
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }

        return lres;
    }
    pub unsafe fn OnSettingsChange(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        /* Refresh toolbar locked state */
        (*this_).RefreshLockedToolbarState();

        return 0;
    }
}

impl ITBARSTATE {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CDockSite {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
            (*this_).fToolbar = core::ptr::null_mut();
            (*this_).fRebarWindow = core::ptr::null_mut();
            (*this_).fChildWindow = core::ptr::null_mut();
            (*this_).fBandID = 0;
            (*this_).fFlags = 0;
            (*this_).fInitialized = false;
            memset(
                core::ptr::addr_of_mut!((*this_).fDeskBandInfo) as *mut core::ffi::c_void,
                0,
                core::mem::size_of::<DESKBANDINFO>(),
            );
        }
    }
    pub unsafe fn Initialize(&mut self, containedBand: *mut IUnknown, browser: *mut CInternetToolbar, hwnd: HWND, bandID: i32, flags: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut textBuffer: [TCHAR; 40] = core::mem::zeroed();
        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();
        let mut hResult: HRESULT = 0;

        (*this_).fContainedBand.assign(containedBand);
        (*this_).fToolbar = browser;
        (*this_).fRebarWindow = hwnd;
        (*this_).fBandID = bandID;
        (*this_).fFlags = flags;
        hResult = IUnknown_SetSite(containedBand, (core::ptr::addr_of_mut!((*this_).__base1) as *mut IOleWindow).cast());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = IUnknown_GetWindow(containedBand, core::ptr::addr_of_mut!((*this_).fChildWindow));
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        memset(core::ptr::addr_of_mut!(bandInfo).cast(), 0 as i32, core::mem::size_of::<REBARBANDINFOW>());
        bandInfo.cbSize = core::mem::size_of::<REBARBANDINFOW>() as u32;
        bandInfo.lpText = textBuffer.as_mut_ptr();
        bandInfo.cch = (core::mem::size_of::<[TCHAR; 40]>() / core::mem::size_of::<TCHAR>()) as u32;
        hResult = (*this_).GetRBBandInfo(&mut bandInfo);

        SendMessage((*this_).fRebarWindow, RB_GETBANDCOUNT, 0, 0);
        SendMessage((*this_).fRebarWindow, RB_INSERTBANDW, (-1isize) as WPARAM, core::ptr::addr_of_mut!(bandInfo) as LPARAM);
        (*this_).fInitialized = true;
        return S_OK;
    }
    pub unsafe fn GetRBBandInfo(&mut self, bandInfo: &mut REBARBANDINFOW) -> HRESULT {
        let this_: *mut Self = self;
        let mut deskBand: CComPtr<IDeskBand> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = (*(*this_).fContainedBand.Get()).QueryInterface(&IID_IDeskBand, deskBand.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        (*this_).fDeskBandInfo.dwMask = DBIM_BKCOLOR | DBIM_MODEFLAGS | DBIM_TITLE | DBIM_ACTUAL |
            DBIM_INTEGRAL | DBIM_MAXSIZE | DBIM_MINSIZE;
        hResult = (*deskBand.Get()).GetBandInfo((*this_).fBandID as u32, 0, &mut (*this_).fDeskBandInfo);
        // result of call is ignored

        bandInfo.fMask = RBBIM_LPARAM | RBBIM_IDEALSIZE | RBBIM_ID | RBBIM_CHILDSIZE | RBBIM_CHILD |
            RBBIM_TEXT | RBBIM_STYLE;

        bandInfo.fStyle = RBBS_FIXEDBMP;
        if ((*this_).fDeskBandInfo.dwModeFlags & DBIMF_VARIABLEHEIGHT) != 0 {
            bandInfo.fStyle |= RBBS_VARIABLEHEIGHT;
        }
        if ((*this_).fDeskBandInfo.dwModeFlags & DBIMF_USECHEVRON) != 0 {
            bandInfo.fStyle |= RBBS_USECHEVRON;
        }
        if ((*this_).fDeskBandInfo.dwModeFlags & DBIMF_BREAK) != 0 {
            bandInfo.fStyle |= RBBS_BREAK;
        }
        if ((*this_).fDeskBandInfo.dwModeFlags & DBIMF_TOPALIGN) != 0 {
            bandInfo.fStyle |= RBBS_TOPALIGN;
        }
        if ((*this_).fFlags & (ITF_NOGRIPPER as i32)) != 0 || (*(*(*this_).fToolbar).pSettings).fLocked != 0 {
            bandInfo.fStyle |= RBBS_NOGRIPPER;
        }
        if ((*this_).fFlags & (ITF_NOTITLE as i32)) != 0 {
            bandInfo.fStyle |= RBBS_HIDETITLE;
        }
        if ((*this_).fFlags & (ITF_GRIPPERALWAYS as i32)) != 0 && !((*(*(*this_).fToolbar).pSettings).fLocked != 0) {
            bandInfo.fStyle |= RBBS_GRIPPERALWAYS;
        }
        if ((*this_).fFlags & (ITF_FIXEDSIZE as i32)) != 0 {
            bandInfo.fStyle |= RBBS_FIXEDSIZE;
        }

        if ((*this_).fDeskBandInfo.dwModeFlags & DBIMF_BKCOLOR) != 0 {
            bandInfo.fMask |= RBBIM_COLORS;
            bandInfo.clrFore = CLR_DEFAULT;
            bandInfo.clrBack = (*this_).fDeskBandInfo.crBkgnd;
        }
        wcsncpy(bandInfo.lpText, (*this_).fDeskBandInfo.wszTitle.as_ptr(), bandInfo.cch as usize);
        bandInfo.hwndChild = (*this_).fChildWindow;
        bandInfo.cxMinChild = ((*this_).fDeskBandInfo.ptMinSize.x) as u32;
        bandInfo.cyMinChild = ((*this_).fDeskBandInfo.ptMinSize.y) as u32;
        bandInfo.wID = (*this_).fBandID as u32;
        bandInfo.cyChild = ((*this_).fDeskBandInfo.ptActual.y) as u32;
        bandInfo.cyMaxChild = ((*this_).fDeskBandInfo.ptMaxSize.y) as u32;
        bandInfo.cyIntegral = ((*this_).fDeskBandInfo.ptIntegral.y) as u32;
        bandInfo.cxIdeal = ((*this_).fDeskBandInfo.ptActual.x) as u32;
        bandInfo.lParam = this_ as LPARAM;
        return S_OK;
    }
    pub unsafe fn GetContainedBand(&mut self) -> *mut IUnknown {
        let this_: *mut Self = self;
        return (*this_).fContainedBand.p;
    }
    pub unsafe fn GetWindow(&mut self, lphwnd: *mut HWND) -> HRESULT {
        let this_: *mut Self = self;
        if lphwnd.is_null() {
            return E_POINTER;
        }
        *lphwnd = (*this_).fRebarWindow;
        return S_OK;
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
    pub unsafe fn OnFocusChangeIS(&mut self, punkObj: *mut IUnknown,
        fSetFocus: BOOL,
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
        let mut textBuffer: [TCHAR; 40] = core::mem::zeroed();
        let mut bandInfo: REBARBANDINFOW = core::mem::zeroed();
        let mut index: i32;
        let mut hResult: HRESULT;

        if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_DeskBand)) != false {
            match nCmdID {
                DBID_BANDINFOCHANGED => {
                    if (*this_).fInitialized == false {
                        return S_OK;
                    }
                    if V_VT!(pvaIn) != (VT_I4 as u16) {
                        return E_INVALIDARG;
                    }
                    if V_I4!(pvaIn) != (*this_).fBandID {
                        return E_FAIL;
                    }
                    // deskband information changed
                    // call GetBandInfo and refresh information in rebar
                    memset(core::ptr::addr_of_mut!(bandInfo) as *mut core::ffi::c_void, 0, core::mem::size_of::<REBARBANDINFOW>());
                    bandInfo.cbSize = core::mem::size_of::<REBARBANDINFOW>() as _;
                    bandInfo.lpText = textBuffer.as_mut_ptr();
                    bandInfo.cch = (core::mem::size_of::<[TCHAR; 40]>() / core::mem::size_of::<TCHAR>()) as _;
                    hResult = (*this_).GetRBBandInfo(&mut bandInfo);
                    if FAILED_UNEXPECTEDLY!(hResult) != false {
                        return hResult;
                    }
                    index = SendMessage((*this_).fRebarWindow, RB_IDTOINDEX, (*this_).fBandID as WPARAM, 0 as LPARAM) as i32;
                    SendMessage((*this_).fRebarWindow, RB_SETBANDINFOW, index as WPARAM, core::ptr::addr_of_mut!(bandInfo) as LPARAM);
                    return S_OK;
                }
                _ => {}
            }
        }
        return E_FAIL;
    }
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualIID!(guidService as *const GUID, core::ptr::addr_of!(SID_SMenuBandParent)) != false {
            return (*this_).QueryInterface(riid, ppvObject);
        }

        return (*(*this_).fToolbar).QueryService(guidService, riid, ppvObject);
    }
}
