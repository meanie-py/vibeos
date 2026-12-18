use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_29764B4F6E59: [WCHAR; 13] = [0x0053, 0x0065, 0x0061, 0x0072, 0x0063, 0x0068, 0x0048, 0x0069, 0x0064, 0x0064, 0x0065, 0x006E, 0x0000];
pub static CPP_COM_WSTR_2CBECA8C1D10: [WCHAR; 3] = [0x002A, 0x003F, 0x0000];
pub static CPP_COM_WSTR_5548E462B2EE: [WCHAR; 51] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_59A543594151: [WCHAR; 4] = [0x002E, 0x002E, 0x002E, 0x0000];
pub static CPP_COM_WSTR_97829A80D968: [WCHAR; 8] = [0x0053, 0x0048, 0x0045, 0x004C, 0x004C, 0x0033, 0x0032, 0x0000];
pub static CPP_COM_WSTR_CC8397C1C978: [WCHAR; 9] = [0x0073, 0x0068, 0x0065, 0x006C, 0x006C, 0x003A, 0x003A, 0x003A, 0x0000];
pub static CPP_COM_WSTR_E8A4B2EE7EDE: [WCHAR; 2] = [0x002A, 0x0000];

use core::ffi::c_void;

// browseui.h: browseui's own (a C++ function, so cdecl); browseui-rust defines it.
extern "C" {
    fn CAddressEditBox_CreateInstance(riid: REFIID, ppv: *mut *mut c_void) -> HRESULT;
}

