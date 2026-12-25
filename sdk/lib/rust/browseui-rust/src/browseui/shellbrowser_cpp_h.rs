use crate::prelude::*;
use crate::browseui::basebarsite_cpp_h::CBaseBarSite_CreateInstance;
use crate::browseui::internettoolbar_cpp_h::IUnknown_ShowDW;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_270E4598E104: [WCHAR; 13] = [0x0062, 0x0072, 0x006F, 0x0077, 0x0073, 0x0065, 0x0075, 0x0069, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static CPP_COM_WSTR_33FB62474A78: [WCHAR; 8] = [0x0052, 0x0065, 0x0061, 0x0063, 0x0074, 0x004F, 0x0053, 0x0000];
pub static CPP_COM_WSTR_804899D06140: [WCHAR; 9] = [0x0043, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_894D25A257A5: [WCHAR; 11] = [0x004E, 0x006F, 0x0020, 0x006D, 0x0065, 0x006E, 0x0075, 0x0020, 0x0021, 0x000A, 0x0000];
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];
pub static CPP_COM_WSTR_C2C6793CDF80: [WCHAR; 6] = [0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x0000];
pub static CPP_COM_WSTR_C818817A99CB: [WCHAR; 6] = [0x0045, 0x0052, 0x0052, 0x004F, 0x0052, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const folderOptionsPageCountMax: u32 = 20;
pub const BTP_DONT_UPDATE_HISTORY: i64 = 0;
pub const BTP_UPDATE_CUR_HISTORY: i64 = 1;
pub const BTP_UPDATE_NEXT_HISTORY: i64 = 2;
pub const BTP_ACTIVATE_NOFOCUS: i64 = 0x04;
pub static mut createNewStuff: BOOL = 0;
pub static szCabinetWndClass: [TCHAR; 14] = [
    'C' as TCHAR, 'a' as TCHAR, 'b' as TCHAR, 'i' as TCHAR, 'n' as TCHAR, 'e' as TCHAR, 't' as TCHAR,
    'W' as TCHAR, 'C' as TCHAR, 'l' as TCHAR, 'a' as TCHAR, 's' as TCHAR, 's' as TCHAR, 0 as TCHAR,
];





















































































































































































































































































































































































































unsafe extern "C" fn GetWindowMonitorInfo(hWnd: HWND, mi: *mut MONITORINFO) {
    let hMon: HMONITOR = MonitorFromWindow(hWnd, MONITOR_DEFAULTTONEAREST);
    (*mi).cbSize = core::mem::size_of::<MONITORINFO>() as u32;
    if hMon.is_null() || GetMonitorInfo(hMon, mi) == 0 {
        (*mi).rcMonitor.top = 0;
        (*mi).rcMonitor.left = (*mi).rcMonitor.top;
        (*mi).rcMonitor.right = GetSystemMetrics((SM_CXFULLSCREEN as i32));
        (*mi).rcMonitor.bottom = GetSystemMetrics((SM_CYFULLSCREEN as i32));
        SystemParametersInfo(
            SPI_GETWORKAREA,
            0,
            (core::ptr::addr_of_mut!((*mi).rcWork)).cast(),
            0,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn DeleteMenuItems(theMenu: HMENU, firstIDToDelete: u32, lastIDToDelete: u32) {
    let mut menuItemInfo: MENUITEMINFO = core::mem::zeroed();
    let mut menuItemCount: i32;
    let mut curIndex: i32;

    menuItemCount = GetMenuItemCount(theMenu);
    curIndex = 0;
    while curIndex < menuItemCount {
        menuItemInfo.cbSize = core::mem::size_of::<MENUITEMINFO>() as u32;
        menuItemInfo.fMask = MIIM_ID;
        if GetMenuItemInfo(theMenu, curIndex as u32, (TRUE) as BOOL, core::ptr::addr_of_mut!(menuItemInfo)) != 0
            && menuItemInfo.wID >= firstIDToDelete
            && menuItemInfo.wID <= lastIDToDelete
        {
            DeleteMenu(theMenu, curIndex as u32, MF_BYPOSITION);
            menuItemCount -= 1;
        } else {
            curIndex += 1;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn SHBindToFolder(path: *const ITEMIDLIST, newFolder: *mut *mut IShellFolder) -> HRESULT {
    let mut desktop: CComPtr<IShellFolder> = CComPtr::new();

    let hr: HRESULT = SHGetDesktopFolder(desktop.GetAddressOf());
    if FAILED_UNEXPECTEDLY!(hr) {
        return E_FAIL;
    }
    if path.is_null() || (*path).mkid.cb == 0 {
        *newFolder = desktop.Get();
        (*desktop.Get()).AddRef();
        return S_OK;
    }
    return (*desktop.Get()).BindToObject(
        path,
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_IShellFolder),
        newFolder as *mut *mut core::ffi::c_void,
    );
}

#[no_mangle]
pub unsafe extern "system" fn _ILIsPidlSimple(pidl: LPCITEMIDLIST) -> BOOL {
    let mut pidlnext: LPCITEMIDLIST;
    let mut length: WORD;
    let mut ret: BOOL;

    ret = (TRUE) as BOOL;
    if _ILIsDesktop(pidl) == 0 {
        length = (*pidl).mkid.cb;
        pidlnext = ((pidl as *const u8).add(length as usize)) as LPCITEMIDLIST;
        if (*pidlnext).mkid.cb != 0 {
            ret = (FALSE) as BOOL;
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SHBindToFolderIDListParent(unused: *mut IShellFolder, pidl: LPCITEMIDLIST, riid: *const IID, ppv: *mut LPVOID, ppidlLast: *mut LPITEMIDLIST) -> HRESULT {
    let mut psf: CComPtr<IShellFolder> = CComPtr::new();
    let mut pidlChild: LPITEMIDLIST;
    let mut pidlParent: LPITEMIDLIST;
    let mut hResult: HRESULT;

    hResult = E_FAIL;
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = core::ptr::null_mut();
    if !ppidlLast.is_null() {
        *ppidlLast = core::ptr::null_mut();
    }
    if _ILIsPidlSimple(pidl) != 0 {
        if !ppidlLast.is_null() {
            *ppidlLast = ILClone(pidl);
        }
        hResult = SHGetDesktopFolder(ppv as *mut *mut IShellFolder);
    } else {
        pidlChild = ILClone(ILFindLastID(pidl));
        pidlParent = ILClone(pidl);
        ILRemoveLastID(pidlParent);
        hResult = SHGetDesktopFolder(psf.GetAddressOf());
        if hResult >= 0 {
            hResult = (*psf.Get()).BindToObject(pidlParent, core::ptr::null_mut(), &(*riid), ppv as *mut _);
        }
        if (hResult >= 0) && !ppidlLast.is_null() {
            *ppidlLast = pidlChild;
        } else {
            ILFree(pidlChild);
        }
        ILFree(pidlParent);
    }
    hResult
}
#[no_mangle]
pub unsafe extern "C" fn IEGetNameAndFlagsEx(pidl: LPITEMIDLIST, uFlags: SHGDNF, param10: i64, pszBuf: LPWSTR, cchBuf: UINT, rgfInOut: *mut SFGAOF) -> HRESULT {
    let mut parentFolder: CComPtr<IShellFolder> = CComPtr::new();
    let mut childPIDL: LPITEMIDLIST = core::ptr::null_mut();
    let mut L108: STRRET = core::mem::zeroed();
    let mut hResult: HRESULT;

    'cleanup: {
        hResult = SHBindToFolderIDListParent(core::ptr::null_mut(), pidl, &IID_IShellFolder, parentFolder.GetAddressOf() as *mut LPVOID, &mut childPIDL);
        if hResult < 0 {
            break 'cleanup;
        }

        hResult = (*parentFolder.Get()).GetDisplayNameOf(childPIDL, uFlags, core::ptr::addr_of_mut!(L108));
        if hResult < 0 {
            break 'cleanup;
        }

        StrRetToBufW(core::ptr::addr_of_mut!(L108), childPIDL, pszBuf, cchBuf);
        if !rgfInOut.is_null() {
            hResult = (*parentFolder.Get()).GetAttributesOf(1, core::ptr::addr_of_mut!(childPIDL) as *const LPCITEMIDLIST, rgfInOut);
            if hResult < 0 {
                break 'cleanup;
            }
        }

        hResult = S_OK;
    }

    if !childPIDL.is_null() {
        ILFree(childPIDL);
    }
    return hResult;
}
#[no_mangle]
pub unsafe extern "C" fn IEGetNameAndFlags(pidl: LPITEMIDLIST, uFlags: SHGDNF, pszBuf: LPWSTR, cchBuf: UINT, rgfInOut: *mut SFGAOF) -> HRESULT {
    return IEGetNameAndFlagsEx(pidl, uFlags, 0, pszBuf, cchBuf, rgfInOut);
}
#[no_mangle]
pub unsafe extern "system" fn AddFolderOptionsPage(thePage: HPROPSHEETPAGE, lParam: LPARAM) -> BOOL {
    let sheetInfo: *mut PROPSHEETHEADER = lParam as *mut PROPSHEETHEADER;
    if (*sheetInfo).nPages >= folderOptionsPageCountMax {
        return (FALSE) as BOOL;
    }
    *(*sheetInfo).__bindgen_anon_3.phpage.add((*sheetInfo).nPages as usize) = thePage;
    (*sheetInfo).nPages += 1;
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn IUnknownIsEqual(int1: *mut IUnknown, int2: *mut IUnknown) -> bool {
    let mut int1Retry: CComPtr<IUnknown> = CComPtr::new();
    let mut int2Retry: CComPtr<IUnknown> = CComPtr::new();
    let mut hResult: HRESULT;

    if int1 == int2 {
        return true;
    }
    if int1.is_null() || int2.is_null() {
        return false;
    }
    hResult = (*int1).QueryInterface(
        core::ptr::addr_of!(IID_IUnknown),
        int1Retry.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if FAILED_UNEXPECTEDLY!(hResult) {
        return false;
    }
    hResult = (*int2).QueryInterface(
        core::ptr::addr_of!(IID_IUnknown),
        int2Retry.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if FAILED_UNEXPECTEDLY!(hResult) {
        return false;
    }
    if int1Retry.Get() == int2Retry.Get() {
        return true;
    }
    return false;
}

unsafe extern "C" fn _ILIsNetworkPlace(pidl: LPCITEMIDLIST) -> BOOL {
    let mut szPath: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
    return (SHGetPathFromIDListWrapW(pidl, szPath.as_mut_ptr()) != 0 && PathIsUNCW(szPath.as_ptr()) != 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn GetFavsLocation(hWnd: HWND, pPidl: *mut LPITEMIDLIST) -> HRESULT {
    let mut hr: HRESULT = SHGetSpecialFolderLocation(hWnd, (CSIDL_FAVORITES as i32), pPidl);
    if hr < 0 {
        hr = SHGetSpecialFolderLocation(hWnd, (CSIDL_COMMON_FAVORITES as i32), pPidl);
    }

    return hr;
}

unsafe extern "C" fn AddItemToFavorites(hWnd: HWND, psf: *mut IShellFolder, pidlLast: LPCITEMIDLIST) -> HRESULT {
    let mut pszURL: CComHeapPtr<u16> = CComHeapPtr::new();
    let mut pszTitle: CComHeapPtr<u16> = CComHeapPtr::new();
    let hr: HRESULT = SHELL_GetDisplayNameOf(psf, pidlLast, SHGDN_FORPARSING, pszURL.put());
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    SHELL_GetDisplayNameOf(psf, pidlLast, SHGDN_NORMAL | SHGDN_INFOLDER, pszTitle.put());
    return AddUrlToFavorites(
        hWnd,
        pszURL.op_to_LPCWSTR(),
        if !pszTitle.is_null() {
            pszTitle.op_to_LPCWSTR()
        } else {
            PathFindFileNameW(pszURL.op_to_LPCWSTR())
        },
        (FALSE) as BOOL /*Not silent*/
    );
}
#[no_mangle]
pub unsafe extern "C" fn CShellBrowser_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorInit!(CShellBrowser, [], riid, ppv);
}

impl CToolbarProxy {
    pub unsafe fn Initialize(&mut self, parent: HWND, explorerToolbar: *mut IUnknown) {
        let this_: *mut Self = self;
        let myWindow: HWND = SHCreateWorkerWindowW(None, parent, 0, WS_CHILD, core::ptr::null_mut(), 0);
        if myWindow != core::ptr::null_mut() {
            (*this_).SubclassWindow(myWindow);
            (*this_).__base0.SetWindowPos(core::ptr::null_mut(), -32000, -32000, 0, 0, SWP_NOOWNERZORDER | SWP_NOZORDER);
            (*explorerToolbar).QueryInterface(core::ptr::addr_of!(IID_IExplorerToolbar), (*this_).fExplorerToolbar.GetAddressOf() as *mut *mut core::ffi::c_void);
        }
    }
    pub unsafe fn Destroy(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.DestroyWindow();
        (*this_).fExplorerToolbar = CComPtr::null();
    }
    pub unsafe fn OnAddBitmap(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut result: i32 = 0;
        if !(*this_).fExplorerToolbar.is_null() {
            (*(*this_).fExplorerToolbar.Get()).AddBitmap(core::ptr::addr_of!(CGID_ShellBrowser) as *const GUID, 1, wParam as i32, lParam as *mut TBADDBITMAP, &mut result as *mut i32, RGB!(192, 192, 192));
            (*(*this_).fExplorerToolbar.Get()).AddBitmap(core::ptr::addr_of!(CGID_ShellBrowser) as *const GUID, 2, wParam as i32, lParam as *mut TBADDBITMAP, &mut result as *mut i32, RGB!(192, 192, 192));
        }
        return result as LRESULT;
    }
    pub unsafe fn OnForwardMessage(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut result: LRESULT = 0;
        if !(*this_).fExplorerToolbar.is_null() {
            (*(*this_).fExplorerToolbar.Get()).SendToolbarMsg(core::ptr::addr_of!(CGID_ShellBrowser), uMsg, wParam, lParam, core::ptr::addr_of_mut!(result));
        }
        return result;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
    }
}

impl MenuBandInfo {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CShellBrowser {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__base5.__ctor_0();
        (*this_).__init_vtables();
        (*this_).fToolbarProxy.__ctor_0();
        (*this_).m_settings.__ctor_0();
        {
            (*this_).m_BrowserSvcFlags = BSF_RESIZABLE | BSF_CANMAXIMIZE;
            (*this_).m_Destroyed = false;
            (*this_).fCurrentShellViewWindow = core::ptr::null_mut();
            (*this_).fCurrentDirectoryPIDL = core::ptr::null_mut();
            (*this_).fStatusBar = core::ptr::null_mut();
            (*this_).fCurrentMenuBar = core::ptr::null_mut();
            (*this_).fHistoryObject = core::ptr::null_mut();
            (*this_).fHistoryStream = core::ptr::null_mut();
            (*this_).fHistoryBindContext = core::ptr::null_mut();
            (*this_).m_settings.Load();
            (*this_).m_deffoldersettings.Load();
            (*core::ptr::addr_of_mut!(gCabinetState)).Load();
            (*this_).SetTopBrowser();
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).menuDsa.is_null() {
            DSA_Destroy((*this_).menuDsa);
        }
    }
    pub unsafe fn Initialize(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut persistStreamInit: CComPtr<IPersistStreamInit> = CComPtr::new();
        let mut hResult: HRESULT = 0;
        let mut clientBar: CComPtr<IUnknown> = CComPtr::new();

        (*this_).__base1._AtlInitialConstruct();

        (*this_).menuDsa = DSA_Create((core::mem::size_of::<MenuBandInfo>()) as i32, 5);
        if (*this_).menuDsa.is_null() {
            return E_OUTOFMEMORY;
        }

        // create window
        (*this_).Create(HWND_DESKTOP, core::ptr::null_mut(), core::ptr::null_mut(), 0, 0, 0);
        if (*this_).__base0.m_hWnd.is_null() {
            return E_FAIL;
        }

        hResult = CInternetToolbar_CreateInstance(&IID_IUnknown, clientBar.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        (*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar.assign(clientBar.Get());

        // create interfaces
        hResult = (*clientBar.Get()).QueryInterface(&IID_IPersistStreamInit, persistStreamInit.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = IUnknown_SetSite(clientBar.Get(), core::ptr::addr_of_mut!((*this_).__base2) as *mut IUnknown);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = IUnknown_Exec(clientBar.Get(), &CGID_PrivCITCommands, 1, 1 /* or 0 */, core::ptr::null_mut(), core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        let mut pITBarStream: CComPtr<IStream> = CComPtr::new();
        hResult = CInternetToolbar::GetStream(ITBARSTREAM_EXPLORER, STGM_READ, pITBarStream.GetAddressOf());
        if hResult >= 0 {
            hResult = (*persistStreamInit.Get()).Load(pITBarStream.Get());
        } else {
            hResult = (*persistStreamInit.Get()).InitNew();
        }
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = IUnknown_ShowDW(clientBar.Get(), (TRUE) as BOOL);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        (*this_).fToolbarProxy.Initialize((*this_).__base0.m_hWnd, clientBar.Get());

        // create status bar
        let mut dwStatusStyle: DWORD = WS_CHILD | WS_CLIPSIBLINGS | SBARS_SIZEGRIP | SBARS_TOOLTIPS;
        if (*this_).m_settings.fStatusBarVisible != 0 {
            dwStatusStyle |= WS_VISIBLE;
        }
        (*this_).fStatusBar = CreateWindowExW(0, (STATUSCLASSNAMEW).as_ptr(), core::ptr::null_mut(), dwStatusStyle,
            0, 0, 500, 20, (*this_).__base0.m_hWnd, IDC_STATUSBAR as HMENU,
            _AtlBaseModule.GetModuleInstance(), core::ptr::null_mut());

        (*this_).__base0.ShowWindow((SW_SHOWNORMAL as i32));
        (*this_).__base0.UpdateWindow();

        return S_OK;
    }
    pub unsafe fn ApplyNewBrowserFlag(&mut self, Flags: UINT) -> UINT {
        let this_: *mut Self = self;
        let mut Flags = Flags;
        if (Flags & (SBSP_SAMEBROWSER | SBSP_NEWBROWSER)) == SBSP_DEFBROWSER {
            if (*this_).fCurrentDirectoryPIDL.is_null()
                || (*this_).IsControlWindowShown(FCW_TREE, core::ptr::null_mut()) == S_OK
            {
                // Force if this is the first navigation or the folder tree is present
                Flags |= SBSP_SAMEBROWSER;
            } else {
                Flags |= if (((gCabinetState.__base0.fNewWindowMode() != 0)
                    ^ ((GetAsyncKeyState(0x11 /* VK_CONTROL */) as i32) < 0)))
                {
                    SBSP_NEWBROWSER
                } else {
                    SBSP_SAMEBROWSER
                };
            }
        }
        if (Flags & (SBSP_NAVIGATEBACK | SBSP_NAVIGATEFORWARD)) != 0 {
            // Force same browser for now
            Flags = (Flags & !SBSP_NEWBROWSER) | SBSP_SAMEBROWSER;
        }
        return Flags;
    }
    pub unsafe fn OpenNewBrowserWindow(&mut self, pidl: LPCITEMIDLIST, SbspFlags: UINT) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SaveITBarLayout(); // Do this now so the new window inherits the current layout
        // TODO: www.geoffchappell.com/studies/windows/ie/shdocvw/interfaces/inotifyappstart.htm
        let mut flags: DWORD = if (SbspFlags & SBSP_EXPLOREMODE) != 0 { SH_EXPLORER_CMDLINE_FLAG_E } else { 0 };
        if (SbspFlags & (SBSP_OPENMODE | SBSP_EXPLOREMODE)) == SBSP_DEFMODE {
            flags |= if (*this_).IsControlWindowShown(FCW_TREE, core::ptr::null_mut()) == S_OK { SH_EXPLORER_CMDLINE_FLAG_E } else { 0 };
        }
        let mut pidlDir: LPITEMIDLIST = core::mem::zeroed();
        let hr: HRESULT = SHILClone(pidl, core::ptr::addr_of_mut!(pidlDir));
        if hr < 0 {
            return hr;
        }
        // TODO: !SBSP_NOTRANSFERHIST means we are supposed to pass the history here somehow?
        return SHOpenNewFrame(pidlDir, core::ptr::null_mut(), 0, flags | SH_EXPLORER_CMDLINE_FLAG_NEWWND | SH_EXPLORER_CMDLINE_FLAG_NOREUSE);
    }
    pub unsafe fn CreateRelativeBrowsePIDL(&mut self, relative: LPCITEMIDLIST, SbspFlags: UINT, ppidl: *mut LPITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        if (SbspFlags & SBSP_RELATIVE) != 0 {
            return SHILCombine((*this_).fCurrentDirectoryPIDL, relative, ppidl);
        }

        if (SbspFlags & SBSP_PARENT) != 0 {
            let mut hr: HRESULT = (*this_).GetPidl(ppidl);
            if hr < 0 {
                return hr;
            }
            ILRemoveLastID(*ppidl);
            return S_OK;
        }
        // TODO: SBSP_NAVIGATEBACK and SBSP_NAVIGATEFORWARD?
        return E_UNEXPECTED;
    }
    pub unsafe fn BrowseToPIDL(&mut self, pidl: LPCITEMIDLIST, flags: i32) -> HRESULT {
        let this_: *mut Self = self;
        // Called by shell view to browse to new folder
        // also called by explorer band to navigate to new folder
        let mut newFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut newFolderSettings: FOLDERSETTINGS = (*this_).m_deffoldersettings.FolderSettings;

        let mut hr: HRESULT = SHBindToFolder(pidl, newFolder.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        hr = (*this_).BrowseToPath(newFolder.Get(), pidl, &mut newFolderSettings, flags);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        return S_OK;
    }
    pub unsafe fn BrowseToPath(&mut self, newShellFolder: *mut IShellFolder, mut absolutePIDL: LPCITEMIDLIST, folderSettings: *mut FOLDERSETTINGS, flags: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut saveCurrentShellFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut saveCurrentShellView: CComPtr<IShellView> = CComPtr::new();
        let mut newShellView: CComPtr<IShellView> = CComPtr::new();
        let mut travelLog: CComPtr<ITravelLog> = CComPtr::new();
        let mut newShellViewWindow: HWND = core::ptr::null_mut();
        let mut windowUpdateIsLocked: BOOL = 0;
        let mut shellViewWindowBounds: RECT = core::mem::zeroed();
        let mut previousView: HWND = core::ptr::null_mut();
        let mut saveCursor: HCURSOR = core::ptr::null_mut();
        let mut newTitle: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut nameFlags: SHGDNF = 0;
        let mut hResult: HRESULT = 0;

        if (*this_).m_Destroyed {
            return S_FALSE;
        }

        if newShellFolder.is_null() {
            return E_INVALIDARG;
        }

        hResult = (*this_).GetTravelLog(travelLog.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = SHILClone(absolutePIDL, core::ptr::addr_of_mut!(absolutePIDL) as *mut LPITEMIDLIST);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        let mut pidlAbsoluteClone: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::from_raw(absolutePIDL as *mut ITEMIDLIST);

        // update history
        if (flags & (BTP_UPDATE_CUR_HISTORY as i32)) != 0 {
            if (*travelLog.Get()).CountEntries((core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast()) > 0 {
                hResult = (*travelLog.Get()).UpdateEntry((core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(), (FALSE) as BOOL);
            }
            // what to do with error? Do we want to halt browse because state save failed?
        }

        if !(*this_).fCurrentShellView.is_null() {
            (*this_).SaveViewState();
            (*(*this_).fCurrentShellView.Get()).UIActivate(SVUIA_DEACTIVATE);
        }

        // create view object
        hResult = (*newShellFolder).CreateViewObject((*this_).__base0.m_hWnd, core::ptr::addr_of!(IID_IShellView), newShellView.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        previousView = (*this_).fCurrentShellViewWindow;

        // enter updating section
        saveCursor = SetCursor(LoadCursor(core::ptr::null_mut(), IDC_WAIT));
        windowUpdateIsLocked = (*this_).__base0.LockWindowUpdate((TRUE as i32));
        if !(*this_).fCurrentShellView.is_null() {
            SendMessage((*this_).fCurrentShellViewWindow, WM_SETREDRAW, 0, 0);
        }

        // set site
        hResult = IUnknown_SetSite(newShellView.Get() as *mut IUnknown, (core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast());

        // update folder and view
        saveCurrentShellFolder.assign((*this_).fCurrentShellFolder.Get());
        saveCurrentShellView.assign((*this_).fCurrentShellView.Get());
        (*this_).fCurrentShellFolder.assign(newShellFolder);
        (*this_).fCurrentShellView.assign(newShellView.Get());

        // get boundary
        if previousView != core::ptr::null_mut() {
            GetWindowRect(previousView, core::ptr::addr_of_mut!(shellViewWindowBounds));
        } else {
            ZeroMemory!(core::ptr::addr_of_mut!(shellViewWindowBounds) as *mut core::ffi::c_void, core::mem::size_of::<RECT>());
        }
        MapWindowPoints(core::ptr::null_mut(), (*this_).__base0.m_hWnd, (core::ptr::addr_of_mut!(shellViewWindowBounds) as *mut POINT).cast(), 2);

        // update current pidl
        ILFree((*this_).fCurrentDirectoryPIDL);
        (*this_).fCurrentDirectoryPIDL = pidlAbsoluteClone.Detach();
        /* CORE-19697: CAddressEditBox::OnWinEvent(CBN_SELCHANGE) causes CAddressEditBox to
         * call BrowseObject(pidlLastParsed). As part of our browsing we call FireNavigateComplete
         * and this in turn causes CAddressEditBox::Invoke to ILFree(pidlLastParsed)!
         * We then call SHBindToParent on absolutePIDL (which is really (the now invalid) pidlLastParsed) and we
         * end up accessing invalid memory! We therefore set absolutePIDL to be our cloned PIDL here.
         */
        absolutePIDL = (*this_).fCurrentDirectoryPIDL;

        // create view window
        let mut vid: SHELLVIEWID = core::mem::zeroed();
        let mut cvw2: SV2CVW2_PARAMS = SV2CVW2_PARAMS {
            cbSize: core::mem::size_of::<SV2CVW2_PARAMS>() as UINT,
            psvPrev: saveCurrentShellView.Get(),
            pfs: folderSettings,
            psbOwner: core::ptr::addr_of_mut!((*this_).__base2) as *mut IShellBrowser,
            prcView: core::ptr::addr_of_mut!(shellViewWindowBounds),
            pvid: core::ptr::null_mut(),
            hwndView: core::ptr::null_mut(),
        };

        let mut newShellView2: CComPtr<IShellView2> = CComPtr::new();
        if (*newShellView.Get()).QueryInterface(core::ptr::addr_of!(IID_IShellView2), newShellView2.GetAddressOf() as *mut *mut core::ffi::c_void) >= 0 {
            if (*newShellView2.Get()).GetView(core::ptr::addr_of_mut!(vid), SV2GV_DEFAULTVIEW) >= 0 {
                cvw2.pvid = core::ptr::addr_of_mut!(vid);
            }
            hResult = (*newShellView2.Get()).CreateViewWindow2(core::ptr::addr_of_mut!(cvw2));
        } else {
            hResult = (*newShellView.Get()).CreateViewWindow(cvw2.psvPrev, cvw2.pfs, core::ptr::addr_of_mut!((*this_).__base2) as *mut IShellBrowser, cvw2.prcView, core::ptr::addr_of_mut!(cvw2.hwndView));
        }
        newShellViewWindow = cvw2.hwndView;

        if FAILED_UNEXPECTEDLY!(hResult) || newShellViewWindow.is_null() {
            (*this_).fCurrentShellView.assign(saveCurrentShellView.Get());
            (*this_).fCurrentShellFolder.assign(saveCurrentShellFolder.Get());
            SendMessage((*this_).fCurrentShellViewWindow, WM_SETREDRAW, 1, 0);
            if windowUpdateIsLocked != 0 {
                (*this_).__base0.LockWindowUpdate((FALSE as i32));
            }
            SetCursor(saveCursor);
            return hResult;
        }

        // update view window
        if !saveCurrentShellView.is_null() {
            (*saveCurrentShellView.Get()).DestroyViewWindow();
        }
        (*this_).fCurrentShellViewWindow = newShellViewWindow;

        if previousView.is_null() {
            (*this_).RepositionBars();
        }

        // no use
        saveCurrentShellView.Release();
        saveCurrentShellFolder.Release();

        hResult = (*newShellView.Get()).UIActivate(if (flags & (BTP_ACTIVATE_NOFOCUS as i32)) != 0 { SVUIA_ACTIVATE_NOFOCUS } else { SVUIA_ACTIVATE_FOCUS });

        // leave updating section
        if windowUpdateIsLocked != 0 {
            (*this_).__base0.LockWindowUpdate((FALSE as i32));
        }
        SetCursor(saveCursor);

        // update history
        if (flags & (BTP_UPDATE_NEXT_HISTORY as i32)) != 0 {
            hResult = (*travelLog.Get()).AddEntry((core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(), (FALSE) as BOOL);
            hResult = (*travelLog.Get()).UpdateEntry((core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(), (FALSE) as BOOL);
        }

        // completed
        nameFlags = SHGDN_FORADDRESSBAR | SHGDN_FORPARSING;
        hResult = IEGetNameAndFlags((*this_).fCurrentDirectoryPIDL, nameFlags, core::ptr::addr_of_mut!(newTitle) as *mut u16,
            (core::mem::size_of_val(&newTitle) / core::mem::size_of::<u16>()) as UINT, core::ptr::null_mut());
        if hResult >= 0 {
            (*this_).FireNavigateComplete(core::ptr::addr_of!(newTitle) as *const u16);
        } else {
            (*this_).FireNavigateComplete(CPP_COM_WSTR_C818817A99CB.as_ptr());
        }

        (*this_).UpdateWindowTitle();

        let mut pidlChild: LPCITEMIDLIST = core::ptr::null_mut();
        let mut himlSmall: HIMAGELIST = core::ptr::null_mut();
        let mut himlLarge: HIMAGELIST = core::ptr::null_mut();

        let mut sf: CComPtr<IShellFolder> = CComPtr::new();
        hResult = SHBindToParent(absolutePIDL, core::ptr::addr_of!(IID_IShellFolder), sf.GetAddressOf() as *mut *mut core::ffi::c_void, core::ptr::addr_of_mut!(pidlChild));
        if hResult >= 0 {
            let mut indexOpen: INT = 0;
            SHMapPIDLToSystemImageListIndex(sf.Get(), pidlChild, core::ptr::addr_of_mut!(indexOpen));

            Shell_GetImageLists(core::ptr::addr_of_mut!(himlLarge), core::ptr::addr_of_mut!(himlSmall));

            let icSmall: HICON = ImageList_GetIcon(himlSmall, indexOpen, 0);
            let icLarge: HICON = ImageList_GetIcon(himlLarge, indexOpen, 0);

            /* Hack to make it possible to release the old icons */
            /* Something seems to go wrong with WM_SETICON */
            let oldSmall: HICON = (*this_).__base0.SendMessageW__0(WM_GETICON, (ICON_SMALL) as WPARAM, 0) as HICON;
            let oldLarge: HICON = (*this_).__base0.SendMessageW__0(WM_GETICON, (ICON_BIG) as WPARAM, 0) as HICON;

            (*this_).__base0.SendMessageW__0(WM_SETICON, (ICON_SMALL) as WPARAM, icSmall as LPARAM);
            (*this_).__base0.SendMessageW__0(WM_SETICON, (ICON_BIG) as WPARAM, icLarge as LPARAM);

            DestroyIcon(oldSmall);
            DestroyIcon(oldLarge);
        }

        (*this_).FireCommandStateChangeAll();
        hResult = (*this_).UpdateForwardBackState();
        hResult = (*this_).UpdateUpState();
        return S_OK;
    }
    pub unsafe fn SaveViewState(&mut self) {
        let this_: *mut Self = self;
        // TODO: Also respect EBO_NOPERSISTVIEWSTATE?
        if (gCabinetState.__base0.fSaveLocalView() != 0)
            && !(*this_).fCurrentShellView.is_null()
            && SHRestricted(REST_NOSAVESET) == 0
        {
            (*(*this_).fCurrentShellView.Get()).SaveViewState();
        }
    }
    pub unsafe fn GetMenuBand(&mut self, riid: &IID, shellMenu: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut bandSite: CComPtr<IBandSite> = CComPtr::new();
        let mut deskBand: CComPtr<IDeskBand> = CComPtr::new();
        let mut hResult: HRESULT;

        if (*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar.is_null() {
            return E_FAIL;
        }

        hResult = IUnknown_QueryService(
            (*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar.Get(),
            &IID_IBandSite, // SID_IBandSite
            &IID_IBandSite,
            bandSite.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = (*bandSite.Get()).QueryBand(
            ITBBID_MENUBAND,
            deskBand.GetAddressOf(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
        );
        return if hResult < 0 {
            hResult
        } else {
            (*deskBand.Get()).QueryInterface(riid, shellMenu)
        };
    }
    pub unsafe fn GetBaseBar(&mut self, vertical: bool, riid: &IID, theBaseBar: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut newBaseBar: CComPtr<IUnknown> = CComPtr::new();
        let mut deskBar: CComPtr<IDeskBar> = CComPtr::new();
        let mut newBaseBarSite: CComPtr<IUnknown> = CComPtr::new();
        let mut deskBarClient: CComPtr<IDeskBarClient> = CComPtr::new();
        let mut cache: *mut *mut IUnknown;
        let mut hResult: HRESULT = 0;

        if vertical {
            cache = core::ptr::addr_of_mut!((*this_).fClientBars[CShellBrowser__BIVerticalBaseBar as usize].clientBar.p);
        } else {
            cache = core::ptr::addr_of_mut!((*this_).fClientBars[CShellBrowser__BIHorizontalBaseBar as usize].clientBar.p);
        }
        if (*cache).is_null() {
            hResult = CBaseBar_CreateInstance(&IID_IUnknown, newBaseBar.GetAddressOf() as *mut *mut core::ffi::c_void, vertical as BOOL);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            hResult = CBaseBarSite_CreateInstance(&IID_IUnknown, newBaseBarSite.GetAddressOf() as *mut *mut core::ffi::c_void, (vertical) as i32);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }

            // we have to store our basebar into cache now
            *cache = newBaseBar.Get();
            (*(*cache)).AddRef();

            // tell the new base bar about the shell browser
            hResult = IUnknown_SetSite(newBaseBar.Get(), core::ptr::addr_of_mut!((*this_).__base3) as *mut IUnknown);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }

            // tell the new base bar about the new base bar site
            hResult = (*newBaseBar.Get()).QueryInterface(&IID_IDeskBar, deskBar.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            hResult = (*deskBar.Get()).SetClient(newBaseBarSite.Get());
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }

            // tell the new base bar site about the new base bar
            hResult = (*newBaseBarSite.Get()).QueryInterface(&IID_IDeskBarClient, deskBarClient.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
            hResult = (*deskBarClient.Get()).SetDeskBarSite(newBaseBar.Get());
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }

        }
        return (*(*cache)).QueryInterface(riid, theBaseBar);
    }
    pub unsafe fn IsBandLoaded(&mut self, clsidBand: CLSID, vertical: bool, pdwBandID: *mut DWORD) -> BOOL {
        let this_: *mut Self = self;
        let mut hResult: HRESULT = 0;
        let mut deskBar: CComPtr<IDeskBar> = CComPtr::new();
        let mut baseBarSite: CComPtr<IUnknown> = CComPtr::new();
        let mut bandSite: CComPtr<IBandSite> = CComPtr::new();
        let mut clsidTmp: CLSID = core::mem::zeroed::<CLSID>();
        let mut numBands: DWORD = 0;
        let mut dwBandID: DWORD = 0;
        let mut i: DWORD = 0;

        /* Get our basebarsite to be able to enumerate bands */
        hResult = (*this_).GetBaseBar(vertical, &IID_IDeskBar, deskBar.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return (FALSE) as BOOL;
        }
        hResult = (*deskBar.Get()).GetClient(baseBarSite.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return (FALSE) as BOOL;
        }
        hResult = (*baseBarSite.Get()).QueryInterface(&IID_IBandSite, bandSite.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return (FALSE) as BOOL;
        }

        numBands = ((*bandSite.Get()).EnumBands((1 as u32).wrapping_neg(), core::ptr::null_mut())) as DWORD;
        i = 0;
        while i < numBands {
            let mut bandPersist: CComPtr<IPersist> = CComPtr::new();

            hResult = (*bandSite.Get()).EnumBands(i, &mut dwBandID);
            if FAILED_UNEXPECTEDLY!(hResult) != false {
                return (FALSE) as BOOL;
            }

            hResult = (*bandSite.Get()).GetBandObject(dwBandID, &IID_IPersist, bandPersist.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hResult) != false {
                return (FALSE) as BOOL;
            }
            hResult = (*bandPersist.Get()).GetClassID(core::ptr::addr_of_mut!(clsidTmp));
            if FAILED_UNEXPECTEDLY!(hResult) != false {
                return (FALSE) as BOOL;
            }
            if IsEqualGUID!(core::ptr::addr_of!(clsidBand), core::ptr::addr_of!(clsidTmp)) != false {
                if !pdwBandID.is_null() {
                    *pdwBandID = dwBandID;
                }
                return TRUE as BOOL;
            }
            i += 1;
        }
        return FALSE as BOOL;
    }
    pub unsafe fn ShowBand(&mut self, classID: &CLSID, vertical: bool) -> HRESULT {
        let this_: *mut Self = self;
        let mut dockingWindow: CComPtr<IDockingWindow> = CComPtr::new();
        let mut baseBarSite: CComPtr<IUnknown> = CComPtr::new();
        let mut newBand: CComPtr<IUnknown> = CComPtr::new();
        let mut deskBar: CComPtr<IDeskBar> = CComPtr::new();
        let mut vaIn: VARIANT = core::mem::zeroed();
        let mut hResult: HRESULT = 0;
        let mut dwBandID: DWORD = 0;

        hResult = (*this_).GetBaseBar(vertical, &IID_IDeskBar, deskBar.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }

        hResult = (*deskBar.Get()).GetClient(baseBarSite.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }

        hResult = (*deskBar.Get()).QueryInterface(&IID_IDockingWindow, dockingWindow.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }

        if (*this_).IsBandLoaded(*classID, vertical, core::ptr::addr_of_mut!(dwBandID)) == 0 {
            // (blank)
            if IsEqualCLSID!(&CLSID_ExplorerBand as *const CLSID, classID as *const CLSID) != false {
                // (blank)
                hResult = CExplorerBand_CreateInstance(&IID_IUnknown, newBand.GetAddressOf() as *mut *mut core::ffi::c_void);
                if FAILED_UNEXPECTEDLY!(hResult) != false {
                    return hResult;
                }
            } else if IsEqualCLSID!(classID as *const CLSID, &CLSID_FileSearchBand as *const CLSID) != false {
                // (blank)
                hResult = CSearchBar_CreateInstance(&IID_IUnknown, newBand.GetAddressOf() as *mut *mut core::ffi::c_void);
                if FAILED_UNEXPECTEDLY!(hResult) != false {
                    return hResult;
                }
            } else {
                // (blank)
                hResult = CoCreateInstance(classID as *const CLSID, core::ptr::null_mut(), CLSCTX_INPROC_SERVER, &IID_IUnknown, newBand.GetAddressOf() as *mut *mut core::ffi::c_void);
                if FAILED_UNEXPECTEDLY!(hResult) != false {
                    return hResult;
                }
            }
        } else {
            let mut pBandSite: CComPtr<IBandSite> = CComPtr::new();

            hResult = (*baseBarSite.Get()).QueryInterface(&IID_IBandSite, pBandSite.GetAddressOf() as *mut *mut core::ffi::c_void);
            if !(hResult >= 0) {
                // (blank)
                return E_FAIL;
            }
            hResult = (*pBandSite.Get()).GetBandObject(dwBandID, &IID_IUnknown, newBand.GetAddressOf() as *mut *mut core::ffi::c_void);
            if !(hResult >= 0) {
                // (blank)
                return E_FAIL;
            }

            // It's hackish, but we should be able to show the wanted band until we
            // find the proper way to do this (but it seems to work to add a new band)
            // Here we'll just re-add the existing band to the site, causing it to display.
        }
        V_VT!(core::ptr::addr_of_mut!(vaIn)) = VT_UNKNOWN;
        V_UNKNOWN!(core::ptr::addr_of_mut!(vaIn)) = newBand.Get();
        hResult = IUnknown_Exec(baseBarSite.Get(), &IID_IDeskBand, 1, 1, core::ptr::addr_of_mut!(vaIn), core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }

        hResult = (*dockingWindow.Get()).ShowDW((TRUE) as BOOL);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }

        if vertical {
            (*this_).fCurrentVertBar = *classID;
            (*this_).FireCommandStateChangeAll();
        }

        return S_OK;
    }
    pub unsafe fn NavigateToParent(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut newDirectory: LPITEMIDLIST = ILClone((*this_).fCurrentDirectoryPIDL);
        if newDirectory.is_null() {
            return E_OUTOFMEMORY;
        }
        if _ILIsDesktop(newDirectory) != 0 {
            ILFree(newDirectory);
            return E_INVALIDARG;
        }
        ILRemoveLastID(newDirectory);
        let mut hResult: HRESULT = (*this_).BrowseToPIDL(newDirectory, ((BTP_UPDATE_CUR_HISTORY | BTP_UPDATE_NEXT_HISTORY) as i32));
        ILFree(newDirectory);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        return S_OK;
    }
    pub unsafe fn DoFolderOptions(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut folderOptionsSheet: CComPtr<IShellPropSheetExt> = CComPtr::new();
        let mut m_PropSheet: PROPSHEETHEADER = core::mem::zeroed();
        let mut m_psp: [HPROPSHEETPAGE; folderOptionsPageCountMax as usize] = core::mem::zeroed();
        let mut hResult: HRESULT;

        memset(
            m_psp.as_mut_ptr() as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<[HPROPSHEETPAGE; folderOptionsPageCountMax as usize]>(),
        );
        memset(
            core::ptr::addr_of_mut!(m_PropSheet) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<PROPSHEETHEADER>(),
        );

        // create sheet object
        hResult = CoCreateInstance(
            core::ptr::addr_of!(CLSID_ShellFldSetExt),
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            core::ptr::addr_of!(IID_IShellPropSheetExt),
            folderOptionsSheet.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return E_FAIL;
        }

        // must set site in order for Apply to all Folders on Advanced page to be enabled
        hResult = IUnknown_SetSite(
            folderOptionsSheet.Get() as *mut IUnknown,
            (core::ptr::addr_of_mut!((*this_).__base6) as *mut IDispatch).cast(),
        );
        m_PropSheet.__bindgen_anon_3.phpage = m_psp.as_mut_ptr();

        // add pages
        hResult = (*folderOptionsSheet.Get()).AddPages(
            Some(AddFolderOptionsPage),
            core::ptr::addr_of_mut!(m_PropSheet) as LPARAM,
        );
        if FAILED_UNEXPECTEDLY!(hResult) {
            return E_FAIL;
        }

        if !(*this_).fCurrentShellView.is_null() {
            hResult = (*(*this_).fCurrentShellView.Get()).AddPropertySheetPages(
                0,
                Some(AddFolderOptionsPage),
                core::ptr::addr_of_mut!(m_PropSheet) as LPARAM,
            );
            if FAILED_UNEXPECTEDLY!(hResult) {
                return E_FAIL;
            }
        }

        // show sheet
        let mut strFolderOptions: CStringW = CStringW::from_ptr(MAKEINTRESOURCEW!(IDS_FOLDER_OPTIONS));
        m_PropSheet.dwSize = (core::mem::size_of::<PROPSHEETHEADER>()) as _;
        m_PropSheet.dwFlags = 0;
        m_PropSheet.hwndParent = (*this_).__base0.m_hWnd;
        m_PropSheet.hInstance = _AtlBaseModule.GetResourceInstance();
        m_PropSheet.pszCaption = strFolderOptions.GetString() as *mut WCHAR;
        m_PropSheet.__bindgen_anon_2.nStartPage = 0;
        PropertySheet(core::ptr::addr_of_mut!(m_PropSheet));
        return S_OK;
    }
    pub unsafe fn ApplyBrowserDefaultFolderSettings(&mut self, pSV: *mut IShellView) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        if !pSV.is_null() {
            (*this_).m_settings.Save();
            let sbfs: &mut SBFOLDERSETTINGS = &mut (*this_).m_deffoldersettings;
            let mut defsbfs: SBFOLDERSETTINGS = SBFOLDERSETTINGS__make_0();
            if (*pSV).GetCurrentInfo(core::ptr::addr_of_mut!(sbfs.FolderSettings)) < 0 {
                defsbfs.InitializeDefaults();
                *sbfs = defsbfs;
            }
            hr = CGlobalFolderSettings::SaveBrowserSettings(sbfs);
        } else {
            (*this_).m_settings.Reset();
            hr = CGlobalFolderSettings::ResetBrowserSettings();
            if hr >= 0 {
                (*this_).m_deffoldersettings.Load();
            }
        }
        return hr;
    }
    pub unsafe extern "system" fn WindowProc(mut hWnd: HWND, mut uMsg: UINT, mut wParam: WPARAM, mut lParam: LPARAM) -> LRESULT {
        let mut pThis: *mut CShellBrowser = hWnd as *mut CShellBrowser;
        let mut msg: _ATL_MSG = _ATL_MSG__make_0((*pThis).__base0.m_hWnd, uMsg, wParam, lParam);
        let mut lResult: LRESULT = 0;
        let mut previousMessage: *const _ATL_MSG;
        let mut handled: BOOL;
        let mut saveWindowProc: WNDPROC;
        let mut hResult: HRESULT;

        hWnd = (*pThis).__base0.m_hWnd;
        previousMessage = (*pThis).__atl_win.m_pCurrentMsg;
        (*pThis).__atl_win.m_pCurrentMsg = core::ptr::addr_of!(msg);

        /* If the shell browser is initialized, let the menu band preprocess the messages */
        if !(*pThis).fCurrentDirectoryPIDL.is_null() {
            let mut menuBand: CComPtr<IMenuBand> = CComPtr::new();
            hResult = (*pThis).GetMenuBand(&IID_IMenuBand, menuBand.GetAddressOf() as *mut *mut core::ffi::c_void);
            if (hResult >= 0) && !menuBand.is_null() {
                hResult = (*menuBand.Get()).TranslateMenuMessage(core::ptr::addr_of_mut!(msg.__base0), core::ptr::addr_of_mut!(lResult));
                if hResult == S_OK {
                    return lResult;
                }
                uMsg = msg.message;
                wParam = msg.wParam;
                lParam = msg.lParam;
            }
        }

        handled = (*pThis).ProcessWindowMessage(hWnd, uMsg, wParam, lParam, core::ptr::addr_of_mut!(lResult), 0);
        ATLASSERT!((*pThis).__atl_win.m_pCurrentMsg == core::ptr::addr_of!(msg));
        if handled == (FALSE as BOOL) {
            if uMsg == WM_NCDESTROY {
                saveWindowProc = core::mem::transmute::<LONG_PTR, WNDPROC>(GetWindowLongPtrW(hWnd, GWLP_WNDPROC));
                lResult = (*pThis).DefWindowProc(uMsg, wParam, lParam);
                if saveWindowProc == core::mem::transmute::<LONG_PTR, WNDPROC>(GetWindowLongPtrW(hWnd, GWLP_WNDPROC)) {
                    SetWindowLongPtrW(hWnd, GWLP_WNDPROC, core::mem::transmute::<WNDPROC, LONG_PTR>((*pThis).__atl_win.m_pfnSuperWindowProc));
                }
                (*pThis).__atl_win.m_dwState |= WINSTATE_DESTROYED;
            } else {
                lResult = (*pThis).DefWindowProc(uMsg, wParam, lParam);
            }
        }
        (*pThis).__atl_win.m_pCurrentMsg = previousMessage;
        if previousMessage.is_null() && ((*pThis).__atl_win.m_dwState & WINSTATE_DESTROYED) != 0 {
            (*pThis).__atl_win.m_dwState &= !WINSTATE_DESTROYED;
            (*pThis).__base0.m_hWnd = core::ptr::null_mut();
            (*pThis).OnFinalMessage(hWnd);
        }
        return lResult;
    }
    pub unsafe fn RepositionBars(&mut self) {
        let this_: *mut Self = self;
        let mut clientRect: RECT = core::mem::zeroed();
        let mut statusRect: RECT = core::mem::zeroed();
        let mut x: i32;

        (*this_).__base0.GetClientRect(core::ptr::addr_of_mut!(clientRect));

        if (*this_).m_settings.fStatusBarVisible != 0 && (*this_).fStatusBar != core::ptr::null_mut() {
            GetWindowRect((*this_).fStatusBar, core::ptr::addr_of_mut!(statusRect));
            SetWindowPos(
                (*this_).fStatusBar,
                core::ptr::null_mut(),
                clientRect.left,
                clientRect.bottom - (statusRect.bottom - statusRect.top),
                clientRect.right - clientRect.left,
                statusRect.bottom - statusRect.top,
                SWP_NOOWNERZORDER | SWP_NOZORDER,
            );
            clientRect.bottom -= statusRect.bottom - statusRect.top;
        }

        x = 0;
        while x < 3 {
            let mut hwnd: HWND = (*this_).fClientBars[x as usize].hwnd;
            let borderSpace: RECT = (*this_).fClientBars[x as usize].borderSpace;
            if hwnd == core::ptr::null_mut() && !(*this_).fClientBars[x as usize].clientBar.Get().is_null() {
                IUnknown_GetWindow(
                    ((*this_).fClientBars[x as usize].clientBar).Get(),
                    core::ptr::addr_of_mut!(hwnd),
                );
                (*this_).fClientBars[x as usize].hwnd = hwnd;
            }
            if hwnd != core::ptr::null_mut() {
                let mut toolbarRect: RECT = clientRect;
                if borderSpace.top != 0 {
                    toolbarRect.bottom = toolbarRect.top + borderSpace.top;
                } else if borderSpace.bottom != 0 {
                    toolbarRect.top = toolbarRect.bottom - borderSpace.bottom;
                } else if borderSpace.left != 0 {
                    toolbarRect.right = toolbarRect.left + borderSpace.left;
                } else if borderSpace.right != 0 {
                    toolbarRect.left = toolbarRect.right - borderSpace.right;
                }

                SetWindowPos(
                    hwnd,
                    core::ptr::null_mut(),
                    toolbarRect.left,
                    toolbarRect.top,
                    toolbarRect.right - toolbarRect.left,
                    toolbarRect.bottom - toolbarRect.top,
                    SWP_NOOWNERZORDER | SWP_NOZORDER,
                );

                if borderSpace.top != 0 {
                    clientRect.top = toolbarRect.bottom;
                } else if borderSpace.bottom != 0 {
                    clientRect.bottom = toolbarRect.top;
                } else if borderSpace.left != 0 {
                    clientRect.left = toolbarRect.right;
                } else if borderSpace.right != 0 {
                    clientRect.right = toolbarRect.left;
                }
            }
            x += 1;
        }

        if (*this_).fCurrentShellViewWindow == core::ptr::null_mut() {
            return;
        }

        SetWindowPos(
            (*this_).fCurrentShellViewWindow,
            core::ptr::null_mut(),
            clientRect.left,
            clientRect.top,
            clientRect.right - clientRect.left,
            clientRect.bottom - clientRect.top,
            SWP_NOOWNERZORDER | SWP_NOZORDER,
        );
    }
    pub unsafe fn BuildExplorerBandMenu(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut hBandsMenu: HMENU;
        let mut nbFound: UINT = 0;

        hBandsMenu = SHGetMenuFromID((*this_).fCurrentMenuBar, IDM_VIEW_EXPLORERBAR);
        if hBandsMenu as usize == 0 {
            OutputDebugString(CPP_COM_WSTR_894D25A257A5.as_ptr());
            return E_FAIL;
        }
        DSA_DeleteAllItems((*this_).menuDsa);
        (*this_).BuildExplorerBandCategory(hBandsMenu, CATID_InfoBand, 4, core::ptr::null_mut());
        (*this_).BuildExplorerBandCategory(hBandsMenu, CATID_CommBand, 20, core::ptr::addr_of_mut!(nbFound));
        if nbFound == 0 {
            // Remove separator
            DeleteMenu(hBandsMenu, IDM_EXPLORERBAR_SEPARATOR, MF_BYCOMMAND);
        }
        // Remove media menu since XP does it (according to API Monitor)
        DeleteMenu(hBandsMenu, IDM_EXPLORERBAR_MEDIA, MF_BYCOMMAND);
        return S_OK;
    }
    pub unsafe fn BuildExplorerBandCategory(&mut self, hBandsMenu: HMENU, mut category: CATID, dwPos: DWORD, nbFound: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        let mut pEnumGUID: CComPtr<IEnumGUID> = CComPtr::new();
        let mut wszBandName: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut wszBandGUID: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut wRegKey: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut cBands: UINT;
        let mut dwRead: DWORD = 0;
        let mut dwDataSize: DWORD;
        let mut iter: GUID = core::mem::zeroed();
        let mut mbi: MenuBandInfo = MenuBandInfo__make_0();

        mbi.fVertical = (IsEqualGUID!(core::ptr::addr_of!(category), core::ptr::addr_of!(CATID_InfoBand))) as i32;
        cBands = 0;
        hr = SHEnumClassesOfCategories(1, core::ptr::addr_of_mut!(category), 0, core::ptr::null_mut(), pEnumGUID.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return hr;
        }
        loop {
            loop {
                (*pEnumGUID.Get()).Next(1, core::ptr::addr_of_mut!(iter), core::ptr::addr_of_mut!(dwRead));
                if dwRead != 0 {
                    // Get the band name
                    if (*this_).IsBuiltinBand(&mut iter) != 0 {
                        break;
                    }
                    if StringFromGUID2(core::ptr::addr_of!(iter), wszBandGUID.as_mut_ptr(), (MAX_PATH) as INT) == 0 {
                        break;
                    }
                    StringCchPrintfW!(wRegKey.as_mut_ptr(), MAX_PATH, CPP_COM_WSTR_804899D06140.as_ptr(), wszBandGUID.as_ptr());
                    dwDataSize = MAX_PATH;
                    SHGetValue(HKEY_CLASSES_ROOT, wRegKey.as_ptr(), core::ptr::null(), core::ptr::null_mut(), wszBandName.as_mut_ptr() as *mut core::ffi::c_void, core::ptr::addr_of_mut!(dwDataSize));

                    mbi.barGuid = iter;
                    InsertMenu(hBandsMenu, dwPos + cBands, MF_BYPOSITION, (IDM_EXPLORERBAND_BEGINCUSTOM + (DSA_GetItemCount!((*this_).menuDsa) as u32)) as UINT_PTR, wszBandName.as_ptr());
                    DSA_AppendItem!((*this_).menuDsa, core::ptr::addr_of_mut!(mbi));
                    cBands += 1;
                }
                if !(0 != 0) {
                    break;
                }
            }
            if !(dwRead > 0) {
                break;
            }
        }
        if !nbFound.is_null() {
            *nbFound = cBands;
        }
        return S_OK;
    }
    pub unsafe fn IsBuiltinBand(&mut self, bandID: &mut CLSID) -> BOOL {
        let this_: *mut Self = self;
        if IsEqualCLSID!(core::ptr::addr_of_mut!(*bandID), &CLSID_ExplorerBand as *const CLSID) != false {
            return (TRUE) as BOOL;
        }
        if IsEqualCLSID!(core::ptr::addr_of_mut!(*bandID), &CLSID_SH_SearchBand as *const CLSID) != false
            || IsEqualCLSID!(core::ptr::addr_of_mut!(*bandID), &CLSID_SearchBand as *const CLSID) != false
        {
            return (TRUE) as BOOL;
        }
        if IsEqualCLSID!(core::ptr::addr_of_mut!(*bandID), &CLSID_IE_SearchBand as *const CLSID) != false
            || IsEqualCLSID!(core::ptr::addr_of_mut!(*bandID), &CLSID_FileSearchBand as *const CLSID) != false
        {
            return (TRUE) as BOOL;
        }
        if IsEqualCLSID!(core::ptr::addr_of_mut!(*bandID), &CLSID_SH_HistBand as *const CLSID) != false {
            return (TRUE) as BOOL;
        }
        if IsEqualCLSID!(core::ptr::addr_of_mut!(*bandID), &CLSID_SH_FavBand as *const CLSID) != false {
            return (TRUE) as BOOL;
        }
        if IsEqualCLSID!(core::ptr::addr_of_mut!(*bandID), &CLSID_ChannelsBand as *const CLSID) != false {
            return (TRUE) as BOOL;
        }
        return FALSE as BOOL;
    }
    pub unsafe fn GetWindowProc__body(&mut self) -> WNDPROC {
        let this_: *mut Self = self;
        // WNDPROC names ntdll-sys's HWND__, the island another: one ABI, two Rust types.
        return Some(core::mem::transmute(CShellBrowser::WindowProc as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT));
    }
    pub unsafe fn FireEvent(&mut self, dispIdMember: DISPID, argCount: i32, arguments: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut params: DISPPARAMS = core::mem::zeroed();
        // IConnectionPointImpl<CShellBrowser, &DIID_DWebBrowserEvents2>::m_vec is the
        // MyIConnectionPointImpl<.., &DIID_DWebBrowserEvents2> base (__base14), and the
        // DWebBrowserEvents one is __base15.
        let vec: *mut CComDynamicUnkArray = core::ptr::addr_of_mut!((*this_).__base14.m_vec);
        let vec2: *mut CComDynamicUnkArray = core::ptr::addr_of_mut!((*this_).__base15.m_vec);
        let mut hResult: HRESULT;

        params.rgvarg = arguments;
        params.rgdispidNamedArgs = core::ptr::null_mut();
        params.cArgs = argCount as u32;
        params.cNamedArgs = 0;
        let mut pp: *mut *mut IUnknown = ((*vec).begin()) as *mut *mut IUnknown;
        while pp < ((*vec).end()) as *mut *mut IUnknown {
            if !(*pp).is_null() {
                let mut theDispatch: CComPtr<IDispatch> = CComPtr::new();
                hResult = (*(*pp)).QueryInterface(&IID_IDispatch, theDispatch.GetAddressOf() as *mut *mut core::ffi::c_void);
                if hResult >= 0 {
                    hResult = (*theDispatch.Get()).Invoke(dispIdMember, &GUID_NULL, 0, (DISPATCH_METHOD as u16), core::ptr::addr_of_mut!(params), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
                }
            }
            pp = pp.add(1);
        }
        pp = ((*vec2).begin()) as *mut *mut IUnknown;
        while pp < ((*vec2).end()) as *mut *mut IUnknown {
            if !(*pp).is_null() {
                let mut theDispatch: CComPtr<IDispatch> = CComPtr::new();
                hResult = (*(*pp)).QueryInterface(&IID_IDispatch, theDispatch.GetAddressOf() as *mut *mut core::ffi::c_void);
                if hResult >= 0 {
                    hResult = (*theDispatch.Get()).Invoke(dispIdMember, &GUID_NULL, 0, (DISPATCH_METHOD as u16), core::ptr::addr_of_mut!(params), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
                }
            }
            pp = pp.add(1);
        }
        return S_OK;
    }
    pub unsafe fn FireNavigateComplete(&mut self, newDirectory: *const wchar_t) -> HRESULT {
        let this_: *mut Self = self;
        // these two variants intentionally to do use CComVariant because it would double free/release
        // or does not need to dispose at all
        let mut varArg: [VARIANT; 2] = core::mem::zeroed();
        let mut varArgs: VARIANT = core::mem::zeroed();
        let mut tempString: CComBSTR = CComBSTR::from_ptr(newDirectory);

        V_VT!(core::ptr::addr_of_mut!(varArgs)) = (VT_BSTR as u16);
        V_BSTR!(core::ptr::addr_of_mut!(varArgs)) = tempString.as_ptr();

        V_VT!(core::ptr::addr_of_mut!(varArg[0])) = VT_VARIANT | VT_BYREF;
        V_VARIANTREF!(core::ptr::addr_of_mut!(varArg[0])) = core::ptr::addr_of_mut!(varArgs);
        V_VT!(core::ptr::addr_of_mut!(varArg[1])) = VT_DISPATCH;
        V_DISPATCH!(core::ptr::addr_of_mut!(varArg[1])) = core::ptr::addr_of_mut!((*this_).__base6) as *mut IDispatch;

        return (*this_).FireEvent((DISPID_NAVIGATECOMPLETE2 as i32), 2, varArg.as_mut_ptr());
    }
    pub unsafe fn FireCommandStateChange(&mut self, newState: bool, commandID: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut varArg: [VARIANT; 2 as usize] = core::mem::zeroed();

        V_VT!(core::ptr::addr_of_mut!(varArg[0 as usize])) = VT_BOOL;
        V_BOOL!(core::ptr::addr_of_mut!(varArg[0 as usize])) = if newState { VARIANT_TRUE } else { VARIANT_FALSE };
        V_VT!(core::ptr::addr_of_mut!(varArg[1 as usize])) = (VT_I4 as u16);
        V_I4!(core::ptr::addr_of_mut!(varArg[1 as usize])) = commandID;

        return (*this_).FireEvent((DISPID_COMMANDSTATECHANGE as i32), 2, varArg.as_mut_ptr());
    }
    pub unsafe fn FireCommandStateChangeAll(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_).FireCommandStateChange(false, -1);
    }
    pub unsafe fn FireEvent_VBOOL(&mut self, dispIdMember: DISPID, Param1: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut vArgs: [VARIANT; 1 as usize] = core::mem::zeroed();
        V_VT!(core::ptr::addr_of_mut!(vArgs[0 as usize])) = VT_BOOL;
        V_BOOL!(core::ptr::addr_of_mut!(vArgs[0 as usize])) = if Param1 != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
        return (*this_).FireEvent(dispIdMember, 1, vArgs.as_mut_ptr());
    }
    pub unsafe fn UpdateForwardBackState(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut travelLog: CComPtr<ITravelLog> = CComPtr::new();
        let mut unusedEntry: CComPtr<ITravelEntry> = CComPtr::new();
        let mut canGoBack: bool;
        let mut canGoForward: bool;
        let mut hResult: HRESULT;

        canGoBack = false;
        canGoForward = false;
        hResult = (*this_).GetTravelLog(travelLog.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        hResult = (*travelLog.Get()).GetTravelEntry(
            core::ptr::addr_of_mut!((*this_).__base3) as *mut IUnknown,
            TLOG_BACK,
            unusedEntry.GetAddressOf(),
        );
        if hResult >= 0 {
            canGoBack = true;
            unusedEntry.Release();
        }
        hResult = (*travelLog.Get()).GetTravelEntry(
            core::ptr::addr_of_mut!((*this_).__base3) as *mut IUnknown,
            (TLOG_FORE as i32),
            unusedEntry.GetAddressOf(),
        );
        if hResult >= 0 {
            canGoForward = true;
            unusedEntry.Release();
        }
        hResult = (*this_).FireCommandStateChange(canGoBack, 2);
        hResult = (*this_).FireCommandStateChange(canGoForward, 1);
        return S_OK;
    }
    pub unsafe fn UpdateUpState(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let canGoUp: bool = (_ILIsDesktop((*this_).fCurrentDirectoryPIDL)) == 0;
        (*this_).FireCommandStateChange(canGoUp, 3);
        return S_OK;
    }
    pub unsafe fn UpdateGotoMenu(&mut self, theMenu: HMENU) {
        let this_: *mut Self = self;
        let mut travelLog: CComPtr<ITravelLog> = CComPtr::new();
        let mut unusedEntry: CComPtr<ITravelEntry> = CComPtr::new();
        let mut position: i32;
        let mut menuItemInfo: MENUITEMINFO = core::mem::zeroed();
        let mut hResult: HRESULT = 0;

        DeleteMenuItems(theMenu, IDM_GOTO_TRAVEL_FIRST, IDM_GOTO_TRAVEL_LAST);

        position = GetMenuItemCount(theMenu);
        hResult = (*this_).GetTravelLog(travelLog.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return;
        }

        hResult = (*travelLog.Get()).GetTravelEntry(
            (core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(),
            TLOG_BACK,
            unusedEntry.GetAddressOf(),
        );

        if hResult >= 0 {
            SHEnableMenuItem(theMenu, IDM_GOTO_BACK, (TRUE) as BOOL);
            unusedEntry.Release();
        } else {
            SHEnableMenuItem(theMenu, IDM_GOTO_BACK, (FALSE) as BOOL);
        }

        hResult = (*travelLog.Get()).GetTravelEntry(
            (core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(),
            (TLOG_FORE as i32),
            unusedEntry.GetAddressOf(),
        );

        if hResult >= 0 {
            SHEnableMenuItem(theMenu, IDM_GOTO_FORWARD, (TRUE) as BOOL);
            unusedEntry.Release();
        } else {
            SHEnableMenuItem(theMenu, IDM_GOTO_FORWARD, (FALSE) as BOOL);
        }

        SHEnableMenuItem(
            theMenu,
            IDM_GOTO_UPONELEVEL,
            (_ILIsDesktop((*this_).fCurrentDirectoryPIDL) == 0) as i32,
        );

        hResult = (*travelLog.Get()).InsertMenuEntries(
            (core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(),
            theMenu,
            position,
            (IDM_GOTO_TRAVEL_FIRSTTARGET as i32),
            (IDM_GOTO_TRAVEL_LASTTARGET as i32),
            TLMENUF_BACKANDFORTH | TLMENUF_CHECKCURRENT,
        );
        if hResult >= 0 {
            menuItemInfo.cbSize = core::mem::size_of::<MENUITEMINFO>() as _;
            menuItemInfo.fMask = MIIM_TYPE | MIIM_ID;
            menuItemInfo.fType = MF_SEPARATOR;
            menuItemInfo.wID = IDM_GOTO_TRAVEL_SEP;
            InsertMenuItem(theMenu, (position) as UINT, (TRUE) as BOOL, &mut menuItemInfo);
        }
    }
    pub unsafe fn UpdateViewMenu(&mut self, theMenu: HMENU) {
        let this_: *mut Self = self;
        let mut travelLog: CComPtr<ITravelLog> = CComPtr::new();
        let mut gotoMenu: HMENU = core::ptr::null_mut();
        let mut commandList: [OLECMD; 5 as usize] = core::mem::zeroed();
        let mut toolbarMenuBar: HMENU = core::ptr::null_mut();
        let mut toolbarMenu: HMENU = core::ptr::null_mut();
        let mut menuItemInfo: MENUITEMINFO = core::mem::zeroed();
        let mut hResult: HRESULT = 0;

        gotoMenu = SHGetMenuFromID(theMenu, FCIDM_MENU_EXPLORE);
        if gotoMenu != core::ptr::null_mut() {
            (*this_).UpdateGotoMenu(gotoMenu);
        }

        commandList[0].cmdID = ITID_TOOLBARBANDSHOWN;
        commandList[1].cmdID = ITID_ADDRESSBANDSHOWN;
        commandList[2].cmdID = ITID_LINKSBANDSHOWN;
        commandList[3].cmdID = ITID_TOOLBARLOCKED;
        commandList[4].cmdID = ITID_CUSTOMIZEENABLED;

        hResult = IUnknown_QueryStatus(
            ((*this_).fClientBars[(CShellBrowser__BIInternetToolbar) as usize].clientBar).Get(),
            core::ptr::addr_of!(CGID_PrivCITCommands),
            5,
            commandList.as_mut_ptr(),
            core::ptr::null_mut(),
        );
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            DeleteMenu(theMenu, IDM_VIEW_TOOLBARS, MF_BYCOMMAND);
        } else {
            menuItemInfo.cbSize = core::mem::size_of::<MENUITEMINFO>() as UINT;
            menuItemInfo.fMask = MIIM_SUBMENU;
            GetMenuItemInfo(
                theMenu,
                IDM_VIEW_TOOLBARS,
                (FALSE) as BOOL,
                core::ptr::addr_of_mut!(menuItemInfo),
            );
            DestroyMenu((menuItemInfo.hSubMenu).cast());

            toolbarMenuBar = LoadMenu(
                _AtlBaseModule.GetResourceInstance(),
                MAKEINTRESOURCE!(IDM_CABINET_CONTEXTMENU),
            );
            toolbarMenu = GetSubMenu(toolbarMenuBar, 0);
            RemoveMenu(toolbarMenuBar, 0, MF_BYPOSITION);
            DestroyMenu(toolbarMenuBar);

            // TODO: Implement
            SHEnableMenuItem(
                toolbarMenu,
                IDM_TOOLBARS_STANDARDBUTTONS,
                (commandList[0].cmdf & OLECMDF_ENABLED) as BOOL,
            );
            SHEnableMenuItem(
                toolbarMenu,
                IDM_TOOLBARS_ADDRESSBAR,
                (commandList[1].cmdf & OLECMDF_ENABLED) as BOOL,
            );
            SHEnableMenuItem(
                toolbarMenu,
                IDM_TOOLBARS_LINKSBAR,
                (commandList[2].cmdf & OLECMDF_ENABLED) as BOOL,
            );
            SHEnableMenuItem(
                toolbarMenu,
                IDM_TOOLBARS_CUSTOMIZE,
                (commandList[4].cmdf & OLECMDF_ENABLED) as BOOL,
            );

            SHCheckMenuItem(
                toolbarMenu,
                IDM_TOOLBARS_STANDARDBUTTONS,
                (commandList[0].cmdf & OLECMDF_LATCHED) as BOOL,
            );
            SHCheckMenuItem(
                toolbarMenu,
                IDM_TOOLBARS_ADDRESSBAR,
                (commandList[1].cmdf & OLECMDF_LATCHED) as BOOL,
            );
            SHCheckMenuItem(
                toolbarMenu,
                IDM_TOOLBARS_LINKSBAR,
                (commandList[2].cmdf & OLECMDF_LATCHED) as BOOL,
            );
            SHCheckMenuItem(
                toolbarMenu,
                IDM_TOOLBARS_LOCKTOOLBARS,
                (commandList[3].cmdf & OLECMDF_LATCHED) as BOOL,
            );
            if (commandList[4].cmdf & OLECMDF_ENABLED) == 0 {
                DeleteMenu(toolbarMenu, IDM_TOOLBARS_CUSTOMIZE, MF_BYCOMMAND);
            }
            DeleteMenu(toolbarMenu, IDM_TOOLBARS_TEXTLABELS, MF_BYCOMMAND);
            DeleteMenu(toolbarMenu, IDM_TOOLBARS_GOBUTTON, MF_BYCOMMAND);

            menuItemInfo.cbSize = core::mem::size_of::<MENUITEMINFO>() as UINT;
            menuItemInfo.fMask = MIIM_SUBMENU;
            menuItemInfo.hSubMenu = (toolbarMenu).cast();
            SetMenuItemInfo(
                theMenu,
                IDM_VIEW_TOOLBARS,
                (FALSE) as BOOL,
                core::ptr::addr_of_mut!(menuItemInfo),
            );
        }
        SHCheckMenuItem(
            theMenu,
            IDM_VIEW_STATUSBAR,
            if (((*this_).m_settings.fStatusBarVisible) != 0) { (TRUE as i32) } else { (FALSE as i32) },
        );

        // Check the menu items for Explorer bar
        let bSearchBand: BOOL = (IsEqualCLSID!(
            core::ptr::addr_of!(CLSID_SH_SearchBand),
            core::ptr::addr_of!((*this_).fCurrentVertBar),
        ) != false
            || IsEqualCLSID!(
                core::ptr::addr_of!(CLSID_SearchBand),
                core::ptr::addr_of!((*this_).fCurrentVertBar),
            ) != false
            || IsEqualCLSID!(
                core::ptr::addr_of!(CLSID_IE_SearchBand),
                core::ptr::addr_of!((*this_).fCurrentVertBar),
            ) != false
            || IsEqualCLSID!(
                core::ptr::addr_of!(CLSID_FileSearchBand),
                core::ptr::addr_of!((*this_).fCurrentVertBar),
            ) != false) as BOOL;
        let bHistory: BOOL = (IsEqualCLSID!(
            core::ptr::addr_of!(CLSID_SH_HistBand),
            core::ptr::addr_of!((*this_).fCurrentVertBar),
        )) as i32;
        let bFavorites: BOOL = (IsEqualCLSID!(
            core::ptr::addr_of!(CLSID_SH_FavBand),
            core::ptr::addr_of!((*this_).fCurrentVertBar),
        )) as i32;
        let bFolders: BOOL = (IsEqualCLSID!(
            core::ptr::addr_of!(CLSID_ExplorerBand),
            core::ptr::addr_of!((*this_).fCurrentVertBar),
        )) as i32;
        SHCheckMenuItem(theMenu, IDM_EXPLORERBAR_SEARCH, bSearchBand);
        SHCheckMenuItem(theMenu, IDM_EXPLORERBAR_HISTORY, bHistory);
        SHCheckMenuItem(theMenu, IDM_EXPLORERBAR_FAVORITES, bFavorites);
        SHCheckMenuItem(theMenu, IDM_EXPLORERBAR_FOLDERS, bFolders);
    }
    pub unsafe fn IsInternetToolbarBandShown(&mut self, ITId: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut cmd: OLECMD = core::mem::zeroed();
        cmd.cmdID = ITId;
        let hr: HRESULT = IUnknown_QueryStatus(
            ((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar).Get(),
            core::ptr::addr_of!(CGID_PrivCITCommands),
            1,
            core::ptr::addr_of_mut!(cmd),
            core::ptr::null_mut(),
        );
        return if hr >= 0 {
            if (cmd.cmdf & OLECMDF_LATCHED) != 0 {
                S_OK
            } else {
                S_FALSE
            }
        } else {
            hr
        };
    }
    pub unsafe fn RefreshCabinetState(&mut self) {
        let this_: *mut Self = self;
        gCabinetState.Load();
        (*this_).UpdateWindowTitle();
    }
    pub unsafe fn UpdateWindowTitle(&mut self) {
        let this_: *mut Self = self;
        let mut title: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
        let mut flags: SHGDNF = SHGDN_FORADDRESSBAR;

        if gCabinetState.__base0.fFullPathTitle() != 0 {
            flags |= SHGDN_FORPARSING;
        }

        if (IEGetNameAndFlags((*this_).fCurrentDirectoryPIDL, flags, title.as_mut_ptr(), _countof!(title) as UINT, core::ptr::null_mut())) >= 0 {
            (*this_).__base0.SetWindowTextW(title.as_ptr());
        }
    }
    pub unsafe fn SaveITBarLayout(&mut self) {
        let this_: *mut Self = self;
        const CShellBrowser__BIInternetToolbar: usize = 0;
        if (gCabinetState.__base0.fSaveLocalView() == 0)
            || (((*this_).m_BrowserSvcFlags & (BSF_THEATERMODE | BSF_UISETBYAUTOMATION)) != 0)
        {
            return;
        }

        let mut pPSI: CComPtr<IPersistStreamInit> = CComPtr::new();
        let mut pITBarStream: CComPtr<IStream> = CComPtr::new();
        if (*this_).fClientBars[CShellBrowser__BIInternetToolbar].clientBar.is_null() {
            return;
        }
        let mut hr: HRESULT = (*(*this_).fClientBars[CShellBrowser__BIInternetToolbar].clientBar.Get())
            .QueryInterface(
                &IID_IPersistStreamInit,
                pPSI.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
        if hr < 0 {
            return;
        }
        hr = CInternetToolbar::GetStream(
            ITBARSTREAM_EXPLORER,
            STGM_WRITE,
            pITBarStream.GetAddressOf(),
        );
        if hr < 0 {
            return;
        }
        (*pPSI.Get()).Save(pITBarStream.Get(), (TRUE as i32));
    }
    pub unsafe fn GetTopLevelBrowserWindow(&mut self) -> HWND {
        let this_: *mut Self = self;
        return (*this_).__base0.m_hWnd;
    }
    pub unsafe fn GetBorderDW(&mut self, punkObj: *mut IUnknown, prcBorder: LPRECT) -> HRESULT {
        let this_: *mut Self = self;
        static EXCLUDE_ITEMS: [INT; 6] = [1, 1, 1, (IDC_STATUSBAR as i32), 0, 0];

        let mut availableBounds: RECT = core::mem::zeroed::<RECT>();

        GetEffectiveClientRect((*this_).__base0.m_hWnd, core::ptr::addr_of_mut!(availableBounds), EXCLUDE_ITEMS.as_ptr());
        let mut x: INT = 0;
        while x < 3 {
            if !(*this_).fClientBars[x as usize].clientBar.is_null() && !IUnknownIsEqual((*this_).fClientBars[x as usize].clientBar.as_ptr(), punkObj) {
                availableBounds.top += (*this_).fClientBars[x as usize].borderSpace.top;
                availableBounds.left += (*this_).fClientBars[x as usize].borderSpace.left;
                availableBounds.bottom -= (*this_).fClientBars[x as usize].borderSpace.bottom;
                availableBounds.right -= (*this_).fClientBars[x as usize].borderSpace.right;
            }
            x += 1;
        }
        *prcBorder = availableBounds;
        return S_OK;
    }
    pub unsafe fn RequestBorderSpaceDW(&mut self, punkObj: *mut IUnknown,
        pbw: LPCBORDERWIDTHS,
    ) -> HRESULT {
        let this_: *mut Self = self;
        S_OK
    }
    pub unsafe fn SetBorderSpaceDW(&mut self, punkObj: *mut IUnknown, pbw: LPCBORDERWIDTHS) -> HRESULT {
        let this_: *mut Self = self;
        let mut x: INT = 0;
        while x < 3 {
            if IUnknownIsEqual(((*this_).fClientBars[x as usize].clientBar).Get(), punkObj) {
                (*this_).fClientBars[x as usize].borderSpace = *pbw;
                // if this bar changed size, it cascades and forces all subsequent bars to resize
                (*this_).RepositionBars();
                return S_OK;
            }
            x += 1;
        }
        return E_INVALIDARG;
    }
    pub unsafe fn QueryStatus(&mut self, pguidCmdGroup: *const GUID, mut cCmds: ULONG, mut prgCmds: *mut OLECMD, pCmdText: *mut OLECMDTEXT) -> HRESULT {
        let this_: *mut Self = self;
        let mut commandTarget: CComPtr<IOleCommandTarget> = CComPtr::new();
        let mut hResult: HRESULT;

        if prgCmds.is_null() {
            return E_INVALIDARG;
        }
        if pguidCmdGroup.is_null() {
            if !(*this_).fCurrentShellView.is_null() {
                hResult = (*(*this_).fCurrentShellView.Get()).QueryInterface(core::ptr::addr_of!(IID_IOleCommandTarget), commandTarget.GetAddressOf() as *mut *mut core::ffi::c_void);
                if (hResult >= 0) && !commandTarget.is_null() {
                    return (*commandTarget.Get()).QueryStatus(core::ptr::null(), 1, prgCmds, pCmdText);
                }
            }
            while cCmds != 0 {
                (*prgCmds).cmdf = 0;
                prgCmds = prgCmds.add(1);
                cCmds -= 1;
            }
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_Explorer)) {
            while cCmds != 0 {
                match (*prgCmds).cmdID {
                    0x1c => {
                        // search
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED | OLECMDF_ENABLED;
                        if IsEqualCLSID!(core::ptr::addr_of!(CLSID_SH_SearchBand), core::ptr::addr_of!((*this_).fCurrentVertBar)) ||
                            IsEqualCLSID!(core::ptr::addr_of!(CLSID_SearchBand), core::ptr::addr_of!((*this_).fCurrentVertBar)) ||
                            IsEqualCLSID!(core::ptr::addr_of!(CLSID_IE_SearchBand), core::ptr::addr_of!((*this_).fCurrentVertBar)) ||
                            IsEqualCLSID!(core::ptr::addr_of!(CLSID_FileSearchBand), core::ptr::addr_of!((*this_).fCurrentVertBar))
                        {
                            (*prgCmds).cmdf |= OLECMDF_LATCHED;
                        }
                    }
                    0x1d => {
                        // history
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED | OLECMDF_ENABLED;
                        if IsEqualCLSID!(core::ptr::addr_of!(CLSID_SH_HistBand), core::ptr::addr_of!((*this_).fCurrentVertBar)) {
                            (*prgCmds).cmdf |= OLECMDF_LATCHED;
                        }
                    }
                    0x1e => {
                        // favorites
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED | OLECMDF_ENABLED;
                        if IsEqualCLSID!(core::ptr::addr_of!(CLSID_SH_FavBand), core::ptr::addr_of!((*this_).fCurrentVertBar)) {
                            (*prgCmds).cmdf |= OLECMDF_LATCHED;
                        }
                    }
                    SBCMDID_EXPLORERBARFOLDERS => {
                        // folders
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED | OLECMDF_ENABLED;
                        if IsEqualCLSID!(core::ptr::addr_of!(CLSID_ExplorerBand), core::ptr::addr_of!((*this_).fCurrentVertBar)) {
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
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_ShellBrowser)) {
            while cCmds != 0 {
                match (*prgCmds).cmdID {
                    IDM_GOTO_UPONELEVEL => {
                        (*prgCmds).cmdf = OLECMDF_SUPPORTED;
                        if _ILIsDesktop((*this_).fCurrentDirectoryPIDL) == 0 {
                            (*prgCmds).cmdf |= OLECMDF_ENABLED;
                        }
                    }
                    _ => {}
                }
                prgCmds = prgCmds.add(1);
                cCmds -= 1;
            }
        }
        return S_OK;
    }
    pub unsafe fn Exec(&mut self, pguidCmdGroup: *const GUID, nCmdID: DWORD, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        if pguidCmdGroup.is_null() {
            return E_NOTIMPL;
        }
        if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_Explorer)) {
            match nCmdID {
                0x1c | 0x1d | 0x1e | SBCMDID_EXPLORERBARFOLDERS => {
                    let mut pclsid: *const GUID;
                    if nCmdID == 0x1c {
                        pclsid = core::ptr::addr_of!(CLSID_FileSearchBand);
                    } else if nCmdID == 0x1d {
                        pclsid = core::ptr::addr_of!(CLSID_SH_HistBand);
                    } else if nCmdID == 0x1e {
                        pclsid = core::ptr::addr_of!(CLSID_SH_FavBand);
                    } else {
                        pclsid = core::ptr::addr_of!(CLSID_ExplorerBand);
                    }

                    if IsEqualCLSID!(pclsid, core::ptr::addr_of_mut!((*this_).fCurrentVertBar)) {
                        IUnknown_ShowDW((*this_).fClientBars[CShellBrowser__BIVerticalBaseBar as usize].clientBar.Get(), (FALSE) as BOOL);
                        memset(core::ptr::addr_of_mut!((*this_).fCurrentVertBar) as *mut core::ffi::c_void, 0, core::mem::size_of::<GUID>());
                        (*this_).FireCommandStateChangeAll();
                    } else {
                        (*this_).ShowBand(&*pclsid, true);
                    }
                    return S_OK;
                }
                0x22 => {
                    // Sent when a band closes
                    if V_VT!(pvaIn) != VT_UNKNOWN {
                        return E_INVALIDARG;
                    }

                    if IUnknownIsEqual(V_UNKNOWN!(pvaIn), (*this_).fClientBars[CShellBrowser__BIVerticalBaseBar as usize].clientBar.Get()) != false {
                        memset(core::ptr::addr_of_mut!((*this_).fCurrentVertBar) as *mut core::ffi::c_void, 0, core::mem::size_of::<GUID>());
                        (*this_).FireCommandStateChangeAll();
                    }
                    return S_OK;
                }
                0x27 => {
                    if nCmdexecopt == 1 {
                        // pvaIn is a VT_UNKNOWN with a band that is being hidden
                    } else {
                        // update zones part of the status bar
                    }
                    return S_OK;
                }
                0x35 => {
                    // don't do this, and the internet toolbar doesn't create a menu band
                    V_VT!(pvaOut) = VT_INT_PTR;
                    V_INTREF!(pvaOut) = LoadMenu(_AtlBaseModule.GetResourceInstance(), MAKEINTRESOURCE!(IDM_CABINET_MAINMENU)) as *mut INT;
                    return S_OK;
                }
                0x38 => {
                    // indicate if this cabinet was opened as a browser
                    return S_FALSE;
                }
                _ => {
                    return E_NOTIMPL;
                }
            }
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_InternetButtons)) {
            match nCmdID {
                0x23 => {
                    // placeholder
                    return S_OK;
                }
                _ => {}
            }
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_Theater)) {
            match nCmdID {
                6 => {
                    // what is theater mode and why do we receive this?
                    return E_NOTIMPL;
                }
                _ => {}
            }
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_MenuBand)) {
            match nCmdID {
                14 => {
                    // initialize favorites menu
                    return S_OK;
                }
                _ => {}
            }
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_ShellDocView)) {
            match nCmdID {
                0x12 => {
                    // refresh on toolbar clicked
                    return S_OK;
                }
                0x26 => {
                    // called for unknown bands ?
                    return S_OK;
                }
                0x4d => {
                    // tell the view if it should hide the task pane or not
                    return if (*this_).fClientBars[CShellBrowser__BIVerticalBaseBar as usize].clientBar.is_null() { S_FALSE } else { S_OK };
                }
                _ => {}
            }
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_ShellBrowser)) {
            match nCmdID {
                40994 => {
                    return (*this_).NavigateToParent();
                }
                IDM_NOTIFYITBARDIRTY => {
                    (*this_).SaveITBarLayout();
                }
                _ => {}
            }
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_IExplorerToolbar)) {
            match nCmdID {
                0x7063 => {
                    return (*this_).DoFolderOptions();
                }
                _ => {}
            }
        } else if IsEqualIID!(pguidCmdGroup, core::ptr::addr_of!(CGID_DefView)) {
            match nCmdID {
                DVCMDID_RESET_DEFAULTFOLDER_SETTINGS => {
                    (*this_).ApplyBrowserDefaultFolderSettings(core::ptr::null_mut());
                    IUnknown_Exec((*this_).fCurrentShellView.Get() as *mut IUnknown, core::ptr::addr_of!(CGID_DefView), nCmdID, OLECMDEXECOPT_DODEFAULT, core::ptr::null_mut(), core::ptr::null_mut());
                }
                _ => {}
            }
        } else {
            return E_NOTIMPL;
        }
        return E_NOTIMPL;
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
    pub unsafe fn InsertMenusSB(&mut self, hmenuShared: HMENU, lpMenuWidths: LPOLEMENUGROUPWIDTHS) -> HRESULT {
        let this_: *mut Self = self;
        let mainMenu: HMENU = LoadMenu(_AtlBaseModule.GetResourceInstance(), MAKEINTRESOURCE!(IDM_CABINET_MAINMENU));

        Shell_MergeMenus(hmenuShared, mainMenu, 0, 0, FCIDM_BROWSERLAST, MM_SUBMENUSHAVEIDS);

        let itemCount3: i32 = GetMenuItemCount(hmenuShared);
        let _ = itemCount3; // Unused()

        DestroyMenu(mainMenu);

        (*lpMenuWidths).width[0 as usize] = 2;
        (*lpMenuWidths).width[2 as usize] = 3;
        (*lpMenuWidths).width[4 as usize] = 1;
        return S_OK;
    }
    pub unsafe fn SetMenuSB(&mut self, mut hmenuShared: HMENU, holemenuRes: HOLEMENU, hwndActiveObject: HWND) -> HRESULT {
        let this_: *mut Self = self;
        let mut shellMenu: CComPtr<IShellMenu> = CComPtr::new();
        let mut hResult: HRESULT;

        if !hmenuShared.is_null() && IsMenu(hmenuShared) == (FALSE as i32) {
            return E_FAIL;
        }
        hResult = (*this_).GetMenuBand(&IID_IShellMenu, shellMenu.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        if hmenuShared.is_null() {
            hmenuShared = LoadMenu(_AtlBaseModule.GetResourceInstance(), MAKEINTRESOURCE!(IDM_CABINET_MAINMENU));
        }
        // FIXME: Figure out the proper way to do this.
        let mut hMenuFavs: HMENU = GetSubMenu(hmenuShared, 3);
        if !hMenuFavs.is_null() {
            DeleteMenu(hMenuFavs, IDM_FAVORITES_EMPTY, MF_BYCOMMAND);
        }

        hResult = (*shellMenu.Get()).SetMenu(hmenuShared, (*this_).__base0.m_hWnd, SMSET_DONTOWN);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        (*this_).fCurrentMenuBar = hmenuShared;
        (*this_).BuildExplorerBandMenu();
        return S_OK;
    }
    pub unsafe fn RemoveMenusSB(&mut self, hmenuShared: HMENU) -> HRESULT {
        let this_: *mut Self = self;
        if hmenuShared == (*this_).fCurrentMenuBar {
            //DestroyMenu(fCurrentMenuBar);
            (*this_).SetMenuSB(core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
        }
        return S_OK;
    }
    pub unsafe fn SetStatusTextSB(&mut self, pszStatusText: LPCOLESTR) -> HRESULT {
        let this_: *mut Self = self;
        //
        if !pszStatusText.is_null() {
            SetWindowText((*this_).fStatusBar, pszStatusText);
        } else {

        }
        return S_OK;
    }
    pub unsafe fn EnableModelessSB(&mut self, fEnable: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn TranslateAcceleratorSB(&mut self, pmsg: *mut MSG, wID: WORD) -> HRESULT {
        let this_: *mut Self = self;
        if (TranslateAcceleratorW((*this_).__base0.m_hWnd, (*this_).m_hAccel, pmsg)) == 0 {
            return S_FALSE;
        }
        return S_OK;
    }
    pub unsafe fn BrowseObject(&mut self, mut pidl: LPCITEMIDLIST, mut wFlags: UINT) -> HRESULT {
        let this_: *mut Self = self;
        wFlags = (*this_).ApplyNewBrowserFlag(wFlags);
        // FIXME: Should not automatically show the Explorer band
        if (wFlags & SBSP_EXPLOREMODE) != 0 && !((wFlags & SBSP_NEWBROWSER) != 0) {
            (*this_).ShowBand(&CLSID_ExplorerBand, true);
        }

        let mut pidlResolved: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        if (wFlags & (SBSP_RELATIVE | SBSP_PARENT)) != 0 {
            let hr: HRESULT = (*this_).CreateRelativeBrowsePIDL(pidl, wFlags, pidlResolved.GetAddressOf());
            if hr < 0 {
                return hr;
            }
            pidl = pidlResolved.Get() as LPCITEMIDLIST;
        }

        if (wFlags & SBSP_NEWBROWSER) != 0 {
            return (*this_).OpenNewBrowserWindow(pidl, wFlags);
        }

        let sw: UINT = wFlags & (SBSP_ABSOLUTE | SBSP_RELATIVE | SBSP_PARENT | SBSP_NAVIGATEBACK | SBSP_NAVIGATEFORWARD);
        if sw == SBSP_PARENT {
            return (*this_).NavigateToParent();
        } else if sw == SBSP_NAVIGATEBACK {
            return (*this_).GoBack();
        } else if sw == SBSP_NAVIGATEFORWARD {
            return (*this_).GoForward();
        }

        // TODO: SBSP_WRITENOHISTORY? SBSP_CREATENOHISTORY?
        let mut flags: i32 = (BTP_UPDATE_NEXT_HISTORY as i32);
        if !(*this_).fTravelLog.is_null() {
            flags |= (BTP_UPDATE_CUR_HISTORY as i32);
        }
        if (wFlags & SBSP_ACTIVATE_NOFOCUS) != 0 {
            flags |= (BTP_ACTIVATE_NOFOCUS as i32);
        }
        (*this_).BrowseToPIDL(pidl, flags)
    }
    pub unsafe fn GetViewStateStream(&mut self, grfMode: DWORD,
        ppStrm: *mut *mut IStream,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetControlWindow(&mut self, id: UINT, lphwnd: *mut HWND) -> HRESULT {
        let this_: *mut Self = self;
        if lphwnd.is_null() {
            return E_POINTER;
        }
        *lphwnd = core::ptr::null_mut();
        if id == FCW_TOOLBAR {
            *lphwnd = (*this_).fToolbarProxy.__base0.m_hWnd;
            return S_OK;
        }
        if id == FCW_STATUS {
            *lphwnd = (*this_).fStatusBar;
            return S_OK;
        }
        if id == FCW_TREE {
            let mut shown: BOOL = core::mem::zeroed();
            if ((*this_).IsControlWindowShown(id, core::ptr::addr_of_mut!(shown)) >= 0) && shown != 0 {
                return IUnknown_GetWindow(
                    (*this_).fClientBars[CShellBrowser__BIVerticalBaseBar as usize].clientBar.p,
                    lphwnd,
                );
            }
            return S_FALSE;
        }
        if id == FCW_PROGRESS {
            // is this a progress dialog?
            return S_OK;
        }
        return S_OK;
    }
    pub unsafe fn SendControlMsg(&mut self, id: UINT, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, pret: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        let mut result: LPARAM;

        if !pret.is_null() {
            *pret = 0;
        }
        match id {
            FCW_TOOLBAR => {
                result = (*this_).fToolbarProxy.__base0.SendMessageW__0(uMsg, wParam, lParam);
                if !pret.is_null() {
                    *pret = result;
                }
            }
            FCW_STATUS => {
                result = CWindow::SendMessageW__1((*this_).fStatusBar, uMsg, wParam, lParam);
                if !pret.is_null() {
                    *pret = result;
                }
            }
            _ => {}
        }
        return S_OK;
    }
    pub unsafe fn QueryActiveShellView(&mut self, ppshv: *mut *mut IShellView) -> HRESULT {
        let this_: *mut Self = self;
        if ppshv.is_null() {
            return E_POINTER;
        }
        *ppshv = (*this_).fCurrentShellView.Get();
        if !(*this_).fCurrentShellView.is_null() {
            (*(*this_).fCurrentShellView.Get()).AddRef();
            return S_OK;
        }
        return E_FAIL;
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
    pub unsafe fn QueryService(&mut self, guidService: &GUID, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        // view does a query for SID_STopLevelBrowser, IID_IShellBrowserService
        // the returned interface has a method GetPropertyBag on it
        if IsEqualIID!(guidService, &SID_STopLevelBrowser) != false {
            return (*this_).QueryInterface(riid, ppvObject);
        }
        if IsEqualIID!(guidService, &SID_SShellBrowser) != false {
            return (*this_).QueryInterface(riid, ppvObject);
        }
        if IsEqualIID!(guidService, &SID_ITargetFrame2) != false {
            return (*this_).QueryInterface(riid, ppvObject);
        }
        if IsEqualIID!(guidService, &SID_IWebBrowserApp) != false {        // without this, the internet toolbar won't reflect notifications
            return (*this_).QueryInterface(riid, ppvObject);
        }
        if IsEqualIID!(guidService, &SID_SProxyBrowser) != false {
            return (*this_).QueryInterface(riid, ppvObject);
        }
        if IsEqualIID!(guidService, &SID_IExplorerToolbar) != false && !(*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar.is_null() {
            return (*(*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar.as_ptr()).QueryInterface(riid, ppvObject);
        }
        if IsEqualIID!(riid, &IID_IShellBrowser) != false {
            return (*this_).QueryInterface(riid, ppvObject);
        }
        return E_NOINTERFACE;
    }
    pub unsafe fn GetPropertyBag(&mut self, mut flags: i32, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvObject.is_null() {
            return E_POINTER;
        }

        *ppvObject = core::ptr::null_mut();

        let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
        let mut hr: HRESULT = (*this_).GetPidl(core::ptr::addr_of_mut!(pidl));
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return E_FAIL;
        }

        // FIXME: pidl for Internet etc.

        if _ILIsNetworkPlace(pidl) != 0 {
            flags |= (SHGVSPB_ROAM as i32);
        }

        hr = SHGetViewStatePropertyBag(pidl, CPP_COM_WSTR_C2C6793CDF80.as_ptr(), (flags) as DWORD, riid, ppvObject);

        ILFree(pidl);
        return hr;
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
        return E_NOTIMPL;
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
    pub unsafe fn GetTravelLog(&mut self, pptl: *mut *mut ITravelLog) -> HRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;

        // called by toolbar when displaying tooltips
        if pptl.is_null() {
            return E_FAIL;
        }

        *pptl = core::ptr::null_mut();
        if (*this_).fTravelLog.is_null() {
            hResult = CTravelLog_CreateInstance(
                &IID_ITravelLog,
                (*this_).fTravelLog.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if FAILED_UNEXPECTEDLY!(hResult) {
                return hResult;
            }
        }
        *pptl = (*this_).fTravelLog.Get();
        (*(*this_).fTravelLog.Get()).AddRef();
        return S_OK;
    }
    pub unsafe fn ShowControlWindow(&mut self, id: UINT, fShow: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut shown: BOOL = Default::default();
        if (*this_).IsControlWindowShown(id, core::ptr::addr_of_mut!(shown)) < 0 {
            return E_NOTIMPL;
        } else if (shown == 0) == (fShow == 0) { // Negated for true boolean comparison
            return S_OK;
        } else {
            match id {
                FCW_STATUS => {
                    (*this_).OnToggleStatusBarVisible(0, 0, core::ptr::null_mut(), &mut shown);
                    return S_OK;
                }
                FCW_TREE => {
                    return (*this_).Exec(core::ptr::addr_of!(CGID_Explorer), SBCMDID_EXPLORERBARFOLDERS, 0, core::ptr::null_mut(), core::ptr::null_mut());
                }
                FCW_MENU => {
                    return IUnknown_Exec(
                        ((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar).Get(),
                        core::ptr::addr_of!(CGID_PrivCITCommands), ITID_MENUBANDSHOWN, 0, core::ptr::null_mut(), core::ptr::null_mut());
                }
                FCW_ADDRESSBAR => {
                    return IUnknown_Exec(
                        ((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar).Get(),
                        core::ptr::addr_of!(CGID_PrivCITCommands), ITID_ADDRESSBANDSHOWN, 0, core::ptr::null_mut(), core::ptr::null_mut());
                }
                _ => {}
            }
        }
        return E_NOTIMPL;
    }
    pub unsafe fn IsControlWindowShown(&mut self, id: UINT, pfShown: *mut BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = S_OK;
        let mut shown: BOOL = (FALSE) as BOOL;
        if id == FCW_STATUS {
            shown = (*this_).m_settings.fStatusBarVisible;
        } else if id == FCW_TREE {
            let mut cmd: OLECMD = core::mem::zeroed();
            cmd.cmdID = SBCMDID_EXPLORERBARFOLDERS;
            hr = (*this_).QueryStatus(core::ptr::addr_of!(CGID_Explorer), 1, &mut cmd, core::ptr::null_mut());
            shown = (cmd.cmdf & OLECMDF_LATCHED) as BOOL;
        } else if id == FCW_MENU {
            hr = (*this_).IsInternetToolbarBandShown(ITID_MENUBANDSHOWN);
            shown = (hr == S_OK) as BOOL;
        } else if id == FCW_ADDRESSBAR {
            hr = (*this_).IsInternetToolbarBandShown(ITID_ADDRESSBANDSHOWN);
            shown = (hr == S_OK) as BOOL;
        } else {
            hr = E_NOTIMPL;
        }
        if !pfShown.is_null() {
            *pfShown = shown;
            return hr;
        }
        return if hr >= 0 {
            if shown != 0 { S_OK } else { S_FALSE }
        } else {
            hr
        };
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
    pub unsafe fn NavigateToPidl(&mut self, pidl: LPCITEMIDLIST, grfHLNF: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        return (*this_)._NavigateToPidl(pidl, grfHLNF, 0);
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
    pub unsafe fn SetFlags(&mut self, dwFlags: DWORD, dwFlagMask: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_BrowserSvcFlags = ((*this_).m_BrowserSvcFlags & !dwFlagMask) | (dwFlags & dwFlagMask);
        return S_OK;
    }
    pub unsafe fn GetFlags(&mut self, pdwFlags: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        *pdwFlags = (*this_).m_BrowserSvcFlags;
        return S_OK;
    }
    pub unsafe fn CanNavigateNow(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetPidl(&mut self, ppidl: *mut LPITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        // called by explorer bar to get current pidl
        if !ppidl.is_null() {
            SHILClone((*this_).fCurrentDirectoryPIDL, ppidl)
        } else {
            E_POINTER
        }
    }
    pub unsafe fn SetReferrer(&mut self, pidl: LPCITEMIDLIST,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetBrowserIndex(&mut self) -> DWORD {
        let this_: *mut Self = self;
        return (0 as DWORD).wrapping_sub(1 as DWORD);
    }
    pub unsafe fn GetBrowserByIndex(&mut self, dwID: DWORD,
        ppunk: *mut *mut IUnknown,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetHistoryObject(&mut self, ppole: *mut *mut IOleObject, pstm: *mut *mut IStream, ppbc: *mut *mut IBindCtx) -> HRESULT {
        let this_: *mut Self = self;
        if ppole.is_null() || pstm.is_null() || ppbc.is_null() {
            return E_INVALIDARG;
        }
        *ppole = (*this_).fHistoryObject;
        if !(*this_).fHistoryObject.is_null() {
            (*(*this_).fHistoryObject).AddRef();
        }
        *pstm = (*this_).fHistoryStream;
        if !(*this_).fHistoryStream.is_null() {
            (*(*this_).fHistoryStream).AddRef();
        }
        *ppbc = (*this_).fHistoryBindContext;
        if !(*this_).fHistoryBindContext.is_null() {
            (*(*this_).fHistoryBindContext).AddRef();
        }
        (*this_).fHistoryObject = core::ptr::null_mut();
        (*this_).fHistoryStream = core::ptr::null_mut();
        (*this_).fHistoryBindContext = core::ptr::null_mut();
        if (*ppole).is_null() {
            return E_FAIL;
        }
        return S_OK;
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
        (E_NOTIMPL) as _
    }
    pub unsafe fn SetAsDefFolderSettings(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = E_FAIL;
        if !(*this_).fCurrentShellView.is_null() {
            hr = (*this_).ApplyBrowserDefaultFolderSettings((*this_).fCurrentShellView.Get());
            IUnknown_Exec(
                (*this_).fCurrentShellView.Get() as *mut IUnknown,
                core::ptr::addr_of!(CGID_DefView),
                DVCMDID_SET_DEFAULTFOLDER_SETTINGS,
                OLECMDEXECOPT_DODEFAULT,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
        }
        return hr;
    }
    pub unsafe fn GetViewRect(&mut self, prc: *mut RECT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnSize__0(&mut self, wParam: WPARAM,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnCreate__0(&mut self, pcs: *mut tagCREATESTRUCTW) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_hAccel = LoadAcceleratorsW((GetModuleHandle(CPP_COM_WSTR_270E4598E104.as_ptr())).cast(), MAKEINTRESOURCEW!(256));
        return S_OK;
    }
    pub unsafe fn OnCommand(&mut self, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        return (*this_).__base0.SendMessageW__0(WM_COMMAND, wParam, lParam);
    }
    pub unsafe fn OnDestroy__0(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnNotify(&mut self, pnm: *mut tagNMHDR,
    ) -> LRESULT {
        let this_: *mut Self = self;
        0
    }
    pub unsafe fn OnSetFocus__0(&mut self) -> HRESULT {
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
        (*this_).SetFlags(BSF_TOPBROWSER, BSF_TOPBROWSER);
        return S_OK;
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
    pub unsafe fn _NavigateToPidl(&mut self, pidl: LPCITEMIDLIST, grfHLNF: DWORD, dwFlags: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let navflags: UINT = HLNF_NAVIGATINGBACK | HLNF_NAVIGATINGFORWARD;
        if (grfHLNF & navflags) != 0 && grfHLNF != !0 {
            let mut SbspFlags: UINT = if (grfHLNF & HLNF_NAVIGATINGBACK) != 0 { SBSP_NAVIGATEBACK } else { SBSP_NAVIGATEFORWARD };
            if (grfHLNF & SHHLNF_WRITENOHISTORY) != 0 {
                SbspFlags |= SBSP_WRITENOHISTORY;
            }
            if (grfHLNF & SHHLNF_NOAUTOSELECT) != 0 {
                SbspFlags |= SBSP_NOAUTOSELECT;
            }
            return (*this_).BrowseObject(pidl, SbspFlags);
        }
        return E_NOTIMPL;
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
        0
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
        0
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
        0
    }
    pub unsafe fn _SetFocus(&mut self, ptbi: LPTOOLBARITEM,
        hwnd: HWND,
        lpMsg: LPMSG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn v_MayTranslateAccelerator(&mut self, pmsg: *mut MSG) -> HRESULT {
        let this_: *mut Self = self;
        let mut i: i32 = 0;
        while i < 3 {
            if IUnknown_TranslateAcceleratorIO(((*this_).fClientBars[i as usize].clientBar).Get(), pmsg) == S_OK {
                return S_OK;
            }
            i += 1;
        }

        if (*this_).fCurrentShellView.is_null() {
            return S_FALSE;
        }

        (*(*this_).fCurrentShellView.Get()).TranslateAcceleratorW(pmsg)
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
    pub unsafe fn GoBack(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut travelLog: CComPtr<ITravelLog> = CComPtr::new();
        let mut unusedEntry: CComPtr<ITravelEntry> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = (*this_).GetTravelLog(travelLog.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }

        hResult = (*travelLog.Get()).GetTravelEntry(
            (core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(),
            TLOG_BACK,
            unusedEntry.GetAddressOf(),
        );
        if hResult >= 0 {
            unusedEntry.Release();
            return (*travelLog.Get()).Travel(
                (core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(),
                TLOG_BACK,
            );
        }

        hResult
    }
    pub unsafe fn GoForward(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut travelLog: CComPtr<ITravelLog> = CComPtr::new();
        let mut unusedEntry: CComPtr<ITravelEntry> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = (*this_).GetTravelLog(travelLog.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }

        hResult = (*travelLog.Get()).GetTravelEntry(
            (core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(),
            (TLOG_FORE as i32),
            unusedEntry.GetAddressOf(),
        );
        if (hResult >= 0) {
            unusedEntry.Release();
            return (*travelLog.Get()).Travel(
                (core::ptr::addr_of_mut!((*this_).__base3) as *mut IDropTarget).cast(),
                (TLOG_FORE as i32),
            );
        }

        return hResult;
    }
    pub unsafe fn GoHome(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GoSearch(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Navigate(&mut self, URL: BSTR, Flags: *mut VARIANT, TargetFrameName: *mut VARIANT, PostData: *mut VARIANT, Headers: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        let mut hResult: HRESULT;
        let mut pDesktop: CComPtr<IShellFolder> = CComPtr::new();

        hResult = SHGetDesktopFolder(pDesktop.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        hResult = (*pDesktop.Get()).ParseDisplayName(
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            URL,
            core::ptr::null_mut(),
            pidl.put(),
            core::ptr::null_mut(),
        );
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        return (*this_).BrowseObject(pidl.Get(), 1);
    }
    pub unsafe fn Refresh(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut level: VARIANT = core::mem::zeroed();
        V_VT!(&mut level as *mut VARIANT) = (VT_I4 as u16);
        V_I4!(&mut level as *mut VARIANT) = 4;
        return (*this_).Refresh2(&mut level as *mut VARIANT);
    }
    pub unsafe fn Refresh2(&mut self, Level: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut oleCommandTarget: CComPtr<IOleCommandTarget> = CComPtr::new();
        let mut hResult: HRESULT;

        hResult = (*(*this_).fCurrentShellView.Get()).QueryInterface(&IID_IOleCommandTarget, oleCommandTarget.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        return (*oleCommandTarget.Get()).Exec(core::ptr::null(), 22, 1, Level, core::ptr::null_mut());
    }
    pub unsafe fn Stop(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Application(&mut self, ppDisp: *mut *mut IDispatch,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Parent(&mut self, ppDisp: *mut *mut IDispatch,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Container(&mut self, ppDisp: *mut *mut IDispatch,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Document(&mut self, ppDisp: *mut *mut IDispatch,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_TopLevelContainer(&mut self, pBool: *mut VARIANT_BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Type(&mut self, Type: *mut BSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Left(&mut self, pl: *mut i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn put_Left(&mut self, Left: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Top(&mut self, pl: *mut i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn put_Top(&mut self, Top: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Width(&mut self, pl: *mut i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn put_Width(&mut self, Width: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Height(&mut self, pl: *mut i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn put_Height(&mut self, Height: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_LocationName(&mut self, LocationName: *mut BSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_LocationURL(&mut self, LocationURL: *mut BSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Busy(&mut self, pBool: *mut VARIANT_BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Quit(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        PostMessageW((*this_).GetTopLevelBrowserWindow(), WM_CLOSE, 0, 0);
        return S_OK;
    }
    pub unsafe fn ClientToWindow(&mut self, pcx: *mut i32,
        pcy: *mut i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn PutProperty(&mut self, Property: BSTR,
        vtValue: VARIANT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetProperty(&mut self, Property: BSTR,
        pvtValue: *mut VARIANT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Name(&mut self, Name: *mut BSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_HWND(&mut self, pHWND: *mut SHANDLE_PTR) -> HRESULT {
        let this_: *mut Self = self;
        *pHWND = HandleToLong!((*this_).GetTopLevelBrowserWindow()) as SHANDLE_PTR;
        return if *pHWND != 0 { S_OK } else { E_UNEXPECTED };
    }
    pub unsafe fn get_FullName(&mut self, FullName: *mut BSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Path(&mut self, Path: *mut BSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Visible(&mut self, pBool: *mut VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let hWnd: HWND = (*this_).GetTopLevelBrowserWindow();
        *pBool = if (hWnd as usize) != 0 && IsWindowVisible(hWnd) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }
    pub unsafe fn put_Visible(&mut self, Value: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let hWnd: HWND = (*this_).GetTopLevelBrowserWindow();
        if !hWnd.is_null() {
            ShowWindow(hWnd, if Value != 0 { (SW_SHOW as i32) } else { (SW_HIDE as i32) });
            if Value != 0 {
                SetForegroundWindow(hWnd);
            }
            (*this_).FireEvent_VBOOL((DISPID_ONVISIBLE) as DISPID, Value);
        }
        return S_OK;
    }
    pub unsafe fn get_StatusBar(&mut self, pBool: *mut VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        *pBool = if (*this_).IsControlWindowShown(FCW_STATUS, core::ptr::null_mut()) == S_OK { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }
    pub unsafe fn put_StatusBar(&mut self, Value: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SetFlags(BSF_UISETBYAUTOMATION, BSF_UISETBYAUTOMATION);
        let hr: HRESULT = (*this_).ShowControlWindow(FCW_STATUS, (Value != VARIANT_FALSE) as BOOL);
        (*this_).FireEvent_VBOOL((DISPID_ONSTATUSBAR) as DISPID, Value);
        return hr;
    }
    pub unsafe fn get_StatusText(&mut self, StatusText: *mut BSTR,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn put_StatusText(&mut self, StatusText: BSTR) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SendControlMsg(FCW_STATUS, SB_SETTEXTW, 0, StatusText as LPARAM, core::ptr::null_mut());
        return S_OK;
    }
    pub unsafe fn get_ToolBar(&mut self, Value: *mut i32) -> HRESULT {
        let this_: *mut Self = self;
        *Value = ((*this_).IsControlWindowShown(FCW_INTERNETBAR, core::ptr::null_mut()) == S_OK) as i32;
        if *Value == 0 && (*this_).IsControlWindowShown(FCW_TOOLBAR, core::ptr::null_mut()) == S_OK {
            *Value = (FCW_TOOLBAR as i32);
        }
        return S_OK;
    }
    pub unsafe fn put_ToolBar(&mut self, Value: i32) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SetFlags(BSF_UISETBYAUTOMATION, BSF_UISETBYAUTOMATION);
        (*this_).ShowControlWindow(FCW_INTERNETBAR, (Value != (VARIANT_FALSE) as _ && Value != (FCW_TOOLBAR as i32)) as BOOL);
        (*this_).ShowControlWindow(FCW_TOOLBAR, (Value == (FCW_TOOLBAR as i32)) as BOOL);
        (*this_).FireEvent_VBOOL((DISPID_ONTOOLBAR) as DISPID, Value as VARIANT_BOOL);
        return S_OK;
    }
    pub unsafe fn get_MenuBar(&mut self, Value: *mut VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        *Value = if (*this_).IsControlWindowShown(FCW_MENU, core::ptr::null_mut()) == S_OK { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }
    pub unsafe fn put_MenuBar(&mut self, Value: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SetFlags(BSF_UISETBYAUTOMATION, BSF_UISETBYAUTOMATION);
        let hr: HRESULT = (*this_).ShowControlWindow(FCW_MENU, (Value != VARIANT_FALSE) as BOOL);
        (*this_).FireEvent_VBOOL((DISPID_ONMENUBAR) as DISPID, Value);
        return hr;
    }
    pub unsafe fn get_FullScreen(&mut self, pbFullScreen: *mut VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        *pbFullScreen = if ((*this_).m_BrowserSvcFlags & (Self::BSF_ROS_KIOSK as DWORD)) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }
    pub unsafe fn put_FullScreen(&mut self, bFullScreen: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SetFlags(BSF_UISETBYAUTOMATION, BSF_UISETBYAUTOMATION);
        (*this_).SetFlags(if bFullScreen != 0 { (Self::BSF_ROS_KIOSK as DWORD) } else { 0 }, (Self::BSF_ROS_KIOSK as DWORD));
        (*this_).put_TheaterMode(bFullScreen);
        (*this_).FireEvent_VBOOL((DISPID_ONFULLSCREEN) as DISPID, bFullScreen);
        return S_OK;
    }
    pub unsafe fn Navigate2(&mut self, URL: *mut VARIANT, Flags: *mut VARIANT, TargetFrameName: *mut VARIANT, PostData: *mut VARIANT, Headers: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
        let mut hResult: HRESULT;
        // called from drive combo box to navigate to a directory
        // Also called by search band to display shell results folder view

        if V_VT!(URL) == (VT_BSTR as u16)
        {
            return (*this_).Navigate(V_BSTR!(URL), Flags, TargetFrameName, PostData, Headers);
        }
        if V_VT!(URL) == (VT_ARRAY | (VT_UI1 as u16))
        {
            if (*V_ARRAY!(URL)).cDims != 1 || (*V_ARRAY!(URL)).cbElements != 1
            {
                return E_INVALIDARG;
            }

            pidl = (*V_ARRAY!(URL)).pvData as LPITEMIDLIST;
        }
        hResult = (*this_).BrowseToPIDL(pidl, ((BTP_UPDATE_CUR_HISTORY | BTP_UPDATE_NEXT_HISTORY) as i32));
        if FAILED_UNEXPECTEDLY!(hResult)
        {
            return hResult;
        }
        return S_OK;
    }
    pub unsafe fn QueryStatusWB(&mut self, cmdID: OLECMDID, pcmdf: *mut OLECMDF) -> HRESULT {
        let this_: *mut Self = self;
        let mut cmd: OLECMD = OLECMD { cmdID: cmdID as ULONG, cmdf: (*pcmdf) as DWORD };
        let mut hr: HRESULT = (*this_).QueryStatus(core::ptr::null(), 1, core::ptr::addr_of_mut!(cmd), core::ptr::null_mut());
        *pcmdf = cmd.cmdf as OLECMDF;
        return hr;
    }
    pub unsafe fn ExecWB(&mut self, cmdID: OLECMDID, cmdexecopt: OLECMDEXECOPT, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut pOCT: CComPtr<IOleCommandTarget> = CComPtr::new();
        let pSV: *mut IShellView = (*this_).fCurrentShellView.Get();
        let mut hr: HRESULT = if !pSV.is_null() { (*pSV).QueryInterface(&IID_IOleCommandTarget, pOCT.GetAddressOf() as *mut *mut core::ffi::c_void) } else { E_FAIL };
        if hr >= 0 {
            hr = (*pOCT.Get()).Exec(core::ptr::null(), cmdID, cmdexecopt, pvaIn, pvaOut);
        }
        return hr;
    }
    pub unsafe fn ShowBrowserBar(&mut self, pvaClsid: *mut VARIANT, pvarShow: *mut VARIANT, pvarSize: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut classID: CLSID = core::mem::zeroed();
        let mut vertical: bool = false;

        // called to show search bar
        if V_VT!(pvaClsid) != (VT_BSTR as u16) {
            return E_INVALIDARG;
        }
        CLSIDFromString(V_BSTR!(pvaClsid), core::ptr::addr_of_mut!(classID));
        // TODO: properly compute the value of vertical
        vertical = true;
        return (*this_).ShowBand(&classID, vertical);
    }
    pub unsafe fn get_ReadyState(&mut self, plReadyState: *mut READYSTATE,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Offline(&mut self, pbOffline: *mut VARIANT_BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn put_Offline(&mut self, bOffline: VARIANT_BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_Silent(&mut self, pbSilent: *mut VARIANT_BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn put_Silent(&mut self, bSilent: VARIANT_BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn get_RegisterAsBrowser(&mut self, pbRegister: *mut VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        *pbRegister = if (*this_).m_BrowserSvcFlags & (Self::BSF_ROS_REGBROWSER as DWORD) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }
    pub unsafe fn put_RegisterAsBrowser(&mut self, bRegister: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        if bRegister == 0 {
            return E_UNEXPECTED;
        }
        (*this_).SetFlags((Self::BSF_ROS_REGBROWSER as DWORD), (Self::BSF_ROS_REGBROWSER as DWORD));
        return (*this_).RegisterWindow((TRUE as i32), (SWC_3RDPARTY) as i32);
    }
    pub unsafe fn get_RegisterAsDropTarget(&mut self, pbRegister: *mut VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        *pbRegister = if ((*this_).m_BrowserSvcFlags & BSF_REGISTERASDROPTARGET) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }
    pub unsafe fn put_RegisterAsDropTarget(&mut self, bRegister: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SetFlags(if bRegister != 0 { BSF_REGISTERASDROPTARGET } else { 0 }, BSF_REGISTERASDROPTARGET);
        return S_OK;
    }
    pub unsafe fn get_TheaterMode(&mut self, pbRegister: *mut VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        *pbRegister = if ((*this_).m_BrowserSvcFlags & BSF_THEATERMODE) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }
    pub unsafe fn put_TheaterMode(&mut self, bRegister: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut handled: BOOL = 0;
        (*this_).OnToggleFullscreen(bRegister as WORD, 0, core::ptr::null_mut(), &mut handled);
        return S_OK;
    }
    pub unsafe fn get_AddressBar(&mut self, Value: *mut VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        *Value = if (*this_).IsControlWindowShown(FCW_ADDRESSBAR, core::ptr::null_mut()) == S_OK { VARIANT_TRUE } else { VARIANT_FALSE };
        return S_OK;
    }
    pub unsafe fn put_AddressBar(&mut self, Value: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SetFlags(BSF_UISETBYAUTOMATION, BSF_UISETBYAUTOMATION);
        let hr: HRESULT = (*this_).ShowControlWindow(FCW_ADDRESSBAR, (Value != VARIANT_FALSE) as BOOL);
        (*this_).FireEvent_VBOOL((DISPID_ONADDRESSBAR) as DISPID, Value);
        return hr;
    }
    pub unsafe fn get_Resizable(&mut self, Value: *mut VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        *Value = if ((*this_).m_BrowserSvcFlags & BSF_RESIZABLE) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
        return E_NOTIMPL;
    }
    pub unsafe fn put_Resizable(&mut self, Value: VARIANT_BOOL) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).SetFlags(if Value != 0 { BSF_RESIZABLE | BSF_CANMAXIMIZE } else { 0 }, BSF_RESIZABLE | BSF_CANMAXIMIZE);
        return S_OK;
    }
    pub unsafe fn FindWindowByIndex(&mut self, dwID: DWORD,
        ppunk: *mut *mut IUnknown,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetWindowData(&mut self, pStream: *mut IStream, pWinData: LPWINDOWDATA) -> HRESULT {
        let this_: *mut Self = self;
        if pWinData.is_null() {
            return E_POINTER;
        }

        (*pWinData).dwWindowID = (1 as u32).wrapping_neg();
        (*pWinData).uiCP = 0;
        (*pWinData).pidl = ILClone((*this_).fCurrentDirectoryPIDL);
        (*pWinData).lpszUrl = core::ptr::null_mut();
        (*pWinData).lpszUrlLocation = core::ptr::null_mut();
        (*pWinData).lpszTitle = core::ptr::null_mut();
        return S_OK;
    }
    pub unsafe fn LoadHistoryPosition(&mut self, pszUrlLocation: LPWSTR,
        dwPosition: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn LoadHistory(&mut self, pStream: *mut IStream, pbc: *mut IBindCtx) -> HRESULT {
        let this_: *mut Self = self;
        let mut viewPersistHistory: CComPtr<IPersistHistory> = CComPtr::new();
        let mut viewHistoryObject: CComPtr<IOleObject> = CComPtr::new();
        let mut oldState: persistState = core::mem::zeroed();
        let mut numRead: ULONG = 0;
        let mut pidl: LPITEMIDLIST;
        let mut hResult: HRESULT;

        hResult = (*pStream).Read(
            core::ptr::addr_of_mut!(oldState) as *mut core::ffi::c_void,
            core::mem::size_of::<persistState>() as ULONG,
            core::ptr::addr_of_mut!(numRead),
        );
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        if numRead != core::mem::size_of::<persistState>() as ULONG || (oldState.dwSize) as u32 != core::mem::size_of::<persistState>() as ULONG {
            return E_FAIL;
        }
        if oldState.browseType != 2 {
            return E_FAIL;
        }
        pidl = CoTaskMemAlloc((oldState.pidlSize) as SIZE_T) as LPITEMIDLIST;
        if pidl.is_null() {
            return E_OUTOFMEMORY;
        }
        hResult = (*pStream).Read(
            pidl as *mut core::ffi::c_void,
            oldState.pidlSize,
            core::ptr::addr_of_mut!(numRead),
        );
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            ILFree(pidl);
            return hResult;
        }
        if numRead != oldState.pidlSize {
            ILFree(pidl);
            return E_FAIL;
        }
        hResult = CoCreateInstance(
            core::ptr::addr_of_mut!(oldState.persistClass),
            core::ptr::null_mut(),
            CLSCTX_LOCAL_SERVER | CLSCTX_INPROC_SERVER,
            &IID_IOleObject,
            viewHistoryObject.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        (*this_).fHistoryObject = viewHistoryObject.Get();
        (*this_).fHistoryStream = pStream;
        (*this_).fHistoryBindContext = pbc;
        hResult = (*this_).BrowseToPIDL(pidl, (BTP_DONT_UPDATE_HISTORY as i32));
        (*this_).fHistoryObject = core::ptr::null_mut();
        (*this_).fHistoryStream = core::ptr::null_mut();
        (*this_).fHistoryBindContext = core::ptr::null_mut();
        ILFree(pidl);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return hResult;
        }
        return S_OK;
    }
    pub unsafe fn SaveHistory(&mut self, pStream: *mut IStream) -> HRESULT {
        let this_: *mut Self = self;
        let mut viewPersistHistory: CComPtr<IPersistHistory> = CComPtr::new();
        let mut newState: persistState = core::mem::zeroed();
        let mut hResult: HRESULT = 0;

        hResult = (*(*this_).fCurrentShellView.Get()).GetItemObject(
            SVGIO_BACKGROUND, &IID_IPersistHistory, viewPersistHistory.GetAddressOf() as *mut *mut core::ffi::c_void);
        memset(core::ptr::addr_of_mut!(newState) as *mut core::ffi::c_void, 0, core::mem::size_of::<persistState>());
        newState.dwSize = core::mem::size_of::<persistState>() as _;
        newState.browseType = 2;
        newState.browserIndex = ((*this_).GetBrowserIndex()) as i32;
        if !viewPersistHistory.is_null()
        {
            hResult = (*viewPersistHistory.Get()).GetClassID(core::ptr::addr_of_mut!(newState.persistClass));
            if FAILED_UNEXPECTEDLY!(hResult)
            {
                return hResult;
            }
        }
        newState.pidlSize = ILGetSize((*this_).fCurrentDirectoryPIDL) as _;
        hResult = (*pStream).Write(core::ptr::addr_of_mut!(newState) as *const core::ffi::c_void, core::mem::size_of::<persistState>() as _, core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hResult)
        {
            return hResult;
        }
        hResult = (*pStream).Write((*this_).fCurrentDirectoryPIDL as *const core::ffi::c_void, newState.pidlSize, core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hResult)
        {
            return hResult;
        }
        if !viewPersistHistory.is_null()
        {
            hResult = (*viewPersistHistory.Get()).SaveHistory(pStream);
            if FAILED_UNEXPECTEDLY!(hResult)
            {
                return hResult;
            }
        }
        return S_OK;
    }
    pub unsafe fn SetPositionCookie(&mut self, dwPositioncookie: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetPositionCookie(&mut self, pdwPositioncookie: *mut DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnCreate__1(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let _ = (uMsg, wParam, bHandled);
        (*this_).OnCreate__0(lParam as _);
        return 0;
    }
    pub unsafe fn OnDestroy__1(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = 0;
        if ((*this_).m_BrowserSvcFlags & (BSF_THEATERMODE | (Self::BSF_ROS_KIOSK as DWORD))) != 0
        {
            if ((*this_).m_NonFullscreenState & (Self::FSF_MBAR as BYTE)) != 0
            {
                (*this_).put_MenuBar(VARIANT_TRUE);
            }
            if ((*this_).m_NonFullscreenState & (Self::FSF_SBAR as BYTE)) != 0
            {
                (*this_).put_StatusBar(VARIANT_TRUE);
            }
        }
        (*this_).SaveViewState();

        /* The current thread is about to go down so render any IDataObject that may be left in the clipboard */
        OleFlushClipboard();

        // TODO: rip down everything
        {
            (*this_).m_Destroyed = true; // Ignore browse requests from Explorer band TreeView during destruction
            (*(*this_).fCurrentShellView.Get()).UIActivate(SVUIA_DEACTIVATE);
            (*this_).fToolbarProxy.Destroy();
            (*(*this_).fCurrentShellView.Get()).DestroyViewWindow();

            let mut i: i32 = 0;
            while i < 3
            {
                'body: {
                    let mut pdw: CComPtr<IDockingWindow> = CComPtr::new();
                    let mut bar: CComPtr<IDeskBar> = CComPtr::new();
                    let mut pBarSite: CComPtr<IUnknown> = CComPtr::new();

                    if (*this_).fClientBars[i as usize].clientBar.is_null()
                    {
                        break 'body;
                    }

                    hr = (*(*this_).fClientBars[i as usize].clientBar.Get()).QueryInterface(&IID_IDockingWindow, pdw.GetAddressOf() as *mut *mut core::ffi::c_void);
                    if FAILED_UNEXPECTEDLY!(hr) != false
                    {
                        break 'body;
                    }

                    /* We should destroy our basebarsite too */
                    hr = (*pdw.Get()).QueryInterface(&IID_IDeskBar, bar.GetAddressOf() as *mut *mut core::ffi::c_void);
                    if (hr >= 0)
                    {
                        hr = (*bar.Get()).GetClient(pBarSite.GetAddressOf());
                        if (hr >= 0) && !pBarSite.is_null()
                        {
                            let mut pClient: CComPtr<IDeskBarClient> = CComPtr::new();
                            hr = (*pBarSite.Get()).QueryInterface(&IID_IDeskBarClient, pClient.GetAddressOf() as *mut *mut core::ffi::c_void);
                            if (hr >= 0)
                            {
                                (*pClient.Get()).SetDeskBarSite(core::ptr::null_mut());
                            }
                        }
                    }
                    (*pdw.Get()).CloseDW(0);

                    pBarSite.assign(core::ptr::null_mut());
                    pdw.assign(core::ptr::null_mut());
                    bar.assign(core::ptr::null_mut());
                    ReleaseCComPtrExpectZero(core::ptr::addr_of_mut!((*this_).fClientBars[i as usize].clientBar));
                }
                i += 1;
            }
            ReleaseCComPtrExpectZero(core::ptr::addr_of_mut!((*this_).fCurrentShellView));
            ReleaseCComPtrExpectZero(core::ptr::addr_of_mut!((*this_).fTravelLog));

            (*this_).fCurrentShellFolder.Release();
            ILFree((*this_).fCurrentDirectoryPIDL);
            (*this_).fCurrentDirectoryPIDL = core::ptr::null_mut();
            DestroyWindow((*this_).fStatusBar);
            DestroyMenu((*this_).fCurrentMenuBar);
        }
        PostQuitMessage(0);
        return 0;
    }
    pub unsafe fn OnSize__1(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut dockingWindow: CComPtr<IDockingWindow> = CComPtr::new();
        let mut availableBounds: RECT = core::mem::zeroed();
        static excludeItems: [INT; 6] = [1, 1, 1, (IDC_STATUSBAR as i32), 0, 0];
        let mut hResult: HRESULT;

        if wParam != (SIZE_MINIMIZED as WPARAM) {
            GetEffectiveClientRect((*this_).__base0.m_hWnd, core::ptr::addr_of_mut!(availableBounds), excludeItems.as_ptr());
            let mut x: INT = 0;
            while x < 3 {
                if !(*this_).fClientBars[x as usize].clientBar.is_null() {
                    hResult = (*(*this_).fClientBars[x as usize].clientBar.Get()).QueryInterface(
                        &IID_IDockingWindow, dockingWindow.GetAddressOf() as *mut *mut core::ffi::c_void);
                    if (hResult >= 0) && !dockingWindow.is_null() {
                        hResult = (*dockingWindow.Get()).ResizeBorderDW(
                            core::ptr::addr_of_mut!(availableBounds),
                            (core::ptr::addr_of_mut!((*this_).__base3)).cast(),
                            (TRUE as i32));
                        break;
                    }
                }
                x += 1;
            }
            (*this_).RepositionBars();
        }
        return 1;
    }
    pub unsafe fn OnInitMenuPopup(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let theMenu: HMENU;
        let mut menuIndex: LPARAM = lParam;

        theMenu = wParam as HMENU;

        if theMenu == SHGetMenuFromID((*this_).fCurrentMenuBar, FCIDM_MENU_FILE)
        {
            menuIndex = 0;
        }
        else if theMenu == SHGetMenuFromID((*this_).fCurrentMenuBar, FCIDM_MENU_EDIT)
        {
            menuIndex = 1;
        }
        else if theMenu == SHGetMenuFromID((*this_).fCurrentMenuBar, FCIDM_MENU_VIEW)
        {
            (*this_).UpdateViewMenu(theMenu);
            menuIndex = 2;
        }
        else if theMenu == SHGetMenuFromID((*this_).fCurrentMenuBar, FCIDM_MENU_FAVORITES)
        {
            menuIndex = 3;
        }
        else if theMenu == SHGetMenuFromID((*this_).fCurrentMenuBar, FCIDM_MENU_TOOLS)
        {
            // FIXME: Remove once implemented
            SHEnableMenuItem(theMenu, IDM_TOOLS_MAPNETWORKDRIVE, (FALSE) as BOOL);
            SHEnableMenuItem(theMenu, IDM_TOOLS_SYNCHRONIZE, (FALSE) as BOOL);
            menuIndex = 4;
        }
        else if theMenu == SHGetMenuFromID((*this_).fCurrentMenuBar, FCIDM_MENU_HELP)
        {
            menuIndex = 5;
        }

        let ret: LRESULT = (*this_).RelayMsgToShellView(uMsg, wParam, menuIndex, bHandled);

        return ret;
    }
    pub unsafe fn OnSetFocus__1(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        SetFocus((*this_).fCurrentShellViewWindow);
        return 0;
    }
    pub unsafe fn RelayMsgToShellView(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if (*this_).fCurrentShellViewWindow != core::ptr::null_mut() {
            return CWindow::SendMessageW__1((*this_).fCurrentShellViewWindow, uMsg, wParam, lParam);
        }
        return 0;
    }
    pub unsafe fn OnSettingChange(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).RefreshCabinetState();
        SHPropagateMessage((*this_).__base0.m_hWnd, uMsg, wParam, lParam, (TRUE) as BOOL);
        return 0;
    }
    pub unsafe fn OnSysColorChange(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        SHPropagateMessage((*this_).__base0.m_hWnd, uMsg, wParam, lParam, (TRUE) as BOOL);
        return 0;
    }
    pub unsafe fn OnDisplayChange(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).__base0.PostMessageW((BWM_ONDISPLAYCHANGEDELAYED as u32), wParam, lParam);
        return 0;
    }
    pub unsafe fn OnDisplayChangeDelayed(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if ((*this_).m_BrowserSvcFlags & (BSF_THEATERMODE | (Self::BSF_ROS_KIOSK as DWORD))) != 0 { // Resize fullscreen on resolution change (CORE-20072)
            let hWnd: HWND = (*this_).GetTopLevelBrowserWindow();
            let mut mi: MONITORINFO = core::mem::zeroed();
            GetWindowMonitorInfo(hWnd, &mut mi);
            let x: i32 = mi.rcMonitor.left;
            let w: i32 = mi.rcMonitor.right - x;
            let y: i32 = mi.rcMonitor.top;
            let h: i32 = mi.rcMonitor.bottom - y;
            SetWindowPos(hWnd, HWND_TOPMOST, x, y, w, h, SWP_NOZORDER | SWP_NOCOPYBITS);
        }
        return 0;
    }
    pub unsafe fn OnClose(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        return (*this_).__base0.SendMessageW__0(WM_CLOSE, 0, 0);
    }
    pub unsafe fn OnFolderOptions(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        C_ASSERT!(FCIDM_SHBROWSER_OPTIONS == IDM_TOOLS_FOLDEROPTIONS && FCIDM_SHBROWSER_OPTIONS == 0xA123);
        let hResult: HRESULT = (*this_).DoFolderOptions();
        if (hResult) < 0 {
            TRACE!("DoFolderOptions failed with hResult=%08lx\n", hResult);
        }
        return 0;
    }
    pub unsafe fn OnMapNetworkDrive(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let _ = (this_, wNotifyCode, wID, hWndCtl, bHandled);
        return 0;
    }
    pub unsafe fn OnDisconnectNetworkDrive(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        WNetDisconnectDialog((*this_).__base0.m_hWnd, RESOURCETYPE_DISK);
        return 0;
    }
    pub unsafe fn OnAboutReactOS(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        ShellAbout((*this_).__base0.m_hWnd, CPP_COM_WSTR_33FB62474A78.as_ptr(), core::ptr::null_mut(), core::ptr::null_mut());
        return 0;
    }
    pub unsafe fn OnGoBack(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT = (*this_).GoBack();
        if hResult < 0 {
            TRACE!("GoBack failed with hResult=%08lx\n", hResult);
        }
        return 0;
    }
    pub unsafe fn OnGoForward(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let hResult: HRESULT = (*this_).GoForward();
        if hResult < 0 {
            TRACE!("GoForward failed with hResult=%08lx\n", hResult);
        }
        return 0;
    }
    pub unsafe fn OnGoUpLevel(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT = (*this_).NavigateToParent();
        if ((hResult) < 0) {
            TRACE!("NavigateToParent failed with hResult=%08lx\n", hResult);
        }
        return 0;
    }
    pub unsafe fn OnBackspace(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;
        if LOBYTE!(GetVersion()) < 6 {
            hResult = (*this_).NavigateToParent();
        } else if {
            hResult = (*this_).GoBack();
            hResult
        } < 0 {
            hResult = (*this_).GoForward();
        }

        if ((hResult) < 0) < false {
            TRACE!("Backspace navigation failed with hResult=%08lx\n", hResult);
        }
        return 0;
    }
    pub unsafe fn OnGoHome(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let hResult: HRESULT = (*this_).GoHome();
        if hResult < 0 {
            TRACE!("GoHome failed with hResult=%08lx\n", hResult);
        }
        return 0;
    }
    pub unsafe fn OnAddToFavorites(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut pParent: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlLast: LPCITEMIDLIST = core::ptr::null();
        let mut hr: HRESULT = SHBindToParent((*this_).fCurrentDirectoryPIDL, &IID_IShellFolder, pParent.GetAddressOf() as *mut *mut core::ffi::c_void, core::ptr::addr_of_mut!(pidlLast));
        if !FAILED_UNEXPECTEDLY!(hr) {
            AddItemToFavorites((*this_).__base0.m_hWnd, pParent.Get(), pidlLast);
        }
        return 0;
    }
    pub unsafe fn OnOrganizeFavorites(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut psfDesktop: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlFavs: LPITEMIDLIST = core::ptr::null_mut();
        let mut hr: HRESULT = GetFavsLocation((*this_).__base0.m_hWnd, core::ptr::addr_of_mut!(pidlFavs));
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }

        hr = SHGetDesktopFolder(psfDesktop.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) {
            ILFree(pidlFavs);
            return 0;
        }

        hr = SHInvokeDefaultCommand((*this_).__base0.m_hWnd, psfDesktop.Get(), pidlFavs);
        ILFree(pidlFavs);
        if FAILED_UNEXPECTEDLY!(hr) {
            return 0;
        }

        return 0;
    }
    pub unsafe fn OnToggleFullscreen(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let OrgUiSetAuto: UINT = (*this_).m_BrowserSvcFlags & BSF_UISETBYAUTOMATION;
        let fCurrentlyFullscreen: BOOL = ((*this_).m_BrowserSvcFlags & BSF_THEATERMODE) as BOOL;
        let fEnter: BOOL = if wID != 0 { (fCurrentlyFullscreen == 0) as BOOL } else { wNotifyCode as BOOL };
        let hWnd: HWND = (*this_).GetTopLevelBrowserWindow();
        if fEnter != 0 {
            let mut varb: VARIANT_BOOL = 0;
            (*this_).m_NonFullscreenState = if ((*this_).m_BrowserSvcFlags & BSF_RESIZABLE) != 0 { (Self::FSF_RESIZE as BYTE) } else { 0 };
            (*this_).m_NonFullscreenState |= if (((*this_).get_MenuBar(core::ptr::addr_of_mut!(varb)) < 0) || varb != 0) { (Self::FSF_MBAR as BYTE) } else { 0 };
            (*this_).m_NonFullscreenState |= if ((*this_).get_StatusBar(core::ptr::addr_of_mut!(varb)) < 0) || varb != 0 { (Self::FSF_SBAR as BYTE) } else { 0 };
            (*this_).m_NonFullscreenState |= if (SHSetWindowBits(hWnd, GWL_STYLE, 0, 0) & (WS_MAXIMIZE as i32)) != 0 { (Self::FSF_MAXIMIZED as BYTE) } else { 0 };
            (*this_).SetFlags(BSF_THEATERMODE, BSF_THEATERMODE);
            (*this_).put_MenuBar(VARIANT_FALSE);
            (*this_).put_StatusBar(VARIANT_FALSE);
            SHSetWindowBits(hWnd, GWL_STYLE, WS_CAPTION | WS_BORDER | WS_DLGFRAME | WS_THICKFRAME, 0);
            SHSetWindowBits(hWnd, GWL_EXSTYLE, WS_EX_WINDOWEDGE, 0);
            ShowWindow(hWnd, (SW_SHOWMAXIMIZED as i32));
            let mut mi: MONITORINFO = core::mem::zeroed();
            GetWindowMonitorInfo(hWnd, core::ptr::addr_of_mut!(mi));
            let x: i32 = mi.rcMonitor.left;
            let w: i32 = mi.rcMonitor.right - x;
            let y: i32 = mi.rcMonitor.top;
            let h: i32 = mi.rcMonitor.bottom - y;
            SetWindowPos(hWnd, HWND_TOPMOST, x, y, w, h, SWP_FRAMECHANGED);
        } else {
            (*this_).SetFlags(0, BSF_THEATERMODE);
            (*this_).put_MenuBar(if ((*this_).m_NonFullscreenState & (Self::FSF_MBAR as BYTE)) != 0 { VARIANT_TRUE } else { VARIANT_FALSE });
            (*this_).put_StatusBar(if ((*this_).m_NonFullscreenState & (Self::FSF_SBAR as BYTE)) != 0 { VARIANT_TRUE } else { VARIANT_FALSE });
            SHSetWindowBits(hWnd, GWL_EXSTYLE, WS_EX_WINDOWEDGE, WS_EX_WINDOWEDGE);
            let styles: UINT = WS_CAPTION | WS_BORDER | WS_DLGFRAME | (if ((*this_).m_NonFullscreenState & (Self::FSF_RESIZE as BYTE)) != 0 { WS_THICKFRAME } else { 0 });
            SHSetWindowBits(hWnd, GWL_STYLE, styles | WS_THICKFRAME, styles);
            SetWindowPos(hWnd, HWND_TOP, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE);
            ShowWindow(hWnd, (SW_SHOWNOACTIVATE as i32));
            if ((*this_).m_NonFullscreenState & (Self::FSF_MAXIMIZED as BYTE)) != 0 {
                ShowWindow(hWnd, (SW_SHOWMAXIMIZED as i32));
            }
        }
        (*this_).SetFlags(OrgUiSetAuto, BSF_UISETBYAUTOMATION);
        RedrawWindow(hWnd, core::ptr::null_mut(), core::ptr::null_mut(), RDW_FRAME | RDW_INVALIDATE | RDW_UPDATENOW | RDW_ALLCHILDREN);
        return 0;
    }
    pub unsafe fn OnToggleStatusBarVisible(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).m_settings.fStatusBarVisible = ((*this_).m_settings.fStatusBarVisible == 0) as BOOL;
        (*this_).m_settings.Save();
        (*this_).__base0.SendMessageW__0(BWM_SETTINGCHANGE, 0, core::ptr::addr_of_mut!((*this_).m_settings) as LPARAM);
        return 0;
    }
    pub unsafe fn OnToggleToolbarLock(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT = 0;
        hResult = IUnknown_Exec(((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar).Get(), core::ptr::addr_of!(CGID_PrivCITCommands), ITID_TOOLBARLOCKED, 0, core::ptr::null_mut(), core::ptr::null_mut());
        return 0;
    }
    pub unsafe fn OnToggleToolbarBandVisible(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let hResult: HRESULT = IUnknown_Exec(((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar).Get(), core::ptr::addr_of!(CGID_PrivCITCommands), ITID_TOOLBARBANDSHOWN, 0, core::ptr::null_mut(), core::ptr::null_mut());
        return 0;
    }
    pub unsafe fn OnToggleAddressBandVisible(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;
        hResult = IUnknown_Exec(((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar).Get(), core::ptr::addr_of!(CGID_PrivCITCommands), ITID_ADDRESSBANDSHOWN, 0, core::ptr::null_mut(), core::ptr::null_mut());
        return 0;
    }
    pub unsafe fn OnToggleLinksBandVisible(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;
        hResult = IUnknown_Exec(((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar).Get(),
                                core::ptr::addr_of!(CGID_PrivCITCommands), ITID_LINKSBANDSHOWN, 0, core::ptr::null_mut(), core::ptr::null_mut());
        return 0;
    }
    pub unsafe fn OnToggleTextLabels(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;
        hResult = IUnknown_Exec(((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar).Get(), core::ptr::addr_of!(CGID_PrivCITCommands), ITID_TEXTLABELS, 0, core::ptr::null_mut(), core::ptr::null_mut());
        return 0;
    }
    pub unsafe fn OnToolbarCustomize(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hResult: HRESULT;
        hResult = IUnknown_Exec(((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].clientBar).Get(),
                                core::ptr::addr_of!(CGID_PrivCITCommands), ITID_CUSTOMIZEENABLED, 0, core::ptr::null_mut(), core::ptr::null_mut());
        return 0;
    }
    pub unsafe fn OnGoTravel(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        return 0;
    }
    pub unsafe fn OnRefresh(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        C_ASSERT!(FCIDM_CABINET_REFRESH == IDM_VIEW_REFRESH && FCIDM_CABINET_REFRESH == 0xA220);
        if !(*this_).fCurrentShellView.is_null() {
            (*(*this_).fCurrentShellView.Get()).Refresh();
        }
        return 0;
    }
    pub unsafe fn OnExplorerBar(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        // TODO: HACK ! use the proper mechanism to show the band (i.e. pass the BSTR to basebar)
        if wID as i32 >= (IDM_EXPLORERBAND_BEGINCUSTOM as i32) && wID as i32 <= (IDM_EXPLORERBAND_ENDCUSTOM as i32) {
            let mut mbi: *mut MenuBandInfo;
            mbi = DSA_GetItemPtr((*this_).menuDsa, (wID as i32 - (IDM_EXPLORERBAND_BEGINCUSTOM as i32))) as *mut MenuBandInfo;
            if mbi.is_null() {
                return 0;
            }
            (*this_).ShowBand(&(*mbi).barGuid, (*mbi).fVertical != 0);
            *bHandled = (TRUE as i32);
            return 1;
        }
        return 0;
    }
    pub unsafe fn OnToggleExplorerBar(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut sbci: UINT = 0;
        match (wID) as u32 {
            IDM_EXPLORERBAR_SEARCH => {
                sbci = 0x1c;
            }
            IDM_EXPLORERBAR_FAVORITES => {
                sbci = 0x1e;
            }
            IDM_EXPLORERBAR_HISTORY => {
                sbci = 0x1d;
            }
            IDM_EXPLORERBAR_FOLDERS => {
                sbci = SBCMDID_EXPLORERBARFOLDERS;
            }
            _ => {
                WARN!("Unknown id %x\n", wID);
            }
        }
        if sbci != 0 {
            (*this_).Exec(core::ptr::addr_of!(CGID_Explorer), sbci, OLECMDEXECOPT_DONTPROMPTUSER, core::ptr::null_mut(), core::ptr::null_mut());
            *bHandled = (TRUE as i32);
        }
        return (TRUE) as LRESULT;
    }
    pub unsafe fn RelayCommands(&mut self, uMsg: UINT, mut wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::<ITEMIDLIST>::new();
        match (LOWORD!(wParam)) as u32 {
            FCIDM_SHBROWSER_REFRESH => {
                wParam = (FCIDM_SHVIEW_REFRESH as _);
            }
            FCIDM_SHBROWSER_FINDFILES => {
                return (*this_).OnCommand((IDM_EXPLORERBAR_SEARCH as _), 0);
            }
            FCIDM_CABINET_NT5_GOTO_DRIVES => {
                if (SHGetSpecialFolderLocation(core::ptr::null_mut(), (CSIDL_DRIVES as i32), pidl.GetAddressOf())) >= 0 {
                    (*this_).BrowseObject(pidl.Get(), SBSP_ABSOLUTE | SBSP_SAMEBROWSER | SBSP_ACTIVATE_NOFOCUS);
                }
                return 0;
            }
            _ => {}
        }

        if HIWORD!(wParam) == 0 && LOWORD!(wParam) < (FCIDM_SHVIEWLAST as u16) && (*this_).fCurrentShellViewWindow != core::ptr::null_mut() {
            return CWindow::SendMessageW__1((*this_).fCurrentShellViewWindow, uMsg, wParam, lParam);
        }
        0
    }
    pub unsafe fn OnCabinetStateChange(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        (*this_).RefreshCabinetState();
        return 0;
    }
    pub unsafe fn OnSettingsChange(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        /* Refresh child windows */
        SendMessageW((*this_).fClientBars[CShellBrowser__BIInternetToolbar as usize].hwnd, uMsg, wParam, lParam);

        /* Refresh status bar */
        if !(*this_).fStatusBar.is_null() {
            ShowWindow((*this_).fStatusBar, if (*this_).m_settings.fStatusBarVisible != 0 { (SW_SHOW as i32) } else { (SW_HIDE as i32) });
            (*this_).RepositionBars();
        }

        return 0;
    }
    pub unsafe fn OnGetSettingsPtr(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if lParam == 0 {
            return (ERROR_INVALID_PARAMETER) as LRESULT;
        }

        *(lParam as *mut *mut ShellSettings) = core::ptr::addr_of_mut!((*this_).m_settings);
        return (NO_ERROR) as LRESULT;
    }
    pub unsafe fn OnAppCommand(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let uCmd: UINT = (GET_APPCOMMAND_LPARAM!(lParam)) as u32;
        let mut uExecCmd: UINT = 0;
        match uCmd {
            APPCOMMAND_BROWSER_BACKWARD => { uExecCmd = IDM_GOTO_BACK; }
            APPCOMMAND_BROWSER_FORWARD => { uExecCmd = IDM_GOTO_FORWARD; }
            APPCOMMAND_BROWSER_REFRESH => { uExecCmd = IDM_VIEW_REFRESH; }
            APPCOMMAND_BROWSER_STOP => { uExecCmd = FCIDM_BROWSER_STOP; } // TODO: Handle Stop()
            APPCOMMAND_BROWSER_SEARCH => { uExecCmd = IDM_EXPLORERBAR_SEARCH; }
            APPCOMMAND_BROWSER_FAVORITES => { uExecCmd = IDM_EXPLORERBAR_FAVORITES; }
            APPCOMMAND_BROWSER_HOME => { uExecCmd = IDM_GOTO_HOMEPAGE; }
            _ => {}
        }
        if uExecCmd != 0 {
            (*this_).__base0.SendMessageW__0(WM_COMMAND, (uExecCmd) as WPARAM, 0);
            *bHandled = (TRUE as i32);
            return (TRUE) as LRESULT;
        }
        return 0;
    }
    pub unsafe fn OnSearch(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut objectWithSite: CComPtr<IObjectWithSite> = CComPtr::new();
        let mut contextMenu: CComPtr<IContextMenu> = CComPtr::new();
        let mut commandInfo: CMINVOKECOMMANDINFO = core::mem::zeroed();
        let searchGUID: *const i8 = b"{169A0691-8DF9-11d1-A1C4-00C04FD75D13}\0".as_ptr() as *const i8;
        let mut hResult: HRESULT;

        // TODO: Query shell if this command is enabled first

        memset(
            core::ptr::addr_of_mut!(commandInfo) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<CMINVOKECOMMANDINFO>(),
        );
        commandInfo.cbSize = core::mem::size_of::<CMINVOKECOMMANDINFO>() as u32;
        commandInfo.hwnd = (*this_).__base0.m_hWnd;
        commandInfo.lpParameters = searchGUID;
        commandInfo.nShow = (SW_SHOWNORMAL as i32);

        hResult = CoCreateInstance(
            core::ptr::addr_of!(CLSID_ShellSearchExt),
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            core::ptr::addr_of!(IID_IContextMenu),
            contextMenu.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return 0;
        }
        hResult = (*contextMenu.Get()).QueryInterface(
            core::ptr::addr_of!(IID_IObjectWithSite),
            objectWithSite.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return 0;
        }
        hResult = (*objectWithSite.Get()).SetSite(core::ptr::addr_of_mut!((*this_).__base2) as *mut IUnknown);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return 0;
        }
        hResult = (*contextMenu.Get()).InvokeCommand(core::ptr::addr_of_mut!(commandInfo));
        hResult = (*objectWithSite.Get()).SetSite(core::ptr::null_mut());
        return hResult;
    }
    pub unsafe fn GetWndClassInfo() -> *mut CWndClassInfo {
        static mut WC_INIT: bool = false;
        static mut WC: CWndClassInfo = unsafe { core::mem::zeroed() };
        if !WC_INIT {
            WC_INIT = true;
            WC = CWndClassInfo {
                // WNDCLASSEXW by name: the island's WNDCLASSEX is the same struct under -DUNICODE
                // (cpp_classes.rs asserts the whole CWndClassInfo is atl_rust's layout).
                m_wc: core::mem::transmute::<WNDCLASSEXW, _>(WNDCLASSEXW {
                    cbSize: core::mem::size_of::<WNDCLASSEXW>() as u32,
                    style: CS_DBLCLKS,
                    lpfnWndProc: Some(core::mem::transmute(StartWindowProc as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT)),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: core::ptr::null_mut(),
                    hIcon: (LoadIcon(_AtlBaseModule.GetResourceInstance(), MAKEINTRESOURCE!(IDI_CABINET))).cast(),
                    hCursor: LoadCursor(core::ptr::null_mut(), IDC_ARROW),
                    hbrBackground: (COLOR_WINDOW + 1) as usize as HBRUSH,
                    lpszMenuName: core::ptr::null_mut(),
                    lpszClassName: szCabinetWndClass.as_ptr(),
                    hIconSm: core::ptr::null_mut(),
                }),
                m_lpszOrigName: core::ptr::null_mut(),
                pWndProc: None,
                m_lpszCursorID: IDC_ARROW,
                m_bSystemCursor: (TRUE as i32),
                m_atom: 0,
                m_szAutoName: core::mem::zeroed(), // ATL fills it on first registration; its size is per-arch
            };
        }
        core::ptr::addr_of_mut!(WC)
    }
}

impl barInfo {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;

        {
                memset(core::ptr::addr_of_mut!((*this_).borderSpace) as *mut core::ffi::c_void, 0, core::mem::size_of::<RECT>());
                (*this_).hwnd = core::ptr::null_mut();
            }
    }
}
