use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_09B2BC9D4394: [WCHAR; 41] = [0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0051, 0x0075, 0x0069, 0x0063, 0x006B, 0x0020, 0x004C, 0x0061, 0x0075, 0x006E, 0x0063, 0x0068, 0x0000];
pub static CPP_COM_WSTR_270E4598E104: [WCHAR; 13] = [0x0062, 0x0072, 0x006F, 0x0077, 0x0073, 0x0065, 0x0075, 0x0069, 0x002E, 0x0064, 0x006C, 0x006C, 0x0000];
pub static CPP_COM_WSTR_3C54CA45E645: [WCHAR; 16] = [0x0043, 0x0068, 0x006F, 0x006F, 0x0073, 0x0065, 0x0020, 0x0061, 0x0020, 0x0066, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_4472BD521797: [WCHAR; 23] = [0x0043, 0x0061, 0x006E, 0x006E, 0x006F, 0x0074, 0x0020, 0x0063, 0x0072, 0x0065, 0x0061, 0x0074, 0x0065, 0x0020, 0x0074, 0x006F, 0x006F, 0x006C, 0x0062, 0x0061, 0x0072, 0x002E, 0x0000];
pub static CPP_COM_WSTR_804899D06140: [WCHAR; 9] = [0x0043, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_809CCE46F705: [WCHAR; 8] = [0x0054, 0x006F, 0x006F, 0x006C, 0x0062, 0x0061, 0x0072, 0x0000];
pub static CPP_COM_WSTR_BF70F2A645AC: [WCHAR; 12] = [0x004D, 0x0065, 0x006E, 0x0075, 0x0054, 0x0065, 0x0078, 0x0074, 0x0050, 0x0055, 0x0049, 0x0000];
pub static CPP_COM_WSTR_E0BB3E0B08C5: [WCHAR; 9] = [0x004D, 0x0065, 0x006E, 0x0075, 0x0054, 0x0065, 0x0078, 0x0074, 0x0000];

use core::ffi::c_void;























#[no_mangle]
pub unsafe extern "system" fn RSHELL_CBandSiteMenu_CreateInstance(riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    return ShellObjectCreatorIid!(CBandSiteMenu, riid, ppv);
}

impl CBandSiteMenu {
    pub unsafe fn _CreateMenuPart(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut wszBandName = [0u16; (MAX_PATH) as _];
        let mut wszBandGUID = [0u16; (MAX_PATH) as _];
        let mut wRegKey = [0u16; (MAX_PATH) as _];
        let mut cBands: UINT = 0;
        // CATID_DeskBand = {00021492-0000-0000-C000-000000000046}
        let mut category: CATID = CATID {
            Data1: 0x00021492,
            Data2: 0x0000,
            Data3: 0x0000,
            Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
        };
        let mut hmenuToolbars: HMENU = core::ptr::null_mut();
        let mut dwRead: DWORD = 0;
        let mut dwDataSize: DWORD = 0;
        let mut pEnumGUID: CComPtr<IEnumGUID> = CComPtr::new();
        let mut hr: HRESULT = 0;

        if !(*this_).m_hmenu.is_null() {
            DestroyMenu((*this_).m_hmenu);
        }

        /* Load the template we will fill in */
        (*this_).m_hmenu = LoadMenuW(
            GetModuleHandleW(CPP_COM_WSTR_270E4598E104.as_ptr()),
            MAKEINTRESOURCEW!(IDM_TASKBAR_TOOLBARS),
        );
        if (*this_).m_hmenu.is_null() {
            return HRESULT_FROM_WIN32!(GetLastError());
        }

        /* Get the handle of the submenu where the available items will be shown */
        hmenuToolbars = GetSubMenu((*this_).m_hmenu, 0);

        /* Create the category enumerator */
        hr = SHEnumClassesOfCategories(
            1,
            core::ptr::addr_of_mut!(category),
            0,
            core::ptr::null_mut(),
            pEnumGUID.GetAddressOf(),
        );
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return hr;
        }

        (*this_).m_ComCatGuids.RemoveAll();

        /* Enumerate the classes in the  CATID_DeskBand category */
        cBands = 0;
        loop {
            loop {
                let mut iter: GUID = core::mem::zeroed();
                (*pEnumGUID.Get()).Next(
                    1,
                    core::ptr::addr_of_mut!(iter),
                    core::ptr::addr_of_mut!(dwRead),
                );
                if dwRead == 0 {
                    break;
                }

                if StringFromGUID2(
                    core::ptr::addr_of!(iter),
                    wszBandGUID.as_mut_ptr(),
                    (MAX_PATH) as INT,
                ) == 0
                {
                    break;
                }

                /* Get the band name */
                StringCchPrintfW!(
                    wRegKey.as_mut_ptr(),
                    MAX_PATH,
                    CPP_COM_WSTR_804899D06140.as_ptr(),
                    wszBandGUID.as_mut_ptr(),
                );
                let mut hKey: HKEY = core::ptr::null_mut();
                if RegOpenKeyExW(
                    HKEY_CLASSES_ROOT,
                    wRegKey.as_ptr(),
                    0,
                    KEY_READ,
                    core::ptr::addr_of_mut!(hKey),
                ) == (ERROR_SUCCESS as i32)
                {
                    hr = SHLoadRegUIStringW(
                        hKey,
                        CPP_COM_WSTR_BF70F2A645AC.as_ptr(),
                        wszBandName.as_mut_ptr(),
                        _countof!(wszBandName),
                    );
                    if FAILED_UNEXPECTEDLY!(hr) != false {
                        hr = SHLoadRegUIStringW(
                            hKey,
                            CPP_COM_WSTR_E0BB3E0B08C5.as_ptr(),
                            wszBandName.as_mut_ptr(),
                            _countof!(wszBandName),
                        );
                        if FAILED_UNEXPECTEDLY!(hr) != false {
                            hr = SHLoadRegUIStringW(
                                hKey,
                                core::ptr::null(),
                                wszBandName.as_mut_ptr(),
                                _countof!(wszBandName),
                            );
                            FAILED_UNEXPECTEDLY!(hr);
                        }
                    }
                    RegCloseKey(hKey);
                } else {
                    dwDataSize = (MAX_PATH * (core::mem::size_of::<u16>()) as u32) as DWORD;
                    SHGetValueW(
                        HKEY_CLASSES_ROOT,
                        wRegKey.as_ptr(),
                        core::ptr::null(),
                        core::ptr::null_mut(),
                        wszBandName.as_mut_ptr() as *mut core::ffi::c_void,
                        core::ptr::addr_of_mut!(dwDataSize),
                    );
                }

                /* Insert it */
                InsertMenu(
                    hmenuToolbars,
                    cBands,
                    MF_BYPOSITION,
                    ((*this_).m_ComCatGuids.GetSize() + FIRST_COMCAT_MENU_ID) as UINT_PTR,
                    wszBandName.as_ptr(),
                );
                (*this_).m_ComCatGuids.Add(iter);
                cBands += 1;

                if !(0 != 0) {
                    break;
                }
            }
            if !(dwRead > 0) {
                break;
            }
        }

        return S_OK;
    }
    pub unsafe fn _CreateNewISFBand(&mut self, hwnd: HWND, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut path: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
        let mut message: [u16; 256] = [0u16; 256];
        let mut bi: BROWSEINFOW = core::mem::zeroed();
        bi.hwndOwner = hwnd;
        bi.pidlRoot = core::ptr::null_mut();
        bi.pszDisplayName = path.as_mut_ptr();

        if LoadStringW(GetModuleHandleW(CPP_COM_WSTR_270E4598E104.as_ptr()), IDS_BROWSEFORNEWTOOLAR, message.as_mut_ptr(), (_countof!(message)) as i32) != 0 {
            bi.lpszTitle = message.as_mut_ptr();
        } else {
            bi.lpszTitle = CPP_COM_WSTR_3C54CA45E645.as_ptr();
        }

        let mut pidlSelected: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        pidlSelected.Attach(SHBrowseForFolderW(core::ptr::addr_of_mut!(bi)));
        if pidlSelected.is_null() {
            return S_FALSE;
        }

        let mut pISFB: CComPtr<IShellFolderBand> = CComPtr::new();
        let mut hr: HRESULT = CISFBand_CreateInstance(core::ptr::addr_of!(IID_IShellFolderBand), pISFB.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        hr = (*pISFB.Get()).InitializeSFB(core::ptr::null_mut(), pidlSelected.Get());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        return (*pISFB.Get()).QueryInterface(riid, ppv);
    }
    pub unsafe fn _GetQLaunchPidl(&mut self, refresh: BOOL) -> LPITEMIDLIST {
        let this_: *mut Self = self;
        if !(*this_).m_QLaunchPidl.is_null() {
            if refresh != 0 {
                (*this_).m_QLaunchPidl.Free();
            } else {
                return (*this_).m_QLaunchPidl.Get();
            }
        }

        let mut buffer: [WCHAR; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
        let hr: HRESULT = SHGetFolderPathAndSubDirW(core::ptr::null_mut(), (CSIDL_APPDATA as i32), core::ptr::null_mut(), 0, CPP_COM_WSTR_09B2BC9D4394.as_ptr(), buffer.as_mut_ptr());
        if FAILED_UNEXPECTEDLY!(hr) {
            return core::ptr::null_mut();
        }

        (*this_).m_QLaunchPidl.Attach(ILCreateFromPathW(buffer.as_ptr()));
        return (*this_).m_QLaunchPidl.Get();
    }
    pub unsafe fn _CreateBuiltInISFBand(&mut self, uID: UINT, riid: &IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
        let mut hr: HRESULT = 0;

        match uID {
            IDM_TASKBAR_TOOLBARS_DESKTOP => {
                {
                    if !(*this_).m_DesktopPidl.is_null() {
                        (*this_).m_DesktopPidl.Free();
                    }

                    hr = SHGetFolderLocation(core::ptr::null_mut(), (CSIDL_DESKTOP as i32), core::ptr::null_mut(), 0, (*this_).m_DesktopPidl.GetAddressOf());
                    if FAILED_UNEXPECTEDLY!(hr) {
                        return hr;
                    }

                    pidl = (*this_).m_DesktopPidl.Get();
                }
            }
            IDM_TASKBAR_TOOLBARS_QUICKLAUNCH => {
                {
                    pidl = (*this_)._GetQLaunchPidl(1);
                }
            }
            _ => {}
        }

        if pidl.is_null() {
            return E_FAIL;
        }

        let mut pISFB: CComPtr<IShellFolderBand> = CComPtr::new();
        hr = CISFBand_CreateInstance(core::ptr::addr_of!(IID_IShellFolderBand), pISFB.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        hr = (*pISFB.Get()).InitializeSFB(core::ptr::null_mut(), pidl);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        /* HACK! We shouldn't pass ISFB_STATE_QLINKSMODE and CISFBand shouldn't handle it! */
        if uID == IDM_TASKBAR_TOOLBARS_QUICKLAUNCH {
            let mut bisfb: BANDINFOSFB = core::mem::zeroed();
            bisfb.dwMask = ISFB_MASK_STATE;
            bisfb.dwStateMask = ISFB_STATE_QLINKSMODE;
            bisfb.dwState = ISFB_STATE_QLINKSMODE;
            (*pISFB.Get()).SetBandInfoSFB(core::ptr::addr_of_mut!(bisfb));
        }

        (*pISFB.Get()).QueryInterface(riid, ppv)
    }
    pub unsafe fn _AddISFBandToMenu(&mut self, hmenu: HMENU, indexMenu: UINT, idCmdFirst: UINT, idCmdLast: UINT, pBand: *mut IUnknown, dwBandID: DWORD, newMenuId: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut psfb: CComPtr<IShellFolderBand> = CComPtr::new();
        let mut hr: HRESULT = (*pBand).QueryInterface(&IID_IShellFolderBand, psfb.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return hr;
        }

        let mut bi: BANDINFOSFB = BANDINFOSFB { dwMask: ISFB_MASK_IDLIST, ..core::mem::zeroed() };
        hr = (*psfb.Get()).GetBandInfoSFB(core::ptr::addr_of_mut!(bi));
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return hr;
        }

        let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::from_raw(bi.pidl);
        if pidl.is_null() {
            return E_OUTOFMEMORY;
        }

        let mut buffer = [0u16; (MAX_PATH) as _];
        hr = if ILGetDisplayNameEx(core::ptr::null_mut(), pidl.Get(), (buffer.as_mut_ptr()).cast(), ILGDN_INFOLDER) != 0 { S_OK } else { E_FAIL };
        if FAILED_UNEXPECTEDLY!(hr) != false {
            return hr;
        }

        let id: UINT = idCmdFirst
            .wrapping_add((*this_).m_ComCatGuids.GetSize() as UINT)
            .wrapping_add((FIRST_COMCAT_MENU_ID as u32))
            .wrapping_add(dwBandID);
        if id >= idCmdLast {
            return E_FAIL;
        }

        *newMenuId = id;
        InsertMenu(hmenu, indexMenu, MF_BYPOSITION, (id) as UINT_PTR, buffer.as_ptr());
        return S_OK;
    }
    pub unsafe fn _GetMenuIdFromISFBand(&mut self, pBand: *mut IUnknown) -> UINT {
        let this_: *mut Self = self;
        let mut psfb: CComPtr<IShellFolderBand> = CComPtr::new();
        let mut hr: HRESULT = (*pBand).QueryInterface(&IID_IShellFolderBand, psfb.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            return UINT_MAX;
        }

        let mut bi: BANDINFOSFB = core::mem::zeroed();
        let _bi_init = ISFB_MASK_IDLIST;
        hr = (*psfb.Get()).GetBandInfoSFB(core::ptr::addr_of_mut!(bi));
        if FAILED_UNEXPECTEDLY!(hr) {
            return UINT_MAX;
        }

        let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::from_raw(bi.pidl);
        if pidl.is_null() {

            return UINT_MAX;
        }

        if (*pidl.Get()).mkid.cb == 0 {
            return IDM_TASKBAR_TOOLBARS_DESKTOP;
        }

        let mut psfDesktop: CComPtr<IShellFolder> = CComPtr::new();
        hr = SHGetDesktopFolder(psfDesktop.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) {
            return UINT_MAX;
        }

        let _QLaunchPidl: LPITEMIDLIST = (*this_)._GetQLaunchPidl(0);
        if _QLaunchPidl.is_null() {
            return UINT_MAX;
        }

        hr = (*psfDesktop.Get()).CompareIDs(0, pidl.Get(), _QLaunchPidl);
        if FAILED_UNEXPECTEDLY!(hr) {
            return UINT_MAX;
        }

        if HRESULT_CODE!(hr) == 0 {
            return IDM_TASKBAR_TOOLBARS_QUICKLAUNCH;
        }

        return UINT_MAX;
    }
    pub unsafe fn _GetBandIdFromClsid(&mut self, pclsid: *mut CLSID) -> UINT {
        let this_: *mut Self = self;
        let mut pBand: CComPtr<IPersist> = CComPtr::new();
        let mut BandCLSID: CLSID = core::mem::zeroed();
        let mut dwBandID: DWORD = 0;
        let mut uBand: UINT = 0;
        loop {
            if !((*(*this_).m_BandSite.Get()).EnumBands(uBand, core::ptr::addr_of_mut!(dwBandID)) >= 0) {
                break;
            }
            'body: {
                if (*(*this_).m_BandSite.Get()).GetBandObject(
                    dwBandID,
                    core::ptr::addr_of!(IID_IPersist),
                    pBand.GetAddressOf() as *mut *mut core::ffi::c_void,
                ) < 0
                {
                    break 'body;
                }

                if FAILED_UNEXPECTEDLY!((*pBand.Get()).GetClassID(core::ptr::addr_of_mut!(BandCLSID))) {
                    break 'body;
                }

                if IsEqualGUID!(core::ptr::addr_of!(*pclsid), core::ptr::addr_of!(BandCLSID)) != false {
                    return dwBandID;
                }
            }
            uBand += 1;
        }

        return UINT_MAX;
    }
    pub unsafe fn _GetBandIdForBuiltinISFBand(&mut self, uID: UINT) -> UINT {
        let this_: *mut Self = self;
        let mut pBand: CComPtr<IPersist> = CComPtr::new();
        let mut BandCLSID: CLSID = core::mem::zeroed();
        let mut dwBandID: DWORD = 0;

        let mut uBand: UINT = 0;
        loop {
            let hrEnum: HRESULT = (*(*this_).m_BandSite.Get()).EnumBands(uBand, core::ptr::addr_of_mut!(dwBandID));
            if !(hrEnum >= 0) {
                break;
            }
            'body: {
                if (*(*this_).m_BandSite.Get()).GetBandObject(
                    dwBandID,
                    core::ptr::addr_of!(IID_IPersist),
                    pBand.GetAddressOf() as *mut *mut core::ffi::c_void,
                ) < 0
                {
                    break 'body;
                }

                if FAILED_UNEXPECTEDLY!((*pBand.Get()).GetClassID(core::ptr::addr_of_mut!(BandCLSID))) {
                    break 'body;
                }

                if IsEqualGUID!(
                    core::ptr::addr_of!(BandCLSID),
                    core::ptr::addr_of!(CLSID_ISFBand),
                ) == false
                {
                    break 'body;
                }

                let menuID: UINT = (*this_)._GetMenuIdFromISFBand(pBand.Get() as *mut IUnknown);
                if menuID == uID {
                    return dwBandID;
                }
            }
            uBand += 1;
        }

        return UINT_MAX;
    }
    pub unsafe fn _ShowToolbarError(&mut self, hRet: HRESULT) -> HRESULT {
        let this_: *mut Self = self;
        let mut szText: [WCHAR; 260] = [0; 260];
        let mut szTitle: [WCHAR; 256] = [0; 256];

        if LoadStringW(GetModuleHandleW(CPP_COM_WSTR_270E4598E104.as_ptr()), IDS_TOOLBAR_ERR_TEXT, szText.as_mut_ptr(), _countof!(szText) as i32) == 0 {
            StringCchCopyW(szText.as_mut_ptr(), _countof!(szText) as usize, CPP_COM_WSTR_4472BD521797.as_ptr());
        }

        if LoadStringW(GetModuleHandleW(CPP_COM_WSTR_270E4598E104.as_ptr()), IDS_TOOLBAR_ERR_TITLE, szTitle.as_mut_ptr(), _countof!(szTitle) as i32) == 0 {
            StringCchCopyW(szTitle.as_mut_ptr(), _countof!(szTitle) as usize, CPP_COM_WSTR_809CCE46F705.as_ptr());
        }

        MessageBoxW(core::ptr::null_mut(), szText.as_ptr(), szTitle.as_ptr(), MB_OK | MB_ICONSTOP | MB_SETFOREGROUND);
        return hRet;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_hmenu = core::ptr::null_mut();
        core::ptr::write(core::ptr::addr_of_mut!((*this_).m_DesktopPidl), CComHeapPtr::new());
        core::ptr::write(core::ptr::addr_of_mut!((*this_).m_QLaunchPidl), CComHeapPtr::new());
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_hmenu.is_null() {
            DestroyMenu((*this_).m_hmenu);
        }

        (*this_).m_BandSite.assign(core::ptr::null_mut());
    }
    pub unsafe fn FinalConstruct(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        S_OK
    }
    pub unsafe fn SetOwner(&mut self, pOwner: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        /* Cache the menu that will be merged every time QueryContextMenu is called */
        (*this_)._CreateMenuPart();

        return (*pOwner).QueryInterface(&IID_IBandSite, (*this_).m_BandSite.GetAddressOf() as *mut *mut core::ffi::c_void);
    }
    pub unsafe fn QueryContextMenu(&mut self, hmenu: HMENU, indexMenu: UINT, idCmdFirst: UINT, idCmdLast: UINT, uFlags: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut pBand: CComPtr<IPersist> = CComPtr::new();
        let mut BandCLSID: CLSID = core::mem::zeroed();
        let mut dwBandID: DWORD = 0; // C++: uninitialized, EnumBands' out parameter
        let mut idMax: UINT;

        /* First Merge the menu with the available bands */
        idMax = Shell_MergeMenus(hmenu, (*this_).m_hmenu, indexMenu, idCmdFirst, idCmdLast, MM_DONTREMOVESEPS | MM_SUBMENUSHAVEIDS);

        let hmenuToolbars: HMENU = GetSubMenu(hmenu, (indexMenu) as i32);

        /* Enumerate all present bands and mark them as checked in the menu */
        let mut uBand: UINT = 0;
        while ((*(*this_).m_BandSite.Get()).EnumBands(uBand, &mut dwBandID) >= 0) {
            'body: {
                if ((*(*this_).m_BandSite.Get()).GetBandObject(dwBandID, &IID_IPersist, pBand.GetAddressOf() as *mut *mut core::ffi::c_void) < 0) {
                    break 'body;
                }

                if FAILED_UNEXPECTEDLY!((*pBand.Get()).GetClassID(&mut BandCLSID)) {
                    break 'body;
                }

                let mut menuID: UINT;
                if IsEqualGUID!(&BandCLSID, &CLSID_ISFBand) {
                    menuID = (*this_)._GetMenuIdFromISFBand(pBand.Get() as *mut IUnknown);
                    if menuID == UINT_MAX {
                        let mut hr: HRESULT;
                        hr = (*this_)._AddISFBandToMenu(hmenuToolbars, 0, idCmdFirst, idCmdLast, pBand.Get() as *mut IUnknown, dwBandID, &mut menuID);
                        if (hr >= 0) && menuID > idMax {
                            idMax = menuID;
                        }
                        menuID -= idCmdFirst;
                    }
                } else {
                    let i: i32 = (*this_).m_ComCatGuids.FindWith(&BandCLSID, |a, b| IsEqualGUID!(a, b) != false); // GUID's operator==
                    menuID = if i == -1 { UINT_MAX } else { (i + FIRST_COMCAT_MENU_ID) as UINT };
                }

                if menuID != UINT_MAX {
                    CheckMenuItem(hmenuToolbars, menuID + idCmdFirst, MF_CHECKED);
                }
            }
            uBand += 1;
        }

        return MAKE_HRESULT!(SEVERITY_SUCCESS, 0, ((idMax - idCmdFirst + 1) as USHORT));
    }
    pub unsafe fn InvokeCommand(&mut self, lpici: LPCMINVOKECOMMANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        let mut hRet: HRESULT = 0;
        let mut dwBandID: DWORD = 0;

        /* FIXME: do we need to handle this and how? */
        if HIWORD!((*lpici).lpVerb as usize) != 0 {
            return E_FAIL;
        }

        let uID: UINT = LOWORD!((*lpici).lpVerb as usize) as UINT;
        if uID == IDM_TASKBAR_TOOLBARS_NEW {
            let mut pDeskBand: CComPtr<IDeskBand> = CComPtr::new();
            hRet = (*this_)._CreateNewISFBand((*lpici).hwnd, &IID_IDeskBand, pDeskBand.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hRet) {
                return hRet;
            }

            hRet = (*(*this_).m_BandSite.Get()).AddBand((pDeskBand.Get()).cast());
            if FAILED_UNEXPECTEDLY!(hRet) {
                return hRet;
            }

            return S_OK;
        } else if uID > ((*this_).m_ComCatGuids.GetSize() as UINT) + (FIRST_COMCAT_MENU_ID as u32) {
            dwBandID = uID - (((*this_).m_ComCatGuids.GetSize() + FIRST_COMCAT_MENU_ID) as UINT);

            (*(*this_).m_BandSite.Get()).RemoveBand(dwBandID);

            return S_OK;
        } else if uID == IDM_TASKBAR_TOOLBARS_DESKTOP || uID == IDM_TASKBAR_TOOLBARS_QUICKLAUNCH {
            dwBandID = (*this_)._GetBandIdForBuiltinISFBand(uID);
            if dwBandID != UINT_MAX {
                (*(*this_).m_BandSite.Get()).RemoveBand(dwBandID);
            } else {
                let mut pDeskBand: CComPtr<IDeskBand> = CComPtr::new();
                hRet = (*this_)._CreateBuiltInISFBand(uID, &IID_IDeskBand, pDeskBand.GetAddressOf() as *mut *mut core::ffi::c_void);
                if FAILED_UNEXPECTEDLY!(hRet) {
                    return (*this_)._ShowToolbarError(hRet);
                }

                hRet = (*(*this_).m_BandSite.Get()).AddBand((pDeskBand.Get()).cast());
                if FAILED_UNEXPECTEDLY!(hRet) {
                    return (*this_)._ShowToolbarError(hRet);
                }
            }
            return S_OK;
        }

        /* Get the GUID of the item that was clicked */
        let pguidToolbar: *mut GUID = (*this_).m_ComCatGuids.GetAt((uID - (FIRST_COMCAT_MENU_ID as UINT)) as i32);
        if pguidToolbar.is_null() {
            return E_FAIL;
        }

        /* Try to find if a band with a guid is present. If it is, remove it and return */
        dwBandID = (*this_)._GetBandIdFromClsid(pguidToolbar);
        if dwBandID != UINT_MAX {
            /* We found it, remove it */
            (*(*this_).m_BandSite.Get()).RemoveBand(dwBandID);
        } else {
            /* It is not present. Add it. */
            let mut pDeskBand: CComPtr<IDeskBand> = CComPtr::new();
            hRet = CoCreateInstance(pguidToolbar, core::ptr::null_mut(), CLSCTX_INPROC_SERVER, &IID_IDeskBand, pDeskBand.GetAddressOf() as *mut *mut core::ffi::c_void);
            if FAILED_UNEXPECTEDLY!(hRet) {
                return hRet;
            }

            hRet = (*(*this_).m_BandSite.Get()).AddBand((pDeskBand.Get()).cast());
            if FAILED_UNEXPECTEDLY!(hRet) {
                return hRet;
            }
        }

        return S_OK;
    }
    pub unsafe fn GetCommandString(&mut self, idCmd: UINT_PTR,
        uType: UINT,
        pwReserved: *mut UINT,
        pszName: LPSTR,
        cchMax: UINT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // FIXME("CBandSiteMenu::GetCommandString is UNIMPLEMENTED (%p, %p, %u, %p, %p, %u)\n", this_, idCmd, uType, pwReserved, pszName, cchMax);
        E_NOTIMPL
    }
    pub unsafe fn HandleMenuMsg(&mut self, uMsg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // FIXME("CBandSiteMenu::HandleMenuMsg is UNIMPLEMENTED (%p, %u, %p, %p)\n", this_, uMsg, wParam, lParam);
        E_NOTIMPL
    }
    pub unsafe fn HandleMenuMsg2(&mut self, uMsg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
        plResult: *mut LRESULT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // FIXME("CBandSiteMenu::HandleMenuMsg2 is UNIMPLEMENTED(%p, %u, %p, %p, %p)\n", this_, uMsg, wParam, lParam, plResult);
        E_NOTIMPL
    }
}
