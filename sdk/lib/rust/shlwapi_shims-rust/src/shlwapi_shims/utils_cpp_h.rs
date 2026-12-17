use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_08F770F00960: [WCHAR; 20] = [0x0025, 0x0073, 0x005C, 0x0073, 0x0068, 0x0065, 0x006C, 0x006C, 0x005C, 0x0025, 0x0073, 0x005C, 0x0063, 0x006F, 0x006D, 0x006D, 0x0061, 0x006E, 0x0064, 0x0000];
pub static CPP_COM_WSTR_20F69FF787E0: [WCHAR; 17] = [0x0073, 0x0068, 0x0065, 0x006C, 0x006C, 0x005C, 0x0025, 0x0073, 0x005C, 0x0063, 0x006F, 0x006D, 0x006D, 0x0061, 0x006E, 0x0064, 0x0000];
pub static CPP_COM_WSTR_63324281E0D9: [WCHAR; 20] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0043, 0x006C, 0x0069, 0x0065, 0x006E, 0x0074, 0x0073, 0x005C, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_82DB442E7A60: [WCHAR; 5] = [0x006F, 0x0070, 0x0065, 0x006E, 0x0000];
pub static CPP_COM_WSTR_B2FF42266C60: [WCHAR; 23] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0043, 0x006C, 0x0069, 0x0065, 0x006E, 0x0074, 0x0073, 0x005C, 0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x0000];

use core::ffi::c_void;



unsafe extern "C" fn GetVersionMajorMinor() -> WORD {
    let version: DWORD = GetVersion();
    return MAKEWORD!(HIBYTE!(version), LOBYTE!(version));
}

