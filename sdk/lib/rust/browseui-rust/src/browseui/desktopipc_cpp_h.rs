use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static mut g_SeparateFolders: BOOL = (FALSE as i32);
pub static mut g_hwndProxyDesktop: HWND = core::ptr::null_mut();





#[no_mangle]
pub unsafe extern "C" fn FindShellProxy(pidl: LPITEMIDLIST) -> HWND {
    /* If there is a proxy desktop in the current process use it */
    if !g_hwndProxyDesktop.is_null() {
        return g_hwndProxyDesktop;
    }

    /* Try to find the desktop of the main explorer process */
    if g_SeparateFolders == 0 {
        let shell: HWND = GetShellWindow();

        if !shell.is_null() {
            return shell;
        }
    } else {
    }

    /* The main desktop can't be find so try to see if another process has a proxy desktop */
    let proxy: HWND = FindWindow(PROXY_DESKTOP_CLASS, core::ptr::null_mut());
    if !proxy.is_null() {
        return proxy;
    }

    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn MakeSharedPacket(threadParams: *mut IEThreadParamBlock, strPath: LPCWSTR, dwProcessId: i32) -> HANDLE {
    let mut hnfData: *mut HNFBlock = core::ptr::null_mut();
    let mut sharedBlockSize: UINT = core::mem::size_of::<HNFBlock>() as UINT;
    let mut directoryPidlLength: UINT = 0;
    let mut pidlSize7C: UINT = 0;
    let mut pidlSize80: UINT = 0;
    let mut pathLength: UINT = 0;
    let mut pidl80: LPITEMIDLIST = (*threadParams).offset80;

    // Count the total length of the message packet

    // directory PIDL
    if !(*threadParams).directoryPIDL.is_null() {
        directoryPidlLength = ILGetSize((*threadParams).directoryPIDL) as UINT;
        sharedBlockSize += directoryPidlLength;
    }

    // another PIDL
    if !(*threadParams).offset7C.is_null() {
        pidlSize7C = ILGetSize((*threadParams).offset7C) as UINT;
        sharedBlockSize += pidlSize7C;
    }

    // This flag indicates the presence of another pidl?
    if ((*threadParams).offset84 & 0x8000) == 0 {
        if !pidl80.is_null() {
            pidlSize80 = ILGetSize(pidl80) as UINT;
            sharedBlockSize += pidlSize80;
        }
    } else {
        pidlSize80 = 4;
        sharedBlockSize += pidlSize80;
    }

    // The path string
    if !strPath.is_null() {
        pathLength = 2 * lstrlenW(strPath) as UINT + 2;
        sharedBlockSize += pathLength;
    }

    // Allocate and fill the shared section
    let hShared: HANDLE = SHAllocShared(core::ptr::null(), sharedBlockSize, (dwProcessId) as DWORD);
    if hShared.is_null() {
        return core::ptr::null_mut();
    }

    let mut target: PBYTE = SHLockShared(hShared, (dwProcessId) as DWORD) as PBYTE;
    if target.is_null() {
        SHFreeShared(hShared, (dwProcessId) as DWORD);
        return core::ptr::null_mut();
    }

    // Basic information
    hnfData = target as *mut HNFBlock;
    (*hnfData).cbSize = sharedBlockSize;
    (*hnfData).offset4 = ((*threadParams).dwFlags) as DWORD;
    (*hnfData).offset8 = ((*threadParams).offset8) as DWORD;
    (*hnfData).offsetC = ((*threadParams).offset74) as DWORD;
    (*hnfData).offset10 = ((*threadParams).offsetD8) as DWORD;
    (*hnfData).offset14 = ((*threadParams).offset84) as DWORD;
    (*hnfData).offset18 = ((*threadParams).offset88) as DWORD;
    (*hnfData).offset1C = ((*threadParams).offset8C) as DWORD;
    (*hnfData).offset20 = ((*threadParams).offset90) as DWORD;
    (*hnfData).offset24 = ((*threadParams).offset94) as DWORD;
    (*hnfData).offset28 = ((*threadParams).offset98) as DWORD;
    (*hnfData).offset2C = ((*threadParams).offset9C) as DWORD;
    (*hnfData).offset30 = ((*threadParams).offsetA0) as DWORD;
    (*hnfData).directoryPidlLength = 0;
    (*hnfData).pidlSize7C = 0;
    (*hnfData).pidlSize80 = 0;
    (*hnfData).pathLength = 0;
    target = target.add(core::mem::size_of::<HNFBlock>());

    // Copy the directory pidl contents
    if !(*threadParams).directoryPIDL.is_null() {
        memcpy(target as *mut core::ffi::c_void, (*threadParams).directoryPIDL as *const core::ffi::c_void, directoryPidlLength as usize);
        target = target.add(directoryPidlLength as usize);
        (*hnfData).directoryPidlLength = directoryPidlLength;
    }

    // Copy the other pidl contents
    if !(*threadParams).offset7C.is_null() {
        memcpy(target as *mut core::ffi::c_void, (*threadParams).offset7C as *const core::ffi::c_void, pidlSize7C as usize);
        target = target.add(pidlSize7C as usize);
        (*hnfData).pidlSize7C = pidlSize7C;
    }

    // copy the third pidl
    if ((*threadParams).offset84 & 0x8000) != 0 {
        *(target as *mut LPITEMIDLIST) = pidl80;
        target = target.add(pidlSize80 as usize);
        (*hnfData).pidlSize80 = pidlSize80;
    } else if !pidl80.is_null() {
        memcpy(target as *mut core::ffi::c_void, pidl80 as *const core::ffi::c_void, pidlSize80 as usize);
        target = target.add(pidlSize80 as usize);
        (*hnfData).pidlSize80 = pidlSize80;
    }

    // and finally the path string
    if !strPath.is_null() {
        memcpy(target as *mut core::ffi::c_void, strPath as *const core::ffi::c_void, pathLength as usize);
        (*hnfData).pathLength = pathLength;
    }

    SHUnlockShared(hnfData as *mut core::ffi::c_void);

    return hShared;
}

#[no_mangle]
pub unsafe extern "C" fn ParseSharedPacket(hData: HANDLE) -> PIE_THREAD_PARAM_BLOCK {
    let mut hnfData: *mut HNFBlock = core::ptr::null_mut();
    let mut block: PBYTE = core::ptr::null_mut();
    let mut pid: i32 = 0;
    let mut params: PIE_THREAD_PARAM_BLOCK = core::ptr::null_mut();

    'cleanup0: {
        if hData.is_null() {
            break 'cleanup0;
        }

        pid = GetCurrentProcessId() as i32;
        block = SHLockShared(hData, (pid) as DWORD) as PBYTE;

        hnfData = block as *mut HNFBlock;
        'cleanup2: {
            if block.is_null() {
                break 'cleanup2;
            }

            if ((*hnfData).cbSize) < (core::mem::size_of::<HNFBlock>() as UINT) {
                break 'cleanup2;
            }

            params = SHCreateIETHREADPARAM(
                0,
                ((*hnfData).offset8) as i32,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            if params.is_null() {
                break 'cleanup2;
            }

            (*params).dwFlags = (*hnfData).offset4;
            (*params).offset8 = ((*hnfData).offset8) as i32;
            (*params).offset74 = ((*hnfData).offsetC) as i32;
            (*params).offsetD8 = ((*hnfData).offset10) as i32;
            (*params).offset84 = ((*hnfData).offset14) as i32;
            (*params).offset88 = ((*hnfData).offset18) as i32;
            (*params).offset8C = ((*hnfData).offset1C) as i32;
            (*params).offset90 = ((*hnfData).offset20) as i32;
            (*params).offset94 = ((*hnfData).offset24) as i32;
            (*params).offset98 = ((*hnfData).offset28) as i32;
            (*params).offset9C = ((*hnfData).offset2C) as i32;
            (*params).offsetA0 = ((*hnfData).offset30) as i32;

            block = block.add(core::mem::size_of::<HNFBlock>());
            if (*hnfData).directoryPidlLength != 0 {
                let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
                if *block != 0 {
                    pidl = ILClone(block as LPITEMIDLIST);
                }
                (*params).directoryPIDL = pidl;

                block = block.add((*hnfData).directoryPidlLength as usize);
            }

            if (*hnfData).pidlSize7C != 0 {
                let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
                if *block != 0 {
                    pidl = ILClone(block as LPITEMIDLIST);
                }
                (*params).offset7C = pidl;

                block = block.add((*hnfData).pidlSize80 as usize);
            }

            if (*hnfData).pidlSize80 != 0 {
                if ((*params).offset84 & 0x8000) == 0 {
                    (*params).offset80 = *(block as *mut LPITEMIDLIST);
                } else {
                    let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
                    if *block != 0 {
                        pidl = ILClone(block as LPITEMIDLIST);
                    }
                    (*params).offset80 = pidl;
                }

                block = block.add((*hnfData).pidlSize80 as usize);
            }

            if (*hnfData).pathLength != 0 {
                let mut psfDesktop: CComPtr<IShellFolder> = CComPtr::new();
                let strPath: PWSTR = block as PWSTR;

                if (SHGetDesktopFolder(psfDesktop.GetAddressOf())) < 0 {
                    (*params).directoryPIDL = core::ptr::null_mut();
                    break 'cleanup0;
                }

                if ((*psfDesktop.Get()).ParseDisplayName(
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    strPath,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!((*params).directoryPIDL),
                    core::ptr::null_mut(),
                )) < 0
                {
                    (*params).directoryPIDL = core::ptr::null_mut();
                    break 'cleanup0;
                }
            }
        }

        SHUnlockShared((hnfData).cast());
        SHFreeShared(hData, (pid) as DWORD);
    }

    if (*params).directoryPIDL.is_null() {
        SHDestroyIETHREADPARAM(params);
        return core::ptr::null_mut();
    }

    params
}

