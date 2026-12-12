use crate::dbghelp::msc::pdb_fetch_file_info;
use crate::dbghelp::dbghelp::process_find_by_handle;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct enum_dir_treeWA {
    pub cb: PENUMDIRTREE_CALLBACK,
    pub user: *mut core::ffi::c_void,
    pub name: [i8; MAX_PATH as usize],
}

#[repr(C)]
pub struct sffip {
    pub cb: PFINDFILEINPATHCALLBACKW,
    pub user: *mut core::ffi::c_void,
}

#[repr(C)]
pub struct module_find {
    pub kind: module_type,
    pub guid: *const GUID,
    pub dw1: DWORD,
    pub dw2: DWORD,
    pub filename: [WCHAR; MAX_PATH as usize],
    pub matched: u32,
}


unsafe extern "C" fn is_sepA(ch: i8) -> BOOL {
    return (ch as i32 == '/' as i32 || ch as i32 == '\\' as i32) as i32;
}

unsafe extern "C" fn is_sep(ch: WCHAR) -> BOOL {
    return (ch as i32 == '/' as i32 || ch as i32 == '\\' as i32) as i32;
}
#[no_mangle]
pub unsafe extern "C" fn file_nameA(str: *const core::ffi::c_char) -> *const core::ffi::c_char {
    let mut p: *const core::ffi::c_char;
    p = str.offset(strlen(str) as isize - 1 as isize);
    while p >= str && is_sepA(*p) == 0 {
        p = p.offset(-1);
    }
    return p.offset(1 as isize);
}
#[no_mangle]
pub unsafe extern "C" fn file_name(str: *const WCHAR) -> *const WCHAR {
    let mut p: *const WCHAR;
    p = str.offset(lstrlenW(str) as isize - (1 as isize));
    while p >= str && is_sep(*p) == 0 {
        p = p.offset(-1);
    }
    return p.offset(1 as isize);
}