unsafe extern "C" fn SHInvokeCommandOnContextMenuInternal(hWnd: HWND, pUnk: *mut IUnknown, pCM: *mut IContextMenu, fCMIC: UINT, mut fCMF: UINT, pszVerb: LPCSTR, pwszDir: LPCWSTR, ForceQCM: bool) -> HRESULT {
    let mut info: CMINVOKECOMMANDINFOEX = CMINVOKECOMMANDINFOEX {
        cbSize: core::mem::size_of::<CMINVOKECOMMANDINFOEX>() as u32,
        fMask: fCMIC,
        hwnd: hWnd,
        lpVerb: pszVerb,
        ..core::mem::zeroed()
    };
    let mut iDefItem: INT = 0;
    let mut hMenu: HMENU = core::ptr::null_mut();
    let mut hOldCursor: HCURSOR;
    let mut hr: HRESULT = S_OK;
    let mut wideverb = [0u16; (MAX_PATH) as _];

    if pCM.is_null() {
        return E_INVALIDARG;
    }

    hOldCursor = SetCursor(LoadCursorW(core::ptr::null_mut(), (IDC_WAIT as usize) as LPCWSTR));
    info.nShow = SW_NORMAL as i32;
    if !pUnk.is_null() {
        IUnknown_SetSite(pCM as *mut IUnknown, pUnk);
    }

    if IS_INTRESOURCE!(pszVerb) {
        hMenu = CreatePopupMenu();
        if !hMenu.is_null() {
            hr = (*pCM).QueryContextMenu(hMenu, 0, 1, MAXSHORT, fCMF | CMF_DEFAULTONLY);
            iDefItem = GetMenuDefaultItem(hMenu, 0, 0) as INT;
            if iDefItem != -1 {
                info.lpVerb = MAKEINTRESOURCEA!(iDefItem - 1);
            }
        }
        info.lpVerbW = MAKEINTRESOURCEW!(info.lpVerb);
    } else {
        if GetVersionMajorMinor() >= (_WIN32_WINNT_WIN7 as u16) {
            // upstream a5f51269c88: the flag belongs to QueryContextMenu (fCMF), not info.fMask.
            fCMF |= CMF_OPTIMIZEFORINVOKE;
        }
        if !pszVerb.is_null() && SHAnsiToUnicode(pszVerb, wideverb.as_mut_ptr(), (_countof!(wideverb)) as INT) != 0 {
            info.fMask |= CMIC_MASK_UNICODE;
            info.lpVerbW = wideverb.as_ptr();
        }
        if ForceQCM {
            hMenu = CreatePopupMenu();
            hr = (*pCM).QueryContextMenu(hMenu, 0, 1, MAXSHORT, fCMF);
        }
    }

    SetCursor(hOldCursor);

    if !FAILED_UNEXPECTEDLY!(hr) && (iDefItem != -1 || !info.lpVerb.is_null()) {
        if hWnd.is_null() {
            info.fMask |= CMIC_MASK_FLAG_NO_UI;
        }

        let mut dir = [0i8; (MAX_PATH) as _];
        if !pwszDir.is_null() {
            info.fMask |= CMIC_MASK_UNICODE;
            info.lpDirectoryW = pwszDir;
            if SHUnicodeToAnsi(pwszDir, dir.as_mut_ptr(), (_countof!(dir)) as INT) != 0 {
                info.lpDirectory = dir.as_ptr();
            }
        }

        hr = (*pCM).InvokeCommand(core::ptr::addr_of_mut!(info) as LPCMINVOKECOMMANDINFO);
        if FAILED_UNEXPECTEDLY!(hr) {
            /* Diagnostic message */
        }
    }

    if !pUnk.is_null() {
        IUnknown_SetSite(pCM as *mut IUnknown, core::ptr::null_mut());
    }
    if !hMenu.is_null() {
        DestroyMenu(hMenu);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SHInvokeCommandOnContextMenuEx(hWnd: HWND, pUnk: *mut IUnknown, pCM: *mut IContextMenu, fCMIC: u32, fCMF: u32, pszVerb: LPCSTR, pwszDir: LPCWSTR) -> HRESULT {
    return SHInvokeCommandOnContextMenuInternal(hWnd, pUnk, pCM, fCMIC, fCMF, pszVerb, pwszDir, true);
}

#[no_mangle]
pub unsafe extern "system" fn SHInvokeCommandOnContextMenu(hWnd: HWND, pUnk: *mut IUnknown, pCM: *mut IContextMenu, fCMIC: UINT, pszVerb: LPCSTR) -> HRESULT {
    return SHInvokeCommandOnContextMenuEx(hWnd, pUnk, pCM, fCMIC, CMF_EXTENDEDVERBS, pszVerb, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "system" fn SHInvokeCommandWithFlagsAndSite(hWnd: HWND, pUnk: *mut IUnknown, pShellFolder: *mut IShellFolder, mut pidl: LPCITEMIDLIST, mut fCMIC: UINT, pszVerb: LPCSTR) -> HRESULT {
    let mut hr: HRESULT = E_INVALIDARG;
    if !pShellFolder.is_null() {
        let mut pCM: *mut IContextMenu = core::ptr::null_mut();
        hr = (((*(*pShellFolder).lpVtbl).GetUIObjectOf).unwrap_unchecked())(pShellFolder, hWnd, 1, core::ptr::addr_of_mut!(pidl) as *mut LPCITEMIDLIST as *const LPCITEMIDLIST, core::ptr::addr_of!(IID_IContextMenu), core::ptr::null_mut(), core::ptr::addr_of_mut!(pCM) as *mut *mut core::ffi::c_void);
        if hr >= 0 {
            fCMIC |= CMIC_MASK_FLAG_LOG_USAGE;
            hr = SHInvokeCommandOnContextMenuEx(hWnd, pUnk, pCM, fCMIC, 0, pszVerb, core::ptr::null_mut());
            (((*(*pCM).lpVtbl).Release).unwrap_unchecked())(pCM);
        }
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn IContextMenu_Invoke(
    pContextMenu: *mut IContextMenu,
    hwnd: HWND,
    lpVerb: LPCSTR,
    uFlags: u32,
) -> i32 {
    let hr: HRESULT = SHInvokeCommandOnContextMenuInternal(
        hwnd,
        core::ptr::null_mut(),
        pContextMenu,
        0,
        uFlags,
        lpVerb,
        core::ptr::null(),
        false,
    );
    return (!FAILED_UNEXPECTEDLY!(hr)) as i32;
}

unsafe extern "C" fn ShellExecuteCommand(hWnd: HWND, Command: PCWSTR, Flags: u32) -> HRESULT {
    let mut szCmd: [u16; (MAX_PATH * 2) as _] = [0; (MAX_PATH * 2) as _];
    let len: i32 = PathProcessCommand(Command, szCmd.as_mut_ptr(), _countof!(szCmd) as i32, PPCF_ADDARGUMENTS | PPCF_FORCEQUALIFY);
    if len <= 0 {
        // Could not resolve the command, just use the input
        let hr: HRESULT = StringCchCopyW(szCmd.as_mut_ptr(), _countof!(szCmd) as usize, Command);
        if hr < 0 {
            return hr;
        }
    }
    let pszArgs: PWSTR = PathGetArgsW(szCmd.as_mut_ptr());
    PathRemoveArgsW(szCmd.as_mut_ptr());
    PathUnquoteSpacesW(szCmd.as_mut_ptr());

    let mut sei: SHELLEXECUTEINFOW = SHELLEXECUTEINFOW {
        cbSize: core::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: Flags,
        hwnd: hWnd,
        lpVerb: core::ptr::null_mut(),
        lpFile: szCmd.as_mut_ptr(),
        lpParameters: pszArgs,
        ..core::mem::zeroed()
    };
    sei.nShow = (SW_SHOW as i32);
    let error: u32 = if ShellExecuteExW(core::ptr::addr_of_mut!(sei)) != 0 {
        ERROR_SUCCESS
    } else {
        GetLastError()
    };
    HRESULT_FROM_WIN32!(error)
}

#[no_mangle]
pub unsafe extern "system" fn RunRegCommand(hWnd: HWND, hKey: HKEY, pszSubKey: PCWSTR) -> HRESULT {
    let mut szCmd = [0u16; (MAX_PATH * 2) as _];
    let mut cb: DWORD = core::mem::size_of_val(&szCmd) as DWORD;
    let error: DWORD = RegGetValueW(
        hKey,
        pszSubKey,
        core::ptr::null_mut(),
        RRF_RT_REG_SZ,
        core::ptr::null_mut(),
        szCmd.as_mut_ptr() as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(cb),
    ) as DWORD;
    if error != 0 {
        return HRESULT_FROM_WIN32!(error);
    }
    return ShellExecuteCommand(hWnd, szCmd.as_ptr(), SEE_MASK_FLAG_LOG_USAGE);
}

#[no_mangle]
pub unsafe extern "system" fn RunIndirectRegCommand(hWnd: HWND, hKey: HKEY, pszSubKey: PCWSTR, pszVerb: PCWSTR) -> HRESULT {
    let mut szKey = [0u16; (MAX_PATH) as _];
    let hr: HRESULT;
    if !pszSubKey.is_null() {
        hr = StringCchPrintfW!(szKey.as_mut_ptr(), _countof!(szKey), CPP_COM_WSTR_08F770F00960.as_ptr(), pszSubKey, pszVerb);
    } else {
        hr = StringCchPrintfW!(szKey.as_mut_ptr(), _countof!(szKey), CPP_COM_WSTR_20F69FF787E0.as_ptr(), pszVerb);
    }
    return if hr >= 0 {
        RunRegCommand(hWnd, hKey, szKey.as_ptr())
    } else {
        hr
    };
}

#[no_mangle]
pub unsafe extern "system" fn SHRunIndirectRegClientCommand(hWnd: HWND, pszClientType: PCWSTR) -> HRESULT {
    let mut szKey: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
    let mut szClient: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
    let mut hr: HRESULT = StringCchPrintfW!(szKey.as_mut_ptr(), _countof!(szKey), CPP_COM_WSTR_63324281E0D9.as_ptr(), pszClientType);
    if ((hr) < 0) {
        return hr;
    }

    // Find the default client
    let mut error: DWORD = 0;
    let mut cb: DWORD = 0;
    cb = core::mem::size_of::<[u16; (MAX_PATH) as _]>() as DWORD;
    error = (RegGetValueW(HKEY_CURRENT_USER, szKey.as_ptr(), core::ptr::null_mut(), RRF_RT_REG_SZ, core::ptr::null_mut(), szClient.as_mut_ptr() as *mut core::ffi::c_void, core::ptr::addr_of_mut!(cb))) as u32;
    if error != 0 {
        cb = core::mem::size_of::<[u16; (MAX_PATH) as _]>() as DWORD;
        if error != ERROR_MORE_DATA && error != ERROR_BUFFER_OVERFLOW {
            error = (RegGetValueW(HKEY_LOCAL_MACHINE, szKey.as_ptr(), core::ptr::null_mut(), RRF_RT_REG_SZ, core::ptr::null_mut(), szClient.as_mut_ptr() as *mut core::ffi::c_void, core::ptr::addr_of_mut!(cb))) as u32;
        }
        if error != 0 {
            return HRESULT_FROM_WIN32!(error);
        }
    }

    hr = StringCchPrintfW!(szKey.as_mut_ptr(), _countof!(szKey), CPP_COM_WSTR_B2FF42266C60.as_ptr(), pszClientType, szClient.as_ptr());
    if ((hr) >= 0) {
        hr = RunIndirectRegCommand(hWnd, HKEY_LOCAL_MACHINE, szKey.as_ptr(), CPP_COM_WSTR_82DB442E7A60.as_ptr());
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn PathFileExistsDefExtAndAttributesW(pszPath: LPWSTR, dwWhich: DWORD, pdwFileAttributes: LPDWORD) -> BOOL {
    if !pdwFileAttributes.is_null() {
        *pdwFileAttributes = INVALID_FILE_ATTRIBUTES;
    }

    if pszPath.is_null() {
        return (FALSE) as BOOL;
    }

    if dwWhich == 0 || (*PathFindExtensionW(pszPath) != 0 && (dwWhich & WHICH_OPTIONAL) != 0) {
        return PathFileExistsAndAttributesW(pszPath, pdwFileAttributes);
    }

    if PathFileExistsDefExtW(pszPath, dwWhich) == 0 {
        if !pdwFileAttributes.is_null() {
            *pdwFileAttributes = INVALID_FILE_ATTRIBUTES;
        }
        return (FALSE) as BOOL;
    }

    if !pdwFileAttributes.is_null() {
        *pdwFileAttributes = GetFileAttributesW(pszPath);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn SHLWAPI_IsBogusHRESULT(hr: HRESULT) -> BOOL {
    return (hr == E_FAIL || hr == E_INVALIDARG || hr == E_NOTIMPL) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn IShellFolder_GetDisplayNameOf(psf: *mut IShellFolder, pidl: LPCITEMIDLIST, mut uFlags: SHGDNF, lpName: LPSTRRET, mut dwRetryFlags: DWORD) -> HRESULT {
    let mut hr: HRESULT;

    hr = (*psf).GetDisplayNameOf(pidl, uFlags, lpName);
    if SHLWAPI_IsBogusHRESULT(hr) == 0 {
        return hr;
    }

    dwRetryFlags |= SFGDNO_RETRYALWAYS;

    if (uFlags & SHGDN_FORPARSING) == 0 {
        dwRetryFlags |= SFGDNO_RETRYWITHFORPARSING;
    }

    // Retry with other flags to get successful results
    let mut iEntry: SIZE_T = 0;
    'entries: while iEntry < _countof!(g_RetryData) as SIZE_T {
        'body: {
            let pData: *const RETRY_DATA = core::ptr::addr_of!(g_RetryData[(iEntry) as usize]);
            if (dwRetryFlags & (*pData).dwRetryFlags) == 0 {
                break 'body;
            }

            let uNewFlags: SHGDNF = (uFlags & !(*pData).uRemove) | (*pData).uAdd;
            if uNewFlags == uFlags {
                break 'body;
            }

            hr = (*psf).GetDisplayNameOf(pidl, uNewFlags, lpName);
            if SHLWAPI_IsBogusHRESULT(hr) == 0 {
                break 'entries;
            }

            uFlags = uNewFlags; // Update flags every time
        }
        iEntry += 1;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn IShellFolder_ParseDisplayName(
    psf: *mut IShellFolder,
    hwndOwner: HWND,
    pbcReserved: LPBC,
    lpszDisplayName: LPWSTR,
    mut pchEaten: *mut u32,
    ppidl: *mut PIDLIST_RELATIVE,
    mut pdwAttributes: *mut u32,
) -> HRESULT {
    let mut dummy1: u32 = 0;
    let mut dummy2: u32 = 0;

    if pdwAttributes.is_null() {
        dummy1 = 0;
        pdwAttributes = core::ptr::addr_of_mut!(dummy1);
    }

    if pchEaten.is_null() {
        dummy2 = 0;
        pchEaten = core::ptr::addr_of_mut!(dummy2);
    }

    if !ppidl.is_null() {
        *ppidl = core::ptr::null_mut();
    }

    return (((*(*psf).lpVtbl).ParseDisplayName).unwrap_unchecked())(
        psf,
        hwndOwner,
        pbcReserved,
        lpszDisplayName,
        pchEaten,
        ppidl,
        pdwAttributes,
    );
}

#[no_mangle]
pub unsafe extern "system" fn IShellFolder_CompareIDs(
    psf: *mut IShellFolder,
    mut lParam: LPARAM,
    pidl1: PCUIDLIST_RELATIVE,
    pidl2: PCUIDLIST_RELATIVE,
) -> HRESULT {
    if (lParam as usize & !(SHCIDS_COLUMNMASK as usize)) != 0 {
        let mut psf2: *mut IShellFolder2 = core::ptr::null_mut();
        if (((((*(*psf).lpVtbl).QueryInterface).unwrap_unchecked())(
            psf,
            &IID_IShellFolder2,
            core::ptr::addr_of_mut!(psf2) as *mut *mut core::ffi::c_void,
        )) < 0)
        {
            lParam &= (SHCIDS_COLUMNMASK) as LPARAM; /* The folder does not support the new flags */
        } else {
            (((*(*psf2).lpVtbl).Release).unwrap_unchecked())(psf2);
        }
    }

    return (((*(*psf).lpVtbl).CompareIDs).unwrap_unchecked())(psf, lParam, pidl1, pidl2);
}

impl RETRY_DATA {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
