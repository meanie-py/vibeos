// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1B6DD60A11F5: [u16; 7] = [0x0062u16, 0x0061, 0x0063, 0x006B, 0x0075, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_6AC3419A3E2E: [u16; 25] = [
    0x005Cu16, 0x0056, 0x0061, 0x0072, 0x0046, 0x0069, 0x006C, 0x0065, 0x0049, 0x006E,
    0x0066, 0x006F, 0x005C, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x006C, 0x0061,
    0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_77ECA80E282A: [u16; 3] = [0x002Eu16, 0x002E, 0x0000];
pub static RUSTCONV_WSTR_9A78C7E398CC: [u16; 5] = [0x002Eu16, 0x0069, 0x006E, 0x0069, 0x0000];
pub static RUSTCONV_WSTR_AB75EDBE988C: [u16; 16] = [
    0x002Du16, 0x0031, 0x002C, 0x0030, 0x002C, 0x0030, 0x002C, 0x0030, 0x002C, 0x0030,
    0x002C, 0x0030, 0x002C, 0x002D, 0x0031, 0x0000,
];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_C245AFF91259: [u16; 2] = [0x002Eu16, 0x0000];
pub static RUSTCONV_WSTR_E8A4B2EE7EDE: [u16; 2] = [0x002Au16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut pExtract: Option<unsafe extern "system" fn(*mut SESSION, LPCSTR) -> HRESULT> = None;

// WINE_DEFAULT_DEBUG_CHANNEL(advpack);

pub const ROOT_LENGTH: usize = 3;

pub const EXTRACT_FILLFILELIST: i32 = 0x00000001;

pub const EXTRACT_EXTRACTFILES: i32 = 0x00000002;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct FILELIST {
    pub FileName: LPSTR,
    pub next: *mut FILELIST,
    pub DoExtract: BOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SESSION {
    pub FileSize: i32,
    pub Error: ERF,
    pub FileList: *mut FILELIST,
    pub FileCount: i32,
    pub Operation: i32,
    pub Destination: [CHAR; MAX_PATH as usize],
    pub CurrentFile: [CHAR; MAX_PATH as usize],
    pub Reserved: [CHAR; MAX_PATH as usize],
    pub FilterList: *mut FILELIST,
}

pub type PSESSION = *mut SESSION;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagLANGANDCODEPAGE {
    pub wLanguage: WORD,
    pub wCodePage: WORD,
}

pub type LANGANDCODEPAGE = tagLANGANDCODEPAGE;

pub type PLANGANDCODEPAGE = *mut tagLANGANDCODEPAGE;

unsafe extern "C" fn ansi_to_unicode_list(ansi_list: LPCSTR) -> LPWSTR {
    let mut len: DWORD;
    let mut wlen: DWORD = 0 as DWORD;
    let mut list: LPWSTR;
    let mut ptr: LPCSTR = ansi_list;

    while *ptr != 0 {
        ptr = ptr.offset((lstrlenA(ptr) + 1 as ::core::ffi::c_int) as isize);
    }
    len = ptr.offset(1 as isize).offset_from(ansi_list) as ::core::ffi::c_longlong as DWORD;
    wlen = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        ansi_list,
        len as ::core::ffi::c_int,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    list = malloc((wlen as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t)) as LPWSTR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        ansi_list,
        len as ::core::ffi::c_int,
        list,
        wlen as ::core::ffi::c_int,
    );
    return list;
}

#[no_mangle]
pub unsafe extern "system" fn AddDelBackupEntryA(
    lpcszFileList: LPCSTR,
    lpcszBackupDir: LPCSTR,
    lpcszBaseName: LPCSTR,
    dwFlags: DWORD,
) -> HRESULT {
    TRACE!("(%s, %s, %s, %ld)\n", debugstr_a(lpcszFileList), debugstr_a(lpcszBackupDir), debugstr_a(lpcszBaseName), dwFlags);
    let mut backupdir: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut::<WCHAR>(),
    };
    let mut basename: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut::<WCHAR>(),
    };
    let mut filelist: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut backup: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut res: HRESULT;

    if !lpcszFileList.is_null() {
        filelist = ansi_to_unicode_list(lpcszFileList);
    } else {
        filelist = core::ptr::null_mut::<WCHAR>();
    }

    RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(backupdir), lpcszBackupDir);
    RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(basename), lpcszBaseName);

    if !lpcszBackupDir.is_null() {
        backup = backupdir.Buffer as LPCWSTR;
    } else {
        backup = core::ptr::null::<WCHAR>();
    }

    res = AddDelBackupEntryW(filelist as LPCWSTR, backup, basename.Buffer as LPCWSTR, dwFlags);

    free(filelist as *mut core::ffi::c_void);

    RtlFreeUnicodeString(core::ptr::addr_of_mut!(backupdir));
    RtlFreeUnicodeString(core::ptr::addr_of_mut!(basename));

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn AddDelBackupEntryW(
    lpcszFileList: LPCWSTR,
    lpcszBackupDir: LPCWSTR,
    lpcszBaseName: LPCWSTR,
    dwFlags: DWORD,
) -> HRESULT {
    TRACE!("(%s, %s, %s, %ld)\n", debugstr_w(lpcszFileList), debugstr_w(lpcszBackupDir), debugstr_w(lpcszBaseName), dwFlags);
    let mut szIniPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szString: LPCWSTR = core::ptr::null();
    let mut lpcszFileList = lpcszFileList;

    if lpcszFileList.is_null() || *lpcszFileList == 0 {
        return S_OK;
    }

    if !lpcszBackupDir.is_null() {
        lstrcpyW(&raw mut szIniPath as LPWSTR, lpcszBackupDir);
    } else {
        GetWindowsDirectoryW(&raw mut szIniPath as LPWSTR, MAX_PATH);
    }

    lstrcatW(&raw mut szIniPath as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    lstrcatW(&raw mut szIniPath as LPWSTR, lpcszBaseName);
    lstrcatW(&raw mut szIniPath as LPWSTR, RUSTCONV_WSTR_9A78C7E398CC.as_ptr());

    SetFileAttributesW(&raw mut szIniPath as LPWSTR, FILE_ATTRIBUTE_NORMAL);

    if dwFlags & AADBE_ADD_ENTRY != 0 {
        szString = RUSTCONV_WSTR_AB75EDBE988C.as_ptr();
    } else if dwFlags & AADBE_DEL_ENTRY != 0 {
        szString = core::ptr::null();
    }

    /* add or delete the INI entries */
    while *lpcszFileList != 0 {
        WritePrivateProfileStringW(RUSTCONV_WSTR_1B6DD60A11F5.as_ptr(), lpcszFileList, szString, &raw mut szIniPath as LPWSTR);
        lpcszFileList = lpcszFileList.offset((lstrlenW(lpcszFileList) + 1) as isize);
    }

    /* hide the INI file */
    SetFileAttributesW(&raw mut szIniPath as LPWSTR, FILE_ATTRIBUTE_READONLY | FILE_ATTRIBUTE_HIDDEN);

    S_OK
}
unsafe extern "system" fn pQuietQueueCallback(
    Context: PVOID,
    Notification: UINT,
    Param1: UINT_PTR,
    Param2: UINT_PTR,
) -> UINT {
    1
}

unsafe extern "system" fn pQueueCallback(
    Context: PVOID,
    Notification: UINT,
    Param1: UINT_PTR,
    Param2: UINT_PTR,
) -> UINT {
    if Notification == 0
        || Notification == SPFILENOTIFY_RENAMEERROR
        || Notification == SPFILENOTIFY_DELETEERROR
        || Notification == SPFILENOTIFY_COPYERROR
    {
        return SetupDefaultQueueCallbackW(Context, Notification, Param1, Param2);
    }

    return 1;
}

#[no_mangle]
pub unsafe extern "system" fn AdvInstallFileA(
    hwnd: HWND,
    lpszSourceDir: LPCSTR,
    lpszSourceFile: LPCSTR,
    lpszDestDir: LPCSTR,
    lpszDestFile: LPCSTR,
    dwFlags: DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %s, %s, %ld, %ld)\n", hwnd, debugstr_a(lpszSourceDir), debugstr_a(lpszSourceFile), debugstr_a(lpszDestDir), debugstr_a(lpszDestFile), dwFlags, dwReserved);
    let mut sourcedir: _UNICODE_STRING = core::mem::zeroed();
    let mut sourcefile: _UNICODE_STRING = core::mem::zeroed();
    let mut destdir: _UNICODE_STRING = core::mem::zeroed();
    let mut destfile: _UNICODE_STRING = core::mem::zeroed();
    let mut res: HRESULT;

    if lpszSourceDir.is_null() || lpszSourceFile.is_null() || lpszDestDir.is_null() {
        return E_INVALIDARG;
    }

    RtlCreateUnicodeStringFromAsciiz(&raw mut sourcedir, lpszSourceDir);
    RtlCreateUnicodeStringFromAsciiz(&raw mut sourcefile, lpszSourceFile);
    RtlCreateUnicodeStringFromAsciiz(&raw mut destdir, lpszDestDir);
    RtlCreateUnicodeStringFromAsciiz(&raw mut destfile, lpszDestFile);

    res = AdvInstallFileW(
        hwnd,
        sourcedir.Buffer as LPCWSTR,
        sourcefile.Buffer as LPCWSTR,
        destdir.Buffer as LPCWSTR,
        destfile.Buffer as LPCWSTR,
        dwFlags,
        dwReserved,
    );

    RtlFreeUnicodeString(&raw mut sourcedir);
    RtlFreeUnicodeString(&raw mut sourcefile);
    RtlFreeUnicodeString(&raw mut destdir);
    RtlFreeUnicodeString(&raw mut destfile);

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn AdvInstallFileW(
    hwnd: HWND,
    lpszSourceDir: LPCWSTR,
    lpszSourceFile: LPCWSTR,
    lpszDestDir: LPCWSTR,
    lpszDestFile: LPCWSTR,
    dwFlags: DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %s, %s, %ld, %ld)\n", hwnd, debugstr_w(lpszSourceDir), debugstr_w(lpszSourceFile), debugstr_w(lpszDestDir), debugstr_w(lpszDestFile), dwFlags, dwReserved);
    let mut pFileCallback: PSP_FILE_CALLBACK_W;
    let mut szDestFilename: LPWSTR;
    let mut szPath: LPCWSTR;
    let mut szRootPath: [WCHAR; ROOT_LENGTH] = [0; ROOT_LENGTH];
    let mut dwLastError: DWORD;
    let mut fileQueue: HSPFILEQ;
    let mut pContext: PVOID;

    if lpszSourceDir.is_null() || lpszSourceFile.is_null() || lpszDestDir.is_null() {
        return E_INVALIDARG;
    }

    fileQueue = SetupOpenFileQueue();
    if fileQueue == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    pContext = core::ptr::null_mut();
    dwLastError = ERROR_SUCCESS;

    lstrcpynW(szRootPath.as_mut_ptr(), lpszSourceDir, (ROOT_LENGTH as i32));
    szPath = lpszSourceDir.add(ROOT_LENGTH as usize);

    /* use lpszSourceFile as destination filename if lpszDestFile is NULL */
    szDestFilename = wcsdup(if !lpszDestFile.is_null() { lpszDestFile } else { lpszSourceFile });

    /* add the file copy operation to the setup queue */
    if SetupQueueCopyW(
        fileQueue,
        szRootPath.as_ptr(),
        szPath,
        lpszSourceFile,
        core::ptr::null(),
        core::ptr::null(),
        lpszDestDir,
        szDestFilename,
        dwFlags,
    ) == 0
    {
        dwLastError = GetLastError();
    } else {
        pContext = SetupInitDefaultQueueCallbackEx(
            hwnd,
            (INVALID_HANDLE_VALUE).cast(),
            0,
            0,
            core::ptr::null_mut(),
        );
        if pContext.is_null() {
            dwLastError = GetLastError();
        } else {
            /* don't output anything for AIF_QUIET */
            if dwFlags & AIF_QUIET != 0 {
                pFileCallback = Some(pQuietQueueCallback);
            } else {
                pFileCallback = Some(pQueueCallback);
            }

            /* perform the file copy */
            if SetupCommitFileQueueW(hwnd, fileQueue, pFileCallback, pContext) == 0 {
                dwLastError = GetLastError();
            }
        }
    }

    SetupTermDefaultQueueCallback(pContext);
    SetupCloseFileQueue(fileQueue);

    free(szDestFilename as *mut core::ffi::c_void);

    HRESULT_FROM_WIN32!(dwLastError)
}
/// `fname` is a buffer of MAX_PATH characters. The C appends to it without looking at the length;
/// a name that does not fit fails here, before anything in that folder is deleted.
unsafe extern "C" fn DELNODE_recurse_dirtree(fname: LPWSTR, flags: DWORD) -> HRESULT {
    let fattrs: DWORD = GetFileAttributesW(fname as LPCWSTR);
    let mut ret: HRESULT = E_FAIL;

    if fattrs & FILE_ATTRIBUTE_DIRECTORY != 0 {
        let mut hFindFile: HANDLE = core::ptr::null_mut();
        let mut w32fd: WIN32_FIND_DATAW = core::mem::zeroed();
        let mut done: BOOL = (TRUE) as BOOL;
        let mut fname_len: i32 = lstrlenW(fname as LPCWSTR);
        'body: {
            if flags & ADN_DEL_IF_EMPTY != 0 {
                break 'body;
            }

            /* Room for a separator, the wildcard and the terminator */
            if fname_len + 3 > MAX_PATH as i32 {
                done = (FALSE) as BOOL;
                break 'body;
            }

            /* Generate a path with wildcard suitable for iterating */
            if fname_len != 0 && *fname.offset((fname_len - 1) as isize) != '\\' as WCHAR {
                *fname.offset(fname_len as isize) = '\\' as WCHAR;
                fname_len += 1;
            }
            lstrcpyW(fname.offset(fname_len as isize), RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr());

            hFindFile = FindFirstFileW(fname as LPCWSTR, &mut w32fd);
            if hFindFile != INVALID_HANDLE_VALUE {
                /* Iterate through the files in the directory */
                done = (FALSE) as BOOL;
                while done == 0 {
                    if lstrcmpW(RUSTCONV_WSTR_C245AFF91259.as_ptr(), w32fd.cFileName.as_ptr()) != 0
                        && lstrcmpW(RUSTCONV_WSTR_77ECA80E282A.as_ptr(), w32fd.cFileName.as_ptr()) != 0
                    {
                        if fname_len + lstrlenW(w32fd.cFileName.as_ptr()) >= MAX_PATH as i32 {
                            break; /* Failure */
                        }
                        lstrcpyW(fname.offset(fname_len as isize), w32fd.cFileName.as_ptr());
                        if DELNODE_recurse_dirtree(fname, flags) != S_OK {
                            break; /* Failure */
                        }
                    }
                    done = (FindNextFileW(hFindFile, &mut w32fd) == 0) as BOOL;
                }
                FindClose(hFindFile);
            }

            /* We're done with this directory, so restore the old path without wildcard */
            *fname.offset(fname_len as isize) = '\0' as WCHAR;

            if done != 0 {
                // fall through to deleteinitialdirectory
            } else {
                break 'body;
            }
        }
        // deleteinitialdirectory: (reached either by goto or by done != 0)
        if !(flags & ADN_DEL_IF_EMPTY == 0 && done == 0) {
            TRACE!("%s: directory\n", debugstr_w(fname as LPCWSTR));
            SetFileAttributesW(fname as LPCWSTR, FILE_ATTRIBUTE_NORMAL);
            if RemoveDirectoryW(fname as LPCWSTR) != 0 {
                ret = S_OK;
            }
        }
    } else {
        SetFileAttributesW(fname as LPCWSTR, FILE_ATTRIBUTE_NORMAL);
        if DeleteFileW(fname as LPCWSTR) != 0 {
            ret = S_OK;
        }
    }

    ret
}

