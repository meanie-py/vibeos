use crate::comdlg32::cdlg32::COMDLG32_SetCommDlgExtendedError;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_5E350CC9351A: [u16; 4] = [0x0025u16, 0x0063, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_955300DD21E1: [u16; 4] = [0x002Au16, 0x002E, 0x002A, 0x0000];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const LBSELCHSTRINGA: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"commdlg_LBSelChangedNotify\0")
};

pub const FILEOKSTRINGA: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"commdlg_FileNameOK\0")
};

static mut fldrHeight: ::core::ffi::c_int = 16 as ::core::ffi::c_int;

static mut fldrWidth: ::core::ffi::c_int = 20 as ::core::ffi::c_int;

static mut hFolder: HICON = ::core::ptr::null::<HICON__>() as *mut HICON__;

static mut hFolder2: HICON = ::core::ptr::null::<HICON__>() as *mut HICON__;

static mut hFloppy: HICON = ::core::ptr::null::<HICON__>() as *mut HICON__;

static mut hHDisk: HICON = ::core::ptr::null::<HICON__>() as *mut HICON__;

static mut hCDRom: HICON = ::core::ptr::null::<HICON__>() as *mut HICON__;

static mut hNet: HICON = ::core::ptr::null::<HICON__>() as *mut HICON__;

pub const FD31_OFN_PROP: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"FILEDLG_OFN\0") };

// WINE_DEFAULT_DEBUG_CHANNEL(commdlg): debug-channel macro, no Rust declaration emitted here.

pub const BUFFILE: usize = 512;

pub const BUFFILEALLOC: usize = 512 * core::mem::size_of::<u16>();

// fldrHeight, fldrWidth, hFolder, hFolder2, hFloppy, hHDisk, hCDRom, hNet:
// defined by c2rust's file-scope data, not emitted here.

#[repr(C)]
pub struct FD31_DATA {
    pub hwnd: HWND,
    pub hook: BOOL,
    pub lbselchstring: UINT,
    pub fileokstring: UINT,
    pub lParam: LPARAM,
    pub template: LPCVOID,
    pub open: BOOL,
    pub ofnW: LPOPENFILENAMEW,
    pub ofnA: LPOPENFILENAMEA,
}

pub type PFD31_DATA = *mut FD31_DATA;

