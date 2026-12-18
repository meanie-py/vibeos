use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_4A1C6E893024: [WCHAR; 17] = [0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0053, 0x0068, 0x006F, 0x0072, 0x0074, 0x0063, 0x0075, 0x0074, 0x0000];
pub static CPP_COM_WSTR_7CBCF6E893AD: [WCHAR; 8] = [0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_AB04297BDC11: [WCHAR; 4] = [0x0055, 0x0052, 0x004C, 0x0000];
pub static CPP_COM_WSTR_C186F67FBF2C: [WCHAR; 5] = [0x002E, 0x0075, 0x0072, 0x006C, 0x0000];
pub static CPP_COM_WSTR_CF7179D37A80: [WCHAR; 5] = [0x0045, 0x0044, 0x0049, 0x0054, 0x0000];
pub static CPP_COM_WSTR_FE706C396A0C: [WCHAR; 5] = [0x002E, 0x006C, 0x006E, 0x006B, 0x0000];

use core::ffi::c_void;



unsafe extern "C" fn GetMenuItemIdByPos(hMenu: HMENU, Pos_: UINT) -> INT_PTR {
    let mut mii: MENUITEMINFOW = core::mem::zeroed();
    mii.cbSize = FIELD_OFFSET!(MENUITEMINFOW, hbmpItem) as u32; /* USER32 version agnostic */
    mii.fMask = MIIM_ID; /* GetMenuItemID does not handle sub-menus, this does */
    mii.cch = 0;
    return if GetMenuItemInfoW(hMenu, (Pos_) as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(mii)) != 0 {
        mii.wID as INT_PTR
    } else {
        (-1) as INT_PTR
    };
}

unsafe extern "C" fn IsMenuSeparator(hMenu: HMENU, Pos_: UINT) -> BOOL {
    let mut mii: MENUITEMINFOW = core::mem::zeroed();
    mii.cbSize = core::mem::offset_of!(MENUITEMINFOW, hbmpItem) as UINT; /* USER32 version agnostic */
    mii.fMask = MIIM_FTYPE;
    mii.cch = 0;
    return (GetMenuItemInfoW(hMenu, (Pos_) as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(mii)) != 0
        && (mii.fType & MFT_SEPARATOR) != 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn SHELL_GetIDListFromObject(punk: *mut IUnknown, ppidl: *mut PIDLIST_ABSOLUTE) -> HRESULT {
    let mut hr: HRESULT;
    let mut pf2: *mut IPersistFolder2 = core::ptr::null_mut();
    if (({
        hr = (((*(*punk).lpVtbl).QueryInterface).unwrap_unchecked())(
            punk,
            core::ptr::addr_of!(IID_IPersistFolder2),
            core::ptr::addr_of_mut!(pf2) as *mut *mut core::ffi::c_void,
        );
        hr
    }) >= 0)
    {
        hr = (((*(*pf2).lpVtbl).GetCurFolder).unwrap_unchecked())(pf2, ppidl);
        (((*(*pf2).lpVtbl).Release).unwrap_unchecked())(pf2);
    }
    let mut pil: *mut IPersistIDList = core::ptr::null_mut();
    if ((hr) < 0)
        && (({
            hr = (((*(*punk).lpVtbl).QueryInterface).unwrap_unchecked())(
                punk,
                core::ptr::addr_of!(IID_IPersistIDList),
                core::ptr::addr_of_mut!(pil) as *mut *mut core::ffi::c_void,
            );
            hr
        }) >= 0)
    {
        hr = (((*(*pil).lpVtbl).GetIDList).unwrap_unchecked())(pil, ppidl);
        (((*(*pil).lpVtbl).Release).unwrap_unchecked())(pil);
    }
    return hr;
}

unsafe extern "C" fn SHELL_CompareAbsoluteIDs(lParam: LPARAM, a: PCIDLIST_ABSOLUTE, b: PCIDLIST_ABSOLUTE) -> HRESULT {
    let mut psf: *mut IShellFolder = core::ptr::null_mut();
    let mut hr: HRESULT = SHGetDesktopFolder(core::ptr::addr_of_mut!(psf));
    if hr < 0 {
        return hr;
    }
    hr = (((*(*psf).lpVtbl).CompareIDs).unwrap_unchecked())(psf, lParam, a, b);
    (((*(*psf).lpVtbl).Release).unwrap_unchecked())(psf);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn SHELL_IsEqualAbsoluteID(a: PCIDLIST_ABSOLUTE, b: PCIDLIST_ABSOLUTE) -> BOOL {
    return ((SHELL_CompareAbsoluteIDs(SHCIDS_CANONICALONLY as LPARAM, a, b) == 0) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn SHELL_IsVerb(pcm: *mut IContextMenu, idCmd: UINT_PTR, Verb: LPCWSTR) -> BOOL {
    let mut hr: HRESULT;
    let mut wide: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    hr = (((*(*pcm).lpVtbl).GetCommandString).unwrap_unchecked())(pcm, idCmd, GCS_VERBW, core::ptr::null_mut(), wide.as_mut_ptr() as LPSTR, _countof!(wide) as u32);
    if hr >= 0 {
        return (lstrcmpiW(wide.as_ptr(), Verb) == 0) as i32;
    }

    let mut ansi: [i8; (MAX_PATH) as usize] = [0; (MAX_PATH) as usize]; // CHAR ansi[_countof(wide)]
    let mut buf: [i8; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    if SHUnicodeToAnsi(Verb, buf.as_mut_ptr(), _countof!(buf) as i32) != 0 {
        hr = (((*(*pcm).lpVtbl).GetCommandString).unwrap_unchecked())(pcm, idCmd, GCS_VERBA, core::ptr::null_mut(), ansi.as_mut_ptr(), _countof!(ansi) as u32);
        if hr >= 0 {
            return (lstrcmpiA(ansi.as_ptr(), buf.as_ptr()) == 0) as i32;
        }
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn SHELL_FindVerbPos(pcm: *mut IContextMenu, idCmdFirst: UINT, hMenu: HMENU, Verb: LPCWSTR) -> i32 {
    let mut i: UINT = 0;
    let c: UINT = (GetMenuItemCount(hMenu)) as UINT;
    while i < c {
        let id: INT_PTR = GetMenuItemIdByPos(hMenu, i);
        if id != -(1) && SHELL_IsVerb(pcm, id.wrapping_sub(idCmdFirst as INT_PTR) as UINT_PTR, Verb) != 0 {
            return i as i32;
        }
        i += 1;
    }
    return -(1);
}
#[no_mangle]
pub unsafe extern "C" fn SHELL_RemoveVerb(pcm: *mut IContextMenu, idCmdFirst: UINT, hMenu: HMENU, Verb: LPCWSTR) {
    let nPos: i32 = SHELL_FindVerbPos(pcm, idCmdFirst, hMenu, Verb);
    if nPos < 0 {
        return;
    }
    let nCount: i32 = GetMenuItemCount(hMenu);
    let bSepBefore: BOOL = (nPos != 0 && IsMenuSeparator(hMenu, (nPos - 1) as UINT) != 0) as BOOL;
    let bSepAfter: BOOL = IsMenuSeparator(hMenu, (nPos + 1) as UINT) as BOOL;
    if DeleteMenu(hMenu, nPos as UINT, MF_BYPOSITION) != 0 {
        if (bSepBefore != 0 && bSepAfter != 0) || (bSepAfter != 0 && nPos == 0) {
            DeleteMenu(hMenu, nPos as UINT, MF_BYPOSITION);
        } else if bSepBefore != 0 && nPos + 1 == nCount {
            DeleteMenu(hMenu, (nPos - 1) as UINT, MF_BYPOSITION);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn _ILIsDesktop(pidl: LPCITEMIDLIST) -> BOOL {
    return (pidl.is_null() || (*pidl).mkid.cb == 0) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn IEILIsEqual(pidl1: LPCITEMIDLIST, pidl2: LPCITEMIDLIST, bUnknown: BOOL) -> BOOL {
    let cb1: UINT = ILGetSize(pidl1);
    let cb2: UINT = ILGetSize(pidl2);
    if cb1 == cb2 && memcmp(pidl1 as *const core::ffi::c_void, pidl2 as *const core::ffi::c_void, cb1 as usize) == 0 {
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn SHDOCVW_PathDeleteInvalidChars(pszDisplayName: LPWSTR) {
    let mut pch: *mut u16;
    let mut pchSrc: *mut u16;
    pch = pszDisplayName;
    pchSrc = pszDisplayName;
    while *pchSrc != 0 {
        if PathIsValidCharW(*pchSrc, (PATH_VALID_ELEMENT) as DWORD) != 0 {
            *pch = *pchSrc;
            pch = pch.add(1);
        }
        pchSrc = pchSrc.add(1);
    }
    *pch = UNICODE_NULL as u16;
}

unsafe extern "C" fn SHDOCVW_CreateShortcut(pszLnkFileName: LPCWSTR, pidlTarget: PCIDLIST_ABSOLUTE, pszDescription: LPCWSTR) -> HRESULT {
    let mut hr: HRESULT;

    let mut psl: CComPtr<IShellLink> = CComPtr::new();
    hr = CoCreateInstance(core::ptr::addr_of!(CLSID_ShellLink), core::ptr::null_mut(), CLSCTX_INPROC_SERVER,
                          core::ptr::addr_of!(IID_IShellLink), psl.GetAddressOf() as *mut *mut core::ffi::c_void);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    (*psl.Get()).SetIDList(pidlTarget);

    if !pszDescription.is_null() {
        (*psl.Get()).SetDescription(pszDescription);
    }

    let mut ppf: CComPtr<IPersistFile> = CComPtr::new();
    hr = (*psl.Get()).QueryInterface(core::ptr::addr_of!(IID_IPersistFile), ppf.GetAddressOf() as *mut *mut core::ffi::c_void);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    return (*ppf.Get()).Save(pszLnkFileName, (TRUE as i32));
}
unsafe extern "C" fn AddFavoriteDialogProc(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let data = &mut *(GetWindowLongPtrW(hwnd, GWLP_USERDATA as i32) as *mut ADDFAVORITEDIALOGDATA);
    let pHdr: *mut NMHDR = lParam as *mut NMHDR;
    if uMsg == WM_NOTIFY as UINT {
        data.IgnoreChanges |= (((*pHdr).code == NM_CLICK as UINT || (*pHdr).code == NM_SETFOCUS as UINT) as i32);
    }
    if uMsg == WM_COMMAND as UINT && HIWORD!(wParam) == (EN_SETFOCUS as u16) {
        data.IgnoreChanges = (((lParam as HWND) != data.hEdit) as i32);
    }
    if uMsg == WM_COMMAND as UINT && HIWORD!(wParam) == (EN_UPDATE as u16) && (lParam as HWND) == data.hEdit && data.IgnoreChanges == 0 {
        SendMessageW(data.hEdit, WM_GETTEXT as UINT, MAX_PATH as WPARAM, data.pszName as LPARAM);
        let mut bad: i32 = (FALSE as i32);
        let mut p: PWSTR = data.pszName;
        while *p != 0 {
            bad |= ((PathIsValidCharW(*p, PATH_VALID_ELEMENT as u32) == 0) as i32);
            p = p.add(1);
        }
        SendMessageW(hwnd, BFFM_ENABLEOK as UINT, 0 as WPARAM, ((bad == 0) as i32) as LPARAM);
    }
    return CallWindowProcW(data.pOrgProc, hwnd, uMsg, wParam, lParam);
}

unsafe extern "system" fn AddFavoriteDialogCallback(hwnd: HWND, uMsg: u32, lParam: LPARAM, lpData: LPARAM) -> i32 {
    let data: &mut ADDFAVORITEDIALOGDATA = &mut *(lpData as *mut ADDFAVORITEDIALOGDATA);
    match uMsg {
        BFFM_INITIALIZED => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (data as *mut _ as LPARAM));
            data.pOrgProc = core::mem::transmute::<LPARAM, WNDPROC>(SetWindowLongPtrW(hwnd, GWLP_WNDPROC, ((AddFavoriteDialogProc as usize) as LPARAM)));
            data.hEdit = FindWindowExW(hwnd, core::ptr::null_mut(), CPP_COM_WSTR_CF7179D37A80.as_ptr(), core::ptr::null_mut());
            SendMessageW(hwnd, WM_SETTEXT, 0, (data.pszCaption as LPARAM));
            SendMessageW(hwnd, WM_NEXTDLGCTL, (data.hEdit as WPARAM), (TRUE) as LPARAM);
            SendMessageW(data.hEdit, WM_SETTEXT, 0, (data.pszName as LPARAM)); // Initialize
        }
        BFFM_SELCHANGED => {
            SendMessageW(data.hEdit, WM_SETTEXT, 0, (data.pszName as LPARAM)); // Restore
        }
        m if m == BFFM_VALIDATEFAILED as u32 => {
            return (TRUE as i32);
        }
        _ => {}
    }
    0
}

unsafe extern "C" fn AddFavoriteDialog(hwnd: HWND, pszDir: PWSTR, pszTitle: PWSTR, pszText: PCWSTR) -> HRESULT {
    let mut pidlBaseDir: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
    let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
    let mut hr: HRESULT = SHParseDisplayName(pszDir as PCWSTR, core::ptr::null_mut(), pidlBaseDir.put(), 0, core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    let mut data: ADDFAVORITEDIALOGDATA = core::mem::zeroed();
    data.pszName = pszTitle;
    data.pszCaption = PathFindFileNameW(pszDir) as PCWSTR;
    let flags: UINT = BIF_RETURNONLYFSDIRS | BIF_EDITBOX | BIF_USENEWUI;
    let mut szBuf: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
    szBuf[0] = UNICODE_NULL;
    let mut info: BROWSEINFOW = core::mem::zeroed();
    info.hwndOwner = hwnd;
    info.pidlRoot = pidlBaseDir.Get();
    info.pszDisplayName = szBuf.as_mut_ptr();
    info.lpszTitle = pszText;
    info.ulFlags = flags;
    info.lpfn = Some(AddFavoriteDialogCallback);
    info.lParam = core::ptr::addr_of_mut!(data) as LPARAM;
    let pidlResult = SHBrowseForFolderW(core::ptr::addr_of_mut!(info));
    if pidlResult.is_null() {
        return S_FALSE;
    }
    pidl.Attach(pidlResult);
    return if SHGetPathFromIDListW(pidl.Get(), pszDir) != 0 { S_OK } else { E_FAIL };
}

#[no_mangle]
pub unsafe extern "system" fn AddUrlToFavorites(
    hwnd: HWND,
    pszUrlW: LPCWSTR,
    pszTitleW: LPCWSTR,
    NoUI: BOOL,
) -> HRESULT {
    if pszUrlW.is_null() || pszTitleW.is_null() {
        return E_INVALIDARG;
    }

    let CoInit = CCoInit::new();
    let mut hr: HRESULT = S_OK;
    let IsUrl: BOOL = PathIsURLW(pszUrlW);
    let pszExt: PCWSTR = if IsUrl != 0 {
        CPP_COM_WSTR_C186F67FBF2C.as_ptr()
    } else {
        CPP_COM_WSTR_FE706C396A0C.as_ptr()
    };
    let mut szTitle: [u16; MAX_PATH as usize] = [0; MAX_PATH as usize];
    StringCchCopyW(szTitle.as_mut_ptr(), (_countof!(szTitle)) as _, pszTitleW);

    let mut szDir: [u16; MAX_PATH as usize] = [0; MAX_PATH as usize];
    if SHGetSpecialFolderPathW(hwnd, szDir.as_mut_ptr(), (CSIDL_FAVORITES as i32), (TRUE) as BOOL) == 0 {
        return E_FAIL;
    }

    if NoUI == 0 {
        let pszText: PCWSTR = if IsUrl != 0 {
            pszUrlW
        } else {
            PathFindFileNameW(pszUrlW) as PCWSTR
        };
        hr = AddFavoriteDialog(hwnd, szDir.as_mut_ptr(), szTitle.as_mut_ptr(), pszText);
        if hr == S_FALSE {
            return hr;
        }
    }
    SHDOCVW_PathDeleteInvalidChars(szTitle.as_mut_ptr());

    let mut szLnk: [u16; (MAX_PATH * 2) as usize] =
        [0; (MAX_PATH * 2) as usize];
    if hr >= 0 {
        hr = StringCchPrintfW!(
            szLnk.as_mut_ptr(),
            _countof!(szLnk),
            CPP_COM_WSTR_7CBCF6E893AD.as_ptr(),
            szDir.as_mut_ptr(),
            szTitle.as_mut_ptr(),
            pszExt,
        );
    }

    if IsUrl != 0 && hr >= 0 {
        // TODO: For the !NoUI case, we should ask the user if they want to overwrite if the file already exists
        hr = if WritePrivateProfileStringW(
            CPP_COM_WSTR_4A1C6E893024.as_ptr(),
            CPP_COM_WSTR_AB04297BDC11.as_ptr(),
            pszUrlW,
            szLnk.as_mut_ptr(),
        ) != 0
        {
            S_OK
        } else {
            E_FAIL
        };
    } else if hr >= 0 {
        let mut bMustCopy: BOOL = 0;
        if NoUI != 0 {
            hr = if SHGetNewLinkInfoW(
                pszUrlW,
                szDir.as_mut_ptr(),
                szLnk.as_mut_ptr(),
                core::ptr::addr_of_mut!(bMustCopy),
                0,
            ) != 0
            {
                S_OK
            } else {
                E_FAIL
            };
        }

        let mut pidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::new();
        if !FAILED_UNEXPECTEDLY!(hr) {
            hr = SHParseDisplayName(
                pszUrlW,
                core::ptr::null_mut(),
                pidl.put(),
                0,
                core::ptr::null_mut(),
            );
        }
        if !FAILED_UNEXPECTEDLY!(hr) {
            hr = SHDOCVW_CreateShortcut(szLnk.as_ptr(), pidl.as_ptr(), core::ptr::null());
        }
    }

    if hr < 0 && NoUI == 0 {
        SHELL_ErrorBox(hwnd, (hr) as u32);
    }
    return hr;
}

impl ADDFAVORITEDIALOGDATA {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
