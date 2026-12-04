use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_14AAA4FDC84E: [WCHAR; 8] = [0x0049, 0x0074, 0x0065, 0x006D, 0x0050, 0x006F, 0x0073, 0x0000];
pub static CPP_COM_WSTR_173806F2A1A5: [WCHAR; 12] = [0x0042, 0x0061, 0x0067, 0x004D, 0x0052, 0x0055, 0x0020, 0x0053, 0x0069, 0x007A, 0x0065, 0x0000];
pub static CPP_COM_WSTR_3609175CE6F4: [WCHAR; 60] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0044, 0x0065, 0x0073, 0x006B, 0x0056, 0x0069, 0x0065, 0x0077, 0x0000];
pub static CPP_COM_WSTR_522F33F1259F: [WCHAR; 9] = [0x0056, 0x0069, 0x0065, 0x0077, 0x0056, 0x0069, 0x0065, 0x0077, 0x0000];
pub static CPP_COM_WSTR_5706F8860A99: [WCHAR; 19] = [0x0042, 0x0061, 0x0067, 0x0073, 0x005C, 0x0041, 0x006C, 0x006C, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0073, 0x005C, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_71FD6BB6C93B: [WCHAR; 11] = [0x0042, 0x0061, 0x0067, 0x0073, 0x005C, 0x0025, 0x0064, 0x005C, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_882AD304D823: [WCHAR; 8] = [0x0044, 0x0065, 0x0073, 0x006B, 0x0074, 0x006F, 0x0070, 0x0000];
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];
pub static CPP_COM_WSTR_A428D1B41F3D: [WCHAR; 7] = [0x0042, 0x0061, 0x0067, 0x004D, 0x0052, 0x0055, 0x0000];
pub static CPP_COM_WSTR_A53A8BB8A874: [WCHAR; 16] = [0x0053, 0x0074, 0x0072, 0x0065, 0x0061, 0x006D, 0x0073, 0x005C, 0x0044, 0x0065, 0x0073, 0x006B, 0x0074, 0x006F, 0x0070, 0x0000];
pub static CPP_COM_WSTR_A55B83106F87: [WCHAR; 3] = [0x002E, 0x0057, 0x0000];
pub static CPP_COM_WSTR_A5DBFDEBD401: [WCHAR; 12] = [0x0064, 0x0065, 0x0073, 0x006B, 0x0074, 0x006F, 0x0070, 0x002E, 0x0069, 0x006E, 0x0069, 0x0000];
pub static CPP_COM_WSTR_AAB1E9805050: [WCHAR; 10] = [0x0056, 0x0069, 0x0065, 0x0077, 0x0056, 0x0069, 0x0065, 0x0077, 0x0032, 0x0000];
pub static CPP_COM_WSTR_DA6AEA36B35E: [WCHAR; 8] = [0x0055, 0x0070, 0x0067, 0x0072, 0x0061, 0x0064, 0x0065, 0x0000];
pub static CPP_COM_WSTR_DF02C6D49837: [WCHAR; 19] = [0x0042, 0x0061, 0x0067, 0x0073, 0x005C, 0x0025, 0x0064, 0x005C, 0x0025, 0x0073, 0x005C, 0x0049, 0x006E, 0x0068, 0x0065, 0x0072, 0x0069, 0x0074, 0x0000];
pub static CPP_COM_WSTR_EBC06BF7B275: [WCHAR; 3] = [0x002E, 0x0041, 0x0000];
pub static CPP_COM_WSTR_EC73128D2969: [WCHAR; 7] = [0x0046, 0x0046, 0x006C, 0x0061, 0x0067, 0x0073, 0x0000];
pub static CPP_COM_WSTR_FD547CE0F739: [WCHAR; 10] = [0x0025, 0x0064, 0x0078, 0x0025, 0x0064, 0x0028, 0x0025, 0x0064, 0x0029, 0x0000];
pub static CPP_COM_WSTR_FE9467C4B48F: [WCHAR; 9] = [0x0053, 0x0065, 0x0074, 0x0074, 0x0069, 0x006E, 0x0067, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type DESKVIEW_FLAGS = DWORDLONG;

#[repr(C)]
pub struct OLD_STREAM_HEADER {
    pub wMagic: WORD,
    pub awUnknown: [WORD; 6],
    pub wSize: WORD,
}

pub type POLD_STREAM_HEADER = *mut OLD_STREAM_HEADER;

// CComPtr<T> is a single-pointer smart wrapper; represented as the raw pointer it holds.
// propbag.cpp: `CComPtr<CViewStatePropertyBag> g_pCachedBag;` -- the cache OWNS a reference.
pub static mut g_pCachedBag: CComPtr<CViewStatePropertyBag> = CComPtr::new();

#[no_mangle]
pub static mut g_csBagCacheLock: CRITICAL_SECTION = unsafe { core::mem::zeroed() };


static mut BindCtx_CreateWithMode_UNUSED: u8 = 0;


























































































#[no_mangle]
pub unsafe extern "system" fn SHCreatePropertyBagOnMemory(dwMode: DWORD, riid: REFIID, ppvObj: *mut LPVOID) -> HRESULT {
    *ppvObj = core::ptr::null_mut();

    let mut pMemBag: CComPtr<CMemPropertyBag> = CComPtr::from_addref(CMemPropertyBag__new_0(dwMode));

    return (*pMemBag.Get()).QueryInterface(&*(riid), ppvObj);
}

#[no_mangle]
pub unsafe extern "system" fn SHCreatePropertyBagOnRegKey(hKey: HKEY, pszSubKey: LPCWSTR, dwMode: DWORD, riid: *const IID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppvObj = core::ptr::null_mut();

    let mut pRegBag: CComPtr<CRegPropertyBag> = CComPtr::from_addref(CRegPropertyBag__new_0(dwMode));

    let mut hr: HRESULT = (*pRegBag.Get()).Init(hKey, pszSubKey);
    if hr < 0 {
        return hr;
    }

    return (*pRegBag.Get()).QueryInterface(&*(riid), ppvObj);
}

#[no_mangle]
pub unsafe extern "system" fn SHGetIniStringW(
    appName: LPCWSTR,
    keyName: LPCWSTR,
    out: LPWSTR,
    outLen: DWORD,
    filename: LPCWSTR,
) -> DWORD {
    if outLen == 0 {
        return 0;
    }

    // Try ".W"-appended section name. See also SHSetIniStringW
    let mut szSection = CStringW::from_ptr(appName);
    szSection += CPP_COM_WSTR_A55B83106F87.as_ptr();
    let mut pszWideBuff = CStringW::new();
    let cchWideMax: INT = (4 * MAX_PATH) as INT; // UTF-7 needs 4 times length buffer.
    GetPrivateProfileStringW(
        szSection.GetString(),
        keyName,
        core::ptr::null_mut(),
        pszWideBuff.GetBuffer(cchWideMax),
        cchWideMax as DWORD,
        filename,
    );
    pszWideBuff.ReleaseBuffer();

    if pszWideBuff.IsEmpty() {
        // It's empty or not found
        // Try the normal section name
        return GetPrivateProfileStringW(appName, keyName, core::ptr::null_mut(), out, outLen, filename);
    }

    // Okay, now ".W" version is valid. Its value is a UTF-7 string in UTF-16
    // `CW2A wide2utf7(pszWideBuff)`: atlconv.h's one-argument CW2AEX converts with CP_ACP.
    let wide2utf7 = CW2AEX::<128>(pszWideBuff.GetString(), CP_ACP);
    MultiByteToWideChar(
        CP_UTF7,
        0,
        wide2utf7.GetString() as _,
        -(1 as i32),
        out,
        outLen as i32,
    );
    *out.add((outLen - 1) as usize) = UNICODE_NULL;

    return lstrlenW(out) as DWORD;
}

unsafe extern "C" fn Is7BitClean(psz: LPCWSTR) -> BOOL {
    let mut psz = psz;
    if psz.is_null() {
        return (TRUE) as BOOL;
    }
    while *psz != 0 {
        if *psz > 0x7F {
            return (FALSE) as BOOL;
        }
        psz = psz.add(1);
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SHSetIniStringW(
    appName: LPCWSTR,
    keyName: LPCWSTR,
    str: LPCWSTR,
    filename: LPCWSTR,
) -> BOOL {
    // Write a normal profile string. If str was NULL, then key will be deleted
    if WritePrivateProfileStringW(appName, keyName, str, filename) == 0 {
        return (FALSE) as BOOL;
    }

    if Is7BitClean(str) != 0 {
        // Delete ".A" version
        let mut szSection = CStringW::from_ptr(appName);
        szSection += CPP_COM_WSTR_EBC06BF7B275.as_ptr();
        WritePrivateProfileStringW(szSection.GetString(), keyName, core::ptr::null(), filename);

        // Delete ".W" version
        szSection = CStringW::from_ptr(appName);
        szSection += CPP_COM_WSTR_A55B83106F87.as_ptr();
        WritePrivateProfileStringW(szSection.GetString(), keyName, core::ptr::null(), filename);

        return (TRUE) as BOOL;
    }

    // Now str is not 7-bit clean. It needs UTF-7 encoding in UTF-16.
    // We write ".A" and ".W"-appended sections
    let wide2utf7 = CW2AEX::<128>(str, CP_UTF7);
    let utf72wide = CA2WEX::<128>(wide2utf7.GetString() as _, CP_ACP);

    let mut ret: BOOL = (TRUE as i32);

    // Write ".A" version
    let mut szSection = CStringW::from_ptr(appName);
    szSection += CPP_COM_WSTR_EBC06BF7B275.as_ptr();
    if WritePrivateProfileStringW(szSection.GetString(), keyName, str, filename) == 0 {
        ret = (FALSE as i32);
    }

    // Write ".W" version
    szSection = CStringW::from_ptr(appName);
    szSection += CPP_COM_WSTR_A55B83106F87.as_ptr();
    if WritePrivateProfileStringW(szSection.GetString(), keyName, utf72wide.as_ptr(), filename) == 0 {
        ret = (FALSE as i32);
    }

    ret
}

#[no_mangle]
pub unsafe extern "system" fn SHGetIniStringUTF7W(lpAppName: LPCWSTR, lpKeyName: LPCWSTR, lpReturnedString: LPWSTR, nSize: DWORD, lpFileName: LPCWSTR) -> DWORD {
    if *lpKeyName == 0x0040u16 {
        return SHGetIniStringW(lpAppName, lpKeyName.add(1), lpReturnedString, nSize, lpFileName);
    }

    return GetPrivateProfileStringW(lpAppName, lpKeyName, CPP_COM_WSTR_96A296D224F2.as_ptr(), lpReturnedString, nSize, lpFileName);
}

#[no_mangle]
pub unsafe extern "system" fn SHSetIniStringUTF7W(lpAppName: LPCWSTR, lpKeyName: LPCWSTR, lpString: LPCWSTR, lpFileName: LPCWSTR) -> i32 {
    if *lpKeyName == 0x0040u16 { // UTF-7
        return SHSetIniStringW(lpAppName, lpKeyName.add(1 as usize), lpString, lpFileName);
    }

    return WritePrivateProfileStringW(lpAppName, lpKeyName, lpString, lpFileName);
}

#[no_mangle]
pub unsafe extern "system" fn SHCreatePropertyBagOnProfileSection(lpFileName: LPCWSTR, pszSection: LPCWSTR, dwMode: DWORD, riid: REFIID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut hFile: HANDLE = core::ptr::null_mut();
    let mut pchFileTitle: PWCHAR;
    let mut szBuff: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    if (dwMode & STGM_CREATE) != 0 {
        hFile = CreateFileW(lpFileName, 0, FILE_SHARE_DELETE, core::ptr::null_mut(), CREATE_NEW,
                              FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM, core::ptr::null_mut());
        if hFile != INVALID_HANDLE_VALUE {
            pchFileTitle = PathFindFileNameW(lpFileName);
            if lstrcmpiW(pchFileTitle, CPP_COM_WSTR_A5DBFDEBD401.as_ptr()) == 0 {
                StrCpyNW(szBuff.as_mut_ptr(), lpFileName, (_countof!(szBuff)) as i32);
                if PathRemoveFileSpecW(szBuff.as_mut_ptr()) != 0 {
                    PathMakeSystemFolderW(szBuff.as_mut_ptr());
                }
            }
            CloseHandle(hFile);
        }
    }

    *ppvObj = core::ptr::null_mut();

    if PathFileExistsW(lpFileName) == 0 {
        return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
    }

    let mut pIniPB: CComPtr<CIniPropertyBag> = CComPtr::from_addref(CIniPropertyBag__new_0(dwMode));

    let mut hr: HRESULT = (*pIniPB.Get()).Init(lpFileName, pszSection);
    if hr < 0 {
        ERR!("0x%08X\n", hr);
        return hr;
    }

    return (*pIniPB.Get()).QueryInterface(&*(riid), ppvObj);
}
#[no_mangle]
pub unsafe extern "C" fn SHGetDesktopUpgradePropertyBag(riid: *const IID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppvObj = core::ptr::null_mut();
    let mut pPropBag: CComPtr<CDesktopUpgradePropertyBag> = CComPtr::from_addref(CDesktopUpgradePropertyBag__new_0());
    return (*pPropBag.Get()).QueryInterface(&*(riid), ppvObj);
}

unsafe extern "C" fn BindCtx_CreateWithMode(dwMode: DWORD, ppbc: *mut *mut IBindCtx) -> HRESULT {
    let mut hr: HRESULT = CreateBindCtx(0, ppbc);
    if hr < 0 {
        return hr;
    }

    let pbc: *mut IBindCtx = *ppbc;

    let mut opts: BIND_OPTS = core::mem::zeroed();
    opts.cbStruct = core::mem::size_of::<BIND_OPTS>() as DWORD;
    opts.grfMode = dwMode;
    hr = (*pbc).SetBindOptions(core::ptr::addr_of_mut!(opts));
    if hr < 0 {
        (*pbc).Release();
        *ppbc = core::ptr::null_mut();
    }

    return hr;
}

unsafe extern "C" fn SHIsRemovableDrive(pidl: LPCITEMIDLIST) -> BOOL {
    let mut strret: STRRET = core::mem::zeroed();
    let mut psf: CComPtr<IShellFolder> = CComPtr::new();
    let mut szBuff: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
    let mut ppidlLast: LPCITEMIDLIST = core::ptr::null();
    let mut iDrive: INT;
    let mut nType: INT;
    let mut hr: HRESULT;

    hr = SHBindToParent(pidl, core::ptr::addr_of!(IID_IShellFolder), psf.GetAddressOf() as *mut *mut core::ffi::c_void, core::ptr::addr_of_mut!(ppidlLast));
    if ((hr) < 0) {
        return (FALSE) as BOOL;
    }

    hr = (*psf.Get()).GetDisplayNameOf(ppidlLast, SHGDN_FORPARSING, core::ptr::addr_of_mut!(strret));
    if ((hr) < 0) {
        return (FALSE) as BOOL;
    }

    hr = StrRetToBufW(core::ptr::addr_of_mut!(strret), ppidlLast, szBuff.as_mut_ptr(), _countof!(szBuff));
    if ((hr) < 0) {
        return (FALSE) as BOOL;
    }

    iDrive = PathGetDriveNumberW(szBuff.as_mut_ptr());
    if iDrive < 0 {
        return (FALSE) as BOOL;
    }

    nType = RealDriveType(iDrive, (FALSE) as BOOL);
    return (nType == (DRIVE_REMOVABLE as INT) || nType == (DRIVE_CDROM as INT)) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SHGetViewStatePropertyBag(pidl: LPCITEMIDLIST, bag_name: LPCWSTR, flags: DWORD, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut hr: HRESULT;

    *ppv = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(g_csBagCacheLock));

    let cache = &mut *core::ptr::addr_of_mut!(g_pCachedBag);
    if !cache.is_null() && (*cache.Get()).IsSameBag(pidl, bag_name, flags) != 0
    {
        hr = (*cache.Get()).QueryInterface(&*(riid), ppv);
        LeaveCriticalSection(core::ptr::addr_of_mut!(g_csBagCacheLock));
        return hr;
    }

    if SHIsRemovableDrive(pidl) != 0
    {
        LeaveCriticalSection(core::ptr::addr_of_mut!(g_csBagCacheLock));
        return E_FAIL;
    }

    let mut pBag: CComPtr<CViewStatePropertyBag> = CComPtr::from_addref(CViewStatePropertyBag__new_0());

    hr = (*pBag.Get()).Init(pidl, bag_name, flags);
    if hr < 0
    {
        ERR!("0x%08X\n", hr);
        LeaveCriticalSection(core::ptr::addr_of_mut!(g_csBagCacheLock));
        return hr;
    }
    // `g_pCachedBag = pBag;`: CComPtr's operator= AddRefs the new bag, Releases the old.
    cache.assign(pBag.Get());
    LeaveCriticalSection(core::ptr::addr_of_mut!(g_csBagCacheLock));
    return (*pBag.Get()).QueryInterface(&*(riid), ppv);
}
#[no_mangle]
pub unsafe extern "C" fn FreeViewStatePropertyBagCache() {
    EnterCriticalSection(core::ptr::addr_of_mut!(g_csBagCacheLock));
    (*core::ptr::addr_of_mut!(g_pCachedBag)).Release();
    LeaveCriticalSection(core::ptr::addr_of_mut!(g_csBagCacheLock));
}

#[no_mangle]
pub unsafe extern "system" fn SHGetPerScreenResName(pszBuffer: LPWSTR, cchBuffer: INT, dwReserved: DWORD) -> INT {
    if dwReserved != 0 {
        return 0;
    }

    let hDC: HDC = GetDC(core::ptr::null_mut());
    let cxWidth: INT = GetDeviceCaps(hDC, (HORZRES as i32));
    let cyHeight: INT = GetDeviceCaps(hDC, (VERTRES as i32));
    let cMonitors: INT = GetSystemMetrics((SM_CMONITORS as i32));
    ReleaseDC(core::ptr::null_mut(), hDC);

    StringCchPrintfW!(pszBuffer, cchBuffer, CPP_COM_WSTR_FD547CE0F739.as_ptr(), cxWidth, cyHeight, cMonitors);
    return lstrlenW(pszBuffer);
}

#[no_mangle]
pub unsafe extern "system" fn IUnknown_QueryServicePropertyBag(
    punk: *mut IUnknown,
    flags: i32,
    riid: *const GUID,
    ppvObj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut pService: CComPtr<IShellBrowserService> = CComPtr::new();
    let mut hr: HRESULT = IUnknown_QueryService(
        punk,
        core::ptr::addr_of!(SID_STopLevelBrowser),
        core::ptr::addr_of!(IID_IShellBrowserService),
        pService.GetAddressOf() as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        ERR!("0x%X\n", hr);
        return hr;
    }

    return (*pService.Get()).GetPropertyBag(flags, riid, ppvObj);
}

impl CBasePropertyBag {
    pub unsafe fn __ctor_0(&mut self, dwMode: DWORD) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_cRefs = 0;
        (*this_).m_dwMode = dwMode;
        {
        }
    }
    pub unsafe fn QueryInterface(&mut self, riid: &IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        if ppvObject.is_null() {
            return E_POINTER;
        }

        // `#if (_WIN32_WINNT < _WIN32_WINNT_VISTA)`: shlwapi builds with 0x502, so this is live.
        if IsEqualGUID!(riid, &IID_IPropertyBag2) != false {
            (*this_).AddRef();
            *ppvObject = core::ptr::addr_of_mut!((*this_).__base1) as *mut core::ffi::c_void;
            return S_OK;
        }
        if IsEqualGUID!(riid, &IID_IUnknown) != false || IsEqualGUID!(riid, &IID_IPropertyBag) != false {
            (*this_).AddRef();
            *ppvObject = core::ptr::addr_of_mut!((*this_).__base0) as *mut core::ffi::c_void;
            return S_OK;
        }

        ERR!("%p: %s: E_NOINTERFACE\n", this_, debugstr_guid(riid));
        return E_NOINTERFACE;
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        return (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_cRefs))) as ULONG;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        if InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_cRefs)) == 0 {
            CBasePropertyBag__delete(this_);
            return 0;
        }
        return ((*this_).m_cRefs) as ULONG;
    }
    pub unsafe fn Read(&mut self, cProperties: ULONG,
        pPropBag: *mut PROPBAG2,
        pErrorLog: *mut IErrorLog,
        pvarValue: *mut VARIANT,
        phrError: *mut HRESULT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Write(&mut self, cProperties: ULONG,
        pPropBag: *mut PROPBAG2,
        pvarValue: *mut VARIANT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn CountProperties(&mut self, pcProperties: *mut ULONG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn GetPropertyInfo(&mut self, iProperty: ULONG,
        cProperties: ULONG,
        pPropBag: *mut PROPBAG2,
        pcProperties: *mut ULONG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn LoadObject(&mut self, pstrName: LPCWSTR,
        dwHint: DWORD,
        pUnkObject: *mut IUnknown,
        pErrorLog: *mut IErrorLog,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
}

impl CPropMapEqual {
    pub unsafe fn IsEqualKey(k1: &CStringW, k2: &CStringW) -> bool {
        return k1.CompareNoCase(k2.GetString()) == 0;
    }
    pub unsafe fn IsEqualValue(v1: *const CComVariant, v2: *const CComVariant) -> bool {
        let _ = v1;
        let _ = v2;
        return false;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CMemPropertyBag {
    pub unsafe fn __ctor_0(&mut self, dwMode: DWORD) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(dwMode);
        (*this_).__init_vtables();
        {}
    }
    pub unsafe fn Read(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(pErrorLog);

        let vt: VARTYPE = V_VT!(pvari);

        VariantInit(pvari);

        // `#if (_WIN32_WINNT < _WIN32_WINNT_VISTA)`: shlwapi builds with 0x502, so this is live.
        if !MODE_CAN_READ!((*this_).__base0.m_dwMode) {
            ERR!("%p: 0x%X\n", this_, (*this_).__base0.m_dwMode);
            return E_ACCESSDENIED;
        }

        if pszPropName.is_null() || pvari.is_null() {
            ERR!("%p: %s %p %p\n", this_, debugstr_w(pszPropName), pvari, pErrorLog);
            return E_INVALIDARG;
        }

        let iItem: INT = (*this_).m_PropMap.FindKey(&CStringW::from_ptr(pszPropName));
        if iItem == -1 {
            ERR!("%p: %s %p %p\n", this_, debugstr_w(pszPropName), pvari, pErrorLog);
            return E_FAIL;
        }

        // `&m_PropMap.GetValueAt(iItem)`: ATL returns the stored value by reference.
        let mut hr: HRESULT = VariantCopy(pvari, (*this_).m_PropMap.GetValuePtrAt(iItem) as *const VARIANT);
        if hr < 0 {
            ERR!("%p: 0x%08X %p\n", this_, hr, pvari);
            return hr;
        }

        hr = VariantChangeTypeForRead(pvari, vt);
        if hr < 0 {
            ERR!("%p: 0x%08X %p\n", this_, hr, pvari);
            return hr;
        }

        return hr;
    }
    pub unsafe fn Write(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        // `#if (_WIN32_WINNT < _WIN32_WINNT_VISTA)`: shlwapi builds with 0x502, so this is live.
        if !MODE_CAN_WRITE!((*this_).__base0.m_dwMode) {
            ERR!("%p: 0x%X\n", this_, (*this_).__base0.m_dwMode);
            return E_ACCESSDENIED;
        }

        if pszPropName.is_null() || pvari.is_null() {
            ERR!("%p: %s %p\n", this_, debugstr_w(pszPropName), pvari);
            return E_INVALIDARG;
        }

        let mut vari = CComVariant::new();
        let hr: HRESULT = vari.Copy(pvari);
        if hr < 0 {
            ERR!("%p: %s %p: 0x%08X\n", this_, debugstr_w(pszPropName), pvari, hr);
            return hr;
        }

        // ATL's SetAt copies `vari` (operator=); moving it in is the same value, one VariantCopy fewer.
        if (*this_).m_PropMap.SetAtOwned(CStringW::from_ptr(pszPropName), vari) == 0 {
            ERR!("%p: %s %p\n", this_, debugstr_w(pszPropName), pvari);
            return E_FAIL;
        }

        return hr;
    }
}

impl CRegPropertyBag {
    pub unsafe fn _ReadDword(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut cbData: DWORD = core::mem::size_of::<DWORD>() as DWORD;
        let mut error: LONG = (SHGetValueW((*this_).m_hKey, core::ptr::null_mut(), pszPropName, core::ptr::null_mut(), (&raw mut V_UI4!(pvari)).cast(), &mut cbData)) as i32;
        if error != 0 {
            return E_FAIL;
        }

        V_VT!(pvari) = (VT_UI4 as u16);
        return S_OK;
    }
    pub unsafe fn _ReadString(&mut self, pszPropName: LPCWSTR, pvarg: *mut VARIANTARG, mut len: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let bstr: BSTR = SysAllocStringByteLen(core::ptr::null_mut(), len);
        V_BSTR!(pvarg) = bstr;
        if bstr.is_null() {
            return E_OUTOFMEMORY;
        }

        V_VT!(pvarg) = (VT_BSTR as u16);
        let error: LONG = (SHGetValueW(
            (*this_).m_hKey,
            core::ptr::null_mut(),
            pszPropName,
            core::ptr::null_mut(),
            bstr as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(len) as LPDWORD,
        )) as i32;
        if error != 0 {
            VariantClear(pvarg);
            return E_FAIL;
        }

        S_OK
    }
    pub unsafe fn _ReadBinary(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, vt: VARTYPE, mut uBytes: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = E_FAIL;
        if vt != (VT_UNKNOWN as VARTYPE) || uBytes < core::mem::size_of::<GUID>() as DWORD {
            return hr;
        }

        let mut pbData: LPBYTE = LocalAlloc(LMEM_ZEROINIT, uBytes as _) as LPBYTE;
        if pbData.is_null() {
            return hr;
        }

        if SHGetValueW((*this_).m_hKey, core::ptr::null_mut(), pszPropName, core::ptr::null_mut(), (pbData).cast(), core::ptr::addr_of_mut!(uBytes)) == 0
            && memcmp(core::ptr::addr_of!(GUID_NULL) as *const core::ffi::c_void, pbData as *const core::ffi::c_void, core::mem::size_of::<GUID>() as _) == 0
        {
            hr = (*this_)._ReadStream(pvari, pbData.add(core::mem::size_of::<GUID>()), uBytes - core::mem::size_of::<GUID>() as DWORD);
        }

        LocalFree(pbData as _);

        return hr;
    }
    pub unsafe fn _ReadStream(&mut self, pvari: *mut VARIANT, pInit: *mut BYTE, cbInit: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let pStream: *mut IStream = SHCreateMemStream(pInit, cbInit);
        V_UNKNOWN!(pvari) = pStream as *mut _;
        if pStream.is_null() {
            return E_OUTOFMEMORY;
        }
        V_VT!(pvari) = (VT_UNKNOWN as u16);
        return S_OK;
    }
    pub unsafe fn _CopyStreamIntoBuff(&mut self, pStream: *mut IStream, pv: *mut core::ffi::c_void, cb: ULONG) -> HRESULT {
        let this_: *mut Self = self;
        let mut li: LARGE_INTEGER = core::mem::zeroed();
        li.QuadPart = 0;
        let mut hr: HRESULT = (*pStream).Seek(li, 0, core::ptr::null_mut());
        if hr < 0 {
            return hr;
        }
        return (*pStream).Read(pv, cb, core::ptr::null_mut());
    }
    pub unsafe fn _GetStreamSize(&mut self, pStream: *mut IStream, pcbSize: LPDWORD) -> HRESULT {
        let this_: *mut Self = self;
        *pcbSize = 0;

        let mut ui: ULARGE_INTEGER = core::mem::zeroed();
        let mut hr: HRESULT = IStream_Size(pStream, core::ptr::addr_of_mut!(ui));
        if hr < 0 {
            return hr;
        }

        if ui.__bindgen_anon_1.HighPart != 0 {
            return E_FAIL; /* 64-bit value is not supported */
        }

        *pcbSize = ui.__bindgen_anon_1.LowPart;
        return hr;
    }
    pub unsafe fn _WriteStream(&mut self, pszPropName: LPCWSTR, pStream: *mut IStream) -> HRESULT {
        let this_: *mut Self = self;
        let mut cbData: DWORD = 0;
        let mut hr: HRESULT = (*this_)._GetStreamSize(pStream, core::ptr::addr_of_mut!(cbData));
        if hr < 0 || cbData == 0 {
            return hr;
        }

        let cbBinary: DWORD = cbData + core::mem::size_of::<GUID>() as DWORD;
        let pbBinary: LPBYTE = LocalAlloc(LMEM_ZEROINIT, (cbBinary) as SIZE_T) as LPBYTE;
        if pbBinary.is_null() {
            return E_OUTOFMEMORY;
        }

        hr = (*this_)._CopyStreamIntoBuff(pStream, pbBinary.add(core::mem::size_of::<GUID>()) as *mut core::ffi::c_void, cbData);
        if hr >= 0 {
            if SHSetValueW((*this_).m_hKey, core::ptr::null_mut(), pszPropName, REG_BINARY, pbBinary as *const core::ffi::c_void, cbBinary) != 0 {
                hr = E_FAIL;
            }
        }

        LocalFree(pbBinary as *mut core::ffi::c_void);
        return hr;
    }
    pub unsafe fn __ctor_0(&mut self, dwMode: DWORD) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(dwMode);
        (*this_).__init_vtables();
        (*this_).m_hKey = core::ptr::null_mut();
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_hKey.is_null() {
            RegCloseKey((*this_).m_hKey);
        }
    }
    pub unsafe fn Init(&mut self, hKey: HKEY, lpSubKey: LPCWSTR) -> HRESULT {
        let this_: *mut Self = self;
        let mut nAccess: REGSAM = 0;
        if MODE_CAN_READ!((*this_).__base0.m_dwMode) != false {
            nAccess |= KEY_READ;
        }
        if MODE_CAN_WRITE!((*this_).__base0.m_dwMode) != false {
            nAccess |= KEY_WRITE;
        }

        let mut error: LONG;
        if (*this_).__base0.m_dwMode & STGM_CREATE != 0 {
            error = RegCreateKeyExW(
                hKey,
                lpSubKey,
                0,
                core::ptr::null_mut(),
                0,
                nAccess,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!((*this_).m_hKey),
                core::ptr::null_mut(),
            );
        } else {
            error = RegOpenKeyExW(
                hKey,
                lpSubKey,
                0,
                nAccess,
                core::ptr::addr_of_mut!((*this_).m_hKey),
            );
        }

        if error != (ERROR_SUCCESS as LONG) {
            ERR!("%p %s 0x%08X\n", hKey, debugstr_w(lpSubKey), error);
            return HRESULT_FROM_WIN32!(error);
        }

        return S_OK;
    }
    pub unsafe fn Read(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(pErrorLog);

        if !MODE_CAN_READ!((*this_).__base0.m_dwMode) {
            ERR!("%p: 0x%X\n", this_, (*this_).__base0.m_dwMode);
            VariantInit(pvari);
            return E_ACCESSDENIED;
        }

        let vt: VARTYPE = V_VT!(pvari);
        VariantInit(pvari);

        let mut hr: HRESULT;
        let mut dwType: DWORD = 0;
        let mut cbValue: DWORD = 0;
        let error: LONG = (SHGetValueW(
            (*this_).m_hKey,
            core::ptr::null_mut(),
            pszPropName,
            core::ptr::addr_of_mut!(dwType),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(cbValue),
        )) as i32;
        if error != (ERROR_SUCCESS as LONG) {
            hr = E_FAIL;
        } else if dwType == REG_SZ {
            hr = (*this_)._ReadString(pszPropName, pvari, cbValue);
        } else if dwType == REG_BINARY {
            hr = (*this_)._ReadBinary(pszPropName, pvari, vt, cbValue);
        } else if dwType == REG_DWORD {
            hr = (*this_)._ReadDword(pszPropName, pvari);
        } else {
            hr = E_FAIL;
        }

        if hr < 0 {
            ERR!("%p: 0x%08X %ld: %s %p\n", this_, hr, dwType, debugstr_w(pszPropName), pvari);
            VariantInit(pvari);
            return hr;
        }

        hr = VariantChangeTypeForRead(pvari, vt);
        if hr < 0 {
            ERR!("%p: 0x%08X %ld: %s %p\n", this_, hr, dwType, debugstr_w(pszPropName), pvari);
            VariantInit(pvari);
        }

        return hr;
    }
    pub unsafe fn Write(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        if !MODE_CAN_WRITE!((*this_).__base0.m_dwMode) {
            ERR!("%p: 0x%X\n", this_, (*this_).__base0.m_dwMode);
            return E_ACCESSDENIED;
        }

        let mut hr: HRESULT;
        let mut error: LONG;
        let mut vargTemp: VARIANTARG = core::mem::zeroed();
        match (V_VT!(pvari)) as u32 {
            VT_EMPTY => {
                SHDeleteValueW((*this_).m_hKey, core::ptr::null_mut(), pszPropName);
                hr = S_OK;
            }

            VT_BOOL
            | VT_I1
            | VT_I2
            | VT_I4
            | VT_UI1
            | VT_UI2
            | VT_UI4
            | VT_INT
            | VT_UINT => {
                hr = VariantChangeType(core::ptr::addr_of_mut!(vargTemp), pvari, 0, (VT_UI4 as u16));
                if hr < 0 {
                    return hr;
                }

                error = (SHSetValueW(
                    (*this_).m_hKey,
                    core::ptr::null_mut(),
                    pszPropName,
                    REG_DWORD,
                    // C: `&V_UI4(&vargTemp)` -- the DWORD's address, not its value.
                    core::ptr::addr_of!(V_UI4!(core::ptr::addr_of_mut!(vargTemp))) as *const core::ffi::c_void,
                    core::mem::size_of::<DWORD>() as DWORD,
                )) as i32;
                if error != 0 {
                    hr = E_FAIL;
                }

                VariantClear(core::ptr::addr_of_mut!(vargTemp));
            }

            VT_UNKNOWN => {
                let mut pStream: CComPtr<IStream> = CComPtr::new();
                let punk: *mut IUnknown = V_UNKNOWN!(pvari);
                hr = ((*(*punk).lpVtbl).QueryInterface.unwrap_unchecked())(punk, &IID_IStream, pStream.GetAddressOf() as *mut *mut core::ffi::c_void);
                if hr < 0 {
                    return hr;
                }

                hr = (*this_)._WriteStream(pszPropName, pStream.Get());
            }

            _ => {
                hr = VariantChangeType(core::ptr::addr_of_mut!(vargTemp), pvari, 0, (VT_BSTR as u16));
                if hr < 0 {
                    return hr;
                }

                let cch: core::ffi::c_int = lstrlenW(V_BSTR!(core::ptr::addr_of_mut!(vargTemp)));
                let cb: DWORD = ((cch + 1) as DWORD) * (core::mem::size_of::<WCHAR>() as DWORD);
                error = (SHSetValueW(
                    (*this_).m_hKey,
                    core::ptr::null_mut(),
                    pszPropName,
                    REG_SZ,
                    V_BSTR!(core::ptr::addr_of_mut!(vargTemp)) as *const core::ffi::c_void,
                    cb,
                )) as i32;
                if error != 0 {
                    hr = E_FAIL;
                }

                VariantClear(core::ptr::addr_of_mut!(vargTemp));
            }
        }

        return hr;
    }
}

impl CIniPropertyBag {
    pub unsafe fn LooksLikeAnAlternateStream(pszStart: *const u16) -> i32 {
        let mut pch: *const u16 = StrRChrW(pszStart, core::ptr::null(), 0x005Cu16);
        if pch.is_null() {
            pch = pszStart;
        }
        return (StrChrW(pch, 0x003Au16) != core::ptr::null_mut()) as i32;
    }
    pub unsafe fn _GetSectionAndName(&mut self, pszStart: LPCWSTR, pszSection: LPWSTR, cchSectionMax: UINT, pszName: LPWSTR, cchNameMax: UINT) -> HRESULT {
        let this_: *mut Self = self;
        let pchSep: LPCWSTR = StrChrW(pszStart, 0x005Cu16);
        if !pchSep.is_null() {
            let cchSep: UINT = (pchSep.offset_from(pszStart) as UINT).wrapping_add(1 as UINT);
            StrCpyNW(pszSection, pszStart, min!((cchSep) as i32, (cchSectionMax) as i32));
            StrCpyNW(pszName, pchSep.add(1 as usize), (cchNameMax) as i32);
            return S_OK;
        }

        if !(*this_).m_pszSection.is_null() {
            StrCpyNW(pszSection, (*this_).m_pszSection, (cchSectionMax) as i32);
            StrCpyNW(pszName, pszStart, (cchNameMax) as i32);
            return S_OK;
        }

        ERR!("%p: %s\n", this_, debugstr_w(pszStart));
        return E_INVALIDARG;
    }
    pub unsafe fn __ctor_0(&mut self, dwMode: DWORD) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(dwMode);
        (*this_).__init_vtables();
        (*this_).m_pszFileName = core::ptr::null_mut();
        (*this_).m_pszSection = core::ptr::null_mut();
        (*this_).m_bAlternateStream = (FALSE as i32);
        {
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        LocalFree(((*this_).m_pszFileName).cast());
        LocalFree(((*this_).m_pszSection).cast());
    }
    pub unsafe fn Init(&mut self, pszIniFile: LPCWSTR, pszSection: LPCWSTR) -> HRESULT {
        let this_: *mut Self = self;
        (*this_).m_pszFileName = StrDupW(pszIniFile);
        if (*this_).m_pszFileName.is_null() {
            return E_OUTOFMEMORY;
        }

        // Is it an ADS (Alternate Data Stream) pathname?
        (*this_).m_bAlternateStream = CIniPropertyBag::LooksLikeAnAlternateStream((*this_).m_pszFileName);

        if !pszSection.is_null() {
            (*this_).m_pszSection = StrDupW(pszSection);
            if (*this_).m_pszSection.is_null() {
                return E_OUTOFMEMORY;
            }
        }

        return S_OK;
    }
    pub unsafe fn Read(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(pErrorLog);

        let vt: VARTYPE = V_VT!(pvari);

        VariantInit(pvari);

        if !MODE_CAN_READ!((*this_).__base0.m_dwMode) {
            ERR!("%p: 0x%X\n", this_, (*this_).__base0.m_dwMode);
            return E_ACCESSDENIED;
        }

        let mut szSection: [u16; 64] = [0u16; 64];
        let mut szName: [u16; 64] = [0u16; 64];
        let hr: HRESULT = (*this_)._GetSectionAndName(
            pszPropName,
            szSection.as_mut_ptr(),
            _countof!(szSection) as UINT,
            szName.as_mut_ptr(),
            _countof!(szName) as UINT,
        );
        if hr < 0 {
            return hr;
        }

        const cchBuffMax: INT = (4 * MAX_PATH) as i32; // UTF-7 needs 4 times length buffer.
        let mut pszBuff: CComHeapPtr<u16> = CComHeapPtr::new();
        if ((pszBuff.Allocate((cchBuffMax as usize) * core::mem::size_of::<u16>())) == 0) {
            return E_OUTOFMEMORY;
        }

        if ((SHGetIniStringUTF7W(
            szSection.as_ptr(),
            szName.as_ptr(),
            pszBuff.op_to_LPWSTR(),
            cchBuffMax as DWORD,
            (*this_).m_pszFileName,
        )) == 0) {
            return E_FAIL;
        }

        let bstr: BSTR = SysAllocString(pszBuff.op_to_LPCWSTR());
        V_BSTR!(pvari) = bstr;
        if bstr.is_null() {
            return E_OUTOFMEMORY;
        }

        V_VT!(pvari) = (VT_BSTR as u16);
        return VariantChangeTypeForRead(pvari, vt);
    }
    pub unsafe fn Write(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        if !MODE_CAN_WRITE!((*this_).__base0.m_dwMode) {
            ERR!("%p: 0x%X\n", this_, (*this_).__base0.m_dwMode);
            return E_ACCESSDENIED;
        }

        let mut hr: HRESULT = 0;
        let mut bstr: BSTR = core::ptr::null_mut();
        let mut vargTemp: VARIANTARG = core::mem::zeroed();
        'quit: {
            let vt = V_VT!(pvari);
            if vt == (VT_EMPTY as VARTYPE) {
                bstr = core::ptr::null_mut();
            } else if vt == (VT_BSTR as VARTYPE) {
                bstr = V_BSTR!(pvari);
            } else {
                hr = VariantChangeType(core::ptr::addr_of_mut!(vargTemp), pvari, 0, (VT_BSTR as u16));
                if hr < 0 {
                    break 'quit;
                }

                bstr = V_BSTR!(core::ptr::addr_of_mut!(vargTemp));
            }

            let mut szSection: [WCHAR; 64] = [0; 64];
            let mut szName: [WCHAR; 64] = [0; 64];
            hr = (*this_)._GetSectionAndName(pszPropName, szSection.as_mut_ptr(), _countof!(szSection), szName.as_mut_ptr(), _countof!(szName));
            if hr >= 0 {
                if SHSetIniStringUTF7W(szSection.as_mut_ptr(), szName.as_mut_ptr(), bstr, (*this_).m_pszFileName) != 0 {
                    if (*this_).m_bAlternateStream == 0 {
                        SHChangeNotify((SHCNE_UPDATEITEM) as LONG, SHCNF_PATHW, (*this_).m_pszFileName as LPCVOID, core::ptr::null_mut());
                    }
                } else {
                    hr = E_FAIL;
                }
            }
        }

        VariantClear(core::ptr::addr_of_mut!(vargTemp));
        return hr;
    }
}

impl CDesktopUpgradePropertyBag {
    pub unsafe fn _AlreadyUpgraded(&mut self, hKey: HKEY) -> BOOL {
        let this_: *mut Self = self;
        // Check the existence of the value written in _MarkAsUpgraded.
        let mut dwValue: DWORD = 0;
        let mut cbData: DWORD = core::mem::size_of::<DWORD>() as DWORD;
        return (SHGetValueW(hKey, core::ptr::null_mut(), CPP_COM_WSTR_DA6AEA36B35E.as_ptr(), core::ptr::null_mut(), core::ptr::addr_of_mut!(dwValue) as *mut _, core::ptr::addr_of_mut!(cbData)) == ERROR_SUCCESS) as BOOL;
    }
    pub unsafe fn _MarkAsUpgraded(&mut self, hkey: HKEY) {
        let this_: *mut Self = self;
        let mut dwValue: DWORD = TRUE;
        SHSetValueW(hkey, core::ptr::null_mut(), CPP_COM_WSTR_DA6AEA36B35E.as_ptr(), REG_DWORD, core::ptr::addr_of_mut!(dwValue) as *const core::ffi::c_void, core::mem::size_of::<DWORD>() as DWORD);
    }
    pub unsafe fn _ReadFlags(&mut self, pvari: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut Flags: DESKVIEW_FLAGS = 0;
        let mut cbValue: DWORD = core::mem::size_of::<DESKVIEW_FLAGS>() as DWORD;
        if SHGetValueW(HKEY_CURRENT_USER,
                        CPP_COM_WSTR_3609175CE6F4.as_ptr(),
                        CPP_COM_WSTR_FE9467C4B48F.as_ptr(),
                        core::ptr::null_mut(),
                        (core::ptr::addr_of_mut!(Flags)).cast(),
                        core::ptr::addr_of_mut!(cbValue)) != ERROR_SUCCESS || cbValue < core::mem::size_of::<DESKVIEW_FLAGS>() as DWORD
        {
            return E_FAIL;
        }

        V_UINT!(pvari) = ((Flags >> 32) as UINT) | 0x220; // FIXME: Magic number
        V_VT!(pvari) = (VT_UINT as u16);
        return S_OK;
    }
    pub unsafe fn _ReadItemPositions(&mut self, pvari: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        let mut pOldStream: CComPtr<IStream> = CComPtr::new();
        pOldStream.Attach((*this_)._GetOldDesktopViewStream());
        if pOldStream.is_null() {
            return E_FAIL;
        }

        let mut hr: HRESULT = E_FAIL;
        let pNewStream: *mut IStream = (*this_)._NewStreamFromOld(pOldStream.Get());
        if !pNewStream.is_null() {
            V_UNKNOWN!(pvari) = pNewStream as *mut IUnknown;
            V_VT!(pvari) = VT_UNKNOWN as _;
            hr = S_OK;
        }

        return hr;
    }
    pub unsafe fn _GetOldDesktopViewStream(&mut self) -> *mut IStream {
        let this_: *mut Self = self;
        const SHKEY_Root_HKCU: u32 = 0x8000_0001; // SHKEY_Root_HKCU (HKEY_CURRENT_USER)
        let mut hKey: HKEY = SHGetShellKey(SHKEY_Root_HKCU, CPP_COM_WSTR_A53A8BB8A874.as_ptr(), (FALSE) as BOOL);
        if hKey.is_null() {
            return core::ptr::null_mut();
        }

        let mut pOldStream: CComPtr<IStream> = CComPtr::new();
        if (*this_)._AlreadyUpgraded(hKey) == 0 {
            pOldStream.Attach(SHOpenRegStream2W(hKey, core::ptr::null_mut(), CPP_COM_WSTR_AAB1E9805050.as_ptr(), 0));
            if !pOldStream.is_null() {
                let mut uli: ULARGE_INTEGER = core::mem::zeroed();
                let hr: HRESULT = IStream_Size(pOldStream.Get(), core::ptr::addr_of_mut!(uli));
                if ((hr) >= 0) && uli.QuadPart == 0 {
                    pOldStream.Release();
                }
            }

            if pOldStream.is_null() {
                pOldStream.Attach(SHOpenRegStream2W(hKey, core::ptr::null_mut(), CPP_COM_WSTR_522F33F1259F.as_ptr(), 0));
            }

            (*this_)._MarkAsUpgraded(hKey);
        }

        RegCloseKey(hKey);
        return pOldStream.Detach();
    }
    pub unsafe fn _NewStreamFromOld(&mut self, pOldStream: *mut IStream) -> *mut IStream {
        let this_: *mut Self = self;
        let mut Header: OLD_STREAM_HEADER = core::mem::zeroed::<OLD_STREAM_HEADER>();
        let mut hr: HRESULT = (*pOldStream).Read(
            core::ptr::addr_of_mut!(Header) as *mut core::ffi::c_void,
            core::mem::size_of::<OLD_STREAM_HEADER>() as u32,
            core::ptr::null_mut(),
        );
        if ((hr) < 0) || Header.wMagic != 28 {
            return core::ptr::null_mut();
        }

        // Move stream pointer
        let mut li: LARGE_INTEGER = core::mem::zeroed::<LARGE_INTEGER>();
        li.QuadPart = (Header.wSize as u64)
            .wrapping_sub(core::mem::size_of::<OLD_STREAM_HEADER>() as u64) as i64;
        hr = (*pOldStream).Seek(li, STREAM_SEEK_CUR, core::ptr::null_mut());
        if (hr) < 0 {
            return core::ptr::null_mut();
        }

        // Get the size
        let mut uli: ULARGE_INTEGER = core::mem::zeroed::<ULARGE_INTEGER>();
        hr = IStream_Size(pOldStream, core::ptr::addr_of_mut!(uli));
        if (hr) < 0 {
            return core::ptr::null_mut();
        }

        // Create new stream and attach
        let mut pNewStream: CComPtr<IStream> = CComPtr::new();
        pNewStream.Attach(SHCreateMemStream(
            core::ptr::null_mut(),
            0,
        ));
        if pNewStream.is_null() {
            return core::ptr::null_mut();
        }

        // Subtract Header.wSize from the size
        uli.QuadPart = uli.QuadPart.wrapping_sub(Header.wSize as u64);

        // Copy to pNewStream
        hr = (*pOldStream).CopyTo(
            pNewStream.Get(),
            uli,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if (hr) < 0 {
            return core::ptr::null_mut();
        }

        li.QuadPart = 0;
        (*pNewStream.Get()).Seek(li, STREAM_SEEK_SET, core::ptr::null_mut());

        return pNewStream.Detach();
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(STGM_READ);
        (*this_).__init_vtables();
        {}
    }
    pub unsafe fn Read(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(pErrorLog);

        let vt: VARTYPE = V_VT!(pvari);

        let mut hr: HRESULT = E_FAIL;
        if StrCmpW(CPP_COM_WSTR_EC73128D2969.as_ptr(), pszPropName) == 0 {
            hr = (*this_)._ReadFlags(pvari);
        } else if StrCmpNW(CPP_COM_WSTR_14AAA4FDC84E.as_ptr(), pszPropName, 7) == 0 {
            hr = (*this_)._ReadItemPositions(pvari);
        }

        if (hr) < 0 {
            VariantInit(pvari);
            return hr;
        }

        return VariantChangeType(pvari, pvari, 0, vt);
    }
    pub unsafe fn Write(&mut self, pszPropName: LPCWSTR,
        pvari: *mut VARIANT,
    ) -> HRESULT {
        let this_: *mut Self = self;
        ERR!("%p: %s: Read-only\n", this_, debugstr_w(pszPropName));
        E_NOTIMPL
    }
}

impl tagOLD_STREAM_HEADER {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CViewStatePropertyBag {
    pub unsafe fn _IsSamePidl(&mut self, pidlOther: LPCITEMIDLIST) -> BOOL {
        let this_: *mut Self = self;
        if pidlOther.is_null() && (*this_).m_pidl.is_null() {
            return (TRUE) as BOOL;
        }

        return (!pidlOther.is_null() && !(*this_).m_pidl.is_null() && (ILIsEqual(pidlOther, (*this_).m_pidl) != 0)) as BOOL;
    }
    pub unsafe fn _IsSystemFolder(&mut self) -> BOOL {
        let this_: *mut Self = self;
        const IID_IShellFolder: IID = IID {
            Data1: 0x000214E6,
            Data2: 0x0000,
            Data3: 0x0000,
            Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
        };
        let mut ppidlLast: LPCITEMIDLIST = core::ptr::null();
        let mut psf: CComPtr<IShellFolder> = CComPtr::new();

        let mut hr: HRESULT = SHBindToParent(
            (*this_).m_pidl,
            &IID_IShellFolder,
            psf.GetAddressOf() as *mut *mut core::ffi::c_void,
            &mut ppidlLast,
        );
        if hr < 0 {
            return (FALSE) as BOOL;
        }

        let mut FindData: WIN32_FIND_DATAW = core::mem::zeroed();
        hr = SHGetDataFromIDListW(
            psf.Get(),
            ppidlLast,
            (SHGDFIL_FINDDATA as i32),
            &mut FindData as *mut WIN32_FIND_DATAW as *mut core::ffi::c_void,
            (core::mem::size_of::<WIN32_FIND_DATAW>() as UINT) as i32,
        );
        if hr < 0 {
            return (FALSE) as BOOL;
        }

        return PathIsSystemFolderW(core::ptr::null_mut(), FindData.dwFileAttributes);
    }
    pub unsafe fn _CanAccessPidlBag(&mut self) -> BOOL {
        let this_: *mut Self = self;
        return (((*this_).m_dwVspbFlags & SHGVSPB_FOLDER) == SHGVSPB_FOLDER) as BOOL;
    }
    pub unsafe fn _CanAccessUserDefaultsBag(&mut self) -> BOOL {
        let this_: *mut Self = self;
        if (*this_)._CanAccessPidlBag() != 0 {
            return (TRUE) as BOOL;
        }

        return (((*this_).m_dwVspbFlags & SHGVSPB_USERDEFAULTS) == SHGVSPB_USERDEFAULTS) as BOOL;
    }
    pub unsafe fn _CanAccessFolderDefaultsBag(&mut self) -> BOOL {
        let this_: *mut Self = self;
        if (*this_)._CanAccessUserDefaultsBag() != 0 {
            return (TRUE) as BOOL;
        }

        return ((((*this_).m_dwVspbFlags & SHGVSPB_ALLUSERS) != 0) && (((*this_).m_dwVspbFlags & SHGVSPB_PERFOLDER) != 0)) as BOOL;
    }
    pub unsafe fn _CanAccessGlobalDefaultsBag(&mut self) -> BOOL {
        let this_: *mut Self = self;
        if (*this_)._CanAccessFolderDefaultsBag() != 0 {
            return (TRUE) as BOOL;
        }

        return (((*this_).m_dwVspbFlags & SHGVSPB_GLOBALDEFAULTS) == SHGVSPB_GLOBALDEFAULTS) as BOOL;
    }
    pub unsafe fn _CanAccessInheritBag(&mut self) -> BOOL {
        let this_: *mut Self = self;
        return ((*this_)._CanAccessPidlBag() != 0 || ((*this_).m_dwVspbFlags & SHGVSPB_INHERIT) != 0) as BOOL;
    }
    pub unsafe fn _CanAccessUpgradeBag(&mut self) -> BOOL {
        let this_: *mut Self = self;
        return if StrCmpW((*this_).m_pszPath, CPP_COM_WSTR_882AD304D823.as_ptr()) == 0 { 1 } else { 0 };
    }
    pub unsafe fn _GetHKey(&mut self, dwVspbFlags: DWORD) -> HKEY {
        let this_: *mut Self = self;
        if !(dwVspbFlags & (SHGVSPB_INHERIT | SHGVSPB_PERUSER) != 0) {
            return SHGetShellKey((SHKEY_Key_Shell | SHKEY_Root_HKLM), core::ptr::null_mut(), (TRUE) as BOOL);
        }

        if ((*this_).m_dwVspbFlags & SHGVSPB_ROAM != 0) && (dwVspbFlags & SHGVSPB_PERFOLDER != 0) {
            return SHGetShellKey((SHKEY_Key_Shell | SHKEY_Root_HKCU), core::ptr::null_mut(), (TRUE) as BOOL);
        }

        return SHGetShellKey(SHKEY_Key_ShellNoRoam | SHKEY_Root_HKCU, core::ptr::null_mut(), (TRUE) as BOOL);
    }
    pub unsafe fn _GetMRUSize(&mut self, hKey: HKEY) -> UINT {
        let this_: *mut Self = self;
        let mut dwValue: DWORD = 0;
        let mut cbValue: DWORD = core::mem::size_of::<DWORD>() as DWORD;

        if SHGetValueW(hKey, core::ptr::null_mut(), CPP_COM_WSTR_173806F2A1A5.as_ptr(), core::ptr::null_mut(), core::ptr::addr_of_mut!(dwValue) as *mut _, core::ptr::addr_of_mut!(cbValue)) != ERROR_SUCCESS {
            return 400; // The default size of the MRU (most recently used) list
        }

        return dwValue as UINT;
    }
    pub unsafe fn _GetMRUSlots(&mut self, pidl: LPCITEMIDLIST, dwMode: DWORD, hKey: HKEY, puSlots: *mut UINT, cSlots: UINT, pcSlots: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut pMruList: CComPtr<IMruPidlList> = CComPtr::new();
        let mut hr: HRESULT = CoCreateInstance(&CLSID_MruPidlList, core::ptr::null_mut(), CLSCTX_INPROC_SERVER,
                                        &IID_IMruPidlList, pMruList.GetAddressOf() as *mut *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        let cMRUSize: UINT = (*this_)._GetMRUSize(hKey);
        hr = (*pMruList.Get()).InitList(cMRUSize, hKey, CPP_COM_WSTR_A428D1B41F3D.as_ptr());
        if hr < 0 {
            return hr;
        }

        hr = (*pMruList.Get()).QueryPidl(pidl, cSlots, puSlots, pcSlots);
        if hr == S_OK || MODE_CAN_WRITE!(dwMode) { // FIXME: HACK! (Without this, a new pidl can never be saved)
            hr = (*pMruList.Get()).UsePidl(pidl, puSlots);
        } else if cSlots == 1 {
            hr = E_FAIL;
        }

        return hr;
    }
    pub unsafe fn _GetMRUSlot(&mut self, pidl: LPCITEMIDLIST, dwMode: DWORD, hKey: HKEY, pSlot: *mut UINT) -> HRESULT {
        let this_: *mut Self = self;
        let mut cSlots: UINT = 0;
        return (*this_)._GetMRUSlots(pidl, dwMode, hKey, pSlot, 1, core::ptr::addr_of_mut!(cSlots));
    }
    pub unsafe fn _GetRegKey(&mut self, pidl: LPCITEMIDLIST, pszBagName: LPCWSTR, dwFlags: DWORD, dwMode: DWORD, hKey: HKEY, pszDest: LPWSTR, cchDest: INT) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = S_OK;
        let mut nSlot: UINT;
        nSlot = core::mem::zeroed();

        if (dwFlags & (SHGVSPB_INHERIT | SHGVSPB_PERFOLDER)) != 0 {
            hr = (*this_)._GetMRUSlot(pidl, dwMode, hKey, core::ptr::addr_of_mut!(nSlot));
            if hr >= 0 {
                if (dwFlags & SHGVSPB_INHERIT) != 0 {
                    StringCchPrintfW!(pszDest, cchDest, CPP_COM_WSTR_DF02C6D49837.as_ptr(), nSlot, pszBagName);
                } else {
                    StringCchPrintfW!(pszDest, cchDest, CPP_COM_WSTR_71FD6BB6C93B.as_ptr(), nSlot, pszBagName);
                }
            }
        } else {
            StringCchPrintfW!(pszDest, cchDest, CPP_COM_WSTR_5706F8860A99.as_ptr(), pszBagName);
        }

        return hr;
    }
    pub unsafe fn _CreateBag(&mut self, pidl: LPITEMIDLIST, pszPath: LPCWSTR, dwVspbFlags: DWORD, mut dwMode: DWORD, riid: &IID, pppb: *mut *mut IPropertyBag) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        let mut hKey: HKEY;
        let mut pBC: CComPtr<IBindCtx> = CComPtr::new();
        let mut psf: CComPtr<IShellFolder> = CComPtr::new();
        let mut szBuff: [WCHAR; 64] = [0; 64];

        if MODE_CAN_WRITE!(dwMode) != false {
            dwMode |= STGM_CREATE;
        }

        if (dwVspbFlags & SHGVSPB_ALLUSERS) != 0 && (dwVspbFlags & SHGVSPB_PERFOLDER) != 0 {
            hr = BindCtx_CreateWithMode(dwMode, pBC.GetAddressOf());
            if hr >= 0 {
                hr = SHGetDesktopFolder(psf.GetAddressOf());
                if hr >= 0 {
                    hr = (*psf.Get()).BindToObject((*this_).m_pidl, pBC.Get(), riid, pppb as *mut *mut core::ffi::c_void);
                    if hr >= 0 && (*pppb).is_null() {
                        hr = E_FAIL;
                    }
                }
            }
        } else {
            hKey = (*this_)._GetHKey(dwVspbFlags);
            if hKey.is_null() {
                return E_FAIL;
            }

            hr = (*this_)._GetRegKey(pidl, pszPath, dwVspbFlags, dwMode, hKey, szBuff.as_mut_ptr(), _countof!(szBuff) as INT);
            if hr >= 0 {
                hr = SHCreatePropertyBagOnRegKey(hKey, szBuff.as_ptr(), dwMode, riid, pppb as *mut *mut core::ffi::c_void);
            }

            RegCloseKey(hKey);
        }

        return hr;
    }
    pub unsafe fn _FindNearestInheritBag(&mut self, riid: &IID, pppb: *mut *mut IPropertyBag) -> HRESULT {
        let this_: *mut Self = self;
        *pppb = core::ptr::null_mut();

        let hKey: HKEY = (*this_)._GetHKey(SHGVSPB_INHERIT);
        if hKey.is_null() {
            return E_FAIL;
        }

        let mut cSlots: UINT = 0;
        let mut anSlots: [UINT; 64] = [0; 64];
        if (((*this_)._GetMRUSlots((*this_).m_pidl, 0, hKey, anSlots.as_mut_ptr(), _countof!(anSlots) as UINT, core::ptr::addr_of_mut!(cSlots))) < 0) || (cSlots == 0)
        {
            RegCloseKey(hKey);
            return E_FAIL;
        }

        let mut hr: HRESULT = E_FAIL;
        let mut szBuff: [u16; 64] = [0; 64];
        let mut iSlot: UINT = 0;
        while iSlot < cSlots {
            StringCchPrintfW!(szBuff.as_mut_ptr(), _countof!(szBuff), CPP_COM_WSTR_DF02C6D49837.as_ptr(), anSlots[iSlot as usize], (*this_).m_pszPath);
            hr = SHCreatePropertyBagOnRegKey(hKey, szBuff.as_mut_ptr(), STGM_READ, riid, pppb as *mut *mut core::ffi::c_void);
            if hr >= 0 {
                break;
            }
            iSlot += 1;
        }

        RegCloseKey(hKey);
        return hr;
    }
    pub unsafe fn _ResetTryAgainFlag(&mut self) {
        let this_: *mut Self = self;
        if (*this_).m_dwVspbFlags & SHGVSPB_NOAUTODEFAULTS != 0 {
            (*this_).m_bReadBag = (FALSE as i32);
        } else if ((*this_).m_dwVspbFlags & SHGVSPB_FOLDER) == SHGVSPB_FOLDER {
            (*this_).m_bPidlBag = (FALSE as i32);
        } else if (*this_).m_dwVspbFlags & SHGVSPB_INHERIT != 0 {
            (*this_).m_bInheritBag = (FALSE as i32);
        } else if ((*this_).m_dwVspbFlags & SHGVSPB_USERDEFAULTS) == SHGVSPB_USERDEFAULTS {
            (*this_).m_bUserDefaultsBag = (FALSE as i32);
        } else if ((*this_).m_dwVspbFlags & SHGVSPB_ALLUSERS) != 0 && ((*this_).m_dwVspbFlags & SHGVSPB_PERFOLDER) != 0 {
            (*this_).m_bFolderDefaultsBag = (FALSE as i32);
        } else if ((*this_).m_dwVspbFlags & SHGVSPB_GLOBALDEFAULTS) == SHGVSPB_GLOBALDEFAULTS {
            (*this_).m_bGlobalDefaultsBag = (FALSE as i32);
        }
    }
    pub unsafe fn _EnsureReadBag(&mut self, dwMode: DWORD, riid: &IID) -> BOOL {
        let this_: *mut Self = self;
        if (*this_).m_pReadBag.is_null() && (*this_).m_bReadBag == 0 {
            (*this_).m_bReadBag = (TRUE as i32);
            (*this_)._CreateBag((*this_).m_pidl, (*this_).m_pszPath, (*this_).m_dwVspbFlags, dwMode, riid, (*this_).m_pReadBag.GetAddressOf());
        }
        return ((!(*this_).m_pReadBag.is_null()) as BOOL);
    }
    pub unsafe fn _EnsurePidlBag(&mut self, dwMode: DWORD, riid: &IID) -> BOOL {
        let this_: *mut Self = self;
        if (*this_).m_pPidlBag.is_null() && (*this_).m_bPidlBag == 0 && (*this_)._CanAccessPidlBag() != 0 {
            (*this_).m_bPidlBag = (TRUE as i32);
            let pppb: *mut *mut IPropertyBag = (*this_).m_pPidlBag.GetAddressOf();
            (*this_)._CreateBag((*this_).m_pidl, (*this_).m_pszPath, SHGVSPB_FOLDER, dwMode, riid, pppb);
        }
        return (!(*this_).m_pPidlBag.is_null()) as BOOL;
    }
    pub unsafe fn _EnsureInheritBag(&mut self, dwMode: DWORD, riid: &IID) -> BOOL {
        let this_: *mut Self = self;
        if (*this_).m_pInheritBag.is_null() && (*this_).m_bInheritBag == 0 && (*this_)._CanAccessInheritBag() != 0 {
            (*this_).m_bInheritBag = (TRUE as i32);
            (*this_)._FindNearestInheritBag(riid, (*this_).m_pInheritBag.GetAddressOf());
        }
        return (!(*this_).m_pInheritBag.is_null()) as BOOL;
    }
    pub unsafe fn _EnsureUpgradeBag(&mut self, dwMode: DWORD, riid: &IID) -> BOOL {
        let this_: *mut Self = self;
        if (*this_).m_pUpgradeBag.is_null() && (*this_).m_bUpgradeBag == 0 && (*this_)._CanAccessUpgradeBag() != 0 {
            (*this_).m_bUpgradeBag = (TRUE as i32);
            SHGetDesktopUpgradePropertyBag(riid, (*this_).m_pUpgradeBag.GetAddressOf() as *mut *mut core::ffi::c_void);
        }
        return (!(*this_).m_pUpgradeBag.is_null()) as BOOL;
    }
    pub unsafe fn _EnsureUserDefaultsBag(&mut self, dwMode: DWORD, riid: &IID) -> BOOL {
        let this_: *mut Self = self;
        if (*this_).m_pUserDefaultsBag.is_null() && (*this_).m_bUserDefaultsBag == 0 && (*this_)._CanAccessUserDefaultsBag() != 0 {
            (*this_).m_bUserDefaultsBag = (TRUE as i32);
            let pszPath: LPWSTR = (*this_).m_pszPath;
            let pppb: *mut *mut IPropertyBag = (*this_).m_pUserDefaultsBag.GetAddressOf();
            (*this_)._CreateBag(core::ptr::null_mut(), pszPath, SHGVSPB_USERDEFAULTS, dwMode, riid, pppb);
        }
        return (!(*this_).m_pUserDefaultsBag.is_null()) as BOOL;
    }
    pub unsafe fn _EnsureFolderDefaultsBag(&mut self, dwMode: DWORD, riid: &IID) -> BOOL {
        let this_: *mut Self = self;
        if (*this_).m_pFolderDefaultsBag.is_null() && (*this_).m_bFolderDefaultsBag == 0 && (*this_)._CanAccessFolderDefaultsBag() != 0 {
            (*this_).m_bFolderDefaultsBag = (TRUE as i32);
            if (*this_)._IsSystemFolder() != 0 {
                (*this_)._CreateBag((*this_).m_pidl, (*this_).m_pszPath, SHGVSPB_PERFOLDER | SHGVSPB_ALLUSERS,
                           dwMode, riid, (*this_).m_pFolderDefaultsBag.GetAddressOf());
            }
        }
        (!(*this_).m_pFolderDefaultsBag.is_null()) as BOOL
    }
    pub unsafe fn _EnsureGlobalDefaultsBag(&mut self, dwMode: DWORD, riid: &IID) -> BOOL {
        let this_: *mut Self = self;
        if (*this_).m_pGlobalDefaultsBag.is_null() && (*this_).m_bGlobalDefaultsBag == 0 && (*this_)._CanAccessGlobalDefaultsBag() != 0 {
            (*this_).m_bGlobalDefaultsBag = (TRUE as i32);
            (*this_)._CreateBag(core::ptr::null_mut(), (*this_).m_pszPath as LPCWSTR, SHGVSPB_GLOBALDEFAULTS, dwMode, riid, (*this_).m_pGlobalDefaultsBag.GetAddressOf());
        }
        return ((*this_).m_pGlobalDefaultsBag.Get() != core::ptr::null_mut()) as BOOL;
    }
    pub unsafe fn _EnsureWriteBag(&mut self, dwMode: DWORD, riid: &IID) -> BOOL {
        let this_: *mut Self = self;
        if (*this_).m_pWriteBag.is_null() && (*this_).m_bWriteBag == 0 {
            (*this_).m_bWriteBag = (TRUE as i32);
            (*this_)._CreateBag((*this_).m_pidl, (*this_).m_pszPath, (*this_).m_dwVspbFlags, dwMode, riid, (*this_).m_pWriteBag.GetAddressOf());
            if !(*this_).m_pWriteBag.is_null() {
                (*this_)._ResetTryAgainFlag();
                if ((*this_).m_dwVspbFlags & SHGVSPB_INHERIT) != 0 {
                    (*this_)._PruneMRUTree();
                }
            }
        }
        return (!(*this_).m_pWriteBag.is_null()) as BOOL;
    }
    pub unsafe fn _ReadPidlBag(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_)._EnsurePidlBag(STGM_READ, &IID_IPropertyBag) == 0 {
            return E_FAIL;
        }

        return (*(*this_).m_pPidlBag.Get()).Read(pszPropName, pvari, pErrorLog);
    }
    pub unsafe fn _ReadInheritBag(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_)._EnsureInheritBag(STGM_READ, &IID_IPropertyBag) == 0 {
            return E_FAIL;
        }

        return (*(*this_).m_pInheritBag.Get()).Read(pszPropName, pvari, pErrorLog);
    }
    pub unsafe fn _ReadUpgradeBag(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_)._EnsureUpgradeBag(STGM_READ, &IID_IPropertyBag) == 0 {
            return E_FAIL;
        }

        return (*(*this_).m_pUpgradeBag.Get()).Read(pszPropName, pvari, pErrorLog);
    }
    pub unsafe fn _ReadUserDefaultsBag(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_)._EnsureUserDefaultsBag(STGM_READ, &IID_IPropertyBag) == 0 {
            return E_FAIL;
        }

        return (*(*this_).m_pUserDefaultsBag.Get()).Read(pszPropName, pvari, pErrorLog);
    }
    pub unsafe fn _ReadFolderDefaultsBag(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_)._EnsureFolderDefaultsBag(STGM_READ, &IID_IPropertyBag) == 0 {
            return E_FAIL;
        }

        return (*(*this_).m_pFolderDefaultsBag.Get()).Read(pszPropName, pvari, pErrorLog);
    }
    pub unsafe fn _ReadGlobalDefaultsBag(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_)._EnsureGlobalDefaultsBag(STGM_READ, &IID_IPropertyBag) == 0 {
            return E_FAIL;
        }

        return (*(*this_).m_pGlobalDefaultsBag.Get()).Read(pszPropName, pvari, pErrorLog);
    }
    pub unsafe fn _PruneMRUTree(&mut self) {
        let this_: *mut Self = self;
        let hKey: HKEY = (*this_)._GetHKey(SHGVSPB_INHERIT);
        if hKey.is_null() {
            return;
        }

        let mut pMruList: CComPtr<IMruPidlList> = CComPtr::new();
        let mut hr: HRESULT = CoCreateInstance(
            &CLSID_MruPidlList,
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_IMruPidlList,
            pMruList.GetAddressOf() as *mut *mut core::ffi::c_void,
        );
        if ((hr) >= 0) {
            hr = (*pMruList.Get()).InitList(
                200,
                hKey,
                CPP_COM_WSTR_A428D1B41F3D.as_ptr(),
            );
            if ((hr) >= 0) {
                (*pMruList.Get()).PruneKids((*this_).m_pidl);
            }
        }

        RegCloseKey(hKey);
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(STGM_READ);
        (*this_).__init_vtables();
        (*this_).m_pidl = core::ptr::null_mut();
        (*this_).m_pszPath = core::ptr::null_mut();
        (*this_).m_dwVspbFlags = 0;
        (*this_).m_bPidlBag = (FALSE as i32);
        (*this_).m_bUpgradeBag = (FALSE as i32);
        (*this_).m_bInheritBag = (FALSE as i32);
        (*this_).m_bUserDefaultsBag = (FALSE as i32);
        (*this_).m_bFolderDefaultsBag = (FALSE as i32);
        (*this_).m_bGlobalDefaultsBag = (FALSE as i32);
        (*this_).m_bReadBag = (FALSE as i32);
        (*this_).m_bWriteBag = (FALSE as i32);
        {}
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        ILFree((*this_).m_pidl);
        LocalFree((*this_).m_pszPath as _);
    }
    pub unsafe fn Init(&mut self, pidl: LPCITEMIDLIST, pszPath: LPCWSTR, dwVspbFlags: DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if !pidl.is_null() {
            (*this_).m_pidl = ILClone(pidl);
            if (*this_).m_pidl.is_null() {
                return E_OUTOFMEMORY;
            }
        }

        if !pszPath.is_null() {
            (*this_).m_pszPath = StrDupW(pszPath);
            if (*this_).m_pszPath.is_null() {
                return E_OUTOFMEMORY;
            }

            (*this_).m_dwVspbFlags = dwVspbFlags;
        }

        return S_OK;
    }
    pub unsafe fn IsSameBag(&mut self, pidl: LPCITEMIDLIST, pszPath: LPCWSTR, dwVspbFlags: DWORD) -> BOOL {
        let this_: *mut Self = self;
        return (dwVspbFlags == (*this_).m_dwVspbFlags && StrCmpW(pszPath, (*this_).m_pszPath) == 0 && (((*this_)._IsSamePidl(pidl)) != 0)) as BOOL;
    }
    pub unsafe fn Read(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT {
        let this_: *mut Self = self;
        if ((*this_).m_dwVspbFlags & SHGVSPB_NOAUTODEFAULTS) != 0 || ((*this_).m_dwVspbFlags & SHGVSPB_INHERIT) != 0
        {
            if (*this_)._EnsureReadBag(STGM_READ, &IID_IPropertyBag) == 0
            {
                return E_FAIL;
            }

            return (*(*this_).m_pReadBag.Get()).Read(pszPropName, pvari, pErrorLog);
        }

        let mut hr: HRESULT = (*this_)._ReadPidlBag(pszPropName, pvari, pErrorLog);
        if ((hr) >= 0) && false || (hr) >= 0
        {
            return hr;
        }

        hr = (*this_)._ReadInheritBag(pszPropName, pvari, pErrorLog);
        if (hr) >= 0
        {
            return hr;
        }

        hr = (*this_)._ReadUpgradeBag(pszPropName, pvari, pErrorLog);
        if (hr) >= 0
        {
            return hr;
        }

        hr = (*this_)._ReadUserDefaultsBag(pszPropName, pvari, pErrorLog);
        if (hr) >= 0
        {
            return hr;
        }

        hr = (*this_)._ReadFolderDefaultsBag(pszPropName, pvari, pErrorLog);
        if (hr) >= 0
        {
            return hr;
        }

        (*this_)._ReadGlobalDefaultsBag(pszPropName, pvari, pErrorLog)
    }
    pub unsafe fn Write(&mut self, pszPropName: LPCWSTR, pvari: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_)._EnsureWriteBag(STGM_WRITE, &IID_IPropertyBag) == 0 {
            return E_FAIL;
        }

        return (*(*this_).m_pWriteBag.Get()).Write(pszPropName, pvari);
    }
}