unsafe extern "C" fn IsWindowChildOf(hNeedle: HWND, hRoot: HWND) -> BOOL {
    if hNeedle != hRoot {
        let mut hParent: HWND = hNeedle;
        while !hParent.is_null() {
            hParent = GetParent(hParent);
            if hParent == hRoot {
                return (TRUE) as BOOL;
            }
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn GetShellViewItemCount(pSV: *mut IShellView) -> UINT {
    let mut signedCount: i32 = 0;
    // CComQIIDPtr<I_ID(IFolderView)> pFV(pSV): QueryInterface, null on failure.
    let mut pFV: CComPtr<IFolderView> = CComPtr::new();
    if !pSV.is_null() {
        (*pSV).QueryInterface(&IID_IFolderView, pFV.GetAddressOf() as *mut *mut c_void);
    }
    if !pFV.is_null() && ((*pFV.Get()).ItemCount(SVGIO_ALLVIEW, core::ptr::addr_of_mut!(signedCount)) >= 0) {
        return signedCount as UINT;
    }
    let mut unsignedCount: UINT = 0;
    let mut pSFV: CComPtr<IShellFolderView> = CComPtr::new();
    if !pSV.is_null() {
        (*pSV).QueryInterface(&IID_IShellFolderView, pSFV.GetAddressOf() as *mut *mut c_void);
    }
    if !pSFV.is_null() && ((*pSFV.Get()).GetObjectCount(core::ptr::addr_of_mut!(unsignedCount)) >= 0) {
        return unsignedCount;
    }
    return 0;
}

unsafe extern "C" fn GetSpecial(pidl: PCIDLIST_ABSOLUTE) -> BYTE {
    if !pidl.is_null() && (*pidl).mkid.cb == core::mem::offset_of!(SPECIALFINDITEMID, Terminator) as WORD {
        let pSpecial: *mut SPECIALFINDITEMID = pidl as *mut SPECIALFINDITEMID;
        if (*pSpecial).Type == g_pidlBrowseDir.Type && IsEqualGUID!(&((*pSpecial).Cls), &(g_pidlBrowseDir.Cls)) &&
            ILIsEmpty(ILGetNext(pidl)) != 0
        {
            return (*pSpecial).Id;
        }
    }
    return 0;
}

unsafe extern "C" fn BindToObject(pidl: PCIDLIST_ABSOLUTE, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if GetSpecial(pidl) != 0 {
        return E_FAIL;
    }

    let mut pidlChild: PCUITEMID_CHILD = core::ptr::null();
    let mut psf: CComPtr<IShellFolder> = CComPtr::new();
    let mut hr: HRESULT = SHBindToParent(
        pidl,
        core::ptr::addr_of!(IID_IShellFolder),
        psf.GetAddressOf() as *mut *mut core::ffi::c_void,
        &mut pidlChild,
    );
    return if hr >= 0 {
        (*psf.Get()).BindToObject(pidlChild, core::ptr::null_mut(), riid, ppv)
    } else {
        hr
    };
}

unsafe extern "C" fn GetClassOfItem(pidl: PCIDLIST_ABSOLUTE, pCLSID: *mut CLSID) -> HRESULT {
    let mut psf: CComPtr<IShellFolder> = CComPtr::new();
    let hr: HRESULT = BindToObject(
        pidl,
        core::ptr::addr_of!(IID_IShellFolder),
        psf.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        return IUnknown_GetClassID(psf.Get() as *mut _, pCLSID);
    } else {
        return hr;
    }
}
#[no_mangle]
pub unsafe extern "C" fn FreeList(pItems: *mut LOCATIONITEM) {
    let mut pItems = pItems;
    while !pItems.is_null() {
        let pNext: *mut LOCATIONITEM = (*pItems).pNext;
        CoTaskMemFree(pItems as *mut core::ffi::c_void);
        pItems = pNext;
    }
}

unsafe extern "C" fn CreateLocationListItem(szPath: PCWSTR) -> *mut LOCATIONITEM {
    let cch: usize = (lstrlenW(szPath) as usize) + 1;
    let p: *mut LOCATIONITEM = CoTaskMemAlloc(
        (FIELD_OFFSET!(LOCATIONITEM, szPath) + (cch * core::mem::size_of::<u16>()) as i32) as SIZE_T,
    ) as *mut LOCATIONITEM;
    if !p.is_null() {
        (*p).pNext = core::ptr::null_mut();
        CopyMemory!(
            (*p).szPath.as_mut_ptr() as *mut u8,
            szPath as *const u8,
            cch * core::mem::size_of::<u16>(),
        );
    }
    p
}

unsafe extern "C" fn BuildLocationList__T0(rgszPaths: *const *const wchar_t, nCount: usize) -> *mut LOCATIONITEM {
    let mut pStart: *mut LOCATIONITEM = core::ptr::null_mut();
    let mut pPrev: *mut LOCATIONITEM = core::ptr::null_mut();
    let mut i: usize = 0;
    while i < nCount {
        let pItem: *mut LOCATIONITEM = CreateLocationListItem(*rgszPaths.add(i));
        if pStart.is_null() {
            pStart = pItem;
        } else if !pPrev.is_null() {
            (*pPrev).pNext = pItem;
        }
        pPrev = pItem;
        if pItem.is_null() {
            FreeList(pStart);
            return core::ptr::null_mut();
        }
        i += 1;
    }
    return pStart;
}

unsafe extern "C" fn BuildLocationList__T1(rgszPaths: *mut *mut wchar_t, nCount: SIZE_T) -> *mut LOCATIONITEM {
    let mut pStart: *mut LOCATIONITEM = core::ptr::null_mut();
    let mut pPrev: *mut LOCATIONITEM = core::ptr::null_mut();
    let mut i: SIZE_T = 0;
    while i < nCount {
        let pItem: *mut LOCATIONITEM = CreateLocationListItem(*rgszPaths.add(i as usize));
        if pStart.is_null() {
            pStart = pItem;
        } else if !pPrev.is_null() {
            (*pPrev).pNext = pItem;
        }
        pPrev = pItem;
        if pItem.is_null() {
            FreeList(pStart);
            return core::ptr::null_mut();
        }
        i += 1;
    }
    pStart
}

unsafe extern "C" fn GetDesktopLocations() -> *mut LOCATIONITEM {
    let mut nCount: usize = 0;
    let mut rgszLocations: [PCWSTR; 2] = [core::ptr::null(); 2];
    let mut szUser: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
    let mut szCommon: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];

    rgszLocations[nCount] = szUser.as_ptr();
    nCount += (SHGetSpecialFolderPathW(core::ptr::null_mut(), szUser.as_mut_ptr(), (CSIDL_DESKTOPDIRECTORY as i32), (TRUE) as BOOL) != 0) as usize;
    rgszLocations[nCount] = szCommon.as_ptr();
    nCount += (SHGetSpecialFolderPathW(core::ptr::null_mut(), szCommon.as_mut_ptr(), (CSIDL_COMMON_DESKTOPDIRECTORY as i32), (TRUE) as BOOL) != 0) as usize;
    return BuildLocationList__T0(rgszLocations.as_ptr(), nCount);
}

unsafe extern "C" fn GetLocalDisksLocations() -> *mut LOCATIONITEM {
    let mut rgszLocations: [PCWSTR; 26] = [core::ptr::null(); 26];
    let mut rgszDrives: [[u16; 4]; 26] = [[0u16; 4]; 26];
    let mut nCount: UINT = 0;
    {
        let mut i: UINT = 0;
        let fDrives: DWORD = GetLogicalDrives();
        while i < _countof!(rgszLocations) {
            if fDrives & (1 << i) != 0 {
                rgszDrives[nCount as usize][0] = 'A' as u16 + i as u16;
                rgszDrives[nCount as usize][1] = ':' as u16;
                rgszDrives[nCount as usize][2] = '\\' as u16;
                rgszDrives[nCount as usize][3] = UNICODE_NULL;
                let fType: UINT = GetDriveTypeW(rgszDrives[nCount as usize].as_ptr());
                if fType == DRIVE_FIXED || fType == DRIVE_RAMDISK {
                    rgszLocations[nCount as usize] = rgszDrives[nCount as usize].as_ptr();
                    nCount += 1;
                }
            }
            i += 1;
        }
    }
    return BuildLocationList__T0(rgszLocations.as_ptr(), (nCount as SIZE_T) as _);
}

impl CSearchBar {
    pub unsafe fn GetSearchResultsFolder(&mut self, mut ppShellBrowser: *mut *mut IShellBrowser, pHwnd: *mut HWND, mut ppShellFolder: *mut *mut IShellFolder) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = 0;
        let mut pShellBrowser: CComPtr<IShellBrowser> = CComPtr::new();
        if ppShellBrowser.is_null() {
            ppShellBrowser = pShellBrowser.GetAddressOf();
        }
        if (*ppShellBrowser).is_null() {
            hr = IUnknown_QueryService((*this_).m_pSite.Get() as _, &IID_IShellBrowser /* SID_SShellBrowser */, &IID_IShellBrowser, ppShellBrowser as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
        }

        let mut pShellView: CComPtr<IShellView> = CComPtr::new();
        hr = (**ppShellBrowser).QueryActiveShellView(pShellView.GetAddressOf());
        if ((hr) < 0) || pShellView.is_null() {
            return hr;
        }

        let mut pFolderView: CComPtr<IFolderView> = CComPtr::new();
        hr = (*pShellView.Get()).QueryInterface(&IID_IFolderView, pFolderView.GetAddressOf() as *mut *mut core::ffi::c_void);
        if ((hr) < 0) || pFolderView.is_null() {
            return hr;
        }

        let mut pShellFolder: CComPtr<IShellFolder> = CComPtr::new();
        if ppShellFolder.is_null() {
            ppShellFolder = pShellFolder.GetAddressOf();
        }
        hr = (*pFolderView.Get()).GetFolder(&IID_IShellFolder, ppShellFolder as *mut *mut core::ffi::c_void);
        if ((hr) < 0) || pShellFolder.is_null() {
            return hr;
        }

        let mut clsid: CLSID = core::mem::zeroed();
        hr = IUnknown_GetClassID((*ppShellFolder).cast(), core::ptr::addr_of_mut!(clsid));
        if (hr) < 0 {
            return hr;
        }
        if !IsEqualGUID!(&(clsid), &(CLSID_FindFolder)) {
            return E_FAIL;
        }

        if !pHwnd.is_null() {
            hr = (*pShellView.Get()).GetWindow(pHwnd);
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
        }

        return S_OK;
    }
    pub unsafe fn GetAddressEditBoxLocations(&mut self, szPath: *mut WCHAR) -> *mut LOCATIONITEM {
        let this_: *mut Self = self;
        let mut szItemText = [0 as WCHAR; (MAX_PATH) as _];
        let mut pszPath: *mut WCHAR = szPath;
        let hComboboxEx: HWND = (*this_).__base7.GetDlgItem((IDC_SEARCH_COMBOBOX as i32));
        GetWindowTextW(hComboboxEx, szPath, (MAX_PATH as i32));
        let iSelectedIndex: INT = (CWindow::SendMessageW__1(hComboboxEx, CB_GETCURSEL, 0, 0)) as INT;
        if iSelectedIndex != CB_ERR {
            let mut item: COMBOBOXEXITEMW = core::mem::zeroed();
            item.mask = CBEIF_LPARAM | CBEIF_TEXT;
            item.iItem = iSelectedIndex as INT_PTR;
            item.pszText = szItemText.as_mut_ptr();
            item.cchTextMax = _countof!(szItemText) as i32;
            CWindow::SendMessageW__1(hComboboxEx, CBEM_GETITEMW, 0, core::ptr::addr_of_mut!(item) as LPARAM);
            if wcscmp(szItemText.as_mut_ptr(), szPath) == 0 {
                let pidl: *const ITEMIDLIST = item.lParam as *const ITEMIDLIST;
                let mut clsid: CLSID = core::mem::zeroed();
                let hr: HRESULT = GetClassOfItem(pidl, core::ptr::addr_of_mut!(clsid));
                if ((hr) >= 0) && IsEqualGUID!(&(clsid), &(CLSID_MyComputer)) {
                    return GetLocalDisksLocations();
                }
                // TODO: Shell enumerate the network neighborhood if it is chosen
                if pidl.is_null() || (*pidl).mkid.cb == 0 {
                    return GetDesktopLocations();
                }
                if GetSpecial(pidl) != 0 || SHGetPathFromIDListW(pidl, szItemText.as_mut_ptr()) == 0 {
                    return core::ptr::null_mut();
                }
                pszPath = szItemText.as_mut_ptr();
            }
        }

        let dwAttributes: DWORD = GetFileAttributesW(pszPath);
        if dwAttributes != INVALID_FILE_ATTRIBUTES && (dwAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0 &&
            FindFiles_PathIsAbsolute(pszPath) != false
        {
            return BuildLocationList__T1(core::ptr::addr_of_mut!(pszPath), 1);
        }
        core::ptr::null_mut()
    }
    pub unsafe fn SetSearchInProgress(&mut self, bInProgress: BOOL) {
        let this_: *mut Self = self;
        ShowWindow((*this_).__base7.GetDlgItem((IDC_SEARCH_BUTTON as i32)), if bInProgress != 0 { (SW_HIDE as i32) } else { (SW_SHOW as i32) });
        ShowWindow((*this_).__base7.GetDlgItem((IDC_SEARCH_STOP_BUTTON as i32)), if bInProgress != 0 { (SW_SHOW as i32) } else { (SW_HIDE as i32) });
        let hProgressBar: HWND = (*this_).__base7.GetDlgItem((IDC_PROGRESS_BAR as i32));
        ShowWindow(hProgressBar, if bInProgress != 0 { (SW_SHOW as i32) } else { (SW_HIDE as i32) });
        PostMessage(hProgressBar, PBM_SETMARQUEE, bInProgress as WPARAM, 0);
    }
    pub unsafe fn TrySubscribeToSearchEvents(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut pShellFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut hr: HRESULT = (*this_).GetSearchResultsFolder(
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            pShellFolder.GetAddressOf(),
        );
        if hr < 0 {
            return hr;
        }

        let mut fAdviseCookie: DWORD = 0;
        hr = AtlAdvise(
            pShellFolder.Get() as *mut IUnknown,
            core::ptr::addr_of_mut!((*this_).__base6) as *mut IUnknown,
            core::ptr::addr_of!(DIID_DSearchCommandEvents),
            core::ptr::addr_of_mut!(fAdviseCookie),
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        return S_OK;
    }
    pub unsafe fn TrySetFocus(&mut self, Source: UINT) {
        let this_: *mut Self = self;
        let mut pBrowser: CComPtr<IShellBrowser> = CComPtr::new();
        let mut pResultsSV: CComPtr<IShellView> = CComPtr::new();
        if (*this_).GetSearchResultsFolder(pBrowser.GetAddressOf(), core::ptr::null_mut(), core::ptr::null_mut()) >= 0 {
            (*pBrowser.Get()).QueryActiveShellView(pResultsSV.GetAddressOf());
        }
        let cItems: UINT = if !pResultsSV.is_null() { GetShellViewItemCount(pResultsSV.Get()) } else { 0 };

        // Attempt to set the focus if we are not in the results folder or if there are no results
        let hWndFocus: HWND = GetFocus();
        if hWndFocus.is_null() || pResultsSV.is_null() || cItems == 0 {
            let IsOnButton: BOOL = ((*this_).__base7.GetDlgItem((IDC_SEARCH_BUTTON as i32)) == hWndFocus) as BOOL;
            let IsOnSelfPane: BOOL = (hWndFocus == (*this_).__base7.m_hWnd) as BOOL;
            let IsInPaneChild: BOOL = if !hWndFocus.is_null() { IsWindowChildOf(hWndFocus, (*this_).__base7.m_hWnd) } else { 0 };
            if (cItems == 0 && IsInPaneChild == 0) || IsOnSelfPane != 0 || IsOnButton != 0 {
                (*this_).__base7.SendMessageW__0(WM_NEXTDLGCTL, (*this_).__base7.GetDlgItem((IDC_SEARCH_FILENAME as i32)) as WPARAM, (TRUE) as LPARAM);
            }
        }
    }
    pub unsafe fn OnInitDialog(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hkey: HKEY = core::mem::zeroed();
        let mut dwType: DWORD = 0;
        let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
        let mut result: DWORD = 0;
        let mut SearchHiddenValue: DWORD = 0;

        result = (RegOpenKeyEx(HKEY_CURRENT_USER, CPP_COM_WSTR_5548E462B2EE.as_ptr(), 0, KEY_QUERY_VALUE, core::ptr::addr_of_mut!(hkey))) as DWORD;
        if result == ERROR_SUCCESS {
            if RegQueryValueEx(hkey, CPP_COM_WSTR_29764B4F6E59.as_ptr(), core::ptr::null_mut(), core::ptr::addr_of_mut!(dwType), core::ptr::addr_of_mut!(SearchHiddenValue) as LPBYTE, core::ptr::addr_of_mut!(size)) == (ERROR_SUCCESS as i32) {
                if (dwType != REG_DWORD) || (size != core::mem::size_of::<DWORD>() as DWORD) {
                    SearchHiddenValue = 1;
                } else {
                }
            } else {
            }
            RegCloseKey(hkey);
        } else {
            ERR!("RegOpenKey for \"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\" Failed.\n");
        }

        if SearchHiddenValue != 0 {
            (*this_).__base7.CheckDlgButton((IDC_SEARCH_HIDDEN as i32), BST_CHECKED);
        } else {
            (*this_).__base7.CheckDlgButton((IDC_SEARCH_HIDDEN as i32), BST_UNCHECKED);
        }

        (*this_).SetSearchInProgress((FALSE) as BOOL);

        let mut hCombobox: HWND = (*this_).__base7.GetDlgItem((IDC_SEARCH_COMBOBOX as i32));
        let mut pImageList: CComPtr<IImageList> = CComPtr::new();
        let mut hResult: HRESULT = SHGetImageList((SHIL_SMALL) as i32, &IID_IImageList, pImageList.GetAddressOf() as *mut *mut core::ffi::c_void);
        CWindow::SendMessageW__1(hCombobox, CBEM_SETIMAGELIST, 0, if FAILED_UNEXPECTEDLY!(hResult) != false { 0 } else { pImageList.Get() as LPARAM });

        CWindow::SendMessageW__1(hCombobox, CBEM_SETEXTENDEDSTYLE, (CBES_EX_CASESENSITIVE | CBES_EX_NOSIZELIMIT) as WPARAM, (CBES_EX_CASESENSITIVE | CBES_EX_NOSIZELIMIT) as LPARAM);
        let mut hEditControl: HWND = CWindow::SendMessageW__1(hCombobox, CBEM_GETEDITCONTROL, 0, 0) as HWND;
        hResult = CAddressEditBox_CreateInstance(&IID_IAddressEditBox, (*this_).m_AddressEditBox.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return (FALSE) as LRESULT;
        }

        hResult = (*(*this_).m_AddressEditBox.Get()).Init(hCombobox, hEditControl, 0, (*this_).m_pSite.Get());
        if FAILED_UNEXPECTEDLY!(hResult) != false {
            return (FALSE) as LRESULT;
        }

        // Subscribe to navigation events
        let mut pShellBrowser: CComPtr<IShellBrowser> = CComPtr::new();
        hResult = IUnknown_QueryService((*this_).m_pSite.Get() as _, &IID_IShellBrowser /* SID_SShellBrowser */, &IID_IShellBrowser, pShellBrowser.GetAddressOf() as *mut *mut core::ffi::c_void);
        let mut dwAdviseCookie: DWORD = 0;
        if hResult >= 0 {
            AtlAdvise(pShellBrowser.Get(), core::ptr::addr_of_mut!((*this_).__base6) as *mut IDispatch, &DIID_DWebBrowserEvents, core::ptr::addr_of_mut!(dwAdviseCookie));
        }

        // Invoke the navigate event in case a search results folder is already open
        let mut params: DISPPARAMS = core::mem::zeroed();
        (*this_).Invoke((DISPID_NAVIGATECOMPLETE2 as i32), &GUID_NULL, 0, (DISPATCH_METHOD as u16), core::ptr::addr_of_mut!(params), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());

        return (TRUE) as LRESULT;
    }
    pub unsafe fn OnSetFocus(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        IUnknown_OnFocusChangeIS((*this_).m_pSite.Get(), (core::ptr::addr_of_mut!((*this_).__base2) as *mut IDeskBand).cast(), (TRUE) as BOOL);
        *bHandled = (FALSE as i32);
        return (TRUE) as LRESULT;
    }
    pub unsafe fn OnSearchButtonClicked(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut len: usize = 0;
        let mut endchar: WCHAR = 0;
        let mut startchar: WCHAR = 0;

        let mut pSearchStart: CHeapPtr<SearchStart> = CHeapPtr::from_raw(CoTaskMemAlloc((core::mem::size_of::<SearchStart>()) as SIZE_T) as *mut SearchStart);
        (*this_).__base7.GetDlgItemTextW__0((IDC_SEARCH_FILENAME as i32), (*pSearchStart.as_ptr()).szFileName.as_mut_ptr(), (_countof!((*pSearchStart.as_ptr()).szFileName)) as i32);
        (*this_).__base7.GetDlgItemTextW__0((IDC_SEARCH_QUERY as i32), (*pSearchStart.as_ptr()).szQuery.as_mut_ptr(), (_countof!((*pSearchStart.as_ptr()).szQuery)) as i32);

        (*pSearchStart.as_ptr()).SearchHidden = ((*this_).__base7.IsDlgButtonChecked((IDC_SEARCH_HIDDEN as i32))) as i32;

        let mut buf = [0 as WCHAR; MAX_PATH as usize];
        (*pSearchStart.as_ptr()).pPaths = (*this_).GetAddressEditBoxLocations(buf.as_mut_ptr());
        if ((*pSearchStart.as_ptr()).pPaths).is_null()
        {
            ShellMessageBoxW(_AtlBaseModule.GetResourceInstance(), (*this_).__base7.m_hWnd, MAKEINTRESOURCEW!(IDS_SEARCHINVALID),
                             MAKEINTRESOURCEW!(IDS_SEARCHLABEL), MB_OK | MB_ICONERROR, buf.as_mut_ptr());
            return 0;
        }
        let mut FreeLocationsHelper = ScopedFreeLocationItems__make_0((*pSearchStart.as_ptr()).pPaths);

        // See if we have an szFileName by testing for its entry lenth > 0 and our searched FileName does not contain
        // an asterisk or a question mark. If so, then prepend and append an asterisk to the searched FileName.
        // (i.e. it's equivalent to searching for *<the_file_name>* )
        if (StringCchLengthW((*pSearchStart.as_ptr()).szFileName.as_mut_ptr(), (MAX_PATH) as _, core::ptr::addr_of_mut!(len))) < 0 {
            return 0;
        }
        if (len > 0) && !wcspbrk((*pSearchStart.as_ptr()).szFileName.as_mut_ptr(), CPP_COM_WSTR_2CBECA8C1D10.as_ptr()).is_null()
        {
            endchar = (*pSearchStart.as_ptr()).szFileName[len - 1];
            startchar = (*pSearchStart.as_ptr()).szFileName[0];
            if (len < (MAX_PATH - 1) as _) && (startchar != 0x002Au16)
            {
                memmove((core::ptr::addr_of_mut!((*pSearchStart.as_ptr()).szFileName[1])).cast(), (core::ptr::addr_of_mut!((*pSearchStart.as_ptr()).szFileName[0])).cast_const().cast(),
                       len * core::mem::size_of::<WCHAR>() + core::mem::size_of::<WCHAR>());
                len = len + 1;
                (*pSearchStart.as_ptr()).szFileName[0] = 0x002Au16;
            }

            // See if our last character is an asterisk and if not and we have room then add one
            if (len < (MAX_PATH - 1) as _) && (endchar != 0x002Au16)
            {
                StringCchCatW((*pSearchStart.as_ptr()).szFileName.as_mut_ptr(), (MAX_PATH) as _, CPP_COM_WSTR_E8A4B2EE7EDE.as_ptr());
            }
        }

        // Print our final search string for szFileName

        let mut pShellBrowser: CComPtr<IShellBrowser> = CComPtr::new();
        let mut hr: HRESULT = IUnknown_QueryService((*this_).m_pSite.Get() as _, &IID_IShellBrowser /* SID_SShellBrowser */, &IID_IShellBrowser, pShellBrowser.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr)
        {
            return 0;
        }

        let mut hwnd: HWND = core::ptr::null_mut();
        if ((*this_).GetSearchResultsFolder(pShellBrowser.GetAddressOf(), core::ptr::addr_of_mut!(hwnd), core::ptr::null_mut())) < 0
        {
            // Open a new search results folder
            let mut szShellGuid = [0 as WCHAR; MAX_PATH as usize];
            let shellGuidPrefix = &CPP_COM_WSTR_CC8397C1C978;
            memcpy(szShellGuid.as_mut_ptr() as *mut core::ffi::c_void, shellGuidPrefix.as_ptr() as *const core::ffi::c_void, shellGuidPrefix.len() * core::mem::size_of::<WCHAR>());
            hr = StringFromGUID2(core::ptr::addr_of!(CLSID_FindFolder), szShellGuid.as_mut_ptr().add(shellGuidPrefix.len() - 1),
                                 (szShellGuid.len() - shellGuidPrefix.len()) as i32);
            if FAILED_UNEXPECTEDLY!(hr)
            {
                return 0;
            }

            let mut findFolderPidl: CHeapPtr<ITEMIDLIST> = CHeapPtr::new();
            hr = SHParseDisplayName(szShellGuid.as_mut_ptr(), core::ptr::null_mut(), findFolderPidl.put(), 0, core::ptr::null_mut());
            if FAILED_UNEXPECTEDLY!(hr)
            {
                return 0;
            }

            hr = (*pShellBrowser.Get()).BrowseObject(findFolderPidl.as_ptr(), 0);
            if FAILED_UNEXPECTEDLY!(hr)
            {
                return 0;
            }

            hr = (*this_).GetSearchResultsFolder(pShellBrowser.GetAddressOf(), core::ptr::addr_of_mut!(hwnd), core::ptr::null_mut());
            if FAILED_UNEXPECTEDLY!(hr)
            {
                return 0;
            }
        }

        FreeLocationsHelper.Detach();
        PostMessageW(hwnd, WM_SEARCH_START, 0, pSearchStart.Detach() as LPARAM);

        (*this_).SetSearchInProgress((TRUE) as BOOL);

        return 0;
    }
    pub unsafe fn OnStopButtonClicked(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hwnd: HWND = core::ptr::null_mut();
        let hr: HRESULT = (*this_).GetSearchResultsFolder(core::ptr::null_mut(), core::ptr::addr_of_mut!(hwnd), core::ptr::null_mut());
        if hr >= 0 {
            PostMessageW(hwnd, WM_SEARCH_STOP, 0, 0);
        }

        return 0;
    }
    pub unsafe fn OnLocationEditChange(&mut self, wNotifyCode: WORD, wID: WORD, hWndCtl: HWND, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hComboboxEx: HWND = hWndCtl;
        let mut idx: INT_PTR = CWindow::SendMessageW__1(hComboboxEx, CB_GETCURSEL, 0, 0);
        if idx < 0 {
            return 0;
        }
        let mut item: COMBOBOXEXITEMW = core::mem::zeroed();
        item.mask = CBEIF_LPARAM;
        item.iItem = (idx as i32) as _;
        item.cchTextMax = 0;
        if CWindow::SendMessageW__1(hComboboxEx, CBEM_GETITEMW, 0, core::ptr::addr_of_mut!(item) as LPARAM) == 0
            || GetSpecial(item.lParam as LPITEMIDLIST) != (SPECIAL_BROWSE as u8)
        {
            (*this_).m_RealItemIndex = idx;
            return 0;
        }

        idx = max!((*this_).m_RealItemIndex, 0);
        CWindow::SendMessageW__1(hComboboxEx, CB_SETCURSEL, idx as WPARAM, 0); // Reset to previous item

        let mut bi: BROWSEINFOW = core::mem::zeroed();
        bi.hwndOwner = hComboboxEx;
        bi.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;
        let mut pidl = SHBrowseForFolderW(core::ptr::addr_of_mut!(bi));
        if !pidl.is_null() {
            idx = FindItemInComboEx__T0(hComboboxEx, &mut pidl, ILIsEqual, (TRUE as i32));
            if idx < 0 {
                let mut shfi: SHFILEINFO = core::mem::zeroed();
                if SHGetFileInfoW(pidl as *mut WCHAR, 0, core::ptr::addr_of_mut!(shfi), core::mem::size_of::<SHFILEINFO>() as u32, SHGFI_PIDL | SHGFI_DISPLAYNAME | SHGFI_SYSICONINDEX) != 0 {
                    item.mask = CBEIF_LPARAM | CBEIF_TEXT | CBEIF_SELECTEDIMAGE | CBEIF_IMAGE;
                    item.iItem = -1;
                    item.iSelectedImage = shfi.iIcon;
                    item.iImage = item.iSelectedImage;
                    item.pszText = core::ptr::addr_of_mut!(shfi.szDisplayName) as *mut u16;
                    item.lParam = pidl as LPARAM; // IAddressEditBox takes ownership
                    idx = CWindow::SendMessageW__1(hComboboxEx, CBEM_INSERTITEMW, 0, core::ptr::addr_of_mut!(item) as LPARAM);
                }
            }
            if idx >= 0 {
                CWindow::SendMessageW__1(hComboboxEx, CB_SETCURSEL, idx as WPARAM, 0); // Select the browsed item
            } else {
                SHFree((pidl).cast());
            }
        }
        return 0;
    }
    pub unsafe fn OnSize(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let iWidth: INT = LOWORD!(lParam) as INT;
        let iPadding: INT = 10;

        (CWindow { m_hWnd: (*this_).__base7.GetDlgItem((IDC_SEARCH_LABEL as i32)) }).SetWindowPos(core::ptr::null_mut(), 0, 0, iWidth - iPadding, 40, SWP_NOACTIVATE | SWP_NOCOPYBITS | SWP_NOMOVE | SWP_NOOWNERZORDER | SWP_NOZORDER);

        let mut inputs: [i32; 6] = [(IDC_SEARCH_FILENAME as i32), (IDC_SEARCH_QUERY as i32), (IDC_SEARCH_COMBOBOX as i32), (IDC_SEARCH_BUTTON as i32), (IDC_SEARCH_STOP_BUTTON as i32), (IDC_PROGRESS_BAR as i32)];
        let mut hdwp: HDWP = BeginDeferWindowPos(_countof!(inputs) as i32);
        let mut i: SIZE_T = 0;
        while i < inputs.len() as SIZE_T {
            let mut wnd: CWindow = CWindow { m_hWnd: (*this_).__base7.GetDlgItem(inputs[i as usize]) };
            let mut rect: RECT = core::mem::zeroed();
            wnd.GetWindowRect(core::ptr::addr_of_mut!(rect));
            let mut pt: POINT = POINT { x: rect.left, y: rect.top };
            (*this_).__base7.ScreenToClient(core::ptr::addr_of_mut!(pt));
            hdwp = wnd.DeferWindowPos(hdwp,
                                      HWND_TOP,
                                      iPadding,
                                      pt.y,
                                      iWidth - iPadding * 2,
                                      rect.bottom - rect.top,
                                      SWP_NOZORDER | SWP_NOACTIVATE);
            i += 1;
        }
        EndDeferWindowPos(hdwp);

        return 0;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base7.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).m_pSite = CComPtr::null();
        (*this_).m_RealItemIndex = 0;
        (*this_).m_bVisible = (FALSE as i32);
        {
        }
    }
    pub unsafe fn GetWindow(&mut self, lphwnd: *mut HWND) -> HRESULT {
        let this_: *mut Self = self;
        if lphwnd.is_null() {
            return E_INVALIDARG;
        }
        *lphwnd = (*this_).__base7.m_hWnd;
        return S_OK;
    }
    pub unsafe fn ContextSensitiveHelp(&mut self, fEnterMode: BOOL,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn CloseDW(&mut self, dwReserved: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("CloseDW called\n");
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
        (*this_).m_bVisible = fShow;
        (*this_).__base7.ShowWindow(fShow);
        if fShow != 0 {
            (*this_).TrySetFocus(DISPID_WINDOWSTATECHANGED);
        }
        return S_OK;
    }
    pub unsafe fn GetBandInfo(&mut self, dwBandID: DWORD, dwViewMode: DWORD, pdbi: *mut DESKBANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        if pdbi.is_null() {
            return E_INVALIDARG;
        }

        if ((*pdbi).dwMask & DBIM_MINSIZE) != 0 {
            (*pdbi).ptMinSize.x = 200;
            (*pdbi).ptMinSize.y = 30;
        }

        if ((*pdbi).dwMask & DBIM_MAXSIZE) != 0 {
            (*pdbi).ptMaxSize.y = -1;
        }

        if ((*pdbi).dwMask & DBIM_INTEGRAL) != 0 {
            (*pdbi).ptIntegral.y = 1;
        }

        if ((*pdbi).dwMask & DBIM_ACTUAL) != 0 {
            (*pdbi).ptActual.x = 200;
            (*pdbi).ptActual.y = 30;
        }

        if ((*pdbi).dwMask & DBIM_TITLE) != 0 {
            if LoadStringW(_AtlBaseModule.GetResourceInstance(), IDS_SEARCHLABEL, (*pdbi).wszTitle.as_mut_ptr(), (_countof!((*pdbi).wszTitle)) as i32) == 0 {
                return HRESULT_FROM_WIN32!(GetLastError());
            }
        }

        if ((*pdbi).dwMask & DBIM_MODEFLAGS) != 0 {
            (*pdbi).dwModeFlags = DBIMF_NORMAL | DBIMF_VARIABLEHEIGHT;
        }

        if ((*pdbi).dwMask & DBIM_BKCOLOR) != 0 {
            (*pdbi).dwMask &= !DBIM_BKCOLOR;
        }
        return S_OK;
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        let mut parentWnd: HWND = core::mem::zeroed();

        if pUnkSite == (*this_).m_pSite.Get() {
            return S_OK;
        }

        if pUnkSite.is_null() {
            DestroyWindow((*this_).__base7.m_hWnd); // CDialogImpl::DestroyWindow
            (*this_).__base7.m_hWnd = core::ptr::null_mut();
            return S_OK;
        }

        hr = IUnknown_GetWindow(pUnkSite, core::ptr::addr_of_mut!(parentWnd));
        if !((hr) >= 0) {
            return E_INVALIDARG;
        }

        (*this_).m_pSite.assign(pUnkSite);

        if !(*this_).__base7.m_hWnd.is_null() {
            // Change its parent
            (*this_).__base7.SetParent(parentWnd);
        } else {
            (*this_).Create(parentWnd, 0);
        }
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
    pub unsafe fn UIActivateIO(&mut self, fActivate: BOOL, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        if fActivate != 0 {
            //SetFocus();
            (*this_).__base7.SetActiveWindow();
        }
        // TODO: handle message
        if !lpMsg.is_null() {
            TranslateMessage(lpMsg);
            DispatchMessage(lpMsg);
        }
        return S_OK;
    }
    pub unsafe fn HasFocusIO(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        S_OK
    }
    pub unsafe fn TranslateAcceleratorIO(&mut self, lpMsg: LPMSG) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).__base7.IsDialogMessageW(lpMsg) != 0 {
            return S_OK;
        }

        if ((*lpMsg).hwnd == (*this_).__base7.m_hWnd || (*this_).__base7.IsChild((*lpMsg).hwnd) != 0) {
            TranslateMessage(lpMsg);
            DispatchMessage(lpMsg);
            return S_OK;
        }

        return S_FALSE;
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        if pClassID.is_null() {
            return E_POINTER;
        }
        *pClassID = CLSID_FileSearchBand;
        return S_OK;
    }
    pub unsafe fn IsDirty(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn Load(&mut self, pStm: *mut IStream,
    ) -> HRESULT {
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
    pub unsafe fn GetTypeInfoCount(&mut self, pctinfo: *mut UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetTypeInfo(&mut self, iTInfo: UINT,
        lcid: LCID,
        ppTInfo: *mut *mut ITypeInfo,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetIDsOfNames(&mut self, riid: &IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
        let this_: *mut Self = self;
        UNIMPLEMENTED!();
        return E_NOTIMPL;
    }
    pub unsafe fn Invoke(&mut self, dispIdMember: DISPID, riid: &IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        match (dispIdMember) as u32 {
            DISPID_NAVIGATECOMPLETE2 | DISPID_DOCUMENTCOMPLETE => {
                (*this_).TrySubscribeToSearchEvents();
                (*this_).TrySetFocus(DISPID_NAVIGATECOMPLETE2);

                // Remove the search results folder from the address box
                let mut pDispatch: CComPtr<IDispatch> = CComPtr::new();
                let mut hResult: HRESULT = (*(*this_).m_AddressEditBox.Get()).QueryInterface(&IID_IDispatch, pDispatch.GetAddressOf() as *mut *mut core::ffi::c_void);
                if FAILED_UNEXPECTEDLY!(hResult) {
                    return hResult;
                }
                (*pDispatch.Get()).Invoke(dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
                let mut pShellService: CComPtr<IShellService> = CComPtr::new();
                hResult = (*(*this_).m_AddressEditBox.Get()).QueryInterface(&IID_IShellService, pShellService.GetAddressOf() as *mut *mut core::ffi::c_void);
                if FAILED_UNEXPECTEDLY!(hResult) {
                    return hResult;
                }
                hResult = (*pShellService.Get()).SetOwner(core::ptr::null_mut());
                if FAILED_UNEXPECTEDLY!(hResult) {
                    return hResult;
                }
                let hComboboxEx: HWND = (*this_).__base7.GetDlgItem((IDC_SEARCH_COMBOBOX as i32));
                let count: INT_PTR = CWindow::SendMessageW__1(hComboboxEx, CB_GETCOUNT, 0, 0);
                if count <= 0 {
                    return S_OK;
                }
                let mut item: COMBOBOXEXITEMW = core::mem::zeroed();
                item.mask = CBEIF_LPARAM;
                item.iItem = ((count - 1) as i32) as _;
                CWindow::SendMessageW__1(hComboboxEx, CBEM_GETITEMW, 0, core::ptr::addr_of_mut!(item) as LPARAM);
                if item.lParam == 0 {
                    return S_OK;
                }
                let mut clsid: CLSID = core::mem::zeroed();
                hResult = GetClassOfItem(item.lParam as LPCITEMIDLIST, core::ptr::addr_of_mut!(clsid));
                if (hResult >= 0) && IsEqualGUID!(&(clsid), &(CLSID_FindFolder)) {
                    CWindow::SendMessageW__1(hComboboxEx, CBEM_DELETEITEM, item.iItem as _, 0);
                    CWindow::SendMessageW__1(hComboboxEx, CB_SETCURSEL, 0, 0);
                    // Starting in My Computer is better than just searching the desktop folder
                    let mut pidl: PIDLIST_ABSOLUTE = core::ptr::null_mut();
                    if SHGetSpecialFolderLocation(core::ptr::null_mut(), (CSIDL_DRIVES as i32), core::ptr::addr_of_mut!(pidl)) >= 0 {
                        let idx: INT_PTR = FindItemInComboEx__T0(hComboboxEx, &mut pidl, ILIsEqual, (TRUE as i32));
                        if idx >= 0 {
                            CWindow::SendMessageW__1(hComboboxEx, CB_SETCURSEL, (idx) as WPARAM, 0);
                        }
                        SHFree((pidl).cast());
                    }
                }

                // Remove all non-filesystem items since we currently use FindFirstFile to search
                let mut fFoundBrowse: BOOL = (FALSE) as BOOL;
                item.iItem = 0;
                while CWindow::SendMessageW__1(hComboboxEx, CBEM_GETITEMW, 0, core::ptr::addr_of_mut!(item) as LPARAM) != 0 {
                    'body: {
                        let pidl: LPCITEMIDLIST = item.lParam as LPCITEMIDLIST;
                        let special: BYTE = GetSpecial(pidl);
                        fFoundBrowse |= (special == (SPECIAL_BROWSE as BYTE)) as BOOL;
                        if special != 0 {
                            break 'body;
                        }
                        let fQuery: UINT = SFGAO_FILESYSTEM | SFGAO_FILESYSANCESTOR;
                        let mut shfi: SHFILEINFO = core::mem::zeroed();
                        shfi.dwAttributes = fQuery;
                        if SHGetFileInfoW(pidl as *mut WCHAR, 0, core::ptr::addr_of_mut!(shfi), core::mem::size_of::<SHFILEINFO>() as UINT, SHGFI_PIDL | SHGFI_ATTRIBUTES | SHGFI_ATTR_SPECIFIED) != 0 {
                            if (shfi.dwAttributes & fQuery) == 0 {
                                if CWindow::SendMessageW__1(hComboboxEx, CBEM_DELETEITEM, item.iItem as _, 0) != (CB_ERR as _) {
                                    item.iItem -= 1;
                                }
                            }
                        }
                    }
                    item.iItem += 1;
                }

                // Add our custom Browse item
                if fFoundBrowse == 0 {
                    let mut buf: [WCHAR; 200] = core::mem::zeroed();
                    item.mask = CBEIF_LPARAM | CBEIF_TEXT | CBEIF_INDENT;
                    item.iItem = -(1);
                    item.iIndent = -(2); // Remove space reserved for the non-existing item icon
                    item.lParam = ILClone(core::ptr::addr_of!(g_pidlBrowseDir) as LPCITEMIDLIST) as LPARAM;
                    item.pszText = CPP_COM_WSTR_59A543594151.as_ptr() as PWSTR;
                    // #define IDS_SEARCH_BROWSEITEM 10244 /* shell32 shresdef.h */
                    if LoadStringW(GetModuleHandleW(CPP_COM_WSTR_97829A80D968.as_ptr()), (IDS_SEARCH_BROWSEITEM) as UINT, buf.as_mut_ptr(), (_countof!(buf)) as i32) != 0 {
                        item.pszText = buf.as_mut_ptr();
                    }
                    if item.lParam != 0 {
                        CWindow::SendMessageW__1(hComboboxEx, CBEM_INSERTITEMW, 0, core::ptr::addr_of_mut!(item) as LPARAM);
                    }
                }

                return S_OK;
            }
            DISPID_SEARCHCOMPLETE | DISPID_SEARCHABORT => {
                (*this_).SetSearchInProgress((FALSE) as BOOL);
                (*this_).TrySetFocus(DISPID_SEARCHCOMPLETE);
                return S_OK;
            }
            _ => {
                return E_INVALIDARG;
            }
        }
    }
}

impl SPECIALFINDITEMID {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