unsafe extern "C" fn ExplorerMessageLoop(parameters: *mut IEThreadParamBlock) -> HRESULT {
    let mut hResult: HRESULT = 0;
    let mut Msg: MSG = core::mem::zeroed();
    let mut Ret: i32 = 0;

    // Tell the thread ref we are using it.
    if !parameters.is_null() && !(*parameters).pExplorerInstance.is_null() {
        (*(*parameters).pExplorerInstance).AddRef();
    }

    /* Handle /e parameter */
    let mut wFlags: u32 = 0;
    if (*parameters).dwFlags & SH_EXPLORER_CMDLINE_FLAG_E != 0 {
        wFlags |= SBSP_EXPLOREMODE;
    }

    /* Handle /select parameter */
    let mut pidlSelect: *mut core::ffi::c_void = core::ptr::null_mut();
    if ((*parameters).dwFlags & SH_EXPLORER_CMDLINE_FLAG_SELECT != 0)
        && (ILGetNext((*parameters).directoryPIDL) != core::ptr::null_mut())
    {
        pidlSelect = (ILClone(ILFindLastID((*parameters).directoryPIDL))).cast();
        ILRemoveLastID((*parameters).directoryPIDL);
    }

    let mut psb: CComPtr<IShellBrowser> = CComPtr::new();
    hResult = CShellBrowser_CreateInstance(
        &IID_IShellBrowser,
        psb.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if FAILED_UNEXPECTEDLY!(hResult) {
        return hResult;
    }

    if (*parameters).dwFlags & SH_EXPLORER_CMDLINE_FLAG_EMBED != 0 {
        let mut pbs: CComPtr<IBrowserService> = CComPtr::new();
        if (*psb.Get()).QueryInterface(
            core::ptr::addr_of!(IID_IBrowserService),
            pbs.GetAddressOf() as *mut *mut core::ffi::c_void,
        ) >= 0
        {
            (*pbs.Get()).SetFlags(BSF_UISETBYAUTOMATION, BSF_UISETBYAUTOMATION);
        }
    }

    hResult = (*psb.Get()).BrowseObject((*parameters).directoryPIDL, wFlags);
    if FAILED_UNEXPECTEDLY!(hResult) {
        return hResult;
    }

    if pidlSelect != core::ptr::null_mut() {
        let mut shellView: CComPtr<IShellView> = CComPtr::new();
        hResult = (*psb.Get()).QueryActiveShellView(shellView.GetAddressOf());
        if hResult >= 0 {
            (*shellView.Get()).SelectItem(
                (pidlSelect).cast_const().cast(),
                SVSI_SELECT | SVSI_FOCUSED | SVSI_ENSUREVISIBLE,
            );
        }
        ILFree((pidlSelect).cast());
    }

    let mut browser: CComPtr<IBrowserService2> = CComPtr::new();
    hResult = (*psb.Get()).QueryInterface(
        core::ptr::addr_of!(IID_IBrowserService2),
        browser.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if FAILED_UNEXPECTEDLY!(hResult) {
        return hResult;
    }

    psb.Release();

    loop {
        Ret = GetMessage(
            core::ptr::addr_of_mut!(Msg),
            core::ptr::null_mut(),
            0,
            0,
        );
        if Ret == 0 {
            break;
        }

        if Ret == -1 {
            // Error: continue or exit?
            break;
        }

        if Msg.message == WM_QUIT {
            break;
        }

        if (*browser.Get()).v_MayTranslateAccelerator(core::ptr::addr_of_mut!(Msg))
            != S_OK
        {
            TranslateMessage(core::ptr::addr_of_mut!(Msg));
            DispatchMessage(core::ptr::addr_of_mut!(Msg));
        }
    }

    ReleaseCComPtrExpectZero(core::ptr::addr_of_mut!(browser));

    // Tell the thread ref we are not using it anymore.
    if !parameters.is_null() && !(*parameters).pExplorerInstance.is_null() {
        (*(*parameters).pExplorerInstance).Release();
    }

    return hResult;
}

unsafe extern "system" fn BrowserThreadProc(lpThreadParameter: LPVOID) -> DWORD {
    let parameters: *mut IEThreadParamBlock = lpThreadParameter as *mut IEThreadParamBlock;

    OleInitialize(core::ptr::null_mut());
    ExplorerMessageLoop(parameters);

    /* Destroying the parameters releases the thread reference */
    SHDestroyIETHREADPARAM(parameters);

    /* Wake up the proxy desktop thread so it can check whether the last browser thread exited */
    /* Use PostMessage in order to force GetMessage to return and check if all browser windows have exited */
    PostMessageW(FindShellProxy(core::ptr::null_mut()), WM_EXPLORER_1037, 0, 0);

    OleUninitialize();

    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn SHCreateIETHREADPARAM(param8: i32, paramC: i32, param10: *mut IUnknown, param14: *mut IUnknown) -> *mut IEThreadParamBlock {
    let mut result: *mut IEThreadParamBlock;

    result = LocalAlloc(LMEM_ZEROINIT, (core::mem::size_of::<IEThreadParamBlock>()) as SIZE_T) as *mut IEThreadParamBlock;
    if result.is_null() {
        return core::ptr::null_mut();
    }
    (*result).offset0 = param8;
    (*result).offset8 = paramC;
    (*result).offsetC = param10;
    if !param10.is_null() {
        (*param10).AddRef();
    }
    (*result).offset14 = param14;
    if !param14.is_null() {
        (*param14).AddRef();
    }
    result
}

#[no_mangle]
pub unsafe extern "system" fn SHCloneIETHREADPARAM(param: *mut IEThreadParamBlock) -> *mut IEThreadParamBlock {
    let mut result: *mut IEThreadParamBlock;

    result = LocalAlloc(LMEM_FIXED, (core::mem::size_of::<IEThreadParamBlock>()) as SIZE_T) as *mut IEThreadParamBlock;
    if result.is_null() {
        return core::ptr::null_mut();
    }
    core::ptr::copy_nonoverlapping(param, result, 1);
    if !(*result).directoryPIDL.is_null() {
        (*result).directoryPIDL = ILClone((*result).directoryPIDL);
    }
    if !(*result).offset7C.is_null() {
        (*result).offset7C = ILClone((*result).offset7C);
    }
    if !(*result).offset80.is_null() {
        (*result).offset80 = ILClone((*result).offset80);
    }
    if !(*result).offset70.is_null() {
        (*(*result).offset70).AddRef();
    }
    return result;
}

#[no_mangle]
pub unsafe extern "system" fn SHDestroyIETHREADPARAM(param: *mut IEThreadParamBlock) {
    if param.is_null() {
        return;
    }
    if !(*param).directoryPIDL.is_null() {
        ILFree((*param).directoryPIDL);
    }
    if !(*param).offset7C.is_null() {
        ILFree((*param).offset7C);
    }
    if ((*param).dwFlags & 0x80000) == 0 && !(*param).offset80.is_null() {
        ILFree((*param).offset80);
    }
    if !(*param).offset14.is_null() {
        (*(*param).offset14).Release();
    }
    if !(*param).offset70.is_null() {
        (*(*param).offset70).Release();
    }
    if !(*param).offset78.is_null() {
        (*(*param).offset78).Release();
    }
    if !(*param).offsetC.is_null() {
        (*(*param).offsetC).Release();
    }
    if !(*param).pExplorerInstance.is_null() {
        (*(*param).pExplorerInstance).Release();
    }
    LocalFree((param).cast());
}

#[no_mangle]
pub unsafe extern "system" fn SHOnCWMCommandLine(hSharedInfo: HANDLE) -> BOOL {
    let params: PIE_THREAD_PARAM_BLOCK = ParseSharedPacket(hSharedInfo);

    if !params.is_null() {
        return SHOpenFolderWindow(params);
    }

    SHDestroyIETHREADPARAM(params);

    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SHOpenFolderWindow(parameters: PIE_THREAD_PARAM_BLOCK) -> HRESULT {
    let mut threadHandle: HANDLE;
    let mut threadID: DWORD = core::mem::zeroed();

    // Only try to convert the pidl when it is going to be printed
    if TRACE_ON!(__wine_dbch_browseui) != 0 {
        let mut debugStr: [u16; (MAX_PATH + 2) as usize] =
            [0u16; (MAX_PATH + 2) as usize];
        if ILGetDisplayName((*parameters).directoryPIDL, (debugStr.as_mut_ptr()).cast()) == 0 {
            debugStr[0 as usize] = UNICODE_NULL as u16;
        }
    }

    let paramsCopy: PIE_THREAD_PARAM_BLOCK = SHCloneIETHREADPARAM(parameters);

    SHGetInstanceExplorer(core::ptr::addr_of_mut!((*paramsCopy).pExplorerInstance));
    threadHandle = CreateThread(
        core::ptr::null_mut(),
        0x10000,
        Some(BrowserThreadProc),
        paramsCopy as LPVOID,
        0,
        core::ptr::addr_of_mut!(threadID),
    );
    if !threadHandle.is_null() {
        CloseHandle(threadHandle);
        return S_OK;
    }
    SHDestroyIETHREADPARAM(paramsCopy);
    return E_FAIL;
}

#[no_mangle]
pub unsafe extern "system" fn SHOpenNewFrame(pidl: LPITEMIDLIST, paramC: *mut IUnknown, param10: i32, dwFlags: DWORD) -> HRESULT {
    let mut parameters: *mut IEThreadParamBlock;

    parameters = SHCreateIETHREADPARAM(0, 1, paramC, core::ptr::null_mut());
    if parameters.is_null() {
        ILFree(pidl);
        return E_OUTOFMEMORY;
    }
    if !paramC.is_null() {
        (*parameters).offset10 = param10;
    }
    (*parameters).directoryPIDL = pidl;
    (*parameters).dwFlags = dwFlags;

    let hr: HRESULT = SHOpenFolderWindow(parameters);

    SHDestroyIETHREADPARAM(parameters);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SHCreateFromDesktop(parseResults: PEXPLORER_CMDLINE_PARSE_RESULTS) -> i32 {
    let mut parameters: *mut IEThreadParamBlock = SHCreateIETHREADPARAM(0, 0, core::ptr::null_mut(), core::ptr::null_mut());
    if parameters.is_null() {
        return (FALSE as i32);
    }

    let mut strPath: PCWSTR = core::ptr::null();
    if ((*parseResults).dwFlags & SH_EXPLORER_CMDLINE_FLAG_STRING) != 0 {
        if !(*parseResults).pidlPath.is_null() {
            // (empty block in C)
        }

        strPath = (*parseResults).strPath;
    }

    (*parameters).dwFlags = (*parseResults).dwFlags;
    (*parameters).offset8 = (*parseResults).nCmdShow;

    let mut pidl: LPITEMIDLIST = if !(*parseResults).pidlPath.is_null() {
        ILClone((*parseResults).pidlPath)
    } else {
        core::ptr::null_mut()
    };
    if pidl.is_null() && ((*parseResults).dwFlags & SH_EXPLORER_CMDLINE_FLAG_STRING) != 0 {
        if !(*parseResults).strPath.is_null() && *(*parseResults).strPath.add(0 as usize) != 0 {
            pidl = ILCreateFromPathW((*parseResults).strPath);
        }
    }

    // HACK! This shouldn't happen! SHExplorerParseCmdLine needs fixing.
    if pidl.is_null() {
        SHGetFolderLocation(core::ptr::null_mut(), CSIDL_PERSONAL, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(pidl));
    }

    (*parameters).directoryPIDL = pidl;

    // Try to find the owner of the idlist, if we aren't running /SEPARATE
    let mut desktop: HWND = core::ptr::null_mut();
    if ((*parseResults).dwFlags & SH_EXPLORER_CMDLINE_FLAG_SEPARATE) == 0 {
        desktop = FindShellProxy((*parameters).directoryPIDL);
    }

    // If found, ask it to open the new window
    if !desktop.is_null() {
        let mut dwProcessId: DWORD = 0;

        GetWindowThreadProcessId(desktop, core::ptr::addr_of_mut!(dwProcessId));
        AllowSetForegroundWindow(dwProcessId);

        let hShared: HANDLE = MakeSharedPacket(parameters, strPath, dwProcessId as i32);
        if !hShared.is_null() {
            // (empty block in C)

            PostMessageW(desktop, WM_EXPLORER_OPEN_NEW_WINDOW, 0, hShared as LPARAM);
        }

        SHDestroyIETHREADPARAM(parameters);
        return (TRUE as i32);
    }

    // (empty block in C)

    // Else, start our own message loop!
    let hr: HRESULT = CoInitialize(core::ptr::null_mut());
    let mut proxy: *mut CProxyDesktop = CProxyDesktop__new_0(parameters);
    if !proxy.is_null() {
        g_hwndProxyDesktop = (*proxy).Create(core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), 0, 0, 0);

        let mut refCount: LONG = 0;
        let mut thread: CComPtr<IUnknown> = CComPtr::new();
        if SHCreateThreadRef(core::ptr::addr_of_mut!(refCount), thread.GetAddressOf()) >= 0 {
            SHSetInstanceExplorer(thread.Get());
            if !strPath.is_null() {
                (*parameters).directoryPIDL = ILCreateFromPath(strPath);
            }
            SHOpenFolderWindow(parameters);
            parameters = core::ptr::null_mut();
            thread.Release();
        }

        let mut Msg: MSG = core::mem::zeroed();
        while GetMessageW(core::ptr::addr_of_mut!(Msg), core::ptr::null_mut(), 0, 0) != 0 && refCount != 0 {
            TranslateMessage(core::ptr::addr_of_mut!(Msg));
            DispatchMessageW(core::ptr::addr_of_mut!(Msg));
        }

        DestroyWindow(g_hwndProxyDesktop);

        CProxyDesktop__delete(proxy);
    }

    if hr >= 0 {
        CoUninitialize();
    }

    SHDestroyIETHREADPARAM(parameters);

    return (TRUE as i32);
}

impl HNFBlock {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CProxyDesktop {
    pub unsafe fn __ctor_0(&mut self, parameters: *mut IEThreadParamBlock) {
        let this_: *mut Self = self;
        (*this_).__base1.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        {
        }
    }
    pub unsafe fn OnMessage1037(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
            *bHandled = (TRUE as i32);
            return (TRUE) as LRESULT;
        }
    pub unsafe fn OnOpenNewWindow(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        *bHandled = (TRUE as i32);
        SHOnCWMCommandLine(lParam as HANDLE);
        return 0;
    }
}