unsafe extern "C" fn file_pathW(src: *const WCHAR, dst: *mut WCHAR) {
    let mut len: ::core::ffi::c_int;
    len = lstrlenW(src as LPCWSTR) - 1 as ::core::ffi::c_int;
    while (len > 0 as ::core::ffi::c_int)
        && (is_sep(*src.offset(len as isize)) == 0)
    {
        len -= 1;
    }
    memcpy(
        dst as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    *dst.offset(len as isize) = 0 as WCHAR;
}

#[no_mangle]
pub unsafe extern "system" fn FindDebugInfoFile(FileName: PCSTR, SymbolPath: PCSTR, DebugFilePath: PSTR) -> HANDLE {
    let mut h: HANDLE;

    h = CreateFileA(FileName, GENERIC_READ, FILE_SHARE_READ, core::ptr::null_mut(),
                    OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
    if h == INVALID_HANDLE_VALUE {
        if SearchPathA(SymbolPath, file_nameA(FileName as *const i8) as PCSTR, core::ptr::null(), MAX_PATH, DebugFilePath, core::ptr::null_mut()) == 0 {
            return core::ptr::null_mut();
        }
        h = CreateFileA(DebugFilePath, GENERIC_READ, FILE_SHARE_READ, core::ptr::null_mut(),
                        OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
    }
    return if h == INVALID_HANDLE_VALUE { core::ptr::null_mut() } else { h };
}

#[no_mangle]
pub unsafe extern "system" fn FindDebugInfoFileEx(
    FileName: PCSTR,
    SymbolPath: PCSTR,
    DebugFilePath: PSTR,
    Callback: PFIND_DEBUG_FILE_CALLBACK,
    CallerData: PVOID,
) -> HANDLE {
    // FIXME("(%s %s %s %p %p): stub\n", debugstr_a(FileName), debugstr_a(SymbolPath), debugstr_a(DebugFilePath), Callback, CallerData);
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn FindExecutableImageExW(
    FileName: PCWSTR,
    SymbolPath: PCWSTR,
    ImageFilePath: PWSTR,
    Callback: PFIND_EXE_FILE_CALLBACKW,
    user: PVOID,
) -> HANDLE {
    let mut h: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    if Callback.is_some() {
        WINE_FIXME!("Unsupported callback yet\n");
    }
    if SearchPathW(
        SymbolPath as LPCWSTR,
        FileName as LPCWSTR,
        core::ptr::null::<WCHAR>(),
        MAX_PATH as DWORD,
        ImageFilePath as LPWSTR,
        core::ptr::null_mut::<LPWSTR>(),
    ) == 0
    {
        return core::ptr::null_mut();
    }
    h = CreateFileW(
        ImageFilePath as LPCWSTR,
        GENERIC_READ,
        FILE_SHARE_READ as DWORD,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        OPEN_EXISTING as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    return if h == INVALID_HANDLE_VALUE {
        core::ptr::null_mut()
    } else {
        h
    };
}

#[no_mangle]
pub unsafe extern "system" fn FindExecutableImageEx(
    FileName: PCSTR,
    SymbolPath: PCSTR,
    ImageFilePath: PSTR,
    Callback: PFIND_EXE_FILE_CALLBACK,
    user: PVOID,
) -> HANDLE {
    let mut h: HANDLE;

    if Callback.is_some() {
        FIXME!("Unsupported callback yet\n");
    }
    if SearchPathA(
        SymbolPath as LPCSTR,
        FileName as LPCSTR,
        core::ptr::null_mut(),
        MAX_PATH as DWORD,
        ImageFilePath as LPSTR,
        core::ptr::null_mut(),
    ) == 0
    {
        return core::ptr::null_mut();
    }
    h = CreateFileA(
        ImageFilePath as LPCSTR,
        GENERIC_READ,
        FILE_SHARE_READ as DWORD,
        core::ptr::null_mut(),
        OPEN_EXISTING as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    return if h == INVALID_HANDLE_VALUE {
        core::ptr::null_mut()
    } else {
        h
    };
}

#[no_mangle]
pub unsafe extern "system" fn FindExecutableImage(
    FileName: PCSTR,
    SymbolPath: PCSTR,
    ImageFilePath: PSTR,
) -> HANDLE {
    return FindExecutableImageEx(FileName, SymbolPath, ImageFilePath, None, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "system" fn MakeSureDirectoryPathExists(DirPath: PCSTR) -> BOOL {
    let mut path: [i8; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut p: *const i8 = DirPath as *const i8;
    let mut n: i32 = 0;
    if *p.offset(0) != 0 && *p.offset(1) == ':' as i8 {
        p = p.offset(2);
    }
    while *p == '\\' as i8 {
        p = p.offset(1);
    }
    loop {
        p = strchr(p, '\\' as i32) as *const i8;
        if p.is_null() {
            break;
        }
        n = (p.offset_from(DirPath as *const i8) as i32) + 1;
        memcpy(
            path.as_mut_ptr() as *mut core::ffi::c_void,
            DirPath as *const core::ffi::c_void,
            n as usize,
        );
        path[n as usize] = 0;
        if CreateDirectoryA(path.as_ptr() as LPCSTR, core::ptr::null_mut()) == 0
            && (GetLastError() != ERROR_ALREADY_EXISTS as DWORD)
        {
            return FALSE;
        }
        p = p.offset(1);
    }
    if GetLastError() == ERROR_ALREADY_EXISTS as DWORD {
        SetLastError(ERROR_SUCCESS as DWORD);
    }

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymMatchFileNameW(
    file: PCWSTR,
    match_0: PCWSTR,
    filestop: *mut PWSTR,
    matchstop: *mut PWSTR,
) -> BOOL {
    let mut fptr: PCWSTR = core::ptr::null();
    let mut mptr: PCWSTR = core::ptr::null();

    fptr = file.offset(lstrlenW(file) as isize - 1 as isize);
    mptr = match_0.offset(lstrlenW(match_0) as isize - 1 as isize);

    while fptr >= file && mptr >= match_0 {
        if towupper(*fptr) != towupper(*mptr)
            && !(is_sep(*fptr) != 0 && is_sep(*mptr) != 0)
        {
            break;
        }
        fptr = fptr.offset(-1);
        mptr = mptr.offset(-1);
    }
    if !filestop.is_null() {
        *filestop = fptr as PWSTR;
    }
    if !matchstop.is_null() {
        *matchstop = mptr as PWSTR;
    }

    return (mptr == match_0.offset(-(1 as isize))) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SymMatchFileName(
    file: PCSTR,
    match_0: PCSTR,
    filestop: *mut PSTR,
    matchstop: *mut PSTR,
) -> BOOL {
    let mut fptr: PCSTR = core::ptr::null::<CHAR>();
    let mut mptr: PCSTR = core::ptr::null::<CHAR>();
    WINE_TRACE!("(%s %s %p %p)\n", debugstr_a(file as *const ::core::ffi::c_char), debugstr_a(match_0 as *const ::core::ffi::c_char), filestop, matchstop);
    fptr = file
        .offset(strlen(file as *const ::core::ffi::c_char) as isize)
        .offset(-(1 as isize));
    mptr = match_0
        .offset(strlen(match_0 as *const ::core::ffi::c_char) as isize)
        .offset(-(1 as isize));
    while fptr >= file && mptr >= match_0 {
        if toupper(*fptr as ::core::ffi::c_int)
            != toupper(*mptr as ::core::ffi::c_int)
            && !(is_sepA(*fptr) != 0 && is_sepA(*mptr) != 0)
        {
            break;
        }
        fptr = fptr.offset(-1);
        mptr = mptr.offset(-1);
    }
    if !filestop.is_null() {
        *filestop = fptr as PSTR;
    }
    if !matchstop.is_null() {
        *matchstop = mptr as PSTR;
    }
    return (mptr == match_0.offset(-(1 as isize))) as ::core::ffi::c_int;
}

unsafe extern "C" fn do_searchW(
    mut file: PCWSTR,
    mut buffer: PWSTR,
    mut recurse: BOOL,
    mut cb: PENUMDIRTREE_CALLBACKW,
    mut user: PVOID,
) -> BOOL {
    let mut h: HANDLE = core::ptr::null_mut();
    let mut fd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut pos: core::ffi::c_uint;
    let mut found: BOOL = FALSE;
    static S_AllW: [WCHAR; 4] = [0x002Au16, 0x002E, 0x002A, 0x0000];
    static S_DotW: [WCHAR; 2] = [0x002Eu16, 0x0000];
    static S_DotDotW: [WCHAR; 3] = [0x002Eu16, 0x002E, 0x0000];

    pos = lstrlenW(buffer as LPCWSTR) as core::ffi::c_uint;
    if pos == 0 {
        return FALSE;
    }
    if *buffer.offset((pos - 1) as isize) != '\\' as WCHAR {
        let fresh15 = pos;
        pos = pos.wrapping_add(1);
        *buffer.offset(fresh15 as isize) = '\\' as WCHAR;
    }
    lstrcpyW(buffer.offset(pos as isize), &raw const S_AllW as LPCWSTR);
    h = FindFirstFileW(buffer as LPCWSTR, &raw mut fd);
    if h == INVALID_HANDLE_VALUE {
        return FALSE;
    }
    /* doc doesn't specify how the tree is enumerated...
     * doing a depth first based on, but may be wrong
     */
    loop {
        'body: {
            if wcscmp(&raw mut fd.cFileName as *mut WCHAR, &raw const S_DotW as PCWSTR) == 0
                || wcscmp(&raw mut fd.cFileName as *mut WCHAR, &raw const S_DotDotW as PCWSTR) == 0
            {
                break 'body;
            }

            lstrcpyW(
                buffer.offset(pos as isize),
                &raw mut fd.cFileName as *mut WCHAR as LPCWSTR,
            );
            if recurse != 0 && fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY as DWORD != 0 {
                found = do_searchW(file, buffer, TRUE, cb, user);
            } else if SymMatchFileNameW(
                buffer as PCWSTR,
                file,
                core::ptr::null_mut::<PWSTR>(),
                core::ptr::null_mut::<PWSTR>(),
            ) != 0
            {
                // C: `if (!cb || cb(buffer, user)) found = TRUE;`
                if cb.map_or(true, |f| f(buffer as PCWSTR, user) != 0) {
                    found = TRUE;
                }
            }
        }
        if !(found == 0 && FindNextFileW(h, &raw mut fd) != 0) {
            break;
        }
    }
    if found == 0 {
        pos = pos.wrapping_sub(1);
        *buffer.offset(pos as isize) = '\0' as WCHAR;
    }
    FindClose(h);

    return found;
}

#[no_mangle]
pub unsafe extern "system" fn SearchTreeForFileW(root: PCWSTR, file: PCWSTR, buffer: PWSTR) -> BOOL {
    lstrcpyW(buffer, root);
    return do_searchW(file, buffer, TRUE, None, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "system" fn SearchTreeForFile(root: PCSTR, file: PCSTR, buffer: PSTR) -> BOOL {
    let mut rootW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut fileW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut bufferW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut ret: BOOL = 0;

    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        root as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!(rootW) as LPWSTR,
        MAX_PATH as core::ffi::c_int,
    );
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        file as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!(fileW) as LPWSTR,
        MAX_PATH as core::ffi::c_int,
    );
    ret = SearchTreeForFileW(
        core::ptr::addr_of_mut!(rootW) as *mut WCHAR as PCWSTR,
        core::ptr::addr_of_mut!(fileW) as *mut WCHAR as PCWSTR,
        core::ptr::addr_of_mut!(bufferW) as *mut WCHAR as PWSTR,
    );
    if ret != 0 {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(bufferW) as *mut WCHAR as LPCWSTR,
            -(1 as core::ffi::c_int),
            buffer as LPSTR,
            MAX_PATH as core::ffi::c_int,
            core::ptr::null_mut::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn EnumDirTreeW(
    hProcess: HANDLE,
    root: PCWSTR,
    file: PCWSTR,
    buffer: PWSTR,
    cb: PENUMDIRTREE_CALLBACKW,
    user: PVOID,
) -> BOOL {
    lstrcpyW(buffer, root);
    return do_searchW(file, buffer, TRUE, cb, user);
}

unsafe extern "system" fn enum_dir_treeWA(name: PCWSTR, user: PVOID) -> BOOL {
    let edt: *mut enum_dir_treeWA = user as *mut enum_dir_treeWA;
    WideCharToMultiByte(
        CP_ACP,
        0,
        name,
        -(1 as core::ffi::c_int),
        core::ptr::addr_of_mut!((*edt).name) as LPSTR,
        MAX_PATH as core::ffi::c_int, // minwindef.h:60 `#define MAX_PATH 260` (int)
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );
    return (*edt).cb.unwrap_unchecked()(
        core::ptr::addr_of_mut!((*edt).name) as *mut core::ffi::c_char as PCSTR,
        (*edt).user as PVOID,
    );
}

#[no_mangle]
pub unsafe extern "system" fn EnumDirTree(
    hProcess: HANDLE,
    root: PCSTR,
    file: PCSTR,
    buffer: PSTR,
    cb: PENUMDIRTREE_CALLBACK,
    user: PVOID,
) -> BOOL {
    let mut rootW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut fileW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut bufferW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut edt: enum_dir_treeWA = core::mem::zeroed();
    let mut ret: BOOL;

    edt.cb = cb;
    edt.user = user;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        root as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!(rootW) as LPWSTR,
        MAX_PATH as core::ffi::c_int, // minwindef.h:60 `#define MAX_PATH 260` (int)
    );
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        file as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!(fileW) as LPWSTR,
        MAX_PATH as core::ffi::c_int, // minwindef.h:60 `#define MAX_PATH 260` (int)
    );
    ret = EnumDirTreeW(
        hProcess,
        core::ptr::addr_of_mut!(rootW) as *mut WCHAR as PCWSTR,
        core::ptr::addr_of_mut!(fileW) as *mut WCHAR as PCWSTR,
        core::ptr::addr_of_mut!(bufferW) as PWSTR,
        Some(enum_dir_treeWA as unsafe extern "system" fn(PCWSTR, PVOID) -> BOOL),
        core::ptr::addr_of_mut!(edt) as PVOID,
    );
    if ret != 0 {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(bufferW) as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            buffer as LPSTR,
            MAX_PATH as core::ffi::c_int, // minwindef.h:60 `#define MAX_PATH 260` (int)
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    return ret;
}

unsafe extern "system" fn sffip_cb(buffer: PCWSTR, user: PVOID) -> BOOL {
    let s: *mut sffip = user as *mut sffip;

    if (*s).cb.is_none() { return TRUE; }
    /* yes, EnumDirTree/do_search and SymFindFileInPath callbacks use the opposite
     * convention to stop/continue enumeration. sigh.
     */
    return ((*s).cb.unwrap_unchecked()(buffer, (*s).user) == 0) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SymFindFileInPathW(
    hProcess: HANDLE,
    mut searchPath: PCWSTR,
    full_path: PCWSTR,
    id: PVOID,
    two: DWORD,
    three: DWORD,
    flags: DWORD,
    buffer: PWSTR,
    cb: PFINDFILEINPATHCALLBACKW,
    user: PVOID,
) -> BOOL {
    let mut s: sffip = sffip {
        cb: None,
        user: core::ptr::null_mut(),
    };
    let pcs: *mut process = process_find_by_handle(hProcess);
    let mut tmp: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut filename: *const WCHAR = core::ptr::null();

    WINE_TRACE!("(hProcess = %p, searchPath = %s, full_path = %s, id = %p, two = 0x%08x, three = 0x%08x, flags = 0x%08x, buffer = %p, cb = %p, user = %p)\n", hProcess, debugstr_w(searchPath as *const WCHAR), debugstr_w(full_path as *const WCHAR), id, two, three, flags, buffer, cb, user);

    if pcs.is_null() {
        return FALSE;
    }
    if searchPath.is_null() {
        searchPath = (*pcs).search_path as PCWSTR;
    }

    s.cb = cb;
    s.user = user;

    filename = file_name(full_path);

    /* first check full path to file */
    if sffip_cb(full_path, core::ptr::addr_of_mut!(s) as PVOID) != 0 {
        lstrcpyW(buffer, full_path);
        return TRUE;
    }

    while !searchPath.is_null() {
        ptr = wcschr(searchPath, ';' as WCHAR) as *mut WCHAR;
        if !ptr.is_null() {
            memcpy(
                core::ptr::addr_of_mut!(tmp) as *mut core::ffi::c_void,
                searchPath as *const core::ffi::c_void,
                (ptr.offset_from(searchPath) as usize) * core::mem::size_of::<WCHAR>(),
            );
            tmp[ptr.offset_from(searchPath) as usize] = 0;
            searchPath = ptr.add(1) as PCWSTR;
        } else {
            lstrcpyW(
                core::ptr::addr_of_mut!(tmp) as *mut WCHAR,
                searchPath,
            );
            searchPath = core::ptr::null();
        }
        if do_searchW(
            filename,
            core::ptr::addr_of_mut!(tmp) as *mut WCHAR,
            FALSE,
            Some(sffip_cb as unsafe extern "system" fn(PCWSTR, PVOID) -> BOOL),
            core::ptr::addr_of_mut!(s) as PVOID,
        ) != 0
        {
            lstrcpyW(buffer, core::ptr::addr_of_mut!(tmp) as *mut WCHAR);
            return TRUE;
        }
    }
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymFindFileInPath(
    hProcess: HANDLE,
    searchPath: PCSTR,
    full_path: PCSTR,
    id: PVOID,
    two: DWORD,
    three: DWORD,
    flags: DWORD,
    buffer: PSTR,
    cb: PFINDFILEINPATHCALLBACK,
    user: PVOID,
) -> BOOL {
    let mut searchPathW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut full_pathW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut bufferW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut edt: enum_dir_treeWA = core::mem::zeroed();
    let mut ret: BOOL;

    edt.cb = cb as PENUMDIRTREE_CALLBACK;
    edt.user = user as *mut core::ffi::c_void;
    if !searchPath.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            searchPath as LPCSTR,
            -1,
            &raw mut searchPathW as LPWSTR,
            MAX_PATH as core::ffi::c_int, // minwindef.h:60 `#define MAX_PATH 260` (int)
        );
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        full_path as LPCSTR,
        -1,
        &raw mut full_pathW as LPWSTR,
        MAX_PATH as core::ffi::c_int, // minwindef.h:60 `#define MAX_PATH 260` (int)
    );
    ret = SymFindFileInPathW(
        hProcess,
        (if !searchPath.is_null() {
            &raw mut searchPathW as *mut WCHAR
        } else {
            core::ptr::null_mut::<WCHAR>()
        }) as PCWSTR,
        &raw mut full_pathW as *mut WCHAR as PCWSTR,
        id,
        two,
        three,
        flags,
        &raw mut bufferW as PWSTR,
        Some(enum_dir_treeWA as unsafe extern "system" fn(PCWSTR, PVOID) -> BOOL),
        &raw mut edt as PVOID,
    );
    if ret != 0 {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            &raw mut bufferW as *mut WCHAR as LPCWSTR,
            -1,
            buffer as LPSTR,
            MAX_PATH as core::ffi::c_int, // minwindef.h:60 `#define MAX_PATH 260` (int)
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    return ret;
}
unsafe extern "system" fn module_find_cb(buffer: PCWSTR, user: PVOID) -> BOOL {
    let mf: *mut module_find = user as *mut module_find;
    let mut size: DWORD = 0;
    let mut timestamp: DWORD = 0;
    let mut matched: ::core::ffi::c_uint = 0;

    /* the matching weights:
     * +1 if a file with same name is found and is a decent file of expected type
     * +1 if first parameter and second parameter match
     */

    /* FIXME: should check that id/two match the file pointed
     * by buffer
     */
    match (*mf).kind as ::core::ffi::c_uint {
        DMT_PE => {
            let mut hFile: HANDLE = core::ptr::null_mut();
            let mut hMap: HANDLE = core::ptr::null_mut();
            let mut mapping: *mut ::core::ffi::c_void = core::ptr::null_mut();

            timestamp = !(*mf).dw1;
            size = !(*mf).dw2;
            hFile = CreateFileW(
                buffer,
                GENERIC_READ,
                FILE_SHARE_READ,
                core::ptr::null_mut(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                core::ptr::null_mut(),
            );
            if hFile == INVALID_HANDLE_VALUE {
                return FALSE;
            }
            hMap = CreateFileMappingW(
                hFile,
                core::ptr::null_mut(),
                PAGE_READONLY,
                0,
                0,
                core::ptr::null_mut(),
            );
            if !hMap.is_null() {
                mapping = MapViewOfFile(
                    hMap,
                    FILE_MAP_READ,
                    0,
                    0,
                    0,
                ) as *mut ::core::ffi::c_void;
                if !mapping.is_null() {
                    let mut nth: *mut IMAGE_NT_HEADERS =
                        RtlImageNtHeader(mapping as *mut c_void) as *mut IMAGE_NT_HEADERS;
                    if nth.is_null() {
                        UnmapViewOfFile(mapping as LPCVOID);
                        CloseHandle(hMap);
                        CloseHandle(hFile);
                        return FALSE;
                    }
                    matched = matched.wrapping_add(1);
                    timestamp = (*nth).FileHeader.TimeDateStamp;
                    size = (*nth).OptionalHeader.SizeOfImage;
                    UnmapViewOfFile(mapping as LPCVOID);
                }
                CloseHandle(hMap);
            }
            CloseHandle(hFile);
            if timestamp != (*mf).dw1 {
                WARN!("Found %s, but wrong timestamp\n", debugstr_w(buffer));
            }
            if size != (*mf).dw2 {
                WARN!("Found %s, but wrong size\n", debugstr_w(buffer));
            }
            if timestamp == (*mf).dw1 && size == (*mf).dw2 {
                matched = matched.wrapping_add(1);
            }
        }
        DMT_PDB => {
            let mut pdb_lookup: pdb_lookup = pdb_lookup {
                filename: core::ptr::null::<::core::ffi::c_char>(),
                kind: PDB_JG,
                age: 0,
                timestamp: 0,
                guid: GUID {
                    Data1: 0,
                    Data2: 0,
                    Data3: 0,
                    Data4: [0; 8],
                },
            };
            let mut fn_0: [::core::ffi::c_char; MAX_PATH as usize] = [0; MAX_PATH as usize];

            WideCharToMultiByte(
                CP_ACP,
                0,
                buffer,
                -1,
                core::ptr::addr_of_mut!(fn_0) as LPSTR,
                MAX_PATH as core::ffi::c_int, // minwindef.h:60 `#define MAX_PATH 260` (int)
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            pdb_lookup.filename = core::ptr::addr_of_mut!(fn_0) as *mut ::core::ffi::c_char;

            if !(*mf).guid.is_null() {
                pdb_lookup.kind = PDB_DS;
                pdb_lookup.timestamp = 0;
                pdb_lookup.guid = *(*mf).guid;
            } else {
                pdb_lookup.kind = PDB_JG;
                pdb_lookup.timestamp = (*mf).dw1;
                /* pdb_loopkup.guid = */
            }
            pdb_lookup.age = (*mf).dw2;

            if pdb_fetch_file_info(
                core::ptr::addr_of_mut!(pdb_lookup),
                core::ptr::addr_of_mut!(matched),
            ) == 0
            {
                return FALSE;
            }
        }
        DMT_DBG => {
            let mut hFile: HANDLE = core::ptr::null_mut();
            let mut hMap: HANDLE = core::ptr::null_mut();
            let mut mapping: *mut ::core::ffi::c_void = core::ptr::null_mut();

            timestamp = !(*mf).dw1;
            hFile = CreateFileW(
                buffer,
                GENERIC_READ,
                FILE_SHARE_READ,
                core::ptr::null_mut(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                core::ptr::null_mut(),
            );
            if hFile == INVALID_HANDLE_VALUE {
                return FALSE;
            }
            hMap = CreateFileMappingW(
                hFile,
                core::ptr::null_mut(),
                PAGE_READONLY,
                0,
                0,
                core::ptr::null_mut(),
            );
            if !hMap.is_null() {
                mapping = MapViewOfFile(
                    hMap,
                    FILE_MAP_READ,
                    0,
                    0,
                    0,
                ) as *mut ::core::ffi::c_void;
                if !mapping.is_null() {
                    let mut hdr: *const IMAGE_SEPARATE_DEBUG_HEADER = core::ptr::null();
                    hdr = mapping as *const IMAGE_SEPARATE_DEBUG_HEADER;

                    if (*hdr).Signature as u32 == IMAGE_SEPARATE_DEBUG_SIGNATURE {
                        matched = matched.wrapping_add(1);
                        timestamp = (*hdr).TimeDateStamp;
                    }
                    UnmapViewOfFile(mapping as LPCVOID);
                }
                CloseHandle(hMap);
            }
            CloseHandle(hFile);
            if timestamp == (*mf).dw1 {
                matched = matched.wrapping_add(1);
            } else {
                WARN!("Found %s, but wrong timestamp\n", debugstr_w(buffer));
            }
        }
        _ => {
            FIXME!("What the heck??\n");
            return FALSE;
        }
    }
    if matched > (*mf).matched {
        lstrcpyW(
            core::ptr::addr_of_mut!((*mf).filename) as LPWSTR,
            buffer as LPCWSTR,
        );
        (*mf).matched = matched;
    }
    /* yes, EnumDirTree/do_search and SymFindFileInPath callbacks use the opposite
     * convention to stop/continue enumeration. sigh.
     */
    return ((*mf).matched == 2) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn path_find_symbol_file(pcs: *const process, module: *const module, full_path: PCSTR, type_0: module_type, guid: *const GUID, dw1: DWORD, dw2: DWORD, buffer: *mut WCHAR, is_unmatched: *mut BOOL) -> BOOL {
    let mut mf: module_find = core::mem::zeroed();
    let mut full_pathW: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut filename: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut searchPath: *mut WCHAR = (*pcs).search_path;

    mf.guid = guid;
    mf.dw1 = dw1;
    mf.dw2 = dw2;
    mf.matched = 0;

    MultiByteToWideChar(
        CP_ACP,
        0,
        full_path as *const i8,
        -1,
        core::ptr::addr_of_mut!(full_pathW) as *mut WCHAR,
        MAX_PATH as core::ffi::c_int, // minwindef.h:60 `#define MAX_PATH 260` (int)
    );
    filename = file_name(core::ptr::addr_of_mut!(full_pathW) as *mut WCHAR) as *const WCHAR;
    mf.kind = type_0;
    *is_unmatched = FALSE;

    /* first check full path to file */
    if module_find_cb(
        core::ptr::addr_of_mut!(full_pathW) as *mut WCHAR as PCWSTR,
        core::ptr::addr_of_mut!(mf) as PVOID,
    ) != 0
    {
        lstrcpyW(buffer, core::ptr::addr_of_mut!(full_pathW) as *mut WCHAR);
        return TRUE;
    }

    /* 2. check module-path */
    file_pathW(
        core::ptr::addr_of!((*module).module.LoadedImageName) as *const WCHAR,
        buffer,
    );
    if do_searchW(
        filename as PCWSTR,
        buffer as PWSTR,
        FALSE,
        Some(module_find_cb as unsafe extern "system" fn(PCWSTR, PVOID) -> BOOL),
        core::ptr::addr_of_mut!(mf) as PVOID,
    ) != 0
    {
        return TRUE;
    }
    if !(*module).real_path.is_null() {
        file_pathW((*module).real_path, buffer);
        if do_searchW(
            filename as PCWSTR,
            buffer as PWSTR,
            FALSE,
            Some(module_find_cb as unsafe extern "system" fn(PCWSTR, PVOID) -> BOOL),
            core::ptr::addr_of_mut!(mf) as PVOID,
        ) != 0
        {
            return TRUE;
        }
    }

    while !searchPath.is_null() {
        ptr = wcschr(searchPath as *const WCHAR, ';' as WCHAR) as *mut WCHAR;
        if !ptr.is_null() {
            memcpy(
                buffer as *mut core::ffi::c_void,
                searchPath as *const core::ffi::c_void,
                (ptr.offset_from(searchPath) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            *buffer.offset(ptr.offset_from(searchPath) as isize) = '\0' as WCHAR;
            searchPath = ptr.offset(1 as isize);
        } else {
            lstrcpyW(buffer, searchPath as *const WCHAR);
            searchPath = core::ptr::null_mut::<WCHAR>();
        }
        /* return first fully matched file */
        if do_searchW(
            filename as PCWSTR,
            buffer as PWSTR,
            FALSE,
            Some(module_find_cb as unsafe extern "system" fn(PCWSTR, PVOID) -> BOOL),
            core::ptr::addr_of_mut!(mf) as PVOID,
        ) != 0
        {
            return TRUE;
        }
    }

    /* if no fully matching file is found, return the best matching file if any */
    if (dbghelp_options & SYMOPT_LOAD_ANYTHING) != 0 && mf.matched != 0 {
        lstrcpyW(buffer, core::ptr::addr_of_mut!(mf.filename) as *mut WCHAR);
        *is_unmatched = TRUE;
        return TRUE;
    }
    return FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn get_dos_file_name(filename: *const WCHAR) -> *mut WCHAR {
    let mut dos_path: *mut WCHAR;
    let mut len: usize;
    // path.c's `#ifndef __REACTOS__` Unix-path arm: never compiled for ReactOS.
    #[cfg(any())]
    if *filename == '/' as WCHAR {
        let mut unix_path: *mut i8;
        len = WideCharToMultiByte(CP_UNIXCP, 0, filename, -1, core::ptr::null_mut(), 0, core::ptr::null_mut(), core::ptr::null_mut()) as usize;
        unix_path = heap_alloc(len * core::mem::size_of::<WCHAR>()) as *mut i8;
        WideCharToMultiByte(CP_UNIXCP, 0, filename, -1, unix_path, len as i32, core::ptr::null_mut(), core::ptr::null_mut());
        dos_path = wine_get_dos_file_name(unix_path);
        heap_free(unix_path as *mut core::ffi::c_void);
        return dos_path;
    }
    len = lstrlenW(filename as LPCWSTR) as usize;
    dos_path = heap_alloc((len + 1) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    memcpy(dos_path as *mut core::ffi::c_void, filename as *const core::ffi::c_void, (len + 1) * core::mem::size_of::<WCHAR>());
    return dos_path;
}
