use crate::prelude::*;

// CFindFolder.cpp's _SearchData as clang lays it out (each CStringA/W is ATL's one pointer).
#[cfg(target_pointer_width = "32")]
const _: () = core::assert!(
    core::mem::size_of::<_SearchData>() == 44
        && core::mem::offset_of!(_SearchData, szQueryA) == 16
        && core::mem::offset_of!(_SearchData, SearchId) == 40
);
#[cfg(target_pointer_width = "64")]
const _: () = core::assert!(
    core::mem::size_of::<_SearchData>() == 88
        && core::mem::offset_of!(_SearchData, szQueryA) == 32
        && core::mem::offset_of!(_SearchData, SearchId) == 80
);
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_29764B4F6E59: [WCHAR; 13] = [0x0053, 0x0065, 0x0061, 0x0072, 0x0063, 0x0068, 0x0048, 0x0069, 0x0064, 0x0064, 0x0065, 0x006E, 0x0000];
pub static CPP_COM_WSTR_5548E462B2EE: [WCHAR; 51] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_E8A4B2EE7EDE: [WCHAR; 2] = [0x002A, 0x0000];

use core::ffi::c_void;

pub type ENCODING = i32;

static mut IS_DATA_UNICODE_DUMMY: i32 = 0;

const CFindFolderContextMenu__ADDITIONAL_MENU_ITEMS: UINT = 2;




















































unsafe extern "system" fn DisplayNameOfW(psf: *mut IShellFolder, pidl: LPCITEMIDLIST, dwFlags: DWORD, pszBuf: LPWSTR, cchBuf: UINT) -> HRESULT {
    *pszBuf = UNICODE_NULL;
    let mut sr: STRRET = core::mem::zeroed();
    let mut hr: HRESULT = (((*(*psf).lpVtbl).GetDisplayNameOf).unwrap_unchecked())(psf, pidl, dwFlags, core::ptr::addr_of_mut!(sr));
    return if (hr) < 0 { hr } else { StrRetToBufW(core::ptr::addr_of_mut!(sr), pidl, pszBuf, cchBuf) };
}

unsafe extern "C" fn GetCommandStringA(
    pCM: *mut IContextMenu,
    Id: UINT_PTR,
    GCS: UINT,
    Buf: LPSTR,
    cchMax: UINT,
) -> HRESULT {
    let mut hr: HRESULT = (*pCM).GetCommandString(
        Id,
        GCS & !GCS_UNICODE,
        core::ptr::null_mut(),
        Buf,
        cchMax,
    );
    if hr < 0 {
        let mut buf: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        hr = (*pCM).GetCommandString(
            Id,
            GCS | GCS_UNICODE,
            core::ptr::null_mut(),
            buf.as_mut_ptr() as LPSTR,
            _countof!(buf),
        );
        if hr >= 0 {
            hr = if SHUnicodeToAnsi(buf.as_ptr(), Buf, cchMax as i32) > 0 {
                S_OK
            } else {
                E_FAIL
            };
        }
    }
    return hr;
}

