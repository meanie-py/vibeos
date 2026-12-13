use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];

use core::ffi::c_void;












































impl CAddressEditBox {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        // `fCombobox(WC_COMBOBOXEXW, this), fEditWindow(WC_EDITW, this)`: contained windows
        // routed to this object's message map (id 0). Written in place: the struct is zeroed
        // storage, and atl_rust's CContainedWindow has no destructor to run on it.
        core::ptr::write(core::ptr::addr_of_mut!((*this_).fCombobox), CContainedWindow::new(WC_COMBOBOXEXW.as_ptr(), this_, 0));
        core::ptr::write(core::ptr::addr_of_mut!((*this_).fEditWindow), CContainedWindow::new(WC_EDITW.as_ptr(), this_, 0));
        (*this_).fSite = CComPtr::null();
    }
    pub unsafe fn PopulateComboBox(&mut self, pidlCurrent: LPITEMIDLIST) {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
        let mut indent: i32 = 0;
        let mut index: i32;

        index = (CWindow::SendMessageW__1((*this_).hComboBoxEx, CB_GETCOUNT, 0, 0)) as i32;
        let mut i: i32 = 0;
        while i < index {
            CWindow::SendMessageW__1((*this_).hComboBoxEx, CBEM_DELETEITEM, (i) as WPARAM, 0);
            i += 1;
        }
        CWindow::SendMessageW__1((*this_).hComboBoxEx, CB_RESETCONTENT, 0, 0);

        /* Calculate the indent level. No need to clone the pidl */
        pidl = pidlCurrent;
        loop {
            if (*pidl).mkid.cb == 0 {
                break;
            }
            pidl = ILGetNext(pidl);
            indent += 1;
            if pidl.is_null() {
                break;
            }
        }
        index = indent;

        /* Add every id from the pidl in the combo box */
        pidl = ILClone(pidlCurrent);
        loop {
            (*this_).AddComboBoxItem(pidl, 0, index);
            ILRemoveLastID(pidl);
            index -= 1;
            if !(index >= 0) {
                break;
            }
        }
        ILFree(pidl);

        /* Add the items of the desktop */
        (*this_).FillOneLevel(0, 1, indent);

        /* Add the items of My Computer */
        hr = SHGetSpecialFolderLocation(core::ptr::null_mut(), (CSIDL_DRIVES as i32), core::ptr::addr_of_mut!(pidl));
        if FAILED_UNEXPECTEDLY!(hr) {
            return;
        }

        let mut i: LPITEMIDLIST = (*this_).GetItemData(0);
        while !i.is_null() {
            if ILIsEqual(i, pidl) != 0 {
                (*this_).FillOneLevel(index, 2, indent);
                break;
            }
            index += 1;
            i = (*this_).GetItemData(index);
        }
        ILFree(pidl);
    }
    pub unsafe fn AddComboBoxItem(&mut self, pidl: LPITEMIDLIST, index: i32, indent: i32) {
        let this_: *mut Self = self;
        let mut hr: HRESULT = 0;
        let mut buf: [u16; 4096] = [0u16; 4096];

        let mut pidlChild: LPCITEMIDLIST = core::ptr::null();
        let mut sf: CComPtr<IShellFolder> = CComPtr::new();
        hr = SHBindToParent(pidl, &IID_IShellFolder as *const IID, sf.GetAddressOf() as *mut *mut core::ffi::c_void, core::ptr::addr_of_mut!(pidlChild));
        if FAILED_UNEXPECTEDLY!(hr) {
            return;
        }

        let mut strret: STRRET = core::mem::zeroed();
        hr = (*sf.Get()).GetDisplayNameOf(pidlChild, SHGDN_FORADDRESSBAR, core::ptr::addr_of_mut!(strret));
        if FAILED_UNEXPECTEDLY!(hr) {
            return;
        }

        hr = StrRetToBufW(core::ptr::addr_of_mut!(strret), pidlChild, buf.as_mut_ptr(), 4095);
        if FAILED_UNEXPECTEDLY!(hr) {
            return;
        }

        let mut item: COMBOBOXEXITEMW = core::mem::zeroed();
        item.mask = CBEIF_LPARAM | CBEIF_INDENT | CBEIF_SELECTEDIMAGE | CBEIF_IMAGE | CBEIF_TEXT;
        item.iImage = SHMapPIDLToSystemImageListIndex(sf.Get(), pidlChild, core::ptr::addr_of_mut!(item.iSelectedImage));
        item.pszText = buf.as_mut_ptr();
        item.lParam = (ILClone(pidl)) as LPARAM;
        item.iIndent = indent;
        item.iItem = (index) as _;
        CWindow::SendMessageW__1((*this_).hComboBoxEx, CBEM_INSERTITEMW, 0, core::ptr::addr_of_mut!(item) as LPARAM);
    }
    pub unsafe fn FillOneLevel(&mut self, index: i32, levelIndent: i32, indent: i32) {
        let this_: *mut Self = self;
        let mut hr: HRESULT = 0;
        let mut numObj: ULONG = 0;
        let mut count: i32;
        let mut pidl: LPITEMIDLIST;
        let mut pidl2: LPITEMIDLIST;
        let mut pidl3: LPITEMIDLIST = core::ptr::null_mut();
        let mut pidl4: LPITEMIDLIST = core::ptr::null_mut();

        count = index + 1;
        pidl = (*this_).GetItemData(index);
        pidl2 = (*this_).GetItemData(count);
        if !pidl.is_null() {
            let mut psfDesktop: CComPtr<IShellFolder> = CComPtr::new();
            let mut psfItem: CComPtr<IShellFolder> = CComPtr::new();

            hr = SHGetDesktopFolder(psfDesktop.GetAddressOf());
            if FAILED_UNEXPECTEDLY!(hr) {
                return;
            }

            if (*pidl).mkid.cb == 0 {
                psfItem.assign(psfDesktop.Get());
            } else {
                hr = (*psfDesktop.Get()).BindToObject(
                    pidl,
                    core::ptr::null_mut(),
                    &IID_IShellFolder,
                    psfItem.GetAddressOf() as *mut *mut core::ffi::c_void,
                );
                if FAILED_UNEXPECTEDLY!(hr) {
                    return;
                }
            }

            let mut pEnumIDList: CComPtr<IEnumIDList> = CComPtr::new();
            hr = (*psfItem.Get()).EnumObjects(
                core::ptr::null_mut(),
                SHCONTF_FOLDERS | SHCONTF_INCLUDEHIDDEN,
                pEnumIDList.GetAddressOf(),
            );
            if FAILED_UNEXPECTEDLY!(hr) {
                return;
            }

            loop {
                hr = (*pEnumIDList.Get()).Next(
                    1,
                    core::ptr::addr_of_mut!(pidl3),
                    core::ptr::addr_of_mut!(numObj),
                );
                if hr != S_OK || numObj == 0 {
                    break;
                }

                pidl4 = ILCombine(pidl, pidl3);
                if !pidl2.is_null() && ILIsEqual(pidl4, pidl2) != 0 {
                    count += indent - levelIndent;
                } else {
                    (*this_).AddComboBoxItem(pidl4, count, levelIndent);
                }
                count += 1;
                ILFree(pidl3);
                ILFree(pidl4);
            }
        }
    }
    pub unsafe fn GetItemData(&mut self, index: i32) -> LPITEMIDLIST {
        let this_: *mut Self = self;
        let mut item: COMBOBOXEXITEMW = core::mem::zeroed();

        memset(core::ptr::addr_of_mut!(item) as *mut core::ffi::c_void, 0, core::mem::size_of::<COMBOBOXEXITEMW>());
        item.mask = CBEIF_LPARAM;
        item.iItem = (index) as _;
        CWindow::SendMessageW__1((*this_).hComboBoxEx, CBEM_GETITEMW, 0, core::ptr::addr_of_mut!(item) as LPARAM);
        return item.lParam as *mut ITEMIDLIST;
    }
    pub unsafe fn ShowFileNotFoundError(&mut self, hRet: HRESULT) -> HRESULT {
        let this_: *mut Self = self;
        let mut input: CComHeapPtr<WCHAR> = CComHeapPtr::new();
        if (*this_).GetComboBoxText(&mut input) == 0 {
            return E_FAIL;
        }

        ShellMessageBoxW(_AtlBaseModule.GetResourceInstance(), (&(*this_).fCombobox).m_hWnd, MAKEINTRESOURCEW!(IDS_PARSE_ADDR_ERR_TEXT), MAKEINTRESOURCEW!(IDS_PARSE_ADDR_ERR_TITLE), MB_OK | MB_ICONERROR, input.Get());

        return hRet;
    }
    pub unsafe fn GetAbsolutePidl(&mut self, pAbsolutePIDL: *mut PIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        let mut isb: CComPtr<IBrowserService> = CComPtr::new();
        let mut hr: HRESULT = IUnknown_QueryService(
            (*this_).fSite.Get(),
            core::ptr::addr_of!(SID_STopLevelBrowser),
            core::ptr::addr_of!(IID_IBrowserService),
            isb.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        hr = (*isb.Get()).GetPidl(pAbsolutePIDL);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        return S_OK;
    }
    pub unsafe fn ExecuteCommandLine(&mut self) -> BOOL {
        let this_: *mut Self = self;
        /* Get command line */
        let mut pszCmdLine: CComHeapPtr<WCHAR> = CComHeapPtr::new();
        if (*this_).GetComboBoxText(&mut pszCmdLine) == 0 {
            return (FALSE) as BOOL;
        }

        /* Split 1st parameter from trailing arguments */
        let args: PWCHAR = PathGetArgsW(pszCmdLine.Get());
        PathRemoveArgsW(pszCmdLine.Get());

        PathUnquoteSpacesW(pszCmdLine.Get()); /* Unquote the 1st parameter */

        /* Get ready for execution */
        let mut info: SHELLEXECUTEINFOW = SHELLEXECUTEINFOW {
            cbSize: core::mem::size_of::<SHELLEXECUTEINFOW>() as DWORD,
            fMask: SEE_MASK_FLAG_NO_UI,
            hwnd: (*this_).__base0.m_hWnd,
            ..core::mem::zeroed()
        };
        info.lpFile = pszCmdLine.Get();
        info.lpParameters = args;
        info.nShow = (SW_SHOWNORMAL as i32);

        /* Set current directory */
        let mut dir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _]; // L""
        let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        if (*this_).GetAbsolutePidl(pidl.GetAddressOf()) >= 0 {
            if SHGetPathFromIDListW(pidl.Get(), dir.as_mut_ptr()) != 0
                && PathIsDirectoryW(dir.as_mut_ptr()) != 0
            {
                info.lpDirectory = dir.as_ptr();
            }
        }

        if ShellExecuteExW(core::ptr::addr_of_mut!(info)) == 0 {
            /* Execute! */
            return (FALSE) as BOOL;
        }

        (*this_).RefreshAddress();
        return (TRUE) as BOOL;
    }
    pub unsafe fn GetComboBoxText(&mut self, pszText: &mut CComHeapPtr<WCHAR>) -> BOOL {
        let this_: *mut Self = self;
        pszText.Free();
        let cchMax: INT = (*this_).fCombobox.GetWindowTextLengthW() + core::mem::size_of_val(&UNICODE_NULL) as INT;
        if pszText.Allocate(cchMax as usize) == 0 {
            return (FALSE) as BOOL;
        }
        return (*this_).fCombobox.GetWindowTextW__0(pszText.op_to_LPWSTR(), cchMax);
    }
    pub unsafe fn RefreshAddress(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        /* Get the current pidl of the browser */
        let mut absolutePIDL: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        let mut hr: HRESULT = (*this_).GetAbsolutePidl(absolutePIDL.put());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        /* Fill the combobox */
        ATLASSERT!(!absolutePIDL.is_null());
        (*this_).PopulateComboBox(absolutePIDL.Get());

        /* Get pShellFolder and pidlChild */
        let mut pShellFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlChild: PCITEMID_CHILD = core::ptr::null_mut();
        hr = SHBindToParent(
            absolutePIDL.Get(),
            &IID_IShellFolder,
            pShellFolder.GetAddressOf() as *mut *mut core::ffi::c_void,
            &mut pidlChild as *mut _,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        /* Get ready to set the displayed item */
        let mut item: COMBOBOXEXITEMW = core::mem::zeroed();
        item.mask = CBEIF_IMAGE | CBEIF_SELECTEDIMAGE | CBEIF_TEXT | CBEIF_LPARAM;
        item.iItem = -1; /* -1 to specify the displayed item */
        item.iImage = SHMapPIDLToSystemImageListIndex(
            pShellFolder.Get(),
            pidlChild,
            &mut item.iSelectedImage,
        );

        /* Set the path if filesystem; otherwise use the name */
        let mut szPathOrName: [WCHAR; (MAX_PATH) as _] = core::mem::zeroed();
        let mut flags: SHGDNF = SHGDN_FORADDRESSBAR;
        if gCabinetState.fFullPathAddress != 0 {
            flags |= SHGDN_FORPARSING;
        }

        if (IEGetNameAndFlags(
            absolutePIDL.Get(),
            flags,
            szPathOrName.as_mut_ptr(),
            _countof!(szPathOrName),
            core::ptr::null_mut(),
        )) >= 0
        {
            item.pszText = szPathOrName.as_mut_ptr();
        }

        /* Ownership of absolutePIDL will be moved to fCombobox. See CBEN_DELETEITEM */
        item.lParam = absolutePIDL.Detach() as LPARAM;

        (*this_).fCombobox.SendMessageW__0(
            CBEM_SETITEM as UINT,
            0,
            &mut item as *mut _ as LPARAM,
        ); /* Set it! */
        return S_OK;
    }
    pub unsafe fn SetOwner(&mut self, pOwner: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        if pOwner.is_null() {
            let mut browserService: CComPtr<IBrowserService> = CComPtr::new();
            let hResult: HRESULT = IUnknown_QueryService((*this_).fSite.Get(), &SID_SShellBrowser, &IID_IBrowserService, browserService.GetAddressOf() as *mut *mut core::ffi::c_void);
            if hResult >= 0 {
                AtlUnadvise(browserService.Get() as *mut IUnknown, &DIID_DWebBrowserEvents, (*this_).fAdviseCookie);
            }
            (*this_).fSite = CComPtr::null();
        }
        // connect to browser connection point
        return 0;
    }
    pub unsafe fn FileSysChange(&mut self, param8: i32,
        paramC: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Refresh(&mut self, param8: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Init(&mut self, comboboxEx: HWND, editControl: HWND, param14: i32, param18: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut browserService: CComPtr<IBrowserService> = CComPtr::new();

        (*this_).fCombobox.SubclassWindow(comboboxEx);
        (*this_).fEditWindow.SubclassWindow(editControl);
        (*this_).fSite.assign(param18);
        (*this_).hComboBoxEx = comboboxEx;

        SHAutoComplete((&(*this_).fEditWindow).m_hWnd, SHACF_FILESYSTEM | SHACF_URLALL | SHACF_USETAB);

        // take advice to watch events
        let mut hResult: HRESULT = IUnknown_QueryService(param18, &IID_IShellBrowser, &IID_IBrowserService, browserService.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hResult >= 0
        {
            hResult = AtlAdvise(browserService.Get(), core::ptr::addr_of_mut!((*this_).__base4) as *mut IDispatch, &DIID_DWebBrowserEvents, core::ptr::addr_of_mut!((*this_).fAdviseCookie));
        }

        return hResult;
    }
    pub unsafe fn SetCurrentDir(&mut self, pszPath: PCWSTR) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_pidlLastParsed.Free();
        (*this_).m_pidlLastParsed.Attach(ILCreateFromPathW(pszPath) as *mut ITEMIDLIST_ABSOLUTE);
        return if !(*this_).m_pidlLastParsed.is_null() { S_OK } else { E_OUTOFMEMORY };
    }
    pub unsafe fn ParseNow(&mut self, paramC: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut eaten: ULONG = 0;
        let mut attributes: ULONG = 0;
        let mut pidlCurrent: CComHeapPtr<ITEMIDLIST_ABSOLUTE> = CComHeapPtr::new();
        let mut pidlRelative: CComHeapPtr<ITEMIDLIST_RELATIVE> = CComHeapPtr::new();
        let mut psfCurrent: CComPtr<IShellFolder> = CComPtr::new();
        let mut hr: HRESULT = 0;

        (*this_).m_pidlLastParsed.Free();

        let mut pbs: CComPtr<IBrowserService> = CComPtr::new();
        hr = IUnknown_QueryService(
            (*this_).fSite.Get(),
            &IID_IShellBrowser,
            &IID_IBrowserService,
            pbs.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut topLevelWindow: HWND = core::ptr::null_mut();
        hr = IUnknown_GetWindow(pbs.Get() as *mut IUnknown, &mut topLevelWindow);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        /* Get the path to browse and expand it if needed */
        let mut input: CComHeapPtr<WCHAR> = CComHeapPtr::new();
        let mut address: CComHeapPtr<WCHAR> = CComHeapPtr::new();
        if (*this_).GetComboBoxText(&mut input) == 0 {
            return E_FAIL;
        }

        let mut addressLength: INT = if !wcschr(input.as_ptr(), 0x0025u16).is_null() {
            SHExpandEnvironmentStringsW(input.as_ptr(), core::ptr::null_mut(), 0) as INT
        } else {
            0
        };
        if addressLength <= 0
            || address.Allocate((addressLength + 1) as usize) == 0
            || SHExpandEnvironmentStringsW(input.as_ptr(), address.as_ptr(), addressLength as u32) == 0
        {
            address.Free();
            address.Attach(input.Detach());
        }

        /* Try to parse a relative path and if it fails, try to browse an absolute path */
        let mut psfDesktop: CComPtr<IShellFolder> = CComPtr::new();
        hr = SHGetDesktopFolder((psfDesktop.GetAddressOf() as *mut *mut core::ffi::c_void).cast());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        'parseabsolute: {
            hr = (*pbs.Get()).GetPidl(pidlCurrent.GetAddressOf());
            if FAILED_UNEXPECTEDLY!(hr) {
                break 'parseabsolute;
            }

            if (*pidlCurrent.Get()).mkid.cb == 0 {
                psfCurrent.assign(psfDesktop.Get());
            } else {
                hr = (*psfDesktop.Get()).BindToObject(
                    pidlCurrent.Get(),
                    core::ptr::null_mut(),
                    &IID_IShellFolder,
                    psfCurrent.GetAddressOf() as *mut *mut core::ffi::c_void,
                );
                if FAILED_UNEXPECTEDLY!(hr) {
                    break 'parseabsolute;
                }

                ATLASSERT!(!address.is_null() && *address.as_ptr().add(0 as usize) != 0);

                let mut szPath: [u16; MAX_PATH as usize] = [0u16; MAX_PATH as usize];
                let mut szFullPath: [u16; MAX_PATH as usize] = [0u16; MAX_PATH as usize];
                if SHGetPathFromIDListW(pidlCurrent.Get(), szPath.as_mut_ptr()) != 0 {
                    // File-system?
                    if PathIsRelativeW(address.as_ptr()) != 0 {
                        // Relative path?
                        PathAppendW(szPath.as_mut_ptr(), address.as_ptr());
                        if GetFullPathNameW(
                            szPath.as_ptr(),
                            _countof!(szFullPath) as u32,
                            szFullPath.as_mut_ptr(),
                            core::ptr::null_mut(),
                        ) != 0
                        {
                            address.Free();
                            SHStrDupW(szFullPath.as_ptr(), address.GetAddressOf());
                        }
                    } else if *address.as_ptr().add(0 as usize) == 0x005Cu16
                        && *address.as_ptr().add(1 as usize) != 0x005Cu16
                    {
                        // Drive letter omitted?
                        // GetFullPathNameW won't resolve drive letter
                        let iDrive: INT = PathGetDriveNumberW(szPath.as_ptr()) as INT;
                        if iDrive >= 0 {
                            PathBuildRootW(szPath.as_mut_ptr(), iDrive);
                            PathAppendW(
                                szPath.as_mut_ptr(),
                                address.as_ptr().add(1 as usize),
                            );
                            if GetFullPathNameW(
                                szPath.as_ptr(),
                                _countof!(szFullPath) as u32,
                                szFullPath.as_mut_ptr(),
                                core::ptr::null_mut(),
                            ) != 0
                            {
                                address.Free();
                                SHStrDupW(szFullPath.as_ptr(), address.GetAddressOf());
                            }
                        }
                    } else if !StrChrW(address.as_ptr(), 0x002Eu16).is_null()
                        && PathFileExistsW(address.as_ptr()) != 0
                    {
                        // Trailing relative path?
                        if GetFullPathNameW(
                            address.as_ptr(),
                            _countof!(szFullPath) as u32,
                            szFullPath.as_mut_ptr(),
                            core::ptr::null_mut(),
                        ) != 0
                        {
                            address.Free();
                            SHStrDupW(szFullPath.as_ptr(), address.GetAddressOf());
                        }
                    }
                }
            }

            hr = (*psfCurrent.Get()).ParseDisplayName(
                topLevelWindow,
                core::ptr::null_mut(),
                address.as_ptr(),
                core::ptr::addr_of_mut!(eaten),
                pidlRelative.GetAddressOf(),
                core::ptr::addr_of_mut!(attributes),
            );
            if hr >= 0 {
                (*this_).m_pidlLastParsed.Attach(ILCombine(pidlCurrent.Get(), pidlRelative.Get()));
                return S_OK;
            }
        }

        /* We couldn't parse a relative path, attempt to parse an absolute path */
        hr = (*psfDesktop.Get()).ParseDisplayName(
            topLevelWindow,
            core::ptr::null_mut(),
            address.as_ptr(),
            core::ptr::addr_of_mut!(eaten),
            (*this_).m_pidlLastParsed.GetAddressOf(),
            core::ptr::addr_of_mut!(attributes),
        );
        return hr;
    }
    pub unsafe fn Execute(&mut self, paramC: i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut bParsedForExec: BOOL = (FALSE) as BOOL;
        let mut hr: HRESULT = 0;

        /*
         * Parse the path if it wasn't parsed
         */
        if (*this_).m_pidlLastParsed.as_ptr().is_null() {
            hr = (*this_).ParseNow(0);

            /* If the destination path doesn't exist then display an error message */
            if hr == HRESULT_FROM_WIN32!(ERROR_INVALID_DRIVE) || hr == HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND) {
                if (*this_).ExecuteCommandLine() != 0 {
                    return S_OK;
                }

                return (*this_).ShowFileNotFoundError(hr);
            }

            if (*this_).m_pidlLastParsed.as_ptr().is_null() {
                return E_FAIL;
            }

            bParsedForExec = (TRUE) as BOOL;
        }

        /*
         * Get the IShellBrowser and IBrowserService interfaces of the shell browser
         */
        let mut pisb: CComPtr<IShellBrowser> = CComPtr::new();
        hr = IUnknown_QueryService(
            (*this_).fSite.Get() as *mut IUnknown,
            &SID_SShellBrowser,
            &IID_IShellBrowser,
            pisb.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        /*
         * Get the current pidl of the shellbrowser and check if it is the same with the parsed one
         */
        let mut pidl: PIDLIST_ABSOLUTE = core::ptr::null_mut();
        hr = (*this_).GetAbsolutePidl(core::ptr::addr_of_mut!(pidl));
        if FAILED_UNEXPECTEDLY!(hr) {
            (*this_).m_pidlLastParsed.Free();
            return hr;
        }

        let bEqual: BOOL = ILIsEqual(pidl, (*this_).m_pidlLastParsed.as_ptr());
        ILFree(pidl);
        if bEqual != 0 {
            (*this_).m_pidlLastParsed.Free();
            return S_OK;
        }

        /*
         * Attempt to browse to the parsed pidl
         */
        hr = (*pisb.Get()).BrowseObject(
            (*this_).m_pidlLastParsed.as_ptr(),
            SBSP_SAMEBROWSER | SBSP_ABSOLUTE,
        );
        if hr >= 0 {
            return hr;
        }

        /*
         * Browsing to the pidl failed so it's not a folder. So invoke its default command.
         */
        let mut hWnd: HWND = core::ptr::null_mut();
        if IUnknown_GetWindow(pisb.Get() as *mut IUnknown, core::ptr::addr_of_mut!(hWnd)) < 0 {
            hWnd = core::ptr::null_mut();
        }

        let mut pidlChild: *const ITEMIDLIST = core::ptr::null();
        let mut sf: CComPtr<IShellFolder> = CComPtr::new();
        hr = SHBindToParent(
            (*this_).m_pidlLastParsed.as_ptr(),
            &IID_IShellFolder,
            sf.GetAddressOf() as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(pidlChild),
        );
        if hr >= 0 {
            hr = SHInvokeDefaultCommand(hWnd, sf.Get(), pidlChild);
        }

        if bParsedForExec != 0 {
            (*this_).m_pidlLastParsed.Free(); // Throw away the non-folder item we just parsed
        }

        (*this_).RefreshAddress(); // Set the address back to a valid folder
        return hr;
    }
    pub unsafe fn Save__0(&mut self, paramC: i32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn OnWinEvent(&mut self, hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, theResult: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        let hdr: LPNMHDR;

        if !theResult.is_null() {
            *theResult = 0 as LRESULT;
        }

        match uMsg {
            WM_COMMAND => {
                if HIWORD!(wParam) == (CBN_SELCHANGE as u16) && (*this_).fCombobox.op_to_HWND() == lParam as HWND {
                    let iItem: i32 = (*this_).fCombobox.SendMessageW__0(CB_GETCURSEL, 0, 0) as i32;
                    let pidl: PIDLIST_ABSOLUTE =
                        (*this_).fCombobox.SendMessageW__0(CB_GETITEMDATA, iItem as WPARAM, 0) as PIDLIST_ABSOLUTE;
                    (*this_).m_pidlLastParsed.Free();
                    if !pidl.is_null() {
                        (*this_).m_pidlLastParsed.Attach(ILClone(pidl));
                    }

                    (*this_).Execute(0);
                }
            }
            WM_NOTIFY => {
                hdr = lParam as LPNMHDR;
                if (*hdr).code == CBEN_ENDEDIT {
                    let endEdit: *mut NMCBEENDEDITW = lParam as *mut NMCBEENDEDITW;
                    if (*endEdit).iWhy == (CBENF_RETURN as i32) {
                        (*this_).Execute(0);
                    } else if (*endEdit).iWhy == (CBENF_ESCAPE as i32) {
                        /* Reset the contents of the combo box */
                        (*this_).RefreshAddress();
                    }
                } else if (*hdr).code == (CBEN_DELETEITEM) as u32 {
                    let pCBEx: PNMCOMBOBOXEX = lParam as PNMCOMBOBOXEX;
                    let itemPidl: LPITEMIDLIST = (*pCBEx).ceItem.lParam as LPITEMIDLIST;
                    if !itemPidl.is_null() {
                        ILFree(itemPidl);
                    }
                }
            }
            _ => {}
        }
        return S_OK as HRESULT;
    }
    pub unsafe fn IsWindowOwner(&mut self, hWnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        if (&(*this_).fCombobox).m_hWnd == hWnd {
            return S_OK;
        }
        if (&(*this_).fEditWindow).m_hWnd == hWnd {
            return S_OK;
        }
        return S_FALSE;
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
        if pDispParams.is_null() {
            return E_INVALIDARG;
        }

        match (dispIdMember) as u32 {
            DISPID_NAVIGATECOMPLETE2 | DISPID_DOCUMENTCOMPLETE => {
                (*this_).m_pidlLastParsed.Free();
                (*this_).RefreshAddress();
            }
            _ => {}
        }
        return S_OK;
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        if pClassID.is_null() {
            return E_POINTER;
        }
        *pClassID = CLSID_AddressEditBox;
        return S_OK;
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
    pub unsafe fn Save__1(&mut self, pStm: *mut IStream,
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
    pub unsafe fn OnSettingChange(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let _ = (*this_).RefreshAddress();
        return (NO_ERROR) as LRESULT;
    }
}