#[no_mangle]
pub unsafe extern "system" fn DelNodeA(pszFileOrDirName: LPCSTR, dwFlags: DWORD) -> HRESULT {
    TRACE!("(%s, %ld)\n", debugstr_a(pszFileOrDirName), dwFlags);
    let mut fileordirname: _UNICODE_STRING = core::mem::zeroed();
    let mut res: HRESULT;

    RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(fileordirname), pszFileOrDirName);

    res = DelNodeW(fileordirname.Buffer, dwFlags);

    RtlFreeUnicodeString(core::ptr::addr_of_mut!(fileordirname));

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn DelNodeW(pszFileOrDirName: LPCWSTR, dwFlags: DWORD) -> HRESULT {
    TRACE!("(%s, %ld)\n", debugstr_w(pszFileOrDirName), dwFlags);
    let mut fname: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut ret: HRESULT = E_FAIL;

    if dwFlags & !ADN_DEL_IF_EMPTY != 0 {
        FIXME!("Flags %#x ignored!\n", dwFlags & !ADN_DEL_IF_EMPTY);
    }

    if !pszFileOrDirName.is_null()
        && *pszFileOrDirName != 0
        && lstrlenW(pszFileOrDirName) < MAX_PATH as i32
    {
        lstrcpyW(&raw mut fname as LPWSTR, pszFileOrDirName);

        ret = DELNODE_recurse_dirtree(&raw mut fname as LPWSTR, dwFlags);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DelNodeRunDLL32A(
    hWnd: HWND,
    hInst: HINSTANCE,
    cmdline: LPSTR,
    show: INT,
) -> HRESULT {
    TRACE!("(%p, %p, %s, %i)\n", hWnd, hInst, debugstr_a(cmdline), show);
    let mut params: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut(),
    };
    let mut hr: HRESULT;

    RtlCreateUnicodeStringFromAsciiz(&mut params, cmdline);

    hr = DelNodeRunDLL32W(hWnd, hInst, params.Buffer, show);

    RtlFreeUnicodeString(&mut params);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn DelNodeRunDLL32W(
    hWnd: HWND,
    hInst: HINSTANCE,
    cmdline: LPWSTR,
    show: INT,
) -> HRESULT {
    TRACE!("(%p, %p, %s, %i)\n", hWnd, hInst, debugstr_w(cmdline), show);
    let mut szFilename: LPWSTR;
    let mut szFlags: LPWSTR;
    let mut cmdline_copy: LPWSTR;
    let mut cmdline_ptr: LPWSTR;
    let mut dwFlags: DWORD = 0;
    let mut res: HRESULT;

    cmdline_copy = wcsdup(cmdline);
    cmdline_ptr = cmdline_copy;

    /* get the parameters at indexes 0 and 1 respectively */
    szFilename = get_parameter(&mut cmdline_ptr, ',' as WCHAR, (TRUE) as BOOL);
    szFlags = get_parameter(&mut cmdline_ptr, ',' as WCHAR, (TRUE) as BOOL);

    if !szFlags.is_null() {
        dwFlags = wcstol(szFlags, core::ptr::null_mut(), 10) as DWORD;
    }

    res = DelNodeW(szFilename as LPCWSTR, dwFlags);

    free(cmdline_copy as *mut core::ffi::c_void);

    res
}

unsafe extern "C" fn convert_file_list(FileList: LPCSTR, dwNumFiles: *mut DWORD) -> LPSTR {
    let mut dwLen: DWORD;
    let mut first: *const i8 = FileList as *const i8;
    let mut last: *const i8 = FileList.offset(strlen(FileList as *const i8) as isize - 1 as isize);
    let mut szConvertedList: LPSTR;
    let mut temp: LPSTR;

    /* any number of these chars before the list is OK */
    while first < last && (*first == b' ' as i8 || *first == b'\t' as i8 || *first == b':' as i8) {
        first = first.offset(1);
    }

    /* any number of these chars after the list is OK */
    while last > first && (*last == b' ' as i8 || *last == b'\t' as i8 || *last == b':' as i8) {
        last = last.offset(-1);
    }

    if first == last {
        return core::ptr::null_mut();
    }

    dwLen = (last.offset_from(first) as DWORD) + 3; /* room for double-null termination */
    szConvertedList = malloc(dwLen as usize) as LPSTR;
    lstrcpynA(szConvertedList, first as LPCSTR, (dwLen - 1) as i32);
    *szConvertedList.offset((dwLen - 1) as isize) = b'\0' as i8;

    /* empty list */
    if *szConvertedList.offset(0 as isize) == 0 {
        free(szConvertedList as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    *dwNumFiles = 1;

    /* convert the colons to double-null termination */
    temp = szConvertedList;
    while *temp != 0 {
        if *temp == b':' as i8 {
            *temp = b'\0' as i8;
            *dwNumFiles += 1;
        }

        temp = temp.offset(1);
    }

    szConvertedList
}

unsafe extern "C" fn free_file_node(pNode: *mut FILELIST) {
    free((*pNode).FileName as *mut ::core::ffi::c_void);
    free(pNode as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn file_in_list(szFile: LPCSTR, szFileList: LPCSTR) -> BOOL {
    let mut szFileList = szFileList;
    let dwLen: DWORD = lstrlenA(szFile) as DWORD;
    let mut dwTestLen: DWORD;

    while *szFileList != 0 {
        dwTestLen = lstrlenA(szFileList) as DWORD;

        if dwTestLen == dwLen {
            if lstrcmpiA(szFile, szFileList) == 0 {
                return (TRUE) as BOOL;
            }
        }

        szFileList = szFileList.offset((dwTestLen.wrapping_add(1)) as isize);
    }

    (FALSE as i32)
}

unsafe extern "C" fn fill_file_list(session: *mut SESSION, szCabName: LPCSTR, szFileList: LPCSTR) -> DWORD {
    let mut dwNumFound: DWORD = 0;
    let mut pNode: *mut FILELIST;

    (*session).Operation |= EXTRACT_FILLFILELIST;
    if (pExtract.unwrap_unchecked())(session, szCabName) != S_OK {
        (*session).Operation &= !EXTRACT_FILLFILELIST;
        return -(1 as ::core::ffi::c_int) as DWORD;
    }

    pNode = (*session).FileList;
    while !pNode.is_null() {
        if file_in_list((*pNode).FileName as LPCSTR, szFileList) == 0 {
            (*pNode).DoExtract = (FALSE as i32);
        } else {
            dwNumFound = dwNumFound.wrapping_add(1);
        }

        pNode = (*pNode).next;
    }

    (*session).Operation &= !EXTRACT_FILLFILELIST;
    return dwNumFound;
}

unsafe extern "C" fn free_file_list(session: *mut SESSION) {
    let mut next: *mut FILELIST;
    let mut curr: *mut FILELIST = (*session).FileList;

    while !curr.is_null() {
        next = (*curr).next;
        free_file_node(curr);
        curr = next;
    }
}

#[no_mangle]
pub unsafe extern "system" fn ExtractFilesA(
    CabName: LPCSTR,
    ExpandDir: LPCSTR,
    Flags: DWORD,
    FileList: LPCSTR,
    LReserved: LPVOID,
    Reserved: DWORD,
) -> HRESULT {
    TRACE!("(%s, %s, %ld, %s, %p, %ld)\n", debugstr_a(CabName), debugstr_a(ExpandDir), Flags, debugstr_a(FileList), LReserved, Reserved);
    let mut session: SESSION = core::mem::zeroed();
    let mut hCabinet: HMODULE = core::ptr::null_mut();
    let mut res: HRESULT = S_OK;
    let mut dwFileCount: DWORD = 0;
    let mut dwFilesFound: DWORD = 0;
    let mut szConvertedList: LPSTR = core::ptr::null_mut();

    if CabName.is_null() || ExpandDir.is_null() {
        return E_INVALIDARG;
    }

    if GetFileAttributesA(ExpandDir) == INVALID_FILE_ATTRIBUTES {
        return HRESULT_FROM_WIN32!(ERROR_PATH_NOT_FOUND);
    }

    hCabinet = LoadLibraryA(b"cabinet.dll\0".as_ptr() as LPCSTR) as HMODULE;
    if hCabinet.is_null() {
        return E_FAIL;
    }

    ZeroMemory!(
        &raw mut session as *mut core::ffi::c_void,
        core::mem::size_of::<SESSION>() as usize,
    );

    pExtract = ::core::mem::transmute::<
        *mut core::ffi::c_void,
        Option<unsafe extern "system" fn(*mut SESSION, LPCSTR) -> HRESULT>,
    >(::core::mem::transmute::<FARPROC, *mut core::ffi::c_void>(
        GetProcAddress(hCabinet as HINSTANCE, b"Extract\0".as_ptr() as LPCSTR),
    ));

    'done: {
        if pExtract.is_none() {
            res = E_FAIL;
            break 'done;
        }

        lstrcpyA(&raw mut session.Destination as LPSTR, ExpandDir);

        if !FileList.is_null() {
            szConvertedList = convert_file_list(FileList, &raw mut dwFileCount);
            if szConvertedList.is_null() {
                res = E_FAIL;
                break 'done;
            }

            dwFilesFound = fill_file_list(&raw mut session, CabName, szConvertedList as LPCSTR);
            if dwFilesFound != dwFileCount {
                res = E_FAIL;
                break 'done;
            }
        } else {
            session.Operation |= EXTRACT_FILLFILELIST;
        }

        session.Operation |= EXTRACT_EXTRACTFILES;
        res = pExtract.unwrap_unchecked()(&raw mut session, CabName);
    }

    // done:
    free_file_list(&raw mut session);
    FreeLibrary(hCabinet);
    free(szConvertedList as *mut core::ffi::c_void);

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn ExtractFilesW(
    CabName: LPCWSTR,
    ExpandDir: LPCWSTR,
    Flags: DWORD,
    FileList: LPCWSTR,
    LReserved: LPVOID,
    Reserved: DWORD,
) -> HRESULT {
    TRACE!("(%s, %s, %ld, %s, %p, %ld)\n", debugstr_w(CabName), debugstr_w(ExpandDir), Flags, debugstr_w(FileList), LReserved, Reserved);
    let mut cab_name: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut expand_dir: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut file_list: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut hres: HRESULT = S_OK;

    if !CabName.is_null() {
        cab_name = strdupWtoA(CabName);
        if cab_name.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    if !ExpandDir.is_null() {
        expand_dir = strdupWtoA(ExpandDir);
        if expand_dir.is_null() {
            hres = E_OUTOFMEMORY;
        }
    }

    if hres >= 0 && !FileList.is_null() {
        file_list = strdupWtoA(FileList);
        if file_list.is_null() {
            hres = E_OUTOFMEMORY;
        }
    }

    /* cabinet.dll, which does the real job of extracting files, doesn't have UNICODE API,
       so we need W->A conversion at some point anyway. */
    if hres >= 0 {
        hres = ExtractFilesA(
            cab_name as LPCSTR,
            expand_dir as LPCSTR,
            Flags,
            file_list as LPCSTR,
            LReserved,
            Reserved,
        );
    }

    free(cab_name as *mut core::ffi::c_void);
    free(expand_dir as *mut core::ffi::c_void);
    free(file_list as *mut core::ffi::c_void);
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn FileSaveMarkNotExistA(
    pszFileList: LPSTR,
    pszDir: LPSTR,
    pszBaseName: LPSTR,
) -> HRESULT {
    TRACE!("(%s, %s, %s)\n", debugstr_a(pszFileList), debugstr_a(pszDir), debugstr_a(pszBaseName));
    AddDelBackupEntryA(pszFileList as LPCSTR, pszDir as LPCSTR, pszBaseName as LPCSTR, AADBE_DEL_ENTRY as DWORD)
}

#[no_mangle]
pub unsafe extern "system" fn FileSaveMarkNotExistW(
    pszFileList: LPWSTR,
    pszDir: LPWSTR,
    pszBaseName: LPWSTR,
) -> HRESULT {
    TRACE!("(%s, %s, %s)\n", debugstr_w(pszFileList), debugstr_w(pszDir), debugstr_w(pszBaseName));
    return AddDelBackupEntryW(
        pszFileList as LPCWSTR,
        pszDir as LPCWSTR,
        pszBaseName as LPCWSTR,
        AADBE_DEL_ENTRY as DWORD,
    );
}

#[no_mangle]
pub unsafe extern "system" fn FileSaveRestoreA(
    hDlg: HWND,
    pszFileList: LPSTR,
    pszDir: LPSTR,
    pszBaseName: LPSTR,
    dwFlags: DWORD,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %s, %ld)\n", hDlg, debugstr_a(pszFileList), debugstr_a(pszDir), debugstr_a(pszBaseName), dwFlags);
    let mut filelist: _UNICODE_STRING = core::mem::zeroed();
    let mut dir: _UNICODE_STRING = core::mem::zeroed();
    let mut basename: _UNICODE_STRING = core::mem::zeroed();
    let mut hr: HRESULT;

    RtlCreateUnicodeStringFromAsciiz(&mut filelist, pszFileList);
    RtlCreateUnicodeStringFromAsciiz(&mut dir, pszDir);
    RtlCreateUnicodeStringFromAsciiz(&mut basename, pszBaseName);

    hr = FileSaveRestoreW(
        hDlg,
        filelist.Buffer,
        dir.Buffer,
        basename.Buffer,
        dwFlags,
    );

    RtlFreeUnicodeString(&mut filelist);
    RtlFreeUnicodeString(&mut dir);
    RtlFreeUnicodeString(&mut basename);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn FileSaveRestoreW(
    hDlg: HWND,
    pszFileList: LPWSTR,
    pszDir: LPWSTR,
    pszBaseName: LPWSTR,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p, %s, %s, %s, %ld) stub\n", hDlg, debugstr_w(pszFileList), debugstr_w(pszDir), debugstr_w(pszBaseName), dwFlags);
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn FileSaveRestoreOnINFA(
    hWnd: HWND,
    pszTitle: LPCSTR,
    pszINF: LPCSTR,
    pszSection: LPCSTR,
    pszBackupDir: LPCSTR,
    pszBaseBackupFile: LPCSTR,
    dwFlags: DWORD,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %s, %s, %s, %ld)\n", hWnd, debugstr_a(pszTitle), debugstr_a(pszINF), debugstr_a(pszSection), debugstr_a(pszBackupDir), debugstr_a(pszBaseBackupFile), dwFlags);
    let mut title: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut::<WCHAR>(),
    };
    let mut inf: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut::<WCHAR>(),
    };
    let mut section: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut::<WCHAR>(),
    };
    let mut backupdir: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut::<WCHAR>(),
    };
    let mut backupfile: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut::<WCHAR>(),
    };
    let mut hr: HRESULT;

    RtlCreateUnicodeStringFromAsciiz(&raw mut title, pszTitle);
    RtlCreateUnicodeStringFromAsciiz(&raw mut inf, pszINF);
    RtlCreateUnicodeStringFromAsciiz(&raw mut section, pszSection);
    RtlCreateUnicodeStringFromAsciiz(&raw mut backupdir, pszBackupDir);
    RtlCreateUnicodeStringFromAsciiz(&raw mut backupfile, pszBaseBackupFile);

    hr = FileSaveRestoreOnINFW(
        hWnd,
        title.Buffer as LPCWSTR,
        inf.Buffer as LPCWSTR,
        section.Buffer as LPCWSTR,
        backupdir.Buffer as LPCWSTR,
        backupfile.Buffer as LPCWSTR,
        dwFlags,
    );

    RtlFreeUnicodeString(&raw mut title);
    RtlFreeUnicodeString(&raw mut inf);
    RtlFreeUnicodeString(&raw mut section);
    RtlFreeUnicodeString(&raw mut backupdir);
    RtlFreeUnicodeString(&raw mut backupfile);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn FileSaveRestoreOnINFW(
    hWnd: HWND,
    pszTitle: LPCWSTR,
    pszINF: LPCWSTR,
    pszSection: LPCWSTR,
    pszBackupDir: LPCWSTR,
    pszBaseBackupFile: LPCWSTR,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p, %s, %s, %s, %s, %s, %ld): stub\n", hWnd, debugstr_w(pszTitle), debugstr_w(pszINF), debugstr_w(pszSection), debugstr_w(pszBackupDir), debugstr_w(pszBaseBackupFile), dwFlags);
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn GetVersionFromFileA(
    Filename: LPCSTR,
    MajorVer: LPDWORD,
    MinorVer: LPDWORD,
    Version: BOOL,
) -> HRESULT {
    TRACE!("(%s, %p, %p, %d)\n", debugstr_a(Filename), MajorVer, MinorVer, Version);
    GetVersionFromFileExA(Filename, MajorVer, MinorVer, Version)
}

#[no_mangle]
pub unsafe extern "system" fn GetVersionFromFileW(
    Filename: LPCWSTR,
    MajorVer: LPDWORD,
    MinorVer: LPDWORD,
    Version: BOOL,
) -> HRESULT {
    TRACE!("(%s, %p, %p, %d)\n", debugstr_w(Filename), MajorVer, MinorVer, Version);
    GetVersionFromFileExW(Filename, MajorVer, MinorVer, Version)
}

#[no_mangle]
pub unsafe extern "system" fn GetVersionFromFileExA(
    lpszFilename: LPCSTR,
    pdwMSVer: LPDWORD,
    pdwLSVer: LPDWORD,
    bVersion: BOOL,
) -> HRESULT {
    TRACE!("(%s, %p, %p, %d)\n", debugstr_a(lpszFilename), pdwMSVer, pdwLSVer, bVersion);
    let mut filename: _UNICODE_STRING = core::mem::zeroed();
    let mut res: HRESULT;

    RtlCreateUnicodeStringFromAsciiz(&mut filename, lpszFilename);

    res = GetVersionFromFileExW(filename.Buffer, pdwMSVer, pdwLSVer, bVersion);

    RtlFreeUnicodeString(&mut filename);

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn GetVersionFromFileExW(
    lpszFilename: LPCWSTR,
    pdwMSVer: LPDWORD,
    pdwLSVer: LPDWORD,
    bVersion: BOOL,
) -> HRESULT {
    TRACE!("(%s, %p, %p, %d)\n", debugstr_w(lpszFilename), pdwMSVer, pdwLSVer, bVersion);
    let mut pFixedVersionInfo: *mut VS_FIXEDFILEINFO = core::ptr::null_mut();
    let mut pLangAndCodePage: *mut LANGANDCODEPAGE = core::ptr::null_mut();
    let mut dwHandle: DWORD = 0;
    let mut dwInfoSize: DWORD;
    let mut szWinDir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szFile: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut pVersionInfo: LPVOID = core::ptr::null_mut();
    let mut bFileCopied: BOOL = (FALSE) as BOOL;
    let mut uValueLen: UINT = 0;

    *pdwLSVer = 0;
    *pdwMSVer = 0;

    lstrcpynW(szFile.as_mut_ptr(), lpszFilename, (MAX_PATH as i32));

    dwInfoSize = GetFileVersionInfoSizeW(szFile.as_ptr(), &mut dwHandle);
    'done: {
        if dwInfoSize == 0 {
            /* check that the file exists */
            if GetFileAttributesW(szFile.as_ptr()) == INVALID_FILE_ATTRIBUTES {
                return S_OK;
            }

            /* file exists, but won't be found by GetFileVersionInfoSize,
             * so copy it to the temp dir where it will be found.
             */
            GetWindowsDirectoryW(szWinDir.as_mut_ptr(), MAX_PATH);
            GetTempFileNameW(
                szWinDir.as_ptr(),
                core::ptr::null(),
                0,
                szFile.as_mut_ptr(),
            );
            CopyFileW(lpszFilename, szFile.as_ptr(), (FALSE) as BOOL);
            bFileCopied = (TRUE) as BOOL;

            dwInfoSize = GetFileVersionInfoSizeW(szFile.as_ptr(), &mut dwHandle);
            if dwInfoSize == 0 {
                break 'done;
            }
        }

        pVersionInfo = malloc((dwInfoSize) as _);
        if pVersionInfo.is_null() {
            break 'done;
        }

        if GetFileVersionInfoW(szFile.as_ptr(), dwHandle, dwInfoSize, pVersionInfo) == 0 {
            break 'done;
        }

        if bVersion != 0 {
            if VerQueryValueW(
                pVersionInfo,
                RUSTCONV_WSTR_B7FC02907B1F.as_ptr(),
                &mut pFixedVersionInfo as *mut _ as *mut *mut core::ffi::c_void,
                &mut uValueLen,
            ) == 0
            {
                break 'done;
            }

            if uValueLen == 0 {
                break 'done;
            }

            *pdwMSVer = (*pFixedVersionInfo).dwFileVersionMS;
            *pdwLSVer = (*pFixedVersionInfo).dwFileVersionLS;
        } else {
            if VerQueryValueW(
                pVersionInfo,
                RUSTCONV_WSTR_6AC3419A3E2E.as_ptr(),
                &mut pLangAndCodePage as *mut _ as *mut LPVOID,
                &mut uValueLen,
            ) == 0
            {
                break 'done;
            }

            if uValueLen == 0 {
                break 'done;
            }

            *pdwMSVer = (*pLangAndCodePage).wLanguage as DWORD;
            *pdwLSVer = (*pLangAndCodePage).wCodePage as DWORD;
        }
    }

    free(pVersionInfo);

    if bFileCopied != 0 {
        DeleteFileW(szFile.as_ptr());
    }

    S_OK
}