unsafe extern "C" fn SHELL32_CoCreateInitSF(pidlRoot: *const ITEMIDLIST, ppfti: *mut PERSIST_FOLDER_TARGET_INFO, pidlChild: *const ITEMIDLIST, clsid: *const GUID, riid: REFIID, ppvOut: LPVOID) -> HRESULT {
    let mut hr: HRESULT;
    let mut pShellFolder: CComPtr<IShellFolder> = CComPtr::new();

    hr = SHCoCreateInstance(core::ptr::null(), clsid, core::ptr::null_mut(), core::ptr::addr_of!(IID_IShellFolder), pShellFolder.GetAddressOf() as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    let pidlAbsolute: LPITEMIDLIST = ILCombine(pidlRoot, pidlChild);
    let mut ppf: CComPtr<IPersistFolder> = CComPtr::new();
    let mut ppf3: CComPtr<IPersistFolder3> = CComPtr::new();

    if !ppfti.is_null() && ((*pShellFolder.Get()).QueryInterface(core::ptr::addr_of!(IID_IPersistFolder3), ppf3.GetAddressOf() as *mut *mut core::ffi::c_void) >= 0) {
        (*ppf3.Get()).InitializeEx(core::ptr::null_mut(), pidlAbsolute, ppfti);
    } else if ((*pShellFolder.Get()).QueryInterface(core::ptr::addr_of!(IID_IPersistFolder), ppf.GetAddressOf() as *mut *mut core::ffi::c_void) >= 0) {
        (*ppf.Get()).Initialize(pidlAbsolute);
    }
    ILFree(pidlAbsolute);

    return (*pShellFolder.Get()).QueryInterface(riid, (ppvOut).cast());
}

unsafe extern "system" fn _InsertMenuItemW(hMenu: HMENU, indexMenu: UINT, fByPosition: BOOL, wID: UINT, fType: UINT, dwTypeData: LPCWSTR, fState: UINT) {
    let mut mii: MENUITEMINFOW = core::mem::zeroed();
    let mut wszText: [u16; 100] = [0; 100];

    ZeroMemory!(core::ptr::addr_of_mut!(mii) as *mut _, core::mem::size_of::<MENUITEMINFOW>());
    mii.cbSize = core::mem::size_of::<MENUITEMINFOW>() as UINT;
    if fType == MFT_SEPARATOR {
        mii.fMask = MIIM_ID | MIIM_TYPE;
    } else if fType == MFT_STRING {
        mii.fMask = MIIM_ID | MIIM_TYPE | MIIM_STATE;
        if IS_INTRESOURCE!(dwTypeData) != false {
            if LoadStringW(_AtlBaseModule.GetResourceInstance(), (LOWORD!(dwTypeData as usize as u32)) as UINT, wszText.as_mut_ptr(), _countof!(wszText) as i32) != 0 {
                mii.dwTypeData = wszText.as_mut_ptr();
            } else {
                return;
            }
        } else {
            mii.dwTypeData = dwTypeData as *mut u16;
        }
        mii.fState = fState;
    }

    mii.wID = wID;
    mii.fType = fType;
    InsertMenuItemW(hMenu, indexMenu, fByPosition, core::ptr::addr_of!(mii));
}

unsafe extern "C" fn QueryActiveShellView(pUnkSite: *mut IUnknown, rService: *const GUID, ppSV: *mut *mut IShellView) -> HRESULT {
    let mut pSB: CComPtr<IShellBrowser> = CComPtr::new();
    let hr: HRESULT = IUnknown_QueryService(pUnkSite, rService, core::ptr::addr_of!(IID_IShellBrowser), pSB.GetAddressOf() as *mut *mut core::ffi::c_void);
    return if hr >= 0 { (*pSB.Get()).QueryActiveShellView(ppSV) } else { hr };
}

unsafe extern "C" fn BeginRenameOfShellViewSelection(pUnkSite: *mut IUnknown) -> HRESULT {
    let mut pSV: CComPtr<IShellView> = CComPtr::new();
    let mut hr: HRESULT = QueryActiveShellView(pUnkSite, core::ptr::addr_of!(IID_IShellBrowser), pSV.GetAddressOf());
    if hr < 0 {
        return hr;
    }
    let mut pFV2: CComPtr<IFolderView2> = CComPtr::new();
    hr = (*pSV.Get()).QueryInterface(core::ptr::addr_of!(IID_IFolderView2), pFV2.GetAddressOf() as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        return (*pFV2.Get()).DoRename();
    }
    let mut pSV2: CComPtr<IShellView2> = CComPtr::new();
    hr = (*pSV.Get()).QueryInterface(core::ptr::addr_of!(IID_IShellView2), pSV2.GetAddressOf() as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        return (*pSV2.Get()).HandleRename(core::ptr::null_mut());
    }
    hr
}

unsafe extern "C" fn _ILCreate(lpszPath: LPCWSTR) -> LPITEMIDLIST {
    let lpFSPidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::from_raw(ILCreateFromPathW(lpszPath));
    if lpFSPidl.is_null() {
        return core::ptr::null_mut();
    }
    let lpLastFSPidl: LPITEMIDLIST = ILFindLastID(lpFSPidl.Get());

    let cbPath: SIZE_T = (((PathFindFileNameW(lpszPath).offset_from(lpszPath) + 1) as usize) * core::mem::size_of::<u16>()) as SIZE_T;
    let cbData: SIZE_T = (core::mem::size_of::<WORD>() + (cbPath) as usize + ((*lpLastFSPidl).mkid.cb) as usize) as SIZE_T;
    if cbData > 0xffff {
        return core::ptr::null_mut();
    }
    let pidl: LPITEMIDLIST = SHAlloc(cbData + (core::mem::size_of::<WORD>()) as SIZE_T) as LPITEMIDLIST;
    if pidl.is_null() {
        return core::ptr::null_mut();
    }

    let mut p: LPBYTE = pidl as LPBYTE;
    p = p.add(core::mem::size_of::<WORD>()); // mkid.cb

    let path: PWSTR = p as PWSTR;
    memcpy(p as *mut core::ffi::c_void, lpszPath as *const core::ffi::c_void, (cbPath) as _);
    p = p.add((cbPath) as _);
    *((p as PWSTR).offset(-1)) = UNICODE_NULL; // "C:\" not "C:" (required by ILCreateFromPathW and matches Windows)
    if PathIsRootW(path) == 0 {
        p = p.sub(core::mem::size_of::<u16>());
        *((p as PWSTR).offset(-1)) = UNICODE_NULL; // "C:\folder"
    }

    memcpy(p as *mut core::ffi::c_void, lpLastFSPidl as *const core::ffi::c_void, (*lpLastFSPidl).mkid.cb as usize);
    p = p.add((*lpLastFSPidl).mkid.cb as usize);

    (*pidl).mkid.cb = p.offset_from(pidl as LPBYTE) as u16;
    (*(p as LPITEMIDLIST)).mkid.cb = 0; // the terminator (a word in the C comment, no constant)
    return pidl;
}

unsafe extern "C" fn _ILGetPath(pidl: LPCITEMIDLIST) -> LPCWSTR {
    if pidl.is_null() || (*pidl).mkid.cb == 0 {
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of!((*pidl).mkid.abID) as LPCWSTR;
}

unsafe extern "C" fn _ILGetFSPidl(pidl: LPCITEMIDLIST) -> LPCITEMIDLIST {
    if pidl.is_null() || (*pidl).mkid.cb == 0 {
        return pidl;
    }
    return (core::ptr::addr_of!((*pidl).mkid.abID) as *const BYTE as LPBYTE).add(
        ((wcslen(core::ptr::addr_of!((*pidl).mkid.abID) as *const BYTE as LPCWSTR) + 1)
            * core::mem::size_of::<WCHAR>()) as usize,
    ) as LPCITEMIDLIST;
}

unsafe extern "C" fn _ILCreateAbsolute(pidlChild: LPCITEMIDLIST) -> PIDLIST_ABSOLUTE {
    let mut pidl: PIDLIST_ABSOLUTE = core::ptr::null_mut();
    let pidlFolder: PIDLIST_ABSOLUTE = SHSimpleIDListFromPath(_ILGetPath(pidl)); // FIXME: SHELL32_CreateSimpleIDListFromPath(, DIRECTORY)
    if !pidlFolder.is_null() {
        pidl = ILCombine(pidlFolder, _ILGetFSPidl(pidl));
        ILFree(pidlFolder);
    }
    return pidl;
}

unsafe extern "system" fn ILFreeHelper(pItem: *mut core::ffi::c_void, pCaller: *mut core::ffi::c_void) -> i32 {
    ILFree(pItem as LPITEMIDLIST);
    return (TRUE as i32);
}

// msvcrt's case-insensitive compares: StrStrN's `StrNCmp` template argument.
extern "C" {
    fn _strnicmp(s1: *const CHAR, s2: *const CHAR, n: usize) -> i32;
    fn _wcsnicmp(s1: *const WCHAR, s2: *const WCHAR, n: usize) -> i32;
}

// `StrStrN<CHAR, CStringA, _strnicmp>`
unsafe fn StrStrN__T0(lpFirst: *const CHAR, lpSrch: &CStringA, cchMax: UINT) -> *const CHAR {
    let mut lpFirst = lpFirst;
    if lpFirst.is_null() || lpSrch.IsEmpty() || cchMax == 0 {
        return core::ptr::null();
    }

    let mut i: UINT = cchMax;
    while i > 0 && *lpFirst != 0 {
        if _strnicmp(lpFirst, lpSrch.GetString() as *const CHAR, lpSrch.GetLength() as usize) == 0 {
            return lpFirst;
        }
        i -= 1;
        lpFirst = lpFirst.add(1);
    }

    core::ptr::null()
}

// `StrStrN<WCHAR, CStringW, _wcsnicmp>`
unsafe fn StrStrN__T1(lpFirst: *const WCHAR, lpSrch: &CStringW, cchMax: UINT) -> *const WCHAR {
    let mut lpFirst = lpFirst;
    if lpFirst.is_null() || lpSrch.IsEmpty() || cchMax == 0 {
        return core::ptr::null();
    }

    let mut i: UINT = cchMax;
    while i > 0 && *lpFirst != 0 {
        if _wcsnicmp(lpFirst, lpSrch.GetString(), lpSrch.GetLength() as usize) == 0 {
            return lpFirst;
        }
        i -= 1;
        lpFirst = lpFirst.add(1);
    }

    core::ptr::null()
}

unsafe fn StrFindNIA(lpFirst: *const CHAR, lpSrch: &CStringA, cchMax: UINT) -> BOOL {
    (!StrStrN__T0(lpFirst, lpSrch, cchMax).is_null()) as BOOL
}

unsafe fn StrFindNIW(lpFirst: *const WCHAR, lpSrch: &CStringW, cchMax: UINT) -> BOOL {
    (!StrStrN__T1(lpFirst, lpSrch, cchMax).is_null()) as BOOL
}

unsafe extern "C" fn IsDataUnicode(
    Buffer: PVOID,
    BufferSize: DWORD,
    Encoding: *mut ENCODING,
    SkipBytes: PDWORD,
) -> BOOL {
    let pBytes: PBYTE = Buffer as PBYTE;
    let mut encFile: ENCODING = ENCODING_ANSI;
    let mut dwPos: DWORD = 0;

    /* Look for Byte Order Marks */
    if (BufferSize >= 2)
        && (*pBytes.add(0 as usize) == 0xFF)
        && (*pBytes.add(1 as usize) == 0xFE)
    {
        encFile = ENCODING_UTF16LE;
        dwPos = 2;
    } else if (BufferSize >= 2)
        && (*pBytes.add(0 as usize) == 0xFE)
        && (*pBytes.add(1 as usize) == 0xFF)
    {
        encFile = ENCODING_UTF16BE;
        dwPos = 2;
    } else if (BufferSize >= 3)
        && (*pBytes.add(0 as usize) == 0xEF)
        && (*pBytes.add(1 as usize) == 0xBB)
        && (*pBytes.add(2 as usize) == 0xBF)
    {
        encFile = ENCODING_UTF8;
        dwPos = 3;
    } else {
        /* Try using statistical analysis. */
        let mut Tests: INT = ((IS_TEXT_UNICODE_NOT_ASCII_MASK
            | IS_TEXT_UNICODE_NOT_UNICODE_MASK
            | IS_TEXT_UNICODE_REVERSE_MASK
            | IS_TEXT_UNICODE_UNICODE_MASK)
            & (!IS_TEXT_UNKNOWN_FLAGS_MASK) as u32) as INT;
        let mut Results: INT;

        IsTextUnicode(Buffer, (BufferSize) as i32, core::ptr::addr_of_mut!(Tests));
        Results = Tests;

        /* Filter out NULL_BYTES and ILLEGAL_CHARS flags. */
        Results &= (!(IS_TEXT_UNICODE_NULL_BYTES | IS_TEXT_UNICODE_ILLEGAL_CHARS)) as i32;

        if (Results & (IS_TEXT_UNICODE_NOT_UNICODE_MASK as INT)) == 0
            && (Results & (IS_TEXT_UNICODE_REVERSE_MASK as INT)) == 0
            && (Results & (IS_TEXT_UNICODE_UNICODE_MASK as INT)) != 0
            && (Tests & (IS_TEXT_UNICODE_NULL_BYTES as INT)) != 0
        {
            encFile = ENCODING_UTF16LE;
            dwPos = if (Results & (IS_TEXT_UNICODE_SIGNATURE as INT)) != 0 {
                2
            } else {
                0
            };
        } else if (Results & (IS_TEXT_UNICODE_NOT_UNICODE_MASK as INT)) == 0
            && (Results & (IS_TEXT_UNICODE_UNICODE_MASK as INT)) == 0
            && (Results & (IS_TEXT_UNICODE_REVERSE_MASK as INT)) != 0
            && (Tests & (IS_TEXT_UNICODE_NULL_BYTES as INT)) != 0
        {
            encFile = ENCODING_UTF16BE;
            dwPos = if (Results & (IS_TEXT_UNICODE_REVERSE_SIGNATURE as INT)) != 0 {
                2
            } else {
                0
            };
        } else {
            /* FIXME: In case of failure, assume ANSI. */
            encFile = ENCODING_ANSI; // ENCODING_UTF8;
            dwPos = 0;
        }
    }

    if !Encoding.is_null() {
        *Encoding = encFile;
    }
    if !SkipBytes.is_null() {
        *SkipBytes = dwPos;
    }

    return (encFile != ENCODING_ANSI) as BOOL;
}

unsafe extern "C" fn SearchFile(lpFilePath: LPCWSTR, pSearchData: *mut _SearchData) -> BOOL {
    let hFile: HANDLE = CreateFileW(lpFilePath, GENERIC_READ, 0, core::ptr::null_mut(), OPEN_EXISTING, FILE_ATTRIBUTE_READONLY, core::ptr::null_mut());
    if hFile == INVALID_HANDLE_VALUE {
        return (FALSE) as BOOL;
    }

    // FIXME: support large file
    let size: DWORD = GetFileSize(hFile, core::ptr::null_mut());
    if size == 0 || size == INVALID_FILE_SIZE {
        CloseHandle(hFile);
        return (FALSE) as BOOL;
    }

    let hFileMap: HANDLE = CreateFileMappingW(hFile, core::ptr::null_mut(), PAGE_READONLY, 0, size, core::ptr::null_mut());
    CloseHandle(hFile);
    if hFileMap == INVALID_HANDLE_VALUE {
        return (FALSE) as BOOL;
    }

    let pbContents: LPBYTE = MapViewOfFile(hFileMap, FILE_MAP_READ, 0, 0, (size) as SIZE_T) as LPBYTE;
    CloseHandle(hFileMap);
    if pbContents.is_null() {
        return (FALSE) as BOOL;
    }

    let mut encoding: ENCODING = core::mem::zeroed();
    IsDataUnicode(pbContents as PVOID, size, core::ptr::addr_of_mut!(encoding), core::ptr::null_mut());

    let mut bFound: BOOL = 0;
    match encoding {
        ENCODING_UTF16LE => {
            // UTF-16
            bFound = StrFindNIW(pbContents as LPCWSTR, &(*pSearchData).szQueryW, size / (core::mem::size_of::<WCHAR>()) as DWORD);
        }
        ENCODING_UTF16BE => {
            // UTF-16 BE
            bFound = StrFindNIW(pbContents as LPCWSTR, &(*pSearchData).szQueryU16BE, size / (core::mem::size_of::<WCHAR>()) as DWORD);
        }
        ENCODING_UTF8 => {
            // UTF-8
            bFound = StrFindNIA(pbContents as LPCSTR, &(*pSearchData).szQueryU8, size / (core::mem::size_of::<CHAR>()) as DWORD);
        }
        ENCODING_ANSI | _ => {
            // ANSI or UTF-8 without BOM
            bFound = StrFindNIA(pbContents as LPCSTR, &(*pSearchData).szQueryA, size / (core::mem::size_of::<CHAR>()) as DWORD);
            if bFound == 0 && (*pSearchData).szQueryA != (*pSearchData).szQueryU8 {
                bFound = StrFindNIA(pbContents as LPCSTR, &(*pSearchData).szQueryU8, size / (core::mem::size_of::<CHAR>()) as DWORD);
            }
        }
    }

    UnmapViewOfFile(pbContents as LPVOID);
    return bFound;
}

unsafe extern "C" fn FileNameMatch(FindDataFileName: LPCWSTR, pSearchData: *mut _SearchData) -> BOOL {
    if (*pSearchData).szFileName.IsEmpty() || PathMatchSpecW(FindDataFileName, (*pSearchData).szFileName.GetString()) != 0 {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn ContentsMatch(szPath: LPCWSTR, pSearchData: *mut _SearchData) -> BOOL {
    if (*pSearchData).szQueryA.IsEmpty() != false || SearchFile(szPath, pSearchData) != 0 {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn AttribHiddenMatch(FileAttributes: DWORD, pSearchData: *mut _SearchData) -> BOOL {
    if !(FileAttributes & FILE_ATTRIBUTE_HIDDEN != 0) || ((*pSearchData).SearchHidden != 0) {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn PostUpdate(Msg: UINT, pszText: LPCWSTR, Data: &_SearchData) {
    let mut pszDup: LPWSTR = core::ptr::null_mut();
    if (SHStrDupW(pszText, core::ptr::addr_of_mut!(pszDup)) as i32) < 0 {
        return;
    }
    if PostMessageW(Data.hwnd, Msg, Data.SearchId as WPARAM, pszDup as LPARAM) == 0 {
        SHFree(pszDup as LPVOID);
    }
}
unsafe extern "C" fn RecursiveFind(lpPath: LPCWSTR, pSearchData: *mut _SearchData) -> UINT {
    if WaitForSingleObject((*pSearchData).hStopEvent, 0) != WAIT_TIMEOUT {
        return 0;
    }

    let mut szPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut FindData: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut hFindFile: HANDLE;
    let mut bMoreFiles: BOOL = (TRUE) as BOOL;
    let mut uTotalFound: UINT = 0;

    PathCombineW(szPath.as_mut_ptr(), lpPath, CPP_COM_WSTR_E8A4B2EE7EDE.as_ptr());

    hFindFile = FindFirstFileW(szPath.as_ptr(), &mut FindData);
    while bMoreFiles != 0 && hFindFile != INVALID_HANDLE_VALUE {
        'body: {
            if IS_DOTS!(FindData.cFileName.as_ptr()) {
                break 'body;
            }

            PathCombineW(szPath.as_mut_ptr(), lpPath, FindData.cFileName.as_ptr());

            if (FindData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0 {
                let mut status = CStringW::new();
                if (*pSearchData).szQueryW.IsEmpty()
                    && FileNameMatch(FindData.cFileName.as_ptr(), pSearchData) != 0
                    && AttribHiddenMatch(FindData.dwFileAttributes, pSearchData) != 0
                {
                    PostUpdate(WM_SEARCH_ADD_RESULT, szPath.as_ptr(), &(*pSearchData));
                    uTotalFound += 1;
                }
                atl_format_id!(status, IDS_SEARCH_FOLDER, FindData.cFileName.as_ptr());
                PostUpdate(WM_SEARCH_UPDATE_STATUS, status.GetBuffer(0), &(*pSearchData));

                uTotalFound += RecursiveFind(szPath.as_ptr(), pSearchData);
            } else if FileNameMatch(FindData.cFileName.as_ptr(), pSearchData) != 0
                && AttribHiddenMatch(FindData.dwFileAttributes, pSearchData) != 0
                && ContentsMatch(szPath.as_ptr(), pSearchData) != 0
            {
                PostUpdate(WM_SEARCH_ADD_RESULT, szPath.as_ptr(), &(*pSearchData));
                uTotalFound += 1;
            }
        }
        bMoreFiles = FindNextFileW(hFindFile, &mut FindData);
    }

    if hFindFile != INVALID_HANDLE_VALUE {
        FindClose(hFindFile);
    }

    return uTotalFound;
}

impl CFindFolder {
    pub unsafe fn GetDefaultSearchGUID(&mut self, pguid: *mut GUID,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn EnumSearches(&mut self, ppenum: *mut *mut IEnumExtraSearch,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn GetDefaultColumn(&mut self, arg0: DWORD, pSort: *mut ULONG, pDisplay: *mut ULONG) -> HRESULT {
        let this_: *mut Self = self;
        if !pSort.is_null() {
            *pSort = COL_NAME_INDEX;
        }
        if !pDisplay.is_null() {
            *pDisplay = COL_NAME_INDEX;
        }
        return S_OK;
    }
    pub unsafe fn GetDefaultColumnState(&mut self, iColumn: UINT, pcsFlags: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if pcsFlags.is_null() {
            return E_INVALIDARG;
        }
        if iColumn >= _countof!(g_ColumnDefs) {
            return (*(*this_).m_pisfInner.Get()).GetDefaultColumnState(iColumn - _countof!(g_ColumnDefs) + 1, pcsFlags);
        }
        *pcsFlags = g_ColumnDefs[iColumn as usize].dwDefaultState;
        return S_OK;
    }
    pub unsafe fn GetDetailsEx(&mut self, pidl: PCUITEMID_CHILD, pscid: *const SHCOLUMNID, pv: *mut VARIANT) -> HRESULT {
        let this_: *mut Self = self;
        // FIXME: Handle COL_LOCATION_INDEX and COL_RELEVANCE_INDEX
        let mut pFolder: CComPtr<IShellFolder2> = CComPtr::new();
        let mut pChild: PCUITEMID_CHILD = core::ptr::null_mut();
        if (*this_).GetFSFolder2AndChild(pidl, pFolder.GetAddressOf(), core::ptr::addr_of_mut!(pChild)) >= 0 {
            return (*pFolder.Get()).GetDetailsEx(pChild, pscid, pv);
        }
        return E_FAIL;
    }
    pub unsafe fn GetDetailsOf(&mut self, pidl: PCUITEMID_CHILD, iColumn: UINT, pDetails: *mut SHELLDETAILS) -> HRESULT {
        let this_: *mut Self = self;
        if iColumn >= (_countof!(g_ColumnDefs) as UINT) {
            let FSColumn: UINT = iColumn - (_countof!(g_ColumnDefs) as UINT) + 1;
            if !pidl.is_null() {
                let mut pFolder: CComPtr<IShellFolder2> = CComPtr::new();
                let mut pChild: PCUITEMID_CHILD = core::mem::zeroed();
                if (*this_).GetFSFolder2AndChild(pidl, pFolder.GetAddressOf(), core::ptr::addr_of_mut!(pChild)) >= 0 {
                    return (*pFolder.Get()).GetDetailsOf(pChild, FSColumn, pDetails);
                }
            }
            return (*(*this_).m_pisfInner.Get()).GetDetailsOf(pidl, FSColumn, pDetails); // Column header info
        }

        (*pDetails).cxChar = g_ColumnDefs[iColumn as usize].cxChar;
        (*pDetails).fmt = g_ColumnDefs[iColumn as usize].fmt;
        if pidl.is_null() {
            return SHSetStrRet!(core::ptr::addr_of_mut!((*pDetails).str_), _AtlBaseModule.GetResourceInstance(), g_ColumnDefs[iColumn as usize].iResource);
        }

        if iColumn == COL_LOCATION_INDEX {
            return SHSetStrRet!(core::ptr::addr_of_mut!((*pDetails).str_), _ILGetPath(pidl));
        }

        if iColumn == COL_RELEVANCE_INDEX {
            // TODO: Fill once the relevance is calculated
            return SHSetStrRetEmpty(core::ptr::addr_of_mut!((*pDetails).str_));
        }

        ATLASSERT!(iColumn == COL_NAME_INDEX);
        return (*this_).GetDisplayNameOf(pidl, (SHGDN_NORMAL | SHGDN_INFOLDER), core::ptr::addr_of_mut!((*pDetails).str_));
    }
    pub unsafe fn MapColumnToSCID(&mut self, iColumn: UINT,
        pscid: *mut SHCOLUMNID,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn ParseDisplayName(&mut self, hwndOwner: HWND,
        pbc: LPBC,
        lpszDisplayName: LPOLESTR,
        pchEaten: *mut ULONG,
        ppidl: *mut PIDLIST_RELATIVE,
        pdwAttributes: *mut ULONG,
    ) -> HRESULT {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
        E_NOTIMPL
    }
    pub unsafe fn EnumObjects(&mut self, hwndOwner: HWND, dwFlags: DWORD, ppEnumIDList: *mut LPENUMIDLIST) -> HRESULT {
        let this_: *mut Self = self;
        *ppEnumIDList = core::ptr::null_mut();
        return S_FALSE;
    }
    pub unsafe fn BindToObject(&mut self, pidl: PCUIDLIST_RELATIVE, pbcReserved: LPBC, riid: &IID, ppvOut: *mut LPVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        let mut pInnerFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlChild: PCUITEMID_CHILD = core::mem::zeroed();
        hr = (*this_).GetFSFolderAndChild(pidl, pInnerFolder.GetAddressOf(), &mut pidlChild);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        return (*pInnerFolder.Get()).BindToObject(pidlChild, pbcReserved, riid, ppvOut);
    }
    pub unsafe fn BindToStorage(&mut self, pidl: PCUIDLIST_RELATIVE, pbcReserved: LPBC, riid: &IID, ppvOut: *mut LPVOID) -> HRESULT {
        let this_: *mut Self = self;
        UNIMPLEMENTED!();
        return E_NOTIMPL;
    }
    pub unsafe fn CompareIDs(&mut self, lParam: LPARAM, pidl1: PCUIDLIST_RELATIVE, pidl2: PCUIDLIST_RELATIVE) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        let mut wColumn: u16 = LOWORD!(lParam) as u16;
        match (wColumn) as u32 {
            COL_NAME_INDEX => {
                // Name
                C_ASSERT!(COL_NAME_INDEX == 0); // SHELL32::SHFSF_COL_NAME
                // We can have more than one item with the same filename, in this case, look at the path as well.
                // When DefView wants to identify a specific item, it will use the SHCIDS_CANONICALONLY flag.
                hr = (*(*this_).m_pisfInner.Get()).CompareIDs((MAKELONG!(0, HIWORD!(lParam))) as LPARAM, _ILGetFSPidl(pidl1), _ILGetFSPidl(pidl2));
                if hr == S_EQUAL && (lParam & (((SHCIDS_CANONICALONLY | SHCIDS_ALLFIELDS)) as LPARAM)) != 0 {
                    hr = (*this_).CompareIDs((COL_LOCATION_INDEX) as LPARAM, pidl1, pidl2);
                }
                return hr;
            }
            COL_LOCATION_INDEX => {
                // Path
                return MAKE_COMPARE_HRESULT!(StrCmpW(_ILGetPath(pidl1), _ILGetPath(pidl2)));
            }
            COL_RELEVANCE_INDEX => {
                // Relevance
                return E_NOTIMPL;
            }
            _ => {
                // Default columns
                wColumn = wColumn.wrapping_sub((_countof!(g_ColumnDefs) - 1) as u16);
            }
        }
        return (*(*this_).m_pisfInner.Get()).CompareIDs((MAKELONG!(wColumn, HIWORD!(lParam))) as LPARAM, _ILGetFSPidl(pidl1), _ILGetFSPidl(pidl2));
    }
    pub unsafe fn CreateViewObject(&mut self, hwndOwner: HWND, riid: &IID, ppvOut: *mut LPVOID) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualGUID!(&(*riid), &(IID_IShellView)) {
            let mut sfvparams: SFV_CREATE = core::mem::zeroed();
            sfvparams.cbSize = core::mem::size_of::<SFV_CREATE>() as _;
            sfvparams.pshf = core::ptr::addr_of_mut!((*this_).__base5) as *mut _;
            sfvparams.psfvcb = core::ptr::addr_of_mut!((*this_).__base5) as *mut _;
            let hr: HRESULT = SHCreateShellFolderView(core::ptr::addr_of_mut!(sfvparams), ppvOut as *mut *mut IShellView);
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }

            return (*(*ppvOut as *mut IShellView)).QueryInterface(&IID_IShellFolderView, (*this_).m_shellFolderView.GetAddressOf() as *mut *mut core::ffi::c_void);
        }
        return E_NOINTERFACE;
    }
    pub unsafe fn GetAttributesOf(&mut self, cidl: UINT, apidl: PCUITEMID_CHILD_ARRAY, rgfInOut: *mut DWORD) -> HRESULT {
        let this_: *mut Self = self;
        if cidl == 0 {
            *rgfInOut &= SFGAO_BROWSABLE; // TODO: SFGAO_CANRENAME?
            return S_OK;
        }

        let mut hr: HRESULT = E_INVALIDARG;
        let mut i: UINT = 0;
        while i < cidl {
            let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
            let mut pidlChild: PCUITEMID_CHILD = core::ptr::null_mut();
            hr = (*this_).GetFSFolderAndChild(
                *apidl.add(i as usize),
                pFolder.GetAddressOf(),
                core::ptr::addr_of_mut!(pidlChild),
            );
            if FAILED_UNEXPECTEDLY!(hr) != false {
                break;
            }
            hr = (*pFolder.Get()).GetAttributesOf(
                1,
                core::ptr::addr_of_mut!(pidlChild),
                rgfInOut,
            );
            if hr < 0 {
                break;
            }
            i += 1;
        }
        hr
    }
    pub unsafe fn GetUIObjectOf(&mut self, hwndOwner: HWND, cidl: UINT, apidl: PCUITEMID_CHILD_ARRAY, riid: &IID, prgfInOut: *mut UINT, ppvOut: *mut LPVOID) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = 0;
        if cidl <= 0 {
            return E_INVALIDARG;
        }

        let mut aFSPidlAlloc: CComHeapPtr<PCITEMID_CHILD> = CComHeapPtr::new();
        let mut pidlSingleBuffer: PCITEMID_CHILD = core::ptr::null_mut();
        let mut aFSPidl: *mut PCITEMID_CHILD = core::ptr::addr_of_mut!(pidlSingleBuffer); // Optimize for single item callers
        if cidl != 1 {
            if IsEqualGUID!(&(*riid), &(IID_IDataObject)) {
                let hDpa: HDPA = (*this_).CreateAbsolutePidlArray(cidl, apidl);
                if !hDpa.is_null() {
                    DPA_Sort(hDpa, Some(CFindFolder::SortItemsForDataObject), 0);
                    let mut pidlRoot: ITEMIDLIST = core::mem::zeroed();
                    hr = SHCreateFileDataObject(core::ptr::addr_of_mut!(pidlRoot), cidl, DPA_GetPtrPtr!(hDpa) as PCUITEMID_CHILD_ARRAY,
                                                core::ptr::null_mut(), ppvOut as *mut *mut IDataObject);
                    (*this_).FreePidlArray(hDpa);
                    return hr;
                }
            }

            aFSPidlAlloc.Allocate(cidl as usize);
            aFSPidl = aFSPidlAlloc.Get();
        }
        let mut i: UINT = 0;
        while i < cidl {
            *aFSPidl.add(i as usize) = _ILGetFSPidl(*apidl.add(i as usize)) as PCITEMID_CHILD;
            i += 1;
        }

        if IsEqualGUID!(&(*riid), &(IID_IContextMenu)) {
            // FIXME: Use CDefFolderMenu_Create2(..., AddFSClassKeysToArray())
            let mut folderPidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::from_raw(
                ILCreateFromPathW(_ILGetPath(*apidl.add(0 as usize))) as *mut ITEMIDLIST);
            if folderPidl.is_null() {
                return E_OUTOFMEMORY;
            }
            let mut pDesktopFolder: CComPtr<IShellFolder> = CComPtr::new();
            hr = SHGetDesktopFolder(pDesktopFolder.GetAddressOf());
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
            let mut pShellFolder: CComPtr<IShellFolder> = CComPtr::new();
            hr = (*pDesktopFolder.Get()).BindToObject(folderPidl.Get() as PCUIDLIST_RELATIVE, core::ptr::null_mut(), &IID_IShellFolder, pShellFolder.GetAddressOf() as *mut LPVOID);
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
            let mut pContextMenu: CComPtr<IContextMenu> = CComPtr::new();
            hr = (*pShellFolder.Get()).GetUIObjectOf(hwndOwner, cidl, aFSPidl as PCUITEMID_CHILD_ARRAY, riid, prgfInOut, pContextMenu.GetAddressOf() as *mut LPVOID);
            if FAILED_UNEXPECTEDLY!(hr) {
                return hr;
            }
            return CFindFolderContextMenu::Create((*this_).m_shellFolderView.Get(), cidl, pContextMenu.Get(), ppvOut as *mut *mut IContextMenu);
        }

        let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
        hr = (*this_).GetFSFolderAndChild(*apidl.add(0 as usize) as LPCITEMIDLIST, pFolder.GetAddressOf(), core::ptr::null_mut());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        return (*pFolder.Get()).GetUIObjectOf(hwndOwner, cidl, aFSPidl as PCUITEMID_CHILD_ARRAY, riid, prgfInOut, ppvOut);
    }
    pub unsafe fn GetDisplayNameOf(&mut self, pidl: PCUITEMID_CHILD, dwFlags: DWORD, pName: LPSTRRET) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT;
        let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlChild: PCUITEMID_CHILD = core::mem::zeroed();
        hr = (*this_).GetFSFolderAndChild(pidl, pFolder.GetAddressOf() as *mut *mut IShellFolder, &mut pidlChild);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        return (*pFolder.Get()).GetDisplayNameOf(pidlChild, dwFlags, pName);
    }
    pub unsafe fn SetNameOf(&mut self, hwndOwner: HWND, pidl: PCUITEMID_CHILD, lpName: LPCOLESTR, dwFlags: DWORD, pPidlOut: *mut PITEMID_CHILD) -> HRESULT {
        let this_: *mut Self = self;
        if pPidlOut.is_null() {
            return E_INVALIDARG; // Our pidls are special, the caller must get it from us and not from parsing
        }
        *pPidlOut = core::ptr::null_mut();

        let mut hr: HRESULT;
        let mut pFolder: CComPtr<IShellFolder> = CComPtr::new();
        let mut pidlChild: PCUITEMID_CHILD = core::ptr::null_mut();
        hr = (*this_).GetFSFolderAndChild(pidl, pFolder.GetAddressOf(), core::ptr::addr_of_mut!(pidlChild));
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let pszDir: PCWSTR = _ILGetPath(pidl);
        let pszFull: PWSTR = SHAlloc(((wcslen(pszDir) + (MAX_PATH) as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as PWSTR;
        if pszFull.is_null() {
            return E_OUTOFMEMORY;
        }

        let mut pidlRawNew: PITEMID_CHILD = core::ptr::null_mut();
        hr = (*pFolder.Get()).SetNameOf(hwndOwner, pidlChild, lpName, dwFlags, core::ptr::addr_of_mut!(pidlRawNew));
        if (hr >= 0) && !pidlRawNew.is_null() {
            let mut szFileName = [0 as WCHAR; (MAX_PATH) as _];
            hr = DisplayNameOfW(pFolder.Get(), pidlRawNew, SHGDN_FORPARSING | SHGDN_INFOLDER, szFileName.as_mut_ptr(), _countof!(szFileName));
            ILFree(pidlRawNew);
            PathCombineW(pszFull, pszDir, szFileName.as_ptr());
            if hr >= 0 {
                *pPidlOut = _ILCreate(pszFull);
                hr = if !(*pPidlOut).is_null() { S_OK } else { E_OUTOFMEMORY };
            }
        }
        SHFree(pszFull as LPVOID);
        return hr;
    }
    pub unsafe fn MessageSFVCB(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> HRESULT {
        let this_: *mut Self = self;
        match uMsg {
            SFVM_DEFVIEWMODE => {
                let pViewMode: *mut FOLDERVIEWMODE = lParam as usize as *mut FOLDERVIEWMODE;
                *pViewMode = FVM_DETAILS;
                return S_OK;
            }
            SFVM_WINDOWCREATED => {
                // Subclass window to receive window messages
                (*this_).SubclassWindow(wParam as usize as HWND);

                // Get shell browser for updating status bar text
                let mut hr: HRESULT = IUnknown_QueryService(
                    (*this_).m_shellFolderView.Get() as *mut IUnknown,
                    &IID_IShellBrowser, // SID_SShellBrowser
                    core::ptr::addr_of!(IID_IShellBrowser),
                    (*this_).m_shellBrowser.GetAddressOf() as *mut *mut core::ffi::c_void,
                );
                if FAILED_UNEXPECTEDLY!(hr) {
                    return hr;
                }

                // Open search bar
                let mut pWebBrowser2: CComPtr<IWebBrowser2> = CComPtr::new();
                hr = (*(*this_).m_shellBrowser.Get()).QueryInterface(
                    &IID_IWebBrowser2,
                    pWebBrowser2.GetAddressOf() as *mut *mut core::ffi::c_void,
                );
                if FAILED_UNEXPECTEDLY!(hr) {
                    return hr;
                }
                let mut wszGuid: [u16; 39] = [0; 39];
                StringFromGUID2(
                    core::ptr::addr_of!(CLSID_FileSearchBand),
                    wszGuid.as_mut_ptr(),
                    (_countof!(wszGuid)) as INT,
                );
                let mut searchBar: CComVariant = CComVariant::from_olestr(wszGuid.as_ptr());
                return (*pWebBrowser2.Get()).ShowBrowserBar(
                    core::ptr::addr_of_mut!(searchBar) as *mut VARIANT,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                );
            }
            SFVM_WINDOWCLOSING => {
                (*this_).__base0.SendMessageW__0(
                    WM_SEARCH_STOP,
                    0,
                    0,
                );

                // [CORE-20504] LVN_ITEMACTIVATE in the DefView ListView can trigger a navigation that destroys this IShellFolder,
                // unsubclass now so we don't get a message after our "this" is dead.
                (*this_).UnsubclassWindow();
                (*this_).m_shellFolderView.assign(core::ptr::null_mut());
                (*this_).m_shellBrowser.assign(core::ptr::null_mut());
                return S_OK;
            }
            SFVM_GETCOMMANDDIR => {
                let mut hr: HRESULT = E_FAIL;
                if !(*this_).m_shellFolderView.is_null() {
                    let mut apidl: *mut PCUITEMID_CHILD = core::ptr::null_mut();
                    let mut cidl: UINT = 0;
                    hr = (*(*this_).m_shellFolderView.Get()).GetSelectedObjects(
                        core::ptr::addr_of_mut!(apidl),
                        core::ptr::addr_of_mut!(cidl),
                    );
                    if hr >= 0 {
                        if cidl != 0 {
                            hr = StringCchCopyW(
                                lParam as usize as PWSTR,
                                (wParam) as _,
                                _ILGetPath(
                                    *apidl.add(0 as usize) as LPCITEMIDLIST,
                                ),
                            );
                        }
                        LocalFree(apidl as *mut core::ffi::c_void);
                    }
                }
                return hr;
            }
            // TODO: SFVM_GETCOLUMNSTREAM
            _ => {}
        }
        return E_NOTIMPL;
    }
    pub unsafe fn GetMaxLength(&mut self, pszName: LPCWSTR, piMaxNameLen: *mut i32) -> HRESULT {
        let this_: *mut Self = self;
        let mut pLimits: CComPtr<IItemNameLimits> = CComPtr::new();
        let hr: HRESULT = (*(*this_).m_pisfInner.Get()).QueryInterface(&IID_IItemNameLimits, pLimits.GetAddressOf() as *mut *mut core::ffi::c_void);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        } else {
            return (*pLimits.Get()).GetMaxLength(pszName, piMaxNameLen);
        }
    }
    pub unsafe fn GetValidCharacters(&mut self, ppwszValidChars: *mut LPWSTR, ppwszInvalidChars: *mut LPWSTR) -> HRESULT {
        let this_: *mut Self = self;
        let mut pLimits: CComPtr<IItemNameLimits> = CComPtr::new();
        let hr: HRESULT = (*(*this_).m_pisfInner.Get()).QueryInterface(&IID_IItemNameLimits, pLimits.GetAddressOf() as *mut *mut core::ffi::c_void);
        return if FAILED_UNEXPECTEDLY!(hr) != false { hr } else { (*pLimits.Get()).GetValidCharacters(ppwszValidChars, ppwszInvalidChars) };
    }
    pub unsafe fn GetFSFolderAndChild(&mut self, pidl: LPCITEMIDLIST, ppSF: *mut *mut IShellFolder, ppidlLast: *mut PCUITEMID_CHILD) -> HRESULT {
        let this_: *mut Self = self;
        ATLASSERT!(!(*this_).m_pSfDesktop.is_null());
        let path: PCWSTR = _ILGetPath(pidl);
        if path.is_null() || *path.add(0) == 0 {
            return E_INVALIDARG;
        }
        let pidlFolder: PIDLIST_ABSOLUTE = ILCreateFromPathW(path); // FIXME: SHELL32_CreateSimpleIDListFromPath(, DIRECTORY);
        if pidlFolder.is_null() {
            return E_FAIL;
        }
        let mut hr: HRESULT = (*(*this_).m_pSfDesktop.Get()).BindToObject(pidlFolder, core::ptr::null_mut(), &IID_IShellFolder, ppSF as *mut LPVOID);
        ILFree(pidlFolder);
        if !ppidlLast.is_null() {
            *ppidlLast = _ILGetFSPidl(pidl);
        }
        return hr;
    }
    pub unsafe fn GetFSFolder2AndChild(&mut self, pidl: LPCITEMIDLIST, ppSF: *mut *mut IShellFolder2, ppidlLast: *mut PCUITEMID_CHILD) -> HRESULT {
        let this_: *mut Self = self;
        let mut pSF1: CComPtr<IShellFolder> = CComPtr::new();
        let mut hr: HRESULT = (*this_).GetFSFolderAndChild(pidl, pSF1.GetAddressOf(), ppidlLast);
        if ((hr) >= 0) {
            hr = (*pSF1.Get()).QueryInterface(&IID_IShellFolder2, ppSF as *mut *mut core::ffi::c_void);
        }
        return hr;
    }
    pub unsafe fn FreePidlArray(&mut self, hDpa: HDPA) {
        let this_: *mut Self = self;
        DPA_DestroyCallback(hDpa, Some(ILFreeHelper), core::ptr::null_mut());
    }
    pub unsafe fn CreateAbsolutePidlArray(&mut self, cidl: UINT, apidl: PCUITEMID_CHILD_ARRAY) -> HDPA {
        let this_: *mut Self = self;
        let mut hDpa: HDPA = DPA_Create((cidl / 2) as i32);
        if !hDpa.is_null() {
            let mut i: UINT = 0;
            while i < cidl {
                'body: {
                    let pidl: PIDLIST_ABSOLUTE = _ILCreateAbsolute(*apidl.add(i as usize));
                    if !pidl.is_null() {
                        if DPA_InsertPtr(hDpa, (i) as i32, (pidl).cast()) >= 0 {
                            break 'body;
                        }
                        ILFree(pidl);
                    }
                    (*this_).FreePidlArray(hDpa);
                    return core::ptr::null_mut();
                }
                i += 1;
            }
        }
        return hDpa;
    }
    pub unsafe extern "system" fn SortItemsForDataObject(p1: *mut core::ffi::c_void, p2: *mut core::ffi::c_void, lparam: LPARAM) -> i32 {
        // For Delete/Move operations, a subfolder/file needs to come before the parent folder
        return (ILGetSize(p1 as LPCITEMIDLIST) as u32).wrapping_sub(ILGetSize(p2 as LPCITEMIDLIST) as u32) as i32;
    }
    pub unsafe fn NotifyConnections(&mut self, id: DISPID) {
        let this_: *mut Self = self;
        let mut dispatchParams: DISPPARAMS = core::mem::zeroed();
        let subscribers: &mut CComDynamicUnkArray = &mut (*this_).__base8.m_vec;
        let mut pSubscriber: *mut *mut IUnknown = (subscribers.begin()).cast();
        while pSubscriber < (subscribers.end()).cast() {
            'body: {
                if (*pSubscriber).is_null() {
                    break 'body;
                }

                let mut pDispatch: CComPtr<IDispatch> = CComPtr::new();
                let hResult: HRESULT = (**pSubscriber).QueryInterface(
                    &IID_IDispatch,
                    pDispatch.GetAddressOf() as *mut *mut core::ffi::c_void,
                );
                if FAILED_UNEXPECTEDLY!(hResult) == false {
                    (*pDispatch.Get()).Invoke(
                        id,
                        &GUID_NULL,
                        0,
                        (DISPATCH_METHOD as u16),
                        core::ptr::addr_of_mut!(dispatchParams),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    );
                }
            }
            pSubscriber = pSubscriber.add(1);
        }
    }
    pub unsafe extern "system" fn SearchThreadProc(lpParameter: LPVOID) -> DWORD {
        let data: *mut _SearchData = lpParameter as *mut _SearchData;

        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);

        let hrCoInit: HRESULT = CoInitializeEx(core::ptr::null_mut(), COINIT_MULTITHREADED);

        (*(*data).pFindFolder.Get()).NotifyConnections((DISPID_SEARCHSTART) as DISPID);

        let mut uTotalFound: UINT = 0;
        let mut pLocation: *mut LOCATIONITEM = (*data).pPaths;
        while !pLocation.is_null() {
            uTotalFound += RecursiveFind(((*pLocation).szPath).as_ptr(), data);
            pLocation = (*pLocation).pNext;
        }

        (*(*data).pFindFolder.Get()).NotifyConnections((DISPID_SEARCHCOMPLETE) as DISPID);

        let mut status: CStringW = CStringW::new();
        atl_format_id!(status, IDS_SEARCH_FILES_FOUND, uTotalFound);
        PostUpdate(WM_SEARCH_UPDATE_STATUS, status.GetBuffer(0), &(*data));
        SendMessageW((*data).hwnd, WM_SEARCH_STOP, 0, 0);

        CloseHandle((*data).hStopEvent);
        _SearchData__delete(data);

        if (hrCoInit) >= 0 {
            CoUninitialize();
        }

        0
    }
    pub unsafe fn GetCurFolder(&mut self, pidl: *mut PIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        return SHILClone((*this_).m_pidl, pidl);
    }
    pub unsafe fn Initialize(&mut self, pidl: PCIDLIST_ABSOLUTE) -> HRESULT {
        let this_: *mut Self = self;
        if !(*this_).m_pidl.is_null() {
            return E_UNEXPECTED;
        }
        let mut hr: HRESULT;
        hr = SHGetDesktopFolder((*this_).m_pSfDesktop.GetAddressOf() as *mut *mut IShellFolder);
        if hr < 0 {
            return hr;
        }
        hr = SHILClone(pidl, core::ptr::addr_of_mut!((*this_).m_pidl));
        if hr < 0 {
            return hr;
        }
        return SHELL32_CoCreateInitSF(
            (*this_).m_pidl,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of!(CLSID_ShellFSFolder),
            core::ptr::addr_of!(IID_IShellFolder2),
            ((*this_).m_pisfInner.GetAddressOf() as *mut LPVOID).cast(),
        );
    }
    pub unsafe fn GetClassID(&mut self, pClassId: *mut CLSID) -> HRESULT {
        let this_: *mut Self = self;
        if pClassId.is_null() {
            return E_INVALIDARG;
        }
        *pClassId = CLSID_FindFolder;
        return S_OK;
    }
    pub unsafe fn StartSearch(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut hkey: HKEY = core::ptr::null_mut();
        let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
        let mut result: DWORD;
        let mut SearchHiddenValue: DWORD = 0;

        if lParam == 0 {
            return 0;
        }

        // Clear all previous search results
        let mut uItemIndex: UINT = 0;
        (*(*this_).m_shellFolderView.Get()).RemoveObject(core::ptr::null_mut(), core::ptr::addr_of_mut!(uItemIndex));

        (*this_).m_SearchId += 1;
        let pSearchData: *mut _SearchData = _SearchData__new_0((*this_).m_SearchId);
        (*pSearchData).pFindFolder.assign(this_);
        (*pSearchData).hwnd = (*this_).__base0.m_hWnd;

        let pSearchParams: *mut SearchStart = lParam as *mut SearchStart;
        (*pSearchData).pPaths = (*pSearchParams).pPaths;
        (*pSearchData).szFileName = CStringW::from_ptr((*pSearchParams).szFileName.as_ptr());
        (*pSearchData).szQueryA = CStringA::from_wide((*pSearchParams).szQuery.as_ptr());
        (*pSearchData).szQueryW = CStringW::from_ptr((*pSearchParams).szQuery.as_ptr());

        // UTF-16 BE
        {
            let mut utf16: CStringW = CStringW::from_ptr((*pSearchData).szQueryW.GetString());
            let psz: LPWSTR = utf16.GetBuffer(0);
            let mut i: usize = 0;
            while *psz.add(i) != 0 {
                *psz.add(i) = MAKEWORD!(HIBYTE!(*psz.add(i)), LOBYTE!(*psz.add(i)));
                i += 1;
            }
            utf16.ReleaseBuffer();
            (*pSearchData).szQueryU16BE = utf16;
        }

        // UTF-8
        {
            let mut utf8: CStringA = CStringA::new();
            let cch: INT = WideCharToMultiByte(CP_UTF8, 0, (*pSearchData).szQueryW.GetString(), -1, core::ptr::null_mut(), 0, core::ptr::null_mut(), core::ptr::null_mut());
            if cch > 0 {
                let psz: LPSTR = utf8.GetBuffer(cch);
                WideCharToMultiByte(CP_UTF8, 0, (*pSearchData).szQueryW.GetString(), -1, psz, cch, core::ptr::null_mut(), core::ptr::null_mut());
                utf8.ReleaseBuffer();
                (*pSearchData).szQueryU8 = utf8;
            } else {
                (*pSearchData).szQueryU8 = (*pSearchData).szQueryA.clone();
            }
        }

        (*pSearchData).SearchHidden = (*pSearchParams).SearchHidden;
        SHFree(pSearchParams as *mut core::ffi::c_void);

        if (*pSearchData).SearchHidden != 0 {
            SearchHiddenValue = 1;
        } else {
            SearchHiddenValue = 0;
        }

        /* Placing the code to save the changed settings to the registry here has the effect of not saving any changes */
        /* to the registry unless the user clicks on the "Search" button. This is the same as what we see in Windows.  */
        result = (RegOpenKeyEx(HKEY_CURRENT_USER, CPP_COM_WSTR_5548E462B2EE.as_ptr(), 0, KEY_SET_VALUE, core::ptr::addr_of_mut!(hkey))) as DWORD;
        if result == ERROR_SUCCESS {
            if RegSetValueExW(hkey, CPP_COM_WSTR_29764B4F6E59.as_ptr(), 0, REG_DWORD, core::ptr::addr_of_mut!(SearchHiddenValue) as *const u8, size) == (ERROR_SUCCESS as i32) {
            } else {
            }
            RegCloseKey(hkey);
        } else {
        }

        if (*this_).m_hStopEvent != core::ptr::null_mut() {
            SetEvent((*this_).m_hStopEvent);
        }
        let ev = CreateEvent(core::ptr::null_mut(), (TRUE) as BOOL, (FALSE) as BOOL, core::ptr::null_mut());
        (*this_).m_hStopEvent = ev;
        (*pSearchData).hStopEvent = ev;

        if SHCreateThread(Some(CFindFolder::SearchThreadProc), pSearchData as *mut core::ffi::c_void, 0, None) == 0 {
            if (*pSearchData).hStopEvent != core::ptr::null_mut() {
                CloseHandle((*pSearchData).hStopEvent);
                (*this_).m_hStopEvent = core::ptr::null_mut();
            }
            _SearchData__delete(pSearchData);
        }
        return 0;
    }
    pub unsafe fn StopSearch(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if !(*this_).m_hStopEvent.is_null() {
            SetEvent((*this_).m_hStopEvent);
            (*this_).m_hStopEvent = core::ptr::null_mut();

            // Wait for all in-flight messages with data we need to free
            (*this_).__base0.PostMessageW(WM_SEARCH_STOPPED, 0, 0);
            let mut msg: MSG = core::mem::zeroed();
            while PeekMessageW(core::ptr::addr_of_mut!(msg), (*this_).__base0.m_hWnd, WM_SEARCH_START, WM_SEARCH_STOPPED, PM_REMOVE) != 0 {
                if msg.message == WM_SEARCH_STOPPED {
                    break;
                }
                if msg.message == WM_SEARCH_ADD_RESULT || msg.message == WM_SEARCH_UPDATE_STATUS {
                    SHFree(msg.lParam as *mut core::ffi::c_void);
                }
            }
        }
        return 0;
    }
    pub unsafe fn AddResult(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        if lParam == 0 {
            return 0;
        }

        let mut lpPath: CHeapPtr<u16> = CHeapPtr::from_raw(lParam as LPWSTR);
        if wParam != (*this_).m_SearchId as WPARAM {
            return 0;
        }

        let mut lpSearchPidl: CHeapPtr<ITEMIDLIST> = CHeapPtr::from_raw(_ILCreate(lpPath.op_to_LPCWSTR()));
        if !lpSearchPidl.is_null() {
            let mut uItemIndex: UINT = 0;
            (*(*this_).m_shellFolderView.Get()).AddObject(lpSearchPidl.as_ptr(), core::ptr::addr_of_mut!(uItemIndex));
        }

        return 0;
    }
    pub unsafe fn UpdateStatus(&mut self, uMsg: UINT, wParam: WPARAM, lParam: LPARAM, bHandled: &mut BOOL) -> LRESULT {
        let this_: *mut Self = self;
        let mut status: CHeapPtr<u16> = CHeapPtr::from_raw(lParam as *mut u16);
        if !(*this_).m_shellBrowser.is_null() && wParam == (*this_).m_SearchId as WPARAM {
            (*(*this_).m_shellBrowser.Get()).SetStatusTextSB(status.op_to_LPCWSTR());
        }
        return 0;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(core::ptr::null_mut());
        (*this_).__init_vtables();
        (*this_).m_pidl = core::ptr::null_mut();
        (*this_).m_hStopEvent = core::ptr::null_mut();
        (*this_).m_SearchId = 0;
        {
        }
    }
}

impl FolderViewColumns {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl _SearchData {
    pub unsafe fn __ctor_0(&mut self, InitSearchId: UINT) {
        let this_: *mut Self = self;
        (*this_).SearchId = InitSearchId;
        {}
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        FreeList((*this_).pPaths);
    }
}

impl CFindFolderContextMenu {
    pub unsafe fn QueryContextMenu(&mut self, hMenu: HMENU, mut indexMenu: UINT, idCmdFirst: UINT, mut idCmdLast: UINT, mut uFlags: UINT) -> HRESULT {
        let this_: *mut Self = self;
        if (*this_).m_cidl > 1 {
            uFlags &= !(CMF_CANRENAME);
        }

        (*this_).m_MyFirstId = 0;
        if idCmdLast.wrapping_sub(idCmdFirst) > CFindFolderContextMenu__ADDITIONAL_MENU_ITEMS {
            // We use the last available id. For DefView, this places us at
            // DVIDM_CONTEXTMENU_LAST which should not collide with anything.
            // This is just a temporary fix until we are moved to shell32 and
            // can use DFM_MERGECONTEXTMENU.
            _InsertMenuItemW(hMenu, { let t = indexMenu; indexMenu = indexMenu.wrapping_add(1); t }, (TRUE) as BOOL, { let t = idCmdLast; idCmdLast = idCmdLast.wrapping_sub(1); t }, MFT_STRING,
                MAKEINTRESOURCEW!(IDS_SEARCH_OPEN_FOLDER), MFS_ENABLED);
            _InsertMenuItemW(hMenu, { let t = indexMenu; indexMenu = indexMenu.wrapping_add(1); t }, (TRUE) as BOOL, { let t = idCmdLast; idCmdLast = idCmdLast.wrapping_sub(1); t }, MFT_SEPARATOR, core::ptr::null_mut(), 0);
            (*this_).m_MyFirstId = idCmdLast.wrapping_add(1);
        }
        return (*(*this_).m_pInner.Get()).QueryContextMenu(hMenu, indexMenu, idCmdFirst, idCmdLast, uFlags);
    }
    pub unsafe fn InvokeCommand(&mut self, lpcmi: LPCMINVOKECOMMANDINFO) -> HRESULT {
        let this_: *mut Self = self;
        let mut idCmd: WORD = if IS_INTRESOURCE!((*lpcmi).lpVerb as usize as u32) != false { LOWORD!((*lpcmi).lpVerb as usize as u32) } else { 0 };
        if (*this_).m_MyFirstId != 0 && idCmd as UINT >= (*this_).m_MyFirstId && (idCmd as UINT) < (*this_).m_MyFirstId + CFindFolderContextMenu__ADDITIONAL_MENU_ITEMS
        {
            let mut apidl: *mut PCUITEMID_CHILD = core::ptr::null_mut();
            let mut cidl: UINT = 0;
            let mut hResult: HRESULT = (*(*this_).m_shellFolderView.Get()).GetSelectedObjects(core::ptr::addr_of_mut!(apidl), core::ptr::addr_of_mut!(cidl));
            if FAILED_UNEXPECTEDLY!(hResult) != false
            {
                return hResult;
            }

            let mut i: UINT = 0;
            while i < cidl
            {
                let mut folderPidl: CComHeapPtr<ITEMIDLIST> = CComHeapPtr::from_raw(ILCreateFromPathW(_ILGetPath(*apidl.add(i as usize))));
                if folderPidl.is_null()
                {
                    hResult = E_OUTOFMEMORY;
                    break;
                }
                let mut child: LPCITEMIDLIST = _ILGetFSPidl(*apidl.add(i as usize));
                SHOpenFolderAndSelectItems(folderPidl.Get(), 1, core::ptr::addr_of_mut!(child), 0);
                i += 1;
            }
            LocalFree(apidl as *mut core::ffi::c_void); // Yes, LocalFree
            return hResult;
        }

        // TODO: Use GetDfmCmd instead after moving all of this to shell32
        let mut szVerb: [CHAR; 42 as usize] = [0; 42 as usize];
        let mut pszVerb: PCSTR = if idCmd == 0 { (*lpcmi).lpVerb } else { core::ptr::null() };
        if pszVerb.is_null() && ((GetCommandStringA((*this_).m_pInner.Get(), LOWORD!((*lpcmi).lpVerb as usize as u32) as UINT_PTR, GCS_VERBA, szVerb.as_mut_ptr(), _countof!(szVerb) as UINT)) >= 0)
        {
            pszVerb = szVerb.as_ptr();
        }

        if !pszVerb.is_null() && lstrcmpiA(pszVerb, b"rename\0".as_ptr() as PCSTR) == 0
        {
            // Note: We can't invoke m_pInner (CDefaultContextMenu::DoRename) because the pidl is incorrect and SelectItem will fail.
            return BeginRenameOfShellViewSelection((*this_).m_pUnkSite);
        }

        // FIXME: We can't block FCIDM_SHVIEW_REFRESH here, add items on SFVM_LISTREFRESHED instead
        return (*(*this_).m_pInner.Get()).InvokeCommand(lpcmi);
    }
    pub unsafe fn GetCommandString(&mut self, idCommand: UINT_PTR, uFlags: UINT, lpReserved: *mut UINT, lpszName: LPSTR, uMaxNameLen: UINT) -> HRESULT {
        let this_: *mut Self = self;
        return (*(*this_).m_pInner.Get()).GetCommandString(idCommand, uFlags, lpReserved, lpszName, uMaxNameLen);
    }
    pub unsafe fn SetSite(&mut self, pUnkSite: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        IUnknown_Set(core::ptr::addr_of_mut!((*this_).m_pUnkSite), pUnkSite);
        IUnknown_SetSite((*this_).m_pInner.Get() as *mut IUnknown, pUnkSite);
        return S_OK;
    }
    pub unsafe fn GetSite(&mut self, riid: &IID, ppvSite: *mut *mut core::ffi::c_void) -> HRESULT {
        let this_: *mut Self = self;
        *ppvSite = core::ptr::null_mut();
        return if !(*this_).m_pUnkSite.is_null() { (*(*this_).m_pUnkSite).QueryInterface(riid, ppvSite) } else { E_FAIL };
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        (*this_).SetSite(core::ptr::null_mut());
    }
    pub unsafe fn Create(pShellFolderView: *mut IShellFolderView, cidl: UINT, pInnerContextMenu: *mut IContextMenu, pContextMenu: *mut *mut IContextMenu) -> HRESULT {
        let mut pObj: *mut CFindFolderContextMenu = core::ptr::null_mut();
        let hResult: HRESULT = <CFindFolderContextMenu as atl_rust::com::ComObject>::create_instance(&mut pObj);
        if FAILED_UNEXPECTEDLY!(hResult) {
            return hResult;
        }
        (*pObj).m_shellFolderView.assign(pShellFolderView);
        (*pObj).m_pInner.assign(pInnerContextMenu);
        (*pObj).m_cidl = cidl;
        return (*pObj).QueryInterface(&IID_IContextMenu, pContextMenu as *mut *mut core::ffi::c_void);
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_pUnkSite = core::ptr::null_mut();
        (*this_).m_MyFirstId = 0;
    }
}
