use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_3C54CA45E645: [WCHAR; 16] = [0x0043, 0x0068, 0x006F, 0x006F, 0x0073, 0x0065, 0x0020, 0x0061, 0x0020, 0x0066, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[no_mangle]
pub static CLSID_QuickLaunchBand: GUID = GUID {
    Data1: 0x260cb95d,
    Data2: 0x4544,
    Data3: 0x44f6,
    Data4: [0xa0, 0x79, 0x57, 0x5b, 0xaa, 0x60, 0xb7, 0x2f],
};
























#[no_mangle]
pub unsafe extern "C" fn RegisterComCat() -> HRESULT {
    let mut pcr: CComPtr<ICatRegister> = CComPtr::new();
    let mut hr: HRESULT = CoCreateInstance(core::ptr::addr_of!(CLSID_StdComponentCategoriesMgr), core::ptr::null_mut(), CLSCTX_INPROC_SERVER, core::ptr::addr_of!(IID_ICatRegister), pcr.GetAddressOf() as *mut *mut core::ffi::c_void);
    if ((hr) >= 0) {
        let mut catid: GUID = core::ptr::read(core::ptr::addr_of!(CATID_DeskBand));
        hr = (*pcr.Get()).RegisterClassImplCategories(&CLSID_QuickLaunchBand as *const GUID, 1, &mut catid as *mut GUID);
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn UnregisterComCat() -> HRESULT {
    let mut pcr: CComPtr<ICatRegister> = CComPtr::new();
    let mut hr: HRESULT = CoCreateInstance(
        core::ptr::addr_of!(CLSID_StdComponentCategoriesMgr),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_ICatRegister),
        pcr.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        let mut catid: GUID = CATID_DeskBand;
        hr = (*pcr.Get()).UnRegisterClassImplCategories(
            core::ptr::addr_of!(CLSID_QuickLaunchBand),
            1,
            core::ptr::addr_of_mut!(catid),
        );
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn PidlBrowse(hwnd: HWND, nCSIDL: i32) -> LPITEMIDLIST {
    let mut pidlRoot: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();

    let mut path: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];

    if nCSIDL != 0 {
        SHGetSpecialFolderLocation(hwnd, nCSIDL, pidlRoot.GetAddressOf());
    }

    let mut bi: BROWSEINFO = BROWSEINFO {
        hwndOwner: hwnd,
        pidlRoot: pidlRoot.Get(),
        pszDisplayName: path.as_mut_ptr(),
        lpszTitle: CPP_COM_WSTR_3C54CA45E645.as_ptr(),
        ulFlags: 0,
        lpfn: None,
        lParam: 0,
        iImage: 0,
    };
    let pidlSelected: LPITEMIDLIST = SHBrowseForFolder(core::ptr::addr_of_mut!(bi));

    return pidlSelected;
}

impl CQuickLaunchBand {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {}
    }
    pub unsafe fn ContainsWindow__body(&mut self, hWnd: HWND,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn FinalConstruct(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = crate::rshell::misc_cpp_h::RSHELL_CISFBand_CreateInstance(&IID_IUnknown, (*this_).m_punkISFB.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut pISFB: CComPtr<IShellFolderBand> = CComPtr::new();
        hr = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IShellFolderBand, pISFB.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut pISF: CComPtr<IShellFolder> = CComPtr::new();
        hr = SHGetDesktopFolder(pISF.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::from_raw(PidlBrowse((*this_).m_hWndBro, (CSIDL_DESKTOP as i32)));
        if pidl.is_null() {
            return E_FAIL;
        }
        (*pISFB.Get()).InitializeSFB(pISF.Get(), pidl.Get());

        return hr;
    }
    pub unsafe fn GetSite(&mut self, riid: &IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        let mut pIOWS: CComPtr<IObjectWithSite> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IObjectWithSite, pIOWS.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pIOWS.Get()).GetSite(riid, ppvSite);
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pIOWS: CComPtr<IObjectWithSite> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IObjectWithSite, pIOWS.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pIOWS.Get()).SetSite(pUnkSite);
    }
    pub unsafe fn GetWindow(&mut self, phwnd: *mut HWND) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pIDB: CComPtr<IDeskBand> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(
            &IID_IDeskBand,
            pIDB.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            return hr;
        }

        return (*pIDB.Get()).GetWindow(phwnd);
    }
    pub unsafe fn ContextSensitiveHelp(&mut self, fEnterMode: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pIDB: CComPtr<IDeskBand> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IDeskBand, pIDB.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pIDB.Get()).ContextSensitiveHelp(fEnterMode);
    }
    pub unsafe fn ShowDW(&mut self, bShow: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pIDB: CComPtr<IDeskBand> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(
            &IID_IDeskBand,
            pIDB.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if ((hr) < 0) {
            return hr;
        }

        return (*pIDB.Get()).ShowDW(bShow);
    }
    pub unsafe fn CloseDW(&mut self, dwReserved: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pIDB: CComPtr<IDeskBand> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IDeskBand, pIDB.GetAddressOf() as *mut *mut core::ffi::c_void);
        if ((hr) < 0) {
            return hr;
        }

        return (*pIDB.Get()).CloseDW(dwReserved);
    }
    pub unsafe fn ResizeBorderDW(&mut self, prcBorder: LPCRECT, punkToolbarSite: *mut IUnknown, fReserved: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pIDB: CComPtr<IDeskBand> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IDeskBand, pIDB.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pIDB.Get()).ResizeBorderDW(prcBorder, punkToolbarSite, fReserved);
    }
    pub unsafe fn GetBandInfo(&mut self, dwBandID: DWORD, dwViewMode: DWORD, pdbi: *mut DESKBANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pIDB: CComPtr<IDeskBand> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IDeskBand, pIDB.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pIDB.Get()).GetBandInfo(dwBandID, dwViewMode, pdbi);
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pIPS: CComPtr<IPersistStream> = CComPtr::new();
        let hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IPersistStream, pIPS.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pIPS.Get()).GetClassID(pClassID);
    }
    pub unsafe fn GetSizeMax(&mut self, pcbSize: *mut ULARGE_INTEGER) -> HRESULT {
        let this_: *mut Self = self;
        let mut pIPS: CComPtr<IPersistStream> = CComPtr::new();
        let hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IPersistStream, pIPS.GetAddressOf() as *mut *mut core::ffi::c_void);
        if ((hr) < 0) {
            return hr;
        }

        return (*pIPS.Get()).GetSizeMax(pcbSize);
    }
    pub unsafe fn IsDirty(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pIPS: CComPtr<IPersistStream> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(
            &IID_IPersistStream,
            pIPS.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            return hr;
        }

        return (*pIPS.Get()).IsDirty();
    }
    pub unsafe fn Load(&mut self, pStm: *mut IStream) -> HRESULT {
        let this_: *mut Self = self;
        let mut pIPS: CComPtr<IPersistStream> = CComPtr::new();
        let hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IPersistStream, pIPS.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pIPS.Get()).Load(pStm);
    }
    pub unsafe fn Save(&mut self, pStm: *mut IStream, fClearDirty: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        // IID_IPersistStream = {00000109-0000-0000-C000-000000000046}
        // Internal CISFBand Calls
        let mut pIPS: CComPtr<IPersistStream> = CComPtr::new();
        let hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IPersistStream, pIPS.GetAddressOf() as *mut *mut core::ffi::c_void);
        if ((hr) < 0) {
            return hr;
        }

        return (*pIPS.Get()).Save(pStm, fClearDirty);
    }
    pub unsafe fn OnWinEvent(&mut self, hWnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, theResult: *mut LRESULT) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pWEH: CComPtr<IWinEventHandler> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IWinEventHandler, pWEH.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pWEH.Get()).OnWinEvent(hWnd, uMsg, wParam, lParam, theResult);
    }
    pub unsafe fn IsWindowOwner(&mut self, hWnd: HWND) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pWEH: CComPtr<IWinEventHandler> = CComPtr::new();
        let hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IWinEventHandler, pWEH.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pWEH.Get()).IsWindowOwner(hWnd);
    }
    pub unsafe fn Exec(&mut self, pguidCmdGroup: *const GUID, nCmdID: DWORD, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pOCT: CComPtr<IOleCommandTarget> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IOleCommandTarget, pOCT.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pOCT.Get()).Exec(pguidCmdGroup, nCmdID, nCmdexecopt, pvaIn, pvaOut);
    }
    pub unsafe fn QueryStatus(&mut self, pguidCmdGroup: *const GUID, cCmds: ULONG, prgCmds: *mut OLECMD, pCmdText: *mut OLECMDTEXT) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pOCT: CComPtr<IOleCommandTarget> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IOleCommandTarget, pOCT.GetAddressOf() as *mut *mut core::ffi::c_void);
        if ((hr) < 0) {
            return hr;
        }

        return (*pOCT.Get()).QueryStatus(pguidCmdGroup, cCmds, prgCmds, pCmdText);
    }
    pub unsafe fn GetCommandString(&mut self, idCmd: UINT_PTR, uFlags: UINT, pwReserved: *mut UINT, pszName: LPSTR, cchMax: UINT) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pICM: CComPtr<IContextMenu> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IContextMenu, pICM.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pICM.Get()).GetCommandString(idCmd, uFlags, pwReserved, pszName, cchMax);
    }
    pub unsafe fn InvokeCommand(&mut self, pici: LPCMINVOKECOMMANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pICM: CComPtr<IContextMenu> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IContextMenu, pICM.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pICM.Get()).InvokeCommand(pici);
    }
    pub unsafe fn QueryContextMenu(&mut self, hmenu: HMENU, indexMenu: UINT, idCmdFirst: UINT, idCmdLast: UINT, uFlags: UINT) -> HRESULT {
        let this_: *mut Self = self;
        // Internal CISFBand Calls
        let mut pICM: CComPtr<IContextMenu> = CComPtr::new();
        let mut hr: HRESULT = (*(*this_).m_punkISFB.Get()).QueryInterface(&IID_IContextMenu, pICM.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        return (*pICM.Get()).QueryContextMenu(hmenu, indexMenu, idCmdFirst, idCmdLast, uFlags);
    }
}
