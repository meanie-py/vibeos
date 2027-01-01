use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];

use core::ffi::c_void;

impl CACListISF {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_dwOptions = ACLO_CURRENTDIR | ACLO_MYCOMPUTER;
        (*this_).m_iNextLocation = CACListISF_LOCATION_TYPE_LT_DIRECTORY;
        (*this_).m_fShowHidden = (FALSE as i32);
        {
        }
    }
    pub unsafe fn NextLocation(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = 0;
        let mut at: u8 = match (*this_).m_iNextLocation {
            CACListISF_LOCATION_TYPE_LT_DIRECTORY => 0,
            CACListISF_LOCATION_TYPE_LT_DESKTOP => 1,
            CACListISF_LOCATION_TYPE_LT_MYCOMPUTER => 2,
            CACListISF_LOCATION_TYPE_LT_FAVORITES => 3,
            CACListISF_LOCATION_TYPE_LT_MAX => 4,
            _ => 4,
        };
        loop {
            match at {
                0 => {
                    (*this_).m_iNextLocation = CACListISF_LOCATION_TYPE_LT_DESKTOP;
                    if ILIsEmpty((*this_).m_pidlCurDir.as_ptr()) == 0
                        && ((*this_).m_dwOptions & ACLO_CURRENTDIR) != 0
                    {
                        let mut pidl = CComHeapPtr::<ITEMIDLIST>::from_raw(
                            ILClone((*this_).m_pidlCurDir.as_ptr()),
                        );
                        hr = (*this_).SetLocation(pidl.Detach());
                        if hr >= 0 {
                            return hr;
                        }
                    }
                    at = 1;
                    continue;
                }
                1 => {
                    (*this_).m_iNextLocation = CACListISF_LOCATION_TYPE_LT_MYCOMPUTER;
                    if ((*this_).m_dwOptions & ACLO_DESKTOP) != 0 {
                        let mut pidl = CComHeapPtr::<ITEMIDLIST>::new();
                        hr = SHGetSpecialFolderLocation(
                            core::ptr::null_mut(),
                            (CSIDL_DESKTOP as i32),
                            pidl.GetAddressOf(),
                        );
                        if FAILED_UNEXPECTEDLY!(hr) {
                            return S_FALSE;
                        }
                        hr = (*this_).SetLocation(pidl.Detach());
                        if hr >= 0 {
                            return hr;
                        }
                    }
                    at = 2;
                    continue;
                }
                2 => {
                    (*this_).m_iNextLocation = CACListISF_LOCATION_TYPE_LT_FAVORITES;
                    if ((*this_).m_dwOptions & ACLO_MYCOMPUTER) != 0 {
                        let mut pidl = CComHeapPtr::<ITEMIDLIST>::new();
                        hr = SHGetSpecialFolderLocation(
                            core::ptr::null_mut(),
                            (CSIDL_DRIVES as i32),
                            pidl.GetAddressOf(),
                        );
                        if FAILED_UNEXPECTEDLY!(hr) {
                            return S_FALSE;
                        }
                        hr = (*this_).SetLocation(pidl.Detach());
                        if hr >= 0 {
                            return hr;
                        }
                    }
                    at = 3;
                    continue;
                }
                3 => {
                    (*this_).m_iNextLocation = CACListISF_LOCATION_TYPE_LT_MAX;
                    if ((*this_).m_dwOptions & ACLO_FAVORITES) != 0 {
                        let mut pidl = CComHeapPtr::<ITEMIDLIST>::new();
                        hr = SHGetSpecialFolderLocation(
                            core::ptr::null_mut(),
                            (CSIDL_FAVORITES as i32),
                            pidl.GetAddressOf(),
                        );
                        if FAILED_UNEXPECTEDLY!(hr) {
                            return S_FALSE;
                        }
                        hr = (*this_).SetLocation(pidl.Detach());
                        if hr >= 0 {
                            return hr;
                        }
                    }
                    at = 4;
                    continue;
                }
                _ => {
                    TRACE!("LT_MAX\n");
                    return S_FALSE;
                }
            }
        }
    }
    pub unsafe fn SetLocation(&mut self, pidl: LPITEMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_pEnumIDList.Release();
        (*this_).m_pShellFolder.Release();
        (*this_).m_pidlLocation.Free();

        if pidl.is_null() {
            return E_FAIL;
        }

        (*this_).m_pidlLocation.Attach(pidl);

        let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut hr: HRESULT = SHGetDesktopFolder(pFolder.GetAddressOf());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        if ((ILIsEmpty(pidl)) == 0) {
            hr = (*pFolder.Get()).BindToObject(
                pidl,
                core::ptr::null_mut(),
                &IID_IShellFolder,
                (*this_).m_pShellFolder.GetAddressOf() as *mut *mut core::ffi::c_void,
            );
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
        } else {
            (*this_).m_pShellFolder.Attach(pFolder.Detach());
        }

        let mut Flags: SHCONTF = SHCONTF_FOLDERS | SHCONTF_INIT_ON_FIRST_NEXT;
        if (*this_).m_fShowHidden != 0 {
            Flags |= SHCONTF_INCLUDEHIDDEN;
        }
        if ((*this_).m_dwOptions & ACLO_FILESYSDIRS) == 0 {
            Flags |= SHCONTF_NONFOLDERS;
        }

        hr = (*(*this_).m_pShellFolder.Get()).EnumObjects(
            core::ptr::null_mut(),
            Flags,
            (*this_).m_pEnumIDList.GetAddressOf(),
        );
        if hr != S_OK {
            hr = E_FAIL;
        }
        return hr;
    }
    pub unsafe fn GetDisplayName(&mut self, pidlChild: LPCITEMIDLIST, pszChild: &mut CComHeapPtr<WCHAR>) -> HRESULT {
        let this_: *mut Self = self;
        pszChild.Free();

        let mut StrRet: STRRET = core::mem::zeroed();
        let mut dwFlags: DWORD = SHGDN_INFOLDER | SHGDN_FORPARSING | SHGDN_FORADDRESSBAR;
        let mut hr: HRESULT = (*(*this_).m_pShellFolder.Get()).GetDisplayNameOf(pidlChild, dwFlags, core::ptr::addr_of_mut!(StrRet));
        if hr < 0 {
            dwFlags = SHGDN_INFOLDER | SHGDN_FORPARSING;
            hr = (*(*this_).m_pShellFolder.Get()).GetDisplayNameOf(pidlChild, dwFlags, core::ptr::addr_of_mut!(StrRet));
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
        }

        hr = StrRetToStrW(core::ptr::addr_of_mut!(StrRet), core::ptr::null_mut(), pszChild.put());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        return hr;
    }
    pub unsafe fn GetPaths(&mut self, pidlChild: LPCITEMIDLIST, pszRaw: &mut CComHeapPtr<WCHAR>, pszExpanded: &mut CComHeapPtr<WCHAR>) -> HRESULT {
        let this_: *mut Self = self;
        let mut pszChild = CComHeapPtr::<WCHAR>::new();
        let mut hr: HRESULT = (*this_).GetDisplayName(pidlChild, &mut pszChild);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut szRawPath = CStringW::new();
        let mut szExpanded = CStringW::new();
        if (*this_).m_szRawPath.GetLength() != 0 && (*this_).m_iNextLocation == CACListISF_LOCATION_TYPE_LT_DIRECTORY
        {
            let mut cchExpand: INT = (*this_).m_szRawPath.GetLength();
            if StrCmpNIW(pszChild.op_to_LPCWSTR(), (*this_).m_szRawPath.GetString(), cchExpand) != 0
                || *pszChild.Get().add(0 as usize) != 0x005Cu16
                || *pszChild.Get().add(1 as usize) != 0x005Cu16
            {
                szRawPath = CStringW::from_ptr((*this_).m_szRawPath.GetString());
                szExpanded = CStringW::from_ptr((*this_).m_szExpanded.GetString());
            }
        }
        szRawPath += pszChild.op_to_LPCWSTR();
        szExpanded += pszChild.op_to_LPCWSTR();

        SHStrDupW(szRawPath.GetString(), pszRaw.put());
        SHStrDupW(szExpanded.GetString(), pszExpanded.put());

        return S_OK;
    }
    pub unsafe fn Next(&mut self, celt: ULONG, rgelt: *mut LPOLESTR, pceltFetched: *mut ULONG) -> HRESULT {
        let this_: *mut Self = self;
        if celt == 0 {
            return S_OK;
        }
        if rgelt.is_null() {
            return S_FALSE;
        }

        *rgelt = core::ptr::null_mut();
        if !pceltFetched.is_null() {
            *pceltFetched = 0;
        }

        if (*this_).m_pEnumIDList.is_null() {
            (*this_).NextLocation();
            if (*this_).m_pEnumIDList.is_null() {
                return S_FALSE;
            }
        }

        let mut hr: HRESULT = 0;
        let mut pidlChild: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        let mut pszRawPath: CComHeapPtr<WCHAR> = CComHeapPtr::new();
        let mut pszExpanded: CComHeapPtr<WCHAR> = CComHeapPtr::new();

        loop {
            loop {
                pidlChild.Free();
                hr = (*(*this_).m_pEnumIDList.Get()).Next(1, pidlChild.put(), core::ptr::null_mut());
                if hr != S_OK {
                    break;
                }

                pszRawPath.Free();
                pszExpanded.Free();
                (*this_).GetPaths(pidlChild.as_ptr(), &mut pszRawPath, &mut pszExpanded);
                if pszRawPath.is_null() || pszExpanded.is_null() {
                    continue;
                }

                let mut attrs: DWORD = SFGAO_FOLDER | SFGAO_FILESYSTEM;
                let mut pidlRef: *const ITEMIDLIST = pidlChild.as_ptr();
                hr = (*(*this_).m_pShellFolder.Get()).GetAttributesOf(1, core::ptr::addr_of_mut!(pidlRef), core::ptr::addr_of_mut!(attrs));
                if FAILED_UNEXPECTEDLY!(hr) {
                    continue;
                }

                if ((*this_).m_dwOptions & ACLO_FILESYSDIRS) != 0 && (attrs & SFGAO_FOLDER) == 0 {
                    continue;
                }
                if ((*this_).m_dwOptions & (ACLO_FILESYSONLY | ACLO_FILESYSDIRS)) != 0 && (attrs & SFGAO_FILESYSTEM) == 0 {
                    continue;
                }

                hr = S_OK;
                break;
            }
            if !(hr == S_FALSE && (*this_).NextLocation() == S_OK) {
                break;
            }
        }

        if hr == S_OK {
            *rgelt = pszRawPath.Detach();
            if !pceltFetched.is_null() {
                *pceltFetched = 1;
            }
        } else {
            hr = S_FALSE;
        }

        return hr;
    }
    pub unsafe fn Skip(&mut self, celt: ULONG) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("(%p, %d)\n", this_, celt);
        E_NOTIMPL
    }
    pub unsafe fn Reset(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_iNextLocation = CACListISF_LOCATION_TYPE_LT_DIRECTORY;
        (*this_).m_szRawPath = CStringW::from_ptr(CPP_COM_WSTR_96A296D224F2.as_ptr());
        // What an Expand has listed is gone as well; the C kept it unless ACLO_CURRENTDIR was set.
        (*this_).m_szExpanded = CStringW::from_ptr(CPP_COM_WSTR_96A296D224F2.as_ptr());
        (*this_).SetLocation(core::ptr::null_mut());

        let mut ss: SHELLSTATE = core::mem::zeroed();
        SHGetSetSettings(core::ptr::addr_of_mut!(ss), SSF_SHOWALLOBJECTS, (FALSE) as BOOL);
        (*this_).m_fShowHidden = ss.fShowAllObjects();

        if ((*this_).m_dwOptions & ACLO_CURRENTDIR) != 0 {
            let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
            if !(*this_).m_pBrowserService.is_null() {
                (*(*this_).m_pBrowserService.Get()).GetPidl(pidl.GetAddressOf());
                if !pidl.is_null() {
                    (*this_).Initialize(pidl.Get());
                }
            }
            // Without a current directory the list goes on with the next place: no error since Vista.
            if !pidl.is_null() {
                (*this_).SetLocation(pidl.Detach());
            }
        }
        return S_OK;
    }
    pub unsafe fn Clone(&mut self, ppOut: *mut *mut IEnumString) -> HRESULT {
        let this_: *mut Self = self;
        *ppOut = core::ptr::null_mut();
        return E_NOTIMPL;
    }
    pub unsafe fn Expand(&mut self, mut pszExpand: LPCOLESTR) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_szRawPath = CStringW::from_ptr(pszExpand);
        (*this_).m_iNextLocation = CACListISF_LOCATION_TYPE_LT_DIRECTORY;

        // skip left space
        while *pszExpand == 0x0020u16 {
            pszExpand = pszExpand.add(1);
        }

        // expand environment variables (%WINDIR% etc.)
        let mut szExpanded: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut szPath1: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut szPath2: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        ExpandEnvironmentStringsW(pszExpand, szExpanded.as_mut_ptr(), _countof!(szExpanded) as DWORD);
        pszExpand = szExpanded.as_ptr();

        // get full path
        if szExpanded[0] != 0
            && szExpanded[1] == 0x003Au16
            && szExpanded[2] == 0
        {
            // 'C:' --> 'C:\'
            szExpanded[2] = 0x005Cu16;
            szExpanded[3] = 0;
        } else {
            if PathIsRelativeW(pszExpand) != 0
                && SHGetPathFromIDListW((*this_).m_pidlCurDir.Get(), szPath1.as_mut_ptr()) != 0
                && !PathCombineW(szPath2.as_mut_ptr(), szPath1.as_mut_ptr(), pszExpand).is_null()
                && PathFileExistsW(szPath2.as_mut_ptr()) != 0
            {
                pszExpand = szPath2.as_ptr();
            } else if PathFileExistsW(pszExpand) != 0 {
                GetFullPathNameW(
                    pszExpand,
                    _countof!(szPath1) as DWORD,
                    szPath1.as_mut_ptr(),
                    core::ptr::null_mut(),
                );
                pszExpand = szPath1.as_ptr();
            }
        }

        let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        (*this_).m_szExpanded = CStringW::from_ptr(pszExpand);
        let mut hr: HRESULT = SHParseDisplayName(
            (*this_).m_szExpanded.GetString(),
            core::ptr::null_mut(),
            pidl.GetAddressOf(),
            0,
            core::ptr::null_mut(),
        );
        if hr >= 0 {
            hr = (*this_).SetLocation(pidl.Detach());
            if FAILED_UNEXPECTEDLY!(hr) {
                (*this_).m_szRawPath = CStringW::from_ptr(CPP_COM_WSTR_96A296D224F2.as_ptr());
                (*this_).m_szExpanded = CStringW::from_ptr(CPP_COM_WSTR_96A296D224F2.as_ptr());
            }
        }
        hr
    }
    pub unsafe fn SetOptions(&mut self, dwFlag: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_dwOptions = dwFlag;
        return S_OK;
    }
    pub unsafe fn GetOptions(&mut self, pdwFlag: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if !pdwFlag.is_null() {
            *pdwFlag = (*this_).m_dwOptions;
            return S_OK;
        }
        return E_INVALIDARG;
    }
    pub unsafe fn SetOwner(&mut self, punkOwner: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_pBrowserService.Release();
        (*punkOwner).QueryInterface(&IID_IBrowserService, core::ptr::addr_of_mut!((*this_).m_pBrowserService) as *mut *mut core::ffi::c_void);
        return S_OK;
    }
    pub unsafe fn GetClassID(&mut self, pClassID: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        let _ = this_;
        if pClassID.is_null() {
            return E_POINTER;
        }
        *pClassID = CLSID_ACListISF;
        return S_OK;
    }
    pub unsafe fn Initialize(&mut self, pidl: PCIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_pidlCurDir.Free();
        if pidl.is_null() {
            return S_OK;
        }

        let pidlClone: LPITEMIDLIST = ILClone(pidl);
        if pidlClone.is_null() {
            return E_OUTOFMEMORY;
        }
        (*this_).m_pidlCurDir.Attach(pidlClone);
        return S_OK;
    }
    pub unsafe fn GetDirectory(&mut self, pwzPath: LPWSTR,
        cchSize: DWORD,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // TRACE("(%p, %p, %ld)\n", this_, pwzPath, cchSize);
        // The C leaves this out (E_NOTIMPL, as on Windows 2003). Since Vista it answers.
        let mut path: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
        if pwzPath.is_null()
            || (*this_).m_pidlCurDir.is_null()
            || SHGetPathFromIDListW((*this_).m_pidlCurDir.Get(), path.as_mut_ptr()) == 0
        {
            return E_UNEXPECTED;
        }
        StringCchCopyW(pwzPath, cchSize as usize, path.as_ptr())
    }
    pub unsafe fn SetDirectory(&mut self, pwzPath: LPCWSTR) -> HRESULT {
        let this_: *mut Self = self;
        let pidl: LPITEMIDLIST = ILCreateFromPathW(pwzPath);
        if pidl.is_null() {
            return E_OUTOFMEMORY;
        }
        (*this_).m_pidlCurDir.Attach(pidl);
        return S_OK;
    }
}