unsafe extern "C" fn FD31_Init() -> BOOL {
    static mut initialized: BOOL = (FALSE as i32);

    if initialized == 0 {
        hFolder = LoadImageA(
            COMDLG32_hInstance,
            b"FOLDER\0".as_ptr() as LPCSTR,
            IMAGE_ICON as UINT,
            16 as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
            LR_SHARED as UINT,
        ) as HICON;
        hFolder2 = LoadImageA(
            COMDLG32_hInstance,
            b"FOLDER2\0".as_ptr() as LPCSTR,
            IMAGE_ICON as UINT,
            16 as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
            LR_SHARED as UINT,
        ) as HICON;
        hFloppy = LoadImageA(
            COMDLG32_hInstance,
            b"FLOPPY\0".as_ptr() as LPCSTR,
            IMAGE_ICON as UINT,
            16 as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
            LR_SHARED as UINT,
        ) as HICON;
        hHDisk = LoadImageA(
            COMDLG32_hInstance,
            b"HDISK\0".as_ptr() as LPCSTR,
            IMAGE_ICON as UINT,
            16 as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
            LR_SHARED as UINT,
        ) as HICON;
        hCDRom = LoadImageA(
            COMDLG32_hInstance,
            b"CDROM\0".as_ptr() as LPCSTR,
            IMAGE_ICON as UINT,
            16 as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
            LR_SHARED as UINT,
        ) as HICON;
        hNet = LoadImageA(
            COMDLG32_hInstance,
            b"NETWORK\0".as_ptr() as LPCSTR,
            IMAGE_ICON as UINT,
            16 as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
            LR_SHARED as UINT,
        ) as HICON;
        if hFolder == core::ptr::null_mut() || hFolder2 == core::ptr::null_mut() || hFloppy == core::ptr::null_mut() ||
            hHDisk == core::ptr::null_mut() || hCDRom == core::ptr::null_mut() || hNet == core::ptr::null_mut()
        {
            ERR!("Error loading icons!\n");
            return (FALSE) as BOOL;
        }
        initialized = (TRUE as i32);
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn FD31_StripEditControl(hwnd: HWND) {
    let mut temp: [WCHAR; BUFFILE] = [0; BUFFILE];
    let mut cp: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    GetDlgItemTextW(
        hwnd,
        (edt1 as i32),
        &raw mut temp as LPWSTR,
        ARRAY_SIZE!(temp) as ::core::ffi::c_int,
    );
    cp = wcsrchr(&raw mut temp as *mut WCHAR, '\\' as i32 as wchar_t) as *mut WCHAR;
    if !cp.is_null() {
        lstrcpyW(
            &raw mut temp as LPWSTR,
            cp.offset(1 as isize) as LPCWSTR,
        );
    }
    cp = wcsrchr(&raw mut temp as *mut WCHAR, ':' as i32 as wchar_t) as *mut WCHAR;
    if !cp.is_null() {
        lstrcpyW(
            &raw mut temp as LPWSTR,
            cp.offset(1 as isize) as LPCWSTR,
        );
    }
    /* FIXME: shouldn't we do something with the result here? ;-) */
}

unsafe extern "C" fn FD31_CallWindowProc(
    lfs: *const FD31_DATA,
    wMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> BOOL {
    let mut ret: BOOL = 0;
    if !(*lfs).ofnA.is_null() {
        ret = (*(*lfs).ofnA).lpfnHook.unwrap_unchecked()(
            (*lfs).hwnd,
            wMsg,
            wParam,
            lParam,
        ) as BOOL;
        return ret;
    }
    ret = (*(*lfs).ofnW).lpfnHook.unwrap_unchecked()(
        (*lfs).hwnd,
        wMsg,
        wParam,
        lParam,
    ) as BOOL;
    return ret;
}

unsafe extern "C" fn FD31_GetFileType(
    mut cfptr: LPCWSTR,
    mut fptr: LPCWSTR,
    index: WORD,
) -> LPCWSTR {
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if !cfptr.is_null() {
        loop {
            n = lstrlenW(cfptr);
            if !(n != 0) {
                break;
            }
            cfptr = cfptr.offset((n + 1) as isize);
            if i == index as ::core::ffi::c_int {
                return cfptr;
            }
            cfptr = cfptr.offset((lstrlenW(cfptr) + 1) as isize);
            i += 1;
        }
    }
    if !fptr.is_null() {
        loop {
            n = lstrlenW(fptr);
            if !(n != 0) {
                break;
            }
            fptr = fptr.offset((n + 1) as isize);
            if i == index as ::core::ffi::c_int {
                return fptr;
            }
            fptr = fptr.offset((lstrlenW(fptr) + 1) as isize);
            i += 1;
        }
    }
    return RUSTCONV_WSTR_955300DD21E1.as_ptr();
}

unsafe extern "C" fn FD31_ScanDir(
    mut ofn: *const OPENFILENAMEW,
    mut hWnd: HWND,
    mut newPath: LPCWSTR,
) -> BOOL {
    let mut buffer: [WCHAR; BUFFILE] = [0 as WCHAR; BUFFILE];
    let mut hdlg: HWND = ::core::ptr::null_mut::<HWND__>();
    let mut lRet: LRESULT = TRUE as LRESULT;
    let mut hCursorWait: HCURSOR = ::core::ptr::null_mut::<HICON__>();
    let mut oldCursor: HCURSOR = ::core::ptr::null_mut::<HICON__>();
    WINE_TRACE!("Trying to change to %s\n", debugstr_w(newPath as *const WCHAR));
    if *newPath.offset(0 as isize) as ::core::ffi::c_int != 0
        && SetCurrentDirectoryW(newPath) == 0
    {
        return FALSE as BOOL;
    }

    /* get the list of spec files */
    lstrcpynW(
        &raw mut buffer as LPWSTR,
        FD31_GetFileType(
            (*ofn).lpstrCustomFilter as LPCWSTR,
            (*ofn).lpstrFilter,
            (*ofn).nFilterIndex.wrapping_sub(1 as DWORD) as WORD,
        ),
        (BUFFILE as i32),
    );

    hCursorWait = LoadCursorA(
        0 as HINSTANCE,
        IDC_WAIT as LPSTR as LPCSTR,
    );
    oldCursor = SetCursor(hCursorWait);

    /* list of files */
    hdlg = GetDlgItem(hWnd, (lst1 as i32));
    if hdlg != 0 as HWND {
        let mut scptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        let mut filter: *mut WCHAR = &raw mut buffer as *mut WCHAR;

        WINE_TRACE!("Using filter %s\n", debugstr_w(filter));

        SendMessageW(
            hdlg,
            LB_RESETCONTENT as UINT,
            0 as WPARAM,
            0 as LPARAM,
        );
        while !filter.is_null() {
            scptr = wcschr(filter, ';' as i32 as wchar_t) as *mut WCHAR;
            if !scptr.is_null() {
                *scptr = 0 as WCHAR;
            }
            while *filter as ::core::ffi::c_int == ' ' as i32 {
                filter = filter.offset(1);
            }

            WINE_TRACE!("Using file spec %s\n", debugstr_w(filter));
            SendMessageW(
                hdlg,
                LB_DIR as UINT,
                0 as WPARAM,
                filter as LPARAM,
            );
            if !scptr.is_null() {
                *scptr = ';' as i32 as WCHAR;
            }
            filter = if !scptr.is_null() {
                scptr.offset(1 as isize)
            } else {
                0 as *mut WCHAR
            };
        }
    }

    /* list of directories */
    lstrcpyW(&raw mut buffer as LPWSTR, RUSTCONV_WSTR_955300DD21E1.as_ptr());

    if GetDlgItem(hWnd, (lst2 as i32)) != 0 as HWND {
        lRet = DlgDirListW(
            hWnd,
            &raw mut buffer as LPWSTR,
            (lst2 as i32),
            (stc1 as i32),
            (DDL_EXCLUSIVE | DDL_DIRECTORY) as UINT,
        ) as LRESULT;
    }
    SetCursor(oldCursor);
    return lRet as BOOL;
}

unsafe extern "C" fn FD31_WMDrawItem(hWnd: HWND, wParam: WPARAM, lParam: LPARAM, savedlg: ::core::ffi::c_int, lpdis: *const DRAWITEMSTRUCT) -> LONG {
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut hIcon: HICON = core::ptr::null_mut();
    let mut oldText: COLORREF = 0 as COLORREF;
    let mut oldBk: COLORREF = 0 as COLORREF;

    if (*lpdis).CtlType == ODT_LISTBOX as UINT && (*lpdis).CtlID == lst1 as UINT {
        str = heap_alloc((BUFFILEALLOC as SIZE_T) as _) as *mut WCHAR;
        if str.is_null() {
            return FALSE as LONG;
        }
        SendMessageW(
            (*lpdis).hwndItem,
            LB_GETTEXT as UINT,
            (*lpdis).itemID as WPARAM,
            str as LPARAM,
        );
        if ((*lpdis).itemState & (ODS_SELECTED as UINT)) != 0 && savedlg == 0 {
            oldBk = SetBkColor((*lpdis).hDC, GetSysColor(COLOR_HIGHLIGHT as c_int) as COLORREF);
            oldText = SetTextColor((*lpdis).hDC, GetSysColor(COLOR_HIGHLIGHTTEXT as c_int) as COLORREF);
        }
        if savedlg != 0 {
            SetTextColor((*lpdis).hDC, GetSysColor(COLOR_GRAYTEXT as c_int) as COLORREF);
        }
        ExtTextOutW(
            (*lpdis).hDC,
            ((*lpdis).rcItem.left + 1 as LONG) as ::core::ffi::c_int,
            ((*lpdis).rcItem.top + 1 as LONG) as ::core::ffi::c_int,
            (ETO_OPAQUE | ETO_CLIPPED) as UINT,
            core::ptr::addr_of!((*lpdis).rcItem),
            str as LPCWSTR,
            lstrlenW(str as LPCWSTR) as UINT,
            core::ptr::null(),
        );
        if ((*lpdis).itemState & (ODS_SELECTED as UINT)) != 0 {
            DrawFocusRect((*lpdis).hDC, core::ptr::addr_of!((*lpdis).rcItem));
        }
        if ((*lpdis).itemState & (ODS_SELECTED as UINT)) != 0 && savedlg == 0 {
            SetBkColor((*lpdis).hDC, oldBk);
            SetTextColor((*lpdis).hDC, oldText);
        }
        heap_free(str as *mut ::core::ffi::c_void);
        return TRUE as LONG;
    }

    if (*lpdis).CtlType == ODT_LISTBOX as UINT && (*lpdis).CtlID == lst2 as UINT {
        str = heap_alloc((BUFFILEALLOC as SIZE_T) as _) as *mut WCHAR;
        if str.is_null() {
            return FALSE as LONG;
        }
        SendMessageW(
            (*lpdis).hwndItem,
            LB_GETTEXT as UINT,
            (*lpdis).itemID as WPARAM,
            str as LPARAM,
        );
        if ((*lpdis).itemState & (ODS_SELECTED as UINT)) != 0 {
            oldBk = SetBkColor((*lpdis).hDC, GetSysColor(COLOR_HIGHLIGHT as c_int) as COLORREF);
            oldText = SetTextColor((*lpdis).hDC, GetSysColor(COLOR_HIGHLIGHTTEXT as c_int) as COLORREF);
        }
        ExtTextOutW(
            (*lpdis).hDC,
            ((*lpdis).rcItem.left + fldrWidth as LONG) as ::core::ffi::c_int,
            ((*lpdis).rcItem.top + 1 as LONG) as ::core::ffi::c_int,
            (ETO_OPAQUE | ETO_CLIPPED) as UINT,
            core::ptr::addr_of!((*lpdis).rcItem),
            str as LPCWSTR,
            lstrlenW(str as LPCWSTR) as UINT,
            core::ptr::null(),
        );
        if ((*lpdis).itemState & (ODS_SELECTED as UINT)) != 0 {
            DrawFocusRect((*lpdis).hDC, core::ptr::addr_of!((*lpdis).rcItem));
        }
        if ((*lpdis).itemState & (ODS_SELECTED as UINT)) != 0 {
            SetBkColor((*lpdis).hDC, oldBk);
            SetTextColor((*lpdis).hDC, oldText);
        }
        DrawIconEx(
            (*lpdis).hDC,
            (*lpdis).rcItem.left as ::core::ffi::c_int,
            (*lpdis).rcItem.top as ::core::ffi::c_int,
            hFolder,
            16 as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
            0 as UINT,
            (0 as *mut ::core::ffi::c_void).cast(),
            DI_NORMAL as UINT,
        );
        heap_free(str as *mut ::core::ffi::c_void);
        return TRUE as LONG;
    }

    if (*lpdis).CtlType == ODT_COMBOBOX as UINT && (*lpdis).CtlID == cmb2 as UINT {
        let mut root: [::core::ffi::c_char; 3] = [b'a' as ::core::ffi::c_char, b':' as ::core::ffi::c_char, 0];
        str = heap_alloc((BUFFILEALLOC as SIZE_T) as _) as *mut WCHAR;
        if str.is_null() {
            return FALSE as LONG;
        }
        SendMessageW(
            (*lpdis).hwndItem,
            CB_GETLBTEXT as UINT,
            (*lpdis).itemID as WPARAM,
            str as LPARAM,
        );
        root[0 as usize] = (root[0 as usize] as ::core::ffi::c_int
            + (*str.offset(2 as isize) as ::core::ffi::c_int - 'a' as i32))
            as ::core::ffi::c_char;
        let mut hIconKind = GetDriveTypeA(core::ptr::addr_of_mut!(root) as *mut ::core::ffi::c_char as LPCSTR);
        match hIconKind {
            DRIVE_REMOVABLE => {
                hIcon = hFloppy;
            }
            DRIVE_CDROM => {
                hIcon = hCDRom;
            }
            DRIVE_REMOTE => {
                hIcon = hNet;
            }
            DRIVE_FIXED | _ => {
                hIcon = hHDisk;
            }
        }
        if ((*lpdis).itemState & (ODS_SELECTED as UINT)) != 0 {
            oldBk = SetBkColor((*lpdis).hDC, GetSysColor(COLOR_HIGHLIGHT as c_int) as COLORREF);
            oldText = SetTextColor((*lpdis).hDC, GetSysColor(COLOR_HIGHLIGHTTEXT as c_int) as COLORREF);
        }
        ExtTextOutW(
            (*lpdis).hDC,
            ((*lpdis).rcItem.left + fldrWidth as LONG) as ::core::ffi::c_int,
            ((*lpdis).rcItem.top + 1 as LONG) as ::core::ffi::c_int,
            (ETO_OPAQUE | ETO_CLIPPED) as UINT,
            core::ptr::addr_of!((*lpdis).rcItem),
            str as LPCWSTR,
            lstrlenW(str as LPCWSTR) as UINT,
            core::ptr::null(),
        );
        if ((*lpdis).itemState & (ODS_SELECTED as UINT)) != 0 {
            SetBkColor((*lpdis).hDC, oldBk);
            SetTextColor((*lpdis).hDC, oldText);
        }
        DrawIconEx(
            (*lpdis).hDC,
            (*lpdis).rcItem.left as ::core::ffi::c_int,
            (*lpdis).rcItem.top as ::core::ffi::c_int,
            hIcon,
            16 as ::core::ffi::c_int,
            16 as ::core::ffi::c_int,
            0 as UINT,
            (0 as *mut ::core::ffi::c_void).cast(),
            DI_NORMAL as UINT,
        );
        heap_free(str as *mut ::core::ffi::c_void);
        return TRUE as LONG;
    }
    return FALSE as LONG;
}

unsafe extern "C" fn FD31_UpdateResult(lfs: *const FD31_DATA, tmpstr: *const WCHAR) {
    let mut lenstr2: ::core::ffi::c_int;
    let mut ofnW: LPOPENFILENAMEW = (*lfs).ofnW;
    let mut ofnA: LPOPENFILENAMEA = (*lfs).ofnA;
    let mut tmpstr2: [WCHAR; BUFFILE] = [0; BUFFILE];
    let mut p: *mut WCHAR;

    if (*ofnW).Flags & OFN_NOVALIDATE as DWORD != 0 {
        tmpstr2[0 as usize] = '\0' as i32 as WCHAR;
    } else {
        GetCurrentDirectoryW(BUFFILE as DWORD, tmpstr2.as_mut_ptr() as LPWSTR);
    }
    lenstr2 = lstrlenW(tmpstr2.as_mut_ptr() as LPCWSTR);
    if lenstr2 > 3 as ::core::ffi::c_int {
        let fresh15 = lenstr2;
        lenstr2 = lenstr2 + 1;
        tmpstr2[fresh15 as usize] = '\\' as i32 as WCHAR;
    }
    lstrcpynW(
        tmpstr2.as_mut_ptr().offset(lenstr2 as isize),
        tmpstr as LPCWSTR,
        BUFFILE as ::core::ffi::c_int - lenstr2,
    );
    if (*ofnW).lpstrFile.is_null() {
        return;
    }

    lstrcpynW(
        (*ofnW).lpstrFile,
        tmpstr2.as_mut_ptr() as LPCWSTR,
        (*ofnW).nMaxFile as ::core::ffi::c_int,
    );

    /* set filename offset */
    p = PathFindFileNameW((*ofnW).lpstrFile as LPCWSTR) as *mut WCHAR;
    (*ofnW).nFileOffset = p.offset_from((*ofnW).lpstrFile) as WORD;

    /* set extension offset */
    p = PathFindExtensionW((*ofnW).lpstrFile as LPCWSTR) as *mut WCHAR;
    (*ofnW).nFileExtension = (if *p != 0 {
        p.offset_from((*ofnW).lpstrFile) as ::core::ffi::c_longlong
            + 1 as ::core::ffi::c_longlong
    } else {
        0 as ::core::ffi::c_longlong
    }) as WORD;

    /* update the real client structures if any */
    if !ofnA.is_null() {
        let mut lpszTemp: LPSTR;
        if (*ofnW).nMaxFile != 0
            && WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                (*ofnW).lpstrFile as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                (*ofnA).lpstrFile,
                (*ofnA).nMaxFile as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) == 0
        {
            *(*ofnA)
                .lpstrFile
                .offset(((*ofnA).nMaxFile - 1 as DWORD) as isize) =
                0 as CHAR;
        }

        /* offsets are not guaranteed to be the same in WCHAR to MULTIBYTE conversion */
        /* set filename offset */
        lpszTemp = PathFindFileNameA((*ofnA).lpstrFile as LPCSTR);
        (*ofnA).nFileOffset = lpszTemp.offset_from((*ofnA).lpstrFile) as WORD;

        /* set extension offset */
        lpszTemp = PathFindExtensionA((*ofnA).lpstrFile as LPCSTR);
        (*ofnA).nFileExtension = (if *lpszTemp != 0 {
            lpszTemp.offset_from((*ofnA).lpstrFile) as ::core::ffi::c_longlong
                + 1 as ::core::ffi::c_longlong
        } else {
            0 as ::core::ffi::c_longlong
        }) as WORD;
    }
}

unsafe extern "C" fn FD31_UpdateFileTitle(lfs: *const FD31_DATA) {
    let mut lRet: LONG = 0;
    let mut ofnW: LPOPENFILENAMEW = (*lfs).ofnW;
    let mut ofnA: LPOPENFILENAMEA = (*lfs).ofnA;
    if !(*ofnW).lpstrFileTitle.is_null() {
        lRet = SendDlgItemMessageW(
            (*lfs).hwnd,
            (lst1 as i32),
            LB_GETCURSEL as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) as LONG;
        SendDlgItemMessageW(
            (*lfs).hwnd,
            (lst1 as i32),
            LB_GETTEXT as UINT,
            lRet as WPARAM,
            (*ofnW).lpstrFileTitle as LPARAM,
        );
        if !ofnA.is_null() {
            if WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                (*ofnW).lpstrFileTitle as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                (*ofnA).lpstrFileTitle,
                (*ofnA).nMaxFileTitle as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) == 0
            {
                *(*ofnA)
                    .lpstrFileTitle
                    .offset((*ofnA).nMaxFileTitle.wrapping_sub(1 as DWORD) as isize) =
                    0 as CHAR;
            }
        }
    }
}

unsafe extern "C" fn FD31_DirListDblClick(lfs: *const FD31_DATA) -> LRESULT {
    let mut lRet: LONG;
    let mut hWnd: HWND = (*lfs).hwnd;
    let mut pstr: LPWSTR;
    let mut tmpstr: [WCHAR; BUFFILE] = [0; BUFFILE];

    /* get the raw string (with brackets) */
    lRet = SendDlgItemMessageW(hWnd, (lst2 as i32), LB_GETCURSEL as UINT, 0 as WPARAM, 0 as LPARAM) as LONG;
    if lRet == LB_ERR as LONG {
        return TRUE as LRESULT;
    }
    pstr = heap_alloc((BUFFILEALLOC as SIZE_T) as _) as LPWSTR;
    SendDlgItemMessageW(hWnd, (lst2 as i32), LB_GETTEXT as UINT, lRet as WPARAM, pstr as LPARAM);
    lstrcpyW(core::ptr::addr_of_mut!(tmpstr) as LPWSTR, pstr as LPCWSTR);
    heap_free(pstr as *mut ::core::ffi::c_void);
    /* get the selected directory in tmpstr */
    if tmpstr[0 as usize] == '[' as WCHAR {
        tmpstr[(lstrlenW(core::ptr::addr_of_mut!(tmpstr) as LPCWSTR) - 1) as usize] = 0 as WCHAR;
        lstrcpyW(core::ptr::addr_of_mut!(tmpstr) as LPWSTR, (core::ptr::addr_of_mut!(tmpstr) as *mut WCHAR).offset(1 as isize) as LPCWSTR);
    }
    lstrcatW(core::ptr::addr_of_mut!(tmpstr) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());

    FD31_ScanDir((*lfs).ofnW as *const OPENFILENAMEW, hWnd, core::ptr::addr_of_mut!(tmpstr) as LPCWSTR);
    /* notify the app */
    if (*lfs).hook != 0 {
        if FD31_CallWindowProc(lfs, (*lfs).lbselchstring, lst2 as WPARAM, MAKELONG!(lRet as WORD, CD_LBSELCHANGE as WORD) as LPARAM) != 0 {
            return TRUE as LRESULT;
        }
    }
    return TRUE as LRESULT;
}

unsafe extern "C" fn FD31_FileListSelect(lfs: *const FD31_DATA) -> LRESULT {
    let mut lRet: LONG = 0;
    let mut hWnd: HWND = (*lfs).hwnd;
    let mut pstr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    lRet = SendDlgItemMessageW(
        (*lfs).hwnd,
        (lst1 as i32),
        LB_GETCURSEL as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as LONG;
    if lRet == LB_ERR as LONG {
        return TRUE as LRESULT;
    }
    /* set the edit control to the chosen file */
    pstr = heap_alloc((BUFFILEALLOC as SIZE_T) as _) as LPWSTR;
    if !pstr.is_null() {
        SendDlgItemMessageW(
            hWnd,
            (lst1 as i32),
            LB_GETTEXT as UINT,
            lRet as WPARAM,
            pstr as LPARAM,
        );
        SetDlgItemTextW(hWnd, (edt1 as i32), pstr as LPCWSTR);
        heap_free(pstr as *mut ::core::ffi::c_void);
    }
    if (*lfs).hook != 0 {
        FD31_CallWindowProc(
            lfs,
            (*lfs).lbselchstring,
            lst1 as WPARAM,
            MAKELONG!(lRet as WORD, CD_LBSELCHANGE as WORD) as LPARAM,
        );
    }
    /* FIXME: for OFN_ALLOWMULTISELECT we need CD_LBSELSUB, CD_SELADD,
           CD_LBSELNOITEMS */
    return TRUE as LRESULT;
}

unsafe extern "C" fn FD31_TestPath(lfs: *const FD31_DATA, path: LPWSTR) -> LRESULT {
    let hWnd: HWND = (*lfs).hwnd;
    let mut pBeginFileName: LPWSTR;
    let mut pstr2: LPWSTR;
    let mut tmpstr2: [WCHAR; BUFFILE] = [0; BUFFILE];

    pBeginFileName = wcsrchr(path as *const WCHAR, '\\' as WCHAR) as LPWSTR;
    if pBeginFileName.is_null() {
        pBeginFileName = wcsrchr(path as *const WCHAR, ':' as WCHAR) as LPWSTR;
    }

    if !wcschr(path as *const WCHAR, '*' as WCHAR).is_null()
        || !wcschr(path as *const WCHAR, '?' as WCHAR).is_null()
    {
        /* edit control contains wildcards */
        if !pBeginFileName.is_null() {
            lstrcpynW(
                core::ptr::addr_of_mut!(tmpstr2) as LPWSTR,
                pBeginFileName.offset(1 as isize) as LPCWSTR,
                BUFFILE as ::core::ffi::c_int,
            );
            *pBeginFileName.offset(1 as isize) = 0 as WCHAR;
        } else {
            lstrcpyW(core::ptr::addr_of_mut!(tmpstr2) as LPWSTR, path as LPCWSTR);
            if ((*(*lfs).ofnW).Flags & (OFN_NOVALIDATE as DWORD)) == 0 {
                *path = 0 as WCHAR;
            }
        }

        SetDlgItemTextW(hWnd, (edt1 as i32), core::ptr::addr_of_mut!(tmpstr2) as *mut WCHAR as LPCWSTR);
        FD31_ScanDir((*lfs).ofnW as *const OPENFILENAMEW, hWnd, path as LPCWSTR);
        return (((*(*lfs).ofnW).Flags & (OFN_NOVALIDATE as DWORD))
            != (0 as DWORD)) as LRESULT;
    }

    /* no wildcards, we might have a directory or a filename */
    /* try appending a wildcard and reading the directory */

    pstr2 = path.offset(lstrlenW(path as LPCWSTR) as isize);
    if pBeginFileName.is_null()
        || (*pBeginFileName.offset(1 as isize) as ::core::ffi::c_int)
            != (0 as ::core::ffi::c_int)
    {
        lstrcatW(path, RUSTCONV_WSTR_B7FC02907B1F.as_ptr() as LPCWSTR);
    }

    /* if ScanDir succeeds, we have changed the directory */
    if FD31_ScanDir((*lfs).ofnW as *const OPENFILENAMEW, hWnd, path as LPCWSTR) != 0 {
        return FALSE as LRESULT; /* and path is not a valid file name */
    }

    /* if not, this must be a filename */

    *pstr2 = 0 as WCHAR; /* remove the wildcard added before */

    if !pBeginFileName.is_null() {
        /* strip off the pathname */
        *pBeginFileName = 0 as WCHAR;
        SetDlgItemTextW(
            hWnd,
            (edt1 as i32),
            pBeginFileName.offset(1 as isize) as LPCWSTR,
        );

        lstrcpynW(
            core::ptr::addr_of_mut!(tmpstr2) as LPWSTR,
            pBeginFileName.offset(1 as isize) as LPCWSTR,
            (::core::mem::size_of::<[WCHAR; BUFFILE]>() as usize)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                as ::core::ffi::c_int,
        );
        /* Should we MessageBox() if this fails? */
        if FD31_ScanDir((*lfs).ofnW as *const OPENFILENAMEW, hWnd, path as LPCWSTR) == 0 {
            return FALSE as LRESULT;
        }
        lstrcpyW(path, core::ptr::addr_of_mut!(tmpstr2) as *mut WCHAR as LPCWSTR);
    } else {
        SetDlgItemTextW(hWnd, (edt1 as i32), path as LPCWSTR);
    }
    return TRUE as LRESULT;
}

unsafe extern "C" fn FD31_Validate(
    lfs: *const FD31_DATA,
    path: LPCWSTR,
    control: UINT,
    itemIndex: INT,
    internalUse: BOOL,
) -> LRESULT {
    let mut lRet: LONG = 0;
    let mut hWnd: HWND = (*lfs).hwnd;
    let mut ofnsav: OPENFILENAMEW = core::mem::zeroed();
    let mut ofnW: LPOPENFILENAMEW = (*lfs).ofnW;
    let mut filename: [WCHAR; BUFFILE] = [0; BUFFILE];
    let mut copied_size: ::core::ffi::c_int = min!(
        (*ofnW).lStructSize as usize,
        core::mem::size_of::<OPENFILENAMEW>(),
    ) as ::core::ffi::c_int;

    memcpy(
        core::ptr::addr_of_mut!(ofnsav) as *mut ::core::ffi::c_void,
        ofnW as *const ::core::ffi::c_void,
        copied_size as usize,
    ); /* for later restoring */

    /* get current file name */
    if !path.is_null() {
        lstrcpynW(
            core::ptr::addr_of_mut!(filename) as LPWSTR,
            path,
            ARRAY_SIZE!(filename) as ::core::ffi::c_int,
        );
    } else {
        GetDlgItemTextW(
            hWnd,
            (edt1 as i32),
            core::ptr::addr_of_mut!(filename) as LPWSTR,
            ARRAY_SIZE!(filename) as ::core::ffi::c_int,
        );
    }

    TRACE!(
        "got filename = %s\n",
        debugstr_w(core::ptr::addr_of_mut!(filename) as *mut WCHAR)
    );

    /* if we did not click in file list to get there */
    if control != lst1 as UINT {
        if FD31_TestPath(lfs, core::ptr::addr_of_mut!(filename) as LPWSTR) == 0 {
            return FALSE as LRESULT;
        }
    }
    FD31_UpdateResult(lfs, core::ptr::addr_of_mut!(filename) as *mut WCHAR);

    if internalUse != 0 {
        /* called internally after a change in a combo */
        if (*lfs).hook != 0 {
            FD31_CallWindowProc(
                lfs,
                (*lfs).lbselchstring,
                control as WPARAM,
                MAKELONG!(itemIndex as WORD, CD_LBSELCHANGE as WORD) as LPARAM,
            );
        }
        return TRUE as LRESULT;
    }

    FD31_UpdateFileTitle(lfs);
    if (*lfs).hook != 0 {
        lRet = FD31_CallWindowProc(
            lfs,
            (*lfs).fileokstring,
            0 as WPARAM,
            (*lfs).lParam,
        ) as LONG;
        if lRet != 0 {
            memcpy(
                ofnW as *mut ::core::ffi::c_void,
                core::ptr::addr_of_mut!(ofnsav) as *const ::core::ffi::c_void,
                copied_size as usize,
            ); /* restore old state */
            return FALSE as LRESULT;
        }
    }
    if ((*ofnW).Flags & OFN_ALLOWMULTISELECT as DWORD) != 0
        && ((*ofnW).Flags & OFN_EXPLORER as DWORD) != 0
    {
        if !(*ofnW).lpstrFile.is_null() {
            let mut str: LPWSTR = (*ofnW).lpstrFile;
            let mut ptr: LPWSTR =
                wcsrchr(str as *const WCHAR, '\\' as u16) as LPWSTR;
            *str.offset(
                (lstrlenW(str as LPCWSTR) + 1 as ::core::ffi::c_int)
                    as isize,
            ) = '\0' as WCHAR;
            *ptr = 0 as WCHAR;
        }
    }
    return TRUE as LRESULT;
}

unsafe extern "C" fn FD31_DiskChange(lfs: *const FD31_DATA) -> LRESULT {
    let mut lRet: LONG;
    let hWnd: HWND = (*lfs).hwnd;
    let mut pstr: LPWSTR;
    let mut diskname: [WCHAR; BUFFILE] = [0; BUFFILE];

    FD31_StripEditControl(hWnd);
    lRet = SendDlgItemMessageW(hWnd, (cmb2 as i32), CB_GETCURSEL, 0, 0) as LONG;
    if lRet == LB_ERR {
        return 0;
    }
    pstr = heap_alloc(BUFFILEALLOC) as LPWSTR;
    SendDlgItemMessageW(hWnd, (cmb2 as i32), CB_GETLBTEXT, lRet as WPARAM,
                         pstr as LPARAM);
    wsprintfW(diskname.as_mut_ptr(), RUSTCONV_WSTR_5E350CC9351A.as_ptr(), *pstr.offset(2 as isize) as ::core::ffi::c_int);
    heap_free(pstr as *mut ::core::ffi::c_void);

    return FD31_Validate(lfs, diskname.as_ptr(), cmb2 as UINT, lRet as INT, (TRUE) as BOOL);
}

unsafe extern "C" fn FD31_FileTypeChange(mut lfs: *const FD31_DATA) -> LRESULT {
    let mut lRet: LONG = 0;
    let mut pstr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    lRet = SendDlgItemMessageW(
        (*lfs).hwnd,
        (cmb1 as i32),
        CB_GETCURSEL as UINT,
        0 as WPARAM,
        0 as LPARAM,
    ) as LONG;
    if lRet == LB_ERR as LONG {
        return TRUE as LRESULT;
    }
    (*(*lfs).ofnW).nFilterIndex = (lRet + (1 as LONG)) as DWORD;
    if !(*lfs).ofnA.is_null() {
        (*(*lfs).ofnA).nFilterIndex = (lRet + (1 as LONG)) as DWORD;
    }
    pstr = SendDlgItemMessageW(
        (*lfs).hwnd,
        (cmb1 as i32),
        CB_GETITEMDATA as UINT,
        lRet as WPARAM,
        0 as LPARAM,
    ) as LPWSTR;
    WINE_TRACE!("Selected filter : %s\n", debugstr_w(pstr as *const WCHAR));
    return FD31_Validate(lfs, pstr as LPCWSTR, cmb1 as UINT, lRet as INT, TRUE as BOOL);
}

unsafe extern "C" fn FD31_WMCommand(
    hWnd: HWND,
    lParam: LPARAM,
    notification: UINT,
    control: UINT,
    lfs: *const FD31_DATA,
) -> LRESULT {
    match control {
        1120 => {
            FD31_StripEditControl(hWnd);
            if notification == LBN_DBLCLK as UINT {
                return SendMessageW(hWnd, WM_COMMAND as UINT, IDOK as WPARAM, 0 as LPARAM);
            } else if notification == LBN_SELCHANGE as UINT {
                return FD31_FileListSelect(lfs);
            }
        }
        1121 => {
            FD31_StripEditControl(hWnd);
            if notification == LBN_DBLCLK as UINT {
                return FD31_DirListDblClick(lfs);
            }
        }
        1136 => {
            if notification == CBN_SELCHANGE as UINT {
                return FD31_FileTypeChange(lfs);
            }
        }
        1040 => {}
        1038 => {}
        1137 => {
            if notification == CBN_SELCHANGE as UINT {
                return FD31_DiskChange(lfs);
            }
        }
        IDOK => {
            TRACE!("OK pressed\n");
            if FD31_Validate(lfs, core::ptr::null::<WCHAR>(), control, 0 as INT, FALSE as BOOL) != 0 {
                EndDialog(hWnd, TRUE as INT_PTR);
            }
            return TRUE as LRESULT;
        }
        IDCANCEL => {
            EndDialog(hWnd, FALSE as INT_PTR);
            return TRUE as LRESULT;
        }
        IDABORT => {
            EndDialog(hWnd, TRUE as INT_PTR);
            return TRUE as LRESULT;
        }
        _ => {}
    }
    return FALSE as LRESULT;
}

unsafe extern "C" fn FD31_MapStringPairsToW(mut strA: LPCSTR, mut size: UINT) -> LPWSTR {
    let mut s: LPCSTR = ::core::ptr::null::<CHAR>();
    let mut x: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut n: ::core::ffi::c_uint = 0;
    let mut len: ::core::ffi::c_uint = 0;
    s = strA;
    while *s != 0 {
        s = s
            .offset(strlen(s as *const ::core::ffi::c_char) as isize)
            .offset(1 as ::core::ffi::c_int as isize);
    }
    s = s.offset(1);
    n = s
        .offset(1 as ::core::ffi::c_int as isize)
        .offset_from(strA) as ::core::ffi::c_longlong as ::core::ffi::c_uint;
    if n < size {
        n = size as ::core::ffi::c_uint;
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        strA,
        n as ::core::ffi::c_int,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as ::core::ffi::c_uint;
    x = heap_alloc(
        ((len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
    ) as LPWSTR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        strA,
        n as ::core::ffi::c_int,
        x,
        len as ::core::ffi::c_int,
    );
    return x;
}

unsafe extern "C" fn FD31_DupToW(str: LPCSTR, size: DWORD) -> LPWSTR {
    let mut strW: LPWSTR = core::ptr::null_mut::<WCHAR>();
    if !str.is_null() && size > 0 {
        strW = heap_alloc(((size as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _) as LPWSTR;
        if !strW.is_null() {
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                str,
                -(1 as ::core::ffi::c_int),
                strW,
                size as ::core::ffi::c_int,
            );
        }
    }
    return strW;
}

unsafe extern "C" fn FD31_MapOfnStructA(ofnA: *const OPENFILENAMEA, ofnW: LPOPENFILENAMEW, open: BOOL) {
    let mut usBuffer: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut::<WCHAR>(),
    };

    (*ofnW).hwndOwner = (*ofnA).hwndOwner;
    (*ofnW).hInstance = (*ofnA).hInstance;
    if !(*ofnA).lpstrFilter.is_null() {
        (*ofnW).lpstrFilter = FD31_MapStringPairsToW((*ofnA).lpstrFilter, 0) as LPCWSTR;
    }

    if !(*ofnA).lpstrCustomFilter.is_null() && *(*ofnA).lpstrCustomFilter as ::core::ffi::c_int != 0 {
        (*ofnW).lpstrCustomFilter = FD31_MapStringPairsToW((*ofnA).lpstrCustomFilter as LPCSTR, (*ofnA).nMaxCustFilter as UINT);
    }
    (*ofnW).nMaxCustFilter = (*ofnA).nMaxCustFilter;
    (*ofnW).nFilterIndex = (*ofnA).nFilterIndex;
    (*ofnW).nMaxFile = (*ofnA).nMaxFile;
    (*ofnW).lpstrFile = FD31_DupToW((*ofnA).lpstrFile as LPCSTR, (*ofnW).nMaxFile);
    (*ofnW).nMaxFileTitle = (*ofnA).nMaxFileTitle;
    (*ofnW).lpstrFileTitle = FD31_DupToW((*ofnA).lpstrFileTitle as LPCSTR, (*ofnW).nMaxFileTitle);
    if !(*ofnA).lpstrInitialDir.is_null() {
        RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(usBuffer), (*ofnA).lpstrInitialDir);
        (*ofnW).lpstrInitialDir = usBuffer.Buffer as LPCWSTR;
    }
    if !(*ofnA).lpstrTitle.is_null() {
        RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(usBuffer), (*ofnA).lpstrTitle);
        (*ofnW).lpstrTitle = usBuffer.Buffer as LPCWSTR;
    } else {
        let mut buf: [WCHAR; 16] = [0; 16];
        let mut title_tmp: LPWSTR = core::ptr::null_mut::<WCHAR>();
        let mut len: ::core::ffi::c_int = 0;
        LoadStringW(
            COMDLG32_hInstance,
            (if open != 0 { IDS_OPEN_FILE } else { IDS_SAVE_AS }) as UINT,
            core::ptr::addr_of_mut!(buf) as LPWSTR,
            ARRAY_SIZE!(buf) as ::core::ffi::c_int,
        );
        len = lstrlenW(core::ptr::addr_of_mut!(buf) as LPCWSTR) + 1;
        title_tmp = heap_alloc(((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as SIZE_T) as _) as LPWSTR;
        memcpy(
            title_tmp as *mut ::core::ffi::c_void,
            core::ptr::addr_of_mut!(buf) as *const ::core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        (*ofnW).lpstrTitle = title_tmp as LPCWSTR;
    }
    (*ofnW).Flags = (*ofnA).Flags;
    (*ofnW).nFileOffset = (*ofnA).nFileOffset;
    (*ofnW).nFileExtension = (*ofnA).nFileExtension;
    (*ofnW).lpstrDefExt = FD31_DupToW((*ofnA).lpstrDefExt, 3) as LPCWSTR;
    if ((*ofnA).Flags & OFN_ENABLETEMPLATE as DWORD) != 0 && !(*ofnA).lpTemplateName.is_null() {
        if IS_INTRESOURCE!((*ofnA).lpTemplateName) == false {
            RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(usBuffer), (*ofnA).lpTemplateName);
            (*ofnW).lpTemplateName = usBuffer.Buffer as LPCWSTR;
        } else {
            /* numbered resource */
            (*ofnW).lpTemplateName = (*ofnA).lpTemplateName as LPCWSTR;
        }
    }
    if (*ofnW).lStructSize > OPENFILENAME_SIZE_VERSION_400W {
        (*ofnW).pvReserved = (*ofnA).pvReserved;
        (*ofnW).dwReserved = (*ofnA).dwReserved;
        (*ofnW).FlagsEx = (*ofnA).FlagsEx;
    }
}

unsafe extern "C" fn FD31_FreeOfnW(ofnW: *mut OPENFILENAMEW) {
    heap_free((*ofnW).lpstrFilter as *mut ::core::ffi::c_void);
    heap_free(((*ofnW).lpstrCustomFilter).cast());
    heap_free(((*ofnW).lpstrFile).cast());
    heap_free(((*ofnW).lpstrFileTitle).cast());
    heap_free((*ofnW).lpstrInitialDir as *mut ::core::ffi::c_void);
    heap_free((*ofnW).lpstrTitle as *mut ::core::ffi::c_void);
    if !IS_INTRESOURCE!((*ofnW).lpTemplateName) {
        heap_free((*ofnW).lpTemplateName as *mut ::core::ffi::c_void);
    }
}

unsafe extern "C" fn FD31_DestroyPrivate(mut lfs: PFD31_DATA) {
    let mut hwnd: HWND = ::core::ptr::null_mut::<HWND__>();
    if lfs.is_null() {
        return;
    }
    hwnd = (*lfs).hwnd;
    WINE_TRACE!("destroying private allocation %p\n", lfs);
    if !(*lfs).ofnA.is_null() {
        FD31_FreeOfnW((*lfs).ofnW as *mut OPENFILENAMEW);
        heap_free((*lfs).ofnW as *mut ::core::ffi::c_void);
    }
    heap_free(lfs as *mut ::core::ffi::c_void);
    RemovePropA(hwnd, (FD31_OFN_PROP).as_ptr());
}

unsafe extern "C" fn FD31_GetTemplate(mut lfs: PFD31_DATA) -> BOOL {
    let mut ofnW: LPOPENFILENAMEW = (*lfs).ofnW;
    let mut ofnA: LPOPENFILENAMEA = (*lfs).ofnA;
    let mut hDlgTmpl: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if ((*ofnW).Flags & OFN_ENABLETEMPLATEHANDLE as DWORD) != 0 {
        (*lfs).template = LockResource((*ofnW).hInstance as HGLOBAL) as LPCVOID;
        if (*lfs).template.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE as DWORD);
            return (FALSE) as BOOL;
        }
    } else if ((*ofnW).Flags & OFN_ENABLETEMPLATE as DWORD) != 0 {
        let mut hResInfo: HRSRC = ::core::ptr::null_mut::<HRSRC__>();
        if !ofnA.is_null() {
            hResInfo = FindResourceA(
                (*ofnA).hInstance as HMODULE,
                (*ofnA).lpTemplateName,
                RT_DIALOG as LPSTR as LPCSTR,
            );
        } else {
            hResInfo = FindResourceW(
                (*ofnW).hInstance as HMODULE,
                (*ofnW).lpTemplateName,
                RT_DIALOG as LPWSTR as LPCWSTR,
            );
        }
        if hResInfo.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE as DWORD);
            return (FALSE) as BOOL;
        }
        hDlgTmpl = LoadResource((*ofnW).hInstance, hResInfo) as HANDLE;
        if hDlgTmpl.is_null() || {
            (*lfs).template = LockResource(hDlgTmpl as HGLOBAL) as LPCVOID;
            (*lfs).template.is_null()
        } {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE as DWORD);
            return (FALSE) as BOOL;
        }
    } else {
        let mut hResInfo_0: HRSRC = ::core::ptr::null_mut::<HRSRC__>();
        hResInfo_0 = FindResourceA(
            COMDLG32_hInstance as HMODULE,
            if (*lfs).open != 0 {
                b"OPEN_FILE\0" as *const u8 as LPCSTR
            } else {
                b"SAVE_FILE\0" as *const u8 as LPCSTR
            },
            RT_DIALOG as LPSTR as LPCSTR,
        );
        if hResInfo_0.is_null() {
            COMDLG32_SetCommDlgExtendedError(CDERR_FINDRESFAILURE as DWORD);
            return (FALSE) as BOOL;
        }
        hDlgTmpl = LoadResource(COMDLG32_hInstance, hResInfo_0) as HANDLE;
        if hDlgTmpl.is_null() || {
            (*lfs).template = LockResource(hDlgTmpl as HGLOBAL) as LPCVOID;
            (*lfs).template.is_null()
        } {
            COMDLG32_SetCommDlgExtendedError(CDERR_LOADRESFAILURE as DWORD);
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn FD31_AllocPrivate(
    mut lParam: LPARAM,
    mut dlgType: UINT,
    mut IsUnicode: BOOL,
) -> PFD31_DATA {
    let mut lfs: *mut FD31_DATA =
        heap_alloc_zero((core::mem::size_of::<FD31_DATA>() as SIZE_T) as _) as *mut FD31_DATA;
    WINE_TRACE!("alloc private buf %p\n", lfs);
    if lfs.is_null() {
        return core::ptr::null_mut::<FD31_DATA>();
    }
    (*lfs).hook = FALSE as BOOL;
    (*lfs).lParam = lParam;
    (*lfs).open = ((dlgType == (OPEN_DIALOG as UINT)) as ::core::ffi::c_int) as BOOL;
    if IsUnicode != 0 {
        (*lfs).ofnA = core::ptr::null_mut::<tagOFNA>();
        (*lfs).ofnW = lParam as LPOPENFILENAMEW;
        if ((*(*lfs).ofnW).Flags & (OFN_ENABLEHOOK as DWORD)) != 0 {
            if core::ptr::addr_of!((*(*lfs).ofnW).lpfnHook).read_unaligned().is_some() {
                (*lfs).hook = TRUE as BOOL;
            }
        }
    } else {
        (*lfs).ofnA = lParam as LPOPENFILENAMEA;
        if ((*(*lfs).ofnA).Flags & (OFN_ENABLEHOOK as DWORD)) != 0 {
            if core::ptr::addr_of!((*(*lfs).ofnA).lpfnHook).read_unaligned().is_some() {
                (*lfs).hook = TRUE as BOOL;
            }
        }
        (*lfs).ofnW = heap_alloc_zero(((*(*lfs).ofnA).lStructSize as SIZE_T) as _) as LPOPENFILENAMEW;
        (*(*lfs).ofnW).lStructSize = (*(*lfs).ofnA).lStructSize;
        FD31_MapOfnStructA(
            (*lfs).ofnA as *const OPENFILENAMEA,
            (*lfs).ofnW,
            (*lfs).open,
        );
    }
    if FD31_GetTemplate(lfs as PFD31_DATA) == 0 {
        FD31_DestroyPrivate(lfs as PFD31_DATA);
        return core::ptr::null_mut::<FD31_DATA>();
    }
    (*lfs).lbselchstring = RegisterWindowMessageA((LBSELCHSTRINGA).as_ptr() as LPCSTR);
    (*lfs).fileokstring = RegisterWindowMessageA((FILEOKSTRINGA).as_ptr() as LPCSTR);

    return lfs as PFD31_DATA;
}

unsafe extern "C" fn FD31_WMInitDialog(hWnd: HWND, wParam: WPARAM, lParam: LPARAM) -> LONG {
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut tmpstr: [WCHAR; BUFFILE] = [0 as WCHAR; BUFFILE];
    let mut pstr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut old_pstr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut ofn: LPOPENFILENAMEW = ::core::ptr::null_mut::<tagOFNW>();
    let mut lfs: PFD31_DATA = lParam as PFD31_DATA;

    if lfs.is_null() {
        return FALSE as LONG;
    }
    SetPropA(hWnd, (FD31_OFN_PROP).as_ptr(), lfs as HANDLE);
    (*lfs).hwnd = hWnd;
    ofn = (*lfs).ofnW;

    SetWindowTextW(hWnd, (*ofn).lpstrTitle);
    /* read custom filter information */
    if !(*ofn).lpstrCustomFilter.is_null() {
        pstr = (*ofn).lpstrCustomFilter;
        n = 0;
        while *pstr != 0 {
            old_pstr = pstr;
            i = SendDlgItemMessageW(
                hWnd,
                (cmb1 as i32),
                CB_ADDSTRING as UINT,
                0 as WPARAM,
                ((*ofn).lpstrCustomFilter as LPARAM + n as LPARAM),
            ) as ::core::ffi::c_int;
            n += lstrlenW(pstr as LPCWSTR) + 1;
            pstr = pstr.offset((lstrlenW(pstr as LPCWSTR) + 1) as isize);

            SendDlgItemMessageW(
                hWnd,
                (cmb1 as i32),
                CB_SETITEMDATA as UINT,
                i as WPARAM,
                pstr as LPARAM,
            );
            n += lstrlenW(pstr as LPCWSTR) + 1;
            pstr = pstr.offset((lstrlenW(pstr as LPCWSTR) + 1) as isize);
        }
    }
    /* read filter information */
    if !(*ofn).lpstrFilter.is_null() {
        pstr = (*ofn).lpstrFilter as LPWSTR;
        n = 0;
        while *pstr != 0 {
            old_pstr = pstr;
            i = SendDlgItemMessageW(
                hWnd,
                (cmb1 as i32),
                CB_ADDSTRING as UINT,
                0 as WPARAM,
                (*ofn).lpstrFilter.offset(n as isize) as LPARAM,
            ) as ::core::ffi::c_int;
            n += lstrlenW(pstr as LPCWSTR) + 1;
            pstr = pstr.offset((lstrlenW(pstr as LPCWSTR) + 1) as isize);

            SendDlgItemMessageW(
                hWnd,
                (cmb1 as i32),
                CB_SETITEMDATA as UINT,
                i as WPARAM,
                pstr as LPARAM,
            );
            n += lstrlenW(pstr as LPCWSTR) + 1;
            pstr = pstr.offset((lstrlenW(pstr as LPCWSTR) + 1) as isize);
        }
    }
    /* set default filter */
    if (*ofn).nFilterIndex == 0 && (*ofn).lpstrCustomFilter.is_null() {
        (*ofn).nFilterIndex = 1;
    }
    SendDlgItemMessageW(
        hWnd,
        (cmb1 as i32),
        CB_SETCURSEL as UINT,
        (*ofn).nFilterIndex.wrapping_sub(1) as WPARAM,
        0 as LPARAM,
    );
    if !(*ofn).lpstrFile.is_null()
        && *(*ofn).lpstrFile.offset(0 as isize) != 0
    {
        SetDlgItemTextW(hWnd, (edt1 as i32), (*ofn).lpstrFile as LPCWSTR);
    } else {
        lstrcpynW(
            &raw mut tmpstr as LPWSTR,
            FD31_GetFileType(
                (*ofn).lpstrCustomFilter as LPCWSTR,
                (*ofn).lpstrFilter,
                (*ofn).nFilterIndex.wrapping_sub(1) as WORD,
            ),
            (BUFFILE as i32),
        );
        SetDlgItemTextW(hWnd, (edt1 as i32), &raw mut tmpstr as *mut WCHAR as LPCWSTR);
    }
    /* get drive list */
    tmpstr[0] = 0 as WCHAR;
    DlgDirListComboBoxW(
        hWnd,
        &raw mut tmpstr as LPWSTR,
        (cmb2 as i32),
        0 as ::core::ffi::c_int,
        (DDL_DRIVES | DDL_EXCLUSIVE) as UINT,
    );
    /* read initial directory */
    if !(*ofn).lpstrInitialDir.is_null() {
        let mut len: ::core::ffi::c_int = 0;
        lstrcpynW(
            &raw mut tmpstr as LPWSTR,
            (*ofn).lpstrInitialDir,
            511,
        );
        len = lstrlenW(&raw mut tmpstr as *mut WCHAR as LPCWSTR);
        if len > 0
            && tmpstr[(len - 1) as usize] as ::core::ffi::c_int != '\\' as ::core::ffi::c_int
            && tmpstr[(len - 1) as usize] as ::core::ffi::c_int != ':' as ::core::ffi::c_int
        {
            tmpstr[len as usize] = '\\' as WCHAR;
            tmpstr[(len + 1) as usize] = '\0' as WCHAR;
        }
    } else {
        tmpstr[0] = 0 as WCHAR;
    }
    if FD31_ScanDir(ofn as *const OPENFILENAMEW, hWnd, &raw mut tmpstr as *mut WCHAR as LPCWSTR) == 0 {
        tmpstr[0] = 0 as WCHAR;
        if FD31_ScanDir(ofn as *const OPENFILENAMEW, hWnd, &raw mut tmpstr as *mut WCHAR as LPCWSTR) == 0 {
            WARN!(
                "Couldn't read initial directory %s!\n",
                debugstr_w(&raw mut tmpstr as *mut WCHAR)
            );
        }
    }
    /* select current drive in combo 2, omit missing drives */
    {
        let mut dir: [::core::ffi::c_char; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut str: [::core::ffi::c_char; 4] = [
            b'a' as ::core::ffi::c_char,
            b':' as ::core::ffi::c_char,
            b'\\' as ::core::ffi::c_char,
            0,
        ];
        GetCurrentDirectoryA(
            ::core::mem::size_of::<[::core::ffi::c_char; (MAX_PATH) as _]>() as DWORD,
            &raw mut dir as LPSTR,
        );
        i = 0;
        n = -1;
        while i < 26 {
            str[0 as usize] = (b'a' as ::core::ffi::c_int + i) as ::core::ffi::c_char;
            if GetDriveTypeA(&raw mut str as *mut ::core::ffi::c_char as LPCSTR)
                > DRIVE_NO_ROOT_DIR as UINT
            {
                n += 1;
            }
            if toupper(str[0 as usize] as ::core::ffi::c_int)
                == toupper(dir[0 as usize] as ::core::ffi::c_int)
            {
                break;
            }
            i += 1;
        }
    }
    SendDlgItemMessageW(
        hWnd,
        (cmb2 as i32),
        CB_SETCURSEL as UINT,
        n as WPARAM,
        0 as LPARAM,
    );
    if ((*ofn).Flags & OFN_SHOWHELP) == 0 {
        ShowWindow(GetDlgItem(hWnd, (pshHelp as i32)), (SW_HIDE as i32));
    }
    if (*ofn).Flags & OFN_HIDEREADONLY != 0 {
        ShowWindow(GetDlgItem(hWnd, (chx1 as i32)), (SW_HIDE as i32));
    }
    if (*lfs).hook != 0 {
        return FD31_CallWindowProc(
            lfs as *const FD31_DATA,
            WM_INITDIALOG as UINT,
            wParam,
            (*lfs).lParam,
        ) as LONG;
    }
    return TRUE as LONG;
}

unsafe extern "C" fn FD31_GetFldrHeight() -> ::core::ffi::c_int {
    return fldrHeight;
}

unsafe extern "C" fn FD31_WMMeasureItem(lParam: LPARAM) -> LONG {
    let mut lpmeasure: LPMEASUREITEMSTRUCT;

    lpmeasure = lParam as LPMEASUREITEMSTRUCT;
    (*lpmeasure).itemHeight = FD31_GetFldrHeight() as UINT;
    return (TRUE) as LONG;
}

unsafe extern "system" fn FD31_FileOpenDlgProc(
    hWnd: HWND,
    wMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    let lfs: PFD31_DATA = GetPropA(hWnd, (FD31_OFN_PROP).as_ptr()) as PFD31_DATA;

    if (wMsg != WM_INITDIALOG) && !lfs.is_null() && (*lfs).hook != 0 {
        let mut lRet: INT_PTR = 0;
        lRet = FD31_CallWindowProc(lfs as *const FD31_DATA, wMsg, wParam, lParam) as INT_PTR;
        if lRet != 0 {
            return lRet;
        }
    }
    match wMsg {
        WM_INITDIALOG => {
            return FD31_WMInitDialog(hWnd, wParam, lParam) as INT_PTR;
        }
        WM_MEASUREITEM => {
            return FD31_WMMeasureItem(lParam) as INT_PTR;
        }
        WM_DRAWITEM => {
            return FD31_WMDrawItem(
                hWnd,
                wParam,
                lParam,
                ((*lfs).open == 0) as ::core::ffi::c_int,
                lParam as *mut DRAWITEMSTRUCT,
            ) as INT_PTR;
        }
        WM_COMMAND => {
            return FD31_WMCommand(
                hWnd,
                lParam,
                HIWORD!(wParam) as UINT,
                LOWORD!(wParam) as UINT,
                lfs as *const FD31_DATA,
            ) as INT_PTR;
        }
        _ => {}
    }
    return FALSE as INT_PTR;
}
#[no_mangle]
pub unsafe extern "C" fn GetFileName31A(lpofn: *mut OPENFILENAMEA, dlgType: UINT) -> BOOL {
    let mut bRet: BOOL = (FALSE as i32);
    let mut lfs: PFD31_DATA = ::core::ptr::null_mut::<FD31_DATA>();
    if lpofn.is_null() || FD31_Init() == 0 {
        return (FALSE) as BOOL;
    }
    WINE_TRACE!("ofn flags %08lx\n", (*lpofn).Flags);
    lfs = FD31_AllocPrivate(lpofn as LPARAM, dlgType, (FALSE) as BOOL);
    if !lfs.is_null() {
        bRet = DialogBoxIndirectParamA(
            COMDLG32_hInstance,
            (*lfs).template as LPCDLGTEMPLATE,
            (*lpofn).hwndOwner,
            Some(
                FD31_FileOpenDlgProc,
            ),
            lfs as LPARAM,
        ) as BOOL;
        FD31_DestroyPrivate(lfs);
    }
    WINE_TRACE!("return lpstrFile='%s' !\n", (*lpofn).lpstrFile);
    return bRet;
}
#[no_mangle]
pub unsafe extern "C" fn GetFileName31W(lpofn: *mut OPENFILENAMEW, dlgType: UINT) -> BOOL {
    let mut bRet: BOOL = (FALSE as i32);
    let mut lfs: PFD31_DATA = core::ptr::null_mut::<FD31_DATA>();

    if lpofn.is_null() || FD31_Init() == 0 {
        return (FALSE) as BOOL;
    }

    lfs = FD31_AllocPrivate(lpofn as LPARAM, dlgType, (TRUE) as BOOL);
    if !lfs.is_null() {
        bRet = DialogBoxIndirectParamW(
            COMDLG32_hInstance,
            (*lfs).template as LPCDLGTEMPLATE,
            (*lpofn).hwndOwner,
            Some(FD31_FileOpenDlgProc),
            lfs as LPARAM,
        ) as BOOL;
        FD31_DestroyPrivate(lfs);
    }

    WINE_TRACE!("file %s, file offset %d, ext offset %d\n", debugstr_w((*lpofn).lpstrFile as *const WCHAR), (*lpofn).nFileOffset as ::core::ffi::c_int, (*lpofn).nFileExtension as ::core::ffi::c_int);

    return bRet;
}
